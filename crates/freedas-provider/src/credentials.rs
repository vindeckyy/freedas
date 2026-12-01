//! Provider credential storage: env first, then a 0600 JSON file.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const MAX_CREDENTIALS_BYTES: usize = 4 * 1024 * 1024;
const MAX_CRED_RESPONSE_BYTES: usize = 4 * 1024 * 1024;

pub fn credentials_path(data_dir: &Path) -> PathBuf {
    data_dir.join("credentials.json")
}

/// Read the credential file. Missing is empty; a corrupt, oversized, or symlinked
/// file is an error so callers do not silently replace or dereference it.
pub fn load(data_dir: &Path) -> std::io::Result<BTreeMap<String, String>> {
    let path = credentials_path(data_dir);
    // The file holds every provider key: a mode that lets other users read
    // it is repaired on the way in, not only on the way out.
    repair_mode(&path);
    match freedas_core::read_capped_utf8(&path, MAX_CREDENTIALS_BYTES, true) {
        Ok(text) => serde_json::from_str(&text).map_err(|e| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("{}: {e}", path.display()),
            )
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(e) => Err(e),
    }
}

/// Make the credential file private again. A file that another user can read
/// is a leak; the write path already hardens it, so the read path must too.
#[cfg(unix)]
pub(crate) fn repair_mode(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return;
    };
    if meta.file_type().is_symlink() || !meta.is_file() {
        return;
    }
    if meta.permissions().mode() & 0o077 != 0 {
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
}

#[cfg(not(unix))]
pub(crate) fn repair_mode(_path: &Path) {}

/// Same atomic 0600 write for a caller-chosen file (oauth.json and friends).
pub fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    freedas_core::write_atomic_0600(path, text.as_bytes())
}

fn write_all(data_dir: &Path, all: &BTreeMap<String, String>) -> std::io::Result<()> {
    let path = credentials_path(data_dir);
    let text = serde_json::to_string_pretty(all).map_err(std::io::Error::other)?;
    freedas_core::write_atomic_0600(&path, text.as_bytes())
}

pub fn store(data_dir: &Path, provider: &str, api_key: &str) -> std::io::Result<()> {
    update(data_dir, |all| {
        all.insert(provider.to_string(), api_key.to_string());
    })
}

pub fn remove(data_dir: &Path, provider: &str) -> std::io::Result<()> {
    update(data_dir, |all| {
        all.remove(provider);
    })
}

/// Read, change, and write the credential map under a lock. Two stores that
/// run at the same time must not lose each other's key: the read-modify-
/// write is the whole file, so it needs to be one critical section.
fn update(
    data_dir: &Path,
    change: impl FnOnce(&mut BTreeMap<String, String>),
) -> std::io::Result<()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = load(data_dir)?;
    change(&mut all);
    write_all(data_dir, &all)
}

/// Normalize legacy or alternate provider IDs to their canonical ID.
pub fn normalize_provider_id(provider: &str) -> &str {
    match provider {
        "lm-studio" => "lmstudio",
        "gemini" => "google",
        "google-antigravity" | "agy" => "antigravity",
        "openai-codex-device" => "openai-codex",
        other => other,
    }
}

fn legacy_provider_aliases(canonical: &str) -> &'static [&'static str] {
    match canonical {
        "lmstudio" => &["lm-studio"],
        "google" => &["gemini"],
        "antigravity" => &["google-antigravity", "agy"],
        "openai-codex" => &["openai-codex-device"],
        _ => &[],
    }
}

