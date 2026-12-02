//! Git helpers: worktrees, diffs, shadow-git snapshots.

use std::path::{Path, PathBuf};

fn is_valid_id_component(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn is_valid_commit(s: &str) -> bool {
    (4..=64).contains(&s.len()) && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

const INHERITED_GIT_ENV_VARS: &[&str] = &[
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_CONFIG_PARAMETERS",
    "GIT_CONFIG_COUNT",
];

fn strip_inherited_git_env(cmd: &mut std::process::Command) {
    for key in INHERITED_GIT_ENV_VARS {
        cmd.env_remove(key);
    }
}

const PROCESS_REAP_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(200);
const SYNC_BRANCH_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);
const MAX_GIT_OUTPUT_BYTES: usize = 32 * 1024 * 1024;

#[cfg(unix)]
unsafe extern "C" {
    fn killpg(pgrp: i32, sig: i32) -> i32;
}

/// Immediately send `SIGKILL` to process group `pid` on Unix so external git
/// helpers and filters cannot linger after a timeout, cancellation, or drop.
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

enum GuardedChild {
    Sync(std::process::Child),
    Async(tokio::process::Child),
}

impl GuardedChild {
    fn id(&self) -> Option<u32> {
        match self {
            Self::Sync(child) => Some(child.id()),
            Self::Async(child) => child.id(),
        }
    }

    fn start_kill(&mut self) {
        match self {
            Self::Sync(child) => {
                let _ = child.kill();
            }
            Self::Async(child) => {
                let _ = child.start_kill();
            }
        }
    }

    fn try_wait(&mut self) -> std::io::Result<Option<std::process::ExitStatus>> {
        match self {
            Self::Sync(child) => child.try_wait(),
            Self::Async(child) => child.try_wait(),
        }
    }
}

/// Poll `try_wait()` up to `timeout` so killed git processes do not leave zombies.
fn reap_child_bounded(child: &mut GuardedChild, timeout: std::time::Duration) {
    let deadline = std::time::Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(_)) | Err(_) => return,
            Ok(None) if std::time::Instant::now() < deadline => {
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            Ok(None) => return,
        }
    }
}

/// RAII cleanup guard shared across sync and async git subprocesses. When
/// dropped or triggered before completion, it aborts registered tasks, sends
/// `SIGKILL` to the whole process group, boundedly reaps the child, and removes
/// an optional lock file once the group is gone.
struct ProcessGroupGuard {
    child: Option<GuardedChild>,
    pgid: Option<u32>,
    tasks: Vec<tokio::task::AbortHandle>,
    lock_file: Option<PathBuf>,
}

impl ProcessGroupGuard {
    fn new_sync(child: std::process::Child) -> Self {
        let pgid = Some(child.id());
        Self {
            child: Some(GuardedChild::Sync(child)),
            pgid,
            tasks: Vec::new(),
            lock_file: None,
        }
    }

    fn new_async(child: tokio::process::Child, lock_file: Option<PathBuf>) -> Self {
        let pgid = child.id();
        Self {
            child: Some(GuardedChild::Async(child)),
            pgid,
            tasks: Vec::new(),
            lock_file,
        }
    }

    fn sync_child_mut(&mut self) -> Option<&mut std::process::Child> {
        match self.child.as_mut() {
            Some(GuardedChild::Sync(child)) => Some(child),
            _ => None,
        }
    }

    fn async_child_mut(&mut self) -> Option<&mut tokio::process::Child> {
        match self.child.as_mut() {
            Some(GuardedChild::Async(child)) => Some(child),
            _ => None,
        }
    }

    fn push_task(&mut self, handle: tokio::task::AbortHandle) {
        self.tasks.push(handle);
    }

    /// Clear the `Child` handle once `wait()`/`try_wait()` already reaped it,
    /// keeping `pgid`, pipe tasks, and `lock_file` armed until pipes reach EOF.
    fn disarm_child_only(&mut self) {
        self.child = None;
    }

    fn disarm_all(&mut self) {
        self.tasks.clear();
        self.pgid = None;
        self.child = None;
        self.lock_file = None;
    }

    fn kill_and_reap_now(&mut self) {
        for handle in self.tasks.drain(..) {
            handle.abort();
        }
        let pid = self
            .pgid
            .take()
            .or_else(|| self.child.as_ref().and_then(GuardedChild::id));
        if let Some(pid) = pid {
            kill_process_group(pid);
        }
        if let Some(mut child) = self.child.take() {
            child.start_kill();
            reap_child_bounded(&mut child, PROCESS_REAP_TIMEOUT);
        }
        if let Some(lock_path) = self.lock_file.take() {
            let _ = std::fs::remove_file(lock_path);
        }
    }
}

impl Drop for ProcessGroupGuard {
    fn drop(&mut self) {
        self.kill_and_reap_now();
    }
}

fn cmd_label(cmd: &std::process::Command) -> String {
    let mut skip_next = false;
    let mut first = None;
    for arg in cmd.get_args() {
        let Some(s) = arg.to_str() else {
            continue;
        };
        if first.is_none() {
            first = Some(s);
        }
        if skip_next {
            skip_next = false;
            continue;
        }
        if matches!(s, "-c" | "-C" | "--git-dir" | "--work-tree") {
            skip_next = true;
            continue;
        }
        if !s.starts_with('-') {
            return s.to_owned();
        }
    }
    first.unwrap_or("").to_owned()
}

fn timeout_error_message(program: &str, label: &str) -> String {
    let prog = std::path::Path::new(program)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(program);
    if label.is_empty() {
        format!("{prog} timed out")
    } else {
        format!("{prog} {label} timed out")
    }
}

fn push_capped(out: &mut Vec<u8>, chunk: &[u8], cap: usize) {
    if out.len() < cap {
        let room = cap - out.len();
        out.extend_from_slice(&chunk[..chunk.len().min(room)]);
    }
}

async fn read_async_pipe_capped<R>(reader: &mut R, cap: usize) -> Vec<u8>
where
    R: tokio::io::AsyncRead + Unpin,
{
    use tokio::io::AsyncReadExt;
    let mut out = Vec::new();
    let mut chunk = [0u8; 16 * 1024];
    while let Ok(n) = reader.read(&mut chunk).await {
        if n == 0 {
            break;
        }
        push_capped(&mut out, &chunk[..n], cap);
    }
    out
}

fn read_sync_pipe_capped<R>(mut reader: R, cap: usize) -> Vec<u8>
where
    R: std::io::Read,
{
    let mut out = Vec::new();
    let mut chunk = [0u8; 16 * 1024];
    loop {
        match reader.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => push_capped(&mut out, &chunk[..n], cap),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }
    out
}

fn wait_thread_bounded<T>(
    handle: std::thread::JoinHandle<T>,
    timeout: std::time::Duration,
) -> Option<T> {
    let deadline = std::time::Instant::now() + timeout;
    while !handle.is_finished() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    if handle.is_finished() {
        handle.join().ok()
    } else {
        None
    }
}

/// Run an async command inside its own Unix process group with capped stdout/stderr,
/// bounded wall-clock timeout, optional cancellation, and RAII group cleanup.
async fn run_async_cmd_with_timeout(
    mut cmd: tokio::process::Command,
    timeout: std::time::Duration,
    cancel: Option<&tokio_util::sync::CancellationToken>,
    lock_file: Option<PathBuf>,
    output_cap: usize,
) -> Result<std::process::Output, std::io::Error> {
    if cancel.is_some_and(tokio_util::sync::CancellationToken::is_cancelled) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::Interrupted,
            "cancelled",
        ));
    }
    let label = cmd_label(cmd.as_std());
    let program = cmd.as_std().get_program().to_string_lossy().into_owned();
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);
    #[cfg(unix)]
    cmd.process_group(0);

    let child = cmd.spawn()?;
    let mut guard = ProcessGroupGuard::new_async(child, lock_file);
    let mut stdout_pipe = guard
        .async_child_mut()
        .and_then(|c| c.stdout.take())
        .ok_or_else(|| std::io::Error::other("git stdout unavailable"))?;
    let mut stderr_pipe = guard
        .async_child_mut()
        .and_then(|c| c.stderr.take())
        .ok_or_else(|| std::io::Error::other("git stderr unavailable"))?;

    let out_task =
        tokio::spawn(async move { read_async_pipe_capped(&mut stdout_pipe, output_cap).await });
    guard.push_task(out_task.abort_handle());
    let err_task =
        tokio::spawn(async move { read_async_pipe_capped(&mut stderr_pipe, output_cap).await });
    guard.push_task(err_task.abort_handle());

    let res = {
        let wait_and_drain = async {
            let status = {
                let child = guard
                    .async_child_mut()
                    .ok_or_else(|| std::io::Error::other("git child unavailable"))?;
                child.wait().await?
            };
            guard.disarm_child_only();
            let (out_res, err_res) = tokio::join!(out_task, err_task);
            guard.disarm_all();
            Ok::<std::process::Output, std::io::Error>(std::process::Output {
                status,
                stdout: out_res.unwrap_or_default(),
                stderr: err_res.unwrap_or_default(),
            })
        };
        tokio::pin!(wait_and_drain);
        let sleep = tokio::time::sleep(timeout);
        tokio::pin!(sleep);
        let cancel_fut = async {
            match cancel {
                Some(token) => token.cancelled().await,
                None => std::future::pending::<()>().await,
            }
        };
        tokio::pin!(cancel_fut);

        tokio::select! {
            biased;
            _ = &mut cancel_fut => {
                Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "cancelled"))
            }
            _ = &mut sleep => {
                Err(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    timeout_error_message(&program, &label),
                ))
            }
            res = &mut wait_and_drain => res,
        }
    };

    if res.is_err() {
        guard.kill_and_reap_now();
    }
    res
}

