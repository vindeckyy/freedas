//! Local OS sandbox backends (macOS sandbox-exec, Linux bubblewrap).

use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct SandboxPolicy {
    pub read: Vec<PathBuf>,
    pub write: Vec<PathBuf>,
    pub network: String,
    pub env_allowlist: Vec<String>,
    pub timeout_ms: u64,
    pub cwd: Option<PathBuf>,
    /// Escape hatch for platforms where filtered read rules break `sandbox-exec`.
    pub allow_all_reads: bool,
}

impl SandboxPolicy {
    /// Build a sandbox policy from a named mode (`read-only`, `workspace-write`,
    /// or `full-access`). Returns `None` for `full-access` (unsandboxed).
    pub fn for_mode(
        mode: &str,
        project_root: &Path,
        extra_writable: &[PathBuf],
        network: &str,
        timeout_ms: u64,
    ) -> Option<Self> {
        let root = project_root
            .canonicalize()
            .unwrap_or_else(|_| project_root.to_path_buf());
        let mode = mode.trim();
        if mode.eq_ignore_ascii_case("full-access")
            || mode.eq_ignore_ascii_case("danger-full-access")
        {
            None
        } else if mode.eq_ignore_ascii_case("read-only") || mode.eq_ignore_ascii_case("readonly") {
            Some(Self {
                read: vec![root.clone()],
                write: Vec::new(),
                network: network.to_string(),
                env_allowlist: Vec::new(),
                timeout_ms,
                cwd: Some(root),
                allow_all_reads: false,
            })
        } else {
            let mut write = vec![root.clone()];
            for extra in extra_writable {
                let canon = extra.canonicalize().unwrap_or_else(|_| extra.clone());
                if !write.contains(&canon) {
                    write.push(canon);
                }
            }
            Some(Self {
                read: vec![root.clone()],
                write,
                network: network.to_string(),
                env_allowlist: Vec::new(),
                timeout_ms,
                cwd: Some(root),
                allow_all_reads: false,
            })
        }
    }
}

/// Readable regardless of policy: the toolchain needs them to start.
const SYSTEM_READ_PATHS: &[&str] = &[
    "/usr",
    "/bin",
    "/sbin",
    "/System",
    "/Library",
    "/Library/Developer",
    "/Applications/Xcode.app",
    "/var/select",
    "/private/var/select",
    "/opt/homebrew",
    "/usr/local",
    "/etc",
    "/private/etc",
    "/dev",
    "/tmp",
    "/private/tmp",
];

/// The explicit opt-out shared by bash, patch, and the standards gate.
pub fn opted_out() -> bool {
    std::env::var("FREEDAS_EXPERIMENTAL_SANDBOX")
        .map(|v| v == "false" || v == "0")
        .unwrap_or(false)
}

pub fn available() -> bool {
    which("sandbox-exec").is_some() || bwrap_works()
}

pub fn status() -> String {
    if opted_out() {
        "disabled (FREEDAS_EXPERIMENTAL_SANDBOX)".into()
    } else if which("sandbox-exec").is_some() {
        "sandbox-exec".into()
    } else if bwrap_works() {
        "bubblewrap".into()
    } else {
        "unavailable".into()
    }
}

const PROCESS_REAP_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(200);
const BWRAP_PROBE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(3);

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

/// Poll `try_wait()` up to `timeout` so killed processes do not linger as zombies.
fn reap_child_bounded(child: &mut std::process::Child, timeout: std::time::Duration) {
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

/// RAII cleanup guard for spawned child processes and their Unix process group.
/// Kills the process group and boundedly reaps the immediate child on timeout,
/// early error, or drop.
struct ProcessGroupGuard {
    child: Option<std::process::Child>,
    pgid: Option<u32>,
}

impl ProcessGroupGuard {
    fn new(child: std::process::Child) -> Self {
        let pgid = Some(child.id());
        Self {
            child: Some(child),
            pgid,
        }
    }

    fn child_mut(&mut self) -> Option<&mut std::process::Child> {
        self.child.as_mut()
    }

    /// Clear the `Child` handle once `try_wait()` has already reaped it,
    /// keeping `pgid` armed until pipe readers reach EOF.
    fn disarm_child_only(&mut self) {
        self.child = None;
    }

    fn disarm_all(&mut self) {
        self.pgid = None;
        self.child = None;
    }

    fn kill_and_reap_now(&mut self) {
        let pid = self
            .pgid
            .take()
            .or_else(|| self.child.as_ref().map(std::process::Child::id));
        if let Some(pid) = pid {
            kill_process_group(pid);
        }
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            reap_child_bounded(&mut child, PROCESS_REAP_TIMEOUT);
        }
    }
}

impl Drop for ProcessGroupGuard {
    fn drop(&mut self) {
        self.kill_and_reap_now();
    }
}

fn bwrap_probe_command(bwrap: &Path) -> std::process::Command {
    let mut cmd = std::process::Command::new(bwrap);
    cmd.args([
        "--die-with-parent",
        "--unshare-all",
        "--ro-bind",
        "/",
        "/",
        "--",
        "/bin/true",
    ]);
    cmd
}

fn probe_bwrap_command(mut cmd: std::process::Command, timeout: std::time::Duration) -> bool {
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let child = match cmd.spawn() {
        Ok(c) => c,
        Err(_) => return false,
    };
    let mut guard = ProcessGroupGuard::new(child);
    // A wedged namespace setup must not hang session start.
    let deadline = std::time::Instant::now().checked_add(timeout);
    let mut poll_ms = 2u64;
    loop {
        let Some(child) = guard.child_mut() else {
            return false;
        };
        match child.try_wait() {
            Ok(Some(s)) => {
                guard.disarm_all();
                return s.success();
            }
            Ok(None) => {
                let now = std::time::Instant::now();
                if let Some(d) = deadline
                    && now >= d
                {
                    guard.kill_and_reap_now();
                    return false;
                }
                let step = std::time::Duration::from_millis(poll_ms);
                let sleep_dur = match deadline {
                    Some(d) => step.min(d - now),
                    None => step,
                };
                std::thread::sleep(sleep_dur);
                poll_ms = (poll_ms * 2).min(10);
            }
            Err(_) => {
                guard.kill_and_reap_now();
                return false;
            }
        }
    }
}

/// bwrap can be installed yet unable to sandbox: kernels with unprivileged
/// user namespaces disabled, AppArmor restrictions, or containers without
/// CAP_NET_ADMIN reject the namespace setup at run time. Probe once per
/// process so "installed but denied" reports as unavailable, which lets
/// callers apply their fail-closed or best-effort path correctly.
fn bwrap_works() -> bool {
    static OK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OK.get_or_init(|| {
        let Some(bwrap) = which("bwrap") else {
            return false;
        };
        probe_bwrap_command(bwrap_probe_command(&bwrap), BWRAP_PROBE_TIMEOUT)
    })
}

/// Only an executable regular file counts; a directory named like the tool
/// must not make the sandbox look available.
fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let cand = dir.join(name);
        if is_executable_file(&cand) {
            return Some(cand);
        }
    }
    None
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn esc(p: &Path) -> String {
    // Escape the SBPL string-breakout characters plus control characters so a
    // path containing e.g. a newline cannot splice in an extra profile rule.
    let mut out = String::new();
    for c in p.to_string_lossy().chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            c if c.is_control() => out.push_str(&format!("\\x{:02x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn network_allowed(network: &str) -> bool {
    network == "allow"
}

fn push_unique_with_canon(paths: &mut Vec<PathBuf>, p: PathBuf) {
    let canon = std::fs::canonicalize(&p).ok();
    if !paths.contains(&p) {
        paths.push(p);
    }
    if let Some(canon) = canon
        && !paths.contains(&canon)
    {
        paths.push(canon);
    }
}

fn toolchain_paths_from(
    home: Option<&Path>,
    cargo_home: Option<&Path>,
    rustup_home: Option<&Path>,
) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(home_path) = home.filter(|h| !h.as_os_str().is_empty()) {
        let canon_home =
            std::fs::canonicalize(home_path).unwrap_or_else(|_| home_path.to_path_buf());
        for sub in [".cargo", ".rustup", ".local/bin"] {
            push_unique_with_canon(&mut paths, home_path.join(sub));
            if canon_home != home_path {
                push_unique_with_canon(&mut paths, canon_home.join(sub));
            }
        }
    }
    for val in [cargo_home, rustup_home].into_iter().flatten() {
        if !val.as_os_str().is_empty() {
            push_unique_with_canon(&mut paths, val.to_path_buf());
        }
    }
    paths
}

fn toolchain_paths() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let cargo_home = std::env::var_os("CARGO_HOME").map(PathBuf::from);
    let rustup_home = std::env::var_os("RUSTUP_HOME").map(PathBuf::from);
    toolchain_paths_from(
        home.as_deref(),
        cargo_home.as_deref(),
        rustup_home.as_deref(),
    )
}

fn git_user_read_paths_from(home: Option<&Path>) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let mut literals = Vec::new();
    let mut subpaths = Vec::new();
    let Some(home_path) = home.filter(|h| !h.as_os_str().is_empty()) else {
        return (literals, subpaths);
    };
    let canon_home = std::fs::canonicalize(home_path).unwrap_or_else(|_| home_path.to_path_buf());
    let mut homes = vec![home_path.to_path_buf()];
    if !homes.contains(&canon_home) {
        homes.push(canon_home);
    }
    for h in homes {
        for file in [".gitconfig", ".gitignore"] {
            let p = h.join(file);
            if !literals.contains(&p) {
                literals.push(p);
            }
        }
        let cfg_git = h.join(".config/git");
        if !subpaths.contains(&cfg_git) {
            subpaths.push(cfg_git);
        }
    }
    (literals, subpaths)
}

fn git_user_read_paths() -> (Vec<PathBuf>, Vec<PathBuf>) {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    git_user_read_paths_from(home.as_deref())
}

fn user_darwin_folder() -> Option<PathBuf> {
    let tmp = std::env::temp_dir();
    let canon = std::fs::canonicalize(&tmp).unwrap_or(tmp);
    let prefix = Path::new("/private/var/folders");
    let rel = canon.strip_prefix(prefix).ok()?;
    let mut comps = rel.components();
    let bucket = comps.next()?;
    let hash = comps.next()?;
    Some(prefix.join(bucket).join(hash))
}

fn push_prot_path(out: &mut Vec<PathBuf>, p: PathBuf) {
    if !out.contains(&p) {
        out.push(p.clone());
    }
    if let Ok(canon) = std::fs::canonicalize(&p)
        && !out.contains(&canon)
    {
        out.push(canon);
    }
}

/// Sensitive repository and agent control paths inside writable roots:
/// `.git` (plus worktree `gitdir:` target and `commondir`) and `.freedas`
/// (`hooks`, `agents`, `plugins`).
fn protected_write_subpaths(write_roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for root in write_roots {
        let git_path = root.join(".git");
        push_prot_path(&mut out, git_path.clone());
        const MAX_GITDIR_FILE_BYTES: usize = 64 * 1024;
        if std::fs::symlink_metadata(&git_path)
            .is_ok_and(|m| m.is_file() && !m.file_type().is_symlink())
            && let Ok(text) = freedas_core::read_capped_utf8(&git_path, MAX_GITDIR_FILE_BYTES, true)
            && let Some(raw) = text
                .lines()
                .find_map(|l| l.trim().strip_prefix("gitdir:").map(str::trim))
                .filter(|s| !s.is_empty())
        {
            let target = Path::new(raw);
            let resolved = if target.is_relative() {
                root.join(target)
            } else {
                target.to_path_buf()
            };
            push_prot_path(&mut out, resolved.clone());
            let commondir = resolved.join("commondir");
            if std::fs::symlink_metadata(&commondir)
                .is_ok_and(|m| m.is_file() && !m.file_type().is_symlink())
                && let Ok(common_raw) =
                    freedas_core::read_capped_utf8(&commondir, MAX_GITDIR_FILE_BYTES, true)
            {
                let trimmed = common_raw.trim();
                if !trimmed.is_empty() {
                    let common_p = Path::new(trimmed);
                    let common_resolved = if common_p.is_relative() {
                        resolved.join(common_p)
                    } else {
                        common_p.to_path_buf()
                    };
                    push_prot_path(&mut out, common_resolved);
                }
            }
        }
        let freedas_dir = root.join(".freedas");
        push_prot_path(&mut out, freedas_dir.clone());
        for sub in ["hooks", "agents", "plugins"] {
            let sub_path = freedas_dir.join(sub);
            if sub_path.exists() {
                push_prot_path(&mut out, sub_path);
            }
        }
    }
    out
}