/// Format a safe masked preview of an API key or token (e.g. `sk-***1234`).
pub fn masked_key_preview(secret: &str) -> String {
    let trimmed = secret.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = trimmed.chars().collect();
    let len = chars.len();
    if len <= 8 {
        return "***".to_string();
    }
    let suffix: String = chars[len - 4..].iter().collect();
    if len <= 10 {
        return format!("***{suffix}");
    }
    // Prefer keeping a recognizable prefix such as `sk-`, `sk-proj-`, `sk-ant-`, or `ghp_`
    // while keeping at least 4 middle characters hidden.
    let max_prefix = 8.min(len - 8);
    let sep_end = chars[..max_prefix]
        .iter()
        .rposition(|&c| c == '-' || c == '_')
        .map(|idx| idx + 1)
        .filter(|&end| end >= 2);
    let prefix_len = sep_end.unwrap_or(3);
    let prefix: String = chars[..prefix_len].iter().collect();
    format!("{prefix}***{suffix}")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveKeyOutcome {
    pub provider: String,
    pub masked_preview: String,
}

/// Validate, normalize, and atomically store an API key (`0600` mode).
/// Strips an optional leading `"Bearer "` prefix and normalizes aliases such as
/// `lm-studio` -> `lmstudio` and `gemini` -> `google`.
pub fn save_api_key(
    data_dir: &Path,
    provider: &str,
    raw_key: &str,
) -> Result<SaveKeyOutcome, String> {
    let canonical = normalize_provider_id(provider.trim()).to_string();
    if canonical.is_empty() {
        return Err("provider name cannot be empty".into());
    }
    if canonical == crate::antigravity::PROVIDER_ID {
        return Err(
            "antigravity uses official `agy acp --login` Google OAuth and does not accept API keys; run `freedas login antigravity` (or use provider `google` with GEMINI_API_KEY)"
                .into(),
        );
    }
    let mut trimmed = raw_key.trim();
    if trimmed.len() >= 7
        && trimmed[..6].eq_ignore_ascii_case("bearer")
        && trimmed.as_bytes()[6].is_ascii_whitespace()
    {
        trimmed = trimmed[7..].trim();
    }
    if trimmed.is_empty() {
        let envs = env_var_names(&canonical);
        let hint = envs
            .first()
            .map(String::as_str)
            .unwrap_or("the provider API key env var");
        return Err(format!(
            "API key for {canonical} is empty; pass a key on stdin or set {hint}"
        ));
    }
    store(data_dir, &canonical, trimmed)
        .map_err(|e| format!("failed to store credential for {canonical}: {e}"))?;
    Ok(SaveKeyOutcome {
        provider: canonical,
        masked_preview: masked_key_preview(trimmed),
    })
}

/// Read an API key from a reader (e.g. piped stdin) and persist it atomically (`0600`).
pub fn save_api_key_from_reader(
    data_dir: &Path,
    provider: &str,
    reader: &mut impl std::io::Read,
) -> Result<SaveKeyOutcome, String> {
    const MAX_KEY_BYTES: u64 = 16 * 1024;
    let mut buf = String::new();
    use std::io::Read;
    reader
        .take(MAX_KEY_BYTES + 1)
        .read_to_string(&mut buf)
        .map_err(|e| format!("failed to read API key from input: {e}"))?;
    if buf.len() as u64 > MAX_KEY_BYTES {
        return Err("API key input exceeds 16 KiB limit".into());
    }
    save_api_key(data_dir, provider, &buf)
}

/// Environment variable names checked for `provider` (highest priority first).
pub fn env_var_names(provider: &str) -> Vec<String> {
    let canonical = normalize_provider_id(provider);
    let derived = format!(
        "{}_API_KEY",
        canonical.to_uppercase().replace(['-', '.'], "_")
    );
    match canonical {
        "antigravity" => Vec::new(),
        "google" => vec!["GEMINI_API_KEY".to_string(), "GOOGLE_API_KEY".to_string()],
        // models.dev canonical name first, freedas convention second.
        "meta" => vec!["META_MODEL_API_KEY".to_string(), "META_API_KEY".to_string()],
        "anthropic" => vec![
            "ANTHROPIC_API_KEY".to_string(),
            "ANTHROPIC_OAUTH_TOKEN".to_string(),
        ],
        "openai" | "openai-responses" => vec!["OPENAI_API_KEY".to_string()],
        "openai-codex" => vec!["OPENAI_CODEX_API_KEY".to_string()],
        "opencode-go" => vec![
            "OPENCODE_GO_API_KEY".to_string(),
            "OPENCODE_API_KEY".to_string(),
        ],
        "opencode-zen" => vec![
            "OPENCODE_ZEN_API_KEY".to_string(),
            "OPENCODE_API_KEY".to_string(),
        ],
        "lmstudio" => vec![
            "LMSTUDIO_API_KEY".to_string(),
            "LM_STUDIO_API_KEY".to_string(),
        ],
        "charm-hyper" => vec![
            "CHARM_HYPER_API_KEY".to_string(),
            "HYPER_API_KEY".to_string(),
        ],
        "commandcode" => vec![
            "COMMAND_CODE_API_KEY".to_string(),
            "COMMANDCODE_API_KEY".to_string(),
        ],
        "huggingface" => vec![
            "HUGGINGFACE_HUB_TOKEN".to_string(),
            "HF_TOKEN".to_string(),
            "HUGGINGFACE_API_KEY".to_string(),
        ],
        "cloudflare-workers-ai" => vec![
            "CLOUDFLARE_API_TOKEN".to_string(),
            "CLOUDFLARE_AUTH_TOKEN".to_string(),
        ],
        "scaleway" => vec!["SCW_SECRET_KEY".to_string(), "SCALEWAY_API_KEY".to_string()],
        "xai-oauth" => vec!["XAI_OAUTH_TOKEN".to_string(), "XAI_API_KEY".to_string()],
        "gitlab-duo" | "gitlab-duo-agent" => {
            vec!["GITLAB_TOKEN".to_string(), "GITLAB_OAUTH_TOKEN".to_string()]
        }
        _ => vec![derived],
    }
}

/// First non-empty environment API key for `provider`, returning `(var_name, value)`.
pub fn env_api_key_for(provider: &str) -> Option<(String, String)> {
    for name in env_var_names(provider) {
        if let Ok(value) = std::env::var(&name) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return Some((name, trimmed.to_string()));
            }
        }
    }
    None
}

