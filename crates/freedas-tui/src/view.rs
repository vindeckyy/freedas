use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};
use unicode_width::UnicodeWidthChar;
use unicode_width::UnicodeWidthStr;

use crate::composer::wrap;
use crate::config_panel;
use crate::style;

const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
const PERMISSION_KEYS: &str = "a/1 allow once · A/2 always · p/3 allow prefix · d/4/Esc deny";
pub(crate) const PAGER_KEYS_HINT: &str = "Esc/?/q close · Up/Down/PgUp/PgDn scroll · Home/End jump";
const TRANSCRIPT_FIND_HINT: &str =
    "Enter jump · Up/Down or Ctrl+N/P step · Ctrl+U/W edit · Esc close";

pub(crate) fn header_line(
    project: &str,
    branch: &str,
    agent: &str,
    model: &str,
    usage: (i64, i64, f64),
    width: u16,
) -> String {
    let (tokens_in, tokens_out, cost) = usage;
    let line = format!(
        "freedas · {project} ({branch}) · {agent} · {model} · {} in / {} out · ${cost:.2}",
        short_tokens(tokens_in),
        short_tokens(tokens_out),
    );
    truncate(&line, width as usize)
}

fn truncate(s: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    if UnicodeWidthStr::width(s) <= width {
        return s.to_string();
    }
    let mut out = String::new();
    let mut used = 0usize;
    for ch in s.chars() {
        let w = ch.width().unwrap_or(1).max(1);
        if used + w > width.saturating_sub(1) {
            break;
        }
        out.push(ch);
        used += w;
    }
    out.push('…');
    out
}

/// `<model> · <variant>` for the header; the bare model when no variant is set.
pub(crate) fn model_label(model: Option<&str>, variant: Option<&str>) -> String {
    match variant {
        Some(variant) if !variant.is_empty() => {
            format!("{} · {variant}", model.unwrap_or("auto"))
        }
        _ => model.unwrap_or("auto").to_string(),
    }
}

pub(crate) fn short_tokens(n: i64) -> String {
    let magnitude = n.unsigned_abs();
    if magnitude < 1_000 {
        n.to_string()
    } else if magnitude < 1_000_000 {
        format!("{:.1}k", n as f64 / 1_000.0)
    } else {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    }
}

pub(crate) fn spinner(elapsed: Duration) -> &'static str {
    SPINNER[(elapsed.as_millis() / 100) as usize % SPINNER.len()]
}

pub(crate) fn running_line(activity: &str, elapsed: Duration, queued: usize) -> String {
    let mut line = format!(
        "{} {activity} ({}s · Esc to interrupt)",
        spinner(elapsed),
        elapsed.as_secs()
    );
    if queued > 0 {
        line.push_str(&format!(" · {queued} queued"));
    }
    line
}

#[derive(Default)]
pub(crate) struct FooterState {
    pub permission: bool,
    pub permission_hint: Option<&'static str>,
    pub trust_prompt: bool,
    pub cwd_mismatch: bool,
    pub login_picker: bool,
    pub login_picker_method: bool,
    pub login_picker_onboarding: bool,
    pub sessions_picker: bool,
    pub sessions_fork: bool,
    pub plan_prompt: bool,
    pub backtrack: bool,
    pub shortcuts: bool,
    pub help: bool,
    pub diff_view: bool,
    pub transcript_find: bool,
    pub search: bool,
    pub transcript: bool,
    pub login: bool,
    pub sync: bool,
    pub shell_mode: bool,
    pub shell_running: bool,
    pub running: bool,
    pub queued: usize,
    pub picker: bool,
    pub picker_models: bool,
    pub slash: bool,
    pub file: bool,
    pub quit_armed: bool,
    pub esc_armed: bool,
    pub draft: bool,
    pub vim_enabled: bool,
    pub vim_normal: bool,
    pub unseen: usize,
}

pub(crate) fn footer_hint(s: &FooterState) -> String {
    let mut hint = if s.permission {
        s.permission_hint.unwrap_or(PERMISSION_KEYS).to_string()
    } else if s.trust_prompt {
        "Up/Down select · Enter confirm · Esc read-only".to_string()
    } else if s.cwd_mismatch {
        "Up/Down move · Enter confirm · Esc cancel".to_string()
    } else if s.login_picker {
        if s.login_picker_method {
            "Up/Down move · Enter sign in · 1-9 quick select · Esc back".to_string()
        } else if s.login_picker_onboarding {
            "Type to filter · Up/Down move · Enter select · Esc Skip for now".to_string()
        } else {
            "Type to filter · Up/Down move · Enter select · Esc cancel".to_string()
        }
    } else if s.sessions_picker {
        if s.sessions_fork {
            "Enter fork · Tab scope · Ctrl+O archived · Ctrl+S sort · Ctrl+T preview · Esc close"
                .to_string()
        } else {
            "Enter resume · Tab scope · Ctrl+O archived · Ctrl+S sort · Ctrl+T preview · Esc close"
                .to_string()
        }
    } else if s.plan_prompt {
        "Up/Down select · 1-3 quick pick · Enter confirm · Esc stay in Plan".to_string()
    } else if s.backtrack {
        "Up/Down select · Enter confirm · Esc cancel".to_string()
    } else if s.help || s.shortcuts {
        PAGER_KEYS_HINT.to_string()
    } else if s.diff_view {
        "Esc/q close · j/k/PgUp/PgDn scroll · ]/[ hunk · / search · y copy".to_string()
    } else if s.picker {
        if s.picker_models {
            "Up/Down move · Tab reasoning · Enter apply · Esc close".to_string()
        } else {
            "Up/Down move · type to filter · Enter select · Esc close".to_string()
        }
    } else if s.slash || s.file {
        "Up/Down move · Tab/Enter complete · Esc dismiss".to_string()
    } else if s.transcript_find {
        TRANSCRIPT_FIND_HINT.to_string()
    } else if s.search {
        "Type to filter · Ctrl+R/S step · Ctrl+U/W edit · Enter insert · Esc cancel".to_string()
    } else if s.transcript {
        "Esc/Ctrl+T close · q · j/k/PgUp/PgDn · ]/[ turn · / search".to_string()
    } else if s.login {
        "Paste credential · Enter save · Esc cancel".to_string()
    } else if s.sync {
        "Enter import · Esc cancel".to_string()
    } else if s.running {
        if s.queued > 0 {
            "Enter steer · Tab queue · Alt+Up edit queued · Esc interrupt".to_string()
        } else {
            "Enter steer · Tab queue · Esc interrupt · Ctrl+C cancel".to_string()
        }
    } else if s.shell_running && !s.draft {
        "Shell command running · Esc/Ctrl+C cancel".to_string()
    } else if s.quit_armed {
        "Press Ctrl+C again to quit".to_string()
    } else if s.esc_armed {
        "Esc again to edit the previous message".to_string()
    } else if s.shell_mode {
        "SHELL MODE: Enter run local command · Esc/Backspace exit".to_string()
    } else if s.draft {
        "Enter send · Ctrl+J newline · Esc clear".to_string()
    } else {
        "Enter send · ? shortcuts · Shift+Tab mode · Ctrl+C quit".to_string()
    };
    let modal = s.permission
        || s.trust_prompt
        || s.cwd_mismatch
        || s.login_picker
        || s.sessions_picker
        || s.plan_prompt
        || s.backtrack
        || s.help
        || s.diff_view
        || s.shortcuts
        || s.picker
        || s.search
        || s.transcript_find
        || s.transcript
        || s.login
        || s.sync;
    if s.vim_enabled && !modal {
        let mode = if s.vim_normal { "[NORMAL]" } else { "[INSERT]" };
        hint = format!("{mode} · {hint}");
    }
    if s.unseen > 0 {
        hint.push_str(&format!(" · ↓ {} new", s.unseen));
    }
    hint
}

fn short_id(id: &str) -> String {
    let tail: String = id
        .chars()
        .rev()
        .take(6)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("…{tail}")
}

fn on_off(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

/// Shared permission mode label used across both the status footer and `/status`.
pub(crate) fn permission_mode_label(auto: bool, manual: bool) -> &'static str {
    if auto {
        "bypass"
    } else if manual {
        "ask"
    } else {
        "auto"
    }
}

/// Inputs used to format configured `tui.statusline` segments.
pub(crate) struct StatuslineData<'a> {
    pub project: &'a str,
    pub branch: &'a str,
    pub agent: &'a str,
    pub model: &'a str,
    pub usage: (i64, i64, f64),
    pub session: Option<&'a str>,
    pub collab_plan: bool,
    pub auto: bool,
    pub manual: bool,
    pub sandbox: bool,
    pub relay: bool,
    pub context_pct: Option<u8>,
    pub(crate) quota: Option<&'a str>,
}

/// Canonical statusline segment names and their short descriptions.
pub(crate) const STATUSLINE_ITEMS: &[(&str, &str)] = &[
    ("session", "short active session ID"),
    ("collab", "active collaboration mode (plan)"),
    ("mode", "permission mode (auto/manual)"),
    ("sandbox", "sandbox on/off indicator"),
    ("relay", "remote relay on/off indicator"),
    ("ctx", "remaining context percentage"),
    ("model", "active model and reasoning variant"),
    ("agent", "active primary agent"),
    ("branch", "current git branch"),
    ("project", "active project directory name"),
    ("usage", "input/output token counts"),
    ("cost", "session cost total"),
    ("quota", "rolling 5h and 7d quota usage"),
];

/// Map a configured statusline segment or alias to its canonical key without allocating.
pub(crate) fn canonical_statusline_item(raw: &str) -> Option<&'static str> {
    let k = raw.trim();
    const ALIASES: &[(&[&str], &str)] = &[
        (&["session", "session-id"], "session"),
        (
            &["collab", "collab-mode", "collaboration-mode", "plan"],
            "collab",
        ),
        (
            &["mode", "permission", "permissions", "permission-mode"],
            "mode",
        ),
        (&["sandbox"], "sandbox"),
        (&["relay"], "relay"),
        (
            &["ctx", "context", "context-used", "context-remaining"],
            "ctx",
        ),
        (&["model", "model-with-reasoning"], "model"),
        (&["agent"], "agent"),
        (&["branch", "git-branch"], "branch"),
        (&["project", "cwd", "current-dir"], "project"),
        (&["usage", "tokens", "used-tokens"], "usage"),
        (&["cost"], "cost"),
        (&["quota", "window-5h", "5h"], "quota"),
    ];
    ALIASES
        .iter()
        .find(|(names, _)| names.iter().any(|c| status_key_eq(k, c)))
        .map(|(_, canonical)| *canonical)
}

/// Format right-aligned footer status according to `cfg.tui.statusline`.
/// When `statusline` is `None`, keeps the built-in default layout intact.
/// When `Some([])`, hides the statusline.
pub(crate) fn status_right_with_config(
    statusline: Option<&[String]>,
    data: &StatuslineData<'_>,
    width: u16,
) -> String {
    let Some(items) = statusline else {
        return status_right_with_mode(
            data.session,
            data.collab_plan,
            data.auto,
            data.manual,
            data.sandbox,
            data.relay,
            data.context_pct,
            width,
        );
    };
    if items.is_empty() {
        return String::new();
    }
    let mut parts = Vec::with_capacity(items.len());
    for raw in items {
        let seg = match canonical_statusline_item(raw) {
            Some("session") => Some(
                data.session
                    .map(short_id)
                    .unwrap_or_else(|| "new".to_string()),
            ),
            Some("collab") => data.collab_plan.then(|| "plan".to_string()),
            Some("mode") => Some(permission_mode_label(data.auto, data.manual).to_string()),
            Some("sandbox") => Some(format!("sandbox {}", on_off(data.sandbox))),
            Some("relay") => Some(format!("relay {}", on_off(data.relay))),
            Some("ctx") => data.context_pct.map(|pct| format!("ctx {pct}%")),
            Some("model") => Some(data.model.to_string()),
            Some("agent") => Some(data.agent.to_string()),
            Some("branch") => Some(data.branch.to_string()),
            Some("project") => Some(data.project.to_string()),
            Some("usage") => Some(format!(
                "{} in / {} out",
                short_tokens(data.usage.0),
                short_tokens(data.usage.1)
            )),
            Some("cost") => Some(format!("${:.2}", data.usage.2)),
            Some("quota") => data.quota.map(str::to_string),
            _ => None,
        };
        if let Some(s) = seg
            && !s.is_empty()
        {
            parts.push(s);
        }
    }
    truncate(&parts.join(" · "), width as usize)
}

fn status_key_eq(raw: &str, canonical: &str) -> bool {
    let r = raw.as_bytes();
    let c = canonical.as_bytes();
    r.len() == c.len()
        && r.iter().zip(c.iter()).all(|(&rb, &cb)| {
            let norm = if rb == b'_' {
                b'-'
            } else {
                rb.to_ascii_lowercase()
            };
            norm == cb
        })
}

/// Right-aligned footer status: session, collaboration mode, permission mode, sandbox, relay.
#[allow(clippy::too_many_arguments)]
pub(crate) fn status_right_with_mode(
    session: Option<&str>,
    collab_plan: bool,
    auto: bool,
    manual: bool,
    sandbox: bool,
    relay: bool,
    context_pct: Option<u8>,
    width: u16,
) -> String {
    let id = session.map(short_id).unwrap_or_else(|| "new".to_string());
    let mode = permission_mode_label(auto, manual);
    let collab = if collab_plan { "plan · " } else { "" };
    let ctx = context_pct
        .map(|pct| format!(" · ctx {pct}%"))
        .unwrap_or_default();
    truncate(
        &format!(
            "{id} · {collab}{mode} · sandbox {} · relay {}{ctx}",
            on_off(sandbox),
            on_off(relay)
        ),
        width as usize,
    )
}

