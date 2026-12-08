//! Official Google Antigravity CLI (`agy acp`) integration.
//!
//! To remain strictly within Google Antigravity's Terms of Service:
//! - `freedas` NEVER reads, copies, caches, refreshes, or proxies raw Google
//!   OAuth tokens from `~/.gemini/antigravity-cli`.
//! - `freedas` NEVER embeds or spoofs Antigravity OAuth client credentials or
//!   calls `cloudcode-pa.googleapis.com` directly.
//! - Authentication and session execution always delegate to the user's
//!   unmodified official `agy` binary (`agy acp --login` / `agy acp --stdio`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use async_trait::async_trait;
use freedas_catalog::ModelInfo;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};

use crate::oauth::{LoginHost, LoginResult};
use crate::{BoxStream, ChatRequest, Provider, ProviderError};

/// Canonical provider identifier used across CLI, TUI, catalog, and server.
pub const PROVIDER_ID: &str = "antigravity";

/// Non-secret opt-in marker persisted in `credentials.json` after linking
/// official `agy acp`. Never transmitted over HTTP as an API key.
pub const ACP_LINK_SENTINEL: &str = "acp:agy";

const MAX_ACP_LINE_BYTES: usize = 8 * 1024 * 1024;
const MAX_STDERR_BYTES: usize = 8 * 1024;
const ACP_PROBE_TIMEOUT: Duration = Duration::from_secs(15);
const ACP_AUTH_TIMEOUT: Duration = Duration::from_secs(180);
const PROCESS_REAP_TIMEOUT: Duration = Duration::from_millis(200);

#[cfg(unix)]
unsafe extern "C" {
    fn killpg(pgrp: i32, sig: i32) -> i32;
}

fn kill_process_group_now(pid: u32) {
    #[cfg(unix)]
    if let Ok(pgid) = i32::try_from(pid)
        && pgid > 0
    {
        // Direct killpg syscall: no /bin/kill dependency; ESRCH is harmless.
        unsafe { killpg(pgid, 9) };
    }
    #[cfg(not(unix))]
    let _ = pid;
}

fn configure_process_group(cmd: &mut Command) {
    cmd.kill_on_drop(true);
    #[cfg(unix)]
    cmd.process_group(0);
}

/// ETXTBSY: the executable is still open for write. Fresh scripts and a
/// binary that was just replaced both hit this. A short retry is enough.
async fn spawn_retrying_text_busy(cmd: &mut Command) -> Result<Child, std::io::Error> {
    const ATTEMPTS: u32 = 8;
    let mut last = None;
    for attempt in 0..ATTEMPTS {
        match cmd.spawn() {
            Ok(child) => return Ok(child),
            Err(err)
                if err.kind() == std::io::ErrorKind::ExecutableFileBusy
                    && attempt + 1 < ATTEMPTS =>
            {
                last = Some(err);
                tokio::time::sleep(Duration::from_millis(40 * u64::from(attempt + 1))).await;
            }
            Err(err) => return Err(err),
        }
    }
    Err(last.expect("text-file-busy error was recorded"))
}

fn reap_child_bounded(child: &mut Child, timeout: Duration) {
    let deadline = std::time::Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(_)) | Err(_) => return,
            Ok(None) if std::time::Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(2));
            }
            Ok(None) => return,
        }
    }
}

/// RAII guard for an `agy` subprocess, its Unix process group, and stderr task.
///
/// On drop (early `?` return, timeout, error, or cancelled future), aborts any
/// registered `stderr_task`, sends `SIGKILL` to the process group on Unix,
/// calls `start_kill()`, and boundedly reaps the immediate child.
struct ChildGroupGuard {
    child: Option<Child>,
    pgid: Option<u32>,
    stderr_task: Option<tokio::task::AbortHandle>,
}

impl ChildGroupGuard {
    fn new(child: Child) -> Self {
        let pgid = child.id();
        Self {
            child: Some(child),
            pgid,
            stderr_task: None,
        }
    }

    fn child_mut(&mut self) -> Option<&mut Child> {
        self.child.as_mut()
    }

    fn set_stderr_task(&mut self, handle: tokio::task::AbortHandle) {
        self.stderr_task = Some(handle);
    }

    fn abort_stderr_task(&mut self) {
        if let Some(handle) = self.stderr_task.take() {
            handle.abort();
        }
    }

    fn disarm_child_only(&mut self) {
        self.child = None;
    }

    fn disarm(&mut self) {
        self.stderr_task = None;
        self.pgid = None;
        self.child = None;
    }

    fn kill_group_now(&mut self) {
        if let Some(pgid) = self.pgid.take() {
            kill_process_group_now(pgid);
        }
    }

    async fn shutdown_process(&mut self, grace: Duration) {
        if let Some(child) = self.child.as_mut() {
            let reaped = if grace.is_zero() {
                false
            } else {
                matches!(tokio::time::timeout(grace, child.wait()).await, Ok(Ok(_)))
            };
            if let Some(pgid) = self.pgid.take() {
                kill_process_group_now(pgid);
            }
            if !reaped {
                let _ = child.kill().await;
            }
            self.child = None;
        } else {
            self.kill_group_now();
        }
    }

    fn kill_and_reap_now(&mut self) {
        self.abort_stderr_task();
        self.kill_group_now();
        if let Some(mut child) = self.child.take() {
            let _ = child.start_kill();
            reap_child_bounded(&mut child, PROCESS_REAP_TIMEOUT);
        }
    }
}

impl Drop for ChildGroupGuard {
    fn drop(&mut self) {
        self.kill_and_reap_now();
    }
}

async fn drain_stderr_bounded(task: Option<tokio::task::JoinHandle<String>>) -> Option<String> {
    match task {
        Some(t) => tokio::time::timeout(Duration::from_millis(500), t)
            .await
            .ok()
            .and_then(Result::ok),
        None => Some(String::new()),
    }
}

