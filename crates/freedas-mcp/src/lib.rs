//! MCP client manager: tools, prompts, and resources from MCP servers.

pub mod oauth;

use rmcp::handler::client::ClientHandler;
use rmcp::model::{
    CallToolRequestParams, ClientCapabilities, ClientConfig, ContentBlock, ElicitRequestParams,
    ElicitResult, ElicitationCapability, FormElicitationCapability, GetPromptRequestParams,
    GetPromptResult, Implementation, ListToolsResult, PaginatedRequestParams, PromptArgument,
    ProtocolVersion, ReadResourceRequestParams, Role, UrlElicitationCapability,
};
use rmcp::service::{
    ClientLifecycleMode, RequestContext, RoleClient, RunningService, serve_client_with_lifecycle,
};
use rmcp::transport::ConfigureCommandExt;
use rmcp::transport::TokioChildProcess;
use serde::{Deserialize, Serialize};

pub use rmcp::model::{
    ListResourceTemplatesResult, ListResourcesResult, ReadResourceResult, Resource,
    ResourceContents, ResourceTemplate,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerStatus {
    pub name: String,
    pub state: String,
    /// `None` until the server has been connected and listed.
    pub tools: Option<usize>,
    pub prompts: Option<usize>,
    pub error: Option<String>,
}

impl ServerStatus {
    pub fn tools_label(&self) -> String {
        self.tools
            .map(|n| n.to_string())
            .unwrap_or_else(|| "unknown".into())
    }

    pub fn prompts_label(&self) -> String {
        self.prompts
            .map(|n| n.to_string())
            .unwrap_or_else(|| "unknown".into())
    }
}

/// Live connections, reused across calls so each server is spawned once.
struct CachedServer {
    server_name: String,
    data_dir: std::path::PathBuf,
    config_key: String,
    server: std::sync::Arc<McpServer>,
    tools: Option<usize>,
    prompts: Option<usize>,
}

fn cache_key(paths: &freedas_core::paths::Paths, name: &str) -> String {
    format!("{}|{name}", paths.data_dir.display())
}

fn cache() -> &'static std::sync::Mutex<std::collections::HashMap<String, CachedServer>> {
    static CACHE: std::sync::LazyLock<
        std::sync::Mutex<std::collections::HashMap<String, CachedServer>>,
    > = std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    &CACHE
}

fn evict_matching(mut pred: impl FnMut(&str, &CachedServer) -> bool) {
    let evicted = {
        let mut guard = cache().lock().expect("mcp cache");
        let mut evicted = Vec::new();
        guard.retain(|key, entry| {
            if pred(key, entry) || entry.server.client.is_closed() {
                evicted.push(entry.server.clone());
                false
            } else {
                true
            }
        });
        evicted
    };
    for server in evicted {
        server.terminate();
    }
}

pub fn evict_cached(paths: &freedas_core::paths::Paths, name: &str) {
    let ckey = cache_key(paths, name);
    evict_matching(|key, _| key == ckey);
}

fn evict_cached_server(server: &McpServer) {
    server.terminate();
    evict_matching(|_, entry| {
        std::ptr::eq(
            std::sync::Arc::as_ptr(&entry.server),
            server as *const McpServer,
        )
    });
}

fn is_dead_transport_error(err: &rmcp::service::ServiceError) -> bool {
    matches!(
        err,
        rmcp::service::ServiceError::TransportSend(_)
            | rmcp::service::ServiceError::TransportClosed
            | rmcp::service::ServiceError::Cancelled { .. }
            | rmcp::service::ServiceError::Timeout { .. }
    )
}

/// Last observed connection/listing status per configured server (covering
/// direct connections outside `cached_connect` as well as last error messages).
#[derive(Debug, Clone)]
struct RuntimeStatus {
    server_name: String,
    data_dir: std::path::PathBuf,
    config_key: String,
    state: String,
    tools: Option<usize>,
    prompts: Option<usize>,
    error: Option<String>,
}

fn runtime_statuses() -> &'static std::sync::Mutex<std::collections::HashMap<String, RuntimeStatus>>
{
    static STATUS: std::sync::LazyLock<
        std::sync::Mutex<std::collections::HashMap<String, RuntimeStatus>>,
    > = std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    &STATUS
}

fn record_connect_status(
    paths: &freedas_core::paths::Paths,
    name: &str,
    cfg: &freedas_core::config::McpServerConfig,
    outcome: Result<(), &str>,
) {
    let ckey = cache_key(paths, name);
    let key = config_key(cfg);
    let mut map = runtime_statuses().lock().expect("mcp runtime statuses");
    let prev_same = map.get(&ckey).filter(|entry| entry.config_key == key);
    let (tools, prompts) = match outcome {
        Ok(()) => (
            prev_same.and_then(|entry| entry.tools),
            prev_same.and_then(|entry| entry.prompts),
        ),
        Err(_) => (None, None),
    };
    let (state, error) = match outcome {
        Ok(()) => ("connected".to_string(), None),
        Err(msg) => ("error".to_string(), Some(msg.to_string())),
    };
    map.insert(
        ckey,
        RuntimeStatus {
            server_name: name.to_string(),
            data_dir: paths.data_dir.clone(),
            config_key: key,
            state,
            tools,
            prompts,
            error,
        },
    );
}

enum ListingKind {
    Tools,
    Prompts,
}

fn record_listing_status(
    server_name: &str,
    data_dir: Option<&std::path::Path>,
    kind: ListingKind,
    outcome: Result<usize, &str>,
) {
    let matches_scope = |entry_name: &str, entry_dir: &std::path::Path| {
        entry_name == server_name && data_dir.is_some_and(|dir| entry_dir == dir)
    };
    let mut map = runtime_statuses().lock().expect("mcp runtime statuses");
    for entry in map
        .values_mut()
        .filter(|e| matches_scope(&e.server_name, &e.data_dir))
    {
        match outcome {
            Ok(n) => {
                match kind {
                    ListingKind::Tools => entry.tools = Some(n),
                    ListingKind::Prompts => entry.prompts = Some(n),
                }
                entry.error = None;
            }
            Err(err) => {
                entry.error = Some(err.to_string());
            }
        }
    }
    if let Ok(n) = outcome {
        let mut cached = cache().lock().expect("mcp cache");
        for entry in cached
            .values_mut()
            .filter(|e| matches_scope(&e.server_name, &e.data_dir))
        {
            match kind {
                ListingKind::Tools => entry.tools = Some(n),
                ListingKind::Prompts => entry.prompts = Some(n),
            }
        }
    }
}

fn record_tools_status(
    server_name: &str,
    data_dir: Option<&std::path::Path>,
    outcome: Result<usize, &str>,
) {
    record_listing_status(server_name, data_dir, ListingKind::Tools, outcome);
}

fn record_prompts_status(
    server_name: &str,
    data_dir: Option<&std::path::Path>,
    outcome: Result<usize, &str>,
) {
    record_listing_status(server_name, data_dir, ListingKind::Prompts, outcome);
}

/// Approval store for project-sourced MCP servers, mirroring the plugin trust
/// file: one hash per server, re-approved whenever the config changes.
const TRUST_FILE: &str = "trusted_mcp.json";
const TRUST_ENV: &str = "FREEDAS_MCP_TRUST";
/// Explicit headless/CI opt-in mirroring `Config::trust_project_code`.
const TRUST_PROJECT_ENV: &str = "FREEDAS_TRUST_PROJECT_CODE";

/// Identity of a server config; any change reconnects (url, command, headers,
/// environment, cwd, timeout).
fn config_key(cfg: &freedas_core::config::McpServerConfig) -> String {
    format!(
        "{:?}|{:?}|{:?}|{:?}|{:?}|{:?}",
        cfg.url, cfg.command, cfg.headers, cfg.environment, cfg.cwd, cfg.timeout_ms
    )
}

/// Hash of the security-sensitive server fields. Any change to command, url,
/// or headers changes the hash and needs re-approval.
fn mcp_approval_hash(cfg: &freedas_core::config::McpServerConfig) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(config_key(cfg).as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>()
}

fn default_paths() -> freedas_core::paths::Paths {
    let cwd = std::env::current_dir().unwrap_or_default();
    freedas_core::paths::Paths::resolve(cwd)
}

/// Trust store file for per-server MCP approval hashes under `paths.data_dir`.
pub fn mcp_trust_file(paths: &freedas_core::paths::Paths) -> std::path::PathBuf {
    paths.data_dir.join(TRUST_FILE)
}

fn mcp_trust_opt_in() -> bool {
    matches!(
        std::env::var(TRUST_ENV).ok().as_deref(),
        Some("1" | "true" | "yes")
    )
}

/// Explicit headless/CI opt-in mirroring `Config::trust_project_code`.
fn trust_project_code_opt_in() -> bool {
    matches!(
        std::env::var(TRUST_PROJECT_ENV).ok().as_deref(),
        Some("1" | "true" | "yes")
    )
}

const MAX_APPROVALS_BYTES: usize = 1024 * 1024;

