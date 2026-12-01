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

pub async fn git(args: &[&str], cwd: &Path) -> Result<std::process::Output, std::io::Error> {
    let mut cmd = tokio::process::Command::new("git");
    cmd.args(args).current_dir(cwd);
    strip_inherited_git_env(cmd.as_std_mut());
    cmd.output().await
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
            cmd.output().await.map_err(|e| e.to_string())?;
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

    /// Run a shadow-git subcommand, returning its output or git's stderr.
    async fn run_ok(&self, project: &Path, args: &[&str]) -> Result<std::process::Output, String> {
        let mut cmd = tokio::process::Command::new("git");
        cmd.args([
            "-c",
            &format!("core.excludesFile={}", self.excludes.display()),
        ]);
        cmd.args(args);
        self.env(project, &mut cmd);
        let out = cmd.output().await.map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!(
                "git {}: {}",
                args.first().copied().unwrap_or(""),
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        Ok(out)
    }

    /// `run_ok`, but bounded by [`SNAPSHOT_CMD_TIMEOUT`] and `cancel`.
    ///
    /// `kill_on_drop` matters: tokio does not kill a spawned child when the
    /// `output()` future is dropped, so without it a timed-out or cancelled
    /// `git add` would keep hashing in the background. The kill leaves
    /// `index.lock` behind — remove it here (the session's per-project lock
    /// serializes our writers, so the lock can only be ours) or every later
    /// snapshot fails with "index.lock exists".
    async fn run_bounded(
        &self,
        project: &Path,
        args: &[&str],
        cancel: &tokio_util::sync::CancellationToken,
    ) -> Result<std::process::Output, String> {
        let mut cmd = tokio::process::Command::new("git");
        cmd.args([
            "-c",
            &format!("core.excludesFile={}", self.excludes.display()),
        ]);
        cmd.args(args);
        self.env(project, &mut cmd);
        cmd.kill_on_drop(true);
        let out = tokio::select! {
            out = cmd.output() => out.map_err(|e| e.to_string()),
            _ = tokio::time::sleep(SNAPSHOT_CMD_TIMEOUT) => {
                Err(format!("git {} timed out", args.first().copied().unwrap_or("")))
            }
            _ = cancel.cancelled() => Err("cancelled".to_string()),
        };
        let out = match out {
            Ok(out) => out,
            Err(e) => {
                let _ = std::fs::remove_file(self.index_lock());
                return Err(e);
            }
        };
        if !out.status.success() {
            return Err(format!(
                "git {}: {}",
                args.first().copied().unwrap_or(""),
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
        let out = cmd.output().await.ok()?;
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
    cmd.output()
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
            .env("GIT_INDEX_FILE", &idx)
            .output()
            .map_err(|e| e.to_string())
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
}
