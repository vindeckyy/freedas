use std::time::{Duration, Instant};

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
const PERMISSION_KEYS: &str = "a/1 allow · A/2 always · d/3 deny";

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
            "Enter fork · Tab scope · Ctrl+O archived · Ctrl+T preview · Esc close".to_string()
        } else {
            "Enter resume · Tab scope · Ctrl+O archived · Ctrl+T preview · Esc close".to_string()
        }
    } else if s.backtrack {
        "Up/Down select · Enter confirm · Esc cancel".to_string()
    } else if s.help || s.diff_view {
        "Esc close · PgUp/PgDn scroll · Home/End jump".to_string()
    } else if s.shortcuts {
        "Esc close · PgUp/PgDn scroll".to_string()
    } else if s.picker {
        if s.picker_models {
            "Up/Down move · Tab reasoning · Enter apply · Esc close".to_string()
        } else {
            "Up/Down move · type to filter · Enter select · Esc close".to_string()
        }
    } else if s.slash || s.file {
        "Up/Down move · Tab/Enter complete · Esc dismiss".to_string()
    } else if s.transcript_find {
        "Enter jump · Up/Down or Ctrl+N/P step · Esc close".to_string()
    } else if s.search {
        "Type to filter · Ctrl+R/S step · Enter insert · Esc cancel".to_string()
    } else if s.transcript {
        "Esc close · PgUp/PgDn scroll · Home/End jump".to_string()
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
        "auto"
    } else if manual {
        "manual"
    } else {
        "ask"
    }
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

