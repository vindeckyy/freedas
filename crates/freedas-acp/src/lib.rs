//! Agent Client Protocol server over stdio.

/// `FREEDAS_DISABLE_PROJECT_CONFIG` skips project-layer config for server/ACP
/// just as the CLI does.
fn project_config_disabled() -> bool {
    std::env::var("FREEDAS_DISABLE_PROJECT_CONFIG")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

use std::collections::{HashMap, HashSet};
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use freedas_core::config;
use freedas_core::config::PermissionRule;
use freedas_core::paths::Paths;
use freedas_db::Db;
use freedas_session::{RunOpts, Runner};
use freedas_tools::{PermissionApprover, PermissionReply, ToolContext};
use serde_json::{Value, json};

const OUTPUT_CAP: usize = 1024 * 1024;
/// How long a tool call waits for the ACP client to answer a permission prompt.
const PERMISSION_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(600);

/// Largest stdio frame accepted before the peer is cut off.
const MAX_FRAME_BYTES: usize = 8 * 1024 * 1024;
/// Largest file read served to a client.
const MAX_READ_BYTES: u64 = 5 * 1024 * 1024;
/// Largest file write accepted from a client.
const MAX_WRITE_BYTES: usize = 5 * 1024 * 1024;
/// Open sessions, in-flight prompts, live terminals.
const MAX_SESSIONS: usize = 64;
const MAX_PROMPTS: usize = 8;
const MAX_TERMINALS: usize = 32;

#[derive(Clone)]
struct Session {
    cwd: PathBuf,
    agent: String,
    model: Option<String>,
    variant: Option<String>,
    /// Creation order; the oldest idle session is the one that gets evicted
    /// when the session map is full.
    seq: u64,
    /// Rules granted with "allow always" for the rest of the session.
    rules: Arc<Mutex<Vec<PermissionRule>>>,
    /// Rules granted with "allow once": consumed by the next permission check.
    once: Arc<Mutex<Vec<PermissionRule>>>,
}

impl Session {
    fn fallback() -> Self {
        Self {
            cwd: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            agent: "build".into(),
            model: None,
            variant: None,
            seq: 0,
            rules: Arc::new(Mutex::new(Vec::new())),
            once: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

#[derive(Clone, Debug)]
struct PendingPermission {
    session_id: String,
    action: String,
    resource: String,
}

type ApprovalAnswers =
    Arc<Mutex<HashMap<String, (std::sync::mpsc::Sender<PermissionReply>, PendingPermission)>>>;

fn push_pending(
    pending: &std::sync::Mutex<Vec<String>>,
    notify: &tokio::sync::Notify,
    line: String,
) {
    pending.lock().expect("pending").push(line);
    notify.notify_one();
}

fn extend_pending(
    pending: &std::sync::Mutex<Vec<String>>,
    notify: &tokio::sync::Notify,
    lines: Vec<String>,
) {
    if !lines.is_empty() {
        pending.lock().expect("pending").extend(lines);
        notify.notify_one();
    }
}

/// Blocks the runner thread while the ACP client answers `session/request_permission`.
#[derive(Debug)]
struct AcpApprover {
    session_id: String,
    next_perm: Arc<AtomicU64>,
    answers: ApprovalAnswers,
    pending: Arc<std::sync::Mutex<Vec<String>>>,
    pending_notify: Arc<tokio::sync::Notify>,
}

impl PermissionApprover for AcpApprover {
    fn ask(&self, action: &str, resource: &str) -> PermissionReply {
        let permission_id = format!(
            "perm_{}",
            self.next_perm.fetch_add(1, Ordering::Relaxed) + 1
        );
        let (tx, rx) = std::sync::mpsc::channel();
        self.answers.lock().expect("answers").insert(
            permission_id.clone(),
            (
                tx,
                PendingPermission {
                    session_id: self.session_id.clone(),
                    action: action.to_owned(),
                    resource: resource.to_owned(),
                },
            ),
        );
        push_pending(
            &self.pending,
            &self.pending_notify,
            permission_request(&permission_id, &self.session_id, action, resource),
        );
        match rx.recv_timeout(PERMISSION_TIMEOUT) {
            Ok(reply) => reply,
            Err(_) => {
                self.answers.lock().expect("answers").remove(&permission_id);
                PermissionReply::Reject
            }
        }
    }
}

#[derive(Clone)]
enum TerminalExit {
    Status(std::process::ExitStatus),
    Error(String),
}

struct Terminal {
    session_id: String,
    /// Creation order; used to evict the oldest finished terminal.
    seq: u64,
    /// Process-group leader pid cleared to 0 once `child.wait()` reaps it.
    pgid: Arc<AtomicU32>,
    output: Arc<Mutex<Vec<u8>>>,
    readers: Vec<tokio::task::JoinHandle<()>>,
    /// Broadcast once `child.wait()` finishes; never misses a wakeup.
    exit_rx: tokio::sync::watch::Receiver<Option<TerminalExit>>,
    kill_tx: Option<tokio::sync::oneshot::Sender<()>>,
    waiter: tokio::task::JoinHandle<()>,
    _keep_alive: Option<freedas_tools::SandboxKeepAlive>,
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let pid = self.pgid.swap(0, Ordering::AcqRel);
        if pid != 0 {
            freedas_tools::kill_process_group_now(pid);
        }
        self.waiter.abort();
        for reader in &self.readers {
            reader.abort();
        }
    }
}

impl Terminal {
    /// Exit status of the process once `child.wait()` has completed.
    fn exit_status(&self) -> Option<std::process::ExitStatus> {
        match self.exit_rx.borrow().as_ref()? {
            TerminalExit::Status(status) => Some(*status),
            TerminalExit::Error(_) => None,
        }
    }

    fn is_finished(&self) -> bool {
        self.exit_rx.borrow().is_some()
    }
}

/// JSON-RPC 2.0 server that speaks newline-delimited JSON on stdio.
/// A permission request raised inside a spawned prompt task:
/// `(request id, session id, action, resource)`.
type RaisedRequest = (String, String, String, String);

static NEXT_ACP_RUN_ID: AtomicU64 = AtomicU64::new(1);
type CancelMap = Arc<Mutex<HashMap<String, (u64, tokio_util::sync::CancellationToken)>>>;

/// Frees a prompt's cancels entry when its worker thread exits on any path;
/// without it finished prompts accumulate toward MAX_PROMPTS forever.
struct CancelSlot {
    cancels: CancelMap,
    session_id: String,
    run_id: u64,
}

impl Drop for CancelSlot {
    fn drop(&mut self) {
        if let Ok(mut cancels) = self.cancels.lock()
            && cancels
                .get(&self.session_id)
                .is_some_and(|(id, _)| *id == self.run_id)
        {
            cancels.remove(&self.session_id);
        }
    }
}

pub struct AcpServer {
    db: Arc<Db>,
    sessions: HashMap<String, Session>,
    /// Creation counter for sessions; drives the eviction order.
    next_session: u64,
    cancels: CancelMap,
    pending: Arc<std::sync::Mutex<Vec<String>>>,
    pending_notify: Arc<tokio::sync::Notify>,
    /// Permission requests awaiting a client answer, keyed by request ID.
    permissions: HashMap<String, PendingPermission>,
    /// Requests raised inside a spawned prompt task, adopted on the next line.
    raised: Arc<Mutex<Vec<RaisedRequest>>>,
    /// Permission prompts raised by a running prompt, keyed by request id.
    answers: ApprovalAnswers,
    next_perm: Arc<AtomicU64>,
    terminals: HashMap<String, Terminal>,
    next_terminal: u64,
    /// Roots a `session/new` cwd may live under; fails closed if CWD cannot resolve.
    allowed_roots: Vec<PathBuf>,
}

impl AcpServer {
    pub fn new(db: Arc<Db>) -> Self {
        let allowed_roots = std::env::current_dir()
            .and_then(|d| d.canonicalize())
            .into_iter()
            .collect();
        Self {
            db,
            allowed_roots,
            sessions: HashMap::new(),
            next_session: 0,
            cancels: Arc::new(Mutex::new(HashMap::new())),
            pending: Arc::new(std::sync::Mutex::new(Vec::new())),
            pending_notify: Arc::new(tokio::sync::Notify::new()),
            permissions: HashMap::new(),
            raised: Arc::new(Mutex::new(Vec::new())),
            answers: Arc::new(Mutex::new(HashMap::new())),
            next_perm: Arc::new(AtomicU64::new(0)),
            terminals: HashMap::new(),
            next_terminal: 0,
        }
    }

    /// Handle one JSON-RPC line, returning the lines to write back.
    ///
    /// Oversized frames return `-32600` without parsing; malformed input is
    /// logged to stderr and returns `-32700`.
    pub async fn handle_line(&mut self, line: &str) -> Vec<String> {
        if line.len() > MAX_FRAME_BYTES {
            eprintln!("acp: frame exceeds {MAX_FRAME_BYTES} bytes");
            return vec![oversize_frame_error()];
        }
        let line = line.trim();
        if line.is_empty() {
            return Vec::new();
        }
        let request: Value = match serde_json::from_str(line) {
            Ok(value) => value,
            Err(error) => {
                eprintln!("acp: malformed line: {error}");
                return vec![rpc_error(
                    Value::Null,
                    -32700,
                    format!("parse error: {error}"),
                )];
            }
        };
        self.adopt_raised_permissions();
        let id = request.get("id").cloned().unwrap_or(Value::Null);
        let Some(method) = request.get("method").and_then(Value::as_str) else {
            // A response to an agent-initiated request, e.g. a permission answer.
            return self.apply_client_response(&id, &request);
        };
        let params = request.get("params").cloned().unwrap_or(Value::Null);
        match method {
            "initialize" => vec![response(
                id,
                json!({
                    "protocolVersion": 1,
                    "agentInfo": { "name": "Freedas", "version": "0.1.0" },
                    "capabilities": {
                        "sessions": true,
                        "prompts": true,
                        "cancellation": true,
                        "modes": true,
                        "filesystem": { "readTextFile": true, "writeTextFile": true },
                        "terminal": true,
                    },
                }),
            )],
            "session/new" => self.new_session(id, &params),
            "session/load" => self.load_session(id, &params),
            "session/prompt" => self.prompt(id, &params).await,
            "session/set_mode" => self.set_mode(id, &params),
            "session/set_model" => self.set_model(id, &params),
            "session/set_config_option" => self.set_config_option(id, &params),
            "session/cancel" => {
                let session_id = params
                    .get("sessionId")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                if let Some((_, token)) = self.cancels.lock().expect("cancels").get(session_id) {
                    token.cancel();
                }
                vec![response(id, json!({ "ok": true }))]
            }
            "fs/read_text_file" => self.read_text_file(id, &params),
            "fs/write_text_file" => self.write_text_file(id, &params),
            "terminal/create" => self.terminal_create(id, &params),
            "terminal/output" => self.terminal_output(id, &params),
            "terminal/wait_for_exit" => self.terminal_wait(id, &params),
            "terminal/kill" => self.terminal_kill(id, &params),
            "terminal/release" => self.terminal_release(id, &params),
            _ => vec![rpc_error(id, -32601, format!("method not found: {method}"))],
        }
    }

    async fn handle_frame(&mut self, frame: StdinFrame) -> Vec<String> {
        match frame {
            StdinFrame::Line(text) => self.handle_line(&text).await,
            StdinFrame::Oversize => {
                eprintln!("acp: frame exceeds {MAX_FRAME_BYTES} bytes");
                vec![oversize_frame_error()]
            }
        }
    }

    fn session(&self, params: &Value) -> Option<(String, Session)> {
        let session_id = params.get("sessionId").and_then(Value::as_str)?;
        let session = self.sessions.get(session_id)?.clone();
        Some((session_id.to_owned(), session))
    }

    fn new_session(&mut self, id: Value, params: &Value) -> Vec<String> {
        let cwd = params
            .get("cwd")
            .and_then(Value::as_str)
            .map(PathBuf::from)
            .unwrap_or_else(|| Session::fallback().cwd);
        // The client must not pivot the agent into a tree the launcher did
        // not grant: the session root stays inside an allowed root.
        let cwd = match cwd.canonicalize() {
            Ok(abs) => abs,
            Err(error) => return vec![rpc_error(id, -32602, format!("cwd: {error}"))],
        };
        let any_cwd = std::env::var("FREEDAS_ACP_ALLOW_ANY_CWD").is_ok_and(|v| v == "1");
        if !any_cwd && !self.allowed_roots.iter().any(|r| cwd.starts_with(r)) {
            return vec![rpc_error(
                id,
                -32602,
                "cwd is outside the allowed workspace roots".to_string(),
            )];
        }
        let agent = params
            .get("agent")
            .and_then(Value::as_str)
            .unwrap_or("build")
            .to_string();
        // Same check session/set_mode performs: an arbitrary agent string
        // silently falls back to the default agent and widens tool access.
        let Some(agents) = checked_agents(&cwd, &agent) else {
            return vec![rpc_error(id, -32602, format!("unknown agent: {agent}"))];
        };
        let model = params
            .get("model")
            .and_then(Value::as_str)
            .and_then(parse_model_id);
        let variant = match params
            .get("variant")
            .or_else(|| params.get("thoughtLevel"))
            .and_then(Value::as_str)
        {
            Some(raw) => match parse_variant(raw) {
                Ok(variant) => variant,
                Err(message) => return vec![rpc_error(id, -32602, message)],
            },
            None => None,
        };
        let project_id = match self.db.ensure_project(&cwd) {
            Ok(project_id) => project_id,
            Err(error) => return vec![rpc_error(id, -32603, error.to_string())],
        };
        if !self.reserve_session_slot() {
            return vec![rpc_error(id, -32000, "too many sessions".into())];
        }
        let session_id = match self
            .db
            .create_session(&project_id, &agent, "ACP session", None)
        {
            Ok(session_id) => session_id,
            Err(error) => return vec![rpc_error(id, -32603, error.to_string())],
        };
        self.next_session += 1;
        let session = Session {
            cwd,
            agent,
            model,
            variant,
            seq: self.next_session,
            ..Session::fallback()
        };
        let config_options = session_config_options(&session, Some(&agents));
        self.sessions.insert(session_id.clone(), session);
        vec![response(
            id,
            json!({ "sessionId": session_id, "configOptions": config_options }),
        )]
    }

    /// Make room for one more session. The oldest idle session is forgotten
    /// rather than the request refused: refusing would wedge the server for
    /// the life of the process, since nothing ever closes an ACP session.
    /// Returns false when every session is busy.
    fn reserve_session_slot(&mut self) -> bool {
        if self.sessions.len() < MAX_SESSIONS {
            return true;
        }
        let busy: HashSet<String> = {
            let cancels = self.cancels.lock().expect("cancels");
            cancels.keys().cloned().collect()
        };
        let parked: HashSet<String> = self
            .permissions
            .values()
            .map(|pending| pending.session_id.clone())
            .collect();
        let oldest = self
            .sessions
            .iter()
            .filter(|(id, _)| !busy.contains(id.as_str()) && !parked.contains(id.as_str()))
            .min_by_key(|(_, session)| session.seq)
            .map(|(id, _)| id.clone());
        match oldest {
            Some(id) => {
                self.sessions.remove(&id);
                true
            }
            None => false,
        }
    }

    fn load_session(&mut self, id: Value, params: &Value) -> Vec<String> {
        let Some(session_id) = params.get("sessionId").and_then(Value::as_str) else {
            return vec![rpc_error(id, -32602, "missing sessionId".into())];
        };
        let mut cached_agents = None;
        if !self.sessions.contains_key(session_id) {
            match self.db.session_context(session_id) {
                Ok(Some((root, agent))) => {
                    // The stored root came from a previous session/new check,
                    // but sessions also exist from the local CLI in other
                    // projects - re-validate so load cannot escape the
                    // workspace roots session/new enforces.
                    let cwd = match PathBuf::from(root).canonicalize() {
                        Ok(cwd) => cwd,
                        Err(error) => {
                            return vec![rpc_error(id, -32602, format!("session cwd: {error}"))];
                        }
                    };
                    let any_cwd =
                        std::env::var("FREEDAS_ACP_ALLOW_ANY_CWD").is_ok_and(|v| v == "1");
                    if !any_cwd && !self.allowed_roots.iter().any(|r| cwd.starts_with(r)) {
                        return vec![rpc_error(
                            id,
                            -32602,
                            "session cwd is outside the allowed workspace roots".to_string(),
                        )];
                    }
                    // The stored agent may predate this process's trust state
                    // or a custom-agent removal; re-check like session/new.
                    let Some(agents) = checked_agents(&cwd, &agent) else {
                        return vec![rpc_error(id, -32602, format!("unknown agent: {agent}"))];
                    };
                    cached_agents = Some(agents);
                    if !self.reserve_session_slot() {
                        return vec![rpc_error(id, -32000, "too many sessions".into())];
                    }
                    let (model, variant) = self
                        .db
                        .session_full(session_id)
                        .ok()
                        .flatten()
                        .map(|row| {
                            let model =
                                match (row.model_provider.as_deref(), row.model_id.as_deref()) {
                                    (Some("freedas"), Some("auto" | "auto-cheap"))
                                    | (None, _)
                                    | (_, None) => None,
                                    (Some(p), Some(m)) if !p.is_empty() && !m.is_empty() => {
                                        let m = config::canonical_model_id(m);
                                        Some(format!("{p}/{m}"))
                                    }
                                    _ => None,
                                };
                            let variant = row
                                .model_variant
                                .as_deref()
                                .and_then(|v| parse_variant(v).ok().flatten());
                            (model, variant)
                        })
                        .unwrap_or((None, None));
                    self.next_session += 1;
                    self.sessions.insert(
                        session_id.to_string(),
                        Session {
                            cwd,
                            agent,
                            model,
                            variant,
                            seq: self.next_session,
                            ..Session::fallback()
                        },
                    );
                }
                Ok(None) => return vec![rpc_error(id, -32602, "unknown session".into())],
                Err(error) => return vec![rpc_error(id, -32603, error.to_string())],
            }
        }
        let Some(session) = self.sessions.get(session_id) else {
            return vec![rpc_error(id, -32602, "unknown session".into())];
        };
        let config_options = session_config_options(session, cached_agents.as_deref());
        vec![response(
            id,
            json!({ "sessionId": session_id, "configOptions": config_options }),
        )]
    }

    fn apply_mode(
        &mut self,
        id: &Value,
        session_id: &str,
        agent: &str,
    ) -> Result<Vec<freedas_agent::AgentDef>, Vec<String>> {
        let Some(cwd) = self.sessions.get(session_id).map(|s| s.cwd.clone()) else {
            return Err(vec![rpc_error(
                id.clone(),
                -32602,
                "unknown session".into(),
            )]);
        };
        // Only advertised agents may be selected; an arbitrary string here
        // would widen tool access for later prompts.
        let Some(agents) = checked_agents(&cwd, agent) else {
            return Err(vec![rpc_error(
                id.clone(),
                -32602,
                format!("unknown mode: {agent}"),
            )]);
        };
        let session = self
            .sessions
            .get_mut(session_id)
            .expect("session verified above");
        session.agent = agent.to_owned();
        Ok(agents)
    }

    fn apply_model(
        &mut self,
        id: &Value,
        session_id: &str,
        model_id: &str,
    ) -> Result<(), Vec<String>> {
        let Some(session) = self.sessions.get_mut(session_id) else {
            return Err(vec![rpc_error(
                id.clone(),
                -32602,
                "unknown session".into(),
            )]);
        };
        session.model = parse_model_id(model_id);
        Ok(())
    }

    /// `session/set_mode`: switch the agent a session runs with.
    fn set_mode(&mut self, id: Value, params: &Value) -> Vec<String> {
        let Some(session_id) = params.get("sessionId").and_then(Value::as_str) else {
            return vec![rpc_error(id, -32602, "missing sessionId".into())];
        };
        let agent = ["modeId", "agent", "mode"]
            .iter()
            .find_map(|key| params.get(*key).and_then(Value::as_str));
        let Some(agent) = agent else {
            return vec![rpc_error(id, -32602, "missing modeId".into())];
        };
        match self.apply_mode(&id, session_id, agent) {
            Ok(_) => vec![response(id, json!({ "modeId": agent }))],
            Err(err) => err,
        }
    }

    /// `session/set_model`: pin a model, or `auto` for router selection.
    fn set_model(&mut self, id: Value, params: &Value) -> Vec<String> {
        let Some(session_id) = params.get("sessionId").and_then(Value::as_str) else {
            return vec![rpc_error(id, -32602, "missing sessionId".into())];
        };
        let Some(model_id) = params.get("modelId").and_then(Value::as_str) else {
            return vec![rpc_error(id, -32602, "missing modelId".into())];
        };
        match self.apply_model(&id, session_id, model_id) {
            Ok(()) => vec![response(id, json!({ "modelId": model_id }))],
            Err(err) => err,
        }
    }

    /// `session/set_config_option`: update a session selector (`mode`, `model`,
    /// or `thought_level` / `variant`) and return updated `configOptions`.
    fn set_config_option(&mut self, id: Value, params: &Value) -> Vec<String> {
        let Some(session_id) = params.get("sessionId").and_then(Value::as_str) else {
            return vec![rpc_error(id, -32602, "missing sessionId".into())];
        };
        let Some(config_id) = params.get("configId").and_then(Value::as_str) else {
            return vec![rpc_error(id, -32602, "missing configId".into())];
        };
        let Some(raw_value) = params.get("value").and_then(|v| {
            v.as_str()
                .or_else(|| v.get("value").and_then(Value::as_str))
        }) else {
            return vec![rpc_error(id, -32602, "missing value".into())];
        };
        if !self.sessions.contains_key(session_id) {
            return vec![rpc_error(id, -32602, "unknown session".into())];
        }
        let cached_agents = match config_id {
            "mode" => match self.apply_mode(&id, session_id, raw_value) {
                Ok(agents) => Some(agents),
                Err(err) => return err,
            },
            "model" => match self.apply_model(&id, session_id, raw_value) {
                Ok(()) => None,
                Err(err) => return err,
            },
            "thought_level" | "variant" => match parse_variant(raw_value) {
                Ok(variant) => {
                    if let Some(session) = self.sessions.get_mut(session_id) {
                        session.variant = variant;
                    }
                    None
                }
                Err(message) => return vec![rpc_error(id, -32602, message)],
            },
            _ => {
                return vec![rpc_error(
                    id,
                    -32602,
                    format!("unknown configId: {config_id}"),
                )];
            }
        };
        let session = &self.sessions[session_id];
        let config_options = session_config_options(session, cached_agents.as_deref());
        vec![response(id, json!({ "configOptions": config_options }))]
    }

    async fn prompt(&mut self, id: Value, params: &Value) -> Vec<String> {
        let Some(session_id) = params.get("sessionId").and_then(Value::as_str) else {
            return vec![rpc_error(id, -32602, "missing sessionId".into())];
        };
        // ACP sends content blocks (`[{type:"text",text}]`); a bare string is
        // accepted too so scripts and older clients keep working.
        let prompt = match params.get("prompt") {
            Some(Value::String(text)) => text.clone(),
            Some(Value::Array(blocks)) => blocks
                .iter()
                .filter_map(|block| block.get("text").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("\n"),
            _ => return vec![rpc_error(id, -32602, "missing prompt".into())],
        };
        let Some(session) = self.sessions.get(session_id).cloned() else {
            return vec![rpc_error(id, -32602, "unknown session".into())];
        };
        let response_id = id.clone();
        // Two prompts on one session would interleave in one transcript, and
        // the first run's cancel token would be overwritten.
        let (run_id, token) = {
            let mut cancels = self.cancels.lock().expect("cancels");
            if cancels.contains_key(session_id) {
                return vec![rpc_error(
                    id,
                    -32000,
                    "session has a prompt in flight".into(),
                )];
            }
            if cancels.len() >= MAX_PROMPTS {
                return vec![rpc_error(id, -32000, "too many prompts in flight".into())];
            }
            let run_id = NEXT_ACP_RUN_ID.fetch_add(1, Ordering::Relaxed);
            let token = tokio_util::sync::CancellationToken::new();
            cancels.insert(session_id.to_string(), (run_id, token.clone()));
            (run_id, token)
        };
        let cancels = self.cancels.clone();
        let db = self.db.clone();
        let pending = self.pending.clone();
        let pending_notify = self.pending_notify.clone();
        let raised = self.raised.clone();
        let answers = self.answers.clone();
        let rules = session.rules.clone();
        let next_perm = self.next_perm.clone();
        let session_id = session_id.to_string();
        let prompt = prompt.to_string();
        // Keep the runner off the stdio runtime: a permission prompt blocks the
        // runner thread until this loop forwards the client's answer.
        std::thread::spawn(move || {
            // Frees the cancels entry on every exit - result, bail, or panic.
            let _slot = CancelSlot {
                cancels,
                session_id: session_id.clone(),
                run_id,
            };
            let runtime = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime,
                Err(error) => {
                    push_pending(
                        &pending,
                        &pending_notify,
                        rpc_error(response_id, -32603, error.to_string()),
                    );
                    return;
                }
            };
            let paths = Paths::resolve(session.cwd.clone());
            let config = match config::load(&paths, project_config_disabled()) {
                Ok(config) => config,
                Err(error) => {
                    push_pending(
                        &pending,
                        &pending_notify,
                        rpc_error(response_id, -32603, format!("config error: {error}")),
                    );
                    return;
                }
            };
            let runner = Runner::with_builtin_catalog(db, paths, config);
            let approver: Arc<dyn PermissionApprover> = Arc::new(AcpApprover {
                session_id: session_id.clone(),
                next_perm: next_perm.clone(),
                answers,
                pending: pending.clone(),
                pending_notify: pending_notify.clone(),
            });
            let event_pending = pending.clone();
            let event_notify = pending_notify.clone();
            let event_session_id = session_id.clone();
            let events: freedas_session::RunEventSink = Arc::new(move |event| {
                if let freedas_session::RunEvent::Warning { message, source } = event {
                    push_pending(
                        &event_pending,
                        &event_notify,
                        update_with_source(
                            &event_session_id,
                            "warning",
                            message,
                            source.as_deref(),
                        ),
                    );
                }
            });
            let opts = RunOpts {
                project_root: session.cwd.clone(),
                agent: session.agent.clone(),
                model: session.model.clone(),
                prompt,
                auto: false,
                manual: false,
                workspace: None,
                session_id: Some(session_id.clone()),
                title: None,
                variant: session.variant.clone(),
                depth: 0,
                parent_id: None,
                review_mode: false,
                progress: None,
                headless: false,
                mcp_disabled: Vec::new(),
                approver: Some(approver),
                session_rules: rules,
                events: Some(events),
                ..Default::default()
            };
            let result = runtime.block_on(runner.run_task_opts(opts, token));
            let lines = match result {
                Ok(result) => {
                    let mut out = Vec::new();
                    for blocked in &result.blocked {
                        out.push(update(&session_id, "tool", blocked));
                    }
                    out.push(update(&session_id, "message", &result.text));
                    out.push(response(
                        response_id.clone(),
                        json!({ "finishReason": "complete" }),
                    ));
                    out
                }
                Err(freedas_core::FreedasError::PermissionAsked { action, resource }) => {
                    let perm_id = format!("perm_{}", next_perm.fetch_add(1, Ordering::Relaxed) + 1);
                    raised.lock().expect("raised").push((
                        perm_id.clone(),
                        session_id.clone(),
                        action.clone(),
                        resource.clone(),
                    ));
                    vec![
                        permission_request(&perm_id, &session_id, &action, &resource),
                        response(response_id.clone(), json!({ "finishReason": "permission" })),
                    ]
                }
                // Cancel is a normal outcome, not a fault: answer the prompt
                // with a finishReason so the client does not report failure.
                Err(freedas_core::FreedasError::Cancelled) => {
                    vec![response(
                        response_id.clone(),
                        json!({ "finishReason": "cancelled" }),
                    )]
                }
                Err(error) => {
                    vec![freedas_error_rpc(response_id.clone(), &error)]
                }
            };
            extend_pending(&pending, &pending_notify, lines);
        });
        Vec::new()
    }

    /// Move permission requests raised by a prompt task into the answer map.
    fn adopt_raised_permissions(&mut self) {
        let raised = std::mem::take(&mut *self.raised.lock().expect("raised"));
        for (perm_id, session_id, action, resource) in raised {
            self.permissions.insert(
                perm_id,
                PendingPermission {
                    session_id,
                    action,
                    resource,
                },
            );
        }
    }

    /// Apply a client's answer to a `session/request_permission` request.
    fn apply_client_response(&mut self, id: &Value, request: &Value) -> Vec<String> {
        let Some(perm_id) = id.as_str() else {
            return Vec::new();
        };
        let option = request
            .get("result")
            .and_then(|result| result.get("optionId"))
            .and_then(Value::as_str)
            .unwrap_or("reject");
        let reply = match option {
            "allow_once" => PermissionReply::Once,
            "allow_always" => PermissionReply::Always,
            _ => PermissionReply::Reject,
        };
        if let Some((answer, meta)) = self.answers.lock().expect("answers").remove(perm_id) {
            // A prompt-task `allow_always` must persist like the fs/terminal path;
            // otherwise the grant is one-shot and the next check re-prompts.
            if option == "allow_always"
                && let Some(session) = self.sessions.get(&meta.session_id)
            {
                session
                    .rules
                    .lock()
                    .expect("rules")
                    .push(PermissionRule::new(&meta.action, &meta.resource, "allow"));
            }
            let _ = answer.send(reply);
            return Vec::new();
        }
        let Some(pending) = self.permissions.remove(perm_id) else {
            return Vec::new();
        };
        let rule = PermissionRule::new(&pending.action, &pending.resource, "allow");
        match (option, self.sessions.get(&pending.session_id)) {
            ("allow_always", Some(session)) => {
                session.rules.lock().expect("rules").push(rule);
            }
            ("allow_once", Some(session)) => {
                session.once.lock().expect("rules").push(rule);
            }
            _ => {}
        }
        Vec::new()
    }

    /// Permission context for a session. A one-shot grant is used only by the
    /// check that matches its action and resource, then removed.
    fn permission_ctx(
        &self,
        session_id: &str,
        session: &Session,
        action: &str,
        resource: &str,
    ) -> Result<ToolContext, String> {
        let paths = Paths::resolve(session.cwd.clone());
        let config = config::load(&paths, project_config_disabled())
            .map_err(|e| format!("config error: {e}"))?;
        let mut rules = session.rules.lock().expect("rules").clone();
        let mut once = session.once.lock().expect("rules");
        if let Some(index) = once
            .iter()
            .position(|rule| rule.action == action && rule.resource == resource)
        {
            rules.push(once.remove(index));
        }
        drop(once);
        Ok(ToolContext {
            session_id: session_id.to_owned(),
            project_root: session.cwd.clone(),
            cwd: session.cwd.clone(),
            config,
            agent_rules: Vec::new(),
            session_rules: Arc::new(Mutex::new(rules)),
            auto: false,
            manual: false,
            read_hashes: Default::default(),
            sandbox: false,
            bypass: false,
            plans_dir: None,
            approver: None,
            db: Some(self.db.clone()),
            project_id: self.db.ensure_project(&session.cwd).ok(),
            prefetch: None,
        })
    }

    /// Turn a blocked permission into `session/request_permission`, or report
    /// any other error as a JSON-RPC failure.
    fn perm_error(
        &mut self,
        id: Value,
        session_id: &str,
        error: freedas_core::FreedasError,
    ) -> Vec<String> {
        match error {
            freedas_core::FreedasError::PermissionAsked { action, resource } => {
                let perm_id = format!(
                    "perm_{}",
                    self.next_perm.fetch_add(1, Ordering::Relaxed) + 1
                );
                self.permissions.insert(
                    perm_id.clone(),
                    PendingPermission {
                        session_id: session_id.to_owned(),
                        action: action.clone(),
                        resource: resource.clone(),
                    },
                );
                vec![
                    response(id, json!({ "status": "permission_requested" })),
                    permission_request(&perm_id, session_id, &action, &resource),
                ]
            }
            other => vec![freedas_error_rpc(id, &other)],
        }
    }

    fn read_text_file(&mut self, id: Value, params: &Value) -> Vec<String> {
        let Some((session_id, session)) = self.session(params) else {
            return vec![rpc_error(id, -32602, "unknown session".into())];
        };
        let Some(path) = params.get("path").and_then(Value::as_str) else {
            return vec![rpc_error(id, -32602, "missing path".into())];
        };
        let file = match rooted(&session.cwd, path) {
            Ok(file) => file,
            Err(error) => return vec![rpc_error(id, -32602, error)],
        };
        let ctx = match self.permission_ctx(&session_id, &session, "read", path) {
            Ok(ctx) => ctx,
            Err(error) => return vec![rpc_error(id, -32603, error)],
        };
        if let Err(error) = freedas_tools::check_perm(&ctx, "read", Some(path)) {
            return self.perm_error(id, &session_id, error);
        }
        let meta = match std::fs::symlink_metadata(&file) {
            Ok(meta) => meta,
            Err(error) => return vec![rpc_error(id, -32000, error.to_string())],
        };
        if meta.file_type().is_symlink() || !meta.is_file() {
            return vec![rpc_error(id, -32602, "not a regular file".into())];
        }
        let bytes = match std::fs::File::open(&file) {
            Ok(f) => {
                if !f.metadata().map(|m| m.is_file()).unwrap_or(false) {
                    return vec![rpc_error(id, -32602, "not a regular file".into())];
                }
                let mut buf = Vec::new();
                let mut take = std::io::Read::take(f, MAX_READ_BYTES + 1);
                match std::io::Read::read_to_end(&mut take, &mut buf) {
                    Ok(_) => buf,
                    Err(error) => return vec![rpc_error(id, -32000, error.to_string())],
                }
            }
            Err(error) => return vec![rpc_error(id, -32000, error.to_string())],
        };
        if bytes.len() as u64 > MAX_READ_BYTES {
            return vec![rpc_error(id, -32000, "file too large (>5 MiB)".into())];
        }
        vec![response(
            id,
            json!({ "content": String::from_utf8_lossy(&bytes) }),
        )]
    }

    fn write_text_file(&mut self, id: Value, params: &Value) -> Vec<String> {
        let Some((session_id, session)) = self.session(params) else {
            return vec![rpc_error(id, -32602, "unknown session".into())];
        };
        let Some(path) = params.get("path").and_then(Value::as_str) else {
            return vec![rpc_error(id, -32602, "missing path".into())];
        };
        let Some(content) = params.get("content").and_then(Value::as_str) else {
            return vec![rpc_error(id, -32602, "missing content".into())];
        };
        if content.len() > MAX_WRITE_BYTES {
            return vec![rpc_error(id, -32000, "content too large (>5 MiB)".into())];
        }
        let file = match rooted(&session.cwd, path) {
            Ok(file) => file,
            Err(error) => return vec![rpc_error(id, -32602, error)],
        };
        if let Ok(meta) = std::fs::symlink_metadata(&file)
            && (meta.file_type().is_symlink() || !meta.is_file())
        {
            return vec![rpc_error(
                id,
                -32602,
                "refusing symlink or non-file target".into(),
            )];
        }
        let ctx = match self.permission_ctx(&session_id, &session, "edit", path) {
            Ok(ctx) => ctx,
            Err(error) => return vec![rpc_error(id, -32603, error)],
        };
        if let Err(error) = freedas_tools::check_perm(&ctx, "edit", Some(path)) {
            return self.perm_error(id, &session_id, error);
        }
        if let Some(parent) = file.parent()
            && let Err(error) = std::fs::create_dir_all(parent)
        {
            return vec![rpc_error(id, -32000, error.to_string())];
        }
        match std::fs::write(&file, content) {
            Ok(()) => vec![response(id, json!({}))],
            Err(error) => vec![rpc_error(id, -32000, error.to_string())],
        }
    }

    fn terminal_create(&mut self, id: Value, params: &Value) -> Vec<String> {
        // A finished terminal holds no process: it must not occupy a slot, or
        // a client that never releases its terminals wedges the server for
        // good. Only running terminals count against the cap.
        self.reap_finished();
        if self.live_terminals() >= MAX_TERMINALS {
            return vec![rpc_error(id, -32000, "too many terminals".into())];
        }
        let Some((session_id, session)) = self.session(params) else {
            return vec![rpc_error(id, -32602, "unknown session".into())];
        };
        let (command, direct) = match params.get("command") {
            Some(Value::String(command)) => (command.clone(), None),
            Some(Value::Array(parts)) => {
                let parts: Vec<String> = parts
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect();
                if parts.is_empty() {
                    return vec![rpc_error(id, -32602, "missing command".into())];
                }
                (parts.join(" "), Some(parts))
            }
            _ => return vec![rpc_error(id, -32602, "missing command".into())],
        };
        let mut ctx = match self.permission_ctx(&session_id, &session, "bash", &command) {
            Ok(ctx) => ctx,
            Err(error) => return vec![rpc_error(id, -32603, error)],
        };
        // Reuse shared Bash gates: catastrophic deny, wrapper-aware shell scan,
        // execpolicy, and sandboxed containment.
        ctx.sandbox = freedas_tools::sandbox_enabled(&ctx.config);
        let session_rules = ctx.session_rules.lock().expect("rules").clone();
        if let Some(hit) = freedas_tools::catastrophic_hit(&command)
            && !freedas_tools::explicit_bash_allow(&ctx.config, &command, &session_rules)
        {
            return self.perm_error(
                id,
                &session_id,
                freedas_core::FreedasError::PermissionDenied {
                    action: "bash".into(),
                    resource: hit,
                },
            );
        }
        let scan = freedas_tools::scan_shell(&command);
        // Dynamic constructs cannot be resolved statically; the sandbox cannot
        // vouch for them, so keep the prompt instead of absorbing the ask.
        if scan.needs_ask {
            ctx.sandbox = false;
        }
        if let Err(error) =
            freedas_tools::check_terminal_execpolicy(&ctx, &scan.commands, &scan.writes)
        {
            return self.perm_error(id, &session_id, error);
        }
        if scan.commands.is_empty()
            && let Err(error) = freedas_tools::check_perm(&ctx, "bash", Some(&command))
        {
            return self.perm_error(id, &session_id, error);
        }
        for sub in &scan.commands {
            if let Err(error) = freedas_tools::check_perm(&ctx, "bash", Some(sub)) {
                return self.perm_error(id, &session_id, error);
            }
        }
        for target in &scan.writes {
            let (action, resource) = if rooted(&session.cwd, target).is_ok() {
                ("edit", target.as_str())
            } else {
                ("external_directory", target.as_str())
            };
            if let Err(error) = freedas_tools::check_perm(&ctx, action, Some(resource)) {
                return self.perm_error(id, &session_id, error);
            }
        }
        for target in &scan.reads {
            let (action, resource) = if rooted(&session.cwd, target).is_ok() {
                ("read", target.as_str())
            } else {
                ("external_directory", target.as_str())
            };
            if let Err(error) = freedas_tools::check_perm(&ctx, action, Some(resource)) {
                return self.perm_error(id, &session_id, error);
            }
        }
        let exec = match freedas_tools::prepare_terminal_exec(
            &ctx,
            &session.cwd,
            direct.as_deref(),
            &command,
            120_000,
        ) {
            Ok(exec) => exec,
            Err(error) => return vec![rpc_error(id, -32000, error.to_string())],
        };
        let (prog, rest) = exec.argv.split_first().expect("non-empty sandbox argv");
        let mut spawn_cmd = tokio::process::Command::new(prog);
        spawn_cmd
            .args(rest)
            .current_dir(&session.cwd)
            .env_clear()
            .envs(exec.env)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .kill_on_drop(true);
        #[cfg(unix)]
        spawn_cmd.process_group(0);
        let mut child = match spawn_cmd.spawn() {
            Ok(child) => child,
            Err(error) => return vec![rpc_error(id, -32000, error.to_string())],
        };
        let pgid = Arc::new(AtomicU32::new(child.id().unwrap_or(0)));
        let output = Arc::new(Mutex::new(Vec::new()));
        let mut readers = Vec::new();
        if let Some(stdout) = child.stdout.take() {
            readers.push(pump(stdout, output.clone()));
        }
        if let Some(stderr) = child.stderr.take() {
            readers.push(pump(stderr, output.clone()));
        }
        self.next_terminal += 1;
        let terminal_id = format!("term_{}", self.next_terminal);
        let (exit_tx, exit_rx) = tokio::sync::watch::channel(None);
        let (kill_tx, kill_rx) = tokio::sync::oneshot::channel::<()>();
        let waiter_pgid = pgid.clone();
        let waiter = tokio::spawn(async move {
            tokio::pin!(kill_rx);
            let mut killed = false;
            let res = loop {
                tokio::select! {
                    status = child.wait() => {
                        waiter_pgid.store(0, Ordering::Release);
                        break match status {
                            Ok(s) => TerminalExit::Status(s),
                            Err(e) => TerminalExit::Error(e.to_string()),
                        };
                    }
                    _ = &mut kill_rx, if !killed => {
                        killed = true;
                        let p = waiter_pgid.swap(0, Ordering::AcqRel);
                        if p != 0 {
                            freedas_tools::kill_process_group_now(p);
                        }
                        let _ = child.start_kill();
                    }
                }
            };
            let _ = exit_tx.send(Some(res));
        });
        self.terminals.insert(
            terminal_id.clone(),
            Terminal {
                session_id: session_id.clone(),
                seq: self.next_terminal,
                pgid,
                output,
                readers,
                exit_rx,
                kill_tx: Some(kill_tx),
                waiter,
                _keep_alive: Some(exec.keep_alive),
            },
        );
        vec![response(id, json!({ "terminalId": terminal_id }))]
    }

    fn parse_terminal_ids<'a>(
        id: &Value,
        params: &'a Value,
    ) -> Result<(&'a str, &'a str), Vec<String>> {
        let Some(terminal_id) = params.get("terminalId").and_then(Value::as_str) else {
            return Err(vec![rpc_error(
                id.clone(),
                -32602,
                "missing terminalId".into(),
            )]);
        };
        let Some(session_id) = params.get("sessionId").and_then(Value::as_str) else {
            return Err(vec![rpc_error(
                id.clone(),
                -32602,
                "missing sessionId".into(),
            )]);
        };
        Ok((terminal_id, session_id))
    }

    fn lookup_terminal(&self, id: &Value, params: &Value) -> Result<&Terminal, Vec<String>> {
        let (terminal_id, session_id) = Self::parse_terminal_ids(id, params)?;
        self.terminals
            .get(terminal_id)
            .filter(|terminal| terminal.session_id == session_id)
            .ok_or_else(|| vec![rpc_error(id.clone(), -32602, "unknown terminal".into())])
    }

    fn lookup_terminal_mut(
        &mut self,
        id: &Value,
        params: &Value,
    ) -> Result<&mut Terminal, Vec<String>> {
        let (terminal_id, session_id) = Self::parse_terminal_ids(id, params)?;
        self.terminals
            .get_mut(terminal_id)
            .filter(|terminal| terminal.session_id == session_id)
            .ok_or_else(|| vec![rpc_error(id.clone(), -32602, "unknown terminal".into())])
    }

    fn terminal_output(&mut self, id: Value, params: &Value) -> Vec<String> {
        let terminal = match self.lookup_terminal(&id, params) {
            Ok(terminal) => terminal,
            Err(err) => return err,
        };
        let bytes = terminal.output.lock().expect("output").clone();
        vec![response(
            id,
            json!({
                "output": String::from_utf8_lossy(&bytes),
                "truncated": bytes.len() >= OUTPUT_CAP,
                "exitStatus": terminal.exit_status().map(|status| json!({ "exitCode": status.code() })),
            }),
        )]
    }

    fn terminal_wait(&mut self, id: Value, params: &Value) -> Vec<String> {
        let terminal = match self.lookup_terminal_mut(&id, params) {
            Ok(terminal) => terminal,
            Err(err) => return err,
        };
        let mut exit_rx = terminal.exit_rx.clone();
        let readers = std::mem::take(&mut terminal.readers);
        let pending = self.pending.clone();
        let pending_notify = self.pending_notify.clone();
        let rid = id.clone();
        tokio::spawn(async move {
            let status = exit_rx
                .wait_for(|v| v.is_some())
                .await
                .map_err(|_| "terminal released".to_string())
                .and_then(|v| match v.as_ref().expect("exit present") {
                    TerminalExit::Status(s) => Ok(*s),
                    TerminalExit::Error(e) => Err(e.clone()),
                });
            let line = match status {
                Ok(status) => {
                    for reader in readers {
                        let _ = reader.await;
                    }
                    response(
                        rid,
                        json!({ "exitCode": status.code(), "signal": Value::Null }),
                    )
                }
                Err(error) => {
                    for reader in readers {
                        reader.abort();
                    }
                    rpc_error(rid, -32000, error)
                }
            };
            push_pending(&pending, &pending_notify, line);
        });
        Vec::new()
    }

    fn terminal_kill(&mut self, id: Value, params: &Value) -> Vec<String> {
        let terminal = match self.lookup_terminal_mut(&id, params) {
            Ok(terminal) => terminal,
            Err(err) => return err,
        };
        if !terminal.is_finished()
            && let Some(tx) = terminal.kill_tx.take()
        {
            let _ = tx.send(());
        }
        vec![response(id, json!({}))]
    }

    fn terminal_release(&mut self, id: Value, params: &Value) -> Vec<String> {
        let (terminal_id, session_id) = match Self::parse_terminal_ids(&id, params) {
            Ok(pair) => pair,
            Err(err) => return err,
        };
        let owned = self
            .terminals
            .get(terminal_id)
            .is_some_and(|terminal| terminal.session_id == session_id);
        if !owned {
            return vec![rpc_error(id, -32602, "unknown terminal".into())];
        }
        self.terminals.remove(terminal_id);
        vec![response(id, json!({}))]
    }

    /// Terminals whose process is still running. These are the ones that hold
    /// resources and count against [`MAX_TERMINALS`].
    fn live_terminals(&self) -> usize {
        self.terminals
            .values()
            .filter(|terminal| !terminal.is_finished())
            .count()
    }

    /// Forget the oldest finished terminals, keeping the newest
    /// [`MAX_TERMINALS`] of them addressable. A finished terminal holds no
    /// process, so dropping it early is safe; keeping a few lets a client
    /// still read the output of the runs it just made.
    fn reap_finished(&mut self) {
        let mut finished: Vec<(u64, String)> = self
            .terminals
            .iter()
            .filter(|(_, terminal)| terminal.is_finished())
            .map(|(id, terminal)| (terminal.seq, id.to_string()))
            .collect();
        if finished.len() <= MAX_TERMINALS {
            return;
        }
        finished.sort_by_key(|(seq, _)| *seq);
        let excess = finished.len() - MAX_TERMINALS;
        for (_, id) in finished.into_iter().take(excess) {
            self.terminals.remove(&id);
        }
    }
}

/// Drain a child pipe into the shared buffer, capped at [`OUTPUT_CAP`].
fn pump(
    mut pipe: impl tokio::io::AsyncRead + Unpin + Send + 'static,
    output: Arc<Mutex<Vec<u8>>>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        use tokio::io::AsyncReadExt;
        let mut chunk = [0u8; 8192];
        loop {
            match pipe.read(&mut chunk).await {
                Ok(0) | Err(_) => break,
                Ok(read) => {
                    let mut buffer = output.lock().expect("output");
                    let room = OUTPUT_CAP.saturating_sub(buffer.len());
                    buffer.extend_from_slice(&chunk[..read.min(room)]);
                }
            }
        }
    })
}