async fn git_with_timeout(
    args: &[&str],
    cwd: &Path,
    timeout: std::time::Duration,
) -> Result<std::process::Output, std::io::Error> {
    let mut cmd = tokio::process::Command::new("git");
    cmd.args(args).current_dir(cwd);
    strip_inherited_git_env(cmd.as_std_mut());
    run_async_cmd_with_timeout(cmd, timeout, None, None, MAX_GIT_OUTPUT_BYTES).await
}

/// Run an async command inside its own Unix process group with capped stdout/stderr,
/// bounded wall-clock timeout, and RAII group cleanup.
pub async fn run_async_command_with_timeout(
    cmd: tokio::process::Command,
    timeout: std::time::Duration,
) -> Result<std::process::Output, std::io::Error> {
    run_async_cmd_with_timeout(cmd, timeout, None, None, MAX_GIT_OUTPUT_BYTES).await
}

pub async fn git(args: &[&str], cwd: &Path) -> Result<std::process::Output, std::io::Error> {
    git_with_timeout(args, cwd, SNAPSHOT_CMD_TIMEOUT).await
}

/// Run a synchronous git command inside its own Unix process group with a
/// bounded wall-clock timeout and capped output. Kills the whole group and
/// reaps boundedly on timeout or guard drop.
pub fn run_sync_git_with_timeout(
    cmd: std::process::Command,
    timeout: std::time::Duration,
) -> Result<std::process::Output, std::io::Error> {
    run_sync_git_with_input_timeout(cmd, None, timeout)
}

/// Run a synchronous git command inside its own Unix process group with
/// optional piped stdin, a bounded wall-clock timeout, and capped output.
/// Kills the whole group and reaps boundedly on timeout or guard drop.
pub fn run_sync_git_with_input_timeout(
    cmd: std::process::Command,
    stdin_input: Option<&[u8]>,
    timeout: std::time::Duration,
) -> Result<std::process::Output, std::io::Error> {
    run_sync_git_with_limits(cmd, stdin_input, timeout, MAX_GIT_OUTPUT_BYTES)
}

fn run_sync_git_with_limits(
    mut cmd: std::process::Command,
    stdin_input: Option<&[u8]>,
    timeout: std::time::Duration,
    output_cap: usize,
) -> Result<std::process::Output, std::io::Error> {
    let label = cmd_label(&cmd);
    let program = cmd.get_program().to_string_lossy().into_owned();
    let stdin_payload = stdin_input.map(|bytes| bytes.to_vec());
    cmd.stdin(if stdin_payload.is_some() {
        std::process::Stdio::piped()
    } else {
        std::process::Stdio::null()
    })
    .stdout(std::process::Stdio::piped())
    .stderr(std::process::Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }

    let child = cmd.spawn()?;
    let mut guard = ProcessGroupGuard::new_sync(child);
    let in_thread = if let Some(payload) = stdin_payload {
        let mut stdin_pipe = guard
            .sync_child_mut()
            .and_then(|c| c.stdin.take())
            .ok_or_else(|| std::io::Error::other("git stdin unavailable"))?;
        Some(std::thread::spawn(move || {
            use std::io::Write;
            let res = stdin_pipe.write_all(&payload);
            let _ = stdin_pipe.flush();
            drop(stdin_pipe);
            res
        }))
    } else {
        None
    };
    let stdout_pipe = guard
        .sync_child_mut()
        .and_then(|c| c.stdout.take())
        .ok_or_else(|| std::io::Error::other("git stdout unavailable"))?;
    let stderr_pipe = guard
        .sync_child_mut()
        .and_then(|c| c.stderr.take())
        .ok_or_else(|| std::io::Error::other("git stderr unavailable"))?;

    let out_thread = std::thread::spawn(move || read_sync_pipe_capped(stdout_pipe, output_cap));
    let err_thread = std::thread::spawn(move || read_sync_pipe_capped(stderr_pipe, output_cap));

    let deadline = std::time::Instant::now() + timeout;
    let mut status: Option<std::process::ExitStatus> = None;
    let mut poll_ms = 1u64;

    let cleanup_sync = |guard: &mut ProcessGroupGuard,
                        in_t: Option<std::thread::JoinHandle<std::io::Result<()>>>,
                        out_t: std::thread::JoinHandle<Vec<u8>>,
                        err_t: std::thread::JoinHandle<Vec<u8>>| {
        guard.kill_and_reap_now();
        if let Some(t) = in_t {
            let _ = wait_thread_bounded(t, PROCESS_REAP_TIMEOUT);
        }
        let _ = wait_thread_bounded(out_t, PROCESS_REAP_TIMEOUT);
        let _ = wait_thread_bounded(err_t, PROCESS_REAP_TIMEOUT);
    };

    loop {
        if status.is_none() {
            match guard
                .sync_child_mut()
                .ok_or_else(|| std::io::Error::other("git child unavailable"))?
                .try_wait()
            {
                Ok(Some(st)) => {
                    status = Some(st);
                    // Keep pgid armed until stdout/stderr reach EOF so a surviving
                    // grandchild holding a pipe is still killed on timeout.
                    guard.disarm_child_only();
                }
                Ok(None) => {}
                Err(err) => {
                    cleanup_sync(&mut guard, in_thread, out_thread, err_thread);
                    return Err(err);
                }
            }
        }

        if let Some(st) = status
            && out_thread.is_finished()
            && err_thread.is_finished()
            && in_thread
                .as_ref()
                .is_none_or(std::thread::JoinHandle::is_finished)
        {
            guard.disarm_all();
            if let Some(in_t) = in_thread
                && let Ok(Err(err)) = in_t.join()
                && err.kind() != std::io::ErrorKind::BrokenPipe
                && st.success()
            {
                return Err(err);
            }
            let stdout = out_thread.join().unwrap_or_default();
            let stderr = err_thread.join().unwrap_or_default();
            return Ok(std::process::Output {
                status: st,
                stdout,
                stderr,
            });
        }

        let now = std::time::Instant::now();
        if now >= deadline {
            cleanup_sync(&mut guard, in_thread, out_thread, err_thread);
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                timeout_error_message(&program, &label),
            ));
        }

        let remaining = deadline - now;
        let sleep_dur = std::time::Duration::from_millis(poll_ms).min(remaining);
        std::thread::sleep(sleep_dur);
        poll_ms = (poll_ms * 2).min(10);
    }
}

/// Directories excluded from snapshots. Written to `core.excludesFile` and
/// re-applied by the restore/feasibility walkers so they agree with `git add`.
const SNAPSHOT_EXCLUDE_DIRS: &[&str] = &[
    "target",
    "node_modules",
    ".venv",
    "venv",
    "dist",
    "build",
    ".next",
    "__pycache__",
    ".pytest_cache",
];

/// Walk `project` skipping `.git`, excluded build/cache directories, and nested
/// git submodules (detected via `.git` file/dir inside subdirectories).
fn walk_project_tree(project: &Path) -> ignore::Walk {
    ignore::WalkBuilder::new(project)
        .hidden(false)
        .git_ignore(true)
        .require_git(false)
        .filter_entry(|e| {
            if e.depth() == 0 {
                return true;
            }
            if !e.file_type().is_some_and(|t| t.is_dir()) {
                return true;
            }
            if e.file_name().to_str().is_some_and(|n| n == ".git") {
                return false;
            }
            if std::fs::symlink_metadata(e.path().join(".git")).is_ok() {
                return false;
            }
            if let Some(name) = e.file_name().to_str()
                && SNAPSHOT_EXCLUDE_DIRS.contains(&name)
            {
                return false;
            }
            true
        })
        .build()
}

