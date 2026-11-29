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
        match mode.trim().to_ascii_lowercase().as_str() {
            "full-access" | "danger-full-access" => None,
            "read-only" | "readonly" => Some(Self {
                read: vec![root.clone()],
                write: Vec::new(),
                network: network.to_string(),
                env_allowlist: Vec::new(),
                timeout_ms,
                cwd: Some(root),
                allow_all_reads: false,
            }),
            _ => {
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
}

/// Readable regardless of policy: the toolchain needs them to start.
const SYSTEM_READ_PATHS: &[&str] = &[
    "/usr",
    "/bin",
    "/sbin",
    "/System",
    "/Library",
    "/opt/homebrew",
    "/usr/local",
    "/etc",
    "/private/etc",
    "/dev",
    "/private/var/folders",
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
        let mut child = match std::process::Command::new(bwrap)
            .args([
                "--die-with-parent",
                "--unshare-all",
                "--ro-bind",
                "/",
                "/",
                "--",
                "/bin/true",
            ])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
        {
            Ok(c) => c,
            Err(_) => return false,
        };
        // A wedged namespace setup must not hang session start.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        loop {
            match child.try_wait() {
                Ok(Some(s)) => return s.success(),
                Ok(None) if std::time::Instant::now() < deadline => {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                Ok(None) => {
                    let _ = child.kill();
                    return false;
                }
                Err(_) => return false,
            }
        }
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

/// Generate a macOS sandbox profile.
///
/// Note: `/tmp`, `/private/tmp`, and `/private/var/folders` are shared scratch
/// on macOS. `sandbox-exec` cannot bind-mount a private tmpfs the way bwrap
/// does on Linux, so per-run tmp isolation (a fresh dir under a policy write
/// root exported via `TMPDIR`) is caller-side and out of scope here.
pub fn macos_profile(policy: &SandboxPolicy) -> String {
    let mut s = String::from("(version 1)\n(deny default)\n");
    // Stock Rust gate commands live outside /usr: rustup shims in
    // ~/.cargo/bin, `cargo install` binaries in ~/.local/bin, and toolchains
    // under /opt. Allow exec there; everything else stays deny-by-default.
    let mut exec_rule = String::from(
        "(allow process-exec (subpath \"/bin\") (subpath \"/usr/bin\") (subpath \"/usr/sbin\") (subpath \"/usr/local/bin\") (subpath \"/opt/homebrew/bin\") (subpath \"/opt/local/bin\") (subpath \"/opt/bin\")",
    );
    if let Ok(home) = std::env::var("HOME")
        && !home.is_empty()
    {
        let home = PathBuf::from(home);
        for sub in [".cargo/bin", ".local/bin"] {
            exec_rule.push_str(&format!(" (subpath \"{}\")", esc(&home.join(sub))));
        }
    }
    exec_rule.push_str(")\n");
    s.push_str(&exec_rule);
    s.push_str("(allow process-fork)\n");
    if policy.allow_all_reads {
        eprintln!("freedas: sandbox: allowing all file reads because allow_all_reads is set");
        s.push_str("(allow file-read*)\n");
    } else {
        s.push_str("(allow file-read*");
        for p in SYSTEM_READ_PATHS {
            s.push_str(&format!(" (subpath \"{p}\")"));
        }
        for p in policy.read.iter().chain(policy.write.iter()) {
            s.push_str(&format!(" (subpath \"{}\")", esc(p)));
        }
        s.push_str(")\n");
        // Seatbelt denies lookup at every unlisted ancestor, so startup/getcwd
        // fails without traversal rights. Literal file-read-data on a directory
        // exposes only names for traversal, not contents outside policy roots.
        let mut literals = vec!["/".to_string(), "/private".to_string(), "/var".to_string()];
        for p in policy.read.iter().chain(policy.write.iter()) {
            let canon = std::fs::canonicalize(p).unwrap_or_else(|_| p.clone());
            for anc in canon.ancestors() {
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
    // /private/var/folders stays writable because DARWIN_USER_TEMP_DIR lives
    // under it and system APIs need confstr() to keep working.
    s.push_str("(allow file-write* (subpath \"/private/var/folders\")");
    for p in &policy.write {
        s.push_str(&format!(" (subpath \"{}\")", esc(p)));
    }
    s.push_str(")\n");
    // Protect `.git` inside writable roots from hook forgery and repo tampering.
    for p in &policy.write {
        let git_dir = p.join(".git");
        s.push_str(&format!(
            "(deny file-write* (subpath \"{}\"))\n",
            esc(&git_dir)
        ));
    }
    s.push_str("(allow sysctl-read)\n(allow mach-lookup)\n");
    if network_allowed(&policy.network) {
        s.push_str("(allow network*)\n");
    } else {
        s.push_str("(deny network*)\n");
    }
    s
}

fn bwrap_command(policy: &SandboxPolicy, program: &str, args: &[&str]) -> Vec<String> {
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
    // /etc is needed for nsswitch.conf, passwd, and TLS certs.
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
    for p in &policy.read {
        let covered = policy.write.iter().any(|w| p.starts_with(w))
            || p == Path::new("/tmp")
            || p.starts_with("/usr")
            || p.starts_with("/bin")
            || p.starts_with("/sbin")
            || p.starts_with("/lib")
            || p == Path::new("/etc")
            || p == Path::new("/proc")
            || p == Path::new("/dev");
        if !covered {
            out.push("--ro-bind-try".to_string());
            out.push(p.to_string_lossy().to_string());
            out.push(p.to_string_lossy().to_string());
        }
    }
    for p in &policy.write {
        out.push("--bind".to_string());
        out.push(p.to_string_lossy().to_string());
        out.push(p.to_string_lossy().to_string());
        let git_dir = p.join(".git");
        if git_dir.exists() {
            out.push("--ro-bind".to_string());
            out.push(git_dir.to_string_lossy().to_string());
            out.push(git_dir.to_string_lossy().to_string());
        }
    }
    if let Some(cwd) = &policy.cwd {
        // Canonicalize so `proj/../proj` or a symlinked cwd cannot pass a
        // lexical prefix check that the kernel would resolve differently.
        let canon = std::fs::canonicalize(cwd).unwrap_or_else(|_| cwd.clone());
        if policy
            .write
            .iter()
            .chain(policy.read.iter())
            .any(|root| canon.starts_with(root))
        {
            out.push("--chdir".to_string());
            out.push(cwd.to_string_lossy().to_string());
        }
    }
    out.push("--".to_string());
    out.push(program.to_string());
    out.extend(args.iter().map(|a| a.to_string()));
    out
}

/// Wrap a command with the platform sandbox. `None` means no backend is
/// available; the caller must warn and decide what to do.
pub fn wrap_command(policy: &SandboxPolicy, program: &str, args: &[&str]) -> Option<Vec<String>> {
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
        Some(out)
    } else if bwrap_works() {
        Some(bwrap_command(policy, program, args))
    } else {
        None
    }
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
}
