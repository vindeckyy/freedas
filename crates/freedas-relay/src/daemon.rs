//! Relay daemon: exposes local sessions outbound over one WSS connection.
//!
//! The daemon never opens a port. It polls the local session database for new
//! messages and parts, forwards them as `event` frames with a per-session
//! monotonic sequence, and executes `prompt`/`abort` frames from the dashboard
//! through the session runner.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use freedas_core::config::PermissionRule;
use freedas_core::paths::Paths;
use freedas_session::{ProgressSink, RunOpts, Runner};
use freedas_tools::{PermissionApprover, PermissionReply};
use rusqlite::{Connection, OpenFlags, params};
use serde_json::{Value, json};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::{RelayConnection, RelayFrame, connect_scoped, machine_id_in};

const POLL_INTERVAL: Duration = Duration::from_secs(2);
const MAX_BACKOFF_SECS: u64 = 30;
/// How long a tool call waits for the dashboard to answer a permission prompt.
const PERMISSION_TIMEOUT: Duration = Duration::from_secs(300);
const APPROVAL_CANCEL_POLL: Duration = Duration::from_millis(25);
const MAX_SHARE_BYTES: u64 = 256 * 1024;
static NEXT_RUN_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

type CancelMap = Arc<Mutex<HashMap<String, (u64, CancellationToken)>>>;

pub struct DaemonOptions {
    pub url: String,
    pub token: String,
    pub paths: Paths,
}

#[derive(Debug)]
struct PendingApproval {
    session_id: String,
    reply: std::sync::mpsc::Sender<String>,
    cancel: CancellationToken,
}

/// Permission prompts in flight, plus their ids. Each entry records the
/// session that raised the prompt so a reply for another session is dropped.
#[derive(Debug, Default)]
struct ApprovalState {
    answers: Mutex<HashMap<String, PendingApproval>>,
}

impl ApprovalState {
    fn drain_session(&self, session_id: &str) {
        let mut answers = self.answers.lock().expect("answers");
        answers.retain(|_, pending| {
            if pending.session_id == session_id {
                pending.cancel.cancel();
                let _ = pending.reply.send("reject".to_owned());
                false
            } else {
                true
            }
        });
    }

    fn drain_all(&self) {
        let mut answers = self.answers.lock().expect("answers");
        for (_, pending) in answers.drain() {
            pending.cancel.cancel();
            let _ = pending.reply.send("reject".to_owned());
        }
    }
}

fn wait_for_approval(
    rx: std::sync::mpsc::Receiver<String>,
    cancel: &CancellationToken,
    timeout: Duration,
) -> Option<String> {
    let deadline = std::time::Instant::now() + timeout;
    loop {
        if cancel.is_cancelled() {
            return None;
        }
        let remaining = deadline.checked_duration_since(std::time::Instant::now())?;
        if remaining.is_zero() {
            return None;
        }
        match rx.recv_timeout(remaining.min(APPROVAL_CANCEL_POLL)) {
            Ok(response) => return Some(response),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return None,
        }
    }
}

/// Surfaces an `ask` to the dashboard as a `Permission` frame and blocks the
/// runner until the dashboard's `PermissionReply` arrives or the run cancels.
#[derive(Debug)]
struct RelayApprover {
    session_id: String,
    sender: mpsc::Sender<RelayFrame>,
    approvals: Arc<ApprovalState>,
    cancel: CancellationToken,
}

impl PermissionApprover for RelayApprover {
    fn ask(&self, action: &str, resource: &str) -> PermissionReply {
        if self.cancel.is_cancelled() {
            return PermissionReply::Reject;
        }
        // Unguessable id: a dashboard holder cannot guess another prompt's id.
        let permission_id = format!("perm_{}", ulid::Ulid::generate());
        let (tx, rx) = std::sync::mpsc::channel();
        self.approvals.answers.lock().expect("answers").insert(
            permission_id.clone(),
            PendingApproval {
                session_id: self.session_id.clone(),
                reply: tx,
                cancel: self.cancel.clone(),
            },
        );
        if self.cancel.is_cancelled() {
            self.approvals
                .answers
                .lock()
                .expect("answers")
                .remove(&permission_id);
            return PermissionReply::Reject;
        }
        let frame = RelayFrame::Permission {
            session_id: self.session_id.clone(),
            permission_id: permission_id.clone(),
            action: action.to_owned(),
            resource: resource.to_owned(),
        };
        if self.sender.try_send(frame).is_err() {
            self.approvals
                .answers
                .lock()
                .expect("answers")
                .remove(&permission_id);
            return PermissionReply::Reject;
        }
        let wait_reply = || wait_for_approval(rx, &self.cancel, PERMISSION_TIMEOUT);
        let multi_thread = tokio::runtime::Handle::try_current()
            .map(|h| h.runtime_flavor() == tokio::runtime::RuntimeFlavor::MultiThread)
            .unwrap_or(false);
        let response = if multi_thread {
            tokio::task::block_in_place(wait_reply)
        } else {
            wait_reply()
        };
        self.approvals
            .answers
            .lock()
            .expect("answers")
            .remove(&permission_id);
        match response {
            Some(response) if !self.cancel.is_cancelled() => match response.as_str() {
                "once" | "allow_once" => PermissionReply::Once,
                "always" | "allow_always" => PermissionReply::Always,
                _ => PermissionReply::Reject,
            },
            _ => PermissionReply::Reject,
        }
    }
}

fn abort_session(cancels: &CancelMap, approvals: &ApprovalState, session_id: &str) {
    if let Some((_, token)) = cancels.lock().expect("cancels").remove(session_id) {
        token.cancel();
    }
    approvals.drain_session(session_id);
}