/// `git add -A` hashes every unignored file; over these caps hashing alone
/// stalls a run for minutes while looking hung, so the snapshot is skipped.
const MAX_SNAPSHOT_FILES: u64 = 50_000;
const MAX_SNAPSHOT_BYTES: u64 = 2 * 1024 * 1024 * 1024;

/// One snapshot git command may still crawl a pathological filesystem (network
/// mount, iCloud stubs). Bound it the same way `prune_snapshot_history` bounds
/// maintenance: a slow repo must not stall the run.
const SNAPSHOT_CMD_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(120);

/// Reason a project cannot be snapshotted quickly, or `None` when it can.
///
/// Two checks run before any git command: the shadow store must not sit inside
/// the tree it snapshots (`git add -A` would re-ingest every prior snapshot's
/// loose objects — quadratic churn that never finishes), and the tree must
/// stay under the file/byte caps. The file walk early-exits at the caps, so it
/// is fast even on huge roots.
pub fn snapshot_blocker(data_dir: &Path, project: &Path) -> Option<String> {
    // Canonicalize the deepest existing ancestor so not-yet-created suffixes
    // still compare correctly against a canonical project root.
    fn canon_deep(p: &Path) -> PathBuf {
        match p.canonicalize() {
            Ok(p) => p,
            Err(_) => match p.parent() {
                Some(parent) => canon_deep(parent).join(p.file_name().unwrap_or_default()),
                None => p.to_path_buf(),
            },
        }
    }
    let project = canon_deep(project);
    let store_root = canon_deep(&data_dir.join("snapshots"));
    if project.starts_with(&store_root) || store_root.starts_with(&project) {
        return Some(format!(
            "snapshot store {} is inside the project root",
            store_root.display()
        ));
    }
    let mut files = 0u64;
    let mut bytes = 0u64;
    for entry in walk_project_tree(&project).flatten() {
        let is_entry = entry
            .file_type()
            .is_some_and(|t| t.is_file() || t.is_symlink());
        if !is_entry {
            continue;
        }
        files += 1;
        bytes += entry.metadata().map(|m| m.len()).unwrap_or(0);
        if files > MAX_SNAPSHOT_FILES || bytes > MAX_SNAPSHOT_BYTES {
            return Some(format!(
                "project tree too large to snapshot ({files} files, {bytes} bytes)"
            ));
        }
    }
    None
}

pub async fn git_text(args: &[&str], cwd: &Path) -> Result<String, String> {
    let out = git(args, cwd).await.map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

/// Create a worktree at `dest` tracking a new branch `freedas/<name>`.
pub async fn create_worktree(
    data_dir: &Path,
    project_id: &str,
    name: &str,
    cwd: &Path,
) -> Result<PathBuf, String> {
    // CLI-supplied: reject absolute paths and escapes before joining.
    // `Path::join` with an absolute component discards the data dir entirely.
    if !is_valid_id_component(name) {
        return Err(format!("invalid worktree name: {name}"));
    }
    if !is_valid_id_component(project_id) {
        return Err(format!("invalid project id: {project_id}"));
    }
    let dest = data_dir.join("worktrees").join(project_id).join(name);
    if dest.symlink_metadata().is_ok() {
        return Err(format!("worktree exists: {}", dest.display()));
    }
    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| e.to_string())?;
    }
    let branch = format!("freedas/{name}");
    // Remember whether the branch is ours so a failed `worktree add` cleans
    // up only what it created - never a pre-existing freedas/<name> branch.
    let branch_existed = git(&["rev-parse", "--verify", "--quiet", &branch], cwd)
        .await
        .map(|o| o.status.success())
        .unwrap_or(false);
    let out = git(
        &[
            "worktree",
            "add",
            "-b",
            &branch,
            "--",
            &dest.to_string_lossy(),
            "HEAD",
        ],
        cwd,
    )
    .await
    .map_err(|e| e.to_string())?;
    if !out.status.success() {
        if !branch_existed {
            let _ = git(&["branch", "-D", &branch], cwd).await;
        }
        return Err(String::from_utf8_lossy(&out.stderr).to_string());
    }
    Ok(dest)
}

/// Shadow-git snapshot store: one bare repo per project.
pub struct SnapshotStore {
    pub dir: PathBuf,
    pub index: PathBuf,
    excludes: PathBuf,
}

impl SnapshotStore {
    pub async fn open(data_dir: &Path, project_id: &str) -> Result<Self, String> {
        if !is_valid_id_component(project_id) {
            return Err(format!("invalid project id: {project_id}"));
        }
        let dir = data_dir.join("snapshots").join(project_id);
        let index = dir.join("index");
        let repo = dir.join("repo.git");
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(|e| e.to_string())?;
        if !repo.exists() {
            let mut cmd = tokio::process::Command::new("git");
            cmd.args(["init", "--bare", &repo.to_string_lossy()]);
            strip_inherited_git_env(cmd.as_std_mut());
            let out = run_async_cmd_with_timeout(
                cmd,
                SNAPSHOT_CMD_TIMEOUT,
                None,
                None,
                MAX_GIT_OUTPUT_BYTES,
            )
            .await
            .map_err(|e| e.to_string())?;
            if !out.status.success() {
                return Err(format!(
                    "git init: {}",
                    String::from_utf8_lossy(&out.stderr).trim()
                ));
            }
        }
        // Build artifacts are never worth restoring, and a checkout without a
        // .gitignore can hold gigabytes of them. The project's own .gitignore
        // files still apply on top of this list.
        let excludes = dir.join("excludes");
        let contents: String = SNAPSHOT_EXCLUDE_DIRS
            .iter()
            .map(|d| format!("{d}/\n"))
            .collect();
        tokio::fs::write(&excludes, contents)
            .await
            .map_err(|e| e.to_string())?;
        Ok(Self {
            dir,
            index,
            excludes,
        })
    }

    fn env(&self, project: &Path, cmd: &mut tokio::process::Command) {
        strip_inherited_git_env(cmd.as_std_mut());
        cmd.env("GIT_DIR", self.dir.join("repo.git"))
            .env("GIT_WORK_TREE", project)
            .env("GIT_INDEX_FILE", &self.index)
            // Shadow commits are internal bookkeeping; they must not depend on
            // a git identity the user may not have configured (CI runners).
            .env("GIT_AUTHOR_NAME", "freedas")
            .env("GIT_AUTHOR_EMAIL", "freedas@localhost")
            .env("GIT_COMMITTER_NAME", "freedas")
            .env("GIT_COMMITTER_EMAIL", "freedas@localhost");
    }

    /// Run a shadow-git subcommand with [`SNAPSHOT_CMD_TIMEOUT`], killing the
    /// child on timeout or future cancellation and clearing `index.lock`.
    async fn run_ok(&self, project: &Path, args: &[&str]) -> Result<std::process::Output, String> {
        let cancel = tokio_util::sync::CancellationToken::new();
        self.run_bounded(project, args, &cancel).await
    }

    /// `run_ok`, but bounded by [`SNAPSHOT_CMD_TIMEOUT`] and `cancel`.
    ///
    /// Killing the whole process group on timeout, cancellation, or dropped
    /// future prevents external git filters or helpers from continuing to run or
    /// hold `index.lock`. The guard removes `index.lock` after reaping the group
    /// (the session's per-project lock serializes our writers, so the lock can
    /// only be ours), preventing later snapshots from failing with
    /// "index.lock exists".
    async fn run_bounded(
        &self,
        project: &Path,
        args: &[&str],
        cancel: &tokio_util::sync::CancellationToken,
    ) -> Result<std::process::Output, String> {
        self.run_bounded_with_timeout(project, args, cancel, SNAPSHOT_CMD_TIMEOUT)
            .await
    }