/// True when `value` is the non-secret Antigravity ACP link sentinel.
pub fn is_linked_sentinel(value: &str) -> bool {
    value.trim() == ACP_LINK_SENTINEL
}

/// True when `creds` contains an active Antigravity ACP link sentinel.
pub fn is_linked_in_map(creds: &BTreeMap<String, String>) -> bool {
    creds
        .get(PROVIDER_ID)
        .is_some_and(|v| is_linked_sentinel(v))
}

/// Persist the non-secret `acp:agy` link marker for `antigravity`.
pub fn mark_linked(data_dir: &Path) -> std::io::Result<()> {
    // Clean any accidental legacy `antigravity` grant in oauth.json without
    // creating an empty oauth.json file when none exists.
    if let Ok(map) = crate::oauth::load_oauth(data_dir)
        && map.contains_key(PROVIDER_ID)
    {
        let _ = crate::oauth::remove_oauth(data_dir, PROVIDER_ID);
    }
    crate::credentials::store(data_dir, PROVIDER_ID, ACP_LINK_SENTINEL)
}

/// True when `data_dir/credentials.json` contains an active Antigravity ACP link.
pub fn is_linked(data_dir: &Path) -> bool {
    crate::credentials::load(data_dir)
        .map(|m| is_linked_in_map(&m))
        .unwrap_or(false)
}

fn validate_agy_candidate(path: &Path) -> Result<PathBuf, String> {
    let meta =
        std::fs::metadata(path).map_err(|e| format!("cannot inspect `{}`: {e}", path.display()))?;
    if !meta.is_file() {
        return Err(format!("`{}` is not an executable file", path.display()));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = meta.permissions().mode();
        if mode & 0o111 == 0 {
            return Err(format!("`{}` is not executable", path.display()));
        }
        if mode & 0o002 != 0 {
            return Err(format!(
                "refusing world-writable `agy` executable `{}`",
                path.display()
            ));
        }
    }
    Ok(path.canonicalize().unwrap_or_else(|_| path.to_path_buf()))
}

/// Locate the unmodified official `agy` binary safely.
///
/// Honors `FREEDAS_AGY_BIN` when explicitly set, then searches `PATH` and standard
/// user install locations (`~/.local/bin/agy`, Homebrew). Refuses world-writable
/// executables.
pub fn resolve_agy_binary() -> Result<PathBuf, String> {
    if let Ok(explicit) = std::env::var("FREEDAS_AGY_BIN") {
        let trimmed = explicit.trim();
        if !trimmed.is_empty() {
            return validate_agy_candidate(Path::new(trimmed));
        }
    }

    let bin_name = if cfg!(windows) { "agy.exe" } else { "agy" };
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let cand = dir.join(bin_name);
            if cand.exists() {
                return validate_agy_candidate(&cand);
            }
        }
    }

    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        let local = home.join(".local/bin").join(bin_name);
        if local.exists() {
            return validate_agy_candidate(&local);
        }
    }

    for sys in ["/opt/homebrew/bin/agy", "/usr/local/bin/agy"] {
        let cand = Path::new(sys);
        if cand.exists() {
            return validate_agy_candidate(cand);
        }
    }

    Err(
        "official Antigravity CLI (`agy`) not found in PATH or ~/.local/bin/agy; install Google Antigravity CLI and run `agy acp --login`"
            .to_string(),
    )
}

/// Read one newline-delimited JSON-RPC frame up to `MAX_ACP_LINE_BYTES`.
pub async fn read_acp_line<R: AsyncBufReadExt + Unpin>(
    reader: &mut R,
) -> std::io::Result<Option<String>> {
    let mut buf = Vec::with_capacity(512);
    loop {
        let available = reader.fill_buf().await?;
        if available.is_empty() {
            if buf.is_empty() {
                return Ok(None);
            }
            break;
        }
        if let Some(pos) = available.iter().position(|&b| b == b'\n') {
            if buf.len() + pos + 1 > MAX_ACP_LINE_BYTES {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "ACP JSON-RPC frame exceeded 8 MiB limit",
                ));
            }
            buf.extend_from_slice(&available[..=pos]);
            reader.consume(pos + 1);
            break;
        }
        if buf.len() + available.len() > MAX_ACP_LINE_BYTES {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "ACP JSON-RPC frame exceeded 8 MiB limit",
            ));
        }
        let len = available.len();
        buf.extend_from_slice(available);
        reader.consume(len);
    }
    let line = String::from_utf8(buf).map_err(|e| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("invalid UTF-8: {e}"),
        )
    })?;
    Ok(Some(line))
}

fn spawn_capped_drain<R: AsyncRead + Unpin + Send + 'static>(
    mut stream: R,
) -> tokio::task::JoinHandle<String> {
    tokio::spawn(async move {
        let mut buf = Vec::with_capacity(1024);
        let mut chunk = [0u8; 1024];
        loop {
            match stream.read(&mut chunk).await {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if buf.len() + n <= MAX_STDERR_BYTES {
                        buf.extend_from_slice(&chunk[..n]);
                    } else if buf.len() < MAX_STDERR_BYTES {
                        let rem = MAX_STDERR_BYTES - buf.len();
                        buf.extend_from_slice(&chunk[..rem]);
                    }
                }
            }
        }
        String::from_utf8_lossy(&buf).trim().to_string()
    })
}

struct AcpProbeConn {
    guard: ChildGroupGuard,
    stdin: Option<ChildStdin>,
    stdout: BufReader<ChildStdout>,
    stderr_task: Option<tokio::task::JoinHandle<String>>,
}