/// Look up an API key for `provider` from ambient env vars first, then from a
/// pre-loaded `credentials.json` map (checking canonical id and legacy aliases).
pub fn api_key_from_map(all: &BTreeMap<String, String>, provider: &str) -> Option<String> {
    let canonical = normalize_provider_id(provider);
    if canonical == crate::antigravity::PROVIDER_ID {
        return None;
    }
    if let Some((_, value)) = env_api_key_for(provider) {
        return Some(value);
    }
    for key_name in std::iter::once(provider)
        .chain(std::iter::once(canonical))
        .chain(legacy_provider_aliases(canonical).iter().copied())
    {
        if let Some(val) = all
            .get(key_name)
            .map(|k| k.trim().to_string())
            .filter(|k| !k.is_empty())
        {
            return Some(val);
        }
    }
    None
}

pub fn api_key_for(data_dir: &Path, provider: &str) -> Option<String> {
    if let Some((_, value)) = env_api_key_for(provider) {
        return Some(value);
    }
    match load(data_dir) {
        Ok(all) => api_key_from_map(&all, provider),
        Err(e) => {
            eprintln!(
                "warning: corrupt credentials file {}: {e}",
                data_dir.display()
            );
            None
        }
    }
}

/// Refresh a stored OAuth access token when a refresh token and token endpoint
/// are stored (`<provider>-refresh`, `<provider>-token-url` in
/// `credentials.json`). OAuth grants in `oauth.json` use
/// `oauth::refresh_credential` instead; this helper is OAuth-only legacy path
/// for providers that persist a refresh token + token URL as plain keys.
/// Returns `None` when the provider has no refresh path, so the caller asks
/// for a re-login.
pub(crate) async fn read_bytes_capped(
    mut resp: reqwest::Response,
    what: &str,
) -> Result<Vec<u8>, String> {
    if resp
        .content_length()
        .is_some_and(|len| len > MAX_CRED_RESPONSE_BYTES as u64)
    {
        return Err(format!("{what} exceeds {MAX_CRED_RESPONSE_BYTES} bytes"));
    }
    let mut out = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|e| format!("{what}: {e}"))? {
        if out.len().saturating_add(chunk.len()) > MAX_CRED_RESPONSE_BYTES {
            return Err(format!("{what} exceeds {MAX_CRED_RESPONSE_BYTES} bytes"));
        }
        out.extend_from_slice(&chunk);
    }
    Ok(out)
}