#[allow(dead_code)]
pub(crate) fn status_right(
    session: Option<&str>,
    auto: bool,
    manual: bool,
    sandbox: bool,
    relay: bool,
    context_pct: Option<u8>,
    width: u16,
) -> String {
    status_right_with_mode(
        session,
        false,
        auto,
        manual,
        sandbox,
        relay,
        context_pct,
        width,
    )
}

pub(crate) fn draw_header(f: &mut Frame, area: Rect, line: &str) {
    f.render_widget(Paragraph::new(line).style(style::accent()), area);
}

pub(crate) fn draw_running(f: &mut Frame, area: Rect, line: &str) {
    let mut chars = line.chars();
    let Some(first) = chars.next() else {
        return;
    };
    let rest: String = chars.collect();
    let spans = vec![
        Span::styled(first.to_string(), style::accent()),
        Span::styled(rest, style::dim()),
    ];
    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn compact_footer_hint(hint: &str, max_width: usize) -> String {
    if max_width == 0 {
        return String::new();
    }
    if UnicodeWidthStr::width(hint) <= max_width {
        return hint.to_string();
    }
    let parts: Vec<&str> = hint.split(" · ").collect();
    if parts.len() > 1 {
        for keep in (1..parts.len()).rev() {
            let candidate = parts[..keep].join(" · ");
            if UnicodeWidthStr::width(candidate.as_str()) <= max_width {
                return candidate;
            }
        }
        return truncate(parts[0], max_width);
    }
    truncate(hint, max_width)
}

pub(crate) fn draw_footer(f: &mut Frame, area: Rect, hint: &str, right: &str) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let right_width = UnicodeWidthStr::width(right) as u16;
    let hint_width = UnicodeWidthStr::width(hint) as u16;
    if right_width == 0 {
        f.render_widget(
            Paragraph::new(compact_footer_hint(hint, area.width as usize)).style(style::dim()),
            area,
        );
        return;
    }
    if hint_width + right_width + 2 <= area.width {
        let [left, right_area] =
            Layout::horizontal([Constraint::Min(0), Constraint::Length(right_width)]).areas(area);
        f.render_widget(Paragraph::new(hint).style(style::dim()), left);
        f.render_widget(
            Paragraph::new(right)
                .style(style::dim())
                .alignment(Alignment::Right),
            right_area,
        );
        return;
    }
    let avail_hint = area.width.saturating_sub(right_width + 2);
    if avail_hint >= 8 {
        let compact = compact_footer_hint(hint, avail_hint as usize);
        let [left, right_area] =
            Layout::horizontal([Constraint::Min(0), Constraint::Length(right_width)]).areas(area);
        f.render_widget(Paragraph::new(compact).style(style::dim()), left);
        f.render_widget(
            Paragraph::new(right)
                .style(style::dim())
                .alignment(Alignment::Right),
            right_area,
        );
    } else {
        let right_text = truncate(right, area.width as usize);
        f.render_widget(
            Paragraph::new(right_text)
                .style(style::dim())
                .alignment(Alignment::Right),
            area,
        );
    }
}

/// Live reasoning under the spinner: dim italic, tail of up to three rows.
pub(crate) fn reasoning_lines(text: &str, width: usize) -> Vec<Line<'static>> {
    let style = style::dim().add_modifier(Modifier::ITALIC);
    let rows = wrap(text, width.saturating_sub("  thinking: ".len()).max(1));
    let start = rows.len().saturating_sub(3);
    rows[start..]
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let prefix = if i == 0 {
                if start == 0 { "  thinking: " } else { "  … " }
            } else {
                "  "
            };
            Line::from(vec![
                Span::styled(prefix.to_string(), style),
                Span::styled(row.clone(), style),
            ])
        })
        .collect()
}

pub(crate) fn draw_thinking(f: &mut Frame, area: Rect, lines: Vec<Line<'static>>) {
    f.render_widget(Paragraph::new(lines), area);
}

pub(crate) fn queue_strip_height(queued_len: usize, area_height: u16) -> u16 {
    if queued_len == 0 || area_height < 6 {
        return 0;
    }
    (queued_len.min(3) as u16).min(area_height.saturating_sub(5))
}

/// Live preview strip above the composer showing queued messages (`Tab` while running).
pub(crate) fn draw_queue_strip(f: &mut Frame, area: Rect, items: &[(String, usize)]) {
    if area.height == 0 || area.width == 0 || items.is_empty() {
        return;
    }
    let max_rows = area.height as usize;
    let total = items.len();
    let format_entry = |idx: usize, text: &str, imgs: usize, with_hint: bool| -> Line<'static> {
        let single_line = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let prefix = if total == 1 {
            "  ↳ queued: ".to_string()
        } else {
            format!("  ↳ queued ({}/{total}): ", idx + 1)
        };
        let img_badge = match imgs {
            0 => String::new(),
            1 => " [1 image]".to_string(),
            n => format!(" [{n} images]"),
        };
        let hint = if with_hint { " (Alt+Up edit)" } else { "" };
        let body = if single_line.is_empty() {
            "(attachment)".to_string()
        } else {
            single_line
        };
        let avail = (area.width as usize)
            .saturating_sub(UnicodeWidthStr::width(prefix.as_str()))
            .saturating_sub(UnicodeWidthStr::width(img_badge.as_str()))
            .saturating_sub(UnicodeWidthStr::width(hint));
        let preview = truncate(&body, avail.max(4));
        let mut spans = vec![
            Span::styled(prefix, style::accent()),
            Span::styled(preview, style::muted()),
        ];
        if !img_badge.is_empty() {
            spans.push(Span::styled(img_badge, style::accent()));
        }
        if !hint.is_empty() {
            spans.push(Span::styled(hint.to_string(), style::dim()));
        }
        Line::from(spans)
    };

    let mut rows: Vec<Line<'static>> = Vec::with_capacity(max_rows);
    if total <= max_rows {
        for (i, (text, imgs)) in items.iter().enumerate() {
            rows.push(format_entry(i, text, *imgs, i + 1 == total));
        }
    } else if max_rows == 1 {
        let (text, imgs) = &items[total - 1];
        rows.push(format_entry(total - 1, text, *imgs, true));
    } else if max_rows == 2 {
        let hidden = total - 1;
        rows.push(Line::styled(
            truncate(
                &format!("  ↳ … +{hidden} earlier queued"),
                area.width as usize,
            ),
            style::dim(),
        ));
        let (text, imgs) = &items[total - 1];
        rows.push(format_entry(total - 1, text, *imgs, true));
    } else {
        let (first_t, first_i) = &items[0];
        rows.push(format_entry(0, first_t, *first_i, false));
        let hidden = total - 2;
        rows.push(Line::styled(
            truncate(&format!("  ↳ … +{hidden} more queued"), area.width as usize),
            style::dim(),
        ));
        let (last_t, last_i) = &items[total - 1];
        rows.push(format_entry(total - 1, last_t, *last_i, true));
    }
    f.render_widget(Paragraph::new(rows), area);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_composer_with_mode(
    f: &mut Frame,
    area: Rect,
    text: &str,
    placeholder: &str,
    scroll: u16,
    shell_mode: bool,
    attachment_badge: Option<&str>,
    collab_plan: bool,
) -> Rect {
    let border_style = if shell_mode {
        style::warning()
    } else if collab_plan {
        style::accent()
    } else {
        style::dim()
    };
    let mut block = Block::new()
        .borders(Borders::TOP)
        .border_style(border_style);
    if shell_mode || collab_plan || attachment_badge.is_some() {
        let mut title_spans = Vec::new();
        if shell_mode {
            title_spans.push(Span::styled(
                " Shell mode (!cmd · Esc/Backspace exits) ",
                style::warning().add_modifier(Modifier::BOLD),
            ));
        } else if collab_plan {
            title_spans.push(Span::styled(
                " Plan mode ",
                style::accent().add_modifier(Modifier::BOLD),
            ));
        }
        if let Some(badge) = attachment_badge.filter(|b| !b.is_empty()) {
            let max_w = (area.width as usize).saturating_sub(20).max(16);
            let shown = truncate(badge, max_w);
            title_spans.push(Span::styled(format!(" {shown} "), style::accent()));
        }
        block = block.title(Line::from(title_spans));
    }
    let inner = block.inner(area);
    let body = if text.is_empty() {
        Paragraph::new(placeholder).style(style::muted())
    } else {
        // Pre-wrap with the same function `cursor_row_col` uses: letting the
        // Paragraph wrap on its own would put the cursor on a different row.
        let rows: Vec<Line<'static>> = wrap(text, inner.width.max(1) as usize)
            .into_iter()
            .map(Line::raw)
            .collect();
        Paragraph::new(rows).scroll((scroll, 0))
    };
    f.render_widget(body.block(block), area);
    inner
}

#[allow(dead_code)]
pub(crate) fn draw_composer(
    f: &mut Frame,
    area: Rect,
    text: &str,
    placeholder: &str,
    scroll: u16,
) -> Rect {
    draw_composer_with_mode(f, area, text, placeholder, scroll, false, None, false)
}

/// First-run screen: wordmark, where you are, and four tips.
pub(crate) fn draw_welcome(
    f: &mut Frame,
    area: Rect,
    project: &str,
    branch: &str,
    at_home: bool,
    signed_in: bool,
) {
    let mut lines: Vec<Line<'static>> = Vec::new();
    lines.push(Line::default());
    lines.push(Line::from(vec![
        Span::styled("freedas", style::accent().add_modifier(Modifier::BOLD)),
        Span::styled(format!("  v{}", env!("CARGO_PKG_VERSION")), style::dim()),
    ]));
    lines.push(Line::default());
    if at_home {
        lines.push(Line::styled(
            "Works best inside a project directory, not your home directory.",
            style::warning(),
        ));
    } else {
        lines.push(Line::from(vec![
            Span::styled(project.to_string(), style::muted()),
            Span::styled(format!("  ({branch})"), style::dim()),
        ]));
    }
    if !signed_in {
        lines.push(Line::styled(
            "Not signed in - run /login or `freedas providers login`",
            style::dim(),
        ));
    }
    lines.push(Line::default());

    let tips = vec![
        ("1", "/help", "commands and skills"),
        ("2", "@", "mentions a project file"),
        ("3", "?", "keyboard shortcuts"),
        ("4", "Esc", "interrupts a run"),
    ];
    let width = tips
        .iter()
        .map(|(n, k, t)| n.len() + k.len() + t.len() + 8)
        .max()
        .unwrap_or(40)
        .max(34)
        .min(area.width.saturating_sub(4) as usize);
    let block = Block::new()
        .borders(Borders::ALL)
        .border_style(style::dim())
        .title(Span::styled(" Tips ", style::dim()));
    lines.push(Line::default());
    let tip_start = lines.len();
    for (n, key, text) in &tips {
        lines.push(Line::from(vec![
            Span::styled(format!(" {n}  "), style::dim()),
            Span::styled(format!("{key:<6}"), style::accent()),
            Span::styled(text.to_string(), style::muted()),
        ]));
    }
    lines.push(Line::default());

    f.render_widget(Paragraph::new(lines.clone()), area);
    // A short terminal can put the tips box below the buffer; clamp it so the
    // frame, not the tip list, decides what is visible.
    let tip_rect = Rect::new(
        area.x,
        area.y + tip_start as u16 - 1,
        (width as u16 + 2).min(area.width),
        tips.len() as u16 + 2,
    )
    .intersection(area);
    if tip_rect.height < 3 || tip_rect.width < 3 {
        return;
    }
    let inner = block.inner(tip_rect);
    f.render_widget(Clear, tip_rect);
    f.render_widget(block, tip_rect);
    f.render_widget(
        Paragraph::new(lines[tip_start..tip_start + tips.len()].to_vec()).style(style::muted()),
        inner,
    );
}