impl AcpProbeConn {
    async fn spawn(bin: &Path) -> Result<Self, String> {
        let mut cmd = Command::new(bin);
        cmd.args(["acp", "--stdio"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        configure_process_group(&mut cmd);
        let child = spawn_retrying_text_busy(&mut cmd)
            .await
            .map_err(|e| format!("failed to launch `{}` acp --stdio: {e}", bin.display()))?;
        let mut guard = ChildGroupGuard::new(child);
        let stdin = guard
            .child_mut()
            .and_then(|c| c.stdin.take())
            .ok_or_else(|| "agy acp missing stdin".to_string())?;
        let stdout = BufReader::new(
            guard
                .child_mut()
                .and_then(|c| c.stdout.take())
                .ok_or_else(|| "agy acp missing stdout".to_string())?,
        );
        let stderr_task = guard
            .child_mut()
            .and_then(|c| c.stderr.take())
            .map(spawn_capped_drain)
            .unwrap_or_else(|| tokio::spawn(async { String::new() }));
        guard.set_stderr_task(stderr_task.abort_handle());
        Ok(Self {
            guard,
            stdin: Some(stdin),
            stdout,
            stderr_task: Some(stderr_task),
        })
    }

    async fn rpc(
        &mut self,
        id: u64,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, String> {
        let payload = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        });
        let mut encoded = serde_json::to_string(&payload).map_err(|e| e.to_string())?;
        encoded.push('\n');
        let stdin = self
            .stdin
            .as_mut()
            .ok_or_else(|| "agy acp stdin closed".to_string())?;
        stdin
            .write_all(encoded.as_bytes())
            .await
            .map_err(|e| format!("failed writing {method} to agy acp: {e}"))?;
        stdin
            .flush()
            .await
            .map_err(|e| format!("failed flushing {method} to agy acp: {e}"))?;

        tokio::time::timeout(timeout, async {
            while let Some(line) = read_acp_line(&mut self.stdout)
                .await
                .map_err(|e| format!("failed reading {method} response: {e}"))?
            {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let Ok(val) = serde_json::from_str::<Value>(trimmed) else {
                    continue;
                };
                if val.get("id").and_then(Value::as_u64) == Some(id)
                    && (val.get("result").is_some() || val.get("error").is_some())
                {
                    return Ok(val);
                }
            }
            Err(format!("agy acp closed stdout before replying to {method}"))
        })
        .await
        .map_err(|_| format!("timed out waiting for agy acp response to {method}"))?
    }

    async fn initialize(&mut self) -> Result<Value, String> {
        let resp = self
            .rpc(
                1,
                "initialize",
                json!({
                    "protocolVersion": 1,
                    "clientInfo": {
                        "name": "freedas",
                        "version": env!("CARGO_PKG_VERSION"),
                    },
                    "clientCapabilities": {},
                }),
                ACP_PROBE_TIMEOUT,
            )
            .await?;
        if let Some(err) = resp.get("error") {
            let msg = err
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("initialize failed");
            return Err(format!("agy acp initialize error: {msg}"));
        }
        let result = resp.get("result").cloned().unwrap_or(Value::Null);
        let custom_bin = std::env::var_os("FREEDAS_AGY_BIN").is_some_and(|v| !v.is_empty());
        if !custom_bin {
            let name = result
                .get("agentInfo")
                .and_then(|a| a.get("name"))
                .and_then(Value::as_str)
                .unwrap_or("");
            if !name.to_ascii_lowercase().contains("antigravity") {
                return Err(format!(
                    "unexpected ACP server `{name}`; expected official Antigravity ACP Server"
                ));
            }
        }
        Ok(result)
    }

    async fn finish(mut self) -> String {
        drop(self.stdin.take());
        self.guard.shutdown_process(Duration::from_secs(2)).await;
        let stderr = drain_stderr_bounded(self.stderr_task.take())
            .await
            .unwrap_or_default();
        self.guard.abort_stderr_task();
        self.guard.disarm();
        stderr
    }
}

async fn probe_session_list(bin: &Path) -> Result<(), (i64, String)> {
    let mut conn = AcpProbeConn::spawn(bin).await.map_err(|e| (-1, e))?;
    if let Err(e) = conn.initialize().await {
        let _ = conn.finish().await;
        return Err((-1, e));
    }
    let resp = match conn
        .rpc(2, "session/list", json!({}), ACP_PROBE_TIMEOUT)
        .await
    {
        Ok(r) => r,
        Err(e) => {
            let stderr = conn.finish().await;
            let suffix = if stderr.is_empty() {
                String::new()
            } else {
                format!(" ({stderr})")
            };
            return Err((-1, format!("{e}{suffix}")));
        }
    };
    let _ = conn.finish().await;
    if let Some(err) = resp.get("error") {
        let code = err.get("code").and_then(Value::as_i64).unwrap_or(-32000);
        let msg = err
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("authentication required")
            .to_string();
        return Err((code, msg));
    }
    Ok(())
}

async fn authenticate_browser_rpc(bin: &Path) -> Result<(), String> {
    let mut conn = AcpProbeConn::spawn(bin).await?;
    if let Err(err) = conn.initialize().await {
        let _ = conn.finish().await;
        return Err(err);
    }
    let resp = conn
        .rpc(
            2,
            "authenticate",
            json!({ "methodId": "oauth-personal" }),
            ACP_AUTH_TIMEOUT,
        )
        .await;
    let _ = conn.finish().await;
    let resp = resp?;
    if let Some(err) = resp.get("error") {
        let msg = err
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("Antigravity OAuth sign-in failed");
        return Err(msg.to_string());
    }
    Ok(())
}

fn extract_https_url(text: &str) -> Option<String> {
    for tok in text.split_whitespace() {
        let clean = tok.trim_matches(|c: char| matches!(c, '"' | '\'' | '<' | '>' | ',' | ')'));
        if clean.starts_with("https://") {
            return Some(clean.to_string());
        }
    }
    None
}

async fn finish_login_status(
    guard: &mut ChildGroupGuard,
    stderr_task: Option<tokio::task::JoinHandle<String>>,
    status: std::process::ExitStatus,
    captured: &str,
) -> Result<(), String> {
    guard.disarm_child_only();
    let stderr_opt = drain_stderr_bounded(stderr_task).await;
    if status.success() {
        if stderr_opt.is_some() {
            guard.disarm();
        } else {
            // Reap any leaked grandchild still holding stderr past EOF.
            guard.kill_and_reap_now();
        }
        return Ok(());
    }
    guard.kill_and_reap_now();
    let stderr = stderr_opt.unwrap_or_default();
    let detail = if !stderr.is_empty() {
        stderr
    } else {
        captured.trim().to_string()
    };
    Err(if detail.is_empty() {
        format!("agy acp --login exited with status {status}")
    } else {
        format!("agy acp --login failed: {detail}")
    })
}

async fn login_via_terminal_subprocess(bin: &Path, host: &mut LoginHost<'_>) -> Result<(), String> {
    login_via_terminal_subprocess_with_timeout(bin, host, ACP_AUTH_TIMEOUT, Duration::from_secs(5))
        .await
}

async fn login_via_terminal_subprocess_with_timeout(
    bin: &Path,
    host: &mut LoginHost<'_>,
    auth_timeout: Duration,
    eof_wait_timeout: Duration,
) -> Result<(), String> {
    let mut cmd = Command::new(bin);
    cmd.args(["acp", "--login"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    configure_process_group(&mut cmd);
    let child = spawn_retrying_text_busy(&mut cmd)
        .await
        .map_err(|e| format!("failed to launch `{}` acp --login: {e}", bin.display()))?;
    let mut guard = ChildGroupGuard::new(child);
    let mut stdin = guard
        .child_mut()
        .and_then(|c| c.stdin.take())
        .ok_or_else(|| "agy acp --login missing stdin".to_string())?;
    let mut stdout = guard
        .child_mut()
        .and_then(|c| c.stdout.take())
        .ok_or_else(|| "agy acp --login missing stdout".to_string())?;
    let stderr_task = guard
        .child_mut()
        .and_then(|c| c.stderr.take())
        .map(spawn_capped_drain)
        .unwrap_or_else(|| tokio::spawn(async { String::new() }));
    guard.set_stderr_task(stderr_task.abort_handle());
    let mut stderr_task = Some(stderr_task);

    let mut captured = String::new();
    let mut sent_url = false;
    let mut prompted_code = false;
    let mut chunk = [0u8; 1024];

    let deadline = tokio::time::Instant::now() + auth_timeout;
    loop {
        let exited = guard
            .child_mut()
            .ok_or_else(|| "agy acp --login child missing".to_string())?
            .try_wait()
            .map_err(|e| e.to_string())?;
        if let Some(status) = exited {
            return finish_login_status(&mut guard, stderr_task.take(), status, &captured).await;
        }

        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            guard.kill_and_reap_now();
            return Err("timed out waiting for `agy acp --login` to complete".into());
        }

        match tokio::time::timeout(
            remaining.min(Duration::from_secs(2)),
            stdout.read(&mut chunk),
        )
        .await
        {
            Ok(Ok(0)) => {
                // stdout closed; wait briefly for exit status
                let wait_res = match guard.child_mut() {
                    Some(child) => tokio::time::timeout(eof_wait_timeout, child.wait()).await,
                    None => return Err("agy acp --login child missing".to_string()),
                };
                let status = wait_res
                    .map_err(|_| "timed out waiting for agy acp --login exit".to_string())?
                    .map_err(|e| e.to_string())?;
                return finish_login_status(&mut guard, stderr_task.take(), status, &captured)
                    .await;
            }
            Ok(Ok(n)) => {
                let s = String::from_utf8_lossy(&chunk[..n]);
                if captured.len() < MAX_STDERR_BYTES * 2 {
                    captured.push_str(&s);
                }
                if !sent_url && let Some(url) = extract_https_url(&captured) {
                    sent_url = true;
                    host.auth(
                        &url,
                        None,
                        Some(
                            "Sign in with Google via official `agy acp --login`, then paste the redirect URL or authorization code below. Zero tokens are stored inside freedas.",
                        ),
                    );
                }
                let lower = captured.to_ascii_lowercase();
                if !prompted_code
                    && (lower.contains("paste the authorization code")
                        || lower.contains("press enter"))
                {
                    prompted_code = true;
                    let answer = host.manual_code()?;
                    let trimmed = answer.trim();
                    if trimmed.is_empty() {
                        guard.kill_and_reap_now();
                        return Err("login cancelled".into());
                    }
                    stdin
                        .write_all(format!("{trimmed}\n").as_bytes())
                        .await
                        .map_err(|e| format!("failed sending auth code to agy acp --login: {e}"))?;
                    stdin.flush().await.map_err(|e| {
                        format!("failed flushing auth code to agy acp --login: {e}")
                    })?;
                    host.progress("Completing Google sign-in inside official `agy`...");
                }
            }
            Ok(Err(e)) => {
                guard.kill_and_reap_now();
                return Err(format!("failed reading `agy acp --login` output: {e}"));
            }
            Err(_) => {
                // Periodic poll tick while `agy acp --login` waits for browser or manual code.
            }
        }
    }
}

/// Authenticate Antigravity strictly through unmodified official `agy acp`.
///
/// 1. If `agy acp --stdio` is already signed in (`session/list` succeeds), verifies
///    readiness immediately without copying any OAuth tokens.
/// 2. Otherwise delegates browser/terminal sign-in to `agy acp --stdio`
///    `authenticate` or `agy acp --login`, then re-verifies `session/list`.
pub async fn login_via_agy_acp(host: &mut LoginHost<'_>) -> Result<LoginResult, String> {
    let bin = resolve_agy_binary()?;
    host.progress("Checking Google Antigravity sign-in via official `agy acp`...");
    match probe_session_list(&bin).await {
        Ok(()) => {
            host.progress(
                "Verified active Antigravity sign-in via `agy acp` (zero tokens copied into freedas).",
            );
            return Ok(LoginResult::ExternalAcp);
        }
        Err((-32000, _)) => {}
        Err((_, msg)) => return Err(msg),
    }

    let is_remote_shell =
        std::env::var_os("SSH_CONNECTION").is_some() || std::env::var_os("SSH_TTY").is_some();
    if host.open_browser && !is_remote_shell {
        host.progress("Launching official `agy acp` Google sign-in...");
        match authenticate_browser_rpc(&bin).await {
            Ok(()) => {
                probe_session_list(&bin)
                    .await
                    .map_err(|(_, m)| format!("Antigravity sign-in verification failed: {m}"))?;
                host.progress(
                    "Linked Antigravity via official `agy acp` (zero tokens stored in freedas).",
                );
                return Ok(LoginResult::ExternalAcp);
            }
            Err(err) if err.to_ascii_lowercase().contains("no browser") => {
                host.progress("Switching to interactive `agy acp --login` flow...");
            }
            Err(err) => return Err(err),
        }
    }

    host.progress("Starting official `agy acp --login` flow...");
    login_via_terminal_subprocess(&bin, host).await?;
    probe_session_list(&bin)
        .await
        .map_err(|(_, m)| format!("Antigravity sign-in verification failed: {m}"))?;
    host.progress("Linked Antigravity via official `agy acp` (zero tokens stored in freedas).");
    Ok(LoginResult::ExternalAcp)
}

/// Discover live Antigravity ACP models via `agy acp --stdio` (`session/new` + `session/close`).
/// Only called on explicit on-demand refresh (`refresh=true` / `freedas models --refresh`),
/// never at CLI/TUI/server startup.
pub async fn discover_models_via_acp(timeout: Duration) -> Result<Vec<ModelInfo>, ProviderError> {
    let bin = resolve_agy_binary().map_err(|message| ProviderError {
        kind: "config".into(),
        status: None,
        message,
        retryable: false,
    })?;
    let mut conn = AcpProbeConn::spawn(&bin)
        .await
        .map_err(|message| ProviderError {
            kind: "process".into(),
            status: None,
            message,
            retryable: false,
        })?;
    if let Err(message) = conn.initialize().await {
        let _ = conn.finish().await;
        return Err(ProviderError {
            kind: "process".into(),
            status: None,
            message,
            retryable: false,
        });
    }
    let cwd = std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .display()
        .to_string();
    let resp = conn
        .rpc(
            2,
            "session/new",
            json!({ "cwd": cwd, "mcpServers": [] }),
            timeout.max(Duration::from_secs(5)),
        )
        .await;
    if let Ok(ref val) = resp
        && let Some(sid) = val
            .get("result")
            .and_then(|r| r.get("sessionId"))
            .and_then(Value::as_str)
    {
        let _ = conn
            .rpc(
                3,
                "session/close",
                json!({ "sessionId": sid }),
                Duration::from_secs(2),
            )
            .await;
    }
    let _ = conn.finish().await;

    let val = resp.map_err(|message| ProviderError {
        kind: "network".into(),
        status: None,
        message,
        retryable: true,
    })?;
    if let Some(err) = val.get("error") {
        let code = err.get("code").and_then(Value::as_i64);
        let msg = err
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("Antigravity ACP error")
            .to_string();
        return Err(ProviderError {
            kind: if code == Some(-32000) {
                "auth".into()
            } else {
                "provider".into()
            },
            status: None,
            message: msg,
            retryable: false,
        });
    }
    let Some(result) = val.get("result") else {
        return Ok(Vec::new());
    };
    Ok(parse_models_from_session_new(result))
}

/// Parse Antigravity ACP `session/new` (`configOptions` + `models.availableModels`) into
/// deduplicated non-auto-routable [`ModelInfo`] rows with supported `thought_level` variants.
pub fn parse_models_from_session_new(result: &Value) -> Vec<ModelInfo> {
    let available = result
        .get("models")
        .and_then(|m| m.get("availableModels"))
        .and_then(Value::as_array);
    let config_options = result.get("configOptions").and_then(Value::as_array);

    let default_thoughts: Vec<String> = config_options
        .and_then(|opts| {
            opts.iter()
                .find(|o| o.get("id").and_then(Value::as_str) == Some("thought_level"))
        })
        .and_then(|o| o.get("options"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    item.get("value")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                })
                .collect()
        })
        .unwrap_or_default();