pub(crate) async fn read_text_capped(
    resp: reqwest::Response,
    what: &str,
) -> Result<String, String> {
    let bytes = read_bytes_capped(resp, what).await?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

pub(crate) async fn read_json_capped(
    resp: reqwest::Response,
    what: &str,
) -> Result<serde_json::Value, String> {
    let bytes = read_bytes_capped(resp, what).await?;
    serde_json::from_slice(&bytes).map_err(|e| format!("{what}: {e}"))
}

pub async fn refresh_stored(data_dir: &Path, provider: &str) -> Option<String> {
    let all = load(data_dir).ok()?;
    let refresh = all
        .get(&format!("{provider}-refresh"))
        .filter(|token| !token.is_empty())?;
    let url = all
        .get(&format!("{provider}-token-url"))
        .filter(|url| !url.is_empty())?;
    if !crate::strict_endpoint_url_ok(url) {
        eprintln!(
            "warning: stored token URL for {provider} is not https/loopback; skipping refresh"
        );
        return None;
    }
    let resp = crate::http_client()
        .post(url)
        .form(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh.as_str()),
        ])
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let body = read_json_capped(resp, "refresh token").await.ok()?;
    let token = body["access_token"].as_str().filter(|t| !t.is_empty())?;
    if let Some(new_refresh) = body["refresh_token"].as_str().filter(|t| !t.is_empty()) {
        let _ = store(data_dir, &format!("{provider}-refresh"), new_refresh);
    }
    store(data_dir, provider, token).ok()?;
    Some(token.to_string())
}

/// Cache the selected workspace's settings so config loads can merge them
/// without a network call.
pub fn cache_org_settings(
    paths: &freedas_core::paths::Paths,
    workspaces: &serde_json::Value,
    slug: &str,
) -> std::io::Result<()> {
    let settings = workspaces
        .as_array()
        .and_then(|rows| rows.iter().find(|w| w["slug"].as_str() == Some(slug)))
        .and_then(|w| w.get("settings"))
        .cloned()
        .unwrap_or_else(|| serde_json::json!({}));
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let wrapped = serde_json::json!({
        "fetched_at": now_ms,
        "ttl_secs": 3600,
        "settings": settings,
    });
    std::fs::create_dir_all(&paths.cache_dir)?;
    write_private(
        &paths.cache_dir.join("org-settings.json"),
        &serde_json::to_string_pretty(&wrapped)?,
    )
}

/// Result of an approved device-flow login.
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceLogin {
    pub token: String,
    pub workspace_slug: Option<String>,
    pub workspace_id: Option<String>,
}

/// One `/device/token` poll outcome.
#[derive(Debug, PartialEq)]
pub enum DevicePoll {
    Pending,
    /// RFC 8628 `slow_down`: add 5 seconds before polling again.
    SlowDown,
    Approved(DeviceLogin),
    Expired,
    /// Terminal: the server will not approve this device code.
    Failed(String),
}

