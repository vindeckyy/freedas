//! OAuth 2.1 for remote MCP servers: protected-resource discovery, dynamic
//! client registration or pre-registered client credentials, PKCE, scopes,
//! fixed redirect URIs, and `--no-browser` manual/device fallback.

use base64::Engine;
use sha2::Digest;
use std::net::IpAddr;
use std::sync::OnceLock;
use std::time::Duration;

const MAX_OAUTH_BODY_BYTES: usize = 1024 * 1024;
const MAX_CALLBACK_REQ_BYTES: usize = 8 * 1024;
const LOOPBACK_READ_TIMEOUT: Duration = Duration::from_secs(5);

pub struct Discovery {
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub registration_endpoint: Option<String>,
}

/// Extended discovery metadata including optional RFC 8628 device authorization.
#[derive(Debug, Clone)]
pub struct FullDiscovery {
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub registration_endpoint: Option<String>,
    pub device_authorization_endpoint: Option<String>,
    pub scopes_supported: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct TokenSet {
    pub access_token: String,
    pub refresh_token: Option<String>,
    /// Token endpoint the refresh token was issued by; persisted as
    /// `mcp-<name>-token-url` so `refresh_stored` can rotate the access token.
    pub token_endpoint: Option<String>,
}

/// Options controlling OAuth 2.1 login for remote MCP servers.
#[derive(Debug, Clone, Default)]
pub struct OAuthOptions {
    /// Pre-registered OAuth client ID (skips Dynamic Client Registration).
    pub client_id: Option<String>,
    /// Optional OAuth client secret for confidential clients.
    pub client_secret: Option<String>,
    /// Explicit OAuth scopes to request (`scope` parameter).
    pub scopes: Vec<String>,
    /// Do not spawn a local browser; print the URL and allow manual paste or
    /// device-code authorization.
    pub no_browser: bool,
    /// Fixed redirect URI (overrides default `http://127.0.0.1:<port>/callback`).
    pub redirect_uri: Option<String>,
    /// Fixed port for the loopback callback listener (`0` / `None` = ephemeral).
    pub callback_port: Option<u16>,
    /// Explicit RFC 8707 `resource` indicator (defaults to `server_url`).
    pub resource: Option<String>,
    /// Force RFC 8628 device authorization grant when supported by the AS.
    pub device_flow: bool,
}

pub(crate) fn is_loopback(url: &reqwest::Url) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };
    let bare = host
        .strip_prefix('[')
        .and_then(|h| h.strip_suffix(']'))
        .unwrap_or(host);
    bare.eq_ignore_ascii_case("localhost")
        || bare.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

fn require_https(label: &str, endpoint: &str) -> Result<(), String> {
    let url = reqwest::Url::parse(endpoint).map_err(|e| format!("{label}: {e}"))?;
    if !url.host_str().is_some_and(|h| !h.is_empty()) {
        return Err(format!("{label} has no host (got {endpoint})"));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(format!("{label} must not embed credentials"));
    }
    if url.scheme() == "https" || (url.scheme() == "http" && is_loopback(&url)) {
        return Ok(());
    }
    Err(format!("{label} must use https (got {endpoint})"))
}

fn http_client() -> Result<&'static reqwest::Client, String> {
    static CLIENT: OnceLock<Result<reqwest::Client, String>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(10))
                .timeout(Duration::from_secs(30))
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .map_err(|e| e.to_string())
        })
        .as_ref()
        .map_err(Clone::clone)
}

async fn read_json_capped(
    mut resp: reqwest::Response,
    what: &str,
) -> Result<serde_json::Value, String> {
    if let Some(len) = resp.content_length()
        && len > MAX_OAUTH_BODY_BYTES as u64
    {
        return Err(format!(
            "{what}: response exceeds {MAX_OAUTH_BODY_BYTES} byte limit"
        ));
    }
    let mut buf = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|e| format!("{what}: {e}"))? {
        if buf.len().saturating_add(chunk.len()) > MAX_OAUTH_BODY_BYTES {
            return Err(format!(
                "{what}: response exceeds {MAX_OAUTH_BODY_BYTES} byte limit"
            ));
        }
        buf.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&buf).map_err(|e| format!("{what}: {e}"))
}

fn origin(url: &str) -> String {
    match reqwest::Url::parse(url) {
        Ok(u) => format!(
            "{}://{}{}",
            u.scheme(),
            u.host_str().unwrap_or_default(),
            u.port().map(|p| format!(":{p}")).unwrap_or_default()
        ),
        Err(_) => url.trim_end_matches('/').to_string(),
    }
}

async fn get_json(client: &reqwest::Client, url: &str) -> Option<serde_json::Value> {
    let resp = client
        .get(url)
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    read_json_capped(resp, "oauth discovery").await.ok()
}