    async fn run_bounded_with_timeout(
        &self,
        project: &Path,
        args: &[&str],
        cancel: &tokio_util::sync::CancellationToken,
        timeout: std::time::Duration,
    ) -> Result<std::process::Output, String> {
        let mut cmd = tokio::process::Command::new("git");
        cmd.args([
            "-c",
            &format!("core.excludesFile={}", self.excludes.display()),
        ]);
        cmd.args(args);
        self.env(project, &mut cmd);
        let label = cmd_label(cmd.as_std());
        let out = run_async_cmd_with_timeout(
            cmd,
            timeout,
            Some(cancel),
            Some(self.index_lock()),
            MAX_GIT_OUTPUT_BYTES,
        )
        .await
        .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!(
                "git {label}: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        Ok(out)
    }

    /// Lock file git writes next to the custom index while adding.
    fn index_lock(&self) -> std::path::PathBuf {
        let mut path = self.index.clone().into_os_string();
        path.push(".lock");
        std::path::PathBuf::from(path)
    }

    /// Previous snapshot commit, tracked in a private ref.
    async fn previous(&self, project: &Path) -> Option<String> {
        let mut cmd = tokio::process::Command::new("git");
        cmd.args(["rev-parse", "--verify", "--quiet", "refs/freedas/last"]);
        self.env(project, &mut cmd);
        let out =
            run_async_cmd_with_timeout(cmd, SNAPSHOT_CMD_TIMEOUT, None, None, MAX_GIT_OUTPUT_BYTES)
                .await
                .ok()?;
        if !out.status.success() {
            return None;
        }
        let sha = String::from_utf8_lossy(&out.stdout).trim().to_string();
        (!sha.is_empty()).then_some(sha)
    }

    async fn clear_stale_index_lock(&self) {
        if let Ok(meta) = tokio::fs::metadata(&self.index_lock()).await
            && meta
                .modified()
                .ok()
                .and_then(|at| at.elapsed().ok())
                .is_some_and(|age| age.as_secs() > 600)
        {
            let _ = tokio::fs::remove_file(self.index_lock()).await;
        }
    }

    /// Snapshot the project tree and return the commit SHA.
    ///
    /// Callers must gate this with [`snapshot_blocker`] first: the `add -A`
    /// here is bounded and cancellable, but skipping an oversized or
    /// self-containing tree outright is cheaper than discovering it mid-add.
    pub async fn snapshot(
        &self,
        project: &Path,
        cancel: &tokio_util::sync::CancellationToken,
    ) -> Result<String, String> {
        // A run killed mid-add leaves index.lock behind and would wedge every
        // later snapshot. Older than ten minutes means the writer is gone.
        self.clear_stale_index_lock().await;
        self.run_bounded(project, &["add", "-A"], cancel).await?;
        if cancel.is_cancelled() {
            return Err("cancelled".into());
        }
        let out = self.run_ok(project, &["write-tree"]).await?;
        let tree = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if tree.is_empty() {
            return Err("git write-tree returned no tree".into());
        }
        let parent = self.previous(project).await;
        let mut args = vec!["commit-tree", tree.as_str(), "-m", "freedas snapshot"];
        if let Some(parent) = &parent {
            args.extend(["-p", parent.as_str()]);
        }
        let out = self.run_ok(project, &args).await?;
        let sha = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if sha.is_empty() {
            return Err("git commit-tree returned no commit".into());
        }
        self.run_ok(project, &["update-ref", "refs/freedas/last", &sha])
            .await?;
        Ok(sha)
    }

    /// Restore the project tree from a snapshot commit.
    pub async fn restore(&self, project: &Path, commit: &str) -> Result<(), String> {
        if !is_valid_commit(commit) {
            return Err(format!("invalid commit: {commit}"));
        }
        self.clear_stale_index_lock().await;
        self.run_ok(project, &["read-tree", "--", commit]).await?;
        self.run_ok(project, &["checkout-index", "-a", "-f"])
            .await?;
        // Files created after the snapshot are not in its tree. Remove them so
        // the tree matches the snapshot; ignored paths are skipped by the walker.
        // `-c core.quotePath=false` keeps non-ASCII names raw instead of quoted/escaped.
        // `%(objecttype)` distinguishes gitlinks (`commit`) from blobs so
        // submodule checkouts are never descended into or deleted.
        let out = self
            .run_ok(
                project,
                &[
                    "-c",
                    "core.quotePath=false",
                    "ls-tree",
                    "-r",
                    "-z",
                    "--format=%(objecttype) %(path)",
                    "--",
                    commit,
                ],
            )
            .await?;
        let mut tracked: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut gitlinks: Vec<String> = Vec::new();
        for raw in out.stdout.split(|b| *b == 0) {
            if raw.is_empty() {
                continue;
            }
            let entry = String::from_utf8_lossy(raw);
            let Some((kind, raw_path)) = entry.split_once(' ') else {
                continue;
            };
            // Defensive: if some git appends `\n` before the NUL, it must not
            // poison the tracked set (a missed entry would delete user data).
            let path = raw_path.trim_end_matches(['\n', '\r']);
            tracked.insert(path.to_owned());
            if kind == "commit" {
                gitlinks.push(path.to_owned());
            }
        }
        let project_buf = project.to_path_buf();
        tokio::task::spawn_blocking(move || {
            for entry in walk_project_tree(&project_buf).flatten() {
                let path = entry.path();
                // symlink_metadata (not entry.file_type) so a dangling link
                // created after the snapshot is still seen and removed.
                let meta = match std::fs::symlink_metadata(path) {
                    Ok(meta) => meta,
                    Err(_) => continue,
                };
                if !(meta.file_type().is_file() || meta.file_type().is_symlink()) {
                    continue;
                }
                let rel = match path.strip_prefix(&project_buf) {
                    Ok(rel) => rel.to_string_lossy().replace('\\', "/"),
                    Err(_) => continue,
                };
                let first = rel.split('/').next().unwrap_or("");
                if first == ".git" || first == ".freedas" {
                    continue;
                }
                // The snapshot holds only the gitlink itself, not the submodule's
                // files; belt-and-braces alongside the `.git` prune above.
                if gitlinks.iter().any(|g| {
                    rel == *g
                        || rel
                            .strip_prefix(g.as_str())
                            .is_some_and(|rest| rest.starts_with('/'))
                }) {
                    continue;
                }
                if !tracked.contains(&rel) {
                    let _ = std::fs::remove_file(path);
                }
            }
        })
        .await
        .map_err(|e| e.to_string())?;
        Ok(())
    }
}

/// Current git branch for a project, or empty when not a repository.
pub fn branch(cwd: &Path) -> String {
    let mut cmd = std::process::Command::new("git");
    cmd.args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(cwd);
    strip_inherited_git_env(&mut cmd);
    run_sync_git_with_timeout(cmd, SYNC_BRANCH_TIMEOUT)
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

struct TempIndexDir(PathBuf);

impl TempIndexDir {
    fn create() -> std::io::Result<Self> {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let base = std::env::temp_dir();
        let pid = std::process::id();
        for _ in 0..32 {
            let seq = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let dir = base.join(format!("freedas-shadow-idx-{pid}-{nanos}-{seq}"));
            let mut builder = std::fs::DirBuilder::new();
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            match builder.create(&dir) {
                Ok(()) => return Ok(Self(dir)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "could not allocate unique temp index directory",
        ))
    }

    fn index_path(&self) -> PathBuf {
        self.0.join("index")
    }
}

impl Drop for TempIndexDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Check that a git revision token cannot be misinterpreted as a CLI option or
/// inject whitespace/control characters.
pub fn is_valid_git_rev(rev: &str) -> bool {
    !rev.is_empty()
        && !rev.starts_with('-')
        && !rev.chars().any(|c| c.is_control() || c.is_whitespace())
}

/// Diff a shadow-git `commit` against `work_tree` using an isolated temporary
/// index and optional `excludes` file (`snapshots/<pid>/excludes`).
pub fn shadow_diff_against_worktree(
    repo_git: &Path,
    excludes: &Path,
    commit: &str,
    work_tree: &Path,
) -> Result<String, String> {
    if !is_valid_git_rev(commit) || !work_tree.is_dir() || !repo_git.exists() {
        return Ok(String::new());
    }
    let tmp = TempIndexDir::create().map_err(|e| e.to_string())?;
    let idx = tmp.index_path();
    let run_shadow = |args: &[&str]| -> Result<std::process::Output, String> {
        let mut cmd = std::process::Command::new("git");
        if excludes.is_file() {
            cmd.args(["-c", &format!("core.excludesFile={}", excludes.display())]);
        }
        cmd.args(args).current_dir(work_tree);
        strip_inherited_git_env(&mut cmd);
        cmd.env("GIT_DIR", repo_git)
            .env("GIT_WORK_TREE", work_tree)
            .env("GIT_INDEX_FILE", &idx);
        run_sync_git_with_timeout(cmd, SNAPSHOT_CMD_TIMEOUT).map_err(|e| e.to_string())
    };

    if !run_shadow(&["read-tree", "--", commit])?.status.success() {
        return Ok(String::new());
    }
    if !run_shadow(&["add", "-N", "-A"])?.status.success() {
        return Ok(String::new());
    }
    let out = run_shadow(&["diff", "--no-color", "--no-ext-diff", commit, "--"])?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).to_string());
    }
    Ok(String::new())
}

/// Maximum bytes read from an untracked file when formatting an in-process diff.
const MAX_UNTRACKED_DIFF_BYTES: usize = 512 * 1024;