/// Map a `/device/token` response to a poll outcome.
pub fn parse_token_response(status: u16, body: &serde_json::Value) -> DevicePoll {
    if status == 410 {
        return DevicePoll::Expired;
    }
    if (200..300).contains(&status) {
        return match body["token"].as_str().filter(|t| !t.is_empty()) {
            Some(token) => DevicePoll::Approved(DeviceLogin {
                token: token.to_string(),
                workspace_id: body["workspaceID"].as_str().map(str::to_string),
                workspace_slug: body["workspaceSlug"].as_str().map(str::to_string),
            }),
            None => DevicePoll::Pending,
        };
    }
    let error = body["error"].as_str().unwrap_or_default();
    if error.contains("expired") {
        return DevicePoll::Expired;
    }
    match error {
        "authorization_pending" => DevicePoll::Pending,
        "slow_down" => DevicePoll::SlowDown,
        "access_denied"
        | "invalid_grant"
        | "invalid_client"
        | "invalid_device_code"
        | "unauthorized_client"
        | "unsupported_grant_type" => DevicePoll::Failed(error.to_string()),
        // Server errors and rate limits are transient; anything else is terminal.
        _ if status == 429 || status >= 500 => DevicePoll::Pending,
        _ if error.is_empty() => DevicePoll::Failed(format!("HTTP {status}")),
        _ => DevicePoll::Failed(error.to_string()),
    }
}

pub(crate) fn open_browser(url: &str) {
    if !crate::strict_endpoint_url_ok(url) {
        return;
    }
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    std::process::Command::new(opener)
        .arg(url)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok();
}

/// RFC 8628 device-code login against the control plane. Prints the approval
/// URL and code, then polls until approved or expired (10 minute cap).
/// Single resolution order with [`control_base`]: `FREEDAS_CONTROL_URL`, then
/// the legacy `FREEDAS_API_URL`, then the passed-in URL (stored `control_url`),
/// so the ceremony and later token use agree on the host.
fn effective_control_base(explicit: &str, data_dir: &Path) -> String {
    for var in ["FREEDAS_CONTROL_URL", "FREEDAS_API_URL"] {
        if let Ok(url) = std::env::var(var) {
            let url = url.trim().to_string();
            if !url.is_empty() {
                if !crate::strict_endpoint_url_ok(&url) {
                    eprintln!("warning: {var} is not https/loopback; ignoring");
                    continue;
                }
                if !explicit.trim().is_empty() && explicit.trim() != url {
                    eprintln!("warning: {var} overrides configured control URL");
                }
                return url;
            }
        }
    }
    let trimmed = explicit.trim();
    if !trimmed.is_empty() {
        if crate::strict_endpoint_url_ok(trimmed) {
            return trimmed.to_string();
        }
        eprintln!("warning: configured control URL is not https/loopback; using default");
    }
    control_base(data_dir)
}

/// The approved device token must belong to a workspace the user is actually
/// a member of. A mismatched slug/id means the approval was for the wrong
/// workspace (or a forged token response) and must not be stored.
async fn verify_device_workspace(base: &str, login: &DeviceLogin) -> Result<(), String> {
    if login.workspace_slug.is_none() && login.workspace_id.is_none() {
        return Ok(());
    }
    let client = crate::http_client();
    let url = format!("{}/workspaces", base.trim_end_matches('/'));
    let resp = client
        .get(&url)
        .bearer_auth(&login.token)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!(
            "device login workspace verification failed: {}",
            resp.status()
        ));
    }
    let body = read_json_capped(resp, "device workspace verification").await?;
    let rows: Vec<serde_json::Value> = match &body {
        serde_json::Value::Array(rows) => rows.clone(),
        serde_json::Value::Object(map) => map
            .get("workspaces")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    let ok = rows.iter().any(|w| {
        let id_ok = match (&login.workspace_id, w.get("id").and_then(|v| v.as_str())) {
            (Some(exp), Some(act)) => exp == act,
            (None, _) => true,
            (Some(_), None) => false,
        };
        let slug_ok = match (
            &login.workspace_slug,
            w.get("slug").and_then(|v| v.as_str()),
        ) {
            (Some(exp), Some(act)) => exp == act,
            (None, _) => true,
            (Some(_), None) => false,
        };
        id_ok && slug_ok
    });
    if ok {
        Ok(())
    } else {
        Err(
            "device login workspace mismatch: token workspace is not in your membership list"
                .into(),
        )
    }
}

