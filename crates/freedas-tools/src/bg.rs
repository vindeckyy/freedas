//! Persistent background shell sessions for long-running commands, stdin
//! interaction, and TUI `/ps` / `/stop` management.

use std::collections::{HashMap, VecDeque};
use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;

use freedas_core::{FreedasError, Result};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};
use tokio::process::{Child, ChildStdin};
use tokio::sync::{Mutex as AsyncMutex, Notify};

/// Maximum concurrent live background processes across the process.
const MAX_BG_PROCESSES: usize = 16;
/// Ring buffer cap per background process (256 KiB).
const BG_BUFFER_CAP: usize = 256 * 1024;
/// Default initial yield wait before returning a running background handle.
pub const DEFAULT_YIELD_MS: u64 = 1500;

#[derive(Debug, Clone, serde::Serialize)]
pub struct BackgroundProcessInfo {
    pub id: String,
    pub session_id: String,
    pub command: String,
    pub pid: Option<u32>,
    pub running: bool,
    pub exit_code: Option<i32>,
    pub started_at_ms: i64,
}

#[derive(Debug, Clone)]
pub struct BgPoll {
    pub id: String,
    pub output: String,
    pub running: bool,
    pub exit_code: Option<i32>,
}

struct OutputRing {
    buf: VecDeque<u8>,
    dropped: usize,
}

impl OutputRing {
    fn new() -> Self {
        Self {
            buf: VecDeque::with_capacity(4096),
            dropped: 0,
        }
    }

    fn push(&mut self, data: &[u8]) {
        if data.is_empty() {
            return;
        }
        if data.len() >= BG_BUFFER_CAP {
            let skip = data.len() - BG_BUFFER_CAP;
            self.dropped += self.buf.len() + skip;
            self.buf.clear();
            self.buf.extend(&data[skip..]);
            return;
        }
        let overflow = (self.buf.len() + data.len()).saturating_sub(BG_BUFFER_CAP);
        if overflow > 0 {
            self.buf.drain(..overflow);
            self.dropped += overflow;
        }
        self.buf.extend(data);
    }

    fn drain_text(&mut self) -> String {
        let mut out = String::new();
        if self.dropped > 0 {
            let _ = writeln!(out, "[... {} bytes truncated ...]", self.dropped);
            self.dropped = 0;
        }
        let slice = self.buf.make_contiguous();
        out.push_str(&String::from_utf8_lossy(slice));
        self.buf.clear();
        out
    }
}

struct BgEntry {
    id: String,
    session_id: String,
    command: String,
    pid: Option<u32>,
    started_at_ms: i64,
    child: Arc<AsyncMutex<Child>>,
    stdin: Arc<AsyncMutex<Option<ChildStdin>>>,
    output: Arc<Mutex<OutputRing>>,
    open_pipes: Arc<AtomicU8>,
    notify: Arc<Notify>,
    exit_code: Arc<Mutex<Option<i32>>>,
    private_tmp: Option<PathBuf>,
    mount_guard: Mutex<Option<freedas_sandbox::SyntheticMountGuard>>,
}

impl BgEntry {
    fn cleanup_resources(&self) {
        if let Some(tmp) = &self.private_tmp {
            let _ = std::fs::remove_dir_all(tmp);
        }
        if let Ok(mut guard) = self.mount_guard.lock() {
            guard.take();
        }
    }

    fn has_output(&self) -> bool {
        self.output
            .lock()
            .map(|g| !g.buf.is_empty())
            .unwrap_or(false)
    }

    async fn wait_pipes_flush(&self) {
        if self.open_pipes.load(Ordering::Acquire) == 0 {
            return;
        }
        let flush_deadline = tokio::time::Instant::now() + Duration::from_millis(25);
        loop {
            let notified = self.notify.notified();
            if self.open_pipes.load(Ordering::Acquire) == 0 {
                return;
            }
            if tokio::time::timeout_at(flush_deadline, notified)
                .await
                .is_err()
            {
                return;
            }
        }
    }