/// Generate a macOS sandbox profile.
///
/// Note: `/tmp` and `/private/tmp` are shared scratch on macOS.
/// `sandbox-exec` cannot bind-mount a private tmpfs the way bwrap does on
/// Linux, so per-run tmp isolation (a fresh dir under a policy write root
/// exported via `TMPDIR`) is caller-side and out of scope here.
pub fn macos_profile(policy: &SandboxPolicy) -> String {
    let mut s = String::from("(version 1)\n(deny default)\n");
    let toolchains = toolchain_paths();
    let (git_literals, git_subpaths) = git_user_read_paths();
    let darwin_folder = user_darwin_folder();
    // Allow process-exec across system, toolchain, and workspace paths
    // (matching Seatbelt base policy); `file-read*`, `file-write*`, and
    // `network*` rules bound filesystem and network access.
    s.push_str("(allow process-exec)\n");
    s.push_str("(allow process-fork)\n");
    if policy.allow_all_reads {
        eprintln!("freedas: sandbox: allowing all file reads because allow_all_reads is set");
        s.push_str("(allow file-read*)\n");
    } else {
        // Metadata-only stat/lstat lets realpath/getcwd and missing-dotfile
        // probes receive ENOENT instead of EPERM without exposing contents.
        s.push_str("(allow file-read-metadata)\n");
        s.push_str("(allow file-read*");
        for p in SYSTEM_READ_PATHS {
            s.push_str(&format!(" (subpath \"{p}\")"));
        }
        if let Some(df) = &darwin_folder {
            s.push_str(&format!(" (subpath \"{}\")", esc(df)));
        }
        for p in toolchains.iter().chain(git_subpaths.iter()) {
            s.push_str(&format!(" (subpath \"{}\")", esc(p)));
        }
        for p in policy.read.iter().chain(policy.write.iter()) {
            s.push_str(&format!(" (subpath \"{}\")", esc(p)));
        }
        // Resolve /var -> private/var symlink for /var/select/developer_dir and
        // allow read-only access to non-secret user git configuration.
        s.push_str(" (literal \"/var\")");
        for p in &git_literals {
            s.push_str(&format!(" (literal \"{}\")", esc(p)));
        }
        s.push_str(")\n");
        // Seatbelt denies lookup at every unlisted ancestor, so startup/getcwd
        // fails without traversal rights. Literal file-read-data on a directory
        // exposes only names for traversal, not contents outside policy roots.
        let mut literals = vec![
            "/".to_string(),
            "/private".to_string(),
            "/private/var".to_string(),
            "/var".to_string(),
        ];
        for p in policy
            .read
            .iter()
            .chain(policy.write.iter())
            .chain(toolchains.iter())
            .chain(git_subpaths.iter())
            .chain(darwin_folder.iter())
        {
            let canon = std::fs::canonicalize(p).unwrap_or_else(|_| p.clone());
            for anc in canon.ancestors().chain(p.ancestors()) {
                literals.push(esc(anc));
            }
        }
        literals.sort();
        literals.dedup();
        for dir in &literals {
            s.push_str(&format!("(allow file-read-data (literal \"{dir}\"))\n"));
        }
    }
    // Host-shared /tmp writes are denied: callers export a per-run TMPDIR
    // (added as a write root) so staged data is not visible cross-run.
    // Only the user's own Darwin temp/cache bucket under /private/var/folders
    // (not the shared parent) stays writable when present. Null devices remain
    // writable so git and shell redirections (`>/dev/null`) succeed.
    s.push_str(
        "(allow file-write* (literal \"/dev/null\") (literal \"/dev/zero\") (literal \"/dev/dtracehelper\")",
    );
    if let Some(df) = &darwin_folder {
        s.push_str(&format!(" (subpath \"{}\")", esc(df)));
    }
    for p in &policy.write {
        s.push_str(&format!(" (subpath \"{}\")", esc(p)));
    }
    s.push_str(")\n");
    // Protect `.git` (including worktree gitdir/commondir) and `.freedas` inside
    // writable roots using both `(subpath ...)` and `(literal ...)` so neither
    // existing contents nor first-time `mkdir` / symlink replacement succeeds.
    for prot in protected_write_subpaths(&policy.write) {
        let escaped = esc(&prot);
        s.push_str(&format!(
            "(deny file-write* (subpath \"{escaped}\"))\n(deny file-write* (literal \"{escaped}\"))\n"
        ));
    }
    s.push_str(
        "(allow sysctl-read \
         (sysctl-name-prefix \"hw.\") \
         (sysctl-name-prefix \"kern.\") \
         (sysctl-name-prefix \"machdep.\") \
         (sysctl-name-prefix \"vm.\") \
         (sysctl-name-prefix \"sysctl.\") \
         (sysctl-name-prefix \"net.routetable.\"))\n",
    );
    s.push_str(
        "(allow mach-lookup \
         (global-name \"com.apple.system.opendirectoryd.libinfo\") \
         (global-name \"com.apple.system.logger\") \
         (global-name \"com.apple.system.notification_center\") \
         (global-name \"com.apple.CoreServices.coreservicesd\") \
         (global-name \"com.apple.DiskArbitration.diskarbitrationd\") \
         (global-name \"com.apple.SecurityServer\") \
         (global-name \"com.apple.TrustEvaluationAgent\") \
         (global-name \"com.apple.securityd\") \
         (global-name \"com.apple.PowerManagement.control\") \
         (global-name \"com.apple.distributed_notifications@Uv3\")",
    );
    if network_allowed(&policy.network) {
        s.push_str(
            " (global-name \"com.apple.dnssd.service\") \
             (global-name \"com.apple.SystemConfiguration.configd\")",
        );
    }
    s.push_str(")\n");
    if network_allowed(&policy.network) {
        s.push_str("(allow network*)\n");
    } else {
        s.push_str("(deny network*)\n");
    }
    s
}

fn bwrap_ro_covered(p: &Path, policy: &SandboxPolicy, write_canons: &[PathBuf]) -> bool {
    let p_canon = std::fs::canonicalize(p).ok();
    policy
        .write
        .iter()
        .chain(write_canons.iter())
        .any(|w| p.starts_with(w) || p_canon.as_ref().is_some_and(|c| c.starts_with(w)))
        || p == Path::new("/tmp")
        || p.starts_with("/usr")
        || p.starts_with("/bin")
        || p.starts_with("/sbin")
        || p.starts_with("/lib")
        || p.starts_with("/lib64")
        || p.starts_with("/etc")
        || p.starts_with("/proc")
        || p.starts_with("/dev")
}

#[derive(Debug)]
struct ActiveSyntheticEntry {
    key: PathBuf,
    path: PathBuf,
}

/// Guards empty mountpoint directories created by bubblewrap (`--tmpfs` on
/// missing protected subpaths such as `.git` or `.freedas`). Dropping or
/// calling [`SyntheticMountGuard::cleanup`] removes only newly created empty
/// directories after all active overlapping guards finish, never touching
/// pre-existing or non-empty directories.
#[derive(Debug, Default)]
pub struct SyntheticMountGuard {
    entries: Vec<ActiveSyntheticEntry>,
}

static ACTIVE_SYNTHETIC_MOUNTS: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<PathBuf, usize>>,
> = std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::HashMap::new()));

fn synthetic_mount_key(path: &Path) -> PathBuf {
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => std::fs::canonicalize(parent)
            .unwrap_or_else(|_| parent.to_path_buf())
            .join(name),
        _ => path.to_path_buf(),
    }
}

impl SyntheticMountGuard {
    fn acquire(paths: Vec<PathBuf>) -> Self {
        if paths.is_empty() {
            return Self::default();
        }
        let mut active = ACTIVE_SYNTHETIC_MOUNTS
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let mut entries = Vec::with_capacity(paths.len());
        for path in paths {
            let key = synthetic_mount_key(&path);
            if entries.iter().any(|e: &ActiveSyntheticEntry| e.key == key) {
                continue;
            }
            *active.entry(key.clone()).or_insert(0) += 1;
            entries.push(ActiveSyntheticEntry { key, path });
        }
        Self { entries }
    }

    /// Newly tracked synthetic mountpoint paths pending post-exit cleanup.
    pub fn tracked_paths(&self) -> Vec<&Path> {
        self.entries.iter().map(|e| e.path.as_path()).collect()
    }

    /// Remove any tracked empty mountpoint directories created during the
    /// sandboxed run once no active guard in this process still references them.
    pub fn cleanup(&mut self) {
        let entries = std::mem::take(&mut self.entries);
        if entries.is_empty() {
            return;
        }
        let mut active = ACTIVE_SYNTHETIC_MOUNTS
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        for entry in entries.into_iter().rev() {
            let remove_now = match active.get_mut(&entry.key) {
                Some(count) if *count > 1 => {
                    *count -= 1;
                    false
                }
                Some(_) => {
                    active.remove(&entry.key);
                    true
                }
                None => true,
            };
            if remove_now
                && let Ok(meta) = std::fs::symlink_metadata(&entry.path)
                && meta.file_type().is_dir()
            {
                let _ = std::fs::remove_dir(&entry.path);
            }
        }
    }
}

impl Drop for SyntheticMountGuard {
    fn drop(&mut self) {
        self.cleanup();
    }
}