pub(crate) fn draw_footer(f: &mut Frame, area: Rect, hint: &str, right: &str) {
    let right_width = right.chars().count() as u16;
    let hint_width = hint.chars().count() as u16;
    if right_width > 0 && hint_width + right_width + 2 <= area.width {
        let [left, right_area] =
            Layout::horizontal([Constraint::Min(0), Constraint::Length(right_width)]).areas(area);
        f.render_widget(Paragraph::new(hint).style(style::dim()), left);
        f.render_widget(
            Paragraph::new(right)
                .style(style::dim())
                .alignment(Alignment::Right),
            right_area,
        );
    } else {
        f.render_widget(Paragraph::new(hint).style(style::dim()), area);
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

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_composer_with_mode(
    f: &mut Frame,
    area: Rect,
    text: &str,
    placeholder: &str,
    scroll: u16,
    shell_mode: bool,
    image_count: usize,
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
    if shell_mode || collab_plan || image_count > 0 {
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
        if image_count > 0 {
            let label = if image_count == 1 {
                " [1 image attached] ".to_string()
            } else {
                format!(" [{image_count} images attached] ")
            };
            title_spans.push(Span::styled(label, style::accent()));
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
    draw_composer_with_mode(f, area, text, placeholder, scroll, false, 0, false)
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

pub(crate) fn draw_pane(f: &mut Frame, area: Rect, lines: &[Line<'static>], scroll: u16) {
    let height = area.height as usize;
    let offset = lines
        .len()
        .saturating_sub(height)
        .saturating_sub(scroll as usize);
    f.render_widget(Paragraph::new(lines[offset..].to_vec()), area);
}

fn overlay_block(title: &str) -> Block<'_> {
    Block::new()
        .borders(Borders::ALL)
        .title(title)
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

/// Ctrl+R / Ctrl+S history search: the query line sits above matching prompts and preview.
pub(crate) fn draw_search(
    f: &mut Frame,
    area: Rect,
    query: &str,
    lines: &[String],
    selected: usize,
) {
    let block = overlay_block("History search (Ctrl+R/Ctrl+S)");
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
    let shown: String = query
        .chars()
        .rev()
        .take(keep)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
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
            let mut plines = Vec::new();
            for row in wrap(entry, pinner.width.max(1) as usize) {
                plines.push(highlight_query_line(&row, query, Style::default()));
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
            "Type to filter · Up/Down or Ctrl+R/S step · Enter insert · Esc cancel",
            footer_area.width as usize,
        );
        f.render_widget(Paragraph::new(hint).style(style::dim()), footer_area);
    }
}

fn highlight_query_line(line: &str, query: &str, base: Style) -> Line<'static> {
    let q = query.trim();
    if q.is_empty() {
        return Line::styled(line.to_string(), base);
    }
    let lower_line = line.to_lowercase();
    let lower_q = q.to_lowercase();
    if lower_q.is_empty() {
        return Line::styled(line.to_string(), base);
    }
    let hl = style::warning().add_modifier(Modifier::BOLD | Modifier::UNDERLINED);
    let mut spans = Vec::new();
    let mut idx = 0usize;
    while idx < line.len() {
        if let Some(rel) = lower_line[idx..].find(&lower_q) {
            // Byte offsets can differ on case-folding; slice carefully.
            let byte_pos = idx + rel;
            if line.is_char_boundary(byte_pos) && line.is_char_boundary(byte_pos + q.len()) {
                if byte_pos > idx {
                    spans.push(Span::styled(line[idx..byte_pos].to_string(), base));
                }
                spans.push(Span::styled(
                    line[byte_pos..byte_pos + q.len()].to_string(),
                    hl,
                ));
                idx = byte_pos + q.len();
                continue;
            }
        }
        spans.push(Span::styled(line[idx..].to_string(), base));
        break;
    }
    Line::from(spans)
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
    let rows: Vec<Line> = lines[offset..]
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let row_text = l.lines().next().unwrap_or("");
            if offset + i == selected {
                highlight_query_line(row_text, query, style::selected())
            } else {
                highlight_query_line(row_text, query, Style::default())
            }
        })
        .collect();
    f.render_widget(Paragraph::new(rows), area);
}

pub(crate) fn draw_transcript_overlay(
    f: &mut Frame,
    area: Rect,
    lines: &[Line<'static>],
    scroll: u16,
) -> u16 {
    let block = overlay_block("Transcript");
    let inner = block.inner(area);
    f.render_widget(Clear, area);
    f.render_widget(block, area);
    if inner.height == 0 || inner.width == 0 {
        return 0;
    }
    if inner.height >= 2 {
        let [body_area, footer_area] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(inner);
        draw_pane(f, body_area, lines, scroll);
        let hint = truncate(
            "Esc/Ctrl+T close · PgUp/PgDn scroll · Home/End jump",
            footer_area.width as usize,
        );
        f.render_widget(Paragraph::new(hint).style(style::dim()), footer_area);
        (lines.len().min(u16::MAX as usize) as u16).saturating_sub(body_area.height)
    } else {
        draw_pane(f, inner, lines, scroll);
        (lines.len().min(u16::MAX as usize) as u16).saturating_sub(inner.height)
    }
}

/// Scrollable colored diff viewer for `/diff`. Wraps long lines and adds syntax emphasis.
/// Returns the max scroll offset.
pub(crate) fn draw_diff_overlay(f: &mut Frame, area: Rect, lines: &[String], scroll: u16) -> u16 {
    let block = overlay_block("Git diff");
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
    let width = body_area.width.max(1) as usize;
    let styled = crate::diff_render::render_diff(lines, width);
    let max = (styled.len().min(u16::MAX as usize) as u16).saturating_sub(body_area.height);
    f.render_widget(
        Paragraph::new(styled).scroll((scroll.min(max), 0)),
        body_area,
    );
    if let Some(footer) = footer_area {
        let hint = truncate(
            "Esc/q close · Up/Down/j/k/PgUp/PgDn scroll · g/G jump",
            footer.width as usize,
        );
        f.render_widget(Paragraph::new(hint).style(style::dim()), footer);
    }
    max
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
    let shown: String = query
        .chars()
        .rev()
        .take(keep)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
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
        let hint = truncate(
            "Enter jump · Up/Down or Ctrl+N/P step · Esc close",
            footer_area.width as usize,
        );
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
            "1 = allow once · 2 = always · 3 = deny · Esc = deny",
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
        let hint = truncate(
            "Esc/?/q close · Up/Down/PgUp/PgDn scroll · Home/End jump",
            footer.width as usize,
        );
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
        "Type to filter · Enter select · Esc clear".to_string()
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

/// Centered Esc-Esc backtrack modal letting the user recall the last prompt
/// or undo the previous turn and edit it.
pub(crate) fn draw_backtrack(
    f: &mut Frame,
    area: Rect,
    can_undo: bool,
    preview: &str,
    selected: usize,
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
        .title(" Backtrack (Esc Esc) ");
    let inner = block.inner(rect);
    f.render_widget(block, rect);

    let snippet = wrap(preview, inner.width.max(1) as usize)
        .into_iter()
        .next()
        .unwrap_or_default();
    let mut lines = vec![
        Line::styled(format!("Last prompt: {snippet}"), style::dim()),
        Line::raw(""),
    ];
    let opts = if can_undo {
        vec![
            ("r", "Recall last prompt into composer"),
            ("u", "Undo last turn and recall prompt"),
        ]
    } else {
        vec![("r", "Recall last prompt into composer")]
    };
    for (idx, (key, desc)) in opts.iter().enumerate() {
        let marker = if idx == selected.min(opts.len().saturating_sub(1)) {
            ">"
        } else {
            " "
        };
        let row_style = if idx == selected.min(opts.len().saturating_sub(1)) {
            style::selected()
        } else {
            Style::default()
        };
        lines.push(Line::styled(format!("{marker} [{key}] {desc}"), row_style));
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled(
        "Enter confirm · r recall · u undo+recall · Esc cancel",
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
            "…456789 · auto · sandbox on · relay off"
        );
        assert_eq!(
            status_right(None, false, true, false, true, None, 80),
            "new · manual · sandbox off · relay on"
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

        assert_eq!(permission_mode_label(false, false), "ask");
        assert_eq!(permission_mode_label(true, false), "auto");
        assert_eq!(permission_mode_label(false, true), "manual");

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
        assert!(!find_hint.contains("n/N"), "{find_hint}");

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
        assert!(inactive_cfg.contains("1/59"), "{inactive_cfg}");

        panel.query = "quality_floor".to_string();
        panel.select(0);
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
}