fn cancel_all_and_drain(cancels: &CancelMap, approvals: &ApprovalState) {
    let active: Vec<CancellationToken> = {
        let mut map = cancels.lock().expect("cancels");
        map.drain().map(|(_, (_, token))| token).collect()
    };
    for token in active {
        token.cancel();
    }
    approvals.drain_all();
}

struct DaemonCleanupGuard {
    cancels: CancelMap,
    approvals: Arc<ApprovalState>,
}

impl Drop for DaemonCleanupGuard {
    fn drop(&mut self) {
        cancel_all_and_drain(&self.cancels, &self.approvals);
    }
}

/// State that outlives a socket reconnect so events are not replayed and
/// sequence numbers keep increasing.
#[derive(Default)]
struct DaemonState {
    seqs: Arc<Mutex<HashMap<String, u64>>>,
    cancels: CancelMap,
    approvals: Arc<ApprovalState>,
    rules: Arc<Mutex<Vec<PermissionRule>>>,
    cursors: HashMap<String, Cursor>,
    usage_totals: HashMap<String, UsageTotals>,
}

/// What `relay.json` says about what this machine exposes.
struct ShareState {
    /// `machine` exposes every session; `session` exposes only `shared`.
    scope: String,
    shared: HashSet<String>,
    mtime: Option<SystemTime>,
}

/// Fail closed when `relay.json` exists but is a symlink, unreadable, oversized,
/// invalid JSON, or specifies an unknown exposure scope.
fn read_share(paths: &Paths) -> ShareState {
    let file = paths.state_dir.join("relay.json");
    let meta = match std::fs::symlink_metadata(&file) {
        Ok(meta) => meta,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return ShareState {
                scope: "machine".to_owned(),
                shared: HashSet::new(),
                mtime: None,
            };
        }
        Err(_) => {
            return ShareState {
                scope: "session".to_owned(),
                shared: HashSet::new(),
                mtime: None,
            };
        }
    };
    let mtime = meta.modified().ok();
    let fail_closed = || ShareState {
        scope: "session".to_owned(),
        shared: HashSet::new(),
        mtime,
    };
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return fail_closed();
    }
    let Ok(bytes) = freedas_core::read_capped_bytes(&file, MAX_SHARE_BYTES as usize, true) else {
        return fail_closed();
    };
    let Ok(parsed) = serde_json::from_slice::<Value>(&bytes) else {
        return fail_closed();
    };
    let Some(obj) = parsed.as_object() else {
        return fail_closed();
    };
    let scope = match obj.get("scope") {
        None | Some(Value::Null) => "machine".to_owned(),
        Some(Value::String(s)) if s == "machine" => "machine".to_owned(),
        Some(Value::String(s)) if s == "session" => "session".to_owned(),
        _ => return fail_closed(),
    };
    let shared = obj
        .get("shared")
        .and_then(|v| v.as_array())
        .map(|ids| {
            ids.iter()
                .filter_map(|id| id.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    ShareState {
        scope,
        shared,
        mtime,
    }
}

/// Run the relay daemon until `relay stop` (SIGTERM) or an unrecoverable error.
///
/// Writes `<state>/relay.pid`, reconnects with exponential backoff, and
/// re-reads `relay.json` so `relay share`/`unshare` take effect live.
pub async fn start(opts: DaemonOptions) -> Result<(), String> {
    let paths = opts.paths;
    std::fs::create_dir_all(&paths.state_dir).map_err(|e| format!("state dir: {e}"))?;
    let pid_path = paths.state_dir.join("relay.pid");
    freedas_core::write_atomic_0600(&pid_path, std::process::id().to_string().as_bytes())
        .map_err(|e| format!("pid file: {e}"))?;
    let machine = machine_id_in(&paths.state_dir);

    let shutdown = CancellationToken::new();
    {
        let shutdown = shutdown.clone();
        tokio::spawn(async move {
            if let Ok(mut term) =
                tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            {
                term.recv().await;
            }
            shutdown.cancel();
        });
    }

    let mut backoff = 1u64;
    // Reconnects keep cursors, sequence numbers, and remembered rules.
    let mut state = DaemonState::default();
    let _daemon_guard = DaemonCleanupGuard {
        cancels: state.cancels.clone(),
        approvals: state.approvals.clone(),
    };
    while !shutdown.is_cancelled() {
        let share = read_share(&paths);
        let connected = tokio::select! {
            _ = shutdown.cancelled() => break,
            result = connect_scoped(&opts.url, &opts.token, &machine, &share.scope) => result,
        };
        match connected {
            Ok(conn) => {
                backoff = 1;
                if let Err(error) = pump(conn, &paths, &share, &shutdown, &mut state).await {
                    eprintln!("relay: {error}");
                }
            }
            Err(error) => eprintln!("relay: {error}"),
        }
        tokio::select! {
            _ = shutdown.cancelled() => break,
            _ = tokio::time::sleep(Duration::from_secs(backoff)) => {}
        }
        backoff = (backoff * 2).min(MAX_BACKOFF_SECS);
    }
    cancel_all_and_drain(&state.cancels, &state.approvals);
    let _ = std::fs::remove_file(&pid_path);
    Ok(())
}

fn parse_daemon_pid(text: &str) -> Option<u32> {
    let pid = text.trim().parse::<u32>().ok()?;
    (pid > 1 && pid <= i32::MAX as u32).then_some(pid)
}

/// Only signal pids that still look like freedas; stale pid files from a
/// reused pid must not kill an unrelated process.
fn pid_is_freedas(pid: u32) -> bool {
    let proc_cmd = std::fs::read_to_string(format!("/proc/{pid}/cmdline")).unwrap_or_default();
    if !proc_cmd.is_empty() {
        return proc_cmd.contains("freedas");
    }
    let out = std::process::Command::new("ps")
        .args(["-p", &pid.to_string(), "-o", "command="])
        .output();
    match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).contains("freedas"),
        _ => false,
    }
}

