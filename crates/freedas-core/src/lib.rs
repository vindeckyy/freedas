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

/// Atomically write `bytes` to `path` via an owner-only (`0600` on Unix)
/// temporary file and `rename`, syncing file and parent directory metadata so
/// concurrent readers never observe empty or partially written files.
pub fn write_atomic_0600(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(0);
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => {
            std::fs::create_dir_all(p)?;
            p
        }
        _ => std::path::Path::new("."),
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
    {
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
}
