//! Markdown rendering for assistant text.
//!
//! Supports headings, fenced code blocks (wrapped with gutter, language label,
//! and light keyword coloring), GFM tables (alignment, balanced widths, wrapped
//! cells, and key/value fallback on narrow panes), task checkboxes, ordered and
//! nested lists with hanging indents, blockquotes, horizontal rules, inline
//! code, bold, italic, strikethrough, links, and autolinks.

use std::borrow::Cow;

use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::style;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lang {
    Rust,
    Python,
    Js,
    Ts,
    Go,
    Sh,
    Json,
}

#[derive(Clone, Copy)]
pub(crate) struct CodePalette {
    pub normal: Style,
    pub keyword: Style,
    pub comment: Style,
    pub string: Style,
    pub number: Style,
    pub json_key: Style,
}

pub(crate) fn detect_lang(tag: &str) -> Option<Lang> {
    let t = tag.trim();
    if crate::eq_any_ascii_ci(t, &["rust", "rs"]) {
        Some(Lang::Rust)
    } else if crate::eq_any_ascii_ci(t, &["python", "py", "pyi"]) {
        Some(Lang::Python)
    } else if crate::eq_any_ascii_ci(t, &["js", "javascript", "jsx", "mjs", "cjs"]) {
        Some(Lang::Js)
    } else if crate::eq_any_ascii_ci(t, &["ts", "typescript", "tsx", "mts", "cts"]) {
        Some(Lang::Ts)
    } else if crate::eq_any_ascii_ci(t, &["go", "golang"]) {
        Some(Lang::Go)
    } else if crate::eq_any_ascii_ci(t, &["sh", "bash", "zsh", "shell", "fish"]) {
        Some(Lang::Sh)
    } else if crate::eq_any_ascii_ci(t, &["json", "jsonc", "jsonl"]) {
        Some(Lang::Json)
    } else {
        None
    }
}

fn fence_palette() -> CodePalette {
    CodePalette {
        normal: Style::default(),
        keyword: style::accent(),
        comment: style::dim(),
        string: style::success(),
        number: style::warning(),
        json_key: style::accent(),
    }
}

pub(crate) fn render(text: &str, width: usize) -> Vec<Line<'static>> {
    let width = width.max(1);
    let mut out = Vec::new();
    let mut fence: Option<FenceState> = None;
    let mut last_blank = true;
    render_with_state(text, width, &mut fence, &mut last_blank, &mut out);
    out
}

/// Incremental markdown renderer for the in-flight streaming response buffer.
/// Commits finalized lines (outside tables) and open-fence lines once
/// newline-terminated so subsequent deltas only parse the trailing suffix.
#[derive(Default)]
pub(crate) struct StreamingCache {
    width: usize,
    theme: &'static str,
    committed_bytes: usize,
    committed_source: String,
    last_live: String,
    fence: Option<FenceState>,
    last_blank: bool,
    pub(crate) committed_lines: Vec<Line<'static>>,
    pub(crate) tail_lines: Vec<Line<'static>>,
    #[cfg(test)]
    pub(crate) tail_renders: usize,
}

impl StreamingCache {
    pub(crate) fn clear(&mut self) {
        self.committed_bytes = 0;
        self.committed_source.clear();
        self.last_live.clear();
        self.fence = None;
        self.last_blank = true;
        self.committed_lines.clear();
        self.tail_lines.clear();
    }

    pub(crate) fn update(&mut self, live: &str, width: usize, theme: &'static str) {
        let width = width.max(1);
        if live.is_empty() {
            self.clear();
            return;
        }
        if self.width == width && self.theme == theme && self.last_live == live {
            return;
        }
        if self.width != width
            || self.theme != theme
            || self.committed_bytes > live.len()
            || !live.is_char_boundary(self.committed_bytes)
            || &live.as_bytes()[..self.committed_bytes] != self.committed_source.as_bytes()
        {
            self.clear();
            self.width = width;
            self.theme = theme;
        }

        let uncommitted = &live[self.committed_bytes..];
        if let Some(last_nl) = uncommitted.rfind('\n') {
            let complete_slice = &uncommitted[..last_nl];
            let mut newly_committed = 0usize;
            if !complete_slice.contains('|') {
                // Fast path: without pipes no table lookahead is needed, so skip `Vec<&str>`.
                for raw_line in complete_slice.split('\n') {
                    let line = raw_line.trim_end();
                    if !step_fenced_line(
                        line,
                        width,
                        &mut self.fence,
                        &mut self.last_blank,
                        &mut self.committed_lines,
                    ) {
                        render_single_non_table_line(
                            line,
                            width,
                            &mut self.fence,
                            &mut self.last_blank,
                            &mut self.committed_lines,
                        );
                    }
                    newly_committed += raw_line.len() + 1;
                }
            } else {
                let complete_lines: Vec<&str> = complete_slice.split('\n').collect();
                let mut i = 0usize;
                while i < complete_lines.len() {
                    let raw_line = complete_lines[i];
                    let line = raw_line.trim_end();
                    if step_fenced_line(
                        line,
                        width,
                        &mut self.fence,
                        &mut self.last_blank,
                        &mut self.committed_lines,
                    ) {
                        newly_committed += raw_line.len() + 1;
                        i += 1;
                        continue;
                    }

                    let trimmed = line.trim_start();
                    if trimmed.contains('|')
                        && !trimmed.is_empty()
                        && open_fence(trimmed).is_none()
                        && !is_horizontal_rule(trimmed)
                    {
                        if i + 1 >= complete_lines.len() {
                            break;
                        }
                        if let Some((headers, aligns, next_i)) = try_parse_table(&complete_lines, i)
                        {
                            if next_i >= complete_lines.len() {
                                break;
                            }
                            let body: Vec<Vec<String>> = complete_lines[i + 2..next_i]
                                .iter()
                                .map(|r| pad_row(split_table_row(r.trim_end()), headers.len()))
                                .collect();
                            self.committed_lines
                                .extend(render_table(&headers, &aligns, &body, width));
                            self.last_blank = line_is_blank(self.committed_lines.last());
                            for consumed in &complete_lines[i..next_i] {
                                newly_committed += consumed.len() + 1;
                            }
                            i = next_i;
                            continue;
                        }
                    }

                    render_single_non_table_line(
                        line,
                        width,
                        &mut self.fence,
                        &mut self.last_blank,
                        &mut self.committed_lines,
                    );
                    newly_committed += raw_line.len() + 1;
                    i += 1;
                }
            }
            if newly_committed > 0 {
                let end = self.committed_bytes + newly_committed;
                self.committed_source
                    .push_str(&live[self.committed_bytes..end]);
                self.committed_bytes = end;
            }
        }

        let tail_str = &live[self.committed_bytes..];
        let mut tail_fence = self.fence.clone();
        let mut tail_last_blank = self.last_blank;
        self.tail_lines.clear();
        render_with_state(
            tail_str,
            width,
            &mut tail_fence,
            &mut tail_last_blank,
            &mut self.tail_lines,
        );
        #[cfg(test)]
        {
            self.tail_renders += 1;
        }
        self.last_live.clear();
        self.last_live.push_str(live);
    }

    #[cfg(test)]
    pub(crate) fn committed_bytes(&self) -> usize {
        self.committed_bytes
    }
}

fn line_is_blank(last: Option<&Line<'static>>) -> bool {
    last.map(|l| l.spans.iter().all(|s| s.content.is_empty()))
        .unwrap_or(true)
}

fn render_single_non_table_line(
    line: &str,
    width: usize,
    fence: &mut Option<FenceState>,
    last_blank: &mut bool,
    out: &mut Vec<Line<'static>>,
) {
    let trimmed = line.trim_start();
    if let Some(opened) = open_fence(trimmed) {
        if !opened.label.is_empty() {
            let header = vec![
                Span::styled("╭─ ", style::dim()),
                Span::styled(opened.label.clone(), style::accent()),
            ];
            out.extend(wrap_spans(header, width));
            *last_blank = line_is_blank(out.last());
        }
        *fence = Some(opened);
        return;
    }

    if trimmed.is_empty() {
        if !*last_blank {
            out.push(Line::raw(""));
            *last_blank = true;
        }
        return;
    }

    if is_horizontal_rule(trimmed) {
        out.push(Line::styled("─".repeat(width), style::dim()));
        *last_blank = false;
        return;
    }

    if let Some(rest) = heading(trimmed) {
        out.extend(wrap_spans(inline_styled(rest, style::bold(), 0), width));
        *last_blank = line_is_blank(out.last());
        return;
    }

    if let Some((depth, rest)) = parse_blockquote(trimmed) {
        render_blockquote(out, depth, rest, width);
        *last_blank = line_is_blank(out.last());
        return;
    }

    if let Some(item) = parse_list_item(line) {
        render_list_item(out, item, width);
        *last_blank = line_is_blank(out.last());
        return;
    }

    out.extend(wrap_spans(inline(trimmed), width));
    *last_blank = line_is_blank(out.last());
}