/// Stop a running daemon: SIGTERM its pid if it still belongs to freedas,
/// then drop `relay.json` and the pid file.
pub fn stop(paths: &Paths) -> Result<(), String> {
    let pid_path = paths.state_dir.join("relay.pid");
    if let Ok(text) = freedas_core::read_capped_utf8(&pid_path, 64, true)
        && let Some(pid) = parse_daemon_pid(&text)
        && pid_is_freedas(pid)
    {
        let _ = std::process::Command::new("kill")
            .arg("-TERM")
            .arg(pid.to_string())
            .status();
    }
    let _ = std::fs::remove_file(&pid_path);
    let _ = std::fs::remove_file(paths.state_dir.join("relay.json"));
    Ok(())
}

async fn pump(
    mut conn: RelayConnection,
    paths: &Paths,
    share: &ShareState,
    shutdown: &CancellationToken,
    state: &mut DaemonState,
) -> Result<(), String> {
    let _pump_guard = DaemonCleanupGuard {
        cancels: state.cancels.clone(),
        approvals: state.approvals.clone(),
    };
    let sender = conn.sender();
    let db = Connection::open_with_flags(paths.db_path(), OpenFlags::SQLITE_OPEN_READ_ONLY).ok();
    if let Some(db) = &db {
        db.set_prepared_statement_cache_capacity(16);
    }
    let mut tick = tokio::time::interval(POLL_INTERVAL);
    loop {
        tokio::select! {
            _ = shutdown.cancelled() => return Ok(()),
            frame = conn.next() => match frame {
                Some(RelayFrame::Prompt { session_id, text }) => {
                    // Defense in depth: the server also enforces scope, but the
                    // daemon never runs a prompt for an unshared session.
                    if share.scope == "session" && !share.shared.contains(&session_id) {
                        continue;
                    }
                    spawn_prompt(
                        paths,
                        sender.clone(),
                        &state.seqs,
                        &state.cancels,
                        &state.approvals,
                        &state.rules,
                        session_id,
                        text,
                    );
                }
                Some(RelayFrame::Abort { session_id }) => {
                    if share.scope == "session" && !share.shared.contains(&session_id) {
                        continue;
                    }
                    abort_session(&state.cancels, &state.approvals, &session_id);
                }
                Some(RelayFrame::PermissionReply { session_id, permission_id, response }) => {
                    let answer = state
                        .approvals
                        .answers
                        .lock()
                        .expect("answers")
                        .remove(&permission_id);
                    // Drop replies whose session does not match the prompt that
                    // raised them; otherwise one session could answer another's.
                    if let Some(pending) = answer
                        && pending.session_id == session_id
                    {
                        let _ = pending.reply.send(response);
                    }
                }
                Some(RelayFrame::Error { message }) => eprintln!("relay: {message}"),
                Some(_) => {}
                None => return Err("connection closed".into()),
            },
            _ = tick.tick() => {
                if read_share(paths).mtime != share.mtime {
                    // share/unshare changed the scope: reconnect with it.
                    return Ok(());
                }
                if let Some(db) = &db {
                    poll_db(
                        db,
                        share,
                        &mut state.cursors,
                        &mut state.usage_totals,
                        &state.seqs,
                        &sender,
                    );
                }
            }
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Cursor {
    message: u64,
    part: u64,
}

impl Cursor {
    /// Start after the history that already exists, so a fresh connection is
    /// not flooded with the whole transcript.
    fn seed(db: &Connection, session_id: &str) -> Self {
        Self {
            message: max_rowid(db, "messages", session_id),
            part: max_rowid(db, "parts", session_id),
        }
    }
}

fn max_rowid(db: &Connection, table: &str, session_id: &str) -> u64 {
    let sql = match table {
        "messages" => "SELECT COALESCE(MAX(rowid), 0) FROM messages WHERE session_id = ?1",
        "parts" => "SELECT COALESCE(MAX(rowid), 0) FROM parts WHERE session_id = ?1",
        _ => return 0,
    };
    db.prepare_cached(sql)
        .and_then(|mut stmt| stmt.query_row(params![session_id], |row| row.get::<_, i64>(0)))
        .unwrap_or(0)
        .max(0) as u64
}

fn next_seq(seqs: &Mutex<HashMap<String, u64>>, session_id: &str) -> u64 {
    let mut seqs = seqs.lock().expect("seqs");
    let seq = seqs.entry(session_id.to_owned()).or_insert(0);
    *seq += 1;
    *seq
}

/// Returns false when the frame was dropped, so the caller can retry it.
fn send_event(
    sender: &mpsc::Sender<RelayFrame>,
    seqs: &Mutex<HashMap<String, u64>>,
    session_id: &str,
    event: Value,
) -> bool {
    let frame = RelayFrame::Event {
        session_id: session_id.to_owned(),
        seq: next_seq(seqs, session_id),
        event,
    };
    // The socket is a realtime view; a full queue drops rather than blocks the run.
    sender.try_send(frame).is_ok()
}

fn advance(cursor: &mut u64, rowid: u64, sent: bool) {
    if sent {
        *cursor = rowid;
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
struct UsageTotals {
    input_tokens: i64,
    output_tokens: i64,
    cost_usd: f64,
}

/// The `usage` event for a session, only when its totals moved since the last
/// tick. The first observation seeds the baseline without emitting.
fn usage_event(
    last: &mut HashMap<String, UsageTotals>,
    session_id: &str,
    totals: UsageTotals,
) -> Option<Value> {
    // Emit on the first observation too, so a session that ran before the
    // daemon started still shows its cost and tokens in the dashboard.
    let changed = last
        .get(session_id)
        .is_none_or(|current| *current != totals);
    if !changed {
        return None;
    }
    last.insert(session_id.to_owned(), totals);
    if totals.input_tokens == 0 && totals.output_tokens == 0 && totals.cost_usd == 0.0 {
        return None;
    }
    Some(json!({
        "type": "usage",
        "sessionID": session_id,
        "inputTokens": totals.input_tokens,
        "outputTokens": totals.output_tokens,
        "costUsd": totals.cost_usd,
    }))
}

fn query_usage(db: &Connection, session_id: &str) -> UsageTotals {
    db.prepare_cached(
        "SELECT COALESCE(SUM(input_tokens),0), COALESCE(SUM(output_tokens),0), COALESCE(SUM(cost_usd),0) FROM usage WHERE session_id = ?1",
    )
    .and_then(|mut stmt| {
        stmt.query_row(params![session_id], |row| {
            Ok(UsageTotals {
                input_tokens: row.get(0)?,
                output_tokens: row.get(1)?,
                cost_usd: row.get(2)?,
            })
        })
    })
    .unwrap_or_default()
}

/// Forward new messages and parts for every exposed session.
fn poll_db(
    db: &Connection,
    share: &ShareState,
    cursors: &mut HashMap<String, Cursor>,
    usage_totals: &mut HashMap<String, UsageTotals>,
    seqs: &Mutex<HashMap<String, u64>>,
    sender: &mpsc::Sender<RelayFrame>,
) {
    if share.scope == "session" && share.shared.is_empty() {
        cursors.clear();
        usage_totals.clear();
        seqs.lock().expect("seqs").clear();
        return;
    }
    let mut session_ids: Vec<String> = match db.prepare_cached("SELECT id FROM sessions") {
        Ok(mut stmt) => stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map(|rows| rows.flatten().collect())
            .unwrap_or_default(),
        Err(_) => return,
    };
    if share.scope == "session" {
        session_ids.retain(|id| share.shared.contains(id));
    }
    {
        let active: HashSet<&str> = session_ids.iter().map(String::as_str).collect();
        cursors.retain(|id, _| active.contains(id.as_str()));
        usage_totals.retain(|id, _| active.contains(id.as_str()));
        // Sequence numbers live as long as the cursor/usage entries they belong to;
        // otherwise unshared sessions leak map entries forever.
        seqs.lock()
            .expect("seqs")
            .retain(|id, _| active.contains(id.as_str()));
    }

    for session_id in session_ids {
        if let Some(event) = usage_event(usage_totals, &session_id, query_usage(db, &session_id)) {
            let _ = send_event(sender, seqs, &session_id, event);
        }
        let cursor = match cursors.entry(session_id.clone()) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                // Announce the session once so the dashboard lists it even
                // though historical rows are not replayed.
                let _ = sender.try_send(RelayFrame::Share {
                    session_id: session_id.clone(),
                });
                entry.insert(Cursor::seed(db, &session_id))
            }
        };
        let messages = query_rows(
            db,
            "SELECT rowid, id, role, CAST(created_at AS TEXT) FROM messages WHERE session_id = ?1 AND rowid > ?2 ORDER BY rowid",
            &session_id,
            cursor.message,
        );
        for (rowid, values) in messages {
            let sent = send_event(
                sender,
                seqs,
                &session_id,
                json!({
                    "type": "message.updated",
                    "sessionID": session_id,
                    "messageID": values[0],
                    "role": values[1],
                    "timestamp": values[2].parse::<i64>().unwrap_or_default(),
                }),
            );
            advance(&mut cursor.message, rowid, sent);
        }
        let parts = query_rows(
            db,
            "SELECT rowid, message_id, kind, data FROM parts WHERE session_id = ?1 AND rowid > ?2 ORDER BY rowid",
            &session_id,
            cursor.part,
        );
        for (rowid, values) in parts {
            let data: Value = serde_json::from_str(&values[2])
                .unwrap_or_else(|_| Value::String(values[2].clone()));
            let sent = send_event(
                sender,
                seqs,
                &session_id,
                // Same part shape as GET /session/{id}/message.
                json!({
                    "type": "message.part.updated",
                    "sessionID": session_id,
                    "messageID": values[0],
                    "part": { "type": values[1], "data": data },
                }),
            );
            advance(&mut cursor.part, rowid, sent);
        }
    }
}

/// `(rowid, columns as strings)` for rows past `after`.
fn query_rows(db: &Connection, sql: &str, session_id: &str, after: u64) -> Vec<(u64, Vec<String>)> {
    let Ok(mut stmt) = db.prepare_cached(sql) else {
        return Vec::new();
    };
    let Ok(rows) = stmt.query_map(params![session_id, after as i64], |row| {
        let rowid: i64 = row.get(0)?;
        let mut values = Vec::new();
        let mut index = 1;
        while let Ok(value) = row.get::<_, String>(index) {
            values.push(value);
            index += 1;
        }
        Ok((rowid.max(0) as u64, values))
    }) else {
        return Vec::new();
    };
    rows.flatten().collect()
}

fn register_run_cancel(cancels: &CancelMap, session_id: &str, cancel: CancellationToken) -> u64 {
    let run_id = NEXT_RUN_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if let Some((_, prev)) = cancels
        .lock()
        .expect("cancels")
        .insert(session_id.to_owned(), (run_id, cancel))
    {
        prev.cancel();
    }
    run_id
}

fn project_config_disabled() -> bool {
    std::env::var("FREEDAS_DISABLE_PROJECT_CONFIG")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

fn load_prompt_config(
    paths: &Paths,
    project_root: &Path,
    disable_project: bool,
) -> Result<(Paths, freedas_core::Config), String> {
    let mut session_paths = paths.clone();
    session_paths.project_root = project_root.to_path_buf();
    let config = freedas_core::config::load(&session_paths, disable_project)
        .map_err(|err| format!("failed to load config: {err}"))?;
    Ok((session_paths, config))
}

#[allow(clippy::too_many_arguments)]
fn spawn_prompt(
    paths: &Paths,
    sender: mpsc::Sender<RelayFrame>,
    seqs: &Arc<Mutex<HashMap<String, u64>>>,
    cancels: &CancelMap,
    approvals: &Arc<ApprovalState>,
    rules: &Arc<Mutex<Vec<PermissionRule>>>,
    session_id: String,
    text: String,
) {
    let project_root =
        session_root(&paths.db_path(), &session_id).unwrap_or_else(|| paths.project_root.clone());
    let cancel = CancellationToken::new();
    let run_id = register_run_cancel(cancels, &session_id, cancel.clone());
    let _ = send_event(
        &sender,
        seqs,
        &session_id,
        json!({ "type": "relay.prompt", "sessionID": session_id, "text": text }),
    );

    let paths = paths.clone();
    let seqs = seqs.clone();
    let cancels = cancels.clone();
    let rules = rules.clone();
    let disable_project = project_config_disabled();
    let approver: Arc<dyn PermissionApprover> = Arc::new(RelayApprover {
        session_id: session_id.clone(),
        sender: sender.clone(),
        approvals: approvals.clone(),
        cancel: cancel.clone(),
    });
    // A dedicated thread keeps the blocking approver off the relay runtime.
    std::thread::spawn(move || {
        // Dropped on every exit path - success, bail, or panic - so the remote
        // client always sees a terminal event and the cancel slot is freed.
        let guard = RunGuard {
            cancels: cancels.clone(),
            sender: sender.clone(),
            seqs: seqs.clone(),
            session_id: session_id.clone(),
            run_id,
            settled: std::sync::atomic::AtomicBool::new(false),
        };
        let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        else {
            return;
        };
        runtime.block_on(async move {
            let Ok(db) = freedas_db::Db::open(&paths.db_path()) else {
                return;
            };
            let (session_paths, config) =
                match load_prompt_config(&paths, &project_root, disable_project) {
                    Ok(loaded) => loaded,
                    Err(error) => {
                        let _ = send_event(
                            &sender,
                            &seqs,
                            &session_id,
                            json!({
                                "type": "session.error",
                                "sessionID": session_id,
                                "error": error,
                            }),
                        );
                        guard
                            .settled
                            .store(true, std::sync::atomic::Ordering::Relaxed);
                        return;
                    }
                };
            let runner = Runner::with_builtin_catalog(Arc::new(db), session_paths, config);
            let progress: ProgressSink = {
                let sender = sender.clone();
                let seqs = seqs.clone();
                let session_id = session_id.clone();
                Arc::new(move |chunk: String| {
                    let event = if let Some(marker) = chunk.strip_prefix('\u{1}') {
                        // Same type the SSE server emits so dashboards share
                        // one event vocabulary.
                        json!({
                            "type": "session.marker",
                            "sessionID": session_id,
                            "marker": marker,
                        })
                    } else if let Some(json) = chunk.strip_prefix('\u{2}') {
                        // Tool results must not arrive as assistant text.
                        serde_json::from_str::<serde_json::Value>(json)
                            .map(|mut v| {
                                v["type"] = "tool.result".into();
                                v["sessionID"] = session_id.clone().into();
                                v
                            })
                            .unwrap_or_else(|_| {
                                json!({
                                    "type": "message.part.delta",
                                    "sessionID": session_id,
                                    "text": chunk,
                                })
                            })
                    } else if let Some(t) = chunk.strip_prefix('\u{3}') {
                        // Match the server's delta shapes so dashboards share
                        // one vocabulary; reasoning must never read as text.
                        json!({
                            "type": "message.part.delta",
                            "sessionID": session_id,
                            "part": { "type": "reasoning", "text": t },
                        })
                    } else {
                        json!({
                            "type": "message.part.delta",
                            "sessionID": session_id,
                            "text": chunk,
                        })
                    };
                    let _ = send_event(&sender, &seqs, &session_id, event);
                })
            };
            let opts = RunOpts {
                project_root,
                agent: "build".into(),
                model: None,
                prompt: text,
                auto: false,
                manual: false,
                workspace: None,
                session_id: Some(session_id.clone()),
                title: None,
                variant: None,
                depth: 0,
                parent_id: None,
                review_mode: false,
                progress: Some(progress),
                headless: false,
                mcp_disabled: Vec::new(),
                approver: Some(approver),
                session_rules: rules,
                ..Default::default()
            };
            let event = match runner.run_task_opts(opts, cancel).await {
                Ok(result) => json!({
                    "type": "session.completed",
                    "sessionID": session_id,
                    "completed": result.completed,
                    "text": result.text,
                }),
                // Same terminal types as the SSE server: stopped on cancel,
                // error on everything else.
                Err(freedas_core::FreedasError::Cancelled) => json!({
                    "type": "session.stopped",
                    "sessionID": session_id,
                }),
                Err(error) => json!({
                    "type": "session.error",
                    "sessionID": session_id,
                    "error": error.to_string(),
                }),
            };
            let _ = send_event(&sender, &seqs, &session_id, event);
            // The SSE server always follows the terminal event with
            // session.idle; the guard emits it (plus session.error first, had
            // the run unwound) and frees the cancel slot.
            guard
                .settled
                .store(true, std::sync::atomic::Ordering::Relaxed);
        });
    });
}

/// Owns a relayed run's bookkeeping; dropped when the worker thread finishes
/// *or unwinds*, so remote clients never hang on a bare EOF.
struct RunGuard {
    cancels: CancelMap,
    sender: mpsc::Sender<RelayFrame>,
    seqs: Arc<Mutex<HashMap<String, u64>>>,
    session_id: String,
    run_id: u64,
    settled: std::sync::atomic::AtomicBool,
}

impl Drop for RunGuard {
    fn drop(&mut self) {
        if !self.settled.load(std::sync::atomic::Ordering::Relaxed) {
            let _ = send_event(
                &self.sender,
                &self.seqs,
                &self.session_id,
                json!({
                    "type": "session.error",
                    "sessionID": self.session_id,
                    "error": "run aborted unexpectedly",
                }),
            );
        }
        let _ = send_event(
            &self.sender,
            &self.seqs,
            &self.session_id,
            json!({
                "type": "session.idle",
                "sessionID": self.session_id,
            }),
        );
        if let Ok(mut cancels) = self.cancels.lock()
            && cancels
                .get(&self.session_id)
                .is_some_and(|(id, _)| *id == self.run_id)
        {
            cancels.remove(&self.session_id);
        }
    }
}

fn session_root(db_path: &Path, session_id: &str) -> Option<std::path::PathBuf> {
    let db = Connection::open_with_flags(db_path, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
    db.query_row(
        "SELECT p.root FROM sessions s JOIN projects p ON p.id = s.project_id WHERE s.id = ?1",
        params![session_id],
        |row| row.get::<_, String>(0),
    )
    .ok()
    .map(std::path::PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_events_only_when_totals_move() {
        let mut last = HashMap::new();
        let first = UsageTotals {
            input_tokens: 10,
            output_tokens: 5,
            cost_usd: 0.25,
        };
        let seeded = usage_event(&mut last, "ses_1", first).expect("first observation emits");
        assert_eq!(seeded["inputTokens"], 10);
        assert!(usage_event(&mut last, "ses_1", first).is_none());

        let second = UsageTotals {
            input_tokens: 20,
            output_tokens: 9,
            cost_usd: 0.5,
        };
        let event = usage_event(&mut last, "ses_1", second).expect("changed totals emit");
        assert_eq!(
            event,
            json!({
                "type": "usage",
                "sessionID": "ses_1",
                "inputTokens": 20,
                "outputTokens": 9,
                "costUsd": 0.5,
            })
        );
        assert!(usage_event(&mut last, "ses_1", second).is_none());
        // A different session seeds and emits its own totals.
        assert!(usage_event(&mut last, "ses_2", second).is_some());
    }

    #[test]
    fn cursors_only_advance_for_delivered_frames() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("relay-test.db");
        let db = freedas_db::Db::open(&db_path).unwrap();
        let project_id = db.ensure_project(dir.path()).unwrap();
        let session_id = db
            .create_session(&project_id, "build", "cursor test", None)
            .unwrap();
        let message_id = db.add_message(&session_id, "user", &json!({})).unwrap();
        db.add_part(
            &session_id,
            &message_id,
            0,
            "text",
            &json!({ "text": "hi" }),
        )
        .unwrap();
        drop(db);

        let conn = Connection::open_with_flags(&db_path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        // A receiver that is already gone forces every `try_send` to fail.
        let (sender, receiver) = mpsc::channel(1);
        drop(receiver);
        let share = ShareState {
            scope: "machine".into(),
            shared: HashSet::new(),
            mtime: None,
        };
        let mut cursors = HashMap::new();
        // Pretend a previous poll saw nothing, so the queued rows are retried.
        cursors.insert(session_id.clone(), Cursor::default());
        let mut usage = HashMap::new();
        let seqs = Mutex::new(HashMap::new());
        poll_db(&conn, &share, &mut cursors, &mut usage, &seqs, &sender);

        let cursor = cursors[&session_id];
        assert_eq!(cursor.message, 0);
        assert_eq!(cursor.part, 0);
    }

    #[test]
    fn parse_daemon_pid_rejects_zero_one_and_overflow() {
        assert_eq!(parse_daemon_pid("0"), None);
        assert_eq!(parse_daemon_pid("1"), None);
        assert_eq!(parse_daemon_pid("-1"), None);
        assert_eq!(parse_daemon_pid("not-a-pid"), None);
        assert_eq!(parse_daemon_pid(""), None);
        assert_eq!(parse_daemon_pid(&(i32::MAX as u64 + 1).to_string()), None);
        assert_eq!(parse_daemon_pid(" 4242\n"), Some(4242));
    }

    #[test]
    fn register_run_cancel_cancels_superseded_run_and_preserves_newer_guard() {
        let cancels: CancelMap = Default::default();
        let (sender, _rx) = mpsc::channel(4);
        let seqs: Arc<Mutex<HashMap<String, u64>>> = Default::default();

        let tok1 = CancellationToken::new();
        let run1 = register_run_cancel(&cancels, "ses_dup", tok1.clone());
        let guard1 = RunGuard {
            cancels: cancels.clone(),
            sender: sender.clone(),
            seqs: seqs.clone(),
            session_id: "ses_dup".into(),
            run_id: run1,
            settled: std::sync::atomic::AtomicBool::new(true),
        };

        let tok2 = CancellationToken::new();
        let run2 = register_run_cancel(&cancels, "ses_dup", tok2.clone());
        let guard2 = RunGuard {
            cancels: cancels.clone(),
            sender,
            seqs,
            session_id: "ses_dup".into(),
            run_id: run2,
            settled: std::sync::atomic::AtomicBool::new(true),
        };

        assert!(tok1.is_cancelled(), "superseded run must be cancelled");
        assert!(!tok2.is_cancelled());

        // Old guard finishing late must not evict the newer run's cancel handle.
        drop(guard1);
        assert!(
            cancels.lock().unwrap().contains_key("ses_dup"),
            "old guard must not remove newer run cancel token"
        );
        drop(guard2);
        assert!(!cancels.lock().unwrap().contains_key("ses_dup"));
    }

    #[test]
    fn poll_db_clears_state_when_session_scope_has_no_shared_ids() {
        let db = Connection::open_in_memory().unwrap();
        let share = ShareState {
            scope: "session".into(),
            shared: HashSet::new(),
            mtime: None,
        };
        let mut cursors = HashMap::from([("ses_old".into(), Cursor::default())]);
        let mut usage = HashMap::from([("ses_old".into(), UsageTotals::default())]);
        let seqs = Mutex::new(HashMap::from([("ses_old".into(), 3u64)]));
        let (sender, _rx) = mpsc::channel(1);
        poll_db(&db, &share, &mut cursors, &mut usage, &seqs, &sender);
        assert!(cursors.is_empty());
        assert!(usage.is_empty());
        assert!(seqs.lock().unwrap().is_empty());
    }

    fn test_paths(root: &Path) -> Paths {
        Paths {
            home: root.join("home"),
            config_dir: root.join("config"),
            data_dir: root.join("data"),
            state_dir: root.join("state"),
            cache_dir: root.join("cache"),
            bin_dir: root.join("bin"),
            project_root: root.join("project"),
        }
    }

    #[test]
    fn read_share_fails_closed_on_corrupt_unknown_or_symlinked_file() {
        let dir = tempfile::tempdir().unwrap();
        let paths = test_paths(dir.path());
        std::fs::create_dir_all(&paths.state_dir).unwrap();

        // Missing file preserves default machine scope.
        assert_eq!(read_share(&paths).scope, "machine");

        let relay_json = paths.state_dir.join("relay.json");
        std::fs::write(&relay_json, "{not valid json").unwrap();
        let share = read_share(&paths);
        assert_eq!(share.scope, "session");
        assert!(share.shared.is_empty());

        std::fs::write(&relay_json, r#"{"scope":"everything","shared":["ses_1"]}"#).unwrap();
        let share = read_share(&paths);
        assert_eq!(share.scope, "session");
        assert!(share.shared.is_empty());

        std::fs::write(&relay_json, r#"{"scope":"session","shared":["ses_1"]}"#).unwrap();
        let share = read_share(&paths);
        assert_eq!(share.scope, "session");
        assert!(share.shared.contains("ses_1"));

        #[cfg(unix)]
        {
            let target = dir.path().join("target.json");
            std::fs::write(&target, r#"{"scope":"machine"}"#).unwrap();
            std::fs::remove_file(&relay_json).unwrap();
            std::os::unix::fs::symlink(&target, &relay_json).unwrap();
            let share = read_share(&paths);
            assert_eq!(share.scope, "session");
            assert!(share.shared.is_empty());
        }
    }

    #[cfg(unix)]
    #[test]
    fn stop_ignores_symlinked_pid_file_and_unlinks_it() {
        let dir = tempfile::tempdir().unwrap();
        let paths = test_paths(dir.path());
        std::fs::create_dir_all(&paths.state_dir).unwrap();
        let outside = dir.path().join("outside.pid");
        std::fs::write(&outside, "99999999").unwrap();
        let pid_path = paths.state_dir.join("relay.pid");
        std::os::unix::fs::symlink(&outside, &pid_path).unwrap();

        stop(&paths).unwrap();
        assert!(!pid_path.exists());
        assert!(outside.exists());
    }

    #[test]
    fn load_prompt_config_respects_project_root_and_fails_closed_on_error() {
        let dir = tempfile::tempdir().unwrap();
        let mut paths = test_paths(dir.path());
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        std::fs::create_dir_all(&paths.project_root).unwrap();
        let other_project = dir.path().join("other_project");
        std::fs::create_dir_all(&other_project).unwrap();
        std::fs::write(other_project.join("freedas.json"), "{invalid json").unwrap();

        assert!(load_prompt_config(&paths, &other_project, false).is_err());
        let (loaded_paths, _) = load_prompt_config(&paths, &other_project, true).unwrap();
        assert_eq!(loaded_paths.project_root, other_project);

        paths.project_root = other_project.clone();
        std::fs::write(paths.config_dir.join("freedas.json"), "{broken global").unwrap();
        assert!(load_prompt_config(&paths, &other_project, true).is_err());
    }

    #[test]
    fn relay_approver_unblocks_immediately_on_cancel_and_drain() {
        let (tx, mut rx) = mpsc::channel(8);
        let approvals = Arc::new(ApprovalState::default());

        // 1. Direct run cancellation unblocks a parked ask immediately.
        let cancel = CancellationToken::new();
        let approver = Arc::new(RelayApprover {
            session_id: "ses_cancel".into(),
            sender: tx.clone(),
            approvals: approvals.clone(),
            cancel: cancel.clone(),
        });
        let handle = std::thread::spawn(move || approver.ask("bash", "echo hi"));
        let frame = rx.blocking_recv().expect("permission frame");
        assert!(matches!(frame, RelayFrame::Permission { .. }));
        assert_eq!(approvals.answers.lock().unwrap().len(), 1);

        let started = std::time::Instant::now();
        cancel.cancel();
        let reply = handle.join().expect("approver thread");
        assert_eq!(reply, PermissionReply::Reject);
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "cancel took too long: {:?}",
            started.elapsed()
        );
        assert!(approvals.answers.lock().unwrap().is_empty());

        // 2. Session-scoped abort drains only that session; cancel_all_and_drain drains the rest.
        let cancels: CancelMap = Default::default();
        let tok_a = CancellationToken::new();
        let tok_b = CancellationToken::new();
        register_run_cancel(&cancels, "ses_a", tok_a.clone());
        register_run_cancel(&cancels, "ses_b", tok_b.clone());

        let app_a = Arc::new(RelayApprover {
            session_id: "ses_a".into(),
            sender: tx.clone(),
            approvals: approvals.clone(),
            cancel: tok_a.clone(),
        });
        let app_b = Arc::new(RelayApprover {
            session_id: "ses_b".into(),
            sender: tx,
            approvals: approvals.clone(),
            cancel: tok_b.clone(),
        });
        let h_a = std::thread::spawn(move || app_a.ask("edit", "a.rs"));
        let h_b = std::thread::spawn(move || app_b.ask("edit", "b.rs"));
        let _ = rx.blocking_recv().expect("perm frame 1");
        let _ = rx.blocking_recv().expect("perm frame 2");
        assert_eq!(approvals.answers.lock().unwrap().len(), 2);

        let started_a = std::time::Instant::now();
        abort_session(&cancels, &approvals, "ses_a");
        assert_eq!(h_a.join().unwrap(), PermissionReply::Reject);
        assert!(started_a.elapsed() < Duration::from_secs(2));
        assert!(tok_a.is_cancelled());
        assert!(!tok_b.is_cancelled());
        assert_eq!(approvals.answers.lock().unwrap().len(), 1);

        let started_b = std::time::Instant::now();
        cancel_all_and_drain(&cancels, &approvals);
        assert_eq!(h_b.join().unwrap(), PermissionReply::Reject);
        assert!(started_b.elapsed() < Duration::from_secs(2));
        assert!(tok_b.is_cancelled());
        assert!(cancels.lock().unwrap().is_empty());
        assert!(approvals.answers.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn pump_abort_and_exit_unblock_parked_approvals() {
        use futures::{SinkExt, StreamExt};
        use tokio_tungstenite::tungstenite::Message;

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (abort_tx, abort_rx) = tokio::sync::oneshot::channel::<()>();

        let server = tokio::spawn(async move {
            let (tcp, _) = listener.accept().await.unwrap();
            let mut ws = tokio_tungstenite::accept_async(tcp).await.unwrap();
            let _hello = ws.next().await;
            let _ = abort_rx.await;
            let frame = RelayFrame::Abort {
                session_id: "ses_one".into(),
            };
            let _ = ws.send(Message::Text(frame.to_json().into())).await;
            // Keep socket open until client closes on shutdown.
            while ws.next().await.is_some() {}
        });

        let dir = tempfile::tempdir().unwrap();
        let paths = test_paths(dir.path());
        std::fs::create_dir_all(&paths.state_dir).unwrap();
        let conn = connect_scoped(
            &format!("ws://{addr}/ws"),
            "tok",
            "01AN4Z07BY79KA1307SR9X4MV3",
            "machine",
        )
        .await
        .unwrap();

        let sender = conn.sender();
        let shutdown = CancellationToken::new();
        let mut state = DaemonState::default();

        let tok_one = CancellationToken::new();
        let tok_two = CancellationToken::new();
        register_run_cancel(&state.cancels, "ses_one", tok_one.clone());
        register_run_cancel(&state.cancels, "ses_two", tok_two.clone());

        let app_one = Arc::new(RelayApprover {
            session_id: "ses_one".into(),
            sender: sender.clone(),
            approvals: state.approvals.clone(),
            cancel: tok_one.clone(),
        });
        let app_two = Arc::new(RelayApprover {
            session_id: "ses_two".into(),
            sender,
            approvals: state.approvals.clone(),
            cancel: tok_two.clone(),
        });
        let h_one = tokio::task::spawn_blocking(move || app_one.ask("bash", "sleep 1"));
        let h_two = tokio::task::spawn_blocking(move || app_two.ask("bash", "sleep 2"));

        let share = ShareState {
            scope: "machine".into(),
            shared: HashSet::new(),
            mtime: None,
        };
        let shutdown_pump = shutdown.clone();
        let pump_handle = tokio::spawn(async move {
            let res = pump(conn, &paths, &share, &shutdown_pump, &mut state).await;
            (res, state)
        });

        // Wait until both asks are registered in approvals before sending Abort.
        tokio::time::sleep(Duration::from_millis(50)).await;
        let _ = abort_tx.send(());

        let reply_one = tokio::time::timeout(Duration::from_secs(2), h_one)
            .await
            .expect("abort must unblock ses_one promptly")
            .unwrap();
        assert_eq!(reply_one, PermissionReply::Reject);
        assert!(tok_one.is_cancelled());
        assert!(!tok_two.is_cancelled());

        shutdown.cancel();
        let reply_two = tokio::time::timeout(Duration::from_secs(2), h_two)
            .await
            .expect("pump exit must unblock ses_two promptly")
            .unwrap();
        assert_eq!(reply_two, PermissionReply::Reject);
        assert!(tok_two.is_cancelled());

        let (pump_res, final_state) = pump_handle.await.unwrap();
        assert!(pump_res.is_ok());
        assert!(final_state.cancels.lock().unwrap().is_empty());
        assert!(final_state.approvals.answers.lock().unwrap().is_empty());
        server.abort();
    }

    #[cfg(unix)]
    #[test]
    fn stop_refuses_to_signal_non_freedas_pid_and_cleans_files() {
        struct KillGuard(Option<std::process::Child>);
        impl Drop for KillGuard {
            fn drop(&mut self) {
                if let Some(mut c) = self.0.take() {
                    let _ = c.kill();
                    let _ = c.wait();
                }
            }
        }

        let dir = tempfile::tempdir().unwrap();
        let paths = test_paths(dir.path());
        std::fs::create_dir_all(&paths.state_dir).unwrap();

        let child = std::process::Command::new("sleep")
            .arg("30")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let pid = child.id();
        let mut guard = KillGuard(Some(child));

        assert!(!pid_is_freedas(pid));
        let pid_path = paths.state_dir.join("relay.pid");
        let relay_json = paths.state_dir.join("relay.json");
        std::fs::write(&pid_path, pid.to_string()).unwrap();
        std::fs::write(&relay_json, r#"{"scope":"machine"}"#).unwrap();

        stop(&paths).unwrap();
        assert!(!pid_path.exists());
        assert!(!relay_json.exists());
        assert!(
            guard.0.as_mut().unwrap().try_wait().unwrap().is_none(),
            "stop must not signal a non-freedas pid"
        );
    }
}