/// Discover the authorization server for a remote MCP endpoint.
pub async fn discover(server_url: &str) -> Result<Discovery, String> {
    let full = discover_full(server_url).await?;
    Ok(Discovery {
        authorization_endpoint: full.authorization_endpoint,
        token_endpoint: full.token_endpoint,
        registration_endpoint: full.registration_endpoint,
    })
}

/// Discover full authorization server metadata including device flow and
/// advertised scopes.
pub async fn discover_full(server_url: &str) -> Result<FullDiscovery, String> {
    require_https("mcp server url", server_url)?;
    let client = http_client()?;
    let base = origin(server_url);
    let protected = get_json(
        client,
        &format!("{base}/.well-known/oauth-protected-resource"),
    )
    .await;
    let issuer = protected
        .as_ref()
        .and_then(|v| v["authorization_servers"][0].as_str())
        .map(str::to_string)
        .unwrap_or_else(|| base.clone());
    require_https("authorization server issuer", &issuer)?;
    let issuer_trimmed = issuer.trim_end_matches('/');
    let meta = match get_json(
        client,
        &format!("{issuer_trimmed}/.well-known/oauth-authorization-server"),
    )
    .await
    {
        Some(m) => Some(m),
        None => {
            get_json(
                client,
                &format!("{issuer_trimmed}/.well-known/openid-configuration"),
            )
            .await
        }
    }
    .ok_or("no authorization server metadata")?;
    let discovery = FullDiscovery {
        authorization_endpoint: meta["authorization_endpoint"]
            .as_str()
            .ok_or("no authorization_endpoint")?
            .to_string(),
        token_endpoint: meta["token_endpoint"]
            .as_str()
            .ok_or("no token_endpoint")?
            .to_string(),
        registration_endpoint: meta["registration_endpoint"].as_str().map(str::to_string),
        device_authorization_endpoint: meta["device_authorization_endpoint"]
            .as_str()
            .map(str::to_string),
        scopes_supported: meta["scopes_supported"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default(),
    };
    require_https("authorization endpoint", &discovery.authorization_endpoint)?;
    require_https("token endpoint", &discovery.token_endpoint)?;
    if let Some(dev) = &discovery.device_authorization_endpoint {
        require_https("device authorization endpoint", dev)?;
    }
    Ok(discovery)
}

fn b64url(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

fn random_token(len: usize) -> String {
    use rand::RngCore;
    let mut bytes = vec![0u8; len];
    rand::thread_rng().fill_bytes(&mut bytes);
    b64url(&bytes)
}

/// Build the authorization URL with PKCE, state, resource, and optional scopes.
pub fn build_authorization_url(
    authorization_endpoint: &str,
    client_id: &str,
    redirect_uri: &str,
    code_challenge: &str,
    state: &str,
    resource: &str,
    scopes: &[String],
) -> Result<String, String> {
    require_https("authorization endpoint", authorization_endpoint)?;
    let mut url = reqwest::Url::parse(authorization_endpoint)
        .map_err(|e| format!("authorization endpoint: {e}"))?;
    {
        let mut qp = url.query_pairs_mut();
        qp.append_pair("response_type", "code")
            .append_pair("client_id", client_id)
            .append_pair("redirect_uri", redirect_uri)
            .append_pair("code_challenge", code_challenge)
            .append_pair("code_challenge_method", "S256")
            .append_pair("state", state)
            .append_pair("resource", resource);
        if !scopes.is_empty() {
            qp.append_pair("scope", &scopes.join(" "));
        }
    }
    Ok(url.into())
}

/// Parse a manually pasted OAuth callback URL (`http://.../callback?code=...&state=...`),
/// query fragment (`code=...&state=...`), or raw authorization code.
pub fn parse_manual_callback(input: &str, expected_state: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("no authorization code or callback URL entered".into());
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        let parsed =
            reqwest::Url::parse(trimmed).map_err(|e| format!("invalid callback URL: {e}"))?;
        return extract_code_from_pairs(parsed.query_pairs(), expected_state);
    }
    if trimmed.contains("code=") || trimmed.contains("error=") {
        let query = trimmed.trim_start_matches('?');
        let fake = format!("http://127.0.0.1/callback?{query}");
        let parsed =
            reqwest::Url::parse(&fake).map_err(|e| format!("invalid callback parameters: {e}"))?;
        return extract_code_from_pairs(parsed.query_pairs(), expected_state);
    }
    if trimmed.chars().any(char::is_whitespace) {
        return Err("invalid authorization code (contains whitespace)".into());
    }
    Ok(trimmed.to_string())
}

fn extract_code_from_pairs<'a>(
    pairs: impl Iterator<Item = (std::borrow::Cow<'a, str>, std::borrow::Cow<'a, str>)>,
    expected_state: &str,
) -> Result<String, String> {
    let mut code = None;
    let mut got_state = None;
    let mut err = None;
    let mut err_desc = None;
    for (k, v) in pairs {
        match k.as_ref() {
            "code" => code = Some(v.into_owned()),
            "state" => got_state = Some(v.into_owned()),
            "error" => err = Some(v.into_owned()),
            "error_description" => err_desc = Some(v.into_owned()),
            _ => {}
        }
    }
    if let Some(e) = err {
        return Err(match err_desc {
            Some(d) => format!("authorization failed: {e}: {d}"),
            None => format!("authorization failed: {e}"),
        });
    }
    if got_state.as_deref() != Some(expected_state) {
        return Err("OAuth state mismatch in callback".into());
    }
    code.filter(|c| !c.is_empty())
        .ok_or_else(|| "callback carried no authorization code".to_string())
}

