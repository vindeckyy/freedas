//! Desktop notifications via OSC 9 and terminal BEL on real TTYs.

use std::io::{IsTerminal, Write};

use freedas_core::config::{TuiConfig, TuiNotifications};

const MAX_OSC9_MESSAGE_CHARS: usize = 120;
const GHOSTTY_MAX_SEQ_BYTES: usize = 255;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NotifyEvent {
    TurnComplete,
    ApprovalRequested,
}

impl NotifyEvent {
    fn key(self) -> &'static str {
        match self {
            Self::TurnComplete => "agent-turn-complete",
            Self::ApprovalRequested => "approval-requested",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NotificationMethod {
    Osc9,
    Bel,
}

/// Environment snapshot for pure terminal capability resolution.
#[derive(Debug, Clone, Default)]
pub(crate) struct TermEnv {
    pub is_tty: bool,
    pub term: String,
    pub term_program: String,
    pub in_tmux: bool,
    pub is_ghostty: bool,
    pub has_osc9_env: bool,
}

impl TermEnv {
    pub(crate) fn detect() -> Self {
        let term = std::env::var("TERM").unwrap_or_default();
        let term_program = std::env::var("TERM_PROGRAM").unwrap_or_default();
        let in_tmux = std::env::var_os("TMUX").is_some_and(|v| !v.is_empty());
        let is_ghostty = term_program.eq_ignore_ascii_case("ghostty")
            || crate::contains_ascii_ci(&term, "ghostty")
            || std::env::var_os("GHOSTTY_RESOURCES_DIR").is_some_and(|v| !v.is_empty());
        let has_osc9_env = is_ghostty
            || std::env::var_os("ITERM_SESSION_ID").is_some_and(|v| !v.is_empty())
            || std::env::var_os("WEZTERM_EXECUTABLE").is_some_and(|v| !v.is_empty())
            || std::env::var_os("KITTY_WINDOW_ID").is_some_and(|v| !v.is_empty())
            || std::env::var_os("WT_SESSION").is_some_and(|v| !v.is_empty());
        Self {
            is_tty: std::io::stdout().is_terminal(),
            term,
            term_program,
            in_tmux,
            is_ghostty,
            has_osc9_env,
        }
    }
}

pub(crate) fn event_enabled(pref: &TuiNotifications, event: NotifyEvent) -> bool {
    match pref {
        TuiNotifications::Enabled(on) => *on,
        TuiNotifications::Events(list) => list
            .iter()
            .any(|item| item.trim().eq_ignore_ascii_case(event.key())),
    }
}

pub(crate) fn resolve_method(configured: &str, env: &TermEnv) -> Option<NotificationMethod> {
    const OSC9_TERM_PROGRAMS: &[&str] = &[
        "iterm.app",
        "wezterm",
        "ghostty",
        "warpterminal",
        "vscode",
        "hyper",
        "tabby",
        "mintty",
        "rio",
    ];
    const OSC9_TERMS: &[&str] = &["kitty", "wezterm", "foot", "ghostty"];

    if !env.is_tty {
        return None;
    }
    let term = env.term.trim();
    if term.is_empty() || term.eq_ignore_ascii_case("dumb") {
        return None;
    }
    let cfg = configured.trim();
    if crate::eq_any_ascii_ci(cfg, &["off", "none", "false"]) {
        None
    } else if cfg.eq_ignore_ascii_case("bel") {
        Some(NotificationMethod::Bel)
    } else if cfg.eq_ignore_ascii_case("osc9") {
        Some(NotificationMethod::Osc9)
    } else {
        if env.term_program.eq_ignore_ascii_case("apple_terminal") {
            return Some(NotificationMethod::Bel);
        }
        let tp = env.term_program.trim();
        let supports_osc9 = env.has_osc9_env
            || crate::eq_any_ascii_ci(tp, OSC9_TERM_PROGRAMS)
            || OSC9_TERMS.iter().any(|t| crate::contains_ascii_ci(term, t));
        Some(if supports_osc9 {
            NotificationMethod::Osc9
        } else {
            NotificationMethod::Bel
        })
    }
}

/// Strip control characters and collapse whitespace so untrusted tool/model
/// output can never forge OSC/CSI escape sequences inside a notification.
pub(crate) fn sanitize_message(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len().min(MAX_OSC9_MESSAGE_CHARS));
    let mut char_count = 0usize;
    let mut prev_space = false;
    for ch in raw.chars() {
        if ch.is_control() {
            if matches!(ch, '\n' | '\r' | '\t') && !out.is_empty() && !prev_space {
                out.push(' ');
                char_count += 1;
                prev_space = true;
                if char_count >= MAX_OSC9_MESSAGE_CHARS {
                    break;
                }
            }
            continue;
        }
        if ch == ' ' {
            if !out.is_empty() && !prev_space {
                out.push(' ');
                char_count += 1;
                prev_space = true;
                if char_count >= MAX_OSC9_MESSAGE_CHARS {
                    break;
                }
            }
            continue;
        }
        out.push(ch);
        char_count += 1;
        prev_space = false;
        if char_count >= MAX_OSC9_MESSAGE_CHARS {
            break;
        }
    }
    out.trim_end().to_string()
}

fn truncate_utf8_bytes(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// Encode a clean OSC 9 or BEL notification payload, wrapping OSC 9 in tmux
/// DCS passthrough when inside `$TMUX`.
pub(crate) fn encode_notification(
    method: NotificationMethod,
    message: &str,
    env: &TermEnv,
) -> Vec<u8> {
    match method {
        NotificationMethod::Bel => b"\x07".to_vec(),
        NotificationMethod::Osc9 => {
            let clean = sanitize_message(message);
            let body = if clean.is_empty() {
                "Freedas".to_string()
            } else {
                clean
            };
            let max_msg_bytes = if env.is_ghostty {
                let overhead = if env.in_tmux { 11 } else { 5 };
                GHOSTTY_MAX_SEQ_BYTES.saturating_sub(overhead)
            } else {
                usize::MAX
            };
            let bounded = truncate_utf8_bytes(&body, max_msg_bytes);
            if env.in_tmux {
                format!("\x1bPtmux;\x1b\x1b]9;{bounded}\x07\x1b\\").into_bytes()
            } else {
                format!("\x1b]9;{bounded}\x07").into_bytes()
            }
        }
    }
}

pub(crate) fn emit(cfg: &TuiConfig, event: NotifyEvent, message: &str) {
    if !event_enabled(&cfg.notifications, event)
        || crate::eq_any_ascii_ci(cfg.notification_method.trim(), &["off", "none", "false"])
    {
        return;
    }
    emit_with_env(cfg, event, message, &TermEnv::detect());
}

fn emit_with_env(cfg: &TuiConfig, event: NotifyEvent, message: &str, env: &TermEnv) {
    if !event_enabled(&cfg.notifications, event) {
        return;
    }
    let Some(method) = resolve_method(&cfg.notification_method, env) else {
        return;
    };
    let bytes = encode_notification(method, message, env);
    let mut stdout = std::io::stdout().lock();
    let _ = stdout.write_all(&bytes);
    let _ = stdout.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tty_env(term_program: &str) -> TermEnv {
        TermEnv {
            is_tty: true,
            term: "xterm-256color".into(),
            term_program: term_program.into(),
            in_tmux: false,
            is_ghostty: term_program.eq_ignore_ascii_case("ghostty"),
            has_osc9_env: matches!(term_program, "iTerm.app" | "WezTerm" | "ghostty"),
        }
    }

    #[test]
    fn non_tty_and_dumb_term_suppress_notifications() {
        let mut env = tty_env("iTerm.app");
        env.is_tty = false;
        assert_eq!(resolve_method("auto", &env), None);
        assert_eq!(resolve_method("osc9", &env), None);

        env.is_tty = true;
        env.term = "dumb".into();
        assert_eq!(resolve_method("auto", &env), None);
        assert_eq!(resolve_method("bel", &env), None);
    }

    #[test]
    fn resolves_osc9_bel_and_off_respecting_terminal_type() {
        assert_eq!(
            resolve_method("auto", &tty_env("iTerm.app")),
            Some(NotificationMethod::Osc9)
        );
        assert_eq!(
            resolve_method("auto", &tty_env("Apple_Terminal")),
            Some(NotificationMethod::Bel)
        );
        assert_eq!(
            resolve_method("auto", &tty_env("")),
            Some(NotificationMethod::Bel)
        );
        assert_eq!(
            resolve_method("osc9", &tty_env("")),
            Some(NotificationMethod::Osc9)
        );
        assert_eq!(
            resolve_method("bel", &tty_env("iTerm.app")),
            Some(NotificationMethod::Bel)
        );
        assert_eq!(resolve_method("off", &tty_env("iTerm.app")), None);
        assert_eq!(resolve_method(" NONE ", &tty_env("iTerm.app")), None);
        assert_eq!(
            resolve_method(" OSC9 ", &tty_env("")),
            Some(NotificationMethod::Osc9)
        );
        assert_eq!(
            sanitize_message(&"é".repeat(MAX_OSC9_MESSAGE_CHARS + 10))
                .chars()
                .count(),
            MAX_OSC9_MESSAGE_CHARS
        );
    }

    #[test]
    fn event_filter_respects_bool_and_event_allowlist() {
        assert!(event_enabled(
            &TuiNotifications::Enabled(true),
            NotifyEvent::TurnComplete
        ));
        assert!(!event_enabled(
            &TuiNotifications::Enabled(false),
            NotifyEvent::ApprovalRequested
        ));
        let only_turn = TuiNotifications::Events(vec!["agent-turn-complete".into()]);
        assert!(event_enabled(&only_turn, NotifyEvent::TurnComplete));
        assert!(!event_enabled(&only_turn, NotifyEvent::ApprovalRequested));
    }

    #[test]
    fn encodes_sanitized_osc9_tmux_and_ghostty_length_cap() {
        let mut env = tty_env("ghostty");
        let seq = encode_notification(
            NotificationMethod::Osc9,
            "done:\x1b]9;hijack\x07\nnext line\t\x7f",
            &env,
        );
        let text = String::from_utf8(seq).unwrap();
        assert!(text.starts_with("\x1b]9;"));
        assert!(text.ends_with('\x07'));
        assert!(!text.contains("hijack") || text.contains("done:"));
        assert!(!text[4..text.len() - 1].contains('\x1b'));
        assert!(!text[4..text.len() - 1].contains('\x07'));
        assert!(!text.contains('\n'));

        let long_msg = "x".repeat(400);
        let bounded = encode_notification(NotificationMethod::Osc9, &long_msg, &env);
        assert!(bounded.len() <= GHOSTTY_MAX_SEQ_BYTES);

        env.in_tmux = true;
        let tmux_seq = encode_notification(NotificationMethod::Osc9, "ready", &env);
        assert_eq!(tmux_seq, b"\x1bPtmux;\x1b\x1b]9;ready\x07\x1b\\");

        let bel = encode_notification(NotificationMethod::Bel, "ignored", &env);
        assert_eq!(bel, b"\x07");
    }
}