    let Some(opts) = config_options else {
        return Vec::new();
    };
    let Some(model_opt) = opts
        .iter()
        .find(|o| o.get("id").and_then(Value::as_str) == Some("model"))
        .and_then(|o| o.get("options"))
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for entry in model_opt {
        let Some(base_id) = entry.get("value").and_then(Value::as_str).map(str::trim) else {
            continue;
        };
        if base_id.is_empty() || base_id.contains('/') {
            continue;
        }
        let base_name = entry
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or(base_id)
            .trim();
        let prefix = format!("{base_id}-");
        let matched_models: Vec<ModelInfo> = if let Some(avail) = available {
            let mut found = Vec::new();
            for row in avail {
                let Some(mid) = row.get("modelId").and_then(Value::as_str) else {
                    continue;
                };
                if let Some(suffix) = mid.strip_prefix(&prefix)
                    && matches!(suffix, "low" | "medium" | "high" | "xhigh")
                {
                    found.push(suffix.to_string());
                }
            }
            if found.is_empty() {
                Vec::new()
            } else {
                // Preserve canonical UI progression low -> medium -> high -> xhigh
                let mut ordered = Vec::new();
                for level in ["low", "medium", "high", "xhigh"] {
                    if found.iter().any(|f| f == level) {
                        ordered.push(std::borrow::Cow::Owned(level.to_string()));
                    }
                }
                return_model_entry(base_id, base_name, ordered)
            }
        } else {
            Vec::new()
        };
        if !matched_models.is_empty() {
            out.extend(matched_models);
            continue;
        }
        let fallback_variants = if base_id.contains("orchestrator") {
            Vec::new()
        } else {
            default_thoughts
                .iter()
                .map(|s| std::borrow::Cow::Owned(s.clone()))
                .collect()
        };
        out.extend(return_model_entry(base_id, base_name, fallback_variants));
    }
    out
}