fn step_fenced_line(
    line: &str,
    width: usize,
    fence: &mut Option<FenceState>,
    last_blank: &mut bool,
    out: &mut Vec<Line<'static>>,
) -> bool {
    let Some(state) = fence.as_mut() else {
        return false;
    };
    if is_closing_fence(line.trim_start(), state.marker, state.len) {
        if !state.label.is_empty() {
            let tail = if width >= 2 { "╰─" } else { "╰" };
            out.push(Line::styled(tail, style::dim()));
            *last_blank = false;
        }
        *fence = None;
    } else {
        render_code_line(out, line, state, width);
        *last_blank = line_is_blank(out.last());
    }
    true
}

fn render_with_state(
    text: &str,
    width: usize,
    fence: &mut Option<FenceState>,
    last_blank: &mut bool,
    out: &mut Vec<Line<'static>>,
) {
    if !text.contains('\n') {
        // Streaming tail updates arrive token-by-token on a single incomplete line
        // and can never open a multi-line table, so avoid collecting into `Vec<&str>`.
        let line = text.trim_end();
        if !step_fenced_line(line, width, fence, last_blank, out) {
            render_single_non_table_line(line, width, fence, last_blank, out);
        }
        return;
    }

    let raw_lines: Vec<&str> = text.split('\n').collect();
    let mut i = 0usize;

    while i < raw_lines.len() {
        let line = raw_lines[i].trim_end();
        if step_fenced_line(line, width, fence, last_blank, out) {
            i += 1;
            continue;
        }

        let trimmed = line.trim_start();
        if open_fence(trimmed).is_none()
            && !trimmed.is_empty()
            && !is_horizontal_rule(trimmed)
            && i + 1 < raw_lines.len()
            && let Some((headers, aligns, next_i)) = try_parse_table(&raw_lines, i)
        {
            let body: Vec<Vec<String>> = raw_lines[i + 2..next_i]
                .iter()
                .map(|r| pad_row(split_table_row(r.trim_end()), headers.len()))
                .collect();
            out.extend(render_table(&headers, &aligns, &body, width));
            *last_blank = line_is_blank(out.last());
            i = next_i;
            continue;
        }

        render_single_non_table_line(line, width, fence, last_blank, out);
        i += 1;
    }
}

#[derive(Clone)]
struct FenceState {
    marker: char,
    len: usize,
    label: String,
    lang: Option<Lang>,
    in_block_comment: bool,
}

fn open_fence(trimmed: &str) -> Option<FenceState> {
    let first = trimmed.chars().next()?;
    if first != '`' && first != '~' {
        return None;
    }
    let len = trimmed.chars().take_while(|&c| c == first).count();
    if len < 3 {
        return None;
    }
    let info = trimmed[len..].trim();
    if first == '`' && info.contains('`') {
        return None;
    }
    let label = info
        .split(|c: char| c.is_whitespace() || c == ',')
        .next()
        .unwrap_or("")
        .to_string();
    let lang = detect_lang(&label);
    Some(FenceState {
        marker: first,
        len,
        label,
        lang,
        in_block_comment: false,
    })
}

fn is_closing_fence(trimmed: &str, marker: char, min_len: usize) -> bool {
    let len = trimmed.chars().take_while(|&c| c == marker).count();
    len >= min_len && trimmed[len..].trim().is_empty()
}

fn render_code_line(
    out: &mut Vec<Line<'static>>,
    raw_line: &str,
    state: &mut FenceState,
    width: usize,
) {
    let expanded = expand_tabs(raw_line);
    let line = expanded.as_ref();
    let (gutter_str, gutter_spans) = if width >= 3 {
        ("│ ", vec![Span::styled("│ ", style::dim())])
    } else if width == 2 {
        ("│", vec![Span::styled("│", style::dim())])
    } else {
        ("", Vec::new())
    };

    if state.label.is_empty() && state.lang.is_none() {
        let body_width = width
            .saturating_sub(UnicodeWidthStr::width(gutter_str))
            .max(1);
        for row in wrap_plain(line, body_width) {
            out.push(Line::styled(format!("{gutter_str}{row}"), style::dim()));
        }
        return;
    }

    let spans = match state.lang {
        Some(lang) => highlight_line(line, lang, &mut state.in_block_comment, fence_palette()),
        None => vec![Span::raw(line.to_string())],
    };
    out.extend(wrap_spans_prefixed(
        spans,
        width,
        gutter_spans.clone(),
        gutter_spans,
    ));
}

fn wrap_plain(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    if text.is_empty() {
        return vec![String::new()];
    }
    if text.len() <= width && text.is_ascii() {
        return vec![text.to_owned()];
    }
    let mut rows = Vec::new();
    let mut row = String::new();
    let mut used = 0usize;
    for ch in text.chars() {
        let w = ch.width().unwrap_or(1).max(1);
        if used + w > width && !row.is_empty() {
            rows.push(std::mem::take(&mut row));
            used = 0;
        }
        row.push(ch);
        used += w;
    }
    rows.push(row);
    rows
}

fn expand_tabs(s: &str) -> Cow<'_, str> {
    if !s.contains('\t') {
        return Cow::Borrowed(s);
    }
    Cow::Owned(s.replace('\t', "    "))
}

fn is_horizontal_rule(trimmed: &str) -> bool {
    let mut kind: Option<char> = None;
    let mut count = 0usize;
    for ch in trimmed.chars() {
        if ch == ' ' || ch == '\t' {
            continue;
        }
        if ch != '-' && ch != '*' && ch != '_' {
            return false;
        }
        match kind {
            None => kind = Some(ch),
            Some(k) if k != ch => return false,
            _ => {}
        }
        count += 1;
    }
    count >= 3
}

fn heading(line: &str) -> Option<&str> {
    let hashes = line.chars().take_while(|&c| c == '#').count();
    if (1..=6).contains(&hashes) && line.chars().nth(hashes) == Some(' ') {
        Some(line[hashes..].trim_start())
    } else {
        None
    }
}

fn parse_blockquote(trimmed: &str) -> Option<(usize, &str)> {
    let mut rest = trimmed;
    let mut depth = 0usize;
    loop {
        if let Some(after) = rest.strip_prefix("> ") {
            depth += 1;
            rest = after;
        } else if rest == ">" {
            depth += 1;
            rest = "";
            break;
        } else {
            break;
        }
    }
    (depth > 0).then_some((depth, rest))
}

fn render_blockquote(out: &mut Vec<Line<'static>>, depth: usize, rest: &str, width: usize) {
    let bar = "│ ".repeat(depth);
    let prefix = if UnicodeWidthStr::width(bar.as_str()) < width {
        vec![Span::styled(bar, style::dim())]
    } else if width >= 2 {
        vec![Span::styled("│ ", style::dim())]
    } else {
        Vec::new()
    };
    let spans = inline_styled(rest, style::dim(), 0);
    out.extend(wrap_spans_prefixed(spans, width, prefix.clone(), prefix));
}

#[derive(Clone, Copy)]
enum TaskState {
    None,
    Unchecked,
    Checked,
}

enum ListMarker<'a> {
    Bullet,
    Ordered(&'a str),
}

struct ListItem<'a> {
    indent: usize,
    marker: ListMarker<'a>,
    task: TaskState,
    body: &'a str,
}

fn parse_list_item(line: &str) -> Option<ListItem<'_>> {
    let mut indent = 0usize;
    let mut byte_idx = 0usize;
    for (idx, ch) in line.char_indices() {
        match ch {
            ' ' => indent += 1,
            '\t' => indent += 2,
            _ => {
                byte_idx = idx;
                break;
            }
        }
        byte_idx = idx + ch.len_utf8();
    }
    let trimmed = &line[byte_idx..];

    if let Some(after) = trimmed
        .strip_prefix("- ")
        .or_else(|| trimmed.strip_prefix("* "))
        .or_else(|| trimmed.strip_prefix("+ "))
    {
        let (task, body) = parse_task_prefix(after);
        return Some(ListItem {
            indent,
            marker: ListMarker::Bullet,
            task,
            body,
        });
    }

    let digits = trimmed.bytes().take_while(|b| b.is_ascii_digit()).count();
    if (1..=9).contains(&digits) {
        let rest = &trimmed[digits..];
        if let Some(after) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
            let (task, body) = parse_task_prefix(after);
            return Some(ListItem {
                indent,
                marker: ListMarker::Ordered(&trimmed[..digits]),
                task,
                body,
            });
        }
    }

    None
}

