//! Local HTTP server: session API, SSE events, OpenAPI.

pub mod client;
use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Path as AxumPath, Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Sse},
    routing::{delete, get, post, put},
};
use base64::Engine as _;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::broadcast;

use freedas_core::paths::Paths;
use freedas_db::Db;
use freedas_tools::Tool as _;

/// Type of every API error body: status plus `{"error": ...}`.
type ApiError = (StatusCode, Json<Value>);
type ApiResult = Result<Json<Value>, ApiError>;

fn internal(error: impl std::fmt::Display) -> ApiError {
    // Detail stays server-side behind a correlation id; internals never
    // reach the client.
    let id = ulid::Ulid::generate().to_string();
    eprintln!("freedas server: [{id}] {error}");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({"error": "internal error", "id": id})),
    )
}

fn missing(message: impl Into<String>) -> ApiError {
    (
        StatusCode::NOT_FOUND,
        Json(json!({"error": message.into()})),
    )
}

fn bad_request(message: impl Into<String>) -> ApiError {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({"error": message.into()})),
    )
}

fn conflict(message: impl Into<String>) -> ApiError {
    (StatusCode::CONFLICT, Json(json!({"error": message.into()})))
}

fn freedas_error_code(error: &freedas_core::FreedasError) -> Option<&'static str> {
    match error {
        freedas_core::FreedasError::QuotaExceeded(_) => Some("quota_exceeded"),
        freedas_core::FreedasError::BudgetExceeded => Some("budget_exceeded"),
        _ => None,
    }
}

fn api_error_from_freedas(error: freedas_core::FreedasError) -> ApiError {
    let status = match &error {
        freedas_core::FreedasError::QuotaExceeded(_) => StatusCode::TOO_MANY_REQUESTS,
        freedas_core::FreedasError::BudgetExceeded => StatusCode::PAYMENT_REQUIRED,
        freedas_core::FreedasError::PermissionDenied { .. } => StatusCode::FORBIDDEN,
        _ => return internal(error),
    };
    let mut body = json!({"error": error.to_string()});
    if let Some(code) = freedas_error_code(&error)
        && let Some(obj) = body.as_object_mut()
    {
        obj.insert("code".into(), json!(code));
    }
    (status, Json(body))
}

/// 409 while a session has a live run; transcript mutations must not
/// interleave with it.
fn ensure_idle(s: &AppState, id: &str) -> Result<(), ApiError> {
    if s.aborts.lock().expect("aborts").contains_key(id) {
        return Err(conflict(format!("session {id} has a run in progress")));
    }
    Ok(())
}

type SteerQueue = Arc<std::sync::Mutex<std::collections::VecDeque<freedas_session::SteerMessage>>>;
type SteerMap = Arc<std::sync::Mutex<std::collections::HashMap<String, SteerQueue>>>;

#[derive(Clone, Debug, PartialEq, Eq)]
enum WatchedPathStamp {
    Missing,
    #[cfg(unix)]
    File {
        len: u64,
        modified: Option<std::time::SystemTime>,
        ino: u64,
        ctime: i64,
        ctime_nsec: i64,
    },
    #[cfg(not(unix))]
    File {
        len: u64,
        modified: Option<std::time::SystemTime>,
    },
}

fn stamp_watched_path(path: &std::path::Path) -> WatchedPathStamp {
    match std::fs::metadata(path) {
        Ok(meta) => {
            let len = meta.len();
            let modified = meta.modified().ok();
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                WatchedPathStamp::File {
                    len,
                    modified,
                    ino: meta.ino(),
                    ctime: meta.ctime(),
                    ctime_nsec: meta.ctime_nsec(),
                }
            }
            #[cfg(not(unix))]
            {
                WatchedPathStamp::File { len, modified }
            }
        }
        Err(_) => WatchedPathStamp::Missing,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ConfigCacheKey {
    explicit_config: Option<String>,
    ancestors: bool,
    profile_env: Option<String>,
    model_env: Option<String>,
    trust_env: Option<String>,
    org_cache_second: Option<i64>,
    watched: Vec<(std::path::PathBuf, WatchedPathStamp)>,
}

#[derive(Clone, Debug)]
struct CachedEffectiveConfig {
    key: ConfigCacheKey,
    config: freedas_core::config::Config,
}

fn capture_config_cache_key(paths: &Paths, disable_project: bool) -> ConfigCacheKey {
    let explicit_config = std::env::var("FREEDAS_CONFIG").ok();
    let ancestors = std::env::var("FREEDAS_CONFIG_ANCESTORS")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let profile_env = std::env::var("FREEDAS_PROFILE").ok();
    let model_env = std::env::var("FREEDAS_MODEL").ok();
    let trust_env = std::env::var("FREEDAS_TRUST_PROJECT_CODE").ok();

    let mut watched_paths = Vec::new();
    let mut org_cache_second = None;
    if let Some(explicit) = &explicit_config {
        watched_paths.push(std::path::PathBuf::from(explicit));
    } else {
        watched_paths.push(std::path::PathBuf::from("/etc/freedas/freedas.json"));
        watched_paths.push(std::path::PathBuf::from("/etc/freedas/freedas.jsonc"));
        watched_paths.push(paths.global_config());
        watched_paths.push(paths.config_dir.join("freedas.jsonc"));
        let org_cache = paths.cache_dir.join("org-settings.json");
        if matches!(
            stamp_watched_path(&org_cache),
            WatchedPathStamp::File { .. }
        ) {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(i64::MAX);
            org_cache_second = Some(now);
        }
        watched_paths.push(org_cache);
        watched_paths.push(paths.trusted_projects_file());
        if !disable_project {
            let mut dirs = Vec::new();
            let mut cur = paths.project_root.clone();
            loop {
                dirs.push(cur.clone());
                if !ancestors {
                    break;
                }
                match cur.parent() {
                    Some(parent) => cur = parent.to_path_buf(),
                    None => break,
                }
            }
            dirs.reverse();
            for dir in &dirs {
                watched_paths.push(dir.join("freedas.json"));
                watched_paths.push(dir.join("freedas.jsonc"));
            }
            for dir in &dirs {
                watched_paths.push(dir.join(".freedas").join("freedas.json"));
                watched_paths.push(dir.join(".freedas").join("freedas.jsonc"));
            }
        }
    }

    let watched = watched_paths
        .into_iter()
        .map(|p| {
            let stamp = stamp_watched_path(&p);
            (p, stamp)
        })
        .collect();

    ConfigCacheKey {
        explicit_config,
        ancestors,
        profile_env,
        model_env,
        trust_env,
        org_cache_second,
        watched,
    }
}

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Db>,
    pub paths: Paths,
    pub bus: broadcast::Sender<Value>,
    /// Cancellation tokens for runs started from the API.
    pub aborts: Arc<
        std::sync::Mutex<
            std::collections::HashMap<String, Arc<tokio_util::sync::CancellationToken>>,
        >,
    >,
    /// Live steering queues for active runs, keyed by session id.
    pub steers: SteerMap,
    /// Permission requests waiting on a client reply; the key is a generated
    /// permission id.
    pub pending_perms: Arc<std::sync::Mutex<std::collections::HashMap<String, PendingPerm>>>,
    /// Structured question asks waiting on a client reply; the key is a
    /// generated question id.
    pub pending_questions:
        Arc<std::sync::Mutex<std::collections::HashMap<String, PendingQuestion>>>,
    /// Monotonic ids plus a bounded replay buffer for SSE `Last-Event-ID`.
    events: EventLog,
    /// Serializes config read-modify-write cycles.
    config_lock: Arc<tokio::sync::Mutex<()>>,
    /// Cached parsed config keyed by watched config path metadata + env inputs.
    config_cache: Arc<std::sync::Mutex<Option<CachedEffectiveConfig>>>,
    #[cfg(test)]
    config_load_count: Arc<std::sync::atomic::AtomicUsize>,
    /// Config loading options (project config toggle, `--profile`, `--config` overrides).
    config_options: freedas_core::config::LoadOptions,
    /// Signalled on Ctrl-C / SIGTERM so open SSE streams exit promptly.
    pub shutdown: tokio_util::sync::CancellationToken,
}

impl AppState {
    pub fn new(db: Arc<Db>, paths: Paths) -> Self {
        let (bus, _) = broadcast::channel(1024);
        Self {
            db,
            paths,
            bus,
            aborts: Arc::new(std::sync::Mutex::new(std::collections::HashMap::new())),
            steers: Arc::new(std::sync::Mutex::new(std::collections::HashMap::new())),
            pending_perms: Arc::new(std::sync::Mutex::new(std::collections::HashMap::new())),
            pending_questions: Arc::new(std::sync::Mutex::new(std::collections::HashMap::new())),
            events: EventLog::new(),
            config_lock: Arc::new(tokio::sync::Mutex::new(())),
            config_cache: Arc::new(std::sync::Mutex::new(None)),
            #[cfg(test)]
            config_load_count: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            config_options: freedas_core::config::LoadOptions {
                disable_project: project_config_disabled(),
                ..Default::default()
            },
            shutdown: tokio_util::sync::CancellationToken::new(),
        }
    }

    pub fn with_config_options(mut self, options: freedas_core::config::LoadOptions) -> Self {
        self.config_options = options;
        self.invalidate_config_cache();
        self
    }

    fn invalidate_config_cache(&self) {
        if let Ok(mut guard) = self.config_cache.lock() {
            *guard = None;
        }
    }

    fn load_config(&self) -> Result<freedas_core::config::Config, freedas_core::FreedasError> {
        let key = capture_config_cache_key(&self.paths, self.config_options.disable_project);
        if let Ok(guard) = self.config_cache.lock()
            && let Some(cached) = guard.as_ref()
            && cached.key == key
        {
            return Ok(cached.config.clone());
        }
        #[cfg(test)]
        self.config_load_count
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let cfg = freedas_core::config::load_with_options(&self.paths, &self.config_options)?;
        if let Ok(mut guard) = self.config_cache.lock() {
            *guard = Some(CachedEffectiveConfig {
                key,
                config: cfg.clone(),
            });
        }
        Ok(cfg)
    }

    fn effective_config(&self) -> freedas_core::config::Config {
        self.load_config().unwrap_or_else(|e| {
            eprintln!("config: {e}");
            Default::default()
        })
    }

    fn emit(&self, value: Value) {
        emit(&self.bus, &self.events, value);
    }
}

fn emit(bus: &broadcast::Sender<Value>, events: &EventLog, value: Value) {
    let _ = bus.send(events.push(value));
}

/// Sessions are scoped to the server's project: an ID minted under another
/// project must not read or drive this project's runs, the same guard the
/// CLI applies to `--session`.
fn session_for(s: &AppState, id: &str) -> Result<Option<freedas_db::SessionFull>, ApiError> {
    let Some(full) = s.db.session_full(id).map_err(internal)? else {
        return Ok(None);
    };
    let pid =
        s.db.ensure_project(&s.paths.project_root)
            .map_err(internal)?;
    Ok((full.project_id == pid).then_some(full))
}

/// Bounded ring of recent events tagged with monotonic ids, so an SSE client
/// that reconnects with `Last-Event-ID` can replay what it missed. Holds the
/// last 10,000 events in memory only; there is no DB-backed replay for older
/// events. When `since` predates the retained window, `replay_since` prepends
/// a `server.gap` marker so the client knows it missed history.
#[derive(Clone, Debug)]
struct EventLog {
    inner: Arc<std::sync::Mutex<EventLogInner>>,
}

#[derive(Debug)]
struct EventLogInner {
    /// Ids start at the process start time, so they keep growing across a
    /// restart. A cursor from the previous process is then older than every
    /// id this one issues: the client replays instead of going blind.
    base: u64,
    next: u64,
    entries: std::collections::VecDeque<(u64, Value)>,
}

impl EventLog {
    fn new() -> Self {
        // A million ids per second: far more than the log can hold, and
        // small enough that the ids stay exact in a JavaScript number.
        let base = (freedas_core::paths::now_ms() / 1000).max(0) as u64 * 1_000_000;
        Self {
            inner: Arc::new(std::sync::Mutex::new(EventLogInner {
                base,
                next: 0,
                entries: std::collections::VecDeque::new(),
            })),
        }
    }

    fn push(&self, mut value: Value) -> Value {
        let mut inner = self.inner.lock().expect("event log");
        inner.next += 1;
        let id = inner.base + inner.next;
        if let Value::Object(map) = &mut value {
            map.insert("id".into(), json!(id));
        }
        inner.entries.push_back((id, value.clone()));
        if inner.entries.len() > 10_000 {
            inner.entries.pop_front();
        }
        value
    }

    fn replay_since(&self, id: u64) -> Vec<Value> {
        let inner = self.inner.lock().expect("event log");
        let mut out = Vec::new();
        if let Some((oldest, _)) = inner.entries.front()
            && id != 0
            && id < *oldest
        {
            out.push(json!({"type": "server.gap", "since": id, "next": *oldest}));
        }
        out.extend(
            inner
                .entries
                .iter()
                .filter(|(entry_id, _)| *entry_id > id)
                .map(|(_, value)| value.clone()),
        );
        out
    }
}

/// Server authentication. Auth is enforced when a token or password is
/// configured; the CLI never binds a non-loopback address without a token.
#[derive(Clone, Debug, Default)]
pub struct Auth {
    token: Option<String>,
    password: Option<String>,
    username: String,
    /// Bound to loopback: reject foreign `Host` headers (DNS rebinding).
    loopback_only: bool,
}

impl Auth {
    pub fn new(token: Option<String>, password: Option<String>) -> Self {
        Self {
            token,
            password,
            username: "freedas".into(),
            loopback_only: false,
        }
    }

    pub fn loopback_only(mut self) -> Self {
        self.loopback_only = true;
        self
    }

    fn from_env(loopback_only: bool) -> Self {
        Self {
            token: env_nonempty("FREEDAS_SERVER_TOKEN"),
            password: env_nonempty("FREEDAS_SERVER_PASSWORD"),
            username: env_nonempty("FREEDAS_SERVER_USERNAME").unwrap_or_else(|| "freedas".into()),
            loopback_only,
        }
    }

    fn enabled(&self) -> bool {
        self.token.is_some() || self.password.is_some()
    }

    fn authorized(&self, headers: &HeaderMap) -> bool {
        let value = headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok());
        if let (Some(expected), Some(value)) = (&self.token, value)
            && let Some(got) = value
                .strip_prefix("Bearer ")
                .or_else(|| value.strip_prefix("bearer "))
            && ct_eq(got.trim(), expected)
        {
            return true;
        }
        if let (Some(expected), Some(value)) = (&self.password, value)
            && let Some(encoded) = value
                .strip_prefix("Basic ")
                .or_else(|| value.strip_prefix("basic "))
            && let Ok(raw) = base64::engine::general_purpose::STANDARD.decode(encoded.trim())
            && let Ok(pair) = String::from_utf8(raw)
            && let Some((user, pass)) = pair.split_once(':')
        {
            // Evaluate both halves so the comparison cost does not depend on
            // which one fails.
            return ct_eq(user, &self.username) & ct_eq(pass, expected);
        }
        false
    }
}

fn env_nonempty(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

/// Constant-time compare over SHA-256 digests: comparing hashes hides the
/// expected length that a byte-wise compare would leak through timing.
fn ct_eq(a: &str, b: &str) -> bool {
    use sha2::Digest;
    let da = sha2::Sha256::digest(a.as_bytes());
    let db = sha2::Sha256::digest(b.as_bytes());
    let mut diff = 0u8;
    for (x, y) in da.iter().zip(db.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// True when `host` names a literal loopback interface address (`127.0.0.1`,
/// `::1`, or case-insensitive `localhost`).
fn is_loopback_host(host: &str) -> bool {
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    bare == "127.0.0.1" || bare == "::1" || bare.eq_ignore_ascii_case("localhost")
}

/// Extract the hostname from an HTTP `Host` header (`host`, `host:port`,
/// `[::1]`, or `[::1]:port`), rejecting malformed syntax or non-`u16` ports.
fn parse_host_header(raw: &str) -> Option<&str> {
    let raw = raw.trim();
    if let Some(rest) = raw.strip_prefix('[') {
        let (addr, tail) = rest.split_once(']')?;
        if let Some(port) = tail.strip_prefix(':') {
            port.parse::<u16>().ok()?;
        } else if !tail.is_empty() {
            return None;
        }
        return Some(addr);
    }
    if raw == "::1" {
        return Some(raw);
    }
    if let Some((host, port)) = raw.split_once(':') {
        if host.contains(':') || port.parse::<u16>().is_err() {
            return None;
        }
        return Some(host);
    }
    Some(raw)
}

/// Reject a `Host` header that does not name loopback while the server is
/// bound to loopback. Duplicate `Host` headers are always rejected, and a
/// missing header is suspect too (the rebinding defense only exists for
/// browser-shaped requests, and browsers always send Host);
/// `FREEDAS_SERVER_ALLOW_MISSING_HOST=1` restores the old behavior for
/// HTTP/1.0 clients that cannot send one.
fn host_allowed(headers: &HeaderMap) -> bool {
    let mut hosts = headers.get_all(header::HOST).iter();
    let Some(first) = hosts.next() else {
        return std::env::var("FREEDAS_SERVER_ALLOW_MISSING_HOST").is_ok_and(|v| v == "1");
    };
    if hosts.next().is_some() {
        return false;
    }
    let Ok(raw) = first.to_str() else {
        return false;
    };
    parse_host_header(raw).is_some_and(is_loopback_host)
}

fn is_public_spa_route(method: &axum::http::Method, path: &str) -> bool {
    matches!(*method, axum::http::Method::GET | axum::http::Method::HEAD)
        && matches!(path, "/" | "/index.html" | "/favicon.ico")
}

async fn authorize(
    auth: Auth,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let path = req.uri().path();
    let is_health = path == "/global/health";
    let is_spa_shell = is_public_spa_route(req.method(), path);
    if !is_health {
        if auth.loopback_only && !host_allowed(req.headers()) {
            return (
                StatusCode::FORBIDDEN,
                Json(json!({"error": "host not allowed"})),
            )
                .into_response();
        }
        if !is_spa_shell && auth.enabled() && !auth.authorized(req.headers()) {
            auth_failure_backoff().await;
            let mut response = (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "unauthorized"})),
            )
                .into_response();
            response.headers_mut().insert(
                header::WWW_AUTHENTICATE,
                axum::http::HeaderValue::from_static("Bearer"),
            );
            return response;
        }
    }
    if auth.enabled() && auth.authorized(req.headers()) {
        auth_success();
    }
    next.run(req).await
}

fn auth_success() {
    AUTH_FAILS.store(0, Ordering::Relaxed);
}

static AUTH_FAILS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
use std::sync::atomic::Ordering;

/// Bounded brute-force defense: consecutive auth failures back the response
/// off exponentially (100ms → 3.2s cap) and are logged without credential
/// material. A successful auth resets the counter.
async fn auth_failure_backoff() {
    let n = AUTH_FAILS.fetch_add(1, Ordering::Relaxed).min(5);
    let delay = std::time::Duration::from_millis(100u64 << n);
    eprintln!("freedas server: auth failure #{}", n + 1);
    tokio::time::sleep(delay).await;
}

/// A permission request parked until a client answers: the session it belongs
/// to, what the client has to be told, the id of the `permission.asked`
/// frame, and the channel that unblocks the tool call.
#[derive(Debug)]
pub struct PendingPerm {
    pub session_id: String,
    pub action: String,
    pub resource: String,
    pub preview: Option<String>,
    pub suggested_prefix: Option<Vec<String>>,
    pub danger_reason: Option<String>,
    /// Event id of the `permission.asked` frame. A client that connects
    /// later is told about the ask again unless it already saw this id.
    pub event_id: u64,
    pub reply: std::sync::mpsc::Sender<freedas_session::ApprovalDecision>,
}

impl PendingPerm {
    /// SSE payload describing this parked ask.
    fn event_json(&self, perm_id: &str) -> Value {
        permission_asked_payload(
            &self.session_id,
            perm_id,
            &self.action,
            &self.resource,
            self.preview.as_deref(),
            self.suggested_prefix.as_deref(),
            self.danger_reason.as_deref(),
        )
    }
}

fn permission_asked_payload(
    session_id: &str,
    perm_id: &str,
    action: &str,
    resource: &str,
    preview: Option<&str>,
    suggested_prefix: Option<&[String]>,
    danger_reason: Option<&str>,
) -> Value {
    let mut obj = json!({
        "type": "permission.asked",
        "sessionID": session_id,
        "permissionID": perm_id,
        "action": action,
        "resource": resource,
    });
    if let Some(map) = obj.as_object_mut() {
        if let Some(p) = preview {
            map.insert("preview".into(), json!(p));
        }
        if let Some(prefix) = suggested_prefix {
            map.insert("suggested_prefix".into(), json!(prefix));
        }
        if let Some(reason) = danger_reason {
            map.insert("danger_reason".into(), json!(reason));
        }
    }
    obj
}

/// A structured question ask parked until a client answers.
#[derive(Debug)]
pub struct PendingQuestion {
    pub session_id: String,
    pub prompt: freedas_tools::QuestionPrompt,
    pub event_id: u64,
    pub reply: std::sync::mpsc::Sender<freedas_tools::QuestionReply>,
}

impl PendingQuestion {
    fn event_json(&self, question_id: &str) -> Value {
        question_asked_payload(&self.session_id, question_id, &self.prompt)
    }
}

fn question_asked_payload(
    session_id: &str,
    question_id: &str,
    prompt: &freedas_tools::QuestionPrompt,
) -> Value {
    json!({
        "type": "question.asked",
        "sessionID": session_id,
        "questionID": question_id,
        "prompt": prompt,
    })
}

/// Answers pending permissions for a session with `Reject`; used when a run is
/// aborted or its session deleted so a parked tool never waits forever.
fn drain_pending(
    pending: &Arc<std::sync::Mutex<std::collections::HashMap<String, PendingPerm>>>,
    session_id: &str,
) {
    let mut pending = pending.lock().expect("pending_perms");
    let ids: Vec<String> = pending
        .iter()
        .filter(|(_, perm)| perm.session_id == session_id)
        .map(|(id, _)| id.clone())
        .collect();
    for id in ids {
        if let Some(perm) = pending.remove(&id) {
            let _ = perm.reply.send(freedas_session::ApprovalDecision::Reject);
        }
    }
}

/// Answers pending structured questions for a session with `Declined`.
fn drain_pending_questions(
    pending: &Arc<std::sync::Mutex<std::collections::HashMap<String, PendingQuestion>>>,
    session_id: &str,
) {
    let mut pending = pending.lock().expect("pending_questions");
    let ids: Vec<String> = pending
        .iter()
        .filter(|(_, q)| q.session_id == session_id)
        .map(|(id, _)| id.clone())
        .collect();
    for id in ids {
        if let Some(q) = pending.remove(&id) {
            let _ = q.reply.send(freedas_tools::QuestionReply::Declined);
        }
    }
}

/// Approver that surfaces permission and question asks as SSE events and parks
/// the tool call until a client posts a reply, the run is aborted, or it times out.
#[derive(Debug)]
struct SseApprover {
    session_id: String,
    bus: broadcast::Sender<Value>,
    events: EventLog,
    pending: AppStatePendingPerms,
    pending_questions: AppStatePendingQuestions,
    paths: Paths,
}
type AppStatePendingPerms = Arc<std::sync::Mutex<std::collections::HashMap<String, PendingPerm>>>;
type AppStatePendingQuestions =
    Arc<std::sync::Mutex<std::collections::HashMap<String, PendingQuestion>>>;

const PERMISSION_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(600);

fn wait_for_reply<T>(rx: std::sync::mpsc::Receiver<T>, fallback: T) -> T {
    // The reply arrives on a plain channel from another task. `block_in_place`
    // keeps the async worker from stalling; on a single-threaded runtime
    // there is no worker to hand off to, so wait directly.
    let wait = || rx.recv_timeout(PERMISSION_TIMEOUT).unwrap_or(fallback);
    let multi_thread = tokio::runtime::Handle::try_current()
        .map(|h| h.runtime_flavor() == tokio::runtime::RuntimeFlavor::MultiThread)
        .unwrap_or(false);
    if multi_thread {
        tokio::task::block_in_place(wait)
    } else {
        wait()
    }
}

impl freedas_session::InteractiveApprover for SseApprover {
    fn ask_permission(
        &self,
        request: &freedas_session::PermissionRequest,
    ) -> freedas_session::ApprovalDecision {
        let perm_id = format!("perm_{}", ulid::Ulid::generate());
        let (tx, rx) = std::sync::mpsc::channel();
        // Assign the event id before the ask goes out: the parked entry
        // carries it so a client that connects later knows whether it already
        // saw this ask. The entry is in place before the event is sent, so a
        // fast reply always finds it.
        let event = self.events.push(permission_asked_payload(
            &self.session_id,
            &perm_id,
            &request.action,
            &request.resource,
            request.preview.as_deref(),
            request.suggested_prefix.as_deref(),
            request.danger_reason.as_deref(),
        ));
        let event_id = event.get("id").and_then(Value::as_u64).unwrap_or(0);
        self.pending.lock().expect("pending_perms").insert(
            perm_id.clone(),
            PendingPerm {
                session_id: self.session_id.clone(),
                action: request.action.clone(),
                resource: request.resource.clone(),
                preview: request.preview.clone(),
                suggested_prefix: request.suggested_prefix.clone(),
                danger_reason: request.danger_reason.clone(),
                event_id,
                reply: tx,
            },
        );
        let _ = self.bus.send(event);
        let decision = wait_for_reply(rx, freedas_session::ApprovalDecision::Reject);
        // Timeouts and stray replies must not leave an entry behind; an abort
        // may already have drained it.
        if let Ok(mut pending) = self.pending.lock()
            && pending
                .get(&perm_id)
                .map(|perm| perm.session_id == self.session_id)
                .unwrap_or(false)
        {
            pending.remove(&perm_id);
        }
        let mut replied = json!({
            "type": "permission.replied",
            "sessionID": self.session_id,
            "permissionID": perm_id,
            "response": decision.label(),
        });
        if let freedas_session::ApprovalDecision::AllowPrefix(prefix) = &decision
            && let Some(map) = replied.as_object_mut()
        {
            map.insert("prefix".into(), json!(prefix));
        }
        if let Some(fb) = decision.feedback()
            && let Some(map) = replied.as_object_mut()
        {
            map.insert("feedback".into(), json!(fb));
        }
        emit(&self.bus, &self.events, replied);
        decision
    }

    fn ask_question(&self, prompt: &freedas_tools::QuestionPrompt) -> freedas_tools::QuestionReply {
        let qid = format!("qst_{}", ulid::Ulid::generate());
        let (tx, rx) = std::sync::mpsc::channel();
        let event = self
            .events
            .push(question_asked_payload(&self.session_id, &qid, prompt));
        let event_id = event.get("id").and_then(Value::as_u64).unwrap_or(0);
        self.pending_questions
            .lock()
            .expect("pending_questions")
            .insert(
                qid.clone(),
                PendingQuestion {
                    session_id: self.session_id.clone(),
                    prompt: prompt.clone(),
                    event_id,
                    reply: tx,
                },
            );
        let _ = self.bus.send(event);
        let reply = wait_for_reply(rx, freedas_tools::QuestionReply::Declined);
        if let Ok(mut pending) = self.pending_questions.lock()
            && pending
                .get(&qid)
                .map(|q| q.session_id == self.session_id)
                .unwrap_or(false)
        {
            pending.remove(&qid);
        }
        let (response, declined) = match &reply {
            freedas_tools::QuestionReply::Answered(r) => (Some(r.clone()), r.declined),
            freedas_tools::QuestionReply::Approved => (None, false),
            freedas_tools::QuestionReply::Declined => (None, true),
        };
        let mut answered = json!({
            "type": "question.answered",
            "sessionID": self.session_id,
            "questionID": qid,
            "declined": declined,
        });
        if let Some(r) = response
            && let Some(map) = answered.as_object_mut()
        {
            map.insert("response".into(), json!(r));
        }
        emit(&self.bus, &self.events, answered);
        reply
    }

    fn elicit(
        &self,
        request: &freedas_mcp::ElicitationRequest,
    ) -> freedas_mcp::ElicitationResponse {
        match request {
            freedas_mcp::ElicitationRequest::Url {
                server,
                message,
                url,
                ..
            } => {
                let req = freedas_session::PermissionRequest::new(
                    "mcp_elicitation",
                    &format!("{server}: {message}"),
                    Some(url),
                );
                match self.ask_permission(&req) {
                    freedas_session::ApprovalDecision::Once
                    | freedas_session::ApprovalDecision::Always
                    | freedas_session::ApprovalDecision::AllowPrefix(_) => {
                        freedas_mcp::ElicitationResponse::accept(None)
                    }
                    freedas_session::ApprovalDecision::Reject
                    | freedas_session::ApprovalDecision::RejectWithFeedback(_) => {
                        freedas_mcp::ElicitationResponse::decline()
                    }
                }
            }
            freedas_mcp::ElicitationRequest::Form {
                server,
                message,
                requested_schema,
            } => {
                let prompt = freedas_session::interactive::elicitation_form_prompt(
                    server,
                    message,
                    requested_schema,
                );
                let reply = self.ask_question(&prompt);
                freedas_session::interactive::resolve_elicitation_form_reply(
                    requested_schema,
                    reply,
                )
            }
        }
    }

    fn remember(&self, action: &str, resource: &str) {
        let _ = freedas_core::config::remember_rule(&self.paths, action, resource);
    }
}

impl freedas_tools::PermissionApprover for SseApprover {
    fn ask(&self, action: &str, resource: &str) -> freedas_tools::PermissionReply {
        self.ask_preview(action, resource, None)
    }

    fn ask_preview(
        &self,
        action: &str,
        resource: &str,
        preview: Option<&str>,
    ) -> freedas_tools::PermissionReply {
        self.ask_preview_with_feedback(action, resource, preview).0
    }

    fn ask_preview_with_feedback(
        &self,
        action: &str,
        resource: &str,
        preview: Option<&str>,
    ) -> (freedas_tools::PermissionReply, Option<String>) {
        use freedas_session::InteractiveApprover as _;
        let request = freedas_session::PermissionRequest::new(action, resource, preview);
        let decision = self.ask_permission(&request);
        let feedback = decision.feedback().map(str::to_string);
        let reply = match &decision {
            freedas_session::ApprovalDecision::AllowPrefix(prefix) => {
                if request.action == "bash"
                    && request.danger_reason.is_none()
                    && !prefix.is_empty()
                    && !freedas_tools::execpolicy::is_banned_prefix_suggestion(prefix)
                    && freedas_session::interactive::prefix_matches_command(
                        prefix,
                        &request.resource,
                    )
                {
                    let rules_path =
                        freedas_tools::execpolicy::default_rules_path(&self.paths.config_dir);
                    let _ = freedas_tools::execpolicy::append_prefix_rule(&rules_path, prefix);
                }
                freedas_tools::PermissionReply::Once
            }
            freedas_session::ApprovalDecision::Always if !request.can_remember() => {
                freedas_tools::PermissionReply::Once
            }
            other => other.as_reply(),
        };
        (reply, feedback)
    }

    fn ask_question(&self, prompt: &freedas_tools::QuestionPrompt) -> freedas_tools::QuestionReply {
        <Self as freedas_session::InteractiveApprover>::ask_question(self, prompt)
    }

    fn remember(&self, action: &str, resource: &str) {
        <Self as freedas_session::InteractiveApprover>::remember(self, action, resource);
    }
}

pub fn app(db: Arc<Db>, paths: Paths) -> Router {
    app_with_auth(db, paths, Auth::from_env(false))
}

fn accepts_gzip(headers: &HeaderMap) -> bool {
    headers
        .get_all(header::ACCEPT_ENCODING)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|s| s.split(','))
        .any(|part| {
            let mut segs = part.split(';').map(str::trim);
            let Some(enc) = segs.next() else {
                return false;
            };
            if !enc.eq_ignore_ascii_case("gzip") {
                return false;
            }
            !segs.any(|param| {
                param
                    .strip_prefix("q=")
                    .or_else(|| param.strip_prefix("Q="))
                    .and_then(|q| q.trim().parse::<f32>().ok())
                    .is_some_and(|q| q <= 0.0)
            })
        })
}

/// Compute the base64 SHA-256 CSP source token (`'sha256-...'`) for an inline
/// style or script block.
#[cfg(test)]
fn sha256_csp_source(bytes: &[u8]) -> String {
    use sha2::Digest;
    let digest = sha2::Sha256::digest(bytes);
    format!(
        "'sha256-{}'",
        base64::engine::general_purpose::STANDARD.encode(digest)
    )
}

/// Extract the exact text between `<{tag}>` and `</{tag}>` from embedded HTML.
#[cfg(test)]
fn extract_inline_block<'a>(html: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = html.find(&open)? + open.len();
    let end = html[start..].find(&close)? + start;
    Some(&html[start..end])
}

/// Exact HTTP Content-Security-Policy header for the embedded SPA, built from
/// the build-time `<style>` and `<script>` SHA-256 digests.
fn spa_csp_header() -> &'static str {
    static CSP: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CSP.get_or_init(|| {
        format!(
            "default-src 'self'; style-src 'self' {}; script-src 'self' {}; connect-src 'self'; img-src 'self' data:; object-src 'none'; base-uri 'self'; frame-ancestors 'none'",
            freedas_web::INDEX_HTML_STYLE_CSP,
            freedas_web::INDEX_HTML_SCRIPT_CSP
        )
    })
}