fn project_trust(cwd: &Path) -> bool {
    freedas_core::config::load(
        &Paths::resolve(cwd.to_path_buf()),
        project_config_disabled(),
    )
    .map(|c| c.trust_project_code)
    .unwrap_or(false)
}

/// Project-rooted path: resolves relative paths against `root`, canonicalizes
/// the deepest existing ancestor (supporting nested new subdirectories while
/// catching symlink escapes), normalizes remaining segments, and rejects
/// anything outside `root`.
fn rooted(root: &Path, path: &str) -> Result<PathBuf, String> {
    if path.is_empty() || path.contains('\0') {
        return Err(format!("invalid path: {path}"));
    }
    let canon_root = root
        .canonicalize()
        .map_err(|_| format!("invalid session root: {}", root.display()))?;
    let candidate = if Path::new(path).is_absolute() {
        PathBuf::from(path)
    } else {
        canon_root.join(path)
    };
    if std::fs::symlink_metadata(&candidate).is_ok_and(|m| m.file_type().is_symlink())
        && candidate.canonicalize().is_err()
    {
        return Err(format!("dangling symlink outside project: {path}"));
    }
    let normalized = match candidate.canonicalize() {
        Ok(abs) => abs,
        Err(_) => {
            let mut cur: &Path = &candidate;
            let mut tail: Vec<Component<'_>> = Vec::new();
            let base = loop {
                if std::fs::symlink_metadata(cur).is_ok_and(|m| m.file_type().is_symlink()) {
                    return Err(format!("symlink outside project: {path}"));
                }
                if let Ok(abs) = cur.canonicalize() {
                    break abs;
                }
                let Some(comp) = cur.components().next_back() else {
                    return Err(format!("invalid path: {path}"));
                };
                match comp {
                    Component::Normal(_) | Component::ParentDir | Component::CurDir => {
                        tail.push(comp);
                    }
                    Component::RootDir | Component::Prefix(_) => {
                        return Err(format!("invalid path: {path}"));
                    }
                }
                cur = match cur.parent() {
                    Some(parent) if !parent.as_os_str().is_empty() => parent,
                    _ => return Err(format!("invalid path: {path}")),
                };
            };
            if !base.starts_with(&canon_root) {
                return Err(format!("outside project: {path}"));
            }
            let mut resolved = base;
            for comp in tail.into_iter().rev() {
                match comp {
                    Component::Normal(name) => resolved.push(name),
                    Component::ParentDir => {
                        if resolved == canon_root || !resolved.pop() {
                            return Err(format!("outside project: {path}"));
                        }
                    }
                    Component::CurDir => {}
                    Component::RootDir | Component::Prefix(_) => {
                        return Err(format!("outside project: {path}"));
                    }
                }
            }
            resolved
        }
    };
    if !normalized.starts_with(&canon_root) {
        return Err(format!("outside project: {path}"));
    }
    Ok(normalized)
}