fn parse_task_prefix(after: &str) -> (TaskState, &str) {
    if let Some(rest) = after.strip_prefix("[ ] ") {
        (TaskState::Unchecked, rest)
    } else if after == "[ ]" {
        (TaskState::Unchecked, "")
    } else if let Some(rest) = after
        .strip_prefix("[x] ")
        .or_else(|| after.strip_prefix("[X] "))
    {
        (TaskState::Checked, rest)
    } else if after == "[x]" || after == "[X]" {
        (TaskState::Checked, "")
    } else {
        (TaskState::None, after)
    }
}

fn render_list_item(out: &mut Vec<Line<'static>>, item: ListItem<'_>, width: usize) {
    let mut marker_spans = Vec::new();
    match (item.marker, item.task) {
        (ListMarker::Bullet, TaskState::None) => {
            marker_spans.push(Span::styled("• ", style::dim()));
        }
        (ListMarker::Bullet, TaskState::Unchecked) => {
            marker_spans.push(Span::styled("☐ ", style::dim()));
        }
        (ListMarker::Bullet, TaskState::Checked) => {
            marker_spans.push(Span::styled("☑ ", style::success()));
        }
        (ListMarker::Ordered(num), TaskState::None) => {
            marker_spans.push(Span::styled(format!("{num}. "), style::dim()));
        }
        (ListMarker::Ordered(num), TaskState::Unchecked) => {
            marker_spans.push(Span::styled(format!("{num}. "), style::dim()));
            marker_spans.push(Span::styled("☐ ", style::dim()));
        }
        (ListMarker::Ordered(num), TaskState::Checked) => {
            marker_spans.push(Span::styled(format!("{num}. "), style::dim()));
            marker_spans.push(Span::styled("☑ ", style::success()));
        }
    }

    let marker_w = spans_width(&marker_spans);
    let max_indent = width.saturating_sub(marker_w + 1);
    let indent_w = item.indent.min(max_indent);

    let mut first_prefix = Vec::new();
    if indent_w > 0 {
        first_prefix.push(Span::raw(" ".repeat(indent_w)));
    }
    first_prefix.extend(marker_spans);

    let prefix_w = spans_width(&first_prefix);
    let body_spans = inline(item.body);
    if prefix_w >= width {
        out.extend(wrap_spans(body_spans, width));
        return;
    }
    let cont_prefix = vec![Span::raw(" ".repeat(prefix_w))];
    out.extend(wrap_spans_prefixed(
        body_spans,
        width,
        first_prefix,
        cont_prefix,
    ));
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ColAlign {
    Left,
    Center,
    Right,
}

fn try_parse_table(lines: &[&str], start: usize) -> Option<(Vec<String>, Vec<ColAlign>, usize)> {
    let header_line = lines[start].trim_end();
    let sep_line = lines[start + 1].trim_end();
    if !header_line.contains('|') || !sep_line.contains('|') {
        return None;
    }
    let aligns = parse_table_separator(sep_line)?;
    let headers = split_table_row(header_line);
    if headers.is_empty() || headers.len() != aligns.len() {
        return None;
    }
    let mut end = start + 2;
    while end < lines.len() {
        let row = lines[end].trim_end();
        let trimmed = row.trim_start();
        if trimmed.is_empty()
            || !row.contains('|')
            || open_fence(trimmed).is_some()
            || is_horizontal_rule(trimmed)
            || heading(trimmed).is_some()
            || parse_blockquote(trimmed).is_some()
            || parse_list_item(row).is_some()
        {
            break;
        }
        end += 1;
    }
    Some((headers, aligns, end))
}

fn parse_table_separator(line: &str) -> Option<Vec<ColAlign>> {
    if !line.contains('|') {
        return None;
    }
    let cells = split_table_row(line);
    if cells.is_empty() {
        return None;
    }
    let mut aligns = Vec::with_capacity(cells.len());
    for cell in cells {
        let s = cell.trim();
        if s.is_empty() {
            return None;
        }
        let left = s.starts_with(':');
        let right = s.ends_with(':');
        let core = s
            .strip_prefix(':')
            .unwrap_or(s)
            .strip_suffix(':')
            .unwrap_or(s.strip_prefix(':').unwrap_or(s));
        if core.is_empty() || !core.bytes().all(|b| b == b'-') {
            return None;
        }
        let align = match (left, right) {
            (true, true) => ColAlign::Center,
            (false, true) => ColAlign::Right,
            _ => ColAlign::Left,
        };
        aligns.push(align);
    }
    Some(aligns)
}

fn split_table_row(line: &str) -> Vec<String> {
    let mut s = line.trim();
    if let Some(rest) = s.strip_prefix('|') {
        s = rest;
    }
    if s.ends_with('|') && !is_escaped_at_end(s) {
        s = &s[..s.len() - 1];
    }

    let mut cells = Vec::new();
    let mut current = String::new();
    let mut chars = s.chars().peekable();
    let mut in_code = false;

    while let Some(ch) = chars.next() {
        if ch == '\\' && !in_code && chars.peek() == Some(&'|') {
            chars.next();
            current.push('|');
            continue;
        }
        if ch == '`' {
            in_code = !in_code;
            current.push(ch);
            continue;
        }
        if ch == '|' && !in_code {
            cells.push(current.trim().to_string());
            current.clear();
            continue;
        }
        current.push(ch);
    }
    cells.push(current.trim().to_string());
    cells
}

fn is_escaped_at_end(s: &str) -> bool {
    let before = &s[..s.len() - 1];
    let backslashes = before.chars().rev().take_while(|&c| c == '\\').count();
    backslashes % 2 == 1
}

fn pad_row(mut row: Vec<String>, ncols: usize) -> Vec<String> {
    row.truncate(ncols);
    while row.len() < ncols {
        row.push(String::new());
    }
    row
}

fn render_table(
    headers: &[String],
    aligns: &[ColAlign],
    body: &[Vec<String>],
    width: usize,
) -> Vec<Line<'static>> {
    let ncols = headers.len();
    let header_spans: Vec<Vec<Span<'static>>> = headers
        .iter()
        .map(|h| inline_styled(h, style::bold(), 0))
        .collect();
    let body_spans: Vec<Vec<Vec<Span<'static>>>> = body
        .iter()
        .map(|row| row.iter().map(|cell| inline(cell)).collect())
        .collect();

    let mut natural = vec![1usize; ncols];
    for (c, spans) in header_spans.iter().enumerate() {
        natural[c] = natural[c].max(spans_width(spans));
    }
    for row in &body_spans {
        for (c, spans) in row.iter().enumerate() {
            natural[c] = natural[c].max(spans_width(spans));
        }
    }

    let sep_overhead = 3 * ncols.saturating_sub(1);
    let avail = width.saturating_sub(sep_overhead);
    let floors: Vec<usize> = natural.iter().map(|&n| n.clamp(1, 3)).collect();
    let min_total: usize = floors.iter().sum();

    if avail < ncols || avail < min_total {
        return render_table_key_value(headers, body, width);
    }

    let mut col_widths = natural.clone();
    let mut total: usize = col_widths.iter().sum();
    while total > avail {
        let mut widest_idx = None;
        let mut widest_w = 0usize;
        for c in 0..ncols {
            if col_widths[c] > floors[c] && col_widths[c] > widest_w {
                widest_w = col_widths[c];
                widest_idx = Some(c);
            }
        }
        let Some(idx) = widest_idx else {
            break;
        };
        col_widths[idx] -= 1;
        total -= 1;
    }

    let squeezed_too_far = col_widths
        .iter()
        .zip(natural.iter())
        .any(|(&w, &nat)| nat >= 6 && w < 5);
    if squeezed_too_far || (ncols > 1 && avail / ncols < 4 && natural.iter().any(|&nat| nat >= 6)) {
        return render_table_key_value(headers, body, width);
    }

    let mut out = Vec::new();
    emit_table_row(&mut out, &header_spans, &col_widths, aligns);

    let mut sep_spans = Vec::with_capacity(ncols * 2);
    for (c, &col_w) in col_widths.iter().enumerate() {
        if c > 0 {
            sep_spans.push(Span::styled("─┼─", style::dim()));
        }
        sep_spans.push(Span::styled("─".repeat(col_w), style::dim()));
    }
    out.push(Line::from(sep_spans));

    for row in &body_spans {
        emit_table_row(&mut out, row, &col_widths, aligns);
    }
    out
}