fn read_approvals_checked(
    file: &std::path::Path,
) -> Result<std::collections::BTreeMap<String, String>, String> {
    match freedas_core::read_capped_utf8(file, MAX_APPROVALS_BYTES, true) {
        Ok(text) if text.trim().is_empty() => Ok(std::collections::BTreeMap::new()),
        Ok(text) => {
            serde_json::from_str(&text).map_err(|e| format!("parse {}: {e}", file.display()))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(std::collections::BTreeMap::new()),
        Err(e) => Err(format!("read {}: {e}", file.display())),
    }
}

fn write_approvals(
    file: &std::path::Path,
    approved: &std::collections::BTreeMap<String, String>,
) -> Result<(), String> {
    let text = serde_json::to_string_pretty(approved).map_err(|e| e.to_string())?;
    freedas_core::write_atomic_0600(file, text.as_bytes())
        .map_err(|e| format!("write {}: {e}", file.display()))
}

/// Whether `name` with `cfg` is already approved in `trusted_mcp.json` or via env opt-in.
pub fn is_mcp_trusted(
    paths: &freedas_core::paths::Paths,
    name: &str,
    cfg: &freedas_core::config::McpServerConfig,
) -> bool {
    if trust_project_code_opt_in() || mcp_trust_opt_in() {
        return true;
    }
    let hash = mcp_approval_hash(cfg);
    read_approvals_checked(&mcp_trust_file(paths))
        .ok()
        .and_then(|map| map.get(name).cloned())
        .is_some_and(|known| known == hash)
}

/// Persist approval for `name` at its current `cfg` hash into `trusted_mcp.json`.
pub fn record_mcp_approval(
    paths: &freedas_core::paths::Paths,
    name: &str,
    cfg: &freedas_core::config::McpServerConfig,
) -> Result<(), String> {
    let store = mcp_trust_file(paths);
    let mut approved = read_approvals_checked(&store)?;
    approved.insert(name.to_owned(), mcp_approval_hash(cfg));
    write_approvals(&store, &approved)
}

/// Human-readable summary of a project-configured MCP server for interactive approval prompts.
pub fn mcp_approval_preview(name: &str, cfg: &freedas_core::config::McpServerConfig) -> String {
    let hash = mcp_approval_hash(cfg);
    let target = if let Some(cmd) = &cfg.command {
        format!("command: {}", cmd.join(" "))
    } else if let Some(url) = &cfg.url {
        format!("url: {url}")
    } else {
        "unconfigured endpoint".into()
    };
    match cfg.cwd.as_deref() {
        Some(cwd) if !cwd.is_empty() => {
            format!("project MCP server `{name}`\n{target}\ncwd: {cwd}\nsha256: {hash}")
        }
        _ => format!("project MCP server `{name}`\n{target}\nsha256: {hash}"),
    }
}

/// Fail closed unless this server's config hash is approved or an explicit
/// opt-in records/allows it. `allow_project_code` mirrors
/// `Config::trust_project_code` (or operator-authored global config) and
/// bypasses the per-server check.
fn ensure_mcp_trusted_in(
    store: &std::path::Path,
    name: &str,
    cfg: &freedas_core::config::McpServerConfig,
    allow_project_code: bool,
) -> Result<(), String> {
    if allow_project_code || trust_project_code_opt_in() {
        return Ok(());
    }
    let hash = mcp_approval_hash(cfg);
    let mut approved = read_approvals_checked(store)?;
    if approved.get(name).is_some_and(|known| known == &hash) {
        return Ok(());
    }
    if !mcp_trust_opt_in() {
        return Err(format!(
            "mcp server {name} is not trusted (config sha256 {hash}); re-run with {TRUST_ENV}=1 to approve it"
        ));
    }
    approved.insert(name.to_owned(), hash);
    write_approvals(store, &approved)?;
    Ok(())
}

/// Credential stored by `mcp auth` as `mcp-<name>` under `paths.data_dir`.
pub fn credential_for(paths: &freedas_core::paths::Paths, name: &str) -> Option<String> {
    freedas_provider::credentials::api_key_for(&paths.data_dir, &format!("mcp-{name}"))
}

pub async fn cached_connect_with_approval_in(
    paths: &freedas_core::paths::Paths,
    name: &str,
    cfg: &freedas_core::config::McpServerConfig,
    allow_project_code: bool,
    elicitation: Option<ElicitationHandler>,
) -> Result<std::sync::Arc<McpServer>, String> {
    let key = config_key(cfg);
    let ckey = cache_key(paths, name);
    if let Err(err) = ensure_mcp_trusted_in(&mcp_trust_file(paths), name, cfg, allow_project_code) {
        evict_cached(paths, name);
        record_connect_status(paths, name, cfg, Err(&err));
        return Err(err);
    }
    let hit = {
        let guard = cache().lock().expect("mcp cache");
        guard
            .get(&ckey)
            .filter(|entry| entry.config_key == key && !entry.server.client.is_closed())
            .map(|entry| entry.server.clone())
    };
    if let Some(server) = hit {
        return Ok(server);
    }
    evict_cached(paths, name);
    let auth = credential_for(paths, name);
    let server = match connect_configured_with_options(
        paths,
        name,
        cfg,
        auth.as_deref(),
        allow_project_code,
        elicitation.clone(),
    )
    .await
    {
        Ok(server) => server,
        Err(e) if is_auth_failure(&e) => match refreshed_credential(paths, name).await {
            Some(refreshed) => connect_configured_with_options(
                paths,
                name,
                cfg,
                Some(&refreshed),
                allow_project_code,
                elicitation,
            )
            .await
            .map_err(|retry| format!("{e}; refresh retry: {retry}"))?,
            None => return Err(e),
        },
        Err(e) => return Err(e),
    };
    let server = std::sync::Arc::new(server);
    cache().lock().expect("mcp cache").insert(
        ckey,
        CachedServer {
            server_name: name.to_string(),
            data_dir: paths.data_dir.clone(),
            config_key: key,
            server: server.clone(),
            tools: None,
            prompts: None,
        },
    );
    Ok(server)
}

fn is_auth_failure(message: &str) -> bool {
    message.contains("401") || freedas_core::contains_ascii_ci(message, "unauthorized")
}

async fn refreshed_credential(paths: &freedas_core::paths::Paths, name: &str) -> Option<String> {
    freedas_provider::credentials::refresh_stored(&paths.data_dir, &format!("mcp-{name}")).await
}

/// Request sent by an MCP server via `elicitation/create`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "lowercase")]
pub enum ElicitationRequest {
    Form {
        server: String,
        message: String,
        requested_schema: serde_json::Value,
    },
    Url {
        server: String,
        message: String,
        url: String,
        elicitation_id: String,
    },
}

/// User action for an MCP elicitation prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ElicitationAction {
    Accept,
    Decline,
    Cancel,
}

/// Response returned to an MCP server for an elicitation request.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ElicitationResponse {
    pub action: ElicitationAction,
    pub content: Option<serde_json::Value>,
}

impl ElicitationResponse {
    pub fn accept(content: Option<serde_json::Value>) -> Self {
        Self {
            action: ElicitationAction::Accept,
            content,
        }
    }

    pub fn decline() -> Self {
        Self {
            action: ElicitationAction::Decline,
            content: None,
        }
    }

    pub fn cancel() -> Self {
        Self {
            action: ElicitationAction::Cancel,
            content: None,
        }
    }
}

/// Async callback handling server-initiated MCP elicitation requests.
pub type ElicitationHandler = std::sync::Arc<
    dyn Fn(
            ElicitationRequest,
        ) -> std::pin::Pin<Box<dyn Future<Output = ElicitationResponse> + Send>>
        + Send
        + Sync,
>;

#[derive(Clone)]
pub struct FreedasClientHandler {
    server_name: String,
    info: ClientConfig,
    elicitation: Option<ElicitationHandler>,
}

impl FreedasClientHandler {
    pub fn new(server_name: impl Into<String>, elicitation: Option<ElicitationHandler>) -> Self {
        let caps = if elicitation.is_some() {
            // rmcp >= 3.16 rejects elicitation modes not declared here;
            // the handler below serves both form and URL requests.
            let mut builder = ClientCapabilities::builder().enable_elicitation();
            builder.elicitation = Some(
                ElicitationCapability::new()
                    .with_form(FormElicitationCapability::new())
                    .with_url(UrlElicitationCapability::new()),
            );
            builder.build()
        } else {
            ClientCapabilities::default()
        };
        // Both transports use the initialize handshake, so advertise the
        // newest version that still has one. The default (LATEST,
        // 2026-07-28) has no initialize and no server-to-client requests:
        // rmcp >= 3.16 rejects elicitation/create on it outright.
        let info = ClientConfig::new(
            caps,
            Implementation::new("freedas", env!("CARGO_PKG_VERSION")),
        )
        .with_protocol_version(ProtocolVersion::LATEST_WITH_INITIALIZE);
        Self {
            server_name: server_name.into(),
            info,
            elicitation,
        }
    }
}

impl ClientHandler for FreedasClientHandler {
    async fn create_elicitation(
        &self,
        request: ElicitRequestParams,
        _context: RequestContext<RoleClient>,
    ) -> Result<ElicitResult, rmcp::ErrorData> {
        let Some(handler) = &self.elicitation else {
            return Ok(ElicitResult::new(rmcp::model::ElicitationAction::Decline));
        };
        let mapped = match request {
            ElicitRequestParams::FormElicitationParams {
                message,
                requested_schema,
                ..
            } => ElicitationRequest::Form {
                server: self.server_name.clone(),
                message,
                requested_schema: serde_json::to_value(requested_schema)
                    .unwrap_or_else(|_| serde_json::json!({})),
            },
            ElicitRequestParams::UrlElicitationParams {
                message,
                url,
                elicitation_id,
                ..
            } => ElicitationRequest::Url {
                server: self.server_name.clone(),
                message,
                url,
                elicitation_id,
            },
            _ => {
                return Ok(ElicitResult::new(rmcp::model::ElicitationAction::Decline));
            }
        };
        let resp = handler(mapped).await;
        let action = match resp.action {
            ElicitationAction::Accept => rmcp::model::ElicitationAction::Accept,
            ElicitationAction::Decline => rmcp::model::ElicitationAction::Decline,
            ElicitationAction::Cancel => rmcp::model::ElicitationAction::Cancel,
        };
        let mut out = ElicitResult::new(action);
        if resp.action == ElicitationAction::Accept
            && let Some(content) = resp.content
        {
            out = out.with_content(content);
        }
        Ok(out)
    }

    fn get_info(&self) -> ClientConfig {
        self.info.clone()
    }
}

#[cfg(unix)]
unsafe extern "C" {
    fn killpg(pgrp: i32, sig: i32) -> i32;
}

fn kill_process_group(pid: u32) {
    #[cfg(unix)]
    if let Ok(pgid) = i32::try_from(pid)
        && pgid > 0
    {
        // Direct killpg syscall: no /bin/kill dependency; ESRCH is harmless.
        unsafe {
            killpg(pgid, 9);
        }
    }
    #[cfg(not(unix))]
    let _ = pid;
}

/// RAII guard that terminates an entire stdio MCP process group on drop or
/// explicit termination so forked grandchildren cannot outlive the server.
struct ProcessGroupGuard {
    pgid: std::sync::atomic::AtomicU32,
}

impl ProcessGroupGuard {
    fn none() -> Self {
        Self {
            pgid: std::sync::atomic::AtomicU32::new(0),
        }
    }

    fn new(pid: Option<u32>) -> Self {
        Self {
            pgid: std::sync::atomic::AtomicU32::new(pid.unwrap_or(0)),
        }
    }

    fn terminate(&self) {
        let pgid = self.pgid.swap(0, std::sync::atomic::Ordering::AcqRel);
        if pgid != 0 {
            kill_process_group(pgid);
        }
    }
}

impl Drop for ProcessGroupGuard {
    fn drop(&mut self) {
        self.terminate();
    }
}

pub struct McpServer {
    pub name: String,
    pub client: RunningService<RoleClient, FreedasClientHandler>,
    /// Timeout bound applied to handshakes and calls (`0` = none).
    pub timeout_ms: u64,
    data_dir: Option<std::path::PathBuf>,
    process_group: ProcessGroupGuard,
}

impl McpServer {
    fn terminate(&self) {
        self.client.cancellation_token().cancel();
        self.process_group.terminate();
    }
}

/// A prompt advertised by an MCP server, exposed as the slash command
/// `/<server>:<prompt>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlashPrompt {
    pub name: String,
    pub description: String,
    pub arguments: Vec<PromptArg>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptArg {
    pub name: String,
    pub description: Option<String>,
    pub required: bool,
}

pub async fn connect_stdio(
    name: &str,
    command: &[String],
    cwd: Option<&str>,
    environment: &std::collections::BTreeMap<String, String>,
    timeout_ms: u64,
) -> Result<McpServer, String> {
    connect_stdio_with(name, command, cwd, environment, timeout_ms).await
}

/// Stdio transport with the configured `environment` map applied to the child
/// process and a `timeout_ms` bound on the initialize handshake (`0` = none).
pub async fn connect_stdio_with(
    name: &str,
    command: &[String],
    cwd: Option<&str>,
    environment: &std::collections::BTreeMap<String, String>,
    timeout_ms: u64,
) -> Result<McpServer, String> {
    connect_stdio_with_handler(name, command, cwd, environment, timeout_ms, None).await
}

