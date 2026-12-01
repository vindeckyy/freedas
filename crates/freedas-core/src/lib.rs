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
}