    async fn wait_until(
        &self,
        deadline: tokio::time::Instant,
        stop_on_output: bool,
    ) -> Option<i32> {
        loop {
            if let Some(code) = self.refresh_exit().await {
                self.wait_pipes_flush().await;
                return Some(code);
            }
            if stop_on_output && self.has_output() {
                return None;
            }
            let now = tokio::time::Instant::now();
            if now >= deadline {
                return None;
            }
            let notified = self.notify.notified();
            // Re-check after registering `notified` so an edge firing before select is not missed.
            if let Some(code) = self.refresh_exit().await {
                self.wait_pipes_flush().await;
                return Some(code);
            }
            if stop_on_output && self.has_output() {
                return None;
            }
            let step = deadline.min(now + Duration::from_millis(25));
            tokio::select! {
                _ = notified => {}
                _ = tokio::time::sleep_until(step) => {}
            }
        }
    }

    async fn refresh_exit(&self) -> Option<i32> {
        if let Ok(guard) = self.exit_code.lock()
            && guard.is_some()
        {
            return *guard;
        }
        let mut child = self.child.lock().await;
        if let Ok(Some(status)) = child.try_wait() {
            let code = status.code().unwrap_or(-1);
            if let Ok(mut guard) = self.exit_code.lock() {
                *guard = Some(code);
            }
            self.cleanup_resources();
            return Some(code);
        }
        None
    }

    fn info(&self) -> BackgroundProcessInfo {
        let exit_code = self.exit_code.lock().ok().and_then(|g| *g);
        BackgroundProcessInfo {
            id: self.id.clone(),
            session_id: self.session_id.clone(),
            command: self.command.clone(),
            pid: self.pid,
            running: exit_code.is_none(),
            exit_code,
            started_at_ms: self.started_at_ms,
        }
    }

    async fn terminate(&self) {
        {
            let mut stdin = self.stdin.lock().await;
            stdin.take();
        }
        let mut child = self.child.lock().await;
        if child.try_wait().ok().flatten().is_none() {
            #[cfg(unix)]
            if let Some(pid) = child.id() {
                unsafe {
                    crate::killpg(pid as i32, 15);
                }
                for _ in 0..12 {
                    if child.try_wait().ok().flatten().is_some() {
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(25)).await;
                }
                if child.try_wait().ok().flatten().is_none() {
                    unsafe {
                        crate::killpg(pid as i32, 9);
                    }
                }
            }
            let _ = child.kill().await;
            let _ = child.wait().await;
        }
        if let Ok(mut guard) = self.exit_code.lock()
            && guard.is_none()
        {
            *guard = Some(-1);
        }
        self.cleanup_resources();
        self.notify.notify_waiters();
    }
}

static NEXT_ID: AtomicU64 = AtomicU64::new(1);
static TABLE: LazyLock<Mutex<HashMap<String, Arc<BgEntry>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

async fn pump_pipe<R: AsyncRead + Unpin>(
    mut reader: R,
    ring: Arc<Mutex<OutputRing>>,
    open_pipes: Arc<AtomicU8>,
    notify: Arc<Notify>,
) {
    let mut chunk = [0u8; 8192];
    while let Ok(n) = reader.read(&mut chunk).await {
        if n == 0 {
            break;
        }
        if let Ok(mut g) = ring.lock() {
            g.push(&chunk[..n]);
        }
        notify.notify_waiters();
    }
    open_pipes.fetch_sub(1, Ordering::AcqRel);
    notify.notify_waiters();
}

const MAX_FINISHED_RETAINED: usize = MAX_BG_PROCESSES;

struct SpawnResourceGuard {
    private_tmp: Option<PathBuf>,
    mount_guard: Option<freedas_sandbox::SyntheticMountGuard>,
}

impl SpawnResourceGuard {
    fn new(
        private_tmp: Option<PathBuf>,
        mount_guard: Option<freedas_sandbox::SyntheticMountGuard>,
    ) -> Self {
        Self {
            private_tmp,
            mount_guard,
        }
    }

    fn take(
        &mut self,
    ) -> (
        Option<PathBuf>,
        Option<freedas_sandbox::SyntheticMountGuard>,
    ) {
        (self.private_tmp.take(), self.mount_guard.take())
    }
}

impl Drop for SpawnResourceGuard {
    fn drop(&mut self) {
        if let Some(tmp) = self.private_tmp.take() {
            let _ = std::fs::remove_dir_all(tmp);
        }
        self.mount_guard.take();
    }
}