fn emit_table_row(
    out: &mut Vec<Line<'static>>,
    cells: &[Vec<Span<'static>>],
    col_widths: &[usize],
    aligns: &[ColAlign],
) {
    let ncols = col_widths.len();
    let wrapped: Vec<Vec<Vec<Span<'static>>>> = cells
        .iter()
        .enumerate()
        .map(|(c, spans)| wrap_cell_spans(spans, col_widths[c]))
        .collect();
    let row_height = wrapped.iter().map(Vec::len).max().unwrap_or(1).max(1);

    for line_idx in 0..row_height {
        let mut line_spans = Vec::new();
        for c in 0..ncols {
            if c > 0 {
                line_spans.push(Span::styled(" │ ", style::dim()));
            }
            let col_w = col_widths[c];
            let cell_line = wrapped[c].get(line_idx);
            let cell_w = cell_line.map_or(0, |s| spans_width(s));
            let gap = col_w.saturating_sub(cell_w);
            let (left_pad, right_pad) = match aligns[c] {
                ColAlign::Left => (0, gap),
                ColAlign::Right => (gap, 0),
                ColAlign::Center => (gap / 2, gap - gap / 2),
            };
            if left_pad > 0 {
                line_spans.push(Span::raw(" ".repeat(left_pad)));
            }
            if let Some(spans) = cell_line {
                line_spans.extend(spans.iter().cloned());
            }
            if right_pad > 0 && c + 1 < ncols {
                line_spans.push(Span::raw(" ".repeat(right_pad)));
            }
        }
        out.push(Line::from(line_spans));
    }
}

fn wrap_cell_spans(spans: &[Span<'static>], width: usize) -> Vec<Vec<Span<'static>>> {
    let width = width.max(1);
    let mut rows: Vec<Vec<Span<'static>>> = vec![Vec::new()];
    let mut used = 0usize;
    for span in spans {
        let style = span.style;
        let mut buf = String::new();
        for ch in span.content.chars() {
            let w = ch.width().unwrap_or(1).max(1);
            if used + w > width && (!buf.is_empty() || !rows.last().expect("row").is_empty()) {
                if !buf.is_empty() {
                    rows.last_mut()
                        .expect("row")
                        .push(Span::styled(std::mem::take(&mut buf), style));
                }
                rows.push(Vec::new());
                used = 0;
                if ch == ' ' {
                    continue;
                }
            }
            buf.push(ch);
            used += w;
        }
        if !buf.is_empty() {
            rows.last_mut().expect("row").push(Span::styled(buf, style));
        }
    }
    rows
}

fn render_table_key_value(
    headers: &[String],
    body: &[Vec<String>],
    width: usize,
) -> Vec<Line<'static>> {
    let mut out = Vec::new();
    if body.is_empty() {
        let joined = headers.join(" · ");
        out.extend(wrap_spans(inline_styled(&joined, style::bold(), 0), width));
        return out;
    }

    let rule = "─".repeat(width.min(16));
    let cont = if width > 4 {
        vec![Span::raw("  ")]
    } else {
        Vec::new()
    };

    for (row_idx, row) in body.iter().enumerate() {
        if row_idx > 0 {
            out.push(Line::styled(rule.clone(), style::dim()));
        }
        for (c, val) in row.iter().enumerate() {
            let key = headers.get(c).map(String::as_str).unwrap_or("");
            let mut spans = Vec::new();
            if !key.is_empty() {
                spans.push(Span::styled(format!("{key}: "), style::bold()));
            }
            spans.extend(inline(val));
            out.extend(wrap_spans_prefixed(spans, width, Vec::new(), cont.clone()));
        }
    }
    out
}

/// Split a line into styled spans for inline markdown constructs; unmatched
/// markers stay literal text.
fn inline(text: &str) -> Vec<Span<'static>> {
    inline_styled(text, Style::default(), 0)
}

fn inline_styled(text: &str, base: Style, depth: u8) -> Vec<Span<'static>> {
    if text.is_empty() {
        return vec![Span::styled(String::new(), base)];
    }
    if depth >= 4 {
        return vec![Span::styled(text.to_string(), base)];
    }

    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut plain = String::new();
    let mut idx = 0usize;

    // Remember delimiters whose closing pair was searched and absent for the
    // remainder of `text`, guaranteeing linear worst-case scanning.
    let mut dead_code = false;
    let mut dead_bold_italic_star = false;
    let mut dead_bold_italic_under = false;
    let mut dead_bold_star = false;
    let mut dead_bold_under = false;
    let mut dead_italic_star = false;
    let mut dead_italic_under = false;
    let mut dead_strike = false;
    let mut dead_link = false;
    let mut dead_autolink = false;

    while idx < text.len() {
        let rest = &text[idx..];
        let b = rest.as_bytes()[0];

        if b == b'\\' && rest.len() > 1 {
            let next = rest[1..].chars().next().expect("non-empty");
            if is_escapable_punct(next) {
                plain.push(next);
                idx += 1 + next.len_utf8();
                continue;
            }
        }

        if b == b'`'
            && !dead_code
            && let Some((inner, consumed)) = parse_code_span(rest)
        {
            flush_plain(&mut spans, &mut plain, base);
            spans.push(Span::styled(
                inner.to_string(),
                combine_fg(base, style::accent()),
            ));
            idx += consumed;
            continue;
        } else if b == b'`' && !dead_code {
            // Only mark dead if single backtick failed to close.
            if rest.bytes().take_while(|&x| x == b'`').count() == 1 {
                dead_code = true;
            }
        }

        if b == b'<'
            && !dead_autolink
            && let Some((url, consumed)) = parse_autolink(rest)
        {
            flush_plain(&mut spans, &mut plain, base);
            spans.push(Span::styled(url.to_string(), link_style(base)));
            idx += consumed;
            continue;
        } else if b == b'<' && !dead_autolink && !rest[1..].contains('>') {
            dead_autolink = true;
        }

        if b == b'['
            && !dead_link
            && let Some((label, url, consumed)) = parse_link(rest)
        {
            flush_plain(&mut spans, &mut plain, base);
            let lstyle = link_style(base);
            if label.is_empty() {
                spans.push(Span::styled(url.to_string(), lstyle));
            } else {
                spans.extend(inline_styled(label, lstyle, depth + 1));
                if label.trim() != url && !url.is_empty() {
                    spans.push(Span::styled(
                        format!(" ({url})"),
                        base.add_modifier(Modifier::DIM),
                    ));
                }
            }
            idx += consumed;
            continue;
        } else if b == b'[' && !dead_link && !rest[1..].contains("](") {
            dead_link = true;
        }

        if b == b'~' && rest.starts_with("~~") && !dead_strike {
            if let Some((inner, consumed)) = parse_double_delim(rest, b'~', false, text, idx) {
                flush_plain(&mut spans, &mut plain, base);
                let strike_style = base.add_modifier(Modifier::CROSSED_OUT | Modifier::DIM);
                spans.extend(inline_styled(inner, strike_style, depth + 1));
                idx += consumed;
                continue;
            } else if !rest[2..].contains("~~") {
                dead_strike = true;
            }
        }

        if b == b'*' {
            let run = rest.bytes().take_while(|&x| x == b'*').count();
            if run == 3
                && !dead_bold_italic_star
                && let Some((inner, consumed)) = parse_triple_delim(rest, b'*', false, text, idx)
            {
                flush_plain(&mut spans, &mut plain, base);
                let bi_style = base.add_modifier(Modifier::BOLD | Modifier::ITALIC);
                spans.extend(inline_styled(inner, bi_style, depth + 1));
                idx += consumed;
                continue;
            }
            if run == 3 && !rest[3..].contains("***") {
                dead_bold_italic_star = true;
            }

            if run >= 2
                && !dead_bold_star
                && let Some((inner, consumed)) = parse_double_delim(rest, b'*', false, text, idx)
            {
                flush_plain(&mut spans, &mut plain, base);
                let bold_style = base.add_modifier(Modifier::BOLD);
                spans.extend(inline_styled(inner, bold_style, depth + 1));
                idx += consumed;
                continue;
            } else if run >= 2 && !rest[2..].contains("**") {
                dead_bold_star = true;
            }

            if run == 1 && !dead_italic_star {
                if let Some((inner, consumed)) = parse_single_delim(rest, b'*', false, text, idx) {
                    flush_plain(&mut spans, &mut plain, base);
                    let italic_style = base.add_modifier(Modifier::ITALIC);
                    spans.extend(inline_styled(inner, italic_style, depth + 1));
                    idx += consumed;
                    continue;
                } else if !rest[1..].contains('*') {
                    dead_italic_star = true;
                }
            }
        }

        if b == b'_' {
            let run = rest.bytes().take_while(|&x| x == b'_').count();
            if run == 3
                && !dead_bold_italic_under
                && let Some((inner, consumed)) = parse_triple_delim(rest, b'_', true, text, idx)
            {
                flush_plain(&mut spans, &mut plain, base);
                let bi_style = base.add_modifier(Modifier::BOLD | Modifier::ITALIC);
                spans.extend(inline_styled(inner, bi_style, depth + 1));
                idx += consumed;
                continue;
            }
            if run == 3 && !rest[3..].contains("___") {
                dead_bold_italic_under = true;
            }

            if run >= 2
                && !dead_bold_under
                && let Some((inner, consumed)) = parse_double_delim(rest, b'_', true, text, idx)
            {
                flush_plain(&mut spans, &mut plain, base);
                let bold_style = base.add_modifier(Modifier::BOLD);
                spans.extend(inline_styled(inner, bold_style, depth + 1));
                idx += consumed;
                continue;
            } else if run >= 2 && !rest[2..].contains("__") {
                dead_bold_under = true;
            }

            if run == 1 && !dead_italic_under {
                if let Some((inner, consumed)) = parse_single_delim(rest, b'_', true, text, idx) {
                    flush_plain(&mut spans, &mut plain, base);
                    let italic_style = base.add_modifier(Modifier::ITALIC);
                    spans.extend(inline_styled(inner, italic_style, depth + 1));
                    idx += consumed;
                    continue;
                } else if !rest[1..].contains('_') {
                    dead_italic_under = true;
                }
            }
        }

        let ch = rest.chars().next().expect("non-empty");
        plain.push(ch);
        idx += ch.len_utf8();
    }

    flush_plain(&mut spans, &mut plain, base);
    if spans.is_empty() {
        spans.push(Span::styled(String::new(), base));
    }
    spans
}