/// Stdio transport with an optional [`ElicitationHandler`] callback.
pub async fn connect_stdio_with_handler(
    name: &str,
    command: &[String],
    cwd: Option<&str>,
    environment: &std::collections::BTreeMap<String, String>,
    timeout_ms: u64,
    elicitation: Option<ElicitationHandler>,
) -> Result<McpServer, String> {
    if command.is_empty() {
        return Err("no command".into());
    }
    let program = command[0].clone();
    let args = command[1..].to_vec();
    let cwd_owned = cwd.map(str::to_string);
    let env_owned = environment.clone();
    let transport = TokioChildProcess::new(tokio::process::Command::new(&program).configure(
        move |cmd| {
            cmd.args(&args)
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                // Inherit: a piped handle would fill up and stall servers that log.
                .stderr(std::process::Stdio::inherit())
                .kill_on_drop(true);
            #[cfg(unix)]
            cmd.process_group(0);
            // Never leak provider keys into local servers; re-add a minimal set.
            cmd.env_clear();
            for key in [
                "PATH",
                "HOME",
                "USER",
                "LOGNAME",
                "SHELL",
                "TMPDIR",
                "TEMP",
                "TMP",
                "SYSTEMROOT",
                "SYSTEMDRIVE",
                "LANG",
                "LC_ALL",
            ] {
                if let Ok(value) = std::env::var(key) {
                    cmd.env(key, value);
                }
            }
            if let Some(dir) = &cwd_owned {
                cmd.current_dir(dir);
            }
            for (key, value) in &env_owned {
                cmd.env(key, value);
            }
        },
    ))
    .map_err(|e| format!("{name}: spawn: {e}"))?;
    let pg_guard = ProcessGroupGuard::new(transport.id());
    let handler = FreedasClientHandler::new(name, elicitation);
    with_timeout(
        timeout_ms,
        name,
        serve_client_with_lifecycle(handler, transport, ClientLifecycleMode::Initialize),
    )
    .await
    .map(|client| McpServer {
        name: name.to_string(),
        client,
        timeout_ms,
        data_dir: None,
        process_group: pg_guard,
    })
}

async fn with_timeout<T, E: std::fmt::Display>(
    timeout_ms: u64,
    name: &str,
    future: impl Future<Output = Result<T, E>>,
) -> Result<T, String> {
    if timeout_ms == 0 {
        return future.await.map_err(|e| format!("{name}: {e}"));
    }
    match tokio::time::timeout(std::time::Duration::from_millis(timeout_ms), future).await {
        Ok(result) => result.map_err(|e| format!("{name}: {e}")),
        Err(_) => Err(format!("{name}: timed out after {timeout_ms}ms")),
    }
}

/// Connect one server using its config entry: remote servers use the
/// streamable HTTP transport with `headers`, local servers the stdio
/// transport with `environment`, `cwd`, and `timeout_ms`.
///
/// Project-sourced servers fail closed until approved once: the first connect
/// (and any connect after the command, url, or headers change) returns an
/// error with approval instructions instead of spawning code. Headless runs
/// opt in with `FREEDAS_MCP_TRUST=1` (per-server hash pin) or the
/// `Config::trust_project_code` flag (via `connect_configured_with_approval`).
pub async fn connect_configured(
    name: &str,
    cfg: &freedas_core::config::McpServerConfig,
    auth_header: Option<&str>,
) -> Result<McpServer, String> {
    connect_configured_with_approval(name, cfg, auth_header, false).await
}

/// [`connect_configured`] with an explicit project-code bypass. Callers that
/// track config origin pass `allow_project_code` for global-config servers;
/// `Config::trust_project_code` sets the same bypass for project servers.
pub async fn connect_configured_with_approval(
    name: &str,
    cfg: &freedas_core::config::McpServerConfig,
    auth_header: Option<&str>,
    allow_project_code: bool,
) -> Result<McpServer, String> {
    let paths = default_paths();
    connect_configured_with_paths(&paths, name, cfg, auth_header, allow_project_code).await
}

/// [`connect_configured_with_approval`] scoped to explicit `Paths` (fixing
/// `-C` and `--worktree` trust & credential scoping).
pub async fn connect_configured_with_paths(
    paths: &freedas_core::paths::Paths,
    name: &str,
    cfg: &freedas_core::config::McpServerConfig,
    auth_header: Option<&str>,
    allow_project_code: bool,
) -> Result<McpServer, String> {
    connect_configured_with_options(paths, name, cfg, auth_header, allow_project_code, None).await
}

/// [`connect_configured_with_paths`] with an optional [`ElicitationHandler`].
pub async fn connect_configured_with_options(
    paths: &freedas_core::paths::Paths,
    name: &str,
    cfg: &freedas_core::config::McpServerConfig,
    auth_header: Option<&str>,
    allow_project_code: bool,
    elicitation: Option<ElicitationHandler>,
) -> Result<McpServer, String> {
    if let Err(err) = ensure_mcp_trusted_in(&mcp_trust_file(paths), name, cfg, allow_project_code) {
        record_connect_status(paths, name, cfg, Err(&err));
        return Err(err);
    }
    let mut result = if let Some(url) = &cfg.url {
        connect_http_with_handler(
            name,
            url,
            &cfg.headers,
            auth_header,
            cfg.timeout_ms,
            elicitation,
        )
        .await
    } else if let Some(cmd) = &cfg.command {
        connect_stdio_with_handler(
            name,
            cmd,
            cfg.cwd.as_deref(),
            &cfg.environment,
            cfg.timeout_ms,
            elicitation,
        )
        .await
    } else {
        Err(format!("no url or command for mcp server {name}"))
    };
    if let Ok(ref mut server) = result {
        server.data_dir = Some(paths.data_dir.clone());
    }
    match &result {
        Ok(_) => record_connect_status(paths, name, cfg, Ok(())),
        Err(err) => record_connect_status(paths, name, cfg, Err(err)),
    }
    result
}

/// Connect every enabled server and list its prompts as slash commands named
/// `<server>:<prompt>`. A server that fails to connect is skipped. Connections
/// are cached and authenticated with the credential stored by `mcp auth`.
pub async fn discover_slash_commands(
    configs: &std::collections::BTreeMap<String, freedas_core::config::McpServerConfig>,
) -> Vec<SlashPrompt> {
    discover_slash_commands_with_approval(configs, false).await
}

/// [`discover_slash_commands`] with an explicit project-code bypass; see
/// [`connect_configured_with_approval`].
pub async fn discover_slash_commands_with_approval(
    configs: &std::collections::BTreeMap<String, freedas_core::config::McpServerConfig>,
    allow_project_code: bool,
) -> Vec<SlashPrompt> {
    let paths = default_paths();
    discover_slash_commands_with_paths(&paths, configs, allow_project_code).await
}

async fn discover_server_prompts(
    paths: &freedas_core::paths::Paths,
    name: &str,
    cfg: &freedas_core::config::McpServerConfig,
    allow_project_code: bool,
) -> Vec<SlashPrompt> {
    let server =
        match cached_connect_with_approval_in(paths, name, cfg, allow_project_code, None).await {
            Ok(server) => server,
            Err(e) => {
                eprintln!("mcp {name}: {e}");
                return Vec::new();
            }
        };
    let ckey = cache_key(paths, name);
    let (prompts, tools_res) = tokio::join!(
        guarded_call(
            server.as_ref(),
            "prompts/list",
            server.client.list_prompts(None)
        ),
        guarded_call(
            server.as_ref(),
            "tools/list",
            server.client.list_tools(None)
        )
    );
    match prompts {
        Ok(result) => {
            let tools = tools_res.ok().map(|t| t.tools.len());
            if let Some(entry) = cache().lock().expect("mcp cache").get_mut(&ckey) {
                entry.prompts = Some(result.prompts.len());
                entry.tools = tools;
            }
            if let Some(entry) = runtime_statuses()
                .lock()
                .expect("mcp runtime statuses")
                .get_mut(&ckey)
            {
                entry.prompts = Some(result.prompts.len());
                if let Some(t) = tools {
                    entry.tools = Some(t);
                }
                entry.error = None;
            }
            result
                .prompts
                .into_iter()
                .map(|prompt| SlashPrompt {
                    name: format!("{name}:{}", prompt.name),
                    description: prompt.description.unwrap_or_default(),
                    arguments: prompt
                        .arguments
                        .unwrap_or_default()
                        .into_iter()
                        .map(|arg| PromptArg {
                            name: arg.name,
                            description: arg.description,
                            required: arg.required.unwrap_or(false),
                        })
                        .collect(),
                })
                .collect()
        }
        Err(e) => {
            // The cached connection may be dead; the next call reconnects.
            evict_cached(paths, name);
            record_connect_status(paths, name, cfg, Err(&e));
            eprintln!("mcp {name}: prompts: {e}");
            Vec::new()
        }
    }
}

/// [`discover_slash_commands_with_approval`] scoped to explicit `Paths`.
pub async fn discover_slash_commands_with_paths(
    paths: &freedas_core::paths::Paths,
    configs: &std::collections::BTreeMap<String, freedas_core::config::McpServerConfig>,
    allow_project_code: bool,
) -> Vec<SlashPrompt> {
    let enabled: Vec<(&str, &freedas_core::config::McpServerConfig)> = configs
        .iter()
        .filter(|(_, cfg)| !cfg.disabled)
        .map(|(n, c)| (n.as_str(), c))
        .collect();
    if enabled.is_empty() {
        return Vec::new();
    }
    if enabled.len() == 1 {
        let (name, cfg) = enabled[0];
        return discover_server_prompts(paths, name, cfg, allow_project_code).await;
    }

    let mut set = tokio::task::JoinSet::new();
    for (idx, (name, cfg)) in enabled.into_iter().enumerate() {
        let paths = paths.clone();
        let name = name.to_string();
        let cfg = cfg.clone();
        set.spawn(async move {
            (
                idx,
                discover_server_prompts(&paths, &name, &cfg, allow_project_code).await,
            )
        });
    }
    let mut batches = Vec::new();
    while let Some(res) = set.join_next().await {
        if let Ok(item) = res {
            batches.push(item);
        }
    }
    batches.sort_by_key(|(idx, _)| *idx);
    batches.into_iter().flat_map(|(_, items)| items).collect()
}

pub async fn connect_http(name: &str, url: &str) -> Result<McpServer, String> {
    connect_http_with(name, url, &std::collections::BTreeMap::new(), None).await
}

/// HTTP transport with configured headers and an optional `Authorization`
/// value (the credential stored by `mcp auth`).
pub async fn connect_http_with(
    name: &str,
    url: &str,
    headers: &std::collections::BTreeMap<String, String>,
    auth_header: Option<&str>,
) -> Result<McpServer, String> {
    connect_http_with_timeout(name, url, headers, auth_header, 30_000).await
}

const DEFAULT_HTTP_CONNECT_TIMEOUT_MS: u64 = 15_000;

