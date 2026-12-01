//! Shared types: configuration, paths, IDs, errors, events, redaction.

pub mod config;
pub mod error;
pub mod event;
pub mod fence;
pub mod id;
pub mod paths;
pub mod redact;

pub use config::{
    Config, MemoryConfig, PermissionConfig, RouterConfig, SandboxConfig, StandardsConfig,
    TuiConfig, is_project_trust_decided, is_project_trusted, save_config_key, save_config_patch,
    set_project_trusted,
};
pub use error::FreedasError;
pub use id::{MessageId, PartId, SessionId};
pub use paths::Paths;

pub type Result<T, E = FreedasError> = std::result::Result<T, E>;

/// Byte offset of the first ASCII case-insensitive occurrence of `needle` inside
/// `haystack`. Only ASCII letters are folded, so every returned offset lies on
/// a valid UTF-8 boundary in `haystack`.
pub fn find_ascii_ci(haystack: &str, needle: &str) -> Option<usize> {
    let n = needle.as_bytes();
    if n.is_empty() {
        return Some(0);
    }
    let h = haystack.as_bytes();
    if n.len() > h.len() {
        return None;
    }
    h.windows(n.len()).enumerate().find_map(|(idx, w)| {
        (haystack.is_char_boundary(idx)
            && haystack.is_char_boundary(idx + n.len())
            && w.eq_ignore_ascii_case(n))
        .then_some(idx)
    })
}

/// True when `needle` occurs anywhere in `haystack` (ASCII case-insensitive).
pub fn contains_ascii_ci(haystack: &str, needle: &str) -> bool {
    find_ascii_ci(haystack, needle).is_some()
}

/// True when `s` starts with `prefix` (ASCII case-insensitive).
pub fn starts_with_ascii_ci(s: &str, prefix: &str) -> bool {
    s.get(..prefix.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
}

/// True when `s` ends with `suffix` (ASCII case-insensitive).
pub fn ends_with_ascii_ci(s: &str, suffix: &str) -> bool {
    s.len()
        .checked_sub(suffix.len())
        .and_then(|start| s.get(start..))
        .is_some_and(|tail| tail.eq_ignore_ascii_case(suffix))
}

/// True when `s` equals any candidate in `candidates` (ASCII case-insensitive).
pub fn eq_any_ascii_ci(s: &str, candidates: &[&str]) -> bool {
    candidates.iter().any(|c| s.eq_ignore_ascii_case(c))
}

/// Slash commands owned by the product; skills, commands, and sync imports may not shadow these.
pub const BUILTIN_COMMANDS: &[&str] = &[
    "new",
    "clear",
    "sessions",
    "resume",
    "continue",
    "rename",
    "fork",
    "archive",
    "unarchive",
    "delete",
    "compact",
    "summarize",
    "recap",
    "btw",
    "side",
    "goal",
    "undo",
    "redo",
    "diff",
    "search",
    "editor",
    "move",
    "cd",
    "pwd",
    "worktree",
    "export",
    "copy",
    "timestamps",
    "thinking",
    "theme",
    "vim",
    "raw",
    "status",
    "statusline",
    "presets",
    "preset",
    "debug",
    "debug-config",
    "changelog",
    "help",
    "exit",
    "quit",
    "q",
    "init",
    "sync",
    "adopt",
    "config",
    "agents",
    "plan",
    "model",
    "models",
    "variants",
    "permissions",
    "approvals",
    "sandbox",
    "mcps",
    "hooks",
    "ps",
    "stop",
    "clean",
    "login",
    "logout",
    "credits",
    "usage",
    "workspace",
    "billing",
    "org",
    "orgs",
    "switch-org",
    "remote",
    "rc",
    "update",
    "code-standards",
    "ui-standards",
    "review",
    "standards-review",
    "standards-audit",
    "ui-review",
    "ui-audit",
    "quick-plan",
    "plan-quick",
    "deep-plan",
    "plan-deep",
];

/// True when `id` (with or without a leading `/`) matches a built-in product command.
pub fn is_reserved_command_name(id: &str) -> bool {
    let name = id.trim_start_matches('/');
    BUILTIN_COMMANDS
        .iter()
        .any(|b| b.eq_ignore_ascii_case(name))
}

/// Read at most `max_bytes` from a regular file, optionally refusing symlinks on
/// the leaf path, and decode the bytes as UTF-8.
pub fn read_capped_bytes(
    path: &std::path::Path,
    max_bytes: usize,
    reject_symlink: bool,
) -> std::io::Result<Vec<u8>> {
    use std::io::Read;

    if reject_symlink && std::fs::symlink_metadata(path)?.file_type().is_symlink() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("refusing symlink file {}", path.display()),
        ));
    }
    let file = std::fs::File::open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("not a regular file: {}", path.display()),
        ));
    }
    if meta.len() > max_bytes as u64 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("file {} exceeds {max_bytes} byte limit", path.display()),
        ));
    }
    let mut bytes = Vec::new();
    file.take((max_bytes + 1) as u64).read_to_end(&mut bytes)?;
    if bytes.len() > max_bytes {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("file {} exceeds {max_bytes} byte limit", path.display()),
        ));
    }
    Ok(bytes)
}