pub async fn device_login(control_url: &str, data_dir: &Path) -> Result<DeviceLogin, String> {
    let resolved = effective_control_base(control_url, data_dir);
    let base = resolved.trim_end_matches('/');
    let client = crate::http_client();
    let resp = client
        .post(format!("{base}/device/code"))
        .json(&serde_json::json!({}))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| format!("device/code: {e}"))?;
    let code = read_json_capped(resp, "device/code").await?;

    let device_code = code["deviceCode"]
        .as_str()
        .filter(|c| !c.is_empty())
        .ok_or("device/code: missing deviceCode")?
        .to_string();
    let user_code = code["userCode"].as_str().unwrap_or_default().to_string();
    let raw_uri = code["verificationUriComplete"]
        .as_str()
        .or_else(|| code["verificationUri"].as_str())
        .unwrap_or(base);
    if !crate::strict_endpoint_url_ok(raw_uri) {
        return Err(format!("device/code: unsafe verification URL {raw_uri}"));
    }
    let uri = raw_uri.to_string();
    let mut interval = code["interval"].as_u64().filter(|v| *v > 0).unwrap_or(5);
    let expires_in = code["expiresIn"]
        .as_u64()
        .filter(|v| *v > 0)
        .unwrap_or(600)
        .min(600);

    let expires_mins = expires_in.div_ceil(60).max(1);
    println!("Open {uri}");
    println!("Code: {user_code}");
    println!(
        "Only approve this code ({user_code}) on the verification page; it expires in ~{expires_mins} min. Do not approve a different code."
    );
    open_browser(&uri);

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(expires_in);
    loop {
        if std::time::Instant::now() >= deadline {
            return Err("device code expired".into());
        }
        let poll = client
            .post(format!("{base}/device/token"))
            .json(&serde_json::json!({ "deviceCode": device_code }))
            .send()
            .await;
        if let Ok(resp) = poll {
            let status = resp.status().as_u16();
            let body = read_json_capped(resp, "device/token")
                .await
                .unwrap_or_default();
            match parse_token_response(status, &body) {
                DevicePoll::Approved(login) => {
                    verify_device_workspace(base, &login).await?;
                    store(data_dir, "control", &login.token).map_err(|e| e.to_string())?;
                    // The gateway takes the same credential.
                    store(data_dir, "freedas", &login.token).map_err(|e| e.to_string())?;
                    return Ok(login);
                }
                DevicePoll::Expired => return Err("device code expired".into()),
                DevicePoll::Failed(error) => return Err(format!("device login failed: {error}")),
                DevicePoll::SlowDown => interval = (interval + 5).min(60),
                DevicePoll::Pending => {}
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(interval)).await;
    }
}

/// Base URL of the self-hosted control plane, one resolution order for every
/// caller: `FREEDAS_CONTROL_URL`, the legacy `FREEDAS_API_URL`, the
/// `control_url` stored at login, then the default port.
pub fn control_base(data_dir: &Path) -> String {
    for var in ["FREEDAS_CONTROL_URL", "FREEDAS_API_URL"] {
        if let Ok(url) = std::env::var(var) {
            let trimmed = url.trim();
            if !trimmed.is_empty() {
                if crate::strict_endpoint_url_ok(trimmed) {
                    return trimmed.to_string();
                }
                eprintln!("warning: {var} is not https/loopback; ignoring");
            }
        }
    }
    match load(data_dir) {
        Ok(all) => {
            if let Some(url) = all.get("control_url")
                && !url.is_empty()
            {
                if crate::strict_endpoint_url_ok(url) {
                    return url.clone();
                }
                eprintln!("warning: stored control_url is not https/loopback; using default");
            }
        }
        Err(e) => {
            eprintln!(
                "warning: corrupt credentials file {}: {e}",
                data_dir.display()
            );
        }
    }
    "http://127.0.0.1:8080".to_string()
}