/// HTTP transport with a `timeout_ms` bound on the initialize handshake
/// (`0` defaults the connect/initialize handshake and control timeouts to
/// [`DEFAULT_HTTP_CONNECT_TIMEOUT_MS`]); the bound also sizes the transport
/// control timeouts.
pub async fn connect_http_with_timeout(
    name: &str,
    url: &str,
    headers: &std::collections::BTreeMap<String, String>,
    auth_header: Option<&str>,
    timeout_ms: u64,
) -> Result<McpServer, String> {
    connect_http_with_handler(name, url, headers, auth_header, timeout_ms, None).await
}

/// HTTP transport with an optional [`ElicitationHandler`] callback.
pub fn check_http_url(name: &str, url: &str) -> Result<(), String> {
    // Never send credentials over cleartext: https, or http loopback only.
    let parsed = reqwest::Url::parse(url).map_err(|e| format!("{name}: invalid mcp url: {e}"))?;
    if !parsed.host_str().is_some_and(|h| !h.is_empty()) {
        return Err(format!("{name}: mcp url has no host (got {url})"));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(format!("{name}: mcp url must not embed credentials"));
    }
    if parsed.scheme() != "https" && !(parsed.scheme() == "http" && oauth::is_loopback(&parsed)) {
        return Err(format!("{name}: mcp url must use https (got {url})"));
    }
    Ok(())
}

fn build_http_transport_config(
    url: &str,
    headers: &std::collections::BTreeMap<String, String>,
    auth_header: Option<&str>,
    timeout_ms: u64,
    default_connect_timeout_ms: u64,
) -> Result<
    (
        rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig,
        u64,
    ),
    String,
> {
    use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;

    let mut config = StreamableHttpClientTransportConfig::with_uri(url);
    let handshake_timeout_ms = if timeout_ms == 0 {
        default_connect_timeout_ms
    } else {
        timeout_ms
    };
    if handshake_timeout_ms != 0 {
        let bound = std::time::Duration::from_millis(handshake_timeout_ms);
        config.control_request_timeout = bound;
        config.session_recovery_timeout = bound;
    }
    if let Some(auth) = auth_header {
        config.auth_header = Some(auth.to_string());
    }
    for (k, v) in headers {
        let name = http::HeaderName::from_bytes(k.as_bytes()).map_err(|e| e.to_string())?;
        let value = http::HeaderValue::from_str(v).map_err(|e| e.to_string())?;
        config.custom_headers.insert(name, value);
    }
    Ok((config, handshake_timeout_ms))
}

async fn connect_http_with_default_timeout(
    name: &str,
    url: &str,
    headers: &std::collections::BTreeMap<String, String>,
    auth_header: Option<&str>,
    timeout_ms: u64,
    default_connect_timeout_ms: u64,
    elicitation: Option<ElicitationHandler>,
) -> Result<McpServer, String> {
    check_http_url(name, url)?;
    use rmcp::transport::streamable_http_client::StreamableHttpClientTransport;

    let (config, handshake_timeout_ms) = build_http_transport_config(
        url,
        headers,
        auth_header,
        timeout_ms,
        default_connect_timeout_ms,
    )?;
    let transport = StreamableHttpClientTransport::from_config(config);
    let handler = FreedasClientHandler::new(name, elicitation);
    with_timeout(
        handshake_timeout_ms,
        name,
        serve_client_with_lifecycle(handler, transport, ClientLifecycleMode::Initialize),
    )
    .await
    .map(|client| McpServer {
        name: name.to_string(),
        client,
        timeout_ms,
        data_dir: None,
        process_group: ProcessGroupGuard::none(),
    })
}

async fn connect_http_with_handler(
    name: &str,
    url: &str,
    headers: &std::collections::BTreeMap<String, String>,
    auth_header: Option<&str>,
    timeout_ms: u64,
    elicitation: Option<ElicitationHandler>,
) -> Result<McpServer, String> {
    connect_http_with_default_timeout(
        name,
        url,
        headers,
        auth_header,
        timeout_ms,
        DEFAULT_HTTP_CONNECT_TIMEOUT_MS,
        elicitation,
    )
    .await
}

/// Run one MCP call with the server's `timeout_ms` bound (`0` = none). On
/// timeout or dead transport error the session is cancelled, its stdio process
/// group is terminated, and the entry is evicted from the cache so subsequent
/// calls reconnect cleanly.
async fn guarded_call<T>(
    server: &McpServer,
    op: &str,
    future: impl Future<Output = Result<T, rmcp::service::ServiceError>>,
) -> Result<T, String> {
    let handle_err = |e: rmcp::service::ServiceError| -> String {
        if is_dead_transport_error(&e) || server.client.is_closed() {
            evict_cached_server(server);
        }
        format!("{}: {op}: {e}", server.name)
    };
    if server.timeout_ms == 0 {
        return future.await.map_err(handle_err);
    }
    match tokio::time::timeout(std::time::Duration::from_millis(server.timeout_ms), future).await {
        Ok(result) => result.map_err(handle_err),
        Err(_) => {
            evict_cached_server(server);
            Err(format!(
                "{}: {op}: timed out after {}ms",
                server.name, server.timeout_ms
            ))
        }
    }
}

pub async fn list_tools(server: &McpServer) -> Result<ListToolsResult, String> {
    let result = guarded_call(server, "tools/list", server.client.list_tools(None)).await;
    match &result {
        Ok(res) => record_tools_status(
            &server.name,
            server.data_dir.as_deref(),
            Ok(res.tools.len()),
        ),
        Err(err) => record_tools_status(&server.name, server.data_dir.as_deref(), Err(err)),
    }
    result
}

pub async fn list_prompts(server: &McpServer) -> Result<Vec<String>, String> {
    let result = guarded_call(server, "prompts/list", server.client.list_prompts(None)).await;
    match &result {
        Ok(res) => {
            record_prompts_status(
                &server.name,
                server.data_dir.as_deref(),
                Ok(res.prompts.len()),
            );
            Ok(res.prompts.iter().map(|p| p.name.to_string()).collect())
        }
        Err(err) => {
            record_prompts_status(&server.name, server.data_dir.as_deref(), Err(err));
            Err(err.clone())
        }
    }
}

/// Resolve and expand an MCP slash prompt (`<server>:<prompt>`) via
/// `prompts/get`. Returns `Ok(None)` when `command_name` does not refer to a
/// known enabled server/prompt so callers can fall back to 404.
pub async fn get_slash_prompt_with_paths(
    paths: &freedas_core::paths::Paths,
    configs: &std::collections::BTreeMap<String, freedas_core::config::McpServerConfig>,
    allow_project_code: bool,
    command_name: &str,
    raw_args: &str,
) -> Result<Option<String>, String> {
    let Some((server_name, prompt_name)) = command_name.split_once(':') else {
        return Ok(None);
    };
    let Some(cfg) = configs.get(server_name).filter(|c| !c.disabled) else {
        return Ok(None);
    };
    let server =
        cached_connect_with_approval_in(paths, server_name, cfg, allow_project_code, None).await?;
    let listed = match guarded_call(
        server.as_ref(),
        "prompts/list",
        server.client.list_prompts(None),
    )
    .await
    {
        Ok(res) => res,
        Err(e) => {
            evict_cached(paths, server_name);
            return Err(e);
        }
    };
    let Some(prompt) = listed.prompts.into_iter().find(|p| p.name == prompt_name) else {
        return Ok(None);
    };
    let declared = prompt.arguments.unwrap_or_default();
    let declared_empty = declared.is_empty();
    let arguments = build_prompt_arguments(command_name, &declared, raw_args)?;
    let mut params = GetPromptRequestParams::new(prompt_name.to_string());
    if let Some(args) = arguments {
        params = params.with_arguments(args);
    }
    let result = match guarded_call(
        server.as_ref(),
        "prompts/get",
        server.client.get_prompt(params),
    )
    .await
    {
        Ok(res) => res,
        Err(e) => {
            evict_cached(paths, server_name);
            return Err(e);
        }
    };
    Ok(Some(render_prompt_result(result, declared_empty, raw_args)))
}

fn split_prompt_tokens(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut escape = false;
    let mut has_token = false;
    for ch in input.chars() {
        if escape {
            cur.push(ch);
            escape = false;
            has_token = true;
            continue;
        }
        match quote {
            Some('"') if ch == '\\' => escape = true,
            Some(q) if ch == q => quote = None,
            Some(_) => cur.push(ch),
            None if ch == '"' || ch == '\'' => {
                quote = Some(ch);
                has_token = true;
            }
            None if ch.is_whitespace() => {
                if has_token || !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                    has_token = false;
                }
            }
            None => {
                cur.push(ch);
                has_token = true;
            }
        }
    }
    if has_token || !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn build_prompt_arguments(
    command_name: &str,
    declared: &[PromptArgument],
    raw_args: &str,
) -> Result<Option<serde_json::Map<String, serde_json::Value>>, String> {
    let trimmed = raw_args.trim();
    let mut map = serde_json::Map::new();
    if !trimmed.is_empty() {
        if trimmed.starts_with('{')
            && let Ok(obj) =
                serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(trimmed)
        {
            for (k, v) in obj {
                let s = match v {
                    serde_json::Value::Null => continue,
                    serde_json::Value::String(s) => s,
                    other => other.to_string(),
                };
                map.insert(k, serde_json::Value::String(s));
            }
        } else if !declared.is_empty() {
            let tokens = split_prompt_tokens(trimmed);
            let mut positional = Vec::new();
            let mut used_kv = false;
            for tok in tokens {
                if let Some((k, v)) = tok.split_once('=')
                    && declared.iter().any(|a| a.name == k)
                {
                    map.insert(k.to_string(), serde_json::Value::String(v.to_string()));
                    used_kv = true;
                } else {
                    positional.push(tok);
                }
            }
            if declared.len() == 1 && !used_kv {
                let value = if positional.len() == 1 {
                    positional.remove(0)
                } else {
                    trimmed.to_string()
                };
                map.insert(declared[0].name.clone(), serde_json::Value::String(value));
            } else {
                let mut pos_idx = 0usize;
                for arg in declared {
                    if map.contains_key(&arg.name) {
                        continue;
                    }
                    if pos_idx < positional.len() {
                        map.insert(
                            arg.name.clone(),
                            serde_json::Value::String(positional[pos_idx].clone()),
                        );
                        pos_idx += 1;
                    }
                }
            }
        }
    }
    for arg in declared {
        if arg.required.unwrap_or(false) && !map.contains_key(&arg.name) {
            return Err(format!(
                "missing required argument '{}' for /{command_name}",
                arg.name
            ));
        }
    }
    Ok((!map.is_empty()).then_some(map))
}