fn bwrap_command_with_mounts(
    policy: &SandboxPolicy,
    program: &str,
    args: &[&str],
    home: Option<&Path>,
    cargo_home: Option<&Path>,
    rustup_home: Option<&Path>,
    check_active: bool,
) -> (Vec<String>, Vec<PathBuf>) {
    let mut out = vec![
        "bwrap".to_string(),
        "--die-with-parent".to_string(),
        "--unshare-all".to_string(),
    ];
    if network_allowed(&policy.network) {
        out.push("--share-net".to_string());
    }
    for base in ["/usr", "/bin", "/sbin"] {
        out.push("--ro-bind".to_string());
        out.push(base.to_string());
        out.push(base.to_string());
    }
    // /lib and /lib64 differ per distro; -try keeps bwrap working where absent.
    for base in ["/lib", "/lib64"] {
        out.push("--ro-bind-try".to_string());
        out.push(base.to_string());
        out.push(base.to_string());
    }
    // /etc is needed for nsswitch.conf, passwd, TLS certs, and /etc/gitconfig.
    out.push("--ro-bind".to_string());
    out.push("/etc".to_string());
    out.push("/etc".to_string());
    out.push("--proc".to_string());
    out.push("/proc".to_string());
    out.push("--dev".to_string());
    out.push("/dev".to_string());
    let tmp_write = policy.write.iter().any(|w| w == Path::new("/tmp"));
    if !tmp_write {
        out.push("--tmpfs".to_string());
        out.push("/tmp".to_string());
    }
    let write_canons: Vec<PathBuf> = policy
        .write
        .iter()
        .map(|w| std::fs::canonicalize(w).unwrap_or_else(|_| w.clone()))
        .collect();
    let mut ro_binds: Vec<PathBuf> = Vec::new();
    let mut push_ro = |p: PathBuf| {
        if !p.is_absolute() || bwrap_ro_covered(&p, policy, &write_canons) || ro_binds.contains(&p)
        {
            return;
        }
        if ro_binds.iter().any(|r| p.starts_with(r)) {
            if p.is_symlink()
                && let Ok(canon) = std::fs::canonicalize(&p)
                && !bwrap_ro_covered(&canon, policy, &write_canons)
                && !ro_binds.contains(&canon)
                && !ro_binds.iter().any(|r| canon.starts_with(r))
            {
                ro_binds.push(canon);
            }
            return;
        }
        ro_binds.push(p);
    };
    for p in &policy.read {
        push_ro(p.clone());
    }
    let toolchains = toolchain_paths_from(home, cargo_home, rustup_home);
    let (git_literals, git_subpaths) = git_user_read_paths_from(home);
    for p in toolchains
        .into_iter()
        .chain(git_subpaths)
        .chain(git_literals)
    {
        push_ro(p);
    }
    for p in &ro_binds {
        out.push("--ro-bind-try".to_string());
        out.push(p.to_string_lossy().to_string());
        out.push(p.to_string_lossy().to_string());
    }
    for p in &policy.write {
        out.push("--bind".to_string());
        out.push(p.to_string_lossy().to_string());
        out.push(p.to_string_lossy().to_string());
    }
    // Protect `.git` (including worktree gitdir/commondir) and `.freedas`
    // inside all writable roots after binding them so a later overlapping
    // writable root cannot re-expose an earlier protected directory.
    // Non-existent subpaths still receive a read-only `555` tmpfs mount so a
    // sandboxed command cannot create `.freedas/hooks.json` or `.git/hooks`,
    // and are tracked for post-exit cleanup when bwrap creates empty mountpoints.
    let mut synthetic_mounts = Vec::new();
    for prot in protected_write_subpaths(&policy.write) {
        let prot_s = prot.to_string_lossy().to_string();
        let active_synthetic = check_active
            && ACTIVE_SYNTHETIC_MOUNTS
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .contains_key(&synthetic_mount_key(&prot));
        if std::fs::symlink_metadata(&prot).is_ok() && !active_synthetic {
            out.push("--ro-bind".to_string());
            out.push(prot_s.clone());
            out.push(prot_s);
        } else {
            out.push("--perms".to_string());
            out.push("555".to_string());
            out.push("--tmpfs".to_string());
            out.push(prot_s.clone());
            out.push("--remount-ro".to_string());
            out.push(prot_s);
            synthetic_mounts.push(prot);
        }
    }
    if let Some(cwd) = &policy.cwd {
        // Canonicalize so `proj/../proj` or a symlinked cwd cannot pass a
        // lexical prefix check that the kernel would resolve differently.
        let canon = std::fs::canonicalize(cwd).unwrap_or_else(|_| cwd.clone());
        let allowed_roots = policy.write.iter().chain(policy.read.iter()).any(|root| {
            canon.starts_with(root)
                || std::fs::canonicalize(root)
                    .ok()
                    .is_some_and(|rc| canon.starts_with(&rc))
        });
        if allowed_roots {
            out.push("--chdir".to_string());
            out.push(cwd.to_string_lossy().to_string());
        }
    }
    out.push("--".to_string());
    out.push(program.to_string());
    out.extend(args.iter().map(|a| a.to_string()));
    (out, synthetic_mounts)
}

#[cfg(test)]
fn bwrap_command(policy: &SandboxPolicy, program: &str, args: &[&str]) -> Vec<String> {
    bwrap_command_with(policy, program, args, None, None, None)
}

fn bwrap_command_with(
    policy: &SandboxPolicy,
    program: &str,
    args: &[&str],
    home: Option<&Path>,
    cargo_home: Option<&Path>,
    rustup_home: Option<&Path>,
) -> Vec<String> {
    bwrap_command_with_mounts(policy, program, args, home, cargo_home, rustup_home, false).0
}

/// Wrap a command with the platform sandbox and return a cleanup guard for
/// any synthetic mountpoint directories created by bubblewrap on Linux.
/// Callers must hold the returned guard until the sandboxed child exits.
pub fn wrap_command_with_cleanup(
    policy: &SandboxPolicy,
    program: &str,
    args: &[&str],
) -> Option<(Vec<String>, SyntheticMountGuard)> {
    if which("sandbox-exec").is_some() {
        let profile = macos_profile(policy);
        let mut out = vec![
            "sandbox-exec".to_string(),
            "-p".to_string(),
            profile,
            "--".to_string(),
            program.to_string(),
        ];
        out.extend(args.iter().map(|a| a.to_string()));
        Some((out, SyntheticMountGuard::default()))
    } else if bwrap_works() {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let cargo_home = std::env::var_os("CARGO_HOME").map(PathBuf::from);
        let rustup_home = std::env::var_os("RUSTUP_HOME").map(PathBuf::from);
        let (argv, missing) = bwrap_command_with_mounts(
            policy,
            program,
            args,
            home.as_deref(),
            cargo_home.as_deref(),
            rustup_home.as_deref(),
            true,
        );
        Some((argv, SyntheticMountGuard::acquire(missing)))
    } else {
        None
    }
}

/// Wrap a command with the platform sandbox. `None` means no backend is
/// available; the caller must warn and decide what to do.
pub fn wrap_command(policy: &SandboxPolicy, program: &str, args: &[&str]) -> Option<Vec<String>> {
    wrap_command_with_cleanup(policy, program, args).map(|(argv, _)| argv)
}

/// Format the effective sandbox profile or command wrapper for `--print-profile`.
pub fn format_profile(policy: &SandboxPolicy) -> String {
    if which("sandbox-exec").is_some() || cfg!(target_os = "macos") {
        macos_profile(policy)
    } else {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let cargo_home = std::env::var_os("CARGO_HOME").map(PathBuf::from);
        let rustup_home = std::env::var_os("RUSTUP_HOME").map(PathBuf::from);
        bwrap_command_with(
            policy,
            "<program>",
            &["..."],
            home.as_deref(),
            cargo_home.as_deref(),
            rustup_home.as_deref(),
        )
        .join(" ")
    }
}

fn contains_any_ci(haystack: &str, needles: &[&str]) -> bool {
    needles
        .iter()
        .any(|needle| freedas_core::contains_ascii_ci(haystack, needle))
}

/// Extract an actionable hint when Seatbelt (`sandbox-exec`) or `bwrap` blocks
/// an operation. Returns `None` for normal non-permission failures or exit 0.
pub fn diagnose_sandbox_denial(stderr: &str, exit_code: impl Into<Option<i32>>) -> Option<String> {
    let code = exit_code.into();
    if code == Some(0) {
        return None;
    }

    let has_bwrap = freedas_core::contains_ascii_ci(stderr, "bwrap:");
    let has_seatbelt = contains_any_ci(stderr, &["sandbox-exec:", "seatbelt"]);
    let has_perm_err = contains_any_ci(
        stderr,
        &[
            "operation not permitted",
            "permission denied",
            "read-only file system",
            "eperm",
            "eacces",
            "erofs",
            "sandbox deny",
        ],
    );
    let has_net_err = (has_perm_err
        || contains_any_ci(
            stderr,
            &[
                "network is unreachable",
                "could not resolve host",
                "name or service not known",
            ],
        ))
        && contains_any_ci(
            stderr,
            &[
                "network",
                "socket",
                "connect",
                "resolve host",
                "name or service",
                "curl",
                "wget",
            ],
        );

    if has_bwrap
        && contains_any_ci(
            stderr,
            &["uid map", "namespace", "apparmor", "cap_net_admin"],
        )
    {
        return Some(
            "sandbox hint: bwrap failed to set up namespaces; check unprivileged user namespace / AppArmor permissions or re-run with `--sandbox off`".into(),
        );
    }

    let paths = extract_denied_paths(stderr);
    let touches_git = paths.iter().any(|p| is_dot_git_path(p));

    if !has_perm_err && !has_net_err && !has_bwrap && !has_seatbelt {
        if code.is_none() && contains_any_ci(stderr, &["sandbox", "abort"]) {
            return Some(
                "sandbox hint: process terminated inside the OS sandbox; re-run with `--log-denials` or `--sandbox off` to inspect".into(),
            );
        }
        return None;
    }

    let kind = classify_denial(stderr, &paths);
    let target = select_denied_path(&paths, kind);

    let mut hints = Vec::new();
    if touches_git {
        hints.push(
            "writes inside `.git/` are intentionally blocked by the sandbox; run git mutations outside the sandbox or pass `--sandbox off` if intended".to_string(),
        );
    }

    match kind {
        DenialKind::Exec => {
            if let Some(p) = target {
                hints.push(format!(
                    "executing `{}` is blocked by the sandbox; use an allowed system/toolchain binary or pass `--sandbox off`",
                    p.display()
                ));
            } else {
                hints.push(
                    "binary or script execution is blocked by the sandbox; pass `--sandbox off` if running external binaries is intended".to_string(),
                );
            }
        }
        DenialKind::Read => {
            if let Some(p) = target {
                hints.push(format!(
                    "reading `{}` is blocked by the sandbox (reads outside the workspace and system paths are restricted); move needed files into the workspace or pass `--sandbox off`",
                    p.display()
                ));
            } else {
                hints.push(
                    "read access outside the workspace and system paths is blocked by the sandbox; pass `--sandbox off` if broader reads are intended".to_string(),
                );
            }
        }
        DenialKind::Write => {
            if let Some(p) = target {
                let dir = suggest_add_dir(p);
                hints.push(format!(
                    "pass `--add-dir {}` if this path needs write access, check permissions, or pass `--sandbox off`",
                    dir.display()
                ));
            } else if !touches_git {
                hints.push(
                    "write access is blocked by the sandbox; pass `--add-dir <path>` for extra write roots or pass `--sandbox off`".to_string(),
                );
            }
        }
        DenialKind::Unknown => {
            if has_net_err {
                hints.push(
                    "network access is blocked by the sandbox; pass `--network allow` (or set `sandbox.network = \"allow\"`) or `--sandbox off`".to_string(),
                );
            } else if let Some(p) = target {
                let dir = suggest_add_dir(p);
                hints.push(format!(
                    "access to `{}` was blocked by the sandbox; pass `--add-dir {}` only if it needs write access, or `--sandbox off` for unrestricted read/exec",
                    p.display(),
                    dir.display()
                ));
            } else if has_seatbelt {
                hints.push(
                    "blocked by macOS Seatbelt (`sandbox-exec`); pass `--add-dir <path>` only for extra write roots, `--network allow` for network, or `--sandbox off` for unrestricted read/exec".to_string(),
                );
            } else if has_bwrap {
                hints.push(
                    "blocked by bubblewrap (`bwrap`); pass `--add-dir <path>` only for extra write roots, `--network allow` for network, or `--sandbox off` for unrestricted read/exec".to_string(),
                );
            } else if !touches_git {
                hints.push(
                    "operation blocked by sandbox or file permissions; pass `--add-dir <path>` only if extra write access is needed, or pass `--sandbox off` for unrestricted read/exec".to_string(),
                );
            }
        }
    }

    Some(format!("sandbox hint: {}", hints.join("; ")))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DenialKind {
    Read,
    Exec,
    Write,
    Unknown,
}

fn classify_denial(stderr: &str, paths: &[PathBuf]) -> DenialKind {
    if contains_any_ci(
        stderr,
        &[
            "process-exec",
            "bad interpreter",
            "can't exec",
            "cannot execute",
            "unable to execute",
            "exec format",
            "posix_spawn",
            "execvp",
        ],
    ) {
        return DenialKind::Exec;
    }
    if contains_any_ci(
        stderr,
        &[
            "file-write",
            "read-only file system",
            "erofs",
            "cannot create",
            "for writing",
            "for reading and writing",
            "unable to write",
            "cannot write",
            "write error",
            "touch:",
            "mkdir:",
            "rmdir:",
            "rm:",
            "mv:",
            "cp:",
            "tee:",
            "mktemp:",
            "install:",
            "ln:",
            "chmod:",
            "chown:",
            "truncate:",
            "dd:",
        ],
    ) {
        return DenialKind::Write;
    }
    if contains_any_ci(
        stderr,
        &[
            "file-read",
            "unable to read",
            "cannot read",
            "failed to read",
            "for reading",
            "no read access",
            "unable to access",
            "xcode-select:",
            "cat:",
            "ls:",
            "head:",
            "tail:",
            "less:",
            "more:",
            "grep:",
            "rg:",
            "find:",
            "sed:",
            "awk:",
            "stat:",
            "readlink:",
            "wc:",
            "sort:",
        ],
    ) || paths.iter().any(|p| {
        p.file_name().and_then(|n| n.to_str()).is_some_and(|name| {
            matches!(
                name,
                ".bash_profile"
                    | ".bashrc"
                    | ".bash_login"
                    | ".profile"
                    | ".zshrc"
                    | ".zprofile"
                    | ".gitconfig"
                    | ".gitignore"
            )
        })
    }) {
        return DenialKind::Read;
    }
    DenialKind::Unknown
}

fn select_denied_path(paths: &[PathBuf], kind: DenialKind) -> Option<&PathBuf> {
    if kind != DenialKind::Exec
        && let Some(non_shell) = paths.iter().find(|p| {
            !is_dot_git_path(p)
                && !matches!(
                    p.to_str(),
                    Some("/bin/bash" | "/bin/sh" | "/bin/zsh" | "/usr/bin/env")
                )
        })
    {
        return Some(non_shell);
    }
    paths.iter().find(|p| !is_dot_git_path(p))
}

fn is_dot_git_path(path: &Path) -> bool {
    path.components().any(|c| c.as_os_str() == ".git")
}

fn suggest_add_dir(path: &Path) -> PathBuf {
    if path.is_dir() {
        return path.to_path_buf();
    }
    if let Some(parent) = path.parent()
        && parent != Path::new("/")
        && !parent.as_os_str().is_empty()
    {
        return parent.to_path_buf();
    }
    path.to_path_buf()
}

fn extract_denied_paths(stderr: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for line in stderr.lines() {
        let relevant = contains_any_ci(
            line,
            &[
                "operation not permitted",
                "permission denied",
                "read-only file system",
                "eperm",
                "eacces",
                "erofs",
                "sandbox-exec:",
                "bwrap:",
                "cannot create",
                "cannot open",
                "can't bind",
            ],
        );
        if !relevant {
            continue;
        }
        for token in line.split_whitespace() {
            let trimmed = token.trim_matches(|c: char| {
                matches!(c, '\'' | '"' | ':' | ',' | ';' | '(' | ')' | '[' | ']')
            });
            for piece in trimmed.split(':') {
                let candidate = piece.trim_matches(|c: char| matches!(c, '\'' | '"'));
                if candidate.starts_with('/') && candidate.len() > 1 {
                    let p = PathBuf::from(candidate);
                    if !out.contains(&p) {
                        out.push(p);
                    }
                }
            }
        }
    }
    out
}

/// Structured sandbox denial record captured from Seatbelt unified logs or
/// `bwrap` stderr diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SandboxDenial {
    pub operation: String,
    pub target: Option<String>,
    pub raw: String,
}