async fn control_request(
    client: &reqwest::Client,
    url: &str,
    token: &str,
) -> Result<reqwest::Response, String> {
    client
        .get(url)
        .bearer_auth(token)
        .send()
        .await
        .map_err(|e| e.to_string())
}

/// GET a path on the self-hosted control plane using the stored `control`
/// credential. Shared by the CLI and the TUI.
pub async fn control_get(
    paths: &freedas_core::paths::Paths,
    path: &str,
) -> Result<serde_json::Value, String> {
    let base = control_base(&paths.data_dir);
    let url = format!("{}{}", base.trim_end_matches('/'), path);
    let client = crate::http_client();
    let token = api_key_for(&paths.data_dir, "control")
        .ok_or("not signed in: store a control-plane token first")?;
    let mut resp = control_request(&client, &url, &token).await?;
    // A rejected token is either refreshed (when the credential carries a
    // refresh path) or needs a fresh login.
    if resp.status().as_u16() == 401 {
        match refresh_stored(&paths.data_dir, "control").await {
            Some(refreshed) => resp = control_request(&client, &url, &refreshed).await?,
            None => {
                return Err(
                    "control-plane token rejected: run `freedas login freedas` (or `freedas providers login`) again".into(),
                );
            }
        }
    }
    if !resp.status().is_success() {
        return Err(format!("control plane returned {}", resp.status()));
    }
    read_json_capped(resp, "control plane response").await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn temp_dir() -> PathBuf {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "freedas-cred-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_world_readable_credential_file_is_repaired_on_read() {
        let dir = temp_dir();
        let path = credentials_path(&dir);
        std::fs::write(&path, r#"{"anthropic":"sk-ant"}"#).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        }
        let _ = load(&dir).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600, "the credential file stayed readable by others");
        }
    }

    #[test]
    fn concurrent_stores_keep_every_key() {
        let dir = temp_dir();
        let mut handles = Vec::new();
        for i in 0..8 {
            let dir = dir.clone();
            handles.push(std::thread::spawn(move || {
                store(&dir, &format!("provider{i}"), "key").unwrap();
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
        let all = load(&dir).unwrap();
        for i in 0..8 {
            assert!(
                all.contains_key(&format!("provider{i}")),
                "a concurrent store lost a key: {all:?}"
            );
        }
    }

    #[test]
    fn parses_token_response_statuses() {
        assert_eq!(
            parse_token_response(400, &json!({"error":"authorization_pending"})),
            DevicePoll::Pending
        );
        assert_eq!(
            parse_token_response(400, &json!({"error":"slow_down"})),
            DevicePoll::SlowDown
        );
        assert_eq!(
            parse_token_response(400, &json!({"error":"access_denied"})),
            DevicePoll::Failed("access_denied".into())
        );
        assert_eq!(
            parse_token_response(503, &json!({"error":"unavailable"})),
            DevicePoll::Pending
        );
        assert_eq!(
            parse_token_response(410, &json!({"error":"expired_token"})),
            DevicePoll::Expired
        );
        let approved = parse_token_response(
            200,
            &json!({
                "token":"tok","userID":"usr_1","workspaceID":"ws_1","workspaceSlug":"acme"
            }),
        );
        assert_eq!(
            approved,
            DevicePoll::Approved(DeviceLogin {
                token: "tok".into(),
                workspace_slug: Some("acme".into()),
                workspace_id: Some("ws_1".into()),
            })
        );
    }

    #[test]
    fn loads_missing_file_as_empty() {
        let dir = temp_dir();
        assert!(load(&dir).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn stores_atomically_with_private_mode() {
        let dir = temp_dir();
        store(&dir, "anthropic", "sk-ant").unwrap();
        store(&dir, "openai", "sk-openai").unwrap();
        let loaded = load(&dir).unwrap();
        assert_eq!(loaded.get("anthropic").unwrap(), "sk-ant");
        assert_eq!(loaded.get("openai").unwrap(), "sk-openai");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(credentials_path(&dir))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn refuses_to_overwrite_corrupt_credentials() {
        let dir = temp_dir();
        let path = credentials_path(&dir);
        std::fs::write(&path, "not json").unwrap();
        assert!(load(&dir).is_err());
        assert!(store(&dir, "anthropic", "sk-ant").is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "not json");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn remove_keeps_other_credentials() {
        let dir = temp_dir();
        store(&dir, "anthropic", "sk-ant").unwrap();
        store(&dir, "openai", "sk-openai").unwrap();
        remove(&dir, "anthropic").unwrap();
        let loaded = load(&dir).unwrap();
        assert!(!loaded.contains_key("anthropic"));
        assert_eq!(loaded.get("openai").unwrap(), "sk-openai");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn masks_secret_keys_safely() {
        assert_eq!(masked_key_preview(""), "");
        assert_eq!(masked_key_preview("   "), "");
        assert_eq!(masked_key_preview("short"), "***");
        assert_eq!(masked_key_preview("12345678"), "***");
        assert_eq!(masked_key_preview("sk-123456"), "***3456");
        assert_eq!(masked_key_preview("sk-abcdefgh1234"), "sk-***1234");
        assert_eq!(
            masked_key_preview("sk-proj-abcdefgh1234"),
            "sk-proj-***1234"
        );
        assert_eq!(masked_key_preview("AIzaSyB12345678901234"), "AIz***1234");
        assert_eq!(masked_key_preview("ghp_1234567890abcdef"), "ghp_***cdef");
    }

    #[test]
    fn saves_piped_api_key_with_alias_normalization_and_bearer_strip() {
        let dir = temp_dir();
        let mut cursor = std::io::Cursor::new(b"  Bearer sk-piped-value-9876\n".as_slice());
        let saved = save_api_key_from_reader(&dir, "lm-studio", &mut cursor).unwrap();
        assert_eq!(saved.provider, "lmstudio");
        assert_eq!(saved.masked_preview, "sk-***9876");
        assert_eq!(
            api_key_for(&dir, "lmstudio").as_deref(),
            Some("sk-piped-value-9876")
        );
        assert_eq!(
            api_key_for(&dir, "lm-studio").as_deref(),
            Some("sk-piped-value-9876")
        );

        let mut empty = std::io::Cursor::new(b"   \n".as_slice());
        assert!(save_api_key_from_reader(&dir, "openai", &mut empty).is_err());

        let too_big = vec![b'a'; 17 * 1024];
        let mut big_cursor = std::io::Cursor::new(too_big.as_slice());
        assert!(save_api_key_from_reader(&dir, "openai", &mut big_cursor).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn load_rejects_symlink_without_chmodding_target() {
        use std::os::unix::fs::PermissionsExt;

        let dir = temp_dir();
        let outside = dir.join("outside.json");
        std::fs::write(&outside, r#"{"openai":"sk-outside"}"#).unwrap();
        std::fs::set_permissions(&outside, std::fs::Permissions::from_mode(0o644)).unwrap();

        let cred_dir = dir.join("creds");
        std::fs::create_dir_all(&cred_dir).unwrap();
        std::os::unix::fs::symlink(&outside, credentials_path(&cred_dir)).unwrap();

        let err = load(&cred_dir).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
        let mode = std::fs::metadata(&outside).unwrap().permissions().mode() & 0o777;
        assert_eq!(
            mode, 0o644,
            "repair_mode must not chmod through a symlink target"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