/// Format an untracked regular file as a unified diff in-process without
/// spawning `git diff --no-index`. Respects `max_lines` and marks NUL-byte
/// payloads as binary.
pub fn format_untracked_file_diff(
    rel: &str,
    full_path: &Path,
    max_lines: usize,
) -> Option<Vec<String>> {
    if max_lines == 0 {
        return Some(Vec::new());
    }
    let meta = std::fs::symlink_metadata(full_path).ok()?;
    if !meta.file_type().is_file() {
        return None;
    }
    let mut file = std::fs::File::open(full_path).ok()?;
    use std::io::Read as _;
    let mut buf = Vec::with_capacity((meta.len() as usize).min(MAX_UNTRACKED_DIFF_BYTES));
    (&mut file)
        .take((MAX_UNTRACKED_DIFF_BYTES + 1) as u64)
        .read_to_end(&mut buf)
        .ok()?;
    let truncated_bytes = buf.len() > MAX_UNTRACKED_DIFF_BYTES;
    if truncated_bytes {
        buf.truncate(MAX_UNTRACKED_DIFF_BYTES);
    }

    let cleaned;
    let safe_rel = if rel.bytes().any(|b| matches!(b, b'\n' | b'\r' | 0)) {
        cleaned = rel.replace(['\n', '\r', '\0'], "");
        cleaned.as_str()
    } else {
        rel
    };
    let mut lines = Vec::new();
    lines.push(format!("diff --git a/{safe_rel} b/{safe_rel}"));
    if lines.len() >= max_lines {
        return Some(lines);
    }
    lines.push("new file mode 100644".to_string());
    if buf.is_empty() {
        return Some(lines);
    }
    if buf[..buf.len().min(8000)].contains(&0) {
        if lines.len() < max_lines {
            lines.push(format!("Binary files /dev/null and b/{safe_rel} differ"));
        }
        return Some(lines);
    }
    if lines.len() + 3 > max_lines {
        return Some(lines);
    }
    lines.push("--- /dev/null".to_string());
    lines.push(format!("+++ b/{safe_rel}"));
    let hunk_idx = lines.len();
    lines.push(String::new());

    let text = String::from_utf8_lossy(&buf);
    let mut count = 0usize;
    for raw_line in text.lines() {
        if lines.len() >= max_lines {
            break;
        }
        lines.push(format!("+{raw_line}"));
        count += 1;
    }
    lines[hunk_idx] = if count == 1 {
        "@@ -0,0 +1 @@".to_string()
    } else {
        format!("@@ -0,0 +1,{count} @@")
    };
    if (!buf.ends_with(b"\n") || truncated_bytes) && lines.len() < max_lines {
        lines.push(if truncated_bytes {
            "\\ Truncated large untracked file".to_string()
        } else {
            "\\ No newline at end of file".to_string()
        });
    }
    Some(lines)
}

fn is_safe_rel_path(rel: &str) -> bool {
    let mut parts = std::path::Path::new(rel).components().peekable();
    parts.peek().is_some() && parts.all(|c| matches!(c, std::path::Component::Normal(_)))
}

/// Format diffs for NUL-separated `git ls-files --others --exclude-standard -z` output,
/// returning `(untracked_paths, formatted_diff_lines)` within `max_lines`.
pub fn collect_untracked_diffs(
    root: &Path,
    ls_files_z: &[u8],
    max_lines: usize,
) -> (Vec<String>, Vec<String>) {
    let mut paths = Vec::new();
    let mut lines_out = Vec::new();
    for raw_rel in ls_files_z.split(|&b| b == 0) {
        if raw_rel.is_empty() {
            continue;
        }
        let rel = String::from_utf8_lossy(raw_rel).to_string();
        if !is_safe_rel_path(&rel) {
            continue;
        }
        if lines_out.len() < max_lines {
            let budget = max_lines - lines_out.len();
            if let Some(lines) = format_untracked_file_diff(&rel, &root.join(&rel), budget) {
                lines_out.extend(lines);
            }
        }
        paths.push(rel);
    }
    (paths, lines_out)
}