fn return_model_entry(
    base_id: &str,
    base_name: &str,
    variants: Vec<std::borrow::Cow<'static, str>>,
) -> Vec<ModelInfo> {
    let tier = if base_id.contains("opus") || base_id.contains("neon") {
        "frontier"
    } else if base_id.contains("carbon") || base_id.contains("argon") {
        "cheap"
    } else {
        "mid"
    };
    let quality = match tier {
        "frontier" => 0.94,
        "cheap" => 0.85,
        _ => 0.90,
    };
    vec![ModelInfo {
        provider: std::borrow::Cow::Borrowed(PROVIDER_ID),
        id: std::borrow::Cow::Owned(base_id.to_string()),
        name: std::borrow::Cow::Owned(format!("{base_name} (Antigravity ACP)")),
        context: 1_048_576,
        max_output: 65_536,
        cost_input: 0.0,
        cost_output: 0.0,
        cost_cache_read: 0.0,
        cost_cache_write: 0.0,
        tools: true,
        reasoning: !variants.is_empty() || base_id.contains("orchestrator"),
        vision: true,
        quality,
        tier: std::borrow::Cow::Borrowed(tier),
        variants: std::borrow::Cow::Owned(variants),
    }]
}

/// Guard provider returned by `provider_for_auth("antigravity", ...)`.
///
/// Raw HTTP streaming is disabled by policy for Antigravity; interactive turns
/// execute exclusively through `freedas-session`'s unmodified `agy acp --stdio`
/// thin client.
pub struct AntigravityAcpProvider;