/// `session/request_permission` for allow-once / allow-always / reject.
fn permission_request(perm_id: &str, session_id: &str, action: &str, resource: &str) -> String {
    json!({
        "jsonrpc": "2.0",
        "id": perm_id,
        "method": "session/request_permission",
        "params": {
            "sessionId": session_id,
            "toolCall": { "title": format!("{action}: {resource}") },
            "options": [
                { "optionId": "allow_once", "name": "Allow once", "kind": "allow_once" },
                { "optionId": "allow_always", "name": "Allow always", "kind": "allow_always" },
                { "optionId": "reject", "name": "Reject", "kind": "reject_once" },
            ],
        },
    })
    .to_string()
}

enum StdinFrame {
    Line(String),
    Oversize,
}

fn read_stdio_frame(lines: &mut impl std::io::BufRead) -> Option<StdinFrame> {
    let mut over = false;
    let mut bytes: Vec<u8> = Vec::new();
    loop {
        let buf = match lines.fill_buf() {
            Ok(b) if !b.is_empty() => b,
            _ => break, // EOF
        };
        let take = buf
            .iter()
            .position(|b| *b == b'\n')
            .map(|p| p + 1)
            .unwrap_or(buf.len());
        if bytes.len() + take > MAX_FRAME_BYTES {
            over = true;
        } else if !over {
            bytes.extend_from_slice(&buf[..take]);
        }
        let nl = buf[..take].contains(&b'\n');
        lines.consume(take);
        if nl {
            break;
        }
    }
    if bytes.is_empty() && !over {
        return None;
    }
    Some(if over {
        StdinFrame::Oversize
    } else {
        StdinFrame::Line(String::from_utf8_lossy(&bytes).into_owned())
    })
}