fn flush_plain(spans: &mut Vec<Span<'static>>, plain: &mut String, style: Style) {
    if !plain.is_empty() {
        spans.push(Span::styled(std::mem::take(plain), style));
    }
}

fn combine_fg(base: Style, accent: Style) -> Style {
    match accent.fg {
        Some(fg) => base.fg(fg),
        None => base,
    }
}

fn link_style(base: Style) -> Style {
    combine_fg(base, style::accent()).add_modifier(Modifier::UNDERLINED)
}

fn is_escapable_punct(ch: char) -> bool {
    matches!(
        ch,
        '\\' | '`' | '*' | '_' | '[' | ']' | '~' | '<' | '>' | '|'
    )
}

fn parse_code_span(rest: &str) -> Option<(&str, usize)> {
    let ticks = rest.bytes().take_while(|&b| b == b'`').count();
    if ticks == 0 {
        return None;
    }
    let after_open = &rest[ticks..];
    let mut pos = 0usize;
    while pos < after_open.len() {
        if after_open.as_bytes()[pos] == b'`' {
            let run = after_open[pos..].bytes().take_while(|&b| b == b'`').count();
            if run == ticks {
                let raw_inner = &after_open[..pos];
                let inner = if raw_inner.len() >= 2
                    && raw_inner.starts_with(' ')
                    && raw_inner.ends_with(' ')
                    && raw_inner.bytes().any(|b| b != b' ')
                {
                    &raw_inner[1..raw_inner.len() - 1]
                } else {
                    raw_inner
                };
                return Some((inner, ticks + pos + ticks));
            }
            pos += run;
            continue;
        }
        let ch = after_open[pos..].chars().next()?;
        pos += ch.len_utf8();
    }
    None
}

fn parse_autolink(rest: &str) -> Option<(&str, usize)> {
    let after = rest.strip_prefix('<')?;
    let end = after.find('>')?;
    let candidate = &after[..end];
    if candidate.contains(char::is_whitespace) || candidate.contains('<') {
        return None;
    }
    if freedas_core::starts_with_ascii_ci(candidate, "https://")
        || freedas_core::starts_with_ascii_ci(candidate, "http://")
        || freedas_core::starts_with_ascii_ci(candidate, "mailto:")
    {
        Some((candidate, 1 + end + 1))
    } else {
        None
    }
}

fn parse_link(rest: &str) -> Option<(&str, &str, usize)> {
    let after = rest.strip_prefix('[')?;
    let mut pos = 0usize;
    let mut brackets = 0usize;
    let mut in_code = false;
    let mut close_bracket = None;

    while pos < after.len() {
        let b = after.as_bytes()[pos];
        if b == b'\\' && pos + 1 < after.len() && !in_code {
            let next = after[pos + 1..].chars().next()?;
            pos += 1 + next.len_utf8();
            continue;
        }
        if b == b'`' {
            in_code = !in_code;
            pos += 1;
            continue;
        }
        if !in_code {
            if b == b'[' {
                brackets += 1;
            } else if b == b']' {
                if brackets == 0 {
                    close_bracket = Some(pos);
                    break;
                }
                brackets -= 1;
            }
        }
        let ch = after[pos..].chars().next()?;
        pos += ch.len_utf8();
    }

    let label_end = close_bracket?;
    let label = &after[..label_end];
    let after_bracket = &after[label_end + 1..];
    let after_paren = after_bracket.strip_prefix('(')?;

    let mut u_pos = 0usize;
    let mut parens = 0usize;
    let mut close_paren = None;
    while u_pos < after_paren.len() {
        let b = after_paren.as_bytes()[u_pos];
        if b == b'\\' && u_pos + 1 < after_paren.len() {
            let next = after_paren[u_pos + 1..].chars().next()?;
            u_pos += 1 + next.len_utf8();
            continue;
        }
        if b == b'(' {
            parens += 1;
        } else if b == b')' {
            if parens == 0 {
                close_paren = Some(u_pos);
                break;
            }
            parens -= 1;
        }
        let ch = after_paren[u_pos..].chars().next()?;
        u_pos += ch.len_utf8();
    }

    let url_end = close_paren?;
    let raw_dest = after_paren[..url_end].trim();
    let url = extract_link_dest(raw_dest);
    let consumed = 1 + label_end + 1 + 1 + url_end + 1;
    Some((label, url, consumed))
}

fn extract_link_dest(raw: &str) -> &str {
    if let Some(inner) = raw.strip_prefix('<')
        && let Some(end) = inner.find('>')
    {
        return inner[..end].trim();
    }
    // Strip optional link title after whitespace: `(https://example.com "Title")`.
    raw.split_whitespace().next().unwrap_or("")
}

fn prev_char(full: &str, idx: usize) -> Option<char> {
    full[..idx].chars().next_back()
}

fn can_open_delim(full: &str, idx: usize, len: usize, intraword_guarded: bool) -> bool {
    let after = &full[idx + len..];
    let Some(next) = after.chars().next() else {
        return false;
    };
    if next.is_whitespace() {
        return false;
    }
    if intraword_guarded && prev_char(full, idx).is_some_and(char::is_alphanumeric) {
        return false;
    }
    true
}

fn can_close_delim(full: &str, close_idx: usize, len: usize, intraword_guarded: bool) -> bool {
    let Some(prev) = prev_char(full, close_idx) else {
        return false;
    };
    if prev.is_whitespace() {
        return false;
    }
    if intraword_guarded
        && full[close_idx + len..]
            .chars()
            .next()
            .is_some_and(char::is_alphanumeric)
    {
        return false;
    }
    true
}

fn parse_triple_delim<'a>(
    rest: &'a str,
    delim: u8,
    intraword_guarded: bool,
    full: &str,
    idx: usize,
) -> Option<(&'a str, usize)> {
    if !can_open_delim(full, idx, 3, intraword_guarded) {
        return None;
    }
    let after = &rest[3..];
    let mut pos = 0usize;
    while pos < after.len() {
        let b = after.as_bytes()[pos];
        if b == b'\\' && pos + 1 < after.len() {
            let next = after[pos + 1..].chars().next()?;
            pos += 1 + next.len_utf8();
            continue;
        }
        if b == b'`'
            && let Some((_, tick_len)) = parse_code_span(&after[pos..])
        {
            pos += tick_len;
            continue;
        }
        if b == delim {
            let run = after[pos..].bytes().take_while(|&x| x == delim).count();
            if run >= 3 {
                let close_offset = pos + run - 3;
                if close_offset > 0
                    && can_close_delim(full, idx + 3 + close_offset, 3, intraword_guarded)
                {
                    return Some((&after[..close_offset], 3 + close_offset + 3));
                }
            }
            pos += run;
            continue;
        }
        let ch = after[pos..].chars().next()?;
        pos += ch.len_utf8();
    }
    None
}