pub(crate) fn draw_pane_segments(
    f: &mut Frame,
    area: Rect,
    segments: &[&[Line<'static>]],
    scroll: u16,
) {
    draw_pane_segments_with_links(f, area, segments, scroll, None);
}

pub(crate) fn draw_pane_segments_with_links(
    f: &mut Frame,
    area: Rect,
    segments: &[&[Line<'static>]],
    scroll: u16,
    link_root: Option<&std::path::Path>,
) {
    let height = area.height as usize;
    if height == 0 {
        return;
    }
    let total: usize = segments.iter().map(|s| s.len()).sum();
    let offset = total.saturating_sub(height).saturating_sub(scroll as usize);
    let end = (offset + height).min(total);
    let mut visible = Vec::with_capacity(end.saturating_sub(offset));
    let mut cursor = 0usize;
    for seg in segments {
        let seg_end = cursor + seg.len();
        if seg_end > offset && cursor < end {
            let local_start = offset.saturating_sub(cursor);
            let local_end = (end - cursor).min(seg.len());
            visible.extend(seg[local_start..local_end].iter().cloned());
        }
        cursor = seg_end;
        if cursor >= end {
            break;
        }
    }
    f.render_widget(Paragraph::new(visible), area);
    if crate::hyperlinks::osc8_supported() {
        crate::hyperlinks::apply_osc8_to_buffer(f.buffer_mut(), area, link_root);
    }
}

fn overlay_block(title: impl Into<String>) -> Block<'static> {
    Block::new()
        .borders(Borders::ALL)
        .title(title.into())
        .border_style(style::dim())
}

pub(crate) fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let w = width.min(area.width);
    let h = height.min(area.height);
    Rect::new(
        area.x + (area.width - w) / 2,
        area.y + (area.height - h) / 2,
        w,
        h,
    )
}

/// Inline Ctrl+R / Ctrl+S history search anchored immediately above `anchor`
/// so the header and transcript above remain visible.
pub(crate) fn inline_search_rect(anchor: Rect, area: Rect, match_count: usize) -> Option<Rect> {
    let min_y = area.y.saturating_add(1);
    let avail_above = anchor.y.saturating_sub(min_y);
    if avail_above < 4 || area.width < 10 {
        return None;
    }
    let rows = match_count.clamp(1, 5) as u16;
    let desired = rows + 4;
    let height = desired.min(avail_above).max(4);
    let y = anchor.y.saturating_sub(height);
    let rect = Rect::new(anchor.x, y, anchor.width.min(96), height).intersection(area);
    (rect.height >= 4 && rect.width >= 10).then_some(rect)
}

pub(crate) fn draw_inline_search(
    f: &mut Frame,
    anchor: Rect,
    query: &str,
    lines: &[String],
    selected: usize,
) {
    let area = f.area();
    if let Some(rect) = inline_search_rect(anchor, area, lines.len()) {
        draw_search(f, rect, query, lines, selected);
    } else {
        draw_search(f, area, query, lines, selected);
    }
}

/// Ctrl+R / Ctrl+S history search: the query line sits above matching prompts and preview.
pub(crate) fn draw_search(
    f: &mut Frame,
    area: Rect,
    query: &str,
    lines: &[String],
    selected: usize,
) {
    let title = if lines.is_empty() {
        "History search (Ctrl+R/Ctrl+S · 0 matches)".to_string()
    } else {
        format!(
            "History search (Ctrl+R/Ctrl+S · {}/{})",
            selected.min(lines.len() - 1) + 1,
            lines.len()
        )
    };
    let block = overlay_block(title);
    let inner = block.inner(area);
    f.render_widget(Clear, area);
    f.render_widget(block, area);
    if inner.height == 0 {
        return;
    }
    let footer_h: u16 = if inner.height >= 2 { 1 } else { 0 };
    let preview_h: u16 = if inner.height >= 9 { 4 } else { 0 };
    let [input_area, list_area, preview_area, footer_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(preview_h),
        Constraint::Length(footer_h),
    ])
    .areas(inner);
    let keep = input_area.width.saturating_sub(4).max(1) as usize;
    let shown = trailing_chars(query, keep);
    let input = Line::from(vec![
        Span::styled("> ", style::accent()),
        Span::raw(shown),
        Span::styled("▏", style::dim()),
    ]);
    f.render_widget(Paragraph::new(input), input_area);
    draw_rows_highlighted(f, list_area, lines, selected, query);
    if preview_h > 0 {
        let pblock = Block::new()
            .borders(Borders::TOP)
            .title(" Preview ")
            .border_style(style::dim());
        let pinner = pblock.inner(preview_area);
        f.render_widget(pblock, preview_area);
        if let Some(entry) = lines.get(selected) {
            let trimmed_q = query.trim();
            let unicode_q = (!trimmed_q.is_ascii()).then(|| trimmed_q.to_lowercase());
            let mut plines = Vec::new();
            for row in wrap(entry, pinner.width.max(1) as usize) {
                plines.push(highlight_query_line_with(
                    &row,
                    trimmed_q,
                    unicode_q.as_deref(),
                    Style::default(),
                ));
            }
            f.render_widget(Paragraph::new(plines), pinner);
        } else {
            f.render_widget(
                Paragraph::new("No matching prompts").style(style::dim()),
                pinner,
            );
        }
    }
    if footer_h > 0 {
        let hint = truncate(
            "Type to filter · Ctrl+R/S step · Ctrl+U/W edit · Enter insert · Esc cancel",
            footer_area.width as usize,
        );
        f.render_widget(Paragraph::new(hint).style(style::dim()), footer_area);
    }
}

fn push_highlighted_spans_with(
    out: &mut Vec<Span<'static>>,
    text: &str,
    q: &str,
    unicode_q: Option<&str>,
    base: Style,
    hl: Style,
) -> bool {
    if q.is_empty() {
        return false;
    }
    if let Some(lower_q) = unicode_q {
        if lower_q.is_empty() {
            return false;
        }
        let lower_text = text.to_lowercase();
        let mut idx = 0usize;
        let mut matched = false;
        while idx < text.len() {
            if let Some(rel) = lower_text[idx..].find(lower_q) {
                // Byte offsets can differ on Unicode case-folding; slice carefully.
                let byte_pos = idx + rel;
                if text.is_char_boundary(byte_pos) && text.is_char_boundary(byte_pos + q.len()) {
                    if byte_pos > idx {
                        out.push(Span::styled(text[idx..byte_pos].to_string(), base));
                    }
                    out.push(Span::styled(
                        text[byte_pos..byte_pos + q.len()].to_string(),
                        hl,
                    ));
                    matched = true;
                    idx = byte_pos + q.len();
                    continue;
                }
            }
            if matched {
                out.push(Span::styled(text[idx..].to_string(), base));
            }
            break;
        }
        return matched;
    }
    let mut idx = 0usize;
    let mut matched = false;
    while idx < text.len() {
        if let Some(rel) = freedas_core::find_ascii_ci(&text[idx..], q) {
            let byte_pos = idx + rel;
            if byte_pos > idx {
                out.push(Span::styled(text[idx..byte_pos].to_string(), base));
            }
            out.push(Span::styled(
                text[byte_pos..byte_pos + q.len()].to_string(),
                hl,
            ));
            matched = true;
            idx = byte_pos + q.len();
        } else {
            if matched {
                out.push(Span::styled(text[idx..].to_string(), base));
            }
            break;
        }
    }
    matched
}

fn highlight_query_line_with(
    line: &str,
    trimmed_q: &str,
    unicode_q: Option<&str>,
    base: Style,
) -> Line<'static> {
    if trimmed_q.is_empty() {
        return Line::styled(line.to_string(), base);
    }
    let hl = style::warning().add_modifier(Modifier::BOLD | Modifier::UNDERLINED);
    let mut spans = Vec::new();
    if !push_highlighted_spans_with(&mut spans, line, trimmed_q, unicode_q, base, hl) {
        return Line::styled(line.to_string(), base);
    }
    Line::from(spans)
}

#[cfg(test)]
fn highlight_query_line(line: &str, query: &str, base: Style) -> Line<'static> {
    let q = query.trim();
    let unicode_q = (!q.is_ascii()).then(|| q.to_lowercase());
    highlight_query_line_with(line, q, unicode_q.as_deref(), base)
}

fn draw_rows_highlighted(
    f: &mut Frame,
    area: Rect,
    lines: &[String],
    selected: usize,
    query: &str,
) {
    let height = area.height as usize;
    if height == 0 || lines.is_empty() {
        if lines.is_empty() && height > 0 {
            f.render_widget(Paragraph::new("No matches").style(style::dim()), area);
        }
        return;
    }
    let selected = selected.min(lines.len() - 1);
    let offset = if lines.len() <= height {
        0
    } else {
        selected
            .saturating_sub(height / 2)
            .min(lines.len() - height)
    };
    let trimmed_q = query.trim();
    let unicode_q = (!trimmed_q.is_ascii()).then(|| trimmed_q.to_lowercase());
    let rows: Vec<Line> = lines[offset..]
        .iter()
        .take(height)
        .enumerate()
        .map(|(i, l)| {
            let row_text = l.lines().next().unwrap_or("");
            let base = if offset + i == selected {
                style::selected()
            } else {
                Style::default()
            };
            highlight_query_line_with(row_text, trimmed_q, unicode_q.as_deref(), base)
        })
        .collect();
    f.render_widget(Paragraph::new(rows), area);
}

fn scroll_percent(top_offset: usize, max_scroll: usize) -> u8 {
    top_offset
        .min(max_scroll)
        .saturating_mul(100)
        .checked_div(max_scroll)
        .unwrap_or(100) as u8
}

fn line_flat_text(line: &Line<'_>) -> String {
    line.spans.iter().map(|s| s.content.as_ref()).collect()
}

fn line_starts_with(line: &Line<'_>, prefix: &str) -> bool {
    let mut rem = prefix.as_bytes();
    for span in &line.spans {
        if rem.is_empty() {
            return true;
        }
        let s = span.content.as_bytes();
        let take = s.len().min(rem.len());
        if s[..take] != rem[..take] {
            return false;
        }
        rem = &rem[take..];
    }
    rem.is_empty()
}

fn line_contains_query(line: &Line<'_>, q: &str, unicode_q: Option<&str>) -> bool {
    line.spans
        .iter()
        .any(|s| crate::contains_query_ci(s.content.as_ref(), q, unicode_q))
        || (line.spans.len() > 1 && crate::contains_query_ci(&line_flat_text(line), q, unicode_q))
}

fn highlight_line_spans(line: Line<'static>, query: &str) -> (Line<'static>, bool) {
    let q = query.trim();
    if q.is_empty() {
        return (line, false);
    }
    let unicode_q = (!q.is_ascii()).then(|| q.to_lowercase());
    let uq = unicode_q.as_deref();
    let hl = style::warning().add_modifier(Modifier::BOLD | Modifier::UNDERLINED);
    let mut new_spans = Vec::with_capacity(line.spans.len() + 2);
    let mut matched_span = false;
    for span in line.spans {
        if push_highlighted_spans_with(&mut new_spans, span.content.as_ref(), q, uq, span.style, hl)
        {
            matched_span = true;
        } else {
            new_spans.push(span);
        }
    }
    let mut out = Line::from(new_spans);
    out.style = line.style;
    out.alignment = line.alignment;
    let matched = matched_span
        || (out.spans.len() > 1 && crate::contains_query_ci(&line_flat_text(&out), q, uq));
    (out, matched)
}