/// Arguments for querying macOS Seatbelt denials via `/usr/bin/log show`.
pub fn macos_denial_log_command(last_seconds: u64) -> Vec<String> {
    vec![
        "/usr/bin/log".to_string(),
        "show".to_string(),
        "--style".to_string(),
        "syslog".to_string(),
        "--last".to_string(),
        format!("{}s", last_seconds.max(1)),
        "--predicate".to_string(),
        "eventMessage CONTAINS \"Sandbox:\" AND eventMessage CONTAINS \"deny\"".to_string(),
    ]
}

/// Parse macOS Seatbelt (`Sandbox: ... deny(...)`) unified log lines,
/// optionally filtering to events mentioning `pid`.
pub fn parse_seatbelt_denials(log_output: &str, pid: Option<u32>) -> Vec<SandboxDenial> {
    let pid_marker = pid.map(|p| format!("({p})"));
    let mut out = Vec::new();
    for line in log_output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || (!trimmed.contains("Sandbox:") && !trimmed.contains("(Sandbox)")) {
            continue;
        }
        let Some(deny_idx) = trimmed.find("deny") else {
            continue;
        };
        if let Some(marker) = &pid_marker
            && !trimmed.contains(marker)
        {
            continue;
        }
        let after_deny = &trimmed[deny_idx..];
        let op_start = if let Some(close_paren) = after_deny.find(')') {
            after_deny[close_paren + 1..].trim_start()
        } else {
            after_deny
                .strip_prefix("deny")
                .unwrap_or(after_deny)
                .trim_start()
        };
        let mut parts = op_start.splitn(2, char::is_whitespace);
        let operation = parts.next().unwrap_or("deny").trim().to_string();
        let target = parts
            .next()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        let entry = SandboxDenial {
            operation,
            target,
            raw: trimmed.to_string(),
        };
        if !out.contains(&entry) {
            out.push(entry);
        }
    }
    out
}

const MACOS_LOG_SHOW_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);
const MAX_DENIAL_OUTPUT_BYTES: usize = 1024 * 1024;

fn push_capped(out: &mut Vec<u8>, chunk: &[u8], cap: usize) {
    if out.len() < cap {
        let room = cap - out.len();
        out.extend_from_slice(&chunk[..chunk.len().min(room)]);
    }
}

fn read_sync_pipe_capped<R: std::io::Read>(mut reader: R, cap: usize) -> Vec<u8> {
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

fn run_command_with_limits(
    mut cmd: std::process::Command,
    timeout: std::time::Duration,
    output_cap: usize,
) -> std::io::Result<(u32, std::process::Output)> {
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }

    let child = cmd.spawn()?;
    let pid = child.id();
    let mut guard = ProcessGroupGuard::new(child);
    let stdout_pipe = guard
        .child_mut()
        .and_then(|c| c.stdout.take())
        .ok_or_else(|| std::io::Error::other("stdout unavailable"))?;
    let stderr_pipe = guard
        .child_mut()
        .and_then(|c| c.stderr.take())
        .ok_or_else(|| std::io::Error::other("stderr unavailable"))?;

    let out_thread = std::thread::Builder::new()
        .name("sandbox-stdout".into())
        .spawn(move || read_sync_pipe_capped(stdout_pipe, output_cap))?;
    let err_thread = match std::thread::Builder::new()
        .name("sandbox-stderr".into())
        .spawn(move || read_sync_pipe_capped(stderr_pipe, output_cap))
    {
        Ok(handle) => handle,
        Err(err) => {
            guard.kill_and_reap_now();
            let _ = wait_thread_bounded(out_thread, PROCESS_REAP_TIMEOUT);
            return Err(err);
        }
    };

    let cleanup = |guard: &mut ProcessGroupGuard,
                   out_t: std::thread::JoinHandle<Vec<u8>>,
                   err_t: std::thread::JoinHandle<Vec<u8>>| {
        guard.kill_and_reap_now();
        let _ = wait_thread_bounded(out_t, PROCESS_REAP_TIMEOUT);
        let _ = wait_thread_bounded(err_t, PROCESS_REAP_TIMEOUT);
    };

    let deadline = std::time::Instant::now().checked_add(timeout);
    let mut status: Option<std::process::ExitStatus> = None;
    let mut poll_ms = 1u64;

    loop {
        if status.is_none() {
            match guard
                .child_mut()
                .ok_or_else(|| std::io::Error::other("child unavailable"))?
                .try_wait()
            {
                Ok(Some(st)) => {
                    status = Some(st);
                    // Keep pgid armed until stdout/stderr reach EOF so a surviving
                    // grandchild holding a pipe is still killed on timeout.
                    guard.disarm_child_only();
                    if !(out_thread.is_finished() && err_thread.is_finished()) {
                        std::thread::yield_now();
                    }
                }
                Ok(None) => {}
                Err(err) => {
                    cleanup(&mut guard, out_thread, err_thread);
                    return Err(err);
                }
            }
        }

        if let Some(st) = status
            && out_thread.is_finished()
            && err_thread.is_finished()
        {
            guard.disarm_all();
            let stdout = out_thread.join().unwrap_or_default();
            let stderr = err_thread.join().unwrap_or_default();
            return Ok((
                pid,
                std::process::Output {
                    status: st,
                    stdout,
                    stderr,
                },
            ));
        }

        let now = std::time::Instant::now();
        if let Some(d) = deadline
            && now >= d
        {
            cleanup(&mut guard, out_thread, err_thread);
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                format!("command timed out after {}ms", timeout.as_millis()),
            ));
        }

        let step = std::time::Duration::from_millis(poll_ms);
        let sleep_dur = match deadline {
            Some(d) => step.min(d - now),
            None => step,
        };
        std::thread::sleep(sleep_dur);
        poll_ms = (poll_ms * 2).min(10);
    }
}

fn collect_macos_denials_with(
    log_program: &Path,
    last_seconds: u64,
    pid: u32,
    timeout: std::time::Duration,
    output_cap: usize,
) -> Vec<SandboxDenial> {
    let log_args = macos_denial_log_command(last_seconds);
    let mut cmd = std::process::Command::new(log_program);
    cmd.args(&log_args[1..]);
    if let Ok((_, log_out)) = run_command_with_limits(cmd, timeout, output_cap)
        && log_out.status.success()
    {
        let text = String::from_utf8_lossy(&log_out.stdout);
        return parse_seatbelt_denials(&text, Some(pid));
    }
    Vec::new()
}

/// Execute a command under the platform sandbox and collect any OS-level
/// denial diagnostics (`Sandbox:` logs on macOS or stderr diagnostics on Linux).
pub fn run_with_denial_logging(
    policy: &SandboxPolicy,
    program: &str,
    args: &[&str],
    cwd: Option<&Path>,
) -> std::io::Result<(std::process::Output, Vec<SandboxDenial>)> {
    run_with_denial_logging_with(
        policy,
        program,
        args,
        cwd,
        Path::new("/usr/bin/log"),
        MACOS_LOG_SHOW_TIMEOUT,
        MAX_DENIAL_OUTPUT_BYTES,
    )
}