fn parse_double_delim<'a>(
    rest: &'a str,
    delim: u8,
    intraword_guarded: bool,
    full: &str,
    idx: usize,
) -> Option<(&'a str, usize)> {
    if !can_open_delim(full, idx, 2, intraword_guarded) {
        return None;
    }
    let after = &rest[2..];
    let mut pos = 0usize;
    while pos < after.len() {
        let b = after.as_bytes()[pos];
        if b == b'\\' && pos + 1 < after.len() {
            let next = after[pos + 1..].chars().next()?;
            pos += 1 + next.len_utf8();
            continue;
        }
        if b == b'`'
            && let Some((_, tick_len)) = parse_code_span(&after[pos..])
        {
            pos += tick_len;
            continue;
        }
        if b == delim {
            let run = after[pos..].bytes().take_while(|&x| x == delim).count();
            if run >= 2 {
                // Close on the last two delimiters of a run so `**bold *x***` closes cleanly.
                let close_offset = pos + run - 2;
                if close_offset > 0
                    && can_close_delim(full, idx + 2 + close_offset, 2, intraword_guarded)
                {
                    return Some((&after[..close_offset], 2 + close_offset + 2));
                }
            }
            pos += run;
            continue;
        }
        let ch = after[pos..].chars().next()?;
        pos += ch.len_utf8();
    }
    None
}

fn parse_single_delim<'a>(
    rest: &'a str,
    delim: u8,
    intraword_guarded: bool,
    full: &str,
    idx: usize,
) -> Option<(&'a str, usize)> {
    if !can_open_delim(full, idx, 1, intraword_guarded) {
        return None;
    }
    let after = &rest[1..];
    let mut pos = 0usize;
    while pos < after.len() {
        let b = after.as_bytes()[pos];
        if b == b'\\' && pos + 1 < after.len() {
            let next = after[pos + 1..].chars().next()?;
            pos += 1 + next.len_utf8();
            continue;
        }
        if b == b'`'
            && let Some((_, tick_len)) = parse_code_span(&after[pos..])
        {
            pos += tick_len;
            continue;
        }
        if b == delim {
            let run = after[pos..].bytes().take_while(|&x| x == delim).count();
            if run % 2 == 1 {
                let close_offset = pos + run - 1;
                if close_offset > 0
                    && can_close_delim(full, idx + 1 + close_offset, 1, intraword_guarded)
                {
                    return Some((&after[..close_offset], 1 + close_offset + 1));
                }
            }
            pos += run;
            continue;
        }
        let ch = after[pos..].chars().next()?;
        pos += ch.len_utf8();
    }
    None
}

fn spans_width(spans: &[Span<'_>]) -> usize {
    spans
        .iter()
        .map(|s| UnicodeWidthStr::width(s.content.as_ref()))
        .sum()
}

/// Character-exact wrapping that keeps each span's style, matching
/// `composer::wrap` so transcript math stays consistent.
fn wrap_spans(spans: Vec<Span<'static>>, width: usize) -> Vec<Line<'static>> {
    wrap_spans_prefixed(spans, width, Vec::new(), Vec::new())
}

pub(crate) fn wrap_spans_prefixed(
    spans: Vec<Span<'static>>,
    width: usize,
    first_prefix: Vec<Span<'static>>,
    cont_prefix: Vec<Span<'static>>,
) -> Vec<Line<'static>> {
    let width = width.max(1);
    let first_w = spans_width(&first_prefix);
    let cont_w = spans_width(&cont_prefix);

    let active_first = if first_w < width {
        first_prefix
    } else {
        Vec::new()
    };
    let active_cont = if cont_w < width {
        cont_prefix
    } else {
        Vec::new()
    };
    let active_cont_w = spans_width(&active_cont);

    let mut rows: Vec<Vec<Span<'static>>> = vec![active_first];
    let mut used = spans_width(&rows[0]);
    let mut has_body = false;

    for span in spans {
        let style = span.style;
        let mut buf = String::new();
        for ch in span.content.chars() {
            let w = ch.width().unwrap_or(1).max(1);
            if used + w > width && (has_body || used > active_cont_w) {
                if !buf.is_empty() {
                    rows.last_mut()
                        .expect("row")
                        .push(Span::styled(std::mem::take(&mut buf), style));
                }
                rows.push(active_cont.clone());
                used = active_cont_w;
            }
            buf.push(ch);
            used += w;
            has_body = true;
        }
        if !buf.is_empty() {
            rows.last_mut().expect("row").push(Span::styled(buf, style));
        }
    }
    rows.into_iter().map(Line::from).collect()
}

pub(crate) fn highlight_line(
    line: &str,
    lang: Lang,
    in_block_comment: &mut bool,
    palette: CodePalette,
) -> Vec<Span<'static>> {
    let mut out: Vec<Span<'static>> = Vec::new();
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut idx = 0usize;

    let c_comments = matches!(
        lang,
        Lang::Rust | Lang::Js | Lang::Ts | Lang::Go | Lang::Json
    );
    let hash_comments = matches!(lang, Lang::Python | Lang::Sh);

    if *in_block_comment && c_comments {
        if let Some(end) = line.find("*/") {
            let comment_end = end + 2;
            push_styled_merged(&mut out, &line[..comment_end], palette.comment);
            *in_block_comment = false;
            idx = comment_end;
        } else {
            push_styled_merged(&mut out, line, palette.comment);
            return out;
        }
    }

    while idx < len {
        let rest = &line[idx..];
        let b = bytes[idx];

        if c_comments && rest.starts_with("//") {
            push_styled_merged(&mut out, rest, palette.comment);
            break;
        }
        if c_comments && rest.starts_with("/*") {
            if let Some(end) = rest[2..].find("*/") {
                let comment_end = 2 + end + 2;
                push_styled_merged(&mut out, &rest[..comment_end], palette.comment);
                idx += comment_end;
                continue;
            } else {
                push_styled_merged(&mut out, rest, palette.comment);
                *in_block_comment = true;
                break;
            }
        }
        if hash_comments && b == b'#' {
            push_styled_merged(&mut out, rest, palette.comment);
            break;
        }

        if b == b'"' {
            let end = scan_quoted(rest, b'"');
            let style = if lang == Lang::Json && is_json_key_suffix(&rest[end..]) {
                palette.json_key
            } else {
                palette.string
            };
            push_styled_merged(&mut out, &rest[..end], style);
            idx += end;
            continue;
        }

        if b == b'\'' {
            if lang == Lang::Rust {
                if let Some(end) = scan_rust_char_literal(rest) {
                    push_styled_merged(&mut out, &rest[..end], palette.string);
                    idx += end;
                    continue;
                }
            } else if matches!(lang, Lang::Python | Lang::Js | Lang::Ts | Lang::Sh) {
                let end = scan_quoted(rest, b'\'');
                push_styled_merged(&mut out, &rest[..end], palette.string);
                idx += end;
                continue;
            }
        }

        if b == b'`' && matches!(lang, Lang::Js | Lang::Ts | Lang::Go | Lang::Sh) {
            let end = scan_quoted(rest, b'`');
            push_styled_merged(&mut out, &rest[..end], palette.string);
            idx += end;
            continue;
        }

        if b.is_ascii_digit() && (idx == 0 || !is_ident_continue(bytes[idx - 1])) {
            let mut end = 1usize;
            while end < rest.len()
                && (rest.as_bytes()[end].is_ascii_alphanumeric()
                    || rest.as_bytes()[end] == b'_'
                    || (rest.as_bytes()[end] == b'.'
                        && rest.as_bytes().get(end + 1).is_some_and(u8::is_ascii_digit)))
            {
                end += 1;
            }
            push_styled_merged(&mut out, &rest[..end], palette.number);
            idx += end;
            continue;
        }

        if is_ident_start(b) {
            let mut end = 1usize;
            while end < rest.len() && is_ident_continue(rest.as_bytes()[end]) {
                end += 1;
            }
            let word = &rest[..end];
            let style = if is_keyword(lang, word) {
                palette.keyword
            } else {
                palette.normal
            };
            push_styled_merged(&mut out, word, style);
            idx += end;
            continue;
        }

        let ch = rest.chars().next().expect("non-empty");
        push_styled_merged(&mut out, &rest[..ch.len_utf8()], palette.normal);
        idx += ch.len_utf8();
    }

    out
}

fn push_styled_merged(spans: &mut Vec<Span<'static>>, piece: &str, style: Style) {
    if piece.is_empty() {
        return;
    }
    if let Some(last) = spans.last_mut()
        && last.style == style
    {
        last.content.to_mut().push_str(piece);
        return;
    }
    spans.push(Span::styled(piece.to_string(), style));
}

fn scan_quoted(rest: &str, quote: u8) -> usize {
    let bytes = rest.as_bytes();
    let mut i = 1usize;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            i += 2;
            continue;
        }
        if bytes[i] == quote {
            return i + 1;
        }
        i += 1;
    }
    bytes.len()
}

fn scan_rust_char_literal(rest: &str) -> Option<usize> {
    let bytes = rest.as_bytes();
    if bytes.len() < 3 || bytes[0] != b'\'' {
        return None;
    }
    if bytes[1] == b'\\' {
        let mut i = 2usize;
        while i < bytes.len() && i < 12 {
            if bytes[i] == b'\'' {
                return Some(i + 1);
            }
            i += 1;
        }
        return None;
    }
    let ch = rest[1..].chars().next()?;
    let after = 1 + ch.len_utf8();
    (bytes.get(after) == Some(&b'\'')).then_some(after + 1)
}