/// Async wrapper over [`shadow_diff_against_worktree`] for server handlers.
pub async fn shadow_diff_against_worktree_async(
    repo_git: &Path,
    excludes: &Path,
    commit: &str,
    work_tree: &Path,
) -> Result<String, String> {
    let repo_git = repo_git.to_path_buf();
    let excludes = excludes.to_path_buf();
    let commit = commit.to_string();
    let work_tree = work_tree.to_path_buf();
    tokio::task::spawn_blocking(move || {
        shadow_diff_against_worktree(&repo_git, &excludes, &commit, &work_tree)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn unquote_git_path(token: &str) -> String {
    if !(token.starts_with('"') && token.ends_with('"') && token.len() >= 2) {
        return token.to_string();
    }
    let inner = &token.as_bytes()[1..token.len() - 1];
    let mut out = Vec::with_capacity(inner.len());
    let mut i = 0;
    while i < inner.len() {
        if inner[i] != b'\\' || i + 1 >= inner.len() {
            out.push(inner[i]);
            i += 1;
            continue;
        }
        i += 1;
        match inner[i] {
            b'\\' => out.push(b'\\'),
            b'"' => out.push(b'"'),
            b'n' => out.push(b'\n'),
            b't' => out.push(b'\t'),
            b'r' => out.push(b'\r'),
            b'a' => out.push(0x07),
            b'b' => out.push(0x08),
            b'f' => out.push(0x0c),
            b'v' => out.push(0x0b),
            b'0'..=b'7' => {
                let mut val = inner[i] - b'0';
                let mut consumed = 1;
                while consumed < 3 && i + consumed < inner.len() {
                    let b = inner[i + consumed];
                    if (b'0'..=b'7').contains(&b) {
                        val = val.wrapping_mul(8).wrapping_add(b - b'0');
                        consumed += 1;
                    } else {
                        break;
                    }
                }
                out.push(val);
                i += consumed;
                continue;
            }
            other => out.push(other),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn take_quoted_git_token(s: &str) -> Option<(&str, &str)> {
    if !s.starts_with('"') {
        return None;
    }
    let bytes = s.as_bytes();
    let mut i = 1;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i += 2;
            continue;
        }
        if bytes[i] == b'"' {
            return Some((&s[..=i], s[i + 1..].trim_start()));
        }
        i += 1;
    }
    None
}

fn strip_diff_prefix(raw: &str, prefix: &str) -> String {
    let unquoted = unquote_git_path(raw.trim());
    if unquoted == "/dev/null" {
        return unquoted;
    }
    unquoted
        .strip_prefix(prefix)
        .unwrap_or(&unquoted)
        .to_string()
}

/// Extract the prefix-stripped destination path from a `diff --git` header payload.
pub fn parse_diff_git_b_path(rest: &str) -> Option<String> {
    let trimmed = rest.trim();
    if let Some((_first, after)) = take_quoted_git_token(trimmed) {
        let second = if let Some((tok, _)) = take_quoted_git_token(after) {
            tok
        } else {
            after
        };
        if second.is_empty() {
            return None;
        }
        return Some(strip_diff_prefix(second, "b/"));
    }
    if trimmed.starts_with("a/") {
        if let Some(pos) = trimmed.find(" \"b/") {
            let quoted = trimmed[pos + 1..].trim();
            return Some(strip_diff_prefix(quoted, "b/"));
        }
        // Prefer the split where a/<X> == b/<X> so paths containing " b/" or spaces parse cleanly.
        for (idx, _) in trimmed.match_indices(" b/") {
            let left = &trimmed[2..idx];
            let right = &trimmed[idx + 3..];
            if left == right {
                return Some(right.to_string());
            }
        }
        if let Some((_, right)) = trimmed.split_once(" b/") {
            return Some(right.to_string());
        }
    }
    None
}

/// Extract the unquoted, prefix-stripped path from a `--- ` or `+++ ` unified
/// diff header line value.
pub fn parse_diff_header_path(rest: &str, prefix: &str) -> String {
    let raw = if rest.starts_with('"') {
        take_quoted_git_token(rest)
            .map(|(tok, _)| tok)
            .unwrap_or(rest)
    } else {
        rest.split('\t').next().unwrap_or(rest).trim()
    };
    strip_diff_prefix(raw, prefix)
}

/// Summarize unified diff file additions and deletions (`(path, added, removed)`),
/// recording deleted files (`+++ /dev/null`) using their `--- a/...` path.
pub fn summarize_diff(diff: &str) -> Vec<(String, u32, u32)> {
    let mut files = Vec::new();
    let mut current: Option<(String, u32, u32)> = None;
    let mut pending_old: Option<String> = None;
    let mut header_from_diff_git = false;
    for line in diff.lines() {
        if let Some(rest) = line.strip_prefix("diff --git ") {
            if let Some(done) = current.take() {
                files.push(done);
            }
            pending_old = None;
            current = parse_diff_git_b_path(rest).map(|p| (p, 0, 0));
            header_from_diff_git = current.is_some();
        } else if let Some(rest) = line.strip_prefix("rename to ") {
            let path = strip_diff_prefix(rest, "");
            if !path.is_empty() {
                if header_from_diff_git && let Some((cur_path, 0, 0)) = current.as_mut() {
                    *cur_path = path;
                } else {
                    if let Some(done) = current.take() {
                        files.push(done);
                    }
                    current = Some((path, 0, 0));
                }
                header_from_diff_git = false;
            }
        } else if let Some(rest) = line.strip_prefix("--- ") {
            let path = parse_diff_header_path(rest, "a/");
            pending_old = (path != "/dev/null" && !path.is_empty()).then_some(path);
        } else if let Some(rest) = line.strip_prefix("+++ ") {
            let path = parse_diff_header_path(rest, "b/");
            let resolved = if path != "/dev/null" {
                Some(path)
            } else {
                pending_old.take()
            };
            if let Some(resolved_path) = resolved {
                match current.as_mut() {
                    Some((cur_path, 0, 0)) if *cur_path == resolved_path => {
                        header_from_diff_git = false;
                    }
                    Some((cur_path, 0, 0)) if header_from_diff_git => {
                        *cur_path = resolved_path;
                        header_from_diff_git = false;
                    }
                    _ => {
                        if let Some(done) = current.take() {
                            files.push(done);
                        }
                        current = Some((resolved_path, 0, 0));
                        header_from_diff_git = false;
                    }
                }
            }
        } else if let Some(file) = current.as_mut() {
            if line.starts_with('+') && !line.starts_with("+++") {
                header_from_diff_git = false;
                file.1 += 1;
            } else if line.starts_with('-') && !line.starts_with("---") {
                header_from_diff_git = false;
                file.2 += 1;
            }
        }
    }
    if let Some(done) = current {
        files.push(done);
    }
    files
}

#[cfg(test)]
mod restore_tests {
    use super::*;

    #[tokio::test]
    async fn restore_removes_files_created_after_the_snapshot() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("proj");
        std::fs::create_dir_all(&project).unwrap();
        std::process::Command::new("git")
            .args(["init"])
            .current_dir(&project)
            .output()
            .unwrap();
        std::fs::write(project.join("a.txt"), "a").unwrap();
        let store = SnapshotStore::open(&dir.path().join("data"), "prj_test")
            .await
            .unwrap();
        let sha = store
            .snapshot(&project, &tokio_util::sync::CancellationToken::new())
            .await
            .unwrap();
        std::fs::write(project.join("b.txt"), "b").unwrap();
        store.restore(&project, &sha).await.unwrap();
        assert!(project.join("a.txt").exists());
        assert!(
            !project.join("b.txt").exists(),
            "created file should be removed"
        );
    }

    #[tokio::test]
    async fn restore_keeps_non_ascii_tracked_paths() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("proj");
        std::fs::create_dir_all(&project).unwrap();
        std::process::Command::new("git")
            .args(["init"])
            .current_dir(&project)
            .output()
            .unwrap();
        std::fs::write(project.join("café.txt"), "snapshot").unwrap();
        let store = SnapshotStore::open(&dir.path().join("data"), "prj_test")
            .await
            .unwrap();
        let sha = store
            .snapshot(&project, &tokio_util::sync::CancellationToken::new())
            .await
            .unwrap();
        std::fs::write(project.join("café.txt"), "edited").unwrap();
        std::fs::write(project.join("ünïcode.txt"), "new").unwrap();
        store.restore(&project, &sha).await.unwrap();
        assert_eq!(
            std::fs::read_to_string(project.join("café.txt")).unwrap(),
            "snapshot",
            "non-ASCII tracked file must be restored, not deleted"
        );
        assert!(!project.join("ünïcode.txt").exists());
    }

    #[tokio::test]
    async fn snapshot_skips_build_directories() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("proj");
        std::fs::create_dir_all(project.join("target/debug")).unwrap();
        std::fs::create_dir_all(project.join("src")).unwrap();
        std::fs::write(project.join("target/debug/big.bin"), vec![0u8; 1024]).unwrap();
        std::fs::write(project.join("src/main.rs"), "fn main() {}").unwrap();
        let store = SnapshotStore::open(&dir.path().join("data"), "prj_test")
            .await
            .unwrap();
        let sha = store
            .snapshot(&project, &tokio_util::sync::CancellationToken::new())
            .await
            .unwrap();
        let out = std::process::Command::new("git")
            .args(["--git-dir", store.dir.join("repo.git").to_str().unwrap()])
            .args(["ls-tree", "-r", "--name-only", &sha])
            .output()
            .unwrap();
        let files = String::from_utf8_lossy(&out.stdout);
        assert!(files.contains("src/main.rs"), "{files}");
        assert!(
            !files.contains("target/"),
            "build output was snapshotted: {files}"
        );
    }

    #[tokio::test]
    async fn snapshots_chain_to_the_previous_commit() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("proj");
        std::fs::create_dir_all(&project).unwrap();
        std::process::Command::new("git")
            .args(["init"])
            .current_dir(&project)
            .output()
            .unwrap();
        let store = SnapshotStore::open(&dir.path().join("data"), "prj_test")
            .await
            .unwrap();
        std::fs::write(project.join("a.txt"), "1").unwrap();
        let first = store
            .snapshot(&project, &tokio_util::sync::CancellationToken::new())
            .await
            .unwrap();
        std::fs::write(project.join("a.txt"), "2").unwrap();
        let second = store
            .snapshot(&project, &tokio_util::sync::CancellationToken::new())
            .await
            .unwrap();
        assert_ne!(first, second);
        let parent = std::process::Command::new("git")
            .args(["--git-dir", store.dir.join("repo.git").to_str().unwrap()])
            .args(["rev-parse", &format!("{second}^")])
            .output()
            .unwrap();
        assert!(parent.status.success(), "second snapshot has no parent");
        assert_eq!(
            String::from_utf8_lossy(&parent.stdout).trim(),
            first,
            "parent must be the previous snapshot"
        );
    }

    #[test]
    fn blocker_rejects_a_tree_that_contains_the_store() {
        // Mirrors running from $HOME: data_dir lives under the project root,
        // so `git add -A` would ingest the snapshot objects themselves.
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        assert!(
            snapshot_blocker(&data, dir.path()).is_some(),
            "a project containing the store must be skipped"
        );
        let proj = dir.path().join("elsewhere").join("proj");
        std::fs::create_dir_all(&proj).unwrap();
        std::fs::write(proj.join("a.txt"), "a").unwrap();
        assert!(
            snapshot_blocker(&data, &proj).is_none(),
            "a normal project must not be blocked"
        );
    }

    #[tokio::test]
    async fn snapshot_aborts_when_cancelled() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("proj");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::write(project.join("a.txt"), "a").unwrap();
        let store = SnapshotStore::open(&dir.path().join("data"), "prj_test")
            .await
            .unwrap();
        let token = tokio_util::sync::CancellationToken::new();
        token.cancel();
        let err = store.snapshot(&project, &token).await.unwrap_err();
        assert_eq!(err, "cancelled");
    }

    #[tokio::test]
    async fn shadow_diff_respects_excludes_tracks_new_edited_deleted_and_keeps_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("proj");
        std::fs::create_dir_all(project.join("target/debug")).unwrap();
        std::fs::write(project.join("keep.txt"), "unchanged\n").unwrap();
        std::fs::write(project.join("edit.txt"), "v1\n").unwrap();
        std::fs::write(project.join("gone.txt"), "bye1\nbye2\n").unwrap();
        std::fs::write(project.join("target/debug/out.bin"), b"ignored").unwrap();

        let data = dir.path().join("data");
        let store = SnapshotStore::open(&data, "prj_diff").await.unwrap();
        let sha = store
            .snapshot(&project, &tokio_util::sync::CancellationToken::new())
            .await
            .unwrap();

        std::fs::write(project.join("edit.txt"), "v2\n").unwrap();
        std::fs::write(project.join("added.txt"), "new\n").unwrap();
        std::fs::remove_file(project.join("gone.txt")).unwrap();
        std::fs::write(project.join("target/debug/other.bin"), b"still ignored").unwrap();

        let repo_git = store.dir.join("repo.git");
        let excludes = store.dir.join("excludes");
        let diff = shadow_diff_against_worktree_async(&repo_git, &excludes, &sha, &project)
            .await
            .unwrap();

        assert!(
            !diff.contains("keep.txt"),
            "untouched tracked file must not appear as deleted: {diff}"
        );
        assert!(
            !diff.contains("target/"),
            "excluded directory must not appear in diff: {diff}"
        );
        assert!(diff.contains("+++ b/edit.txt"), "{diff}");
        assert!(diff.contains("+++ b/added.txt"), "{diff}");
        assert!(
            diff.contains("deleted file mode 100644") && diff.contains("--- a/gone.txt"),
            "deleted file diff missing: {diff}"
        );

        let files = summarize_diff(&diff);
        assert!(
            files.contains(&("edit.txt".into(), 1, 1)),
            "expected modified file summary: {files:?}"
        );
        assert!(
            files.contains(&("added.txt".into(), 1, 0)),
            "expected added file summary: {files:?}"
        );
        assert!(
            files.contains(&("gone.txt".into(), 0, 2)),
            "expected deleted file summary: {files:?}"
        );
        assert!(
            !files.iter().any(|(p, _, _)| p == "keep.txt"),
            "untouched file must not appear in summary: {files:?}"
        );
    }

    #[test]
    fn summarize_diff_records_deleted_files_without_diff_git_header() {
        let raw = concat!(
            "--- a/removed.rs\n",
            "+++ /dev/null\n",
            "@@ -1,2 +0,0 @@\n",
            "-fn old() {}\n",
            "-fn gone() {}\n",
        );
        assert_eq!(summarize_diff(raw), vec![("removed.rs".into(), 0, 2)]);
    }

    #[test]
    fn format_untracked_file_diff_handles_text_empty_binary_and_summarize() {
        let dir = tempfile::tempdir().unwrap();
        let text_path = dir.path().join("note.txt");
        let empty_path = dir.path().join("empty.txt");
        let bin_path = dir.path().join("blob.bin");
        std::fs::write(&text_path, "hello\nworld\n").unwrap();
        std::fs::write(&empty_path, b"").unwrap();
        std::fs::write(&bin_path, b"\x00\x01\x02").unwrap();

        let text_lines = format_untracked_file_diff("note.txt", &text_path, 100).unwrap();
        let text_joined = text_lines.join("\n");
        assert!(text_joined.contains("diff --git a/note.txt b/note.txt"));
        assert!(text_joined.contains("+++ b/note.txt"));
        assert!(text_joined.contains("@@ -0,0 +1,2 @@"));
        assert!(text_joined.contains("+hello\n+world"));
        assert_eq!(
            summarize_diff(&text_joined),
            vec![("note.txt".into(), 2, 0)]
        );

        let empty_lines = format_untracked_file_diff("empty.txt", &empty_path, 100).unwrap();
        assert_eq!(
            empty_lines,
            vec!["diff --git a/empty.txt b/empty.txt", "new file mode 100644"]
        );
        assert_eq!(
            summarize_diff(&empty_lines.join("\n")),
            vec![("empty.txt".into(), 0, 0)]
        );

        let bin_lines = format_untracked_file_diff("blob.bin", &bin_path, 100).unwrap();
        assert!(
            bin_lines
                .iter()
                .any(|l| l.contains("Binary files /dev/null and b/blob.bin differ"))
        );
    }

    #[test]
    fn walk_project_tree_skips_submodule_git_trees() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("proj");
        let sub = project.join("vendor/sub");
        std::fs::create_dir_all(sub.join(".git")).unwrap();
        std::fs::create_dir_all(project.join("src")).unwrap();
        std::fs::write(sub.join("nested.txt"), "inside submodule").unwrap();
        std::fs::write(project.join("src/main.rs"), "fn main() {}").unwrap();

        let paths: Vec<_> = walk_project_tree(&project)
            .flatten()
            .filter(|e| e.file_type().is_some_and(|t| t.is_file()))
            .map(|e| e.path().strip_prefix(&project).unwrap().to_path_buf())
            .collect();
        assert_eq!(paths, vec![PathBuf::from("src/main.rs")]);
    }

    #[test]
    fn collect_untracked_diffs_rejects_traversal_and_absolute_paths() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside.txt");
        let root = dir.path().join("repo");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(&outside, "secret\n").unwrap();
        std::fs::write(root.join("safe.txt"), "ok\n").unwrap();

        let (paths, lines) =
            collect_untracked_diffs(&root, b"safe.txt\0../outside.txt\0/etc/passwd\0", 50);
        assert_eq!(paths, vec!["safe.txt".to_string()]);
        let joined = lines.join("\n");
        assert!(joined.contains("+++ b/safe.txt"), "{joined}");
        assert!(!joined.contains("secret"), "{joined}");
    }

    #[test]
    fn temp_index_dir_is_private_and_removed_on_drop() {
        let dir = TempIndexDir::create().expect("create temp index dir");
        let path = dir.0.clone();
        assert!(path.is_dir());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o700, "expected 0700 temp index dir, got {mode:o}");
        }
        drop(dir);
        assert!(!path.exists());
    }

    #[test]
    fn strip_inherited_git_env_clears_redirect_variables() {
        let mut cmd = std::process::Command::new("git");
        cmd.env("GIT_DIR", "/tmp/other.git")
            .env("GIT_COMMON_DIR", "/tmp/common.git");
        strip_inherited_git_env(&mut cmd);
        for key in [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_COMMON_DIR",
        ] {
            assert!(
                cmd.get_envs().any(|(k, v)| k == key && v.is_none()),
                "{key} must be explicitly removed"
            );
        }
    }

    #[test]
    fn branch_returns_current_branch_or_empty_for_non_repo() {
        let dir = tempfile::tempdir().unwrap();
        let non_repo = dir.path().join("plain");
        std::fs::create_dir_all(&non_repo).unwrap();
        assert_eq!(branch(&non_repo), "");

        let repo = dir.path().join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        assert!(
            std::process::Command::new("git")
                .args(["init", "-b", "main"])
                .current_dir(&repo)
                .output()
                .unwrap()
                .status
                .success()
        );
        // Unborn HEAD has no commits yet, so branch() treats exit failure as empty.
        assert_eq!(branch(&repo), "");

        std::fs::write(repo.join("a.txt"), "hello\n").unwrap();
        assert!(
            std::process::Command::new("git")
                .args(["add", "a.txt"])
                .current_dir(&repo)
                .output()
                .unwrap()
                .status
                .success()
        );
        assert!(
            std::process::Command::new("git")
                .args([
                    "-c",
                    "user.name=test",
                    "-c",
                    "user.email=test@example.com",
                    "commit",
                    "-m",
                    "init",
                ])
                .current_dir(&repo)
                .output()
                .unwrap()
                .status
                .success()
        );
        assert_eq!(branch(&repo), "main");
    }

    #[cfg(unix)]
    struct TestPidGuard(Vec<i32>);

    #[cfg(unix)]
    impl Drop for TestPidGuard {
        fn drop(&mut self) {
            unsafe extern "C" {
                fn kill(pid: i32, sig: i32) -> i32;
            }
            for &pid in &self.0 {
                if pid > 0 {
                    unsafe {
                        kill(pid, 9);
                    }
                }
            }
        }
    }

    #[cfg(unix)]
    fn process_alive(pid: i32) -> bool {
        unsafe extern "C" {
            fn kill(pid: i32, sig: i32) -> i32;
        }
        unsafe { kill(pid, 0) == 0 }
    }

    #[cfg(unix)]
    fn wait_until_pid_dead_sync(pid: i32) -> bool {
        for _ in 0..100 {
            if !process_alive(pid) {
                return true;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        false
    }

    #[cfg(unix)]
    async fn wait_until_pid_dead_async(pid: i32) -> bool {
        for _ in 0..100 {
            if !process_alive(pid) {
                return true;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        false
    }

    #[cfg(unix)]
    fn read_pids(path: &Path, expected: usize) -> Option<Vec<i32>> {
        let text = std::fs::read_to_string(path).ok()?;
        let pids: Vec<i32> = text
            .lines()
            .filter_map(|line| line.trim().parse::<i32>().ok())
            .collect();
        (pids.len() >= expected).then_some(pids)
    }

    #[cfg(unix)]
    fn wait_for_marker_sync(path: &Path, expected: usize) -> Vec<i32> {
        for _ in 0..150 {
            if let Some(pids) = read_pids(path, expected) {
                return pids;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        panic!("marker {} never reached {expected} pids", path.display());
    }

    #[cfg(unix)]
    async fn wait_for_marker_async(path: &Path, expected: usize) -> Vec<i32> {
        for _ in 0..150 {
            if let Some(pids) = read_pids(path, expected) {
                return pids;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        panic!("marker {} never reached {expected} pids", path.display());
    }

    #[cfg(unix)]
    fn sh_quote(path: &Path) -> String {
        format!("'{}'", path.display().to_string().replace('\'', "'\\''"))
    }

    #[cfg(unix)]
    fn write_stall_script(path: &Path, marker: &Path, touch_index_lock: bool, wait_in_shell: bool) {
        use std::os::unix::fs::PermissionsExt;
        let lock_line = if touch_index_lock {
            ": > \"$GIT_INDEX_FILE.lock\"\n"
        } else {
            ""
        };
        let wait_line = if wait_in_shell { "wait\n" } else { "" };
        let body = format!(
            "#!/bin/sh\n{lock_line}sleep 30 &\nchild=$!\nprintf '%s\\n%s\\n' \"$$\" \"$child\" > {0}.tmp\nmv {0}.tmp {0}\n{wait_line}",
            sh_quote(marker),
        );
        std::fs::write(path, body).unwrap();
        let mut perms = std::fs::metadata(path).unwrap().permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(path, perms).unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn run_bounded_timeout_kills_grandchild_and_clears_index_lock() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("proj");
        std::fs::create_dir_all(&project).unwrap();
        let store = SnapshotStore::open(&dir.path().join("data"), "prj_timeout")
            .await
            .unwrap();
        let cancel = tokio_util::sync::CancellationToken::new();

        for (idx, wait_in_shell) in [(1, true), (2, false)] {
            let marker = dir.path().join(format!("marker_{idx}.pids"));
            let script = dir.path().join(format!("stall_{idx}.sh"));
            write_stall_script(&script, &marker, true, wait_in_shell);
            let alias = format!("alias.stall=!{}", sh_quote(&script));

            let started = std::time::Instant::now();
            let err = store
                .run_bounded_with_timeout(
                    &project,
                    &["-c", &alias, "stall"],
                    &cancel,
                    std::time::Duration::from_millis(800),
                )
                .await
                .unwrap_err();
            assert!(err.contains("timed out"), "{err}");
            assert!(
                started.elapsed() < std::time::Duration::from_secs(5),
                "run_bounded_with_timeout wedged: {:?}",
                started.elapsed()
            );
            assert!(
                !store.index_lock().exists(),
                "index.lock survived timeout cleanup"
            );

            let pids = wait_for_marker_async(&marker, 2).await;
            let _guard = TestPidGuard(pids.clone());
            for pid in pids {
                assert!(
                    wait_until_pid_dead_async(pid).await,
                    "pid {pid} survived run_bounded timeout (wait_in_shell={wait_in_shell})"
                );
            }
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn run_bounded_drop_kills_grandchild_and_clears_index_lock() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("proj");
        std::fs::create_dir_all(&project).unwrap();
        let store = SnapshotStore::open(&dir.path().join("data"), "prj_drop")
            .await
            .unwrap();
        let cancel = tokio_util::sync::CancellationToken::new();

        let marker = dir.path().join("drop.pids");
        let script = dir.path().join("drop_stall.sh");
        write_stall_script(&script, &marker, true, true);
        let alias = format!("alias.stall=!{}", sh_quote(&script));

        let args = ["-c", alias.as_str(), "stall"];
        let pids = {
            let mut fut = Box::pin(store.run_bounded(&project, &args, &cancel));
            tokio::select! {
                biased;
                res = &mut fut => panic!("expected run_bounded to wait until dropped, got {res:?}"),
                pids = wait_for_marker_async(&marker, 2) => pids,
            }
        };
        let _guard = TestPidGuard(pids.clone());
        assert!(
            !store.index_lock().exists(),
            "index.lock survived dropped run_bounded future"
        );
        for pid in pids {
            assert!(
                wait_until_pid_dead_async(pid).await,
                "pid {pid} survived dropped run_bounded future"
            );
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn git_with_timeout_kills_grandchild_holding_stdout() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("proj");
        std::fs::create_dir_all(&project).unwrap();

        let marker = dir.path().join("git_timeout.pids");
        let script = dir.path().join("git_stall.sh");
        write_stall_script(&script, &marker, false, false);
        let alias = format!("alias.stall=!{}", sh_quote(&script));

        let started = std::time::Instant::now();
        let err = git_with_timeout(
            &["-c", &alias, "stall"],
            &project,
            std::time::Duration::from_millis(800),
        )
        .await
        .unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::TimedOut, "{err}");
        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "git_with_timeout wedged: {:?}",
            started.elapsed()
        );

        let pids = wait_for_marker_async(&marker, 2).await;
        let _guard = TestPidGuard(pids.clone());
        for pid in pids {
            assert!(
                wait_until_pid_dead_async(pid).await,
                "pid {pid} survived git_with_timeout"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn run_sync_git_with_timeout_kills_stalled_grandchild() {
        let dir = tempfile::tempdir().unwrap();
        for (idx, wait_in_shell) in [(1, true), (2, false)] {
            let marker = dir.path().join(format!("sync_{idx}.pids"));
            let script = dir.path().join(format!("sync_stall_{idx}.sh"));
            write_stall_script(&script, &marker, false, wait_in_shell);

            let mut cmd = std::process::Command::new(&script);
            cmd.current_dir(dir.path());
            let started = std::time::Instant::now();
            let err =
                run_sync_git_with_timeout(cmd, std::time::Duration::from_millis(800)).unwrap_err();
            assert_eq!(err.kind(), std::io::ErrorKind::TimedOut, "{err}");
            assert!(
                started.elapsed() < std::time::Duration::from_secs(5),
                "run_sync_git_with_timeout wedged: {:?}",
                started.elapsed()
            );

            let pids = wait_for_marker_sync(&marker, 2);
            let _guard = TestPidGuard(pids.clone());
            for pid in pids {
                assert!(
                    wait_until_pid_dead_sync(pid),
                    "pid {pid} survived run_sync_git_with_timeout (wait_in_shell={wait_in_shell})"
                );
            }
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn sync_and_async_git_cap_runaway_output() {
        let cmd_str =
            "head -c 65536 /dev/zero | tr '\\0' 'A'; head -c 65536 /dev/zero | tr '\\0' 'B' >&2";

        let mut sync_cmd = std::process::Command::new("/bin/sh");
        sync_cmd.args(["-c", cmd_str]);
        let sync_out =
            run_sync_git_with_limits(sync_cmd, None, std::time::Duration::from_secs(5), 512)
                .unwrap();
        assert!(sync_out.status.success());
        assert_eq!(sync_out.stdout.len(), 512);
        assert_eq!(sync_out.stderr.len(), 512);
        assert!(sync_out.stdout.iter().all(|&b| b == b'A'));
        assert!(sync_out.stderr.iter().all(|&b| b == b'B'));

        let mut async_cmd = tokio::process::Command::new("/bin/sh");
        async_cmd.args(["-c", cmd_str]);
        let async_out = run_async_cmd_with_timeout(
            async_cmd,
            std::time::Duration::from_secs(5),
            None,
            None,
            512,
        )
        .await
        .unwrap();
        assert!(async_out.status.success());
        assert_eq!(async_out.stdout.len(), 512);
        assert_eq!(async_out.stderr.len(), 512);
        assert!(async_out.stdout.iter().all(|&b| b == b'A'));
        assert!(async_out.stderr.iter().all(|&b| b == b'B'));
    }

    #[cfg(unix)]
    #[test]
    fn run_sync_git_with_input_timeout_feeds_stdin_and_kills_stalled_group() {
        let cat_cmd = std::process::Command::new("/bin/cat");
        let out = run_sync_git_with_input_timeout(
            cat_cmd,
            Some(b"hello patch\n"),
            std::time::Duration::from_secs(5),
        )
        .unwrap();
        assert!(out.status.success());
        assert_eq!(out.stdout, b"hello patch\n");

        let dir = tempfile::tempdir().unwrap();
        let marker = dir.path().join("stdin_stall.pids");
        let script = dir.path().join("stdin_stall.sh");
        write_stall_script(&script, &marker, false, true);

        // Large payload (> pipe buffer) proves stdin writer thread never blocks the timeout.
        let big_input = vec![b'x'; 512 * 1024];
        let mut stall_cmd = std::process::Command::new(&script);
        stall_cmd.current_dir(dir.path());
        let started = std::time::Instant::now();
        let err = run_sync_git_with_input_timeout(
            stall_cmd,
            Some(&big_input),
            std::time::Duration::from_millis(800),
        )
        .unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::TimedOut, "{err}");
        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "run_sync_git_with_input_timeout wedged: {:?}",
            started.elapsed()
        );

        let pids = wait_for_marker_sync(&marker, 2);
        let _guard = TestPidGuard(pids.clone());
        for pid in pids {
            assert!(
                wait_until_pid_dead_sync(pid),
                "pid {pid} survived run_sync_git_with_input_timeout"
            );
        }
    }
}