fn run_with_denial_logging_with(
    policy: &SandboxPolicy,
    program: &str,
    args: &[&str],
    cwd: Option<&Path>,
    log_program: &Path,
    log_timeout: std::time::Duration,
    output_cap: usize,
) -> std::io::Result<(std::process::Output, Vec<SandboxDenial>)> {
    let (wrapped, mut mount_guard) =
        wrap_command_with_cleanup(policy, program, args).ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "no sandbox backend available (sandbox-exec / bwrap)",
            )
        })?;
    let (wprog, wargs) = wrapped.split_first().expect("non-empty wrapped command");
    let mut cmd = std::process::Command::new(wprog);
    cmd.args(wargs);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    let started = std::time::Instant::now();
    let timeout = std::time::Duration::from_millis(policy.timeout_ms);
    let (pid, output) = run_command_with_limits(cmd, timeout, output_cap)?;
    mount_guard.cleanup();

    let mut denials = Vec::new();
    if !output.status.success() && cfg!(target_os = "macos") && is_executable_file(log_program) {
        let secs = started.elapsed().as_secs().saturating_add(3);
        denials.extend(collect_macos_denials_with(
            log_program,
            secs,
            pid,
            log_timeout,
            output_cap,
        ));
    }

    let stderr = String::from_utf8_lossy(&output.stderr);
    if let Some(hint) = diagnose_sandbox_denial(&stderr, output.status.code()) {
        for line in stderr.lines() {
            if contains_any_ci(
                line,
                &[
                    "operation not permitted",
                    "permission denied",
                    "read-only file system",
                    "bwrap:",
                    "sandbox-exec:",
                ],
            ) {
                let entry = SandboxDenial {
                    operation: "stderr".to_string(),
                    target: Some(hint.clone()),
                    raw: line.trim().to_string(),
                };
                if !denials.contains(&entry) {
                    denials.push(entry);
                }
            }
        }
        if denials.is_empty() {
            denials.push(SandboxDenial {
                operation: "denial".to_string(),
                target: Some(hint),
                raw: stderr.trim().to_string(),
            });
        }
    }

    Ok((output, denials))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy(network: &str) -> SandboxPolicy {
        SandboxPolicy {
            read: vec![PathBuf::from("/proj")],
            write: vec![PathBuf::from("/proj")],
            network: network.into(),
            env_allowlist: Vec::new(),
            timeout_ms: 1000,
            cwd: Some(PathBuf::from("/proj")),
            allow_all_reads: false,
        }
    }

    #[test]
    fn macos_profile_restricts_reads_to_policy_and_system_paths() {
        let p = macos_profile(&policy("deny"));
        assert!(p.contains("(allow file-read* (subpath \"/usr\")"));
        assert!(p.contains("(subpath \"/proj\")"));
        assert!(!p.contains("(allow file-read*)\n"));
        assert!(p.contains("(deny network*)"));

        let mut open = policy("deny");
        open.allow_all_reads = true;
        assert!(macos_profile(&open).contains("(allow file-read*)\n"));
    }

    #[test]
    fn sandbox_network_parsing_is_fail_closed() {
        assert!(macos_profile(&policy("allow")).contains("(allow network*)"));
        for value in ["deny", "ALLOW ", "yes", ""] {
            assert!(
                macos_profile(&policy(value)).contains("(deny network*)"),
                "{value}"
            );
        }
        assert!(
            !bwrap_command(&policy("yes"), "/bin/bash", &[])
                .iter()
                .any(|a| a == "--share-net")
        );
        assert!(
            bwrap_command(&policy("allow"), "/bin/bash", &[])
                .iter()
                .any(|a| a == "--share-net")
        );
    }

    #[test]
    fn bwrap_binds_system_dirs_and_chdir() {
        let out = bwrap_command(&policy("deny"), "/bin/bash", &["-lc", "true"]);
        for arg in ["/lib", "/lib64", "/etc", "/tmp"] {
            assert!(out.iter().any(|a| a == arg), "missing {arg}");
        }
        assert!(out.iter().any(|a| a == "--chdir"));
        let chdir = out
            .iter()
            .position(|a| a == "--chdir")
            .map(|i| out[i + 1].as_str());
        assert_eq!(chdir, Some("/proj"));
        assert_eq!(out.last().map(String::as_str), Some("true"));
    }

    #[test]
    fn bwrap_binds_toolchains_and_git_user_paths_without_masking_writable_roots() {
        let has_ro_bind_try = |args: &[String], path: &str| {
            args.windows(3)
                .any(|w| w[0] == "--ro-bind-try" && w[1] == path && w[2] == path)
        };
        let has_bind = |args: &[String], path: &str| {
            args.windows(3)
                .any(|w| w[0] == "--bind" && w[1] == path && w[2] == path)
        };
        let ro_pos = |args: &[String], path: &str| {
            args.windows(3)
                .position(|w| w[0] == "--ro-bind-try" && w[1] == path && w[2] == path)
        };
        let rw_pos = |args: &[String], path: &str| {
            args.windows(3)
                .position(|w| w[0] == "--bind" && w[1] == path && w[2] == path)
        };

        // 1. Standard workspace: HOME toolchains, custom CARGO_HOME/RUSTUP_HOME, and
        // user git configs are bound read-only before `--bind /proj /proj`.
        let out = bwrap_command_with(
            &policy("deny"),
            "/bin/bash",
            &["-lc", "true"],
            Some(Path::new("/home/ci")),
            Some(Path::new("/opt/cargo")),
            Some(Path::new("/usr/local/rustup")),
        );
        for expected in [
            "/home/ci/.cargo",
            "/home/ci/.rustup",
            "/home/ci/.local/bin",
            "/opt/cargo",
            "/home/ci/.config/git",
            "/home/ci/.gitconfig",
            "/home/ci/.gitignore",
        ] {
            assert!(
                has_ro_bind_try(&out, expected),
                "missing --ro-bind-try {expected}: {out:?}"
            );
            assert!(
                ro_pos(&out, expected).unwrap() < rw_pos(&out, "/proj").unwrap(),
                "{expected} must precede writable --bind /proj: {out:?}"
            );
        }
        // Already covered by `--ro-bind /usr /usr` (not duplicated as --ro-bind-try).
        assert!(!has_ro_bind_try(&out, "/usr/local/rustup"), "{out:?}");
        assert!(has_bind(&out, "/proj"), "{out:?}");

        // 2. When HOME is inside writable_roots, skip --ro-bind-try so writable_roots
        // is not masked as read-only.
        let mut home_writable = policy("deny");
        home_writable.write.push(PathBuf::from("/home/ci"));
        let out_home_rw = bwrap_command_with(
            &home_writable,
            "/bin/bash",
            &[],
            Some(Path::new("/home/ci")),
            Some(Path::new("/home/ci/.cargo")),
            Some(Path::new("/home/ci/.rustup")),
        );
        for skipped in [
            "/home/ci/.cargo",
            "/home/ci/.rustup",
            "/home/ci/.local/bin",
            "/home/ci/.config/git",
            "/home/ci/.gitconfig",
            "/home/ci/.gitignore",
        ] {
            assert!(
                !has_ro_bind_try(&out_home_rw, skipped),
                "writable HOME child {skipped} must not be masked read-only: {out_home_rw:?}"
            );
        }
        assert!(has_bind(&out_home_rw, "/home/ci"), "{out_home_rw:?}");

        // 3. When a writable root is a subdir of a toolchain dir, the ro-bind-try
        // parent must appear BEFORE the rw --bind subdir so the subdir stays writable.
        let mut sub_writable = policy("deny");
        sub_writable
            .write
            .push(PathBuf::from("/home/ci/.cargo/registry"));
        let out_sub_rw = bwrap_command_with(
            &sub_writable,
            "/bin/bash",
            &[],
            Some(Path::new("/home/ci")),
            None,
            None,
        );
        assert!(
            ro_pos(&out_sub_rw, "/home/ci/.cargo").unwrap()
                < rw_pos(&out_sub_rw, "/home/ci/.cargo/registry").unwrap(),
            "{out_sub_rw:?}"
        );

        // 4. `.git` inside writable roots stays `--ro-bind` AFTER `--bind`, even with
        // HOME toolchains present.
        let dir = std::env::temp_dir().join(format!("freedas-bwrap-git-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".git")).unwrap();
        let root = dir.canonicalize().unwrap();
        let pol = SandboxPolicy::for_mode("workspace-write", &root, &[], "deny", 5000).unwrap();
        let out_git = bwrap_command_with(
            &pol,
            "/bin/bash",
            &[],
            Some(Path::new("/home/ci")),
            None,
            None,
        );
        let root_s = root.to_string_lossy();
        let git_s = root.join(".git").to_string_lossy().to_string();
        let git_ro_pos = out_git
            .windows(3)
            .position(|w| w[0] == "--ro-bind" && w[1] == git_s && w[2] == git_s)
            .expect("missing --ro-bind for .git");
        assert!(
            rw_pos(&out_git, &root_s).unwrap() < git_ro_pos,
            "{out_git:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sandbox_modes_and_git_protection() {
        let dir = std::env::temp_dir().join(format!("freedas-sbx-mode-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let ro = SandboxPolicy::for_mode("read-only", &dir, &[], "deny", 1000).unwrap();
        assert!(ro.write.is_empty());
        let ww = SandboxPolicy::for_mode("workspace-write", &dir, &[], "deny", 1000).unwrap();
        assert_eq!(ww.write.len(), 1);
        assert!(macos_profile(&ww).contains("(deny file-write* (subpath \""));
        assert!(macos_profile(&ww).contains("/.git\"))"));
        assert!(SandboxPolicy::for_mode("full-access", &dir, &[], "deny", 1000).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_seatbelt_blocks_writes_inside_dot_git() {
        if which("sandbox-exec").is_none() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("freedas-sbx-git-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".git")).unwrap();
        let root = dir.canonicalize().unwrap();
        let pol = SandboxPolicy::for_mode("workspace-write", &root, &[], "deny", 5000).unwrap();
        let ok_file = root.join("ok.txt");
        let git_file = root.join(".git").join("pwn");
        let wrapped_ok = wrap_command(
            &pol,
            "/bin/sh",
            &["-c", &format!("echo ok > '{}'", ok_file.display())],
        )
        .unwrap();
        let st_ok = std::process::Command::new(&wrapped_ok[0])
            .args(&wrapped_ok[1..])
            .status()
            .unwrap();
        assert!(st_ok.success(), "workspace write should succeed");
        let wrapped_git = wrap_command(
            &pol,
            "/bin/sh",
            &["-c", &format!("echo bad > '{}'", git_file.display())],
        )
        .unwrap();
        let st_git = std::process::Command::new(&wrapped_git[0])
            .args(&wrapped_git[1..])
            .status()
            .unwrap();
        assert!(!st_git.success(), ".git write must be denied by seatbelt");
        assert!(!git_file.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn diagnose_sandbox_denial_extracts_actionable_hints() {
        assert!(diagnose_sandbox_denial("anything", 0).is_none());
        assert!(diagnose_sandbox_denial("error[E0308]: mismatched types", 1).is_none());

        let write_hint =
            diagnose_sandbox_denial("touch: /opt/data/cache.txt: Operation not permitted", 1)
                .unwrap();
        assert!(write_hint.contains("--add-dir /opt/data"), "{write_hint}");
        assert!(write_hint.contains("--sandbox off"), "{write_hint}");

        let git_hint = diagnose_sandbox_denial(
            "bash: /repo/.git/hooks/pre-commit: Operation not permitted",
            1,
        )
        .unwrap();
        assert!(git_hint.contains(".git/"), "{git_hint}");

        let net_hint =
            diagnose_sandbox_denial("curl: (6) Could not resolve host: example.com", 6).unwrap();
        assert!(net_hint.contains("--network allow"), "{net_hint}");

        let bwrap_hint =
            diagnose_sandbox_denial("bwrap: setting up uid map: Permission denied", 1).unwrap();
        assert!(bwrap_hint.contains("namespace"), "{bwrap_hint}");
        assert!(bwrap_hint.contains("--sandbox off"), "{bwrap_hint}");

        let read_hint = diagnose_sandbox_denial(
            "cat: /Users/alice/.ssh/id_ed25519: Operation not permitted",
            1,
        )
        .unwrap();
        assert!(read_hint.contains("reading"), "{read_hint}");
        assert!(!read_hint.contains("--add-dir"), "{read_hint}");
        assert!(read_hint.contains("--sandbox off"), "{read_hint}");

        let xsel_hint = diagnose_sandbox_denial(
            "xcode-select: error: unable to read data link at '/var/select/developer_dir', expected symbolic link (Operation not permitted)",
            1,
        )
        .unwrap();
        assert!(xsel_hint.contains("reading"), "{xsel_hint}");
        assert!(!xsel_hint.contains("--add-dir"), "{xsel_hint}");

        let exec_hint = diagnose_sandbox_denial(
            "/opt/homebrew/opt/rustup/bin/cargo: /bin/bash: bad interpreter: Operation not permitted",
            126,
        )
        .unwrap();
        assert!(exec_hint.contains("executing"), "{exec_hint}");
        assert!(!exec_hint.contains("--add-dir"), "{exec_hint}");
        assert!(exec_hint.contains("--sandbox off"), "{exec_hint}");

        let generic_seatbelt =
            diagnose_sandbox_denial("sandbox-exec: Operation not permitted", 1).unwrap();
        assert!(
            generic_seatbelt.contains("only for extra write roots"),
            "{generic_seatbelt}"
        );
        assert!(
            generic_seatbelt.contains("unrestricted read/exec"),
            "{generic_seatbelt}"
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_seatbelt_allows_git_and_toolchains_read_exec_only() {
        if which("sandbox-exec").is_none() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("freedas-sbx-tools-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let init = std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&dir)
            .status()
            .unwrap();
        assert!(init.success());
        let root = dir.canonicalize().unwrap();
        let pol = SandboxPolicy::for_mode("workspace-write", &root, &[], "deny", 5000).unwrap();

        let wrapped_git = wrap_command(
            &pol,
            "/bin/bash",
            &[
                "--noprofile",
                "--norc",
                "-c",
                "echo ok && git status --short",
            ],
        )
        .unwrap();
        let out_git = std::process::Command::new(&wrapped_git[0])
            .args(&wrapped_git[1..])
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(
            out_git.status.success(),
            "git status failed: stderr={}",
            String::from_utf8_lossy(&out_git.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&out_git.stdout).trim(), "ok");
        assert!(
            out_git.stderr.is_empty(),
            "unexpected stderr: {}",
            String::from_utf8_lossy(&out_git.stderr)
        );

        // Verify toolchain paths are read+exec only (not writable) when present under $HOME.
        let profile = macos_profile(&pol);
        if let Ok(home) = std::env::var("HOME")
            && !home.is_empty()
        {
            assert!(profile.contains(&format!("{home}/.rustup")));
            assert!(profile.contains(&format!("{home}/.cargo")));
            let write_section = profile
                .lines()
                .find(|l| l.starts_with("(allow file-write*"))
                .unwrap();
            assert!(!write_section.contains(".rustup"), "{write_section}");
            assert!(!write_section.contains(".cargo"), "{write_section}");
        }
        let has_rustup = std::env::var_os("RUSTUP_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".rustup")))
            .is_some_and(|p| p.exists());
        if which("cargo").is_some() && has_rustup {
            let wrapped_cargo = wrap_command(
                &pol,
                "/bin/bash",
                &["--noprofile", "--norc", "-c", "cargo --version"],
            )
            .unwrap();
            let out_cargo = std::process::Command::new(&wrapped_cargo[0])
                .args(&wrapped_cargo[1..])
                .current_dir(&root)
                .output()
                .unwrap();
            assert!(
                out_cargo.status.success(),
                "cargo --version failed: stderr={}",
                String::from_utf8_lossy(&out_cargo.stderr)
            );
            assert!(
                out_cargo.stderr.is_empty(),
                "unexpected cargo stderr: {}",
                String::from_utf8_lossy(&out_cargo.stderr)
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn format_profile_and_parse_seatbelt_denials_work() {
        let pol = policy("deny");
        let prof = format_profile(&pol);
        assert!(!prof.is_empty());

        let log = "\
2026-11-29 17:00:00.123 Df kernel[0:1] (Sandbox) System Policy: bash(4242) deny(1) file-write-create /etc/hosts
2026-11-29 17:00:00.124 Df kernel[0:1] (Sandbox) System Policy: other(9999) deny(1) network-outbound 1.1.1.1:443
";
        let filtered = parse_seatbelt_denials(log, Some(4242));
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].operation, "file-write-create");
        assert_eq!(filtered[0].target.as_deref(), Some("/etc/hosts"));

        let all = parse_seatbelt_denials(log, None);
        assert_eq!(all.len(), 2);
    }

    #[test]
    fn sandbox_executes_git_and_cargo_read_exec_only() {
        if !available() {
            return;
        }
        let dir =
            std::env::temp_dir().join(format!("freedas-sbx-cross-tools-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let init = std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&dir)
            .status()
            .unwrap();
        assert!(init.success());
        let root = dir.canonicalize().unwrap();
        let pol = SandboxPolicy::for_mode("workspace-write", &root, &[], "deny", 5000).unwrap();

        let wrapped_git = wrap_command(
            &pol,
            "/bin/bash",
            &[
                "--noprofile",
                "--norc",
                "-c",
                "echo ok && git status --short",
            ],
        )
        .unwrap();
        let out_git = std::process::Command::new(&wrapped_git[0])
            .args(&wrapped_git[1..])
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(
            out_git.status.success(),
            "git status failed: stderr={}",
            String::from_utf8_lossy(&out_git.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&out_git.stdout).trim(), "ok");

        let git_file = root.join(".git").join("pwn");
        let wrapped_git_write = wrap_command(
            &pol,
            "/bin/sh",
            &["-c", &format!("echo bad > '{}'", git_file.display())],
        )
        .unwrap();
        let st_git = std::process::Command::new(&wrapped_git_write[0])
            .args(&wrapped_git_write[1..])
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(
            !st_git.status.success(),
            ".git write must be denied by sandbox"
        );
        assert!(!git_file.exists());

        let has_rustup = std::env::var_os("RUSTUP_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".rustup")))
            .is_some_and(|p| p.exists());
        if which("cargo").is_some() && has_rustup {
            let wrapped_cargo = wrap_command(
                &pol,
                "/bin/bash",
                &["--noprofile", "--norc", "-c", "cargo --version"],
            )
            .unwrap();
            let out_cargo = std::process::Command::new(&wrapped_cargo[0])
                .args(&wrapped_cargo[1..])
                .current_dir(&root)
                .output()
                .unwrap();
            assert!(
                out_cargo.status.success(),
                "cargo --version failed: stderr={}",
                String::from_utf8_lossy(&out_cargo.stderr)
            );
            assert!(
                String::from_utf8_lossy(&out_cargo.stdout).contains("cargo "),
                "unexpected cargo stdout: {}",
                String::from_utf8_lossy(&out_cargo.stdout)
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn macos_profile_narrows_var_folders_sysctl_and_mach_lookup() {
        let p = macos_profile(&policy("deny"));
        assert!(!p.contains("(subpath \"/private/var/folders\")"), "{p}");
        assert!(!p.contains("(allow sysctl-read)\n"), "{p}");
        assert!(!p.contains("(allow mach-lookup)\n"), "{p}");
        assert!(p.contains("(sysctl-name-prefix \"hw.\")"), "{p}");
        assert!(
            p.contains("(global-name \"com.apple.system.opendirectoryd.libinfo\")"),
            "{p}"
        );
        assert!(!p.contains("com.apple.dnssd.service"), "{p}");

        let p_net = macos_profile(&policy("allow"));
        assert!(p_net.contains("com.apple.dnssd.service"), "{p_net}");
    }

    #[test]
    fn sandbox_protects_dot_freedas_and_worktree_gitfile_targets() {
        let dir = std::env::temp_dir().join(format!("freedas-sbx-prot-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let main_git = dir.join("main/.git/worktrees/wt1");
        std::fs::create_dir_all(&main_git).unwrap();
        std::fs::write(main_git.join("commondir"), "../..\n").unwrap();
        let wt = dir.join("wt");
        std::fs::create_dir_all(wt.join(".freedas/hooks")).unwrap();
        let main_git_canon = main_git.canonicalize().unwrap();
        std::fs::write(
            wt.join(".git"),
            format!("gitdir: {}\n", main_git_canon.display()),
        )
        .unwrap();

        let wt_canon = wt.canonicalize().unwrap();
        let pol = SandboxPolicy::for_mode("workspace-write", &wt_canon, &[], "deny", 5000).unwrap();
        let sbpl = macos_profile(&pol);
        for expected in [
            wt_canon.join(".git"),
            wt_canon.join(".freedas"),
            wt_canon.join(".freedas/hooks"),
            main_git_canon.clone(),
            dir.canonicalize().unwrap().join("main/.git"),
        ] {
            let es = esc(&expected);
            assert!(
                sbpl.contains(&format!("(deny file-write* (subpath \"{es}\"))")),
                "missing subpath deny for {es}:\n{sbpl}"
            );
            assert!(
                sbpl.contains(&format!("(deny file-write* (literal \"{es}\"))")),
                "missing literal deny for {es}:\n{sbpl}"
            );
        }

        let bwrap = bwrap_command_with(&pol, "/bin/bash", &[], None, None, None);
        let has_ro_bind = |p: &Path| {
            let s = p.to_string_lossy().to_string();
            bwrap
                .windows(3)
                .any(|w| w[0] == "--ro-bind" && w[1] == s && w[2] == s)
        };
        assert!(has_ro_bind(&wt_canon.join(".git")), "{bwrap:?}");
        assert!(has_ro_bind(&wt_canon.join(".freedas")), "{bwrap:?}");
        assert!(has_ro_bind(&main_git_canon), "{bwrap:?}");

        #[cfg(target_os = "macos")]
        if which("sandbox-exec").is_some() {
            // Also verify non-existent `.git` / `.freedas` cannot be created by `mkdir` inside seatbelt.
            let fresh = dir.join("fresh");
            std::fs::create_dir_all(&fresh).unwrap();
            let fresh_canon = fresh.canonicalize().unwrap();
            let fresh_pol =
                SandboxPolicy::for_mode("workspace-write", &fresh_canon, &[], "deny", 5000)
                    .unwrap();
            for sub in [".git", ".freedas"] {
                let target = fresh_canon.join(sub);
                let wrapped = wrap_command(
                    &fresh_pol,
                    "/bin/sh",
                    &["-c", &format!("mkdir '{}'", target.display())],
                )
                .unwrap();
                let st = std::process::Command::new(&wrapped[0])
                    .args(&wrapped[1..])
                    .current_dir(&fresh_canon)
                    .status()
                    .unwrap();
                assert!(!st.success(), "mkdir {sub} must be denied by seatbelt");
                assert!(!target.exists());
            }

            // And verify `.freedas/hooks/pre.sh` + worktree `gitdir` cannot be written.
            let hook_file = wt_canon.join(".freedas/hooks/pre.sh");
            let wt_target_file = main_git_canon.join("pwn");
            for bad in [&hook_file, &wt_target_file] {
                let wrapped = wrap_command(
                    &pol,
                    "/bin/sh",
                    &["-c", &format!("echo x > '{}'", bad.display())],
                )
                .unwrap();
                let st = std::process::Command::new(&wrapped[0])
                    .args(&wrapped[1..])
                    .current_dir(&wt_canon)
                    .status()
                    .unwrap();
                assert!(!st.success(), "write to {} must be denied", bad.display());
                assert!(!bad.exists());
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(target_os = "macos")]
    fn can_run_seatbelt() -> bool {
        if which("sandbox-exec").is_none() {
            return false;
        }
        std::process::Command::new("sandbox-exec")
            .args(["-p", "(version 1)(allow default)", "--", "/usr/bin/true"])
            .output()
            .is_ok_and(|o| o.status.success())
    }

    #[test]
    fn macos_profile_allows_process_exec_without_unbounding_fs_or_net() {
        let p = macos_profile(&policy("deny"));
        assert!(p.contains("(allow process-exec)\n"), "{p}");
        assert!(!p.contains("(allow process-exec (subpath"), "{p}");
        assert!(p.contains("(deny default)\n"), "{p}");
        assert!(!p.contains("(allow file-read*)\n"), "{p}");
        assert!(p.contains("(deny network*)\n"), "{p}");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_seatbelt_allows_workspace_script_and_binary_exec() {
        use std::os::unix::fs::PermissionsExt;

        if !can_run_seatbelt() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("freedas-sbx-exec-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("target/debug")).unwrap();
        std::fs::create_dir_all(dir.join("node_modules/.bin")).unwrap();
        std::fs::create_dir_all(dir.join(".venv/bin")).unwrap();

        let make_exec_script = |path: &Path, msg: &str| {
            std::fs::write(path, format!("#!/bin/sh\necho {msg}\n")).unwrap();
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
        };
        make_exec_script(&dir.join("hello.sh"), "ws_script_ok");
        make_exec_script(&dir.join("node_modules/.bin/tool"), "node_bin_ok");
        make_exec_script(&dir.join(".venv/bin/tool"), "venv_bin_ok");

        let bin_path = dir.join("target/debug/hello-bin");
        std::fs::copy("/bin/echo", &bin_path).unwrap();
        std::fs::set_permissions(&bin_path, std::fs::Permissions::from_mode(0o755)).unwrap();

        let root = dir.canonicalize().unwrap();
        let pol = SandboxPolicy::for_mode("workspace-write", &root, &[], "deny", 5000).unwrap();

        let run_in_sandbox = |prog: &str, args: &[&str]| {
            let wrapped = wrap_command(&pol, prog, args).unwrap();
            std::process::Command::new(&wrapped[0])
                .args(&wrapped[1..])
                .current_dir(&root)
                .output()
                .unwrap()
        };

        let out_sh = run_in_sandbox("/bin/sh", &["-c", "./hello.sh"]);
        assert!(
            out_sh.status.success(),
            "./hello.sh failed: stderr={}",
            String::from_utf8_lossy(&out_sh.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&out_sh.stdout).trim(),
            "ws_script_ok"
        );

        let out_node = run_in_sandbox("./node_modules/.bin/tool", &[]);
        assert!(
            out_node.status.success(),
            "node_modules/.bin/tool failed: stderr={}",
            String::from_utf8_lossy(&out_node.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&out_node.stdout).trim(),
            "node_bin_ok"
        );

        let out_venv = run_in_sandbox("./.venv/bin/tool", &[]);
        assert!(
            out_venv.status.success(),
            ".venv/bin/tool failed: stderr={}",
            String::from_utf8_lossy(&out_venv.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&out_venv.stdout).trim(),
            "venv_bin_ok"
        );

        let out_bin = run_in_sandbox("./target/debug/hello-bin", &["ws_bin_ok"]);
        assert!(
            out_bin.status.success(),
            "./target/debug/hello-bin failed: stderr={}",
            String::from_utf8_lossy(&out_bin.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&out_bin.stdout).trim(), "ws_bin_ok");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bwrap_protects_missing_dot_git_and_dot_freedas_without_host_side_effects() {
        let dir =
            std::env::temp_dir().join(format!("freedas-bwrap-missing-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let ws = dir.join("clean-ws");
        std::fs::create_dir_all(&ws).unwrap();
        let ws_canon = ws.canonicalize().unwrap();

        let pol = SandboxPolicy::for_mode("workspace-write", &ws_canon, &[], "deny", 5000).unwrap();
        let argv = bwrap_command_with(&pol, "/bin/sh", &["-c", "true"], None, None, None);

        let ws_s = ws_canon.to_string_lossy().to_string();
        let bind_pos = argv
            .windows(3)
            .position(|w| w[0] == "--bind" && w[1] == ws_s && w[2] == ws_s)
            .expect("missing workspace --bind");

        for sub in [".git", ".freedas"] {
            let prot = ws_canon.join(sub);
            assert!(
                !prot.exists(),
                "bwrap_command_with must not create {sub} on host"
            );
            let prot_s = prot.to_string_lossy().to_string();
            let ro_tmpfs_pos = argv
                .windows(6)
                .position(|w| {
                    w[0] == "--perms"
                        && w[1] == "555"
                        && w[2] == "--tmpfs"
                        && w[3] == prot_s
                        && w[4] == "--remount-ro"
                        && w[5] == prot_s
                })
                .unwrap_or_else(|| panic!("missing read-only tmpfs shield for {sub}: {argv:?}"));
            assert!(
                bind_pos < ro_tmpfs_pos,
                "{sub} shield must follow workspace --bind: {argv:?}"
            );
        }

        // Mixed workspace: existing .git uses --ro-bind while missing .freedas uses --tmpfs/--remount-ro.
        std::fs::create_dir_all(ws_canon.join(".git")).unwrap();
        let argv_mixed = bwrap_command_with(&pol, "/bin/sh", &["-c", "true"], None, None, None);
        let git_s = ws_canon.join(".git").to_string_lossy().to_string();
        let freedas_s = ws_canon.join(".freedas").to_string_lossy().to_string();
        assert!(
            argv_mixed
                .windows(3)
                .any(|w| w[0] == "--ro-bind" && w[1] == git_s && w[2] == git_s),
            "existing .git must use --ro-bind: {argv_mixed:?}"
        );
        assert!(
            argv_mixed.windows(6).any(|w| {
                w[0] == "--perms"
                    && w[1] == "555"
                    && w[2] == "--tmpfs"
                    && w[3] == freedas_s
                    && w[4] == "--remount-ro"
                    && w[5] == freedas_s
            }),
            "missing .freedas must still be shielded read-only: {argv_mixed:?}"
        );
        assert!(!ws_canon.join(".freedas").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn synthetic_mount_guard_cleans_only_newly_created_empty_dirs() {
        let dir =
            std::env::temp_dir().join(format!("freedas-bwrap-cleanup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let raw_ws = dir.join("ws");
        std::fs::create_dir_all(&raw_ws).unwrap();
        let ws = raw_ws.canonicalize().unwrap();
        let existing_empty = ws.join(".git");
        let existing_nonempty = ws.join("keep");
        let missing_freedas = ws.join(".freedas");
        let missing_populated = ws.join("populated");
        std::fs::create_dir_all(&existing_empty).unwrap();
        std::fs::create_dir_all(&existing_nonempty).unwrap();
        std::fs::write(existing_nonempty.join("marker.txt"), "keep").unwrap();

        let pol = SandboxPolicy::for_mode("workspace-write", &ws, &[], "deny", 5000).unwrap();
        let (_argv, missing_list) =
            bwrap_command_with_mounts(&pol, "/bin/sh", &["-c", "true"], None, None, None, false);
        assert!(missing_list.contains(&missing_freedas));
        assert!(!missing_list.contains(&existing_empty));

        // Guard 1 & concurrent Guard 2 overlap on missing_freedas; missing_populated
        // simulates a mountpoint that got populated by host activity before exit.
        let mut guard1 =
            SyntheticMountGuard::acquire(vec![missing_freedas.clone(), missing_populated.clone()]);
        let mut guard2 = SyntheticMountGuard::acquire(vec![missing_freedas.clone()]);

        // Simulate bwrap creating empty mountpoints on host.
        std::fs::create_dir_all(&missing_freedas).unwrap();
        std::fs::create_dir_all(&missing_populated).unwrap();
        std::fs::write(missing_populated.join("real.txt"), "do not delete").unwrap();

        // First guard exits: refcount is still 1, so missing_freedas stays until guard2 exits.
        guard1.cleanup();
        assert!(missing_freedas.exists());
        assert!(existing_empty.exists());
        assert!(missing_populated.join("real.txt").exists());

        // Second guard exits: empty synthetic dir is removed, pre-existing and non-empty stay.
        guard2.cleanup();
        assert!(
            !missing_freedas.exists(),
            "newly created empty dir must be removed"
        );
        assert!(
            existing_empty.exists(),
            "pre-existing empty dir must never be removed"
        );
        assert!(existing_nonempty.join("marker.txt").exists());
        assert!(missing_populated.join("real.txt").exists());

        // Live bwrap execution check on Linux when available.
        if bwrap_works() {
            let live_ws = dir.join("live-ws");
            std::fs::create_dir_all(&live_ws).unwrap();
            let live_pol =
                SandboxPolicy::for_mode("workspace-write", &live_ws, &[], "deny", 5000).unwrap();
            let (out, _) = run_with_denial_logging(
                &live_pol,
                "/bin/sh",
                &["-c", "touch .freedas/evil 2>/dev/null || echo blocked"],
                Some(&live_ws),
            )
            .unwrap();
            assert!(out.status.success());
            assert!(
                !live_ws.join(".git").exists(),
                ".git synthetic mountpoint leaked on host"
            );
            assert!(
                !live_ws.join(".freedas").exists(),
                ".freedas synthetic mountpoint leaked on host"
            );
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn protected_write_subpaths_skips_symlinked_or_oversized_gitdir_files() {
        let base = std::env::temp_dir().join(format!("freedas-sbx-gitdir-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let ws = base.join("ws");
        let outside = base.join("outside");
        std::fs::create_dir_all(&ws).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(
            outside.join("target"),
            "gitdir: /outside/should/not/follow\n",
        )
        .unwrap();
        std::os::unix::fs::symlink(outside.join("target"), ws.join(".git")).unwrap();

        let subpaths = protected_write_subpaths(std::slice::from_ref(&ws));
        assert!(
            !subpaths
                .iter()
                .any(|p| p == Path::new("/outside/should/not/follow")),
            "symlinked .git file must not resolve external gitdir target: {subpaths:?}"
        );

        let _ = std::fs::remove_file(ws.join(".git"));
        std::fs::write(
            ws.join(".git"),
            format!("gitdir: /outside/huge\n{}", "x".repeat(70 * 1024)),
        )
        .unwrap();
        let huge_subpaths = protected_write_subpaths(std::slice::from_ref(&ws));
        assert!(
            !huge_subpaths
                .iter()
                .any(|p| p == Path::new("/outside/huge")),
            "oversized .git file must fail closed: {huge_subpaths:?}"
        );

        let _ = std::fs::remove_dir_all(&base);
    }

    #[cfg(unix)]
    struct TestDir(PathBuf);

    #[cfg(unix)]
    impl TestDir {
        fn new(prefix: &str) -> Self {
            use std::sync::atomic::{AtomicU64, Ordering};
            static SEQ: AtomicU64 = AtomicU64::new(0);
            let n = SEQ.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("freedas-sbx-{prefix}-{}-{n}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).unwrap();
            let canon = path.canonicalize().unwrap_or(path);
            Self(canon)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    #[cfg(unix)]
    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[cfg(unix)]
    unsafe extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }

    #[cfg(unix)]
    fn pid_exists(pid: u32) -> bool {
        let Ok(raw) = i32::try_from(pid) else {
            return false;
        };
        unsafe { kill(raw, 0) == 0 }
    }

    #[cfg(unix)]
    struct TestPidGuard(Vec<u32>);

    #[cfg(unix)]
    impl Drop for TestPidGuard {
        fn drop(&mut self) {
            for &pid in &self.0 {
                if let Ok(raw) = i32::try_from(pid)
                    && raw > 0
                {
                    unsafe {
                        kill(raw, 9);
                    }
                }
            }
        }
    }

    #[cfg(unix)]
    fn wait_for_pids(marker: &Path, expected: usize) -> Vec<u32> {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while std::time::Instant::now() < deadline {
            if let Ok(text) = std::fs::read_to_string(marker) {
                let pids: Vec<u32> = text
                    .lines()
                    .filter_map(|line| line.trim().parse::<u32>().ok())
                    .collect();
                if pids.len() >= expected {
                    return pids;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("marker {} never reached {expected} pids", marker.display());
    }

    #[cfg(unix)]
    fn wait_until_pid_gone(pid: u32) -> bool {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while std::time::Instant::now() < deadline {
            if !pid_exists(pid) {
                return true;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        !pid_exists(pid)
    }

    #[cfg(unix)]
    fn write_exec_script(path: &Path, body: &str) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::write(path, body).unwrap();
        let mut perms = std::fs::metadata(path).unwrap().permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(path, perms).unwrap();
    }

    #[cfg(unix)]
    fn sh_quote(path: &Path) -> String {
        format!("'{}'", path.display().to_string().replace('\'', "'\\''"))
    }

    #[cfg(unix)]
    #[test]
    fn run_command_with_limits_timeout_drop_and_output_cap() {
        let dir = TestDir::new("cmd-limits");

        // 1. Timeout kills both child and forked grandchild (both with and without shell `wait`)
        // and reaps the direct child before returning so no zombie remains.
        for (idx, wait_in_shell) in [(1, true), (2, false)] {
            let marker = dir.path().join(format!("timeout_{idx}.pids"));
            let wait_line = if wait_in_shell { "wait\n" } else { "" };
            let script_body = format!(
                "sleep 30 &\nchild=$!\nprintf '%s\\n%s\\n' \"$$\" \"$child\" > {0}.tmp\nmv {0}.tmp {0}\n{wait_line}",
                sh_quote(&marker)
            );
            let mut cmd = std::process::Command::new("/bin/sh");
            cmd.args(["-c", &script_body]);
            let started = std::time::Instant::now();
            let err = run_command_with_limits(cmd, std::time::Duration::from_millis(150), 4096)
                .unwrap_err();
            assert_eq!(err.kind(), std::io::ErrorKind::TimedOut, "{err}");
            assert!(
                started.elapsed() < std::time::Duration::from_secs(5),
                "timeout wedged: {:?}",
                started.elapsed()
            );
            let pids = wait_for_pids(&marker, 2);
            let _guard = TestPidGuard(pids.clone());
            assert!(
                !pid_exists(pids[0]),
                "timed-out child pid {} was not reaped (zombie leaked)",
                pids[0]
            );
            assert!(
                wait_until_pid_gone(pids[1]),
                "grandchild pid {} survived timeout (wait_in_shell={wait_in_shell})",
                pids[1]
            );
        }

        // 2. Dropping ProcessGroupGuard kills the whole process group and reaps the child.
        {
            use std::os::unix::process::CommandExt;
            let marker = dir.path().join("drop.pids");
            let script_body = format!(
                "sleep 30 &\nchild=$!\nprintf '%s\\n%s\\n' \"$$\" \"$child\" > {0}.tmp\nmv {0}.tmp {0}\nwait",
                sh_quote(&marker)
            );
            let mut cmd = std::process::Command::new("/bin/sh");
            cmd.args(["-c", &script_body])
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .process_group(0);
            let guard = ProcessGroupGuard::new(cmd.spawn().unwrap());
            let pids = wait_for_pids(&marker, 2);
            let _pid_guard = TestPidGuard(pids.clone());
            assert!(pid_exists(pids[0]), "child pid {} not alive", pids[0]);
            assert!(pid_exists(pids[1]), "grandchild pid {} not alive", pids[1]);
            drop(guard);
            assert!(
                !pid_exists(pids[0]),
                "dropped child pid {} was not reaped (zombie leaked)",
                pids[0]
            );
            assert!(
                wait_until_pid_gone(pids[1]),
                "grandchild pid {} survived ProcessGroupGuard drop",
                pids[1]
            );
        }

        // 3. Stdout and stderr are capped cleanly without deadlocking on large output.
        let mut cap_cmd = std::process::Command::new("/bin/sh");
        cap_cmd.args([
            "-c",
            "head -c 65536 /dev/zero | tr '\\0' 'A'; head -c 65536 /dev/zero | tr '\\0' 'B' >&2",
        ]);
        let (_, out) =
            run_command_with_limits(cap_cmd, std::time::Duration::from_secs(5), 512).unwrap();
        assert!(out.status.success());
        assert_eq!(out.stdout.len(), 512);
        assert_eq!(out.stderr.len(), 512);
        assert!(out.stdout.iter().all(|&b| b == b'A'));
        assert!(out.stderr.iter().all(|&b| b == b'B'));
    }

    #[cfg(unix)]
    #[test]
    fn bwrap_probe_timeout_kills_group_and_reaps_zombie() {
        let dir = TestDir::new("bwrap-probe");

        let pass_probe = dir.path().join("bwrap-pass");
        write_exec_script(&pass_probe, "#!/bin/sh\nexit 0\n");
        let cmd_pass = bwrap_probe_command(&pass_probe);
        let probe_args: Vec<String> = cmd_pass
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert!(probe_args.contains(&"--die-with-parent".to_string()));
        assert_eq!(probe_args.last().map(String::as_str), Some("/bin/true"));
        assert!(probe_bwrap_command(
            cmd_pass,
            std::time::Duration::from_secs(2)
        ));

        let fail_probe = dir.path().join("bwrap-fail");
        write_exec_script(&fail_probe, "#!/bin/sh\nexit 1\n");
        assert!(!probe_bwrap_command(
            bwrap_probe_command(&fail_probe),
            std::time::Duration::from_secs(2)
        ));

        let marker = dir.path().join("probe.pids");
        let hang_probe = dir.path().join("bwrap-hang");
        write_exec_script(
            &hang_probe,
            "#!/bin/sh\nsleep 30 &\nchild=$!\nprintf '%s\\n%s\\n' \"$$\" \"$child\" > \"$FREEDAS_TEST_MARKER.tmp\"\nmv \"$FREEDAS_TEST_MARKER.tmp\" \"$FREEDAS_TEST_MARKER\"\nwait\n",
        );
        let mut hang_cmd = bwrap_probe_command(&hang_probe);
        hang_cmd.env("FREEDAS_TEST_MARKER", &marker);
        let started = std::time::Instant::now();
        assert!(!probe_bwrap_command(
            hang_cmd,
            std::time::Duration::from_millis(120)
        ));
        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "bwrap probe timeout wedged: {:?}",
            started.elapsed()
        );
        let pids = wait_for_pids(&marker, 2);
        let _guard = TestPidGuard(pids.clone());
        assert!(
            !pid_exists(pids[0]),
            "timed-out bwrap probe pid {} became a zombie",
            pids[0]
        );
        assert!(
            wait_until_pid_gone(pids[1]),
            "bwrap probe grandchild pid {} survived timeout",
            pids[1]
        );
    }

    #[cfg(unix)]
    #[test]
    fn run_with_denial_logging_enforces_timeout_caps_output_and_bounds_log_show() {
        let dir = TestDir::new("denial-log");

        // 1. `/usr/bin/log show` helper enforces timeout, kills its process group, and reaps.
        let log_marker = dir.path().join("log.pids");
        let hang_log = dir.path().join("fake-log-hang");
        write_exec_script(
            &hang_log,
            "#!/bin/sh\nsleep 30 &\nchild=$!\nprintf '%s\\n%s\\n' \"$$\" \"$child\" > \"$FREEDAS_TEST_MARKER.tmp\"\nmv \"$FREEDAS_TEST_MARKER.tmp\" \"$FREEDAS_TEST_MARKER\"\nwait\n",
        );
        // Pass marker via log_program env by testing run_command_with_limits + collect_macos_denials_with.
        let mut log_cmd = std::process::Command::new(&hang_log);
        log_cmd.env("FREEDAS_TEST_MARKER", &log_marker);
        let err = run_command_with_limits(
            log_cmd,
            std::time::Duration::from_millis(120),
            MAX_DENIAL_OUTPUT_BYTES,
        )
        .unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::TimedOut);
        let pids = wait_for_pids(&log_marker, 2);
        let _guard = TestPidGuard(pids.clone());
        assert!(
            !pid_exists(pids[0]),
            "log child pid {} leaked zombie",
            pids[0]
        );
        assert!(
            wait_until_pid_gone(pids[1]),
            "log grandchild pid {} survived timeout",
            pids[1]
        );

        let hang_log_no_env = dir.path().join("fake-log-sleep");
        write_exec_script(&hang_log_no_env, "#!/bin/sh\nsleep 30\n");
        let started = std::time::Instant::now();
        let denials = collect_macos_denials_with(
            &hang_log_no_env,
            3,
            4242,
            std::time::Duration::from_millis(120),
            512,
        );
        assert!(denials.is_empty());
        assert!(started.elapsed() < std::time::Duration::from_secs(5));

        // 2. `/usr/bin/log show` helper caps stdout cleanly and parses lines within the cap.
        let cap_log = dir.path().join("fake-log-cap");
        write_exec_script(
            &cap_log,
            "#!/bin/sh\nprintf '2026-11-29 17:00:00.123 Df kernel[0:1] (Sandbox) System Policy: sh(4242) deny(1) file-write-create /etc/hosts\\n'\nhead -c 65536 /dev/zero | tr '\\0' 'X'\n",
        );
        let parsed =
            collect_macos_denials_with(&cap_log, 3, 4242, std::time::Duration::from_secs(5), 512);
        assert_eq!(parsed.len(), 1, "{parsed:?}");
        assert_eq!(parsed[0].operation, "file-write-create");

        let late_log = dir.path().join("fake-log-late");
        write_exec_script(
            &late_log,
            "#!/bin/sh\nhead -c 2048 /dev/zero | tr '\\0' 'X'\nprintf '\\n2026-11-29 17:00:00.123 Df kernel[0:1] (Sandbox) System Policy: sh(4242) deny(1) file-write-create /etc/hosts\\n'\n",
        );
        let dropped =
            collect_macos_denials_with(&late_log, 3, 4242, std::time::Duration::from_secs(5), 512);
        assert!(
            dropped.is_empty(),
            "output beyond cap must not be parsed: {dropped:?}"
        );

        // 3. End-to-end `run_with_denial_logging` / `run_with_denial_logging_with` when a sandbox backend exists.
        #[cfg(target_os = "macos")]
        let sandbox_usable = can_run_seatbelt();
        #[cfg(not(target_os = "macos"))]
        let sandbox_usable = available();
        if sandbox_usable {
            let ws = dir.path().join("ws");
            std::fs::create_dir_all(&ws).unwrap();
            let fast_timeout =
                SandboxPolicy::for_mode("workspace-write", &ws, &[], "deny", 500).unwrap();
            let marker = ws.join("sbx.pids");
            let cmd_str = format!(
                "sleep 30 &\nchild=$!\nprintf '%s\\n%s\\n' \"$$\" \"$child\" > {0}.tmp\nmv {0}.tmp {0}\nwait",
                sh_quote(&marker)
            );
            let err =
                run_with_denial_logging(&fast_timeout, "/bin/sh", &["-c", &cmd_str], Some(&ws))
                    .unwrap_err();
            assert_eq!(err.kind(), std::io::ErrorKind::TimedOut, "{err}");
            assert!(!ws.join(".git").exists());
            assert!(!ws.join(".freedas").exists());
            let sbx_pids = wait_for_pids(&marker, 2);
            let _sbx_guard = TestPidGuard(sbx_pids.clone());
            assert!(
                wait_until_pid_gone(sbx_pids[0]) && wait_until_pid_gone(sbx_pids[1]),
                "sandboxed timeout left live pids: {sbx_pids:?}"
            );

            let normal =
                SandboxPolicy::for_mode("workspace-write", &ws, &[], "deny", 5000).unwrap();
            let (cap_out, _) = run_with_denial_logging_with(
                &normal,
                "/bin/sh",
                &[
                    "-c",
                    "head -c 16384 /dev/zero | tr '\\0' 'A'; head -c 16384 /dev/zero | tr '\\0' 'B' >&2",
                ],
                Some(&ws),
                &hang_log_no_env,
                std::time::Duration::from_millis(100),
                256,
            )
            .unwrap();
            assert!(cap_out.status.success());
            assert_eq!(cap_out.stdout.len(), 256);
            assert_eq!(cap_out.stderr.len(), 256);

            // Failing sandboxed command must not hang even if log_program wedges.
            let started = std::time::Instant::now();
            let (fail_out, _) = run_with_denial_logging_with(
                &normal,
                "/bin/sh",
                &["-c", "exit 1"],
                Some(&ws),
                &hang_log_no_env,
                std::time::Duration::from_millis(120),
                512,
            )
            .unwrap();
            assert!(!fail_out.status.success());
            assert!(started.elapsed() < std::time::Duration::from_secs(5));
        }
    }
}