fn collect_segment_matches(segments: &[&[Line<'static>]], query: &str) -> Vec<usize> {
    let q = query.trim();
    if q.is_empty() {
        return Vec::new();
    }
    let unicode_q = (!q.is_ascii()).then(|| q.to_lowercase());
    let mut hits = Vec::new();
    let mut idx = 0usize;
    for seg in segments {
        for line in *seg {
            if line_contains_query(line, q, unicode_q.as_deref()) {
                hits.push(idx);
            }
            idx += 1;
        }
    }
    hits
}

fn transcript_jump_targets(segments: &[&[Line<'static>]]) -> Vec<usize> {
    let mut user_turns = Vec::new();
    let mut tool_turns = Vec::new();
    let mut idx = 0usize;
    for seg in segments {
        for line in *seg {
            if line_starts_with(line, "› ") {
                user_turns.push(idx);
            } else if line_starts_with(line, "⏺ ")
                || line_starts_with(line, "✔ ")
                || line_starts_with(line, "✖ ")
            {
                tool_turns.push(idx);
            }
            idx += 1;
        }
    }
    if user_turns.is_empty() {
        tool_turns
    } else {
        user_turns
    }
}

fn diff_jump_targets(lines: &[Line<'static>]) -> Vec<usize> {
    lines
        .iter()
        .enumerate()
        .filter_map(|(idx, line)| {
            (line_starts_with(line, "diff --git ")
                || line_starts_with(line, "@@")
                || line_starts_with(line, "Untracked files:"))
            .then_some(idx)
        })
        .collect()
}

fn next_jump_after(targets: &[usize], cur: usize) -> Option<usize> {
    targets.iter().copied().find(|&pos| pos > cur)
}

fn prev_jump_before(targets: &[usize], cur: usize) -> Option<usize> {
    targets.iter().copied().rfind(|&pos| pos < cur)
}

fn render_search_bar(
    f: &mut Frame,
    area: Rect,
    query: &str,
    selected: usize,
    matches: usize,
    active: bool,
) {
    let count = if query.trim().is_empty() {
        String::new()
    } else if matches == 0 {
        " (0 matches)".to_string()
    } else {
        format!(" ({}/{})", selected.min(matches - 1) + 1, matches)
    };
    let mut spans = vec![
        Span::styled("/ ", style::accent()),
        Span::raw(query.to_string()),
    ];
    if active {
        spans.push(Span::styled("▏", style::accent()));
    }
    if !count.is_empty() {
        spans.push(Span::styled(count, style::dim()));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

/// Keep the visible top row pinned when `scroll > 0` and live output grows `total_lines`.
pub(crate) fn pin_scroll_for_live_growth(
    scroll: u16,
    prev_layout: Option<(usize, usize)>,
    total_lines: usize,
    width: usize,
    max_scroll: u16,
) -> (u16, Option<(usize, usize)>) {
    let next_scroll = if scroll > 0 {
        if let Some((prev_total, prev_w)) = prev_layout
            && prev_w == width
            && total_lines > prev_total
        {
            let delta = (total_lines - prev_total).min(u16::MAX as usize) as u16;
            scroll.saturating_add(delta).min(max_scroll)
        } else {
            scroll.min(max_scroll)
        }
    } else {
        0
    };
    (next_scroll, Some((total_lines, width)))
}

pub(crate) fn pop_search_word(query: &mut String) {
    while query.ends_with(char::is_whitespace) {
        query.pop();
    }
    while query
        .chars()
        .next_back()
        .is_some_and(|ch| !ch.is_whitespace())
    {
        query.pop();
    }
}

pub(crate) fn edit_overlay_search_query(query: &mut String, key: KeyEvent) -> bool {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    match key.code {
        KeyCode::Char('u') if ctrl && !alt => {
            query.clear();
            true
        }
        KeyCode::Char('w') if ctrl && !alt => {
            pop_search_word(query);
            true
        }
        KeyCode::Backspace if alt && !ctrl => {
            pop_search_word(query);
            true
        }
        KeyCode::Backspace | KeyCode::Char('h')
            if (key.code == KeyCode::Backspace || ctrl) && !alt =>
        {
            query.pop();
            true
        }
        KeyCode::Char(c) if !ctrl && !alt && !c.is_control() => {
            query.push(c);
            true
        }
        _ => false,
    }
}

fn trailing_chars(s: &str, keep: usize) -> String {
    s.chars()
        .rev()
        .take(keep)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect()
}

#[derive(Default)]
pub(crate) struct TranscriptOverlayState {
    pub open: bool,
    /// Lines scrolled back from the tail (`0` = bottom, `max_scroll` = top).
    pub scroll: u16,
    pub max_scroll: u16,
    pub page_height: u16,
    pub search_active: bool,
    pub search_query: String,
    pub search_selected: usize,
    prev_layout: Option<(usize, usize)>,
}

impl TranscriptOverlayState {
    pub(crate) fn open(&mut self) {
        self.open = true;
        self.scroll = 0;
        self.search_active = false;
        self.search_query.clear();
        self.search_selected = 0;
        self.prev_layout = None;
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
        self.scroll = 0;
        self.search_active = false;
        self.search_query.clear();
        self.search_selected = 0;
        self.prev_layout = None;
    }

    pub(crate) fn handle_paste(&mut self, raw: &str, segments: &[&[Line<'static>]]) {
        if !self.search_active {
            return;
        }
        let cleaned = crate::approval::sanitize_text(raw).replace(['\r', '\n'], " ");
        if cleaned.is_empty() {
            return;
        }
        self.search_query.push_str(&cleaned);
        self.search_selected = 0;
        self.sync_search_jump(segments);
    }

    fn jump_to_line(&mut self, line_idx: usize, total: usize, page: usize, center: bool) {
        let max_scroll = total.saturating_sub(page);
        let target_offset = if center {
            line_idx.saturating_sub(page / 2).min(max_scroll)
        } else {
            line_idx.min(max_scroll)
        };
        let from_bottom = max_scroll.saturating_sub(target_offset);
        self.scroll = from_bottom.min(u16::MAX as usize) as u16;
    }

    fn sync_search_jump(&mut self, segments: &[&[Line<'static>]]) {
        let total: usize = segments.iter().map(|s| s.len()).sum();
        let page = self.page_height.max(1) as usize;
        self.max_scroll = total.saturating_sub(page).min(u16::MAX as usize) as u16;
        let matches = collect_segment_matches(segments, &self.search_query);
        if let Some(&idx) = matches.get(self.search_selected.min(matches.len().saturating_sub(1))) {
            self.jump_to_line(idx, total, page, true);
        }
    }

    pub(crate) fn handle_key(&mut self, key: KeyEvent, segments: &[&[Line<'static>]]) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let total: usize = segments.iter().map(|s| s.len()).sum();
        let page = self.page_height.max(1) as usize;
        let max_scroll = total.saturating_sub(page).min(u16::MAX as usize) as u16;
        self.max_scroll = max_scroll;
        let page_step = page.saturating_sub(1).max(5).min(u16::MAX as usize) as u16;

        if ctrl && key.code == KeyCode::Char('c') {
            self.close();
            return;
        }

        if self.search_active {
            match key.code {
                KeyCode::Esc => {
                    self.search_active = false;
                }
                KeyCode::Enter => {
                    self.search_active = false;
                    self.sync_search_jump(segments);
                }
                KeyCode::Up | KeyCode::Char('p') if key.code == KeyCode::Up || ctrl || alt => {
                    let matches = collect_segment_matches(segments, &self.search_query);
                    if !matches.is_empty() {
                        self.search_selected = self.search_selected.saturating_sub(1);
                        self.sync_search_jump(segments);
                    }
                }
                KeyCode::Down | KeyCode::Char('n') if key.code == KeyCode::Down || ctrl || alt => {
                    let matches = collect_segment_matches(segments, &self.search_query);
                    if !matches.is_empty() {
                        self.search_selected =
                            (self.search_selected + 1).min(matches.len().saturating_sub(1));
                        self.sync_search_jump(segments);
                    }
                }
                _ if edit_overlay_search_query(&mut self.search_query, key) => {
                    self.search_selected = 0;
                    self.sync_search_jump(segments);
                }
                _ => {}
            }
            return;
        }

        if key.code == KeyCode::Esc {
            if !self.search_query.is_empty() {
                self.search_query.clear();
                self.search_selected = 0;
            } else {
                self.close();
            }
            return;
        }
        if (ctrl && key.code == KeyCode::Char('t')) || key.code == KeyCode::Char('q') {
            self.close();
            return;
        }

        match key.code {
            KeyCode::Char('/') if !ctrl && !alt => {
                self.search_active = true;
                self.search_query.clear();
                self.search_selected = 0;
            }
            KeyCode::Up | KeyCode::Char('k') if !ctrl && !alt => {
                self.scroll = self
                    .scroll
                    .min(max_scroll)
                    .saturating_add(1)
                    .min(max_scroll);
            }
            KeyCode::Down | KeyCode::Char('j') if !ctrl && !alt => {
                self.scroll = self.scroll.min(max_scroll).saturating_sub(1);
            }
            KeyCode::PageUp => {
                self.scroll = self
                    .scroll
                    .min(max_scroll)
                    .saturating_add(page_step)
                    .min(max_scroll);
            }
            KeyCode::PageDown => {
                self.scroll = self.scroll.min(max_scroll).saturating_sub(page_step);
            }
            KeyCode::Home | KeyCode::Char('g') if !ctrl && !alt => {
                self.scroll = max_scroll;
            }
            KeyCode::End | KeyCode::Char('G') if !ctrl && !alt => {
                self.scroll = 0;
            }
            KeyCode::Char(']') if !ctrl && !alt => {
                let targets = transcript_jump_targets(segments);
                let cur_top =
                    (max_scroll as usize).saturating_sub(self.scroll.min(max_scroll) as usize);
                if let Some(pos) = next_jump_after(&targets, cur_top) {
                    self.jump_to_line(pos, total, page, false);
                }
            }
            KeyCode::Char('[') if !ctrl && !alt => {
                let targets = transcript_jump_targets(segments);
                let cur_top =
                    (max_scroll as usize).saturating_sub(self.scroll.min(max_scroll) as usize);
                if let Some(pos) = prev_jump_before(&targets, cur_top) {
                    self.jump_to_line(pos, total, page, false);
                }
            }
            KeyCode::Char('n') if ctrl || !self.search_query.is_empty() => {
                if !self.search_query.is_empty() {
                    let matches = collect_segment_matches(segments, &self.search_query);
                    if !matches.is_empty() {
                        self.search_selected =
                            (self.search_selected + 1).min(matches.len().saturating_sub(1));
                        self.sync_search_jump(segments);
                    }
                } else {
                    let targets = transcript_jump_targets(segments);
                    let cur_top =
                        (max_scroll as usize).saturating_sub(self.scroll.min(max_scroll) as usize);
                    if let Some(pos) = next_jump_after(&targets, cur_top) {
                        self.jump_to_line(pos, total, page, false);
                    }
                }
            }
            KeyCode::Char('p') if ctrl => {
                if !self.search_query.is_empty() {
                    let matches = collect_segment_matches(segments, &self.search_query);
                    if !matches.is_empty() {
                        self.search_selected = self.search_selected.saturating_sub(1);
                        self.sync_search_jump(segments);
                    }
                } else {
                    let targets = transcript_jump_targets(segments);
                    let cur_top =
                        (max_scroll as usize).saturating_sub(self.scroll.min(max_scroll) as usize);
                    if let Some(pos) = prev_jump_before(&targets, cur_top) {
                        self.jump_to_line(pos, total, page, false);
                    }
                }
            }
            KeyCode::Char('N') if !ctrl && !alt && !self.search_query.is_empty() => {
                let matches = collect_segment_matches(segments, &self.search_query);
                if !matches.is_empty() {
                    self.search_selected = self.search_selected.saturating_sub(1);
                    self.sync_search_jump(segments);
                }
            }
            _ => {}
        }
    }

    pub(crate) fn draw(&mut self, f: &mut Frame, area: Rect, segments: &[&[Line<'static>]]) -> u16 {
        let total: usize = segments.iter().map(|s| s.len()).sum();
        let search_visible = self.search_active || !self.search_query.is_empty();
        let probe = overlay_block("Transcript").inner(area);
        let body_h = if probe.height >= 3 && search_visible {
            probe.height - 2
        } else if probe.height >= 2 {
            probe.height - 1
        } else {
            probe.height
        };
        self.page_height = body_h.max(1);
        let max_scroll = total.saturating_sub(body_h as usize);
        self.max_scroll = max_scroll.min(u16::MAX as usize) as u16;
        let overlay_w = probe.width.max(1) as usize;
        let (pinned, next_layout) = pin_scroll_for_live_growth(
            self.scroll,
            self.prev_layout,
            total,
            overlay_w,
            self.max_scroll,
        );
        self.scroll = pinned;
        self.prev_layout = next_layout;
        let top_offset = max_scroll.saturating_sub(self.scroll as usize);
        let pct = scroll_percent(top_offset, max_scroll);
        let block = overlay_block(format!("Transcript ({pct}%)"));
        let inner = block.inner(area);
        f.render_widget(Clear, area);
        f.render_widget(block, area);
        if inner.height == 0 || inner.width == 0 {
            return 0;
        }
        let (search_area, body_area, footer_area) = if inner.height >= 3 && search_visible {
            let [s, b, ft] = Layout::vertical([
                Constraint::Length(1),
                Constraint::Min(0),
                Constraint::Length(1),
            ])
            .areas(inner);
            (Some(s), b, Some(ft))
        } else if inner.height >= 2 {
            let [b, ft] =
                Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(inner);
            (None, b, Some(ft))
        } else {
            (None, inner, None)
        };

        if let Some(sa) = search_area {
            let match_count = collect_segment_matches(segments, &self.search_query).len();
            render_search_bar(
                f,
                sa,
                &self.search_query,
                self.search_selected,
                match_count,
                self.search_active,
            );
        }

        if self.search_query.trim().is_empty() {
            draw_pane_segments(f, body_area, segments, self.scroll);
        } else {
            let height = body_area.height as usize;
            let offset = total
                .saturating_sub(height)
                .saturating_sub(self.scroll as usize);
            let end = (offset + height).min(total);
            let mut visible = Vec::with_capacity(end.saturating_sub(offset));
            let mut cursor = 0usize;
            for seg in segments {
                let seg_end = cursor + seg.len();
                if seg_end > offset && cursor < end {
                    let local_start = offset.saturating_sub(cursor);
                    let local_end = (end - cursor).min(seg.len());
                    for line in &seg[local_start..local_end] {
                        let (hl, _) = highlight_line_spans(line.clone(), &self.search_query);
                        visible.push(hl);
                    }
                }
                cursor = seg_end;
                if cursor >= end {
                    break;
                }
            }
            f.render_widget(Paragraph::new(visible), body_area);
        }

        if let Some(footer) = footer_area {
            let msg = if self.search_active {
                "Type query · Enter apply · Up/Down or Ctrl+N/P step · Esc stop"
            } else {
                "Esc/Ctrl+T close · q · j/k/PgUp/PgDn · ]/[ turn · / search · g/G"
            };
            let hint = truncate(msg, footer.width as usize);
            f.render_widget(Paragraph::new(hint).style(style::dim()), footer);
        }
        self.max_scroll
    }
}

#[cfg(test)]
pub(crate) fn draw_transcript_overlay(
    f: &mut Frame,
    area: Rect,
    lines: &[Line<'static>],
    scroll: u16,
) -> u16 {
    let mut state = TranscriptOverlayState {
        open: true,
        scroll,
        ..Default::default()
    };
    state.draw(f, area, &[lines])
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DiffKeyAction {
    Keep,
    Close,
    Copy(String),
}

#[derive(Clone, Debug)]
pub(crate) struct DiffOverlayState {
    pub lines: Vec<String>,
    /// Lines scrolled down from the top (`0` = top, `max_scroll` = bottom).
    pub scroll: u16,
    pub max_scroll: u16,
    pub page_height: u16,
    pub last_width: usize,
    pub search_active: bool,
    pub search_query: String,
    pub search_selected: usize,
    pub notice: Option<String>,
    lines_rev: u64,
    cached_key: Option<(u64, usize, &'static str)>,
    cached_lines: Vec<Line<'static>>,
    cached_search_key: Option<(u64, usize, &'static str, String)>,
    cached_search_matches: Vec<usize>,
    #[cfg(test)]
    pub render_count: usize,
}

impl DiffOverlayState {
    pub(crate) fn new(lines: Vec<String>) -> Self {
        Self {
            lines,
            scroll: 0,
            max_scroll: 0,
            page_height: 10,
            last_width: 80,
            search_active: false,
            search_query: String::new(),
            search_selected: 0,
            notice: None,
            lines_rev: 1,
            cached_key: None,
            cached_lines: Vec::new(),
            cached_search_key: None,
            cached_search_matches: Vec::new(),
            #[cfg(test)]
            render_count: 0,
        }
    }

    pub(crate) fn loading() -> Self {
        Self::new(vec!["Loading git diff...".to_string()])
    }

    pub(crate) fn set_lines(&mut self, lines: Vec<String>) {
        self.lines = lines;
        self.lines_rev = self.lines_rev.wrapping_add(1).max(1);
        self.scroll = 0;
        self.max_scroll = 0;
        self.search_selected = 0;
        self.notice = None;
        self.cached_key = None;
        self.cached_lines.clear();
        self.cached_search_key = None;
        self.cached_search_matches.clear();
    }

    fn ensure_rendered(&mut self, width: usize) -> &[Line<'static>] {
        let w = width.max(1);
        let key = (self.lines_rev, w, style::current_theme());
        if self.cached_key != Some(key) {
            self.cached_lines = crate::diff_render::render_diff(&self.lines, w);
            self.cached_key = Some(key);
            self.cached_search_key = None;
            #[cfg(test)]
            {
                self.render_count += 1;
            }
        }
        &self.cached_lines
    }

    fn ensure_search_matches(&mut self, width: usize) -> &[usize] {
        let w = width.max(1);
        let theme = style::current_theme();
        let _ = self.ensure_rendered(w);
        let need_recompute = self.cached_search_key.as_ref().is_none_or(|k| {
            k.0 != self.lines_rev || k.1 != w || k.2 != theme || k.3 != self.search_query
        });
        if need_recompute {
            self.cached_search_matches =
                collect_segment_matches(&[&self.cached_lines], &self.search_query);
            self.cached_search_key = Some((self.lines_rev, w, theme, self.search_query.clone()));
        }
        &self.cached_search_matches
    }

    pub(crate) fn handle_paste(&mut self, raw: &str) {
        if !self.search_active {
            return;
        }
        let clean: String = raw
            .chars()
            .filter(|ch| !matches!(ch, '\r' | '\n') && !ch.is_control())
            .collect();
        if !clean.is_empty() {
            self.search_query.push_str(&clean);
            self.search_selected = 0;
            self.notice = None;
            self.sync_search_jump();
        }
    }

    fn sync_search_jump(&mut self) {
        let w = self.last_width.max(1);
        let page = self.page_height.max(1) as usize;
        let total = self.ensure_rendered(w).len();
        let max_scroll = total.saturating_sub(page);
        self.max_scroll = max_scroll.min(u16::MAX as usize) as u16;
        let selected = self.search_selected;
        let matches = self.ensure_search_matches(w);
        if let Some(&idx) = matches.get(selected.min(matches.len().saturating_sub(1))) {
            let centered = idx.saturating_sub(page / 2).min(max_scroll);
            self.scroll = centered.min(u16::MAX as usize) as u16;
        }
    }

    pub(crate) fn handle_key_action(&mut self, key: KeyEvent) -> DiffKeyAction {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let w = self.last_width.max(1);
        let page = self.page_height.max(1) as usize;
        let page_step = page.saturating_sub(1).max(10).min(u16::MAX as usize) as u16;
        self.notice = None;

        if ctrl && key.code == KeyCode::Char('c') {
            return DiffKeyAction::Close;
        }

        if self.search_active {
            match key.code {
                KeyCode::Esc => {
                    self.search_active = false;
                }
                KeyCode::Enter => {
                    self.search_active = false;
                    self.sync_search_jump();
                }
                KeyCode::Up | KeyCode::Char('p') if key.code == KeyCode::Up || ctrl || alt => {
                    let has_matches = !self.ensure_search_matches(w).is_empty();
                    if has_matches {
                        self.search_selected = self.search_selected.saturating_sub(1);
                        self.sync_search_jump();
                    }
                }
                KeyCode::Down | KeyCode::Char('n') if key.code == KeyCode::Down || ctrl || alt => {
                    let count = self.ensure_search_matches(w).len();
                    if count > 0 {
                        self.search_selected = (self.search_selected + 1).min(count - 1);
                        self.sync_search_jump();
                    }
                }
                _ if edit_overlay_search_query(&mut self.search_query, key) => {
                    self.search_selected = 0;
                    self.sync_search_jump();
                }
                _ => {}
            }
            return DiffKeyAction::Keep;
        }

        match key.code {
            KeyCode::Esc => {
                if !self.search_query.is_empty() {
                    self.search_query.clear();
                    self.search_selected = 0;
                    return DiffKeyAction::Keep;
                }
                return DiffKeyAction::Close;
            }
            KeyCode::Char('q') if !ctrl && !alt => return DiffKeyAction::Close,
            KeyCode::Char('y') if !ctrl && !alt => {
                return DiffKeyAction::Copy(self.lines.join("\n"));
            }
            KeyCode::Char('y' | 'Y') if ctrl && !alt => {
                return DiffKeyAction::Copy(self.lines.join("\n"));
            }
            KeyCode::Char('/') if !ctrl && !alt => {
                self.search_active = true;
                self.search_query.clear();
                self.search_selected = 0;
            }
            KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(page_step),
            KeyCode::PageDown => self.scroll = self.scroll.saturating_add(page_step),
            KeyCode::Up | KeyCode::Char('k') if !ctrl && !alt => {
                self.scroll = self.scroll.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') if !ctrl && !alt => {
                self.scroll = self.scroll.saturating_add(1);
            }
            KeyCode::Home | KeyCode::Char('g') if !ctrl && !alt => self.scroll = 0,
            KeyCode::End | KeyCode::Char('G') if !ctrl && !alt => self.scroll = u16::MAX,
            KeyCode::Char(']') if !ctrl && !alt => {
                let cur_scroll = self.scroll;
                let styled = self.ensure_rendered(w);
                let max_s = styled.len().saturating_sub(page).min(u16::MAX as usize) as u16;
                let targets = diff_jump_targets(styled);
                self.max_scroll = max_s;
                if let Some(pos) = next_jump_after(&targets, cur_scroll.min(max_s) as usize) {
                    self.scroll = (pos.min(u16::MAX as usize) as u16).min(max_s);
                }
            }
            KeyCode::Char('[') if !ctrl && !alt => {
                let cur_scroll = self.scroll;
                let styled = self.ensure_rendered(w);
                let max_s = styled.len().saturating_sub(page).min(u16::MAX as usize) as u16;
                let targets = diff_jump_targets(styled);
                self.max_scroll = max_s;
                if let Some(pos) = prev_jump_before(&targets, cur_scroll.min(max_s) as usize) {
                    self.scroll = (pos.min(u16::MAX as usize) as u16).min(max_s);
                }
            }
            KeyCode::Char('n') if ctrl || !self.search_query.is_empty() => {
                let has_query = !self.search_query.is_empty();
                let cur_scroll = self.scroll;
                let styled_len = self.ensure_rendered(w).len();
                let max_s = styled_len.saturating_sub(page).min(u16::MAX as usize) as u16;
                self.max_scroll = max_s;
                if has_query {
                    let count = self.ensure_search_matches(w).len();
                    if count > 0 {
                        self.search_selected = (self.search_selected + 1).min(count - 1);
                        self.sync_search_jump();
                    }
                } else {
                    let targets = diff_jump_targets(self.ensure_rendered(w));
                    if let Some(pos) = next_jump_after(&targets, cur_scroll.min(max_s) as usize) {
                        self.scroll = (pos.min(u16::MAX as usize) as u16).min(max_s);
                    }
                }
            }
            KeyCode::Char('p') if ctrl => {
                let has_query = !self.search_query.is_empty();
                let cur_scroll = self.scroll;
                let styled_len = self.ensure_rendered(w).len();
                let max_s = styled_len.saturating_sub(page).min(u16::MAX as usize) as u16;
                self.max_scroll = max_s;
                if has_query {
                    let count = self.ensure_search_matches(w).len();
                    if count > 0 {
                        self.search_selected = self.search_selected.saturating_sub(1);
                        self.sync_search_jump();
                    }
                } else {
                    let targets = diff_jump_targets(self.ensure_rendered(w));
                    if let Some(pos) = prev_jump_before(&targets, cur_scroll.min(max_s) as usize) {
                        self.scroll = (pos.min(u16::MAX as usize) as u16).min(max_s);
                    }
                }
            }
            KeyCode::Char('N') if !ctrl && !alt && !self.search_query.is_empty() => {
                let count = self.ensure_search_matches(w).len();
                if count > 0 {
                    self.search_selected = self.search_selected.saturating_sub(1);
                    self.sync_search_jump();
                }
            }
            _ => {}
        }
        DiffKeyAction::Keep
    }

    /// Handle a key event; returns `false` when the overlay should close.
    #[cfg(test)]
    pub(crate) fn handle_key(&mut self, key: KeyEvent) -> bool {
        !matches!(self.handle_key_action(key), DiffKeyAction::Close)
    }
}

pub(crate) fn draw_diff_overlay_state(
    f: &mut Frame,
    area: Rect,
    state: &mut DiffOverlayState,
) -> u16 {
    let search_visible = state.search_active || !state.search_query.is_empty();
    let probe = overlay_block("Git diff").inner(area);
    let body_w = probe.width.max(1) as usize;
    let body_h = if probe.height >= 3 && search_visible {
        probe.height - 2
    } else if probe.height >= 2 {
        probe.height - 1
    } else {
        probe.height
    };
    state.last_width = body_w;
    state.page_height = body_h.max(1);
    let total_len = state.ensure_rendered(body_w).len();
    let max_scroll = total_len.saturating_sub(body_h as usize);
    let max_u16 = max_scroll.min(u16::MAX as usize) as u16;
    state.max_scroll = max_u16;
    state.scroll = state.scroll.min(max_u16);
    let pct = scroll_percent(state.scroll as usize, max_scroll);
    let block = overlay_block(format!("Git diff ({pct}%)"));
    let inner = block.inner(area);
    f.render_widget(Clear, area);
    f.render_widget(block, area);
    if inner.height == 0 || inner.width == 0 {
        return 0;
    }
    let (search_area, body_area, footer_area) = if inner.height >= 3 && search_visible {
        let [s, b, ft] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .areas(inner);
        (Some(s), b, Some(ft))
    } else if inner.height >= 2 {
        let [b, ft] = Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(inner);
        (None, b, Some(ft))
    } else {
        (None, inner, None)
    };

    let has_query = !state.search_query.trim().is_empty();
    let match_count = if has_query {
        state.ensure_search_matches(body_w).len()
    } else {
        0
    };
    let start = (state.scroll as usize).min(state.cached_lines.len());
    let end = (start + body_area.height as usize).min(state.cached_lines.len());
    let mut visible: Vec<Line<'static>> = state.cached_lines[start..end].to_vec();
    if has_query {
        for line in &mut visible {
            let owned = std::mem::take(line);
            let (hl, _) = highlight_line_spans(owned, &state.search_query);
            *line = hl;
        }
    }
    if let Some(sa) = search_area {
        render_search_bar(
            f,
            sa,
            &state.search_query,
            state.search_selected,
            match_count,
            state.search_active,
        );
    }

    f.render_widget(Paragraph::new(visible), body_area);
    if let Some(footer) = footer_area {
        if let Some(notice) = &state.notice
            && !state.search_active
        {
            let msg = truncate(notice, footer.width as usize);
            f.render_widget(Paragraph::new(msg).style(style::success()), footer);
        } else {
            let msg = if state.search_active {
                "Type query · Enter apply · Up/Down or Ctrl+N/P step · Ctrl+U clear · Esc stop"
            } else {
                "Esc/q close · j/k/PgUp/PgDn scroll · ]/[ hunk · / search · y copy · g/G jump"
            };
            let hint = truncate(msg, footer.width as usize);
            f.render_widget(Paragraph::new(hint).style(style::dim()), footer);
        }
    }
    max_u16
}

/// Scrollable colored diff viewer for `/diff`. Wraps long lines and adds syntax emphasis.
/// Returns the max scroll offset.
#[cfg(test)]
pub(crate) fn draw_diff_overlay(f: &mut Frame, area: Rect, lines: &[String], scroll: u16) -> u16 {
    let mut state = DiffOverlayState::new(lines.to_vec());
    state.scroll = scroll;
    state.page_height = area.height.max(1);
    state.last_width = area.width.max(1) as usize;
    draw_diff_overlay_state(f, area, &mut state)
}

/// Ctrl+F transcript search overlay.
pub(crate) fn draw_transcript_find(
    f: &mut Frame,
    area: Rect,
    query: &str,
    lines: &[String],
    selected: usize,
) {
    let block = overlay_block("Search transcript");
    let inner = block.inner(area);
    f.render_widget(Clear, area);
    f.render_widget(block, area);
    if inner.height == 0 {
        return;
    }
    let footer_h: u16 = if inner.height >= 2 { 1 } else { 0 };
    let [input_area, list_area, footer_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(footer_h),
    ])
    .areas(inner);
    let keep = input_area.width.saturating_sub(4).max(1) as usize;
    let shown = trailing_chars(query, keep);
    let count_hint = if lines.is_empty() {
        " (0 matches)".to_string()
    } else {
        format!(
            " ({}/{})",
            selected.min(lines.len().saturating_sub(1)) + 1,
            lines.len()
        )
    };
    let input = Line::from(vec![
        Span::styled("/ ", style::accent()),
        Span::raw(shown),
        Span::styled("▏", style::dim()),
        Span::styled(count_hint, style::dim()),
    ]);
    f.render_widget(Paragraph::new(input), input_area);
    draw_rows_highlighted(f, list_area, lines, selected, query);
    if footer_h > 0 {
        let hint = truncate(TRANSCRIPT_FIND_HINT, footer_area.width as usize);
        f.render_widget(Paragraph::new(hint).style(style::dim()), footer_area);
    }
}

#[cfg(test)]
pub(crate) fn draw_permission(
    f: &mut Frame,
    area: Rect,
    action: &str,
    resource: &str,
    preview: Option<&str>,
) {
    let width = if preview.is_some() { 80 } else { 60 }.min(area.width);
    let content_width = width.saturating_sub(2).max(1) as usize;

    let mut lines = wrap(&format!("{action} - {resource}"), content_width)
        .into_iter()
        .map(Line::from)
        .collect::<Vec<_>>();
    let preview_row = |row: &str| {
        let s = if row.starts_with("@@") {
            style::dim()
        } else if row.starts_with('+') {
            style::success()
        } else if row.starts_with('-') {
            style::error()
        } else {
            Style::default()
        };
        Line::styled(row.to_string(), s)
    };
    match preview {
        Some(preview) => {
            let rows: Vec<&str> = preview.lines().collect();
            lines.push(Line::raw(""));
            lines.push(Line::styled("Preview", style::accent()));
            // Head + tail: a destructive line hidden past the fold must not
            // be approvable sight-unseen.
            const HEAD: usize = 6;
            const TAIL: usize = 5;
            if rows.len() <= HEAD + TAIL + 1 {
                for row in &rows {
                    lines.push(preview_row(row));
                }
            } else {
                for row in &rows[..HEAD] {
                    lines.push(preview_row(row));
                }
                let hidden = rows.len() - HEAD - TAIL;
                let warn = rows[HEAD..rows.len() - TAIL]
                    .iter()
                    .any(|r| r.starts_with('-'));
                lines.push(Line::styled(
                    format!(
                        "… {hidden} hidden line(s){} …",
                        if warn { " - includes deletions" } else { "" }
                    ),
                    style::warning(),
                ));
                for row in &rows[rows.len() - TAIL..] {
                    lines.push(preview_row(row));
                }
            }
        }
        None if action == "bash" => {
            lines.push(Line::raw(""));
            lines.push(Line::styled(
                "! bash commands run on your machine - review the command first",
                style::warning(),
            ));
        }
        None => {}
    }
    // Consent bar stays pinned at the bottom of the dialog; the content
    // above it scrolls if the terminal is short.
    lines.push(Line::raw(""));
    let consent: Vec<Line> = vec![
        Line::from(vec![
            Span::styled("[a] Allow once", style::success()),
            Span::raw("   "),
            Span::styled("[A] Always", style::success()),
            Span::raw("   "),
            Span::styled("[d] Deny", style::error()),
        ]),
        Line::styled(
            "1 = allow once · 2 = always · 3 = allow prefix · 4/Esc = deny",
            style::dim(),
        ),
        Line::styled(
            "always = saves this exact rule to your global config; edit config to revoke",
            style::dim(),
        ),
    ];
    let consent_h = consent.len() as u16;
    let height = (lines.len() as u16 + consent_h)
        .saturating_add(3)
        .min(area.height);
    let rect = centered(area, width, height);
    let block = overlay_block("Permission");
    let inner = block.inner(rect);
    // Clip content from the top if it overflows so the consent bar is never
    // clipped away.
    let content_area = Rect {
        height: inner.height.saturating_sub(consent_h + 1),
        ..inner
    };
    let consent_area = Rect {
        y: inner.y + inner.height.saturating_sub(consent_h),
        height: consent_h,
        ..inner
    };
    f.render_widget(Clear, rect);
    f.render_widget(block, rect);
    let content_len = lines.len();
    let content_area_rows = content_area.height as usize;
    let skip = content_len.saturating_sub(content_area_rows);
    let visible: Vec<Line> = lines.into_iter().skip(skip).collect();
    if skip > 0 && !visible.is_empty() {
        f.render_widget(
            Paragraph::new(
                std::iter::once(Line::styled(
                    format!("… {skip} line(s) above"),
                    style::dim(),
                ))
                .chain(visible.into_iter().skip(1))
                .collect::<Vec<_>>(),
            ),
            content_area,
        );
    } else {
        f.render_widget(Paragraph::new(visible), content_area);
    }
    f.render_widget(Paragraph::new(consent), consent_area);
}

/// Scrollable `/help` panel: grouped commands and every custom command/skill.
/// Draw the help panel. Returns the largest scroll offset it can show, so
/// the caller can clamp its scroll: the "jump to the end" sentinel has to
/// become a real offset, or the next page up would stay at the bottom.
pub(crate) fn draw_help(f: &mut Frame, area: Rect, lines: &[String], scroll: u16) -> u16 {
    let block = overlay_block("Help");
    let inner = block.inner(area);
    f.render_widget(Clear, area);
    f.render_widget(block, area);
    if inner.height == 0 || inner.width == 0 {
        return 0;
    }
    let (body_area, footer_area) = if inner.height >= 2 {
        let [body, footer] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(inner);
        (body, Some(footer))
    } else {
        (inner, None)
    };
    // Pre-wrap so the scroll limit counts the rows actually painted.
    let text: Vec<Line> = lines
        .iter()
        .flat_map(|line| wrap(line, body_area.width.max(1) as usize))
        .map(Line::raw)
        .collect();
    let max = (text.len().min(u16::MAX as usize) as u16).saturating_sub(body_area.height);
    f.render_widget(Paragraph::new(text).scroll((scroll.min(max), 0)), body_area);
    if let Some(footer) = footer_area {
        let hint = truncate(PAGER_KEYS_HINT, footer.width as usize);
        f.render_widget(Paragraph::new(hint).style(style::dim()), footer);
    }
    max
}

#[allow(dead_code)]
pub(crate) fn draw_shortcuts(f: &mut Frame, area: Rect) {
    let _ = crate::shortcuts::draw_shortcuts(f, area, 0, false);
}

/// Full-screen `/config` browser: search line, grouped rows, footer hints.
/// Returns the max scroll offset (in rows) so callers can handle mouse/page scrolling.
pub(crate) fn draw_config(f: &mut Frame, area: Rect, panel: &config_panel::Panel) -> u16 {
    let mut block = overlay_block("Config");
    let inner = block.inner(area);
    f.render_widget(Clear, area);
    if inner.height < 3 || inner.width == 0 {
        f.render_widget(block, area);
        return 0;
    }

    let rows = panel.matches();
    let total = rows.len();
    let selected = panel.selected.min(total.saturating_sub(1));
    let [top, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(inner);

    let counter = format!("{}/{}", if total == 0 { 0 } else { selected + 1 }, total);
    let counter_width = (counter.len() as u16).min(inner.width / 4);
    let [search_area, counter_area] =
        Layout::horizontal([Constraint::Min(0), Constraint::Length(counter_width)]).areas(top);
    if panel.searching || !panel.query.is_empty() {
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("/ ", style::accent()),
                Span::raw(panel.query.as_str()),
                Span::styled(if panel.searching { "▏" } else { "" }, style::accent()),
            ])),
            search_area,
        );
    } else {
        f.render_widget(
            Paragraph::new("Press / to filter").style(style::dim()),
            search_area,
        );
    }
    f.render_widget(
        Paragraph::new(counter)
            .alignment(Alignment::Right)
            .style(style::dim()),
        counter_area,
    );
    if panel.searching {
        let cursor = search_area
            .x
            .saturating_add(2 + UnicodeWidthStr::width(panel.query.as_str()) as u16)
            .min(search_area.x + search_area.width.saturating_sub(1));
        f.set_cursor_position((cursor, search_area.y));
    }

    let key_width = rows
        .iter()
        .map(|row| UnicodeWidthStr::width(row.key.as_str()))
        .max()
        .unwrap_or(0)
        .min((body.width as usize).saturating_sub(12));

    let mut lines: Vec<Line> = Vec::new();
    let mut category = "";
    let mut selected_line = 0;
    let mut edit_cursor: Option<u16> = None;
    for (index, row) in rows.iter().enumerate() {
        if row.category != category {
            category = row.category;
            lines.push(Line::styled(
                row.category.to_uppercase(),
                style::accent().add_modifier(Modifier::BOLD),
            ));
        }
        let is_selected = index == selected;
        if is_selected {
            selected_line = lines.len();
        }
        let editing = panel.editing.as_ref().filter(|(path, _)| path == &row.path);
        let marker = if is_selected { "▸ " } else { "  " };
        if let (true, Some((_, buffer))) = (is_selected, editing) {
            edit_cursor = Some(
                body.x
                    .saturating_add(2 + key_width as u16 + 2)
                    .saturating_add(panel.edit_cursor_col() as u16)
                    .min(body.x + body.width.saturating_sub(1)),
            );
            let cur_char = panel.edit_cursor_char();
            let before: String = buffer.chars().take(cur_char).collect();
            let after: String = buffer.chars().skip(cur_char).collect();
            let row_style = Style::default().add_modifier(Modifier::REVERSED);
            let prefix = format!("{marker}{:<key_width$}  ", row.key, key_width = key_width);
            lines.push(Line::from(vec![
                Span::styled(prefix, row_style),
                Span::styled(before, row_style),
                Span::styled("▏", style::accent().add_modifier(Modifier::REVERSED)),
                Span::styled(after, row_style),
            ]));
        } else {
            let value = config_panel::value_text(row);
            let label = format!(
                "{marker}{:<key_width$}  {value}",
                row.key,
                key_width = key_width
            );
            lines.push(Line::styled(
                label,
                if is_selected {
                    Style::default().add_modifier(Modifier::REVERSED)
                } else {
                    Style::default()
                },
            ));
        }
    }

    let height = body.height as usize;
    let max_offset = lines.len().saturating_sub(height);
    let offset = selected_line
        .saturating_sub(height.saturating_sub(1))
        .min(max_offset);
    if max_offset > 0 && area.width >= 28 {
        let top = offset + 1;
        let bot = (offset + height).min(lines.len());
        block = block.title_bottom(
            Line::styled(format!(" {top}-{bot} / {} ", lines.len()), style::dim()).right_aligned(),
        );
    }
    f.render_widget(block, area);
    if lines.is_empty() {
        f.render_widget(
            Paragraph::new("no matching settings").style(style::dim()),
            body,
        );
    } else {
        f.render_widget(
            Paragraph::new(
                lines
                    .into_iter()
                    .skip(offset)
                    .take(height)
                    .collect::<Vec<_>>(),
            ),
            body,
        );
    }
    if let Some(x) = edit_cursor {
        let y = body.y + (selected_line - offset) as u16;
        f.set_cursor_position((x, y.min(body.y + body.height.saturating_sub(1))));
    }

    let notice = panel
        .notice
        .as_ref()
        .filter(|(_, at)| Instant::now().duration_since(*at) < Duration::from_secs(3))
        .map(|(message, _)| message.as_str());
    let allowed = rows
        .get(selected)
        .and_then(|r| config_panel::allowed_values(&r.path));
    let hint = if let Some(message) = notice {
        message.to_string()
    } else if panel.editing.is_some() {
        if let Some(vals) = allowed {
            format!(
                "Tab/Space cycle ({}) · Enter save · Esc cancel",
                vals.join("|")
            )
        } else {
            "Left/Right/Home/End move · Enter save · Esc cancel".to_string()
        }
    } else if panel.searching {
        "Type to filter · Tab cycle · Enter select · Esc clear".to_string()
    } else if rows
        .get(selected)
        .is_some_and(|row| row.kind == config_panel::Kind::ReadOnly)
    {
        "edit rules in freedas.jsonc · / search · Esc close".to_string()
    } else if allowed.is_some() {
        "Left/Right/Space/Tab cycle · Enter edit · / search · Esc close".to_string()
    } else {
        "Enter edit/toggle · / search · Esc close".to_string()
    };
    f.render_widget(
        Paragraph::new(truncate(&hint, footer.width as usize)).style(style::dim()),
        footer,
    );
    max_offset.min(u16::MAX as usize) as u16
}

/// Centered Esc-Esc backtrack modal letting the user step through prior
/// user turns, recall a prompt into the composer, or undo to that turn.
pub(crate) fn draw_backtrack(
    f: &mut Frame,
    area: Rect,
    can_undo: bool,
    preview: &str,
    selected: usize,
    turn_idx: usize,
    total_turns: usize,
) {
    let width = 64u16.min(area.width);
    let height = if can_undo { 10u16 } else { 9u16 }.min(area.height);
    let rect = Rect::new(
        area.x + area.width.saturating_sub(width) / 2,
        area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, rect);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(style::accent())
        .title(if total_turns > 1 {
            format!(" Backtrack ({}/{total_turns}) ", turn_idx + 1)
        } else {
            " Backtrack (Esc Esc) ".to_string()
        });
    let inner = block.inner(rect);
    f.render_widget(block, rect);

    let prefix = if total_turns > 1 {
        format!("Turn {}/{total_turns}: ", turn_idx + 1)
    } else {
        "Last prompt: ".to_string()
    };
    let avail = (inner.width as usize)
        .saturating_sub(prefix.chars().count())
        .max(1);
    let snippet = wrap(preview, avail).into_iter().next().unwrap_or_default();
    let mut lines = vec![
        Line::styled(format!("{prefix}{snippet}"), style::dim()),
        Line::raw(""),
    ];
    let opts = if can_undo {
        vec![
            ("r", "Recall prompt into composer"),
            ("u", "Undo to this turn and recall prompt"),
        ]
    } else {
        vec![("r", "Recall prompt into composer")]
    };
    let clamped_sel = selected.min(opts.len().saturating_sub(1));
    for (idx, (key, desc)) in opts.iter().enumerate() {
        let marker = if idx == clamped_sel { ">" } else { " " };
        let row_style = if idx == clamped_sel {
            style::selected()
        } else {
            Style::default()
        };
        lines.push(Line::styled(format!("{marker} [{key}] {desc}"), row_style));
    }
    lines.push(Line::raw(""));
    let hint = if total_turns > 1 {
        "Enter ok · Left/Right turn · r recall · u undo · Esc cancel"
    } else if can_undo {
        "Enter confirm · r recall · u undo+recall · Esc cancel"
    } else {
        "Enter confirm · r recall · Esc cancel"
    };
    lines.push(Line::styled(hint, style::dim()));
    f.render_widget(Paragraph::new(lines), inner);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlanPromptAction {
    Pending,
    Implement,
    ClearAndImplement,
    StayInPlan,
}

#[derive(Clone, Debug)]
pub(crate) struct PlanPromptState {
    pub plan_text: String,
    pub selected: usize,
}

impl PlanPromptState {
    pub(crate) fn new(plan_text: String) -> Self {
        Self {
            plan_text,
            selected: 0,
        }
    }

    pub(crate) fn handle_key(&mut self, key: KeyEvent) -> PlanPromptAction {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        match (key.code, ctrl) {
            (KeyCode::Up | KeyCode::Char('k'), false) | (KeyCode::Char('p'), true) if !alt => {
                self.selected = self.selected.saturating_sub(1);
                PlanPromptAction::Pending
            }
            (KeyCode::Down | KeyCode::Char('j'), false) | (KeyCode::Char('n'), true) if !alt => {
                self.selected = (self.selected + 1).min(2);
                PlanPromptAction::Pending
            }
            (KeyCode::Tab, false) if !alt => {
                self.selected = (self.selected + 1) % 3;
                PlanPromptAction::Pending
            }
            (KeyCode::BackTab, false) if !alt => {
                self.selected = (self.selected + 2) % 3;
                PlanPromptAction::Pending
            }
            (KeyCode::Char('1'), false) if !alt => PlanPromptAction::Implement,
            (KeyCode::Char('2'), false) if !alt => PlanPromptAction::ClearAndImplement,
            (KeyCode::Char('3') | KeyCode::Esc, false) if !alt => PlanPromptAction::StayInPlan,
            (KeyCode::Char('c'), true) => PlanPromptAction::StayInPlan,
            (KeyCode::Enter, _) => match self.selected {
                0 => PlanPromptAction::Implement,
                1 => PlanPromptAction::ClearAndImplement,
                _ => PlanPromptAction::StayInPlan,
            },
            _ => PlanPromptAction::Pending,
        }
    }
}

/// Interactive post-plan prompt asking whether to implement, clear context, or stay in Plan mode.
pub(crate) fn draw_plan_prompt(f: &mut Frame, area: Rect, state: &PlanPromptState) {
    let width = 62u16.min(area.width);
    let height = 10u16.min(area.height);
    let rect = Rect::new(
        area.x + area.width.saturating_sub(width) / 2,
        area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, rect);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(style::accent())
        .title(" Implement this plan? ");
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    if inner.height == 0 || inner.width == 0 {
        return;
    }

    let first_line = state
        .plan_text
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("Plan ready.");
    let snippet = truncate(
        first_line.trim(),
        inner.width.saturating_sub(10).max(1) as usize,
    );
    let mut lines = vec![
        Line::styled(format!("Summary: {snippet}"), style::dim()),
        Line::raw(""),
    ];
    let options = [
        "1. Yes, implement",
        "2. Clear context & implement",
        "3. Stay in Plan mode",
    ];
    let selected = state.selected.min(options.len().saturating_sub(1));
    for (idx, label) in options.iter().enumerate() {
        let marker = if idx == selected { ">" } else { " " };
        let row_style = if idx == selected {
            style::selected()
        } else {
            Style::default()
        };
        lines.push(Line::styled(format!("{marker} {label}"), row_style));
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled(
        truncate(
            "1-3 or Enter confirm · Up/Down select · Esc stay in Plan mode",
            inner.width as usize,
        ),
        style::dim(),
    ));
    f.render_widget(Paragraph::new(lines), inner);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_panel_renders_rows_and_footer_hints() {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;

        let mut terminal = Terminal::new(TestBackend::new(90, 24)).unwrap();
        let panel = config_panel::Panel::new(&freedas_core::config::Config::default());
        terminal
            .draw(|f| {
                draw_config(f, f.area(), &panel);
            })
            .unwrap();
        let buffer = terminal.backend().buffer().clone();
        let text: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
        assert!(text.contains("recall.limit"), "{text}");
        assert!(text.contains("Enter edit/toggle"), "{text}");
        assert!(
            text.contains(&format!("1/{}", panel.matches().len())),
            "{text}"
        );
        // Tiny terminals degrade instead of panicking.
        terminal
            .draw(|f| {
                draw_config(f, Rect::new(0, 0, 4, 2), &panel);
            })
            .unwrap();
    }

    #[test]
    fn tokens_are_shortened() {
        assert_eq!(short_tokens(0), "0");
        assert_eq!(short_tokens(950), "950");
        assert_eq!(short_tokens(1234), "1.2k");
        assert_eq!(short_tokens(1_200_000), "1.2M");
    }

    #[test]
    fn spinner_advances_at_ten_fps() {
        assert_eq!(spinner(Duration::from_millis(250)), "⠹");
        assert_eq!(spinner(Duration::from_millis(0)), "⠋");
    }

    #[test]
    fn unseen_appends_to_any_hint() {
        let s = FooterState {
            draft: true,
            unseen: 3,
            ..Default::default()
        };
        assert_eq!(
            footer_hint(&s),
            "Enter send · Ctrl+J newline · Esc clear · ↓ 3 new"
        );
    }

    #[test]
    fn popup_hints_come_before_the_composer_hints() {
        let s = FooterState {
            slash: true,
            draft: true,
            ..Default::default()
        };
        assert_eq!(
            footer_hint(&s),
            "Up/Down move · Tab/Enter complete · Esc dismiss"
        );
    }

    #[test]
    fn status_right_shows_mode_and_toggles() {
        assert_eq!(
            status_right(Some("ses_0123456789"), true, false, true, false, None, 80),
            "…456789 · bypass · sandbox on · relay off"
        );
        assert_eq!(
            status_right(None, false, true, false, true, None, 80),
            "new · ask · sandbox off · relay on"
        );
        assert_eq!(
            status_right(None, false, false, true, false, None, 80),
            "new · auto · sandbox on · relay off"
        );
    }

    #[test]
    fn thinking_keeps_the_tail_of_three_rows() {
        let lines = reasoning_lines("a\nb\nc\nd\ne", 20);
        assert_eq!(lines.len(), 3);
        let texts: Vec<String> = lines
            .iter()
            .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
            .collect();
        assert_eq!(texts[0], "  … c");
        assert_eq!(texts[2], "  e");
    }

    #[test]
    fn short_thinking_starts_with_the_label() {
        let lines = reasoning_lines("planning", 20);
        assert_eq!(lines[0].spans[0].content, "  thinking: ");
    }

    #[test]
    fn diff_overlay_renders_colored_lines_and_clamps_scroll() {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;

        let mut terminal = Terminal::new(TestBackend::new(60, 10)).unwrap();
        let diff = vec![
            "diff --git a/a.rs b/a.rs".to_string(),
            "@@ -1,2 +1,2 @@".to_string(),
            "-old line".to_string(),
            "+new line".to_string(),
        ];
        let mut max = 99;
        terminal
            .draw(|f| {
                max = draw_diff_overlay(f, f.area(), &diff, 0);
            })
            .unwrap();
        assert_eq!(max, 0);
        let text: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(text.contains("Git diff"), "{text}");
        assert!(text.contains("new line"), "{text}");
    }

    #[test]
    fn footer_hint_shows_vim_mode_and_live_steering() {
        let s = FooterState {
            vim_enabled: true,
            vim_normal: true,
            ..Default::default()
        };
        assert!(footer_hint(&s).starts_with("[NORMAL] · "));
        let r = FooterState {
            running: true,
            ..Default::default()
        };
        assert!(footer_hint(&r).contains("Enter steer"));
    }

    #[test]
    fn draw_permission_renders_clear_before_content_so_preview_survives() {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;

        let mut terminal = Terminal::new(TestBackend::new(80, 14)).unwrap();
        terminal
            .draw(|f| {
                draw_permission(
                    f,
                    f.area(),
                    "write",
                    "src/main.rs",
                    Some("+let unique_preview_marker = 42;"),
                );
            })
            .unwrap();
        let text: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(text.contains("unique_preview_marker"), "{text}");
    }

    #[test]
    fn overlay_footers_and_modal_hints_reflect_state_and_bindings() {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;

        assert_eq!(permission_mode_label(false, false), "auto");
        assert_eq!(permission_mode_label(true, false), "bypass");
        assert_eq!(permission_mode_label(false, true), "ask");

        assert!(
            footer_hint(&FooterState {
                sessions_picker: true,
                sessions_fork: true,
                ..Default::default()
            })
            .contains("Enter fork")
        );
        assert!(
            footer_hint(&FooterState {
                login_picker: true,
                login_picker_method: true,
                ..Default::default()
            })
            .contains("1-9 quick select")
        );
        assert!(
            footer_hint(&FooterState {
                picker: true,
                picker_models: true,
                ..Default::default()
            })
            .contains("Tab reasoning")
        );
        let find_hint = footer_hint(&FooterState {
            transcript_find: true,
            ..Default::default()
        });
        assert!(find_hint.contains("Ctrl+N/P"), "{find_hint}");
        assert!(find_hint.contains("Ctrl+U/W edit"), "{find_hint}");
        assert!(!find_hint.contains("n/N"), "{find_hint}");
        assert_eq!(
            footer_hint(&FooterState {
                shortcuts: true,
                ..Default::default()
            }),
            PAGER_KEYS_HINT
        );

        let render = |draw: &mut dyn FnMut(&mut Frame, Rect)| -> String {
            let mut terminal = Terminal::new(TestBackend::new(80, 14)).unwrap();
            terminal.draw(|f| draw(f, f.area())).unwrap();
            terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect()
        };

        let help = render(&mut |f, a| {
            let _ = draw_help(f, a, &["line 1".to_string()], 0);
        });
        assert!(help.contains("Esc/?/q close"), "{help}");

        let diff = render(&mut |f, a| {
            let _ = draw_diff_overlay(f, a, &["+added".to_string()], 0);
        });
        assert!(diff.contains("Esc/q close"), "{diff}");

        let tfind = render(&mut |f, a| {
            draw_transcript_find(f, a, "foo", &["L1: foo".to_string()], 0);
        });
        assert!(tfind.contains("Ctrl+N/P"), "{tfind}");

        let hsearch = render(&mut |f, a| {
            draw_search(f, a, "foo", &["foo bar".to_string()], 0);
        });
        assert!(hsearch.contains("Ctrl+R/S step"), "{hsearch}");

        let toverlay = render(&mut |f, a| {
            let _ = draw_transcript_overlay(f, a, &[Line::raw("hello")], 0);
        });
        assert!(toverlay.contains("Esc/Ctrl+T close"), "{toverlay}");

        // Config inactive bar vs active filter & inline edit cursor.
        let mut panel = config_panel::Panel::new(&freedas_core::config::Config::default());
        let inactive_cfg = render(&mut |f, a| {
            let _ = draw_config(f, a, &panel);
        });
        assert!(inactive_cfg.contains("Press / to filter"), "{inactive_cfg}");
        assert!(
            inactive_cfg.contains(&format!("1/{}", panel.matches().len())),
            "{inactive_cfg}"
        );

        panel.query = "quality_floor".to_string();
        panel.select(0);
        panel.searching = true;
        let searching_cfg = render(&mut |f, a| {
            let _ = draw_config(f, a, &panel);
        });
        assert!(searching_cfg.contains("Tab cycle"), "{searching_cfg}");
        panel.searching = false;
        let float_cfg = render(&mut |f, a| {
            let _ = draw_config(f, a, &panel);
        });
        assert!(float_cfg.contains("0.8"), "{float_cfg}");
        assert!(!float_cfg.contains("0.8000000"), "{float_cfg}");

        panel.query.clear();
        panel.select(0);
        panel.begin_edit();
        panel.edit_home();
        let edit_cfg = render(&mut |f, a| {
            let _ = draw_config(f, a, &panel);
        });
        assert!(edit_cfg.contains("▏freedas/auto"), "{edit_cfg}");

        let onboard_hint = footer_hint(&FooterState {
            login_picker: true,
            login_picker_onboarding: true,
            ..Default::default()
        });
        assert!(onboard_hint.contains("Esc Skip for now"), "{onboard_hint}");
    }

    #[test]
    fn permission_keys_statusline_config_and_queue_strip_work() {
        assert!(PERMISSION_KEYS.contains("p/3 allow prefix"));
        assert!(PERMISSION_KEYS.contains("d/4/Esc deny"));

        let data = StatuslineData {
            project: "freedas",
            branch: "main",
            agent: "build",
            model: "anthropic/claude-sonnet-4",
            usage: (1200, 300, 0.04),
            session: Some("ses_01ABCDEF"),
            collab_plan: true,
            auto: true,
            manual: false,
            sandbox: true,
            relay: true,
            context_pct: Some(42),
            quota: Some("5h 4/5 7d 1.2k"),
        };
        let default_status = status_right_with_config(None, &data, 120);
        assert!(default_status.contains("plan · bypass · sandbox on · relay on · ctx 42%"));
        assert!(!default_status.contains("5h 4/5"), "{default_status}");

        let empty: Vec<String> = Vec::new();
        assert_eq!(status_right_with_config(Some(&empty), &data, 120), "");

        let custom = vec!["model".into(), "branch".into(), "ctx".into(), "cost".into()];
        let custom_status = status_right_with_config(Some(&custom), &data, 120);
        assert_eq!(
            custom_status,
            "anthropic/claude-sonnet-4 · main · ctx 42% · $0.04"
        );

        assert!(STATUSLINE_ITEMS.contains(&("quota", "rolling 5h and 7d quota usage")));
        assert_eq!(canonical_statusline_item("quota"), Some("quota"));
        assert_eq!(canonical_statusline_item("window_5h"), Some("quota"));
        assert_eq!(canonical_statusline_item("window-5h"), Some("quota"));
        assert_eq!(canonical_statusline_item("5h"), Some("quota"));
        assert_eq!(canonical_statusline_item("5H"), Some("quota"));

        let with_quota = vec!["model".into(), "window_5h".into(), "5h".into()];
        let quota_status = status_right_with_config(Some(&with_quota), &data, 120);
        assert_eq!(
            quota_status,
            "anthropic/claude-sonnet-4 · 5h 4/5 7d 1.2k · 5h 4/5 7d 1.2k"
        );

        let unset_quota = StatuslineData {
            quota: None,
            ..data
        };
        let only_quota = vec!["model".into(), "quota".into()];
        assert_eq!(
            status_right_with_config(Some(&only_quota), &unset_quota, 120),
            "anthropic/claude-sonnet-4"
        );

        let previews = vec![
            ("first queued message".to_string(), 1usize),
            ("second message".to_string(), 0usize),
        ];
        assert_eq!(queue_strip_height(previews.len(), 20), 2);
        assert_eq!(queue_strip_height(5, 20), 3);
        assert_eq!(queue_strip_height(0, 20), 0);
        assert_eq!(queue_strip_height(2, 5), 0);

        use ratatui::Terminal;
        use ratatui::backend::TestBackend;
        let mut term = Terminal::new(TestBackend::new(80, 4)).unwrap();
        term.draw(|f| draw_queue_strip(f, f.area(), &previews))
            .unwrap();
        let buf: String = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(buf.contains("queued (1/2)"), "{buf}");
        assert!(buf.contains("Alt+Up edit"), "{buf}");
        assert!(buf.contains("[1 image]"), "{buf}");
        assert!(buf.contains("first queued message"), "{buf}");
        assert!(buf.contains("queued (2/2)"), "{buf}");
        assert!(buf.contains("second message"), "{buf}");
    }

    #[test]
    fn diff_and_transcript_overlays_support_navigation_jumps_search_and_pct() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;

        let diff_lines = vec![
            "diff --git a/a.rs b/a.rs".to_string(),
            "@@ -1,3 +1,3 @@".to_string(),
            "-old line".to_string(),
            "+new line alpha".to_string(),
            " context".to_string(),
            "@@ -20,3 +20,3 @@".to_string(),
            " context 2".to_string(),
            " context 3".to_string(),
            "diff --git a/b.rs b/b.rs".to_string(),
            "@@ -5,3 +5,3 @@".to_string(),
            "+target needle line".to_string(),
            " trailing".to_string(),
        ];
        let mut diff_state = DiffOverlayState::new(diff_lines);
        let mut term = Terminal::new(TestBackend::new(60, 7)).unwrap();
        term.draw(|f| {
            let _ = draw_diff_overlay_state(f, f.area(), &mut diff_state);
        })
        .unwrap();
        assert!(diff_state.max_scroll > 0);
        let initial_buf: String = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(initial_buf.contains("Git diff (0%)"), "{initial_buf}");

        assert!(diff_state.handle_key(KeyEvent::from(KeyCode::Char('j'))));
        assert_eq!(diff_state.scroll, 1);
        assert!(diff_state.handle_key(KeyEvent::from(KeyCode::Char('k'))));
        assert_eq!(diff_state.scroll, 0);
        assert!(diff_state.handle_key(KeyEvent::from(KeyCode::Char(']'))));
        assert!(diff_state.scroll > 0);
        assert!(diff_state.handle_key(KeyEvent::from(KeyCode::End)));
        term.draw(|f| {
            let _ = draw_diff_overlay_state(f, f.area(), &mut diff_state);
        })
        .unwrap();
        let end_buf: String = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(end_buf.contains("Git diff (100%)"), "{end_buf}");

        assert!(diff_state.handle_key(KeyEvent::from(KeyCode::Char('/'))));
        for ch in "needle".chars() {
            assert!(diff_state.handle_key(KeyEvent::from(KeyCode::Char(ch))));
        }
        assert!(diff_state.handle_key(KeyEvent::from(KeyCode::Enter)));
        assert!(!diff_state.search_active);
        assert_eq!(diff_state.search_query, "needle");
        assert!(!diff_state.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)));
        assert!(!diff_state.handle_key(KeyEvent::from(KeyCode::Char('q'))));

        let t_lines: Vec<Line<'static>> = vec![
            Line::raw("› first turn"),
            Line::raw("answer one"),
            Line::raw("line three"),
            Line::raw("⏺ bash echo hi"),
            Line::raw("✔ ok"),
            Line::raw("› second turn"),
            Line::raw("target answer body"),
            Line::raw("line eight"),
            Line::raw("line nine"),
        ];
        let segs = [t_lines.as_slice(), &[], &[]];
        let mut t_state = TranscriptOverlayState {
            open: true,
            scroll: 0,
            ..Default::default()
        };
        term.draw(|f| {
            let _ = t_state.draw(f, f.area(), &segs);
        })
        .unwrap();
        let t_bottom: String = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(t_bottom.contains("Transcript (100%)"), "{t_bottom}");

        t_state.handle_key(KeyEvent::from(KeyCode::Home), &segs);
        term.draw(|f| {
            let _ = t_state.draw(f, f.area(), &segs);
        })
        .unwrap();
        let t_top: String = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(t_top.contains("Transcript (0%)"), "{t_top}");
        t_state.handle_key(KeyEvent::from(KeyCode::Char(']')), &segs);
        assert!(t_state.scroll < t_state.max_scroll);
        t_state.handle_key(KeyEvent::from(KeyCode::Char('/')), &segs);
        for ch in "alpha beta".chars() {
            t_state.handle_key(KeyEvent::from(KeyCode::Char(ch)), &segs);
        }
        t_state.handle_key(
            KeyEvent::new(KeyCode::Char('w'), KeyModifiers::CONTROL),
            &segs,
        );
        assert_eq!(t_state.search_query, "alpha ");
        t_state.handle_key(
            KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL),
            &segs,
        );
        assert_eq!(t_state.search_query, "");
        for ch in "target".chars() {
            t_state.handle_key(KeyEvent::from(KeyCode::Char(ch)), &segs);
        }
        t_state.handle_key(KeyEvent::from(KeyCode::Enter), &segs);
        assert_eq!(t_state.search_query, "target");
        t_state.handle_key(
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
            &segs,
        );
        assert!(!t_state.open);
    }

    #[test]
    fn diff_overlay_caches_rendered_lines_and_copies_via_y_and_ctrl_y() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;

        let diff_lines = vec![
            "diff --git a/a.rs b/a.rs".to_string(),
            "@@ -1,2 +1,2 @@".to_string(),
            "-old".to_string(),
            "+new".to_string(),
            " tail 1".to_string(),
            " tail 2".to_string(),
        ];
        let mut state = DiffOverlayState::new(diff_lines.clone());
        let mut term = Terminal::new(TestBackend::new(60, 6)).unwrap();
        term.draw(|f| {
            let _ = draw_diff_overlay_state(f, f.area(), &mut state);
        })
        .unwrap();
        assert_eq!(state.render_count, 1);

        // Scrolling does not re-render cached diff lines.
        assert_eq!(
            state.handle_key_action(KeyEvent::from(KeyCode::Char('j'))),
            DiffKeyAction::Keep
        );
        term.draw(|f| {
            let _ = draw_diff_overlay_state(f, f.area(), &mut state);
        })
        .unwrap();
        assert_eq!(state.render_count, 1);

        assert_eq!(
            state.handle_key_action(KeyEvent::from(KeyCode::Char('y'))),
            DiffKeyAction::Copy(diff_lines.join("\n"))
        );
        assert_eq!(
            state.handle_key_action(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::CONTROL)),
            DiffKeyAction::Copy(diff_lines.join("\n"))
        );

        // Width change invalidates and re-renders once.
        let mut wider = Terminal::new(TestBackend::new(80, 6)).unwrap();
        wider
            .draw(|f| {
                let _ = draw_diff_overlay_state(f, f.area(), &mut state);
            })
            .unwrap();
        assert_eq!(state.render_count, 2);
    }

    #[test]
    fn plan_prompt_modal_renders_choices_and_maps_keys() {
        use crossterm::event::{KeyCode, KeyEvent};
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;

        let mut prompt = PlanPromptState::new("1. Wire streaming bash".to_string());
        let mut term = Terminal::new(TestBackend::new(72, 12)).unwrap();
        term.draw(|f| draw_plan_prompt(f, f.area(), &prompt))
            .unwrap();
        let buf: String = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(buf.contains("Implement this plan?"), "{buf}");
        assert!(buf.contains("1. Yes, implement"), "{buf}");
        assert!(buf.contains("2. Clear context & implement"), "{buf}");
        assert!(buf.contains("3. Stay in Plan mode"), "{buf}");

        assert_eq!(
            prompt.handle_key(KeyEvent::from(KeyCode::Down)),
            PlanPromptAction::Pending
        );
        assert_eq!(prompt.selected, 1);
        assert_eq!(
            prompt.handle_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL)),
            PlanPromptAction::Pending
        );
        assert_eq!(prompt.selected, 2);
        assert_eq!(
            prompt.handle_key(KeyEvent::from(KeyCode::Tab)),
            PlanPromptAction::Pending
        );
        assert_eq!(prompt.selected, 0);
        assert_eq!(
            prompt.handle_key(KeyEvent::from(KeyCode::BackTab)),
            PlanPromptAction::Pending
        );
        assert_eq!(prompt.selected, 2);
        assert_eq!(
            prompt.handle_key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL)),
            PlanPromptAction::Pending
        );
        assert_eq!(prompt.selected, 1);
        assert_eq!(
            prompt.handle_key(KeyEvent::from(KeyCode::Enter)),
            PlanPromptAction::ClearAndImplement
        );
        assert_eq!(
            prompt.handle_key(KeyEvent::from(KeyCode::Char('1'))),
            PlanPromptAction::Implement
        );
        assert_eq!(
            prompt.handle_key(KeyEvent::from(KeyCode::Esc)),
            PlanPromptAction::StayInPlan
        );
    }

    #[test]
    fn inline_search_and_scroll_pin_preserve_visibility_and_badge() {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;

        assert_eq!(
            pin_scroll_for_live_growth(0, Some((10, 80)), 15, 80, u16::MAX),
            (0, Some((15, 80)))
        );
        assert_eq!(
            pin_scroll_for_live_growth(4, Some((10, 80)), 15, 80, u16::MAX),
            (9, Some((15, 80)))
        );
        assert_eq!(
            pin_scroll_for_live_growth(4, Some((10, 80)), 15, 90, u16::MAX),
            (4, Some((15, 90)))
        );

        let mut term = Terminal::new(TestBackend::new(80, 14)).unwrap();
        let area = Rect::new(0, 0, 80, 14);
        let anchor = Rect::new(0, 10, 80, 3);
        let rect = inline_search_rect(anchor, area, 1).unwrap();
        assert!(rect.y >= 1 && rect.y + rect.height <= anchor.y);
        let matches = vec!["cargo test -p freedas-tui".to_string()];
        term.draw(|f| draw_inline_search(f, anchor, "test", &matches, 0))
            .unwrap();
        let buf: String = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(buf.contains("History search"), "{buf}");
        assert!(buf.contains("cargo test -p freedas-tui"), "{buf}");

        let comp = crate::composer::Composer::default();
        term.draw(|f| {
            draw_composer_with_mode(
                f,
                Rect::new(0, 8, 80, 4),
                comp.text(),
                "Ask anything",
                0,
                false,
                Some("2 images ([Image #1]: a.png 10x10)"),
                false,
            );
        })
        .unwrap();
        let cbuf: String = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(cbuf.contains("[Image #1]: a.png 10x10"), "{cbuf}");
    }

    #[test]
    fn footer_prioritizes_right_status_over_hint_at_80_cols() {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;

        let render_row = |width: u16, hint: &str, right: &str| -> String {
            let mut term = Terminal::new(TestBackend::new(width, 1)).unwrap();
            term.draw(|f| draw_footer(f, f.area(), hint, right))
                .unwrap();
            term.backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect()
        };

        let hint = footer_hint(&FooterState::default());
        let right = status_right_with_mode(
            Some("ses_0123456789"),
            true,
            false,
            false,
            true,
            false,
            Some(42),
            80,
        );
        let row_80 = render_row(80, &hint, &right);
        assert!(
            row_80.contains(&right),
            "missing right status in 80-col footer: {row_80}"
        );
        assert!(
            row_80.contains("Enter send"),
            "expected compacted left hint: {row_80}"
        );

        let right_idle = status_right_with_mode(None, false, false, false, true, false, None, 80);
        let row_idle_80 = render_row(80, &hint, &right_idle);
        assert!(row_idle_80.contains(&right_idle), "{row_idle_80}");
        assert!(
            row_idle_80.contains("Enter send · ? shortcuts · Shift+Tab mode"),
            "{row_idle_80}"
        );

        let row_narrow = render_row(38, &hint, &right_idle);
        assert!(row_narrow.contains(&right_idle), "{row_narrow}");
    }

    #[test]
    fn search_highlight_and_jump_targets_handle_multispan_lines() {
        let user_line = Line::from(vec![Span::raw("›"), Span::raw(" fix Cargo.toml")]);
        let tool_line = Line::from(vec![Span::raw("✔"), Span::raw(" built Cargo")]);
        let seg: &[Line<'static>] = &[user_line.clone(), tool_line.clone()];
        assert_eq!(transcript_jump_targets(&[seg]), vec![0]);

        let diff_line = Line::from(vec![Span::raw("diff "), Span::raw("--git a/x b/x")]);
        assert_eq!(diff_jump_targets(&[diff_line]), vec![0]);

        let (hl, matched) = highlight_line_spans(user_line, "cargo");
        assert!(matched);
        assert_eq!(hl.spans.len(), 4);
        assert_eq!(hl.spans[2].content.as_ref(), "Cargo");

        let cross_span = Line::from(vec![Span::raw("car"), Span::raw("go")]);
        assert_eq!(collect_segment_matches(&[&[cross_span]], "CARGO"), vec![0]);

        let qline = highlight_query_line("Note İ TEST", "test", Style::default());
        assert_eq!(line_flat_text(&qline), "Note İ TEST");

        let (plain, plain_matched) =
            highlight_line_spans(Line::from(Span::raw("unchanged line")), "missing");
        assert!(!plain_matched);
        assert_eq!(plain.spans.len(), 1);
        assert_eq!(plain.spans[0].content.as_ref(), "unchanged line");

        let many: Vec<String> = (0..200).map(|i| format!("row-{i:03} needle")).collect();
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(40, 5)).unwrap();
        term.draw(|f| draw_rows_highlighted(f, f.area(), &many, 100, "needle"))
            .unwrap();
        let screen: String = term
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(screen.contains("row-100"), "{screen}");
        assert!(!screen.contains("row-000"), "{screen}");
    }
}