#[async_trait]
impl Provider for AntigravityAcpProvider {
    fn id(&self) -> &str {
        PROVIDER_ID
    }

    async fn models(&self) -> Result<Vec<String>, ProviderError> {
        let discovered = discover_models_via_acp(Duration::from_secs(10)).await?;
        Ok(discovered.into_iter().map(|m| m.id.into_owned()).collect())
    }

    async fn stream(
        &self,
        _request: ChatRequest,
        _cancel: tokio_util::sync::CancellationToken,
    ) -> Result<BoxStream, ProviderError> {
        Err(ProviderError {
            kind: "auth_policy".into(),
            status: None,
            message: "Antigravity models execute only via the official `agy acp` thin client inside interactive freedas turns (no raw OAuth token proxying or HTTP calls). Use `provider/google` with GEMINI_API_KEY for direct API requests."
                .into(),
            retryable: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn parses_agy_session_new_models_and_disables_auto_routing() {
        let sample = json!({
            "sessionId": "ses_1",
            "models": {
                "availableModels": [
                    {"modelId": "gemini-4-neon-high", "name": "Gemini 4 Neon (High)"},
                    {"modelId": "gemini-4-neon-xhigh", "name": "Gemini 4 Neon (XHigh)"},
                    {"modelId": "gemini-4-neon-low", "name": "Gemini 4 Neon (Low)"},
                    {"modelId": "claude-opus-5-5-medium", "name": "Claude Opus 5.5 (Medium)"},
                    {"modelId": "claude-opus-5-5-high", "name": "Claude Opus 5.5 (High)"},
                    {"modelId": "gemini-pro-orchestrator", "name": "Orchestrator (Carbon)"}
                ]
            },
            "configOptions": [
                {
                    "id": "model",
                    "options": [
                        {"value": "gemini-4-neon", "name": "Gemini 4 Neon"},
                        {"value": "claude-opus-5-5", "name": "Claude Opus 5.5"},
                        {"value": "gemini-pro-orchestrator", "name": "Orchestrator (Carbon)"}
                    ]
                },
                {
                    "id": "thought_level",
                    "options": [
                        {"value": "low"},
                        {"value": "medium"},
                        {"value": "high"},
                        {"value": "xhigh"}
                    ]
                }
            ]
        });
        let models = parse_models_from_session_new(&sample);
        assert_eq!(models.len(), 3);
        assert!(models.iter().all(|m| !m.routable()));
        assert_eq!(
            models[0]
                .variants
                .iter()
                .map(|v| v.as_ref())
                .collect::<Vec<_>>(),
            vec!["low", "high", "xhigh"]
        );
        assert_eq!(
            models[1]
                .variants
                .iter()
                .map(|v| v.as_ref())
                .collect::<Vec<_>>(),
            vec!["medium", "high"]
        );
        assert!(models[2].variants.is_empty());
    }

    #[test]
    fn refuses_world_writable_agy_binary() {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let dir = std::env::temp_dir().join(format!(
                "freedas-agy-perm-{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            std::fs::create_dir_all(&dir).unwrap();
            let bin = dir.join("agy");
            std::fs::write(&bin, "#!/bin/sh\nexit 0\n").unwrap();
            std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o777)).unwrap();
            let err = validate_agy_candidate(&bin).unwrap_err();
            assert!(err.contains("world-writable"), "{err}");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn link_sentinel_checks_ignore_arbitrary_strings() {
        let mut map = BTreeMap::new();
        assert!(!is_linked_in_map(&map));
        map.insert(
            "antigravity".into(),
            "ya29.raw-token-should-never-work".into(),
        );
        assert!(!is_linked_in_map(&map));
        map.insert("antigravity".into(), ACP_LINK_SENTINEL.into());
        assert!(is_linked_in_map(&map));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn login_via_agy_acp_verifies_authed_and_terminal_login_flows() {
        use std::os::unix::fs::PermissionsExt;
        static AGY_ENV_LOCK: std::sync::LazyLock<tokio::sync::Mutex<()>> =
            std::sync::LazyLock::new(|| tokio::sync::Mutex::new(()));
        let _guard = AGY_ENV_LOCK.lock().await;
        let dir = std::env::temp_dir().join(format!(
            "freedas-agy-mock-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let data_dir = dir.join("data");
        std::fs::create_dir_all(&data_dir).unwrap();
        let state_file = dir.join("authed");
        let mock_bin = dir.join("agy");
        let script = format!(
            r#"#!/usr/bin/env python3
import json, os, sys
state = {state:?}
if sys.argv[1:] == ["acp", "--login"]:
    print("Open this link in a browser to log in with Google:")
    print("  https://accounts.google.com/o/oauth2/auth?client_id=test&state=xyz")
    print("Then paste the authorization code, or the full URL of the page you land on, and press Enter:")
    sys.stdout.flush()
    code = sys.stdin.readline().strip()
    if code == "ok-code":
        with open(state, "w") as f:
            f.write("1")
        sys.exit(0)
    sys.exit(1)
if sys.argv[1:] == ["acp", "--stdio"]:
    for line in sys.stdin:
        msg = json.loads(line)
        m = msg.get("method")
        i = msg.get("id")
        if m == "initialize":
            out = {{"jsonrpc":"2.0","id":i,"result":{{"protocolVersion":1,"agentInfo":{{"name":"Antigravity ACP Server","version":"1.5.21"}}}}}}
        elif m == "session/list":
            if os.path.exists(state):
                out = {{"jsonrpc":"2.0","id":i,"result":{{"sessions":[]}}}}
            else:
                out = {{"jsonrpc":"2.0","id":i,"error":{{"code":-32000,"message":"Authentication required"}}}}
        else:
            out = {{"jsonrpc":"2.0","id":i,"result":{{}}}}
        print(json.dumps(out), flush=True)
"#,
            state = state_file.to_string_lossy()
        );
        {
            let mut file = std::fs::File::create(&mock_bin).unwrap();
            std::io::Write::write_all(&mut file, script.as_bytes()).unwrap();
            file.sync_all().unwrap();
        }
        std::fs::set_permissions(&mock_bin, std::fs::Permissions::from_mode(0o755)).unwrap();

        let prev = std::env::var_os("FREEDAS_AGY_BIN");
        unsafe { std::env::set_var("FREEDAS_AGY_BIN", &mock_bin) };

        let mut seen_urls = Vec::new();
        let mut auth_cb = |url: &str, _l: Option<&str>, _i: Option<&str>| {
            seen_urls.push(url.to_string());
        };
        let mut manual_cb = || Ok("ok-code".to_string());
        let mut host = LoginHost {
            on_auth: Some(&mut auth_cb),
            on_progress: None,
            on_prompt: None,
            on_manual_code: Some(&mut manual_cb),
            open_browser: false,
            data_dir: &data_dir,
        };
        let res = login_via_agy_acp(&mut host).await.unwrap();
        assert!(matches!(res, LoginResult::ExternalAcp));
        assert_eq!(seen_urls.len(), 1);
        assert!(seen_urls[0].starts_with("https://accounts.google.com/"));

        mark_linked(&data_dir).unwrap();
        assert!(is_linked(&data_dir));
        assert!(crate::credentials::api_key_for(&data_dir, "antigravity").is_none());

        match prev {
            Some(v) => unsafe { std::env::set_var("FREEDAS_AGY_BIN", v) },
            None => unsafe { std::env::remove_var("FREEDAS_AGY_BIN") },
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    fn wait_for_pid_file(pid_file: &Path) -> i32 {
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        while std::time::Instant::now() < deadline {
            if let Ok(raw) = std::fs::read_to_string(pid_file)
                && let Ok(pid) = raw.trim().parse::<i32>()
            {
                return pid;
            }
            std::thread::sleep(Duration::from_millis(15));
        }
        panic!("timed out waiting for pid file {}", pid_file.display());
    }

    #[cfg(unix)]
    fn assert_pid_dead(pid: i32) {
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        let probe_alive = || {
            std::process::Command::new("kill")
                .args(["-0", &pid.to_string()])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok_and(|s| s.success())
        };
        while std::time::Instant::now() < deadline {
            if !probe_alive() {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(!probe_alive(), "grandchild pid {pid} leaked");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn acp_probe_and_terminal_login_kill_process_group_on_timeout_error_and_drop() {
        use std::os::unix::fs::PermissionsExt;

        let dir = std::env::temp_dir().join(format!(
            "freedas-agy-pg-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let data_dir = dir.join("data");
        std::fs::create_dir_all(&data_dir).unwrap();
        let pid_file = dir.join("grandchild.pid");
        let mode_file = dir.join("mode");
        let mock_bin = dir.join("agy");
        let script = format!(
            r#"#!/usr/bin/env python3
import json, os, subprocess, sys, time
pid_file = {pid_file:?}
mode_file = {mode_file:?}
def spawn_grandchild():
    # Inherit stderr intentionally so a leaked grandchild would also stall stderr_task.
    p = subprocess.Popen(["sleep", "30"], stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL)
    tmp = pid_file + ".tmp"
    with open(tmp, "w") as f:
        f.write(str(p.pid))
    os.replace(tmp, pid_file)
    return p

mode = open(mode_file).read().strip() if os.path.exists(mode_file) else "probe_hang"
if sys.argv[1:] == ["acp", "--stdio"]:
    spawn_grandchild()
    if mode == "init_hang":
        time.sleep(30)
    for line in sys.stdin:
        msg = json.loads(line)
        m = msg.get("method")
        i = msg.get("id")
        if m == "initialize":
            print(json.dumps({{"jsonrpc":"2.0","id":i,"result":{{"protocolVersion":1,"agentInfo":{{"name":"Antigravity ACP Server","version":"1.5.21"}}}}}}), flush=True)
        else:
            time.sleep(30)
elif sys.argv[1:] == ["acp", "--login"]:
    spawn_grandchild()
    if mode == "login_prompt":
        print("Open https://accounts.google.com/o/oauth2/auth?client_id=test", flush=True)
        print("Then paste the authorization code, and press Enter:", flush=True)
    elif mode == "login_eof_hang":
        print("closing stdout before exit", flush=True)
        sys.stdout.close()
    time.sleep(30)
"#,
            pid_file = pid_file.to_string_lossy(),
            mode_file = mode_file.to_string_lossy(),
        );
        {
            let mut file = std::fs::File::create(&mock_bin).unwrap();
            std::io::Write::write_all(&mut file, script.as_bytes()).unwrap();
            file.sync_all().unwrap();
        }
        std::fs::set_permissions(&mock_bin, std::fs::Permissions::from_mode(0o755)).unwrap();

        // 1. AcpProbeConn::rpc timeout + finish() kills forked grandchild holding stderr.
        std::fs::write(&mode_file, "probe_hang").unwrap();
        let mut conn = AcpProbeConn::spawn(&mock_bin).await.unwrap();
        let _ = wait_for_pid_file(&pid_file);
        conn.initialize().await.unwrap();
        let rpc_err = conn
            .rpc(2, "session/list", json!({}), Duration::from_millis(120))
            .await
            .unwrap_err();
        assert!(rpc_err.contains("timed out"), "{rpc_err}");
        let pid1: i32 = std::fs::read_to_string(&pid_file)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        let _ = conn.finish().await;
        assert_pid_dead(pid1);

        // 2. Dropping authenticate_browser_rpc mid-initialize kills forked grandchild synchronously.
        let _ = std::fs::remove_file(&pid_file);
        std::fs::write(&mode_file, "init_hang").unwrap();
        let mut auth_fut = Box::pin(authenticate_browser_rpc(&mock_bin));
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        while !pid_file.exists() && std::time::Instant::now() < deadline {
            let _ = tokio::time::timeout(Duration::from_millis(20), auth_fut.as_mut()).await;
        }
        let pid2 = wait_for_pid_file(&pid_file);
        drop(auth_fut);
        assert_pid_dead(pid2);

        // 3. login_via_terminal_subprocess deadline timeout kills grandchild.
        let _ = std::fs::remove_file(&pid_file);
        std::fs::write(&mode_file, "login_hang").unwrap();
        let mut host = LoginHost {
            on_auth: None,
            on_progress: None,
            on_prompt: None,
            on_manual_code: None,
            open_browser: false,
            data_dir: &data_dir,
        };
        let err = login_via_terminal_subprocess_with_timeout(
            &mock_bin,
            &mut host,
            Duration::from_millis(150),
            Duration::from_millis(150),
        )
        .await
        .unwrap_err();
        assert!(err.contains("timed out"), "{err}");
        let pid3 = wait_for_pid_file(&pid_file);
        assert_pid_dead(pid3);

        // 4. login_via_terminal_subprocess post-EOF wait timeout kills grandchild.
        let _ = std::fs::remove_file(&pid_file);
        std::fs::write(&mode_file, "login_eof_hang").unwrap();
        let err = login_via_terminal_subprocess_with_timeout(
            &mock_bin,
            &mut host,
            Duration::from_secs(5),
            Duration::from_millis(150),
        )
        .await
        .unwrap_err();
        assert!(err.contains("timed out"), "{err}");
        let pid4 = wait_for_pid_file(&pid_file);
        assert_pid_dead(pid4);

        // 5. login_via_terminal_subprocess manual_code()? error kills grandchild.
        let _ = std::fs::remove_file(&pid_file);
        std::fs::write(&mode_file, "login_prompt").unwrap();
        let mut cancel_cb = || Err("cancelled by user".to_string());
        let mut host_err = LoginHost {
            on_auth: None,
            on_progress: None,
            on_prompt: None,
            on_manual_code: Some(&mut cancel_cb),
            open_browser: false,
            data_dir: &data_dir,
        };
        let err = login_via_terminal_subprocess_with_timeout(
            &mock_bin,
            &mut host_err,
            Duration::from_secs(5),
            Duration::from_secs(1),
        )
        .await
        .unwrap_err();
        assert!(err.contains("cancelled by user"), "{err}");
        let pid5 = wait_for_pid_file(&pid_file);
        assert_pid_dead(pid5);

        // 6. Dropping login_via_terminal_subprocess future mid-flight kills grandchild.
        let _ = std::fs::remove_file(&pid_file);
        std::fs::write(&mode_file, "login_hang").unwrap();
        let mut host_drop = LoginHost {
            on_auth: None,
            on_progress: None,
            on_prompt: None,
            on_manual_code: None,
            open_browser: false,
            data_dir: &data_dir,
        };
        let mut login_fut = Box::pin(login_via_terminal_subprocess_with_timeout(
            &mock_bin,
            &mut host_drop,
            Duration::from_secs(30),
            Duration::from_secs(5),
        ));
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        while !pid_file.exists() && std::time::Instant::now() < deadline {
            let _ = tokio::time::timeout(Duration::from_millis(20), login_fut.as_mut()).await;
        }
        let pid6 = wait_for_pid_file(&pid_file);
        drop(login_fut);
        assert_pid_dead(pid6);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