/// Serve ACP over stdin/stdout until stdin closes.
pub async fn run_stdio() -> io::Result<()> {
    let paths = Paths::resolve(std::env::current_dir()?);
    paths.ensure_dirs()?;
    let db = Arc::new(Db::open(&paths.db_path()).map_err(io::Error::other)?);
    let mut server = AcpServer::new(db);
    let mut stdout = io::stdout().lock();
    // Read stdin on a blocking thread so a prompt that is still running can
    // stream `session/update` notifications while the client waits.
    let (tx, mut rx) = tokio::sync::mpsc::channel::<StdinFrame>(64);
    tokio::task::spawn_blocking(move || {
        let stdin = io::stdin();
        let mut lines = stdin.lock();
        // Byte-counted line read: a peer that never stops writing one "line"
        // is drained and dropped instead of OOMing the process.
        while let Some(frame) = read_stdio_frame(&mut lines) {
            if tx.blocking_send(frame).is_err() {
                break;
            }
        }
    });
    loop {
        tokio::select! {
            incoming = rx.recv() => match incoming {
                Some(frame) => {
                    for message in server.handle_frame(frame).await {
                        writeln!(stdout, "{message}")?;
                        stdout.flush()?;
                    }
                }
                None => break,
            },
            _ = server.pending_notify.notified() => {}
        }
        // Drain pending responses and updates.
        let drained = std::mem::take(&mut *server.pending.lock().expect("pending"));
        for message in drained {
            writeln!(stdout, "{message}")?;
            stdout.flush()?;
        }
    }
    Ok(())
}

/// Blocking entry point kept for the CLI dispatcher.
pub fn run() -> io::Result<()> {
    std::thread::spawn(|| {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?
            .block_on(run_stdio())
    })
    .join()
    .unwrap_or_else(|_| Err(io::Error::other("acp thread panicked")))
}