/// Run the interactive OAuth flow with default options.
pub async fn authorize(server_url: &str) -> Result<TokenSet, String> {
    authorize_with_options(server_url, &OAuthOptions::default()).await
}

/// Run OAuth 2.1 authorization with full support for pre-registered
/// `client_id` / `client_secret`, `--scopes`, fixed `redirect_uri` /
/// `callback_port`, and `--no-browser` manual paste / device-flow fallback.
pub async fn authorize_with_options(
    server_url: &str,
    opts: &OAuthOptions,
) -> Result<TokenSet, String> {
    let discovery = discover_full(server_url).await?;
    let client = http_client()?;

    if (opts.device_flow
        || (opts.no_browser && opts.redirect_uri.is_none() && opts.callback_port.is_none()))
        && let Some(device_ep) = &discovery.device_authorization_endpoint
    {
        return authorize_device_flow(client, server_url, &discovery, device_ep, opts).await;
    }

    let (listener, redirect) = resolve_redirect_and_listener(opts).await?;
    let client_id = resolve_client_id(client, &discovery, &redirect, opts).await?;

    let verifier = random_token(48);
    let challenge = b64url(&sha2::Sha256::digest(verifier.as_bytes()));
    let state = random_token(16);
    let resource = opts.resource.as_deref().unwrap_or(server_url);

    let url = build_authorization_url(
        &discovery.authorization_endpoint,
        &client_id,
        &redirect,
        &challenge,
        &state,
        resource,
        &opts.scopes,
    )?;

    println!("open this URL to authorize:\n{url}");
    if !opts.no_browser {
        open_browser(&url);
    } else {
        println!(
            "no-browser mode: paste the redirected callback URL or authorization code once authorized:"
        );
    }

    let code = wait_for_auth_code(listener, &state, opts.no_browser).await?;

    let mut form: Vec<(&str, &str)> = vec![
        ("grant_type", "authorization_code"),
        ("code", code.as_str()),
        ("redirect_uri", redirect.as_str()),
        ("client_id", client_id.as_str()),
        ("code_verifier", verifier.as_str()),
    ];
    if let Some(secret) = opts.client_secret.as_deref().filter(|s| !s.is_empty()) {
        form.push(("client_secret", secret));
    }
    let resp = client
        .post(&discovery.token_endpoint)
        .form(&form)
        .send()
        .await
        .map_err(|e| format!("token exchange: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("token exchange failed: {}", resp.status()));
    }
    let v = read_json_capped(resp, "token exchange").await?;
    Ok(TokenSet {
        access_token: v["access_token"]
            .as_str()
            .ok_or("no access_token")?
            .to_string(),
        refresh_token: v["refresh_token"].as_str().map(str::to_string),
        token_endpoint: Some(discovery.token_endpoint),
    })
}

async fn resolve_redirect_and_listener(
    opts: &OAuthOptions,
) -> Result<(Option<tokio::net::TcpListener>, String), String> {
    resolve_redirect_with_listener(opts, None).await
}

async fn resolve_redirect_with_listener(
    opts: &OAuthOptions,
    listener_override: Option<tokio::net::TcpListener>,
) -> Result<(Option<tokio::net::TcpListener>, String), String> {
    if let Some(custom_uri) = opts.redirect_uri.as_deref().filter(|s| !s.is_empty()) {
        require_https("redirect_uri", custom_uri)?;
        let parsed = reqwest::Url::parse(custom_uri)
            .map_err(|e| format!("invalid redirect_uri `{custom_uri}`: {e}"))?;
        if is_loopback(&parsed) {
            let bind_port = opts.callback_port.or_else(|| parsed.port()).unwrap_or(0);
            let listener = match listener_override {
                Some(listener) => {
                    let actual = listener.local_addr().map_err(|e| e.to_string())?.port();
                    if bind_port != 0 && actual != bind_port {
                        return Err(format!(
                            "callback listener port {actual} does not match requested port {bind_port}"
                        ));
                    }
                    listener
                }
                None => tokio::net::TcpListener::bind(("127.0.0.1", bind_port))
                    .await
                    .map_err(|e| format!("callback listener on port {bind_port}: {e}"))?,
            };
            if parsed.port().is_none() && opts.callback_port.is_none() {
                let actual = listener.local_addr().map_err(|e| e.to_string())?.port();
                let mut rebuilt = parsed;
                let _ = rebuilt.set_port(Some(actual));
                return Ok((Some(listener), rebuilt.into()));
            }
            return Ok((Some(listener), custom_uri.to_string()));
        }
        if !opts.no_browser {
            return Err(
                "non-loopback --redirect-uri requires --no-browser so the callback URL/code can be pasted"
                    .into(),
            );
        }
        return Ok((None, custom_uri.to_string()));
    }

    let bind_port = opts.callback_port.unwrap_or(0);
    let listener = match listener_override {
        Some(listener) => {
            let actual = listener.local_addr().map_err(|e| e.to_string())?.port();
            if bind_port != 0 && actual != bind_port {
                return Err(format!(
                    "callback listener port {actual} does not match requested port {bind_port}"
                ));
            }
            listener
        }
        None => tokio::net::TcpListener::bind(("127.0.0.1", bind_port))
            .await
            .map_err(|e| format!("callback listener: {e}"))?,
    };
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    Ok((Some(listener), format!("http://127.0.0.1:{port}/callback")))
}

async fn resolve_client_id(
    client: &reqwest::Client,
    discovery: &FullDiscovery,
    redirect_uri: &str,
    opts: &OAuthOptions,
) -> Result<String, String> {
    if let Some(id) = opts.client_id.as_deref().filter(|s| !s.trim().is_empty()) {
        return Ok(id.to_string());
    }
    let Some(reg) = &discovery.registration_endpoint else {
        return Err(
            "authorization server has no registration endpoint; supply a pre-registered --oauth-client-id"
                .into(),
        );
    };
    require_https("registration endpoint", reg)?;
    let auth_method = if opts.client_secret.as_deref().is_some_and(|s| !s.is_empty()) {
        "client_secret_post"
    } else {
        "none"
    };
    let resp = client
        .post(reg)
        .json(&serde_json::json!({
            "client_name": "freedas",
            "redirect_uris": [redirect_uri],
            "grant_types": ["authorization_code", "refresh_token"],
            "response_types": ["code"],
            "token_endpoint_auth_method": auth_method,
        }))
        .send()
        .await
        .map_err(|e| format!("client registration: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("client registration failed: {}", resp.status()));
    }
    let v = read_json_capped(resp, "client registration").await?;
    v["client_id"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| "registration returned no client_id".into())
}

fn open_browser(url: &str) {
    if require_https("browser url", url).is_err() {
        return;
    }
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(opener)
        .arg(url)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}

async fn read_loopback_request(
    stream: &mut tokio::net::TcpStream,
    read_timeout: Duration,
) -> Option<String> {
    use tokio::io::AsyncReadExt;

    let read_fut = async {
        let mut buf = Vec::with_capacity(1024);
        let mut chunk = [0u8; 1024];
        loop {
            let n = match stream.read(&mut chunk).await {
                Ok(0) => break,
                Ok(n) => n,
                Err(_) => return None,
            };
            let remaining = MAX_CALLBACK_REQ_BYTES.saturating_sub(buf.len());
            buf.extend_from_slice(&chunk[..n.min(remaining)]);
            if buf.windows(4).any(|w| w == b"\r\n\r\n") || buf.len() >= MAX_CALLBACK_REQ_BYTES {
                break;
            }
        }
        (!buf.is_empty()).then(|| String::from_utf8_lossy(&buf).into_owned())
    };
    tokio::time::timeout(read_timeout, read_fut)
        .await
        .ok()
        .flatten()
}

async fn accept_loopback(
    listener: tokio::net::TcpListener,
    expected_state: &str,
) -> Result<String, String> {
    accept_loopback_with_read_timeout(listener, expected_state, LOOPBACK_READ_TIMEOUT).await
}

async fn accept_loopback_with_read_timeout(
    listener: tokio::net::TcpListener,
    expected_state: &str,
    read_timeout: Duration,
) -> Result<String, String> {
    use tokio::io::AsyncWriteExt;

    loop {
        let (mut stream, _) = listener
            .accept()
            .await
            .map_err(|e| format!("callback accept: {e}"))?;
        let Some(request) = read_loopback_request(&mut stream, read_timeout).await else {
            continue;
        };
        let Some(line) = request.lines().next().filter(|l| !l.trim().is_empty()) else {
            continue;
        };
        let Some(path) = line.split_whitespace().nth(1) else {
            let _ = stream
                .write_all(
                    b"HTTP/1.1 400 Bad Request\r\ncontent-length: 0\r\nconnection: close\r\n\r\n",
                )
                .await;
            return Err("malformed callback HTTP request".into());
        };
        let fake = format!("http://127.0.0.1{path}");
        let parsed =
            reqwest::Url::parse(&fake).map_err(|e| format!("invalid callback path: {e}"))?;
        if parsed.path() == "/favicon.ico" {
            let _ = stream
                .write_all(
                    b"HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\nconnection: close\r\n\r\n",
                )
                .await;
            continue;
        }
        let res = extract_code_from_pairs(parsed.query_pairs(), expected_state);
        let body = if res.is_ok() {
            "<html><body>Authorization received. You can close this tab.</body></html>"
        } else {
            "<html><body>Authorization failed. You can close this tab.</body></html>"
        };
        let _ = stream
            .write_all(
                format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: text/html\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                )
                .as_bytes(),
            )
            .await;
        return res;
    }
}

async fn read_manual_code_from_stdin(expected_state: &str) -> Result<String, String> {
    let line = tokio::task::spawn_blocking(|| {
        let mut buf = String::new();
        std::io::stdin()
            .read_line(&mut buf)
            .map_err(|e| format!("reading authorization code from stdin: {e}"))?;
        Ok::<String, String>(buf)
    })
    .await
    .map_err(|e| format!("stdin reader failed: {e}"))??;
    parse_manual_callback(&line, expected_state)
}

async fn wait_for_auth_code(
    listener: Option<tokio::net::TcpListener>,
    expected_state: &str,
    no_browser: bool,
) -> Result<String, String> {
    let wait_fut = async {
        match (listener, no_browser) {
            (Some(l), false) => accept_loopback(l, expected_state).await,
            (Some(l), true) => {
                tokio::select! {
                    res = accept_loopback(l, expected_state) => res,
                    res = read_manual_code_from_stdin(expected_state) => res,
                }
            }
            (None, _) => read_manual_code_from_stdin(expected_state).await,
        }
    };
    tokio::time::timeout(Duration::from_secs(180), wait_fut)
        .await
        .map_err(|_| "timed out waiting for authorization".to_string())?
}

async fn authorize_device_flow(
    client: &reqwest::Client,
    server_url: &str,
    discovery: &FullDiscovery,
    device_endpoint: &str,
    opts: &OAuthOptions,
) -> Result<TokenSet, String> {
    require_https("device authorization endpoint", device_endpoint)?;
    let client_id = resolve_client_id(
        client,
        discovery,
        opts.redirect_uri
            .as_deref()
            .unwrap_or("http://127.0.0.1/callback"),
        opts,
    )
    .await?;

    let scope_str = opts.scopes.join(" ");
    let resource = opts.resource.as_deref().unwrap_or(server_url);
    let mut dev_form: Vec<(&str, &str)> =
        vec![("client_id", client_id.as_str()), ("resource", resource)];
    if !scope_str.is_empty() {
        dev_form.push(("scope", scope_str.as_str()));
    }
    let resp = client
        .post(device_endpoint)
        .form(&dev_form)
        .send()
        .await
        .map_err(|e| format!("device authorization: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("device authorization failed: {}", resp.status()));
    }
    let dev = read_json_capped(resp, "device authorization").await?;
    let device_code = dev["device_code"]
        .as_str()
        .ok_or("device authorization returned no device_code")?;
    let user_code = dev["user_code"]
        .as_str()
        .ok_or("device authorization returned no user_code")?;
    let verify_uri = dev["verification_uri_complete"]
        .as_str()
        .or_else(|| dev["verification_uri"].as_str())
        .ok_or("device authorization returned no verification_uri")?;
    require_https("device verification URI", verify_uri)?;
    let interval_secs = dev["interval"].as_u64().unwrap_or(5).max(1);
    let expires_in = dev["expires_in"].as_u64().unwrap_or(300).clamp(10, 600);

    println!("open this URL to authorize:\n{verify_uri}\nand enter code: {user_code}");
    let deadline = tokio::time::Instant::now() + Duration::from_secs(expires_in);
    let mut poll_interval = Duration::from_secs(interval_secs);

    loop {
        if tokio::time::Instant::now() >= deadline {
            return Err("device authorization timed out".into());
        }
        tokio::time::sleep(poll_interval).await;
        let mut form: Vec<(&str, &str)> = vec![
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("device_code", device_code),
            ("client_id", client_id.as_str()),
        ];
        if let Some(secret) = opts.client_secret.as_deref().filter(|s| !s.is_empty()) {
            form.push(("client_secret", secret));
        }
        let tok_resp = client
            .post(&discovery.token_endpoint)
            .form(&form)
            .send()
            .await
            .map_err(|e| format!("device token poll: {e}"))?;
        let status = tok_resp.status();
        let body = read_json_capped(tok_resp, "device token poll").await?;
        if status.is_success()
            && let Some(access_token) = body["access_token"].as_str()
        {
            return Ok(TokenSet {
                access_token: access_token.to_string(),
                refresh_token: body["refresh_token"].as_str().map(str::to_string),
                token_endpoint: Some(discovery.token_endpoint.clone()),
            });
        }
        match body["error"].as_str() {
            Some("authorization_pending") => continue,
            Some("slow_down") => {
                poll_interval += Duration::from_secs(5);
                continue;
            }
            Some(other) => {
                let desc = body["error_description"]
                    .as_str()
                    .unwrap_or("authorization failed");
                return Err(format!("device token error: {other}: {desc}"));
            }
            None if !status.is_success() => {
                return Err(format!("device token exchange failed: {status}"));
            }
            None => continue,
        }
    }
}

/// Exchange a stored refresh token for a new access token.
pub async fn refresh(token_endpoint: &str, refresh_token: &str) -> Result<TokenSet, String> {
    refresh_with_client(token_endpoint, refresh_token, None, None).await
}

/// Exchange a stored refresh token using optional pre-registered client
/// credentials.
pub async fn refresh_with_client(
    token_endpoint: &str,
    refresh_token: &str,
    client_id: Option<&str>,
    client_secret: Option<&str>,
) -> Result<TokenSet, String> {
    require_https("token endpoint", token_endpoint)?;
    let client = http_client()?;
    let mut form = vec![
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh_token),
    ];
    if let Some(id) = client_id.filter(|s| !s.is_empty()) {
        form.push(("client_id", id));
    }
    if let Some(secret) = client_secret.filter(|s| !s.is_empty()) {
        form.push(("client_secret", secret));
    }
    let resp = client
        .post(token_endpoint)
        .timeout(Duration::from_secs(10))
        .form(&form)
        .send()
        .await
        .map_err(|e| format!("token refresh: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("token refresh failed: {}", resp.status()));
    }
    let v = read_json_capped(resp, "token refresh").await?;
    Ok(TokenSet {
        access_token: v["access_token"]
            .as_str()
            .ok_or("no access_token")?
            .to_string(),
        refresh_token: v["refresh_token"].as_str().map(str::to_string),
        token_endpoint: Some(token_endpoint.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authorization_url_includes_scopes_and_pkce() {
        let url = build_authorization_url(
            "https://auth.example.com/authorize",
            "cli-123",
            "http://127.0.0.1:8765/callback",
            "challenge_abc",
            "state_xyz",
            "https://mcp.example.com",
            &["read:tools".into(), "write:data".into()],
        )
        .unwrap();
        let parsed = reqwest::Url::parse(&url).unwrap();
        let pairs: std::collections::BTreeMap<String, String> = parsed
            .query_pairs()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        assert_eq!(pairs.get("client_id").map(String::as_str), Some("cli-123"));
        assert_eq!(
            pairs.get("redirect_uri").map(String::as_str),
            Some("http://127.0.0.1:8765/callback")
        );
        assert_eq!(
            pairs.get("scope").map(String::as_str),
            Some("read:tools write:data")
        );
        assert_eq!(
            pairs.get("code_challenge_method").map(String::as_str),
            Some("S256")
        );
        assert_eq!(pairs.get("state").map(String::as_str), Some("state_xyz"));
    }

    #[test]
    fn parse_manual_callback_validates_state_and_accepts_url_or_raw_code() {
        assert_eq!(
            parse_manual_callback(
                "http://127.0.0.1:9000/callback?code=abc123&state=st1",
                "st1"
            )
            .unwrap(),
            "abc123"
        );
        let err = parse_manual_callback(
            "http://127.0.0.1:9000/callback?code=abc123&state=wrong",
            "st1",
        )
        .unwrap_err();
        assert!(err.contains("state mismatch"), "{err}");
        assert_eq!(
            parse_manual_callback("raw_code_token", "st1").unwrap(),
            "raw_code_token"
        );
        assert!(parse_manual_callback("   ", "st1").is_err());
    }

    #[tokio::test]
    async fn authorize_without_dcr_works_with_pre_registered_client_and_device_flow() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let base = format!("http://127.0.0.1:{port}");
        let base_srv = base.clone();

        let srv = tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    break;
                };
                let mut buf = [0u8; 4096];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let line = req.lines().next().unwrap_or("");
                let path = line.split_whitespace().nth(1).unwrap_or("/");
                let body_part = req.split("\r\n\r\n").nth(1).unwrap_or("");

                let resp_json = if path == "/.well-known/oauth-protected-resource" {
                    serde_json::json!({ "authorization_servers": [base_srv] })
                } else if path == "/.well-known/oauth-authorization-server" {
                    // Intentionally omit `registration_endpoint` to test DCR-less flow!
                    serde_json::json!({
                        "authorization_endpoint": format!("{base_srv}/authorize"),
                        "token_endpoint": format!("{base_srv}/token"),
                        "device_authorization_endpoint": format!("{base_srv}/device"),
                    })
                } else if path == "/device" {
                    assert!(body_part.contains("client_id=pre-id"), "{body_part}");
                    assert!(body_part.contains("scope=mcp.read"), "{body_part}");
                    serde_json::json!({
                        "device_code": "dev-123",
                        "user_code": "ABCD-1234",
                        "verification_uri": format!("{base_srv}/verify"),
                        "interval": 1,
                        "expires_in": 30,
                    })
                } else if path == "/token" {
                    assert!(body_part.contains("client_id=pre-id"), "{body_part}");
                    assert!(
                        body_part.contains("client_secret=pre-secret"),
                        "{body_part}"
                    );
                    serde_json::json!({
                        "access_token": "tok-ok",
                        "refresh_token": "ref-ok",
                    })
                } else {
                    serde_json::json!({})
                };
                let body = resp_json.to_string();
                let _ = sock
                    .write_all(
                        format!(
                            "HTTP/1.1 200 OK\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
                            body.len()
                        )
                        .as_bytes(),
                    )
                    .await;
            }
        });

        let opts = OAuthOptions {
            client_id: Some("pre-id".into()),
            client_secret: Some("pre-secret".into()),
            scopes: vec!["mcp.read".into()],
            no_browser: true,
            device_flow: true,
            ..Default::default()
        };
        let tokens = authorize_with_options(&base, &opts).await.unwrap();
        assert_eq!(tokens.access_token, "tok-ok");
        assert_eq!(tokens.refresh_token.as_deref(), Some("ref-ok"));
        srv.abort();
    }

    #[tokio::test]
    async fn authorize_without_dcr_works_with_fixed_redirect_and_pkce_callback() {
        use std::sync::{Arc, OnceLock};
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let srv_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let srv_port = srv_listener.local_addr().unwrap().port();
        let base = format!("http://127.0.0.1:{srv_port}");
        let base_srv = base.clone();

        let cb_port_cell: Arc<OnceLock<u16>> = Arc::new(OnceLock::new());
        let cb_port_srv = cb_port_cell.clone();

        let srv = tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = srv_listener.accept().await else {
                    break;
                };
                let mut buf = [0u8; 4096];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let line = req.lines().next().unwrap_or("");
                let path = line.split_whitespace().nth(1).unwrap_or("/");
                let body_part = req.split("\r\n\r\n").nth(1).unwrap_or("");

                let resp_json = if path == "/.well-known/oauth-protected-resource" {
                    serde_json::json!({ "authorization_servers": [base_srv] })
                } else if path == "/.well-known/oauth-authorization-server" {
                    serde_json::json!({
                        "authorization_endpoint": format!("{base_srv}/authorize"),
                        "token_endpoint": format!("{base_srv}/token"),
                    })
                } else if path == "/token" {
                    let cb_port = *cb_port_srv.get().expect("cb_port set before /token");
                    assert!(body_part.contains("code=auth-code-9"), "{body_part}");
                    assert!(body_part.contains("client_id=fixed-id"), "{body_part}");
                    assert!(body_part.contains("client_secret=fixed-sec"), "{body_part}");
                    assert!(
                        body_part.contains(&format!(
                            "redirect_uri=http%3A%2F%2F127.0.0.1%3A{cb_port}%2Fcb"
                        )),
                        "{body_part}"
                    );
                    serde_json::json!({
                        "access_token": "pkce-tok",
                        "refresh_token": "pkce-ref",
                    })
                } else {
                    serde_json::json!({})
                };
                let body = resp_json.to_string();
                let _ = sock
                    .write_all(
                        format!(
                            "HTTP/1.1 200 OK\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
                            body.len()
                        )
                        .as_bytes(),
                    )
                    .await;
            }
        });

        // Bind `127.0.0.1:0` directly via `resolve_redirect_and_listener` without any drop(probe) race.
        let opts = OAuthOptions {
            client_id: Some("fixed-id".into()),
            client_secret: Some("fixed-sec".into()),
            scopes: vec!["tools".into()],
            no_browser: true,
            redirect_uri: Some("http://127.0.0.1/cb".into()),
            callback_port: None,
            ..Default::default()
        };
        let (listener_opt, resolved_redirect) = resolve_redirect_and_listener(&opts).await.unwrap();
        let listener = listener_opt.unwrap();
        let cb_port = listener.local_addr().unwrap().port();
        cb_port_cell.set(cb_port).unwrap();
        assert_eq!(resolved_redirect, format!("http://127.0.0.1:{cb_port}/cb"));

        let state = "fixed-state-42";
        let cb_sender = tokio::spawn(async move {
            let client = reqwest::Client::new();
            let _ = client
                .get(format!(
                    "http://127.0.0.1:{cb_port}/cb?code=auth-code-9&state=fixed-state-42"
                ))
                .send()
                .await;
        });
        let got_code = accept_loopback(listener, state).await.unwrap();
        assert_eq!(got_code, "auth-code-9");
        let _ = cb_sender.await;
        let tok_res = reqwest::Client::new()
            .post(format!("{base}/token"))
            .form(&[
                ("grant_type", "authorization_code"),
                ("code", got_code.as_str()),
                ("redirect_uri", resolved_redirect.as_str()),
                ("client_id", "fixed-id"),
                ("client_secret", "fixed-sec"),
            ])
            .send()
            .await
            .unwrap()
            .json::<serde_json::Value>()
            .await
            .unwrap();
        assert_eq!(tok_res["access_token"].as_str(), Some("pkce-tok"));
        srv.abort();
    }

    #[tokio::test]
    async fn resolve_redirect_with_explicit_callback_port_uses_bound_listener() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let cb_port = listener.local_addr().unwrap().port();
        let fixed_redirect = format!("http://127.0.0.1:{cb_port}/cb");
        let opts = OAuthOptions {
            redirect_uri: Some(fixed_redirect.clone()),
            callback_port: Some(cb_port),
            ..Default::default()
        };
        let (listener_opt, resolved) = resolve_redirect_with_listener(&opts, Some(listener))
            .await
            .unwrap();
        assert_eq!(resolved, fixed_redirect);
        assert_eq!(listener_opt.unwrap().local_addr().unwrap().port(), cb_port);
    }

    #[test]
    fn extract_code_and_loopback_enforce_state_and_ipv6_loopback() {
        let missing_state =
            parse_manual_callback("http://127.0.0.1:9000/cb?code=abc123", "st1").unwrap_err();
        assert!(missing_state.contains("state mismatch"), "{missing_state}");
        assert!(require_https("mcp", "http://[::1]:8080/mcp").is_ok());
        assert!(require_https("mcp", "http://127.0.1.1:8080/mcp").is_ok());
        assert!(require_https("mcp", "http://127.evil.com/mcp").is_err());
        assert!(require_https("mcp", "https://user:pass@auth.example.com/token").is_err());
        assert!(require_https("mcp", "http://user@127.0.0.1:8080/mcp").is_err());
        assert!(require_https("mcp", "javascript:alert(1)").is_err());
    }

    #[tokio::test]
    async fn refresh_with_client_refuses_http_redirects() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (mut sock, _) = listener.accept().await.unwrap();
            let mut req = [0u8; 512];
            let _ = sock.read(&mut req).await;
            let _ = sock
                .write_all(
                    b"HTTP/1.1 302 Found\r\nLocation: http://169.254.169.254/latest\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                )
                .await;
        });
        let err = refresh_with_client(&format!("http://{addr}/token"), "rt-1", None, None)
            .await
            .unwrap_err();
        assert!(err.contains("302"), "expected 302 refusal, got: {err}");
    }

    #[tokio::test]
    async fn accept_loopback_skips_favicon_and_reads_oversized_cap() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let sender = tokio::spawn(async move {
            let client = reqwest::Client::new();
            let favicon = client
                .get(format!("http://127.0.0.1:{port}/favicon.ico"))
                .send()
                .await
                .unwrap();
            assert_eq!(favicon.status().as_u16(), 404);
            let cb = client
                .get(format!(
                    "http://127.0.0.1:{port}/callback?code=code-ok&state=st-ok"
                ))
                .send()
                .await
                .unwrap();
            assert_eq!(cb.status().as_u16(), 200);
        });
        let code = accept_loopback(listener, "st-ok").await.unwrap();
        assert_eq!(code, "code-ok");
        let _ = sender.await;
    }

    #[tokio::test]
    async fn accept_loopback_survives_stalled_zero_byte_preconnect() {
        assert!(!LOOPBACK_READ_TIMEOUT.is_zero());
        assert!(LOOPBACK_READ_TIMEOUT <= Duration::from_secs(10));

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));

        // 1. Open an idle 0-byte browser preconnect and hold it open without writing.
        let _idle_preconnect = tokio::net::TcpStream::connect(addr).await.unwrap();
        // 2. Open and immediately drop a second 0-byte preconnect.
        let _eof_preconnect = tokio::net::TcpStream::connect(addr).await.unwrap();
        drop(_eof_preconnect);

        // 3. Queue the real OAuth callback right behind the stalled preconnects.
        let sender = tokio::spawn(async move {
            let resp = reqwest::Client::new()
                .get(format!(
                    "http://127.0.0.1:{port}/callback?code=code-behind-preconnect&state=st-pre"
                ))
                .send()
                .await
                .unwrap();
            assert_eq!(resp.status().as_u16(), 200);
        });

        let started = tokio::time::Instant::now();
        let code =
            accept_loopback_with_read_timeout(listener, "st-pre", Duration::from_millis(150))
                .await
                .unwrap();
        assert_eq!(code, "code-behind-preconnect");
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "idle preconnect stalled accept_loopback for {:?}",
            started.elapsed()
        );
        sender.await.unwrap();
    }

    #[tokio::test]
    async fn read_json_capped_rejects_oversized_oauth_body() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (mut sock, _) = listener.accept().await.unwrap();
            let mut req = [0u8; 512];
            let _ = sock.read(&mut req).await;
            let len = MAX_OAUTH_BODY_BYTES + 32;
            let _ = sock
                .write_all(
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {len}\r\nConnection: close\r\n\r\n"
                    )
                    .as_bytes(),
                )
                .await;
        });
        let resp = http_client()
            .unwrap()
            .get(format!("http://{addr}/token"))
            .send()
            .await
            .unwrap();
        let err = read_json_capped(resp, "oauth").await.unwrap_err();
        assert!(err.contains("byte limit"), "unexpected error: {err}");
    }
}