/// The SPA with hardening headers: no framing, no sniffing, no referer, no
/// cache (the page embeds session views that should not persist on disk).
async fn spa(headers: HeaderMap) -> axum::response::Response {
    let base_headers = [
        (header::CONTENT_SECURITY_POLICY.as_str(), spa_csp_header()),
        (header::X_CONTENT_TYPE_OPTIONS.as_str(), "nosniff"),
        (header::REFERRER_POLICY.as_str(), "no-referrer"),
        (header::CACHE_CONTROL.as_str(), "no-store"),
        ("x-frame-options", "DENY"),
        (header::VARY.as_str(), "Accept-Encoding"),
    ];
    if accepts_gzip(&headers) {
        (
            base_headers,
            [
                (header::CONTENT_TYPE.as_str(), "text/html; charset=utf-8"),
                (header::CONTENT_ENCODING.as_str(), "gzip"),
            ],
            freedas_web::INDEX_HTML_GZ,
        )
            .into_response()
    } else {
        (
            base_headers,
            axum::response::Html(freedas_web::index_html_decompressed()),
        )
            .into_response()
    }
}

async fn favicon() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "image/svg+xml"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\"><rect width=\"16\" height=\"16\" rx=\"3\" fill=\"#0f1110\"/><path d=\"M5 4h6v2H7v1.5h3v2H7V12H5V4z\" fill=\"#8fbf8a\"/></svg>",
    )
}

pub fn app_with_auth(db: Arc<Db>, paths: Paths, auth: Auth) -> Router {
    router(AppState::new(db, paths), auth)
}

pub fn app_with_options(
    db: Arc<Db>,
    paths: Paths,
    auth: Auth,
    config_options: freedas_core::config::LoadOptions,
) -> Router {
    router(
        AppState::new(db, paths).with_config_options(config_options),
        auth,
    )
}

fn router(state: AppState, auth: Auth) -> Router {
    let auth_required = auth.enabled();
    let prompt_routes = Router::new()
        .route(
            "/session/{id}/message",
            get(list_messages).post(post_message),
        )
        .route("/session/{id}/prompt_async", post(prompt_async))
        .route("/session/{id}/steer", post(steer_session))
        .layer(axum::extract::DefaultBodyLimit::max(32 * 1024 * 1024));
    Router::new()
        .route("/", get(spa))
        .route("/index.html", get(spa))
        .route("/favicon.ico", get(favicon))
        .route("/global/health", get(move || health(auth_required)))
        .route("/doc", get(openapi_doc))
        .route("/project", get(list_projects))
        .route("/project/current", get(current_project))
        .route("/path", get(paths_info))
        .route("/vcs", get(vcs_info))
        .route("/session", get(list_sessions).post(create_session))
        .route("/session/status", get(sessions_status))
        .route("/session/usage", get(sessions_usage))
        .route("/stats/quota", get(stats_quota))
        .route(
            "/session/{id}",
            get(get_session)
                .delete(delete_session)
                .patch(rename_session),
        )
        .merge(prompt_routes)
        .route("/session/{id}/archive", post(archive_session))
        .route("/session/{id}/unarchive", post(unarchive_session))
        .route("/session/{id}/children", get(list_children))
        .route("/session/{id}/todo", get(list_todos))
        .route("/session/{id}/summarize", post(summarize_session))
        .route("/session/{id}/init", post(init_agents_md))
        .route("/session/{id}/shell", post(shell_session))
        .route("/session/{id}/fork", post(fork_session))
        .route("/session/{id}/abort", post(abort_session))
        .route("/session/{id}/usage", get(session_usage))
        .route("/session/{id}/revert", post(revert_session))
        .route("/session/{id}/permissions/{perm}", post(reply_permission))
        .route("/session/{id}/questions/{qid}", post(reply_question))
        .route("/session/{id}/status", get(session_status))
        .route("/session/{id}/unrevert", post(unrevert_session))
        .route("/session/{id}/diff", get(session_diff))
        .route("/config", get(get_config).patch(patch_config))
        .route("/agent", get(list_agents))
        .route("/model", get(list_models))
        .route("/event", get(sse_events))
        .route("/global/event", get(sse_events))
        .route("/command", get(list_commands))
        .route("/session/{id}/command", post(post_command))
        .route("/find", get(find_text))
        .route("/find/file", get(find_file))
        .route("/find/symbol", get(find_symbol))
        .route("/file", get(list_files))
        .route("/file/content", get(file_content))
        .route("/file/status", get(file_status))
        .route("/lsp", get(lsp_status))
        .route("/formatter", get(formatter_status))
        .route("/provider", get(list_providers))
        .route("/provider/auth", get(provider_auth))
        .route("/auth/{id}", put(set_auth))
        .route("/mcp", get(list_mcp).post(add_mcp))
        .route("/mcp/{name}", delete(delete_mcp))
        .route("/skill", get(get_collection))
        .route("/plugin", get(get_collection))
        .route("/memory", get(get_collection).post(create_memory))
        .route("/memory/{id}", delete(delete_named_resource))
        .with_state(state)
        .layer(axum::middleware::from_fn(
            move |req: axum::extract::Request, next: axum::middleware::Next| {
                let auth = auth.clone();
                async move { authorize(auth, req, next).await }
            },
        ))
}

/// `FREEDAS_DISABLE_PROJECT_CONFIG` skips project-layer config for server/ACP
/// just as the CLI does.
fn project_config_disabled() -> bool {
    std::env::var("FREEDAS_DISABLE_PROJECT_CONFIG")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// Whether `.freedas/commands` and similar repo-sourced content may load:
/// honors `trust_project_code` and `FREEDAS_TRUST_PROJECT_CODE`, defaulting
/// to untrusted when config cannot be read.
fn project_content_trusted(s: &AppState) -> bool {
    s.load_config()
        .map(|c| c.trust_project_code)
        .unwrap_or(false)
}

async fn health(auth_required: bool) -> Json<Value> {
    Json(json!({
        "healthy": true,
        "version": env!("CARGO_PKG_VERSION"),
        "auth_required": auth_required,
    }))
}

#[derive(Deserialize)]
struct PageQuery {
    #[serde(default)]
    limit: Option<usize>,
    #[serde(default)]
    all: bool,
    #[serde(default)]
    archived: bool,
}

async fn list_sessions(State(s): State<AppState>, Query(q): Query<PageQuery>) -> ApiResult {
    let pid =
        s.db.ensure_project(&s.paths.project_root)
            .map_err(internal)?;
    // Client-supplied limit is a cap, not a scan licence.
    let rows =
        s.db.list_sessions_filtered(&pid, q.limit.unwrap_or(50).min(500), q.all, q.archived)
            .map_err(internal)?;
    let aborts = s.aborts.lock().expect("aborts").clone();
    let mut items = Vec::with_capacity(rows.len());
    for r in &rows {
        let status = if aborts.contains_key(&r.id) {
            "busy"
        } else {
            r.status.as_str()
        };
        let can_redo = s.db.has_redo(&r.id).map_err(internal)?;
        items.push(json!({
            "id": r.id, "title": r.title, "agent": r.agent, "status": status,
            "parentID": r.parent_id,
            "archived": r.archived,
            "can_redo": can_redo,
            "createdAt": r.created_at, "updatedAt": r.updated_at
        }));
    }
    Ok(Json(json!(items)))
}

#[derive(Deserialize)]
struct CreateSession {
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    agent: Option<String>,
}

async fn create_session(State(s): State<AppState>, Json(body): Json<CreateSession>) -> ApiResult {
    let pid =
        s.db.ensure_project(&s.paths.project_root)
            .map_err(internal)?;
    if let Some(name) = &body.agent {
        let agents =
            freedas_agent::merged_agents(&s.paths.project_root, project_content_trusted(&s));
        if freedas_agent::find(&agents, name).is_none() {
            return Err(bad_request(format!("unknown agent: {name}")));
        }
    }
    let default_agent = if body.agent.is_none() {
        s.effective_config().default_agent
    } else {
        "build".to_string()
    };
    let id =
        s.db.create_session(
            &pid,
            body.agent.as_deref().unwrap_or(&default_agent),
            body.title.as_deref().unwrap_or("New session"),
            None,
        )
        .map_err(internal)?;
    s.emit(json!({"type": "session.created", "sessionID": id}));
    Ok(Json(json!({"id": id})))
}

async fn get_session(State(s): State<AppState>, AxumPath(id): AxumPath<String>) -> ApiResult {
    let messages = s.db.list_messages(&id).map_err(internal)?;
    let Some(full) = session_for(&s, &id)? else {
        return Err(missing(format!("session {id} not found")));
    };
    let can_redo = s.db.has_redo(&id).map_err(internal)?;
    let busy = s.aborts.lock().expect("aborts").contains_key(&id);
    Ok(Json(json!({
        "id": full.id,
        "projectID": full.project_id,
        "parentID": full.parent_id,
        "title": full.title,
        "agent": full.agent,
        "model": {
            "provider": full.model_provider,
            "id": full.model_id,
            "variant": full.model_variant,
        },
        "workspaceID": full.workspace_id,
        "status": if busy { "busy" } else { full.status.as_str() },
        "archived": full.archived,
        "can_redo": can_redo,
        "metadata": serde_json::from_str::<Value>(&full.metadata).unwrap_or_default(),
        "createdAt": full.created_at,
        "updatedAt": full.updated_at,
        "messageCount": messages.len(),
    })))
}

async fn delete_session(State(s): State<AppState>, AxumPath(id): AxumPath<String>) -> ApiResult {
    if session_for(&s, &id)?.is_none() {
        return Err(missing(format!("session {id} not found")));
    }
    // Cancel first: once the row is gone `abort` 404s, leaving the live run
    // unkillable and writing into a deleted transcript.
    if let Some(token) = s.aborts.lock().expect("aborts").get(&id) {
        token.cancel();
    }
    drain_pending(&s.pending_perms, &id);
    drain_pending_questions(&s.pending_questions, &id);
    let deleted = s.db.delete_session(&id).map_err(internal)?;
    s.emit(json!({"type": "session.deleted", "sessionID": id}));
    Ok(Json(json!({"deleted": deleted})))
}

#[derive(Deserialize)]
struct RenameBody {
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    archived: Option<bool>,
}

async fn rename_session(
    State(s): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Json(body): Json<RenameBody>,
) -> ApiResult {
    if session_for(&s, &id)?.is_none() {
        return Err(missing(format!("session {id} not found")));
    }
    if let Some(archived) = body.archived {
        s.db.set_session_archived(&id, archived).map_err(internal)?;
    }
    let title = body.title.unwrap_or_default();
    if !title.is_empty() || body.archived.is_none() {
        s.db.rename_session(&id, &title).map_err(internal)?;
    }
    s.emit(json!({
        "type": "session.updated",
        "sessionID": id,
        "title": title,
        "archived": body.archived,
    }));
    Ok(Json(
        json!({"id": id, "title": title, "archived": body.archived}),
    ))
}

async fn archive_session(State(s): State<AppState>, AxumPath(id): AxumPath<String>) -> ApiResult {
    if session_for(&s, &id)?.is_none() {
        return Err(missing(format!("session {id} not found")));
    }
    ensure_idle(&s, &id)?;
    s.db.set_session_archived(&id, true).map_err(internal)?;
    s.emit(json!({"type": "session.updated", "sessionID": id, "archived": true}));
    Ok(Json(json!({"id": id, "archived": true})))
}

async fn unarchive_session(State(s): State<AppState>, AxumPath(id): AxumPath<String>) -> ApiResult {
    if session_for(&s, &id)?.is_none() {
        return Err(missing(format!("session {id} not found")));
    }
    s.db.set_session_archived(&id, false).map_err(internal)?;
    s.emit(json!({"type": "session.updated", "sessionID": id, "archived": false}));
    Ok(Json(json!({"id": id, "archived": false})))
}

#[derive(Deserialize)]
#[serde(untagged)]
enum IncomingImage {
    DataUrl(String),
    Struct {
        #[serde(default)]
        media_type: Option<String>,
        #[serde(default)]
        data_base64: Option<String>,
        #[serde(default, alias = "url")]
        data_url: Option<String>,
    },
}

fn normalize_image_mime(raw: &str) -> Option<&'static str> {
    let trimmed = raw.trim();
    if trimmed.eq_ignore_ascii_case("image/png") {
        Some("image/png")
    } else if trimmed.eq_ignore_ascii_case("image/jpeg")
        || trimmed.eq_ignore_ascii_case("image/jpg")
    {
        Some("image/jpeg")
    } else if trimmed.eq_ignore_ascii_case("image/webp") {
        Some("image/webp")
    } else if trimmed.eq_ignore_ascii_case("image/gif") {
        Some("image/gif")
    } else {
        None
    }
}

fn parse_data_url(raw: &str) -> Option<(&str, &str)> {
    let trimmed = raw.trim();
    if !freedas_core::starts_with_ascii_ci(trimmed, "data:") {
        return None;
    }
    let rest = &trimmed[5..];
    let (meta, data) = rest.split_once(',')?;
    if meta.len() < 7 || !meta[meta.len() - 7..].eq_ignore_ascii_case(";base64") {
        return None;
    }
    let mime = meta[..meta.len() - 7].trim();
    Some((mime, data))
}

fn parse_incoming_images(
    raw: Vec<IncomingImage>,
) -> Result<Vec<freedas_provider::ImageInput>, ApiError> {
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    if raw.len() > freedas_provider::MAX_IMAGE_COUNT {
        return Err(bad_request(format!(
            "at most {} images allowed per message",
            freedas_provider::MAX_IMAGE_COUNT
        )));
    }
    let mut out = Vec::with_capacity(raw.len());
    let mut total_bytes: usize = 0;
    for item in raw {
        let (mime_raw, b64_raw) = match &item {
            IncomingImage::DataUrl(s) => parse_data_url(s).ok_or_else(|| {
                bad_request("invalid image data URL (expected data:<mime>;base64,...)")
            })?,
            IncomingImage::Struct {
                media_type,
                data_base64,
                data_url,
            } => {
                if let Some(url) = data_url.as_deref() {
                    parse_data_url(url).ok_or_else(|| {
                        bad_request("invalid image data_url (expected data:<mime>;base64,...)")
                    })?
                } else if let (Some(mime), Some(b64)) =
                    (media_type.as_deref(), data_base64.as_deref())
                {
                    if let Some(parsed) = parse_data_url(b64) {
                        parsed
                    } else {
                        (mime, b64)
                    }
                } else {
                    return Err(bad_request(
                        "image requires media_type + data_base64 or data_url",
                    ));
                }
            }
        };
        let media_type = normalize_image_mime(mime_raw).ok_or_else(|| {
            bad_request("unsupported image format (expected png, jpeg, webp, or gif)")
        })?;
        let cleaned: String = b64_raw
            .chars()
            .filter(|c| !c.is_ascii_whitespace())
            .collect();
        if cleaned.is_empty() {
            return Err(bad_request("empty image payload"));
        }
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(&cleaned)
            .map_err(|_| bad_request("invalid base64 image data"))?;
        if decoded.is_empty() {
            return Err(bad_request("empty image payload"));
        }
        if decoded.len() as u64 > freedas_provider::MAX_IMAGE_BYTES {
            return Err(bad_request(format!(
                "image exceeds {} MiB limit",
                freedas_provider::MAX_IMAGE_BYTES / (1024 * 1024)
            )));
        }
        total_bytes = total_bytes.saturating_add(decoded.len());
        if total_bytes > freedas_provider::MAX_TOTAL_IMAGE_BYTES {
            return Err(bad_request(format!(
                "combined image payload exceeds {} MiB limit",
                freedas_provider::MAX_TOTAL_IMAGE_BYTES / (1024 * 1024)
            )));
        }
        out.push(freedas_provider::ImageInput {
            media_type: media_type.to_string(),
            data_base64: cleaned,
        });
    }
    Ok(out)
}

#[derive(Deserialize)]
struct SteerBody {
    #[serde(default)]
    text: String,
    #[serde(default)]
    images: Vec<IncomingImage>,
}

async fn steer_session(
    State(s): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Json(body): Json<SteerBody>,
) -> ApiResult {
    if session_for(&s, &id)?.is_none() {
        return Err(missing(format!("session {id} not found")));
    }
    let msg = body.text.trim().to_string();
    let images = parse_incoming_images(body.images)?;
    if msg.is_empty() && images.is_empty() {
        return Err(bad_request("text or images required"));
    }
    if msg.len() > 16 * 1024 {
        return Err(bad_request("text exceeds 16 KiB"));
    }
    let queue = s.steers.lock().expect("steers").get(&id).cloned();
    let Some(queue) = queue else {
        return Err(conflict(format!("session {id} has no active run to steer")));
    };
    {
        let mut guard = queue.lock().expect("steer_queue");
        if guard.len() >= 32 {
            return Err(conflict("steer queue is full"));
        }
        guard.push_back(freedas_session::SteerMessage {
            text: msg.clone(),
            images,
            image_paths: Vec::new(),
        });
    }
    let display = if msg.is_empty() {
        "[image]".to_string()
    } else {
        msg
    };
    s.emit(json!({"type": "session.steered", "sessionID": id, "text": display}));
    Ok(Json(json!({"ok": true, "sessionID": id, "queued": true})))
}

async fn list_messages(State(s): State<AppState>, AxumPath(id): AxumPath<String>) -> ApiResult {
    if session_for(&s, &id)?.is_none() {
        return Err(missing(format!("session {id} not found")));
    }
    let mut out = Vec::new();
    let msgs = s.db.list_messages(&id).map_err(internal)?;
    let parts_by_msg = s.db.list_parts_for_session(&id).map_err(internal)?;
    for m in msgs {
        let parts = parts_by_msg.get(&m.id).map(Vec::as_slice).unwrap_or(&[]);
        let metadata: Value = serde_json::from_str(&m.metadata).unwrap_or(Value::Null);
        let mut info = json!({
            "id": m.id,
            "role": m.role,
            "createdAt": m.created_at,
            "model": m.model.as_deref().and_then(|t| serde_json::from_str::<Value>(t).ok()),
            "router": metadata.get("router").cloned(),
        });
        if metadata.get("compaction").and_then(|v| v.as_bool()) == Some(true)
            && let Some(obj) = info.as_object_mut()
        {
            obj.insert("compaction".into(), json!(true));
            if let Some(keep_id) = metadata
                .get("keep_from_message_id")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
            {
                obj.insert("keepFromMessageID".into(), json!(keep_id));
                obj.insert("keep_from_message_id".into(), json!(keep_id));
            }
        }
        out.push(json!({
            "info": info,
            "parts": parts.iter().map(|p| json!({"id": p.id, "type": p.kind, "data": serde_json::from_str::<Value>(&p.data).unwrap_or_default()})).collect::<Vec<_>>()
        }));
    }
    Ok(Json(json!(out)))
}

#[derive(Deserialize)]
struct PostMessage {
    #[serde(default)]
    text: Option<String>,
    /// Auto-approve actions that are not explicitly denied.
    #[serde(default)]
    auto: bool,
    /// Ask even for actions an allow rule covers (mutually exclusive with
    /// `auto` in the CLI).
    #[serde(default)]
    manual: bool,
    /// Override the agent for this turn (e.g. `plan`, `build`).
    #[serde(default)]
    agent: Option<String>,
    /// Collaboration mode for this turn (`default` or `plan`).
    #[serde(default)]
    collab_mode: Option<String>,
    /// Alias for `collab_mode` matching `RunOpts::collaboration_mode`.
    #[serde(default)]
    collaboration_mode: Option<String>,
    /// Pin a model for this run only.
    #[serde(default)]
    model: Option<String>,
    /// Reasoning variant for the pinned model.
    #[serde(default)]
    variant: Option<String>,
    /// Optional JSON Schema enforcing structured final output.
    #[serde(default)]
    output_schema: Option<Value>,
    /// Optional persistent session goal reminder.
    #[serde(default)]
    goal: Option<String>,
    /// Optional image attachments (`ImageInput` objects or base64 data URLs).
    #[serde(default)]
    images: Vec<IncomingImage>,
}

/// Options for one prompt run. Grouped so the spawn sites stay readable.
#[derive(Default)]
struct RunRequest {
    text: String,
    auto: bool,
    manual: bool,
    agent: Option<String>,
    collaboration_mode: freedas_session::interactive::CollaborationMode,
    model: Option<String>,
    variant: Option<String>,
    output_schema: Option<Value>,
    goal: Option<String>,
    images: Vec<freedas_provider::ImageInput>,
}

/// Owns a live run's bookkeeping; dropped when the task finishes *or panics*.
/// Without it a panic strands the aborts entry (session reads "busy" forever,
/// every later prompt 409s) and emits no terminal event.
struct RunGuard {
    aborts: Arc<
        std::sync::Mutex<
            std::collections::HashMap<String, Arc<tokio_util::sync::CancellationToken>>,
        >,
    >,
    steers: SteerMap,
    pending: Arc<std::sync::Mutex<std::collections::HashMap<String, PendingPerm>>>,
    pending_questions: AppStatePendingQuestions,
    bus: broadcast::Sender<Value>,
    events: EventLog,
    id: String,
    token: Arc<tokio_util::sync::CancellationToken>,
    settled: std::sync::atomic::AtomicBool,
}

impl Drop for RunGuard {
    fn drop(&mut self) {
        // Only the run that inserted this token may remove it (a later run's
        // token is never cleared by a finishing predecessor).
        if let Ok(mut aborts) = self.aborts.lock()
            && aborts
                .get(&self.id)
                .map(|token| Arc::ptr_eq(token, &self.token))
                .unwrap_or(false)
        {
            aborts.remove(&self.id);
            if let Ok(mut steers) = self.steers.lock() {
                steers.remove(&self.id);
            }
        }
        // Parked permission asks and questions must not outlive the run.
        if let Ok(mut pending) = self.pending.lock() {
            let ids: Vec<String> = pending
                .iter()
                .filter(|(_, perm)| perm.session_id == self.id)
                .map(|(id, _)| id.clone())
                .collect();
            for id in ids {
                if let Some(perm) = pending.remove(&id) {
                    let _ = perm.reply.send(freedas_session::ApprovalDecision::Reject);
                }
            }
        }
        if let Ok(mut pending_q) = self.pending_questions.lock() {
            let ids: Vec<String> = pending_q
                .iter()
                .filter(|(_, q)| q.session_id == self.id)
                .map(|(id, _)| id.clone())
                .collect();
            for id in ids {
                if let Some(q) = pending_q.remove(&id) {
                    let _ = q.reply.send(freedas_tools::QuestionReply::Declined);
                }
            }
        }
        if !self.settled.load(std::sync::atomic::Ordering::Relaxed) {
            emit(
                &self.bus,
                &self.events,
                json!({
                    "type": "session.error",
                    "sessionID": self.id,
                    "error": "run aborted unexpectedly",
                }),
            );
        }
        emit(
            &self.bus,
            &self.events,
            json!({"type": "session.idle", "sessionID": self.id}),
        );
    }
}

/// Spawn the agent run for a prompt. Returns `409` when the session already
/// has a live run, so two prompts cannot interleave in one transcript. Shared
/// by the prompt endpoints so they stream the same events on the bus.
fn spawn_run(s: &AppState, id: String, request: RunRequest) -> Result<(), ApiError> {
    let RunRequest {
        text,
        auto,
        manual,
        agent,
        collaboration_mode,
        model,
        variant,
        output_schema,
        goal,
        images,
    } = request;
    if auto && manual {
        return Err(bad_request("auto and manual are mutually exclusive"));
    }
    // A typo'd agent must fail loudly: the fallback is the unrestricted
    // build agent, which silently widens permissions.
    if let Some(name) = &agent {
        let agents =
            freedas_agent::merged_agents(&s.paths.project_root, project_content_trusted(s));
        if freedas_agent::find(&agents, name).is_none() {
            return Err(bad_request(format!("unknown agent: {name}")));
        }
    }
    let cancel = Arc::new(tokio_util::sync::CancellationToken::new());
    let steer_queue = Arc::new(std::sync::Mutex::new(std::collections::VecDeque::new()));
    {
        let mut aborts = s.aborts.lock().expect("aborts");
        if aborts.contains_key(&id) {
            return Err((
                StatusCode::CONFLICT,
                Json(json!({"error": "session already running", "sessionID": id})),
            ));
        }
        aborts.insert(id.clone(), cancel.clone());
        s.steers
            .lock()
            .expect("steers")
            .insert(id.clone(), steer_queue.clone());
    }
    // Name the session from its first prompt, like the CLI does.
    if let Ok(pid) = s.db.ensure_project(&s.paths.project_root)
        && let Ok(rows) = s.db.list_sessions(&pid, 200)
        && let Some(row) = rows.iter().find(|r| r.id == id)
        && row.title == "New session"
    {
        let title: String = if text.trim().is_empty() && !images.is_empty() {
            format!("[{} image(s)]", images.len())
        } else {
            text.chars().take(80).collect()
        };
        if !title.is_empty() && s.db.rename_session(&id, &title).is_ok() {
            s.emit(json!({"type": "session.updated", "sessionID": id, "title": title}));
        }
    }
    // The runner records the user message itself. The event that tells the
    // clients to refetch is emitted with the first progress chunk, which
    // comes after the message row exists: emitting it here would make every
    // client refetch a transcript that does not have the prompt yet.

    // Run the agent for this session and stream events on the bus.
    let db = s.db.clone();
    let paths = s.paths.clone();
    let config_options = s.config_options.clone();
    let bus = s.bus.clone();
    let events = s.events.clone();
    let session_id = id.clone();
    let aborts = s.aborts.clone();
    let steers = s.steers.clone();
    let pending = s.pending_perms.clone();
    let pending_questions = s.pending_questions.clone();
    tokio::spawn(async move {
        let guard = RunGuard {
            aborts: aborts.clone(),
            steers: steers.clone(),
            pending: pending.clone(),
            pending_questions: pending_questions.clone(),
            bus: bus.clone(),
            events: events.clone(),
            id: session_id.clone(),
            token: cancel.clone(),
            settled: false.into(),
        };
        let cfg =
            freedas_core::config::load_with_options(&paths, &config_options).unwrap_or_else(|e| {
                eprintln!("config: {e}");
                Default::default()
            });
        let agent = agent
            .or_else(|| {
                db.ensure_project(&paths.project_root)
                    .ok()
                    .and_then(|pid| db.list_sessions(&pid, 50).ok())
                    .and_then(|rows| rows.into_iter().find(|r| r.id == session_id))
                    .map(|r| r.agent)
            })
            .unwrap_or_else(|| cfg.default_agent.clone());
        let effective_auto = auto
            || (!manual && cfg.permission_mode == freedas_core::config::PermissionMode::Bypass);
        let effective_manual =
            manual || (!auto && cfg.permission_mode == freedas_core::config::PermissionMode::Ask);
        let effective_variant = variant.or_else(|| cfg.variant.clone());
        let is_plan_turn = collaboration_mode.is_plan() || agent == "plan" || agent == "plan-quick";
        let agent_for_event = agent.clone();
        let runner =
            freedas_session::Runner::with_configured_catalog(db, paths.clone(), cfg.clone());
        let sse_approver = Arc::new(SseApprover {
            session_id: session_id.clone(),
            bus: bus.clone(),
            events: events.clone(),
            pending: pending.clone(),
            pending_questions: pending_questions.clone(),
            paths: paths.clone(),
        });
        let run_events: freedas_session::RunEventSink = {
            let bus = bus.clone();
            let events = events.clone();
            let session_id = session_id.clone();
            Arc::new(move |ev: &freedas_session::RunEvent| match ev {
                freedas_session::RunEvent::PermissionResolved {
                    action,
                    resource,
                    persisted_prefix: Some(prefix),
                    ..
                } => {
                    emit(
                        &bus,
                        &events,
                        json!({
                            "type": "permission.prefix_persisted",
                            "sessionID": session_id,
                            "action": action,
                            "resource": resource,
                            "prefix": prefix,
                        }),
                    );
                }
                freedas_session::RunEvent::Warning { message, source } => {
                    let mut payload = json!({
                        "type": "session.marker",
                        "sessionID": session_id,
                        "marker": format!("warning: {message}"),
                    });
                    if let Some(source) = source.as_deref()
                        && let Some(obj) = payload.as_object_mut()
                    {
                        obj.insert("source".into(), json!(source));
                    }
                    emit(&bus, &events, payload);
                }
                _ => {}
            })
        };
        emit(
            &bus,
            &events,
            json!({"type": "session.status", "sessionID": session_id, "status": "busy"}),
        );
        let result = runner
            .run_task_opts(
                freedas_session::RunOpts {
                    project_root: paths.project_root.clone(),
                    agent,
                    model,
                    prompt: text,
                    auto: effective_auto,
                    manual: effective_manual,
                    workspace: cfg.workspace.clone(),
                    session_id: Some(session_id.clone()),
                    title: None,
                    variant: effective_variant,
                    depth: 0,
                    parent_id: None,
                    review_mode: false,
                    progress: Some({
                        let bus = bus.clone();
                        let events = events.clone();
                        let session_id = session_id.clone();
                        let announced =
                            std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                        std::sync::Arc::new(move |chunk: String| {
                            // The first progress chunk means the runner wrote
                            // the user message: the transcript has it now.
                            if !announced.swap(true, std::sync::atomic::Ordering::SeqCst) {
                                emit(
                                    &bus,
                                    &events,
                                    json!({"type": "message.updated", "sessionID": session_id}),
                                );
                            }
                            if let Some(marker) = chunk.strip_prefix('\u{1}') {
                                // Warnings are forwarded through RunEvent::Warning with source metadata.
                                if !marker.starts_with("warning: ") {
                                    emit(
                                        &bus,
                                        &events,
                                        json!({
                                            "type": "session.marker",
                                            "sessionID": session_id,
                                            "marker": marker,
                                        }),
                                    );
                                }
                            } else if let Some(json) = chunk.strip_prefix('\u{2}') {
                                // Tool results were leaking into text deltas as
                                // raw \u{2}-prefixed JSON.
                                if let Ok(mut v) = serde_json::from_str::<serde_json::Value>(json) {
                                    v["type"] = "tool.result".into();
                                    v["sessionID"] = session_id.clone().into();
                                    emit(&bus, &events, v);
                                }
                            } else if let Some(t) = chunk.strip_prefix('\u{3}') {
                                // Reasoning deltas carry their own part type so
                                // clients never render them as assistant text.
                                emit(
                                    &bus,
                                    &events,
                                    json!({
                                        "type": "message.part.delta",
                                        "sessionID": session_id,
                                        "part": {"type": "reasoning", "text": t},
                                    }),
                                );
                            } else {
                                emit(
                                    &bus,
                                    &events,
                                    json!({
                                        "type": "message.part.delta",
                                        "sessionID": session_id,
                                        "text": chunk,
                                    }),
                                );
                            }
                        })
                    }),
                    headless: false,
                    mcp_disabled: Vec::new(),
                    approver: Some(sse_approver.clone()),
                    interactive: Some(sse_approver),
                    events: Some(run_events),
                    session_rules: Default::default(),
                    images,
                    output_schema,
                    steer_queue: Some(steer_queue),
                    goal,
                    collaboration_mode,
                    ..Default::default()
                },
                (*cancel).clone(),
            )
            .await;
        match result {
            Ok(r) => {
                emit(
                    &bus,
                    &events,
                    json!({
                        "type": "message.part.updated",
                        "sessionID": session_id,
                        "text": r.text,
                        "completed": r.completed,
                        "blocked": r.blocked,
                        "agent": agent_for_event,
                        "collab_mode": collaboration_mode.label(),
                        "plan_mode": is_plan_turn,
                    }),
                );
            }
            Err(freedas_core::FreedasError::Cancelled) => {
                emit(
                    &bus,
                    &events,
                    json!({
                        "type": "session.stopped",
                        "sessionID": session_id,
                    }),
                );
            }
            Err(e) => {
                let mut payload = json!({
                    "type": "session.error",
                    "sessionID": session_id,
                    "error": e.to_string(),
                });
                if let Some(code) = freedas_error_code(&e)
                    && let Some(obj) = payload.as_object_mut()
                {
                    obj.insert("code".into(), json!(code));
                }
                emit(&bus, &events, payload);
            }
        }
        // Normal end: the guard emits session.idle (and would have emitted
        // session.error first had the task unwound).
        guard
            .settled
            .store(true, std::sync::atomic::Ordering::Relaxed);
    });
    Ok(())
}

fn build_run_request(body: PostMessage) -> Result<RunRequest, ApiError> {
    let text = body.text.unwrap_or_default();
    let images = parse_incoming_images(body.images)?;
    if text.trim().is_empty() && images.is_empty() {
        return Err(bad_request("text or images required"));
    }
    let collaboration_mode = match body
        .collab_mode
        .as_deref()
        .or(body.collaboration_mode.as_deref())
    {
        Some(raw) => freedas_session::interactive::CollaborationMode::parse(raw)
            .ok_or_else(|| bad_request(format!("unknown collab_mode: {raw}")))?,
        None => freedas_session::interactive::CollaborationMode::Default,
    };
    Ok(RunRequest {
        text,
        auto: body.auto,
        manual: body.manual,
        agent: body.agent,
        collaboration_mode,
        model: body.model,
        variant: body.variant,
        output_schema: body.output_schema,
        goal: body.goal,
        images,
    })
}

/// Admit a prompt and return immediately; the run streams on `/event`. The
/// user message is written by the runner, so this response cannot carry its id
/// - watch `message.updated` for it.
async fn post_message(
    State(s): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Json(body): Json<PostMessage>,
) -> ApiResult {
    if session_for(&s, &id)?.is_none() {
        return Err(missing(format!("session {id} not found")));
    }
    let req = build_run_request(body)?;
    spawn_run(&s, id.clone(), req)?;
    Ok(Json(json!({
        "info": {"role": "user", "sessionID": id},
        "accepted": true,
        "async": true,
    })))
}