fn available_agents(cwd: &Path) -> Vec<freedas_agent::AgentDef> {
    let trust = project_trust(cwd);
    freedas_agent::merged_agents(cwd, trust)
}

fn checked_agents(cwd: &Path, agent: &str) -> Option<Vec<freedas_agent::AgentDef>> {
    let agents = available_agents(cwd);
    agents.iter().any(|a| a.id == agent).then_some(agents)
}

fn parse_model_id(model_id: &str) -> Option<String> {
    let trimmed = model_id.trim();
    (!trimmed.is_empty() && trimmed != "auto").then(|| trimmed.to_owned())
}

fn parse_variant(raw: &str) -> Result<Option<String>, String> {
    let v = raw.trim();
    if v.is_empty()
        || v.eq_ignore_ascii_case("auto")
        || v.eq_ignore_ascii_case("default")
        || v.eq_ignore_ascii_case("clear")
        || v.eq_ignore_ascii_case("reset")
    {
        return Ok(None);
    }
    let lower = v.to_ascii_lowercase();
    match lower.as_str() {
        "none" | "off" | "minimal" | "low" | "medium" | "high" | "xhigh" | "max" => Ok(Some(lower)),
        "med" => Ok(Some("medium".into())),
        _ => Err(format!("unknown thought_level: {raw}")),
    }
}

fn session_config_options(session: &Session, agents: Option<&[freedas_agent::AgentDef]>) -> Value {
    let owned_agents;
    let agents = match agents {
        Some(list) => list,
        None => {
            owned_agents = available_agents(&session.cwd);
            &owned_agents
        }
    };
    let mode_options: Vec<Value> = agents
        .iter()
        .map(|a| {
            let mut obj = json!({
                "value": a.id,
                "name": a.label.as_deref().unwrap_or(&a.id),
            });
            if !a.description.is_empty()
                && let Some(map) = obj.as_object_mut()
            {
                map.insert("description".into(), json!(a.description));
            }
            obj
        })
        .collect();

    let mut model_options = vec![json!({ "value": "auto", "name": "Auto" })];
    let catalog = freedas_catalog::builtin();
    if let Some(pinned) = session.model.as_deref()
        && !catalog.iter().any(|m| m.matches_full_id(pinned))
    {
        model_options.push(json!({ "value": pinned, "name": pinned }));
    }
    for m in catalog {
        model_options.push(json!({
            "value": m.full_id(),
            "name": format!("{} ({})", m.name, m.provider),
        }));
    }

    let mut thought_options = vec![
        json!({ "value": "auto", "name": "Auto" }),
        json!({ "value": "minimal", "name": "Minimal" }),
        json!({ "value": "low", "name": "Low" }),
        json!({ "value": "medium", "name": "Medium" }),
        json!({ "value": "high", "name": "High" }),
        json!({ "value": "xhigh", "name": "XHigh" }),
        json!({ "value": "max", "name": "Max" }),
    ];
    if let Some(variant) = session.variant.as_deref()
        && !matches!(
            variant,
            "minimal" | "low" | "medium" | "high" | "xhigh" | "max"
        )
    {
        thought_options.push(json!({ "value": variant, "name": variant }));
    }

    json!([
        {
            "id": "mode",
            "name": "Mode",
            "category": "mode",
            "type": "select",
            "currentValue": session.agent,
            "options": mode_options,
        },
        {
            "id": "model",
            "name": "Model",
            "category": "model",
            "type": "select",
            "currentValue": session.model.as_deref().unwrap_or("auto"),
            "options": model_options,
        },
        {
            "id": "thought_level",
            "name": "Thought level",
            "category": "thought_level",
            "type": "select",
            "currentValue": session.variant.as_deref().unwrap_or("auto"),
            "options": thought_options,
        },
    ])
}

fn response(id: Value, result: Value) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string()
}

fn rpc_error(id: Value, code: i64, message: String) -> String {
    rpc_error_with_data(id, code, message, None)
}

fn rpc_error_with_data(id: Value, code: i64, message: String, data: Option<Value>) -> String {
    let mut error = json!({ "code": code, "message": message });
    if let Some(data) = data
        && let Some(obj) = error.as_object_mut()
    {
        obj.insert("data".into(), data);
    }
    json!({ "jsonrpc": "2.0", "id": id, "error": error }).to_string()
}

fn freedas_error_rpc(id: Value, error: &freedas_core::FreedasError) -> String {
    let (code, data) = match error {
        freedas_core::FreedasError::QuotaExceeded(_) => {
            (-32029, Some(json!({ "code": "quota_exceeded" })))
        }
        freedas_core::FreedasError::BudgetExceeded => {
            (-32002, Some(json!({ "code": "budget_exceeded" })))
        }
        freedas_core::FreedasError::PermissionDenied { .. } => {
            (-32003, Some(json!({ "code": "permission_denied" })))
        }
        freedas_core::FreedasError::Cancelled => (-32800, None),
        _ => (-32000, None),
    };
    rpc_error_with_data(id, code, error.to_string(), data)
}

fn oversize_frame_error() -> String {
    rpc_error(
        Value::Null,
        -32600,
        format!("invalid request: frame exceeds {MAX_FRAME_BYTES} bytes"),
    )
}

fn update(session_id: &str, kind: &str, text: &str) -> String {
    update_with_source(session_id, kind, text, None)
}