fn render_prompt_result(result: GetPromptResult, declared_empty: bool, raw_args: &str) -> String {
    let multi = result.messages.len() > 1;
    let mut blocks = Vec::new();
    for msg in result.messages {
        let body = match msg.content {
            ContentBlock::Text(t) => t.text,
            ContentBlock::Resource(emb) => match emb.resource {
                ResourceContents::TextResourceContents { uri, text, .. } => {
                    format!("[resource {uri}]\n{text}")
                }
                ResourceContents::BlobResourceContents { uri, .. } => format!("[resource {uri}]"),
                _ => String::new(),
            },
            ContentBlock::ResourceLink(r) => format!("[resource {}]", r.uri),
            ContentBlock::Image(img) => format!("[image {}]", img.mime_type),
            ContentBlock::Audio(aud) => format!("[audio {}]", aud.mime_type),
            _ => String::new(),
        };
        if body.is_empty() {
            continue;
        }
        if multi && msg.role == Role::Assistant {
            blocks.push(format!("[assistant]\n{body}"));
        } else {
            blocks.push(body);
        }
    }
    let mut out = blocks.join("\n\n");
    if out.trim().is_empty()
        && let Some(desc) = result.description
    {
        out = desc;
    }
    let extra = raw_args.trim();
    if declared_empty && !extra.is_empty() {
        if out.is_empty() {
            out = extra.to_string();
        } else {
            out.push_str("\n\n");
            out.push_str(extra);
        }
    }
    out
}

/// List resources exposed by an MCP server.
pub async fn list_resources(server: &McpServer) -> Result<ListResourcesResult, String> {
    list_resources_with_cursor(server, None).await
}

/// List resources exposed by an MCP server starting at `cursor`.
pub async fn list_resources_with_cursor(
    server: &McpServer,
    cursor: Option<String>,
) -> Result<ListResourcesResult, String> {
    let params = cursor.map(|c| PaginatedRequestParams::default().with_cursor(Some(c)));
    guarded_call(
        server,
        "resources/list",
        server.client.list_resources(params),
    )
    .await
}

/// List URI resource templates advertised by an MCP server.
pub async fn list_resource_templates(
    server: &McpServer,
) -> Result<ListResourceTemplatesResult, String> {
    list_resource_templates_with_cursor(server, None).await
}

/// List URI resource templates advertised by an MCP server starting at `cursor`.
pub async fn list_resource_templates_with_cursor(
    server: &McpServer,
    cursor: Option<String>,
) -> Result<ListResourceTemplatesResult, String> {
    let params = cursor.map(|c| PaginatedRequestParams::default().with_cursor(Some(c)));
    guarded_call(
        server,
        "resources/templates/list",
        server.client.list_resource_templates(params),
    )
    .await
}

/// Read an MCP resource by URI.
pub async fn read_resource(server: &McpServer, uri: &str) -> Result<ReadResourceResult, String> {
    if uri.trim().is_empty() {
        return Err(format!(
            "{}: resources/read: empty resource URI",
            server.name
        ));
    }
    let params = ReadResourceRequestParams::new(uri.to_string());
    guarded_call(
        server,
        "resources/read",
        server.client.read_resource(params),
    )
    .await
}

/// Run one tool call. The caller must have authorized
/// `tool_permission_action(server.name, name)` through the permission engine
/// before calling: this library cannot enforce the check (no access to the
/// permission rules or the user), it only executes.
pub async fn call_tool(
    server: &McpServer,
    name: &str,
    args: serde_json::Value,
) -> Result<serde_json::Value, String> {
    debug_assert!(
        !server.name.is_empty() && !name.is_empty(),
        "call_tool requires a permission-checked server tool name"
    );
    let obj = arguments_object(name, args)?;
    let params = CallToolRequestParams::new(name.to_string()).with_arguments(obj);
    let result = guarded_call(server, "tools/call", server.client.call_tool(params)).await?;
    serde_json::to_value(result).map_err(|e| e.to_string())
}

fn arguments_object(
    tool: &str,
    args: serde_json::Value,
) -> Result<serde_json::Map<String, serde_json::Value>, String> {
    match args {
        serde_json::Value::Object(obj) => Ok(obj),
        other => Err(format!(
            "tool {tool} arguments must be a JSON object, got {}",
            type_name(&other)
        )),
    }
}

fn type_name(value: &serde_json::Value) -> &'static str {
    match value {
        serde_json::Value::Null => "null",
        serde_json::Value::Bool(_) => "bool",
        serde_json::Value::Number(_) => "number",
        serde_json::Value::String(_) => "string",
        serde_json::Value::Array(_) => "array",
        serde_json::Value::Object(_) => "object",
    }
}

pub fn status_from_config(config: &freedas_core::config::Config) -> Vec<ServerStatus> {
    let cache = cache().lock().expect("mcp cache");
    let runtime = runtime_statuses().lock().expect("mcp runtime statuses");
    config
        .mcp
        .iter()
        .map(|(name, cfg)| {
            let key = config_key(cfg);
            let cached = cache.values().find(|c| {
                c.server_name == *name && c.config_key == key && !c.server.client.is_closed()
            });
            let live = runtime
                .values()
                .find(|r| r.server_name == *name && r.config_key == key);
            let (state, tools, prompts, error) = if cfg.disabled {
                ("disabled".into(), None, None, None)
            } else if let Some(c) = cached {
                (
                    "connected".into(),
                    c.tools.or_else(|| live.and_then(|r| r.tools)),
                    c.prompts.or_else(|| live.and_then(|r| r.prompts)),
                    live.and_then(|r| r.error.clone()),
                )
            } else if let Some(r) = live {
                (r.state.clone(), r.tools, r.prompts, r.error.clone())
            } else {
                ("unknown".into(), None, None, None)
            };
            ServerStatus {
                name: name.clone(),
                state,
                tools,
                prompts,
                error,
            }
        })
        .collect()
}

pub fn status_from_config_with_paths(
    paths: &freedas_core::paths::Paths,
    config: &freedas_core::config::Config,
) -> Vec<ServerStatus> {
    let cache = cache().lock().expect("mcp cache");
    let runtime = runtime_statuses().lock().expect("mcp runtime statuses");
    config
        .mcp
        .iter()
        .map(|(name, cfg)| {
            let ckey = cache_key(paths, name);
            let key = config_key(cfg);
            let cached = cache.get(&ckey).filter(|c| {
                c.data_dir == paths.data_dir && c.config_key == key && !c.server.client.is_closed()
            });
            let live = runtime
                .get(&ckey)
                .filter(|r| r.data_dir == paths.data_dir && r.config_key == key);
            let (state, tools, prompts, error) = if cfg.disabled {
                ("disabled".into(), None, None, None)
            } else if let Some(c) = cached {
                (
                    "connected".into(),
                    c.tools.or_else(|| live.and_then(|r| r.tools)),
                    c.prompts.or_else(|| live.and_then(|r| r.prompts)),
                    live.and_then(|r| r.error.clone()),
                )
            } else if let Some(r) = live {
                (r.state.clone(), r.tools, r.prompts, r.error.clone())
            } else {
                ("unknown".into(), None, None, None)
            };
            ServerStatus {
                name: name.clone(),
                state,
                tools,
                prompts,
                error,
            }
        })
        .collect()
}

/// Permission action for an MCP tool. The `:` separator never appears in a
/// sanitized component, so unlike a `_` join this cannot collide
/// (`a_b`+`c` vs `a`+`b_c` stay distinct).
pub fn tool_permission_action(server: &str, tool: &str) -> String {
    format!(
        "{}:{}",
        sanitize_component(server),
        sanitize_component(tool)
    )
}