/// Same run as `post_message`; the response returns as soon as the task is
/// spawned, so a client can watch the bus instead of holding the request.
async fn prompt_async(
    State(s): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Json(body): Json<PostMessage>,
) -> ApiResult {
    if session_for(&s, &id)?.is_none() {
        return Err(missing(format!("session {id} not found")));
    }
    let req = build_run_request(body)?;
    spawn_run(&s, id.clone(), req)?;
    Ok(Json(json!({"ok": true, "accepted": true, "sessionID": id})))
}

/// Build a runner with the server's effective config, shared by the
/// session-maintenance endpoints.
fn runner_for(s: &AppState) -> freedas_session::Runner {
    let cfg = s.effective_config();
    freedas_session::Runner::with_configured_catalog(s.db.clone(), s.paths.clone(), cfg)
}

async fn abort_session(State(s): State<AppState>, AxumPath(id): AxumPath<String>) -> ApiResult {
    if session_for(&s, &id)?.is_none() {
        return Err(missing(format!("session {id} not found")));
    }
    let cancelled = s
        .aborts
        .lock()
        .expect("aborts")
        .get(&id)
        .map(|token| {
            token.cancel();
            true
        })
        .unwrap_or(false);
    // Unblock any tool parked on a permission or question prompt; the run is going away.
    drain_pending(&s.pending_perms, &id);
    drain_pending_questions(&s.pending_questions, &id);
    Ok(Json(json!({"aborted": cancelled})))
}

async fn revert_session(State(s): State<AppState>, AxumPath(id): AxumPath<String>) -> ApiResult {
    if session_for(&s, &id)?.is_none() {
        return Err(missing(format!("session {id} not found")));
    }
    ensure_idle(&s, &id)?;
    let messages = s.db.list_messages(&id).map_err(internal)?;
    let index = messages.iter().rposition(|message| message.role == "user");
    let Some(index) = index else {
        return Err(bad_request("nothing to revert"));
    };
    // `Runner::undo` deletes from this message on and pushes the redo rows
    // itself; the server must not repeat either step.
    let removed = messages.len() - index;
    let runner = runner_for(&s);
    match runner
        .undo(&s.paths.project_root, &id, &messages[index].id)
        .await
    {
        Ok(sha) => {
            let can_redo = s.db.has_redo(&id).unwrap_or(true);
            let note = if sha.is_empty() {
                "removed turn messages (no file changes to restore)"
            } else {
                "files created after the snapshot were removed; redo restores them until the next message"
            };
            s.emit(json!({
                "type": "session.reverted",
                "sessionID": id,
                "restored": sha,
                "removedMessages": removed,
                "can_redo": can_redo,
            }));
            Ok(Json(json!({
                "restored": sha,
                "removedMessages": removed,
                "can_redo": can_redo,
                "note": note,
            })))
        }
        Err(e) => Err(api_error_from_freedas(e)),
    }
}

async fn unrevert_session(State(s): State<AppState>, AxumPath(id): AxumPath<String>) -> ApiResult {
    if session_for(&s, &id)?.is_none() {
        return Err(missing(format!("session {id} not found")));
    }
    ensure_idle(&s, &id)?;
    let runner = runner_for(&s);
    match runner.redo(&s.paths.project_root, &id).await {
        Ok(sha) => {
            let can_redo = s.db.has_redo(&id).unwrap_or(false);
            // Same event as revert: either direction changes the message
            // list, so clients just reload.
            s.emit(json!({
                "type": "session.reverted",
                "sessionID": id,
                "restored": sha,
                "can_redo": can_redo,
            }));
            Ok(Json(json!({"restored": sha, "can_redo": can_redo})))
        }
        Err(e) => Err(api_error_from_freedas(e)),
    }
}

#[derive(Deserialize, Default)]
struct DiffQuery {
    #[serde(default)]
    scope: Option<String>,
}

async fn working_tree_diff(root: &std::path::Path) -> (String, Vec<String>) {
    const MAX_DIFF_LINES: usize = 4000;
    let inside = freedas_git::git_text(&["rev-parse", "--is-inside-work-tree"], root)
        .await
        .map(|t| t.trim() == "true")
        .unwrap_or(false);
    if !inside {
        return (String::new(), Vec::new());
    }
    let mut diff =
        match freedas_git::git_text(&["diff", "--no-color", "--no-ext-diff", "HEAD"], root).await {
            Ok(text) => text,
            Err(_) => {
                // Fresh repo without HEAD: match TUI git_diff_lines cached + unstaged fallback.
                let staged = freedas_git::git_text(
                    &["diff", "--no-color", "--no-ext-diff", "--cached"],
                    root,
                )
                .await
                .unwrap_or_default();
                let unstaged =
                    freedas_git::git_text(&["diff", "--no-color", "--no-ext-diff"], root)
                        .await
                        .unwrap_or_default();
                match (staged.is_empty(), unstaged.is_empty()) {
                    (true, true) => String::new(),
                    (false, true) => staged,
                    (true, false) => unstaged,
                    (false, false) => {
                        let mut combined = staged;
                        if !combined.ends_with('\n') {
                            combined.push('\n');
                        }
                        combined.push_str(&unstaged);
                        combined
                    }
                }
            }
        };
    let mut untracked = Vec::new();
    let budget = MAX_DIFF_LINES.saturating_sub(diff.lines().count());
    if let Ok(out) =
        freedas_git::git(&["ls-files", "--others", "--exclude-standard", "-z"], root).await
        && out.status.success()
    {
        let (paths, lines) = freedas_git::collect_untracked_diffs(root, &out.stdout, budget);
        untracked = paths;
        if !lines.is_empty() {
            if !diff.is_empty() && !diff.ends_with('\n') {
                diff.push('\n');
            }
            diff.push_str(&lines.join("\n"));
            diff.push('\n');
        }
    }
    (diff, untracked)
}

/// Diff for a session: compares shadow-git snapshots when available and falls
/// back to working-tree `git diff HEAD` (plus untracked files) when requested
/// via `?scope=working` or when snapshots have no recorded diff yet.
async fn session_diff(
    State(s): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Query(q): Query<DiffQuery>,
) -> ApiResult {
    let Some(full) = session_for(&s, &id)? else {
        return Err(missing(format!("session {id} not found")));
    };
    let work_tree = full
        .cwd
        .as_deref()
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_dir())
        .unwrap_or_else(|| s.paths.project_root.clone());
    let scope = q.scope.as_deref().unwrap_or("auto");
    let mut diff = String::new();
    let mut untracked: Vec<String> = Vec::new();
    let mut source = "snapshot";

    if scope == "working" {
        (diff, untracked) = working_tree_diff(&work_tree).await;
        source = "working_tree";
    } else {
        let snapshots = s.db.list_snapshot_rows(&id).map_err(internal)?;
        let snap_dir = s.paths.snapshot_dir(&full.project_id);
        let repo = snap_dir.join("repo.git");
        let excludes = snap_dir.join("excludes");
        if !snapshots.is_empty() && repo.exists() {
            let repo_str = repo.to_string_lossy().to_string();
            let first = snapshots[0].commit_sha.as_str();
            if scope == "snapshot" && snapshots.len() >= 2 {
                let last = snapshots[snapshots.len() - 1].commit_sha.as_str();
                diff = freedas_git::git_text(
                    &[
                        "--git-dir",
                        repo_str.as_str(),
                        "diff",
                        "--no-color",
                        "--no-ext-diff",
                        first,
                        last,
                    ],
                    &work_tree,
                )
                .await
                .unwrap_or_default();
            } else {
                // Compare the session's initial snapshot against the working
                // tree via an isolated shadow index so snapshot excludes and
                // untracked files work without a persistent repo.git/index.
                diff = freedas_git::shadow_diff_against_worktree_async(
                    &repo, &excludes, first, &work_tree,
                )
                .await
                .unwrap_or_default();
                if diff.trim().is_empty() && snapshots.len() >= 2 {
                    let last = snapshots[snapshots.len() - 1].commit_sha.as_str();
                    diff = freedas_git::git_text(
                        &[
                            "--git-dir",
                            repo_str.as_str(),
                            "diff",
                            "--no-color",
                            "--no-ext-diff",
                            first,
                            last,
                        ],
                        &work_tree,
                    )
                    .await
                    .unwrap_or_default();
                }
            }
        }
        if scope == "auto" {
            let (wt_diff, wt_untracked) = working_tree_diff(&work_tree).await;
            if diff.trim().is_empty() && !wt_diff.is_empty() {
                diff = wt_diff;
                source = "working_tree";
            }
            if !wt_untracked.is_empty() {
                untracked = wt_untracked;
                if diff.trim().is_empty() {
                    source = "working_tree";
                }
            }
        }
    }

    let files = freedas_git::summarize_diff(&diff);
    Ok(Json(json!({
        "diff": diff,
        "files": files.iter().map(|(p, a, d)| json!({"path": p, "added": a, "removed": d})).collect::<Vec<_>>(),
        "untracked": untracked,
        "source": source,
    })))
}

async fn sessions_usage(State(s): State<AppState>, Query(q): Query<PageQuery>) -> ApiResult {
    let pid =
        s.db.ensure_project(&s.paths.project_root)
            .map_err(internal)?;
    let rows =
        s.db.sessions_usage(&pid, q.limit.unwrap_or(50).min(500), q.all, q.archived)
            .map_err(internal)?;
    let mut map = serde_json::Map::with_capacity(rows.len());
    for (id, input, output, cost) in rows {
        map.insert(
            id.clone(),
            json!({
                "sessionID": id,
                "inputTokens": input,
                "outputTokens": output,
                "costUsd": cost,
            }),
        );
    }
    Ok(Json(Value::Object(map)))
}

async fn session_usage(State(s): State<AppState>, AxumPath(id): AxumPath<String>) -> ApiResult {
    if session_for(&s, &id)?.is_none() {
        return Err(missing(format!("session {id} not found")));
    }
    let (input, output, cost) = s.db.session_usage(&id).map_err(internal)?;
    Ok(Json(json!({
        "sessionID": id,
        "inputTokens": input,
        "outputTokens": output,
        "costUsd": cost,
    })))
}

#[derive(Deserialize, Default)]
struct QuotaQuery {
    #[serde(default)]
    project: bool,
}

fn quota_window_json(
    summary: &freedas_db::UsageWindowSummary,
    turns_cap: Option<u64>,
    tokens_cap: Option<u64>,
    providers: &[(String, freedas_db::UsageWindowSummary)],
    now_ms: i64,
) -> Value {
    let tokens = summary.tokens();
    let provider_rows: Vec<Value> = providers
        .iter()
        .map(|(provider, item)| {
            json!({
                "provider": provider,
                "turns": item.turns,
                "tokens": item.tokens(),
                "input": item.input,
                "output": item.output,
                "cache_read": item.cache_read,
                "cost": item.cost,
                "resets_in_ms": item.resets_in_ms(now_ms),
            })
        })
        .collect();
    json!({
        "turns": summary.turns,
        "turns_cap": turns_cap,
        "turns_remaining": turns_cap.map(|cap| cap.saturating_sub(summary.turns)),
        "tokens": tokens,
        "tokens_cap": tokens_cap,
        "tokens_remaining": tokens_cap.map(|cap| cap.saturating_sub(tokens)),
        "input": summary.input,
        "output": summary.output,
        "cache_read": summary.cache_read,
        "cost": summary.cost,
        "resets_in_ms": summary.resets_in_ms(now_ms),
        "providers": provider_rows,
    })
}

async fn stats_quota(State(s): State<AppState>, Query(q): Query<QuotaQuery>) -> ApiResult {
    let project_id = if q.project {
        Some(
            s.db.ensure_project(&s.paths.project_root)
                .map_err(internal)?,
        )
    } else {
        None
    };
    let pid = project_id.as_deref();
    let now_ms = freedas_core::paths::now_ms();
    let w5 =
        s.db.usage_window_at(now_ms, freedas_db::WINDOW_5H_MS, None, pid)
            .map_err(internal)?;
    let w7 =
        s.db.usage_window_at(now_ms, freedas_db::WINDOW_7D_MS, None, pid)
            .map_err(internal)?;
    let p5 =
        s.db.usage_window_providers_at(now_ms, freedas_db::WINDOW_5H_MS, pid)
            .map_err(internal)?;
    let p7 =
        s.db.usage_window_providers_at(now_ms, freedas_db::WINDOW_7D_MS, pid)
            .map_err(internal)?;
    let cfg = s.effective_config();
    let router = &cfg.router;
    Ok(Json(json!({
        "project_scope": project_id.is_some(),
        "windows": {
            "window_5h": quota_window_json(
                &w5,
                router.window_5h_turns,
                router.window_5h_tokens,
                &p5,
                now_ms,
            ),
            "window_7d": quota_window_json(
                &w7,
                router.weekly_turns,
                router.weekly_tokens,
                &p7,
                now_ms,
            ),
        },
        "caps": {
            "budget_usd": router.budget_usd,
            "window_5h_tokens": router.window_5h_tokens,
            "weekly_tokens": router.weekly_tokens,
            "window_5h_turns": router.window_5h_turns,
            "weekly_turns": router.weekly_turns,
        },
    })))
}

#[derive(Deserialize)]
struct ForkBody {
    #[serde(default)]
    message_id: Option<String>,
}

async fn fork_session(
    State(s): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Json(body): Json<ForkBody>,
) -> ApiResult {
    if session_for(&s, &id)?.is_none() {
        return Err(missing(format!("session {id} not found")));
    }
    if let Some(mid) = body.message_id.as_deref() {
        let messages = s.db.list_messages(&id).map_err(internal)?;
        if !messages.iter().any(|m| m.id == mid) {
            return Err(bad_request(format!("unknown message {mid}")));
        }
    }
    let pid =
        s.db.ensure_project(&s.paths.project_root)
            .map_err(internal)?;
    let new_id =
        s.db.fork_session(&pid, &id, body.message_id.as_deref())
            .map_err(internal)?;
    s.emit(json!({"type": "session.created", "sessionID": new_id}));
    Ok(Json(json!({"id": new_id})))
}

async fn get_config(State(s): State<AppState>) -> ApiResult {
    let cfg = s.effective_config();
    let value = serde_json::to_value(cfg).map_err(internal)?;
    Ok(Json(redact_config(value)))
}

/// Mask credentials before the effective config leaves the process. Values
/// under secret-looking keys and every MCP header/environment entry are
/// replaced; non-secret settings stay readable.
fn redact_config(mut value: Value) -> Value {
    fn secret_key(key: &str) -> bool {
        const KEYS: &[&str] = &[
            "api_key",
            "apikey",
            "token",
            "secret",
            "password",
            "credential",
        ];
        KEYS.iter().any(|k| freedas_core::contains_ascii_ci(key, k))
    }
    fn walk(value: &mut Value) {
        match value {
            Value::Object(map) => {
                for (key, entry) in map.iter_mut() {
                    if (key == "environment" || key == "headers" || key == "env")
                        && let Value::Object(entries) = entry
                    {
                        for entry in entries.values_mut() {
                            if entry.is_string() {
                                *entry = json!("[redacted]");
                            }
                        }
                        continue;
                    }
                    if secret_key(key) && entry.is_string() {
                        *entry = json!("[redacted]");
                        continue;
                    }
                    walk(entry);
                }
            }
            Value::Array(items) => {
                for item in items {
                    walk(item);
                }
            }
            _ => {}
        }
    }
    walk(&mut value);
    value
}

/// JSON Merge Patch (RFC 7386): objects merge recursively, `null` removes a
/// key, anything else replaces. Unlike the config *layer* merge, a PATCH does
/// not concatenate arrays - the caller sent the value it wants.
fn merge_patch(base: &mut Value, patch: Value) {
    match (base, patch) {
        (Value::Object(b), Value::Object(p)) => {
            for (k, v) in p {
                if v.is_null() {
                    b.remove(&k);
                } else if let Some(existing) = b.get_mut(&k) {
                    merge_patch(existing, v);
                } else {
                    b.insert(k, v);
                }
            }
        }
        (b, p) => *b = p,
    }
}

fn jsonc_existing_object_at(root: &Value, segments: &[&str]) -> bool {
    let mut cur = root;
    for seg in segments {
        let Some(next) = cur.as_object().and_then(|map| map.get(*seg)) else {
            return false;
        };
        cur = next;
    }
    cur.is_object()
}

fn patch_jsonc_body_segments<'a>(
    buf: &mut String,
    prefix: &mut Vec<&'a str>,
    orig_root: &Value,
    map: &'a serde_json::Map<String, Value>,
) -> Result<(), freedas_core::FreedasError> {
    for (k, v) in map {
        if k.is_empty() {
            return Err(freedas_core::FreedasError::Config(
                "config patch key cannot be empty".into(),
            ));
        }
        prefix.push(k.as_str());
        if let Some(child_map) = v.as_object() {
            if !child_map.is_empty() {
                patch_jsonc_body_segments(buf, prefix, orig_root, child_map)?;
            } else if !jsonc_existing_object_at(orig_root, prefix) {
                *buf = freedas_core::config::patch_jsonc_segments(buf, prefix, v)?;
            }
        } else {
            *buf = freedas_core::config::patch_jsonc_segments(buf, prefix, v)?;
        }
        prefix.pop();
    }
    Ok(())
}

/// Atomically write a config file with `0600` permissions (and `0700` parent
/// when creating or tightening directories).
async fn write_private_config(path: &std::path::Path, content: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        tokio::fs::create_dir_all(parent).await?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Ok(meta) = tokio::fs::metadata(parent).await
                && meta.permissions().mode() & 0o077 != 0
            {
                let _ = tokio::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700))
                    .await;
            }
        }
    }
    let owned_path = path.to_path_buf();
    let owned_bytes = content.as_bytes().to_vec();
    tokio::task::spawn_blocking(move || freedas_core::write_atomic_0600(&owned_path, &owned_bytes))
        .await
        .map_err(std::io::Error::other)?
}

const MAX_SERVER_CONFIG_BYTES: usize = 4 * 1024 * 1024;
const MAX_SERVER_COMMAND_BYTES: usize = 1024 * 1024;
const MAX_AGENTS_MD_BYTES: usize = 2 * 1024 * 1024;

async fn read_jsonc_object(path: &std::path::Path) -> Result<(String, Value), ApiError> {
    let owned = path.to_path_buf();
    let read = tokio::task::spawn_blocking(move || {
        freedas_core::read_capped_utf8(&owned, MAX_SERVER_CONFIG_BYTES, true)
    })
    .await
    .map_err(internal)?;
    match read {
        Ok(text) => {
            let root =
                freedas_core::config::parse_jsonc_object_or_empty(&text).map_err(|error| {
                    if error == "expected a JSON object" {
                        bad_request("existing config file is not a JSON object")
                    } else {
                        bad_request(format!("existing config file is invalid JSONC: {error}"))
                    }
                })?;
            Ok((text, root))
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok((String::new(), json!({})))
        }
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::InvalidInput | std::io::ErrorKind::InvalidData
            ) =>
        {
            Err(bad_request(error.to_string()))
        }
        Err(error) => Err(internal(error)),
    }
}

/// Persist a config patch into the active global config file (`freedas.jsonc`
/// if present, otherwise `freedas.json`), atomically with `0600` permissions
/// while preserving existing JSONC comments, then return the redacted effective config.
async fn patch_config(State(s): State<AppState>, Json(body): Json<Value>) -> ApiResult {
    let Some(body_map) = body.as_object() else {
        return Err(bad_request("body must be a JSON object"));
    };
    // Serialize read-modify-write so concurrent PATCHes cannot lose keys.
    let _guard = s.config_lock.lock().await;
    let path = freedas_core::config::loaded_global_config(&s.paths);
    let (source, mut root) = read_jsonc_object(&path).await?;
    let orig_root = root.clone();
    merge_patch(&mut root, body.clone());
    // Reject a patch that would leave a document the loader cannot read or validate.
    let mut config: freedas_core::config::Config = serde_json::from_value(root)
        .map_err(|error| bad_request(format!("invalid config: {error}")))?;
    freedas_core::config::validate_and_normalize(&mut config)
        .map_err(|error| bad_request(error.to_string()))?;

    let updated = if source.is_empty() && body_map.is_empty() {
        "{}\n".to_string()
    } else {
        let mut patched = source.clone();
        let mut prefix = Vec::new();
        patch_jsonc_body_segments(&mut patched, &mut prefix, &orig_root, body_map)
            .map_err(|error| bad_request(error.to_string()))?;
        if source.is_empty() && patched.trim().is_empty() {
            "{}\n".to_string()
        } else {
            patched
        }
    };
    write_private_config(&path, &updated)
        .await
        .map_err(internal)?;
    s.invalidate_config_cache();
    drop(_guard);
    get_config(State(s)).await
}

async fn list_agents(State(s): State<AppState>) -> Json<Value> {
    let agents = freedas_agent::merged_agents(&s.paths.project_root, project_content_trusted(&s));
    Json(json!(
        agents
            .iter()
            .map(|a| json!({"id": a.id, "mode": a.mode, "description": a.description}))
            .collect::<Vec<_>>()
    ))
}

struct CustomCommandFile {
    name: String,
    front: Value,
    body: String,
}

/// Discover non-symlink `.md` custom command files across trusted project and
/// global directories, bounding reads cleanly to `MAX_SERVER_COMMAND_BYTES`.
fn load_custom_command_files(paths: &Paths, trusted: bool) -> Vec<CustomCommandFile> {
    let mut commands = Vec::new();
    let dirs = [
        trusted.then(|| paths.project_root.join(".freedas").join("commands")),
        Some(paths.config_dir.join("commands")),
    ]
    .into_iter()
    .flatten();
    for dir in dirs {
        let Ok(dir_meta) = std::fs::symlink_metadata(&dir) else {
            continue;
        };
        if dir_meta.file_type().is_symlink() || !dir_meta.is_dir() {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        let mut md_paths: Vec<std::path::PathBuf> = entries
            .flatten()
            .filter_map(|e| {
                let ft = e.file_type().ok()?;
                if ft.is_symlink() || !ft.is_file() {
                    return None;
                }
                let p = e.path();
                p.extension().is_some_and(|x| x == "md").then_some(p)
            })
            .collect();
        md_paths.sort();
        for p in md_paths {
            let Ok(text) = freedas_core::read_capped_utf8(&p, MAX_SERVER_COMMAND_BYTES, true)
            else {
                continue;
            };
            let Some(name) = p
                .file_stem()
                .map(|x| x.to_string_lossy().into_owned())
                .filter(|n| !n.is_empty())
            else {
                continue;
            };
            let (front, body) =
                freedas_agent::parse_frontmatter(&text).unwrap_or((json!({}), text));
            commands.push(CustomCommandFile { name, front, body });
        }
    }
    commands
}

async fn list_commands(State(s): State<AppState>) -> Json<Value> {
    let cfg = s.load_config().unwrap_or_default();
    let mut out = Vec::new();
    let trusted = project_content_trusted(&s);
    for cmd in load_custom_command_files(&s.paths, trusted) {
        out.push(json!({
            "name": cmd.name,
            "description": cmd.front["description"].as_str().unwrap_or(""),
            "agent": cmd.front["agent"].as_str(),
            "body": cmd.body,
        }));
    }
    for skill in
        freedas_skill::discover_with(&s.paths.project_root, &cfg.skills, cfg.trust_project_code)
    {
        out.push(json!({
            "name": skill.id,
            "description": skill.description,
            "body": skill.body,
        }));
    }
    // MCP prompts become `/<server>:<prompt>` commands; a short connect budget
    // keeps /command responsive when a server is down.
    let cfg = s.effective_config();
    if let Ok(prompts) = tokio::time::timeout(
        std::time::Duration::from_secs(4),
        freedas_mcp::discover_slash_commands_with_paths(&s.paths, &cfg.mcp, cfg.trust_project_code),
    )
    .await
    {
        for p in prompts {
            out.push(json!({
                "name": p.name,
                "description": p.description,
                "body": null,
                "mcp": true,
                "arguments": p.arguments.iter().map(|a| json!({
                    "name": a.name, "required": a.required,
                })).collect::<Vec<_>>(),
            }));
        }
    }
    Json(json!(out))
}

/// Run a custom command/skill/MCP prompt against a session: expands the body
/// into the session's next prompt. Built-in commands stay TUI-local.
#[derive(Deserialize)]
pub struct CommandBody {
    pub name: String,
    #[serde(default)]
    pub args: String,
}

/// A resolved custom command: body plus the frontmatter fields that change how
/// it runs.
struct ResolvedCommand {
    body: String,
    agent: Option<String>,
    model: Option<String>,
    subtask: bool,
}

async fn post_command(
    State(s): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Json(body): Json<CommandBody>,
) -> ApiResult {
    if session_for(&s, &id)?.is_none() {
        return Err(missing(format!("session {id} not found")));
    }
    // Resolve the named command the same way /command lists it.
    let mut resolved: Option<ResolvedCommand> = None;
    let mut expand_with_args = true;
    let trusted = project_content_trusted(&s);
    let cfg = s.load_config().unwrap_or_default();
    if let Some(cmd) = load_custom_command_files(&s.paths, trusted)
        .into_iter()
        .find(|c| c.name == body.name)
    {
        let field = |key| {
            cmd.front
                .get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_string)
        };
        resolved = Some(ResolvedCommand {
            body: cmd.body,
            agent: field("agent"),
            model: field("model"),
            subtask: cmd
                .front
                .get("subtask")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        });
    }
    if resolved.is_none()
        && let Some(skill) =
            freedas_skill::discover_with(&s.paths.project_root, &cfg.skills, cfg.trust_project_code)
                .into_iter()
                .find(|sk| sk.id == body.name)
    {
        resolved = Some(ResolvedCommand {
            body: skill.body,
            agent: None,
            model: None,
            subtask: false,
        });
    }
    if resolved.is_none() && body.name.contains(':') {
        match tokio::time::timeout(
            std::time::Duration::from_secs(4),
            freedas_mcp::get_slash_prompt_with_paths(
                &s.paths,
                &cfg.mcp,
                cfg.trust_project_code,
                &body.name,
                &body.args,
            ),
        )
        .await
        {
            Ok(Ok(Some(prompt_text))) => {
                expand_with_args = false;
                resolved = Some(ResolvedCommand {
                    body: prompt_text,
                    agent: None,
                    model: None,
                    subtask: false,
                });
            }
            Ok(Ok(None)) => {}
            Ok(Err(err)) => return Err(bad_request(err)),
            Err(_) => {
                return Err(bad_request(format!(
                    "timed out loading MCP prompt {}",
                    body.name
                )));
            }
        }
    }
    let Some(command) = resolved else {
        return Err(missing(format!("unknown command {}", body.name)));
    };
    let text = if expand_with_args {
        freedas_skill::expand_args(&command.body, &body.args)
    } else {
        command.body
    };
    // `subtask: true` runs in a child session, like the TUI does.
    let target = if command.subtask {
        let pid =
            s.db.ensure_project(&s.paths.project_root)
                .map_err(internal)?;
        let child = s.db.fork_session(&pid, &id, None).map_err(internal)?;
        s.emit(json!({"type": "session.created", "sessionID": child}));
        child
    } else {
        id.clone()
    };
    // Frontmatter routing fields must resolve before they are applied; a
    // typo or bogus id in a command file must not reroute the run.
    let agent = match &command.agent {
        Some(a)
            if freedas_agent::find(
                &freedas_agent::merged_agents(&s.paths.project_root, trusted),
                a,
            )
            .is_some() =>
        {
            command.agent.clone()
        }
        Some(a) => {
            return Err(bad_request(format!(
                "unknown agent '{a}' in command {}",
                body.name
            )));
        }
        None => None,
    };
    let model = match &command.model {
        Some(m) => {
            let norm = freedas_core::config::normalize_model_alias(m);
            if freedas_core::config::check_model(norm.as_ref()).is_ok() {
                Some(norm.into_owned())
            } else {
                return Err(bad_request(format!(
                    "invalid model '{m}' in command {}",
                    body.name
                )));
            }
        }
        None => None,
    };
    spawn_run(
        &s,
        target.clone(),
        RunRequest {
            text,
            auto: false,
            manual: false,
            agent,
            model,
            variant: None,
            ..Default::default()
        },
    )?;
    Ok(Json(json!({
        "ok": true,
        "sessionID": target,
        "accepted": true,
        "async": true,
    })))
}

fn project_config_candidates(root: &std::path::Path) -> [std::path::PathBuf; 4] {
    [
        root.join(".freedas").join("freedas.jsonc"),
        root.join(".freedas").join("freedas.json"),
        root.join("freedas.jsonc"),
        root.join("freedas.json"),
    ]
}

fn mcp_project_names(s: &AppState) -> std::collections::HashSet<String> {
    let mut names = std::collections::HashSet::new();
    if s.config_options.disable_project
        || std::env::var_os("FREEDAS_CONFIG").is_some_and(|v| !v.is_empty())
    {
        return names;
    }
    for candidate in project_config_candidates(&s.paths.project_root) {
        let Ok(text) = freedas_core::read_capped_utf8(&candidate, MAX_SERVER_CONFIG_BYTES, true)
        else {
            continue;
        };
        let Ok(Value::Object(obj)) = freedas_core::config::parse_jsonc_value(&text) else {
            continue;
        };
        if let Some(Value::Object(mcp)) = obj.get("mcp") {
            names.extend(mcp.keys().cloned());
        }
    }
    names
}

async fn list_mcp(State(s): State<AppState>) -> Json<Value> {
    let cfg = s.effective_config();
    let servers = freedas_mcp::status_from_config_with_paths(&s.paths, &cfg);
    let project_names = mcp_project_names(&s);
    Json(json!(
        servers
            .iter()
            .map(|x| {
                let scope = if project_names.contains(&x.name) {
                    "project"
                } else {
                    "global"
                };
                json!({
                    "name": x.name,
                    "scope": scope,
                    "state": x.state,
                    "tools": x.tools,
                    "prompts": x.prompts,
                    "error": x.error,
                })
            })
            .collect::<Vec<_>>()
    ))
}

fn json_obj(entries: Vec<(&'static str, Value)>) -> Value {
    let mut map = serde_json::Map::with_capacity(entries.len());
    for (k, v) in entries {
        map.insert(k.to_string(), v);
    }
    Value::Object(map)
}

#[derive(Deserialize)]
struct McpScopeQuery {
    #[serde(default)]
    scope: Option<String>,
}

fn delete_mcp_sync(s: &AppState, name: &str, scope: Option<&str>) -> ApiResult {
    let target_scope = match scope.map(str::trim).filter(|v| !v.is_empty()) {
        None | Some("project") => "project",
        Some("global") => "global",
        Some(_) => return Err(bad_request("scope must be \"project\" or \"global\"")),
    };
    let candidates: Vec<std::path::PathBuf> = if target_scope == "global" {
        vec![
            s.paths.config_dir.join("freedas.jsonc"),
            s.paths.global_config(),
        ]
    } else {
        let root = &s.paths.project_root;
        vec![
            root.join(".freedas").join("freedas.jsonc"),
            root.join(".freedas").join("freedas.json"),
            root.join("freedas.jsonc"),
            root.join("freedas.json"),
        ]
    };
    let mut removed_path = None;
    for candidate in &candidates {
        if !candidate.exists() {
            continue;
        }
        if freedas_core::config::remove_config_segments_from_file(candidate, &["mcp", name])
            .map_err(|error| bad_request(error.to_string()))?
        {
            removed_path = Some(candidate.to_string_lossy().into_owned());
            break;
        }
    }
    let Some(path) = removed_path else {
        return Err(missing(format!(
            "mcp server not found in {target_scope} config"
        )));
    };
    s.invalidate_config_cache();
    if !s.effective_config().mcp.contains_key(name) {
        for suffix in ["", "-refresh", "-token-url"] {
            let _ = freedas_provider::credentials::remove(
                &s.paths.data_dir,
                &format!("mcp-{name}{suffix}"),
            );
        }
    }
    Ok(Json(json_obj(vec![
        ("ok", Value::Bool(true)),
        ("removed", Value::Bool(true)),
        ("name", Value::String(name.to_string())),
        ("scope", Value::String(target_scope.to_string())),
        ("path", Value::String(path)),
    ])))
}

fn list_skills_sync(s: &AppState) -> Value {
    let cfg = s.effective_config();
    let skills =
        freedas_skill::discover_with(&s.paths.project_root, &cfg.skills, cfg.trust_project_code);
    Value::Array(
        skills
            .into_iter()
            .map(|sk| {
                let scope = if sk.source.starts_with(&s.paths.project_root) {
                    "project"
                } else {
                    "global"
                };
                json_obj(vec![
                    ("id", Value::String(sk.id)),
                    ("name", Value::String(sk.name)),
                    ("description", Value::String(sk.description)),
                    ("scope", Value::String(scope.to_string())),
                    ("autoinvoke", Value::Bool(sk.autoinvoke)),
                    ("autogenerated", Value::Bool(sk.autogenerated)),
                    ("shadowed", Value::Bool(sk.shadowed)),
                ])
            })
            .collect(),
    )
}

fn plugin_kind_for_entry(path: &std::path::Path) -> Option<&'static str> {
    if path.is_dir() {
        if path.join("freedas-plugin.json").is_file() {
            return Some("manifest");
        }
        if path.join("plugin.wasm").is_file() {
            return Some("wasm");
        }
        if ["index.js", "index.ts", "plugin.js", "plugin.ts"]
            .iter()
            .any(|name| path.join(name).is_file())
        {
            return Some("js");
        }
        return None;
    }
    match path.extension().and_then(|e| e.to_str()) {
        Some("wasm") => Some("wasm"),
        Some("js" | "ts" | "mjs" | "cjs") => Some("js"),
        _ => None,
    }
}