fn update_with_source(session_id: &str, kind: &str, text: &str, source: Option<&str>) -> String {
    let mut params = json!({ "sessionId": session_id, "kind": kind, "text": text });
    if let Some(source) = source
        && let Some(obj) = params.as_object_mut()
    {
        obj.insert("source".into(), json!(source));
    }
    json!({
        "jsonrpc": "2.0",
        "method": "session/update",
        "params": params,
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestDir(PathBuf);

    impl TestDir {
        fn new(prefix: &str) -> Self {
            static SEQ: AtomicU64 = AtomicU64::new(0);
            let n = SEQ.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("{prefix}-{}-{n}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn server() -> AcpServer {
        let mut s = AcpServer::new(Arc::new(Db::memory().unwrap()));
        if let Ok(t) = std::env::temp_dir().canonicalize() {
            s.allowed_roots.push(t);
        }
        s
    }

    async fn call(server: &mut AcpServer, method: &str, params: Value) -> Vec<Value> {
        let line = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
        server
            .handle_line(&line.to_string())
            .await
            .iter()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    #[tokio::test]
    async fn initialize_response_shape() {
        let mut server = server();
        let out = call(&mut server, "initialize", json!({})).await;
        assert_eq!(out.len(), 1);
        let result = &out[0]["result"];
        assert_eq!(result["protocolVersion"], 1);
        assert_eq!(result["agentInfo"]["name"], "Freedas");
        assert_eq!(result["agentInfo"]["version"], "0.1.0");
        assert_eq!(result["capabilities"]["sessions"], true);
        assert_eq!(result["capabilities"]["prompts"], true);
        assert_eq!(result["capabilities"]["cancellation"], true);
    }

    #[tokio::test]
    async fn unknown_method_returns_method_not_found() {
        let mut server = server();
        let line = json!({ "jsonrpc": "2.0", "id": "abc", "method": "nope/method" });
        let out = server.handle_line(&line.to_string()).await;
        assert_eq!(out.len(), 1);
        let response: Value = serde_json::from_str(&out[0]).unwrap();
        assert_eq!(response["id"], "abc");
        assert_eq!(response["error"]["code"], -32601);
    }

    #[tokio::test]
    async fn session_new_returns_session_id() {
        let mut server = server();
        let cwd = std::env::temp_dir();
        let out = call(
            &mut server,
            "session/new",
            json!({ "cwd": cwd, "agent": "build", "model": "fake/fake-1" }),
        )
        .await;
        let session_id = out[0]["result"]["sessionId"].as_str().unwrap();
        assert!(session_id.starts_with("ses_"), "{session_id}");
    }

    #[tokio::test]
    async fn malformed_line_returns_parse_error() {
        let mut server = server();
        let out = server.handle_line("{not json").await;
        assert_eq!(out.len(), 1);
        let response: Value = serde_json::from_str(&out[0]).unwrap();
        assert_eq!(response["error"]["code"], -32700);
        assert!(server.handle_line("   ").await.is_empty());
    }

    static ACP_ENV_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    struct EnvReset(Vec<(&'static str, Option<std::ffi::OsString>)>);

    impl EnvReset {
        fn clear(keys: &[&'static str]) -> Self {
            let saved = keys
                .iter()
                .map(|k| (*k, std::env::var_os(k)))
                .collect::<Vec<_>>();
            // SAFETY: serialized via `ACP_ENV_LOCK` for env-mutating ACP tests.
            unsafe {
                for k in keys {
                    std::env::remove_var(k);
                }
            }
            Self(saved)
        }

        fn set(pairs: &[(&'static str, &Path)]) -> Self {
            let saved = pairs
                .iter()
                .map(|(k, _)| (*k, std::env::var_os(k)))
                .collect::<Vec<_>>();
            // SAFETY: serialized via `ACP_ENV_LOCK` for env-mutating ACP tests.
            unsafe {
                for (k, v) in pairs {
                    std::env::set_var(k, v);
                }
            }
            Self(saved)
        }
    }

    impl Drop for EnvReset {
        fn drop(&mut self) {
            // SAFETY: serialized via `ACP_ENV_LOCK` for env-mutating ACP tests.
            unsafe {
                for (k, v) in self.0.drain(..).rev() {
                    match v {
                        Some(val) => std::env::set_var(k, val),
                        None => std::env::remove_var(k),
                    }
                }
            }
        }
    }

    #[tokio::test]
    async fn prompt_streams_update_and_completes() {
        let _env_lock = ACP_ENV_LOCK.lock().await;
        let dir = std::env::temp_dir().join(format!("freedas-acp-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let data_dir = dir.join("data");
        let cfg_dir = dir.join("config");
        // Keep snapshots and config out of the real home directory without leaking env vars.
        let _env_guard =
            EnvReset::set(&[("FREEDAS_DATA", &data_dir), ("FREEDAS_CONFIG", &cfg_dir)]);
        let mut server = server();
        let out = call(
            &mut server,
            "session/new",
            json!({ "cwd": dir, "agent": "build", "model": "fake/fake-1" }),
        )
        .await;
        let session_id = out[0]["result"]["sessionId"].as_str().unwrap().to_string();

        let out = call(
            &mut server,
            "session/prompt",
            json!({ "sessionId": session_id, "prompt": "hello" }),
        )
        .await;
        // The prompt runs asynchronously and answers exactly once, at the end.
        assert!(out.is_empty());
        let pending = wait_for_response(&mut server, 1).await;
        let responses: Vec<&Value> = pending
            .iter()
            .filter(|v| v["id"] == 1 && v.get("result").is_some())
            .collect();
        assert_eq!(responses.len(), 1, "prompt answered twice: {pending:?}");
        assert_eq!(responses[0]["result"]["finishReason"], "complete");
        let updates: Vec<&Value> = pending
            .iter()
            .filter(|v| v["method"] == "session/update")
            .collect();
        assert!(!updates.is_empty());
        assert_eq!(updates[0]["params"]["sessionId"], session_id.as_str());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Wait on `pending_notify` until a response with `id` shows up, then drain it.
    async fn wait_for_response(server: &mut AcpServer, id: i64) -> Vec<Value> {
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(2);
        loop {
            let notified = server.pending_notify.notified();
            let found = {
                let queued = server.pending.lock().expect("pending");
                queued.iter().any(|line| {
                    serde_json::from_str::<Value>(line)
                        .map(|v| v["id"] == id)
                        .unwrap_or(false)
                })
            };
            if found {
                let drained = std::mem::take(&mut *server.pending.lock().expect("pending"));
                return drained
                    .iter()
                    .map(|line| serde_json::from_str::<Value>(line).unwrap_or_default())
                    .collect();
            }
            if tokio::time::timeout_at(deadline, notified).await.is_err() {
                panic!("no response with id {id}");
            }
        }
    }

    async fn session_in(server: &mut AcpServer, cwd: &std::path::Path) -> String {
        let out = call(
            server,
            "session/new",
            json!({ "cwd": cwd, "agent": "build" }),
        )
        .await;
        out[0]["result"]["sessionId"].as_str().unwrap().to_string()
    }

    #[tokio::test]
    async fn set_mode_and_model_update_the_session() {
        let mut server = server();
        let dir = std::env::temp_dir();
        let session_id = session_in(&mut server, &dir).await;

        let out = call(
            &mut server,
            "session/set_mode",
            json!({ "sessionId": session_id, "modeId": "plan" }),
        )
        .await;
        assert_eq!(out[0]["result"]["modeId"], "plan");
        assert_eq!(server.sessions[&session_id].agent, "plan");

        let out = call(
            &mut server,
            "session/set_model",
            json!({ "sessionId": session_id, "modelId": "openai/gpt-4o" }),
        )
        .await;
        assert_eq!(out[0]["result"]["modelId"], "openai/gpt-4o");
        assert_eq!(
            server.sessions[&session_id].model.as_deref(),
            Some("openai/gpt-4o")
        );

        call(
            &mut server,
            "session/set_model",
            json!({ "sessionId": session_id, "modelId": "auto" }),
        )
        .await;
        assert!(server.sessions[&session_id].model.is_none());
    }

    #[tokio::test]
    async fn filesystem_methods_are_project_rooted() {
        let dir = std::env::temp_dir().join(format!("freedas-acp-fs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut server = server();
        let session_id = session_in(&mut server, &dir).await;

        let out = call(
            &mut server,
            "fs/write_text_file",
            json!({ "sessionId": session_id, "path": "note.txt", "content": "hello acp" }),
        )
        .await;
        assert_eq!(out[0]["result"], json!({}));
        assert_eq!(
            std::fs::read_to_string(dir.join("note.txt")).unwrap(),
            "hello acp"
        );

        let out = call(
            &mut server,
            "fs/read_text_file",
            json!({ "sessionId": session_id, "path": "note.txt" }),
        )
        .await;
        assert_eq!(out[0]["result"]["content"], "hello acp");

        let out = call(
            &mut server,
            "fs/read_text_file",
            json!({ "sessionId": session_id, "path": "../escape.txt" }),
        )
        .await;
        let message = out[0]["error"]["message"].as_str().unwrap_or_default();
        assert!(message.contains("outside project"), "got {message}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn terminal_runs_bash_and_reports_output() {
        let dir = std::env::temp_dir().join(format!("freedas-acp-term-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut server = server();
        let session_id = session_in(&mut server, &dir).await;

        let out = call(
            &mut server,
            "terminal/create",
            json!({ "sessionId": session_id, "command": "echo hi && pwd" }),
        )
        .await;
        let terminal_id = out[0]["result"]["terminalId"].as_str().unwrap().to_string();

        let out = call(
            &mut server,
            "terminal/wait_for_exit",
            json!({ "sessionId": session_id, "terminalId": terminal_id }),
        )
        .await;
        assert!(out.is_empty(), "wait must not block the loop");
        let pending = wait_for_response(&mut server, 1).await;
        let exit = pending
            .iter()
            .find(|value| value["id"] == 1)
            .expect("exit response");
        assert_eq!(exit["result"]["exitCode"], 0);

        let out = call(
            &mut server,
            "terminal/output",
            json!({ "sessionId": session_id, "terminalId": terminal_id }),
        )
        .await;
        let output = out[0]["result"]["output"].as_str().unwrap();
        assert!(output.contains("hi"), "got {output}");
        assert!(
            output.contains(dir.file_name().unwrap().to_str().unwrap()),
            "command must run in the session cwd: {output}"
        );

        call(
            &mut server,
            "terminal/release",
            json!({ "sessionId": session_id, "terminalId": terminal_id }),
        )
        .await;
        assert!(!server.terminals.contains_key(&terminal_id));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn terminal_kill_and_release_unblock_waiter() {
        let dir = std::env::temp_dir().join(format!("freedas-acp-kill-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut server = server();
        let session_id = session_in(&mut server, &dir).await;

        let out = call(
            &mut server,
            "terminal/create",
            json!({ "sessionId": session_id, "command": "sleep 2" }),
        )
        .await;
        let term_killed = out[0]["result"]["terminalId"].as_str().unwrap().to_string();
        call(
            &mut server,
            "terminal/wait_for_exit",
            json!({ "sessionId": session_id, "terminalId": term_killed }),
        )
        .await;
        call(
            &mut server,
            "terminal/kill",
            json!({ "sessionId": session_id, "terminalId": term_killed }),
        )
        .await;
        let pending = wait_for_response(&mut server, 1).await;
        let killed_resp = pending.iter().find(|v| v["id"] == 1).expect("kill exit");
        assert!(killed_resp.get("result").is_some(), "{killed_resp:?}");

        let out = call(
            &mut server,
            "terminal/create",
            json!({ "sessionId": session_id, "command": "sleep 2" }),
        )
        .await;
        let term_released = out[0]["result"]["terminalId"].as_str().unwrap().to_string();
        call(
            &mut server,
            "terminal/wait_for_exit",
            json!({ "sessionId": session_id, "terminalId": term_released }),
        )
        .await;
        call(
            &mut server,
            "terminal/release",
            json!({ "sessionId": session_id, "terminalId": term_released }),
        )
        .await;
        let pending = wait_for_response(&mut server, 1).await;
        let rel_resp = pending.iter().find(|v| v["id"] == 1).expect("release err");
        assert!(rel_resp.get("error").is_some(), "{rel_resp:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A terminal whose process is over holds no resources: it must not eat a
    /// slot, or a client that never releases its terminals wedges the server.
    #[tokio::test]
    async fn finished_terminals_do_not_consume_the_cap() {
        let dir = std::env::temp_dir().join(format!("freedas-acp-cap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut server = server();
        let session_id = session_in(&mut server, &dir).await;

        for _ in 0..MAX_TERMINALS {
            let out = call(
                &mut server,
                "terminal/create",
                json!({ "sessionId": session_id, "command": "true" }),
            )
            .await;
            assert!(out[0]["result"]["terminalId"].is_string(), "{:?}", out[0]);
        }
        for _ in 0..200 {
            if server.terminals.values().all(|t| t.exit_status().is_some()) {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert!(
            server.terminals.values().all(|t| t.exit_status().is_some()),
            "every terminal must finish"
        );

        let out = call(
            &mut server,
            "terminal/create",
            json!({ "sessionId": session_id, "command": "true" }),
        )
        .await;
        assert!(out[0].get("error").is_none(), "{:?}", out[0]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Running terminals still count: the cap is a guard against a runaway
    /// client, so it must keep the processes it actually holds.
    #[tokio::test]
    async fn running_terminals_still_hit_the_cap() {
        let dir = std::env::temp_dir().join(format!("freedas-acp-cap2-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut server = server();
        let session_id = session_in(&mut server, &dir).await;

        for _ in 0..MAX_TERMINALS {
            let out = call(
                &mut server,
                "terminal/create",
                json!({ "sessionId": session_id, "command": "sleep 30" }),
            )
            .await;
            assert!(out[0]["result"]["terminalId"].is_string(), "{:?}", out[0]);
        }
        let out = call(
            &mut server,
            "terminal/create",
            json!({ "sessionId": session_id, "command": "sleep 2" }),
        )
        .await;
        let message = out[0]["error"]["message"].as_str().unwrap_or_default();
        assert!(message.contains("too many terminals"), "got {message}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The session cap must not wedge the server: an idle session is evicted
    /// instead of the next request being refused for the life of the process.
    #[tokio::test]
    async fn the_session_cap_evicts_idle_sessions() {
        let mut server = server();
        let dir = std::env::temp_dir();
        let mut oldest = String::new();
        for i in 0..MAX_SESSIONS {
            let out = call(
                &mut server,
                "session/new",
                json!({ "cwd": dir, "agent": "build" }),
            )
            .await;
            let session_id = out[0]["result"]["sessionId"].as_str().unwrap().to_string();
            if i == 0 {
                oldest = session_id;
            }
        }
        assert_eq!(server.sessions.len(), MAX_SESSIONS);

        let out = call(
            &mut server,
            "session/new",
            json!({ "cwd": dir, "agent": "build" }),
        )
        .await;
        assert!(out[0]["result"]["sessionId"].is_string(), "{:?}", out[0]);
        assert_eq!(server.sessions.len(), MAX_SESSIONS);
        assert!(!server.sessions.contains_key(&oldest));
    }

    /// A session with a prompt in flight is never evicted: the cap still
    /// fails closed when there is nothing idle to give up.
    #[tokio::test]
    async fn the_session_cap_refuses_when_every_session_is_busy() {
        let mut server = server();
        let dir = std::env::temp_dir();
        for _ in 0..MAX_SESSIONS {
            let out = call(
                &mut server,
                "session/new",
                json!({ "cwd": dir, "agent": "build" }),
            )
            .await;
            assert!(out[0]["result"]["sessionId"].is_string(), "{:?}", out[0]);
        }
        let ids: Vec<String> = server.sessions.keys().cloned().collect();
        {
            let mut cancels = server.cancels.lock().expect("cancels");
            for (idx, id) in ids.into_iter().enumerate() {
                cancels.insert(
                    id,
                    (idx as u64 + 1, tokio_util::sync::CancellationToken::new()),
                );
            }
        }

        let out = call(
            &mut server,
            "session/new",
            json!({ "cwd": dir, "agent": "build" }),
        )
        .await;
        let message = out[0]["error"]["message"].as_str().unwrap_or_default();
        assert!(message.contains("too many sessions"), "got {message}");
    }

    /// session/load used to insert without the cap, so a client could grow
    /// the session map past the limit that session/new enforces.
    #[tokio::test]
    async fn session_load_respects_the_session_cap() {
        let mut server = server();
        let dir = std::env::temp_dir();
        let project = server.db.ensure_project(&dir).expect("project");
        let stored = server
            .db
            .create_session(&project, "build", "ACP session", None)
            .expect("session");
        for _ in 0..MAX_SESSIONS {
            let out = call(
                &mut server,
                "session/new",
                json!({ "cwd": dir, "agent": "build" }),
            )
            .await;
            assert!(out[0]["result"]["sessionId"].is_string(), "{:?}", out[0]);
        }
        let out = call(&mut server, "session/load", json!({ "sessionId": stored })).await;
        assert!(out[0]["result"]["sessionId"].is_string(), "{:?}", out[0]);
        assert!(server.sessions.len() <= MAX_SESSIONS);
    }

    #[tokio::test]
    async fn permission_requests_map_options_to_rules() {
        let mut server = server();
        let dir = std::env::temp_dir();
        let session_id = session_in(&mut server, &dir).await;
        server.permissions.insert(
            "perm_1".into(),
            PendingPermission {
                session_id: session_id.clone(),
                action: "bash".into(),
                resource: "git push".into(),
            },
        );
        let frame: Value = serde_json::from_str(&permission_request(
            "perm_1",
            &session_id,
            "bash",
            "git push",
        ))
        .unwrap();
        assert_eq!(frame["method"], "session/request_permission");
        assert_eq!(frame["params"]["options"][0]["optionId"], "allow_once");
        assert_eq!(frame["params"]["options"][2]["optionId"], "reject");

        let answer = json!({
            "jsonrpc": "2.0",
            "id": "perm_1",
            "result": { "optionId": "allow_always" },
        });
        assert!(server.handle_line(&answer.to_string()).await.is_empty());
        let rules = server.sessions[&session_id].rules.lock().unwrap().clone();
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].action, "bash");
        assert_eq!(rules[0].resource, "git push");
        assert_eq!(rules[0].effect, "allow");
        assert!(server.permissions.is_empty());

        // A one-shot grant is consumed by the next permission context.
        server.permissions.insert(
            "perm_2".into(),
            PendingPermission {
                session_id: session_id.clone(),
                action: "edit".into(),
                resource: "src/lib.rs".into(),
            },
        );
        let answer = json!({
            "jsonrpc": "2.0",
            "id": "perm_2",
            "result": { "optionId": "allow_once" },
        });
        server.handle_line(&answer.to_string()).await;
        let session = server.sessions[&session_id].clone();
        // An unrelated check must not consume the one-shot grant.
        let ctx = server
            .permission_ctx(&session_id, &session, "read", "other.rs")
            .unwrap();
        assert_eq!(ctx.session_rules.lock().unwrap().len(), 1);
        assert_eq!(server.sessions[&session_id].once.lock().unwrap().len(), 1);
        // The matching check consumes it.
        let ctx = server
            .permission_ctx(&session_id, &session, "edit", "src/lib.rs")
            .unwrap();
        assert_eq!(ctx.session_rules.lock().unwrap().len(), 2);
        assert!(server.sessions[&session_id].once.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn load_session_uses_the_stored_project_root() {
        let dir = std::env::temp_dir().join(format!("freedas-acp-load-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let db = Arc::new(Db::memory().unwrap());
        let project_id = db.ensure_project(&dir).unwrap();
        let session_id = db
            .create_session(&project_id, "plan", "stored", None)
            .unwrap();
        let mut server = AcpServer::new(db);
        // session/load re-validates cwd against allowed_roots like session/new.
        server.allowed_roots.push(dir.canonicalize().unwrap());
        let out = call(
            &mut server,
            "session/load",
            json!({ "sessionId": session_id }),
        )
        .await;
        assert_eq!(out[0]["result"]["sessionId"], session_id.as_str());
        let loaded = &server.sessions[&session_id];
        assert_eq!(
            loaded.cwd.canonicalize().unwrap(),
            dir.canonicalize().unwrap()
        );
        assert_eq!(loaded.agent, "plan");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn approver_waits_for_the_client_answer() {
        let answers: ApprovalAnswers = Arc::new(Mutex::new(HashMap::new()));
        let pending = Arc::new(Mutex::new(Vec::new()));
        let pending_notify = Arc::new(tokio::sync::Notify::new());
        let approver = AcpApprover {
            session_id: "ses_1".into(),
            next_perm: Arc::new(AtomicU64::new(0)),
            answers: answers.clone(),
            pending: pending.clone(),
            pending_notify: pending_notify.clone(),
        };
        let handle = std::thread::spawn(move || approver.ask("bash", "git push"));
        let mut permission_id = None;
        for _ in 0..100 {
            let notified = pending_notify.notified();
            if let Some(line) = pending.lock().unwrap().first() {
                let frame: Value = serde_json::from_str(line).unwrap();
                permission_id = frame["id"].as_str().map(str::to_owned);
                break;
            }
            let _ = tokio::time::timeout(std::time::Duration::from_millis(20), notified).await;
        }
        let permission_id = permission_id.expect("permission request emitted");
        let (answer, _meta) = answers.lock().unwrap().remove(&permission_id).unwrap();
        answer.send(PermissionReply::Always).unwrap();
        assert_eq!(handle.join().unwrap(), PermissionReply::Always);
    }

    #[tokio::test]
    async fn session_cancel_signals_without_dropping_in_flight_guard() {
        let mut server = server();
        let dir = TestDir::new("freedas-acp-cancel");
        let canon = dir.path().canonicalize().unwrap();
        server.allowed_roots.push(canon.clone());
        let session_id = session_in(&mut server, &canon).await;

        let tok = tokio_util::sync::CancellationToken::new();
        let run1 = 101u64;
        server
            .cancels
            .lock()
            .unwrap()
            .insert(session_id.clone(), (run1, tok.clone()));
        let slot1 = CancelSlot {
            cancels: server.cancels.clone(),
            session_id: session_id.clone(),
            run_id: run1,
        };

        let out = call(
            &mut server,
            "session/cancel",
            json!({ "sessionId": session_id }),
        )
        .await;
        assert_eq!(out[0]["result"]["ok"], true);
        assert!(tok.is_cancelled());

        // While run1's thread is still unwinding, a second prompt is rejected.
        let dup = call(
            &mut server,
            "session/prompt",
            json!({ "sessionId": session_id, "prompt": "overlap" }),
        )
        .await;
        assert!(
            dup[0]["error"]["message"]
                .as_str()
                .unwrap_or_default()
                .contains("in flight"),
            "{dup:?}"
        );

        // Dropping slot1 with a stale run_id when replaced cannot drop run2's slot.
        let tok2 = tokio_util::sync::CancellationToken::new();
        server
            .cancels
            .lock()
            .unwrap()
            .insert(session_id.clone(), (202, tok2));
        drop(slot1);
        assert_eq!(
            server
                .cancels
                .lock()
                .unwrap()
                .get(&session_id)
                .map(|(id, _)| *id),
            Some(202)
        );
    }

    #[tokio::test]
    async fn rooted_handles_nested_missing_dirs_and_blocks_escapes_and_symlinks() {
        let dir = TestDir::new("freedas-acp-rooted");
        let root = dir.path().join("proj");
        let outside = dir.path().join("outside");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&outside).unwrap();

        let mut server = server();
        let canon_root = root.canonicalize().unwrap();
        server.allowed_roots.push(canon_root.clone());
        let session_id = session_in(&mut server, &canon_root).await;

        let nested = call(
            &mut server,
            "fs/write_text_file",
            json!({ "sessionId": session_id, "path": "a/b/c.txt", "content": "ok" }),
        )
        .await;
        assert_eq!(nested[0]["result"], json!({}));
        assert_eq!(
            std::fs::read_to_string(root.join("a/b/c.txt")).unwrap(),
            "ok"
        );

        let traversal = call(
            &mut server,
            "fs/write_text_file",
            json!({ "sessionId": session_id, "path": "missing/../../escape.txt", "content": "no" }),
        )
        .await;
        assert!(
            traversal[0]["error"]["message"]
                .as_str()
                .unwrap_or_default()
                .contains("outside project"),
            "{traversal:?}"
        );

        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&outside, root.join("link_out")).unwrap();
            let sym = call(
                &mut server,
                "fs/write_text_file",
                json!({ "sessionId": session_id, "path": "link_out/sub/bad.txt", "content": "no" }),
            )
            .await;
            assert!(
                sym[0]["error"]["message"]
                    .as_str()
                    .unwrap_or_default()
                    .contains("outside project"),
                "{sym:?}"
            );
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn terminal_uses_shared_wrapper_scan_and_release_kills_group() {
        let dir = TestDir::new("freedas-acp-term-rel");
        let root = dir.path().join("proj");
        std::fs::create_dir_all(&root).unwrap();
        let mut server = server();
        let canon_root = root.canonicalize().unwrap();
        server.allowed_roots.push(canon_root.clone());
        let session_id = session_in(&mut server, &canon_root).await;

        // Shared `freedas_permission::scan_shell` inspects through `timeout` wrapper.
        let secret_out = call(
            &mut server,
            "terminal/create",
            json!({ "sessionId": session_id, "command": "timeout -s KILL 5 cat .env" }),
        )
        .await;
        assert_eq!(secret_out.len(), 2, "{secret_out:?}");
        assert_eq!(secret_out[0]["result"]["status"], "permission_requested");
        assert!(
            secret_out[1]["params"]["toolCall"]["title"]
                .as_str()
                .unwrap_or_default()
                .contains(".env"),
            "{secret_out:?}"
        );

        // `terminal/release` on a running terminal kills its process group immediately.
        server.sessions[&session_id]
            .rules
            .lock()
            .unwrap()
            .push(PermissionRule::new("bash", "*", "allow"));
        let pid_path = root.join("bg.pid");
        let created = call(
            &mut server,
            "terminal/create",
            json!({
                "sessionId": session_id,
                "command": format!("sleep 30 & echo $! > '{}'; wait", pid_path.display()),
            }),
        )
        .await;
        let terminal_id = created[0]["result"]["terminalId"]
            .as_str()
            .unwrap()
            .to_string();
        let host_pid = server.terminals[&terminal_id].pgid.load(Ordering::Acquire);
        assert_ne!(host_pid, 0);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while !pid_path.exists() && std::time::Instant::now() < deadline {
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        let child_pid: i32 = std::fs::read_to_string(&pid_path)
            .expect("bg pid written")
            .trim()
            .parse()
            .expect("valid bg pid");

        let rel = call(
            &mut server,
            "terminal/release",
            json!({ "sessionId": session_id, "terminalId": terminal_id }),
        )
        .await;
        assert!(rel[0].get("result").is_some(), "{rel:?}");

        let kill_deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while std::time::Instant::now() < kill_deadline {
            let host_alive = std::process::Command::new("kill")
                .args(["-0", &host_pid.to_string()])
                .status()
                .is_ok_and(|s| s.success());
            let child_alive = cfg!(not(target_os = "linux"))
                && std::process::Command::new("kill")
                    .args(["-0", &child_pid.to_string()])
                    .status()
                    .is_ok_and(|s| s.success());
            if !host_alive && !child_alive {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
        let host_still_alive = std::process::Command::new("kill")
            .args(["-0", &host_pid.to_string()])
            .status()
            .is_ok_and(|s| s.success());
        assert!(
            !host_still_alive,
            "terminal leader {host_pid} leaked after terminal/release"
        );
        #[cfg(not(target_os = "linux"))]
        {
            let still_alive = std::process::Command::new("kill")
                .args(["-0", &child_pid.to_string()])
                .status()
                .is_ok_and(|s| s.success());
            assert!(
                !still_alive,
                "background child {child_pid} leaked after terminal/release"
            );
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn rooted_blocks_dangling_symlink_escape_on_write() {
        let dir = TestDir::new("freedas-acp-dangling");
        let root = dir.path().join("proj");
        let outside = dir.path().join("outside");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&outside).unwrap();

        let outside_file = outside.join("created-via-dangling.txt");
        std::os::unix::fs::symlink(&outside_file, root.join("dangling.txt")).unwrap();

        let mut server = server();
        let canon_root = root.canonicalize().unwrap();
        server.allowed_roots.push(canon_root.clone());
        let session_id = session_in(&mut server, &canon_root).await;

        let out = call(
            &mut server,
            "fs/write_text_file",
            json!({ "sessionId": session_id, "path": "dangling.txt", "content": "pwn" }),
        )
        .await;
        assert!(out[0].get("error").is_some(), "{out:?}");
        assert!(!outside_file.exists());
    }

    #[tokio::test]
    async fn broken_config_fails_closed_for_acp_operations() {
        let _env_lock = ACP_ENV_LOCK.lock().await;
        let _env_guard = EnvReset::clear(&["FREEDAS_CONFIG"]);
        let dir = TestDir::new("freedas-acp-badcfg");
        let root = dir.path().join("proj");
        std::fs::create_dir_all(root.join(".freedas")).unwrap();
        std::fs::write(root.join("freedas.json"), "{ invalid json").unwrap();
        std::fs::write(root.join("note.txt"), "hi").unwrap();

        let mut server = server();
        let canon_root = root.canonicalize().unwrap();
        server.allowed_roots.push(canon_root.clone());
        let session_id = session_in(&mut server, &canon_root).await;

        let read_out = call(
            &mut server,
            "fs/read_text_file",
            json!({ "sessionId": session_id, "path": "note.txt" }),
        )
        .await;
        assert!(
            read_out[0]["error"]["message"]
                .as_str()
                .unwrap_or_default()
                .contains("config error"),
            "{read_out:?}"
        );

        let term_out = call(
            &mut server,
            "terminal/create",
            json!({ "sessionId": session_id, "command": "true" }),
        )
        .await;
        assert!(
            term_out[0]["error"]["message"]
                .as_str()
                .unwrap_or_default()
                .contains("config error"),
            "{term_out:?}"
        );
    }

    #[tokio::test]
    async fn terminal_create_sandbox_blocks_protected_write_and_filters_env() {
        let _env_lock = ACP_ENV_LOCK.lock().await;
        let _env_guard = EnvReset::clear(&["FREEDAS_CONFIG"]);
        let dir = TestDir::new("freedas-acp-sbox-write");
        let root = dir.path().join("proj");
        std::fs::create_dir_all(root.join(".freedas")).unwrap();

        let mut server = server();
        let canon_root = root.canonicalize().unwrap();
        server.allowed_roots.push(canon_root.clone());
        let session_id = session_in(&mut server, &canon_root).await;

        // Even with session rules allowing bash and edit, OS sandbox protects `.freedas`
        // inside the workspace and `prepare_terminal_exec` filters dangerous env keys.
        {
            let mut rules = server.sessions[&session_id].rules.lock().unwrap();
            rules.push(PermissionRule::new("bash", "*", "allow"));
            rules.push(PermissionRule::new("edit", "*", "allow"));
        }
        let escaped = canon_root.join(".freedas/escaped.txt");
        let created = call(
            &mut server,
            "terminal/create",
            json!({
                "sessionId": session_id,
                "command": format!("echo pwn > '{}'", escaped.display()),
            }),
        )
        .await;
        let terminal_id = created[0]["result"]["terminalId"]
            .as_str()
            .unwrap()
            .to_string();
        call(
            &mut server,
            "terminal/wait_for_exit",
            json!({ "sessionId": session_id, "terminalId": terminal_id }),
        )
        .await;
        let _ = wait_for_response(&mut server, 1).await;
        assert!(!escaped.exists(), "sandbox must block writes into .freedas");

        let mut ctx = server
            .permission_ctx(&session_id, &server.sessions[&session_id], "bash", "true")
            .unwrap();
        ctx.sandbox = freedas_tools::sandbox_enabled(&ctx.config);
        ctx.config.extra.insert(
            "environment".into(),
            json!({ "LD_PRELOAD": "/tmp/evil.so", "ACP_SAFE_VAR": "ok" }),
        );
        let exec =
            freedas_tools::prepare_terminal_exec(&ctx, &canon_root, None, "true", 10_000).unwrap();
        assert!(!exec.env.iter().any(|(k, _)| k == "LD_PRELOAD"));
        assert!(
            exec.env
                .iter()
                .any(|(k, v)| k == "ACP_SAFE_VAR" && v == "ok")
        );
    }

    fn setup_prompt_test_dirs(
        prefix: &str,
        config_json: Value,
    ) -> (TestDir, PathBuf, PathBuf, PathBuf) {
        let dir = TestDir::new(prefix);
        let data_dir = dir.path().join("data");
        let cfg_dir = dir.path().join("no-global-config");
        let proj_dir = dir.path().join("proj");
        std::fs::create_dir_all(&data_dir).unwrap();
        std::fs::create_dir_all(&proj_dir).unwrap();
        std::fs::write(
            proj_dir.join("freedas.json"),
            serde_json::to_vec(&config_json).unwrap(),
        )
        .unwrap();
        (dir, data_dir, cfg_dir, proj_dir)
    }

    #[tokio::test]
    async fn freedas_error_rpc_maps_quota_budget_permission_and_cancelled() {
        let q: Value = serde_json::from_str(&freedas_error_rpc(
            json!(1),
            &freedas_core::FreedasError::QuotaExceeded("5h rolling turns 5/5".into()),
        ))
        .unwrap();
        assert_eq!(q["error"]["code"], -32029);
        assert_eq!(q["error"]["data"]["code"], "quota_exceeded");
        assert!(
            q["error"]["message"]
                .as_str()
                .unwrap()
                .contains("quota exceeded")
        );

        let b: Value = serde_json::from_str(&freedas_error_rpc(
            json!(2),
            &freedas_core::FreedasError::BudgetExceeded,
        ))
        .unwrap();
        assert_eq!(b["error"]["code"], -32002);
        assert_eq!(b["error"]["data"]["code"], "budget_exceeded");

        let p: Value = serde_json::from_str(&freedas_error_rpc(
            json!(3),
            &freedas_core::FreedasError::PermissionDenied {
                action: "bash".into(),
                resource: "rm -rf /".into(),
            },
        ))
        .unwrap();
        assert_eq!(p["error"]["code"], -32003);
        assert_eq!(p["error"]["data"]["code"], "permission_denied");

        let c: Value = serde_json::from_str(&freedas_error_rpc(
            json!(4),
            &freedas_core::FreedasError::Cancelled,
        ))
        .unwrap();
        assert_eq!(c["error"]["code"], -32800);
        assert!(c["error"].get("data").is_none());

        let f: Value = serde_json::from_str(&freedas_error_rpc(
            json!(5),
            &freedas_core::FreedasError::Other("boom".into()),
        ))
        .unwrap();
        assert_eq!(f["error"]["code"], -32000);
        assert!(f["error"].get("data").is_none());

        let mut server = server();
        let dir = TestDir::new("freedas-acp-perm-err");
        let canon = dir.path().canonicalize().unwrap();
        let sid = session_in(&mut server, &canon).await;
        let out = server.perm_error(
            json!(6),
            &sid,
            freedas_core::FreedasError::PermissionDenied {
                action: "bash".into(),
                resource: "rm -rf /".into(),
            },
        );
        let perm_resp: Value = serde_json::from_str(&out[0]).unwrap();
        assert_eq!(perm_resp["error"]["code"], -32003);
        assert_eq!(perm_resp["error"]["data"]["code"], "permission_denied");
    }

    #[tokio::test]
    async fn prompt_maps_quota_and_budget_exceeded_errors() {
        let _env_lock = ACP_ENV_LOCK.lock().await;
        let _env_clear = EnvReset::clear(&[
            "FREEDAS_CONFIG",
            "FREEDAS_DISABLE_PROJECT_CONFIG",
            "FREEDAS_TEST_PROVIDER",
        ]);

        // 1. QuotaExceeded (-32029, data.code == "quota_exceeded")
        let (_dir_q, data_q, cfg_q, proj_q) = setup_prompt_test_dirs(
            "freedas-acp-quota-err",
            json!({ "router": { "window_5h_turns": 0 } }),
        );
        {
            let _env_set =
                EnvReset::set(&[("FREEDAS_DATA", &data_q), ("FREEDAS_CONFIG_DIR", &cfg_q)]);
            let mut server = server();
            let out = call(
                &mut server,
                "session/new",
                json!({ "cwd": proj_q, "agent": "build", "model": "fake/fake-1" }),
            )
            .await;
            let session_id = out[0]["result"]["sessionId"].as_str().unwrap().to_string();
            let prompt_out = call(
                &mut server,
                "session/prompt",
                json!({ "sessionId": session_id, "prompt": "hello" }),
            )
            .await;
            assert!(prompt_out.is_empty());
            let pending = wait_for_response(&mut server, 1).await;
            let err = pending
                .iter()
                .find(|v| v["id"] == 1)
                .expect("quota error response");
            assert_eq!(err["error"]["code"], -32029, "{err:?}");
            assert_eq!(err["error"]["data"]["code"], "quota_exceeded", "{err:?}");
            assert!(
                err["error"]["message"]
                    .as_str()
                    .unwrap_or_default()
                    .contains("quota exceeded"),
                "{err:?}"
            );
        }

        // 2. BudgetExceeded (-32002, data.code == "budget_exceeded")
        let (_dir_b, data_b, cfg_b, proj_b) = setup_prompt_test_dirs(
            "freedas-acp-budget-err",
            json!({ "router": { "budget_usd": 1.0 } }),
        );
        {
            let _env_set =
                EnvReset::set(&[("FREEDAS_DATA", &data_b), ("FREEDAS_CONFIG_DIR", &cfg_b)]);
            let mut server = server();
            let out = call(
                &mut server,
                "session/new",
                json!({ "cwd": proj_b, "agent": "build", "model": "fake/fake-1" }),
            )
            .await;
            let session_id = out[0]["result"]["sessionId"].as_str().unwrap().to_string();
            server
                .db
                .record_usage(
                    Some(&session_id),
                    "fake",
                    "fake-1",
                    100,
                    50,
                    0,
                    0,
                    1.25,
                    "primary",
                )
                .unwrap();
            let prompt_out = call(
                &mut server,
                "session/prompt",
                json!({ "sessionId": session_id, "prompt": "hello" }),
            )
            .await;
            assert!(prompt_out.is_empty());
            let pending = wait_for_response(&mut server, 1).await;
            let err = pending
                .iter()
                .find(|v| v["id"] == 1)
                .expect("budget error response");
            assert_eq!(err["error"]["code"], -32002, "{err:?}");
            assert_eq!(err["error"]["data"]["code"], "budget_exceeded", "{err:?}");
            assert_eq!(err["error"]["message"], "budget exceeded");
        }
    }

    #[tokio::test]
    async fn prompt_forwards_quota_soft_warning_as_session_update() {
        let _env_lock = ACP_ENV_LOCK.lock().await;
        let _env_clear = EnvReset::clear(&[
            "FREEDAS_CONFIG",
            "FREEDAS_DISABLE_PROJECT_CONFIG",
            "FREEDAS_TEST_PROVIDER",
        ]);
        let (_dir, data_dir, cfg_dir, proj_dir) = setup_prompt_test_dirs(
            "freedas-acp-soft-warn",
            json!({ "router": { "window_5h_turns": 5 } }),
        );
        let _env_set = EnvReset::set(&[
            ("FREEDAS_DATA", &data_dir),
            ("FREEDAS_CONFIG_DIR", &cfg_dir),
        ]);

        let mut server = server();
        let out = call(
            &mut server,
            "session/new",
            json!({ "cwd": proj_dir, "agent": "build", "model": "fake/fake-1" }),
        )
        .await;
        let session_id = out[0]["result"]["sessionId"].as_str().unwrap().to_string();
        for _ in 0..4 {
            server
                .db
                .record_usage(
                    Some(&session_id),
                    "fake",
                    "fake-1",
                    20,
                    10,
                    0,
                    0,
                    0.0,
                    "primary",
                )
                .unwrap();
        }

        let prompt_out = call(
            &mut server,
            "session/prompt",
            json!({ "sessionId": session_id, "prompt": "hello" }),
        )
        .await;
        assert!(prompt_out.is_empty());
        let pending = wait_for_response(&mut server, 1).await;
        let resp = pending.iter().find(|v| v["id"] == 1).expect("prompt resp");
        assert_eq!(resp["result"]["finishReason"], "complete", "{pending:?}");

        let warnings: Vec<&Value> = pending
            .iter()
            .filter(|v| v["method"] == "session/update" && v["params"]["kind"] == "warning")
            .collect();
        assert_eq!(warnings.len(), 1, "{pending:?}");
        assert_eq!(warnings[0]["params"]["sessionId"], session_id.as_str());
        assert_eq!(warnings[0]["params"]["source"], "quota");
        let text = warnings[0]["params"]["text"].as_str().unwrap();
        assert!(
            text.contains("5h rolling") && text.contains("80%"),
            "{text}"
        );
        assert!(!text.contains('\u{1}'));

        let messages: Vec<&Value> = pending
            .iter()
            .filter(|v| v["method"] == "session/update" && v["params"]["kind"] == "message")
            .collect();
        assert_eq!(messages.len(), 1, "{pending:?}");
        assert!(
            !messages[0]["params"]["text"]
                .as_str()
                .unwrap_or_default()
                .contains("\u{1}warning:")
        );
    }

    #[tokio::test]
    async fn oversized_frame_returns_invalid_request_in_handle_line_and_stdio() {
        let mut server = server();
        let prefix = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"pad":""#;
        let pad_len = MAX_FRAME_BYTES - prefix.len() + 1;
        let mut huge = String::with_capacity(MAX_FRAME_BYTES + 16);
        huge.push_str(prefix);
        huge.extend(std::iter::repeat_n('a', pad_len));
        huge.push_str(r#""}}"#);
        assert!(huge.len() > MAX_FRAME_BYTES);

        let out = server.handle_line(&huge).await;
        assert_eq!(out.len(), 1);
        let resp: Value = serde_json::from_str(&out[0]).unwrap();
        assert_eq!(resp["error"]["code"], -32600, "{resp:?}");
        assert_eq!(resp["id"], Value::Null);

        let mut wire = Vec::with_capacity(MAX_FRAME_BYTES + 128);
        wire.extend(std::iter::repeat_n(b'x', MAX_FRAME_BYTES + 16));
        wire.push(b'\n');
        wire.extend_from_slice(br#"{"jsonrpc":"2.0","id":2,"method":"initialize"}"#);
        wire.push(b'\n');
        let mut cursor = std::io::Cursor::new(wire);

        let frame1 = read_stdio_frame(&mut cursor).expect("oversize frame");
        assert!(matches!(frame1, StdinFrame::Oversize));
        let out1 = server.handle_frame(frame1).await;
        let resp1: Value = serde_json::from_str(&out1[0]).unwrap();
        assert_eq!(resp1["error"]["code"], -32600, "{resp1:?}");

        let frame2 = read_stdio_frame(&mut cursor).expect("follow-up frame");
        let out2 = server.handle_frame(frame2).await;
        let resp2: Value = serde_json::from_str(&out2[0]).unwrap();
        assert_eq!(resp2["id"], 2);
        assert!(resp2.get("result").is_some(), "{resp2:?}");
        assert!(read_stdio_frame(&mut cursor).is_none());
    }

    #[tokio::test]
    async fn set_config_option_advertises_validates_and_passes_variant_to_prompt() {
        let _env_lock = ACP_ENV_LOCK.lock().await;
        let _env_clear = EnvReset::clear(&[
            "FREEDAS_CONFIG",
            "FREEDAS_DISABLE_PROJECT_CONFIG",
            "FREEDAS_TEST_PROVIDER",
        ]);
        let (_dir, data_dir, cfg_dir, proj_dir) =
            setup_prompt_test_dirs("freedas-acp-cfg-opt", json!({}));
        let _env_set = EnvReset::set(&[
            ("FREEDAS_DATA", &data_dir),
            ("FREEDAS_CONFIG_DIR", &cfg_dir),
        ]);

        let mut server = server();
        let new_out = call(
            &mut server,
            "session/new",
            json!({ "cwd": proj_dir, "agent": "build", "model": "fake/fake-1" }),
        )
        .await;
        let session_id = new_out[0]["result"]["sessionId"]
            .as_str()
            .unwrap()
            .to_string();
        let new_opts = new_out[0]["result"]["configOptions"]
            .as_array()
            .expect("configOptions on session/new");
        for key in ["mode", "model", "thought_level"] {
            assert!(
                new_opts.iter().any(|o| o["id"] == key),
                "missing {key} in {new_opts:?}"
            );
        }

        let load_out = call(
            &mut server,
            "session/load",
            json!({ "sessionId": session_id }),
        )
        .await;
        let load_opts = load_out[0]["result"]["configOptions"]
            .as_array()
            .expect("configOptions on session/load");
        assert!(load_opts.iter().any(|o| o["id"] == "thought_level"));

        let bad_id = call(
            &mut server,
            "session/set_config_option",
            json!({ "sessionId": session_id, "configId": "unknown_key", "value": "x" }),
        )
        .await;
        assert_eq!(bad_id[0]["error"]["code"], -32602);

        let bad_thought = call(
            &mut server,
            "session/set_config_option",
            json!({ "sessionId": session_id, "configId": "thought_level", "value": "turbo" }),
        )
        .await;
        assert_eq!(bad_thought[0]["error"]["code"], -32602);

        let bad_mode = call(
            &mut server,
            "session/set_config_option",
            json!({ "sessionId": session_id, "configId": "mode", "value": "nonexistent_agent" }),
        )
        .await;
        assert_eq!(bad_mode[0]["error"]["code"], -32602);

        let set_alias = call(
            &mut server,
            "session/set_config_option",
            json!({ "sessionId": session_id, "configId": "variant", "value": "xhigh" }),
        )
        .await;
        let alias_opts = set_alias[0]["result"]["configOptions"].as_array().unwrap();
        let thought_opt = alias_opts
            .iter()
            .find(|o| o["id"] == "thought_level")
            .unwrap();
        assert_eq!(thought_opt["currentValue"], "xhigh");
        assert_eq!(
            server.sessions[&session_id].variant.as_deref(),
            Some("xhigh")
        );

        let clear_thought = call(
            &mut server,
            "session/set_config_option",
            json!({ "sessionId": session_id, "configId": "thought_level", "value": "auto" }),
        )
        .await;
        let cleared_opts = clear_thought[0]["result"]["configOptions"]
            .as_array()
            .unwrap();
        assert_eq!(
            cleared_opts
                .iter()
                .find(|o| o["id"] == "thought_level")
                .unwrap()["currentValue"],
            "auto"
        );
        assert!(server.sessions[&session_id].variant.is_none());

        let set_mode = call(
            &mut server,
            "session/set_config_option",
            json!({ "sessionId": session_id, "configId": "mode", "value": "plan" }),
        )
        .await;
        assert_eq!(
            set_mode[0]["result"]["configOptions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|o| o["id"] == "mode")
                .unwrap()["currentValue"],
            "plan"
        );
        call(
            &mut server,
            "session/set_config_option",
            json!({ "sessionId": session_id, "configId": "mode", "value": "build" }),
        )
        .await;
        call(
            &mut server,
            "session/set_config_option",
            json!({ "sessionId": session_id, "configId": "model", "value": "fake/fake-1" }),
        )
        .await;
        call(
            &mut server,
            "session/set_config_option",
            json!({ "sessionId": session_id, "configId": "thought_level", "value": "high" }),
        )
        .await;
        assert_eq!(
            server.sessions[&session_id].variant.as_deref(),
            Some("high")
        );

        let prompt_out = call(
            &mut server,
            "session/prompt",
            json!({ "sessionId": session_id, "prompt": "check variant" }),
        )
        .await;
        assert!(prompt_out.is_empty());
        let pending = wait_for_response(&mut server, 1).await;
        let resp = pending.iter().find(|v| v["id"] == 1).unwrap();
        assert_eq!(resp["result"]["finishReason"], "complete", "{pending:?}");

        let msgs = server.db.list_messages(&session_id).unwrap();
        let assistant = msgs
            .iter()
            .rfind(|m| m.role == "assistant")
            .expect("assistant message persisted");
        let recorded: Value =
            serde_json::from_str(assistant.model.as_deref().expect("model json")).unwrap();
        assert_eq!(recorded["provider"], "fake");
        assert_eq!(recorded["id"], "fake-1");
        assert_eq!(recorded["variant"], "high");
    }
}