/// Spawn a prepared `tokio::process::Command` in background mode, wait up to
/// `yield_ms` for initial output or fast completion, and return a handle if
/// the process is still running.
pub async fn spawn_background(
    session_id: &str,
    command_display: &str,
    mut cmd: tokio::process::Command,
    private_tmp: Option<PathBuf>,
    mount_guard: Option<freedas_sandbox::SyntheticMountGuard>,
    yield_ms: u64,
) -> Result<BgPoll> {
    let mut resources = SpawnResourceGuard::new(private_tmp, mount_guard);
    // Reap completed entries before checking the live process cap.
    reap_finished().await;
    {
        let table = TABLE.lock().expect("bg table");
        let live = table
            .values()
            .filter(|e| e.exit_code.lock().ok().and_then(|g| *g).is_none())
            .count();
        if live >= MAX_BG_PROCESSES {
            return Err(FreedasError::Tool(format!(
                "background process limit reached ({MAX_BG_PROCESSES}); stop one before starting another"
            )));
        }
    }

    cmd.stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = cmd
        .spawn()
        .map_err(|e| FreedasError::Tool(format!("spawn: {e}")))?;
    let pid = child.id();
    let stdin = child.stdin.take();
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let ring = Arc::new(Mutex::new(OutputRing::new()));
    let open_pipes = Arc::new(AtomicU8::new(
        u8::from(stdout.is_some()) + u8::from(stderr.is_some()),
    ));
    let notify = Arc::new(Notify::new());
    if let Some(out) = stdout {
        tokio::spawn(pump_pipe(
            out,
            ring.clone(),
            open_pipes.clone(),
            notify.clone(),
        ));
    }
    if let Some(err) = stderr {
        tokio::spawn(pump_pipe(
            err,
            ring.clone(),
            open_pipes.clone(),
            notify.clone(),
        ));
    }

    let (entry_tmp, entry_mount) = resources.take();
    let id = format!("bg_{}", NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let entry = Arc::new(BgEntry {
        id: id.clone(),
        session_id: session_id.to_string(),
        command: command_display.to_string(),
        pid,
        started_at_ms: freedas_core::paths::now_ms(),
        child: Arc::new(AsyncMutex::new(child)),
        stdin: Arc::new(AsyncMutex::new(stdin)),
        output: ring,
        open_pipes,
        notify,
        exit_code: Arc::new(Mutex::new(None)),
        private_tmp: entry_tmp,
        mount_guard: Mutex::new(entry_mount),
    });

    let wait = Duration::from_millis(yield_ms.clamp(50, 30_000));
    let deadline = tokio::time::Instant::now() + wait;
    let exit_code = entry.wait_until(deadline, false).await;

    let output = entry
        .output
        .lock()
        .map(|mut g| g.drain_text())
        .unwrap_or_default();

    if let Some(code) = exit_code {
        return Ok(BgPoll {
            id,
            output,
            running: false,
            exit_code: Some(code),
        });
    }

    TABLE
        .lock()
        .expect("bg table")
        .insert(id.clone(), entry.clone());
    Ok(BgPoll {
        id,
        output,
        running: true,
        exit_code: None,
    })
}

/// Poll a background process for new output, optionally writing to its stdin
/// or terminating it.
pub async fn interact(
    id: &str,
    session_id: &str,
    input: Option<&str>,
    wait_ms: u64,
    kill: bool,
) -> Result<BgPoll> {
    let entry = TABLE
        .lock()
        .expect("bg table")
        .get(id)
        .cloned()
        .ok_or_else(|| FreedasError::Tool(format!("unknown background session `{id}`")))?;
    if entry.session_id != session_id {
        return Err(FreedasError::Tool(format!(
            "unknown background session `{id}`"
        )));
    }

    if kill {
        entry.terminate().await;
        TABLE.lock().expect("bg table").remove(id);
        let output = entry
            .output
            .lock()
            .map(|mut g| g.drain_text())
            .unwrap_or_default();
        return Ok(BgPoll {
            id: id.to_string(),
            output,
            running: false,
            exit_code: Some(-1),
        });
    }

    if let Some(text) = input {
        let mut guard = entry.stdin.lock().await;
        if let Some(stdin) = guard.as_mut() {
            stdin
                .write_all(text.as_bytes())
                .await
                .map_err(|e| FreedasError::Tool(format!("write stdin: {e}")))?;
            stdin
                .flush()
                .await
                .map_err(|e| FreedasError::Tool(format!("flush stdin: {e}")))?;
        } else {
            return Err(FreedasError::Tool(format!(
                "background session `{id}` stdin is closed"
            )));
        }
    }

    let wait = Duration::from_millis(wait_ms.min(30_000));
    let deadline = tokio::time::Instant::now() + wait;
    let exit_code = entry.wait_until(deadline, input.is_none()).await;
    if exit_code.is_some() {
        TABLE.lock().expect("bg table").remove(id);
    }

    let output = entry
        .output
        .lock()
        .map(|mut g| g.drain_text())
        .unwrap_or_default();
    Ok(BgPoll {
        id: id.to_string(),
        output,
        running: exit_code.is_none(),
        exit_code,
    })
}

async fn reap_finished() {
    let entries: Vec<Arc<BgEntry>> = TABLE.lock().expect("bg table").values().cloned().collect();
    for e in entries {
        let _ = e.refresh_exit().await;
    }
    // Keep recently finished un-polled sessions available while bounding stale history.
    let mut table = TABLE.lock().expect("bg table");
    let mut finished: Vec<(i64, String)> = table
        .iter()
        .filter(|(_, e)| e.exit_code.lock().ok().and_then(|g| *g).is_some())
        .map(|(k, e)| (e.started_at_ms, k.clone()))
        .collect();
    if finished.len() > MAX_FINISHED_RETAINED {
        finished.sort_by_key(|(ts, _)| *ts);
        let evict = finished.len() - MAX_FINISHED_RETAINED;
        for (_, key) in finished.into_iter().take(evict) {
            table.remove(&key);
        }
    }
}

/// Snapshot of tracked background processes (optionally filtered to one session).
pub fn list_processes(session_id: Option<&str>) -> Vec<BackgroundProcessInfo> {
    let table = TABLE.lock().expect("bg table");
    let mut list: Vec<BackgroundProcessInfo> = table
        .values()
        .filter(|e| session_id.is_none_or(|sid| e.session_id == sid))
        .map(|e| e.info())
        .collect();
    list.sort_by_key(|p| p.started_at_ms);
    list
}

fn take_session_entries(session_id: Option<&str>) -> Vec<Arc<BgEntry>> {
    let mut table = TABLE.lock().expect("bg table");
    let keys: Vec<String> = table
        .iter()
        .filter(|(_, e)| session_id.is_none_or(|sid| e.session_id == sid))
        .map(|(k, _)| k.clone())
        .collect();
    keys.into_iter().filter_map(|k| table.remove(&k)).collect()
}

/// Terminate all tracked background processes (or those belonging to `session_id`).
pub async fn stop_all(session_id: Option<&str>) -> usize {
    let victims = take_session_entries(session_id);
    let count = victims.len();
    for entry in victims {
        entry.terminate().await;
    }
    count
}

/// Blocking wrapper for TUI `/stop` when running outside an async context.
pub fn stop_all_blocking(session_id: Option<&str>) -> usize {
    let victims = take_session_entries(session_id);
    let count = victims.len();
    if victims.is_empty() {
        return 0;
    }
    #[cfg(unix)]
    for entry in &victims {
        if let Some(pid) = entry.pid {
            unsafe {
                crate::killpg(pid as i32, 15);
            }
        }
    }
    let deadline = std::time::Instant::now() + Duration::from_millis(150);
    while std::time::Instant::now() < deadline {
        let any_alive = victims.iter().any(|entry| {
            entry
                .child
                .try_lock()
                .is_ok_and(|mut c| c.try_wait().ok().flatten().is_none())
        });
        if !any_alive {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    for entry in &victims {
        let still_alive = entry
            .child
            .try_lock()
            .is_ok_and(|mut c| c.try_wait().ok().flatten().is_none());
        if still_alive {
            #[cfg(unix)]
            if let Some(pid) = entry.pid {
                unsafe {
                    crate::killpg(pid as i32, 9);
                }
            }
            if let Ok(mut c) = entry.child.try_lock() {
                for _ in 0..20 {
                    if c.try_wait().ok().flatten().is_some() {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(2));
                }
            }
        }
        if let Ok(mut guard) = entry.exit_code.lock()
            && guard.is_none()
        {
            *guard = Some(-1);
        }
        entry.cleanup_resources();
        entry.notify.notify_waiters();
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn background_process_streams_output_accepts_stdin_and_stops() {
        let mut cmd = tokio::process::Command::new("/bin/sh");
        cmd.args(["-c", "echo ready; read line; echo got:$line; sleep 30"]);
        #[cfg(unix)]
        cmd.process_group(0);
        let poll = spawn_background("ses_bg_test", "interactive sh", cmd, None, None, 250)
            .await
            .unwrap();
        assert!(poll.running, "process should stay running");
        assert!(poll.output.contains("ready"), "output: {}", poll.output);
        assert!(
            list_processes(Some("ses_bg_test"))
                .iter()
                .any(|p| p.id == poll.id)
        );

        let reply = interact(&poll.id, "ses_bg_test", Some("hello\n"), 400, false)
            .await
            .unwrap();
        assert!(reply.running);
        assert!(
            reply.output.contains("got:hello"),
            "reply: {}",
            reply.output
        );

        let stopped = interact(&poll.id, "ses_bg_test", None, 100, true)
            .await
            .unwrap();
        assert!(!stopped.running);
        assert!(
            !list_processes(Some("ses_bg_test"))
                .iter()
                .any(|p| p.id == poll.id)
        );
    }

    #[tokio::test]
    async fn background_process_is_bound_to_its_owner_session() {
        let mut cmd = tokio::process::Command::new("/bin/sh");
        cmd.args(["-c", "sleep 30"]);
        #[cfg(unix)]
        cmd.process_group(0);
        let poll = spawn_background("ses_owner", "sleep", cmd, None, None, 100)
            .await
            .unwrap();
        assert!(poll.running);
        let err = interact(&poll.id, "ses_other", None, 10, false)
            .await
            .unwrap_err();
        assert!(err.to_string().contains("unknown background session"));
        assert!(
            !interact(&poll.id, "ses_owner", None, 10, true)
                .await
                .unwrap()
                .running
        );
    }

    #[tokio::test]
    async fn fast_exit_flushes_output_and_exits_promptly_via_notify() {
        let mut cmd = tokio::process::Command::new("/bin/sh");
        cmd.args(["-c", "echo flushed"]);
        #[cfg(unix)]
        cmd.process_group(0);
        let started = std::time::Instant::now();
        let poll = spawn_background("ses_fast_exit", "echo flushed", cmd, None, None, 2_000)
            .await
            .unwrap();
        assert!(!poll.running);
        assert_eq!(poll.exit_code, Some(0));
        assert_eq!(poll.output.trim(), "flushed");
        assert!(
            started.elapsed() < Duration::from_millis(1_000),
            "fast exit took {:?}, expected notify wakeup before 2s yield",
            started.elapsed()
        );
    }

    #[test]
    fn output_ring_tracks_truncation_across_multi_chunk_overflow() {
        let mut ring = OutputRing::new();
        ring.push(&vec![b'a'; BG_BUFFER_CAP - 10]);
        ring.push(&[b'b'; 30]);
        let drained = ring.drain_text();
        assert!(
            drained.starts_with("[... 20 bytes truncated ...]\n"),
            "missing truncation header: {:?}",
            &drained[..64.min(drained.len())]
        );
        assert!(drained.ends_with(&"b".repeat(30)));
        assert_eq!(
            drained.len(),
            "[... 20 bytes truncated ...]\n".len() + BG_BUFFER_CAP
        );

        let mut big = OutputRing::new();
        big.push(b"prefix");
        let mut huge = vec![b'x'; BG_BUFFER_CAP + 5];
        huge[BG_BUFFER_CAP + 4] = b'z';
        big.push(&huge);
        let out = big.drain_text();
        assert!(out.starts_with("[... 11 bytes truncated ...]\n"));
        assert!(out.ends_with("xz"));
    }

    #[tokio::test]
    async fn spawn_cleans_private_tmp_on_spawn_error() {
        let parent = tempfile::tempdir().unwrap();
        let private_tmp = parent.path().join("sandbox-tmp");
        std::fs::create_dir_all(&private_tmp).unwrap();
        std::fs::write(private_tmp.join("marker"), "x").unwrap();

        let cmd = tokio::process::Command::new("/nonexistent/freedas-missing-bin");
        let err = spawn_background(
            "ses_spawn_err",
            "missing",
            cmd,
            Some(private_tmp.clone()),
            None,
            100,
        )
        .await
        .unwrap_err();
        assert!(err.to_string().contains("spawn:"), "{err}");
        assert!(
            !private_tmp.exists(),
            "failed spawn must clean up private_tmp directory"
        );
    }
}