fn plugin_row(id: &str, kind: &str, scope: &str, configured: bool, has_options: bool) -> Value {
    json_obj(vec![
        ("id", Value::String(id.to_string())),
        ("kind", Value::String(kind.to_string())),
        ("scope", Value::String(scope.to_string())),
        ("configured", Value::Bool(configured)),
        ("has_options", Value::Bool(has_options)),
    ])
}

fn sort_values_by_id(slice: &mut [Value]) {
    for i in 1..slice.len() {
        let mut j = i;
        while j > 0 && slice[j - 1]["id"].as_str() > slice[j]["id"].as_str() {
            slice.swap(j - 1, j);
            j -= 1;
        }
    }
}

fn list_plugins_sync(s: &AppState) -> Value {
    let cfg = s.effective_config();
    let mut out: Vec<Value> = Vec::new();
    for spec in &cfg.plugin {
        let (package, has_options) = match spec {
            freedas_core::config::PluginSpec::Simple(pkg) => (pkg.as_str(), false),
            freedas_core::config::PluginSpec::WithOptions { package, options } => {
                (package.as_str(), !options.is_null())
            }
        };
        if !out
            .iter()
            .any(|v| v["id"].as_str() == Some(package) && v["configured"].as_bool() == Some(true))
        {
            out.push(plugin_row(
                package,
                "configured",
                "config",
                true,
                has_options,
            ));
        }
    }
    for (scope, dir) in [
        (
            "project",
            s.paths.project_root.join(".freedas").join("plugins"),
        ),
        ("global", s.paths.config_dir.join("plugins")),
        ("installed", s.paths.data_dir.join("plugins")),
    ] {
        if scope == "project" && !cfg.trust_project_code {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        let start = out.len();
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(kind) = plugin_kind_for_entry(&path) else {
                continue;
            };
            let id = path
                .file_stem()
                .or_else(|| path.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            if id.is_empty() || out[start..].iter().any(|v| v["id"].as_str() == Some(&id)) {
                continue;
            }
            out.push(plugin_row(&id, kind, scope, false, false));
        }
        sort_values_by_id(&mut out[start..]);
    }
    Value::Array(out)
}

fn list_memories_sync(s: &AppState, q: &PageQuery) -> ApiResult {
    let limit = q.limit.unwrap_or(100).clamp(1, 500);
    let project_scope = if q.all {
        None
    } else {
        Some(
            s.db.ensure_project(&s.paths.project_root)
                .map_err(internal)?,
        )
    };
    let rows =
        s.db.list_memories(project_scope.as_deref(), limit)
            .map_err(internal)?;
    Ok(Json(Value::Array(
        rows.into_iter()
            .map(|(id, kind, text)| {
                json_obj(vec![
                    ("id", Value::String(id)),
                    ("kind", Value::String(kind)),
                    ("text", Value::String(freedas_core::redact::redact(&text))),
                ])
            })
            .collect(),
    )))
}

async fn get_collection(
    State(s): State<AppState>,
    uri: axum::http::Uri,
    Query(q): Query<PageQuery>,
) -> ApiResult {
    match uri.path() {
        "/skill" => Ok(Json(list_skills_sync(&s))),
        "/plugin" => Ok(Json(list_plugins_sync(&s))),
        _ => list_memories_sync(&s, &q),
    }
}

fn create_memory_sync(s: &AppState, body: &Value) -> ApiResult {
    let kind = body
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or("fact")
        .trim();
    if !matches!(kind, "fact" | "preference" | "decision" | "lesson") {
        return Err(bad_request(
            "kind must be one of: fact, preference, decision, lesson",
        ));
    }
    let text = body
        .get("text")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let len = text.chars().count();
    if !(12..=500).contains(&len) {
        return Err(bad_request("memory text must be 12 to 500 characters"));
    }
    if freedas_core::redact::redact(text) != text {
        return Err(bad_request("memory cannot contain secrets or credentials"));
    }
    if s.db.memory_tombstoned(text) {
        return Err(conflict("memory matches a previously forgotten entry"));
    }
    let global = body.get("global").and_then(Value::as_bool).unwrap_or(false);
    let (scope, project_id) = if global {
        ("user", None)
    } else {
        (
            "project",
            Some(
                s.db.ensure_project(&s.paths.project_root)
                    .map_err(internal)?,
            ),
        )
    };
    let id =
        s.db.add_memory(scope, project_id.as_deref(), kind, text, 0.8)
            .map_err(internal)?;
    Ok(Json(json_obj(vec![
        ("ok", Value::Bool(true)),
        ("id", Value::String(id)),
        ("kind", Value::String(kind.to_string())),
        ("scope", Value::String(scope.to_string())),
        ("text", Value::String(text.to_string())),
    ])))
}

async fn create_memory(State(s): State<AppState>, Json(body): Json<Value>) -> ApiResult {
    create_memory_sync(&s, &body)
}

fn delete_memory_sync(s: &AppState, id: &str) -> ApiResult {
    if !s.db.delete_memory(id).map_err(internal)? {
        return Err(missing("memory not found"));
    }
    Ok(Json(json_obj(vec![
        ("ok", Value::Bool(true)),
        ("deleted", Value::Bool(true)),
        ("id", Value::String(id.to_string())),
    ])))
}

async fn delete_mcp(
    State(s): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Query(q): Query<McpScopeQuery>,
) -> ApiResult {
    let name = validate_mcp_server_name(&id)
        .map_err(bad_request)?
        .to_string();
    let _guard = s.config_lock.lock().await;
    delete_mcp_sync(&s, &name, q.scope.as_deref())
}

async fn delete_named_resource(
    State(s): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> ApiResult {
    delete_memory_sync(&s, &id)
}

fn sse_event(value: &Value) -> axum::response::sse::Event {
    let mut event = axum::response::sse::Event::default().data(value.to_string());
    if let Some(id) = value.get("id").and_then(Value::as_u64) {
        event = event.id(id.to_string());
    }
    event
}

async fn sse_events(
    State(s): State<AppState>,
    headers: HeaderMap,
) -> Sse<impl futures::Stream<Item = Result<axum::response::sse::Event, std::convert::Infallible>>>
{
    let last = headers
        .get("last-event-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok());
    // Subscribe before snapshotting so nothing that happens in between is lost;
    // duplicate live ids are skipped below.
    let mut rx = s.bus.subscribe();
    let replay = match last {
        Some(id) => s.events.replay_since(id),
        None => Vec::new(),
    };
    let stream = async_stream::stream! {
        if s.shutdown.is_cancelled() {
            return;
        }
        yield Ok(axum::response::sse::Event::default().data(
            serde_json::to_string(&json!({"type": "server.connected"})).unwrap_or_default(),
        ));
        let mut sent = last.unwrap_or(0);
        let replayed: std::collections::HashSet<u64> = replay
            .iter()
            .filter_map(|event| event.get("id").and_then(Value::as_u64))
            .collect();
        for event in replay {
            sent = sent.max(event.get("id").and_then(Value::as_u64).unwrap_or(0));
            yield Ok(sse_event(&event));
        }
        let mut yielded_parked = std::collections::HashSet::new();
        // A parked permission or question ask this client never saw would leave
        // the run waiting out the ten-minute timeout: hand it over now. The
        // replay above already covered the asks inside the retained window, so
        // only the ones it missed are sent again, and we track those ids so a
        // matching live frame already queued in `rx` is not emitted twice.
        let parked_perms: Vec<(u64, Value)> = s
            .pending_perms
            .lock()
            .expect("pending_perms")
            .iter()
            .map(|(id, perm)| (perm.event_id, perm.event_json(id)))
            .collect();
        let parked_questions: Vec<(u64, Value)> = s
            .pending_questions
            .lock()
            .expect("pending_questions")
            .iter()
            .map(|(id, q)| (q.event_id, q.event_json(id)))
            .collect();
        for (event_id, payload) in parked_perms.into_iter().chain(parked_questions) {
            if event_id <= sent || replayed.contains(&event_id) || !yielded_parked.insert(event_id)
            {
                continue;
            }
            yield Ok(sse_event(&payload));
        }
        loop {
            tokio::select! {
                biased;
                _ = s.shutdown.cancelled() => break,
                msg = rx.recv() => match msg {
                    Ok(event) => {
                        let id = event.get("id").and_then(Value::as_u64).unwrap_or(0);
                        if id <= sent || yielded_parked.remove(&id) {
                            continue;
                        }
                        sent = id;
                        yield Ok(sse_event(&event));
                    }
                    Err(broadcast::error::RecvError::Lagged(dropped)) => {
                        // Stream-only marker: never enters the EventLog and never
                        // moves `sent`, so the client resumes from what it has.
                        yield Ok(sse_event(&json!({
                            "type": "server.lagged",
                            "dropped": dropped,
                        })));
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        }
    };
    Sse::new(stream).keep_alive(axum::response::sse::KeepAlive::default())
}

/// Options for starting the local HTTP server with explicit project paths,
/// database handle, CORS origins, and CLI/profile config options.
#[derive(Clone, Default)]
pub struct ServeOptions {
    pub origins: Vec<String>,
    pub paths: Option<Paths>,
    pub db: Option<Arc<Db>>,
    pub config_options: freedas_core::config::LoadOptions,
}

/// Serve with explicit paths, DB handle, CORS origins, and config load options.
pub async fn serve_with_options(host: &str, port: u16, opts: ServeOptions) -> std::io::Result<()> {
    let host = host.to_string();
    serve_on_own_runtime(move || serve_inner(host, port, opts))
}

/// Serve with CORS for the given origins (empty = no CORS headers).
pub async fn serve_with_cors(host: &str, port: u16, origins: Vec<String>) -> std::io::Result<()> {
    serve_with_options(
        host,
        port,
        ServeOptions {
            origins,
            config_options: freedas_core::config::LoadOptions {
                disable_project: project_config_disabled(),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await
}

/// Run the server on a runtime of its own. The agent run parks on a
/// permission answer, and that wait must not hold the only worker of a
/// single-threaded runtime: the server would stop answering every request,
/// including the permission reply it is waiting for.
fn serve_on_own_runtime<F, Fut>(run: F) -> std::io::Result<()>
where
    F: FnOnce() -> Fut + Send + 'static,
    Fut: std::future::Future<Output = std::io::Result<()>>,
{
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let result = match tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
        {
            Ok(runtime) => runtime.block_on(run()),
            Err(error) => Err(std::io::Error::other(error.to_string())),
        };
        let _ = tx.send(result);
    });
    rx.recv()
        .unwrap_or_else(|_| Err(std::io::Error::other("server thread ended")))
}

async fn serve_inner(host: String, port: u16, opts: ServeOptions) -> std::io::Result<()> {
    let paths = opts
        .paths
        .unwrap_or_else(|| Paths::resolve(std::env::current_dir().unwrap_or_default()));
    let db = match opts.db {
        Some(db) => db,
        None => {
            Arc::new(Db::open(&paths.db_path()).map_err(|e| std::io::Error::other(e.to_string()))?)
        }
    };
    let listener = tokio::net::TcpListener::bind((host.as_str(), port)).await?;
    let addr = listener.local_addr()?;
    let auth = Auth::from_env(is_loopback_host(&host));
    if !is_loopback_host(&host) {
        eprintln!(
            "freedas server: WARNING plain HTTP on a non-loopback bind sends the Bearer token in cleartext; put a TLS-terminating proxy or SSH tunnel in front"
        );
    }
    let state = AppState::new(db, paths).with_config_options(opts.config_options);
    let shutdown = state.clone();
    let origins = opts.origins;
    let mut app = router(state, auth);
    if !origins.is_empty() {
        app = app.layer(axum::middleware::from_fn(
            move |req: axum::extract::Request, next: axum::middleware::Next| {
                let origins = origins.clone();
                async move {
                    use axum::http::{Method, header};
                    let allow = req
                        .headers()
                        .get(header::ORIGIN)
                        .and_then(|v| v.to_str().ok())
                        .filter(|o| origins.iter().any(|x| x == o))
                        .map(str::to_string);
                    let mut resp = if req.method() == Method::OPTIONS {
                        axum::response::Response::new(axum::body::Body::empty())
                    } else {
                        next.run(req).await
                    };
                    if let Some(origin) = allow {
                        let h = resp.headers_mut();
                        if let Ok(value) = axum::http::HeaderValue::from_str(&origin) {
                            h.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, value);
                        }
                        h.insert(
                            header::ACCESS_CONTROL_ALLOW_METHODS,
                            axum::http::HeaderValue::from_static(
                                "GET,POST,PUT,PATCH,DELETE,OPTIONS",
                            ),
                        );
                        h.insert(
                            header::ACCESS_CONTROL_ALLOW_HEADERS,
                            axum::http::HeaderValue::from_static("content-type,authorization"),
                        );
                        h.insert(header::VARY, axum::http::HeaderValue::from_static("origin"));
                    }
                    resp
                }
            },
        ));
    }
    println!("freedas server on http://{addr}");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal(shutdown))
        .await
}

/// Resolves on Ctrl-C or SIGTERM so the listener stops accepting, in-flight
/// requests drain, and the process exits 0 under systemd/launchd.
async fn shutdown_signal(state: AppState) {
    #[cfg(unix)]
    {
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("SIGTERM");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = term.recv() => {}
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
    // A run parked on a permission answer holds a blocking worker: the
    // runtime waits for it, so the process would hang until the ask timed
    // out. Cancel the runs and let the parked asks go.
    let sessions: Vec<String> = state
        .aborts
        .lock()
        .expect("aborts")
        .keys()
        .cloned()
        .collect();
    for id in &sessions {
        drain_pending(&state.pending_perms, id);
        drain_pending_questions(&state.pending_questions, id);
    }
    state.shutdown.cancel();
    for token in state.aborts.lock().expect("aborts").values() {
        token.cancel();
    }
}

pub async fn serve(host: &str, port: u16) -> std::io::Result<()> {
    serve_with_options(
        host,
        port,
        ServeOptions {
            config_options: freedas_core::config::LoadOptions {
                disable_project: project_config_disabled(),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::HeaderMap;
    use axum::response::IntoResponse;
    use futures::StreamExt;
    use tower::ServiceExt;

    /// Read the frames the SSE stream sends before it waits for live events.
    async fn sse_frames(state: AppState, last_event_id: Option<u64>) -> String {
        let mut headers = HeaderMap::new();
        if let Some(id) = last_event_id {
            headers.insert("last-event-id", id.to_string().parse().expect("id"));
        }
        let response = sse_events(State(state), headers).await.into_response();
        let mut stream = response.into_body().into_data_stream();
        let mut text = String::new();
        for _ in 0..4 {
            let chunk =
                tokio::time::timeout(std::time::Duration::from_millis(500), stream.next()).await;
            match chunk {
                Ok(Some(Ok(bytes))) => text.push_str(&String::from_utf8_lossy(&bytes)),
                _ => break,
            }
        }
        text
    }

    fn park_permission(state: &AppState, event_id: u64) {
        let (tx, _rx) = std::sync::mpsc::channel();
        state.pending_perms.lock().expect("pending_perms").insert(
            "perm_1".into(),
            PendingPerm {
                session_id: "ses_1".into(),
                action: "bash".into(),
                resource: "git push".into(),
                preview: None,
                suggested_prefix: Some(vec!["git".into(), "push".into()]),
                danger_reason: None,
                event_id,
                reply: tx,
            },
        );
    }

    /// A client that connects while a permission is parked never saw the
    /// ask: without it the run waits out the ten-minute timeout.
    #[tokio::test]
    async fn a_connecting_client_is_told_about_a_parked_permission() {
        let (_dir, db, paths) = setup();
        let state = AppState::new(db, paths);
        park_permission(&state, 7);
        let text = sse_frames(state, None).await;
        assert!(text.contains("permission.asked"), "{text}");
        assert!(text.contains("perm_1"), "{text}");
        assert!(text.contains("git push"), "{text}");
    }

    #[tokio::test]
    async fn spa_serves_precompressed_gzip_when_accepted_and_plain_html_otherwise() {
        let (_dir, db, paths) = setup();
        let router = app(db, paths);

        let gz_resp = router
            .clone()
            .oneshot(
                axum::http::Request::builder()
                    .uri("/")
                    .header(header::ACCEPT_ENCODING, "deflate, gzip, br")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(gz_resp.status(), StatusCode::OK);
        assert_eq!(
            gz_resp
                .headers()
                .get(header::CONTENT_ENCODING)
                .and_then(|v| v.to_str().ok()),
            Some("gzip")
        );
        let gz_bytes = axum::body::to_bytes(gz_resp.into_body(), usize::MAX)
            .await
            .expect("body");
        assert_eq!(gz_bytes.as_ref(), freedas_web::INDEX_HTML_GZ);

        let plain_resp = router
            .oneshot(
                axum::http::Request::builder()
                    .uri("/")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(plain_resp.status(), StatusCode::OK);
        assert!(plain_resp.headers().get(header::CONTENT_ENCODING).is_none());
        let plain_bytes = axum::body::to_bytes(plain_resp.into_body(), usize::MAX)
            .await
            .expect("body");
        assert_eq!(
            plain_bytes.as_ref(),
            freedas_web::index_html_decompressed().as_bytes()
        );
    }

    /// A client that reconnects with a cursor from a previous server process
    /// must still receive the new events. The ids used to restart at 1, so
    /// every new event was below the client's cursor and silently dropped.
    #[tokio::test]
    async fn a_cursor_from_a_previous_process_does_not_blind_the_client() {
        let (_dir, db, paths) = setup();
        let state = AppState::new(db, paths);
        let emitter = state.clone();
        let mut headers = HeaderMap::new();
        headers.insert("last-event-id", "42".parse().expect("id"));
        let response = sse_events(State(state), headers).await.into_response();
        let mut stream = response.into_body().into_data_stream();
        // The connected frame comes first.
        let _ = tokio::time::timeout(std::time::Duration::from_millis(500), stream.next()).await;
        emitter.emit(json!({"type": "message.part.delta", "text": "after restart"}));
        let next = tokio::time::timeout(std::time::Duration::from_secs(2), stream.next()).await;
        let frame = next.expect("the event was dropped").expect("a frame");
        let text = String::from_utf8_lossy(&frame.expect("bytes")).to_string();
        assert!(text.contains("after restart"), "{text}");
    }

    /// A client that already received the ask must not be asked again.
    #[tokio::test]
    async fn a_client_that_saw_the_ask_is_not_told_again() {
        let (_dir, db, paths) = setup();
        let state = AppState::new(db, paths);
        park_permission(&state, 7);
        let text = sse_frames(state, Some(7)).await;
        assert!(text.contains("server.connected"), "{text}");
        assert!(!text.contains("permission.asked"), "{text}");
    }

    /// A parked ask broadcast between `bus.subscribe()` and locking
    /// `pending_perms` must still be emitted only once to the connecting client.
    #[tokio::test]
    async fn parked_permission_emitted_via_bus_is_not_sent_twice_on_connect() {
        let (_dir, db, paths) = setup();
        let state = AppState::new(db, paths);
        let response = sse_events(State(state.clone()), HeaderMap::new())
            .await
            .into_response();
        let emitted = state.events.push(json!({
            "type": "permission.asked",
            "properties": {"id": "perm_1"},
        }));
        let id = emitted["id"].as_u64().expect("event id");
        park_permission(&state, id);
        let _ = state.bus.send(emitted);
        state.emit(json!({"type": "message.part.delta", "text": "after_park"}));

        let mut stream = response.into_body().into_data_stream();
        let mut text = String::new();
        for _ in 0..5 {
            match tokio::time::timeout(std::time::Duration::from_millis(300), stream.next()).await {
                Ok(Some(Ok(bytes))) => text.push_str(&String::from_utf8_lossy(&bytes)),
                _ => break,
            }
        }
        assert!(text.contains("server.connected"), "{text}");
        assert_eq!(
            text.matches("permission.asked").count(),
            1,
            "expected parked ask exactly once: {text}"
        );
        assert!(text.contains("after_park"), "{text}");
    }

    fn setup() -> (tempfile::TempDir, Arc<Db>, Paths) {
        let dir = tempfile::tempdir().expect("tempdir");
        let project_root = dir.path().join("project");
        std::fs::create_dir_all(&project_root).expect("project");
        let paths = Paths {
            home: dir.path().join("home"),
            config_dir: dir.path().join("config"),
            data_dir: dir.path().join("data"),
            state_dir: dir.path().join("state"),
            cache_dir: dir.path().join("cache"),
            bin_dir: dir.path().join("bin"),
            project_root,
        };
        let db = Arc::new(Db::open(&paths.db_path()).expect("db"));
        (dir, db, paths)
    }

    async fn send(
        server: &Router,
        method: &str,
        uri: &str,
        body: Option<&str>,
        headers: &[(&str, &str)],
    ) -> (StatusCode, Value) {
        let mut builder = axum::http::Request::builder().method(method).uri(uri);
        if !headers.iter().any(|(k, _)| k.eq_ignore_ascii_case("host")) {
            builder = builder.header("host", "127.0.0.1:4096");
        }
        for (key, value) in headers {
            builder = builder.header(*key, *value);
        }
        let body = body
            .map(|body| Body::from(body.to_string()))
            .unwrap_or_else(Body::empty);
        let response = server
            .clone()
            .oneshot(builder.body(body).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    #[tokio::test]
    async fn session_api_roundtrip() {
        let (_dir, db, paths) = setup();
        let server = app_with_auth(db, paths, Auth::default());
        let (status, _) = send(&server, "GET", "/session", None, &[]).await;
        assert_eq!(status, StatusCode::OK);
        let (status, body) = send(
            &server,
            "POST",
            "/session",
            Some(r#"{"title":"t","agent":"build"}"#),
            &[("content-type", "application/json")],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(body["id"].as_str().unwrap().starts_with("ses_"));
    }

    #[tokio::test]
    async fn session_endpoints_reject_foreign_project_ids() {
        let (_dir, db, paths) = setup();
        // A session minted under another project must 404 on every endpoint:
        // the server is single-project, same guard as the CLI's --session.
        let foreign_pid = db
            .ensure_project(std::path::Path::new("/some/other/project"))
            .expect("pid");
        let foreign = db
            .create_session(&foreign_pid, "build", "foreign", None)
            .expect("foreign session");
        let server = app_with_auth(db, paths, Auth::default());
        let json = &[("content-type", "application/json")];
        for (method, uri, body) in [
            ("GET", format!("/session/{foreign}"), None),
            ("GET", format!("/session/{foreign}/message"), None),
            ("GET", format!("/session/{foreign}/usage"), None),
            ("GET", format!("/session/{foreign}/children"), None),
            ("GET", format!("/session/{foreign}/todo"), None),
            ("GET", format!("/session/{foreign}/diff"), None),
            ("GET", format!("/session/{foreign}/status"), None),
            ("POST", format!("/session/{foreign}/message"), Some("{}")),
            (
                "POST",
                format!("/session/{foreign}/prompt_async"),
                Some("{}"),
            ),
            ("POST", format!("/session/{foreign}/abort"), None),
            ("POST", format!("/session/{foreign}/revert"), None),
            ("POST", format!("/session/{foreign}/unrevert"), None),
            (
                "POST",
                format!("/session/{foreign}/shell"),
                Some(r#"{"command":"ls"}"#),
            ),
            ("POST", format!("/session/{foreign}/fork"), Some("{}")),
            ("POST", format!("/session/{foreign}/summarize"), None),
            ("POST", format!("/session/{foreign}/init"), None),
            (
                "PATCH",
                format!("/session/{foreign}"),
                Some(r#"{"title":"x"}"#),
            ),
            ("DELETE", format!("/session/{foreign}"), None),
        ] {
            let (status, _) = send(&server, method, &uri, body, json).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{method} {uri}");
        }
    }

    #[tokio::test]
    async fn list_todos_scopes_sessions_to_project_and_rejects_unknown() {
        let (_dir, db, paths) = setup();
        let local_pid = db.ensure_project(&paths.project_root).expect("local pid");
        let local_sid = db
            .create_session(&local_pid, "build", "local", None)
            .expect("local session");
        db.put_todo(&local_sid, "t1", "local task", "pending", "high")
            .expect("put local todo");

        let foreign_pid = db
            .ensure_project(std::path::Path::new("/some/other/project"))
            .expect("foreign pid");
        let foreign_sid = db
            .create_session(&foreign_pid, "build", "foreign", None)
            .expect("foreign session");
        db.put_todo(&foreign_sid, "t2", "foreign secret task", "pending", "high")
            .expect("put foreign todo");

        let server = app_with_auth(db, paths, Auth::default());

        let (status, body) = send(
            &server,
            "GET",
            &format!("/session/{local_sid}/todo"),
            None,
            &[],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            body,
            json!([{
                "id": "t1",
                "content": "local task",
                "status": "pending",
                "priority": "high",
            }])
        );

        let (foreign_status, foreign_body) = send(
            &server,
            "GET",
            &format!("/session/{foreign_sid}/todo"),
            None,
            &[],
        )
        .await;
        assert_eq!(foreign_status, StatusCode::NOT_FOUND, "{foreign_body}");

        let (unknown_status, unknown_body) = send(
            &server,
            "GET",
            "/session/ses_does_not_exist/todo",
            None,
            &[],
        )
        .await;
        assert_eq!(unknown_status, StatusCode::NOT_FOUND, "{unknown_body}");
    }

    #[tokio::test]
    async fn auth_requires_the_configured_token() {
        let (_dir, db, paths) = setup();
        let server = app_with_auth(db, paths, Auth::new(Some("secret".into()), None));
        assert_eq!(
            send(&server, "GET", "/session", None, &[]).await.0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            send(
                &server,
                "GET",
                "/session",
                None,
                &[("authorization", "Bearer wrong")],
            )
            .await
            .0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            send(
                &server,
                "GET",
                "/session",
                None,
                &[("authorization", "Bearer secret")],
            )
            .await
            .0,
            StatusCode::OK
        );
        // Health stays reachable without credentials.
        assert_eq!(
            send(&server, "GET", "/global/health", None, &[]).await.0,
            StatusCode::OK
        );
    }

    #[tokio::test]
    async fn authenticated_sse_event_stream_requires_bearer_token() {
        let (_dir, db, paths) = setup();
        let state = AppState::new(db, paths);
        let emitter = state.clone();
        let server = router(state, Auth::new(Some("secret".into()), None));

        // Unauthenticated /event must fail with 401 and WWW-Authenticate: Bearer.
        let unauth = server
            .clone()
            .oneshot(
                axum::http::Request::builder()
                    .uri("/event")
                    .header("host", "127.0.0.1:4096")
                    .header("accept", "text/event-stream")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(
            unauth
                .headers()
                .get(header::WWW_AUTHENTICATE)
                .and_then(|v| v.to_str().ok()),
            Some("Bearer")
        );

        // Authenticated /event must stream server.connected and live events.
        let authed = server
            .clone()
            .oneshot(
                axum::http::Request::builder()
                    .uri("/event")
                    .header("host", "127.0.0.1:4096")
                    .header("accept", "text/event-stream")
                    .header(header::AUTHORIZATION, "Bearer secret")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(authed.status(), StatusCode::OK);
        let ct = authed
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        assert!(
            ct.contains("text/event-stream"),
            "unexpected content-type: {ct}"
        );

        let mut stream = authed.into_body().into_data_stream();
        let first = tokio::time::timeout(std::time::Duration::from_secs(2), stream.next())
            .await
            .expect("connected frame timeout")
            .expect("connected frame")
            .expect("connected bytes");
        let first_text = String::from_utf8_lossy(&first);
        assert!(first_text.contains("server.connected"), "{first_text}");

        emitter
            .emit(json!({"type": "message.part.delta", "sessionID": "s1", "text": "authed sse"}));
        let second = tokio::time::timeout(std::time::Duration::from_secs(2), stream.next())
            .await
            .expect("live frame timeout")
            .expect("live frame")
            .expect("live bytes");
        let second_text = String::from_utf8_lossy(&second);
        assert!(second_text.contains("authed sse"), "{second_text}");
    }

    #[tokio::test]
    async fn foreign_host_is_rejected_on_a_loopback_bind() {
        let (_dir, db, paths) = setup();
        let server = app_with_auth(db, paths, Auth::default().loopback_only());
        assert_eq!(
            send(
                &server,
                "GET",
                "/session",
                None,
                &[("host", "evil.example:4096")],
            )
            .await
            .0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            send(
                &server,
                "GET",
                "/session",
                None,
                &[("host", "127.0.0.1:4096")],
            )
            .await
            .0,
            StatusCode::OK
        );
    }

    #[tokio::test]
    async fn host_header_allows_ipv6_bare_loopback_and_rejects_duplicates_or_bad_ports() {
        let (_dir, db, paths) = setup();
        let server = app_with_auth(db, paths, Auth::default().loopback_only());
        for (host, expected) in [
            ("[::1]", StatusCode::OK),
            ("[::1]:4096", StatusCode::OK),
            ("LOCALHOST:4096", StatusCode::OK),
            ("127.0.0.1:notaport", StatusCode::FORBIDDEN),
            ("[::1]:99999", StatusCode::FORBIDDEN),
            ("[::1]extra", StatusCode::FORBIDDEN),
        ] {
            assert_eq!(
                send(&server, "GET", "/session", None, &[("host", host)])
                    .await
                    .0,
                expected,
                "host={host}"
            );
        }

        let mut dup_headers = HeaderMap::new();
        dup_headers.append(header::HOST, "127.0.0.1:4096".parse().expect("host1"));
        dup_headers.append(header::HOST, "evil.example".parse().expect("host2"));
        assert!(!host_allowed(&dup_headers));
    }

    #[tokio::test]
    async fn write_private_config_tightens_parent_and_enforces_0600() {
        let dir = tempfile::tempdir().expect("tempdir");
        let parent = dir.path().join("cfg");
        std::fs::create_dir_all(&parent).expect("mkdir");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o755))
                .expect("chmod 755");
        }
        let target = parent.join("freedas.jsonc");
        write_private_config(&target, r#"{"model":"freedas/auto"}"#)
            .await
            .expect("write private config");
        assert_eq!(
            std::fs::read_to_string(&target).expect("read config"),
            r#"{"model":"freedas/auto"}"#
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let pmode = std::fs::metadata(&parent)
                .expect("parent meta")
                .permissions()
                .mode()
                & 0o777;
            let fmode = std::fs::metadata(&target)
                .expect("file meta")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(pmode, 0o700);
            assert_eq!(fmode, 0o600);
        }
    }

    #[tokio::test]
    async fn config_patch_rejects_unparseable_or_invalid_files() {
        let (_dir, db, paths) = setup();
        std::fs::create_dir_all(&paths.config_dir).expect("config dir");
        let server = app_with_auth(db, paths.clone(), Auth::default());
        let header = [("content-type", "application/json")];

        std::fs::write(paths.global_config(), "{ not json").expect("write");
        let (status, _) = send(
            &server,
            "PATCH",
            "/config",
            Some(r#"{"model":"freedas/auto"}"#),
            &header,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        std::fs::write(paths.global_config(), r#"{"default_agent":42}"#).expect("write");
        let (status, _) = send(
            &server,
            "PATCH",
            "/config",
            Some(r#"{"model":"freedas/auto"}"#),
            &header,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        std::fs::remove_file(paths.global_config()).expect("remove");
        let (status, body) = send(
            &server,
            "PATCH",
            "/config",
            Some(r#"{"model":"openai/gpt-5"}"#),
            &header,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["model"], "openai/gpt-5");
    }

    #[tokio::test]
    async fn second_prompt_on_a_running_session_conflicts() {
        let (_dir, db, paths) = setup();
        let state = AppState::new(db.clone(), paths.clone());
        let project = db.ensure_project(&paths.project_root).expect("project");
        let session = db
            .create_session(&project, "build", "t", None)
            .expect("session");
        state.aborts.lock().expect("aborts").insert(
            session.clone(),
            Arc::new(tokio_util::sync::CancellationToken::new()),
        );
        let (status, _) = spawn_run(
            &state,
            session,
            RunRequest {
                text: "hi".into(),
                auto: false,
                manual: false,
                agent: None,
                model: None,
                variant: None,
                ..Default::default()
            },
        )
        .expect_err("second run must conflict");
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(state.aborts.lock().expect("aborts").len(), 1);
    }

    #[test]
    fn config_redaction_masks_credentials() {
        let redacted = redact_config(json!({
            "model": "freedas/auto",
            "extra_provider": {"api_key": "sk-live"},
            "mcp": {"linear": {
                "url": "https://mcp.linear.app/mcp",
                "headers": {"Authorization": "Bearer t"},
                "environment": {"ACME_TOKEN": "abc"},
            }},
        }));
        assert_eq!(redacted["model"], "freedas/auto");
        assert_eq!(redacted["extra_provider"]["api_key"], "[redacted]");
        assert_eq!(
            redacted["mcp"]["linear"]["headers"]["Authorization"],
            "[redacted]"
        );
        assert_eq!(
            redacted["mcp"]["linear"]["environment"]["ACME_TOKEN"],
            "[redacted]"
        );
        assert_eq!(
            redacted["mcp"]["linear"]["url"],
            "https://mcp.linear.app/mcp"
        );
    }

    #[test]
    fn parse_data_url_and_mime_accept_case_insensitive_inputs() {
        assert_eq!(normalize_image_mime(" IMAGE/JPG "), Some("image/jpeg"));
        assert_eq!(normalize_image_mime("Image/WebP"), Some("image/webp"));
        assert_eq!(normalize_image_mime("application/octet-stream"), None);
        assert_eq!(
            parse_data_url(" DATA:IMAGE/JPEG;BASE64,AQID "),
            Some(("IMAGE/JPEG", "AQID"))
        );
        assert_eq!(parse_data_url("https://example.com/a.png"), None);
    }

    #[cfg(unix)]
    #[test]
    fn walk_files_skips_symlinks_and_loops() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("root");
        let outside = dir.path().join("outside");
        std::fs::create_dir_all(root.join("sub")).expect("dirs");
        std::fs::create_dir_all(&outside).expect("outside");
        std::fs::write(root.join("real.txt"), "x").expect("write");
        std::fs::write(root.join("sub/nested.txt"), "x").expect("write");
        std::fs::write(outside.join("secret.txt"), "x").expect("write");
        std::os::unix::fs::symlink(outside.join("secret.txt"), root.join("link.txt"))
            .expect("file symlink");
        std::os::unix::fs::symlink(&root, root.join("loop")).expect("dir symlink");

        let files = walk_files(&root, 100);
        let names: Vec<String> = files
            .iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert!(names.contains(&"real.txt".to_string()));
        assert!(names.contains(&"nested.txt".to_string()));
        assert!(!names.iter().any(|name| name == "link.txt"));
        assert!(!names.iter().any(|name| name == "secret.txt"));
        assert_eq!(files.len(), 2);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn find_and_file_content_return_relative_paths_through_symlink_root() {
        let dir = tempfile::tempdir().expect("tempdir");
        let real_root = dir.path().join("real_root");
        let link_root = dir.path().join("link_root");
        std::fs::create_dir_all(real_root.join("src")).expect("dirs");
        std::fs::write(real_root.join("src/main.rs"), "let needle = 42;\n").expect("write");
        std::fs::write(real_root.join("src/bin.dat"), b"needle\x00binary").expect("bin");
        std::os::unix::fs::symlink(&real_root, &link_root).expect("root symlink");

        let db = std::sync::Arc::new(freedas_db::Db::memory().expect("mem db"));
        let paths = freedas_core::paths::Paths::resolve(link_root);
        let server = app_with_auth(db, paths, Auth::default());

        let (status, find_res) = send(&server, "GET", "/find?pattern=needle", None, &[]).await;
        assert_eq!(status, StatusCode::OK);
        let hits = find_res.as_array().expect("hits array");
        assert_eq!(hits.len(), 1, "{find_res}");
        assert_eq!(hits[0]["path"], "src/main.rs");

        let (status, file_hits) = send(&server, "GET", "/find/file?query=MAIN", None, &[]).await;
        assert_eq!(status, StatusCode::OK);
        let files = file_hits.as_array().expect("file hits");
        assert_eq!(files.len(), 1, "{file_hits}");
        assert_eq!(files[0]["path"], "src/main.rs");

        let (status, body) =
            send(&server, "GET", "/file/content?path=src/main.rs", None, &[]).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["path"], "src/main.rs");
        assert_eq!(body["content"], "let needle = 42;\n");
    }

    #[test]
    fn init_markers_must_balance() {
        let section = "<!-- freedas:init:begin -->\nnew\n<!-- freedas:init:end -->\n";
        let prose = "keep me\n<!-- freedas:init:begin -->\nold\n<!-- freedas:init:end -->\n";
        let merged = merge_init_section(prose, section).expect("balanced");
        assert!(merged.starts_with("keep me"));
        assert!(merged.contains("new"));
        assert!(!merged.contains("old"));
        assert!(merge_init_section("user prose\n<!-- freedas:init:begin -->\n", section).is_err());
        assert!(merge_init_section("user prose\n", section).is_ok());
    }

    #[tokio::test]
    async fn providers_and_models_expose_auth_and_variants() {
        let (_dir, db, paths) = setup();
        let server = app_with_auth(db, paths, Auth::default());
        let json_hdr = [("content-type", "application/json")];

        let (status, providers) = send(&server, "GET", "/provider", None, &[]).await;
        assert_eq!(status, StatusCode::OK);
        let list = providers.as_array().expect("provider array");
        for id in ["openai", "openai-codex", "anthropic", "ollama", "deepseek"] {
            assert!(
                list.iter().any(|p| p["id"] == id),
                "missing provider {id} in {list:?}"
            );
        }

        let (status, auth_map) = send(&server, "GET", "/provider/auth", None, &[]).await;
        assert_eq!(status, StatusCode::OK);
        assert!(
            !auth_map["openai"]["oauth"]
                .as_array()
                .expect("oauth array")
                .is_empty(),
            "openai should advertise oauth login methods: {auth_map}"
        );
        assert!(
            !auth_map["anthropic"]["oauth"]
                .as_array()
                .expect("oauth array")
                .is_empty(),
            "anthropic should advertise oauth login methods: {auth_map}"
        );

        let (status, saved) = send(
            &server,
            "PUT",
            "/auth/anthropic",
            Some(r#"{"api_key":"sk-ant-test-123456"}"#),
            &json_hdr,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(saved["ok"], true);
        assert_eq!(saved["id"], "anthropic");

        let (status, providers_after) = send(&server, "GET", "/provider", None, &[]).await;
        assert_eq!(status, StatusCode::OK);
        let anth = providers_after
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == "anthropic")
            .expect("anthropic entry");
        assert_eq!(anth["connected"], true);

        let (status, models) = send(&server, "GET", "/model?configured=true", None, &[]).await;
        assert_eq!(status, StatusCode::OK);
        let mlist = models.as_array().expect("models array");
        assert!(!mlist.is_empty());
        assert!(mlist.iter().all(|m| m["configured"] == true));
        assert!(
            mlist.iter().any(|m| {
                m["provider"] == "anthropic"
                    && m["variants"].as_array().is_some_and(|v| !v.is_empty())
            }),
            "expected anthropic model with reasoning variants: {mlist:?}"
        );
    }

    #[tokio::test]
    async fn permission_prefix_and_question_roundtrip() {
        let (_dir, db, paths) = setup();
        let state = AppState::new(db.clone(), paths.clone());
        let pid = db.ensure_project(&paths.project_root).expect("project");
        let sid = db
            .create_session(&pid, "build", "t", None)
            .expect("session");

        let (ptx, prx) = std::sync::mpsc::channel();
        state.pending_perms.lock().expect("perms").insert(
            "perm_prefix".into(),
            PendingPerm {
                session_id: sid.clone(),
                action: "bash".into(),
                resource: "cargo test -p freedas-server".into(),
                preview: None,
                suggested_prefix: Some(vec!["cargo".into(), "test".into()]),
                danger_reason: None,
                event_id: 1,
                reply: ptx,
            },
        );
        let (dtx, drx) = std::sync::mpsc::channel();
        state.pending_perms.lock().expect("perms").insert(
            "perm_danger".into(),
            PendingPerm {
                session_id: sid.clone(),
                action: "bash".into(),
                resource: "rm -rf /tmp/x".into(),
                preview: None,
                suggested_prefix: None,
                danger_reason: Some("recursive delete".into()),
                event_id: 2,
                reply: dtx,
            },
        );
        let (qtx, qrx) = std::sync::mpsc::channel();
        state.pending_questions.lock().expect("questions").insert(
            "qst_1".into(),
            PendingQuestion {
                session_id: sid.clone(),
                prompt: freedas_tools::QuestionPrompt {
                    question: "Which DB?".into(),
                    options: vec![freedas_tools::QuestionOption {
                        label: "SQLite".into(),
                        description: "Embedded".into(),
                    }],
                    allow_freeform: true,
                },
                event_id: 3,
                reply: qtx,
            },
        );

        let sse_initial = sse_frames(state.clone(), None).await;
        assert!(sse_initial.contains("question.asked"), "{sse_initial}");
        assert!(sse_initial.contains("qst_1"), "{sse_initial}");
        assert!(sse_initial.contains("suggested_prefix"), "{sse_initial}");

        let server = router(state, Auth::default());
        let hdr = [("content-type", "application/json")];

        // Danger prompt without suggested_prefix refuses `prefix` with 400 and stays parked.
        let (status, _) = send(
            &server,
            "POST",
            &format!("/session/{sid}/permissions/perm_danger"),
            Some(r#"{"response":"prefix"}"#),
            &hdr,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let (status, _) = send(
            &server,
            "POST",
            &format!("/session/{sid}/permissions/perm_danger"),
            Some(r#"{"response":"once"}"#),
            &hdr,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(drx.recv().unwrap(), freedas_session::ApprovalDecision::Once);

        // Prefix prompt accepts `prefix` and unblocks AllowPrefix.
        let (status, _) = send(
            &server,
            "POST",
            &format!("/session/{sid}/permissions/perm_prefix"),
            Some(r#"{"response":"prefix"}"#),
            &hdr,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            prx.recv().unwrap(),
            freedas_session::ApprovalDecision::AllowPrefix(vec!["cargo".into(), "test".into()])
        );

        // Question reply supports structured choice + text.
        let (status, _) = send(
            &server,
            "POST",
            &format!("/session/{sid}/questions/qst_1"),
            Some(r#"{"selected":["SQLite"],"text":"local only"}"#),
            &hdr,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            qrx.recv().unwrap(),
            freedas_tools::QuestionReply::Answered(freedas_tools::QuestionResponse {
                selected: vec!["SQLite".into()],
                text: Some("local only".into()),
                declined: false,
            })
        );
    }

    #[tokio::test]
    async fn steer_and_working_tree_diff_work() {
        let (_dir, db, paths) = setup();
        let state = AppState::new(db.clone(), paths.clone());
        let pid = db.ensure_project(&paths.project_root).expect("project");
        let sid = db
            .create_session(&pid, "build", "t", None)
            .expect("session");

        // Prepare a git repo with an edited file and an untracked file.
        let root = &paths.project_root;
        assert!(
            std::process::Command::new("git")
                .args(["init"])
                .current_dir(root)
                .status()
                .unwrap()
                .success()
        );
        std::fs::write(root.join("a.txt"), "one\n").unwrap();
        assert!(
            std::process::Command::new("git")
                .args(["add", "a.txt"])
                .current_dir(root)
                .status()
                .unwrap()
                .success()
        );
        assert!(
            std::process::Command::new("git")
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@example.com",
                    "commit",
                    "-m",
                    "init",
                ])
                .current_dir(root)
                .status()
                .unwrap()
                .success()
        );
        std::fs::write(root.join("a.txt"), "one\ntwo\n").unwrap();
        std::fs::write(root.join("new.txt"), "fresh\n").unwrap();

        let queue = Arc::new(std::sync::Mutex::new(std::collections::VecDeque::new()));
        state
            .steers
            .lock()
            .unwrap()
            .insert(sid.clone(), queue.clone());
        let server = router(state, Auth::default());
        let hdr = [("content-type", "application/json")];

        let (status, steered) = send(
            &server,
            "POST",
            &format!("/session/{sid}/steer"),
            Some(r#"{"text":"focus on tests"}"#),
            &hdr,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(steered["queued"], true);
        assert_eq!(
            queue.lock().unwrap().pop_front().map(|m| m.text).as_deref(),
            Some("focus on tests")
        );

        let (status, diff) = send(
            &server,
            "GET",
            &format!("/session/{sid}/diff?scope=working"),
            None,
            &[],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(diff["source"], "working_tree");
        assert!(diff["diff"].as_str().unwrap().contains("+two"));
        assert_eq!(diff["files"][0]["path"], "a.txt");
        assert_eq!(diff["files"][0]["added"], 1);
        assert_eq!(diff["untracked"][0], "new.txt");
    }

    #[tokio::test]
    async fn sse_approver_elicit_handles_single_and_multi_field_responses() {
        use freedas_session::InteractiveApprover as _;

        let (_dir, db, paths) = setup();
        let state = AppState::new(db.clone(), paths.clone());
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let sid = db.create_session(&pid, "build", "elicit", None).unwrap();
        let server = router(state.clone(), Auth::default());
        let hdr = [("content-type", "application/json")];

        let approver = Arc::new(SseApprover {
            session_id: sid.clone(),
            bus: state.bus.clone(),
            events: state.events.clone(),
            pending: state.pending_perms.clone(),
            pending_questions: state.pending_questions.clone(),
            paths: state.paths.clone(),
        });

        // Helper to answer the next parked question asynchronously via HTTP.
        async fn answer_parked(
            server: &Router,
            state: &AppState,
            sid: &str,
            hdr: &[(&str, &str)],
            body: &str,
        ) {
            let qid = loop {
                if let Some(id) = state
                    .pending_questions
                    .lock()
                    .unwrap()
                    .keys()
                    .next()
                    .cloned()
                {
                    break id;
                }
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            };
            let (status, _) = send(
                server,
                "POST",
                &format!("/session/{sid}/questions/{qid}"),
                Some(body),
                hdr,
            )
            .await;
            assert_eq!(status, StatusCode::OK);
        }

        // 1. Single-field plain non-JSON string is accepted cleanly.
        let req1 = freedas_mcp::ElicitationRequest::Form {
            server: "srv".into(),
            message: "Enter token".into(),
            requested_schema: json!({
                "type": "object",
                "properties": {"token": {"type": "string"}}
            }),
        };
        let app1 = approver.clone();
        let h1 = tokio::task::spawn_blocking(move || app1.elicit(&req1));
        answer_parked(&server, &state, &sid, &hdr, r#"{"text":"secret-123"}"#).await;
        let r1 = h1.await.unwrap();
        assert_eq!(r1.action, freedas_mcp::ElicitationAction::Accept);
        assert_eq!(r1.content, Some(json!({"token": "secret-123"})));

        // 2. Single-field `"yes"` via `response` (QuestionReply::Approved) is accepted cleanly.
        let req2 = freedas_mcp::ElicitationRequest::Form {
            server: "srv".into(),
            message: "Confirm?".into(),
            requested_schema: json!({
                "type": "object",
                "properties": {"answer": {"type": "string"}}
            }),
        };
        let app2 = approver.clone();
        let h2 = tokio::task::spawn_blocking(move || app2.elicit(&req2));
        answer_parked(&server, &state, &sid, &hdr, r#"{"response":"yes"}"#).await;
        let r2 = h2.await.unwrap();
        assert_eq!(r2.action, freedas_mcp::ElicitationAction::Accept);
        assert_eq!(r2.content, Some(json!({"answer": "yes"})));

        // 3. Multi-field non-JSON key=value response coerces schema types cleanly.
        let req3 = freedas_mcp::ElicitationRequest::Form {
            server: "srv".into(),
            message: "Connection settings".into(),
            requested_schema: json!({
                "type": "object",
                "properties": {
                    "host": {"type": "string"},
                    "port": {"type": "integer"}
                }
            }),
        };
        let app3 = approver.clone();
        let h3 = tokio::task::spawn_blocking(move || app3.elicit(&req3));
        answer_parked(
            &server,
            &state,
            &sid,
            &hdr,
            r#"{"text":"host=localhost, port=8080"}"#,
        )
        .await;
        let r3 = h3.await.unwrap();
        assert_eq!(r3.action, freedas_mcp::ElicitationAction::Accept);
        assert_eq!(r3.content, Some(json!({"host": "localhost", "port": 8080})));

        // 4. Unmappable plain text on multi-field required form declines cleanly.
        let req4 = freedas_mcp::ElicitationRequest::Form {
            server: "srv".into(),
            message: "Both fields".into(),
            requested_schema: json!({
                "type": "object",
                "properties": {
                    "a": {"type": "string"},
                    "b": {"type": "string"}
                },
                "required": ["a", "b"]
            }),
        };
        let app4 = approver.clone();
        let h4 = tokio::task::spawn_blocking(move || app4.elicit(&req4));
        answer_parked(&server, &state, &sid, &hdr, r#"{"text":"ambiguous"}"#).await;
        let r4 = h4.await.unwrap();
        assert_eq!(r4.action, freedas_mcp::ElicitationAction::Decline);
    }

    #[tokio::test]
    async fn spa_csp_header_matches_embedded_style_and_script_hashes() {
        let (_dir, db, paths) = setup();
        let router = app(db, paths);
        let resp = router
            .oneshot(
                axum::http::Request::builder()
                    .uri("/")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(resp.status(), StatusCode::OK);
        let csp = resp
            .headers()
            .get(header::CONTENT_SECURITY_POLICY)
            .and_then(|v| v.to_str().ok())
            .expect("Content-Security-Policy header");
        let html = freedas_web::index_html_decompressed();
        let style = extract_inline_block(html, "style").expect("embedded <style> block");
        let script = extract_inline_block(html, "script").expect("embedded <script> block");
        let style_src = sha256_csp_source(style.as_bytes());
        let script_src = sha256_csp_source(script.as_bytes());
        assert!(
            csp.contains(&format!("style-src 'self' {style_src}")),
            "expected style-src hash {style_src} in {csp}"
        );
        assert!(
            csp.contains(&format!("script-src 'self' {script_src}")),
            "expected script-src hash {script_src} in {csp}"
        );
        assert!(
            csp.contains("frame-ancestors 'none'"),
            "expected frame-ancestors 'none' in {csp}"
        );
        assert!(!csp.contains("'unsafe-inline'"), "unexpected unsafe-inline");

        let meta_line = html
            .lines()
            .find(|l| l.contains("http-equiv=\"Content-Security-Policy\""))
            .expect("<meta http-equiv=\"Content-Security-Policy\">");
        assert!(
            !meta_line.contains("frame-ancestors"),
            "frame-ancestors must not appear in <meta>: {meta_line}"
        );
        assert!(
            meta_line.contains(&format!("style-src 'self' {style_src}")),
            "expected <meta> style-src hash {style_src} in {meta_line}"
        );
        assert!(
            meta_line.contains(&format!("script-src 'self' {script_src}")),
            "expected <meta> script-src hash {script_src} in {meta_line}"
        );
    }

    #[tokio::test]
    async fn can_redo_hydrates_on_session_and_status_responses() {
        let (_dir, db, paths) = setup();
        let pid = db.ensure_project(&paths.project_root).expect("project");
        let sid = db
            .create_session(&pid, "build", "redo test", None)
            .expect("session");
        let mid = db
            .add_message(&sid, "user", &json!({}))
            .expect("user message");
        db.add_part(&sid, &mid, 0, "text", &json!({"text": "hello"}))
            .expect("part");
        let server = app_with_auth(db.clone(), paths, Auth::default());

        let (status, list) = send(&server, "GET", "/session", None, &[]).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(list[0]["can_redo"], json!(false));

        let (status, one) = send(&server, "GET", &format!("/session/{sid}"), None, &[]).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(one["can_redo"], json!(false));

        let (_removed, redo_id) = db
            .undo_messages(&sid, &mid, "0000000000000000000000000000000000000000")
            .expect("undo messages");

        let (status, list_after) = send(&server, "GET", "/session", None, &[]).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(list_after[0]["can_redo"], json!(true));

        let (status, one_after) = send(&server, "GET", &format!("/session/{sid}"), None, &[]).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(one_after["can_redo"], json!(true));

        let (status, st_after) =
            send(&server, "GET", &format!("/session/{sid}/status"), None, &[]).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(st_after["can_redo"], json!(true));

        let row = db.pop_redo(&sid).expect("pop").expect("redo row");
        db.apply_redo(&sid, redo_id, &row.removed).expect("apply");

        let (status, one_cleared) =
            send(&server, "GET", &format!("/session/{sid}"), None, &[]).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(one_cleared["can_redo"], json!(false));
    }

    #[tokio::test]
    async fn summarize_session_accepts_empty_body_and_optional_focus() {
        let (_dir, db, paths) = setup();
        let pid = db.ensure_project(&paths.project_root).expect("project");
        let sid = db
            .create_session(&pid, "build", "compact test", None)
            .expect("session");
        let mid1 = db.add_message(&sid, "user", &json!({})).expect("m1");
        db.add_part(
            &sid,
            &mid1,
            0,
            "text",
            &json!({"text": "investigate auth token rollback steps"}),
        )
        .expect("p1");
        let mid2 = db.add_message(&sid, "assistant", &json!({})).expect("m2");
        db.add_part(
            &sid,
            &mid2,
            0,
            "text",
            &json!({"text": "preserved auth token check"}),
        )
        .expect("p2");

        let server = app_with_auth(db, paths, Auth::default());
        let (status, body) = send(
            &server,
            "POST",
            &format!("/session/{sid}/summarize"),
            None,
            &[("content-type", "application/json")],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(body["summary"].as_str().is_some_and(|s| !s.is_empty()));

        let (status, focused) = send(
            &server,
            "POST",
            &format!("/session/{sid}/summarize"),
            Some(r#"{"focus":"rollback steps"}"#),
            &[("content-type", "application/json")],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let summary = focused["summary"].as_str().expect("summary string");
        assert!(summary.contains("rollback steps"), "got {summary}");
    }

    #[tokio::test]
    async fn post_command_resolves_and_expands_mcp_prompts() {
        let have_python = std::process::Command::new("python3")
            .arg("--version")
            .output()
            .is_ok_and(|out| out.status.success());
        if !have_python {
            eprintln!("skipping: python3 unavailable");
            return;
        }
        let (_dir, db, paths) = setup();
        std::fs::create_dir_all(&paths.config_dir).expect("config dir");
        let mock_server = r#"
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
            "capabilities": {"prompts": {"listChanged": False}, "tools": {}},
            "serverInfo": {"name": "mock", "version": "1.0"},
        }
    elif method == "prompts/list":
        result = {"prompts": [{
            "name": "greet",
            "description": "Greet a target",
            "arguments": [{"name": "who", "description": "recipient", "required": True}],
        }]}
    elif method == "prompts/get":
        who = (msg["params"].get("arguments") or {}).get("who", "nobody")
        result = {
            "description": "greeting",
            "messages": [{"role": "user", "content": {"type": "text", "text": f"MCP_EXPANDED:{who}"}}],
        }
    else:
        if ident is None:
            continue
        result = {}
    print(json.dumps({"jsonrpc": "2.0", "id": ident, "result": result}), flush=True)
"#;
        let cfg = json!({
            "trust_project_code": true,
            "mcp": {
                "mock": {
                    "command": ["python3", "-c", mock_server.trim()],
                    "timeout_ms": 10000
                }
            }
        });
        std::fs::write(paths.global_config(), serde_json::to_vec(&cfg).unwrap())
            .expect("write global config");

        let pid = db.ensure_project(&paths.project_root).expect("project");
        let sid = db
            .create_session(&pid, "build", "mcp prompt test", None)
            .expect("session");
        let server = app_with_auth(db.clone(), paths, Auth::default());

        let (status, commands) = send(&server, "GET", "/command", None, &[]).await;
        assert_eq!(status, StatusCode::OK);
        assert!(
            commands.as_array().is_some_and(|arr| arr
                .iter()
                .any(|c| c["name"] == "mock:greet" && c["mcp"] == true)),
            "expected mock:greet in /command: {commands}"
        );

        let (status, missing_resp) = send(
            &server,
            "POST",
            &format!("/session/{sid}/command"),
            Some(r#"{"name":"mock:nonexistent","args":"Ada"}"#),
            &[("content-type", "application/json")],
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{missing_resp}");

        let (status, resp) = send(
            &server,
            "POST",
            &format!("/session/{sid}/command"),
            Some(r#"{"name":"mock:greet","args":"Ada"}"#),
            &[("content-type", "application/json")],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{resp}");
        assert_eq!(resp["ok"], json!(true));
        assert_eq!(resp["accepted"], json!(true));

        let mut found = false;
        for _ in 0..40 {
            let msgs = db.list_messages(&sid).expect("messages");
            for m in msgs {
                for p in db.list_parts(&sid, &m.id).expect("parts") {
                    if p.data.contains("MCP_EXPANDED:Ada") {
                        found = true;
                        break;
                    }
                }
            }
            if found {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
        assert!(found, "expected MCP prompt text persisted as user message");
    }

    #[tokio::test]
    async fn session_command_normalizes_auto_model_alias_and_rejects_invalid_model() {
        let (_dir, db, paths) = setup();
        let cmd_dir = paths.config_dir.join("commands");
        std::fs::create_dir_all(&cmd_dir).expect("cmd dir");
        std::fs::write(
            cmd_dir.join("aliascmd.md"),
            "---\nmodel: auto\n---\nHello!\n",
        )
        .expect("write aliascmd");
        std::fs::write(
            cmd_dir.join("badcmd.md"),
            "---\nmodel: invalid\n---\nHello!\n",
        )
        .expect("write badcmd");
        let pid = db.ensure_project(&paths.project_root).expect("project");
        let sid = db
            .create_session(&pid, "build", "alias cmd test", None)
            .expect("session");
        let server = app_with_auth(db, paths, Auth::default());

        let (bad_st, bad_body) = send(
            &server,
            "POST",
            &format!("/session/{sid}/command"),
            Some(r#"{"name":"badcmd","args":""}"#),
            &[("content-type", "application/json")],
        )
        .await;
        assert_eq!(bad_st, StatusCode::BAD_REQUEST, "{bad_body}");

        let (ok_st, ok_body) = send(
            &server,
            "POST",
            &format!("/session/{sid}/command"),
            Some(r#"{"name":"aliascmd","args":""}"#),
            &[("content-type", "application/json")],
        )
        .await;
        assert_eq!(ok_st, StatusCode::OK, "{ok_body}");
        assert_eq!(ok_body["accepted"], json!(true));
    }

    #[tokio::test]
    async fn health_reports_auth_required_boolean_without_exposing_secrets() {
        let (_dir, db, paths) = setup();
        let open_srv = app_with_auth(db.clone(), paths.clone(), Auth::default());
        let (st1, open_body) = send(&open_srv, "GET", "/global/health", None, &[]).await;
        assert_eq!(st1, StatusCode::OK);
        assert_eq!(open_body["healthy"], json!(true));
        assert_eq!(open_body["auth_required"], json!(false));

        let secret = "super_secret_token_value";
        let authed_srv = app_with_auth(db, paths, Auth::new(Some(secret.into()), None));
        let (st2, authed_body) = send(&authed_srv, "GET", "/global/health", None, &[]).await;
        assert_eq!(st2, StatusCode::OK);
        assert_eq!(authed_body["healthy"], json!(true));
        assert_eq!(authed_body["auth_required"], json!(true));
        assert!(!authed_body.to_string().contains(secret));
    }

    #[tokio::test]
    async fn app_with_options_honors_profile_and_cli_overrides() {
        let (_dir, db, paths) = setup();
        std::fs::create_dir_all(&paths.config_dir).expect("config dir");
        std::fs::write(
            paths.global_config(),
            serde_json::to_vec(&json!({
                "model": "openai/gpt-4o-mini",
                "profiles": {
                    "deep": {
                        "model": "anthropic/claude-sonnet-4",
                        "variant": "high"
                    }
                }
            }))
            .unwrap(),
        )
        .expect("write global config");

        let server = app_with_options(
            db,
            paths,
            Auth::default(),
            freedas_core::config::LoadOptions {
                disable_project: true,
                profile: Some("deep".into()),
                overrides: vec!["small_model=\"openai/gpt-4o-mini\"".into()],
            },
        );
        let (status, cfg) = send(&server, "GET", "/config", None, &[]).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(cfg["profile"], json!("deep"));
        assert_eq!(cfg["model"], json!("anthropic/claude-sonnet-4"));
        assert_eq!(cfg["variant"], json!("high"));
        assert_eq!(cfg["small_model"], json!("openai/gpt-4o-mini"));
    }

    #[tokio::test]
    async fn post_message_validates_images_and_collab_mode() {
        let (_dir, db, paths) = setup();
        let pid = db.ensure_project(&paths.project_root).expect("project");
        let sid = db
            .create_session(&pid, "build", "image and plan test", None)
            .expect("session");
        let server = app_with_auth(db, paths, Auth::default());
        let hdr = [("content-type", "application/json")];

        let (st_empty, _) = send(
            &server,
            "POST",
            &format!("/session/{sid}/message"),
            Some("{}"),
            &hdr,
        )
        .await;
        assert_eq!(st_empty, StatusCode::BAD_REQUEST);

        let (st_bad_mode, _) = send(
            &server,
            "POST",
            &format!("/session/{sid}/message"),
            Some(r#"{"text":"hi","collab_mode":"bogus"}"#),
            &hdr,
        )
        .await;
        assert_eq!(st_bad_mode, StatusCode::BAD_REQUEST);

        let (st_bad_mime, _) = send(
            &server,
            "POST",
            &format!("/session/{sid}/message"),
            Some(r#"{"text":"hi","images":["data:image/svg+xml;base64,PHN2Zz48L3N2Zz4="]}"#),
            &hdr,
        )
        .await;
        assert_eq!(st_bad_mime, StatusCode::BAD_REQUEST);

        let parsed = parse_incoming_images(vec![
            IncomingImage::DataUrl("data:image/png;base64,iVBORw0KGgo=".into()),
            IncomingImage::Struct {
                media_type: Some("image/jpg".into()),
                data_base64: Some("/9j/4AAQ".into()),
                data_url: None,
            },
        ])
        .expect("valid images");
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].media_type, "image/png");
        assert_eq!(parsed[1].media_type, "image/jpeg");

        let (st_ok, accepted) = send(
            &server,
            "POST",
            &format!("/session/{sid}/message"),
            Some(
                r#"{"text":"","agent":"plan","collab_mode":"plan","images":["data:image/png;base64,iVBORw0KGgo="]}"#,
            ),
            &hdr,
        )
        .await;
        assert_eq!(st_ok, StatusCode::OK, "{accepted}");
        assert_eq!(accepted["accepted"], json!(true));
    }

    #[tokio::test]
    async fn config_patch_validates_budget_sandbox_wire_api_and_preserves_jsonc_comments() {
        let (_dir, db, paths) = setup();
        std::fs::create_dir_all(&paths.config_dir).expect("config dir");
        let jsonc_path = paths.config_dir.join("freedas.jsonc");
        let original = r#"// Top-level header comment
{
  // Keep this model comment
  "model": "openai/gpt-4o",
  "router": {
    /* keep budget comment */
    "budget_usd": 5.0
  }
}
"#;
        std::fs::write(&jsonc_path, original).expect("write jsonc");

        let server = app_with_auth(db, paths.clone(), Auth::default());
        let hdr = [("content-type", "application/json")];

        for invalid in [
            r#"{"router":{"budget_usd":-5}}"#,
            r#"{"sandbox":{"policy":"unrestricted"}}"#,
            r#"{"sandbox":{"network":"anything"}}"#,
            r#"{"tui":{"notification_method":"beep"}}"#,
            r#"{"providers":{"mock":{"base_url":"http://127.0.0.1:8080/v1","wire_api":"grpc"}}}"#,
        ] {
            let (status, _) = send(&server, "PATCH", "/config", Some(invalid), &hdr).await;
            assert_eq!(
                status,
                StatusCode::BAD_REQUEST,
                "expected 400 for {invalid}"
            );
        }
        assert_eq!(
            std::fs::read_to_string(&jsonc_path).expect("read jsonc"),
            original,
            "rejected patches must not alter freedas.jsonc"
        );

        let (status, updated) = send(
            &server,
            "PATCH",
            "/config",
            Some(r#"{"router":{"budget_usd":12.5},"sandbox":{"policy":"read-only"}}"#),
            &hdr,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{updated}");
        assert_eq!(updated["router"]["budget_usd"], json!(12.5));
        assert_eq!(updated["sandbox"]["policy"], json!("read-only"));

        let on_disk = std::fs::read_to_string(&jsonc_path).expect("read updated jsonc");
        assert!(on_disk.contains("// Top-level header comment"), "{on_disk}");
        assert!(on_disk.contains("// Keep this model comment"), "{on_disk}");
        assert!(on_disk.contains("/* keep budget comment */"), "{on_disk}");

        // Dotted map keys (`*.env`) and `null` removal must preserve comments
        // and leave no `"old": null` behind.
        let (status, added) = send(
            &server,
            "PATCH",
            "/config",
            Some(
                r#"{
                    "permission": {"read": {"*.env": "ask"}},
                    "providers": {
                        "old": {"base_url": "http://127.0.0.1:18080/v1", "wire_api": "chat"},
                        "keep": {"base_url": "http://127.0.0.1:18081/v1", "wire_api": "chat"}
                    }
                }"#,
            ),
            &hdr,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{added}");

        // Empty object patch preserves existing entries inside that map.
        let (status, noop_obj) = send(
            &server,
            "PATCH",
            "/config",
            Some(r#"{"providers":{}}"#),
            &hdr,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{noop_obj}");
        assert!(noop_obj["providers"].get("keep").is_some(), "{noop_obj}");

        let (status, removed) = send(
            &server,
            "PATCH",
            "/config",
            Some(r#"{"providers":{"old":null}}"#),
            &hdr,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{removed}");
        assert!(removed["providers"].get("old").is_none(), "{removed}");
        assert!(removed["providers"].get("keep").is_some(), "{removed}");
        let rules = removed["permission"]["rules"]
            .as_array()
            .expect("permission rules");
        assert!(
            rules
                .iter()
                .any(|r| r["action"] == "read" && r["resource"] == "*.env" && r["effect"] == "ask"),
            "{removed}"
        );

        let on_disk2 = std::fs::read_to_string(&jsonc_path).expect("read jsonc after null delete");
        assert!(
            on_disk2.contains("// Top-level header comment"),
            "{on_disk2}"
        );
        assert!(on_disk2.contains("*.env"), "{on_disk2}");
        assert!(!on_disk2.contains("\"old\""), "{on_disk2}");
        assert!(on_disk2.contains("\"keep\""), "{on_disk2}");
    }

    #[tokio::test]
    async fn runner_for_and_spawn_run_use_configured_catalog_for_custom_providers() {
        let (_dir, db, paths) = setup();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr = listener.local_addr().expect("addr");
        let mock_app = axum::Router::new().route(
            "/v1/chat/completions",
            axum::routing::post(|| async {
                axum::response::Response::builder()
                    .status(200)
                    .header("content-type", "text/event-stream")
                    .body(Body::from(
                        "data: {\"choices\":[{\"delta\":{\"content\":\"custom-ok\"},\"finish_reason\":null}]}\n\n\
                         data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":10,\"completion_tokens\":4}}\n\n\
                         data: [DONE]\n\n",
                    ))
                    .unwrap()
            }),
        );
        tokio::spawn(async move {
            let _ = axum::serve(listener, mock_app).await;
        });

        std::fs::create_dir_all(&paths.config_dir).expect("config dir");
        std::fs::write(
            paths.global_config(),
            serde_json::to_vec(&json!({
                "router": { "mode": "auto" },
                "providers": {
                    "custommock": {
                        "base_url": format!("http://{addr}/v1"),
                        "wire_api": "chat",
                        "models": ["m1"]
                    }
                }
            }))
            .unwrap(),
        )
        .expect("write config");

        let state = AppState::new(db.clone(), paths.clone());
        let runner = runner_for(&state);
        let entry = runner
            .catalog()
            .iter()
            .find(|m| m.full_id() == "custommock/m1")
            .expect("custommock/m1 in configured runner catalog");
        assert_eq!(entry.context, 128_000);

        // Verify live turn execution with router.mode = "auto" (no model pin, no --oss).
        let server = router(state, Auth::default());
        let hdr = [("content-type", "application/json")];
        let (st_create, created) = send(&server, "POST", "/session", Some("{}"), &hdr).await;
        assert_eq!(st_create, StatusCode::OK, "{created}");
        let sid = created["id"].as_str().expect("session id").to_string();

        let (st_msg, accepted) = send(
            &server,
            "POST",
            &format!("/session/{sid}/message"),
            Some(r#"{"text":"hello","auto":true}"#),
            &hdr,
        )
        .await;
        assert_eq!(st_msg, StatusCode::OK, "{accepted}");

        let mut reply_text = String::new();
        for _ in 0..100 {
            let (st_list, msgs) = send(
                &server,
                "GET",
                &format!("/session/{sid}/message"),
                None,
                &[],
            )
            .await;
            assert_eq!(st_list, StatusCode::OK);
            if let Some(arr) = msgs.as_array()
                && arr.iter().any(|m| {
                    m["info"]["role"] == "assistant"
                        && m["parts"].as_array().is_some_and(|ps| {
                            ps.iter().any(|p| {
                                p["type"] == "text"
                                    && p["data"]["text"]
                                        .as_str()
                                        .is_some_and(|t| t.contains("custom-ok"))
                            })
                        })
                })
            {
                reply_text = "custom-ok".into();
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
        assert_eq!(reply_text, "custom-ok");
    }

    #[tokio::test]
    async fn list_agents_includes_custom_project_agents_when_trusted() {
        let (_dir, db, paths) = setup();
        let agents_dir = paths.project_root.join(".freedas").join("agents");
        std::fs::create_dir_all(&agents_dir).expect("agents dir");
        std::fs::write(
            agents_dir.join("reviewer.md"),
            "---\ndescription: Custom project reviewer\nmode: subagent\n---\nReview carefully.\n",
        )
        .expect("write custom agent");
        std::fs::create_dir_all(&paths.config_dir).expect("config dir");

        let server = app_with_auth(db.clone(), paths.clone(), Auth::default());
        let (st_untrusted, untrusted_list) = send(&server, "GET", "/agent", None, &[]).await;
        assert_eq!(st_untrusted, StatusCode::OK);
        let untrusted_arr = untrusted_list.as_array().expect("agent array");
        assert!(untrusted_arr.iter().any(|a| a["id"] == "build"));
        assert!(!untrusted_arr.iter().any(|a| a["id"] == "reviewer"));

        std::fs::write(
            paths.global_config(),
            serde_json::to_vec(&json!({"trust_project_code": true})).unwrap(),
        )
        .expect("write trust config");

        let (st_trusted, trusted_list) = send(&server, "GET", "/agent", None, &[]).await;
        assert_eq!(st_trusted, StatusCode::OK);
        let trusted_arr = trusted_list.as_array().expect("agent array");
        assert!(trusted_arr.iter().any(|a| a["id"] == "build"));
        assert!(
            trusted_arr
                .iter()
                .any(|a| a["id"] == "reviewer" && a["description"] == "Custom project reviewer"),
            "{trusted_list}"
        );
    }

    #[tokio::test]
    async fn list_models_configured_includes_custom_provider_models() {
        let (_dir, db, paths) = setup();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let sid = db.create_session(&pid, "build", "hist", None).unwrap();
        db.set_session_model(&sid, "mockprov", "m1", None).unwrap();
        std::fs::create_dir_all(&paths.config_dir).expect("config dir");
        std::fs::write(
            paths.global_config(),
            serde_json::to_vec(&json!({
                "model": "mockprov/mock-1",
                "small_model": "mockprov/mock-small",
                "providers": {
                    "mockprov": {
                        "base_url": "http://127.0.0.1:18080/v1",
                        "wire_api": "chat",
                        "models": ["explicit-m3"]
                    }
                }
            }))
            .unwrap(),
        )
        .expect("write config");

        let server = app_with_auth(db, paths, Auth::default());
        let (status, models) = send(&server, "GET", "/model?configured=true", None, &[]).await;
        assert_eq!(status, StatusCode::OK);
        let arr = models.as_array().expect("models array");
        for expected in [
            "mockprov/mock-1",
            "mockprov/mock-small",
            "mockprov/explicit-m3",
            "mockprov/m1",
        ] {
            assert!(
                arr.iter()
                    .any(|m| m["full_id"] == expected && m["configured"] == true),
                "missing {expected} in {models}"
            );
        }
    }

    #[tokio::test]
    async fn sse_stream_closes_promptly_when_shutdown_token_cancels() {
        let (_dir, db, paths) = setup();
        let state = AppState::new(db, paths);
        let response = sse_events(State(state.clone()), HeaderMap::new())
            .await
            .into_response();
        let mut stream = response.into_body().into_data_stream();

        let first = tokio::time::timeout(std::time::Duration::from_millis(500), stream.next())
            .await
            .expect("connected frame timeout")
            .expect("connected frame")
            .expect("bytes");
        assert!(String::from_utf8_lossy(&first).contains("server.connected"));

        let cancel = state.shutdown.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            cancel.cancel();
        });

        let ended = tokio::time::timeout(std::time::Duration::from_secs(1), stream.next())
            .await
            .expect("SSE stream must terminate promptly on shutdown cancel");
        assert!(ended.is_none(), "expected closed SSE stream, got {ended:?}");

        // Streams opened after shutdown cancel also close immediately.
        let post_response = sse_events(State(state), HeaderMap::new())
            .await
            .into_response();
        let mut post_stream = post_response.into_body().into_data_stream();
        let post_ended =
            tokio::time::timeout(std::time::Duration::from_millis(500), post_stream.next())
                .await
                .expect("post-cancel SSE stream must terminate");
        assert!(post_ended.is_none());
    }

    #[tokio::test]
    async fn post_mcp_preserves_jsonc_comments_and_enforces_0600() {
        let (_dir, db, paths) = setup();
        let jsonc_dir = paths.project_root.join(".freedas");
        std::fs::create_dir_all(&jsonc_dir).expect("mkdir");
        let jsonc_path = jsonc_dir.join("freedas.jsonc");
        std::fs::write(
            &jsonc_path,
            "// Project MCP config comment\n{\n  \"mcp\": {\n    // Existing server comment\n    \"old\": {\"type\": \"local\", \"command\": [\"echo\", \"old\"]}\n  }\n}\n",
        )
        .expect("write seed jsonc");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&jsonc_path, std::fs::Permissions::from_mode(0o644))
                .expect("chmod 644");
        }

        let server = app_with_auth(db, paths, Auth::default());
        let hdr = [("content-type", "application/json")];
        let (st, resp) = send(
            &server,
            "POST",
            "/mcp",
            Some(r#"{"name":"acme.docs","config":{"type":"local","command":["echo","docs"]}}"#),
            &hdr,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{resp}");
        assert_eq!(resp["ok"], json!(true));

        let on_disk = std::fs::read_to_string(&jsonc_path).expect("read updated jsonc");
        assert!(
            on_disk.contains("// Project MCP config comment"),
            "{on_disk}"
        );
        assert!(on_disk.contains("// Existing server comment"), "{on_disk}");
        let parsed: Value = jsonc_parser::parse_to_serde_value::<Value>(
            &on_disk,
            &jsonc_parser::ParseOptions::default(),
        )
        .expect("valid jsonc");
        assert_eq!(parsed["mcp"]["old"]["command"], json!(["echo", "old"]));
        assert_eq!(
            parsed["mcp"]["acme.docs"]["command"],
            json!(["echo", "docs"])
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&jsonc_path)
                .expect("metadata")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600, "expected 0600 permissions, got {mode:o}");
        }
    }

    #[tokio::test]
    async fn post_mcp_global_scope_writes_global_config_and_rejects_unknown_scope() {
        let (_dir, db, paths) = setup();
        let global = paths.global_config();
        let project_cfg = paths.project_root.join(".freedas").join("freedas.jsonc");
        let server = app_with_auth(db, paths, Auth::default());
        let hdr = [("content-type", "application/json")];
        let (st, resp) = send(
            &server,
            "POST",
            "/mcp",
            Some(
                r#"{"name":"glob","scope":"global","config":{"type":"local","command":["echo","g"]}}"#,
            ),
            &hdr,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{resp}");
        assert_eq!(resp["scope"], json!("global"));
        let on_disk = std::fs::read_to_string(&global).expect("global config written");
        assert!(on_disk.contains("\"glob\""), "{on_disk}");
        assert!(!project_cfg.exists(), "project config must stay untouched");
        let (st, _) = send(
            &server,
            "POST",
            "/mcp",
            Some(r#"{"name":"x","scope":"galaxy","config":{"type":"local","command":["echo"]}}"#),
            &hdr,
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn post_mcp_rejects_unknown_fields_and_wrong_types_without_writing_config() {
        let (_dir, db, paths) = setup();
        let jsonc_path = paths.project_root.join(".freedas").join("freedas.jsonc");
        let server = app_with_auth(db, paths, Auth::default());
        let hdr = [("content-type", "application/json")];

        for payload in [
            r#"{"name":"bad-unknown","config":{"type":"local","command":["echo"],"extra_flag":true}}"#,
            r#"{"name":"bad-cmd","config":{"type":"local","command":"echo"}}"#,
            r#"{"name":"bad-timeout","config":{"type":"local","command":["echo"],"timeout_ms":"fast"}}"#,
            r#"{"name":"bad-url","config":{"type":"remote","url":12345}}"#,
            r#"{"name":"bad-env","config":{"type":"local","command":["echo"],"environment":["A=1"]}}"#,
        ] {
            let (st, resp) = send(&server, "POST", "/mcp", Some(payload), &hdr).await;
            assert_eq!(st, StatusCode::BAD_REQUEST, "payload={payload} resp={resp}");
            assert!(
                !jsonc_path.exists(),
                "invalid payload must not write config: {payload}"
            );
        }

        let (st, resp) = send(
            &server,
            "POST",
            "/mcp",
            Some(
                r#"{"name":"valid.srv","config":{"type":"local","command":["echo","ok"],"environment":{"FOO":"bar"},"timeout_ms":5000}}"#,
            ),
            &hdr,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{resp}");
        assert!(jsonc_path.exists());
    }

    #[tokio::test]
    async fn post_mcp_semantic_validation_rejects_invalid_names_and_configs() {
        let (_dir, db, paths) = setup();
        let jsonc_path = paths.project_root.join(".freedas").join("freedas.jsonc");
        let server = app_with_auth(db, paths, Auth::default());
        let hdr = [("content-type", "application/json")];

        let invalid_payloads = [
            // Invalid names: empty, whitespace, control, path chars.
            r#"{"name":"","config":{"type":"local","command":["echo"]}}"#,
            r#"{"name":"   ","config":{"type":"local","command":["echo"]}}"#,
            r#"{"name":"bad name","config":{"type":"local","command":["echo"]}}"#,
            r#"{"name":" bad","config":{"type":"local","command":["echo"]}}"#,
            "{\"name\":\"bad\\nname\",\"config\":{\"type\":\"local\",\"command\":[\"echo\"]}}",
            r#"{"name":".","config":{"type":"local","command":["echo"]}}"#,
            r#"{"name":"..","config":{"type":"local","command":["echo"]}}"#,
            r#"{"name":"../escape","config":{"type":"local","command":["echo"]}}"#,
            r#"{"name":"a/b","config":{"type":"local","command":["echo"]}}"#,
            r#"{"name":"a\\b","config":{"type":"local","command":["echo"]}}"#,
            r#"{"name":"/abs","config":{"type":"local","command":["echo"]}}"#,
            // Invalid config shape / missing transport / unknown type.
            r#"{"name":"no-cfg"}"#,
            r#"{"name":"null-cfg","config":null}"#,
            r#"{"name":"empty-cfg","config":{}}"#,
            r#"{"name":"bad-type","config":{"type":"websocket","url":"https://93.184.216.34/mcp"}}"#,
            // Local transport semantic invariants.
            r#"{"name":"local-no-cmd","config":{"type":"local"}}"#,
            r#"{"name":"local-empty-cmd","config":{"type":"local","command":[]}}"#,
            r#"{"name":"local-empty-cmd0","config":{"type":"local","command":["","arg"]}}"#,
            r#"{"name":"local-blank-cmd0","config":{"type":"local","command":["   "]}}"#,
            r#"{"name":"local-with-url","config":{"type":"local","command":["echo"],"url":"https://93.184.216.34/mcp"}}"#,
            // Remote transport semantic invariants.
            r#"{"name":"remote-no-url","config":{"type":"remote"}}"#,
            r#"{"name":"remote-empty-url","config":{"type":"remote","url":""}}"#,
            r#"{"name":"remote-bad-url","config":{"type":"remote","url":"not-a-url"}}"#,
            r#"{"name":"remote-ftp-url","config":{"type":"remote","url":"ftp://93.184.216.34/mcp"}}"#,
            r#"{"name":"remote-http-nonloopback","config":{"type":"remote","url":"http://93.184.216.34/mcp"}}"#,
            r#"{"name":"remote-ws-url","config":{"type":"remote","url":" https://93.184.216.34/mcp"}}"#,
            r#"{"name":"remote-with-cmd","config":{"type":"remote","url":"https://93.184.216.34/mcp","command":["echo"]}}"#,
            // Conflicting or invalid implicit transport & timeout.
            r#"{"name":"both-transports","config":{"url":"https://93.184.216.34/mcp","command":["echo"]}}"#,
            r#"{"name":"zero-timeout","config":{"type":"local","command":["echo"],"timeout_ms":0}}"#,
        ];

        for payload in invalid_payloads {
            let (st, resp) = send(&server, "POST", "/mcp", Some(payload), &hdr).await;
            assert_eq!(st, StatusCode::BAD_REQUEST, "payload={payload} resp={resp}");
            assert!(
                resp["error"].as_str().is_some_and(|e| !e.is_empty()),
                "{resp}"
            );
            assert!(
                !jsonc_path.exists(),
                "invalid payload must not write config: {payload}"
            );
        }

        // Valid remote loopback endpoint succeeds and writes config.
        let (st, resp) = send(
            &server,
            "POST",
            "/mcp",
            Some(r#"{"name":"valid-remote","config":{"type":"remote","url":"http://127.0.0.1:4321/mcp","timeout_ms":5000}}"#),
            &hdr,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{resp}");
        assert!(jsonc_path.exists());

        // Bracketed IPv6 private/loopback literals and URL userinfo must be refused.
        for blocked in [
            r#"{"name":"u1","config":{"type":"remote","url":"https://user:pass@93.184.216.34/mcp"}}"#,
            r#"{"name":"u2","config":{"type":"remote","url":"http://user@127.0.0.1:4321/mcp"}}"#,
            r#"{"name":"v6loop","config":{"type":"remote","url":"https://[::1]/mcp"}}"#,
            r#"{"name":"v6mapped","config":{"type":"remote","url":"https://[::ffff:127.0.0.1]/mcp"}}"#,
            r#"{"name":"v6ula","config":{"type":"remote","url":"https://[fc00::1]/mcp"}}"#,
            r#"{"name":"v6ll","config":{"type":"remote","url":"https://[fe80::1]/mcp"}}"#,
        ] {
            let (st, resp) = send(&server, "POST", "/mcp", Some(blocked), &hdr).await;
            assert_eq!(st, StatusCode::BAD_REQUEST, "blocked={blocked} resp={resp}");
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn server_rejects_symlinks_on_config_agents_md_and_commands() {
        let (dir, db, paths) = setup();
        let pid = db.ensure_project(&paths.project_root).expect("project");
        let sid = db
            .create_session(&pid, "build", "symlink defense", None)
            .expect("session");

        // Outside targets that must remain intact.
        let outside_cfg = dir.path().join("outside-cfg.json");
        std::fs::write(&outside_cfg, r#"{"keep":true}"#).unwrap();
        let outside_agents = dir.path().join("outside-agents.md");
        std::fs::write(&outside_agents, "DO NOT OVERWRITE\n").unwrap();
        let outside_cmd = dir.path().join("outside-cmd.md");
        std::fs::write(&outside_cmd, "---\ndescription: secret\n---\nsecret").unwrap();

        // Symlinked project .freedas/freedas.jsonc
        let proj_cfg_dir = paths.project_root.join(".freedas");
        std::fs::create_dir_all(&proj_cfg_dir).unwrap();
        std::os::unix::fs::symlink(&outside_cfg, proj_cfg_dir.join("freedas.jsonc")).unwrap();

        // Symlinked global command
        let cmd_dir = paths.config_dir.join("commands");
        std::fs::create_dir_all(&cmd_dir).unwrap();
        std::os::unix::fs::symlink(&outside_cmd, cmd_dir.join("evilcmd.md")).unwrap();

        // Symlinked AGENTS.md and pre-planted AGENTS.md.tmp
        let agents_path = paths.project_root.join("AGENTS.md");
        std::os::unix::fs::symlink(&outside_agents, &agents_path).unwrap();
        std::os::unix::fs::symlink(&outside_agents, paths.project_root.join("AGENTS.md.tmp"))
            .unwrap();

        let server = app_with_auth(db, paths.clone(), Auth::default());
        let hdr = [("content-type", "application/json")];

        let (mcp_st, mcp_resp) = send(
            &server,
            "POST",
            "/mcp",
            Some(r#"{"name":"symtest","config":{"type":"local","command":["echo"]}}"#),
            &hdr,
        )
        .await;
        assert_eq!(mcp_st, StatusCode::BAD_REQUEST, "{mcp_resp}");
        assert_eq!(
            std::fs::read_to_string(&outside_cfg).unwrap(),
            r#"{"keep":true}"#
        );

        let (init_st, init_resp) =
            send(&server, "POST", &format!("/session/{sid}/init"), None, &hdr).await;
        assert_eq!(init_st, StatusCode::BAD_REQUEST, "{init_resp}");
        assert_eq!(
            std::fs::read_to_string(&outside_agents).unwrap(),
            "DO NOT OVERWRITE\n"
        );

        // Even with real AGENTS.md, pre-planted AGENTS.md.tmp symlink must stay untouched.
        std::fs::remove_file(&agents_path).unwrap();
        let (ok_init, ok_resp) =
            send(&server, "POST", &format!("/session/{sid}/init"), None, &hdr).await;
        assert_eq!(ok_init, StatusCode::OK, "{ok_resp}");
        assert_eq!(
            std::fs::read_to_string(&outside_agents).unwrap(),
            "DO NOT OVERWRITE\n"
        );

        // Symlinked command file must neither appear in /command nor run via POST /command.
        let (cmd_list_st, cmd_list) = send(&server, "GET", "/command", None, &[]).await;
        assert_eq!(cmd_list_st, StatusCode::OK);
        assert!(
            !cmd_list
                .as_array()
                .expect("command list")
                .iter()
                .any(|c| c["name"] == "evilcmd"),
            "{cmd_list}"
        );
        let (cmd_run_st, _) = send(
            &server,
            "POST",
            &format!("/session/{sid}/command"),
            Some(r#"{"name":"evilcmd","args":""}"#),
            &hdr,
        )
        .await;
        assert_eq!(cmd_run_st, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn effective_config_caches_unchanged_files_and_picks_up_edits_and_mutations() {
        let (_dir, db, paths) = setup();
        std::fs::create_dir_all(&paths.config_dir).expect("config dir");
        let global_cfg = paths.config_dir.join("freedas.jsonc");
        std::fs::write(&global_cfg, "{\n  \"theme\": \"dark\"\n}\n").expect("write global");

        let state = AppState::new(db, paths.clone());
        let server = router(state.clone(), Auth::default());
        let hdr = [("content-type", "application/json")];

        // First request loads from disk; repeated requests hit cache without re-parsing.
        let (st, body1) = send(&server, "GET", "/config", None, &[]).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body1["theme"], "dark");
        assert_eq!(
            state
                .config_load_count
                .load(std::sync::atomic::Ordering::Relaxed),
            1
        );

        for path in ["/config", "/provider", "/model", "/mcp"] {
            let (st, _) = send(&server, "GET", path, None, &[]).await;
            assert_eq!(st, StatusCode::OK, "GET {path}");
        }
        assert_eq!(
            state
                .config_load_count
                .load(std::sync::atomic::Ordering::Relaxed),
            1,
            "unchanged config files must not trigger re-reading/re-parsing"
        );

        // External edit on disk (even with a different value of the same length) invalidates cache.
        std::fs::write(&global_cfg, "{\n  \"theme\": \"warm\"\n}\n").expect("rewrite global");
        let (st, body2) = send(&server, "GET", "/config", None, &[]).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body2["theme"], "warm");
        assert_eq!(
            state
                .config_load_count
                .load(std::sync::atomic::Ordering::Relaxed),
            2
        );

        // Creating a project config file invalidates cache and merges project layer.
        let proj_jsonc = paths.project_root.join(".freedas").join("freedas.jsonc");
        std::fs::create_dir_all(proj_jsonc.parent().unwrap()).expect("mkdir .freedas");
        std::fs::write(&proj_jsonc, "{\n  \"variant\": \"high\"\n}\n").expect("write proj");
        let (st, body3) = send(&server, "GET", "/config", None, &[]).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body3["variant"], "high");
        assert_eq!(
            state
                .config_load_count
                .load(std::sync::atomic::Ordering::Relaxed),
            3
        );

        // PATCH /config invalidates and picks up the new global value immediately.
        let (st, patched) = send(
            &server,
            "PATCH",
            "/config",
            Some(r#"{"theme":"light"}"#),
            &hdr,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{patched}");
        assert_eq!(patched["theme"], "light");
        assert_eq!(
            state
                .config_load_count
                .load(std::sync::atomic::Ordering::Relaxed),
            4
        );
        // Subsequent GET hits cache again.
        let (st, body4) = send(&server, "GET", "/config", None, &[]).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body4["theme"], "light");
        assert_eq!(
            state
                .config_load_count
                .load(std::sync::atomic::Ordering::Relaxed),
            4
        );

        // POST /mcp invalidates cache so GET /mcp sees the newly added server immediately.
        let (st, mcp_resp) = send(
            &server,
            "POST",
            "/mcp",
            Some(r#"{"name":"cached-check","config":{"type":"local","command":["echo","ok"]}}"#),
            &hdr,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{mcp_resp}");
        let (st, list_body) = send(&server, "GET", "/mcp", None, &[]).await;
        assert_eq!(st, StatusCode::OK);
        assert!(
            list_body
                .as_array()
                .unwrap()
                .iter()
                .any(|item| item["name"] == "cached-check"),
            "{list_body}"
        );
        assert_eq!(
            state
                .config_load_count
                .load(std::sync::atomic::Ordering::Relaxed),
            5
        );
    }

    #[tokio::test]
    async fn get_mcp_scopes_status_to_workspace_paths() {
        let (_dir_a, db_a, paths_a) = setup();
        let (_dir_b, db_b, paths_b) = setup();
        let cfg_json = json!({
            "mcp": {
                "shared-broken": {
                    "type": "local",
                    "command": ["/nonexistent-freedas-mcp-bin"]
                }
            }
        });
        for paths in [&paths_a, &paths_b] {
            std::fs::create_dir_all(&paths.config_dir).expect("config dir");
            std::fs::create_dir_all(&paths.data_dir).expect("data dir");
            std::fs::write(
                paths.config_dir.join("freedas.json"),
                serde_json::to_string_pretty(&cfg_json).unwrap(),
            )
            .expect("write global config");
        }

        let bad_cfg = freedas_core::config::McpServerConfig {
            server_type: Some("local".into()),
            command: Some(vec!["/nonexistent-freedas-mcp-bin".into()]),
            ..Default::default()
        };
        let err = freedas_mcp::connect_configured_with_options(
            &paths_a,
            "shared-broken",
            &bad_cfg,
            None,
            true,
            None,
        )
        .await
        .err()
        .expect("broken command must fail");
        assert!(!err.is_empty());

        let server_a = app_with_auth(db_a, paths_a, Auth::default());
        let server_b = app_with_auth(db_b, paths_b, Auth::default());

        let (st_a, body_a) = send(&server_a, "GET", "/mcp", None, &[]).await;
        assert_eq!(st_a, StatusCode::OK, "{body_a}");
        let row_a = body_a
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["name"] == "shared-broken")
            .unwrap();
        assert_eq!(row_a["state"], "error", "{body_a}");
        assert!(row_a["error"].as_str().is_some(), "{body_a}");

        let (st_b, body_b) = send(&server_b, "GET", "/mcp", None, &[]).await;
        assert_eq!(st_b, StatusCode::OK, "{body_b}");
        let row_b = body_b
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["name"] == "shared-broken")
            .unwrap();
        assert_eq!(row_b["state"], "unknown", "{body_b}");
        assert!(row_b["error"].is_null(), "{body_b}");
    }

    #[tokio::test]
    async fn list_models_reflects_anthropic_wire_api_refresh_and_context_overrides() {
        let (_dir, db, paths) = setup();
        std::fs::create_dir_all(&paths.data_dir).expect("data dir");
        std::fs::create_dir_all(&paths.config_dir).expect("config dir");
        freedas_provider::save_api_key(&paths.data_dir, "anthproxy", "sk-ant-srv-99")
            .expect("save api key");

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr = listener.local_addr().expect("addr");
        let mock_app = axum::Router::new().route(
            "/v1/models",
            axum::routing::get(|headers: axum::http::HeaderMap| async move {
                let api_key = headers
                    .get("x-api-key")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("");
                let version = headers
                    .get("anthropic-version")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("");
                if api_key == "sk-ant-srv-99" && version == "2023-06-01" {
                    (
                        StatusCode::OK,
                        Json(json!({ "data": [{ "id": "claude-proxy-4" }] })),
                    )
                } else {
                    (
                        StatusCode::UNAUTHORIZED,
                        Json(json!({ "error": "missing anthropic headers" })),
                    )
                }
            }),
        );
        tokio::spawn(async move {
            let _ = axum::serve(listener, mock_app).await;
        });

        std::fs::write(
            paths.global_config(),
            serde_json::to_vec(&json!({
                "context_limit": 250_000,
                "providers": {
                    "anthproxy": {
                        "base_url": format!("http://{addr}/v1"),
                        "wire_api": "anthropic",
                        "models": ["pinned-m"],
                        "model_context_window": 300_000
                    }
                }
            }))
            .unwrap(),
        )
        .expect("write config");

        let server = app_with_auth(db, paths, Auth::default());
        let (status, refreshed) = send(&server, "GET", "/model?refresh=true", None, &[]).await;
        assert_eq!(status, StatusCode::OK, "{refreshed}");
        let arr = refreshed.as_array().expect("models array");
        let discovered = arr
            .iter()
            .find(|m| m["full_id"] == "anthproxy/claude-proxy-4")
            .expect("discovered anthropic model");
        assert_eq!(discovered["configured"], true);
        assert_eq!(discovered["wire_api"], "anthropic");
        assert_eq!(discovered["context"], 300_000);

        let pinned = arr
            .iter()
            .find(|m| m["full_id"] == "anthproxy/pinned-m")
            .expect("pinned anthropic model");
        assert_eq!(pinned["wire_api"], "anthropic");
        assert_eq!(pinned["context"], 300_000);

        let builtin_gpt = arr
            .iter()
            .find(|m| m["full_id"] == "openai/gpt-4o")
            .expect("builtin gpt-4o");
        assert_eq!(builtin_gpt["context"], 250_000);
    }

    #[tokio::test]
    async fn session_diff_uses_shadow_index_records_deletes_worktree_cwd_and_cached_without_head() {
        let (_dir, db, paths) = setup();
        let root = &paths.project_root;
        std::fs::create_dir_all(root.join("target/debug")).unwrap();
        std::fs::write(root.join("keep.txt"), "untouched\n").unwrap();
        std::fs::write(root.join("app.txt"), "v1\n").unwrap();
        std::fs::write(root.join("gone.txt"), "drop1\ndrop2\n").unwrap();
        std::fs::write(root.join("target/debug/ignored.bin"), b"ignored").unwrap();

        let pid = db.ensure_project(root).unwrap();
        let sid = db.create_session(&pid, "build", "diff-test", None).unwrap();
        let msg = db.add_message(&sid, "user", &json!({})).unwrap();
        let store = freedas_git::SnapshotStore::open(&paths.data_dir, &pid)
            .await
            .unwrap();
        let sha = store
            .snapshot(root, &tokio_util::sync::CancellationToken::new())
            .await
            .unwrap();
        db.record_snapshot(&sid, &msg, &sha).unwrap();

        // Edit app.txt, add fresh.txt, delete gone.txt; leave keep.txt unchanged.
        std::fs::write(root.join("app.txt"), "v2\n").unwrap();
        std::fs::write(root.join("fresh.txt"), "added\n").unwrap();
        std::fs::remove_file(root.join("gone.txt")).unwrap();
        std::fs::write(root.join("target/debug/new.bin"), b"still ignored").unwrap();

        let server = app_with_auth(db.clone(), paths.clone(), Auth::default());
        let (status, res) = send(
            &server,
            "GET",
            &format!("/session/{sid}/diff?scope=auto"),
            None,
            &[],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{res}");
        assert_eq!(res["source"], "snapshot");
        let diff_str = res["diff"].as_str().unwrap();
        assert!(
            !diff_str.contains("keep.txt"),
            "untouched tracked file must not show deleted: {diff_str}"
        );
        assert!(
            !diff_str.contains("target/"),
            "excluded directory must not appear in diff: {diff_str}"
        );
        let files = res["files"].as_array().unwrap();
        assert!(
            files
                .iter()
                .any(|f| f["path"] == "app.txt" && f["added"] == 1 && f["removed"] == 1),
            "expected modified app.txt in files: {files:?}"
        );
        assert!(
            files
                .iter()
                .any(|f| f["path"] == "fresh.txt" && f["added"] == 1 && f["removed"] == 0),
            "expected added fresh.txt in files: {files:?}"
        );
        assert!(
            files
                .iter()
                .any(|f| f["path"] == "gone.txt" && f["added"] == 0 && f["removed"] == 2),
            "expected deleted gone.txt in files: {files:?}"
        );

        // Worktree session (`full.cwd` pointing at another valid directory) diffs against cwd.
        let wt_dir = _dir.path().join("worktree-cwd");
        std::fs::create_dir_all(&wt_dir).unwrap();
        std::fs::write(wt_dir.join("wt_only.txt"), "from worktree\n").unwrap();
        assert!(
            std::process::Command::new("git")
                .args(["init"])
                .current_dir(&wt_dir)
                .status()
                .unwrap()
                .success()
        );
        assert!(
            std::process::Command::new("git")
                .args(["add", "wt_only.txt"])
                .current_dir(&wt_dir)
                .status()
                .unwrap()
                .success()
        );
        let wt_sid = db
            .create_session_with(
                &pid,
                "build",
                "wt-diff",
                None,
                Some(wt_dir.to_str().unwrap()),
                true,
            )
            .unwrap();
        let (status, wt_res) = send(
            &server,
            "GET",
            &format!("/session/{wt_sid}/diff?scope=working"),
            None,
            &[],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{wt_res}");
        assert_eq!(wt_res["source"], "working_tree");
        let wt_files = wt_res["files"].as_array().unwrap();
        assert!(
            wt_files
                .iter()
                .any(|f| f["path"] == "wt_only.txt" && f["added"] == 1),
            "expected staged file in repo without HEAD via --cached fallback: {wt_res}"
        );
    }

    #[tokio::test]
    async fn batched_sessions_usage_returns_project_totals_and_respects_filters() {
        let (_dir, db, paths) = setup();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let s1 = db.create_session(&pid, "build", "s1", None).unwrap();
        let s2 = db.create_session(&pid, "build", "s2", None).unwrap();
        let s_arch = db.create_session(&pid, "build", "archived", None).unwrap();
        db.archive_session(&s_arch).unwrap();

        let other_root = _dir.path().join("other-proj");
        std::fs::create_dir_all(&other_root).unwrap();
        let other_pid = db.ensure_project(&other_root).unwrap();
        let s_other = db
            .create_session(&other_pid, "build", "foreign", None)
            .unwrap();

        db.record_usage(Some(&s1), "openai", "gpt-4o", 120, 45, 0, 0, 0.25, "turn")
            .unwrap();
        db.record_usage(Some(&s1), "openai", "gpt-4o", 30, 15, 0, 0, 0.10, "turn")
            .unwrap();
        db.record_usage(
            Some(&s_other),
            "openai",
            "gpt-4o",
            999,
            999,
            0,
            0,
            9.9,
            "turn",
        )
        .unwrap();

        let server = app_with_auth(db, paths, Auth::default());
        let (status, body) = send(&server, "GET", "/session/usage?limit=40", None, &[]).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body[&s1]["sessionID"], s1);
        assert_eq!(body[&s1]["inputTokens"], 150);
        assert_eq!(body[&s1]["outputTokens"], 60);
        assert!((body[&s1]["costUsd"].as_f64().unwrap() - 0.35).abs() < 1e-9);
        assert_eq!(body[&s2]["inputTokens"], 0);
        assert_eq!(body[&s2]["outputTokens"], 0);
        assert!(body.get(&s_arch).is_none(), "archived hidden by default");
        assert!(
            body.get(&s_other).is_none(),
            "foreign project session must not appear"
        );

        let (status, arch_body) =
            send(&server, "GET", "/session/usage?archived=true", None, &[]).await;
        assert_eq!(status, StatusCode::OK, "{arch_body}");
        assert!(arch_body.get(&s_arch).is_some());
        assert!(arch_body.get(&s1).is_none());

        let (status, list_default) = send(&server, "GET", "/session", None, &[]).await;
        assert_eq!(status, StatusCode::OK, "{list_default}");
        let items_default = list_default.as_array().unwrap();
        assert!(items_default.iter().all(|s| s["archived"] == false));
        assert!(items_default.iter().all(|s| s["id"] != s_arch));

        let (status, list_arch) = send(&server, "GET", "/session?archived=true", None, &[]).await;
        assert_eq!(status, StatusCode::OK, "{list_arch}");
        let items_arch = list_arch.as_array().unwrap();
        assert_eq!(items_arch.len(), 1);
        assert_eq!(items_arch[0]["id"], s_arch);
        assert_eq!(items_arch[0]["archived"], true);

        let (status, list_all) = send(&server, "GET", "/session?all=true", None, &[]).await;
        assert_eq!(status, StatusCode::OK, "{list_all}");
        let items_all = list_all.as_array().unwrap();
        assert!(
            items_all
                .iter()
                .any(|s| s["id"] == s1 && s["archived"] == false)
        );
        assert!(
            items_all
                .iter()
                .any(|s| s["id"] == s_arch && s["archived"] == true)
        );
    }

    #[tokio::test]
    async fn working_tree_diff_includes_untracked_files_and_excludes_gitignored() {
        let (_dir, db, paths) = setup();
        let root = &paths.project_root;
        std::process::Command::new("git")
            .args(["init"])
            .current_dir(root)
            .status()
            .unwrap();
        std::process::Command::new("git")
            .args(["config", "user.email", "t@t.local"])
            .current_dir(root)
            .status()
            .unwrap();
        std::process::Command::new("git")
            .args(["config", "user.name", "Tester"])
            .current_dir(root)
            .status()
            .unwrap();
        std::fs::write(root.join(".gitignore"), "ignored.log\n").unwrap();
        std::fs::write(root.join("tracked.txt"), "base\n").unwrap();
        std::process::Command::new("git")
            .args(["add", ".gitignore", "tracked.txt"])
            .current_dir(root)
            .status()
            .unwrap();
        std::process::Command::new("git")
            .args(["commit", "-m", "init"])
            .current_dir(root)
            .status()
            .unwrap();

        std::fs::write(root.join("tracked.txt"), "base\nedited\n").unwrap();
        std::fs::create_dir_all(root.join("sub")).unwrap();
        std::fs::write(root.join("sub/fresh.txt"), "line1\nline2\n").unwrap();
        std::fs::write(root.join("ignored.log"), "secret\n").unwrap();

        let pid = db.ensure_project(root).unwrap();
        let sid = db
            .create_session(&pid, "build", "wt-untracked", None)
            .unwrap();
        let server = app_with_auth(db, paths, Auth::default());

        let (status, body) = send(
            &server,
            "GET",
            &format!("/session/{sid}/diff?scope=working"),
            None,
            &[],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["source"], "working_tree");
        let diff = body["diff"].as_str().unwrap();
        assert!(diff.contains("+edited"), "{diff}");
        assert!(diff.contains("+++ b/sub/fresh.txt"), "{diff}");
        assert!(diff.contains("+line1\n+line2"), "{diff}");
        assert!(!diff.contains("ignored.log"), "{diff}");
        let files = body["files"].as_array().unwrap();
        assert!(
            files
                .iter()
                .any(|f| f["path"] == "tracked.txt" && f["added"] == 1)
        );
        assert!(
            files
                .iter()
                .any(|f| f["path"] == "sub/fresh.txt" && f["added"] == 2)
        );
        let untracked = body["untracked"].as_array().unwrap();
        assert!(
            untracked.iter().any(|u| u == "sub/fresh.txt"),
            "{untracked:?}"
        );
        assert!(
            !untracked.iter().any(|u| u == "ignored.log"),
            "{untracked:?}"
        );
    }

    #[tokio::test]
    async fn mcp_delete_and_skill_plugin_memory_endpoints_work() {
        let (_dir, db, paths) = setup();
        let root = &paths.project_root;
        std::fs::create_dir_all(root.join(".freedas/skills/deploy")).unwrap();
        std::fs::write(
            root.join(".freedas/skills/deploy/SKILL.md"),
            "---\nname: deploy\ndescription: Ship release\n---\nRun release checklist.\n",
        )
        .unwrap();
        std::fs::create_dir_all(root.join(".freedas/plugins")).unwrap();
        std::fs::write(
            root.join(".freedas/plugins/lint.js"),
            "export function init() {}",
        )
        .unwrap();
        std::fs::create_dir_all(paths.config_dir.join("plugins")).unwrap();
        std::fs::write(
            paths.config_dir.join("plugins/user-helper.js"),
            "export function init() {}",
        )
        .unwrap();
        std::fs::write(
            paths.global_config(),
            r#"{"mcp":{"global-srv":{"type":"remote","url":"http://127.0.0.1:4322/mcp"}}}"#,
        )
        .unwrap();

        let server = app_with_auth(db.clone(), paths.clone(), Auth::default());
        let hdr = [("content-type", "application/json")];

        // POST /mcp then DELETE /mcp/{name} (with global vs project scope)
        let (st, add_res) = send(
            &server,
            "POST",
            "/mcp",
            Some(r#"{"name":"temp-srv","config":{"type":"remote","url":"http://127.0.0.1:4321/mcp"}}"#),
            &hdr,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{add_res}");
        let (st, list_before) = send(&server, "GET", "/mcp", None, &[]).await;
        assert_eq!(st, StatusCode::OK);
        let list_arr = list_before.as_array().unwrap();
        assert!(
            list_arr
                .iter()
                .any(|m| m["name"] == "temp-srv" && m["scope"] == "project"),
            "{list_before}"
        );
        assert!(
            list_arr
                .iter()
                .any(|m| m["name"] == "global-srv" && m["scope"] == "global"),
            "{list_before}"
        );

        let (st, global_proj_del) = send(&server, "DELETE", "/mcp/global-srv", None, &[]).await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{global_proj_del}");
        let (st, global_del) =
            send(&server, "DELETE", "/mcp/global-srv?scope=global", None, &[]).await;
        assert_eq!(st, StatusCode::OK, "{global_del}");
        assert_eq!(global_del["scope"], "global");

        let (st, del_res) = send(&server, "DELETE", "/mcp/temp-srv", None, &[]).await;
        assert_eq!(st, StatusCode::OK, "{del_res}");
        assert_eq!(del_res["removed"], true);
        assert_eq!(del_res["scope"], "project");
        let (st, list_after) = send(&server, "GET", "/mcp", None, &[]).await;
        assert_eq!(st, StatusCode::OK);
        assert!(
            !list_after
                .as_array()
                .unwrap()
                .iter()
                .any(|m| m["name"] == "temp-srv" || m["name"] == "global-srv")
        );
        let (st, missing_del) = send(&server, "DELETE", "/mcp/temp-srv", None, &[]).await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{missing_del}");

        // GET /skill & GET /plugin (both respect trust_project_code)
        let (st, untrusted_skills) = send(&server, "GET", "/skill", None, &[]).await;
        assert_eq!(st, StatusCode::OK, "{untrusted_skills}");
        assert!(
            !untrusted_skills
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s["id"] == "deploy")
        );
        let (st, untrusted_plugins) = send(&server, "GET", "/plugin", None, &[]).await;
        assert_eq!(st, StatusCode::OK, "{untrusted_plugins}");
        let untrusted_plug_arr = untrusted_plugins.as_array().unwrap();
        assert!(
            !untrusted_plug_arr.iter().any(|p| p["id"] == "lint"),
            "project plugin leaked while untrusted: {untrusted_plugins}"
        );
        assert!(
            untrusted_plug_arr
                .iter()
                .any(|p| p["id"] == "user-helper" && p["scope"] == "global"),
            "global plugin should remain visible while untrusted: {untrusted_plugins}"
        );

        let (st, _) = send(
            &server,
            "PATCH",
            "/config",
            Some(r#"{"trust_project_code":true}"#),
            &hdr,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let (st, skills) = send(&server, "GET", "/skill", None, &[]).await;
        assert_eq!(st, StatusCode::OK, "{skills}");
        assert!(
            skills
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s["id"] == "deploy")
        );

        let (st, plugins) = send(&server, "GET", "/plugin", None, &[]).await;
        assert_eq!(st, StatusCode::OK, "{plugins}");
        assert!(
            plugins
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p["id"] == "lint" && p["kind"] == "js" && p["scope"] == "project"),
            "{plugins}"
        );

        // GET/POST/DELETE /memory & ?all=true
        let (st, mem_create) = send(
            &server,
            "POST",
            "/memory",
            Some(r#"{"kind":"decision","text":"Always run cargo clippy before commit"}"#),
            &hdr,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{mem_create}");
        let mem_id = mem_create["id"].as_str().unwrap().to_string();

        // Secret rejection
        let (st, secret_err) = send(
            &server,
            "POST",
            "/memory",
            Some(r#"{"kind":"fact","text":"api key is sk-ant-api03-secret1234567890"}"#),
            &hdr,
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{secret_err}");

        let (st, mem_list) = send(&server, "GET", "/memory", None, &[]).await;
        assert_eq!(st, StatusCode::OK, "{mem_list}");
        assert!(
            mem_list
                .as_array()
                .unwrap()
                .iter()
                .any(|m| m["id"] == mem_id)
        );

        let (st, mem_all) = send(&server, "GET", "/memory?all=true", None, &[]).await;
        assert_eq!(st, StatusCode::OK, "{mem_all}");
        assert!(
            mem_all
                .as_array()
                .unwrap()
                .iter()
                .any(|m| m["id"] == mem_id)
        );

        let (st, mem_del) = send(&server, "DELETE", &format!("/memory/{mem_id}"), None, &[]).await;
        assert_eq!(st, StatusCode::OK, "{mem_del}");

        // Tombstone blocks re-adding forgotten text
        let (st, tomb_err) = send(
            &server,
            "POST",
            "/memory",
            Some(r#"{"kind":"decision","text":"Always run cargo clippy before commit"}"#),
            &hdr,
        )
        .await;
        assert_eq!(st, StatusCode::CONFLICT, "{tomb_err}");
    }

    #[tokio::test]
    async fn stats_quota_returns_windows_providers_caps_project_scope_and_openapi_route() {
        let (_dir, db, paths) = setup();
        std::fs::create_dir_all(&paths.config_dir).expect("config dir");
        std::fs::write(
            paths.global_config(),
            serde_json::to_vec(&json!({
                "router": {
                    "budget_usd": 12.5,
                    "window_5h_tokens": 5000,
                    "weekly_tokens": 50000,
                    "window_5h_turns": 10,
                    "weekly_turns": 100
                }
            }))
            .unwrap(),
        )
        .expect("write config");

        let pid = db.ensure_project(&paths.project_root).unwrap();
        let s1 = db
            .create_session(&pid, "build", "proj-quota", None)
            .unwrap();
        db.record_usage(
            Some(&s1),
            "anthropic",
            "claude-sonnet-4-5",
            600,
            200,
            50,
            0,
            0.045,
            "primary",
        )
        .unwrap();
        db.record_usage(
            Some(&s1),
            "openai",
            "gpt-4o",
            300,
            100,
            10,
            0,
            0.015,
            "primary",
        )
        .unwrap();

        let other_root = _dir.path().join("other-quota-proj");
        std::fs::create_dir_all(&other_root).unwrap();
        let other_pid = db.ensure_project(&other_root).unwrap();
        let s_other = db
            .create_session(&other_pid, "build", "foreign-quota", None)
            .unwrap();
        db.record_usage(
            Some(&s_other),
            "openai",
            "gpt-4o",
            1000,
            500,
            20,
            0,
            0.25,
            "primary",
        )
        .unwrap();

        let server = app_with_auth(db, paths, Auth::default());

        let (doc_st, doc) = send(&server, "GET", "/doc", None, &[]).await;
        assert_eq!(doc_st, StatusCode::OK);
        assert!(
            doc["paths"]["/stats/quota"]["get"].is_object(),
            "/doc missing GET /stats/quota: {doc}"
        );

        let (st, global_quota) = send(&server, "GET", "/stats/quota", None, &[]).await;
        assert_eq!(st, StatusCode::OK, "{global_quota}");
        assert_eq!(global_quota["project_scope"], false);
        assert_eq!(global_quota["caps"]["budget_usd"], 12.5);
        assert_eq!(global_quota["caps"]["window_5h_tokens"], 5000);
        assert_eq!(global_quota["caps"]["weekly_tokens"], 50000);
        assert_eq!(global_quota["caps"]["window_5h_turns"], 10);
        assert_eq!(global_quota["caps"]["weekly_turns"], 100);

        let w5 = &global_quota["windows"]["window_5h"];
        assert_eq!(w5["turns"], 3);
        assert_eq!(w5["turns_cap"], 10);
        assert_eq!(w5["turns_remaining"], 7);
        assert_eq!(w5["input"], 1900);
        assert_eq!(w5["output"], 800);
        assert_eq!(w5["tokens"], 2700);
        assert_eq!(w5["cache_read"], 80);
        assert_eq!(w5["tokens_cap"], 5000);
        assert_eq!(w5["tokens_remaining"], 2300);
        assert!((w5["cost"].as_f64().unwrap() - 0.31).abs() < 1e-9);
        let reset_5h = w5["resets_in_ms"].as_i64().expect("5h resets_in_ms");
        assert!(reset_5h > 0 && reset_5h <= freedas_db::WINDOW_5H_MS);

        let p5 = w5["providers"].as_array().expect("5h providers");
        assert_eq!(p5.len(), 2);
        assert_eq!(p5[0]["provider"], "openai");
        assert_eq!(p5[0]["turns"], 2);
        assert_eq!(p5[0]["tokens"], 1900);
        assert_eq!(p5[0]["input"], 1300);
        assert_eq!(p5[0]["output"], 600);
        assert_eq!(p5[0]["cache_read"], 30);
        assert!((p5[0]["cost"].as_f64().unwrap() - 0.265).abs() < 1e-9);
        assert!(p5[0]["resets_in_ms"].as_i64().is_some());
        assert_eq!(p5[1]["provider"], "anthropic");
        assert_eq!(p5[1]["turns"], 1);
        assert_eq!(p5[1]["tokens"], 800);

        let w7 = &global_quota["windows"]["window_7d"];
        assert_eq!(w7["turns"], 3);
        assert_eq!(w7["turns_cap"], 100);
        assert_eq!(w7["turns_remaining"], 97);
        assert_eq!(w7["tokens"], 2700);
        assert_eq!(w7["tokens_cap"], 50000);
        assert_eq!(w7["tokens_remaining"], 47300);
        let reset_7d = w7["resets_in_ms"].as_i64().expect("7d resets_in_ms");
        assert!(reset_7d > 0 && reset_7d <= freedas_db::WINDOW_7D_MS);
        assert_eq!(w7["providers"].as_array().unwrap().len(), 2);

        let (proj_st, proj_quota) =
            send(&server, "GET", "/stats/quota?project=true", None, &[]).await;
        assert_eq!(proj_st, StatusCode::OK, "{proj_quota}");
        assert_eq!(proj_quota["project_scope"], true);
        let pw5 = &proj_quota["windows"]["window_5h"];
        assert_eq!(pw5["turns"], 2);
        assert_eq!(pw5["turns_remaining"], 8);
        assert_eq!(pw5["input"], 900);
        assert_eq!(pw5["output"], 300);
        assert_eq!(pw5["tokens"], 1200);
        assert_eq!(pw5["cache_read"], 60);
        assert_eq!(pw5["tokens_remaining"], 3800);
        assert!((pw5["cost"].as_f64().unwrap() - 0.06).abs() < 1e-9);
        assert_eq!(pw5["providers"][0]["provider"], "anthropic");
        assert_eq!(pw5["providers"][1]["provider"], "openai");
        assert_eq!(proj_quota["windows"]["window_7d"]["turns"], 2);
        assert_eq!(proj_quota["windows"]["window_7d"]["turns_remaining"], 98);
    }

    async fn collect_sse_until_idle(
        mut rx: broadcast::Receiver<Value>,
        session_id: &str,
    ) -> Vec<Value> {
        let mut events = Vec::new();
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
        while tokio::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Ok(val)) => {
                    let is_idle = val["type"] == "session.idle" && val["sessionID"] == session_id;
                    events.push(val);
                    if is_idle {
                        break;
                    }
                }
                Ok(Err(broadcast::error::RecvError::Lagged(_))) => continue,
                _ => break,
            }
        }
        events
    }

    #[tokio::test]
    async fn spawn_run_emits_quota_error_codes_warning_sources_and_http_status_mapping() {
        let (_dir, db, paths) = setup();
        std::fs::create_dir_all(&paths.config_dir).expect("config dir");

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr = listener.local_addr().expect("addr");
        let mock_app = axum::Router::new()
            .route(
                "/ok/v1/chat/completions",
                axum::routing::post(|| async {
                    axum::response::Response::builder()
                        .status(200)
                        .header("content-type", "text/event-stream")
                        .body(Body::from(
                            "data: {\"choices\":[{\"delta\":{\"content\":\"warn-ok\"},\"finish_reason\":null}]}\n\n\
                             data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":10,\"completion_tokens\":4}}\n\n\
                             data: [DONE]\n\n",
                        ))
                        .unwrap()
                }),
            )
            .route(
                "/fail/v1/chat/completions",
                axum::routing::post(|| async {
                    (
                        StatusCode::BAD_REQUEST,
                        Json(json!({"error": {"message": "provider rejected request"}})),
                    )
                }),
            );
        tokio::spawn(async move {
            let _ = axum::serve(listener, mock_app).await;
        });

        let state = AppState::new(db.clone(), paths.clone());
        let server = router(state.clone(), Auth::default());
        let hdr = [("content-type", "application/json")];

        let (st_create, created) = send(&server, "POST", "/session", Some("{}"), &hdr).await;
        assert_eq!(st_create, StatusCode::OK, "{created}");
        let sid = created["id"].as_str().expect("session id").to_string();

        // 1. router.window_5h_turns = 0 rejects turn with session.error code "quota_exceeded".
        std::fs::write(
            paths.global_config(),
            serde_json::to_vec(&json!({
                "router": { "window_5h_turns": 0 }
            }))
            .unwrap(),
        )
        .unwrap();
        let rx_quota = state.bus.subscribe();
        let (st_msg, _) = send(
            &server,
            "POST",
            &format!("/session/{sid}/message"),
            Some(r#"{"text":"hello","auto":true}"#),
            &hdr,
        )
        .await;
        assert_eq!(st_msg, StatusCode::OK);
        let quota_events = collect_sse_until_idle(rx_quota, &sid).await;
        let quota_err = quota_events
            .iter()
            .find(|ev| ev["type"] == "session.error" && ev["sessionID"] == sid)
            .unwrap_or_else(|| panic!("expected session.error in {quota_events:?}"));
        assert_eq!(quota_err["code"], "quota_exceeded", "{quota_err}");
        assert!(
            quota_err["error"]
                .as_str()
                .is_some_and(|e| e.contains("quota exceeded")),
            "{quota_err}"
        );

        // 2. router.budget_usd = 0.0 rejects turn with session.error code "budget_exceeded".
        std::fs::write(
            paths.global_config(),
            serde_json::to_vec(&json!({
                "router": { "budget_usd": 0.0 }
            }))
            .unwrap(),
        )
        .unwrap();
        let rx_budget = state.bus.subscribe();
        let (st_msg, _) = send(
            &server,
            "POST",
            &format!("/session/{sid}/message"),
            Some(r#"{"text":"hello","auto":true}"#),
            &hdr,
        )
        .await;
        assert_eq!(st_msg, StatusCode::OK);
        let budget_events = collect_sse_until_idle(rx_budget, &sid).await;
        let budget_err = budget_events
            .iter()
            .find(|ev| ev["type"] == "session.error" && ev["sessionID"] == sid)
            .unwrap_or_else(|| panic!("expected session.error in {budget_events:?}"));
        assert_eq!(budget_err["code"], "budget_exceeded", "{budget_err}");

        // 3. Other errors omit "code" from session.error.
        std::fs::write(
            paths.global_config(),
            serde_json::to_vec(&json!({
                "router": { "mode": "off" },
                "model": "customfail/m1",
                "providers": {
                    "customfail": {
                        "base_url": format!("http://{addr}/fail/v1"),
                        "wire_api": "chat",
                        "models": ["m1"]
                    }
                }
            }))
            .unwrap(),
        )
        .unwrap();
        let rx_other = state.bus.subscribe();
        let (st_msg, _) = send(
            &server,
            "POST",
            &format!("/session/{sid}/message"),
            Some(r#"{"text":"hello","auto":true}"#),
            &hdr,
        )
        .await;
        assert_eq!(st_msg, StatusCode::OK);
        let other_events = collect_sse_until_idle(rx_other, &sid).await;
        let other_err = other_events
            .iter()
            .find(|ev| ev["type"] == "session.error" && ev["sessionID"] == sid)
            .unwrap_or_else(|| panic!("expected session.error in {other_events:?}"));
        assert!(
            other_err.get("code").is_none(),
            "non-quota error must omit code: {other_err}"
        );

        // 4. >=80% quota warning forwards once via RunEvent::Warning with source="quota".
        for _ in 0..4 {
            db.record_usage(Some(&sid), "customok", "m1", 20, 10, 0, 0, 0.0, "primary")
                .unwrap();
        }
        std::fs::write(
            paths.global_config(),
            serde_json::to_vec(&json!({
                "router": { "mode": "auto", "window_5h_turns": 5 },
                "providers": {
                    "customok": {
                        "base_url": format!("http://{addr}/ok/v1"),
                        "wire_api": "chat",
                        "models": ["m1"]
                    }
                }
            }))
            .unwrap(),
        )
        .unwrap();
        let rx_warn = state.bus.subscribe();
        let (st_msg, _) = send(
            &server,
            "POST",
            &format!("/session/{sid}/message"),
            Some(r#"{"text":"hello","auto":true}"#),
            &hdr,
        )
        .await;
        assert_eq!(st_msg, StatusCode::OK);
        let warn_events = collect_sse_until_idle(rx_warn, &sid).await;
        let quota_markers: Vec<_> = warn_events
            .iter()
            .filter(|ev| {
                ev["type"] == "session.marker"
                    && ev["sessionID"] == sid
                    && ev["marker"]
                        .as_str()
                        .is_some_and(|m| m.starts_with("warning: "))
            })
            .collect();
        assert_eq!(
            quota_markers.len(),
            1,
            "expected single quota marker without duplicate progress frame: {warn_events:?}"
        );
        assert_eq!(quota_markers[0]["source"], "quota");
        assert!(
            quota_markers[0]["marker"]
                .as_str()
                .unwrap()
                .contains("5h rolling"),
            "{}",
            quota_markers[0]
        );

        // 5. Direct handler error mapping for QuotaExceeded (429) and BudgetExceeded (402).
        let (st_q, Json(body_q)) =
            api_error_from_freedas(freedas_core::FreedasError::QuotaExceeded("5h cap".into()));
        assert_eq!(st_q, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(body_q["code"], "quota_exceeded");
        assert!(body_q["error"].as_str().unwrap().contains("quota exceeded"));

        let (st_b, Json(body_b)) =
            api_error_from_freedas(freedas_core::FreedasError::BudgetExceeded);
        assert_eq!(st_b, StatusCode::PAYMENT_REQUIRED);
        assert_eq!(body_b["code"], "budget_exceeded");
        assert_eq!(body_b["error"], "budget exceeded");

        let (st_p, Json(body_p)) =
            api_error_from_freedas(freedas_core::FreedasError::PermissionDenied {
                action: "bash".into(),
                resource: "rm".into(),
            });
        assert_eq!(st_p, StatusCode::FORBIDDEN);
        assert!(body_p.get("code").is_none());

        let (st_i, Json(body_i)) =
            api_error_from_freedas(freedas_core::FreedasError::Other("boom".into()));
        assert_eq!(st_i, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(body_i.get("code").is_none());
    }
}

#[derive(serde::Deserialize)]
pub struct PermissionReplyBody {
    pub response: Option<String>,
    #[serde(default)]
    pub prefix: Option<Vec<String>>,
    #[serde(default)]
    pub feedback: Option<String>,
}

async fn reply_permission(
    State(s): State<AppState>,
    AxumPath((session_id, perm)): AxumPath<(String, String)>,
    Json(body): Json<PermissionReplyBody>,
) -> ApiResult {
    if session_for(&s, &session_id)?.is_none() {
        return Err(missing(format!("session {session_id} not found")));
    }
    let mut pending = s.pending_perms.lock().expect("pending_perms");
    let suggested = match pending.get(&perm) {
        Some(p) if p.session_id == session_id => p.suggested_prefix.clone(),
        Some(_) => {
            return Err((
                StatusCode::CONFLICT,
                Json(json!({"error": "permission belongs to another session"})),
            ));
        }
        None => return Err(missing("unknown or answered permission")),
    };
    let raw = body.response.as_deref().unwrap_or("reject").trim();
    let eq_any = |opts: &[&str]| opts.iter().any(|o| raw.eq_ignore_ascii_case(o));
    let decision = if eq_any(&["p", "prefix", "allow_prefix"]) {
        let words: Vec<String> = body
            .prefix
            .unwrap_or_else(|| suggested.unwrap_or_default())
            .into_iter()
            .map(|w| w.trim().to_string())
            .filter(|w| !w.is_empty())
            .collect();
        if words.is_empty() {
            return Err(bad_request("prefix not available for this request"));
        }
        freedas_session::ApprovalDecision::AllowPrefix(words)
    } else if let Some(rest) = ["prefix:", "allow_prefix:"]
        .iter()
        .find_map(|pfx| freedas_core::starts_with_ascii_ci(raw, pfx).then(|| &raw[pfx.len()..]))
    {
        let words: Vec<String> = rest.split_whitespace().map(str::to_string).collect();
        if words.is_empty() {
            return Err(bad_request("non-empty prefix required"));
        }
        freedas_session::ApprovalDecision::AllowPrefix(words)
    } else if eq_any(&["always", "allow_always", "a"]) {
        freedas_session::ApprovalDecision::Always
    } else if eq_any(&["once", "allow_once", "allow", "y", "yes"]) {
        freedas_session::ApprovalDecision::Once
    } else {
        match body
            .feedback
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(fb) => freedas_session::ApprovalDecision::RejectWithFeedback(fb.to_string()),
            None => freedas_session::ApprovalDecision::Reject,
        }
    };
    let perm = pending.remove(&perm).expect("checked above");
    let _ = perm.reply.send(decision);
    Ok(Json(json!({"ok": true})))
}

#[derive(serde::Deserialize, Default)]
pub struct QuestionReplyBody {
    #[serde(default)]
    pub selected: Vec<String>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub declined: bool,
    #[serde(default)]
    pub response: Option<String>,
}

async fn reply_question(
    State(s): State<AppState>,
    AxumPath((session_id, qid)): AxumPath<(String, String)>,
    Json(body): Json<QuestionReplyBody>,
) -> ApiResult {
    if session_for(&s, &session_id)?.is_none() {
        return Err(missing(format!("session {session_id} not found")));
    }
    let mut pending = s.pending_questions.lock().expect("pending_questions");
    let prompt = match pending.get(&qid) {
        Some(q) if q.session_id == session_id => q.prompt.clone(),
        Some(_) => {
            return Err((
                StatusCode::CONFLICT,
                Json(json!({"error": "question belongs to another session"})),
            ));
        }
        None => return Err(missing("unknown or answered question")),
    };
    let selected: Vec<String> = body
        .selected
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let text = body
        .text
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty());
    let reply = if body.declined {
        freedas_tools::QuestionReply::Declined
    } else if !selected.is_empty() || text.is_some() {
        if selected.is_empty() && !prompt.allow_freeform {
            if let Some(raw) = text.as_deref() {
                match freedas_tools::QuestionReply::parse(raw, Some(&prompt)) {
                    freedas_tools::QuestionReply::Declined => {
                        return Err(bad_request("select one of the offered options"));
                    }
                    other => other,
                }
            } else {
                return Err(bad_request("select one of the offered options"));
            }
        } else {
            freedas_tools::QuestionReply::Answered(freedas_tools::QuestionResponse {
                selected,
                text,
                declined: false,
            })
        }
    } else if let Some(raw) = body.response.as_deref() {
        freedas_tools::QuestionReply::parse(raw, Some(&prompt))
    } else {
        return Err(bad_request(
            "question reply requires selected, text, response, or declined=true",
        ));
    };
    let q = pending.remove(&qid).expect("checked above");
    let _ = q.reply.send(reply);
    Ok(Json(json!({"ok": true})))
}

async fn session_status(State(s): State<AppState>, AxumPath(id): AxumPath<String>) -> ApiResult {
    if session_for(&s, &id)?.is_none() {
        return Err(missing(format!("session {id} not found")));
    }
    let busy = s.aborts.lock().expect("aborts").contains_key(&id);
    let can_redo = s.db.has_redo(&id).map_err(internal)?;
    Ok(Json(
        json!({"sessionID": id, "status": if busy { "busy" } else { "idle" }, "can_redo": can_redo}),
    ))
}

async fn openapi_doc() -> Json<Value> {
    let routes: &[(&str, &[&str])] = &[
        ("/global/health", &["get"]),
        ("/global/event", &["get"]),
        ("/event", &["get"]),
        ("/doc", &["get"]),
        ("/project", &["get"]),
        ("/project/current", &["get"]),
        ("/path", &["get"]),
        ("/vcs", &["get"]),
        ("/config", &["get", "patch"]),
        ("/provider", &["get"]),
        ("/provider/auth", &["get"]),
        ("/auth/{id}", &["put"]),
        ("/session", &["get", "post"]),
        ("/session/status", &["get"]),
        ("/session/usage", &["get"]),
        ("/stats/quota", &["get"]),
        ("/session/{id}", &["get", "delete", "patch"]),
        ("/session/{id}/message", &["get", "post"]),
        ("/session/{id}/prompt_async", &["post"]),
        ("/session/{id}/steer", &["post"]),
        ("/session/{id}/archive", &["post"]),
        ("/session/{id}/unarchive", &["post"]),
        ("/session/{id}/command", &["post"]),
        ("/session/{id}/shell", &["post"]),
        ("/session/{id}/children", &["get"]),
        ("/session/{id}/todo", &["get"]),
        ("/session/{id}/fork", &["post"]),
        ("/session/{id}/abort", &["post"]),
        ("/session/{id}/summarize", &["post"]),
        ("/session/{id}/init", &["post"]),
        ("/session/{id}/revert", &["post"]),
        ("/session/{id}/unrevert", &["post"]),
        ("/session/{id}/diff", &["get"]),
        ("/session/{id}/usage", &["get"]),
        ("/session/{id}/status", &["get"]),
        ("/session/{id}/permissions/{perm}", &["post"]),
        ("/session/{id}/questions/{qid}", &["post"]),
        ("/find", &["get"]),
        ("/find/file", &["get"]),
        ("/find/symbol", &["get"]),
        ("/file", &["get"]),
        ("/file/content", &["get"]),
        ("/file/status", &["get"]),
        ("/lsp", &["get"]),
        ("/formatter", &["get"]),
        ("/mcp", &["get", "post"]),
        ("/mcp/{name}", &["delete"]),
        ("/skill", &["get"]),
        ("/plugin", &["get"]),
        ("/memory", &["get", "post"]),
        ("/memory/{id}", &["delete"]),
        ("/agent", &["get"]),
        ("/model", &["get"]),
        ("/command", &["get"]),
    ];
    let mut paths = serde_json::Map::new();
    for &(path, methods) in routes {
        let mut ops = serde_json::Map::new();
        for method in methods {
            ops.insert(
                (*method).to_string(),
                json!({"responses": {"200": {"description": "ok"}}}),
            );
        }
        paths.insert(path.to_string(), Value::Object(ops));
    }
    Json(json!({
        "openapi": "3.0.0",
        "info": {"title": "Freedas local API", "version": env!("CARGO_PKG_VERSION")},
        "paths": paths,
    }))
}

async fn list_projects(State(s): State<AppState>) -> ApiResult {
    let id =
        s.db.ensure_project(&s.paths.project_root)
            .map_err(internal)?;
    Ok(Json(json!([{"id": id, "root": s.paths.project_root}])))
}

async fn current_project(State(s): State<AppState>) -> ApiResult {
    let id =
        s.db.ensure_project(&s.paths.project_root)
            .map_err(internal)?;
    Ok(Json(json!({"id": id, "root": s.paths.project_root})))
}

async fn paths_info(State(s): State<AppState>) -> Json<Value> {
    Json(json!({
        "cwd": std::env::current_dir().unwrap_or_default(),
        "root": s.paths.project_root,
        "dataDir": s.paths.data_dir,
        "configDir": s.paths.config_dir,
        "stateDir": s.paths.state_dir,
        "cacheDir": s.paths.cache_dir,
        "binDir": s.paths.bin_dir,
    }))
}

/// `git status --porcelain` as `{path,status}` entries; empty outside a repo.
async fn git_status_entries(root: &std::path::Path) -> Vec<Value> {
    let text = freedas_git::git_text(&["status", "--porcelain"], root)
        .await
        .unwrap_or_default();
    text.lines()
        .filter(|line| line.len() > 3)
        .map(|line| {
            json!({
                "status": line.get(..2).unwrap_or("").trim(),
                "path": line.get(3..).unwrap_or(""),
            })
        })
        .collect()
}

async fn vcs_info(State(s): State<AppState>) -> Json<Value> {
    let root = &s.paths.project_root;
    let inside = freedas_git::git_text(&["rev-parse", "--is-inside-work-tree"], root)
        .await
        .map(|t| t.trim() == "true")
        .unwrap_or(false);
    if !inside {
        return Json(json!({"branch": null, "defaultBranch": null, "status": [], "clean": true}));
    }
    let branch = freedas_git::git_text(&["rev-parse", "--abbrev-ref", "HEAD"], root)
        .await
        .ok()
        .map(|t| t.trim().to_string())
        .filter(|b| !b.is_empty() && b != "HEAD");
    let default_branch = freedas_git::git_text(
        &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"],
        root,
    )
    .await
    .ok()
    .map(|t| t.trim().trim_start_matches("origin/").to_string())
    .filter(|b| !b.is_empty());
    let status = git_status_entries(root).await;
    Json(json!({
        "branch": branch,
        "defaultBranch": default_branch,
        "status": status,
        "clean": status.is_empty(),
    }))
}

/// Map every known session to `busy` (a run token exists) or `idle`.
async fn sessions_status(State(s): State<AppState>) -> ApiResult {
    let mut map = serde_json::Map::new();
    let pid =
        s.db.ensure_project(&s.paths.project_root)
            .map_err(internal)?;
    for row in s.db.list_sessions(&pid, 200).map_err(internal)? {
        map.insert(row.id, json!("idle"));
    }
    for id in s.aborts.lock().expect("aborts").keys() {
        map.insert(id.clone(), json!("busy"));
    }
    Ok(Json(Value::Object(map)))
}

async fn list_children(State(s): State<AppState>, AxumPath(id): AxumPath<String>) -> ApiResult {
    let Some(full) = session_for(&s, &id)? else {
        return Err(missing(format!("session {id} not found")));
    };
    let mut out = Vec::new();
    for row in
        s.db.list_sessions(&full.project_id, 200)
            .map_err(internal)?
    {
        if let Some(child) = s.db.session_full(&row.id).map_err(internal)?
            && child.parent_id.as_deref() == Some(id.as_str())
        {
            out.push(json!({
                "id": child.id,
                "parentID": child.parent_id,
                "title": child.title,
                "agent": child.agent,
                "status": child.status,
                "createdAt": child.created_at,
                "updatedAt": child.updated_at,
            }));
        }
    }
    Ok(Json(json!(out)))
}

async fn list_todos(State(s): State<AppState>, AxumPath(id): AxumPath<String>) -> ApiResult {
    if session_for(&s, &id)?.is_none() {
        return Err(missing(format!("session {id} not found")));
    }
    Ok(Json(json!(
        s.db.list_todo_rows(&id)
            .map_err(internal)?
            .iter()
            .map(|t| json!({
                "id": t.id,
                "content": t.content,
                "status": t.status,
                "priority": t.priority,
            }))
            .collect::<Vec<_>>()
    )))
}

#[derive(Deserialize, Default)]
struct SummarizeBody {
    #[serde(default)]
    focus: Option<String>,
}

async fn summarize_session(
    State(s): State<AppState>,
    AxumPath(id): AxumPath<String>,
    body: axum::body::Bytes,
) -> ApiResult {
    if session_for(&s, &id)?.is_none() {
        return Err(missing(format!("session {id} not found")));
    }
    // Compaction appends a system message to the transcript.
    ensure_idle(&s, &id)?;
    let parsed: SummarizeBody = if body.is_empty() {
        SummarizeBody::default()
    } else {
        serde_json::from_slice(&body)
            .map_err(|e| bad_request(format!("invalid summarize body: {e}")))?
    };
    let summary = runner_for(&s)
        .compact_with_focus(&id, parsed.focus.as_deref())
        .await
        .map_err(api_error_from_freedas)?;
    s.emit(json!({"type": "message.updated", "sessionID": id}));
    Ok(Json(json!({"sessionID": id, "summary": summary})))
}

async fn init_agents_md(State(s): State<AppState>, AxumPath(id): AxumPath<String>) -> ApiResult {
    if session_for(&s, &id)?.is_none() {
        return Err(missing(format!("session {id} not found")));
    }
    let path = s.paths.project_root.join("AGENTS.md");
    match std::fs::symlink_metadata(&path) {
        Ok(meta) if meta.file_type().is_symlink() || !meta.is_file() => {
            return Err(bad_request("refusing symlink or non-regular AGENTS.md"));
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(internal(error)),
    }
    let section = agents_md_section(&s.paths.project_root);
    let existing = match freedas_core::read_capped_utf8(&path, MAX_AGENTS_MD_BYTES, true) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::InvalidInput | std::io::ErrorKind::InvalidData
            ) =>
        {
            return Err(bad_request(error.to_string()));
        }
        Err(error) => return Err(internal(error)),
    };
    let merged = merge_init_section(&existing, &section).map_err(bad_request)?;
    freedas_core::write_atomic_file(&path, merged.as_bytes()).map_err(internal)?;
    Ok(Json(json!({
        "ok": true,
        "sessionID": id,
        "path": path,
        "lines": merged.lines().count(),
        "content": section,
    })))
}

#[derive(Deserialize)]
struct ShellBody {
    #[serde(default)]
    command: Option<String>,
}

/// Server-side shell for the web UI. Runs through the `bash` tool so the
/// permission scanner and OS sandbox apply exactly as they do to the agent.
async fn shell_session(
    State(s): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Json(body): Json<ShellBody>,
) -> ApiResult {
    let command = body.command.unwrap_or_default();
    if command.trim().is_empty() {
        return Err(bad_request("command required"));
    }
    let Some(session) = session_for(&s, &id)? else {
        return Err(missing(format!("session {id} not found")));
    };
    let cfg = s.effective_config();
    let ctx = freedas_tools::ToolContext {
        session_id: id.clone(),
        project_root: s.paths.project_root.clone(),
        cwd: s.paths.project_root.clone(),
        config: cfg.clone(),
        agent_rules: Vec::new(),
        session_rules: Default::default(),
        auto: false,
        manual: false,
        read_hashes: Default::default(),
        sandbox: cfg.sandbox.mode != "off",
        bypass: false,
        plans_dir: Some(s.paths.plans_dir()),
        approver: Some(Arc::new(SseApprover {
            session_id: id.clone(),
            bus: s.bus.clone(),
            events: s.events.clone(),
            pending: s.pending_perms.clone(),
            pending_questions: s.pending_questions.clone(),
            paths: s.paths.clone(),
        })),
        db: Some(s.db.clone()),
        project_id: Some(session.project_id),
        prefetch: None,
    };
    let input = json!({"command": command, "timeout_ms": 30_000});
    match freedas_tools::Bash.execute(&input, &ctx).await {
        Ok(output) => Ok(Json(json!({
            "sessionID": id,
            "content": output.content,
            "truncated": output.truncated,
            "exit": output.metadata.get("exit"),
        }))),
        Err(error) => Err(api_error_from_freedas(error)),
    }
}

#[derive(Deserialize)]
struct FindQuery {
    #[serde(default)]
    pattern: Option<String>,
}

#[derive(Deserialize)]
struct FileFindQuery {
    #[serde(default)]
    query: Option<String>,
}

#[derive(Deserialize)]
struct PathQuery {
    #[serde(default)]
    path: Option<String>,
}

/// Stream regular files under `root`, skipping hidden entries, build directories,
/// symlinks, and already-visited directories. Stops as soon as `visit` returns `Break(())`.
fn walk_files_visit(
    root: &std::path::Path,
    max: usize,
    mut visit: impl FnMut(&std::path::Path, &std::path::Path) -> std::ops::ControlFlow<()>,
) {
    use std::collections::HashSet;
    let Ok(canon_root) = root.canonicalize() else {
        return;
    };
    let mut visited_files = 0usize;
    let mut seen = HashSet::new();
    let mut stack = vec![canon_root.clone()];
    while let Some(dir) = stack.pop() {
        if !seen.insert(dir.clone()) {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let fname = entry.file_name();
            let name = fname.to_string_lossy();
            if name.starts_with('.') || matches!(name.as_ref(), "target" | "node_modules" | "dist")
            {
                continue;
            }
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_symlink() {
                continue;
            }
            let path = entry.path();
            if file_type.is_dir() {
                // Canonical containment also rejects a directory swapped for a
                // traversal after the walk started.
                match path.canonicalize() {
                    Ok(canon) if canon.starts_with(&canon_root) => stack.push(canon),
                    _ => continue,
                }
            } else if file_type.is_file() {
                if visit(&canon_root, &path).is_break() {
                    return;
                }
                visited_files += 1;
                if visited_files >= max {
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
fn walk_files(root: &std::path::Path, max: usize) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    walk_files_visit(root, max, |_, path| {
        out.push(path.to_path_buf());
        std::ops::ControlFlow::Continue(())
    });
    out
}

fn cap_line_chars(line: &str, max_chars: usize) -> &str {
    if line.len() <= max_chars {
        return line;
    }
    match line.char_indices().nth(max_chars) {
        Some((idx, _)) => &line[..idx],
        None => line,
    }
}

fn relative(root: &std::path::Path, path: &std::path::Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

async fn find_text(State(s): State<AppState>, Query(q): Query<FindQuery>) -> Json<Value> {
    let raw_pattern = q.pattern.unwrap_or_default();
    if raw_pattern.is_empty() {
        return Json(json!([]));
    }
    let root = s.paths.project_root.clone();
    let hits = tokio::task::spawn_blocking(move || {
        use std::io::Read as _;
        let ascii = raw_pattern.is_ascii();
        let unicode_pattern = (!ascii).then(|| raw_pattern.to_lowercase());
        let mut hits = Vec::new();
        let mut bytes = Vec::with_capacity(64 * 1024);
        walk_files_visit(&root, 5000, |canon_root, path| {
            let Ok(file) = std::fs::File::open(path) else {
                return std::ops::ControlFlow::Continue(());
            };
            if !file
                .metadata()
                .is_ok_and(|m| m.is_file() && m.len() <= 1024 * 1024)
            {
                return std::ops::ControlFlow::Continue(());
            }
            bytes.clear();
            if file.take(1024 * 1024 + 1).read_to_end(&mut bytes).is_err()
                || bytes.len() > 1024 * 1024
            {
                return std::ops::ControlFlow::Continue(());
            }
            if bytes[..bytes.len().min(8192)].contains(&0) {
                return std::ops::ControlFlow::Continue(());
            }
            let Ok(text) = std::str::from_utf8(&bytes) else {
                return std::ops::ControlFlow::Continue(());
            };
            let mut rel: Option<String> = None;
            for (idx, line) in text.lines().enumerate() {
                let matched = if ascii {
                    freedas_core::contains_ascii_ci(line, &raw_pattern)
                } else {
                    line.to_lowercase()
                        .contains(unicode_pattern.as_deref().unwrap_or_default())
                };
                if matched {
                    hits.push(json!({
                        "path": rel.get_or_insert_with(|| relative(canon_root, path)).clone(),
                        "line": idx + 1,
                        "text": cap_line_chars(line, 240),
                    }));
                    if hits.len() >= 100 {
                        return std::ops::ControlFlow::Break(());
                    }
                }
            }
            std::ops::ControlFlow::Continue(())
        });
        hits
    })
    .await
    .unwrap_or_default();
    Json(json!(hits))
}

async fn find_file(State(s): State<AppState>, Query(q): Query<FileFindQuery>) -> Json<Value> {
    let raw_query = q.query.unwrap_or_default();
    let root = s.paths.project_root.clone();
    let hits = tokio::task::spawn_blocking(move || {
        let (walk_cap, hit_cap) = if raw_query.is_empty() {
            (100, 20)
        } else {
            (20000, 200)
        };
        let ascii = raw_query.is_ascii();
        let unicode_query = (!ascii).then(|| raw_query.to_lowercase());
        let mut hits = Vec::new();
        walk_files_visit(&root, walk_cap, |canon_root, path| {
            let rel = relative(canon_root, path);
            let matched = raw_query.is_empty()
                || if ascii {
                    freedas_core::contains_ascii_ci(&rel, &raw_query)
                } else {
                    rel.to_lowercase()
                        .contains(unicode_query.as_deref().unwrap_or_default())
                };
            if matched {
                hits.push(json!({
                    "path": rel,
                    "name": path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
                }));
                if hits.len() >= hit_cap {
                    return std::ops::ControlFlow::Break(());
                }
            }
            std::ops::ControlFlow::Continue(())
        });
        hits
    })
    .await
    .unwrap_or_default();
    Json(json!(hits))
}

async fn find_symbol() -> Json<Value> {
    // No symbol index is wired into the local server yet; report an empty set
    // rather than failing the caller.
    let _ = freedas_lsp::servers_available();
    Json(json!([]))
}

/// Canonicalize `rel` under the project root; `None` when it escapes.
fn resolve_in_project_with_root(
    root: &std::path::Path,
    rel: &str,
) -> Option<(std::path::PathBuf, std::path::PathBuf)> {
    let canon_root = root.canonicalize().ok()?;
    let joined = if rel.is_empty() {
        canon_root.clone()
    } else {
        canon_root.join(rel)
    };
    let canon = joined.canonicalize().ok()?;
    canon
        .starts_with(&canon_root)
        .then_some((canon_root, canon))
}

fn not_found(error: &str) -> axum::response::Response {
    (StatusCode::NOT_FOUND, Json(json!({"error": error}))).into_response()
}

async fn list_files(
    State(s): State<AppState>,
    Query(q): Query<PathQuery>,
) -> axum::response::Response {
    let Some((_, dir)) =
        resolve_in_project_with_root(&s.paths.project_root, q.path.as_deref().unwrap_or(""))
    else {
        return not_found("path outside project");
    };
    if !dir.is_dir() {
        return not_found("not a directory");
    }
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return not_found("unreadable directory");
    };
    let mut out = entries
        .flatten()
        .map(|e| {
            let is_dir = e
                .file_type()
                .map(|ft| !ft.is_symlink() && ft.is_dir())
                .unwrap_or(false);
            json!({
                "name": e.file_name().to_string_lossy(),
                "isDir": is_dir,
            })
        })
        .collect::<Vec<_>>();
    out.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    Json(json!(out)).into_response()
}

async fn file_content(
    State(s): State<AppState>,
    Query(q): Query<PathQuery>,
) -> axum::response::Response {
    let Some((canon_root, path)) =
        resolve_in_project_with_root(&s.paths.project_root, q.path.as_deref().unwrap_or(""))
    else {
        return not_found("path outside project");
    };
    let Ok(file) = std::fs::File::open(&path) else {
        return not_found("file not found");
    };
    let Ok(meta) = file.metadata() else {
        return not_found("file not found");
    };
    if !meta.is_file() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "not a regular file"})),
        )
            .into_response();
    }
    if meta.len() > 1024 * 1024 {
        return (
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(json!({"error": "file exceeds 1 MiB"})),
        )
            .into_response();
    }
    use std::io::Read as _;
    let mut raw = Vec::new();
    if let Err(e) = file.take(1024 * 1024 + 1).read_to_end(&mut raw) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": e.to_string()})),
        )
            .into_response();
    }
    if raw.len() > 1024 * 1024 {
        return (
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(json!({"error": "file exceeds 1 MiB"})),
        )
            .into_response();
    }
    match String::from_utf8(raw) {
        Ok(content) => Json(json!({
            "path": relative(&canon_root, &path),
            "content": content,
        }))
        .into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

async fn file_status(State(s): State<AppState>) -> Json<Value> {
    Json(json!(git_status_entries(&s.paths.project_root).await))
}

async fn lsp_status() -> Json<Value> {
    let servers = freedas_lsp::servers_available();
    Json(json!({
        "servers": servers,
        "status": if servers.is_empty() { "unavailable" } else { "available" },
    }))
}

async fn formatter_status() -> Json<Value> {
    Json(json!({"status": "none"}))
}

#[derive(Deserialize, Default)]
struct ModelQuery {
    #[serde(default)]
    configured: Option<bool>,
    #[serde(default)]
    refresh: Option<bool>,
}

fn model_entry(
    model: &freedas_catalog::ModelInfo,
    configured: bool,
    wire_api: Option<&str>,
) -> Value {
    let mut v = serde_json::to_value(model).unwrap_or_default();
    if let Some(map) = v.as_object_mut() {
        map.insert("full_id".into(), json!(model.full_id()));
        map.insert("configured".into(), json!(configured));
        map.insert("routable".into(), json!(model.routable()));
        if let Some(wire) = wire_api {
            map.insert("wire_api".into(), json!(wire));
        }
    }
    v
}

async fn list_models(State(s): State<AppState>, Query(q): Query<ModelQuery>) -> Json<Value> {
    let cfg = s.effective_config();
    let history_models = if cfg.providers.is_empty() {
        Vec::new()
    } else {
        s.db.distinct_session_models().unwrap_or_default()
    };
    let mut configured = freedas_provider::configured_catalog_with_extras(
        &s.paths.data_dir,
        Some(&s.paths.home),
        Some(&cfg),
        history_models.iter().map(String::as_str),
    );
    if q.refresh == Some(true) {
        if !cfg.providers.is_empty() {
            let discovered = freedas_provider::discover_configured_custom_models(
                &s.paths.data_dir,
                &cfg,
                std::time::Duration::from_millis(400),
            )
            .await;
            for m in discovered {
                if freedas_catalog::get_model_parts(&configured, &m.provider, &m.id).is_none() {
                    configured.push(m);
                }
            }
        }
        if cfg.provider_enabled(freedas_provider::antigravity::PROVIDER_ID)
            && freedas_provider::antigravity::is_linked(&s.paths.data_dir)
            && let Ok(discovered) = freedas_provider::antigravity::discover_models_via_acp(
                std::time::Duration::from_secs(6),
            )
            .await
        {
            for m in discovered {
                if freedas_catalog::get_model_parts(&configured, &m.provider, &m.id).is_none() {
                    configured.push(m);
                }
            }
        }
    }
    let wire_for = |provider: &str| cfg.providers.get(provider).map(|p| p.wire_api.as_str());
    let configured_ids: std::collections::HashSet<(&str, &str)> = configured
        .iter()
        .map(|m| (m.provider.as_ref(), m.id.as_ref()))
        .collect();
    let mut out: Vec<Value> = configured
        .iter()
        .map(|m| model_entry(m, true, wire_for(m.provider.as_ref())))
        .collect();
    if q.configured != Some(true) {
        let mut unconfigured: Vec<freedas_catalog::ModelInfo> = freedas_catalog::builtin()
            .iter()
            .filter(|m| {
                cfg.provider_enabled(&m.provider)
                    && !configured_ids.contains(&(m.provider.as_ref(), m.id.as_ref()))
            })
            .cloned()
            .collect();
        freedas_provider::apply_context_window_overrides(&mut unconfigured, Some(&cfg));
        for m in &unconfigured {
            out.push(model_entry(m, false, wire_for(m.provider.as_ref())));
        }
    }
    Json(json!(out))
}

async fn list_providers(State(s): State<AppState>) -> Json<Value> {
    let cfg = s.effective_config();
    let auth = freedas_provider::active_auth_status(&s.paths.data_dir, Some(&cfg));
    let mut ids: Vec<String> = freedas_provider::known_provider_ids()
        .into_iter()
        .map(str::to_string)
        .collect();
    for p in &auth.providers {
        if !ids.iter().any(|existing| existing == &p.provider) {
            ids.push(p.provider.clone());
        }
    }
    Json(json!(
        ids.into_iter()
            .map(|id| {
                let status = auth.providers.iter().find(|p| p.provider == id);
                let methods = freedas_provider::provider_login_methods(&id);
                let oauth: Vec<&str> = methods
                    .iter()
                    .filter(|m| {
                        matches!(
                            m.kind,
                            freedas_provider::LoginMethodKind::OAuthBrowser
                                | freedas_provider::LoginMethodKind::OAuthDevice
                        )
                    })
                    .map(|m| m.login_id.as_str())
                    .collect();
                let connected = status.is_some_and(|p| p.enabled && !p.expired);
                json!({
                    "id": id,
                    "connected": connected,
                    "enabled": cfg.provider_enabled(&id),
                    "source": status.map(|p| &p.source),
                    "sources": status.map(|p| p.sources.as_slice()).unwrap_or(&[]),
                    "detail": status.map(|p| p.detail.as_str()).unwrap_or(""),
                    "masked_preview": status.and_then(|p| p.masked_preview.as_deref()),
                    "expired": status.is_some_and(|p| p.expired),
                    "supports_chat": status.map(|p| p.supports_chat).unwrap_or(true),
                    "oauth": oauth,
                    "login_methods": methods,
                })
            })
            .collect::<Vec<_>>()
    ))
}

async fn provider_auth() -> Json<Value> {
    let mut out = serde_json::Map::new();
    for id in freedas_provider::known_provider_ids() {
        let methods = freedas_provider::provider_login_methods(id);
        let api_key: Vec<&str> = if methods
            .iter()
            .any(|m| m.kind == freedas_provider::LoginMethodKind::ApiKey)
        {
            vec!["api_key"]
        } else {
            Vec::new()
        };
        let oauth: Vec<Value> = methods
            .iter()
            .filter(|m| {
                matches!(
                    m.kind,
                    freedas_provider::LoginMethodKind::OAuthBrowser
                        | freedas_provider::LoginMethodKind::OAuthDevice
                )
            })
            .map(|m| {
                json!({
                    "id": m.login_id,
                    "kind": m.kind,
                    "label": m.label,
                })
            })
            .collect();
        let local = methods
            .iter()
            .any(|m| m.kind == freedas_provider::LoginMethodKind::LocalNoAuth);
        out.insert(
            id.to_string(),
            json!({
                "api_key": api_key,
                "oauth": oauth,
                "local": local,
                "methods": methods,
            }),
        );
    }
    Json(Value::Object(out))
}

#[derive(Deserialize)]
struct AuthBody {
    #[serde(default)]
    api_key: Option<String>,
}

async fn set_auth(
    State(s): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Json(body): Json<AuthBody>,
) -> ApiResult {
    let Some(key) = body.api_key.filter(|k| !k.trim().is_empty()) else {
        return Err(bad_request("api_key required"));
    };
    let outcome =
        freedas_provider::save_api_key(&s.paths.data_dir, &id, &key).map_err(bad_request)?;
    Ok(Json(json!({
        "ok": true,
        "id": outcome.provider,
        "masked_preview": outcome.masked_preview,
    })))
}

/// Remote MCP endpoints must be https and resolve to public addresses;
/// loopback/link-local/RFC1918 and cloud-metadata targets are refused.
/// Plain http is allowed only for literal loopback hosts.
async fn mcp_url_allowed(url: &str) -> Result<(), String> {
    let u = reqwest::Url::parse(url).map_err(|e| format!("mcp url: {e}"))?;
    if !u.username().is_empty() || u.password().is_some() {
        return Err("mcp url cannot contain embedded userinfo".into());
    }
    let host = u.host_str().ok_or("mcp url has no host")?;
    let bare = host.trim_matches(['[', ']']).trim_end_matches('.');
    if bare.is_empty() {
        return Err("mcp url has no host".into());
    }
    let port = u.port_or_known_default().unwrap_or(443);
    match u.scheme() {
        "https" => {}
        "http" => {
            if bare == "127.0.0.1" || bare == "::1" {
                return Ok(());
            }
            if bare.eq_ignore_ascii_case("localhost") {
                let addrs = tokio::net::lookup_host((bare, port))
                    .await
                    .map_err(|e| format!("mcp url host does not resolve: {e}"))?;
                let mut any = false;
                for addr in addrs {
                    if !addr.ip().is_loopback() {
                        return Err(format!("mcp url localhost resolves to {}", addr.ip()));
                    }
                    any = true;
                }
                if !any {
                    return Err("mcp url localhost has no addresses".into());
                }
                return Ok(());
            }
            return Err("mcp url scheme \"http\" is only allowed for loopback hosts".into());
        }
        scheme => return Err(format!("mcp url scheme {scheme:?} is not https")),
    }
    if let Ok(ip) = bare.parse::<std::net::IpAddr>() {
        if !ip_is_public(&ip) {
            return Err(format!("mcp url host {ip} is not a public address"));
        }
        return Ok(());
    }
    // Resolve and require every answer to be public so DNS cannot split the
    // check from the dial.
    let addrs = tokio::net::lookup_host((bare, port))
        .await
        .map_err(|e| format!("mcp url host does not resolve: {e}"))?;
    let mut any = false;
    for addr in addrs {
        if !ip_is_public(&addr.ip()) {
            return Err(format!("mcp url host resolves to {}", addr.ip()));
        }
        any = true;
    }
    if !any {
        return Err("mcp url host has no addresses".into());
    }
    Ok(())
}

fn ip_is_public(ip: &std::net::IpAddr) -> bool {
    if freedas_tools::is_ssrf_ip(*ip) {
        return false;
    }
    match ip {
        std::net::IpAddr::V4(v4) => {
            let o = v4.octets();
            o[0] != 0 && !(o[0] == 100 && (64..=127).contains(&o[1]))
        }
        std::net::IpAddr::V6(v6) => {
            !v6.is_multicast()
                && v6
                    .to_ipv4_mapped()
                    .is_none_or(|v4| ip_is_public(&std::net::IpAddr::V4(v4)))
        }
    }
}

#[derive(Deserialize)]
struct AddMcp {
    name: String,
    #[serde(default)]
    config: Value,
    /// `"project"` (default) or `"global"`: which config file receives the server.
    #[serde(default)]
    scope: Option<String>,
}

fn validate_mcp_server_name(raw: &str) -> Result<&str, String> {
    if raw.is_empty() || raw.trim().is_empty() {
        return Err("name required".into());
    }
    if raw.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(
            "invalid mcp server name: whitespace and control characters are not allowed".into(),
        );
    }
    if raw == "."
        || raw.contains("..")
        || raw.contains('/')
        || raw.contains('\\')
        || std::path::Path::new(raw).is_absolute()
    {
        return Err(format!("invalid mcp server name: {raw:?}"));
    }
    Ok(raw)
}

fn validate_mcp_command(cmd: &[String]) -> Result<(), String> {
    if cmd.is_empty() {
        return Err("local mcp server requires non-empty command".into());
    }
    if cmd[0].trim().is_empty() {
        return Err("local mcp command[0] cannot be empty".into());
    }
    if cmd.iter().any(|arg| arg.contains('\0')) {
        return Err("local mcp command cannot contain NUL bytes".into());
    }
    Ok(())
}

async fn validate_mcp_url(url: &str) -> Result<(), String> {
    if url.trim().is_empty() {
        return Err("remote mcp server requires non-empty url".into());
    }
    if url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("mcp url cannot contain whitespace or control characters".into());
    }
    mcp_url_allowed(url).await
}

/// Merge one server into the project config's `mcp` map while preserving
/// existing JSONC comments and enforcing `0600` permissions.
async fn add_mcp(State(s): State<AppState>, Json(body): Json<AddMcp>) -> ApiResult {
    let target_scope = match body
        .scope
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        None | Some("project") => "project",
        Some("global") => "global",
        Some(_) => return Err(bad_request("scope must be \"project\" or \"global\"")),
    };
    let name = validate_mcp_server_name(&body.name).map_err(bad_request)?;
    if !body.config.is_object() {
        return Err(bad_request("config must be a JSON object"));
    }
    let entry = body.config;
    let unknown = freedas_core::config::check_unknown_fields(&json!({ "mcp": { name: &entry } }));
    if !unknown.is_empty() {
        return Err(bad_request(format!(
            "unknown mcp config field(s): {}",
            unknown.join(", ")
        )));
    }
    let parsed_cfg: freedas_core::config::McpServerConfig =
        serde_json::from_value(entry.clone())
            .map_err(|error| bad_request(format!("invalid mcp config: {error}")))?;
    if parsed_cfg.timeout_ms == 0 {
        return Err(bad_request("mcp timeout_ms must be greater than 0"));
    }
    if parsed_cfg
        .cwd
        .as_deref()
        .is_some_and(|cwd| cwd.trim().is_empty() || cwd.contains('\0'))
    {
        return Err(bad_request("mcp cwd cannot be empty or contain NUL bytes"));
    }
    match parsed_cfg.server_type.as_deref() {
        Some("local") => {
            if parsed_cfg.url.is_some() {
                return Err(bad_request("local mcp server cannot specify url"));
            }
            let Some(cmd) = parsed_cfg.command.as_deref() else {
                return Err(bad_request("local mcp server requires non-empty command"));
            };
            validate_mcp_command(cmd).map_err(bad_request)?;
        }
        Some("remote") => {
            if parsed_cfg.command.is_some() {
                return Err(bad_request("remote mcp server cannot specify command"));
            }
            let Some(url) = parsed_cfg.url.as_deref() else {
                return Err(bad_request("remote mcp server requires url"));
            };
            validate_mcp_url(url).await.map_err(bad_request)?;
        }
        Some(other) => {
            return Err(bad_request(format!(
                "invalid mcp type `{other}`: expected \"local\" or \"remote\""
            )));
        }
        None => match (parsed_cfg.url.as_deref(), parsed_cfg.command.as_deref()) {
            (Some(_), Some(_)) => {
                return Err(bad_request(
                    "mcp config cannot specify both url and command",
                ));
            }
            (None, None) => {
                return Err(bad_request("mcp config requires either url or command"));
            }
            (Some(url), None) => {
                validate_mcp_url(url).await.map_err(bad_request)?;
            }
            (None, Some(cmd)) => {
                validate_mcp_command(cmd).map_err(bad_request)?;
            }
        },
    }
    let _guard = s.config_lock.lock().await;
    let (candidates, default_path): (Vec<std::path::PathBuf>, std::path::PathBuf) =
        if target_scope == "global" {
            (
                vec![
                    s.paths.config_dir.join("freedas.jsonc"),
                    s.paths.global_config(),
                ],
                s.paths.global_config(),
            )
        } else {
            let root = &s.paths.project_root;
            (
                project_config_candidates(root).into_iter().collect(),
                root.join(".freedas").join("freedas.jsonc"),
            )
        };
    let path = candidates
        .iter()
        .find(|p| std::fs::symlink_metadata(p).is_ok())
        .cloned()
        .unwrap_or(default_path);
    let (source, existing_root) = read_jsonc_object(&path).await?;
    if let Some(mcp_val) = existing_root.get("mcp")
        && !mcp_val.is_object()
    {
        return Err(bad_request("`mcp` is not an object"));
    }
    let updated = freedas_core::config::patch_jsonc_segments(&source, &["mcp", name], &entry)
        .map_err(|error| bad_request(error.to_string()))?;
    write_private_config(&path, &updated)
        .await
        .map_err(internal)?;
    s.invalidate_config_cache();
    Ok(Json(
        json!({"ok": true, "path": path, "scope": target_scope}),
    ))
}

/// Static AGENTS.md block for `/session/{id}/init`.
fn agents_md_section(root: &std::path::Path) -> String {
    let has = |f: &str| root.join(f).exists();
    let mut commands = Vec::new();
    if has("Cargo.toml") {
        commands.extend([
            "cargo build",
            "cargo test",
            "cargo fmt --all --check",
            "cargo clippy --workspace --all-targets -- -D warnings",
        ]);
    }
    if has("package.json") {
        commands.extend(["npm install", "npm test"]);
    }
    if has("pyproject.toml") || has("setup.py") {
        commands.push("pytest");
    }
    if has("go.mod") {
        commands.extend(["go build ./...", "go test ./..."]);
    }
    if has("Makefile") {
        commands.push("make");
    }
    let mut layout = Vec::new();
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_symlink() {
                continue;
            }
            let suffix = if ft.is_dir() { "/" } else { "" };
            layout.push(format!("{name}{suffix}"));
        }
    }
    layout.sort();
    let mut out = String::from("<!-- freedas:init:begin -->\n");
    out.push_str("## Project\n\n");
    out.push_str(&format!("Root: {}\n\n", root.display()));
    if !layout.is_empty() {
        out.push_str("Layout: ");
        out.push_str(&layout.join(", "));
        out.push_str("\n\n");
    }
    if !commands.is_empty() {
        out.push_str("Commands:\n");
        for command in commands {
            out.push_str(&format!("- `{command}`\n"));
        }
        out.push('\n');
    }
    out.push_str("Run the narrowest check that covers a change, and do not claim a result you did not observe.\n");
    out.push_str("<!-- freedas:init:end -->\n");
    out
}

fn merge_init_section(existing: &str, section: &str) -> Result<String, String> {
    const BEGIN: &str = "<!-- freedas:init:begin -->";
    const END: &str = "<!-- freedas:init:end -->";
    let begins = existing.matches(BEGIN).count();
    let ends = existing.matches(END).count();
    match (begins, ends) {
        (0, 0) if existing.is_empty() => Ok(section.to_string()),
        (0, 0) => Ok(format!("{existing}\n\n{section}")),
        (1, 1) => {
            let start = existing.find(BEGIN).expect("counted above");
            let end = existing.find(END).expect("counted above");
            if start > end {
                return Err("AGENTS.md has freedas:init markers in the wrong order".into());
            }
            let end = end + END.len();
            Ok(format!(
                "{}{}{}",
                &existing[..start],
                section,
                &existing[end..]
            ))
        }
        _ => Err(
            "AGENTS.md has unbalanced freedas:init markers; refusing to overwrite user prose"
                .into(),
        ),
    }
}