/// Read at most `max_bytes` from a regular file, optionally refusing symlinks on
/// the leaf path, and decode as UTF-8.
pub fn read_capped_utf8(
    path: &std::path::Path,
    max_bytes: usize,
    reject_symlink: bool,
) -> std::io::Result<String> {
    let bytes = read_capped_bytes(path, max_bytes, reject_symlink)?;
    String::from_utf8(bytes).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}

/// Atomically write `bytes` to `path` via an owner-only (`0600` on Unix)
/// temporary file and `rename`, syncing file and parent directory metadata so
/// concurrent readers never observe empty or partially written files.
pub fn write_atomic_0600(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    write_atomic_inner(path, bytes, true, false)
}

/// Atomically write a non-secret regular file (e.g. project scaffolds),
/// refusing leaf symlinks on `path`, preserving existing regular-file mode when
/// present, and staging through a `create_new` temporary file before `rename`.
pub fn write_atomic_file(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    write_atomic_inner(path, bytes, false, true)
}

fn write_atomic_inner(
    path: &std::path::Path,
    bytes: &[u8],
    owner_only: bool,
    reject_symlink: bool,
) -> std::io::Result<()> {
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(0);
    if reject_symlink {
        match std::fs::symlink_metadata(path) {
            Ok(meta) if meta.file_type().is_symlink() || !meta.is_file() => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    format!("refusing non-regular or symlink file {}", path.display()),
                ));
            }
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => {
            std::fs::create_dir_all(p)?;
            p
        }
        _ => std::path::Path::new("."),
    };
    let existing_perms = if owner_only {
        None
    } else {
        std::fs::symlink_metadata(path)
            .ok()
            .filter(|m| m.is_file() && !m.file_type().is_symlink())
            .map(|m| m.permissions())
    };
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy())
        .filter(|n| !n.is_empty())
        .unwrap_or(std::borrow::Cow::Borrowed("tmp"));
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(".{name}.{}.{seq}.tmp", std::process::id()));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    if owner_only {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&tmp)?;
    let write_outcome = (|| -> std::io::Result<()> {
        file.write_all(bytes)?;
        file.sync_all()?;
        Ok(())
    })();
    drop(file);
    if write_outcome.is_err() {
        let _ = std::fs::remove_file(&tmp);
        return write_outcome;
    }
    if let Some(perms) = existing_perms {
        let _ = std::fs::set_permissions(&tmp, perms);
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    #[cfg(unix)]
    if let Ok(dir) = std::fs::File::open(parent) {
        let _ = dir.sync_all();
    }
    Ok(())
}

#[cfg(test)]
mod ascii_ci_tests {
    use super::*;

    #[test]
    fn ascii_ci_helpers_handle_utf8_boundaries() {
        assert_eq!(find_ascii_ci("Note İ ALWAYS test", "always"), Some(8));
        assert!(contains_ascii_ci("Authorization", "AUTH"));
        assert!(starts_with_ascii_ci("auth_token", "AUTH_"));
        assert!(ends_with_ascii_ci("my_Auth", "_auth"));
        assert!(eq_any_ascii_ci("DarK", &["light", "dark"]));
        assert!(!starts_with_ascii_ci("é", "e"));
        assert!(!ends_with_ascii_ci("é", "e"));
    }

    #[test]
    fn write_atomic_0600_preserves_complete_payload_and_private_mode() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("nested").join("relay.pid");
        write_atomic_0600(&target, b"12345").unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"12345");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&target).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }

        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stop_reader = stop.clone();
        let reader_path = target.clone();
        let reader = std::thread::spawn(move || {
            while !stop_reader.load(std::sync::atomic::Ordering::Relaxed) {
                let bytes = std::fs::read(&reader_path).unwrap();
                assert!(
                    bytes == b"12345" || bytes == b"67890",
                    "observed torn/empty atomic file read: {bytes:?}"
                );
            }
        });
        for i in 0..40 {
            let payload = if i % 2 == 0 { b"67890" } else { b"12345" };
            write_atomic_0600(&target, payload).unwrap();
        }
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        reader.join().unwrap();
    }

    #[test]
    fn read_capped_and_reserved_command_helpers_work() {
        assert!(is_reserved_command_name("model"));
        assert!(is_reserved_command_name("/Diff"));
        assert!(!is_reserved_command_name("my-custom-skill"));

        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("note.txt");
        std::fs::write(&file, "hello").unwrap();
        assert_eq!(read_capped_utf8(&file, 5, true).unwrap(), "hello");
        assert!(read_capped_utf8(&file, 4, true).is_err());

        #[cfg(unix)]
        {
            let link = dir.path().join("link.txt");
            std::os::unix::fs::symlink(&file, &link).unwrap();
            assert!(read_capped_utf8(&link, 16, true).is_err());
            assert_eq!(read_capped_utf8(&link, 16, false).unwrap(), "hello");
            let err = write_atomic_file(&link, b"nope").unwrap_err();
            assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
            assert_eq!(std::fs::read_to_string(&file).unwrap(), "hello");
        }
    }
}