fn is_json_key_suffix(after: &str) -> bool {
    after.trim_start().starts_with(':')
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_continue(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn is_keyword(lang: Lang, word: &str) -> bool {
    match lang {
        Lang::Rust => matches!(
            word,
            "as" | "async"
                | "await"
                | "break"
                | "const"
                | "continue"
                | "crate"
                | "dyn"
                | "else"
                | "enum"
                | "extern"
                | "false"
                | "fn"
                | "for"
                | "if"
                | "impl"
                | "in"
                | "let"
                | "loop"
                | "match"
                | "mod"
                | "move"
                | "mut"
                | "pub"
                | "ref"
                | "return"
                | "self"
                | "Self"
                | "static"
                | "struct"
                | "super"
                | "trait"
                | "true"
                | "type"
                | "unsafe"
                | "use"
                | "where"
                | "while"
        ),
        Lang::Python => matches!(
            word,
            "and"
                | "as"
                | "assert"
                | "async"
                | "await"
                | "break"
                | "case"
                | "class"
                | "continue"
                | "def"
                | "del"
                | "elif"
                | "else"
                | "except"
                | "False"
                | "finally"
                | "for"
                | "from"
                | "global"
                | "if"
                | "import"
                | "in"
                | "is"
                | "lambda"
                | "match"
                | "None"
                | "nonlocal"
                | "not"
                | "or"
                | "pass"
                | "raise"
                | "return"
                | "True"
                | "try"
                | "while"
                | "with"
                | "yield"
        ),
        Lang::Js => matches!(
            word,
            "async"
                | "await"
                | "break"
                | "case"
                | "catch"
                | "class"
                | "const"
                | "continue"
                | "debugger"
                | "default"
                | "delete"
                | "do"
                | "else"
                | "export"
                | "extends"
                | "false"
                | "finally"
                | "for"
                | "from"
                | "function"
                | "if"
                | "import"
                | "in"
                | "instanceof"
                | "let"
                | "new"
                | "null"
                | "of"
                | "return"
                | "static"
                | "super"
                | "switch"
                | "this"
                | "throw"
                | "true"
                | "try"
                | "typeof"
                | "undefined"
                | "var"
                | "void"
                | "while"
                | "with"
                | "yield"
        ),
        Lang::Ts => matches!(
            word,
            "abstract"
                | "any"
                | "as"
                | "async"
                | "await"
                | "boolean"
                | "break"
                | "case"
                | "catch"
                | "class"
                | "const"
                | "continue"
                | "debugger"
                | "declare"
                | "default"
                | "delete"
                | "do"
                | "else"
                | "enum"
                | "export"
                | "extends"
                | "false"
                | "finally"
                | "for"
                | "from"
                | "function"
                | "if"
                | "implements"
                | "import"
                | "in"
                | "infer"
                | "instanceof"
                | "interface"
                | "is"
                | "keyof"
                | "let"
                | "module"
                | "namespace"
                | "never"
                | "new"
                | "null"
                | "number"
                | "of"
                | "override"
                | "private"
                | "protected"
                | "public"
                | "readonly"
                | "return"
                | "satisfies"
                | "static"
                | "string"
                | "super"
                | "switch"
                | "symbol"
                | "this"
                | "throw"
                | "true"
                | "try"
                | "type"
                | "typeof"
                | "undefined"
                | "unknown"
                | "var"
                | "void"
                | "while"
                | "with"
                | "yield"
        ),
        Lang::Go => matches!(
            word,
            "break"
                | "case"
                | "chan"
                | "const"
                | "continue"
                | "default"
                | "defer"
                | "else"
                | "fallthrough"
                | "false"
                | "for"
                | "func"
                | "go"
                | "goto"
                | "if"
                | "import"
                | "interface"
                | "iota"
                | "map"
                | "nil"
                | "package"
                | "range"
                | "return"
                | "select"
                | "struct"
                | "switch"
                | "true"
                | "type"
                | "var"
        ),
        Lang::Sh => matches!(
            word,
            "break"
                | "case"
                | "continue"
                | "do"
                | "done"
                | "elif"
                | "else"
                | "esac"
                | "exit"
                | "export"
                | "false"
                | "fi"
                | "for"
                | "function"
                | "if"
                | "in"
                | "local"
                | "readonly"
                | "return"
                | "select"
                | "source"
                | "then"
                | "time"
                | "true"
                | "unset"
                | "until"
                | "while"
        ),
        Lang::Json => matches!(word, "true" | "false" | "null"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(line: &Line<'_>) -> String {
        line.spans.iter().map(|s| s.content.as_ref()).collect()
    }

    #[test]
    fn fenced_block_keeps_its_lines_with_a_gutter() {
        let lines = render("before\n```\nlet x = 1;\n```\nafter", 40);
        let text: Vec<String> = lines.iter().map(flat).collect();
        assert_eq!(text, vec!["before", "│ let x = 1;", "after"]);
        // `Line::styled` puts the style on the line, not on its spans.
        assert!(lines[1].style.add_modifier.contains(Modifier::DIM));
    }

    #[test]
    fn code_block_wraps_and_keeps_gutter() {
        let long = "x".repeat(40);
        let lines = render(&format!("```\n{long}\n```"), 20);
        assert_eq!(lines.len(), 3);
        let text: Vec<String> = lines.iter().map(flat).collect();
        assert_eq!(
            text,
            vec![
                format!("│ {}", "x".repeat(18)),
                format!("│ {}", "x".repeat(18)),
                format!("│ {}", "x".repeat(4)),
            ]
        );
        assert!(
            lines
                .iter()
                .all(|l| l.style.add_modifier.contains(Modifier::DIM))
        );
    }

    #[test]
    fn labeled_code_fence_shows_language_and_colors_keywords() {
        let lines = render("```rust\nfn main() { let x = 42; }\n```", 60);
        let text: Vec<String> = lines.iter().map(flat).collect();
        assert_eq!(text[0], "╭─ rust");
        assert_eq!(text[1], "│ fn main() { let x = 42; }");
        assert_eq!(text[2], "╰─");
        assert!(
            lines[1]
                .spans
                .iter()
                .any(|s| s.content == "fn" && s.style == style::accent())
        );
        assert!(
            lines[1]
                .spans
                .iter()
                .any(|s| s.content == "42" && s.style == style::warning())
        );
    }

    #[test]
    fn json_and_other_languages_highlight() {
        let json_lines = render(
            "```json\n{\"ok\": true, \"n\": 42, \"msg\": \"hi\"}\n```",
            60,
        );
        assert!(
            json_lines[1]
                .spans
                .iter()
                .any(|s| s.content == "\"ok\"" && s.style == style::accent())
        );
        assert!(
            json_lines[1]
                .spans
                .iter()
                .any(|s| s.content == "\"hi\"" && s.style == style::success())
        );
        assert!(
            json_lines[1]
                .spans
                .iter()
                .any(|s| s.content == "true" && s.style == style::accent())
        );
        assert!(
            json_lines[1]
                .spans
                .iter()
                .any(|s| s.content == "42" && s.style == style::warning())
        );

        for lang in ["python", "js", "ts", "go", "sh"] {
            assert!(detect_lang(lang).is_some(), "missing language {lang}");
        }
        let py_lines = render("```python\ndef f(): return True # note\n```", 60);
        assert!(
            py_lines[1]
                .spans
                .iter()
                .any(|s| s.content == "def" && s.style == style::accent())
        );
        assert!(
            py_lines[1]
                .spans
                .iter()
                .any(|s| s.content == "# note" && s.style == style::dim())
        );
    }

    #[test]
    fn inline_code_and_bold_become_separate_spans() {
        let lines = render("run `cargo test` and **fix** it", 60);
        let spans = &lines[0].spans;
        let texts: Vec<&str> = spans.iter().map(|s| s.content.as_ref()).collect();
        assert_eq!(texts, vec!["run ", "cargo test", " and ", "fix", " it"]);
        assert!(spans[3].style.add_modifier.contains(Modifier::BOLD));
    }

    #[test]
    fn italic_strike_and_intraword_underscores() {
        let lines = render("*em* _also_ ~~old~~ snake_case_var", 60);
        let spans = &lines[0].spans;
        assert_eq!(flat(&lines[0]), "em also old snake_case_var");
        assert!(spans[0].style.add_modifier.contains(Modifier::ITALIC));
        assert!(spans[2].style.add_modifier.contains(Modifier::ITALIC));
        assert!(spans[4].style.add_modifier.contains(Modifier::CROSSED_OUT));
        assert_eq!(spans[5].content, " snake_case_var");
        assert_eq!(spans[5].style, Style::default());
    }

    #[test]
    fn links_and_autolinks() {
        let lines = render(
            "read [docs](https://example.com) and [https://same.org](https://same.org) or <https://auto.dev>",
            120,
        );
        let text = flat(&lines[0]);
        assert_eq!(
            text,
            "read docs (https://example.com) and https://same.org or https://auto.dev"
        );
        let spans = &lines[0].spans;
        assert!(
            spans
                .iter()
                .any(|s| s.content == "docs" && s.style.add_modifier.contains(Modifier::UNDERLINED))
        );
        assert!(spans.iter().any(|s| s.content == " (https://example.com)"
            && s.style.add_modifier.contains(Modifier::DIM)));
        assert!(spans.iter().any(|s| s.content == "https://same.org"
            && s.style.add_modifier.contains(Modifier::UNDERLINED)));
        assert!(
            !spans
                .iter()
                .any(|s| s.content.contains("(https://same.org)"))
        );
        assert!(spans.iter().any(|s| s.content == "https://auto.dev"
            && s.style.add_modifier.contains(Modifier::UNDERLINED)));
    }

    #[test]
    fn headings_bullets_and_quotes() {
        let lines = render("# Title\n## Sub\n- one\n> quoted", 40);
        let text: Vec<String> = lines.iter().map(flat).collect();
        assert_eq!(text, vec!["Title", "Sub", "• one", "│ quoted"]);
        assert!(
            lines[0].spans[0]
                .style
                .add_modifier
                .contains(Modifier::BOLD)
        );
        assert!(lines[3].spans[1].style.add_modifier.contains(Modifier::DIM));
    }

    #[test]
    fn task_checkboxes_ordered_lists_and_nested_hanging_indent() {
        let md = "- [ ] todo\n- [x] done\n1. first item wraps cleanly\n  - nested bullet wraps too";
        let lines = render(md, 16);
        let text: Vec<String> = lines.iter().map(flat).collect();
        assert_eq!(
            text,
            vec![
                "☐ todo",
                "☑ done",
                "1. first item wr",
                "   aps cleanly",
                "  • nested bulle",
                "    t wraps too",
            ]
        );
        assert_eq!(lines[1].spans[0].style, style::success());
    }

    #[test]
    fn horizontal_rule_renders_full_width() {
        let lines = render("top\n---\nbottom", 10);
        let text: Vec<String> = lines.iter().map(flat).collect();
        assert_eq!(text, vec!["top", "──────────", "bottom"]);
        assert!(lines[1].style.add_modifier.contains(Modifier::DIM));
    }

    #[test]
    fn gfm_table_aligns_balances_wraps_and_falls_back() {
        let table = "\
| Name | Count | Notes |
| :--- | :---: | ---: |
| alpha | 1 | short |
| beta | 22 | longer description text |";

        let wide: Vec<String> = render(table, 40).iter().map(flat).collect();
        assert_eq!(
            wide,
            vec![
                "Name  │ Count │                   Notes",
                "──────┼───────┼────────────────────────",
                "alpha │   1   │                   short",
                "beta  │  22   │ longer description text",
            ]
        );

        let balanced: Vec<String> = render(table, 28).iter().map(flat).collect();
        assert!(balanced[0].starts_with("Name  │ Count │"));
        assert!(balanced[0].ends_with("Notes"));
        assert!(
            balanced
                .iter()
                .all(|l| UnicodeWidthStr::width(l.as_str()) <= 28)
        );
        assert!(
            balanced.len() > 4,
            "expected wrapped cell lines: {balanced:?}"
        );

        let narrow: Vec<String> = render(table, 18).iter().map(flat).collect();
        assert_eq!(narrow[0], "Name: alpha");
        assert_eq!(narrow[1], "Count: 1");
        assert_eq!(narrow[2], "Notes: short");
        assert!(narrow.iter().any(|l| l == "Name: beta"));
    }

    #[test]
    fn nested_inline_formatting_rust_lifetimes_and_escaped_table_pipes() {
        let nested = render("***both*** *it **bi*** [**link**](https://a.b/c_(d))", 80);
        assert_eq!(flat(&nested[0]), "both it bi link (https://a.b/c_(d))");
        assert!(
            nested[0].spans[0]
                .style
                .add_modifier
                .contains(Modifier::BOLD | Modifier::ITALIC)
        );
        assert!(nested[0].spans.iter().any(|s| {
            s.content == "link"
                && s.style
                    .add_modifier
                    .contains(Modifier::BOLD | Modifier::UNDERLINED)
        }));

        let rust_code = render("```rust\nfn f<'a>(c: char) -> char { 'x' }\n```", 80);
        assert!(
            rust_code[1]
                .spans
                .iter()
                .any(|s| s.content == "'x'" && s.style == style::success())
        );
        assert!(
            !rust_code[1]
                .spans
                .iter()
                .any(|s| s.content.contains("'a>(c") && s.style == style::success())
        );

        let tbl = "| Expr | Meaning |\n|---|---|\n| a \\| b | or |";
        let rendered: Vec<String> = render(tbl, 40).iter().map(flat).collect();
        assert_eq!(rendered[2], "a | b │ or");
    }

    #[test]
    fn paragraphs_are_separated_by_one_blank_line() {
        let text: Vec<String> = render("one\n\n\n\ntwo", 20).iter().map(flat).collect();
        assert_eq!(text, vec!["one", "", "two"]);
    }

    #[test]
    fn long_lines_wrap_to_width_and_keep_styles() {
        let lines = render("**abcdef** ghijkl", 6);
        let text: Vec<String> = lines.iter().map(flat).collect();
        assert_eq!(text, vec!["abcdef", " ghijk", "l"]);
        assert!(
            lines[0].spans[0]
                .style
                .add_modifier
                .contains(Modifier::BOLD)
        );
    }

    #[test]
    fn unmatched_markers_stay_literal() {
        let lines = render("2 * 3 and `open", 40);
        assert_eq!(flat(&lines[0]), "2 * 3 and `open");
    }

    #[test]
    fn zero_width_never_panics() {
        assert!(!render("", 0).iter().any(|l| !l.spans.is_empty()));
        assert_eq!(render("ab", 0).len(), 2);
    }

    #[test]
    fn pathological_unmatched_delimiters_stay_linear() {
        let evil = "*a ".repeat(5_000);
        let lines = render(&evil, 80);
        assert!(!lines.is_empty());
    }

    #[test]
    fn streaming_cache_matches_full_render_and_commits_incrementally() {
        let sample = "# Heading\n\nParagraph with **bold** and `code`.\n\n- first item\n- second item\n\n> quoted line\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\n```rust\nlet x = 42;\nprintln!(\"{x}\");\n```\n\nFinal trailing paragraph.\n";
        let mut cache = StreamingCache::default();
        let mut prev_committed = 0usize;
        let mut cur = String::new();
        for chunk in sample.as_bytes().chunks(5) {
            cur.push_str(std::str::from_utf8(chunk).unwrap());
            cache.update(&cur, 50, "dark");
            assert!(
                cache.committed_bytes() >= prev_committed,
                "committed bytes regressed: {} < {}",
                cache.committed_bytes(),
                prev_committed
            );
            prev_committed = cache.committed_bytes();
        }
        assert!(
            cache.committed_bytes() > 0,
            "expected completed streaming blocks to commit incrementally"
        );
        let renders_after_stream = cache.tail_renders;
        cache.update(sample, 50, "dark");
        assert_eq!(cache.tail_renders, renders_after_stream);

        let streamed_flat: Vec<String> = cache
            .committed_lines
            .iter()
            .chain(cache.tail_lines.iter())
            .map(flat)
            .collect();
        let full_flat: Vec<String> = render(sample, 50).iter().map(flat).collect();
        assert_eq!(streamed_flat, full_flat);

        cache.clear();
        assert_eq!(cache.committed_bytes(), 0);
        assert!(cache.committed_lines.is_empty());
        assert!(cache.tail_lines.is_empty());
    }

    #[test]
    fn streaming_cache_single_line_tail_and_fence_without_pipes_match_full_render() {
        let sample = "Intro paragraph line one\nline two\n\n```sh\necho hi\n```\n\ntrailing token";
        let mut cache = StreamingCache::default();
        let mut cur = String::new();
        for ch in sample.chars() {
            cur.push(ch);
            cache.update(&cur, 40, "dark");
        }
        let streamed_flat: Vec<String> = cache
            .committed_lines
            .iter()
            .chain(cache.tail_lines.iter())
            .map(flat)
            .collect();
        let full_flat: Vec<String> = render(sample, 40).iter().map(flat).collect();
        assert_eq!(streamed_flat, full_flat);
    }
}