fn sanitize_component(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

pub fn protocol_version() -> ProtocolVersion {
    // Matches what the initialize handshake advertises (see
    // FreedasClientHandler::new); LATEST has no initialize lifecycle.
    ProtocolVersion::LATEST_WITH_INITIALIZE
}

#[cfg(test)]
mod transport_tests {
    use super::*;
    use freedas_core::config::McpServerConfig;
    use std::collections::BTreeMap;

    /// Minimal MCP server: answers `initialize` and `prompts/list`, and echoes
    /// `MCP_TEST_ENV` so the test can observe the environment it was given.
    const MOCK_SERVER: &str = r#"
import json, os, sys
for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    msg = json.loads(line)
    method, ident = msg.get("method"), msg.get("id")
    if method == "initialize":
        result = {
            "protocolVersion": msg["params"]["protocolVersion"],
            "capabilities": {"prompts": {"listChanged": False}, "tools": {}},
            "serverInfo": {"name": "mock", "version": "1.0"},
        }
    elif method == "prompts/list":
        result = {"prompts": [{
            "name": "greet",
            "description": os.environ.get("MCP_TEST_ENV", "missing"),
            "arguments": [{"name": "who", "description": "recipient", "required": True}],
        }]}
    elif method == "prompts/get":
        name = msg["params"]["name"]
        args = msg["params"].get("arguments") or {}
        who = args.get("who", "nobody")
        result = {
            "description": "greeting",
            "messages": [{"role": "user", "content": {"type": "text", "text": f"hello {who} from {name}"}}],
        }
    else:
        if ident is None:
            continue
        result = {}
    print(json.dumps({"jsonrpc": "2.0", "id": ident, "result": result}), flush=True)
"#;

    fn have_python() -> bool {
        std::process::Command::new("python3")
            .arg("--version")
            .output()
            .is_ok_and(|out| out.status.success())
    }

    fn mock_config() -> McpServerConfig {
        McpServerConfig {
            command: Some(vec![
                "python3".into(),
                "-c".into(),
                MOCK_SERVER.trim().into(),
            ]),
            environment: BTreeMap::from([("MCP_TEST_ENV".into(), "applied-env".into())]),
            timeout_ms: 10_000,
            ..McpServerConfig::default()
        }
    }

    #[tokio::test]
    async fn discover_applies_environment_and_prefixes_prompts() {
        if !have_python() {
            eprintln!("skipping: python3 unavailable");
            return;
        }
        let configs = BTreeMap::from([
            ("mock".to_string(), mock_config()),
            (
                "off".to_string(),
                McpServerConfig {
                    disabled: true,
                    ..mock_config()
                },
            ),
        ]);
        let prompts = discover_slash_commands_with_approval(&configs, true).await;
        assert_eq!(
            prompts.len(),
            1,
            "disabled server must be skipped: {prompts:?}"
        );
        assert_eq!(prompts[0].name, "mock:greet");
        assert_eq!(prompts[0].description, "applied-env");
        assert_eq!(prompts[0].arguments.len(), 1);
        assert_eq!(prompts[0].arguments[0].name, "who");
        assert!(prompts[0].arguments[0].required);

        let dir = unique_dir("get-prompt");
        let paths = freedas_core::paths::Paths {
            home: dir.join("home"),
            config_dir: dir.join("cfg"),
            data_dir: dir.join("data"),
            state_dir: dir.join("state"),
            cache_dir: dir.join("cache"),
            bin_dir: dir.join("bin"),
            project_root: dir.clone(),
        };
        let rendered = get_slash_prompt_with_paths(&paths, &configs, true, "mock:greet", "world")
            .await
            .unwrap()
            .expect("prompt resolved");
        assert_eq!(rendered, "hello world from greet");

        let kv = get_slash_prompt_with_paths(&paths, &configs, true, "mock:greet", "who=\"Ada\"")
            .await
            .unwrap()
            .expect("kv prompt resolved");
        assert_eq!(kv, "hello Ada from greet");

        let missing = get_slash_prompt_with_paths(&paths, &configs, true, "mock:unknown", "world")
            .await
            .unwrap();
        assert_eq!(missing, None);

        let err = get_slash_prompt_with_paths(&paths, &configs, true, "mock:greet", "")
            .await
            .unwrap_err();
        assert!(err.contains("missing required argument"), "got {err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn non_object_tool_arguments_are_rejected() {
        let err = arguments_object("demo", serde_json::json!([1, 2])).unwrap_err();
        assert!(err.contains("must be a JSON object"), "got {err}");
        assert!(arguments_object("demo", serde_json::json!({"a": 1})).is_ok());
    }

    #[test]
    fn status_is_unknown_until_connected() {
        let mut config = freedas_core::config::Config::default();
        config
            .mcp
            .insert("status-test".into(), McpServerConfig::default());
        config.mcp.insert(
            "status-off".into(),
            McpServerConfig {
                disabled: true,
                ..McpServerConfig::default()
            },
        );
        let statuses = status_from_config(&config);
        let enabled = statuses.iter().find(|s| s.name == "status-test").unwrap();
        assert_eq!(enabled.state, "unknown");
        assert_eq!(enabled.tools, None);
        assert_eq!(enabled.tools_label(), "unknown");
        let off = statuses.iter().find(|s| s.name == "status-off").unwrap();
        assert_eq!(off.state, "disabled");
    }

    #[test]
    fn cache_key_tracks_command_and_url() {
        let a = McpServerConfig {
            command: Some(vec!["a".into()]),
            ..McpServerConfig::default()
        };
        let b = McpServerConfig {
            command: Some(vec!["b".into()]),
            ..McpServerConfig::default()
        };
        assert_ne!(config_key(&a), config_key(&b));
    }

    #[tokio::test]
    async fn handshake_timeout_is_bounded() {
        if !have_python() {
            eprintln!("skipping: python3 unavailable");
            return;
        }
        let cfg = McpServerConfig {
            command: Some(vec![
                "python3".into(),
                "-c".into(),
                "import time; time.sleep(30)".into(),
            ]),
            timeout_ms: 300,
            ..McpServerConfig::default()
        };
        let started = std::time::Instant::now();
        let err = match connect_configured_with_approval("slow", &cfg, None, true).await {
            Ok(_) => panic!("handshake must time out"),
            Err(err) => err,
        };
        assert!(err.contains("timed out after 300ms"), "got {err}");
        assert!(started.elapsed() < std::time::Duration::from_secs(10));
    }

    #[test]
    fn approval_hash_covers_command_url_and_headers() {
        let base = mock_config();
        let mut changed = base.clone();
        changed.command = Some(vec!["other".into()]);
        assert_ne!(mcp_approval_hash(&base), mcp_approval_hash(&changed));
        let mut changed = base.clone();
        changed.url = Some("https://mcp.example.com/other".into());
        assert_ne!(mcp_approval_hash(&base), mcp_approval_hash(&changed));
        let mut changed = base.clone();
        changed.headers.insert("X-Team".into(), "core".into());
        assert_ne!(mcp_approval_hash(&base), mcp_approval_hash(&changed));
    }

    fn unique_dir(tag: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("freedas-mcp-trust-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn unapproved_server_fails_closed_with_instructions() {
        let dir = unique_dir("fail-closed");
        let store = dir.join("trusted_mcp.json");
        let err = ensure_mcp_trusted_in(&store, "mock", &mock_config(), false).unwrap_err();
        assert!(err.contains("is not trusted"), "{err}");
        assert!(err.contains(TRUST_ENV), "{err}");
        // Explicit bypass does not touch the store.
        assert!(ensure_mcp_trusted_in(&store, "mock", &mock_config(), true).is_ok());
        assert!(!store.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn recorded_approval_breaks_on_config_change() {
        let dir = unique_dir("reapprove");
        let store = dir.join("trusted_mcp.json");
        let cfg = mock_config();
        write_approvals(
            &store,
            &BTreeMap::from([("mock".into(), mcp_approval_hash(&cfg))]),
        )
        .unwrap();
        assert!(ensure_mcp_trusted_in(&store, "mock", &cfg, false).is_ok());
        let mut changed = cfg.clone();
        changed.command = Some(vec!["other".into()]);
        let err = ensure_mcp_trusted_in(&store, "mock", &changed, false).unwrap_err();
        assert!(err.contains("is not trusted"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mcp_trust_file_and_credential_for_respect_explicit_paths() {
        let dir = unique_dir("paths-scope");
        let custom_paths = freedas_core::paths::Paths {
            home: dir.join("home"),
            config_dir: dir.join("cfg"),
            data_dir: dir.join("custom-data"),
            state_dir: dir.join("state"),
            cache_dir: dir.join("cache"),
            bin_dir: dir.join("bin"),
            project_root: dir.join("worktree-a"),
        };
        assert_eq!(
            mcp_trust_file(&custom_paths),
            custom_paths.data_dir.join(TRUST_FILE)
        );
        freedas_provider::credentials::store(&custom_paths.data_dir, "mcp-srv", "secret-tok")
            .unwrap();
        assert_eq!(
            credential_for(&custom_paths, "srv").as_deref(),
            Some("secret-tok")
        );
        let other_paths = freedas_core::paths::Paths {
            data_dir: dir.join("other-data"),
            ..custom_paths.clone()
        };
        assert_eq!(credential_for(&other_paths, "srv"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn client_handler_advertises_initialize_version_and_elicitation_modes() {
        let handler: ElicitationHandler =
            std::sync::Arc::new(|_| Box::pin(async { ElicitationResponse::decline() }));
        let info = FreedasClientHandler::new("x", Some(handler)).get_info();
        assert_eq!(
            info.protocol_version,
            ProtocolVersion::LATEST_WITH_INITIALIZE
        );
        let elicitation = info.capabilities.elicitation.unwrap();
        assert!(elicitation.supports_form());
        assert!(elicitation.supports_url());
    }

    #[tokio::test]
    async fn resources_templates_and_elicitation_roundtrip() {
        if !have_python() {
            eprintln!("skipping: python3 unavailable");
            return;
        }
        let server_script = r#"
import json, sys
for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    msg = json.loads(line)
    method, ident = msg.get("method"), msg.get("id")
    if method == "initialize":
        result = {
            "protocolVersion": msg["params"]["protocolVersion"],
            "capabilities": {"resources": {}, "tools": {}},
            "serverInfo": {"name": "res-mock", "version": "1.0"},
        }
    elif method == "resources/list":
        result = {
            "resources": [{
                "uri": "file:///readme.md",
                "name": "readme",
                "description": "Project readme",
                "mimeType": "text/markdown",
            }]
        }
    elif method == "resources/templates/list":
        result = {
            "resourceTemplates": [{
                "uriTemplate": "file:///docs/{name}",
                "name": "doc-template",
                "description": "Doc template",
            }]
        }
    elif method == "resources/read":
        uri = msg["params"]["uri"]
        result = {
            "contents": [{
                "uri": uri,
                "mimeType": "text/plain",
                "text": "hello from " + uri,
            }]
        }
    elif method == "tools/list":
        result = {
            "tools": [{
                "name": "ask",
                "description": "Ask user",
                "inputSchema": {"type": "object", "properties": {}},
            }]
        }
    elif method == "tools/call":
        elicit_req = {
            "jsonrpc": "2.0",
            "id": 999,
            "method": "elicitation/create",
            "params": {
                "mode": "form",
                "message": "Enter token",
                "requestedSchema": {
                    "type": "object",
                    "properties": {"answer": {"type": "string"}},
                    "required": ["answer"],
                },
            },
        }
        print(json.dumps(elicit_req), flush=True)
        resp_line = sys.stdin.readline()
        resp = json.loads(resp_line)
        ans = resp["result"]["content"]["answer"]
        result = {"content": [{"type": "text", "text": "elicited:" + ans}], "isError": False}
    else:
        if ident is None:
            continue
        result = {}
    print(json.dumps({"jsonrpc": "2.0", "id": ident, "result": result}), flush=True)
"#;
        let dir = unique_dir("res-elicit");
        let paths = freedas_core::paths::Paths {
            home: dir.join("home"),
            config_dir: dir.join("cfg"),
            data_dir: dir.join("data"),
            state_dir: dir.join("state"),
            cache_dir: dir.join("cache"),
            bin_dir: dir.join("bin"),
            project_root: dir.clone(),
        };
        let cfg = McpServerConfig {
            command: Some(vec![
                "python3".into(),
                "-c".into(),
                server_script.trim().into(),
            ]),
            timeout_ms: 10_000,
            ..McpServerConfig::default()
        };
        let handler: ElicitationHandler = std::sync::Arc::new(|req| {
            Box::pin(async move {
                match req {
                    ElicitationRequest::Form { message, .. } => {
                        assert_eq!(message, "Enter token");
                        ElicitationResponse::accept(Some(serde_json::json!({"answer": "ok-42"})))
                    }
                    ElicitationRequest::Url { .. } => ElicitationResponse::decline(),
                }
            })
        });
        let srv = connect_configured_with_options(&paths, "res", &cfg, None, true, Some(handler))
            .await
            .unwrap();

        let resources = list_resources(&srv).await.unwrap();
        assert_eq!(resources.resources.len(), 1);
        assert_eq!(resources.resources[0].uri, "file:///readme.md");

        let templates = list_resource_templates(&srv).await.unwrap();
        assert_eq!(templates.resource_templates.len(), 1);
        assert_eq!(
            templates.resource_templates[0].uri_template,
            "file:///docs/{name}"
        );

        let content = read_resource(&srv, "file:///readme.md").await.unwrap();
        assert_eq!(content.contents.len(), 1);

        let tool_res = call_tool(&srv, "ask", serde_json::json!({})).await.unwrap();
        assert_eq!(
            tool_res["content"][0]["text"].as_str(),
            Some("elicited:ok-42")
        );

        let tools = list_tools(&srv).await.unwrap();
        assert_eq!(tools.tools.len(), 1);
        let mut live_cfg = freedas_core::config::Config::default();
        live_cfg.mcp.insert("res".into(), cfg);
        let bad_cfg = McpServerConfig {
            command: Some(vec!["/nonexistent-freedas-mcp-bin".into()]),
            ..McpServerConfig::default()
        };
        live_cfg.mcp.insert("broken".into(), bad_cfg.clone());
        let err = connect_configured_with_options(&paths, "broken", &bad_cfg, None, true, None)
            .await
            .err()
            .expect("broken command must fail");
        assert!(!err.is_empty());
        let statuses = status_from_config_with_paths(&paths, &live_cfg);
        let res_status = statuses.iter().find(|s| s.name == "res").unwrap();
        assert_eq!(res_status.state, "connected");
        assert_eq!(res_status.tools, Some(1));
        assert_eq!(res_status.error, None);
        let broken_status = statuses.iter().find(|s| s.name == "broken").unwrap();
        assert_eq!(broken_status.state, "error");
        assert!(broken_status.error.is_some());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn timeout_and_dead_transport_evict_cache_and_reconnect_cleanly() {
        if !have_python() {
            eprintln!("skipping: python3 unavailable");
            return;
        }
        let server_script = r#"
import json, sys, time
for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    msg = json.loads(line)
    method, ident = msg.get("method"), msg.get("id")
    if method == "initialize":
        result = {
            "protocolVersion": msg["params"]["protocolVersion"],
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "evict-mock", "version": "1.0"},
        }
    elif method == "tools/list":
        result = {
            "tools": [{
                "name": "ping",
                "description": "Ping",
                "inputSchema": {"type": "object", "properties": {"hang": {"type": "boolean"}}},
            }]
        }
    elif method == "tools/call":
        args = msg.get("params", {}).get("arguments") or {}
        if args.get("hang"):
            time.sleep(5)
            sys.exit(0)
        result = {"content": [{"type": "text", "text": "pong"}], "isError": False}
    else:
        if ident is None:
            continue
        result = {}
    print(json.dumps({"jsonrpc": "2.0", "id": ident, "result": result}), flush=True)
"#;
        let dir = unique_dir("evict-reconnect");
        let paths = freedas_core::paths::Paths {
            home: dir.join("home"),
            config_dir: dir.join("cfg"),
            data_dir: dir.join("data"),
            state_dir: dir.join("state"),
            cache_dir: dir.join("cache"),
            bin_dir: dir.join("bin"),
            project_root: dir.clone(),
        };
        let cfg = McpServerConfig {
            command: Some(vec![
                "python3".into(),
                "-c".into(),
                server_script.trim().into(),
            ]),
            timeout_ms: 250,
            ..McpServerConfig::default()
        };
        let ckey = cache_key(&paths, "evict");

        let srv1 = cached_connect_with_approval_in(&paths, "evict", &cfg, true, None)
            .await
            .unwrap();
        let ok1 = call_tool(&srv1, "ping", serde_json::json!({"hang": false}))
            .await
            .unwrap();
        assert_eq!(ok1["content"][0]["text"], "pong");

        // Trigger timeout -> guarded_call cancels and evicts srv1 from cache.
        let err = call_tool(&srv1, "ping", serde_json::json!({"hang": true}))
            .await
            .unwrap_err();
        assert!(err.contains("timed out"), "{err}");
        assert!(srv1.client.is_closed());
        assert!(!cache().lock().expect("mcp cache").contains_key(&ckey));

        // Reconnect gets a fresh live client and succeeds.
        let srv2 = cached_connect_with_approval_in(&paths, "evict", &cfg, true, None)
            .await
            .unwrap();
        assert!(!std::sync::Arc::ptr_eq(&srv1, &srv2));
        assert!(!srv2.client.is_closed());
        let ok2 = call_tool(&srv2, "ping", serde_json::json!({"hang": false}))
            .await
            .unwrap();
        assert_eq!(ok2["content"][0]["text"], "pong");

        // Closing transport outside guarded_call is detected by cached_connect_with_approval_in.
        srv2.client.cancellation_token().cancel();
        let dead_err = call_tool(&srv2, "ping", serde_json::json!({"hang": false}))
            .await
            .unwrap_err();
        assert!(!dead_err.is_empty());
        let srv3 = cached_connect_with_approval_in(&paths, "evict", &cfg, true, None)
            .await
            .unwrap();
        assert!(!std::sync::Arc::ptr_eq(&srv2, &srv3));
        let ok3 = call_tool(&srv3, "ping", serde_json::json!({"hang": false}))
            .await
            .unwrap();
        assert_eq!(ok3["content"][0]["text"], "pong");

        cache().lock().expect("mcp cache").remove(&ckey);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn allow_once_cache_hit_does_not_bypass_subsequent_untrusted_connect() {
        if !have_python() {
            eprintln!("skipping: python3 unavailable");
            return;
        }
        let server_script = r#"
import json, sys
for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    msg = json.loads(line)
    method, ident = msg.get("method"), msg.get("id")
    if method == "initialize":
        result = {
            "protocolVersion": msg["params"]["protocolVersion"],
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "trust-cache", "version": "1.0"},
        }
    else:
        if ident is None:
            continue
        result = {}
    print(json.dumps({"jsonrpc": "2.0", "id": ident, "result": result}), flush=True)
"#;
        let dir = unique_dir("trust-cache-gate");
        let paths = freedas_core::paths::Paths {
            home: dir.join("home"),
            config_dir: dir.join("cfg"),
            data_dir: dir.join("data"),
            state_dir: dir.join("state"),
            cache_dir: dir.join("cache"),
            bin_dir: dir.join("bin"),
            project_root: dir.clone(),
        };
        let cfg = McpServerConfig {
            command: Some(vec![
                "python3".into(),
                "-c".into(),
                server_script.trim().into(),
            ]),
            timeout_ms: 10_000,
            ..McpServerConfig::default()
        };
        assert!(!is_mcp_trusted(&paths, "once-srv", &cfg));

        // Explicit allow (e.g. Allow once) connects and caches without writing trusted_mcp.json.
        let srv = cached_connect_with_approval_in(&paths, "once-srv", &cfg, true, None)
            .await
            .unwrap();
        assert!(!srv.client.is_closed());
        assert!(!mcp_trust_file(&paths).exists());

        // Subsequent untrusted connect must still fail closed rather than reusing the cached handle.
        let err = cached_connect_with_approval_in(&paths, "once-srv", &cfg, false, None)
            .await
            .err()
            .expect("untrusted connect must fail closed");
        assert!(err.contains("is not trusted"), "{err}");

        // Persisting approval allows untrusted connect without bypass.
        record_mcp_approval(&paths, "once-srv", &cfg).unwrap();
        assert!(is_mcp_trusted(&paths, "once-srv", &cfg));
        let srv2 = cached_connect_with_approval_in(&paths, "once-srv", &cfg, false, None)
            .await
            .unwrap();
        assert!(!srv2.client.is_closed());

        evict_cached(&paths, "once-srv");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn runtime_status_updates_are_scoped_by_data_dir() {
        if !have_python() {
            eprintln!("skipping: python3 unavailable");
            return;
        }
        let server_script = r#"
import json, sys
for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    msg = json.loads(line)
    method, ident = msg.get("method"), msg.get("id")
    if method == "initialize":
        result = {
            "protocolVersion": msg["params"]["protocolVersion"],
            "capabilities": {"tools": {}, "prompts": {}},
            "serverInfo": {"name": "scoped", "version": "1.0"},
        }
    elif method == "tools/list":
        result = {"tools": [{"name": "ping", "description": "pong", "inputSchema": {"type": "object"}}]}
    elif method == "prompts/list":
        result = {"prompts": [{"name": "hello", "description": "hi"}]}
    else:
        if ident is None:
            continue
        result = {}
    print(json.dumps({"jsonrpc": "2.0", "id": ident, "result": result}), flush=True)
"#;
        let dir_a = unique_dir("scope-a");
        let dir_b = unique_dir("scope-b");
        let make_paths = |d: &std::path::Path| freedas_core::paths::Paths {
            home: d.join("home"),
            config_dir: d.join("cfg"),
            data_dir: d.join("data"),
            state_dir: d.join("state"),
            cache_dir: d.join("cache"),
            bin_dir: d.join("bin"),
            project_root: d.to_path_buf(),
        };
        let paths_a = make_paths(&dir_a);
        let paths_b = make_paths(&dir_b);
        let cfg = McpServerConfig {
            command: Some(vec![
                "python3".into(),
                "-c".into(),
                server_script.trim().into(),
            ]),
            timeout_ms: 10_000,
            ..McpServerConfig::default()
        };

        // Project B has a recorded connection status with no tools/prompts listed yet
        // (and an error recorded) under the same server name "shared-srv".
        record_connect_status(&paths_b, "shared-srv", &cfg, Err("project b offline"));

        // Connect and list tools/prompts in Project A.
        let srv_a = cached_connect_with_approval_in(&paths_a, "shared-srv", &cfg, true, None)
            .await
            .unwrap();
        let tools_a = list_tools(&srv_a).await.unwrap();
        assert_eq!(tools_a.tools.len(), 1);
        let prompts_a = list_prompts(&srv_a).await.unwrap();
        assert_eq!(prompts_a.len(), 1);

        let mut full_cfg = freedas_core::config::Config::default();
        full_cfg.mcp.insert("shared-srv".into(), cfg.clone());

        let statuses_a = status_from_config_with_paths(&paths_a, &full_cfg);
        assert_eq!(statuses_a[0].state, "connected");
        assert_eq!(statuses_a[0].tools, Some(1));
        assert_eq!(statuses_a[0].prompts, Some(1));
        assert_eq!(statuses_a[0].error, None);

        // Project B must not inherit Project A's tools/prompts counts or clear its error.
        let statuses_b = status_from_config_with_paths(&paths_b, &full_cfg);
        assert_eq!(statuses_b[0].state, "error");
        assert_eq!(statuses_b[0].tools, None);
        assert_eq!(statuses_b[0].prompts, None);
        assert_eq!(statuses_b[0].error.as_deref(), Some("project b offline"));

        evict_cached(&paths_a, "shared-srv");
        let _ = std::fs::remove_dir_all(&dir_a);
        let _ = std::fs::remove_dir_all(&dir_b);
    }

    #[tokio::test]
    async fn discover_slash_commands_runs_multiple_servers_and_preserves_order() {
        if !have_python() {
            eprintln!("skipping: python3 unavailable");
            return;
        }
        let server_script = r#"
import json, sys, time
prompt_name = sys.argv[1]
for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    msg = json.loads(line)
    method, ident = msg.get("method"), msg.get("id")
    if method == "initialize":
        time.sleep(0.05)
        result = {
            "protocolVersion": msg["params"]["protocolVersion"],
            "capabilities": {"tools": {}, "prompts": {}},
            "serverInfo": {"name": prompt_name, "version": "1.0"},
        }
    elif method == "prompts/list":
        result = {"prompts": [{"name": prompt_name, "description": "desc"}]}
    elif method == "tools/list":
        result = {"tools": []}
    else:
        if ident is None:
            continue
        result = {}
    print(json.dumps({"jsonrpc": "2.0", "id": ident, "result": result}), flush=True)
"#;
        let dir = unique_dir("multi-mcp");
        let paths = freedas_core::paths::Paths {
            home: dir.join("home"),
            config_dir: dir.join("cfg"),
            data_dir: dir.join("data"),
            state_dir: dir.join("state"),
            cache_dir: dir.join("cache"),
            bin_dir: dir.join("bin"),
            project_root: dir.clone(),
        };
        let mut full_cfg = std::collections::BTreeMap::new();
        for (srv, prompt) in [("zeta", "z_cmd"), ("alpha", "a_cmd")] {
            full_cfg.insert(
                srv.to_string(),
                McpServerConfig {
                    command: Some(vec![
                        "python3".into(),
                        "-c".into(),
                        server_script.trim().into(),
                        prompt.into(),
                    ]),
                    timeout_ms: 10_000,
                    ..McpServerConfig::default()
                },
            );
        }

        let found = discover_slash_commands_with_paths(&paths, &full_cfg, true).await;
        let names: Vec<&str> = found.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["alpha:a_cmd", "zeta:z_cmd"]);

        evict_cached(&paths, "alpha");
        evict_cached(&paths, "zeta");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn check_http_url_allows_ipv6_loopback_and_rejects_cleartext_remote() {
        assert!(check_http_url("srv", "https://mcp.example.com/sse").is_ok());
        assert!(check_http_url("srv", "http://[::1]:8080/mcp").is_ok());
        assert!(check_http_url("srv", "http://127.0.0.1:8080/mcp").is_ok());
        assert!(check_http_url("srv", "http://localhost:8080/mcp").is_ok());
        assert!(check_http_url("srv", "http://127.evil.com/mcp").is_err());
        assert!(check_http_url("srv", "https://user:pass@mcp.example.com/sse").is_err());
        assert!(check_http_url("srv", "http://example.com/mcp").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn trusted_mcp_store_refuses_symlinks_without_clobbering_target() {
        let dir = unique_dir("symlink-store");
        let outside = dir.join("outside.json");
        std::fs::write(&outside, "{}").unwrap();
        let store_dir = dir.join("store");
        std::fs::create_dir_all(&store_dir).unwrap();
        let store = store_dir.join(TRUST_FILE);
        std::os::unix::fs::symlink(&outside, &store).unwrap();

        let err = ensure_mcp_trusted_in(&store, "mock", &mock_config(), false).unwrap_err();
        assert!(err.contains(&store.display().to_string()), "{err}");
        assert_eq!(std::fs::read_to_string(&outside).unwrap(), "{}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    unsafe extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }

    #[cfg(unix)]
    fn process_alive(pid: i32) -> bool {
        if pid <= 0 {
            return false;
        }
        let rc = unsafe { kill(pid, 0) };
        rc == 0 || std::io::Error::last_os_error().raw_os_error() == Some(1)
    }

    #[cfg(unix)]
    fn wait_for_pid_file(path: &std::path::Path) -> i32 {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while std::time::Instant::now() < deadline {
            if let Ok(raw) = std::fs::read_to_string(path)
                && let Ok(pid) = raw.trim().parse::<i32>()
                && pid > 0
            {
                return pid;
            }
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        panic!("timed out waiting for pid file {}", path.display());
    }

    #[cfg(unix)]
    fn wait_until_dead(pid: i32) -> bool {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while std::time::Instant::now() < deadline {
            if !process_alive(pid) {
                return true;
            }
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        !process_alive(pid)
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn stdio_handshake_timeout_kills_grandchild_process_group() {
        let dir = unique_dir("stdio-hs-pg");
        let tmp_pid = dir.join("grandchild.pid.tmp");
        let pid_file = dir.join("grandchild.pid");
        let cfg = McpServerConfig {
            command: Some(vec![
                "/bin/sh".into(),
                "-c".into(),
                "sleep 30 & echo $! > \"$1\"; mv \"$1\" \"$2\"; wait".into(),
                "sh-mock".into(),
                tmp_pid.to_string_lossy().into_owned(),
                pid_file.to_string_lossy().into_owned(),
            ]),
            timeout_ms: 400,
            ..McpServerConfig::default()
        };

        let started = std::time::Instant::now();
        let err = match connect_configured_with_approval("hs-pg", &cfg, None, true).await {
            Ok(_) => panic!("handshake must time out"),
            Err(err) => err,
        };
        assert!(err.contains("timed out after 400ms"), "got {err}");
        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "handshake blocked on grandchild stdout: {:?}",
            started.elapsed()
        );

        let grandchild_pid = wait_for_pid_file(&pid_file);
        assert!(
            wait_until_dead(grandchild_pid),
            "grandchild pid {grandchild_pid} survived stdio handshake timeout"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn stdio_tool_call_timeout_kills_grandchild_process_group() {
        let dir = unique_dir("stdio-call-pg");
        let tmp_pid = dir.join("grandchild.pid.tmp");
        let pid_file = dir.join("grandchild.pid");
        let script = r#"
while IFS= read -r line; do
  case "$line" in
    *'"method":"initialize"'*)
      id=$(printf '%s\n' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
      printf '{"jsonrpc":"2.0","id":%s,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":{"name":"sh-mock","version":"1.0"}}}\n' "${id:-0}"
      ;;
    *'"method":"tools/call"'*)
      sleep 30 &
      echo $! > "$1"
      mv "$1" "$2"
      wait
      ;;
  esac
done
"#;
        let cfg = McpServerConfig {
            command: Some(vec![
                "/bin/sh".into(),
                "-c".into(),
                script.trim().into(),
                "sh-mock".into(),
                tmp_pid.to_string_lossy().into_owned(),
                pid_file.to_string_lossy().into_owned(),
            ]),
            timeout_ms: 400,
            ..McpServerConfig::default()
        };

        let srv = connect_configured_with_approval("call-pg", &cfg, None, true)
            .await
            .unwrap();
        let started = std::time::Instant::now();
        let err = call_tool(&srv, "hang", serde_json::json!({}))
            .await
            .unwrap_err();
        assert!(err.contains("timed out after 400ms"), "got {err}");
        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "tool call blocked on grandchild stdout: {:?}",
            started.elapsed()
        );
        assert!(srv.client.is_closed());

        let grandchild_pid = wait_for_pid_file(&pid_file);
        assert!(
            wait_until_dead(grandchild_pid),
            "grandchild pid {grandchild_pid} survived tool call timeout"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    fn init_grandchild_config(dir: &std::path::Path) -> (McpServerConfig, std::path::PathBuf) {
        let tmp_pid = dir.join("grandchild.pid.tmp");
        let pid_file = dir.join("grandchild.pid");
        let script = r#"
while IFS= read -r line; do
  case "$line" in
    *'"method":"initialize"'*)
      sleep 30 &
      echo $! > "$1"
      mv "$1" "$2"
      id=$(printf '%s\n' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
      printf '{"jsonrpc":"2.0","id":%s,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":{"name":"sh-mock","version":"1.0"}}}\n' "${id:-0}"
      ;;
  esac
done
"#;
        let cfg = McpServerConfig {
            command: Some(vec![
                "/bin/sh".into(),
                "-c".into(),
                script.trim().into(),
                "sh-mock".into(),
                tmp_pid.to_string_lossy().into_owned(),
                pid_file.to_string_lossy().into_owned(),
            ]),
            timeout_ms: 5_000,
            ..McpServerConfig::default()
        };
        (cfg, pid_file)
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn evict_cached_kills_stdio_grandchild_process_group() {
        let dir = unique_dir("stdio-evict-pg");
        let paths = freedas_core::paths::Paths {
            home: dir.join("home"),
            config_dir: dir.join("cfg"),
            data_dir: dir.join("data"),
            state_dir: dir.join("state"),
            cache_dir: dir.join("cache"),
            bin_dir: dir.join("bin"),
            project_root: dir.clone(),
        };
        let (cfg, pid_file) = init_grandchild_config(&dir);

        let srv = cached_connect_with_approval_in(&paths, "evict-pg", &cfg, true, None)
            .await
            .unwrap();
        let grandchild_pid = wait_for_pid_file(&pid_file);
        assert!(
            process_alive(grandchild_pid),
            "grandchild pid {grandchild_pid} should be running before evict_cached"
        );

        // Evict while an Arc<McpServer> handle is still alive on the caller's stack.
        evict_cached(&paths, "evict-pg");
        assert!(srv.client.is_closed());
        assert!(
            wait_until_dead(grandchild_pid),
            "grandchild pid {grandchild_pid} survived evict_cached"
        );
        drop(srv);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn stdio_server_drop_kills_grandchild_process_group() {
        let dir = unique_dir("stdio-drop-pg");
        let (cfg, pid_file) = init_grandchild_config(&dir);

        let srv = connect_configured_with_approval("drop-pg", &cfg, None, true)
            .await
            .unwrap();
        let grandchild_pid = wait_for_pid_file(&pid_file);
        assert!(
            process_alive(grandchild_pid),
            "grandchild pid {grandchild_pid} should be running before McpServer drop"
        );

        drop(srv);
        assert!(
            wait_until_dead(grandchild_pid),
            "grandchild pid {grandchild_pid} survived McpServer drop"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn http_transport_config_bounds_zero_timeout_and_preserves_headers() {
        let headers = BTreeMap::from([("X-Custom".to_string(), "val".to_string())]);
        let (cfg_zero, handshake_zero) = build_http_transport_config(
            "https://mcp.example.com/mcp",
            &headers,
            Some("tok-123"),
            0,
            DEFAULT_HTTP_CONNECT_TIMEOUT_MS,
        )
        .unwrap();
        assert_eq!(handshake_zero, DEFAULT_HTTP_CONNECT_TIMEOUT_MS);
        assert_eq!(
            cfg_zero.control_request_timeout,
            std::time::Duration::from_millis(DEFAULT_HTTP_CONNECT_TIMEOUT_MS)
        );
        assert_eq!(
            cfg_zero.session_recovery_timeout,
            std::time::Duration::from_millis(DEFAULT_HTTP_CONNECT_TIMEOUT_MS)
        );
        assert_eq!(cfg_zero.auth_header.as_deref(), Some("tok-123"));
        assert_eq!(
            cfg_zero
                .custom_headers
                .get(&http::HeaderName::from_static("x-custom"))
                .and_then(|v| v.to_str().ok()),
            Some("val")
        );

        let (cfg_explicit, handshake_explicit) = build_http_transport_config(
            "https://mcp.example.com/mcp",
            &headers,
            None,
            2_500,
            DEFAULT_HTTP_CONNECT_TIMEOUT_MS,
        )
        .unwrap();
        assert_eq!(handshake_explicit, 2_500);
        assert_eq!(
            cfg_explicit.control_request_timeout,
            std::time::Duration::from_millis(2_500)
        );
        assert_eq!(
            cfg_explicit.session_recovery_timeout,
            std::time::Duration::from_millis(2_500)
        );
    }

    #[tokio::test]
    async fn http_connect_timeout_bounds_stalled_handshake_including_zero_timeout() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let url = format!("http://127.0.0.1:{port}/mcp");
        let accept_task = tokio::spawn(async move {
            let mut held = Vec::new();
            while let Ok((sock, _)) = listener.accept().await {
                held.push(sock);
            }
        });

        let started_explicit = std::time::Instant::now();
        let err_explicit = match connect_http_with_timeout(
            "http-stalled",
            &url,
            &BTreeMap::new(),
            None,
            250,
        )
        .await
        {
            Ok(_) => panic!("stalled HTTP handshake must time out"),
            Err(err) => err,
        };
        assert!(
            err_explicit.contains("timed out after 250ms"),
            "{err_explicit}"
        );
        assert!(started_explicit.elapsed() < std::time::Duration::from_secs(3));

        // Passing timeout_ms = 0 must still apply the default bounded connect/handshake timeout.
        let started_zero = std::time::Instant::now();
        let err_zero = match connect_http_with_default_timeout(
            "http-stalled-zero",
            &url,
            &BTreeMap::new(),
            None,
            0,
            200,
            None,
        )
        .await
        {
            Ok(_) => panic!("stalled HTTP handshake with timeout_ms=0 must use default bound"),
            Err(err) => err,
        };
        assert!(err_zero.contains("timed out after 200ms"), "{err_zero}");
        assert!(started_zero.elapsed() < std::time::Duration::from_secs(3));

        accept_task.abort();
    }
}
