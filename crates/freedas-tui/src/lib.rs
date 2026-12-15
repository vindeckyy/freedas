//! Interactive terminal UI: transcript, composer, status, and dialogs.
//!
//! The TUI here is a local client of the session runner's data layer:
//! sessions are listed from the database, prompts run through
//! `freedas_session::Runner`, and permission prompts are resolved
//! interactively when a TTY is present.

mod approval;
mod cell;
mod clipboard;
mod composer;
mod config_panel;
mod diff_render;
mod hyperlinks;
mod markdown;
mod notify;
mod onboarding;
mod paste;
mod popup;
mod selection;
mod sessions_picker;
mod shortcuts;
mod style;
mod view;

use std::borrow::Cow;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use cell::Cell;

use composer::{Composer, cursor_row_col, wrapped_height};
use crossterm::event::{
    self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, KeyboardEnhancementFlags, MouseButton,
    MouseEventKind, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::execute;
use freedas_core::config::{Config, PermissionMode, RouterConfig};
use freedas_core::paths::Paths;
use freedas_db::{Db, UsageWindowSummary, WINDOW_5H_MS, WINDOW_7D_MS};
use ratatui::backend::{Backend as RatatuiBackend, ClearType, CrosstermBackend, WindowSize};
use ratatui::prelude::*;
use view::FooterState;

static TUI_RUNTIME: std::sync::OnceLock<Result<tokio::runtime::Runtime, String>> =
    std::sync::OnceLock::new();

/// Shared lazy single-worker Tokio runtime initialized only after Frame 1.
/// Uses `multi_thread` with `worker_threads(1)` so concurrent `block_on` callers
/// (e.g. `/review` calling `model_fn` inside `block_on`, or `!cmd` + `/btw`) never deadlock.
fn shared_runtime() -> Result<&'static tokio::runtime::Runtime, String> {
    match TUI_RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .thread_name("freedas-tui-rt")
            .enable_all()
            .build()
            .map_err(|e| format!("tokio runtime: {e}"))
    }) {
        Ok(rt) => Ok(rt),
        Err(e) => Err(e.clone()),
    }
}

struct CachedLines {
    rev: u64,
    width: usize,
    theme: &'static str,
    timestamps: bool,
    lines: Vec<Line<'static>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FlatCellSpan {
    rev: u64,
    start: usize,
    end: usize,
}

struct FlatCacheSlot {
    width: usize,
    theme: &'static str,
    timestamps: bool,
    lines: Arc<Vec<Line<'static>>>,
    spans: Vec<FlatCellSpan>,
}

struct TranscriptEntry {
    ts: i64,
    rev: u64,
    cell: Cell,
    /// Two-slot width cache so toggling `Ctrl+T` does not evict alternating widths.
    caches: [Option<CachedLines>; 2],
}

impl TranscriptEntry {
    fn render_cached(
        &mut self,
        width: usize,
        theme: &'static str,
        timestamps: bool,
        #[cfg(test)] render_count: &mut usize,
    ) -> &[Line<'static>] {
        let hit_slot = self.caches.iter().position(|slot| {
            slot.as_ref().is_some_and(|c| {
                c.rev == self.rev
                    && c.width == width
                    && c.theme == theme
                    && c.timestamps == timestamps
            })
        });
        let slot_idx = match hit_slot {
            Some(0) => 0,
            Some(1) => {
                self.caches.swap(0, 1);
                0
            }
            _ => {
                let mut lines = self.cell.lines(width);
                if timestamps && let Some(first) = lines.first_mut() {
                    first.spans.insert(
                        0,
                        Span::styled(format!("[{}] ", stamp(self.ts)), style::dim()),
                    );
                }
                #[cfg(test)]
                {
                    *render_count += 1;
                }
                self.caches[1] = self.caches[0].take();
                self.caches[0] = Some(CachedLines {
                    rev: self.rev,
                    width,
                    theme,
                    timestamps,
                    lines,
                });
                0
            }
        };
        self.caches[slot_idx]
            .as_ref()
            .map(|c| c.lines.as_slice())
            .unwrap_or(&[])
    }
}

/// Transcript cells with their timestamps; rendered according to the
/// `/timestamps` toggle, with two-slot per-cell `(rev, width, theme, timestamps)`
/// rendered line caching and incremental flat-cache cell spans so streaming
/// updates only touch changed/appended tail cells.
#[derive(Default)]
struct Transcript {
    entries: Vec<TranscriptEntry>,
    timestamps: bool,
    next_rev: u64,
    live_cache: markdown::StreamingCache,
    /// Two-slot incremental cache of flattened display lines indexed by per-cell spans.
    flat_caches: [Option<FlatCacheSlot>; 2],
    #[cfg(test)]
    cell_render_count: usize,
    #[cfg(test)]
    flat_line_clone_count: usize,
}

fn stamp(ts: i64) -> String {
    let fmt = time::macros::format_description!("[hour]:[minute]:[second]");
    time::OffsetDateTime::from_unix_timestamp(ts / 1000)
        .ok()
        .and_then(|d| d.format(&fmt).ok())
        .unwrap_or_default()
}
/// Strip C0 controls and CSI/OSC escape sequences at ingest so model or tool
/// output cannot rewrite the terminal, spoof prompts, or hide diffs.
/// Keeps `\n` and `\t`; everything else control-like is dropped.
fn sanitize_terminal(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        // ESC-prefixed sequences: CSI `ESC [ … final`, OSC `ESC ] … BEL|ESC\`.
        if c == '\x1b' {
            match chars.peek() {
                Some('[') => {
                    chars.next();
                    for c2 in chars.by_ref() {
                        if ('\x40'..='\x7e').contains(&c2) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    chars.next();
                    while let Some(c2) = chars.next() {
                        if c2 == '\x07' {
                            break;
                        }
                        if c2 == '\x1b' && chars.peek() == Some(&'\\') {
                            chars.next();
                            break;
                        }
                    }
                }
                Some(_) => {
                    chars.next();
                }
                None => {}
            }
            continue;
        }
        // Single-byte C1 CSI/OSC openers without ESC.
        if c == '\u{9B}' {
            for c2 in chars.by_ref() {
                if ('\x40'..='\x7e').contains(&c2) {
                    break;
                }
            }
            continue;
        }
        if c == '\u{9D}' || c == '\u{9C}' {
            while let Some(c2) = chars.next() {
                if c2 == '\x07' {
                    break;
                }
                if c2 == '\x1b' && chars.peek() == Some(&'\\') {
                    chars.next();
                    break;
                }
            }
            continue;
        }
        if c.is_control() && c != '\n' && c != '\t' {
            continue;
        }
        if c == '\x7f' {
            continue;
        }
        // BiDi overrides/isolates and zero-width chars can reorder or hide
        // what the approver thinks they are reading.
        if matches!(c,
            '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200B}'
            | '\u{200C}' | '\u{200D}' | '\u{FEFF}' | '\u{061C}' | '\u{115F}'..='\u{1160}')
        {
            continue;
        }
        out.push(c);
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct QueuedPrompt {
    session_id: Option<String>,
    text: String,
    images: Vec<std::path::PathBuf>,
}

/// Drop queued prompts tagged for another session; returns how many dropped.
fn drop_queued_for_session(queue: &mut VecDeque<QueuedPrompt>, next: Option<&str>) -> usize {
    let before = queue.len();
    queue.retain(|item| item.session_id.as_deref() == next);
    before - queue.len()
}

impl Transcript {
    fn new() -> Self {
        Self::default()
    }

    fn alloc_rev(&mut self) -> u64 {
        self.next_rev = self.next_rev.wrapping_add(1);
        self.next_rev
    }

    fn push_entry(&mut self, ts: i64, cell: Cell) {
        let rev = self.alloc_rev();
        self.entries.push(TranscriptEntry {
            ts,
            rev,
            cell,
            caches: [None, None],
        });
    }

    fn push(&mut self, text: String) {
        let text = sanitize_terminal(&text);
        self.push_entry(freedas_core::paths::now_ms(), Cell::Notice(text));
    }
    fn push_user(&mut self, text: String) {
        self.push_entry(freedas_core::paths::now_ms(), Cell::User(text));
    }
    fn push_assistant(&mut self, text: String) {
        let text = sanitize_terminal(&text);
        self.push_entry(freedas_core::paths::now_ms(), Cell::Assistant(text));
    }
    fn push_error(&mut self, text: String) {
        let text = sanitize_terminal(&text);
        self.push_entry(freedas_core::paths::now_ms(), Cell::Error(text));
    }
    fn push_reasoning(&mut self, text: String) {
        let text = sanitize_terminal(&text);
        self.push_entry(freedas_core::paths::now_ms(), Cell::Reasoning(text));
    }
    fn push_tool(&mut self, tool: cell::Tool) {
        self.push_entry(freedas_core::paths::now_ms(), Cell::Tool(tool));
    }

    /// Apply a `\u{2}` result event to the newest running cell for `name`.
    #[cfg(test)]
    #[allow(dead_code)]
    fn complete_tool(&mut self, name: &str, ok: bool, output: &str, diff: Option<String>) {
        self.complete_tool_with(name, ok, output, diff, None, Vec::new());
    }

    fn complete_tool_with(
        &mut self,
        name: &str,
        ok: bool,
        output: &str,
        diff: Option<String>,
        kind: Option<String>,
        files: Vec<String>,
    ) {
        let name = sanitize_terminal(name);
        let output = sanitize_terminal(output);
        let diff = diff.map(|d| sanitize_terminal(&d));
        let kind = kind.map(|k| sanitize_terminal(&k));
        let files: Vec<String> = files
            .into_iter()
            .map(|f| sanitize_terminal(&f))
            .filter(|f| !f.trim().is_empty())
            .collect();
        let next_rev = self.alloc_rev();
        for entry in self.entries.iter_mut().rev() {
            if let Cell::Tool(tool) = &mut entry.cell
                && tool.name == name
            {
                tool.ok = Some(ok);
                tool.output = output;
                tool.diff = diff;
                tool.kind = kind;
                tool.files = files;
                entry.rev = next_rev;
                entry.caches = [None, None];
                return;
            }
        }
        self.push_tool(cell::Tool {
            name,
            ok: Some(ok),
            output,
            diff,
            kind,
            files,
        });
    }

    fn start_exec(&mut self, id: u64, command: String) {
        self.push_entry(
            freedas_core::paths::now_ms(),
            Cell::Exec(cell::Exec::running(id, sanitize_terminal(&command))),
        );
    }

    fn append_exec_chunk(&mut self, id: u64, chunk: freedas_tools::BashOutputChunk) {
        const MAX_LIVE_EXEC_BYTES: usize = 64 * 1024;
        let text = match chunk {
            freedas_tools::BashOutputChunk::Stdout(s) => sanitize_terminal(&s),
            freedas_tools::BashOutputChunk::Stderr(s) => sanitize_terminal(&s),
        };
        if text.is_empty() {
            return;
        }
        let next_rev = self.alloc_rev();
        for entry in self.entries.iter_mut().rev() {
            if let Cell::Exec(exec) = &mut entry.cell
                && exec.id == id
            {
                exec.output.push_str(&text);
                if exec.output.len() > MAX_LIVE_EXEC_BYTES {
                    let mut cut = exec.output.len() - MAX_LIVE_EXEC_BYTES;
                    while !exec.output.is_char_boundary(cut) {
                        cut += 1;
                    }
                    exec.output.drain(..cut);
                }
                entry.rev = next_rev;
                entry.caches = [None, None];
                return;
            }
        }
    }

    fn finish_exec(
        &mut self,
        id: u64,
        exit_code: Option<i32>,
        cancelled: bool,
        final_output: Option<String>,
    ) {
        let next_rev = self.alloc_rev();
        for entry in self.entries.iter_mut().rev() {
            if let Cell::Exec(exec) = &mut entry.cell
                && exec.id == id
            {
                exec.exit_code = exit_code;
                exec.cancelled = cancelled;
                exec.finished = true;
                if let Some(raw) = final_output {
                    let clean = sanitize_terminal(&raw);
                    let trimmed = if let Some(code) = exit_code {
                        let suffix = format!("\nexit={code}");
                        clean
                            .strip_suffix(&suffix)
                            .unwrap_or(&clean)
                            .trim_end()
                            .to_string()
                    } else {
                        clean
                    };
                    if trimmed == "(no output)" {
                        exec.output.clear();
                    } else if !trimmed.is_empty() {
                        exec.output = trimmed;
                    }
                }
                entry.rev = next_rev;
                entry.caches = [None, None];
                return;
            }
        }
    }

    fn clear(&mut self) {
        self.entries.clear();
        self.flat_caches = [None, None];
        self.live_cache.clear();
    }
    /// Drop the newest user message and everything after it; returns whether a
    /// user message was found.
    fn truncate_user_tail(&mut self) -> bool {
        match self
            .entries
            .iter()
            .rposition(|e| matches!(e.cell, Cell::User(_)))
        {
            Some(at) => {
                self.entries.truncate(at);
                true
            }
            None => false,
        }
    }
    fn len(&self) -> usize {
        self.entries.len()
    }
    fn text(&self) -> String {
        self.entries
            .iter()
            .map(|e| e.cell.plain())
            .collect::<Vec<_>>()
            .join("\n")
    }
    fn render(&self) -> String {
        if !self.timestamps {
            return self.text();
        }
        self.entries
            .iter()
            .map(|e| format!("[{}] {}", stamp(e.ts), e.cell.plain()))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn last_assistant(&self) -> Option<&str> {
        self.entries.iter().rev().find_map(|e| match &e.cell {
            Cell::Assistant(text) if !text.trim().is_empty() => Some(text.as_str()),
            _ => None,
        })
    }

    fn last_code_block(&self) -> Option<String> {
        self.entries.iter().rev().find_map(|e| match &e.cell {
            Cell::Assistant(text) => extract_last_code_block(text),
            _ => None,
        })
    }

    #[cfg(test)]
    fn find_lines(&self, query: &str) -> Vec<String> {
        let q = query.trim();
        let unicode_q = (!q.is_ascii()).then(|| q.to_lowercase());
        let rendered = self.render();
        let lines: Vec<&str> = rendered.lines().collect();
        lines
            .into_iter()
            .enumerate()
            .rev()
            .filter(|(_, line)| {
                !line.trim().is_empty() && contains_query_ci(line, q, unicode_q.as_deref())
            })
            .take(100)
            .map(|(i, line)| format!("L{}: {}", i + 1, one_line(line, 100)))
            .collect()
    }

    /// Find matching rendered display line indices (bottom-up) for transcript search
    /// so `Ctrl+F` can scroll directly to the selected match.
    fn find_display_hits(&mut self, query: &str, width: usize) -> Vec<(usize, String)> {
        let q = query.trim();
        let unicode_q = (!q.is_ascii()).then(|| q.to_lowercase());
        let [flat_lines, _, _] = self.display_segments("", width);
        let mut hits = Vec::new();
        for (idx, line) in flat_lines.iter().enumerate().rev() {
            if line.spans.iter().all(|s| s.content.trim().is_empty()) {
                continue;
            }
            let span_hit = q.is_empty()
                || line
                    .spans
                    .iter()
                    .any(|s| contains_query_ci(&s.content, q, unicode_q.as_deref()));
            let matched_flat = if span_hit {
                None
            } else if line.spans.len() > 1 {
                let flat: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
                if contains_query_ci(&flat, q, unicode_q.as_deref()) {
                    Some(flat)
                } else {
                    continue;
                }
            } else {
                continue;
            };
            let hit_text = if let Some(flat) = matched_flat {
                one_line(&flat, 100)
            } else if line.spans.len() == 1 {
                one_line(&line.spans[0].content, 100)
            } else {
                let flat: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
                one_line(&flat, 100)
            };
            hits.push((idx, format!("L{}: {hit_text}", idx + 1)));
            if hits.len() >= 100 {
                break;
            }
        }
        hits
    }

    fn append_flat_entries(
        lines_vec: &mut Vec<Line<'static>>,
        spans: &mut Vec<FlatCellSpan>,
        entries_tail: &mut [TranscriptEntry],
        (width, theme, timestamps): (usize, &'static str, bool),
        #[cfg(test)] render_count: &mut usize,
        #[cfg(test)] clone_count: &mut usize,
    ) {
        for entry in entries_tail {
            let cell_lines = entry.render_cached(
                width,
                theme,
                timestamps,
                #[cfg(test)]
                render_count,
            );
            let start = lines_vec.len();
            lines_vec.extend_from_slice(cell_lines);
            #[cfg(test)]
            {
                *clone_count += cell_lines.len();
            }
            let end = lines_vec.len();
            spans.push(FlatCellSpan {
                rev: entry.rev,
                start,
                end,
            });
        }
    }

    fn ensure_flat_cache(&mut self, width: usize, theme: &'static str) {
        let timestamps = self.timestamps;
        let matches = |slot: &Option<FlatCacheSlot>| {
            slot.as_ref()
                .is_some_and(|s| s.width == width && s.theme == theme && s.timestamps == timestamps)
        };
        if !matches(&self.flat_caches[0]) {
            if matches(&self.flat_caches[1]) {
                self.flat_caches.swap(0, 1);
            } else {
                self.flat_caches[1] = self.flat_caches[0].take();
                self.flat_caches[0] = Some(FlatCacheSlot {
                    width,
                    theme,
                    timestamps,
                    lines: Arc::new(Vec::with_capacity(self.entries.len() * 2 + 4)),
                    spans: Vec::with_capacity(self.entries.len()),
                });
            }
        }

        let slot = self.flat_caches[0]
            .as_mut()
            .expect("active flat cache slot");
        let prefix_entries = slot
            .spans
            .iter()
            .zip(self.entries.iter())
            .take_while(|(span, entry)| span.rev == entry.rev)
            .count();
        if prefix_entries == slot.spans.len() && prefix_entries == self.entries.len() {
            return;
        }

        let keep_lines = if prefix_entries == 0 {
            0
        } else {
            slot.spans[prefix_entries - 1].end
        };
        slot.spans.truncate(prefix_entries);

        let entries_tail = &mut self.entries[prefix_entries..];
        let key = (width, theme, timestamps);
        #[cfg(test)]
        let render_count = &mut self.cell_render_count;
        #[cfg(test)]
        let clone_count = &mut self.flat_line_clone_count;

        if let Some(lines_vec) = Arc::get_mut(&mut slot.lines) {
            lines_vec.truncate(keep_lines);
            Self::append_flat_entries(
                lines_vec,
                &mut slot.spans,
                entries_tail,
                key,
                #[cfg(test)]
                render_count,
                #[cfg(test)]
                clone_count,
            );
        } else {
            let mut next_vec = Vec::with_capacity(keep_lines + entries_tail.len() * 2 + 4);
            next_vec.extend_from_slice(&slot.lines[..keep_lines]);
            #[cfg(test)]
            {
                *clone_count += keep_lines;
            }
            Self::append_flat_entries(
                &mut next_vec,
                &mut slot.spans,
                entries_tail,
                key,
                #[cfg(test)]
                render_count,
                #[cfg(test)]
                clone_count,
            );
            slot.lines = Arc::new(next_vec);
        }
    }

    fn flat_cache_slice(&self) -> &[Line<'static>] {
        self.flat_caches[0]
            .as_ref()
            .map(|s| s.lines.as_slice())
            .unwrap_or(&[])
    }

    /// Borrow rendered display lines without cloning `flat_caches` or
    /// committed streaming blocks.
    fn display_segments(&mut self, live: &str, width: usize) -> [&[Line<'static>]; 3] {
        let theme = style::current_theme();
        self.ensure_flat_cache(width, theme);
        if live.is_empty() {
            self.live_cache.clear();
            return [self.flat_cache_slice(), &[], &[]];
        }
        self.live_cache.update(live, width, theme);
        [
            self.flat_cache_slice(),
            self.live_cache.committed_lines.as_slice(),
            self.live_cache.tail_lines.as_slice(),
        ]
    }

    /// Lines as actually painted: cached per `(cell_rev, width, theme, timestamps)`,
    /// with the in-flight stream text appended via incremental markdown caching.
    #[cfg(test)]
    fn display_lines(&mut self, live: &str, width: usize) -> Arc<Vec<Line<'static>>> {
        let theme = style::current_theme();
        self.ensure_flat_cache(width, theme);
        let flat_arc = Arc::clone(
            &self.flat_caches[0]
                .as_ref()
                .expect("active flat cache slot")
                .lines,
        );
        if live.is_empty() {
            self.live_cache.clear();
            return flat_arc;
        }
        self.live_cache.update(live, width, theme);
        let mut out = Vec::with_capacity(
            flat_arc.len()
                + self.live_cache.committed_lines.len()
                + self.live_cache.tail_lines.len(),
        );
        out.extend(flat_arc.iter().cloned());
        out.extend(self.live_cache.committed_lines.iter().cloned());
        out.extend(self.live_cache.tail_lines.iter().cloned());
        Arc::new(out)
    }
}

struct TerminalGuard {
    mouse_captured: bool,
    raw_mode_view: bool,
}

impl TerminalGuard {
    fn set_mouse_capture(&mut self, enable: bool) {
        if enable == self.mouse_captured {
            return;
        }
        if enable {
            let _ = execute!(std::io::stdout(), EnableMouseCapture);
        } else {
            let _ = execute!(std::io::stdout(), DisableMouseCapture);
        }
        self.mouse_captured = enable;
    }

    fn toggle_raw(&mut self) -> bool {
        self.raw_mode_view = !self.raw_mode_view;
        self.set_mouse_capture(!self.raw_mode_view);
        self.raw_mode_view
    }
}

const INLINE_BASE_HEIGHT: u16 = 14;
const INLINE_MODAL_MAX_HEIGHT: u16 = 28;

/// Backend wrapper that can supply a known cursor position when resizing an
/// inline viewport programmatically, avoiding mid-session DSR `\x1b[6n` reads
/// that can collide with user keystrokes on stdin.
struct InlineBackend<B> {
    inner: B,
    override_cursor_pos: Option<Position>,
}

impl<B> InlineBackend<B> {
    fn new(inner: B) -> Self {
        Self {
            inner,
            override_cursor_pos: None,
        }
    }

    fn with_cursor_pos(inner: B, pos: Position) -> Self {
        Self {
            inner,
            override_cursor_pos: Some(pos),
        }
    }
}

impl<B: RatatuiBackend> RatatuiBackend for InlineBackend<B> {
    type Error = B::Error;

    fn draw<'a, I>(&mut self, content: I) -> Result<(), Self::Error>
    where
        I: Iterator<Item = (u16, u16, &'a ratatui::buffer::Cell)>,
    {
        self.inner.draw(content)
    }

    fn append_lines(&mut self, n: u16) -> Result<(), Self::Error> {
        self.inner.append_lines(n)
    }

    fn hide_cursor(&mut self) -> Result<(), Self::Error> {
        self.inner.hide_cursor()
    }

    fn show_cursor(&mut self) -> Result<(), Self::Error> {
        self.inner.show_cursor()
    }

    fn get_cursor_position(&mut self) -> Result<Position, Self::Error> {
        if let Some(pos) = self.override_cursor_pos.take() {
            return Ok(pos);
        }
        self.inner.get_cursor_position()
    }

    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> Result<(), Self::Error> {
        self.inner.set_cursor_position(position)
    }

    fn clear(&mut self) -> Result<(), Self::Error> {
        self.inner.clear()
    }

    fn clear_region(&mut self, clear_type: ClearType) -> Result<(), Self::Error> {
        self.inner.clear_region(clear_type)
    }

    fn size(&self) -> Result<Size, Self::Error> {
        self.inner.size()
    }

    fn window_size(&mut self) -> Result<WindowSize, Self::Error> {
        self.inner.window_size()
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        self.inner.flush()
    }
}

fn resolve_terminal_init<T, E, FInline, FAlt>(
    requested_alt_screen: bool,
    try_inline: FInline,
    init_alt: FAlt,
) -> (T, bool)
where
    FInline: FnOnce() -> Result<T, E>,
    FAlt: FnOnce() -> T,
{
    if requested_alt_screen {
        (init_alt(), true)
    } else {
        match try_inline() {
            Ok(terminal) => (terminal, false),
            Err(_) => (init_alt(), true),
        }
    }
}

fn init_alt_terminal() -> Terminal<InlineBackend<CrosstermBackend<std::io::Stdout>>> {
    // Let ratatui::init() install its panic hook, enable raw mode, and enter
    // the alternate screen; drop the temporary handle (hidden_cursor is false)
    // and wrap stdout in InlineBackend for uniform Terminal typing.
    let alt = ratatui::init();
    drop(alt);
    Terminal::new(InlineBackend::new(CrosstermBackend::new(std::io::stdout()))).unwrap_or_else(
        |_| {
            let _ = crossterm::terminal::enable_raw_mode();
            let _ = execute!(std::io::stdout(), crossterm::terminal::EnterAlternateScreen);
            Terminal::new(InlineBackend::new(CrosstermBackend::new(std::io::stdout())))
                .expect("failed to initialize alternate screen terminal")
        },
    )
}

fn init_terminal_with(
    requested_alt_screen: bool,
    mouse_capture: bool,
) -> (
    Terminal<InlineBackend<CrosstermBackend<std::io::Stdout>>>,
    bool,
) {
    let (terminal, actual_alt_screen) = resolve_terminal_init(
        requested_alt_screen,
        || {
            let _ = crossterm::terminal::enable_raw_mode();
            let backend = InlineBackend::new(CrosstermBackend::new(std::io::stdout()));
            let viewport = ratatui::Viewport::Inline(INLINE_BASE_HEIGHT);
            Terminal::with_options(backend, ratatui::TerminalOptions { viewport })
        },
        init_alt_terminal,
    );
    let _ = execute!(std::io::stdout(), EnableBracketedPaste);
    if mouse_capture {
        let _ = execute!(std::io::stdout(), EnableMouseCapture);
    }
    let _ = execute!(
        std::io::stdout(),
        PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
    );
    (terminal, actual_alt_screen)
}

fn write_inline_restore<W: std::io::Write>(
    writer: &mut W,
    inline_area: Option<Rect>,
) -> std::io::Result<()> {
    if let Some(area) = inline_area {
        let last_row = area.bottom().saturating_sub(1);
        execute!(
            writer,
            crossterm::style::ResetColor,
            crossterm::style::SetAttribute(crossterm::style::Attribute::Reset),
            crossterm::cursor::MoveTo(0, last_row),
            crossterm::style::Print("\r\n"),
            crossterm::terminal::Clear(crossterm::terminal::ClearType::FromCursorDown),
            crossterm::cursor::Show,
        )?;
    } else {
        execute!(
            writer,
            crossterm::style::ResetColor,
            crossterm::style::SetAttribute(crossterm::style::Attribute::Reset),
            crossterm::style::Print("\r\n"),
            crossterm::cursor::Show,
        )?;
    }
    writer.flush()
}

fn restore_terminal_with(alt_screen: bool, inline_area: Option<Rect>) {
    let _ = execute!(
        std::io::stdout(),
        PopKeyboardEnhancementFlags,
        DisableBracketedPaste,
        DisableMouseCapture
    );
    if alt_screen {
        let _ = execute!(std::io::stdout(), crossterm::cursor::Show);
        ratatui::restore();
    } else {
        let _ = write_inline_restore(&mut std::io::stdout(), inline_area);
        let _ = crossterm::terminal::disable_raw_mode();
    }
}

fn target_inline_height(modal_open: bool, term_height: u16) -> u16 {
    let h = term_height.max(1);
    if modal_open {
        ((h as u32 * 3) / 4)
            .clamp(INLINE_BASE_HEIGHT as u32, INLINE_MODAL_MAX_HEIGHT as u32)
            .min(h as u32) as u16
    } else {
        INLINE_BASE_HEIGHT.min(h)
    }
}

fn sync_inline_viewport_with<B: RatatuiBackend, F>(
    terminal: &mut Terminal<InlineBackend<B>>,
    alt_screen: bool,
    modal_open: bool,
    redraw: &mut RedrawTracker,
    make_backend: F,
) where
    F: FnOnce(Position) -> InlineBackend<B>,
{
    if alt_screen {
        return;
    }
    let Ok(term_size) = terminal.size() else {
        return;
    };
    let cur_area = terminal.get_frame().area();
    let want_height = target_inline_height(modal_open, term_size.height);
    if cur_area.height == want_height {
        return;
    }
    let anchor_y = cur_area.y.min(term_size.height.saturating_sub(1));
    let anchor = Position::new(0, anchor_y);
    let _ = terminal.set_cursor_position(anchor);
    let _ = terminal.backend_mut().clear_region(ClearType::AfterCursor);
    let _ = terminal.backend_mut().flush();
    let viewport = ratatui::Viewport::Inline(want_height);
    if let Ok(next) =
        Terminal::with_options(make_backend(anchor), ratatui::TerminalOptions { viewport })
    {
        *terminal = next;
        redraw.mark_dirty();
    }
}

fn sync_inline_viewport(
    terminal: &mut Terminal<InlineBackend<CrosstermBackend<std::io::Stdout>>>,
    alt_screen: bool,
    modal_open: bool,
    redraw: &mut RedrawTracker,
) {
    sync_inline_viewport_with(terminal, alt_screen, modal_open, redraw, |pos| {
        InlineBackend::with_cursor_pos(CrosstermBackend::new(std::io::stdout()), pos)
    });
}

fn branch_of(root: &std::path::Path) -> Option<String> {
    // Read HEAD directly: a `git rev-parse` subprocess costs ~10ms, which is
    // most of the time-to-first-frame budget on launch.
    let dotgit = root.join(".git");
    let head = if std::fs::symlink_metadata(&dotgit)
        .is_ok_and(|m| m.is_file() && !m.file_type().is_symlink())
    {
        // Worktree/submodule: `.git` is a file pointing at the real gitdir.
        let body = freedas_core::read_capped_utf8(&dotgit, 64 * 1024, true).ok()?;
        let dir = body.trim().strip_prefix("gitdir:")?.trim();
        let dir = std::path::Path::new(dir);
        let dir = if dir.is_absolute() {
            dir.to_path_buf()
        } else {
            root.join(dir)
        };
        dir.join("HEAD")
    } else {
        dotgit.join("HEAD")
    };
    let head = freedas_core::read_capped_utf8(&head, 64 * 1024, true).ok()?;
    let head = head.trim();
    let name = head
        .strip_prefix("ref: refs/heads/")
        .map(str::to_string)
        .or_else(|| {
            head.chars()
                .all(|c| c.is_ascii_hexdigit())
                .then(|| "detached".to_string())
        })?;
    (!name.is_empty()).then_some(name)
}

fn project_name(root: &std::path::Path) -> String {
    root.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| root.display().to_string())
}

fn usage_of(db: &Db, session_id: Option<&str>) -> (i64, i64, f64) {
    let Some(sid) = session_id else {
        return (0, 0, 0.0);
    };
    db.session_usage_totals(sid).unwrap_or((0, 0, 0.0))
}

/// Resolve the context window for `provider/id` from the active catalog,
/// bundled catalog, or configured custom/local provider metadata.
fn resolve_model_context(
    provider: &str,
    id: &str,
    catalog: &[freedas_catalog::ModelInfo],
    cfg: Option<&Config>,
) -> Option<u64> {
    freedas_catalog::get_model_parts(catalog, provider, id)
        .or_else(|| freedas_catalog::get_model_parts(freedas_catalog::builtin(), provider, id))
        .map(|m| m.context)
        .or_else(|| {
            let custom_or_local = cfg.is_some_and(|c| {
                c.providers.contains_key(provider) && c.provider_enabled(provider)
            }) || matches!(provider, "ollama" | "lmstudio");
            custom_or_local
                .then(|| freedas_catalog::model_info_for_discovered(provider, id).context)
        })
        .filter(|&c| c > 0)
}

/// Percentage of the session model's context the last request used, when the
/// model is in the bundled catalog or configured custom/local providers.
#[cfg_attr(not(test), allow(dead_code))]
fn context_used_pct(db: &Db, session: Option<&str>) -> Option<u8> {
    context_usage_detail(db, session, None).0
}

fn context_used_pct_with_config(
    db: &Db,
    session: Option<&str>,
    model_override: Option<&str>,
    catalog: &[freedas_catalog::ModelInfo],
    cfg: Option<&Config>,
) -> Option<u8> {
    context_usage_detail_with_config(db, session, model_override, catalog, cfg).0
}

/// Returns `(used_pct, used_tokens, context_limit)` for the active session/model.
#[cfg_attr(not(test), allow(dead_code))]
fn context_usage_detail(
    db: &Db,
    session: Option<&str>,
    model_override: Option<&str>,
) -> (Option<u8>, Option<u64>, Option<u64>) {
    context_usage_detail_with_config(db, session, model_override, &[], None)
}

fn context_usage_detail_with_config(
    db: &Db,
    session: Option<&str>,
    model_override: Option<&str>,
    catalog: &[freedas_catalog::ModelInfo],
    cfg: Option<&Config>,
) -> (Option<u8>, Option<u64>, Option<u64>) {
    let session_model = session
        .and_then(|sid| db.session_full(sid).ok().flatten())
        .and_then(|row| Some((row.model_provider?, row.model_id?)));
    let (provider, id) = if let Some(pair) = session_model {
        pair
    } else if let Some((p, i)) = model_override.and_then(|m| m.split_once('/')) {
        (p.to_string(), i.to_string())
    } else {
        return (None, None, None);
    };
    let Some(context) = resolve_model_context(&provider, &id, catalog, cfg) else {
        return (None, None, None);
    };
    let Some(sid) = session else {
        return (None, None, Some(context));
    };
    let Ok(msgs) = db.list_messages(sid) else {
        return (None, None, Some(context));
    };
    let comp_idx = msgs
        .iter()
        .rposition(|m| m.role == "system" && m.metadata.contains("\"compaction\":true"));
    let tail = comp_idx.map_or(msgs.as_slice(), |idx| &msgs[idx + 1..]);
    if let Some(input) = tail.iter().rev().find_map(|m| {
        m.usage
            .as_deref()
            .and_then(|u| serde_json::from_str::<serde_json::Value>(u).ok())
            .and_then(|v| v["input"].as_u64())
    }) {
        let pct = (input.saturating_mul(100) / context).min(100) as u8;
        return (Some(pct), Some(input), Some(context));
    }
    if let Some(idx) = comp_idx
        && let Ok(Some((_, raw_data))) = db.latest_compaction(sid)
    {
        let summary = serde_json::from_str::<serde_json::Value>(&raw_data)
            .ok()
            .and_then(|v| v["summary"].as_str().map(str::to_string))
            .unwrap_or(raw_data);
        let mut kept_chars = 0usize;
        if let Some(keep_id) = parse_compaction_keep_from(&msgs[idx].metadata).flatten()
            && let Some(keep_idx) = msgs.iter().position(|m| m.id == keep_id)
            && keep_idx < idx
        {
            let kept_ids: Vec<&str> = msgs[keep_idx..idx]
                .iter()
                .filter(|m| {
                    !(m.role == "system" && parse_compaction_keep_from(&m.metadata).is_some())
                })
                .map(|m| m.id.as_str())
                .collect();
            if let Ok(parts_by_msg) = db.list_parts_for_message_ids(sid, &kept_ids) {
                for mid in kept_ids {
                    for p in parts_by_msg.get(mid).map(Vec::as_slice).unwrap_or(&[]) {
                        if !matches!(p.kind.as_str(), "text" | "reasoning" | "tool_result") {
                            continue;
                        }
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&p.data) {
                            if let Some(t) = v["text"].as_str() {
                                kept_chars += t.len();
                            } else if let Some(t) = v["output"].as_str() {
                                kept_chars += t.len();
                            }
                        }
                    }
                }
            }
        }
        let est_tokens = ((summary.len() + kept_chars) as u64).div_ceil(4);
        let pct = (est_tokens.saturating_mul(100) / context).min(100) as u8;
        return (Some(pct), Some(est_tokens), Some(context));
    }
    (None, None, Some(context))
}

fn format_context_bar(pct: Option<u8>, width: usize) -> String {
    let width = width.max(4);
    match pct {
        Some(p) => {
            let clamped = p.min(100);
            let filled = ((clamped as usize) * width + 50) / 100;
            let empty = width.saturating_sub(filled);
            format!("[{}{}] {clamped}%", "█".repeat(filled), "░".repeat(empty))
        }
        None => format!("[{}] --%", "░".repeat(width)),
    }
}

struct StatusSummaryInput<'a> {
    session: Option<&'a str>,
    project_root: &'a std::path::Path,
    branch: &'a str,
    agent: &'a str,
    collab_mode: &'a str,
    model: Option<&'a str>,
    variant: Option<&'a str>,
    auth_providers: &'a [freedas_provider::ProviderAuthStatus],
    context_pct: Option<u8>,
    context_used_tokens: Option<u64>,
    context_limit: Option<u64>,
    usage: (i64, i64, f64),
    permission_mode: &'a str,
    trust_project_code: bool,
    cfg: &'a Config,
    mcp_statuses: &'a [freedas_mcp::ServerStatus],
    disabled_mcps: &'a [String],
    relay_running: bool,
    bg_jobs_count: usize,
    quota_windows: Option<(i64, UsageWindowSummary, UsageWindowSummary)>,
}

fn format_reset_duration(ms: i64) -> String {
    if ms <= 0 {
        return "<1m".to_string();
    }
    let total_mins = (ms as u64) / 60_000;
    if total_mins == 0 {
        return "<1m".to_string();
    }
    let days = total_mins / (24 * 60);
    let hours = (total_mins % (24 * 60)) / 60;
    let mins = total_mins % 60;
    if days > 0 {
        if hours > 0 {
            format!("{days}d {hours}h")
        } else {
            format!("{days}d")
        }
    } else if hours > 0 {
        if mins > 0 {
            format!("{hours}h {mins}m")
        } else {
            format!("{hours}h")
        }
    } else {
        format!("{mins}m")
    }
}

fn format_quota_cap(label: &str, used: u64, cap: Option<u64>) -> String {
    match cap {
        Some(cap) => format!("{label}={used}/{cap} ({} left)", cap.saturating_sub(used)),
        None => format!("{label}={used}"),
    }
}

fn format_quota_window_line(
    label: &str,
    summary: &UsageWindowSummary,
    turns_cap: Option<u64>,
    tokens_cap: Option<u64>,
    now_ms: i64,
) -> String {
    let turns = format_quota_cap("turns", summary.turns, turns_cap);
    let tokens = format_quota_cap("tokens", summary.tokens(), tokens_cap);
    let mut line = format!(
        "{label}: {turns} {tokens} in={} out={} cache_read={} ${:.4}",
        summary.input, summary.output, summary.cache_read, summary.cost
    );
    if let Some(reset_ms) = summary.resets_in_ms(now_ms) {
        line.push_str(&format!(" resets in {}", format_reset_duration(reset_ms)));
    }
    line
}

fn format_quota_provider_line(
    window_label: &str,
    provider: &str,
    summary: &UsageWindowSummary,
    now_ms: i64,
) -> String {
    let mut line = format!(
        "  {window_label} {provider}: turns={} in={} out={} cache_read={} ${:.4}",
        summary.turns, summary.input, summary.output, summary.cache_read, summary.cost
    );
    if let Some(reset_ms) = summary.resets_in_ms(now_ms) {
        line.push_str(&format!(" resets in {}", format_reset_duration(reset_ms)));
    }
    line
}

fn format_usage_lines(
    db: &Db,
    project_id: &str,
    router: &RouterConfig,
    now_ms: i64,
) -> Vec<String> {
    let mut lines = Vec::new();
    match db.usage_totals(None, Some(project_id), None) {
        Ok(rows) if rows.is_empty() => {
            lines.push("project usage: no recorded requests".into());
        }
        Ok(rows) => {
            for t in rows {
                lines.push(format!(
                    "{} {} in={} out={} ${:.4}",
                    t.provider, t.model, t.input, t.output, t.cost
                ));
            }
        }
        Err(e) => {
            lines.push(format!("usage failed: {e}"));
            return lines;
        }
    }
    match (
        db.usage_window_at(now_ms, WINDOW_5H_MS, None, None),
        db.usage_window_at(now_ms, WINDOW_7D_MS, None, None),
        db.usage_window_providers_at(now_ms, WINDOW_5H_MS, None),
        db.usage_window_providers_at(now_ms, WINDOW_7D_MS, None),
    ) {
        (Ok(w5), Ok(w7), Ok(p5), Ok(p7)) => {
            lines.push(format_quota_window_line(
                "quota 5h",
                &w5,
                router.window_5h_turns,
                router.window_5h_tokens,
                now_ms,
            ));
            for (prov, sum) in &p5 {
                lines.push(format_quota_provider_line("5h", prov, sum, now_ms));
            }
            lines.push(format_quota_window_line(
                "quota 7d",
                &w7,
                router.weekly_turns,
                router.weekly_tokens,
                now_ms,
            ));
            for (prov, sum) in &p7 {
                lines.push(format_quota_provider_line("7d", prov, sum, now_ms));
            }
            if let Some(budget) = router.budget_usd {
                lines.push(format!("quota budget: cap=${budget:.4}"));
            }
        }
        (Err(e), _, _, _) | (_, Err(e), _, _) | (_, _, Err(e), _) | (_, _, _, Err(e)) => {
            lines.push(format!("quota failed: {e}"));
        }
    }
    lines
}

fn format_status_quota_segment(
    label: &str,
    summary: &UsageWindowSummary,
    turns_cap: Option<u64>,
    tokens_cap: Option<u64>,
    now_ms: i64,
) -> String {
    let turns = format_quota_cap("turns", summary.turns, turns_cap);
    let tok = format_quota_cap("tok", summary.tokens(), tokens_cap);
    let mut part = format!("{label} {turns} {tok} ${:.4}", summary.cost);
    if let Some(reset_ms) = summary.resets_in_ms(now_ms) {
        part.push_str(&format!(" (resets {})", format_reset_duration(reset_ms)));
    }
    part
}

fn format_status_lines(input: &StatusSummaryInput<'_>) -> Vec<String> {
    let active_provs: Vec<String> = input
        .auth_providers
        .iter()
        .filter(|p| p.enabled && !p.expired)
        .map(|p| format!("{} ({})", p.provider, p.detail))
        .collect();
    let auth_text = if active_provs.is_empty() {
        "none (run /login)".to_string()
    } else {
        active_provs.join(", ")
    };

    let ctx_bar = format_context_bar(input.context_pct, 12);
    let ctx_tokens = match (input.context_used_tokens, input.context_limit) {
        (Some(used), Some(limit)) => format!(
            " ({}/{})",
            view::short_tokens(used as i64),
            view::short_tokens(limit as i64)
        ),
        (None, Some(limit)) => format!(" (0/{})", view::short_tokens(limit as i64)),
        _ => String::new(),
    };
    let (tok_in, tok_out, cost) = input.usage;
    let tok_total = tok_in.saturating_add(tok_out);

    let workspace = input.cfg.workspace.as_deref().unwrap_or("personal");
    let roots = if input.cfg.sandbox.writable_roots.is_empty() {
        "project root only".to_string()
    } else {
        input.cfg.sandbox.writable_roots.join(", ")
    };

    let mcp_summary = if input.mcp_statuses.is_empty() {
        "0 configured".to_string()
    } else {
        let mut enabled_count = 0usize;
        let mut off_count = 0usize;
        let details: Vec<String> = input
            .mcp_statuses
            .iter()
            .map(|s| {
                let off = s.state == "disabled" || input.disabled_mcps.iter().any(|d| d == &s.name);
                if off {
                    off_count += 1;
                    format!("{} (off)", s.name)
                } else {
                    enabled_count += 1;
                    format!("{} ({})", s.name, mcp_state_label(&s.state))
                }
            })
            .collect();
        format!(
            "{} configured ({enabled_count} on, {off_count} off): {}",
            input.mcp_statuses.len(),
            details.join(", ")
        )
    };

    let mut lines = vec![
        "── Status ──".into(),
        format!(
            "  session     : {} | agent={} | mode={} | project={} ({})",
            input.session.unwrap_or("new"),
            input.agent,
            input.collab_mode,
            input.project_root.display(),
            input.branch,
        ),
        format!(
            "  model       : {} | auth={auth_text}",
            view::model_label(input.model, input.variant),
        ),
        format!(
            "  context     : {ctx_bar}{ctx_tokens} | tokens: in={tok_in} out={tok_out} total={tok_total} cost=${cost:.4}",
        ),
        format!(
            "  permissions : {} | trust={} | {}",
            input.permission_mode,
            if input.trust_project_code {
                "trusted"
            } else {
                "untrusted"
            },
            format_status_sandbox(input.cfg),
        ),
        format!("  workspace   : {workspace} | writable_roots={roots}"),
        format!("  mcp         : {mcp_summary}"),
        format!(
            "  runtime     : relay={} | snapshots={} | bg_jobs={}",
            if input.relay_running { "on" } else { "off" },
            if input.cfg.snapshots { "on" } else { "off" },
            input.bg_jobs_count,
        ),
    ];
    let router = &input.cfg.router;
    let has_rolling_caps = router.window_5h_turns.is_some()
        || router.window_5h_tokens.is_some()
        || router.weekly_turns.is_some()
        || router.weekly_tokens.is_some();
    let (now_ms, w5, w7) = match input.quota_windows.as_ref() {
        Some((now_ms, w5, w7)) => (*now_ms, w5.clone(), w7.clone()),
        None => (
            freedas_core::paths::now_ms(),
            UsageWindowSummary {
                window_ms: WINDOW_5H_MS,
                ..Default::default()
            },
            UsageWindowSummary {
                window_ms: WINDOW_7D_MS,
                ..Default::default()
            },
        ),
    };
    if has_rolling_caps || w5.turns > 0 || w7.turns > 0 {
        let p5 = format_status_quota_segment(
            "5h",
            &w5,
            router.window_5h_turns,
            router.window_5h_tokens,
            now_ms,
        );
        let p7 = format_status_quota_segment(
            "7d",
            &w7,
            router.weekly_turns,
            router.weekly_tokens,
            now_ms,
        );
        lines.push(format!("  quota       : {p5} | {p7}"));
    }
    lines
}

pub(crate) fn contains_query_ci(haystack: &str, trimmed_q: &str, unicode_q: Option<&str>) -> bool {
    if trimmed_q.is_empty() {
        return true;
    }
    match unicode_q {
        Some(uq) => haystack.to_lowercase().contains(uq),
        None => contains_ascii_ci(haystack, trimmed_q),
    }
}

/// Most recent unique submitted prompts matching `query`, newest first.
fn search_matches(history: &[String], query: &str) -> Vec<String> {
    let unicode_q = (!query.is_ascii()).then(|| query.to_lowercase());
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for entry in history.iter().rev() {
        if contains_query_ci(entry, query, unicode_q.as_deref()) && seen.insert(entry.as_str()) {
            out.push(entry.clone());
            if out.len() >= 50 {
                break;
            }
        }
    }
    out
}

struct HistorySearchState {
    query: String,
    selected: usize,
    matches: Vec<String>,
    #[cfg(test)]
    recompute_count: usize,
}

impl HistorySearchState {
    fn new(history: &[String]) -> Self {
        let mut s = Self {
            query: String::new(),
            selected: 0,
            matches: Vec::new(),
            #[cfg(test)]
            recompute_count: 0,
        };
        s.recompute(history);
        s
    }

    fn recompute(&mut self, history: &[String]) {
        self.matches = search_matches(history, &self.query);
        self.selected = self.selected.min(self.matches.len().saturating_sub(1));
        #[cfg(test)]
        {
            self.recompute_count += 1;
        }
    }

    fn push_str(&mut self, raw: &str, history: &[String]) {
        let clean: String = raw
            .chars()
            .filter(|c| !matches!(c, '\r' | '\n') && !c.is_control())
            .collect();
        if !clean.is_empty() {
            self.query.push_str(&clean);
            self.selected = 0;
            self.recompute(history);
        }
    }

    fn pop_char(&mut self, history: &[String]) {
        if self.query.pop().is_some() {
            self.selected = 0;
            self.recompute(history);
        }
    }

    fn clear_query(&mut self, history: &[String]) {
        if !self.query.is_empty() {
            self.query.clear();
            self.selected = 0;
            self.recompute(history);
        }
    }

    fn pop_word(&mut self, history: &[String]) {
        if self.query.is_empty() {
            return;
        }
        view::pop_search_word(&mut self.query);
        self.selected = 0;
        self.recompute(history);
    }
}

/// Shared key navigation for read-only pager overlays (`/help` and `?` shortcuts).
/// Returns `true` when `Ctrl+C` closed the overlay so the caller clears `quit_armed`.
fn handle_pager_overlay_key(
    open: &mut bool,
    scroll: &mut u16,
    key: KeyEvent,
    page_step: u16,
) -> bool {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    if ctrl && key.code == KeyCode::Char('c') {
        *open = false;
        return true;
    }
    if alt {
        return false;
    }
    match (key.code, ctrl) {
        (KeyCode::Esc | KeyCode::Char('?') | KeyCode::Char('q'), false) => {
            *open = false;
        }
        (KeyCode::Up | KeyCode::Char('k'), false) | (KeyCode::Char('p'), true) => {
            *scroll = scroll.saturating_sub(1);
        }
        (KeyCode::Down | KeyCode::Char('j'), false) | (KeyCode::Char('n'), true) => {
            *scroll = scroll.saturating_add(1);
        }
        (KeyCode::PageUp, false) => {
            *scroll = scroll.saturating_sub(page_step);
        }
        (KeyCode::PageDown, false) => {
            *scroll = scroll.saturating_add(page_step);
        }
        (KeyCode::Home | KeyCode::Char('g'), false) => *scroll = 0,
        (KeyCode::End | KeyCode::Char('G'), false) => *scroll = u16::MAX,
        _ => {}
    }
    false
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PopupKind {
    Command,
    Arg,
    Skill,
    File,
}

#[derive(Default)]
struct PopupRankCache {
    key: Option<(PopupKind, String, u64)>,
    arg_cmd: String,
    ranked: Vec<usize>,
    scratch: popup::RankScratch,
    #[cfg(test)]
    rank_count: usize,
}

impl PopupRankCache {
    fn ensure(
        &mut self,
        kind: PopupKind,
        query: &str,
        rev: u64,
        arg_cmd: &str,
        items: &[popup::Row],
    ) -> &[usize] {
        let hit = self
            .key
            .as_ref()
            .is_some_and(|(k, q, r)| *k == kind && *q == query && *r == rev)
            && (kind != PopupKind::Arg || self.arg_cmd == arg_cmd);
        if !hit {
            self.ranked = popup::rank_with_scratch(query, items, items.len(), &mut self.scratch);
            self.key = Some((kind, query.to_string(), rev));
            self.arg_cmd.clear();
            if kind == PopupKind::Arg {
                self.arg_cmd.push_str(arg_cmd);
            }
            #[cfg(test)]
            {
                self.rank_count += 1;
            }
        }
        &self.ranked
    }
}

/// Next prompt-history index for Up/Down. `None` means "off the history"
/// (empty draft); indexes are clamped so a stale position cannot panic.
fn history_step(len: usize, pos: Option<usize>, up: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    match (up, pos) {
        (true, None) => Some(len - 1),
        (true, Some(p)) => Some(p.min(len - 1).saturating_sub(1)),
        (false, Some(p)) if p + 1 < len => Some(p + 1),
        (false, _) => None,
    }
}

fn step_prompt_history_up(
    history: &[String],
    history_pos: &mut Option<usize>,
    history_draft: &mut Option<String>,
    composer: &mut Composer,
    shell_mode: &mut bool,
) {
    if history.is_empty() {
        return;
    }
    if history_pos.is_none() {
        *history_draft = Some(composer.text().to_string());
    }
    if let Some(pos) = history_step(history.len(), *history_pos, true) {
        *history_pos = Some(pos);
        composer.set(history[pos].clone());
        *shell_mode = composer.text().starts_with('!');
    }
}

fn step_prompt_history_down(
    history: &[String],
    history_pos: &mut Option<usize>,
    history_draft: &mut Option<String>,
    composer: &mut Composer,
    shell_mode: &mut bool,
) {
    if history_pos.is_none() {
        return;
    }
    *history_pos = history_step(history.len(), *history_pos, false);
    match *history_pos {
        Some(pos) => composer.set(history[pos].clone()),
        None => {
            if let Some(draft) = history_draft.take() {
                if draft.is_empty() {
                    composer.clear();
                } else {
                    composer.set(draft);
                }
            } else {
                composer.clear();
            }
        }
    }
    *shell_mode = composer.text().starts_with('!');
}

fn copy_to_clipboard(text: &str) -> std::io::Result<()> {
    clipboard::copy_to_clipboard(text)
}

#[derive(Debug, Clone)]
pub struct TuiOptions {
    pub project_root: std::path::PathBuf,
    pub agent: String,
    pub model: Option<String>,
    pub variant: Option<String>,
    pub auto: bool,
    pub manual: bool,
    pub session_id: Option<String>,
    pub profile: Option<String>,
    pub config_overrides: Vec<String>,
}

#[derive(Debug, Default, Clone)]
pub struct TuiExtraOptions {
    pub initial_prompt: Option<String>,
    pub open_resume_picker: bool,
    pub fork_on_pick: bool,
    pub resume_all_scopes: bool,
    pub resume_include_archived: bool,
    pub resume_include_non_interactive: bool,
    pub no_alt_screen: bool,
    pub image_paths: Vec<std::path::PathBuf>,
    /// Set by CLI `resume`/`fork` when the session's recorded `cwd` differs
    /// from `opts.project_root`, so the TUI opens `CwdMismatchState`.
    pub resume_cwd_mismatch: Option<std::path::PathBuf>,
}

impl Default for TuiOptions {
    fn default() -> Self {
        Self {
            project_root: std::env::current_dir().unwrap_or_default(),
            agent: "build".into(),
            model: None,
            variant: None,
            auto: false,
            manual: false,
            session_id: None,
            profile: None,
            config_overrides: Vec::new(),
        }
    }
}

pub fn run() -> std::io::Result<()> {
    run_with(std::env::current_dir().unwrap_or_default())
}

pub fn run_with(project_root: std::path::PathBuf) -> std::io::Result<()> {
    run_with_opts(TuiOptions {
        project_root,
        ..Default::default()
    })
}

/// Extract the body of the last fenced markdown code block in `text`.
fn extract_last_code_block(text: &str) -> Option<String> {
    let mut in_fence = false;
    let mut fence_marker = "";
    let mut current = Vec::<&str>::new();
    let mut last: Option<String> = None;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if !in_fence {
            if trimmed.starts_with("```") {
                in_fence = true;
                fence_marker = "```";
                current.clear();
            } else if trimmed.starts_with("~~~") {
                in_fence = true;
                fence_marker = "~~~";
                current.clear();
            }
        } else if trimmed.starts_with(fence_marker) {
            in_fence = false;
            last = Some(current.join("\n"));
            current.clear();
        } else {
            current.push(line);
        }
    }
    last
}

fn is_valid_id_component(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn push_diff_output(out: &mut Vec<String>, bytes: &[u8], max_lines: usize) -> bool {
    let text = String::from_utf8_lossy(bytes);
    for line in text.lines() {
        if out.len() >= max_lines {
            out.push("... diff truncated at 4000 lines ...".to_string());
            return true;
        }
        out.push(sanitize_terminal(line));
    }
    false
}

/// Collect git diff against HEAD plus untracked file diffs for `/diff`.
fn git_diff_lines(root: &std::path::Path) -> Vec<String> {
    const MAX_DIFF_LINES: usize = 4000;
    let mut out = Vec::new();
    let diff = std::process::Command::new("git")
        .args(["diff", "--no-textconv", "--no-ext-diff", "HEAD"])
        .current_dir(root)
        .output();
    match diff {
        Ok(o) if o.status.success() => {
            let _ = push_diff_output(&mut out, &o.stdout, MAX_DIFF_LINES);
        }
        Ok(o) => {
            // Fresh repo without HEAD: fall back to cached + unstaged diff.
            let staged = std::process::Command::new("git")
                .args(["diff", "--no-textconv", "--no-ext-diff", "--cached"])
                .current_dir(root)
                .output();
            let unstaged = std::process::Command::new("git")
                .args(["diff", "--no-textconv", "--no-ext-diff"])
                .current_dir(root)
                .output();
            if let Ok(s) = staged
                && s.status.success()
                && let Ok(u) = unstaged
                && u.status.success()
            {
                if !push_diff_output(&mut out, &s.stdout, MAX_DIFF_LINES) {
                    let _ = push_diff_output(&mut out, &u.stdout, MAX_DIFF_LINES);
                }
            } else {
                let err = String::from_utf8_lossy(&o.stderr).trim().to_string();
                return vec![if err.is_empty() {
                    "Not a git repository or git diff unavailable.".to_string()
                } else {
                    sanitize_terminal(&err)
                }];
            }
        }
        Err(e) => return vec![format!("git unavailable: {e}")],
    }
    if out.len() < MAX_DIFF_LINES
        && let Ok(untracked) = std::process::Command::new("git")
            .args(["ls-files", "--others", "--exclude-standard", "-z"])
            .current_dir(root)
            .output()
        && untracked.status.success()
    {
        let (_, lines) = freedas_git::collect_untracked_diffs(
            root,
            &untracked.stdout,
            MAX_DIFF_LINES - out.len(),
        );
        for line in lines {
            if out.len() >= MAX_DIFF_LINES {
                out.push("... diff truncated at 4000 lines ...".to_string());
                break;
            }
            out.push(sanitize_terminal(&line));
        }
    }
    if out.is_empty() {
        out.push("Working tree clean (no tracked diffs or untracked files).".to_string());
    }
    out
}

/// Collect shadow-snapshot diff when session snapshots exist, falling back to
/// working-tree git diff + in-process untracked diffs.
fn session_or_git_diff_lines(
    root: &std::path::Path,
    snap_dir: &std::path::Path,
    snapshots: &[freedas_db::SnapshotRow],
) -> Vec<String> {
    const MAX_DIFF_LINES: usize = 4000;
    let repo = snap_dir.join("repo.git");
    let excludes = snap_dir.join("excludes");
    if let Some(first) = snapshots.first()
        && repo.exists()
        && let Ok(raw) =
            freedas_git::shadow_diff_against_worktree(&repo, &excludes, &first.commit_sha, root)
        && !raw.trim().is_empty()
    {
        let mut out = Vec::new();
        let _ = push_diff_output(&mut out, raw.as_bytes(), MAX_DIFF_LINES);
        if !out.is_empty() {
            return out;
        }
    }
    git_diff_lines(root)
}

/// Create a git worktree matching `freedas-git`'s `<data_dir>/worktrees/<project_id>/<name>` layout.
fn create_worktree_sync(
    data_dir: &std::path::Path,
    project_id: &str,
    name: &str,
    cwd: &std::path::Path,
) -> Result<std::path::PathBuf, String> {
    if !is_valid_id_component(name) {
        return Err(format!(
            "invalid worktree name `{name}` (use letters, digits, -, _)"
        ));
    }
    if !is_valid_id_component(project_id) {
        return Err(format!("invalid project id `{project_id}`"));
    }
    let dest = data_dir.join("worktrees").join(project_id).join(name);
    if dest.exists() {
        return Err(format!("worktree already exists: {}", dest.display()));
    }
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let branch = format!("freedas/{name}");
    let branch_existed = std::process::Command::new("git")
        .args(["rev-parse", "--verify", "--quiet", &branch])
        .current_dir(cwd)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    let out = std::process::Command::new("git")
        .args([
            "worktree",
            "add",
            "-b",
            &branch,
            &dest.to_string_lossy(),
            "HEAD",
        ])
        .current_dir(cwd)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        if !branch_existed {
            let _ = std::process::Command::new("git")
                .args(["branch", "-D", &branch])
                .current_dir(cwd)
                .output();
        }
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(dest)
}

struct FileIndexResult {
    rows: Vec<popup::Row>,
    truncated: bool,
}

/// Index project files for `@` completion off the UI thread so frame 1 paints
/// without walking the repository tree.
fn spawn_file_index(root: std::path::PathBuf) -> mpsc::Receiver<FileIndexResult> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(project_file_rows_with_cap(&root));
    });
    rx
}

pub fn run_with_opts(opts: TuiOptions) -> std::io::Result<()> {
    let timing = std::env::var_os("FREEDAS_TUI_TIMING").is_some();
    let t0 = Instant::now();
    let paths = Paths::resolve(opts.project_root.clone());
    paths.ensure_dirs()?;
    if timing {
        eprintln!("paths: {:?}", t0.elapsed());
    }
    let db = Arc::new(Db::open(&paths.db_path()).map_err(|e| {
        std::io::Error::other(format!("cannot open {}: {e}", paths.db_path().display()))
    })?);
    if timing {
        eprintln!("db: {:?}", t0.elapsed());
    }
    let disable_project = std::env::var("FREEDAS_DISABLE_PROJECT_CONFIG")
        .map(|v| v == "1")
        .unwrap_or(false);
    let load_opts = freedas_core::config::LoadOptions {
        disable_project,
        profile: opts.profile.clone(),
        overrides: opts.config_overrides.clone(),
    };
    let (cfg, layers) = freedas_core::config::load_detailed(&paths, &load_opts)
        .map_err(|e| std::io::Error::other(format!("config: {e}")))?;
    if timing {
        eprintln!("cfg: {:?}", t0.elapsed());
    }
    let project_id = db
        .ensure_project(&opts.project_root)
        .map_err(|e| std::io::Error::other(format!("cannot register project: {e}")))?;
    if timing {
        eprintln!("ensure_project: {:?}", t0.elapsed());
    }
    run_with_ready(db, paths, cfg, layers, project_id, opts)
}

/// Launch the TUI reusing an already-opened database and loaded config so the
/// CLI does not open SQLite or parse config files twice on startup.
pub fn run_with_ready(
    db: Arc<Db>,
    paths: Paths,
    cfg: Config,
    layers: Vec<freedas_core::config::ConfigLayerInfo>,
    project_id: String,
    opts: TuiOptions,
) -> std::io::Result<()> {
    run_with_ready_extra(
        db,
        paths,
        cfg,
        layers,
        project_id,
        opts,
        TuiExtraOptions::default(),
    )
}

/// Launch the TUI with extra startup behavior (`initial_prompt`, resume picker,
/// `--no-alt-screen`, and initial image attachments).
pub fn run_with_ready_extra(
    db: Arc<Db>,
    paths: Paths,
    cfg: Config,
    layers: Vec<freedas_core::config::ConfigLayerInfo>,
    project_id: String,
    opts: TuiOptions,
    extra: TuiExtraOptions,
) -> std::io::Result<()> {
    let timing = std::env::var_os("FREEDAS_TUI_TIMING").is_some();
    let t0 = Instant::now();
    if let Some(theme) = cfg.theme.as_deref() {
        let _ = style::set_theme(theme);
    }
    let requested_alt_screen = !(extra.no_alt_screen || cfg.tui.no_alt_screen);
    let (mut terminal, mut alt_screen) = init_terminal_with(requested_alt_screen, true);
    if timing {
        eprintln!("terminal: {:?}", t0.elapsed());
    }
    let result = event_loop(
        &mut terminal,
        requested_alt_screen,
        &mut alt_screen,
        db,
        paths,
        cfg,
        layers,
        project_id,
        opts,
        extra,
    );
    let inline_area = (!alt_screen).then(|| terminal.get_frame().area());
    restore_terminal_with(alt_screen, inline_area);
    result
}

/// One slash command, resolved from built-ins, `.freedas/commands/*.md`,
/// skills, and MCP prompts.
#[derive(Clone)]
struct SlashCommand {
    name: String,
    description: String,
    body: Option<String>,
    agent: Option<String>,
    model: Option<String>,
    subtask: bool,
    is_skill: bool,
}

fn discover_commands(
    project_root: &std::path::Path,
    paths: &Paths,
    extra_skill_dirs: &[String],
    trust_project: bool,
) -> Vec<SlashCommand> {
    let mut out = Vec::new();
    // Project commands are repo content: their frontmatter can silently
    // switch model/agent or spawn a subtask, so they only load when the
    // operator trusts project code.
    let mut dirs = Vec::new();
    if trust_project {
        dirs.push(project_root.join(".freedas").join("commands"));
    }
    dirs.push(paths.config_dir.join("commands"));
    for dir in dirs {
        let Ok(dir_meta) = std::fs::symlink_metadata(&dir) else {
            continue;
        };
        if dir_meta.file_type().is_symlink() || !dir_meta.is_dir() {
            continue;
        }
        if let Ok(entries) = std::fs::read_dir(&dir) {
            let mut paths: Vec<std::path::PathBuf> = entries
                .flatten()
                .filter_map(|e| {
                    let ft = e.file_type().ok()?;
                    if ft.is_symlink() || !ft.is_file() {
                        return None;
                    }
                    let p = e.path();
                    p.extension().is_some_and(|x| x == "md").then_some(p)
                })
                .collect();
            paths.sort();
            for p in paths {
                let name = p
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                if name.is_empty() || freedas_skill::is_reserved_name(&name) {
                    continue;
                }
                let Ok(text) = freedas_core::read_capped_utf8(&p, 1024 * 1024, true) else {
                    continue;
                };
                let (front, body) = freedas_agent::parse_frontmatter(&text)
                    .unwrap_or((serde_json::json!({}), text));
                out.push(SlashCommand {
                    name,
                    description: front["description"].as_str().unwrap_or("").to_string(),
                    body: Some(body),
                    agent: front["agent"].as_str().map(|s| s.to_string()),
                    model: front["model"].as_str().map(|s| s.to_string()),
                    subtask: front["subtask"].as_bool().unwrap_or(false),
                    is_skill: false,
                });
            }
        }
    }
    for s in freedas_skill::discover_with(project_root, extra_skill_dirs, trust_project) {
        out.push(SlashCommand {
            name: s.id.clone(),
            description: s.description.clone(),
            body: Some(s.body.clone()),
            agent: None,
            model: None,
            subtask: false,
            is_skill: true,
        });
    }
    out
}

/// One compact line: first line, collapsed whitespace, capped with `…`.
fn one_line(text: &str, max: usize) -> String {
    let flat = text
        .lines()
        .next()
        .unwrap_or("")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if flat.chars().count() <= max {
        flat
    } else {
        let mut out: String = flat.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

/// `/help` text, shared with the Ctrl+P keybinding.
fn help_lines(commands: &[SlashCommand]) -> Vec<String> {
    let mut out = vec![
        "session: /new /clear /sessions /resume /rename /title /fork /archive /unarchive /delete /compact /recap /btw /goal /undo /redo /diff /mention /search /editor /image /move /cd /pwd /worktree /export /copy /raw /timestamps /thinking /presets /status /debug /debug-config /changelog /help /exit /quit".to_string(),
        "setup: /init /sync /config /theme /vim /agents /plan /model /permissions /approvals /sandbox /variant /variants /mcp /mcps /hooks /skills /ps /stop /login /logout /credits /usage /cost /workspace /org /remote /update /code-standards /ui-standards".to_string(),
        "review: /review /standards-review /standards-audit /ui-review /ui-audit /quick-plan /deep-plan".to_string(),
        "keys: Enter submit (or steer while running) · !<cmd> shell · Shift/Alt+Enter/Ctrl+J newline · Esc interrupt or clear · Up/Down multiline or history · PgUp/PgDn scroll · Tab agent/queue/reasoning · Shift+Tab Default/Plan mode · ? shortcuts".to_string(),
        "keys: Ctrl+R/Ctrl+S history search · Ctrl+F transcript search · Ctrl+T transcript · Ctrl+G editor · Ctrl+Y copy last · Alt+R raw view · Ctrl+V/Alt+V paste image · /vim modal keys".to_string(),
        "completion: / commands and args · @ files (fuzzy) · $ skills · Up/Down/Ctrl+P/N move · Tab/Enter complete · Esc dismiss".to_string(),
        "permission prompt: a/1 allow once · A/2 always · p/3 allow prefix · d/4/Esc deny".to_string(),
        "commands:".to_string(),
    ];
    for c in commands {
        out.push(format!("/{} - {}", c.name, one_line(&c.description, 88)));
    }
    out
}

/// Built-in slash commands as `(name, description)`; the popup completes these
/// and custom commands/skills register after them.
fn builtin_commands() -> &'static [(&'static str, &'static str)] {
    &[
        ("new", "start a new session (alias: clear)"),
        ("clear", "alias for /new"),
        (
            "sessions",
            "resume, fork, rename, or delete (aliases: resume, continue)",
        ),
        ("resume", "alias for /sessions"),
        ("rename", "rename the current session (alias: title)"),
        ("title", "alias for /rename"),
        ("fork", "fork the current session"),
        ("archive", "archive the current session"),
        ("unarchive", "unarchive a session"),
        ("delete", "delete the current or specified session"),
        (
            "compact",
            "summarize older messages with optional focus (alias: summarize)",
        ),
        (
            "recap",
            "summarize current session without mutating history",
        ),
        (
            "btw",
            "ask an ephemeral side question without mutating history (alias: side)",
        ),
        ("side", "alias for /btw"),
        ("goal", "set, view, or clear the persistent session goal"),
        ("undo", "revert the last message and its edits"),
        ("redo", "reapply the last undone change"),
        ("diff", "inspect git diff and untracked files"),
        ("mention", "mention a file with @"),
        ("search", "search the current transcript"),
        ("editor", "compose the next message in $EDITOR"),
        (
            "image",
            "attach an image path or clear attachments (/image <path|clear>)",
        ),
        ("move", "move the session to another project"),
        ("cd", "change the active working directory"),
        ("pwd", "show the active working directory and branch"),
        ("worktree", "create and switch into a new git worktree"),
        ("export", "export the transcript"),
        (
            "copy",
            "copy last reply (default), transcript (/copy all), or code (/copy code)",
        ),
        ("raw", "toggle raw selectable view (disables mouse capture)"),
        (
            "presets",
            "save, list, or load reusable prompt presets (alias: preset)",
        ),
        ("preset", "alias for /presets"),
        ("timestamps", "toggle message timestamps"),
        ("thinking", "show or hide reasoning"),
        (
            "theme",
            "switch TUI color theme (dark, light, high-contrast, mono)",
        ),
        (
            "statusline",
            "inspect or set footer status items (default, off, or comma list)",
        ),
        ("vim", "toggle Vim modal editing in the composer"),
        ("status", "session, model, token, and cost totals"),
        (
            "warnings",
            "inspect or clear retained session warnings and errors",
        ),
        ("debug", "paths, providers, MCP, and last error"),
        (
            "debug-config",
            "show config layers, profile, overrides, sandbox, hooks, and rules",
        ),
        ("ps", "list running background shell processes"),
        ("stop", "stop all background shell processes (alias: clean)"),
        ("hooks", "list active lifecycle hooks"),
        (
            "memories",
            "list, filter, or forget saved memories (alias: memory)",
        ),
        ("memory", "alias for /memories"),
        (
            "plugins",
            "list configured and installed plugins (alias: plugin)",
        ),
        ("plugin", "alias for /plugins"),
        ("skills", "browse and insert available skills ($)"),
        (
            "keymap",
            "show keyboard shortcuts overlay (alias: shortcuts)",
        ),
        ("shortcuts", "alias for /keymap"),
        ("changelog", "open the changelog"),
        ("help", "commands, keys, version, and paths"),
        ("config", "open the settings browser"),
        ("exit", "exit freedas (aliases: quit, q)"),
        ("quit", "alias for /exit"),
        ("init", "create or update AGENTS.md"),
        ("sync", "import setup from other agents (alias: adopt)"),
        ("agents", "switch the active agent"),
        (
            "plan",
            "switch to plan agent (optionally with an inline prompt)",
        ),
        (
            "model",
            "choose the model and reasoning level (alias: models)",
        ),
        ("models", "alias for /model"),
        (
            "permissions",
            "choose how tool permissions ask (alias: approvals)",
        ),
        ("approvals", "alias for /permissions"),
        (
            "sandbox",
            "inspect or change sandbox policy (read-only, workspace-write, full-access)",
        ),
        ("variants", "switch the model variant (alias: variant)"),
        ("variant", "alias for /variants"),
        ("mcp", "toggle MCP servers (alias: mcps)"),
        ("mcps", "alias for /mcp"),
        ("login", "sign in to a provider"),
        ("logout", "remove stored credentials for a provider"),
        ("credits", "show the workspace balance"),
        (
            "usage",
            "tokens, cost, and 5h/7d quota windows (aliases: cost, quota)",
        ),
        ("cost", "alias for /usage"),
        ("quota", "alias for /usage"),
        ("workspace", "choose the billing workspace (alias: billing)"),
        ("org", "switch organization (aliases: orgs, switch-org)"),
        ("remote", "share the session for remote control (alias: rc)"),
        ("update", "check for and install an update"),
        ("code-standards", "load the code standards"),
        ("ui-standards", "load the UI standards"),
        ("review", "review changes, a commit, a branch, or a PR"),
        ("standards-review", "review changes for over-engineering"),
        (
            "standards-audit",
            "audit the repository for over-engineering",
        ),
        ("ui-review", "review changes for UI and UX issues"),
        ("ui-audit", "audit the repository for UI and UX issues"),
        (
            "quick-plan",
            "draft a plan on the cheap tier (alias: plan-quick)",
        ),
        (
            "deep-plan",
            "draft a plan on the strong tier (alias: plan-deep)",
        ),
    ]
}

fn slash_rows(commands: &[SlashCommand]) -> Vec<popup::Row> {
    let mut rows: Vec<popup::Row> = builtin_commands()
        .iter()
        .map(|(name, description)| popup::row(*name, format!("/{name} - {description}"), *name))
        .collect();
    for command in commands {
        if rows.iter().any(|r| r.value == command.name) {
            continue;
        }
        rows.push(popup::row(
            command.name.clone(),
            format!("/{} - {}", command.name, one_line(&command.description, 64)),
            command.name.clone(),
        ));
    }
    rows
}

fn skill_rows(commands: &[SlashCommand]) -> Vec<popup::Row> {
    commands
        .iter()
        .filter(|c| c.is_skill)
        .map(|c| {
            let desc = one_line(&c.description, 64);
            let display = if desc.is_empty() {
                format!("${}", c.name)
            } else {
                format!("${} - {desc}", c.name)
            };
            popup::row(c.name.clone(), display, c.name.clone())
        })
        .collect()
}

fn body_uses_skill_args(body: &str) -> bool {
    body.contains("$ARGUMENTS")
        || (1..=9).any(|n| {
            let pat = format!("${n}");
            body.contains(&pat)
        })
}

/// Expand `$skill-id` references in a user prompt using discovered skills.
/// Leaves non-skill tokens (such as `$HOME` or `$1`) intact.
fn expand_skill_mentions(prompt: &str, commands: &[SlashCommand]) -> String {
    let trimmed = prompt.trim();
    if trimmed.is_empty() || trimmed.starts_with('!') || trimmed.starts_with('/') {
        return prompt.to_string();
    }
    let find_skill = |token: &str| -> Option<&SlashCommand> {
        let rest = token.strip_prefix('$')?;
        let id = rest.trim_end_matches(|c: char| {
            matches!(c, ',' | '.' | ';' | ':' | '!' | '?' | ')' | ']' | '"')
        });
        if id.is_empty() {
            return None;
        }
        let first = id.chars().next()?;
        if first.is_ascii_digit() {
            return None;
        }
        let all_upper_env = id.chars().any(|c| c.is_ascii_uppercase())
            && id
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
        if all_upper_env {
            return None;
        }
        commands.iter().find(|c| c.is_skill && c.name == id)
    };

    let mut matched: Vec<&SlashCommand> = Vec::new();
    for tok in trimmed.split_whitespace() {
        if let Some(skill) = find_skill(tok)
            && !matched.iter().any(|existing| existing.name == skill.name)
        {
            matched.push(skill);
        }
    }
    if matched.is_empty() {
        return prompt.to_string();
    }

    if matched.len() == 1
        && let Some((first_tok, rest)) = trimmed
            .split_once(char::is_whitespace)
            .map(|(f, r)| (f, r.trim()))
            .or(Some((trimmed, "")))
        && find_skill(first_tok).is_some_and(|s| s.name == matched[0].name)
    {
        let raw_body = matched[0].body.as_deref().unwrap_or("");
        let expanded = freedas_skill::expand_args(raw_body, rest);
        if !rest.is_empty() && !body_uses_skill_args(raw_body) {
            return format!("{expanded}\n\n{rest}");
        }
        return expanded;
    }

    let mut out = prompt.to_string();
    for skill in matched {
        let body = skill.body.as_deref().unwrap_or("").trim();
        if !body.is_empty() {
            out.push_str(&format!("\n\n[skill: {}]\n{body}", skill.name));
        }
    }
    out
}

/// Up to 10,000 project files for `@` completion, sorted deterministically and
/// skipping heavy directories.
fn project_file_rows_with_cap(root: &std::path::Path) -> FileIndexResult {
    const SKIP: [&str; 4] = [".git", "target", "node_modules", ".freedas"];
    const MAX_FILES: usize = 10_000;
    let mut rows = Vec::new();
    let mut truncated = false;
    for entry in ignore::WalkBuilder::new(root)
        .hidden(false)
        .sort_by_file_path(|a, b| a.cmp(b))
        .filter_entry(|e| {
            !(e.depth() > 0
                && e.file_type().is_some_and(|t| t.is_dir())
                && SKIP.contains(&e.file_name().to_string_lossy().as_ref()))
        })
        .build()
        .flatten()
    {
        if entry.file_type().is_some_and(|t| t.is_file())
            && let Ok(relative) = entry.path().strip_prefix(root)
        {
            if rows.len() >= MAX_FILES {
                truncated = true;
                break;
            }
            let path = relative.to_string_lossy().replace('\\', "/");
            rows.push(popup::row(path.clone(), path.clone(), path));
        }
    }
    FileIndexResult { rows, truncated }
}

#[cfg(test)]
fn project_file_rows(root: &std::path::Path) -> Vec<popup::Row> {
    project_file_rows_with_cap(root).rows
}

fn last_user_message_id(db: &Db, session_id: Option<&str>) -> Option<String> {
    let sid = session_id?;
    db.list_messages(sid)
        .ok()?
        .into_iter()
        .rev()
        .find(|m| m.role == "user")
        .map(|m| m.id)
}

fn last_assistant_message_id(db: &Db, session_id: Option<&str>) -> Option<String> {
    let sid = session_id?;
    db.list_messages(sid)
        .ok()?
        .into_iter()
        .rev()
        .find(|m| m.role == "assistant")
        .map(|m| m.id)
}

#[cfg_attr(not(test), allow(dead_code))]
fn sync_after_undo(
    db: &Db,
    session_id: Option<&str>,
    transcript: &mut Transcript,
    last_message: &mut Option<String>,
    context_pct: &mut Option<u8>,
    tail_mark: &mut usize,
    sha: &str,
) {
    sync_after_undo_with(
        db,
        session_id,
        None,
        &[],
        None,
        false,
        transcript,
        last_message,
        context_pct,
        tail_mark,
        sha,
    );
}

#[allow(clippy::too_many_arguments)]
fn sync_after_undo_with(
    db: &Db,
    session_id: Option<&str>,
    model_override: Option<&str>,
    catalog: &[freedas_catalog::ModelInfo],
    cfg: Option<&Config>,
    show_thinking: bool,
    transcript: &mut Transcript,
    last_message: &mut Option<String>,
    context_pct: &mut Option<u8>,
    tail_mark: &mut usize,
    sha: &str,
) {
    if let Some(sid) = session_id {
        *last_message = load_session(db, transcript, sid, show_thinking);
    } else {
        transcript.truncate_user_tail();
        *last_message = last_user_message_id(db, session_id);
    }
    *context_pct = context_used_pct_with_config(db, session_id, model_override, catalog, cfg);
    *tail_mark = transcript.len();
    if sha.is_empty() {
        transcript.push("undone: removed turn (no file changes to restore)".into());
    } else {
        transcript.push(format!(
            "undone: restored {sha} (files created after the snapshot were removed; redo restores them until the next message)"
        ));
    }
}

#[allow(clippy::too_many_arguments)]
#[cfg_attr(not(test), allow(dead_code))]
fn sync_after_redo(
    db: &Db,
    session_id: Option<&str>,
    show_thinking: bool,
    transcript: &mut Transcript,
    last_message: &mut Option<String>,
    context_pct: &mut Option<u8>,
    tail_mark: &mut usize,
    sha: &str,
) {
    sync_after_redo_with(
        db,
        session_id,
        None,
        &[],
        None,
        show_thinking,
        transcript,
        last_message,
        context_pct,
        tail_mark,
        sha,
    );
}

#[allow(clippy::too_many_arguments)]
fn sync_after_redo_with(
    db: &Db,
    session_id: Option<&str>,
    model_override: Option<&str>,
    catalog: &[freedas_catalog::ModelInfo],
    cfg: Option<&Config>,
    show_thinking: bool,
    transcript: &mut Transcript,
    last_message: &mut Option<String>,
    context_pct: &mut Option<u8>,
    tail_mark: &mut usize,
    sha: &str,
) {
    if let Some(sid) = session_id {
        *last_message = load_session(db, transcript, sid, show_thinking);
        *context_pct = context_used_pct_with_config(db, Some(sid), model_override, catalog, cfg);
        *tail_mark = transcript.len();
    }
    if sha.is_empty() {
        transcript.push("redo: restored last turn".into());
    } else {
        transcript.push(format!("redo: restored {sha}"));
    }
}

fn parse_compaction_keep_from(metadata: &str) -> Option<Option<String>> {
    let v: serde_json::Value = serde_json::from_str(metadata).ok()?;
    if v.get("compaction").and_then(|c| c.as_bool()) == Some(true) {
        let keep_from = v
            .get("keep_from_message_id")
            .and_then(|k| k.as_str())
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        Some(keep_from)
    } else {
        None
    }
}

fn session_visible_start(msgs: &[freedas_db::MessageRow]) -> (usize, Option<usize>) {
    for (idx, m) in msgs.iter().enumerate().rev() {
        if m.role == "system"
            && let Some(keep_from) = parse_compaction_keep_from(&m.metadata)
        {
            let start = keep_from
                .and_then(|keep_id| msgs.iter().position(|row| row.id == keep_id))
                .unwrap_or(idx + 1);
            return (start, Some(idx));
        }
    }
    (0, None)
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BacktrackEntry {
    prompt: String,
    message_id: Option<String>,
    /// Image attachments stored with the turn (not re-attached on recall).
    images: usize,
}

impl BacktrackEntry {
    /// One-line label for the backtrack modal: the prompt, or an image count
    /// for image-only turns.
    fn preview(&self) -> String {
        match (self.prompt.is_empty(), self.images) {
            (true, n) => format!("[{n} image(s)]"),
            (false, 0) => self.prompt.clone(),
            (false, n) => format!("{} [+{n} image(s)]", self.prompt),
        }
    }
}

struct BacktrackState {
    entries: Vec<BacktrackEntry>,
    turn_idx: usize,
    can_undo: bool,
    selected: usize,
}

enum BtChoice {
    None,
    Cancel,
    Recall,
    UndoAndRecall,
}

impl BacktrackState {
    fn open(entries: Vec<BacktrackEntry>, has_session: bool) -> Option<Self> {
        let turn_idx = entries.len().checked_sub(1)?;
        let can_undo = has_session && entries[turn_idx].message_id.is_some();
        Some(Self {
            entries,
            turn_idx,
            can_undo,
            selected: 0,
        })
    }

    fn current(&self) -> &BacktrackEntry {
        &self.entries[self.turn_idx]
    }

    fn current_can_undo(&self) -> bool {
        self.can_undo && self.current().message_id.is_some()
    }

    fn set_turn(&mut self, idx: usize) {
        self.turn_idx = idx.min(self.entries.len().saturating_sub(1));
        if !self.current_can_undo() {
            self.selected = 0;
        }
    }

    fn handle_key(&mut self, key: KeyEvent) -> BtChoice {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        if alt {
            return BtChoice::None;
        }
        let can_undo = self.current_can_undo();
        match (key.code, ctrl) {
            (KeyCode::Esc | KeyCode::Char('q'), false) => BtChoice::Cancel,
            (KeyCode::Left | KeyCode::Char('h'), false) | (KeyCode::Char('b'), true) => {
                self.set_turn(self.turn_idx.saturating_sub(1));
                BtChoice::None
            }
            (KeyCode::Right | KeyCode::Char('l'), false) | (KeyCode::Char('f'), true) => {
                self.set_turn(self.turn_idx + 1);
                BtChoice::None
            }
            (KeyCode::Up | KeyCode::Char('k'), false) | (KeyCode::Char('p'), true) => {
                self.selected = self.selected.saturating_sub(1);
                BtChoice::None
            }
            (KeyCode::Down | KeyCode::Char('j'), false) | (KeyCode::Char('n'), true) => {
                let max = usize::from(can_undo);
                self.selected = (self.selected + 1).min(max);
                BtChoice::None
            }
            (KeyCode::Char('r') | KeyCode::Char('1'), false) => BtChoice::Recall,
            (KeyCode::Char('u') | KeyCode::Char('2'), false) if can_undo => BtChoice::UndoAndRecall,
            (KeyCode::Enter, false) => {
                if can_undo && self.selected == 1 {
                    BtChoice::UndoAndRecall
                } else {
                    BtChoice::Recall
                }
            }
            _ => BtChoice::None,
        }
    }
}

fn collect_backtrack_entries(
    db: &Db,
    session_id: Option<&str>,
    fallback_prompt: Option<&str>,
) -> Vec<BacktrackEntry> {
    let mut entries = Vec::new();
    if let Some(sid) = session_id {
        let msgs = db.list_messages(sid).unwrap_or_default();
        let (start, _) = session_visible_start(&msgs);
        let user_ids: Vec<&str> = msgs[start..]
            .iter()
            .filter(|m| m.role == "user")
            .map(|m| m.id.as_str())
            .collect();
        let mut parts_by_msg = db
            .list_parts_for_message_ids(sid, &user_ids)
            .unwrap_or_default();
        for message in msgs.into_iter().skip(start) {
            if message.role != "user" {
                continue;
            }
            let mut texts = Vec::new();
            let mut images = 0usize;
            for part in parts_by_msg.remove(&message.id).unwrap_or_default() {
                if !matches!(part.kind.as_str(), "text" | "images") {
                    continue;
                }
                let Ok(v) = serde_json::from_str::<serde_json::Value>(&part.data) else {
                    continue;
                };
                if part.kind == "text"
                    && let Some(t) = v["text"].as_str()
                    && !t.is_empty()
                {
                    texts.push(t.to_string());
                } else if part.kind == "images"
                    && let Some(arr) = v["images"].as_array()
                {
                    images += arr.len();
                }
            }
            if !texts.is_empty() || images > 0 {
                entries.push(BacktrackEntry {
                    prompt: texts.join("\n"),
                    message_id: Some(message.id),
                    images,
                });
            }
        }
    }
    if entries.is_empty()
        && let Some(prompt) = fallback_prompt.filter(|p| !p.is_empty())
    {
        entries.push(BacktrackEntry {
            prompt: prompt.to_string(),
            message_id: None,
            images: 0,
        });
    }
    entries
}

/// Replace the transcript with a stored session's messages and parts; returns
/// the newest user message id (used for `/undo` and `Esc-Esc` backtrack).
/// When the session has been compacted, displays the compaction marker and
/// summary before the retained tail (`keep_from_message_id` or post-compaction
/// turns).
fn load_session(
    db: &Db,
    transcript: &mut Transcript,
    session_id: &str,
    thinking: bool,
) -> Option<String> {
    transcript.clear();
    let mut last = None;
    let msgs = db.list_messages(session_id).unwrap_or_default();
    let (start, comp_idx) = session_visible_start(&msgs);
    let mut parts_by_msg = if start == 0 {
        db.list_parts_for_session(session_id).unwrap_or_default()
    } else {
        let mut ids: Vec<&str> =
            Vec::with_capacity(msgs.len().saturating_sub(start) + usize::from(comp_idx.is_some()));
        if let Some(idx) = comp_idx {
            ids.push(&msgs[idx].id);
        }
        for message in &msgs[start..] {
            if message.role == "system" && parse_compaction_keep_from(&message.metadata).is_some() {
                continue;
            }
            ids.push(&message.id);
        }
        db.list_parts_for_message_ids(session_id, &ids)
            .unwrap_or_default()
    };
    if let Some(idx) = comp_idx {
        transcript.push("[context compacted - older turns summarized]".to_string());
        let summary = parts_by_msg
            .get(&msgs[idx].id)
            .into_iter()
            .flatten()
            .find(|p| p.kind == "compaction")
            .and_then(|p| serde_json::from_str::<serde_json::Value>(&p.data).ok())
            .and_then(|v| v["summary"].as_str().map(str::to_string))
            .filter(|s| !s.trim().is_empty());
        if let Some(summary) = summary {
            transcript.push_assistant(summary);
        }
    }
    for message in msgs.into_iter().skip(start) {
        if message.role == "system" && parse_compaction_keep_from(&message.metadata).is_some() {
            continue;
        }
        for part in parts_by_msg.remove(&message.id).unwrap_or_default() {
            if !matches!(part.kind.as_str(), "text" | "tool")
                && !(thinking && part.kind == "reasoning")
            {
                continue;
            }
            let data: serde_json::Value =
                serde_json::from_str(&part.data).unwrap_or(serde_json::Value::Null);
            match part.kind.as_str() {
                "text" => {
                    if let Some(text) = data["text"].as_str() {
                        if message.role == "user" {
                            transcript.push_user(text.to_string());
                        } else {
                            transcript.push_assistant(text.to_string());
                        }
                    }
                }
                "reasoning" if thinking => {
                    if let Some(text) = data["text"].as_str() {
                        transcript.push_reasoning(text.to_string());
                    }
                }
                "tool" => {
                    let names: Vec<&str> = data["calls"]
                        .as_array()
                        .map(|calls| {
                            calls
                                .iter()
                                .filter_map(|c| c.as_str().or_else(|| c["name"].as_str()))
                                .collect()
                        })
                        .unwrap_or_default();
                    if !names.is_empty() {
                        transcript.push(format!("· tools: {}", names.join(", ")));
                    }
                }
                _ => {}
            }
        }
        if message.role == "user" {
            last = Some(message.id.clone());
        }
    }
    last
}

#[allow(clippy::too_many_arguments)]
fn sync_after_compact(
    db: &Db,
    sid: &str,
    summary: &str,
    thinking: bool,
    model: Option<&str>,
    catalog: &[freedas_catalog::ModelInfo],
    cfg: Option<&Config>,
    transcript: &mut Transcript,
    last_message: &mut Option<String>,
    context_pct: &mut Option<u8>,
    tail_mark: &mut usize,
    scroll: &mut u16,
) {
    let has_db_compaction = db
        .list_messages(sid)
        .unwrap_or_default()
        .iter()
        .any(|m| m.role == "system" && parse_compaction_keep_from(&m.metadata).is_some());
    if has_db_compaction {
        *last_message = load_session(db, transcript, sid, thinking);
    } else {
        transcript.clear();
        transcript.push("[context compacted - older turns summarized]".to_string());
        if !summary.trim().is_empty() {
            transcript.push_assistant(summary.to_string());
        }
        *last_message = None;
    }
    *context_pct = context_used_pct_with_config(db, Some(sid), model, catalog, cfg);
    *scroll = 0;
    *tail_mark = transcript.len();
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SessionRestore {
    allow_model: bool,
    allow_variant: bool,
    allow_agent: bool,
}

impl SessionRestore {
    const STARTUP_UNPINNED: Self = Self {
        allow_model: true,
        allow_variant: true,
        allow_agent: false,
    };

    const INTERACTIVE: Self = Self {
        allow_model: true,
        allow_variant: true,
        allow_agent: true,
    };

    fn for_startup(cli_model_set: bool, cli_variant_set: bool) -> Self {
        Self {
            allow_model: !cli_model_set,
            allow_variant: !cli_variant_set,
            allow_agent: Self::STARTUP_UNPINNED.allow_agent,
        }
    }
}

struct SessionSwitchCtx<'a> {
    db: &'a Db,
    project_root: &'a std::path::Path,
    cfg: &'a Config,
    catalog: &'a [freedas_catalog::ModelInfo],
    current_session: &'a mut Option<String>,
    transcript: &'a mut Transcript,
    transcript_selection: &'a mut selection::TranscriptSelection,
    last_message: &'a mut Option<String>,
    usage: &'a mut (i64, i64, f64),
    context_pct: &'a mut Option<u8>,
    quota_status_summary: &'a mut Option<String>,
    scroll: &'a mut u16,
    tail_mark: &'a mut usize,
    history_pos: &'a mut Option<usize>,
    history_draft: &'a mut Option<String>,
    session_goal: &'a mut Option<String>,
    queue: &'a mut VecDeque<QueuedPrompt>,
    steer_queue: &'a Mutex<VecDeque<freedas_session::SteerMessage>>,
    slash_arg_cache: &'a mut SlashArgCache,
    model: &'a mut Option<String>,
    variant: &'a mut Option<String>,
    seen_custom_models: &'a mut Vec<String>,
    agent: &'a mut String,
    last_non_plan_agent: &'a mut String,
    collab_mode: &'a mut freedas_session::interactive::CollaborationMode,
    show_thinking: bool,
}

fn format_session_ref(title: &str, sid: &str) -> String {
    let trimmed = title.trim();
    if trimmed.is_empty() || trimmed == sid || trimmed.eq_ignore_ascii_case("New session") {
        sid.to_string()
    } else {
        format!("{} ({sid})", one_line(trimmed, 48))
    }
}

/// Switch TUI state to `sid`, reloading transcript/usage/context and restoring
/// saved model, variant, and agent preferences according to `restore`.
fn activate_session_state(ctx: SessionSwitchCtx<'_>, sid: &str, restore: SessionRestore) -> String {
    let full = ctx.db.session_full(sid).ok().flatten();
    if let Some(meta) = full.as_ref() {
        let mut model_changed = false;
        if restore.allow_model
            && let (Some(prov), Some(id)) =
                (meta.model_provider.as_deref(), meta.model_id.as_deref())
        {
            let id = freedas_core::config::canonical_model_id(id);
            let candidate = format!("{prov}/{id}");
            if freedas_core::config::check_model(&candidate).is_ok() {
                if let Some(prev) = ctx.model.as_deref()
                    && !ctx.seen_custom_models.iter().any(|m| m == prev)
                {
                    ctx.seen_custom_models.push(prev.to_string());
                }
                *ctx.model = Some(candidate.clone());
                if !ctx.seen_custom_models.iter().any(|m| m == &candidate) {
                    ctx.seen_custom_models.push(candidate);
                }
                model_changed = true;
            }
        }
        if restore.allow_variant {
            let stored_variant = meta
                .model_variant
                .as_deref()
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_string);
            if model_changed {
                *ctx.variant = stored_variant;
            } else if let Some(v) = stored_variant
                && ctx
                    .model
                    .as_deref()
                    .is_none_or(|m| model_supports_variant(ctx.catalog, m, &v))
            {
                *ctx.variant = Some(v);
            }
        }
        if restore.allow_agent {
            let next_agent = meta.agent.trim();
            if !next_agent.is_empty()
                && (is_plan_agent(next_agent)
                    || primary_agents(ctx.project_root, ctx.cfg.trust_project_code)
                        .iter()
                        .any(|a| a.id == next_agent))
            {
                apply_agent_change(
                    next_agent.to_string(),
                    ctx.collab_mode,
                    ctx.agent,
                    ctx.last_non_plan_agent,
                );
            }
        }
    }

    *ctx.current_session = Some(sid.to_string());
    *ctx.last_message = load_session(ctx.db, ctx.transcript, sid, ctx.show_thinking);
    ctx.transcript_selection.clear();
    *ctx.usage = usage_of(ctx.db, Some(sid));
    *ctx.context_pct = context_used_pct_with_config(
        ctx.db,
        Some(sid),
        ctx.model.as_deref(),
        ctx.catalog,
        Some(ctx.cfg),
    );
    *ctx.quota_status_summary = refresh_quota_status_summary(ctx.db, ctx.cfg);
    *ctx.scroll = 0;
    *ctx.tail_mark = ctx.transcript.len();
    *ctx.history_pos = None;
    *ctx.history_draft = None;
    *ctx.session_goal = None;
    ctx.steer_queue.lock().unwrap().clear();
    ctx.slash_arg_cache.invalidate();
    let dropped = drop_queued_for_session(ctx.queue, Some(sid));
    if dropped > 0 {
        ctx.transcript.push(format!(
            "· dropped {dropped} queued prompt(s) for previous session"
        ));
    }
    full.as_ref()
        .map(|meta| format_session_ref(&meta.title, sid))
        .unwrap_or_else(|| sid.to_string())
}

/// Clear active session state after deletion, archival, or `/new`.
fn clear_session_state(ctx: SessionSwitchCtx<'_>) {
    *ctx.current_session = None;
    ctx.transcript.clear();
    ctx.transcript_selection.clear();
    *ctx.last_message = None;
    *ctx.context_pct = None;
    *ctx.usage = (0, 0, 0.0);
    *ctx.quota_status_summary = refresh_quota_status_summary(ctx.db, ctx.cfg);
    *ctx.scroll = 0;
    *ctx.tail_mark = 0;
    *ctx.history_pos = None;
    *ctx.history_draft = None;
    *ctx.session_goal = None;
    ctx.steer_queue.lock().unwrap().clear();
    ctx.slash_arg_cache.invalidate();
    let _ = drop_queued_for_session(ctx.queue, None);
}

fn prepare_mention_draft(args: &str) -> String {
    let q = args.trim();
    if q.is_empty() {
        "@".to_string()
    } else {
        format!("@{q}")
    }
}

fn prepare_skills_command(args: &str, rows: &[popup::Row]) -> Result<String, Vec<String>> {
    let q = args.trim();
    if rows.is_empty() {
        return Err(vec![
            "no skills found (add <name>/SKILL.md under .freedas/skills/, .agents/skills/, or ~/.config/freedas/skills/)".into(),
        ]);
    }
    if q.eq_ignore_ascii_case("list") {
        let mut lines = vec![format!("skills ({}):", rows.len())];
        lines.extend(rows.iter().map(|r| format!("· {}", r.display)));
        return Err(lines);
    }
    Ok(if q.is_empty() {
        "$".to_string()
    } else {
        format!("${q}")
    })
}

fn primary_agents(root: &std::path::Path, trust_project: bool) -> Vec<freedas_agent::AgentDef> {
    freedas_agent::merged_agents(root, trust_project)
        .into_iter()
        .filter(|a| a.mode == "primary" || a.mode == "all")
        .collect()
}

fn mcp_state_label(state: &str) -> &str {
    match state {
        "unknown" => "configured (connects on turn)",
        other => other,
    }
}

fn mcp_auth_hint(paths: &Paths, name: &str, cfg: &freedas_core::config::McpServerConfig) -> String {
    if cfg.url.is_some() {
        if freedas_mcp::credential_for(paths, name).is_some() {
            "http | auth: stored credential".to_string()
        } else if cfg.oauth {
            "http | auth: oauth (freedas mcp auth)".to_string()
        } else if cfg
            .headers
            .keys()
            .any(|k| k.eq_ignore_ascii_case("authorization"))
        {
            "http | auth: header".to_string()
        } else {
            "http | auth: none".to_string()
        }
    } else if cfg.command.is_some() {
        if cfg.environment.is_empty() {
            "stdio | auth: local env".to_string()
        } else {
            format!("stdio | auth: {} env var(s)", cfg.environment.len())
        }
    } else {
        "unconfigured".to_string()
    }
}

fn mcp_detail_summary(
    paths: &Paths,
    name: &str,
    cfg: &freedas_core::config::McpServerConfig,
    status: &freedas_mcp::ServerStatus,
    session_disabled: bool,
) -> String {
    let mut parts = Vec::new();
    if session_disabled && status.state != "disabled" {
        parts.push("session: off".to_string());
    }
    parts.push(mcp_auth_hint(paths, name, cfg));
    let tools_text = status
        .tools
        .map(|n| format!("tools: {n}"))
        .unwrap_or_else(|| "tools: pending".to_string());
    parts.push(tools_text);
    if let Some(prompts) = status.prompts {
        parts.push(format!("prompts: {prompts}"));
    }
    if let Some(err) = &status.error {
        parts.push(format!("err: {}", one_line(err, 44)));
    }
    parts.join(" | ")
}

fn agent_model_summary(a: &freedas_agent::AgentDef, effective_default: Option<&str>) -> String {
    match a.model.as_deref() {
        Some(explicit) => explicit.to_string(),
        None => match effective_default {
            Some(m) => format!("inherit ({m})"),
            None => "auto".to_string(),
        },
    }
}

fn agent_permission_summary(a: &freedas_agent::AgentDef) -> String {
    if a.permissions.is_empty() {
        return "default".to_string();
    }
    let (mut allow, mut ask, mut deny) = (0usize, 0usize, 0usize);
    let mut read_only = false;
    for r in &a.permissions {
        match r.effect.as_str() {
            "allow" => allow += 1,
            "ask" => ask += 1,
            "deny" => {
                deny += 1;
                if r.action == "edit" && r.resource == "*" {
                    read_only = true;
                }
            }
            _ => {}
        }
    }
    let mut parts = Vec::new();
    if read_only {
        parts.push("read-only".to_string());
    }
    if allow > 0 {
        parts.push(format!("allow:{allow}"));
    }
    if ask > 0 {
        parts.push(format!("ask:{ask}"));
    }
    if deny > 0 {
        parts.push(format!("deny:{deny}"));
    }
    if parts.is_empty() {
        format!("{} rule(s)", a.permissions.len())
    } else {
        parts.join(" ")
    }
}

fn format_agent_summary(a: &freedas_agent::AgentDef, effective_default: Option<&str>) -> String {
    format!(
        "model={} | perms={} | {}",
        agent_model_summary(a, effective_default),
        agent_permission_summary(a),
        a.description
    )
}

fn git_review_branches(root: &std::path::Path) -> Vec<popup::Row> {
    let Ok(out) = std::process::Command::new("git")
        .args([
            "for-each-ref",
            "--sort=-committerdate",
            "--format=%(refname:short)\t%(HEAD)\t%(objectname:short)\t%(contents:subject)",
            "refs/heads",
            "refs/remotes",
        ])
        .current_dir(root)
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut preferred = Vec::new();
    let mut others = Vec::new();
    for line in text.lines() {
        let mut fields = line.splitn(4, '\t');
        let Some(refname) = fields.next().map(str::trim).filter(|s| !s.is_empty()) else {
            continue;
        };
        if refname == "HEAD" || refname.ends_with("/HEAD") {
            continue;
        }
        let head = fields.next().unwrap_or("").trim() == "*";
        let sha = fields.next().unwrap_or("").trim();
        let subj = fields.next().unwrap_or("").trim();
        let display = if head {
            format!("{refname} (current)")
        } else {
            refname.to_string()
        };
        let detail = if subj.is_empty() {
            sha.to_string()
        } else {
            format!("{sha} · {}", one_line(subj, 48))
        };
        let row = popup::detailed_row(refname, display, detail, refname);
        if matches!(refname, "main" | "master" | "origin/main" | "origin/master") {
            preferred.push(row);
        } else {
            others.push(row);
        }
    }
    preferred.extend(others);
    preferred.truncate(40);
    preferred
}

fn git_review_commits(root: &std::path::Path) -> Vec<popup::Row> {
    let Ok(out) = std::process::Command::new("git")
        .args(["log", "-n", "25", "--no-decorate", "--format=%h\t%s"])
        .current_dir(root)
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| {
            let (sha, subj) = line.split_once('\t')?;
            let sha = sha.trim();
            if sha.is_empty() {
                return None;
            }
            let detail = one_line(subj.trim(), 56);
            let key = format!("{sha} {}", subj.trim());
            Some(popup::detailed_row(key, sha, detail, sha))
        })
        .collect()
}

fn open_review_picker(kind: popup::Kind, root: &std::path::Path) -> popup::Picker {
    match kind {
        popup::Kind::Review => popup::Picker::new(
            popup::Kind::Review,
            "Review Target",
            vec![
                popup::detailed_row(
                    "uncommitted changes",
                    "Uncommitted changes",
                    "staged, unstaged, and untracked changes",
                    "__uncommitted__",
                ),
                popup::detailed_row(
                    "against base branch diff",
                    "Against base branch (diff)",
                    "compare HEAD against a chosen base branch",
                    "__branch__",
                ),
                popup::detailed_row(
                    "commit revision",
                    "Commit / revision",
                    "review a specific commit or git revision",
                    "__commit__",
                ),
                popup::detailed_row(
                    "custom review instructions",
                    "Custom review instructions",
                    "enter custom focus instructions for the reviewer",
                    "__custom__",
                ),
            ],
        ),
        popup::Kind::ReviewBranch => {
            let mut p = popup::Picker::new(
                popup::Kind::ReviewBranch,
                "Review: Base branch",
                git_review_branches(root),
            );
            p.empty_message = Some("No branches found; type a branch or ref name and press Enter.");
            p
        }
        popup::Kind::ReviewCommit => {
            let mut p = popup::Picker::new(
                popup::Kind::ReviewCommit,
                "Review: Commit / revision",
                git_review_commits(root),
            );
            p.empty_message = Some("No commits found; type a revision or PR # and press Enter.");
            p
        }
        popup::Kind::ReviewCustom => {
            let mut p = popup::Picker::new(
                popup::Kind::ReviewCustom,
                "Review: Custom instructions",
                Vec::new(),
            );
            p.empty_message = Some(
                "Type review focus instructions above (e.g. \"audit auth checks\"), then press Enter.",
            );
            p
        }
        _ => unreachable!("non-review picker kind"),
    }
}

fn merged_custom_history_models(db: &Db, seen: &[String]) -> Vec<String> {
    let mut history = db.distinct_session_models().unwrap_or_default();
    for m in seen {
        if !history.contains(m) {
            history.push(m.clone());
        }
    }
    history
}

fn configured_catalog_with_history(
    auth_snapshot: Option<&freedas_provider::AuthSnapshot>,
    paths: &Paths,
    cfg: &Config,
    db: &Db,
    active_model: Option<&str>,
    seen: &[String],
) -> Vec<freedas_catalog::ModelInfo> {
    let history = merged_custom_history_models(db, seen);
    configured_catalog_for_tui_with_extras(auth_snapshot, paths, cfg, active_model, &history)
}

fn configured_catalog_for_tui_with_extras(
    auth_snapshot: Option<&freedas_provider::AuthSnapshot>,
    paths: &Paths,
    cfg: &Config,
    active_model: Option<&str>,
    extra_models: &[String],
) -> Vec<freedas_catalog::ModelInfo> {
    let extra_iter = extra_models.iter().map(String::as_str).chain(active_model);
    match auth_snapshot {
        Some(snap) => snap.configured_catalog_with_extras(Some(&paths.home), Some(cfg), extra_iter),
        None => freedas_provider::configured_catalog_with_extras(
            &paths.data_dir,
            Some(&paths.home),
            Some(cfg),
            extra_iter,
        ),
    }
}

fn tui_sandbox_enabled(cfg: &Config) -> bool {
    (cfg.sandbox.mode == "on" || cfg.sandbox.mode == "auto")
        && !matches!(
            cfg.sandbox.policy.as_str(),
            "full-access" | "danger-full-access"
        )
}

fn format_status_sandbox(cfg: &Config) -> String {
    if !tui_sandbox_enabled(cfg) {
        let policy = cfg.sandbox.policy.trim();
        let mode = cfg.sandbox.mode.trim();
        let reason = if !policy.is_empty() && !mode.eq_ignore_ascii_case("off") {
            policy
        } else if !mode.is_empty() {
            mode
        } else {
            "off"
        };
        if reason.eq_ignore_ascii_case("off") {
            format!("sandbox off (net={})", cfg.sandbox.network)
        } else {
            format!("sandbox off ({reason}) (net={})", cfg.sandbox.network)
        }
    } else {
        format!(
            "sandbox={}/{} (net={})",
            cfg.sandbox.mode, cfg.sandbox.policy, cfg.sandbox.network
        )
    }
}

fn tab_cycles_agent(draft: &str) -> bool {
    !draft.trim_start().starts_with('/')
}

fn user_prompt_display(prompt: &str, image_count: usize) -> String {
    if !prompt.trim().is_empty() {
        prompt.to_string()
    } else if image_count <= 1 {
        "[image]".to_string()
    } else {
        format!("[{image_count} images]")
    }
}

/// Resolve a slash-command session argument by exact ID, unique title
/// (case-sensitive then case-insensitive), or unique ID prefix.
fn resolve_tui_session(
    db: &Db,
    project_id: &str,
    query: &str,
    archived_only: Option<bool>,
) -> Result<freedas_db::SessionSummary, String> {
    let q = query.trim();
    if q.is_empty() {
        return Err("missing session id or title".to_string());
    }
    if let Ok(Some(sess)) = db.get_session_any_project(q) {
        if archived_only == Some(true) && !sess.archived {
            return Err(format!("session is not archived: {}", sess.id));
        }
        return Ok(sess);
    }
    let query_scope = |scope| {
        db.query_sessions(&freedas_db::SessionListFilter {
            scope,
            include_archived: archived_only != Some(false),
            only_archived: archived_only == Some(true),
            include_non_interactive: true,
            search: Some(q.to_string()),
            limit: 500,
            offset: 0,
        })
        .unwrap_or_default()
    };
    let mut rows = query_scope(freedas_db::SessionScope::Project(project_id.to_string()));
    if rows.is_empty() {
        rows = query_scope(freedas_db::SessionScope::All);
    }
    let pick_unique =
        |mut matches: Vec<freedas_db::SessionSummary>, label: &str| match matches.len() {
            0 => None,
            1 => Some(Ok(matches.pop().expect("len == 1"))),
            n => Some(Err(format!(
                "ambiguous session {label} `{q}` ({n} matches); specify session ID"
            ))),
        };
    if let Some(res) = pick_unique(
        rows.iter().filter(|s| s.title == q).cloned().collect(),
        "title",
    ) {
        return res;
    }
    if let Some(res) = pick_unique(
        rows.iter()
            .filter(|s| s.title.eq_ignore_ascii_case(q))
            .cloned()
            .collect(),
        "title",
    ) {
        return res;
    }
    if let Some(res) = pick_unique(
        rows.into_iter().filter(|s| s.id.starts_with(q)).collect(),
        "id prefix",
    ) {
        return res;
    }
    Err(format!("unknown session: {q}"))
}

#[allow(clippy::too_many_arguments)]
fn open_picker(
    kind: popup::Kind,
    paths: &Paths,
    root: &std::path::Path,
    cfg: &Config,
    disabled: &[String],
    active_agent: &str,
    active_model: Option<&str>,
    auth_snapshot: &freedas_provider::AuthSnapshot,
) -> popup::Picker {
    open_picker_with_extras(
        kind,
        paths,
        root,
        cfg,
        disabled,
        active_agent,
        active_model,
        auth_snapshot,
        &[],
    )
}

#[allow(clippy::too_many_arguments)]
/// Tab / Shift+Tab in a picker: only the Models picker uses it, to cycle the
/// highlighted model's reasoning level (wrapping at both ends).
fn models_picker_tab(picker: &mut popup::Picker, key: KeyEvent) {
    if picker.kind == popup::Kind::Models {
        picker.cycle_variant(
            key.code == KeyCode::BackTab || key.modifiers.contains(KeyModifiers::SHIFT),
        );
    }
}

fn append_auto_model_row(rows: &mut Vec<popup::Row>) {
    if !rows.is_empty() && !rows.iter().any(|r| r.value == "freedas/auto") {
        rows.push(popup::detailed_row(
            "freedas/auto",
            "freedas/auto",
            "auto router · selects from configured providers".to_string(),
            "freedas/auto",
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn open_picker_with_extras(
    kind: popup::Kind,
    paths: &Paths,
    root: &std::path::Path,
    cfg: &Config,
    disabled: &[String],
    active_agent: &str,
    active_model: Option<&str>,
    auth_snapshot: &freedas_provider::AuthSnapshot,
    extra_models: &[String],
) -> popup::Picker {
    match kind {
        popup::Kind::Models => {
            let models = configured_catalog_for_tui_with_extras(
                Some(auth_snapshot),
                paths,
                cfg,
                active_model,
                extra_models,
            );
            let mut rows: Vec<popup::Row> = models
                .iter()
                .map(|m| {
                    popup::detailed_row(
                        m.full_id(),
                        m.full_id(),
                        format!(
                            "{} · {} · {}K · ${:.2}/${:.2} per 1M",
                            m.name,
                            m.tier,
                            m.context / 1000,
                            m.cost_input,
                            m.cost_output
                        ),
                        m.full_id(),
                    )
                })
                .collect();
            append_auto_model_row(&mut rows);
            let mut picker = popup::Picker::new(kind, "Models", rows);
            if picker.rows.is_empty() {
                picker.empty_message =
                    Some("No models available; run /login or configure a provider.");
            }
            picker.variants = models
                .iter()
                .map(|m| {
                    (
                        m.full_id(),
                        m.variants.iter().map(|v| v.to_string()).collect(),
                    )
                })
                .collect();
            picker.active = active_model.or(cfg.model.as_deref()).map(str::to_string);
            if let Some(active) = picker.active.as_deref()
                && let Some(pos) = picker.rows.iter().position(|r| r.value == active)
            {
                picker.selected = pos;
            }
            picker
        }
        popup::Kind::Permissions => {
            let mut picker = popup::Picker::new(
                kind,
                "Permissions",
                [
                    ("bypass", "never ask; explicit deny rules still block"),
                    ("auto", "ask only for risky actions"),
                    ("ask", "prompt before every action"),
                ]
                .into_iter()
                .map(|(value, detail)| {
                    popup::detailed_row(
                        value,
                        freedas_core::config::PermissionMode::parse(value)
                            .map(|m| m.label())
                            .unwrap_or(value),
                        format!("- {detail}"),
                        value,
                    )
                })
                .collect(),
            );
            picker.active = Some(cfg.permission_mode.as_str().to_string());
            picker
        }
        popup::Kind::Agents => {
            let default_model = active_model.or(cfg.model.as_deref());
            let mut picker = popup::Picker::new(
                kind,
                "Agents",
                primary_agents(root, cfg.trust_project_code)
                    .into_iter()
                    .map(|a| {
                        let detail = format_agent_summary(&a, default_model);
                        popup::detailed_row(
                            a.id.clone(),
                            format!("{} [{}]", a.id, a.mode),
                            detail,
                            a.id,
                        )
                    })
                    .collect(),
            );
            picker.active = Some(active_agent.to_string());
            picker
        }
        popup::Kind::Mcp => {
            let statuses = freedas_mcp::status_from_config_with_paths(paths, cfg);
            let mut active_values = std::collections::BTreeSet::new();
            let rows = statuses
                .into_iter()
                .map(|s| {
                    let session_off = disabled.iter().any(|d| d == &s.name);
                    let off = s.state == "disabled" || session_off;
                    if !off {
                        active_values.insert(s.name.clone());
                    }
                    let state_label = mcp_state_label(&s.state);
                    let detail = cfg
                        .mcp
                        .get(&s.name)
                        .map(|srv| mcp_detail_summary(paths, &s.name, srv, &s, session_off))
                        .unwrap_or_default();
                    popup::detailed_row(
                        s.name.clone(),
                        format!(
                            "{} · {}{}",
                            s.name,
                            state_label,
                            if off { " (off)" } else { "" }
                        ),
                        detail,
                        s.name,
                    )
                })
                .collect();
            let mut picker = popup::Picker::new(kind, "MCP servers", rows);
            picker.active_values = active_values;
            picker.empty_message =
                Some("No MCP servers configured. Add one with: freedas mcp add <name> -- <cmd>");
            picker
        }
        popup::Kind::Review
        | popup::Kind::ReviewBranch
        | popup::Kind::ReviewCommit
        | popup::Kind::ReviewCustom => open_review_picker(kind, root),
    }
}

/// A private scratch file (`0o600` on Unix) for `/editor`; `create_new` refuses to follow a
/// planted symlink.
fn editor_temp(contents: &str) -> std::io::Result<std::path::PathBuf> {
    use std::io::Write;
    #[cfg(unix)]
    use std::os::unix::fs::OpenOptionsExt;

    let dir = std::env::temp_dir();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    for attempt in 0..32 {
        let path = dir.join(format!(
            "freedas-{}-{nanos}-{attempt}.md",
            std::process::id()
        ));
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        opts.mode(0o600);
        match opts.open(&path) {
            Ok(mut file) => {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = file.set_permissions(std::fs::Permissions::from_mode(0o600));
                }
                file.write_all(contents.as_bytes())?;
                return Ok(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "cannot create an editor scratch file",
    ))
}

/// Split an `$VISUAL` / `$EDITOR` command line into `(program, args)` supporting
/// single quotes, double quotes, and backslash escapes.
fn split_shell_command(cmd: &str) -> Option<(String, Vec<String>)> {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    let mut in_token = false;
    let mut quote: Option<char> = None;
    let mut chars = cmd.chars().peekable();
    while let Some(c) = chars.next() {
        match quote {
            Some('\'') => {
                if c == '\'' {
                    quote = None;
                } else {
                    cur.push(c);
                }
            }
            Some('"') => {
                if c == '"' {
                    quote = None;
                } else if c == '\\'
                    && let Some(&next) = chars.peek()
                {
                    if matches!(next, '"' | '\\' | '$' | '`') {
                        cur.push(next);
                        chars.next();
                    } else {
                        cur.push(c);
                    }
                } else {
                    cur.push(c);
                }
            }
            None => {
                if c.is_whitespace() {
                    if in_token {
                        tokens.push(std::mem::take(&mut cur));
                        in_token = false;
                    }
                } else if c == '\'' || c == '"' {
                    quote = Some(c);
                    in_token = true;
                } else if c == '\\' {
                    in_token = true;
                    if let Some(next) = chars.next() {
                        cur.push(next);
                    }
                } else {
                    in_token = true;
                    cur.push(c);
                }
            }
            Some(_) => {}
        }
    }
    if quote.is_some() {
        return None;
    }
    if in_token {
        tokens.push(cur);
    }
    let mut it = tokens.into_iter();
    let prog = it.next()?;
    Some((prog, it.collect()))
}

fn prepare_editor_contents(draft: &str, large_pastes: &paste::LargePasteStore) -> String {
    large_pastes.expand(draft)
}

fn finish_editor_output(
    updated: String,
    had_trailing_newline: bool,
    composer: &mut Composer,
    large_pastes: &mut paste::LargePasteStore,
    attached_images: &mut AttachedImageStore,
    shell_mode: &mut bool,
) {
    let normalized = paste::normalize_pasted_text(&updated);
    let cleaned = if !had_trailing_newline {
        normalized.strip_suffix('\n').unwrap_or(&normalized)
    } else {
        &normalized
    };
    composer.set(cleaned);
    large_pastes.prune_missing(composer.text());
    attached_images.prune_missing(composer.text());
    *shell_mode = composer.text().starts_with('!');
}

#[allow(clippy::too_many_arguments)]
fn edit_in_editor(
    terminal: &mut Terminal<InlineBackend<CrosstermBackend<std::io::Stdout>>>,
    requested_alt_screen: bool,
    alt_screen: &mut bool,
    mouse_capture: bool,
    composer: &mut Composer,
    large_pastes: &mut paste::LargePasteStore,
    attached_images: &mut AttachedImageStore,
    shell_mode: &mut bool,
    transcript: &mut Transcript,
) {
    let editor = std::env::var("VISUAL")
        .or_else(|_| std::env::var("EDITOR"))
        .unwrap_or_else(|_| "vi".to_string());
    let Some((prog, args)) = split_shell_command(&editor) else {
        transcript.push_error(format!("invalid $EDITOR command: {editor}"));
        return;
    };
    let initial = prepare_editor_contents(composer.text(), large_pastes);
    let had_trailing_newline = initial.ends_with('\n');
    let path = match editor_temp(&initial) {
        Ok(path) => path,
        Err(e) => {
            transcript.push_error(format!("editor unavailable: {e}"));
            return;
        }
    };
    // Hand the terminal to the editor, then build a fresh Terminal so every
    // cell is repainted. Keep the user's draft untouched if launch fails.
    let inline_area = (!*alt_screen).then(|| terminal.get_frame().area());
    restore_terminal_with(*alt_screen, inline_area);
    let status = std::process::Command::new(&prog)
        .args(&args)
        .arg(&path)
        .status();
    let (next_term, next_alt) = init_terminal_with(requested_alt_screen, mouse_capture);
    *terminal = next_term;
    *alt_screen = next_alt;
    match status {
        Ok(s) if s.success() => {
            if let Ok(updated) = std::fs::read_to_string(&path) {
                finish_editor_output(
                    updated,
                    had_trailing_newline,
                    composer,
                    large_pastes,
                    attached_images,
                    shell_mode,
                );
            }
        }
        Ok(s) => {
            transcript.push_error(format!("editor `{editor}` exited with {s}"));
        }
        Err(e) => {
            transcript.push_error(format!("failed to launch `{editor}`: {e}"));
        }
    }
    let _ = std::fs::remove_file(&path);
}

/// Build the `/init` section from the project type.
fn init_section(root: &std::path::Path) -> String {
    let has = |f: &str| root.join(f).exists();
    let mut commands = Vec::new();
    if has("Cargo.toml") {
        commands.push("cargo build");
        commands.push("cargo test");
        commands.push("cargo fmt --all --check");
        commands.push("cargo clippy --workspace --all-targets -- -D warnings");
    }
    if has("package.json") {
        commands.push("npm install");
        commands.push("npm test");
    }
    if has("pyproject.toml") || has("setup.py") {
        commands.push("pytest");
    }
    if has("go.mod") {
        commands.push("go build ./...");
        commands.push("go test ./...");
    }
    if has("Makefile") {
        commands.push("make");
    }
    let mut layout = Vec::new();
    if let Ok(entries) = std::fs::read_dir(root) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            let suffix = if e.path().is_dir() { "/" } else { "" };
            layout.push(format!("{name}{suffix}"));
        }
    }
    layout.sort();
    let mut out = String::from("<!-- freedas:init:begin -->\n");
    out.push_str("## Project\n\n");
    out.push_str(&format!("Root: {}\n\n", root.display()));
    if !layout.is_empty() {
        out.push_str("Layout: ");
        out.push_str(&layout.join(", "));
        out.push_str("\n\n");
    }
    if !commands.is_empty() {
        out.push_str("Commands:\n");
        for c in commands {
            out.push_str(&format!("- `{c}`\n"));
        }
        out.push('\n');
    }
    out.push_str("Run the narrowest check that covers a change, and do not claim a result you did not observe.\n");
    out.push_str("<!-- freedas:init:end -->\n");
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum InitOutcome {
    AlreadyExists {
        path: std::path::PathBuf,
        lines: usize,
    },
    RefusedSymlink {
        path: std::path::PathBuf,
    },
    RunAgent {
        prompt: String,
    },
    WroteScaffold {
        lines: usize,
        section: String,
    },
    Error(String),
}

fn init_agent_prompt(
    root: &std::path::Path,
    existing: Option<&str>,
    extra_instructions: Option<&str>,
) -> String {
    let mut prompt = format!(
        "Generate a concise, accurate AGENTS.md file at `{}` for this repository.\n\
         First inspect the repository layout, manifests (such as Cargo.toml, package.json, \
         pyproject.toml, go.mod, Makefile), scripts, and docs using read-only tools.\n\
         Include only verified facts from files you read: project layout/architecture, exact \
         build/test/lint/format commands, and key coding or safety conventions.\n\
         Keep AGENTS.md focused, practical, and free of filler.",
        root.join("AGENTS.md").display()
    );
    if let Some(cur) = existing
        && !cur.trim().is_empty()
    {
        prompt.push_str(
            "\n\nAn existing AGENTS.md is already present. Read it first, preserve accurate \
             user-authored rules/notes, and update or expand sections to match the current codebase.",
        );
    }
    if let Some(extra) = extra_instructions.map(str::trim).filter(|s| !s.is_empty()) {
        prompt.push_str(&format!("\n\nAdditional focus: {extra}"));
    }
    prompt
}

fn merge_init_scaffold(existing: &str, section: &str) -> String {
    match (
        existing.find("<!-- freedas:init:begin -->"),
        existing.find("<!-- freedas:init:end -->"),
    ) {
        (Some(a), Some(b)) if a < b => {
            let end = b + "<!-- freedas:init:end -->".len();
            format!("{}{}", &existing[..a], section) + &existing[end..]
        }
        _ if existing.is_empty() => section.to_string(),
        _ => format!("{existing}\n\n{section}"),
    }
}

fn resolve_init_action(project_root: &std::path::Path, args: &str, signed_in: bool) -> InitOutcome {
    let agents_md = project_root.join("AGENTS.md");
    let mut force = false;
    let mut extra_tokens = Vec::new();
    for tok in args.split_whitespace() {
        if matches!(
            tok.to_ascii_lowercase().as_str(),
            "--force" | "-f" | "force" | "overwrite" | "update"
        ) {
            force = true;
        } else {
            extra_tokens.push(tok);
        }
    }
    let extra = (!extra_tokens.is_empty()).then(|| extra_tokens.join(" "));

    let existing = match std::fs::symlink_metadata(&agents_md) {
        Ok(meta) if meta.file_type().is_symlink() => {
            return InitOutcome::RefusedSymlink { path: agents_md };
        }
        Ok(_) => match freedas_core::read_capped_utf8(&agents_md, 2 * 1024 * 1024, true) {
            Ok(body) => Some(body),
            Err(e) => return InitOutcome::Error(e.to_string()),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return InitOutcome::Error(e.to_string()),
    };

    if let Some(ref body) = existing
        && !force
    {
        return InitOutcome::AlreadyExists {
            path: agents_md,
            lines: body.lines().count(),
        };
    }

    if signed_in {
        return InitOutcome::RunAgent {
            prompt: init_agent_prompt(project_root, existing.as_deref(), extra.as_deref()),
        };
    }

    let section = init_section(project_root);
    let merged = merge_init_scaffold(existing.as_deref().unwrap_or(""), &section);
    match freedas_core::write_atomic_file(&agents_md, merged.as_bytes()) {
        Ok(()) => InitOutcome::WroteScaffold {
            lines: merged.lines().count(),
            section,
        },
        Err(e) => InitOutcome::Error(e.to_string()),
    }
}

/// Render a session as Markdown for `/export`.
fn markdown_export(db: &Db, session_id: &str) -> String {
    let mut out = format!("# Session {session_id}\n\n");
    let mut parts_by_msg = db.list_parts_for_session(session_id).unwrap_or_default();
    for m in db.list_messages(session_id).unwrap_or_default() {
        out.push_str("## ");
        out.push_str(&m.role);
        out.push_str("\n\n");
        for p in parts_by_msg.remove(&m.id).unwrap_or_default() {
            if !matches!(p.kind.as_str(), "text" | "reasoning" | "tool") {
                continue;
            }
            let data: serde_json::Value =
                serde_json::from_str(&p.data).unwrap_or(serde_json::Value::Null);
            match p.kind.as_str() {
                "text" => {
                    if let Some(t) = data["text"].as_str() {
                        out.push_str(t);
                        out.push_str("\n\n");
                    }
                }
                "reasoning" => {
                    if let Some(t) = data["text"].as_str() {
                        out.push_str("<details><summary>Reasoning</summary>\n\n");
                        out.push_str(t);
                        out.push_str("\n\n</details>\n\n");
                    }
                }
                "tool" => {
                    if let Some(calls) = data["calls"].as_array() {
                        out.push_str("```\ntool calls: ");
                        let mut first = true;
                        for call in calls.iter().filter_map(|c| c.as_str()) {
                            if !first {
                                out.push_str(", ");
                            }
                            first = false;
                            out.push_str(call);
                        }
                        out.push_str("\n```\n\n");
                    }
                }
                _ => {}
            }
        }
    }
    out
}

const IDLE_POLL_TIMEOUT: Duration = Duration::from_secs(10);
const RELAY_POLL_INTERVAL: Duration = Duration::from_secs(10);

fn relay_state(paths: &Paths) -> serde_json::Value {
    freedas_core::read_capped_utf8(&paths.state_dir.join("relay.json"), 256 * 1024, true)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| serde_json::json!({"running": false}))
}

#[derive(Debug, Default)]
struct RelayStateCache {
    checked: bool,
    exists: bool,
    len: u64,
    modified: Option<std::time::SystemTime>,
    running: bool,
    #[cfg(test)]
    reads: usize,
}

impl RelayStateCache {
    fn is_running(&mut self, paths: &Paths) -> bool {
        let path = paths.state_dir.join("relay.json");
        let meta = match std::fs::symlink_metadata(&path) {
            Ok(meta) if !meta.file_type().is_symlink() && meta.is_file() => meta,
            _ => {
                self.checked = true;
                self.exists = false;
                self.len = 0;
                self.modified = None;
                self.running = false;
                return false;
            }
        };
        let len = meta.len();
        let modified = meta.modified().ok();
        if self.checked && self.exists && self.len == len && self.modified == modified {
            return self.running;
        }
        #[cfg(test)]
        {
            self.reads += 1;
        }
        self.checked = true;
        self.exists = true;
        self.len = len;
        self.modified = modified;
        self.running = freedas_core::read_capped_utf8(&path, 256 * 1024, true)
            .ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .and_then(|v| v["running"].as_bool())
            .unwrap_or(false);
        self.running
    }
}

fn statusline_shows_relay(statusline: Option<&[String]>) -> bool {
    match statusline {
        None => true,
        Some(items) => items
            .iter()
            .any(|raw| view::canonical_statusline_item(raw) == Some("relay")),
    }
}

fn statusline_shows_quota(statusline: Option<&[String]>) -> bool {
    statusline.is_some_and(|items| {
        items
            .iter()
            .any(|raw| view::canonical_statusline_item(raw) == Some("quota"))
    })
}

fn short_quota_tokens(n: u64) -> String {
    view::short_tokens(n.min(i64::MAX as u64) as i64)
}

fn format_quota_window_compact(
    label: &str,
    summary: &UsageWindowSummary,
    turns_cap: Option<u64>,
    tokens_cap: Option<u64>,
) -> Option<String> {
    let tokens = summary.tokens();
    let body = match (turns_cap, tokens_cap) {
        (Some(tc), Some(kc)) => format!(
            "{}/{tc} {}/{}tok",
            summary.turns,
            short_quota_tokens(tokens),
            short_quota_tokens(kc)
        ),
        (Some(tc), None) => format!("{}/{tc}", summary.turns),
        (None, Some(kc)) => format!(
            "{}/{}tok",
            short_quota_tokens(tokens),
            short_quota_tokens(kc)
        ),
        (None, None) if summary.turns > 0 || tokens > 0 => {
            format!("{}t/{}tok", summary.turns, short_quota_tokens(tokens))
        }
        (None, None) => return None,
    };
    Some(format!("{label} {body}"))
}

fn format_quota_status_summary(
    w5: &UsageWindowSummary,
    w7: &UsageWindowSummary,
    router: &RouterConfig,
) -> String {
    let mut parts = Vec::with_capacity(2);
    if let Some(p5) =
        format_quota_window_compact("5h", w5, router.window_5h_turns, router.window_5h_tokens)
    {
        parts.push(p5);
    }
    if let Some(p7) =
        format_quota_window_compact("7d", w7, router.weekly_turns, router.weekly_tokens)
    {
        parts.push(p7);
    }
    if parts.is_empty() {
        format!(
            "5h {}t/{}tok 7d {}t/{}tok",
            w5.turns,
            short_quota_tokens(w5.tokens()),
            w7.turns,
            short_quota_tokens(w7.tokens())
        )
    } else {
        parts.join(" ")
    }
}

fn refresh_quota_status_summary(db: &Db, cfg: &Config) -> Option<String> {
    if !statusline_shows_quota(cfg.tui.statusline.as_deref()) {
        return None;
    }
    let now_ms = freedas_core::paths::now_ms();
    let w5 = db.usage_window_at(now_ms, WINDOW_5H_MS, None, None).ok()?;
    let w7 = db.usage_window_at(now_ms, WINDOW_7D_MS, None, None).ok()?;
    Some(format_quota_status_summary(&w5, &w7, &cfg.router))
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn visible_usage_or_relay_changed(
    statusline: Option<&[String]>,
    project: &str,
    branch: &str,
    agent: &str,
    model_shown: &str,
    session: Option<&str>,
    collab_plan: bool,
    auto: bool,
    manual: bool,
    sandbox: bool,
    context_pct: Option<u8>,
    width: u16,
    prev_usage: (i64, i64, f64),
    next_usage: (i64, i64, f64),
    prev_relay: bool,
    next_relay: bool,
) -> bool {
    visible_usage_or_relay_changed_with_quota(
        statusline,
        project,
        branch,
        agent,
        model_shown,
        session,
        collab_plan,
        auto,
        manual,
        sandbox,
        context_pct,
        None,
        width,
        prev_usage,
        next_usage,
        prev_relay,
        next_relay,
    )
}

#[allow(clippy::too_many_arguments)]
fn visible_usage_or_relay_changed_with_quota(
    statusline: Option<&[String]>,
    project: &str,
    branch: &str,
    agent: &str,
    model_shown: &str,
    session: Option<&str>,
    collab_plan: bool,
    auto: bool,
    manual: bool,
    sandbox: bool,
    context_pct: Option<u8>,
    quota: Option<&str>,
    width: u16,
    prev_usage: (i64, i64, f64),
    next_usage: (i64, i64, f64),
    prev_relay: bool,
    next_relay: bool,
) -> bool {
    if next_usage != prev_usage
        && view::header_line(project, branch, agent, model_shown, prev_usage, width)
            != view::header_line(project, branch, agent, model_shown, next_usage, width)
    {
        return true;
    }
    let status_has_usage = statusline.is_some_and(|items| {
        items
            .iter()
            .any(|raw| matches!(view::canonical_statusline_item(raw), Some("usage" | "cost")))
    });
    let check_status = next_relay != prev_relay || (status_has_usage && next_usage != prev_usage);
    if !check_status {
        return false;
    }
    let prev_data = view::StatuslineData {
        project,
        branch,
        agent,
        model: model_shown,
        usage: prev_usage,
        session,
        collab_plan,
        auto,
        manual,
        sandbox,
        relay: prev_relay,
        context_pct,
        quota,
    };
    let next_data = view::StatuslineData {
        project,
        branch,
        agent,
        model: model_shown,
        usage: next_usage,
        session,
        collab_plan,
        auto,
        manual,
        sandbox,
        relay: next_relay,
        context_pct,
        quota,
    };
    view::status_right_with_config(statusline, &prev_data, width)
        != view::status_right_with_config(statusline, &next_data, width)
}

/// Write one dotted key to the global config and reload it with the active
/// profile/CLI overrides; a value the config layer rejects is rolled back so a
/// typo cannot brick the next start.
fn save_setting_with(
    paths: &Paths,
    load_opts: &freedas_core::config::LoadOptions,
    path: &str,
    value: serde_json::Value,
) -> Result<(Config, Vec<freedas_core::config::ConfigLayerInfo>), String> {
    let (file, previous) = config_panel::save(paths, path, value).map_err(|e| e.to_string())?;
    match freedas_core::config::load_detailed(paths, load_opts) {
        Ok(pair) => Ok(pair),
        Err(e) => {
            // A save that created the file is undone by removing it; an empty
            // file would fail every later load.
            match previous {
                Some(bytes) => {
                    let _ = std::fs::write(&file, bytes);
                }
                None => {
                    let _ = std::fs::remove_file(&file);
                }
            }
            Err(e.to_string())
        }
    }
}

#[cfg(test)]
fn save_setting(paths: &Paths, path: &str, value: serde_json::Value) -> Result<Config, String> {
    save_setting_with(paths, &Default::default(), path, value).map(|(cfg, _)| cfg)
}

fn ensure_commands<'a>(
    slot: &'a mut Option<Vec<SlashCommand>>,
    project_root: &std::path::Path,
    paths: &Paths,
    extra_skill_dirs: &[String],
    trust_project: bool,
) -> &'a [SlashCommand] {
    slot.get_or_insert_with(|| {
        discover_commands(project_root, paths, extra_skill_dirs, trust_project)
    })
}

fn ensure_runner(
    slot: &mut Option<Arc<freedas_session::Runner>>,
    db: &Arc<Db>,
    paths: &Paths,
    cfg: &Config,
    auth_snapshot: &freedas_provider::AuthSnapshot,
) -> Arc<freedas_session::Runner> {
    slot.get_or_insert_with(|| {
        Arc::new(freedas_session::Runner::with_auth_snapshot(
            db.clone(),
            paths.clone(),
            cfg.clone(),
            auth_snapshot,
        ))
    })
    .clone()
}

fn refresh_auth_state(
    paths: &Paths,
    cfg: &Config,
    db: &Arc<Db>,
    auth_snapshot: &mut freedas_provider::AuthSnapshot,
    auth_status: &mut freedas_provider::ActiveAuthStatus,
    runner: &mut Option<Arc<freedas_session::Runner>>,
    slash_arg_cache: &mut SlashArgCache,
) -> bool {
    *auth_snapshot = freedas_provider::AuthSnapshot::load(&paths.data_dir);
    *auth_status = auth_snapshot.active_status(Some(cfg));
    if runner.is_some() {
        *runner = Some(Arc::new(freedas_session::Runner::with_auth_snapshot(
            db.clone(),
            paths.clone(),
            cfg.clone(),
            auth_snapshot,
        )));
    }
    slash_arg_cache.invalidate();
    auth_status.signed_in
}

/// Adopt a reloaded config in the UI and the runner; callers keep the old one
/// when `save_setting_with` fails.
#[allow(clippy::too_many_arguments)]
fn reload_into(
    cfg: &mut Config,
    layers: &mut Vec<freedas_core::config::ConfigLayerInfo>,
    runner: &mut Option<Arc<freedas_session::Runner>>,
    paths: &Paths,
    db: &Arc<Db>,
    auth_snapshot: &freedas_provider::AuthSnapshot,
    next: Config,
    next_layers: Vec<freedas_core::config::ConfigLayerInfo>,
) {
    *cfg = next;
    *layers = next_layers;
    if runner.is_some() {
        *runner = Some(Arc::new(freedas_session::Runner::with_auth_snapshot(
            db.clone(),
            paths.clone(),
            cfg.clone(),
            auth_snapshot,
        )));
    }
}

#[allow(clippy::too_many_arguments)]
fn reload_into_with_quota(
    cfg: &mut Config,
    layers: &mut Vec<freedas_core::config::ConfigLayerInfo>,
    runner: &mut Option<Arc<freedas_session::Runner>>,
    paths: &Paths,
    db: &Arc<Db>,
    auth_snapshot: &freedas_provider::AuthSnapshot,
    quota_status_summary: &mut Option<String>,
    next: Config,
    next_layers: Vec<freedas_core::config::ConfigLayerInfo>,
) {
    reload_into(
        cfg,
        layers,
        runner,
        paths,
        db,
        auth_snapshot,
        next,
        next_layers,
    );
    *quota_status_summary = refresh_quota_status_summary(db, cfg);
}

struct ProjectSwitchCtx<'a> {
    db: &'a Arc<Db>,
    load_opts: &'a freedas_core::config::LoadOptions,
    auth_snapshot: &'a freedas_provider::AuthSnapshot,
    project_root: &'a mut std::path::PathBuf,
    paths: &'a mut Paths,
    project_id: &'a mut String,
    cfg: &'a mut Config,
    layers: &'a mut Vec<freedas_core::config::ConfigLayerInfo>,
    runner: &'a mut Option<Arc<freedas_session::Runner>>,
    vim_mode: &'a mut bool,
    branch: &'a mut String,
    commands: &'a mut Option<Vec<SlashCommand>>,
    slash_items: &'a mut Option<Vec<popup::Row>>,
    skill_items: &'a mut Option<Vec<popup::Row>>,
    help_text: &'a mut Option<Vec<String>>,
    slash_arg_cache: &'a mut SlashArgCache,
    file_items: &'a mut Vec<popup::Row>,
    file_index_rev: &'a mut u64,
    file_index_rx: &'a mut Option<mpsc::Receiver<FileIndexResult>>,
    file_index_started: &'a mut bool,
    current_session: &'a mut Option<String>,
    last_message: &'a mut Option<String>,
    last_prompt: &'a mut Option<String>,
    context_pct: &'a mut Option<u8>,
    last_error: &'a mut Option<String>,
    history: &'a mut Vec<String>,
    history_loaded: &'a mut bool,
    history_pos: &'a mut Option<usize>,
    history_draft: &'a mut Option<String>,
    usage: &'a mut (i64, i64, f64),
    quota_status_summary: &'a mut Option<String>,
    transcript: &'a mut Transcript,
    tail_mark: &'a mut usize,
    scroll: &'a mut u16,
    session_rules: &'a Arc<Mutex<Vec<freedas_core::config::PermissionRule>>>,
    session_goal: &'a mut Option<String>,
    disabled_mcps: &'a mut Vec<String>,
    transcript_selection: &'a mut selection::TranscriptSelection,
}

fn switch_project_context(
    ctx: ProjectSwitchCtx<'_>,
    target: std::path::PathBuf,
) -> Result<(), String> {
    let pid = ctx.db.ensure_project(&target).map_err(|e| e.to_string())?;
    *ctx.project_root = target;
    *ctx.paths = Paths::resolve(ctx.project_root.clone());
    *ctx.project_id = pid;
    if let Ok((next_cfg, next_layers)) =
        freedas_core::config::load_detailed(ctx.paths, ctx.load_opts)
    {
        reload_into_with_quota(
            ctx.cfg,
            ctx.layers,
            ctx.runner,
            ctx.paths,
            ctx.db,
            ctx.auth_snapshot,
            ctx.quota_status_summary,
            next_cfg,
            next_layers,
        );
        if let Some(theme) = ctx.cfg.theme.as_deref() {
            let _ = style::set_theme(theme);
        }
        *ctx.vim_mode = ctx.cfg.vim_mode;
    } else {
        *ctx.runner = None;
        *ctx.quota_status_summary = refresh_quota_status_summary(ctx.db, ctx.cfg);
    }
    freedas_skill::invalidate_discovery_cache();
    *ctx.commands = None;
    *ctx.slash_items = None;
    *ctx.skill_items = None;
    *ctx.help_text = None;
    ctx.slash_arg_cache.invalidate();
    hyperlinks::invalidate_file_cache();
    ctx.file_items.clear();
    *ctx.file_index_rev = ctx.file_index_rev.wrapping_add(1).max(1);
    *ctx.file_index_rx = None;
    *ctx.file_index_started = false;
    *ctx.branch = branch_of(ctx.project_root).unwrap_or_else(|| "no git".into());

    // Reset session, transcript, history, and usage state so the previous
    // project's messages or prompt history cannot leak into the new directory.
    *ctx.current_session = None;
    *ctx.last_message = None;
    *ctx.last_prompt = None;
    *ctx.context_pct = None;
    *ctx.last_error = None;
    ctx.transcript.clear();
    *ctx.tail_mark = 0;
    *ctx.scroll = 0;
    ctx.history.clear();
    *ctx.history_loaded = false;
    *ctx.history_pos = None;
    *ctx.history_draft = None;
    ctx.session_rules.lock().unwrap().clear();
    *ctx.session_goal = None;
    ctx.disabled_mcps.clear();
    ctx.transcript_selection.clear();
    *ctx.usage = usage_of(ctx.db, ctx.current_session.as_deref());
    Ok(())
}

fn transcript_point_at(
    area: ratatui::layout::Rect,
    offset: usize,
    total: usize,
    col: u16,
    row: u16,
) -> (usize, u16) {
    let rel_y = row.saturating_sub(area.y) as usize;
    let line_idx = (offset + rel_y).min(total.saturating_sub(1));
    (line_idx, col.saturating_sub(area.x))
}

fn autoscroll_transcript_for_drag(
    area: ratatui::layout::Rect,
    total: usize,
    scroll: &mut u16,
    offset: &mut usize,
    row: u16,
) {
    if area.height == 0 || total <= area.height as usize {
        return;
    }
    let max_scroll = total
        .saturating_sub(area.height as usize)
        .min(u16::MAX as usize) as u16;
    if row < area.y {
        let step = (area.y - row).clamp(1, 3);
        *scroll = (*scroll).saturating_add(step).min(max_scroll);
    } else if row >= area.bottom() {
        let step = (row - area.bottom() + 1).clamp(1, 3);
        *scroll = (*scroll).saturating_sub(step);
    } else {
        return;
    }
    *offset = total
        .saturating_sub(area.height as usize)
        .saturating_sub(*scroll as usize);
}

#[allow(clippy::too_many_arguments)]
fn handle_transcript_drag(
    sel: &mut selection::TranscriptSelection,
    transcript: &mut Transcript,
    live_text: &std::sync::Mutex<String>,
    frame_width: usize,
    area: ratatui::layout::Rect,
    offset: &mut usize,
    total: usize,
    scroll: &mut u16,
    col: u16,
    row: u16,
) {
    autoscroll_transcript_for_drag(area, total, scroll, offset, row);
    handle_transcript_mouse(
        sel,
        transcript,
        live_text,
        frame_width,
        area,
        *offset,
        total,
        col,
        row,
        true,
    );
}

fn apply_composer_horizontal_key(composer: &mut Composer, key: KeyEvent) {
    let word =
        key.modifiers.contains(KeyModifiers::ALT) || key.modifiers.contains(KeyModifiers::CONTROL);
    match key.code {
        KeyCode::Left if word => composer.word_backward(),
        KeyCode::Right if word => composer.word_forward(),
        KeyCode::Left => composer.left(),
        KeyCode::Right => composer.right(),
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_transcript_mouse(
    sel: &mut selection::TranscriptSelection,
    transcript: &mut Transcript,
    live_text: &std::sync::Mutex<String>,
    frame_width: usize,
    area: ratatui::layout::Rect,
    offset: usize,
    total: usize,
    col: u16,
    row: u16,
    is_drag: bool,
) {
    if !is_drag
        && (total == 0
            || col < area.x
            || col >= area.right()
            || row < area.y
            || row >= area.bottom())
    {
        sel.clear();
        return;
    }
    let cx = if is_drag {
        col.clamp(area.x, area.right().saturating_sub(1))
    } else {
        col
    };
    let cy = if is_drag {
        row.clamp(area.y, area.bottom().saturating_sub(1))
    } else {
        row
    };
    let (line_idx, rel_col) = transcript_point_at(area, offset, total, cx, cy);
    let live = live_text.lock().unwrap();
    let segments = transcript.display_segments(&live, frame_width);
    let line = selection::line_at_segments(&segments, line_idx);
    if is_drag {
        sel.update_drag(line_idx, rel_col, line, area.width);
    } else {
        sel.begin_click(line_idx, rel_col, col, row, line, area.width);
    }
}

fn copy_active_selection(
    sel: &selection::TranscriptSelection,
    transcript: &mut Transcript,
    live_text: &std::sync::Mutex<String>,
    frame_width: usize,
    copied_at: &mut Option<Instant>,
) {
    let selected = {
        let live = live_text.lock().unwrap();
        let segments = transcript.display_segments(&live, frame_width);
        sel.extract_text(&segments)
    };
    if !selected.is_empty() && copy_to_clipboard(&selected).is_ok() {
        *copied_at = Some(Instant::now());
    }
}

/// Persist a setting and hand the reloaded config to the UI and the runner.
/// Returns whether the value was saved.
#[allow(clippy::too_many_arguments)]
fn apply_setting(
    cfg: &mut Config,
    layers: &mut Vec<freedas_core::config::ConfigLayerInfo>,
    runner: &mut Option<Arc<freedas_session::Runner>>,
    auth_snapshot: &freedas_provider::AuthSnapshot,
    panel: &mut config_panel::Panel,
    paths: &Paths,
    load_opts: &freedas_core::config::LoadOptions,
    db: &Arc<Db>,
    quota_status_summary: &mut Option<String>,
    path: &str,
    value: serde_json::Value,
) -> bool {
    match save_setting_with(paths, load_opts, path, value) {
        Ok((next, next_layers)) => {
            reload_into_with_quota(
                cfg,
                layers,
                runner,
                paths,
                db,
                auth_snapshot,
                quota_status_summary,
                next,
                next_layers,
            );
            panel.editing = None;
            panel.reload(cfg);
            panel.notice = Some((format!("saved {path}"), Instant::now()));
            true
        }
        Err(e) => {
            panel.notice = Some((format!("not saved: {e}"), Instant::now()));
            false
        }
    }
}

fn model_variants_for(
    catalog: &[freedas_catalog::ModelInfo],
    model_id: &str,
) -> Option<Vec<String>> {
    if let Some(m) = freedas_catalog::get_model(catalog, model_id)
        .or_else(|| freedas_catalog::get_model(freedas_catalog::builtin(), model_id))
    {
        return Some(m.variants.iter().map(|v| v.to_string()).collect());
    }
    let (prov, id) = model_id.split_once('/')?;
    let inferred = freedas_catalog::model_info_for_discovered(prov, id);
    (!inferred.variants.is_empty())
        .then(|| inferred.variants.iter().map(|v| v.to_string()).collect())
}

fn model_supports_variant(
    catalog: &[freedas_catalog::ModelInfo],
    model_id: &str,
    variant: &str,
) -> bool {
    model_variants_for(catalog, model_id)
        .is_some_and(|variants| variants.iter().any(|v| v == variant))
}

fn normalize_model_arg(arg: &str) -> Cow<'_, str> {
    let trimmed = arg.trim();
    if trimmed.eq_ignore_ascii_case("clear") || trimmed.eq_ignore_ascii_case("reset") {
        Cow::Borrowed("freedas/auto")
    } else {
        freedas_core::config::normalize_model_alias(trimmed)
    }
}

fn sync_active_session_model(
    db: &Db,
    current_session: Option<&str>,
    model: Option<&str>,
    variant: Option<&str>,
) {
    let Some(sid) = current_session else {
        return;
    };
    let Some((prov, id)) = model.and_then(|m| m.split_once('/')) else {
        return;
    };
    let clean_variant = variant.map(str::trim).filter(|v| !v.is_empty());
    let _ = db.set_session_model(sid, prov, id, clean_variant);
}

fn active_session_label(db: &Db, current_session: Option<&str>) -> Option<String> {
    let sid = current_session?;
    Some(
        db.session_full(sid)
            .ok()
            .flatten()
            .map(|meta| format_session_ref(&meta.title, sid))
            .unwrap_or_else(|| sid.to_string()),
    )
}

#[allow(clippy::too_many_arguments)]
fn apply_model_command(
    arg: &str,
    catalog: &[freedas_catalog::ModelInfo],
    paths: &Paths,
    load_opts: &freedas_core::config::LoadOptions,
    db: &Arc<Db>,
    cfg: &mut Config,
    layers: &mut Vec<freedas_core::config::ConfigLayerInfo>,
    runner: &mut Option<Arc<freedas_session::Runner>>,
    auth_snapshot: &freedas_provider::AuthSnapshot,
    model: &mut Option<String>,
    variant: &mut Option<String>,
    transcript: &mut Transcript,
) {
    let resolved_arg = normalize_model_arg(arg);
    let arg = resolved_arg.as_ref();
    if let Err(e) = freedas_core::config::check_model(arg) {
        transcript.push(format!("invalid model: {e}"));
        return;
    }
    let state_unsupported = variant
        .as_deref()
        .is_some_and(|v| !model_supports_variant(catalog, arg, v));
    let config_unsupported = cfg
        .variant
        .as_deref()
        .is_some_and(|v| !model_supports_variant(catalog, arg, v));

    match save_setting_with(paths, load_opts, "model", serde_json::json!(arg)) {
        Ok((next, next_layers)) => {
            reload_into(
                cfg,
                layers,
                runner,
                paths,
                db,
                auth_snapshot,
                next,
                next_layers,
            );
            *model = Some(arg.to_string());
            let mut cleared = false;
            if state_unsupported {
                *variant = None;
                cleared = true;
            }
            if state_unsupported || config_unsupported {
                match save_setting_with(paths, load_opts, "variant", serde_json::Value::Null) {
                    Ok((next2, next_layers2)) => {
                        reload_into(
                            cfg,
                            layers,
                            runner,
                            paths,
                            db,
                            auth_snapshot,
                            next2,
                            next_layers2,
                        );
                    }
                    Err(e) => transcript.push(format!("variant not cleared: {e}")),
                }
            }
            if cleared {
                transcript.push(format!("model -> {arg} (variant cleared)"));
            } else {
                transcript.push(format!("model -> {arg}"));
            }
        }
        Err(e) => {
            *model = Some(arg.to_string());
            if state_unsupported {
                *variant = None;
                transcript.push(format!(
                    "model -> {arg} (session only: {e}; variant cleared)"
                ));
            } else {
                transcript.push(format!("model -> {arg} (session only: {e})"));
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct AttachedImage {
    id: usize,
    path: std::path::PathBuf,
    dims: Option<(u32, u32)>,
}

impl AttachedImage {
    fn chip(&self) -> String {
        format!("[Image #{}]", self.id)
    }

    fn badge_label(&self) -> String {
        let name = self
            .path
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| one_line(n, 24))
            .unwrap_or_else(|| "image".to_string());
        match self.dims {
            Some((w, h)) => format!("[Image #{}] {name} ({w}x{h})", self.id),
            None => format!("[Image #{}] {name}", self.id),
        }
    }
}

#[derive(Clone, Debug, Default)]
struct AttachedImageStore {
    next_id: usize,
    items: Vec<AttachedImage>,
}

impl AttachedImageStore {
    fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.items.len()
    }

    fn clear(&mut self) {
        self.items.clear();
    }

    #[cfg(test)]
    fn paths(&self) -> Vec<std::path::PathBuf> {
        self.items.iter().map(|i| i.path.clone()).collect()
    }

    fn push(&mut self, path: std::path::PathBuf) -> Option<usize> {
        if self.items.len() >= freedas_provider::MAX_IMAGE_COUNT {
            return None;
        }
        self.next_id += 1;
        let id = self.next_id;
        let dims = clipboard::read_image_dimensions(&path);
        self.items.push(AttachedImage { id, path, dims });
        Some(id)
    }

    fn placeholder_span_at(&self, text: &str, char_idx: usize) -> Option<(usize, usize)> {
        if self.items.is_empty() {
            return None;
        }
        let b_idx = text
            .char_indices()
            .nth(char_idx)
            .map(|(b, _)| b)
            .unwrap_or(text.len());
        for item in &self.items {
            let chip = item.chip();
            let mut search_from = 0usize;
            while let Some(rel) = text[search_from..].find(&chip) {
                let start_b = search_from + rel;
                let end_b = start_b + chip.len();
                if b_idx >= start_b && b_idx < end_b {
                    let start_c = text[..start_b].chars().count();
                    let end_c = start_c + chip.chars().count();
                    return Some((start_c, end_c));
                }
                search_from = end_b;
            }
        }
        None
    }

    fn prune_missing(&mut self, text: &str) {
        if self.items.is_empty() {
            return;
        }
        self.items.retain(|item| text.contains(&item.chip()));
    }

    fn badge(&self) -> Option<String> {
        if self.items.is_empty() {
            return None;
        }
        let labels: Vec<String> = self.items.iter().map(AttachedImage::badge_label).collect();
        Some(if self.items.len() == 1 {
            format!("1 image: {}", labels[0])
        } else {
            format!("{} images: {}", self.items.len(), labels.join(", "))
        })
    }
}

fn active_model_variants(
    catalog: &[freedas_catalog::ModelInfo],
    model_id: Option<&str>,
) -> Option<Vec<String>> {
    model_variants_for(catalog, model_id?)
}

#[allow(clippy::too_many_arguments)]
fn apply_variant_command(
    raw_arg: &str,
    catalog: &[freedas_catalog::ModelInfo],
    paths: &Paths,
    load_opts: &freedas_core::config::LoadOptions,
    db: &Arc<Db>,
    cfg: &mut Config,
    layers: &mut Vec<freedas_core::config::ConfigLayerInfo>,
    runner: &mut Option<Arc<freedas_session::Runner>>,
    auth_snapshot: &freedas_provider::AuthSnapshot,
    model: Option<&str>,
    variant: &mut Option<String>,
    transcript: &mut Transcript,
) {
    let arg = raw_arg.trim();
    if arg.is_empty() {
        let active_model = model.or(cfg.model.as_deref());
        let avail = active_model_variants(catalog, active_model)
            .filter(|v| !v.is_empty())
            .map(|v| format!(" (available: {})", v.join(", ")))
            .unwrap_or_default();
        transcript.push(format!(
            "variant: {}{avail}",
            variant.as_deref().unwrap_or("auto")
        ));
        return;
    }

    if matches!(
        arg.to_ascii_lowercase().as_str(),
        "clear" | "none" | "auto" | "off" | "reset" | "default"
    ) {
        *variant = None;
        match save_setting_with(paths, load_opts, "variant", serde_json::Value::Null) {
            Ok((next, next_layers)) => {
                reload_into(
                    cfg,
                    layers,
                    runner,
                    paths,
                    db,
                    auth_snapshot,
                    next,
                    next_layers,
                );
                transcript.push("variant cleared (auto)".to_string());
            }
            Err(e) => transcript.push(format!("variant cleared (session only: {e})")),
        }
        return;
    }

    let Some(active_id) = model.or(cfg.model.as_deref()) else {
        transcript.push("no active model selected; choose a model first with /model".to_string());
        return;
    };
    let Some(allowed) = active_model_variants(catalog, Some(active_id)) else {
        transcript.push(format!("model `{active_id}` has no catalog variants"));
        return;
    };
    if allowed.is_empty() {
        transcript.push(format!("model `{active_id}` has no configurable variants"));
        return;
    }
    let Some(canonical) = allowed
        .iter()
        .find(|v| v.eq_ignore_ascii_case(arg))
        .cloned()
    else {
        transcript.push(format!(
            "unsupported variant `{arg}` for `{active_id}` (available: {})",
            allowed.join(", ")
        ));
        return;
    };

    *variant = Some(canonical.clone());
    match save_setting_with(paths, load_opts, "variant", serde_json::json!(canonical)) {
        Ok((next, next_layers)) => {
            reload_into(
                cfg,
                layers,
                runner,
                paths,
                db,
                auth_snapshot,
                next,
                next_layers,
            );
            transcript.push(format!("variant -> {canonical}"));
        }
        Err(e) => transcript.push(format!("variant -> {canonical} (session only: {e})")),
    }
}

/// Expand `[Pasted Content ...]` placeholders and strip image chips `[Image #N]`
/// when submitting, returning `(prompt_text, attached_image_paths)`.
fn finalize_submission(
    raw_draft: &str,
    large_pastes: &mut paste::LargePasteStore,
    attached_images: &mut AttachedImageStore,
) -> (String, Vec<std::path::PathBuf>) {
    let mut expanded = large_pastes.expand_and_clear(raw_draft);
    let items = std::mem::take(&mut attached_images.items);
    let mut kept = Vec::new();
    for item in items {
        let chip = item.chip();
        if expanded.contains(&chip) {
            expanded = expanded.replace(&chip, "");
            kept.push(item.path);
        } else if raw_draft == expanded && !raw_draft.contains("[Image #") {
            kept.push(item.path);
        }
    }
    let cleaned = expanded.trim().to_string();
    (cleaned, kept)
}

/// Populate initial composer text and visible `[Image #N]` chips from CLI
/// startup extras so CLI-attached images survive large pastes and additional
/// pasted images during `finalize_submission`.
fn apply_startup_extra(
    composer: &mut Composer,
    attached_images: &mut AttachedImageStore,
    extra: &TuiExtraOptions,
) {
    if let Some(init) = extra.initial_prompt.as_deref()
        && !init.is_empty()
    {
        composer.set(init);
    }
    if !extra.image_paths.is_empty() {
        attach_images_to_composer(composer, attached_images, extra.image_paths.clone());
    }
}

fn attach_images_to_composer(
    composer: &mut Composer,
    attached_images: &mut AttachedImageStore,
    paths: Vec<std::path::PathBuf>,
) -> usize {
    let mut added = 0usize;
    for path in paths {
        let Some(id) = attached_images.push(path) else {
            break;
        };
        let needs_space =
            !composer.text().is_empty() && !composer.text().ends_with(char::is_whitespace);
        if needs_space {
            composer.insert_str(&format!(" [Image #{id}] "));
        } else {
            composer.insert_str(&format!("[Image #{id}] "));
        }
        added += 1;
    }
    added
}

fn is_image_slash_command_paste(composer: &Composer, normalized: &str) -> bool {
    if normalized.contains('\n') {
        return false;
    }
    let before = composer.text_before_cursor();
    if before.contains('\n') {
        return false;
    }
    let mut combined = String::with_capacity(before.len() + normalized.len());
    combined.push_str(before);
    combined.push_str(normalized);
    matches!(
        combined.trim_start().strip_prefix("/image"),
        Some(rest) if rest.starts_with(char::is_whitespace)
    )
}

/// Insert pasted text into `composer`, extracting local image paths as `[Image #N]`
/// chips and collapsing >=10-line or >=1000-char pastes into placeholders.
fn apply_pasted_text(
    raw: &str,
    composer: &mut Composer,
    large_pastes: &mut paste::LargePasteStore,
    attached_images: &mut AttachedImageStore,
    transcript: &mut Transcript,
) {
    let normalized = paste::normalize_pasted_text(raw);
    if !is_image_slash_command_paste(composer, &normalized) {
        let (images, remaining) = paste::extract_pasted_image_paths(&normalized);
        if !images.is_empty() {
            let total = images.len();
            let added = attach_images_to_composer(composer, attached_images, images);
            if added > 0 {
                transcript.push(format!("attached {added} image(s)"));
            }
            if added < total {
                transcript.push(format!(
                    "image limit reached (max {}): skipped {} image(s)",
                    freedas_provider::MAX_IMAGE_COUNT,
                    total - added
                ));
            }
        }
        if remaining.is_empty() {
            return;
        }
        let inserted = large_pastes.collapse_if_large(&remaining, composer.text());
        composer.insert_str(&inserted);
        return;
    }
    let inserted = large_pastes.collapse_if_large(&normalized, composer.text());
    composer.insert_str(&inserted);
}

#[allow(clippy::too_many_arguments)]
fn apply_paste_burst_char(
    paste_burst: &mut paste::PasteBurst,
    ch: char,
    now: Instant,
    composer: &mut Composer,
    large_pastes: &mut paste::LargePasteStore,
    attached_images: &mut AttachedImageStore,
    transcript: &mut Transcript,
    shell_mode: &mut bool,
) -> bool {
    match paste_burst.on_char(ch, now) {
        paste::BurstAction::EmitChar(c) => {
            composer.insert_char(c);
            *shell_mode = composer.text().starts_with('!');
            true
        }
        paste::BurstAction::RetroCapture { retro_chars } => {
            composer.take_chars_before_cursor(retro_chars);
            *shell_mode = composer.text().starts_with('!');
            true
        }
        paste::BurstAction::Buffered => false,
        paste::BurstAction::FlushAndEmit { flushed, ch } => {
            apply_pasted_text(
                &flushed,
                composer,
                large_pastes,
                attached_images,
                transcript,
            );
            composer.insert_char(ch);
            *shell_mode = composer.text().starts_with('!');
            true
        }
    }
}

fn extract_at_mentions(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut i = 0usize;
    while i < chars.len() {
        let (b, ch) = chars[i];
        let at_word_start = i == 0 || chars[i - 1].1.is_whitespace();
        if ch == '@' && at_word_start && i + 1 < chars.len() {
            if chars[i + 1].1 == '"' {
                let start_b = b + 2;
                let mut j = i + 2;
                while j < chars.len() && chars[j].1 != '"' {
                    j += 1;
                }
                if j < chars.len() {
                    let token = &text[start_b..chars[j].0];
                    if !token.is_empty() && !out.iter().any(|existing| existing == token) {
                        out.push(token.to_string());
                    }
                    i = j + 1;
                    continue;
                }
            }
            let start_b = b + 1;
            let mut j = i + 1;
            while j < chars.len() && !chars[j].1.is_whitespace() {
                j += 1;
            }
            let end_b = if j < chars.len() {
                chars[j].0
            } else {
                text.len()
            };
            let token = &text[start_b..end_b];
            if !token.is_empty() && !out.iter().any(|existing| existing == token) {
                out.push(token.to_string());
            }
            i = j;
            continue;
        }
        i += 1;
    }
    out
}

fn check_at_mention_warning(root: &std::path::Path, rel_or_path: &str) -> Option<String> {
    use std::io::Read;

    const MAX_MENTION_BYTES: u64 = 1_048_576;
    const SNIFF_BYTES: usize = 8192;

    let raw = rel_or_path.trim();
    if raw.is_empty() {
        return None;
    }
    let resolve = |candidate: &str| {
        let p = std::path::Path::new(candidate);
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            root.join(p)
        }
    };
    let (label, full) = {
        let primary = resolve(raw);
        if primary.is_file() {
            (raw, primary)
        } else {
            let trimmed = raw.trim_end_matches([',', '.', ';', ':', ')', ']', '}']);
            let alt = resolve(trimmed);
            if !trimmed.is_empty() && alt.is_file() {
                (trimmed, alt)
            } else {
                return None;
            }
        }
    };

    let mut notes = Vec::new();
    if let Ok(meta) = std::fs::metadata(&full)
        && meta.len() > MAX_MENTION_BYTES
    {
        notes.push(format!(
            "exceeds 1 MiB ({:.1} MiB)",
            meta.len() as f64 / MAX_MENTION_BYTES as f64
        ));
    }
    if let Ok(file) = std::fs::File::open(&full) {
        let mut buf = Vec::with_capacity(512);
        if file.take(SNIFF_BYTES as u64).read_to_end(&mut buf).is_ok() && buf.contains(&0u8) {
            notes.push("appears to be binary".to_string());
        }
    }
    (!notes.is_empty()).then(|| format!("warning: @{label} {}", notes.join("; ")))
}

fn check_at_mention_warnings(root: &std::path::Path, text: &str) -> Vec<String> {
    extract_at_mentions(text)
        .into_iter()
        .filter_map(|m| check_at_mention_warning(root, &m))
        .collect()
}

/// Lazily populate `history` (oldest-first) from `freedas_db::prompt_history`.
fn ensure_prompt_history_loaded(
    db: &Db,
    project_id: &str,
    history: &mut Vec<String>,
    loaded: &mut bool,
) {
    if *loaded {
        return;
    }
    *loaded = true;
    let rows = match db.list_prompt_history(200, Some(project_id)) {
        Ok(r) if !r.is_empty() => r,
        _ => db.list_prompt_history(200, None).unwrap_or_default(),
    };
    let mut loaded_items: Vec<String> = Vec::with_capacity(rows.len());
    for row in rows.into_iter().rev() {
        let trimmed = row.prompt_text.trim().to_string();
        if !trimmed.is_empty() && loaded_items.last() != Some(&trimmed) {
            loaded_items.push(trimmed);
        }
    }
    for existing in history.drain(..) {
        if !existing.is_empty() && loaded_items.last() != Some(&existing) {
            loaded_items.push(existing);
        }
    }
    *history = loaded_items;
}

fn canonical_slash_arg_cmd(cmd: &str) -> &str {
    match cmd {
        "model" | "models" => "model",
        "variant" | "variants" => "variants",
        "agent" | "agents" => "agent",
        "mcp" | "mcps" => "mcp",
        "memory" | "memories" => "memories",
        "preset" | "presets" => "presets",
        "plugin" | "plugins" => "plugins",
        "keymap" | "shortcuts" => "keymap",
        "permissions" | "approvals" => "permissions",
        "sessions" | "resume" | "fork" | "archive" | "delete" => "sessions",
        other => other,
    }
}

fn cd_dir_prefix(arg: &str) -> &str {
    match arg.rfind(['/', std::path::MAIN_SEPARATOR]) {
        Some(idx) => &arg[..=idx],
        None => "",
    }
}

fn resolve_cd_target(
    root: &std::path::Path,
    home: &std::path::Path,
    raw_arg: &str,
) -> std::path::PathBuf {
    if raw_arg == "~" {
        return home.to_path_buf();
    }
    if let Some(rest) = raw_arg.strip_prefix("~/") {
        return home.join(rest);
    }
    let raw = std::path::PathBuf::from(raw_arg);
    if raw.is_absolute() {
        raw
    } else {
        root.join(raw)
    }
}

fn cd_arg_rows(root: &std::path::Path, home: &std::path::Path, arg: &str) -> Vec<popup::Row> {
    let dir_prefix = cd_dir_prefix(arg);
    let typed_leaf = &arg[dir_prefix.len()..];
    let show_hidden = typed_leaf.starts_with('.');
    let search_dir = if dir_prefix.is_empty() {
        root.to_path_buf()
    } else {
        resolve_cd_target(root, home, dir_prefix)
    };
    let mut names: Vec<String> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&search_dir) {
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name == ".git" || (!show_hidden && name.starts_with('.')) {
                continue;
            }
            let is_dir = entry
                .file_type()
                .map(|ft| ft.is_dir() || (ft.is_symlink() && entry.path().is_dir()))
                .unwrap_or(false);
            if is_dir {
                names.push(name);
                if names.len() >= 1000 {
                    break;
                }
            }
        }
    }
    names.sort_by(|a, b| {
        a.bytes()
            .map(|c| c.to_ascii_lowercase())
            .cmp(b.bytes().map(|c| c.to_ascii_lowercase()))
    });
    let mut rows = Vec::with_capacity(names.len() + 2);
    if dir_prefix.is_empty() && typed_leaf.starts_with('.') {
        rows.push(popup::detailed_row("../", "../", "parent directory", "../"));
    }
    if dir_prefix.is_empty() && typed_leaf.starts_with('~') {
        rows.push(popup::detailed_row("~/", "~/", "home directory", "~/"));
    }
    for name in names {
        let cand = format!("{dir_prefix}{name}/");
        rows.push(popup::detailed_row(
            cand.clone(),
            cand.clone(),
            "directory",
            cand,
        ));
    }
    rows
}

/// Cache `/<cmd> <arg>` completions per `(command, query, rev)` so idle redraws
/// and keystrokes do not repeatedly query SQLite or the provider catalog.
#[derive(Default)]
struct SlashArgCache {
    rev: u64,
    rows_key: Option<(String, String, u64)>,
    rows: Vec<popup::Row>,
    picks_key: Option<(String, String, u64)>,
    picks: Vec<usize>,
    scratch: popup::RankScratch,
    #[cfg(test)]
    row_builds: usize,
    #[cfg(test)]
    pick_builds: usize,
}

impl SlashArgCache {
    fn invalidate(&mut self) {
        self.rev = self.rev.wrapping_add(1);
        self.rows_key = None;
        self.picks_key = None;
    }

    #[cfg(test)]
    fn rows_for<F>(&mut self, cmd: &str, mut build: F) -> &[popup::Row]
    where
        F: FnMut(&str) -> Vec<popup::Row>,
    {
        self.rows_for_arg(cmd, "", |c, _| build(c))
    }

    fn rows_for_arg<F>(&mut self, cmd: &str, arg: &str, mut build: F) -> &[popup::Row]
    where
        F: FnMut(&str, &str) -> Vec<popup::Row>,
    {
        let canonical = canonical_slash_arg_cmd(cmd);
        let dir_scope = if canonical == "cd" {
            let dp = cd_dir_prefix(arg);
            let show_hidden = arg[dp.len()..].starts_with('.');
            let show_home = dp.is_empty() && arg.starts_with('~');
            if show_hidden || show_home {
                format!("{dp}:{}:{}", u8::from(show_hidden), u8::from(show_home))
            } else {
                dp.to_string()
            }
        } else {
            String::new()
        };
        let hit = self
            .rows_key
            .as_ref()
            .is_some_and(|(k, d, r)| k == canonical && *d == dir_scope && *r == self.rev);
        if !hit {
            self.rows = build(canonical, arg);
            self.rows_key = Some((canonical.to_string(), dir_scope, self.rev));
            self.picks_key = None;
            #[cfg(test)]
            {
                self.row_builds += 1;
            }
        }
        &self.rows
    }

    #[cfg(test)]
    fn rank_for<F>(&mut self, cmd: &str, query: &str, mut build: F) -> (&[popup::Row], &[usize])
    where
        F: FnMut(&str) -> Vec<popup::Row>,
    {
        self.rank_for_arg(cmd, query, |c, _| build(c))
    }

    fn rank_for_arg<F>(&mut self, cmd: &str, query: &str, build: F) -> (&[popup::Row], &[usize])
    where
        F: FnMut(&str, &str) -> Vec<popup::Row>,
    {
        let canonical = canonical_slash_arg_cmd(cmd);
        let _ = self.rows_for_arg(canonical, query, build);
        let pick_hit = self
            .picks_key
            .as_ref()
            .is_some_and(|(k, q, r)| k == canonical && q == query && *r == self.rev);
        if !pick_hit {
            self.picks =
                popup::rank_with_scratch(query, &self.rows, self.rows.len(), &mut self.scratch);
            self.picks_key = Some((canonical.to_string(), query.to_string(), self.rev));
            #[cfg(test)]
            {
                self.pick_builds += 1;
            }
        }
        (&self.rows, &self.picks)
    }
}

/// Candidate completion rows for `/<cmd> <arg>`.
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn slash_arg_rows_for_model(
    cmd: &str,
    paths: &Paths,
    root: &std::path::Path,
    cfg: &Config,
    db: &Db,
    project_id: &str,
    auth_snapshot: Option<&freedas_provider::AuthSnapshot>,
    active_model: Option<&str>,
) -> Vec<popup::Row> {
    slash_arg_rows_for_model_with_extras(
        cmd,
        paths,
        root,
        cfg,
        db,
        project_id,
        auth_snapshot,
        active_model,
        &[],
    )
}

#[allow(clippy::too_many_arguments)]
fn slash_arg_rows_for_model_with_extras(
    cmd: &str,
    paths: &Paths,
    root: &std::path::Path,
    cfg: &Config,
    db: &Db,
    project_id: &str,
    auth_snapshot: Option<&freedas_provider::AuthSnapshot>,
    active_model: Option<&str>,
    extra_models: &[String],
) -> Vec<popup::Row> {
    let catalog = || {
        configured_catalog_with_history(auth_snapshot, paths, cfg, db, active_model, extra_models)
    };
    match canonical_slash_arg_cmd(cmd) {
        "model" => {
            let mut rows: Vec<popup::Row> = catalog()
                .into_iter()
                .map(|m| {
                    popup::detailed_row(
                        m.full_id(),
                        m.full_id(),
                        format!("{} · {} · {}K", m.name, m.tier, m.context / 1000),
                        m.full_id(),
                    )
                })
                .collect();
            append_auto_model_row(&mut rows);
            rows
        }
        "variants" => {
            let model_id = active_model.or(cfg.model.as_deref());
            let mut rows: Vec<popup::Row> = active_model_variants(&catalog(), model_id)
                .unwrap_or_default()
                .into_iter()
                .map(|v| {
                    popup::detailed_row(
                        v.clone(),
                        v.clone(),
                        "model catalog variant".to_string(),
                        v,
                    )
                })
                .collect();
            rows.push(popup::detailed_row(
                "clear",
                "clear",
                "reset variant to auto",
                "clear",
            ));
            rows
        }
        "image" => vec![popup::detailed_row(
            "clear",
            "clear",
            "remove all attached images",
            "clear",
        )],
        "theme" => ["dark", "light", "high-contrast", "mono"]
            .into_iter()
            .map(|t| popup::row(t, t, t))
            .collect(),
        "sandbox" => [
            ("read-only", "no filesystem writes or network"),
            ("workspace-write", "write inside workspace only"),
            ("full-access", "unrestricted access (sandbox off)"),
        ]
        .into_iter()
        .map(|(s, desc)| popup::detailed_row(s, s, desc, s))
        .collect(),
        "sessions" => db
            .list_sessions(project_id, 40)
            .unwrap_or_default()
            .into_iter()
            .map(|s| {
                popup::detailed_row(
                    format!("{} {}", s.title, s.id),
                    s.id.clone(),
                    s.title.clone(),
                    s.id,
                )
            })
            .collect(),
        "unarchive" => db
            .list_sessions_filtered(project_id, 40, true, true)
            .unwrap_or_default()
            .into_iter()
            .map(|s| {
                popup::detailed_row(
                    format!("{} {}", s.title, s.id),
                    s.id.clone(),
                    s.title.clone(),
                    s.id,
                )
            })
            .collect(),
        "permissions" => [
            ("bypass", "never ask; explicit deny rules still block"),
            ("auto", "ask only for risky actions"),
            ("ask", "prompt before every action"),
        ]
        .into_iter()
        .map(|(p, desc)| popup::detailed_row(p, p, desc, p))
        .collect(),
        "mcp" => {
            let mut rows: Vec<popup::Row> = freedas_mcp::status_from_config_with_paths(paths, cfg)
                .into_iter()
                .map(|s| {
                    let detail = cfg
                        .mcp
                        .get(&s.name)
                        .map(|srv| mcp_detail_summary(paths, &s.name, srv, &s, false))
                        .unwrap_or_else(|| mcp_state_label(&s.state).to_string());
                    popup::detailed_row(
                        s.name.clone(),
                        s.name.clone(),
                        format!("{} | {detail}", mcp_state_label(&s.state)),
                        s.name,
                    )
                })
                .collect();
            rows.push(popup::detailed_row(
                "status",
                "status",
                "show live MCP status, auth hint, tool count, and last error",
                "status",
            ));
            rows
        }
        "agent" => {
            let default_model = active_model.or(cfg.model.as_deref());
            let mut rows: Vec<popup::Row> = primary_agents(root, cfg.trust_project_code)
                .into_iter()
                .map(|a| {
                    popup::detailed_row(
                        a.id.clone(),
                        a.id.clone(),
                        one_line(&format_agent_summary(&a, default_model), 64),
                        a.id,
                    )
                })
                .collect();
            rows.push(popup::detailed_row(
                "info",
                "info",
                "show mode, model, and permission summary for all agents",
                "info",
            ));
            rows
        }
        "memories" => {
            let mut rows = vec![popup::detailed_row(
                "forget",
                "forget",
                "forget a saved memory by id (/memories forget <id>)",
                "forget ",
            )];
            for (id, kind, text) in db.list_memories(Some(project_id), 25).unwrap_or_default() {
                rows.push(popup::detailed_row(
                    format!("{id} {kind} {text}"),
                    id.clone(),
                    format!("[{kind}] {}", one_line(&text, 56)),
                    id,
                ));
            }
            rows
        }
        "plugins" => collect_plugins_summary(paths, root, cfg)
            .into_iter()
            .map(|(name, source, detail)| {
                popup::detailed_row(
                    format!("{name} {source} {detail}"),
                    name.clone(),
                    format!("{source} | {detail}"),
                    name,
                )
            })
            .collect(),
        "statusline" => {
            let mut rows = vec![
                popup::detailed_row(
                    "default",
                    "default",
                    "restore built-in footer segments",
                    "default",
                ),
                popup::detailed_row("off", "off", "hide right-hand footer status", "off"),
                popup::detailed_row(
                    "model,branch,ctx,mode",
                    "model,branch,ctx,mode",
                    "compact model, branch, context, and mode preset",
                    "model,branch,ctx,mode",
                ),
            ];
            for &(name, desc) in view::STATUSLINE_ITEMS {
                rows.push(popup::detailed_row(name, name, desc, name));
            }
            rows
        }
        "warnings" => vec![popup::detailed_row(
            "clear",
            "clear",
            "clear retained session warnings",
            "clear",
        )],
        "presets" => preset_arg_rows(&cfg.tui.presets),
        _ => Vec::new(),
    }
}

#[allow(clippy::too_many_arguments)]
fn slash_arg_rows_for_query(
    cmd: &str,
    arg: &str,
    paths: &Paths,
    root: &std::path::Path,
    cfg: &Config,
    db: &Db,
    project_id: &str,
    auth_snapshot: Option<&freedas_provider::AuthSnapshot>,
    active_model: Option<&str>,
    extra_models: &[String],
) -> Vec<popup::Row> {
    if canonical_slash_arg_cmd(cmd) == "cd" {
        return cd_arg_rows(root, &paths.home, arg);
    }
    slash_arg_rows_for_model_with_extras(
        cmd,
        paths,
        root,
        cfg,
        db,
        project_id,
        auth_snapshot,
        active_model,
        extra_models,
    )
}

#[cfg(test)]
fn slash_arg_rows(
    cmd: &str,
    paths: &Paths,
    root: &std::path::Path,
    cfg: &Config,
    db: &Db,
    project_id: &str,
    auth_snapshot: Option<&freedas_provider::AuthSnapshot>,
) -> Vec<popup::Row> {
    slash_arg_rows_for_model(
        cmd,
        paths,
        root,
        cfg,
        db,
        project_id,
        auth_snapshot,
        cfg.model.as_deref(),
    )
}

#[derive(Debug, Clone)]
struct RedrawTracker {
    dirty: bool,
    last_spinner_step: Option<u128>,
}

impl Default for RedrawTracker {
    fn default() -> Self {
        Self {
            dirty: true,
            last_spinner_step: None,
        }
    }
}

impl RedrawTracker {
    fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    fn sync_run(&mut self, run_started: Option<Instant>, stream_changed: bool, now: Instant) {
        if let Some(started) = run_started {
            let step = now.saturating_duration_since(started).as_millis() / 100;
            if self.last_spinner_step != Some(step) || stream_changed {
                self.last_spinner_step = Some(step);
                self.dirty = true;
            }
        } else if self.last_spinner_step.is_some() {
            self.last_spinner_step = None;
            self.dirty = true;
        }
    }

    fn take_redraw(&mut self) -> bool {
        std::mem::replace(&mut self.dirty, false)
    }
}

fn poll_timeout_for_state(
    dirty: bool,
    paste_burst_active: bool,
    run_active: bool,
    has_bg_jobs: bool,
    login_pending: bool,
    file_index_pending: bool,
    has_countdown: bool,
) -> Duration {
    if dirty {
        Duration::ZERO
    } else if paste_burst_active {
        Duration::from_millis(20)
    } else if run_active || has_bg_jobs || login_pending || file_index_pending || has_countdown {
        Duration::from_millis(50)
    } else {
        IDLE_POLL_TIMEOUT
    }
}

fn resolve_sandbox_arg(arg: &str, current_policy: &str) -> Result<(String, String), String> {
    let normalized_current = freedas_core::config::normalize_sandbox_policy(current_policy)
        .unwrap_or_else(|_| "workspace-write".to_string());
    let trimmed = arg.trim();
    if let Some(mode) = trimmed
        .eq_ignore_ascii_case("on")
        .then_some("on")
        .or_else(|| trimmed.eq_ignore_ascii_case("auto").then_some("auto"))
    {
        let policy = if normalized_current == "full-access" {
            "workspace-write".to_string()
        } else {
            normalized_current
        };
        Ok((mode.to_string(), policy))
    } else if trimmed.eq_ignore_ascii_case("off") {
        Ok(("off".to_string(), "full-access".to_string()))
    } else {
        freedas_core::config::normalize_sandbox_policy(arg)
            .map(|policy| {
                let mode = if policy == "full-access" { "off" } else { "on" };
                (mode.to_string(), policy)
            })
            .map_err(|e| e.to_string())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CompletionKeyAction {
    NotHandled,
    Consumed,
    ExecuteSlash,
}

fn requires_inline_arg(cmd: &str) -> bool {
    matches!(
        cmd,
        "btw"
            | "side"
            | "move"
            | "cd"
            | "unarchive"
            | "quick-plan"
            | "plan-quick"
            | "deep-plan"
            | "plan-deep"
    )
}

fn is_newline_enter(key: crossterm::event::KeyEvent) -> bool {
    key.code == KeyCode::Enter
        && !key.modifiers.contains(KeyModifiers::CONTROL)
        && (key.modifiers.contains(KeyModifiers::SHIFT)
            || key.modifiers.contains(KeyModifiers::ALT))
}

fn prune_composer_draft(
    composer: &Composer,
    large_pastes: &mut paste::LargePasteStore,
    attached_images: &mut AttachedImageStore,
    shell_mode: &mut bool,
) {
    large_pastes.prune_missing(composer.text());
    attached_images.prune_missing(composer.text());
    *shell_mode = composer.text().starts_with('!');
}

fn clear_composer_draft(
    composer: &mut Composer,
    paste_burst: &mut paste::PasteBurst,
    large_pastes: &mut paste::LargePasteStore,
    attached_images: &mut AttachedImageStore,
    shell_mode: &mut bool,
) {
    composer.clear();
    paste_burst.reset();
    large_pastes.clear();
    attached_images.clear();
    *shell_mode = false;
}

fn composer_backspace(
    composer: &mut Composer,
    large_pastes: &mut paste::LargePasteStore,
    attached_images: &mut AttachedImageStore,
    shell_mode: &mut bool,
) {
    if *shell_mode && composer.cursor() == 0 {
        if composer.text().starts_with('!') {
            let rest = composer.text().trim_start_matches('!').to_string();
            composer.set(rest);
            composer.home();
        }
        prune_composer_draft(composer, large_pastes, attached_images, shell_mode);
        return;
    }
    if composer.cursor() > 0 {
        let target = composer.cursor() - 1;
        if let Some((start, end)) = large_pastes
            .placeholder_span_at(composer.text(), target)
            .or_else(|| attached_images.placeholder_span_at(composer.text(), target))
        {
            composer.delete_range(start, end);
        } else {
            composer.backspace();
        }
    } else {
        composer.backspace();
    }
    prune_composer_draft(composer, large_pastes, attached_images, shell_mode);
}

fn composer_delete(
    composer: &mut Composer,
    large_pastes: &mut paste::LargePasteStore,
    attached_images: &mut AttachedImageStore,
    shell_mode: &mut bool,
) {
    let cursor = composer.cursor();
    if let Some((start, end)) = large_pastes
        .placeholder_span_at(composer.text(), cursor)
        .or_else(|| attached_images.placeholder_span_at(composer.text(), cursor))
    {
        composer.delete_range(start, end);
    } else {
        composer.delete();
    }
    prune_composer_draft(composer, large_pastes, attached_images, shell_mode);
}

fn apply_restored_prompt(
    text: String,
    images: Vec<std::path::PathBuf>,
    composer: &mut Composer,
    attached_images: &mut AttachedImageStore,
    shell_mode: &mut bool,
) {
    let existing = composer.text().to_string();
    if existing.trim().is_empty() && attached_images.is_empty() {
        composer.set(text);
        if !images.is_empty() {
            attach_images_to_composer(composer, attached_images, images);
        }
    } else {
        if !text.is_empty() {
            if existing.trim().is_empty() {
                composer.set(text);
            } else {
                let separator = if existing.ends_with('\n') { "" } else { "\n" };
                composer.set(format!("{existing}{separator}{text}"));
            }
        }
        if !images.is_empty() {
            attach_images_to_composer(composer, attached_images, images);
        }
    }
    *shell_mode = composer.text().starts_with('!');
}

fn restore_queued_prompt(
    queue: &mut VecDeque<QueuedPrompt>,
    composer: &mut Composer,
    attached_images: &mut AttachedImageStore,
    shell_mode: &mut bool,
) -> bool {
    let Some(queued) = queue.pop_back() else {
        return false;
    };
    apply_restored_prompt(
        queued.text,
        queued.images,
        composer,
        attached_images,
        shell_mode,
    );
    true
}

fn restore_queued_or_steered_prompt(
    queue: &mut VecDeque<QueuedPrompt>,
    steer_queue: &Arc<Mutex<VecDeque<freedas_session::SteerMessage>>>,
    composer: &mut Composer,
    attached_images: &mut AttachedImageStore,
    shell_mode: &mut bool,
) -> bool {
    if restore_queued_prompt(queue, composer, attached_images, shell_mode) {
        return true;
    }
    let popped = steer_queue.lock().unwrap().pop_back();
    let Some(steered) = popped else {
        return false;
    };
    apply_restored_prompt(
        steered.text,
        steered.image_paths,
        composer,
        attached_images,
        shell_mode,
    );
    true
}

/// Drain unconsumed mid-run steer messages onto the front of `queue` in FIFO
/// order when a turn finishes, fails, or is interrupted so user input is never lost.
fn requeue_unconsumed_steers(
    steer_queue: &Arc<Mutex<VecDeque<freedas_session::SteerMessage>>>,
    queue: &mut VecDeque<QueuedPrompt>,
    session_id: Option<&str>,
) -> usize {
    let drained: Vec<freedas_session::SteerMessage> = {
        let mut guard = steer_queue.lock().unwrap();
        if guard.is_empty() {
            return 0;
        }
        guard.drain(..).collect()
    };
    let sid = session_id.map(str::to_string);
    let mut count = 0usize;
    for msg in drained.into_iter().rev() {
        if msg.text.trim().is_empty() && msg.image_paths.is_empty() {
            continue;
        }
        queue.push_front(QueuedPrompt {
            session_id: sid.clone(),
            text: msg.text,
            images: msg.image_paths,
        });
        count += 1;
    }
    count
}

fn copy_transcript_target_with<F>(transcript: &mut Transcript, arg: &str, copy_fn: F)
where
    F: FnOnce(&str) -> std::io::Result<()>,
{
    let target = arg.trim();
    let (toast, payload) = if target.is_empty() || target.eq_ignore_ascii_case("last") {
        match transcript.last_assistant() {
            Some(text) => ("copied last response", Some(text.to_string())),
            None => {
                transcript.push("no assistant response to copy".into());
                ("", None)
            }
        }
    } else if target.eq_ignore_ascii_case("code") {
        match transcript.last_code_block() {
            Some(code) => ("last code block copied to clipboard", Some(code)),
            None => {
                transcript.push("no fenced code block found in assistant responses".into());
                ("", None)
            }
        }
    } else if target.eq_ignore_ascii_case("all") {
        ("transcript copied to clipboard", Some(transcript.render()))
    } else {
        transcript.push("usage: /copy [last|all|code]".into());
        ("", None)
    };
    if let Some(raw) = payload {
        match copy_fn(&freedas_core::redact::redact(&raw)) {
            Ok(()) => transcript.push(toast.to_string()),
            Err(e) => transcript.push(format!("copy failed: {e}")),
        }
    }
}

fn push_review_result(
    transcript: &mut Transcript,
    last_error: &mut Option<String>,
    result: Result<freedas_review::ReviewResult, String>,
) {
    match result {
        Ok(review) => {
            let summary = review.summary.trim();
            if review.findings.is_empty() {
                if summary.is_empty() {
                    transcript.push("review: 0 findings".to_string());
                } else {
                    transcript.push(format!("review: {summary}"));
                }
            } else {
                if summary.is_empty() {
                    transcript.push(format!("review: {} findings", review.findings.len()));
                } else if summary.contains("finding") {
                    transcript.push(format!("review: {summary}"));
                } else {
                    transcript.push(format!(
                        "review: {} findings - {summary}",
                        review.findings.len()
                    ));
                }
                for f in review.findings {
                    transcript.push(format!(
                        "  {}:{} {} {} - {}",
                        f.file, f.line, f.severity, f.title, f.body
                    ));
                }
            }
        }
        Err(e) if e == "cancelled" => {
            transcript.push("review cancelled".to_string());
        }
        Err(e) => {
            *last_error = Some(format!("review failed: {e}"));
            transcript.push(format!("review failed: {e}"));
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CtrlCAction {
    CancelledRun,
    CancelledReview,
    ClearedDraft,
    ArmedQuit,
    Quit,
}

#[allow(clippy::too_many_arguments)]
fn handle_ctrl_c_main(
    running: bool,
    cancel: &Option<tokio_util::sync::CancellationToken>,
    review_cancel: &Option<tokio_util::sync::CancellationToken>,
    activity: &mut String,
    composer: &mut Composer,
    paste_burst: &mut paste::PasteBurst,
    large_pastes: &mut paste::LargePasteStore,
    attached_images: &mut AttachedImageStore,
    shell_mode: &mut bool,
    quit_armed: &mut Option<Instant>,
    armed_window: Duration,
    transcript: &mut Transcript,
) -> CtrlCAction {
    let armed = quit_armed
        .map(|t| t.elapsed() < armed_window)
        .unwrap_or(false);
    if running {
        if let Some(token) = cancel {
            token.cancel();
        }
        *activity = "interrupting".to_string();
        *quit_armed = None;
        CtrlCAction::CancelledRun
    } else if let Some(token) = review_cancel
        && !token.is_cancelled()
    {
        token.cancel();
        *quit_armed = None;
        transcript.push("cancelling review…".into());
        CtrlCAction::CancelledReview
    } else if !composer.is_empty()
        || paste_burst.is_active()
        || *shell_mode
        || !attached_images.is_empty()
        || !large_pastes.is_empty()
    {
        clear_composer_draft(
            composer,
            paste_burst,
            large_pastes,
            attached_images,
            shell_mode,
        );
        *quit_armed = None;
        CtrlCAction::ClearedDraft
    } else if armed {
        CtrlCAction::Quit
    } else {
        *quit_armed = Some(Instant::now());
        CtrlCAction::ArmedQuit
    }
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn handle_completion_key<F>(
    key: crossterm::event::KeyEvent,
    composer: &mut Composer,
    slash_items: &mut Option<Vec<popup::Row>>,
    commands: &[SlashCommand],
    mut arg_rows_for: F,
    file_items: &[popup::Row],
    slash_selected: &mut usize,
    file_selected: &mut usize,
    slash_arg_navigated: &mut bool,
    last_completion_draft: &mut String,
    slash_dismissed: &mut Option<String>,
    file_dismissed: &mut Option<String>,
    file_loading: bool,
    completion_visible: bool,
) -> CompletionKeyAction
where
    F: FnMut(&str) -> Vec<popup::Row>,
{
    let mut skill_selected = 0usize;
    let mut skill_dismissed = None;
    handle_completion_key_with_skills(
        key,
        composer,
        slash_items,
        commands,
        |cmd, _| arg_rows_for(cmd),
        file_items,
        &[],
        slash_selected,
        file_selected,
        &mut skill_selected,
        slash_arg_navigated,
        last_completion_draft,
        slash_dismissed,
        file_dismissed,
        &mut skill_dismissed,
        false,
        file_loading,
        completion_visible,
    )
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn handle_completion_key_with_skills<F>(
    key: crossterm::event::KeyEvent,
    composer: &mut Composer,
    slash_items: &mut Option<Vec<popup::Row>>,
    commands: &[SlashCommand],
    arg_rows_for: F,
    file_items: &[popup::Row],
    skill_items: &[popup::Row],
    slash_selected: &mut usize,
    file_selected: &mut usize,
    skill_selected: &mut usize,
    slash_arg_navigated: &mut bool,
    last_completion_draft: &mut String,
    slash_dismissed: &mut Option<String>,
    file_dismissed: &mut Option<String>,
    skill_dismissed: &mut Option<String>,
    shell_mode: bool,
    file_loading: bool,
    completion_visible: bool,
) -> CompletionKeyAction
where
    F: FnMut(&str, &str) -> Vec<popup::Row>,
{
    let mut rank_cache = PopupRankCache::default();
    let mut arg_cache = SlashArgCache::default();
    handle_completion_key_cached(
        key,
        composer,
        slash_items,
        commands,
        arg_rows_for,
        file_items,
        skill_items,
        slash_selected,
        file_selected,
        skill_selected,
        slash_arg_navigated,
        last_completion_draft,
        slash_dismissed,
        file_dismissed,
        skill_dismissed,
        shell_mode,
        file_loading,
        completion_visible,
        &mut rank_cache,
        &mut arg_cache,
        1,
    )
}

#[allow(clippy::too_many_arguments)]
fn handle_completion_key_cached<F>(
    key: crossterm::event::KeyEvent,
    composer: &mut Composer,
    slash_items: &mut Option<Vec<popup::Row>>,
    commands: &[SlashCommand],
    arg_rows_for: F,
    file_items: &[popup::Row],
    skill_items: &[popup::Row],
    slash_selected: &mut usize,
    file_selected: &mut usize,
    skill_selected: &mut usize,
    slash_arg_navigated: &mut bool,
    last_completion_draft: &mut String,
    slash_dismissed: &mut Option<String>,
    file_dismissed: &mut Option<String>,
    skill_dismissed: &mut Option<String>,
    shell_mode: bool,
    file_loading: bool,
    completion_visible: bool,
    rank_cache: &mut PopupRankCache,
    arg_cache: &mut SlashArgCache,
    file_index_rev: u64,
) -> CompletionKeyAction
where
    F: FnMut(&str, &str) -> Vec<popup::Row>,
{
    enum ActiveTarget {
        Slash,
        SlashArg {
            cmd: String,
            arg: String,
            start: usize,
            end: usize,
        },
        File,
        Skill,
        None,
    }

    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    let shift = key.modifiers.contains(KeyModifiers::SHIFT);
    let draft = composer.text().to_string();
    if draft != *last_completion_draft {
        *last_completion_draft = draft.clone();
        *slash_selected = 0;
        *file_selected = 0;
        *skill_selected = 0;
        *slash_arg_navigated = false;
    }
    if !completion_visible
        || (!matches!(
            key.code,
            KeyCode::Esc
                | KeyCode::Up
                | KeyCode::Down
                | KeyCode::PageUp
                | KeyCode::PageDown
                | KeyCode::Tab
                | KeyCode::Enter
        ) && !(ctrl && !alt && matches!(key.code, KeyCode::Char('n' | 'p'))))
    {
        return CompletionKeyAction::NotHandled;
    }

    let catalog_rev = arg_cache.rev;
    let cursor = composer.cursor();
    let target = if let Some(query) =
        popup::slash_query(&draft).filter(|_| slash_dismissed.as_deref() != Some(draft.as_str()))
    {
        let items = ensure_slash_rows(slash_items, commands);
        if !rank_cache
            .ensure(PopupKind::Command, query, catalog_rev, "", items)
            .is_empty()
        {
            ActiveTarget::Slash
        } else {
            ActiveTarget::None
        }
    } else if let Some((cmd, arg, start, end)) = popup::slash_arg_query(&draft)
        .filter(|_| slash_dismissed.as_deref() != Some(draft.as_str()))
    {
        let (rows, picks) = arg_cache.rank_for_arg(cmd, arg, arg_rows_for);
        if !rows.is_empty() && !picks.is_empty() {
            ActiveTarget::SlashArg {
                cmd: cmd.to_string(),
                arg: arg.to_string(),
                start,
                end,
            }
        } else {
            ActiveTarget::None
        }
    } else if let Some((_, _, query)) = popup::at_token(&draft, cursor)
        .filter(|_| file_dismissed.as_deref() != Some(draft.as_str()))
    {
        if !rank_cache
            .ensure(PopupKind::File, &query, file_index_rev, "", file_items)
            .is_empty()
        {
            ActiveTarget::File
        } else {
            ActiveTarget::None
        }
    } else if let Some((_, _, query)) = (!shell_mode && !draft.trim_start().starts_with('/'))
        .then(|| popup::dollar_token(&draft, cursor))
        .flatten()
        .filter(|_| !skill_items.is_empty() && skill_dismissed.as_deref() != Some(draft.as_str()))
    {
        if !rank_cache
            .ensure(PopupKind::Skill, &query, catalog_rev, "", skill_items)
            .is_empty()
        {
            ActiveTarget::Skill
        } else {
            ActiveTarget::None
        }
    } else {
        ActiveTarget::None
    };

    if matches!(target, ActiveTarget::None) {
        let loading_only = file_loading
            && popup::at_token(&draft, cursor).is_some()
            && file_dismissed.as_deref() != Some(draft.as_str());
        if !loading_only {
            return CompletionKeyAction::NotHandled;
        }
        return match (key.code, ctrl) {
            (KeyCode::Esc, _) => {
                *file_dismissed = Some(draft);
                CompletionKeyAction::Consumed
            }
            (
                KeyCode::Up | KeyCode::Down | KeyCode::PageUp | KeyCode::PageDown | KeyCode::Tab,
                false,
            )
            | (KeyCode::Char('n' | 'p'), true)
                if !alt =>
            {
                CompletionKeyAction::Consumed
            }
            _ => CompletionKeyAction::NotHandled,
        };
    }

    match (key.code, ctrl) {
        (KeyCode::Esc, _) => {
            *slash_dismissed = Some(draft.clone());
            *file_dismissed = Some(draft.clone());
            *skill_dismissed = Some(draft);
            CompletionKeyAction::Consumed
        }
        (KeyCode::Up, false)
        | (KeyCode::Down, false)
        | (KeyCode::PageUp, false)
        | (KeyCode::PageDown, false)
        | (KeyCode::Char('n' | 'p'), true)
            if !alt =>
        {
            let (sel, len): (&mut usize, usize) = match target {
                ActiveTarget::Slash => (slash_selected, rank_cache.ranked.len()),
                ActiveTarget::SlashArg { .. } => {
                    *slash_arg_navigated = true;
                    (slash_selected, arg_cache.picks.len())
                }
                ActiveTarget::File => (file_selected, rank_cache.ranked.len()),
                ActiveTarget::Skill => (skill_selected, rank_cache.ranked.len()),
                ActiveTarget::None => unreachable!(),
            };
            let step = match key.code {
                KeyCode::PageUp | KeyCode::PageDown => popup::MENU_ROWS,
                _ => 1,
            };
            if matches!(key.code, KeyCode::Up | KeyCode::PageUp | KeyCode::Char('p')) {
                *sel = sel.saturating_sub(step);
            } else {
                *sel = (*sel + step).min(len.saturating_sub(1));
            }
            CompletionKeyAction::Consumed
        }
        (KeyCode::Tab, false) if !alt => {
            match target {
                ActiveTarget::Slash => {
                    let items = ensure_slash_rows(slash_items, commands);
                    let pick = rank_cache.ranked[popup::clamp(&rank_cache.ranked, *slash_selected)];
                    composer.set(format!("/{} ", items[pick].value));
                }
                ActiveTarget::SlashArg {
                    arg, start, end, ..
                } => {
                    let cur_idx = popup::clamp(&arg_cache.picks, *slash_selected);
                    let pick = if arg_cache.picks.len() > 1
                        && arg == arg_cache.rows[arg_cache.picks[cur_idx]].value
                    {
                        *slash_selected = (cur_idx + 1) % arg_cache.picks.len();
                        arg_cache.picks[*slash_selected]
                    } else if arg_cache.picks.len() == 1
                        && arg == arg_cache.rows[arg_cache.picks[cur_idx]].value
                        && arg_cache.rows.len() > 1
                    {
                        // After Tab fills an exact single match, advance to the next
                        // candidate in `rows` instead of getting stuck on `picks.len() == 1`.
                        *slash_selected = 0;
                        (arg_cache.picks[cur_idx] + 1) % arg_cache.rows.len()
                    } else {
                        arg_cache.picks[cur_idx]
                    };
                    composer.replace_range(start, end, &arg_cache.rows[pick].value);
                }
                ActiveTarget::File => {
                    let pick = rank_cache.ranked[popup::clamp(&rank_cache.ranked, *file_selected)];
                    if let Some((start, end, _)) = popup::at_token(&draft, cursor) {
                        composer.replace_range(
                            start,
                            end,
                            &format!("{} ", popup::format_at_mention(&file_items[pick].value)),
                        );
                    }
                }
                ActiveTarget::Skill => {
                    let pick = rank_cache.ranked[popup::clamp(&rank_cache.ranked, *skill_selected)];
                    if let Some((start, end, _)) = popup::dollar_token(&draft, cursor) {
                        composer.replace_range(
                            start,
                            end,
                            &format!("${} ", skill_items[pick].value),
                        );
                    }
                }
                ActiveTarget::None => unreachable!(),
            }
            CompletionKeyAction::Consumed
        }
        (KeyCode::Enter, false) if !alt && !shift => match target {
            ActiveTarget::Slash => {
                let items = ensure_slash_rows(slash_items, commands);
                let pick = rank_cache.ranked[popup::clamp(&rank_cache.ranked, *slash_selected)];
                let cmd = &items[pick].value;
                if requires_inline_arg(cmd) {
                    composer.set(format!("/{cmd} "));
                    CompletionKeyAction::Consumed
                } else {
                    composer.set(format!("/{cmd}"));
                    *slash_dismissed = None;
                    CompletionKeyAction::ExecuteSlash
                }
            }
            ActiveTarget::SlashArg {
                cmd,
                arg,
                start,
                end,
            } => {
                let skip_cd_replace = cmd == "cd" && arg.ends_with('/') && !*slash_arg_navigated;
                if (!arg.is_empty() || *slash_arg_navigated) && !skip_cd_replace {
                    let pick = arg_cache.picks[popup::clamp(&arg_cache.picks, *slash_selected)];
                    composer.replace_range(start, end, &arg_cache.rows[pick].value);
                }
                *slash_dismissed = None;
                CompletionKeyAction::ExecuteSlash
            }
            ActiveTarget::File => {
                let pick = rank_cache.ranked[popup::clamp(&rank_cache.ranked, *file_selected)];
                if let Some((start, end, _)) = popup::at_token(&draft, cursor) {
                    composer.replace_range(
                        start,
                        end,
                        &format!("{} ", popup::format_at_mention(&file_items[pick].value)),
                    );
                }
                CompletionKeyAction::Consumed
            }
            ActiveTarget::Skill => {
                let pick = rank_cache.ranked[popup::clamp(&rank_cache.ranked, *skill_selected)];
                if let Some((start, end, _)) = popup::dollar_token(&draft, cursor) {
                    composer.replace_range(start, end, &format!("${} ", skill_items[pick].value));
                }
                CompletionKeyAction::Consumed
            }
            ActiveTarget::None => unreachable!(),
        },
        _ => CompletionKeyAction::NotHandled,
    }
}

fn should_open_shortcuts_on_question(
    key: crossterm::event::KeyEvent,
    composer: &Composer,
    pending_login: Option<&str>,
    has_login_prompt: bool,
    has_login_manual: bool,
    paste_burst: &paste::PasteBurst,
    next_event_ready: bool,
) -> bool {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    key.code == KeyCode::Char('?')
        && !ctrl
        && !alt
        && composer.is_empty()
        && pending_login.is_none()
        && !has_login_prompt
        && !has_login_manual
        && !paste_burst.is_active()
        && !next_event_ready
}

#[allow(clippy::too_many_arguments)]
fn flush_burst_for_key(
    key: crossterm::event::KeyEvent,
    vim_normal_active: bool,
    login_or_sync_pending: bool,
    more_input_follows: bool,
    paste_burst: &mut paste::PasteBurst,
    composer: &mut Composer,
    large_pastes: &mut paste::LargePasteStore,
    attached_images: &mut AttachedImageStore,
    transcript: &mut Transcript,
) -> bool {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    let shift = key.modifiers.contains(KeyModifiers::SHIFT);
    let should_defer_enter = key.code == KeyCode::Enter
        && !ctrl
        && !alt
        && !shift
        && !login_or_sync_pending
        && paste_burst.is_active()
        && more_input_follows;
    let is_plain_char = matches!(key.code, KeyCode::Char(_)) && !ctrl && !alt && !vim_normal_active;
    if !is_plain_char
        && !should_defer_enter
        && let Some(flushed) = paste_burst.flush()
    {
        apply_pasted_text(
            &flushed,
            composer,
            large_pastes,
            attached_images,
            transcript,
        );
        return true;
    }
    false
}

enum PendingCwdResolution {
    Resume(freedas_db::SessionSummary),
    Fork(freedas_db::SessionSummary),
}

fn build_cli_resume_cwd_mismatch(
    db: &Db,
    project_root: &std::path::Path,
    session_id: Option<&str>,
    resume_cwd_mismatch: Option<&std::path::Path>,
    fork_on_pick: bool,
) -> Option<(onboarding::CwdMismatchState, PendingCwdResolution)> {
    let sess_cwd = resume_cwd_mismatch?;
    let sid = session_id?;
    if !onboarding::cwds_differ(sess_cwd, project_root) {
        return None;
    }
    let sess = db.get_session_any_project(sid).ok().flatten()?;
    let state = onboarding::CwdMismatchState::new(
        &sess.id,
        &sess.title,
        sess_cwd.to_path_buf(),
        project_root.to_path_buf(),
        fork_on_pick,
    );
    let resolution = if fork_on_pick {
        PendingCwdResolution::Fork(sess)
    } else {
        PendingCwdResolution::Resume(sess)
    };
    Some((state, resolution))
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum LoginMethodDispatch {
    LocalNoAuth,
    StoreEnv {
        stored_id: String,
        env_var: String,
        value: String,
    },
    PromptApiKey {
        stored_id: String,
    },
    StartOAuth {
        login_id: String,
    },
}

fn plan_login_method_dispatch_with<F>(
    method: &freedas_provider::LoginMethodInfo,
    mut env_lookup: F,
) -> LoginMethodDispatch
where
    F: FnMut(&str) -> Option<String>,
{
    match method.kind {
        freedas_provider::LoginMethodKind::LocalNoAuth => LoginMethodDispatch::LocalNoAuth,
        freedas_provider::LoginMethodKind::ApiKey => {
            let stored_id =
                freedas_provider::oauth::credential_provider(&method.login_id).to_string();
            for env in &method.env_vars {
                if let Some(val) = env_lookup(env)
                    && !val.trim().is_empty()
                {
                    return LoginMethodDispatch::StoreEnv {
                        stored_id,
                        env_var: env.clone(),
                        value: val.trim().to_string(),
                    };
                }
            }
            LoginMethodDispatch::PromptApiKey { stored_id }
        }
        freedas_provider::LoginMethodKind::OAuthBrowser
        | freedas_provider::LoginMethodKind::OAuthDevice => LoginMethodDispatch::StartOAuth {
            login_id: method.login_id.clone(),
        },
    }
}

fn plan_login_method_dispatch(method: &freedas_provider::LoginMethodInfo) -> LoginMethodDispatch {
    plan_login_method_dispatch_with(method, |var| std::env::var(var).ok())
}

fn is_composer_secret(
    pending_login: Option<&str>,
    login_rx_active: bool,
    pending_login_prompt: Option<&freedas_provider::oauth::OAuthPrompt>,
) -> bool {
    pending_login_prompt.is_some_and(|prompt| prompt.secret)
        || (pending_login.is_some() && !login_rx_active)
}

#[allow(clippy::too_many_arguments)]
fn cancel_pending_login(
    pending_login: &mut Option<String>,
    pending_login_prompt: &mut Option<(
        freedas_provider::oauth::OAuthPrompt,
        mpsc::Sender<Result<String, String>>,
    )>,
    pending_login_manual: &mut Option<mpsc::Sender<Result<String, String>>>,
    login_cancel: &AtomicBool,
    login_generation: &mut u64,
    composer: &mut Composer,
    paste_burst: &mut paste::PasteBurst,
    large_pastes: &mut paste::LargePasteStore,
    attached_images: &mut AttachedImageStore,
    shell_mode: &mut bool,
    history_pos: &mut Option<usize>,
    transcript: &mut Transcript,
) {
    login_cancel.store(true, Ordering::Relaxed);
    *login_generation += 1;
    if let Some((_, reply)) = pending_login_prompt.take() {
        let _ = reply.send(Err("login cancelled".into()));
    }
    if let Some(reply) = pending_login_manual.take() {
        let _ = reply.send(Err("login cancelled".into()));
    }
    *pending_login = None;
    composer.clear();
    paste_burst.reset();
    large_pastes.clear();
    attached_images.clear();
    *shell_mode = false;
    *history_pos = None;
    transcript.push("login cancelled".into());
}

fn has_startup_composer_payload(extra: &TuiExtraOptions) -> bool {
    extra
        .initial_prompt
        .as_deref()
        .is_some_and(|s| !s.is_empty())
        || !extra.image_paths.is_empty()
}

fn ensure_help_lines<'a>(
    slot: &'a mut Option<Vec<String>>,
    commands: &[SlashCommand],
) -> &'a [String] {
    slot.get_or_insert_with(|| help_lines(commands))
}

fn ensure_slash_rows<'a>(
    slot: &'a mut Option<Vec<popup::Row>>,
    commands: &[SlashCommand],
) -> &'a [popup::Row] {
    slot.get_or_insert_with(|| slash_rows(commands))
}

/// Queue a progress marker for the UI. A steer marker first commits the
/// streamed assistant text of the step that just ended (as a `\u{4}` marker
/// ahead of it, atomically with taking `live_text`), so that text is kept in
/// the transcript before the steered user cell instead of vanishing.
/// Drain streamed progress markers from `live_events` into `transcript`
/// and `retained_warnings`, returning `true` when at least one marker was processed.
fn drain_live_events(
    live_events: &Mutex<Vec<String>>,
    transcript: &mut Transcript,
    activity: &mut String,
    file_index_started: &mut bool,
    slash_arg_cache: &mut SlashArgCache,
    retained_warnings: &mut Vec<String>,
) -> bool {
    let drained: Vec<String> = {
        let mut events = live_events.lock().unwrap();
        if events.is_empty() {
            return false;
        }
        events.drain(..).collect()
    };
    for marker in drained {
        if let Some(json) = marker.strip_prefix('\u{2}') {
            let event: serde_json::Value =
                serde_json::from_str(json).unwrap_or(serde_json::Value::Null);
            let kind = event["kind"].as_str().map(str::to_string);
            let files: Vec<String> = event["files"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            let tool_name = event["tool"].as_str().unwrap_or("tool");
            transcript.complete_tool_with(
                tool_name,
                event["ok"].as_bool().unwrap_or(true),
                event["output"].as_str().unwrap_or(""),
                event["diff"].as_str().map(str::to_string),
                kind.clone(),
                files.clone(),
            );
            if tool_may_mutate_files(
                tool_name,
                kind.as_deref(),
                &files,
                event["diff"].is_string(),
            ) {
                hyperlinks::invalidate_file_cache();
                *file_index_started = false;
                slash_arg_cache.invalidate();
            }
        } else if let Some(committed) = marker.strip_prefix('\u{4}') {
            // Streamed assistant text from a step that ended in a steer.
            transcript.push_assistant(committed.to_string());
        } else if let Some(steered_preview) = marker.strip_prefix("steered: ") {
            transcript.push_user(steered_preview.to_string());
        } else if marker.starts_with("warning: ") {
            push_retained_warning(retained_warnings, marker.clone());
            transcript.push(marker);
        } else {
            *activity = marker.clone();
            transcript.push_tool(cell::Tool::running(marker));
        }
    }
    true
}

fn push_live_marker(
    live_text: &std::sync::Mutex<String>,
    events: &std::sync::Mutex<Vec<String>>,
    marker: String,
) {
    let committed = if marker.starts_with("steered: ") {
        let mut live = live_text.lock().unwrap();
        (!live.trim().is_empty()).then(|| std::mem::take(&mut *live))
    } else {
        None
    };
    let mut events = events.lock().unwrap();
    if let Some(text) = committed {
        events.push(format!("\u{4}{text}"));
    }
    events.push(marker);
}

fn ensure_skill_rows<'a>(
    slot: &'a mut Option<Vec<popup::Row>>,
    commands: &[SlashCommand],
) -> &'a [popup::Row] {
    // Never cache rows built from the not-yet-loaded (empty) command list;
    // that would poison `$` completion for the rest of the session.
    if commands.is_empty() && slot.is_none() {
        return &[];
    }
    slot.get_or_insert_with(|| skill_rows(commands))
}

fn tool_may_mutate_files(tool: &str, kind: Option<&str>, files: &[String], has_diff: bool) -> bool {
    !files.is_empty()
        || has_diff
        || matches!(
            kind,
            Some("write" | "edit" | "patch" | "apply_patch" | "bash" | "file_change" | "command")
        )
        || matches!(tool, "write" | "edit" | "patch" | "apply_patch" | "bash")
}

fn maybe_trigger_file_index_with<F>(
    draft: &str,
    cursor: usize,
    completions_active: bool,
    file_index_started: &mut bool,
    file_index_rx: &mut Option<mpsc::Receiver<FileIndexResult>>,
    spawn: F,
) where
    F: FnOnce() -> mpsc::Receiver<FileIndexResult>,
{
    if !*file_index_started && completions_active && popup::at_token(draft, cursor).is_some() {
        *file_index_started = true;
        *file_index_rx = Some(spawn());
    }
}

#[allow(clippy::too_many_arguments)]
fn poll_file_index(
    file_index_rx: &mut Option<mpsc::Receiver<FileIndexResult>>,
    file_items: &mut Vec<popup::Row>,
    file_truncated: &mut bool,
    file_index_rev: &mut u64,
    file_selected: &mut usize,
    draft: &str,
    cursor: usize,
    redraw: &mut RedrawTracker,
) -> bool {
    let Some(rx) = file_index_rx.as_ref() else {
        return false;
    };
    match rx.try_recv() {
        Ok(res) => {
            *file_items = res.rows;
            *file_truncated = res.truncated;
            *file_index_rev = file_index_rev.wrapping_add(1).max(1);
            *file_index_rx = None;
            *file_selected = 0;
            if popup::at_token(draft, cursor).is_some() {
                redraw.mark_dirty();
            }
            true
        }
        Err(mpsc::TryRecvError::Disconnected) => {
            *file_index_rx = None;
            if popup::at_token(draft, cursor).is_some() {
                redraw.mark_dirty();
            }
            true
        }
        Err(mpsc::TryRecvError::Empty) => false,
    }
}

fn handle_cwd_mismatch_cancel(exit_on_cancel: &mut bool) -> bool {
    std::mem::take(exit_on_cancel)
}

#[allow(clippy::too_many_arguments)]
fn sync_startup_onboarding(
    cfg: &Config,
    auth_snapshot: &freedas_provider::AuthSnapshot,
    startup_auth_status: &mut Option<freedas_provider::ActiveAuthStatus>,
    signed_in: &mut bool,
    pending_login_onboarding: &mut bool,
    trust_prompt: &Option<onboarding::TrustPromptState>,
    cwd_mismatch: &Option<(onboarding::CwdMismatchState, PendingCwdResolution)>,
    sessions_picker: &Option<sessions_picker::SessionsPicker>,
    login_picker: &mut Option<onboarding::LoginPickerState>,
    pending_login: &Option<String>,
    pending_login_prompt_active: bool,
    pending_login_manual_active: bool,
    deferred_startup_extra: &mut Option<TuiExtraOptions>,
    composer: &mut Composer,
    attached_images: &mut AttachedImageStore,
    shell_mode: &mut bool,
) -> bool {
    if !*pending_login_onboarding && deferred_startup_extra.is_none() {
        return false;
    }
    sync_startup_onboarding_with(
        || {
            let status = startup_auth_status
                .take()
                .unwrap_or_else(|| auth_snapshot.active_status(Some(cfg)));
            let is_signed_in = status.signed_in;
            let picker = (!is_signed_in)
                .then(|| onboarding::LoginPickerState::from_auth_status(&status, Some(cfg), true));
            (is_signed_in, picker)
        },
        signed_in,
        pending_login_onboarding,
        trust_prompt,
        cwd_mismatch,
        sessions_picker,
        login_picker,
        pending_login,
        pending_login_prompt_active,
        pending_login_manual_active,
        deferred_startup_extra,
        composer,
        attached_images,
        shell_mode,
    )
}

#[allow(clippy::too_many_arguments)]
fn sync_startup_onboarding_with<F>(
    mut resolve_login: F,
    signed_in: &mut bool,
    pending_login_onboarding: &mut bool,
    trust_prompt: &Option<onboarding::TrustPromptState>,
    cwd_mismatch: &Option<(onboarding::CwdMismatchState, PendingCwdResolution)>,
    sessions_picker: &Option<sessions_picker::SessionsPicker>,
    login_picker: &mut Option<onboarding::LoginPickerState>,
    pending_login: &Option<String>,
    pending_login_prompt_active: bool,
    pending_login_manual_active: bool,
    deferred_startup_extra: &mut Option<TuiExtraOptions>,
    composer: &mut Composer,
    attached_images: &mut AttachedImageStore,
    shell_mode: &mut bool,
) -> bool
where
    F: FnMut() -> (bool, Option<onboarding::LoginPickerState>),
{
    let mut changed = false;
    if trust_prompt.is_none()
        && cwd_mismatch.is_none()
        && sessions_picker.is_none()
        && login_picker.is_none()
        && *pending_login_onboarding
    {
        let (is_signed_in, picker) = resolve_login();
        *signed_in = is_signed_in;
        if !*signed_in && let Some(lp) = picker {
            *login_picker = Some(lp);
            changed = true;
        }
        *pending_login_onboarding = false;
    }

    let login_active =
        pending_login.is_some() || pending_login_prompt_active || pending_login_manual_active;
    if trust_prompt.is_none()
        && cwd_mismatch.is_none()
        && sessions_picker.is_none()
        && login_picker.is_none()
        && !login_active
        && !*pending_login_onboarding
        && let Some(startup) = deferred_startup_extra.take()
    {
        apply_startup_extra(composer, attached_images, &startup);
        *shell_mode = composer.text().starts_with('!');
        changed = true;
    }
    changed
}

pub(crate) fn sanitize_single_line_paste(raw: &str) -> String {
    let safe = approval::sanitize_text(raw);
    let normalized = paste::normalize_pasted_text(&safe);
    normalized
        .chars()
        .filter(|c| !matches!(c, '\r' | '\n') && !c.is_control())
        .collect()
}

/// Interactive overlay/modal stack ordered from highest input priority (top)
/// to lowest input priority (bottom). Drawing iterates the stack in reverse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActiveOverlay {
    TrustPrompt,
    CwdMismatch,
    ApprovalModal,
    PlanPrompt,
    LoginPicker,
    Backtrack,
    SessionsPicker,
    Settings,
    Help,
    DiffView,
    TranscriptFind,
    Shortcuts,
    Search,
    TranscriptOverlay,
    Picker,
}

const OVERLAY_STACK_TOP_TO_BOTTOM: [ActiveOverlay; 15] = [
    ActiveOverlay::TrustPrompt,
    ActiveOverlay::CwdMismatch,
    ActiveOverlay::ApprovalModal,
    ActiveOverlay::PlanPrompt,
    ActiveOverlay::LoginPicker,
    ActiveOverlay::Backtrack,
    ActiveOverlay::SessionsPicker,
    ActiveOverlay::Settings,
    ActiveOverlay::Help,
    ActiveOverlay::DiffView,
    ActiveOverlay::TranscriptFind,
    ActiveOverlay::Shortcuts,
    ActiveOverlay::Search,
    ActiveOverlay::TranscriptOverlay,
    ActiveOverlay::Picker,
];

#[derive(Clone, Copy, Debug, Default)]
struct OverlayPresence {
    trust_prompt: bool,
    cwd_mismatch: bool,
    approval_modal: bool,
    plan_prompt: bool,
    login_picker: bool,
    backtrack: bool,
    sessions_picker: bool,
    settings: bool,
    help: bool,
    diff_view: bool,
    transcript_find: bool,
    shortcuts: bool,
    search: bool,
    transcript_overlay: bool,
    picker: bool,
}

impl OverlayPresence {
    fn is_open(self, layer: ActiveOverlay) -> bool {
        match layer {
            ActiveOverlay::TrustPrompt => self.trust_prompt,
            ActiveOverlay::CwdMismatch => self.cwd_mismatch,
            ActiveOverlay::ApprovalModal => self.approval_modal,
            ActiveOverlay::PlanPrompt => self.plan_prompt,
            ActiveOverlay::LoginPicker => self.login_picker,
            ActiveOverlay::Backtrack => self.backtrack,
            ActiveOverlay::SessionsPicker => self.sessions_picker,
            ActiveOverlay::Settings => self.settings,
            ActiveOverlay::Help => self.help,
            ActiveOverlay::DiffView => self.diff_view,
            ActiveOverlay::TranscriptFind => self.transcript_find,
            ActiveOverlay::Shortcuts => self.shortcuts,
            ActiveOverlay::Search => self.search,
            ActiveOverlay::TranscriptOverlay => self.transcript_overlay,
            ActiveOverlay::Picker => self.picker,
        }
    }
}

fn top_active_overlay(presence: OverlayPresence) -> Option<ActiveOverlay> {
    OVERLAY_STACK_TOP_TO_BOTTOM
        .into_iter()
        .find(|&layer| presence.is_open(layer))
}

struct OverlayStackDraw<'a> {
    area: Rect,
    composer_area: Rect,
    content_width: usize,
    vim_mode: bool,
    live: &'a str,
    cmds_slice: &'a [SlashCommand],
    transcript: &'a mut Transcript,
    trust_prompt: Option<&'a onboarding::TrustPromptState>,
    cwd_mismatch: Option<&'a (onboarding::CwdMismatchState, PendingCwdResolution)>,
    approval_modal: &'a approval::ApprovalModal,
    plan_prompt: Option<&'a view::PlanPromptState>,
    login_picker: Option<&'a onboarding::LoginPickerState>,
    backtrack: Option<&'a BacktrackState>,
    sessions_picker: Option<&'a sessions_picker::SessionsPicker>,
    settings: Option<&'a config_panel::Panel>,
    config_max_scroll: &'a mut u16,
    help_open: bool,
    help_text: &'a mut Option<Vec<String>>,
    help_scroll: &'a mut u16,
    diff_view: Option<&'a mut view::DiffOverlayState>,
    transcript_find: Option<&'a (String, usize)>,
    shortcuts_open: bool,
    shortcuts_scroll: &'a mut u16,
    search: Option<&'a HistorySearchState>,
    transcript_overlay: &'a mut view::TranscriptOverlayState,
    picker: Option<&'a popup::Picker>,
}

fn draw_overlay_stack(f: &mut Frame, mut ctx: OverlayStackDraw<'_>) {
    for layer in OVERLAY_STACK_TOP_TO_BOTTOM.into_iter().rev() {
        match layer {
            ActiveOverlay::Picker => {
                if let Some(active) = ctx.picker {
                    popup::draw_picker(f, ctx.area, active);
                }
            }
            ActiveOverlay::TranscriptOverlay => {
                if ctx.transcript_overlay.open {
                    let overlay_width = (ctx.area.width.saturating_sub(2)).max(1) as usize;
                    let overlay_segments = ctx.transcript.display_segments(ctx.live, overlay_width);
                    // The scroll is clamped to the content: the "jump to the top"
                    // sentinel must become a real offset, or the next page down
                    // would stay pinned at the top.
                    let max_scroll = ctx.transcript_overlay.draw(f, ctx.area, &overlay_segments);
                    ctx.transcript_overlay.scroll = ctx.transcript_overlay.scroll.min(max_scroll);
                }
            }
            ActiveOverlay::Search => {
                if let Some(s) = ctx.search {
                    view::draw_inline_search(
                        f,
                        ctx.composer_area,
                        &s.query,
                        &s.matches,
                        s.selected,
                    );
                }
            }
            ActiveOverlay::Shortcuts => {
                if ctx.shortcuts_open {
                    let max =
                        shortcuts::draw_shortcuts(f, ctx.area, *ctx.shortcuts_scroll, ctx.vim_mode);
                    *ctx.shortcuts_scroll = (*ctx.shortcuts_scroll).min(max);
                }
            }
            ActiveOverlay::TranscriptFind => {
                if let Some((query, selected)) = ctx.transcript_find {
                    let hits = ctx.transcript.find_display_hits(query, ctx.content_width);
                    let labels: Vec<String> = hits.into_iter().map(|(_, label)| label).collect();
                    view::draw_transcript_find(
                        f,
                        ctx.area,
                        query,
                        &labels,
                        (*selected).min(labels.len().saturating_sub(1)),
                    );
                }
            }
            ActiveOverlay::DiffView => {
                if let Some(state) = ctx.diff_view.as_deref_mut() {
                    let max = view::draw_diff_overlay_state(f, ctx.area, state);
                    state.scroll = state.scroll.min(max);
                }
            }
            ActiveOverlay::Help => {
                if ctx.help_open {
                    let lines = ensure_help_lines(ctx.help_text, ctx.cmds_slice);
                    let max = view::draw_help(f, ctx.area, lines, *ctx.help_scroll);
                    *ctx.help_scroll = (*ctx.help_scroll).min(max);
                }
            }
            ActiveOverlay::Settings => {
                if let Some(panel) = ctx.settings {
                    *ctx.config_max_scroll = view::draw_config(f, ctx.area, panel);
                }
            }
            ActiveOverlay::SessionsPicker => {
                if let Some(sp) = ctx.sessions_picker {
                    sp.draw(f, ctx.area);
                }
            }
            ActiveOverlay::Backtrack => {
                if let Some(bt) = ctx.backtrack {
                    view::draw_backtrack(
                        f,
                        ctx.area,
                        bt.current_can_undo(),
                        &bt.current().preview(),
                        bt.selected,
                        bt.turn_idx,
                        bt.entries.len(),
                    );
                }
            }
            ActiveOverlay::LoginPicker => {
                if let Some(lp) = ctx.login_picker {
                    lp.draw(f, ctx.area);
                }
            }
            ActiveOverlay::PlanPrompt => {
                if let Some(pp) = ctx.plan_prompt {
                    view::draw_plan_prompt(f, ctx.area, pp);
                }
            }
            ActiveOverlay::ApprovalModal => {
                if ctx.approval_modal.is_open() {
                    ctx.approval_modal.draw(f, ctx.area);
                }
            }
            ActiveOverlay::CwdMismatch => {
                if let Some((cm, _)) = ctx.cwd_mismatch {
                    cm.draw(f, ctx.area);
                }
            }
            ActiveOverlay::TrustPrompt => {
                if let Some(tp) = ctx.trust_prompt {
                    tp.draw(f, ctx.area);
                }
            }
        }
    }
}

struct OverlayPasteTarget<'a> {
    trust_prompt: bool,
    cwd_mismatch: bool,
    approval_modal: &'a mut approval::ApprovalModal,
    plan_prompt: bool,
    login_picker: Option<&'a mut onboarding::LoginPickerState>,
    backtrack: bool,
    sessions_picker: Option<&'a mut sessions_picker::SessionsPicker>,
    settings: Option<&'a mut config_panel::Panel>,
    help_open: bool,
    diff_view: Option<&'a mut view::DiffOverlayState>,
    transcript_find: Option<&'a mut (String, usize)>,
    shortcuts_open: bool,
    search: Option<&'a mut HistorySearchState>,
    transcript_overlay: &'a mut view::TranscriptOverlayState,
    picker: Option<&'a mut popup::Picker>,
    db: &'a Db,
    history: &'a [String],
    transcript: &'a mut Transcript,
    live_text: &'a Mutex<String>,
    last_frame_width: usize,
    last_pane_height: usize,
    scroll: &'a mut u16,
    variant: Option<&'a str>,
}

impl OverlayPasteTarget<'_> {
    fn presence(&self) -> OverlayPresence {
        OverlayPresence {
            trust_prompt: self.trust_prompt,
            cwd_mismatch: self.cwd_mismatch,
            approval_modal: self.approval_modal.is_open(),
            plan_prompt: self.plan_prompt,
            login_picker: self.login_picker.is_some(),
            backtrack: self.backtrack,
            sessions_picker: self.sessions_picker.is_some(),
            settings: self.settings.is_some(),
            help: self.help_open,
            diff_view: self.diff_view.is_some(),
            transcript_find: self.transcript_find.is_some(),
            shortcuts: self.shortcuts_open,
            search: self.search.is_some(),
            transcript_overlay: self.transcript_overlay.open,
            picker: self.picker.is_some(),
        }
    }
}

/// Route bracketed/raw paste strictly through `top_active_overlay`.
/// Returns `true` when an active overlay owns the paste (including non-text modals,
/// preventing background overlays or the composer from receiving leaked pastes).
fn route_overlay_paste(target: OverlayPasteTarget<'_>, text: &str) -> bool {
    let Some(top) = top_active_overlay(target.presence()) else {
        return false;
    };
    match top {
        ActiveOverlay::TrustPrompt
        | ActiveOverlay::CwdMismatch
        | ActiveOverlay::PlanPrompt
        | ActiveOverlay::Backtrack
        | ActiveOverlay::Help
        | ActiveOverlay::Shortcuts => {}
        ActiveOverlay::ApprovalModal => {
            let _ = target.approval_modal.handle_paste(text);
        }
        ActiveOverlay::LoginPicker => {
            if let Some(lp) = target.login_picker
                && matches!(lp.step, onboarding::LoginStep::SelectProvider)
            {
                let clean = sanitize_single_line_paste(text);
                if !clean.is_empty() {
                    lp.filter.insert_str(&clean);
                    lp.selected = 0;
                }
            }
        }
        ActiveOverlay::SessionsPicker => {
            if let Some(sp) = target.sessions_picker {
                sp.handle_paste(text, target.db);
            }
        }
        ActiveOverlay::Settings => {
            if let Some(panel) = target.settings {
                let clean = sanitize_single_line_paste(text);
                if !clean.is_empty() {
                    if panel.editing.is_some() {
                        panel.edit_insert_str(&clean);
                    } else if panel.searching {
                        panel.query.push_str(&clean);
                        panel.selected = 0;
                    }
                }
            }
        }
        ActiveOverlay::DiffView => {
            if let Some(state) = target.diff_view {
                state.handle_paste(text);
            }
        }
        ActiveOverlay::TranscriptFind => {
            if let Some((query, selected)) = target.transcript_find {
                let clean = sanitize_single_line_paste(text);
                if !clean.is_empty() {
                    query.push_str(&clean);
                    *selected = 0;
                    let next_hits = target
                        .transcript
                        .find_display_hits(query, target.last_frame_width);
                    let total = target
                        .transcript
                        .display_segments("", target.last_frame_width)[0]
                        .len();
                    if let Some((line_idx, _)) = next_hits.first() {
                        let bottom_dist = total.saturating_sub(*line_idx + 1);
                        let centered = bottom_dist.saturating_sub(target.last_pane_height / 2);
                        *target.scroll = centered.min(u16::MAX as usize) as u16;
                    }
                }
            }
        }
        ActiveOverlay::Search => {
            if let Some(s) = target.search {
                s.push_str(text, target.history);
            }
        }
        ActiveOverlay::TranscriptOverlay => {
            let live_snapshot = target.live_text.lock().unwrap().clone();
            let overlay_width = target.last_frame_width.saturating_sub(2).max(1);
            let segments = target
                .transcript
                .display_segments(&live_snapshot, overlay_width);
            target.transcript_overlay.handle_paste(text, &segments);
        }
        ActiveOverlay::Picker => {
            if let Some(active) = target.picker {
                let clean = sanitize_single_line_paste(text);
                if !clean.is_empty() {
                    active.filter.insert_str(&clean);
                    active.selected = 0;
                    active.follow(target.variant);
                }
            }
        }
    }
    true
}

struct OverlayScrollTarget<'a> {
    trust_prompt: bool,
    cwd_mismatch: bool,
    approval_modal: bool,
    plan_prompt: bool,
    login_picker: bool,
    backtrack: bool,
    sessions_picker: bool,
    settings: Option<&'a mut config_panel::Panel>,
    help_open: bool,
    help_scroll: &'a mut u16,
    diff_view: Option<&'a mut view::DiffOverlayState>,
    transcript_find: bool,
    shortcuts_open: bool,
    shortcuts_scroll: &'a mut u16,
    search: bool,
    transcript_overlay: &'a mut view::TranscriptOverlayState,
    picker: Option<&'a mut popup::Picker>,
    variant: Option<&'a str>,
    transcript_scroll: &'a mut u16,
}

impl OverlayScrollTarget<'_> {
    fn presence(&self) -> OverlayPresence {
        OverlayPresence {
            trust_prompt: self.trust_prompt,
            cwd_mismatch: self.cwd_mismatch,
            approval_modal: self.approval_modal,
            plan_prompt: self.plan_prompt,
            login_picker: self.login_picker,
            backtrack: self.backtrack,
            sessions_picker: self.sessions_picker,
            settings: self.settings.is_some(),
            help: self.help_open,
            diff_view: self.diff_view.is_some(),
            transcript_find: self.transcript_find,
            shortcuts: self.shortcuts_open,
            search: self.search,
            transcript_overlay: self.transcript_overlay.open,
            picker: self.picker.is_some(),
        }
    }
}

/// Route mouse wheel scroll strictly to `top_active_overlay` (or main transcript
/// when no overlay is open), returning `true` when scroll state changed.
fn route_mouse_scroll(target: OverlayScrollTarget<'_>, scroll_up: bool) -> bool {
    match top_active_overlay(target.presence()) {
        Some(ActiveOverlay::Settings) => {
            if let Some(panel) = target.settings {
                panel.move_by(if scroll_up { -3 } else { 3 });
                return true;
            }
            false
        }
        Some(ActiveOverlay::Help) => {
            *target.help_scroll = if scroll_up {
                target.help_scroll.saturating_sub(3)
            } else {
                target.help_scroll.saturating_add(3)
            };
            true
        }
        Some(ActiveOverlay::DiffView) => {
            if let Some(state) = target.diff_view {
                state.scroll = if scroll_up {
                    state.scroll.saturating_sub(3)
                } else {
                    state.scroll.saturating_add(3)
                };
                return true;
            }
            false
        }
        Some(ActiveOverlay::Shortcuts) => {
            *target.shortcuts_scroll = if scroll_up {
                target.shortcuts_scroll.saturating_sub(3)
            } else {
                target.shortcuts_scroll.saturating_add(3)
            };
            true
        }
        Some(ActiveOverlay::TranscriptOverlay) => {
            target.transcript_overlay.scroll = if scroll_up {
                target.transcript_overlay.scroll.saturating_add(3)
            } else {
                target.transcript_overlay.scroll.saturating_sub(3)
            };
            true
        }
        Some(ActiveOverlay::Picker) => {
            if let Some(active) = target.picker {
                if scroll_up {
                    active.selected = active.selected.saturating_sub(1);
                } else {
                    active.selected =
                        (active.selected + 1).min(active.picks().len().saturating_sub(1));
                }
                active.follow(target.variant);
                return true;
            }
            false
        }
        Some(
            ActiveOverlay::TrustPrompt
            | ActiveOverlay::CwdMismatch
            | ActiveOverlay::ApprovalModal
            | ActiveOverlay::PlanPrompt
            | ActiveOverlay::LoginPicker
            | ActiveOverlay::Backtrack
            | ActiveOverlay::SessionsPicker
            | ActiveOverlay::TranscriptFind
            | ActiveOverlay::Search,
        ) => false,
        None => {
            *target.transcript_scroll = if scroll_up {
                target.transcript_scroll.saturating_add(3)
            } else {
                target.transcript_scroll.saturating_sub(3)
            };
            true
        }
    }
}

fn handle_approval_modal_key(
    approval_modal: &mut approval::ApprovalModal,
    key: KeyEvent,
    paths: &Paths,
    cancel: Option<&tokio_util::sync::CancellationToken>,
    activity: &mut String,
    transcript: &mut Transcript,
) {
    let res = approval_modal.handle_key(key);
    if let Some(outcome) = res.outcome {
        if let Some((action, resource)) = outcome.remember {
            let _ = append_remembered_rule(paths, &action, &resource);
        }
        if outcome.cancel_run {
            if let Some(token) = cancel {
                token.cancel();
            }
            *activity = "interrupting".to_string();
        }
        transcript.push(outcome.summary);
    }
}

fn is_plan_agent(agent: &str) -> bool {
    agent == "plan" || agent == "plan-quick"
}

fn apply_collab_mode_change(
    next: freedas_session::interactive::CollaborationMode,
    collab_mode: &mut freedas_session::interactive::CollaborationMode,
    agent: &mut String,
    last_non_plan_agent: &mut String,
) {
    *collab_mode = next;
    if next.is_plan() {
        if !is_plan_agent(agent) {
            *last_non_plan_agent = agent.clone();
        }
        *agent = "plan".to_string();
    } else if is_plan_agent(agent) {
        *agent = last_non_plan_agent.clone();
    }
}

fn apply_agent_change(
    next_agent: String,
    collab_mode: &mut freedas_session::interactive::CollaborationMode,
    agent: &mut String,
    last_non_plan_agent: &mut String,
) {
    if is_plan_agent(&next_agent) {
        if !is_plan_agent(agent) {
            *last_non_plan_agent = agent.clone();
        }
        *agent = next_agent;
        *collab_mode = freedas_session::interactive::CollaborationMode::Plan;
    } else {
        *last_non_plan_agent = next_agent.clone();
        *agent = next_agent;
        *collab_mode = freedas_session::interactive::CollaborationMode::Default;
    }
}

fn sync_initial_plan_agent(
    collab_mode: &mut freedas_session::interactive::CollaborationMode,
    agent: &mut String,
    last_non_plan_agent: &mut String,
) {
    if is_plan_agent(agent) {
        *collab_mode = freedas_session::interactive::CollaborationMode::Plan;
    } else if collab_mode.is_plan() {
        *last_non_plan_agent = agent.clone();
        *agent = "plan".to_string();
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_permission_mode_change(
    next_mode: PermissionMode,
    paths: &Paths,
    load_opts: &freedas_core::config::LoadOptions,
    db: &Arc<Db>,
    auth_snapshot: &freedas_provider::AuthSnapshot,
    cfg: &mut Config,
    layers: &mut Vec<freedas_core::config::ConfigLayerInfo>,
    runner: &mut Option<Arc<freedas_session::Runner>>,
    auto: &mut bool,
    manual: &mut bool,
    transcript: &mut Transcript,
) {
    match save_setting_with(
        paths,
        load_opts,
        "permission_mode",
        serde_json::json!(next_mode.as_str()),
    ) {
        Ok((next, next_layers)) => {
            reload_into(
                cfg,
                layers,
                runner,
                paths,
                db,
                auth_snapshot,
                next,
                next_layers,
            );
            let (a, m) = next_mode.flags();
            *auto = a;
            *manual = m;
            transcript.push(format!("permissions -> {}", next_mode.as_str()));
        }
        Err(e) => transcript.push(format!("permissions not saved: {e}")),
    }
}

fn is_safe_mid_run_slash(draft: &str) -> bool {
    draft
        .strip_prefix('/')
        .and_then(|c| c.split_whitespace().next())
        .is_some_and(|n| {
            matches!(
                n,
                "diff"
                    | "ps"
                    | "stop"
                    | "clean"
                    | "status"
                    | "usage"
                    | "cost"
                    | "quota"
                    | "pwd"
                    | "hooks"
                    | "memories"
                    | "memory"
                    | "plugins"
                    | "plugin"
                    | "keymap"
                    | "shortcuts"
                    | "debug"
                    | "debug-config"
                    | "copy"
                    | "raw"
                    | "theme"
                    | "statusline"
                    | "presets"
                    | "preset"
                    | "warnings"
                    | "vim"
                    | "goal"
                    | "search"
                    | "help"
                    | "timestamps"
                    | "thinking"
                    | "btw"
                    | "side"
                    | "image"
            )
        })
}

fn push_agents_info(
    root: &std::path::Path,
    cfg: &Config,
    active_agent: &str,
    active_model: Option<&str>,
    filter: Option<&str>,
    transcript: &mut Transcript,
) {
    let default_model = active_model.or(cfg.model.as_deref());
    let agents = primary_agents(root, cfg.trust_project_code);
    let mut matched = 0usize;
    for a in &agents {
        if filter.is_some_and(|f| a.id != f) {
            continue;
        }
        matched += 1;
        let mark = if a.id == active_agent { "*" } else { " " };
        transcript.push(format!(
            "{mark} agent {} [{}] | {}",
            a.id,
            a.mode,
            format_agent_summary(a, default_model)
        ));
    }
    if matched == 0 {
        if let Some(name) = filter {
            transcript.push(format!("unknown agent: {name}"));
        } else {
            transcript.push("no agents available".into());
        }
    }
}

fn push_mcps_info(
    paths: &Paths,
    cfg: &Config,
    disabled_mcps: &[String],
    filter: Option<&str>,
    transcript: &mut Transcript,
) {
    let statuses = freedas_mcp::status_from_config_with_paths(paths, cfg);
    if statuses.is_empty() {
        transcript
            .push("no MCP servers configured (add with: freedas mcp add <name> -- <cmd>)".into());
        return;
    }
    let mut matched = 0usize;
    for s in statuses {
        if filter.is_some_and(|f| s.name != f) {
            continue;
        }
        matched += 1;
        let session_off = disabled_mcps.iter().any(|d| d == &s.name);
        let state_label = if session_off && s.state != "disabled" {
            "disabled (session)"
        } else {
            mcp_state_label(&s.state)
        };
        let detail = cfg
            .mcp
            .get(&s.name)
            .map(|srv| mcp_detail_summary(paths, &s.name, srv, &s, session_off))
            .unwrap_or_default();
        transcript.push(format!("mcp {}: {state_label} | {detail}", s.name));
    }
    if matched == 0
        && let Some(name) = filter
    {
        transcript.push(format!("unknown mcp server: {name}"));
    }
}

pub(crate) use freedas_core::{contains_ascii_ci, eq_any_ascii_ci};

fn scan_plugin_dir_entries(
    dir: &std::path::Path,
    source: &str,
    out: &mut Vec<(String, String, String)>,
) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<(String, String)> = Vec::new();
    for entry in rd.flatten() {
        let path = entry.path();
        let Some(name) = entry.file_name().to_str().map(str::to_string) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let kind = if path.is_dir() {
            if path.join("freedas-plugin.json").exists() {
                "manifest"
            } else {
                "installed"
            }
        } else if matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("wasm" | "js" | "ts")
        ) {
            path.extension().and_then(|e| e.to_str()).unwrap_or("file")
        } else {
            continue;
        };
        entries.push((name, format!("{kind} ({})", path.display())));
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    for (name, detail) in entries {
        out.push((name, source.to_string(), detail));
    }
}

fn collect_plugins_summary(
    paths: &Paths,
    root: &std::path::Path,
    cfg: &Config,
) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for spec in &cfg.plugin {
        let (pkg, detail) = match spec {
            freedas_core::config::PluginSpec::Simple(p) => (p.clone(), "default options".into()),
            freedas_core::config::PluginSpec::WithOptions { package, options } => {
                let note = if options.is_null() || options == &serde_json::json!({}) {
                    "default options".into()
                } else {
                    "custom options".into()
                };
                (package.clone(), note)
            }
        };
        if seen.insert(pkg.clone()) {
            out.push((pkg, "configured".into(), detail));
        }
    }
    let dirs = [
        (root.join(".freedas").join("plugins"), "project"),
        (paths.config_dir.join("plugins"), "global"),
        (paths.data_dir.join("plugins"), "data"),
    ];
    for (dir, source) in dirs {
        let mut found = Vec::new();
        scan_plugin_dir_entries(&dir, source, &mut found);
        for (name, src, detail) in found {
            if seen.insert(name.clone()) {
                out.push((name, src, detail));
            }
        }
    }
    out
}

/// Inspect saved memories, filter by text, or forget a record by id.
fn push_memories_info(db: &Db, project_id: &str, raw_arg: &str, transcript: &mut Transcript) {
    let arg = raw_arg.trim();
    if arg.eq_ignore_ascii_case("forget") {
        transcript.push("usage: /memories forget <id> (list ids with /memories)".into());
        return;
    }
    if let Some(id) = arg
        .strip_prefix("forget ")
        .or_else(|| arg.strip_prefix("FORGET "))
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        match db.get_memory(id) {
            Ok(Some((scope, _, _, _, mem_pid))) => {
                if scope != "user" && mem_pid.as_deref() != Some(project_id) {
                    transcript.push(format!(
                        "memory {id} belongs to another project (run `freedas memory forget {id} --global`)"
                    ));
                    return;
                }
                match db.delete_memory(id) {
                    Ok(true) => transcript.push(format!("forgot memory {id}")),
                    Ok(false) => transcript.push(format!("memory not found: {id}")),
                    Err(e) => transcript.push_error(format!("memory forget failed: {e}")),
                }
            }
            Ok(None) => transcript.push(format!("memory not found: {id}")),
            Err(e) => transcript.push_error(format!("memory lookup failed: {e}")),
        }
        return;
    }
    let rows = match db.list_memories(Some(project_id), 25) {
        Ok(rows) => rows,
        Err(e) => {
            transcript.push_error(format!("memory list failed: {e}"));
            return;
        }
    };
    if rows.is_empty() {
        transcript.push(
            "no memories recorded yet (saved across sessions or via `freedas memory import <file>`)"
                .into(),
        );
        return;
    }
    let mut matched = 0usize;
    for (id, kind, text) in rows {
        if !arg.is_empty()
            && !contains_ascii_ci(&id, arg)
            && !contains_ascii_ci(&kind, arg)
            && !contains_ascii_ci(&text, arg)
        {
            continue;
        }
        matched += 1;
        transcript.push(format!("· {id} [{kind}] {}", one_line(&text, 96)));
    }
    if matched == 0 {
        transcript.push(format!("no memories matching `{arg}`"));
    } else {
        transcript
            .push("hint: /memories <query> to filter · /memories forget <id> to delete".into());
    }
}

/// List configured and locally discovered plugins for the active workspace.
fn push_plugins_info(
    paths: &Paths,
    root: &std::path::Path,
    cfg: &Config,
    raw_arg: &str,
    transcript: &mut Transcript,
) {
    let filter = raw_arg.trim();
    let plugins = collect_plugins_summary(paths, root, cfg);
    if plugins.is_empty() {
        transcript.push(
            "no plugins configured or installed (install with `freedas plugin install <spec>`)"
                .into(),
        );
        return;
    }
    let mut matched = 0usize;
    for (name, source, detail) in plugins {
        if !filter.is_empty()
            && !contains_ascii_ci(&name, filter)
            && !contains_ascii_ci(&source, filter)
        {
            continue;
        }
        matched += 1;
        transcript.push(format!("plugin {name} [{source}] | {detail}"));
    }
    if matched == 0 {
        transcript.push(format!("no plugins matching `{filter}`"));
    }
}

const MAX_RETAINED_WARNINGS: usize = 64;

fn push_retained_warning(warnings: &mut Vec<String>, msg: String) {
    if warnings.last().is_some_and(|prev| prev == &msg) {
        return;
    }
    if warnings.len() >= MAX_RETAINED_WARNINGS {
        warnings.remove(0);
    }
    warnings.push(msg);
}

fn push_warnings_info(warnings: &[String], last_error: Option<&str>, transcript: &mut Transcript) {
    if warnings.is_empty() && last_error.is_none() {
        transcript.push("no warnings".into());
        return;
    }
    for w in warnings {
        transcript.push(format!("! {w}"));
    }
    if let Some(err) = last_error
        && warnings.last().is_none_or(|w| w != err)
    {
        transcript.push(format!("last_error: {err}"));
    }
    transcript.push("hint: /warnings clear to reset".into());
}

fn format_statusline_summary(items: Option<&[String]>) -> String {
    match items {
        None => "default (session, collab, mode, sandbox, relay, ctx)".to_string(),
        Some([]) => "off".to_string(),
        Some(list) => list.join(", "),
    }
}

fn parse_statusline_args(raw: &str) -> Result<Option<Vec<String>>, String> {
    let trimmed = raw.trim();
    if eq_any_ascii_ci(trimmed, &["default", "reset", "null"]) {
        return Ok(None);
    }
    if eq_any_ascii_ci(trimmed, &["off", "none", "clear"]) {
        return Ok(Some(Vec::new()));
    }
    let mut out = Vec::new();
    for tok in trimmed
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
    {
        let Some(canonical) = view::canonical_statusline_item(tok) else {
            let valid: Vec<&str> = view::STATUSLINE_ITEMS.iter().map(|(k, _)| *k).collect();
            return Err(format!(
                "unknown statusline item `{tok}` (use: {}, default, or off)",
                valid.join(", ")
            ));
        };
        if !out.iter().any(|existing: &String| existing == canonical) {
            out.push(canonical.to_string());
        }
    }
    if out.is_empty() {
        return Err("usage: /statusline <items|default|off>".into());
    }
    Ok(Some(out))
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PresetsAction<'a> {
    OpenOrList,
    List,
    Save { name: &'a str, body: &'a str },
    Delete { name: &'a str },
    Load { name: &'a str },
}

fn is_valid_preset_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 48
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        && !eq_any_ascii_ci(name, &["list", "ls", "save", "delete", "rm", "run", "help"])
}

fn parse_presets_command(raw: &str) -> Result<PresetsAction<'_>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(PresetsAction::OpenOrList);
    }
    let (head, rest) = match trimmed.split_once(char::is_whitespace) {
        Some((h, r)) => (h, r.trim()),
        None => (trimmed, ""),
    };
    if head.eq_ignore_ascii_case("list") || head.eq_ignore_ascii_case("ls") {
        return Ok(PresetsAction::List);
    }
    if head.eq_ignore_ascii_case("save") {
        let Some((name, body)) = rest.split_once(char::is_whitespace) else {
            return Err("usage: /presets save <name> <prompt or /command>".into());
        };
        let body = body.trim();
        if !is_valid_preset_name(name) {
            return Err(format!(
                "invalid preset name `{name}` (use letters, digits, '-' or '_')"
            ));
        }
        if body.is_empty() {
            return Err("usage: /presets save <name> <prompt or /command>".into());
        }
        return Ok(PresetsAction::Save { name, body });
    }
    if head.eq_ignore_ascii_case("delete") || head.eq_ignore_ascii_case("rm") {
        if rest.is_empty() || rest.contains(char::is_whitespace) {
            return Err("usage: /presets delete <name>".into());
        }
        return Ok(PresetsAction::Delete { name: rest });
    }
    if head.eq_ignore_ascii_case("run") {
        if rest.is_empty() || rest.contains(char::is_whitespace) {
            return Err("usage: /presets <name>".into());
        }
        return Ok(PresetsAction::Load { name: rest });
    }
    if !rest.is_empty() {
        return Err("usage: /presets <name> | save <name> <prompt> | delete <name> | list".into());
    }
    Ok(PresetsAction::Load { name: head })
}

fn preset_arg_rows(presets: &std::collections::BTreeMap<String, String>) -> Vec<popup::Row> {
    let mut rows: Vec<popup::Row> = presets
        .iter()
        .map(|(name, body)| popup::detailed_row(name, name, one_line(body, 64), name))
        .collect();
    rows.push(popup::detailed_row(
        "list",
        "list",
        "show all saved presets",
        "list",
    ));
    rows.push(popup::detailed_row(
        "save",
        "save",
        "save <name> <prompt or /command>",
        "save ",
    ));
    if presets.is_empty() {
        rows.push(popup::detailed_row(
            "delete",
            "delete",
            "delete <name>",
            "delete ",
        ));
    } else {
        for name in presets.keys() {
            let cmd = format!("delete {name}");
            rows.push(popup::detailed_row(
                &cmd,
                &cmd,
                format!("delete preset '{name}'"),
                &cmd,
            ));
        }
    }
    rows
}

fn format_presets_lines(presets: &std::collections::BTreeMap<String, String>) -> Vec<String> {
    if presets.is_empty() {
        return vec!["no presets saved (usage: /presets save <name> <prompt or /command>)".into()];
    }
    let mut lines = vec![format!("presets ({}):", presets.len())];
    for (name, body) in presets {
        lines.push(format!("· {name}: {}", one_line(body, 72)));
    }
    lines.push("hint: /presets <name> loads into composer · /presets delete <name> removes".into());
    lines
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ReviewPickerEnter {
    OpenSubmenu(popup::Kind),
    StartReview {
        target: Option<String>,
        custom_instructions: Option<String>,
        label: String,
    },
    StayOpen,
}

fn review_picker_enter_outcome(active: &popup::Picker) -> ReviewPickerEnter {
    match active.kind {
        popup::Kind::Review => match active.chosen().map(|r| r.value.as_str()) {
            Some("__uncommitted__") => ReviewPickerEnter::StartReview {
                target: None,
                custom_instructions: None,
                label: "uncommitted changes".to_string(),
            },
            Some("__branch__") => ReviewPickerEnter::OpenSubmenu(popup::Kind::ReviewBranch),
            Some("__commit__") => ReviewPickerEnter::OpenSubmenu(popup::Kind::ReviewCommit),
            Some("__custom__") => ReviewPickerEnter::OpenSubmenu(popup::Kind::ReviewCustom),
            _ => ReviewPickerEnter::StayOpen,
        },
        popup::Kind::ReviewBranch => {
            let chosen = active.chosen().map(|r| r.value.clone()).or_else(|| {
                let typed = active.filter.text.trim();
                (!typed.is_empty()).then(|| typed.to_string())
            });
            match chosen {
                Some(branch) => ReviewPickerEnter::StartReview {
                    label: format!("against {branch}"),
                    target: Some(branch),
                    custom_instructions: None,
                },
                None => ReviewPickerEnter::StayOpen,
            }
        }
        popup::Kind::ReviewCommit => {
            let chosen = active.chosen().map(|r| r.value.clone()).or_else(|| {
                let typed = active.filter.text.trim();
                (!typed.is_empty()).then(|| typed.to_string())
            });
            match chosen {
                Some(rev) => ReviewPickerEnter::StartReview {
                    label: format!("commit {rev}"),
                    target: Some(rev),
                    custom_instructions: None,
                },
                None => ReviewPickerEnter::StayOpen,
            }
        }
        popup::Kind::ReviewCustom => {
            let instructions = active.filter.text.trim().to_string();
            if instructions.is_empty() {
                ReviewPickerEnter::StayOpen
            } else {
                let label = format!("custom: {}", one_line(&instructions, 36));
                ReviewPickerEnter::StartReview {
                    target: None,
                    custom_instructions: Some(instructions),
                    label,
                }
            }
        }
        _ => ReviewPickerEnter::StayOpen,
    }
}

#[allow(clippy::too_many_arguments)]
fn event_loop(
    terminal: &mut Terminal<InlineBackend<CrosstermBackend<std::io::Stdout>>>,
    requested_alt_screen: bool,
    alt_screen: &mut bool,
    db: Arc<Db>,
    mut paths: Paths,
    mut cfg: Config,
    mut layers: Vec<freedas_core::config::ConfigLayerInfo>,
    project_id: String,
    opts: TuiOptions,
    extra: TuiExtraOptions,
) -> std::io::Result<()> {
    let mut term_guard = TerminalGuard {
        mouse_captured: true,
        raw_mode_view: false,
    };
    let mut project_root = opts.project_root.clone();
    let disable_project = std::env::var("FREEDAS_DISABLE_PROJECT_CONFIG")
        .map(|v| v == "1")
        .unwrap_or(false);
    let mut load_opts = freedas_core::config::LoadOptions {
        disable_project,
        profile: opts.profile.clone(),
        overrides: opts.config_overrides.clone(),
    };
    let timing = std::env::var_os("FREEDAS_TUI_TIMING").is_some();
    let t0 = Instant::now();
    // Single-read auth snapshot shared across onboarding, status checks,
    // model pickers, and lazy Runner initialization.
    let mut auth_snapshot = freedas_provider::AuthSnapshot::load(&paths.data_dir);
    let mut auth_status = auth_snapshot.active_status(Some(&cfg));
    let mut startup_auth_status = (!auth_status.signed_in).then(|| auth_status.clone());
    if timing {
        eprintln!("auth_snapshot: {:?}", t0.elapsed());
    }
    let mut runner: Option<Arc<freedas_session::Runner>> = None;
    // Rich interactive approvals (permission w/ suggested_prefix & danger_reason,
    // structured QuestionTool, MCP Elicitation) via ChannelApprover.
    let (interactive_approver, approval_rx) = freedas_session::interactive::channel_approver();
    let mut approval_rx = Some(approval_rx);
    let mut approval_modal = approval::ApprovalModal::new();
    let session_rules: std::sync::Arc<std::sync::Mutex<Vec<freedas_core::config::PermissionRule>>> =
        Default::default();
    let mut composer = Composer::default();
    let mut paste_burst = paste::PasteBurst::new();
    let mut large_pastes = paste::LargePasteStore::default();
    let mut attached_images = AttachedImageStore::default();
    let mut deferred_startup_extra: Option<TuiExtraOptions> =
        has_startup_composer_payload(&extra).then(|| extra.clone());
    let mut pending_initial_submit = extra
        .initial_prompt
        .as_deref()
        .is_some_and(|s| !s.trim().is_empty());
    let mut shell_mode = false;
    let mut collab_mode = cfg
        .tui
        .collaboration_mode
        .as_deref()
        .and_then(freedas_session::interactive::CollaborationMode::parse)
        .unwrap_or(freedas_session::interactive::CollaborationMode::Default);
    let mut current_session: Option<String> = opts.session_id.clone();
    let mut last_message: Option<String> = None;
    let mut last_prompt: Option<String> = None;
    let mut last_error: Option<String> = None;
    let mut retained_warnings: Vec<String> = Vec::new();
    let mut trust_prompt: Option<onboarding::TrustPromptState> =
        if onboarding::should_prompt_trust(&paths, &cfg) {
            Some(onboarding::TrustPromptState::new(&paths, &cfg))
        } else {
            None
        };
    let mut cwd_mismatch: Option<(onboarding::CwdMismatchState, PendingCwdResolution)> =
        build_cli_resume_cwd_mismatch(
            &db,
            &project_root,
            current_session.as_deref(),
            extra.resume_cwd_mismatch.as_deref(),
            extra.fork_on_pick,
        );
    let mut cwd_mismatch_exit_on_cancel = cwd_mismatch.is_some();
    if cwd_mismatch.is_some() {
        current_session = None;
    }
    let mut backtrack: Option<BacktrackState> = None;
    let mut login_picker: Option<onboarding::LoginPickerState> = None;
    let mut sessions_picker: Option<sessions_picker::SessionsPicker> = if extra.open_resume_picker {
        let scope = if extra.resume_all_scopes {
            sessions_picker::PickerScope::All
        } else {
            sessions_picker::PickerScope::Repo
        };
        let archived = if extra.resume_include_archived {
            sessions_picker::ArchivedView::All
        } else {
            sessions_picker::ArchivedView::Active
        };
        Some(sessions_picker::SessionsPicker::open(
            &db,
            &project_id,
            project_root.clone(),
            sessions_picker::SessionsPickerOptions {
                scope,
                archived,
                include_non_interactive: extra.resume_include_non_interactive,
                fork_on_pick: extra.fork_on_pick,
                current_session_id: current_session.clone(),
                ..Default::default()
            },
        ))
    } else {
        None
    };
    let mut pending_login: Option<String> = None;
    enum LoginEvent {
        Progress {
            generation: u64,
            message: String,
        },
        Auth {
            generation: u64,
            url: String,
            launch: Option<String>,
            instructions: Option<String>,
        },
        Prompt {
            generation: u64,
            prompt: freedas_provider::oauth::OAuthPrompt,
            reply: mpsc::Sender<Result<String, String>>,
        },
        Manual {
            generation: u64,
            reply: mpsc::Sender<Result<String, String>>,
        },
        Done {
            generation: u64,
            provider: String,
            result: Result<(), String>,
        },
    }
    let mut login_rx: Option<mpsc::Receiver<LoginEvent>> = None;
    let mut login_worker: Option<std::thread::JoinHandle<()>> = None;
    let mut login_generation: u64 = 0;
    let mut login_cancel = Arc::new(AtomicBool::new(false));
    let mut pending_login_prompt: Option<(
        freedas_provider::oauth::OAuthPrompt,
        mpsc::Sender<Result<String, String>>,
    )> = None;
    let mut pending_login_manual: Option<mpsc::Sender<Result<String, String>>> = None;
    let mut pending_sync: Option<(std::path::PathBuf, Vec<freedas_sync::PlanEntry>)> = None;
    let mut show_thinking = false;
    let mut disabled_mcps: Vec<String> = Vec::new();
    let mut agent = opts.agent.clone();
    let mut last_non_plan_agent = if is_plan_agent(&agent) {
        "build".to_string()
    } else {
        agent.clone()
    };
    sync_initial_plan_agent(&mut collab_mode, &mut agent, &mut last_non_plan_agent);
    let mut plan_prompt: Option<view::PlanPromptState> = None;
    let mut last_run_was_plan = false;
    let mut model = opts.model.clone().or_else(|| cfg.model.clone());
    let mut variant = opts.variant.clone().or_else(|| cfg.variant.clone());
    // The CLI flags win at startup; after that `auto`/`manual` are the source
    // of truth (`/permissions` updates all three). Explicit `deny` rules
    // still apply in every mode.
    let permission_mode = if opts.auto {
        PermissionMode::Bypass
    } else if opts.manual {
        PermissionMode::Ask
    } else {
        cfg.permission_mode
    };
    let (mut auto, mut manual) = permission_mode.flags();
    let mut commands: Option<Vec<SlashCommand>> = None;
    let mut project_id = project_id;
    let mut transcript = Transcript::new();
    let mut branch = branch_of(&project_root).unwrap_or_else(|| "no git".to_string());
    if timing {
        eprintln!("branch: {:?}", t0.elapsed());
    }
    let mut usage = (0_i64, 0_i64, 0.0_f64);
    let mut context_pct: Option<u8> = None;
    let mut quota_status_summary: Option<String> = None;
    let mut history: Vec<String> = Vec::new();
    let mut history_loaded = false;
    let mut history_pos: Option<usize> = None;
    let mut history_draft: Option<String> = None;
    let mut transcript_selection = selection::TranscriptSelection::default();
    let mut selection_copied_at: Option<Instant> = None;
    let mut last_transcript_area = Rect::default();
    let mut last_transcript_offset: usize = 0;
    let mut last_transcript_total: usize = 0;
    let mut scroll: u16 = 0;
    let mut prev_pane_layout: Option<(usize, usize)> = None;
    let mut tail_mark = 0usize;
    let mut run_started: Option<Instant> = None;
    let mut activity = String::from("Working");
    let mut cancel: Option<tokio_util::sync::CancellationToken> = None;
    let mut review_cancel: Option<tokio_util::sync::CancellationToken> = None;
    // Queued prompts are tagged with the session they were queued for; a
    // session switch drops entries tagged for the previous session.
    let mut queue: VecDeque<QueuedPrompt> = VecDeque::new();
    let mut quit_armed: Option<Instant> = None;
    let mut esc_armed: Option<Instant> = None;
    let mut shortcuts_open = false;
    let mut shortcuts_scroll: u16 = 0;
    let mut help_open = false;
    let mut help_scroll: u16 = 0;
    let mut diff_view: Option<view::DiffOverlayState> = None;
    let mut diff_generation: u64 = 0;
    let mut transcript_find: Option<(String, usize)> = None;
    let mut vim_mode = cfg.vim_mode;
    let mut vim_normal = false;
    let mut vim_pending_d = false;
    let mut session_goal: Option<String> = None;
    let steer_queue: Arc<Mutex<VecDeque<freedas_session::SteerMessage>>> =
        Arc::new(Mutex::new(VecDeque::new()));
    // Whether the completion list was drawn last frame: a list that cannot
    // be drawn must not own the keys.
    let mut completion_visible = false;
    let mut file_loading_visible = false;
    // How many sessions the picker shows and `/sessions` searches: one
    // window, so a session in the picker is always reachable by name.
    let mut settings: Option<config_panel::Panel> = None;
    let mut help_text: Option<Vec<String>> = None;
    let mut search: Option<HistorySearchState> = None;
    let mut transcript_overlay = view::TranscriptOverlayState::default();
    let mut picker: Option<popup::Picker> = None;
    let mut slash_items: Option<Vec<popup::Row>> = None;
    let mut skill_items: Option<Vec<popup::Row>> = None;
    let mut seen_custom_models: Vec<String> = Vec::new();
    let mut slash_arg_cache = SlashArgCache::default();
    let mut popup_rank_cache = PopupRankCache::default();
    // Indexed asynchronously on first `@` in composer so startup stays fast and idle RSS stays low.
    let mut file_items: Vec<popup::Row> = Vec::new();
    let mut file_truncated = false;
    let mut file_index_rev: u64 = 1;
    let mut file_index_rx: Option<mpsc::Receiver<FileIndexResult>> = None;
    let mut file_index_started = false;
    let mut slash_selected = 0usize;
    let mut file_selected = 0usize;
    let mut skill_selected = 0usize;
    let mut slash_scroll = 0usize;
    let mut file_scroll = 0usize;
    let mut skill_scroll = 0usize;
    let mut slash_arg_navigated = false;
    let mut last_completion_draft = String::new();
    let mut slash_dismissed: Option<String> = None;
    let mut file_dismissed: Option<String> = None;
    let mut skill_dismissed: Option<String> = None;
    let mut relay_on = false;
    let mut relay_checked: Option<Instant> = None;
    let mut relay_cache = RelayStateCache::default();
    let mut post_frame1_done = false;
    const ARMED: Duration = Duration::from_secs(3);
    let mut signed_in = auth_status.signed_in;
    let mut pending_login_onboarding = !signed_in;
    let at_home = project_root == paths.home;

    macro_rules! session_ctx {
        () => {
            SessionSwitchCtx {
                db: &db,
                project_root: &project_root,
                cfg: &cfg,
                catalog: runner.as_ref().map(|r| r.catalog()).unwrap_or(&[]),
                current_session: &mut current_session,
                transcript: &mut transcript,
                transcript_selection: &mut transcript_selection,
                last_message: &mut last_message,
                usage: &mut usage,
                context_pct: &mut context_pct,
                quota_status_summary: &mut quota_status_summary,
                scroll: &mut scroll,
                tail_mark: &mut tail_mark,
                history_pos: &mut history_pos,
                history_draft: &mut history_draft,
                session_goal: &mut session_goal,
                queue: &mut queue,
                steer_queue: &steer_queue,
                slash_arg_cache: &mut slash_arg_cache,
                model: &mut model,
                variant: &mut variant,
                seen_custom_models: &mut seen_custom_models,
                agent: &mut agent,
                last_non_plan_agent: &mut last_non_plan_agent,
                collab_mode: &mut collab_mode,
                show_thinking,
            }
        };
    }

    // `--continue`/`--session`: show the stored transcript, not an empty pane
    // (deferred when CLI resume/fork needs `CwdMismatchState` resolution first).
    if cwd_mismatch.is_none()
        && let Some(sid) = current_session.clone()
    {
        let _ = activate_session_state(
            session_ctx!(),
            &sid,
            SessionRestore::for_startup(opts.model.is_some(), opts.variant.is_some()),
        );
    } else {
        quota_status_summary = refresh_quota_status_summary(&db, &cfg);
    }

    // One background run at a time. The worker streams text deltas into
    // `live_text` and markers into `live_events`; the UI keeps drawing.
    enum Outcome {
        Done(freedas_session::RunResult),
        Permission {
            // Fields carried for diagnostics; the arm below only notes that a
            // run needed permission, since approver-wired asks answer inline.
            #[allow(dead_code)]
            action: String,
            #[allow(dead_code)]
            resource: String,
            #[allow(dead_code)]
            prompt: String,
        },
        Failed(String),
    }
    let live_text = Arc::new(Mutex::new(String::new()));
    let live_events = Arc::new(Mutex::new(Vec::<String>::new()));
    let live_reasoning = Arc::new(Mutex::new(String::new()));
    let thinking_flag = Arc::new(AtomicBool::new(false));
    let stream_dirty = Arc::new(AtomicBool::new(false));
    let mut redraw = RedrawTracker::default();
    let mut pending: Option<mpsc::Receiver<Outcome>> = None;
    let mut worker: Option<std::thread::JoinHandle<()>> = None;
    enum BgDone {
        RenameTitle {
            sid: String,
            result: Result<String, String>,
        },
        Compact {
            sid: String,
            result: Result<String, String>,
        },
        Undo(Result<String, String>),
        Redo(Result<String, String>),
        Credits(Result<serde_json::Value, String>),
        Orgs(Result<serde_json::Value, String>),
        Review(Result<freedas_review::ReviewResult, String>),
        Update(Result<String, String>),
        Side(Result<String, String>),
        Recap(Result<String, String>),
        Shell {
            id: u64,
            cmd: String,
            exit_code: Option<i32>,
            cancelled: bool,
            result: Result<String, String>,
        },
        Diff {
            generation: u64,
            lines: Vec<String>,
        },
        Worktree(Result<std::path::PathBuf, String>),
        CustomModels(Vec<String>),
    }
    struct BgJob {
        tag: &'static str,
        rx: mpsc::Receiver<BgDone>,
        worker: Option<std::thread::JoinHandle<()>>,
        cancel: Option<tokio_util::sync::CancellationToken>,
    }
    let mut bg_jobs: Vec<BgJob> = Vec::new();
    let mut next_shell_id: u64 = 1;
    let (shell_chunk_tx, shell_chunk_rx) = mpsc::channel::<(u64, freedas_tools::BashOutputChunk)>();

    macro_rules! spawn_bg {
        ($tag:expr, $rx:expr, $handle:expr) => {{
            bg_jobs.push(BgJob {
                tag: $tag,
                rx: $rx,
                worker: Some($handle),
                cancel: None,
            });
        }};
        ($tag:expr, $rx:expr, $handle:expr, $cancel:expr) => {{
            bg_jobs.push(BgJob {
                tag: $tag,
                rx: $rx,
                worker: Some($handle),
                cancel: Some($cancel),
            });
        }};
    }

    macro_rules! open_models_picker {
        ($refresh:expr) => {{
            let history = merged_custom_history_models(&db, &seen_custom_models);
            let mut next = open_picker_with_extras(
                popup::Kind::Models,
                &paths,
                &project_root,
                &cfg,
                &disabled_mcps,
                &agent,
                model.as_deref(),
                &auth_snapshot,
                &history,
            );
            // A background refresh rebuilds the rows: keep what the user typed,
            // the highlighted model and its Tab-chosen reasoning level.
            if let Some(old) = picker.as_ref().filter(|p| p.kind == popup::Kind::Models) {
                next.restore_browsing(old);
            }
            next.follow(variant.as_deref());
            picker = Some(next);
            if $refresh
                && !cfg.providers.is_empty()
                && std::env::var_os("FREEDAS_TEST_PROVIDER").is_none()
            {
                let (tx, rx) = mpsc::channel();
                let data_dir = paths.data_dir.clone();
                let cfg_clone = cfg.clone();
                let handle = std::thread::spawn(move || {
                    if let Ok(rt) = shared_runtime() {
                        let found =
                            rt.block_on(freedas_provider::discover_configured_custom_models(
                                &data_dir,
                                &cfg_clone,
                                Duration::from_millis(400),
                            ));
                        let _ = tx.send(BgDone::CustomModels(
                            found.into_iter().map(|m| m.full_id()).collect(),
                        ));
                    }
                });
                spawn_bg!("models", rx, handle);
            }
        }};
    }

    macro_rules! start_review {
        ($target:expr, $custom_instructions:expr, $label:expr) => {{
            let label: String = $label;
            let target_owned: Option<String> = $target;
            let custom_owned: Option<String> = $custom_instructions;
            transcript.push(format!("reviewing {label}"));
            if let Some(prev) = &review_cancel {
                prev.cancel();
            }
            let review_token = tokio_util::sync::CancellationToken::new();
            review_cancel = Some(review_token.clone());
            let db2 = db.clone();
            let paths2 = paths.clone();
            let cfg2 = cfg.clone();
            let root2 = project_root.clone();
            let agent2 = agent.clone();
            let model2 = model.clone();
            let variant2 = variant.clone();
            let auth_snap2 = auth_snapshot.clone();
            let model_token = review_token.clone();
            let model_fn = move |prompt: &str| -> String {
                if model_token.is_cancelled() {
                    return String::new();
                }
                let db2 = db2.clone();
                let paths2 = paths2.clone();
                let cfg2 = cfg2.clone();
                let root2 = root2.clone();
                let agent2 = agent2.clone();
                let model2 = model2.clone();
                let variant2 = variant2.clone();
                let auth_snap2 = auth_snap2.clone();
                let prompt = prompt.to_string();
                let run_token = model_token.clone();
                std::thread::spawn(move || {
                    let Ok(rt) = shared_runtime() else {
                        return String::new();
                    };
                    let runner = freedas_session::Runner::with_auth_snapshot(
                        db2,
                        paths2,
                        cfg2.clone(),
                        &auth_snap2,
                    );
                    rt.block_on(runner.run_task_opts(
                        freedas_session::RunOpts {
                            project_root: root2,
                            agent: agent2,
                            model: model2,
                            prompt,
                            auto: true,
                            manual: false,
                            workspace: cfg2.workspace.clone(),
                            session_id: None,
                            title: Some("review".into()),
                            variant: variant2,
                            depth: 0,
                            parent_id: None,
                            review_mode: true,
                            progress: None,
                            headless: false,
                            mcp_disabled: Vec::new(),
                            approver: None,
                            session_rules: Default::default(),
                            ..Default::default()
                        },
                        run_token,
                    ))
                    .map(|x| x.text)
                    .unwrap_or_default()
                })
                .join()
                .unwrap_or_default()
            };
            let root3 = project_root.clone();
            let bg_token = review_token.clone();
            let (tx, rx) = mpsc::channel();
            let handle = std::thread::spawn(move || {
                if bg_token.is_cancelled() {
                    let _ = tx.send(BgDone::Review(Err("cancelled".to_string())));
                    return;
                }
                let rt2 = match shared_runtime() {
                    Ok(rt2) => rt2,
                    Err(e) => {
                        let _ = tx.send(BgDone::Review(Err(format!("cannot start runtime: {e}"))));
                        return;
                    }
                };
                let result = rt2.block_on(freedas_review::run_local_review_with_instructions(
                    &root3,
                    target_owned.as_deref(),
                    custom_owned.as_deref(),
                    model_fn,
                ));
                let out = if bg_token.is_cancelled() {
                    Err("cancelled".to_string())
                } else {
                    Ok(result)
                };
                let _ = tx.send(BgDone::Review(out));
            });
            spawn_bg!("review", rx, handle, review_token);
        }};
    }

    macro_rules! run_prompt {
        ($prompt:expr, $auto:expr) => {{
            run_prompt!(
                $prompt,
                $auto,
                Vec::new(),
                agent.clone(),
                collab_mode,
                collab_mode.is_plan() || is_plan_agent(&agent)
            )
        }};
        ($prompt:expr, $auto:expr, $images:expr) => {{
            run_prompt!(
                $prompt,
                $auto,
                $images,
                agent.clone(),
                collab_mode,
                collab_mode.is_plan() || is_plan_agent(&agent)
            )
        }};
        ($prompt:expr, $auto:expr, $images:expr, $run_agent:expr, $run_collab:expr, $is_plan_turn:expr) => {{
            let __prompt: String = $prompt.to_string();
            let __images: Vec<std::path::PathBuf> = $images;
            let __run_agent: String = $run_agent;
            let __run_collab = $run_collab;
            last_run_was_plan = $is_plan_turn;
            // Create the session up front so a run that fails before its first
            // model call still leaves a session the next prompt continues.
            if current_session.is_none() {
                let title: String = __prompt.chars().take(80).collect();
                let cwd_str = project_root.to_string_lossy().to_string();
                match db.create_session_with(
                    &project_id,
                    &__run_agent,
                    &title,
                    cfg.workspace.as_deref(),
                    Some(&cwd_str),
                    true,
                ) {
                    Ok(id) => {
                        current_session = Some(id);
                        last_message = None;
                    }
                    Err(e) => {
                        let msg = format!("cannot start session: {e}");
                        last_error = Some(msg.clone());
                        transcript.push_error(msg);
                    }
                }
            }
            if let Some(__session) = current_session.clone() {
                let _ = db.record_prompt_history(
                    Some(&project_id),
                    &project_root.to_string_lossy(),
                    &__prompt,
                );
                let opts = freedas_session::RunOpts {
                    project_root: project_root.clone(),
                    agent: __run_agent,
                    model: model.clone(),
                    prompt: __prompt.clone(),
                    auto: $auto,
                    manual,
                    workspace: cfg.workspace.clone(),
                    session_id: Some(__session),
                    title: None,
                    variant: variant.clone(),
                    depth: 0,
                    parent_id: None,
                    review_mode: false,
                    headless: false,
                    mcp_disabled: disabled_mcps.clone(),
                    approver: None,
                    interactive: Some(interactive_approver.clone()),
                    collaboration_mode: __run_collab,
                    image_paths: __images,
                    session_rules: session_rules.clone(),
                    steer_queue: Some(steer_queue.clone()),
                    goal: session_goal.clone(),
                    progress: Some({
                        let text = live_text.clone();
                        let events = live_events.clone();
                        let reasoning = live_reasoning.clone();
                        let thinking = thinking_flag.clone();
                        let sdirty = stream_dirty.clone();
                        Arc::new(move |chunk: String| {
                            if let Some(marker) = chunk.strip_prefix('\u{1}') {
                                push_live_marker(&text, &events, sanitize_terminal(marker));
                                sdirty.store(true, Ordering::Release);
                            } else if let Some(json) = chunk.strip_prefix('\u{2}') {
                                // Sanitize the JSON payload text fields, not the framing.
                                events
                                    .lock()
                                    .unwrap()
                                    .push(format!("\u{2}{}", sanitize_terminal(json)));
                                sdirty.store(true, Ordering::Release);
                            } else if let Some(delta) = chunk.strip_prefix('\u{3}') {
                                if thinking.load(Ordering::Relaxed) {
                                    reasoning
                                        .lock()
                                        .unwrap()
                                        .push_str(&sanitize_terminal(delta));
                                    sdirty.store(true, Ordering::Release);
                                }
                            } else {
                                text.lock().unwrap().push_str(&sanitize_terminal(&chunk));
                                sdirty.store(true, Ordering::Release);
                            }
                        })
                    }),
                    ..Default::default()
                };
                let runner = ensure_runner(&mut runner, &db, &paths, &cfg, &auth_snapshot);
                let (tx, rx) = mpsc::channel();
                let token = tokio_util::sync::CancellationToken::new();
                let run_token = token.clone();
                worker = Some(std::thread::spawn(move || {
                    let rt = match shared_runtime() {
                        Ok(rt) => rt,
                        Err(e) => {
                            let _ = tx.send(Outcome::Failed(format!("cannot start runtime: {e}")));
                            return;
                        }
                    };
                    let out = match rt.block_on(runner.run_task_opts(opts, run_token)) {
                        Ok(result) => Outcome::Done(result),
                        Err(freedas_core::FreedasError::PermissionAsked { action, resource }) => {
                            Outcome::Permission {
                                action,
                                resource,
                                prompt: __prompt,
                            }
                        }
                        Err(e) => Outcome::Failed(e.to_string()),
                    };
                    let _ = tx.send(out);
                }));
                pending = Some(rx);
                cancel = Some(token);
                run_started = Some(Instant::now());
                activity = "Working".to_string();
                history_pos = None;
            }
        }};
    }

    macro_rules! start_login {
        ($provider:expr) => {{
            let __provider: String = $provider.to_string();
            if pending_login.is_some() {
                transcript.push("login already in progress".into());
            } else {
                login_generation += 1;
                let __generation = login_generation;
                let __cancel = Arc::new(AtomicBool::new(false));
                login_cancel = __cancel.clone();
                pending_login = Some(__provider.clone());
                transcript.push(format!("signing in to {__provider}…"));
                let (__tx, __rx) = mpsc::channel::<LoginEvent>();
                login_rx = Some(__rx);
                let __data_dir = paths.data_dir.clone();
                login_worker = Some(std::thread::spawn(move || {
                    let auth_tx = Arc::new(Mutex::new(__tx.clone()));
                    let mut auth_cb =
                        move |url: &str, launch: Option<&str>, instructions: Option<&str>| {
                            let _ = auth_tx.lock().unwrap().send(LoginEvent::Auth {
                                generation: __generation,
                                url: url.to_string(),
                                launch: launch.map(str::to_string),
                                instructions: instructions.map(str::to_string),
                            });
                        };
                    let progress_tx = Arc::new(Mutex::new(__tx.clone()));
                    let mut progress_cb = move |message: &str| {
                        let _ = progress_tx.lock().unwrap().send(LoginEvent::Progress {
                            generation: __generation,
                            message: message.to_string(),
                        });
                    };
                    let prompt_tx = Arc::new(Mutex::new(__tx.clone()));
                    let mut prompt_cb = move |prompt: &freedas_provider::oauth::OAuthPrompt| {
                        let (reply_tx, reply_rx) = mpsc::channel::<Result<String, String>>();
                        let owned = freedas_provider::oauth::OAuthPrompt {
                            message: prompt.message.clone(),
                            placeholder: prompt.placeholder.clone(),
                            allow_empty: prompt.allow_empty,
                            secret: prompt.secret,
                        };
                        if prompt_tx
                            .lock()
                            .unwrap()
                            .send(LoginEvent::Prompt {
                                generation: __generation,
                                prompt: owned,
                                reply: reply_tx,
                            })
                            .is_err()
                        {
                            return Err("login cancelled".into());
                        }
                        reply_rx
                            .recv()
                            .unwrap_or_else(|_| Err("login cancelled".into()))
                    };
                    let manual_tx = Arc::new(Mutex::new(__tx.clone()));
                    let mut manual_cb = move || {
                        let (reply_tx, reply_rx) = mpsc::channel::<Result<String, String>>();
                        if manual_tx
                            .lock()
                            .unwrap()
                            .send(LoginEvent::Manual {
                                generation: __generation,
                                reply: reply_tx,
                            })
                            .is_err()
                        {
                            return Err("login cancelled".into());
                        }
                        reply_rx
                            .recv()
                            .unwrap_or_else(|_| Err("login cancelled".into()))
                    };
                    let mut host = freedas_provider::oauth::LoginHost {
                        on_auth: Some(&mut auth_cb),
                        on_progress: Some(&mut progress_cb),
                        on_prompt: Some(&mut prompt_cb),
                        on_manual_code: Some(&mut manual_cb),
                        open_browser: false,
                        data_dir: &__data_dir,
                    };
                    let rt = match shared_runtime() {
                        Ok(rt) => rt,
                        Err(e) => {
                            let _ = __tx.send(LoginEvent::Done {
                                generation: __generation,
                                provider: __provider.clone(),
                                result: Err(format!("cannot start runtime: {e}")),
                            });
                            return;
                        }
                    };
                    let result =
                        rt.block_on(freedas_provider::oauth::run_login(&__provider, &mut host));
                    let stored = if __cancel.load(Ordering::Relaxed) {
                        Err("login cancelled".to_string())
                    } else {
                        match result {
                            Ok(freedas_provider::oauth::LoginResult::ApiKey(key)) => {
                                let stored_id =
                                    freedas_provider::oauth::credential_provider(&__provider);
                                freedas_provider::credentials::store(&__data_dir, stored_id, &key)
                                    .map_err(|e| e.to_string())
                            }
                            Ok(freedas_provider::oauth::LoginResult::OAuth(credentials)) => {
                                let stored_id =
                                    freedas_provider::oauth::credential_provider(&__provider);
                                freedas_provider::oauth::store_oauth(
                                    &__data_dir,
                                    stored_id,
                                    &credentials,
                                )
                                .map_err(|e| e.to_string())
                            }
                            Ok(freedas_provider::oauth::LoginResult::ExternalAcp) => {
                                freedas_provider::antigravity::mark_linked(&__data_dir)
                                    .map_err(|e| e.to_string())
                            }
                            Err(e) => Err(e),
                        }
                    };
                    let _ = __tx.send(LoginEvent::Done {
                        generation: __generation,
                        provider: __provider,
                        result: stored,
                    });
                }));
            }
        }};
    }

    let mut last_frame_width: usize = 80;
    let mut last_draw_width: u16 = 80;
    let mut last_pane_height: usize = 20;
    let mut config_max_scroll: u16 = 0;

    loop {
        let now = Instant::now();
        if let Some(flushed) = paste_burst.tick(now) {
            apply_pasted_text(
                &flushed,
                &mut composer,
                &mut large_pastes,
                &mut attached_images,
                &mut transcript,
            );
            shell_mode = composer.text().starts_with('!');
            redraw.mark_dirty();
        }
        if quit_armed.is_some_and(|t| t.elapsed() >= ARMED) {
            quit_armed = None;
            redraw.mark_dirty();
        }
        if esc_armed.is_some_and(|t| t.elapsed() >= ARMED) {
            esc_armed = None;
            redraw.mark_dirty();
        }
        if selection_copied_at.is_some_and(|t| t.elapsed() >= Duration::from_secs(2)) {
            selection_copied_at = None;
            redraw.mark_dirty();
        }
        if let Some(panel) = settings.as_mut()
            && panel
                .notice
                .as_ref()
                .is_some_and(|(_, at)| at.elapsed() >= Duration::from_secs(3))
        {
            panel.notice = None;
            redraw.mark_dirty();
        }
        if post_frame1_done
            && statusline_shows_relay(cfg.tui.statusline.as_deref())
            && relay_checked.is_some_and(|t| t.elapsed() >= RELAY_POLL_INTERVAL)
        {
            let next_relay = relay_cache.is_running(&paths);
            if next_relay != relay_on {
                let model_shown = view::model_label(model.as_deref(), variant.as_deref());
                let project_shown = project_name(&project_root);
                if visible_usage_or_relay_changed_with_quota(
                    cfg.tui.statusline.as_deref(),
                    &project_shown,
                    &branch,
                    &agent,
                    &model_shown,
                    current_session.as_deref(),
                    collab_mode.is_plan(),
                    auto,
                    manual,
                    tui_sandbox_enabled(&cfg),
                    context_pct,
                    quota_status_summary.as_deref(),
                    last_draw_width,
                    usage,
                    usage,
                    relay_on,
                    next_relay,
                ) {
                    redraw.mark_dirty();
                }
                relay_on = next_relay;
            }
            relay_checked = Some(now);
        }
        redraw.sync_run(run_started, stream_dirty.swap(false, Ordering::AcqRel), now);
        if sync_startup_onboarding(
            &cfg,
            &auth_snapshot,
            &mut startup_auth_status,
            &mut signed_in,
            &mut pending_login_onboarding,
            &trust_prompt,
            &cwd_mismatch,
            &sessions_picker,
            &mut login_picker,
            &pending_login,
            pending_login_prompt.is_some(),
            pending_login_manual.is_some(),
            &mut deferred_startup_extra,
            &mut composer,
            &mut attached_images,
            &mut shell_mode,
        ) {
            redraw.mark_dirty();
        }
        let completions_ready = pending_login.is_none()
            && pending_sync.is_none()
            && trust_prompt.is_none()
            && cwd_mismatch.is_none()
            && login_picker.is_none()
            && sessions_picker.is_none();
        maybe_trigger_file_index_with(
            composer.text(),
            composer.cursor(),
            completions_ready,
            &mut file_index_started,
            &mut file_index_rx,
            || spawn_file_index(project_root.clone()),
        );
        while let Ok((exec_id, chunk)) = shell_chunk_rx.try_recv() {
            transcript.append_exec_chunk(exec_id, chunk);
            redraw.mark_dirty();
        }
        if poll_file_index(
            &mut file_index_rx,
            &mut file_items,
            &mut file_truncated,
            &mut file_index_rev,
            &mut file_selected,
            composer.text(),
            composer.cursor(),
            &mut redraw,
        ) {
            file_scroll = 0;
        }
        macro_rules! current_overlay_presence {
            () => {
                OverlayPresence {
                    trust_prompt: trust_prompt.is_some(),
                    cwd_mismatch: cwd_mismatch.is_some(),
                    approval_modal: approval_modal.is_open(),
                    plan_prompt: plan_prompt.is_some(),
                    login_picker: login_picker.is_some(),
                    backtrack: backtrack.is_some(),
                    sessions_picker: sessions_picker.is_some(),
                    settings: settings.is_some(),
                    help: help_open,
                    diff_view: diff_view.is_some(),
                    transcript_find: transcript_find.is_some(),
                    shortcuts: shortcuts_open,
                    search: search.is_some(),
                    transcript_overlay: transcript_overlay.open,
                    picker: picker.is_some(),
                }
            };
        }
        let modal_open = top_active_overlay(current_overlay_presence!()).is_some();
        sync_inline_viewport(terminal, *alt_screen, modal_open, &mut redraw);
        if redraw.take_redraw() {
            let draft_now = composer.text();
            let completions_now = pending_login.is_none()
                && pending_sync.is_none()
                && trust_prompt.is_none()
                && cwd_mismatch.is_none()
                && login_picker.is_none()
                && sessions_picker.is_none();
            let needs_commands = help_open
                || (completions_now
                    && (popup::slash_query(draft_now).is_some()
                        || (!shell_mode
                            && !draft_now.trim_start().starts_with('/')
                            && popup::dollar_token(draft_now, composer.cursor()).is_some())));
            if needs_commands {
                let _ = ensure_commands(
                    &mut commands,
                    &project_root,
                    &paths,
                    &cfg.skills,
                    cfg.trust_project_code,
                );
            }
            let cmds_slice = commands.as_deref().unwrap_or(&[]);
            let unseen = if scroll > 0 {
                transcript.len().saturating_sub(tail_mark)
            } else {
                0
            };
            terminal.draw(|f| {
                let area = f.area();
                last_draw_width = area.width;
                let content_width = area.width.max(1) as usize;
                last_frame_width = content_width;
                // Mask secret login input (API keys, tokens) both for structured
                // OAuth prompts AND legacy paste fallback (`pending_login` without worker).
                let composer_secret = is_composer_secret(
                    pending_login.as_deref(),
                    login_rx.is_some(),
                    pending_login_prompt.as_ref().map(|(prompt, _)| prompt),
                );
                let composer_display = if composer_secret {
                    "•".repeat(composer.text().chars().count())
                } else {
                    composer.text().to_string()
                };
                let composer_height =
                    (wrapped_height(&composer_display, content_width) as u16 + 2).clamp(3, 8);
                let live_thinking = live_reasoning.lock().unwrap().clone();
                let thinking_lines = if run_started.is_some() && !live_thinking.is_empty() {
                    view::reasoning_lines(&live_thinking, content_width)
                } else {
                    Vec::new()
                };
                let run_height = if run_started.is_some() {
                    1 + thinking_lines.len() as u16
                } else {
                    0
                };
                let queue_items: Vec<(String, usize)> = queue
                    .iter()
                    .map(|item| (item.text.clone(), item.images.len()))
                    .collect();
                let queue_height = view::queue_strip_height(queue_items.len(), area.height);
                let chunks = Layout::vertical([
                    Constraint::Length(1),
                    Constraint::Min(1),
                    Constraint::Length(run_height),
                    Constraint::Length(queue_height),
                    Constraint::Length(composer_height),
                    Constraint::Length(1),
                ])
                .split(area);
                last_pane_height = chunks[1].height as usize;

                let model_shown = view::model_label(model.as_deref(), variant.as_deref());
                let project_shown = project_name(&project_root);
                view::draw_header(
                    f,
                    chunks[0],
                    &view::header_line(
                        &project_shown,
                        &branch,
                        &agent,
                        &model_shown,
                        usage,
                        area.width,
                    ),
                );
                let live = live_text.lock().unwrap().clone();
                let welcome = transcript.len() == 0
                    && live.is_empty()
                    && run_started.is_none()
                    && !approval_modal.is_open();
                if welcome {
                    scroll = 0;
                    prev_pane_layout = None;
                    last_transcript_area = Rect::default();
                    last_transcript_offset = 0;
                    last_transcript_total = 0;
                    transcript_selection.clear();
                    view::draw_welcome(f, chunks[1], &project_shown, &branch, at_home, signed_in);
                } else {
                    let segments = transcript.display_segments(&live, content_width);
                    let total_lines: usize = segments.iter().map(|s| s.len()).sum();
                    // The pane scrolls over rendered lines, so a stale count after
                    // compaction/undo must not leave a blank view.
                    let max_scroll = total_lines
                        .saturating_sub(chunks[1].height as usize)
                        .min(u16::MAX as usize) as u16;
                    let (pinned_scroll, next_layout) = view::pin_scroll_for_live_growth(
                        scroll,
                        prev_pane_layout,
                        total_lines,
                        content_width,
                        max_scroll,
                    );
                    scroll = pinned_scroll;
                    prev_pane_layout = next_layout;
                    last_transcript_area = chunks[1];
                    last_transcript_total = total_lines;
                    last_transcript_offset = total_lines
                        .saturating_sub(chunks[1].height as usize)
                        .saturating_sub(scroll as usize);
                    view::draw_pane_segments_with_links(
                        f,
                        chunks[1],
                        &segments,
                        scroll,
                        Some(&project_root),
                    );
                    transcript_selection.highlight_buffer(
                        f.buffer_mut(),
                        chunks[1],
                        last_transcript_offset,
                    );
                }
                if let Some(started) = run_started {
                    let mut act_label = activity.clone();
                    if !bg_jobs.is_empty() {
                        let tags: Vec<&str> = bg_jobs.iter().map(|j| j.tag).collect();
                        act_label.push_str(&format!(" · bg:{}", tags.join(",")));
                    }
                    view::draw_running(
                        f,
                        Rect::new(chunks[2].x, chunks[2].y, chunks[2].width, 1),
                        &view::running_line(&act_label, started.elapsed(), queue.len()),
                    );
                    if !thinking_lines.is_empty() {
                        view::draw_thinking(
                            f,
                            Rect::new(
                                chunks[2].x,
                                chunks[2].y + 1,
                                chunks[2].width,
                                thinking_lines.len() as u16,
                            ),
                            thinking_lines,
                        );
                    }
                }
                if queue_height > 0 {
                    view::draw_queue_strip(f, chunks[3], &queue_items);
                }
                let composer_rows = chunks[4].height.saturating_sub(1);
                let (cursor_row, cursor_col) =
                    cursor_row_col(&composer_display, composer.cursor(), content_width);
                let composer_scroll =
                    (cursor_row as u16).saturating_sub(composer_rows.saturating_sub(1));
                let placeholder = if composer_secret {
                    "Paste API key..."
                } else if pending_login_manual.is_some() {
                    "Paste redirect URL or authorization code..."
                } else if shell_mode {
                    "Enter shell command (Esc/Backspace to exit)"
                } else if collab_mode.is_plan() {
                    "Plan mode active: ask to design a plan (/ for commands)"
                } else {
                    "Ask anything, / for commands, ! for shell"
                };
                let attachment_badge = attached_images.badge();
                let inner = view::draw_composer_with_mode(
                    f,
                    chunks[4],
                    &composer_display,
                    placeholder,
                    composer_scroll,
                    shell_mode,
                    attachment_badge.as_deref(),
                    collab_mode.is_plan(),
                );

                // Composer completion lists, filtered from what is typed so far.
                let draft = composer.text();
                if draft != last_completion_draft.as_str() {
                    last_completion_draft = draft.to_string();
                    slash_selected = 0;
                    file_selected = 0;
                    skill_selected = 0;
                    slash_scroll = 0;
                    file_scroll = 0;
                    skill_scroll = 0;
                    slash_arg_navigated = false;
                }
                let completions = pending_login.is_none()
                    && pending_sync.is_none()
                    && plan_prompt.is_none()
                    && trust_prompt.is_none()
                    && cwd_mismatch.is_none()
                    && login_picker.is_none()
                    && sessions_picker.is_none();
                enum DrawPopup {
                    Command,
                    Arg,
                    File,
                    Skill,
                    None,
                }
                let catalog_rev = slash_arg_cache.rev;
                let mut draw_popup = if completions
                    && slash_dismissed.as_deref() != Some(draft)
                    && let Some(query) = popup::slash_query(draft)
                {
                    let items = ensure_slash_rows(&mut slash_items, cmds_slice);
                    if !popup_rank_cache
                        .ensure(PopupKind::Command, query, catalog_rev, "", items)
                        .is_empty()
                    {
                        DrawPopup::Command
                    } else {
                        DrawPopup::None
                    }
                } else if completions
                    && slash_dismissed.as_deref() != Some(draft)
                    && let Some((cmd, arg, _, _)) = popup::slash_arg_query(draft)
                {
                    let (rows, picks) = slash_arg_cache.rank_for_arg(cmd, arg, |c, a| {
                        slash_arg_rows_for_query(
                            c,
                            a,
                            &paths,
                            &project_root,
                            &cfg,
                            &db,
                            &project_id,
                            Some(&auth_snapshot),
                            model.as_deref(),
                            &seen_custom_models,
                        )
                    });
                    if !rows.is_empty() && !picks.is_empty() {
                        DrawPopup::Arg
                    } else {
                        DrawPopup::None
                    }
                } else {
                    DrawPopup::None
                };
                if matches!(draw_popup, DrawPopup::None)
                    && completions
                    && file_dismissed.as_deref() != Some(draft)
                    && let Some((_, _, query)) = popup::at_token(draft, composer.cursor())
                    && !popup_rank_cache
                        .ensure(PopupKind::File, &query, file_index_rev, "", &file_items)
                        .is_empty()
                {
                    draw_popup = DrawPopup::File;
                }
                let file_loading = matches!(draw_popup, DrawPopup::None)
                    && completions
                    && file_index_rx.is_some()
                    && file_dismissed.as_deref() != Some(draft)
                    && popup::at_token(draft, composer.cursor()).is_some();
                if matches!(draw_popup, DrawPopup::None)
                    && completions
                    && !shell_mode
                    && !draft.trim_start().starts_with('/')
                    && skill_dismissed.as_deref() != Some(draft)
                    && let Some((_, _, query)) = popup::dollar_token(draft, composer.cursor())
                {
                    let items = ensure_skill_rows(&mut skill_items, cmds_slice);
                    if !items.is_empty()
                        && !popup_rank_cache
                            .ensure(PopupKind::Skill, &query, catalog_rev, "", items)
                            .is_empty()
                    {
                        draw_popup = DrawPopup::Skill;
                    }
                }
                // The key handler and the renderer must agree on whether the
                // list exists: an invisible list must not swallow Enter.
                let visible_count = match draw_popup {
                    DrawPopup::Command | DrawPopup::File | DrawPopup::Skill => {
                        popup_rank_cache.ranked.len()
                    }
                    DrawPopup::Arg => slash_arg_cache.picks.len(),
                    DrawPopup::None if file_loading => 1,
                    DrawPopup::None => 0,
                };
                completion_visible =
                    visible_count > 0 && popup::completion_visible(chunks[4], area, visible_count);
                file_loading_visible = file_loading && completion_visible;
                match draw_popup {
                    DrawPopup::Command => {
                        let items = ensure_slash_rows(&mut slash_items, cmds_slice);
                        popup::draw_completion_scrollable(
                            f,
                            chunks[4],
                            items,
                            &popup_rank_cache.ranked,
                            slash_selected,
                            &mut slash_scroll,
                            None,
                        );
                    }
                    DrawPopup::Arg => {
                        popup::draw_completion_scrollable(
                            f,
                            chunks[4],
                            &slash_arg_cache.rows,
                            &slash_arg_cache.picks,
                            slash_selected,
                            &mut slash_scroll,
                            None,
                        );
                    }
                    DrawPopup::File => {
                        let hint = file_truncated.then_some("capped at 10,000 files");
                        popup::draw_completion_scrollable(
                            f,
                            chunks[4],
                            &file_items,
                            &popup_rank_cache.ranked,
                            file_selected,
                            &mut file_scroll,
                            hint,
                        );
                    }
                    DrawPopup::Skill => {
                        let items = ensure_skill_rows(&mut skill_items, cmds_slice);
                        popup::draw_completion_scrollable(
                            f,
                            chunks[4],
                            items,
                            &popup_rank_cache.ranked,
                            skill_selected,
                            &mut skill_scroll,
                            None,
                        );
                    }
                    DrawPopup::None if file_loading => {
                        popup::draw_completion_loading(f, chunks[4]);
                    }
                    DrawPopup::None => {}
                }

                let top_overlay = top_active_overlay(current_overlay_presence!());
                let state = FooterState {
                    permission: top_overlay == Some(ActiveOverlay::ApprovalModal),
                    permission_hint: (top_overlay == Some(ActiveOverlay::ApprovalModal))
                        .then(|| approval_modal.footer_hint())
                        .flatten(),
                    plan_prompt: top_overlay == Some(ActiveOverlay::PlanPrompt),
                    trust_prompt: top_overlay == Some(ActiveOverlay::TrustPrompt),
                    cwd_mismatch: top_overlay == Some(ActiveOverlay::CwdMismatch),
                    login_picker: top_overlay == Some(ActiveOverlay::LoginPicker),
                    login_picker_method: (top_overlay == Some(ActiveOverlay::LoginPicker))
                        && login_picker.as_ref().is_some_and(|lp| {
                            matches!(lp.step, onboarding::LoginStep::SelectMethod { .. })
                        }),
                    login_picker_onboarding: (top_overlay == Some(ActiveOverlay::LoginPicker))
                        && login_picker.as_ref().is_some_and(|lp| lp.onboarding),
                    sessions_picker: top_overlay == Some(ActiveOverlay::SessionsPicker),
                    sessions_fork: (top_overlay == Some(ActiveOverlay::SessionsPicker))
                        && sessions_picker.as_ref().is_some_and(|sp| sp.fork_on_pick),
                    backtrack: top_overlay == Some(ActiveOverlay::Backtrack),
                    shortcuts: top_overlay == Some(ActiveOverlay::Shortcuts),
                    help: top_overlay == Some(ActiveOverlay::Help),
                    diff_view: top_overlay == Some(ActiveOverlay::DiffView),
                    transcript_find: top_overlay == Some(ActiveOverlay::TranscriptFind),
                    search: top_overlay == Some(ActiveOverlay::Search),
                    transcript: top_overlay == Some(ActiveOverlay::TranscriptOverlay),
                    login: pending_login.is_some(),
                    sync: pending_sync.is_some(),
                    shell_mode,
                    shell_running: bg_jobs.iter().any(|j| j.tag == "shell"),
                    running: run_started.is_some(),
                    queued: queue.len(),
                    picker: top_overlay == Some(ActiveOverlay::Picker),
                    picker_models: (top_overlay == Some(ActiveOverlay::Picker))
                        && picker
                            .as_ref()
                            .is_some_and(|p| p.kind == popup::Kind::Models),
                    slash: top_overlay.is_none()
                        && matches!(draw_popup, DrawPopup::Command | DrawPopup::Arg),
                    file: top_overlay.is_none()
                        && (matches!(draw_popup, DrawPopup::File | DrawPopup::Skill)
                            || file_loading_visible),
                    quit_armed: quit_armed.map(|t| t.elapsed() < ARMED).unwrap_or(false),
                    esc_armed: esc_armed.map(|t| t.elapsed() < ARMED).unwrap_or(false),
                    draft: !composer.is_empty(),
                    vim_enabled: vim_mode,
                    vim_normal,
                    unseen,
                };
                let status_data = view::StatuslineData {
                    project: &project_shown,
                    branch: &branch,
                    agent: &agent,
                    model: &model_shown,
                    usage,
                    session: current_session.as_deref(),
                    collab_plan: collab_mode.is_plan(),
                    auto,
                    manual,
                    sandbox: tui_sandbox_enabled(&cfg),
                    relay: relay_on,
                    context_pct,
                    quota: quota_status_summary.as_deref(),
                };
                let footer_text =
                    if selection_copied_at.is_some_and(|t| t.elapsed() < Duration::from_secs(2)) {
                        "copied selection to clipboard".to_string()
                    } else {
                        view::footer_hint(&state)
                    };
                view::draw_footer(
                    f,
                    chunks[5],
                    &footer_text,
                    &view::status_right_with_config(
                        cfg.tui.statusline.as_deref(),
                        &status_data,
                        area.width,
                    ),
                );

                if top_overlay.is_none() {
                    f.set_cursor_position((
                        inner.x + (cursor_col as u16).min(inner.width.saturating_sub(1)),
                        inner.y
                            + (cursor_row as u16)
                                .saturating_sub(composer_scroll)
                                .min(inner.height.saturating_sub(1)),
                    ));
                }
                draw_overlay_stack(
                    f,
                    OverlayStackDraw {
                        area,
                        composer_area: chunks[4],
                        content_width,
                        vim_mode,
                        live: &live,
                        cmds_slice,
                        transcript: &mut transcript,
                        trust_prompt: trust_prompt.as_ref(),
                        cwd_mismatch: cwd_mismatch.as_ref(),
                        approval_modal: &approval_modal,
                        plan_prompt: plan_prompt.as_ref(),
                        login_picker: login_picker.as_ref(),
                        backtrack: backtrack.as_ref(),
                        sessions_picker: sessions_picker.as_ref(),
                        settings: settings.as_ref(),
                        config_max_scroll: &mut config_max_scroll,
                        help_open,
                        help_text: &mut help_text,
                        help_scroll: &mut help_scroll,
                        diff_view: diff_view.as_mut(),
                        transcript_find: transcript_find.as_ref(),
                        shortcuts_open,
                        shortcuts_scroll: &mut shortcuts_scroll,
                        search: search.as_ref(),
                        transcript_overlay: &mut transcript_overlay,
                        picker: picker.as_ref(),
                    },
                );
            })?;
            if !post_frame1_done {
                post_frame1_done = true;
                // Defer non-Frame-1 DB/filesystem probes and SQLite memory shrink past Frame 1.
                let prev_usage = usage;
                let prev_relay = relay_on;
                let next_usage = usage_of(&db, current_session.as_deref());
                let next_relay = if statusline_shows_relay(cfg.tui.statusline.as_deref()) {
                    relay_checked = Some(Instant::now());
                    relay_cache.is_running(&paths)
                } else {
                    relay_on
                };
                usage = next_usage;
                relay_on = next_relay;
                if next_usage != prev_usage || next_relay != prev_relay {
                    let model_shown = view::model_label(model.as_deref(), variant.as_deref());
                    let project_shown = project_name(&project_root);
                    if visible_usage_or_relay_changed_with_quota(
                        cfg.tui.statusline.as_deref(),
                        &project_shown,
                        &branch,
                        &agent,
                        &model_shown,
                        current_session.as_deref(),
                        collab_mode.is_plan(),
                        auto,
                        manual,
                        tui_sandbox_enabled(&cfg),
                        context_pct,
                        quota_status_summary.as_deref(),
                        last_draw_width,
                        prev_usage,
                        next_usage,
                        prev_relay,
                        next_relay,
                    ) {
                        redraw.mark_dirty();
                    }
                }
                db.shrink_memory();
            }
        }

        // Interactive requests from `ChannelApprover` (permissions, QuestionTool, MCP Elicitation).
        if let Some(rx) = &approval_rx {
            while let Ok(req) = rx.try_recv() {
                let notify_msg = match &req.request {
                    freedas_session::interactive::ApprovalRequest::Permission(p) => {
                        format!("Approval needed: {}", p.action)
                    }
                    freedas_session::interactive::ApprovalRequest::Question(_) => {
                        "Question awaiting input".to_string()
                    }
                    freedas_session::interactive::ApprovalRequest::Elicitation(_) => {
                        "MCP input requested".to_string()
                    }
                };
                notify::emit(
                    &cfg.tui,
                    notify::NotifyEvent::ApprovalRequested,
                    &notify_msg,
                );
                approval_modal.enqueue(req);
                redraw.mark_dirty();
            }
        }
        // Login worker events update the transcript or park a synchronous
        // prompt reply on the composer.
        {
            let mut events = Vec::new();
            if let Some(rx) = &login_rx {
                while let Ok(event) = rx.try_recv() {
                    events.push(event);
                }
            }
            if !events.is_empty() {
                redraw.mark_dirty();
            }
            for event in events {
                match event {
                    LoginEvent::Progress {
                        generation,
                        message,
                    } if generation == login_generation => transcript.push(message),
                    LoginEvent::Auth {
                        generation,
                        url,
                        launch,
                        instructions,
                    } if generation == login_generation => {
                        if let Some(instructions) = instructions {
                            transcript.push(instructions);
                        }
                        transcript.push(format!("open: {url}"));
                        if let Some(launch) = launch {
                            transcript
                                .push(format!("if the browser does not open, visit: {launch}"));
                        }
                    }
                    LoginEvent::Prompt {
                        generation,
                        prompt,
                        reply,
                    } => {
                        if generation == login_generation {
                            let mut message = prompt.message.clone();
                            if let Some(placeholder) = &prompt.placeholder {
                                message.push_str(&format!(" [{placeholder}]"));
                            }
                            transcript.push(format!("{message} (Enter answers, Esc cancels)"));
                            // Only one login slot may be pending: a new prompt displaces
                            // any pending prompt or manual reply.
                            if let Some((_, old)) = pending_login_prompt.take() {
                                let _ = old.send(Err("login cancelled".into()));
                            }
                            if let Some(old) = pending_login_manual.take() {
                                let _ = old.send(Err("login cancelled".into()));
                            }
                            pending_login_prompt = Some((prompt, reply));
                        } else {
                            let _ = reply.send(Err("login cancelled".into()));
                        }
                    }
                    LoginEvent::Manual { generation, reply } => {
                        if generation == login_generation {
                            transcript.push(
                                "paste the redirect URL or authorization code and press Enter (Esc cancels)"
                                    .into(),
                            );
                            if let Some(old) = pending_login_manual.take() {
                                let _ = old.send(Err("login cancelled".into()));
                            }
                            if let Some((_, old)) = pending_login_prompt.take() {
                                let _ = old.send(Err("login cancelled".into()));
                            }
                            pending_login_manual = Some(reply);
                        } else {
                            let _ = reply.send(Err("login cancelled".into()));
                        }
                    }
                    LoginEvent::Done {
                        generation,
                        provider,
                        result,
                    } if generation == login_generation => {
                        let was_secret = is_composer_secret(
                            pending_login.as_deref(),
                            login_rx.is_some(),
                            pending_login_prompt.as_ref().map(|(prompt, _)| prompt),
                        ) || pending_login_manual.is_some();
                        pending_login = None;
                        pending_login_prompt = None;
                        pending_login_manual = None;
                        login_rx = None;
                        if was_secret {
                            composer.clear();
                            paste_burst.reset();
                            large_pastes.clear();
                            attached_images.clear();
                            shell_mode = false;
                            history_pos = None;
                        }
                        if let Some(handle) = login_worker.take() {
                            let _ = handle.join();
                        }
                        match result {
                            Ok(()) => {
                                signed_in = refresh_auth_state(
                                    &paths,
                                    &cfg,
                                    &db,
                                    &mut auth_snapshot,
                                    &mut auth_status,
                                    &mut runner,
                                    &mut slash_arg_cache,
                                );
                                startup_auth_status = None;
                                if freedas_provider::normalize_provider_id(&provider)
                                    == freedas_provider::antigravity::PROVIDER_ID
                                {
                                    transcript.push(
                                        "linked antigravity via official agy acp (native Google OAuth, zero stored tokens)"
                                            .into(),
                                    );
                                } else {
                                    transcript.push(format!("stored credential for {provider}"));
                                }
                            }
                            Err(e) => {
                                if !signed_in {
                                    pending_initial_submit = false;
                                }
                                last_error = Some(format!("login failed: {e}"));
                                transcript.push_error(format!("login failed: {e}"));
                            }
                        }
                    }
                    LoginEvent::Done { generation, .. }
                        if generation != login_generation && pending_login.is_none() =>
                    {
                        login_rx = None;
                        if let Some(handle) = login_worker.take() {
                            let _ = handle.join();
                        }
                    }
                    _ => {}
                }
            }
            if pending_login.is_some()
                && login_worker
                    .as_ref()
                    .is_some_and(|handle| handle.is_finished())
                && login_rx.is_some()
            {
                let was_secret = is_composer_secret(
                    pending_login.as_deref(),
                    login_rx.is_some(),
                    pending_login_prompt.as_ref().map(|(prompt, _)| prompt),
                ) || pending_login_manual.is_some();
                pending_login = None;
                pending_login_prompt = None;
                pending_login_manual = None;
                login_rx = None;
                if was_secret {
                    composer.clear();
                    paste_burst.reset();
                    large_pastes.clear();
                    attached_images.clear();
                    shell_mode = false;
                    history_pos = None;
                }
                if !signed_in {
                    pending_initial_submit = false;
                }
                if let Some(handle) = login_worker.take() {
                    let _ = handle.join();
                }
                transcript.push_error("login failed: worker stopped".into());
                redraw.mark_dirty();
            }
        }
        // Drain streamed markers: `\u{1}name` starts a tool card, `\u{2}<json>`
        // completes it with status, output, and diff.
        if drain_live_events(
            &live_events,
            &mut transcript,
            &mut activity,
            &mut file_index_started,
            &mut slash_arg_cache,
            &mut retained_warnings,
        ) {
            quota_status_summary = refresh_quota_status_summary(&db, &cfg);
            redraw.mark_dirty();
        }
        let finished = match pending.as_ref().map(|rx| rx.try_recv()) {
            None => None,
            Some(Ok(out)) => Some(Some(out)),
            Some(Err(mpsc::TryRecvError::Empty)) => None,
            Some(Err(mpsc::TryRecvError::Disconnected)) => Some(None),
        };
        if let Some(outcome) = finished {
            redraw.mark_dirty();
            pending = None;
            if let Some(handle) = worker.take() {
                let _ = handle.join();
            }
            let interrupted = cancel.as_ref().map(|t| t.is_cancelled()).unwrap_or(false);
            cancel = None;
            run_started = None;
            activity = String::from("Working");
            live_text.lock().unwrap().clear();
            live_reasoning.lock().unwrap().clear();
            let mut completed = false;
            let mut outcome_done = false;
            let mut completed_plan_text: Option<String> = None;
            match outcome {
                Some(Outcome::Done(result)) => {
                    outcome_done = true;
                    completed = !interrupted;
                    let text = if result.text.is_empty() {
                        "(no text output)".to_string()
                    } else {
                        if completed && last_run_was_plan && !result.text.trim().is_empty() {
                            completed_plan_text = Some(result.text.clone());
                        }
                        result.text
                    };
                    transcript.push_assistant(text);
                    if show_thinking
                        && let Some(amid) = last_assistant_message_id(&db, Some(&result.session_id))
                    {
                        for p in db.list_parts(&result.session_id, &amid).unwrap_or_default() {
                            if p.kind == "reasoning" {
                                let text = serde_json::from_str::<serde_json::Value>(&p.data)
                                    .ok()
                                    .and_then(|v| v["text"].as_str().map(str::to_string))
                                    .unwrap_or_default();
                                if !text.is_empty() {
                                    transcript.push_reasoning(text);
                                }
                            }
                        }
                    }
                    current_session = Some(result.session_id);
                    last_message = last_user_message_id(&db, current_session.as_deref())
                        .or(Some(result.message_id));
                    if completed {
                        let summary = last_prompt
                            .as_deref()
                            .map(|p| format!("Turn complete: {p}"))
                            .unwrap_or_else(|| "Turn complete".to_string());
                        notify::emit(&cfg.tui, notify::NotifyEvent::TurnComplete, &summary);
                    }
                    slash_arg_cache.invalidate();
                    hyperlinks::invalidate_file_cache();
                    let marker = project_root.join(".freedas").join(".sync-offered");
                    if !marker.exists() {
                        let entries = freedas_sync::detect(&project_root);
                        if !entries.is_empty() {
                            let _ =
                                std::fs::create_dir_all(marker.parent().unwrap_or(&project_root));
                            let _ = std::fs::write(&marker, "1");
                            transcript.push(format!(
                                "import setup from other agents? {} sources - Enter imports, Esc cancels",
                                entries.len()
                            ));
                            pending_sync = Some((project_root.clone(), entries));
                        }
                    }
                }
                Some(Outcome::Permission { .. }) => {
                    // With an approver wired, runner-level asks are answered
                    // inline; this arm only fires for the repeated-fail loop.
                    transcript.push("run needs permission (re-run with --auto or --manual)".into());
                }
                Some(Outcome::Failed(e)) if e == "cancelled" => {}
                Some(Outcome::Failed(e)) => {
                    last_error = Some(e.clone());
                    push_retained_warning(&mut retained_warnings, e.clone());
                    transcript.push_error(format!("error: {e}"));
                }
                None => {
                    let msg = "run ended without a result".to_string();
                    last_error = Some(msg.clone());
                    push_retained_warning(&mut retained_warnings, msg.clone());
                    transcript.push(msg);
                }
            }
            if interrupted {
                transcript.push("· interrupted".to_string());
            }
            if !outcome_done {
                last_message =
                    last_user_message_id(&db, current_session.as_deref()).or(last_message);
            }
            let requeued_steers =
                requeue_unconsumed_steers(&steer_queue, &mut queue, current_session.as_deref());
            usage = usage_of(&db, current_session.as_deref());
            quota_status_summary = refresh_quota_status_summary(&db, &cfg);
            context_pct = context_used_pct_with_config(
                &db,
                current_session.as_deref(),
                model.as_deref(),
                runner.as_ref().map(|r| r.catalog()).unwrap_or(&[]),
                Some(&cfg),
            );
            // A failed or interrupted run must not consume the queue: keep the
            // order and let the next successful run drain it.
            if !completed && !queue.is_empty() {
                if requeued_steers > 0 {
                    transcript.push(format!(
                        "· {} queued prompt(s) kept ({} unconsumed steer(s); Alt+Up to edit)",
                        queue.len(),
                        requeued_steers
                    ));
                } else {
                    transcript.push(format!("· {} queued prompt(s) kept", queue.len()));
                }
            } else if let Some(next) = queue.pop_front() {
                if !next.text.is_empty() && history.last() != Some(&next.text) {
                    history.push(next.text.clone());
                }
                if !next.text.is_empty() {
                    last_prompt = Some(next.text.clone());
                }
                let user_display = user_prompt_display(&next.text, next.images.len());
                transcript.push_user(user_display);
                let cmds_slice = if next.text.contains('$') {
                    ensure_commands(
                        &mut commands,
                        &project_root,
                        &paths,
                        &cfg.skills,
                        cfg.trust_project_code,
                    )
                } else {
                    commands.as_deref().unwrap_or(&[])
                };
                let expanded = expand_skill_mentions(&next.text, cmds_slice);
                run_prompt!(expanded, auto, next.images);
            } else if let Some(plan_text) = completed_plan_text
                && pending_sync.is_none()
            {
                plan_prompt = Some(view::PlanPromptState::new(plan_text));
            }
        }
        // Concurrent tagged background jobs keep !cmd, /btw, /review, /compact,
        // /undo, /redo, /rename, /credits, /org, /update, /worktree from blocking each other.
        {
            let mut idx = 0usize;
            while idx < bg_jobs.len() {
                match bg_jobs[idx].rx.try_recv() {
                    Ok(done) => {
                        redraw.mark_dirty();
                        let mut job = bg_jobs.swap_remove(idx);
                        if let Some(handle) = job.worker.take() {
                            let _ = handle.join();
                        }
                        match done {
                            BgDone::RenameTitle { sid, result } => match result {
                                Ok(title) => {
                                    slash_arg_cache.invalidate();
                                    transcript.push(format!("renamed {sid} -> {title}"));
                                }
                                Err(e) => {
                                    last_error = Some(format!("rename failed: {e}"));
                                    transcript.push(format!("rename failed: {e}"));
                                }
                            },
                            BgDone::Compact { sid, result } => {
                                if current_session.as_deref() != Some(sid.as_str()) {
                                    transcript.push(format!(
                                        "ignored stale compaction for inactive session {sid}"
                                    ));
                                } else {
                                    match result {
                                        Ok(summary) => {
                                            transcript_selection.clear();
                                            sync_after_compact(
                                                &db,
                                                &sid,
                                                &summary,
                                                show_thinking,
                                                model.as_deref(),
                                                runner.as_ref().map(|r| r.catalog()).unwrap_or(&[]),
                                                Some(&cfg),
                                                &mut transcript,
                                                &mut last_message,
                                                &mut context_pct,
                                                &mut tail_mark,
                                                &mut scroll,
                                            );
                                        }
                                        Err(e) => {
                                            last_error = Some(format!("compact failed: {e}"));
                                            transcript.push(format!("compact failed: {e}"));
                                        }
                                    }
                                }
                            }
                            BgDone::Undo(result) => match result {
                                Ok(sha) => {
                                    sync_after_undo_with(
                                        &db,
                                        current_session.as_deref(),
                                        model.as_deref(),
                                        runner.as_ref().map(|r| r.catalog()).unwrap_or(&[]),
                                        Some(&cfg),
                                        show_thinking,
                                        &mut transcript,
                                        &mut last_message,
                                        &mut context_pct,
                                        &mut tail_mark,
                                        &sha,
                                    );
                                    last_prompt = collect_backtrack_entries(
                                        &db,
                                        current_session.as_deref(),
                                        None,
                                    )
                                    .pop()
                                    .map(|e| e.prompt);
                                    slash_arg_cache.invalidate();
                                    hyperlinks::invalidate_file_cache();
                                    file_index_started = false;
                                }
                                Err(e) => {
                                    last_error = Some(format!("undo failed: {e}"));
                                    transcript.push(format!("undo failed: {e}"));
                                }
                            },
                            BgDone::Redo(result) => match result {
                                Ok(sha) => {
                                    sync_after_redo_with(
                                        &db,
                                        current_session.as_deref(),
                                        model.as_deref(),
                                        runner.as_ref().map(|r| r.catalog()).unwrap_or(&[]),
                                        Some(&cfg),
                                        show_thinking,
                                        &mut transcript,
                                        &mut last_message,
                                        &mut context_pct,
                                        &mut tail_mark,
                                        &sha,
                                    );
                                    slash_arg_cache.invalidate();
                                    hyperlinks::invalidate_file_cache();
                                    file_index_started = false;
                                }
                                Err(e) => {
                                    last_error = Some(format!("redo failed: {e}"));
                                    transcript.push(format!("redo failed: {e}"));
                                }
                            },
                            BgDone::Credits(result) => match result {
                                Ok(v) => transcript.push(format!(
                                    "balance ${:.2} ({})",
                                    v["balanceUsd"].as_f64().unwrap_or(0.0),
                                    v["workspaceId"].as_str().unwrap_or("")
                                )),
                                Err(e) => {
                                    last_error = Some(format!("credits: {e}"));
                                    transcript.push(format!("credits: {e}"));
                                }
                            },
                            BgDone::Orgs(result) => match result {
                                Ok(v) => {
                                    let selected =
                                        cfg.workspace.clone().unwrap_or_else(|| "personal".into());
                                    let _ = freedas_provider::credentials::cache_org_settings(
                                        &paths, &v, &selected,
                                    );
                                    let orgs = v
                                        .as_array()
                                        .cloned()
                                        .unwrap_or_default()
                                        .into_iter()
                                        .filter(|w| w["kind"].as_str() == Some("organization"))
                                        .collect::<Vec<_>>();
                                    if orgs.is_empty() {
                                        transcript.push("no organizations".into());
                                    }
                                    for w in orgs {
                                        transcript.push(format!(
                                            "· {} {}",
                                            w["slug"].as_str().unwrap_or(""),
                                            w["name"].as_str().unwrap_or("")
                                        ));
                                    }
                                }
                                Err(e) => {
                                    last_error = Some(format!("org: {e}"));
                                    transcript.push(format!("org: {e}"));
                                }
                            },
                            BgDone::Update(result) => match result {
                                Ok(text) => {
                                    for line in text.lines() {
                                        transcript.push(line.to_string());
                                    }
                                }
                                Err(e) => {
                                    last_error = Some(format!("upgrade failed: {e}"));
                                    transcript.push(format!("upgrade failed: {e}"));
                                }
                            },
                            BgDone::Review(result) => {
                                review_cancel = None;
                                push_review_result(&mut transcript, &mut last_error, result);
                            }
                            BgDone::Side(result) => match result {
                                Ok(answer) => {
                                    let text = if answer.is_empty() {
                                        "(no answer)".to_string()
                                    } else {
                                        answer
                                    };
                                    transcript.push(format!("[side] {text}"));
                                }
                                Err(e) => {
                                    last_error = Some(format!("side question failed: {e}"));
                                    transcript.push_error(format!("side question failed: {e}"));
                                }
                            },
                            BgDone::Recap(result) => match result {
                                Ok(summary) => {
                                    transcript.push(format!("[recap]\n{summary}"));
                                }
                                Err(e) => {
                                    last_error = Some(format!("recap failed: {e}"));
                                    transcript.push_error(format!("recap failed: {e}"));
                                }
                            },
                            BgDone::Shell {
                                id,
                                cmd,
                                exit_code,
                                cancelled,
                                result,
                            } => {
                                while let Ok((cid, chunk)) = shell_chunk_rx.try_recv() {
                                    transcript.append_exec_chunk(cid, chunk);
                                }
                                match result {
                                    Ok(output) => {
                                        let final_output =
                                            if cancelled { None } else { Some(output) };
                                        transcript.finish_exec(
                                            id,
                                            exit_code,
                                            cancelled,
                                            final_output,
                                        );
                                    }
                                    Err(e) => {
                                        if cancelled {
                                            transcript.finish_exec(id, None, true, None);
                                        } else {
                                            last_error = Some(format!("! {cmd} failed: {e}"));
                                            transcript.finish_exec(id, exit_code, false, Some(e));
                                        }
                                    }
                                }
                                hyperlinks::invalidate_file_cache();
                                file_index_started = false;
                                slash_arg_cache.invalidate();
                            }
                            BgDone::Diff { generation, lines } => {
                                if generation == diff_generation
                                    && let Some(state) = diff_view.as_mut()
                                {
                                    state.set_lines(lines);
                                }
                            }
                            BgDone::Worktree(result) => match result {
                                Ok(path) => match switch_project_context(
                                    ProjectSwitchCtx {
                                        db: &db,
                                        load_opts: &load_opts,
                                        auth_snapshot: &auth_snapshot,
                                        project_root: &mut project_root,
                                        paths: &mut paths,
                                        project_id: &mut project_id,
                                        cfg: &mut cfg,
                                        layers: &mut layers,
                                        runner: &mut runner,
                                        vim_mode: &mut vim_mode,
                                        branch: &mut branch,
                                        commands: &mut commands,
                                        slash_items: &mut slash_items,
                                        skill_items: &mut skill_items,
                                        help_text: &mut help_text,
                                        slash_arg_cache: &mut slash_arg_cache,
                                        file_items: &mut file_items,
                                        file_index_rev: &mut file_index_rev,
                                        file_index_rx: &mut file_index_rx,
                                        file_index_started: &mut file_index_started,
                                        current_session: &mut current_session,
                                        last_message: &mut last_message,
                                        last_prompt: &mut last_prompt,
                                        context_pct: &mut context_pct,
                                        last_error: &mut last_error,
                                        history: &mut history,
                                        history_loaded: &mut history_loaded,
                                        history_pos: &mut history_pos,
                                        history_draft: &mut history_draft,
                                        usage: &mut usage,
                                        quota_status_summary: &mut quota_status_summary,
                                        transcript: &mut transcript,
                                        tail_mark: &mut tail_mark,
                                        scroll: &mut scroll,
                                        session_rules: &session_rules,
                                        session_goal: &mut session_goal,
                                        disabled_mcps: &mut disabled_mcps,
                                        transcript_selection: &mut transcript_selection,
                                    },
                                    path.clone(),
                                ) {
                                    Ok(()) => {
                                        transcript.push(format!(
                                            "worktree created and active: {} ({branch})",
                                            path.display()
                                        ));
                                    }
                                    Err(e) => {
                                        let msg = format!(
                                            "worktree created at {} but failed to register: {e}",
                                            path.display()
                                        );
                                        last_error = Some(msg.clone());
                                        transcript.push_error(msg);
                                    }
                                },
                                Err(e) => {
                                    last_error = Some(format!("worktree failed: {e}"));
                                    transcript.push_error(format!("worktree failed: {e}"));
                                }
                            },
                            BgDone::CustomModels(discovered) => {
                                let mut added = false;
                                for m in discovered {
                                    if !seen_custom_models.contains(&m) {
                                        seen_custom_models.push(m);
                                        added = true;
                                    }
                                }
                                if added {
                                    slash_arg_cache.invalidate();
                                    if picker
                                        .as_ref()
                                        .is_some_and(|p| p.kind == popup::Kind::Models)
                                    {
                                        open_models_picker!(false);
                                    }
                                }
                            }
                        }
                        usage = usage_of(&db, current_session.as_deref());
                        quota_status_summary = refresh_quota_status_summary(&db, &cfg);
                    }
                    Err(mpsc::TryRecvError::Empty) => {
                        idx += 1;
                    }
                    Err(mpsc::TryRecvError::Disconnected) => {
                        redraw.mark_dirty();
                        let mut job = bg_jobs.swap_remove(idx);
                        let tag = job.tag;
                        if let Some(handle) = job.worker.take() {
                            let _ = handle.join();
                        }
                        let msg = format!("background task ({tag}) ended without a result");
                        last_error = Some(msg.clone());
                        transcript.push_error(msg);
                    }
                }
            }
        }
        if sync_startup_onboarding(
            &cfg,
            &auth_snapshot,
            &mut startup_auth_status,
            &mut signed_in,
            &mut pending_login_onboarding,
            &trust_prompt,
            &cwd_mismatch,
            &sessions_picker,
            &mut login_picker,
            &pending_login,
            pending_login_prompt.is_some(),
            pending_login_manual.is_some(),
            &mut deferred_startup_extra,
            &mut composer,
            &mut attached_images,
            &mut shell_mode,
        ) {
            redraw.mark_dirty();
        }
        let next_event = if pending_initial_submit
            && trust_prompt.is_none()
            && sessions_picker.is_none()
            && cwd_mismatch.is_none()
            && login_picker.is_none()
            && pending_login.is_none()
            && pending_login_prompt.is_none()
            && pending_login_manual.is_none()
            && !pending_login_onboarding
            && deferred_startup_extra.is_none()
            && !approval_modal.is_open()
            && run_started.is_none()
        {
            pending_initial_submit = false;
            Some(Event::Key(crossterm::event::KeyEvent::new(
                KeyCode::Enter,
                KeyModifiers::NONE,
            )))
        } else {
            let timeout = poll_timeout_for_state(
                redraw.dirty,
                paste_burst.is_active(),
                run_started.is_some(),
                !bg_jobs.is_empty(),
                pending_login.is_some() || login_rx.is_some(),
                file_index_rx.is_some(),
                quit_armed.is_some()
                    || esc_armed.is_some()
                    || selection_copied_at.is_some()
                    || settings.as_ref().is_some_and(|p| p.notice.is_some()),
            );
            if event::poll(timeout)? {
                Some(event::read()?)
            } else {
                None
            }
        };
        if let Some(ev) = next_event {
            match ev {
                Event::Resize(w, _) => {
                    if w != last_draw_width {
                        transcript_selection.clear();
                    }
                    redraw.mark_dirty();
                }
                Event::Paste(text) => {
                    redraw.mark_dirty();
                    if !route_overlay_paste(
                        OverlayPasteTarget {
                            trust_prompt: trust_prompt.is_some(),
                            cwd_mismatch: cwd_mismatch.is_some(),
                            approval_modal: &mut approval_modal,
                            plan_prompt: plan_prompt.is_some(),
                            login_picker: login_picker.as_mut(),
                            backtrack: backtrack.is_some(),
                            sessions_picker: sessions_picker.as_mut(),
                            settings: settings.as_mut(),
                            help_open,
                            diff_view: diff_view.as_mut(),
                            transcript_find: transcript_find.as_mut(),
                            shortcuts_open,
                            search: search.as_mut(),
                            transcript_overlay: &mut transcript_overlay,
                            picker: picker.as_mut(),
                            db: &db,
                            history: &history,
                            transcript: &mut transcript,
                            live_text: &live_text,
                            last_frame_width,
                            last_pane_height,
                            scroll: &mut scroll,
                            variant: variant.as_deref(),
                        },
                        &text,
                    ) {
                        paste_burst.reset();
                        apply_pasted_text(
                            &text,
                            &mut composer,
                            &mut large_pastes,
                            &mut attached_images,
                            &mut transcript,
                        );
                        shell_mode = composer.text().starts_with('!');
                    }
                }
                Event::Mouse(mouse) => match mouse.kind {
                    MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
                        let scroll_up = matches!(mouse.kind, MouseEventKind::ScrollUp);
                        let _ = config_max_scroll;
                        if route_mouse_scroll(
                            OverlayScrollTarget {
                                trust_prompt: trust_prompt.is_some(),
                                cwd_mismatch: cwd_mismatch.is_some(),
                                approval_modal: approval_modal.is_open(),
                                plan_prompt: plan_prompt.is_some(),
                                login_picker: login_picker.is_some(),
                                backtrack: backtrack.is_some(),
                                sessions_picker: sessions_picker.is_some(),
                                settings: settings.as_mut(),
                                help_open,
                                help_scroll: &mut help_scroll,
                                diff_view: diff_view.as_mut(),
                                transcript_find: transcript_find.is_some(),
                                shortcuts_open,
                                shortcuts_scroll: &mut shortcuts_scroll,
                                search: search.is_some(),
                                transcript_overlay: &mut transcript_overlay,
                                picker: picker.as_mut(),
                                variant: variant.as_deref(),
                                transcript_scroll: &mut scroll,
                            },
                            scroll_up,
                        ) {
                            redraw.mark_dirty();
                        }
                    }
                    MouseEventKind::Down(MouseButton::Left)
                        if top_active_overlay(current_overlay_presence!()).is_none() =>
                    {
                        handle_transcript_mouse(
                            &mut transcript_selection,
                            &mut transcript,
                            &live_text,
                            last_frame_width,
                            last_transcript_area,
                            last_transcript_offset,
                            last_transcript_total,
                            mouse.column,
                            mouse.row,
                            false,
                        );
                        redraw.mark_dirty();
                    }
                    MouseEventKind::Drag(MouseButton::Left)
                        if transcript_selection.dragging
                            && last_transcript_area.width > 0
                            && last_transcript_area.height > 0
                            && last_transcript_total > 0 =>
                    {
                        handle_transcript_drag(
                            &mut transcript_selection,
                            &mut transcript,
                            &live_text,
                            last_frame_width,
                            last_transcript_area,
                            &mut last_transcript_offset,
                            last_transcript_total,
                            &mut scroll,
                            mouse.column,
                            mouse.row,
                        );
                        redraw.mark_dirty();
                    }
                    MouseEventKind::Up(MouseButton::Left) if transcript_selection.dragging => {
                        if transcript_selection.finish_drag() && last_transcript_total > 0 {
                            copy_active_selection(
                                &transcript_selection,
                                &mut transcript,
                                &live_text,
                                last_frame_width,
                                &mut selection_copied_at,
                            );
                        }
                        redraw.mark_dirty();
                    }
                    _ => {}
                },
                Event::Key(key) => {
                    if key.kind == KeyEventKind::Release {
                        continue;
                    }
                    let prev_dirty = redraw.dirty;
                    redraw.mark_dirty();
                    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
                    let alt = key.modifiers.contains(KeyModifiers::ALT);
                    let running = run_started.is_some();
                    if key.code != KeyCode::Esc && !(ctrl && key.code == KeyCode::Char('c')) {
                        quit_armed = None;
                        esc_armed = None;
                    }

                    // Ctrl+D exits only when composer is empty and no modal owns it;
                    // otherwise it deletes forward when in composer.
                    if ctrl && key.code == KeyCode::Char('d') {
                        let any_modal = top_active_overlay(current_overlay_presence!()).is_some();
                        if !any_modal {
                            if let Some(flushed) = paste_burst.flush() {
                                apply_pasted_text(
                                    &flushed,
                                    &mut composer,
                                    &mut large_pastes,
                                    &mut attached_images,
                                    &mut transcript,
                                );
                            }
                            if composer.is_empty() {
                                break;
                            }
                            composer_delete(
                                &mut composer,
                                &mut large_pastes,
                                &mut attached_images,
                                &mut shell_mode,
                            );
                            continue;
                        }
                    }

                    if let Some(top) = top_active_overlay(current_overlay_presence!()) {
                        match top {
                            ActiveOverlay::TrustPrompt => {
                                if let Some(tp) = trust_prompt.as_mut() {
                                    if ctrl && key.code == KeyCode::Char('c') {
                                        trust_prompt = None;
                                        pending_initial_submit = false;
                                        deferred_startup_extra = None;
                                        pending_login_onboarding = false;
                                        continue;
                                    }
                                    if let Some(outcome) = tp.handle_key(key, &paths) {
                                        let target = tp.trust_target.clone();
                                        trust_prompt = None;
                                        match outcome {
                                            onboarding::TrustOutcome::Trusted => {
                                                if let Ok((next_cfg, next_layers)) =
                                                    freedas_core::config::load_detailed(
                                                        &paths, &load_opts,
                                                    )
                                                {
                                                    reload_into_with_quota(
                                                        &mut cfg,
                                                        &mut layers,
                                                        &mut runner,
                                                        &paths,
                                                        &db,
                                                        &auth_snapshot,
                                                        &mut quota_status_summary,
                                                        next_cfg,
                                                        next_layers,
                                                    );
                                                    auth_status =
                                                        auth_snapshot.active_status(Some(&cfg));
                                                    signed_in = auth_status.signed_in;
                                                    startup_auth_status = Some(auth_status.clone());
                                                }
                                                freedas_skill::invalidate_discovery_cache();
                                                commands = None;
                                                slash_items = None;
                                                skill_items = None;
                                                slash_arg_cache.invalidate();
                                                help_text = None;
                                                transcript.push(format!(
                                                    "trusted directory: {}",
                                                    target.display()
                                                ));
                                            }
                                            onboarding::TrustOutcome::Untrusted => {
                                                transcript.push(format!(
                                                    "read-only (untrusted) mode saved for {}",
                                                    target.display()
                                                ));
                                            }
                                            onboarding::TrustOutcome::UntrustedSessionOnly => {
                                                transcript.push(
                                                    "read-only (untrusted) mode for this session"
                                                        .into(),
                                                );
                                            }
                                        }
                                    }
                                }
                                continue;
                            }
                            ActiveOverlay::CwdMismatch => {
                                if let Some((mut cm, pending_res)) = cwd_mismatch.take() {
                                    if let Some(action) = cm.handle_key(key) {
                                        let target_session = match &pending_res {
                                            PendingCwdResolution::Resume(s)
                                            | PendingCwdResolution::Fork(s) => s.clone(),
                                        };
                                        let is_fork =
                                            matches!(pending_res, PendingCwdResolution::Fork(_));
                                        match action {
                                            onboarding::CwdMismatchAction::Cancel => {
                                                pending_initial_submit = false;
                                                deferred_startup_extra = None;
                                                if handle_cwd_mismatch_cancel(
                                                    &mut cwd_mismatch_exit_on_cancel,
                                                ) {
                                                    break;
                                                }
                                            }
                                            onboarding::CwdMismatchAction::UseSessionCwd => {
                                                cwd_mismatch_exit_on_cancel = false;
                                                let sess_dir =
                                                    std::path::PathBuf::from(&target_session.cwd);
                                                if sess_dir.is_dir() {
                                                    if let Ok(pid) = db.ensure_project(&sess_dir) {
                                                        project_root = sess_dir;
                                                        paths =
                                                            Paths::resolve(project_root.clone());
                                                        project_id = pid;
                                                        if let Ok((next_cfg, next_layers)) =
                                                            freedas_core::config::load_detailed(
                                                                &paths, &load_opts,
                                                            )
                                                        {
                                                            reload_into_with_quota(
                                                                &mut cfg,
                                                                &mut layers,
                                                                &mut runner,
                                                                &paths,
                                                                &db,
                                                                &auth_snapshot,
                                                                &mut quota_status_summary,
                                                                next_cfg,
                                                                next_layers,
                                                            );
                                                        }
                                                        branch = branch_of(&project_root)
                                                            .unwrap_or_else(|| "no git".into());
                                                        usage = usage_of(
                                                            &db,
                                                            current_session.as_deref(),
                                                        );
                                                        quota_status_summary =
                                                            refresh_quota_status_summary(&db, &cfg);
                                                        freedas_skill::invalidate_discovery_cache();
                                                        commands = None;
                                                        slash_items = None;
                                                        skill_items = None;
                                                        slash_arg_cache.invalidate();
                                                        hyperlinks::invalidate_file_cache();
                                                        help_text = None;
                                                        file_items.clear();
                                                        file_index_rx = None;
                                                        file_index_started = false;
                                                    }
                                                } else {
                                                    transcript.push_error(format!(
                                                        "session directory no longer exists: {}",
                                                        sess_dir.display()
                                                    ));
                                                }
                                                let next_id = if is_fork {
                                                    match db.fork_session(
                                                        &project_id,
                                                        &target_session.id,
                                                        None,
                                                    ) {
                                                        Ok(fid) => Some(fid),
                                                        Err(e) => {
                                                            last_error =
                                                                Some(format!("fork failed: {e}"));
                                                            transcript.push_error(format!(
                                                                "fork failed: {e}"
                                                            ));
                                                            None
                                                        }
                                                    }
                                                } else {
                                                    Some(target_session.id.clone())
                                                };
                                                if let Some(id) = next_id {
                                                    let label = activate_session_state(
                                                        session_ctx!(),
                                                        &id,
                                                        SessionRestore::INTERACTIVE,
                                                    );
                                                    transcript.push(if is_fork {
                                                        format!("forked -> {label}")
                                                    } else {
                                                        format!("session -> {label}")
                                                    });
                                                }
                                            }
                                            onboarding::CwdMismatchAction::UpdateToCurrentCwd => {
                                                cwd_mismatch_exit_on_cancel = false;
                                                let cur_str =
                                                    project_root.to_string_lossy().to_string();
                                                let next_id = if is_fork {
                                                    match db.fork_session(
                                                        &project_id,
                                                        &target_session.id,
                                                        None,
                                                    ) {
                                                        Ok(fid) => {
                                                            let _ =
                                                                db.set_session_cwd(&fid, &cur_str);
                                                            Some(fid)
                                                        }
                                                        Err(e) => {
                                                            last_error =
                                                                Some(format!("fork failed: {e}"));
                                                            transcript.push_error(format!(
                                                                "fork failed: {e}"
                                                            ));
                                                            None
                                                        }
                                                    }
                                                } else {
                                                    let _ = db.set_session_cwd(
                                                        &target_session.id,
                                                        &cur_str,
                                                    );
                                                    Some(target_session.id.clone())
                                                };
                                                if let Some(id) = next_id {
                                                    let label = activate_session_state(
                                                        session_ctx!(),
                                                        &id,
                                                        SessionRestore::INTERACTIVE,
                                                    );
                                                    transcript.push(if is_fork {
                                                        format!("forked -> {label} (cwd updated)")
                                                    } else {
                                                        format!("session -> {label} (cwd updated)")
                                                    });
                                                }
                                            }
                                        }
                                    } else {
                                        cwd_mismatch = Some((cm, pending_res));
                                    }
                                }
                                continue;
                            }
                            ActiveOverlay::ApprovalModal => {
                                if approval_modal.is_open() {
                                    handle_approval_modal_key(
                                        &mut approval_modal,
                                        key,
                                        &paths,
                                        cancel.as_ref(),
                                        &mut activity,
                                        &mut transcript,
                                    );
                                }
                                continue;
                            }
                            ActiveOverlay::PlanPrompt => {
                                if let Some(pp) = plan_prompt.as_mut() {
                                    let action = pp.handle_key(key);
                                    match action {
                                        view::PlanPromptAction::Pending => {}
                                        view::PlanPromptAction::StayInPlan => {
                                            plan_prompt = None;
                                            transcript.push("staying in Plan mode".into());
                                        }
                                        view::PlanPromptAction::Implement => {
                                            plan_prompt = None;
                                            apply_collab_mode_change(
                                    freedas_session::interactive::CollaborationMode::Default,
                                    &mut collab_mode,
                                    &mut agent,
                                    &mut last_non_plan_agent,
                                );
                                            let impl_prompt =
                                    "Implement the plan above step by step and verify your changes."
                                        .to_string();
                                            last_prompt = Some(impl_prompt.clone());
                                            transcript.push(format!(
                                                "mode -> {} (agent: {agent})",
                                                collab_mode.label()
                                            ));
                                            transcript.push_user(impl_prompt.clone());
                                            run_prompt!(impl_prompt, auto);
                                        }
                                        view::PlanPromptAction::ClearAndImplement => {
                                            let plan_text = pp.plan_text.clone();
                                            plan_prompt = None;
                                            current_session = None;
                                            last_message = None;
                                            context_pct = None;
                                            transcript.clear();
                                            prev_pane_layout = None;
                                            scroll = 0;
                                            tail_mark = 0;
                                            history_pos = None;
                                            history_draft = None;
                                            session_rules.lock().unwrap().clear();
                                            session_goal = None;
                                            disabled_mcps.clear();
                                            show_thinking = false;
                                            thinking_flag.store(false, Ordering::Relaxed);
                                            queue.clear();
                                            steer_queue.lock().unwrap().clear();
                                            large_pastes.clear();
                                            attached_images.clear();
                                            last_error = None;
                                            apply_collab_mode_change(
                                    freedas_session::interactive::CollaborationMode::Default,
                                    &mut collab_mode,
                                    &mut agent,
                                    &mut last_non_plan_agent,
                                );
                                            let impl_prompt =
                                                format!("Implement this plan:\n\n{plan_text}");
                                            last_prompt = Some("Implement this plan".into());
                                            transcript.push(format!(
                                                "new session; mode -> {} (agent: {agent})",
                                                collab_mode.label()
                                            ));
                                            transcript.push_user("Implement this plan".into());
                                            run_prompt!(impl_prompt, auto);
                                        }
                                    }
                                }
                                continue;
                            }
                            ActiveOverlay::LoginPicker => {
                                if let Some(lp) = login_picker.as_mut() {
                                    let was_onboarding = lp.onboarding;
                                    if let Some(action) = lp.handle_key(key) {
                                        login_picker = None;
                                        match action {
                                            onboarding::LoginPickerAction::Cancel => {
                                                if was_onboarding {
                                                    transcript.push(
                                            "skipped sign-in for now (run /login anytime)".into(),
                                        );
                                                }
                                            }
                                            onboarding::LoginPickerAction::Selected {
                                                provider,
                                                method,
                                            } => match plan_login_method_dispatch(&method) {
                                                LoginMethodDispatch::LocalNoAuth => {
                                                    signed_in = refresh_auth_state(
                                                        &paths,
                                                        &cfg,
                                                        &db,
                                                        &mut auth_snapshot,
                                                        &mut auth_status,
                                                        &mut runner,
                                                        &mut slash_arg_cache,
                                                    );
                                                    startup_auth_status = None;
                                                    transcript.push(format!(
                                                "{provider} uses local endpoint ({}) - no API key needed",
                                                method.label
                                            ));
                                                }
                                                LoginMethodDispatch::StoreEnv {
                                                    stored_id,
                                                    env_var,
                                                    value,
                                                } => {
                                                    match freedas_provider::credentials::store(
                                                        &paths.data_dir,
                                                        &stored_id,
                                                        &value,
                                                    ) {
                                                        Ok(()) => {
                                                            signed_in = refresh_auth_state(
                                                                &paths,
                                                                &cfg,
                                                                &db,
                                                                &mut auth_snapshot,
                                                                &mut auth_status,
                                                                &mut runner,
                                                                &mut slash_arg_cache,
                                                            );
                                                            startup_auth_status = None;
                                                            transcript.push(format!(
                                                        "stored credential for {provider} from {env_var}"
                                                    ));
                                                        }
                                                        Err(e) => {
                                                            last_error =
                                                                Some(format!("login failed: {e}"));
                                                            transcript.push_error(format!(
                                                                "login failed: {e}"
                                                            ));
                                                        }
                                                    }
                                                }
                                                LoginMethodDispatch::PromptApiKey { stored_id } => {
                                                    composer.clear();
                                                    paste_burst.reset();
                                                    large_pastes.clear();
                                                    attached_images.clear();
                                                    shell_mode = false;
                                                    history_pos = None;
                                                    pending_login = Some(stored_id);
                                                    transcript.push(format!(
                                                "paste the {provider} API key and press Enter (Esc cancels)"
                                            ));
                                                }
                                                LoginMethodDispatch::StartOAuth { login_id } => {
                                                    composer.clear();
                                                    paste_burst.reset();
                                                    large_pastes.clear();
                                                    attached_images.clear();
                                                    shell_mode = false;
                                                    history_pos = None;
                                                    start_login!(login_id);
                                                }
                                            },
                                        }
                                    }
                                }
                                continue;
                            }
                            ActiveOverlay::Backtrack => {
                                if let Some(bt) = backtrack.as_mut() {
                                    if ctrl && key.code == KeyCode::Char('c') {
                                        backtrack = None;
                                        quit_armed = None;
                                        continue;
                                    }
                                    let choice = bt.handle_key(key);
                                    match choice {
                                        BtChoice::None => {}
                                        BtChoice::Cancel => backtrack = None,
                                        BtChoice::Recall | BtChoice::UndoAndRecall => {
                                            let entry = bt.current().clone();
                                            backtrack = None;
                                            history_pos = None;
                                            composer.set(entry.prompt.clone());
                                            shell_mode = composer.text().starts_with('!');
                                            if entry.images > 0 {
                                                transcript.push(format!(
                                        "note: {} image attachment(s) from that turn are not re-attached",
                                        entry.images
                                    ));
                                            }
                                            if matches!(choice, BtChoice::UndoAndRecall)
                                                && let (Some(sid), Some(mid)) = (
                                                    &current_session,
                                                    entry
                                                        .message_id
                                                        .as_ref()
                                                        .or(last_message.as_ref()),
                                                )
                                            {
                                                let sid2 = sid.clone();
                                                let mid2 = mid.clone();
                                                let root2 = project_root.clone();
                                                let runner2 = ensure_runner(
                                                    &mut runner,
                                                    &db,
                                                    &paths,
                                                    &cfg,
                                                    &auth_snapshot,
                                                );
                                                let (tx, rx) = mpsc::channel();
                                                let handle = std::thread::spawn(move || {
                                                    let rt2 = match shared_runtime() {
                                                        Ok(rt2) => rt2,
                                                        Err(e) => {
                                                            let _ = tx.send(BgDone::Undo(Err(
                                                                format!(
                                                                    "cannot start runtime: {e}"
                                                                ),
                                                            )));
                                                            return;
                                                        }
                                                    };
                                                    let result = rt2
                                                        .block_on(
                                                            runner2.undo(&root2, &sid2, &mid2),
                                                        )
                                                        .map_err(|e| e.to_string());
                                                    let _ = tx.send(BgDone::Undo(result));
                                                });
                                                spawn_bg!("undo", rx, handle);
                                                transcript
                                                    .push("undoing to selected turn...".into());
                                            }
                                        }
                                    }
                                }
                                continue;
                            }
                            ActiveOverlay::SessionsPicker => {
                                if let Some(sp) = sessions_picker.as_mut() {
                                    match sp.handle_key(key, &db) {
                                        sessions_picker::SessionsPickerOutcome::Pending => {}
                                        sessions_picker::SessionsPickerOutcome::Close => {
                                            sessions_picker = None;
                                            pending_initial_submit = false;
                                            deferred_startup_extra = None;
                                            quit_armed = None;
                                        }
                                        sessions_picker::SessionsPickerOutcome::Deleted(id) => {
                                            if current_session.as_deref() == Some(id.as_str()) {
                                                clear_session_state(session_ctx!());
                                            } else {
                                                slash_arg_cache.invalidate();
                                            }
                                            transcript.push(format!("deleted {id}"));
                                        }
                                        sessions_picker::SessionsPickerOutcome::Renamed {
                                            id,
                                            title,
                                        } => {
                                            slash_arg_cache.invalidate();
                                            transcript.push(format!("renamed {id} -> {title}"));
                                        }
                                        sessions_picker::SessionsPickerOutcome::Archived {
                                            id,
                                            archived,
                                        } => {
                                            if archived
                                                && current_session.as_deref() == Some(id.as_str())
                                            {
                                                clear_session_state(session_ctx!());
                                            } else {
                                                slash_arg_cache.invalidate();
                                            }
                                            transcript.push(format!(
                                                "{} {id}",
                                                if archived { "archived" } else { "unarchived" }
                                            ));
                                        }
                                        sessions_picker::SessionsPickerOutcome::Resume(sess) => {
                                            sessions_picker = None;
                                            let sess_cwd = std::path::PathBuf::from(&sess.cwd);
                                            if onboarding::cwds_differ(&sess_cwd, &project_root) {
                                                cwd_mismatch_exit_on_cancel = false;
                                                cwd_mismatch = Some((
                                                    onboarding::CwdMismatchState::new(
                                                        &sess.id,
                                                        &sess.title,
                                                        sess_cwd,
                                                        project_root.clone(),
                                                        false,
                                                    ),
                                                    PendingCwdResolution::Resume(sess),
                                                ));
                                            } else {
                                                let label = activate_session_state(
                                                    session_ctx!(),
                                                    &sess.id,
                                                    SessionRestore::INTERACTIVE,
                                                );
                                                transcript.push(format!("session -> {label}"));
                                            }
                                        }
                                        sessions_picker::SessionsPickerOutcome::Fork(sess) => {
                                            sessions_picker = None;
                                            let sess_cwd = std::path::PathBuf::from(&sess.cwd);
                                            if onboarding::cwds_differ(&sess_cwd, &project_root) {
                                                cwd_mismatch_exit_on_cancel = false;
                                                cwd_mismatch = Some((
                                                    onboarding::CwdMismatchState::new(
                                                        &sess.id,
                                                        &sess.title,
                                                        sess_cwd,
                                                        project_root.clone(),
                                                        true,
                                                    ),
                                                    PendingCwdResolution::Fork(sess),
                                                ));
                                            } else {
                                                match db.fork_session(&project_id, &sess.id, None) {
                                                    Ok(new_id) => {
                                                        let label = activate_session_state(
                                                            session_ctx!(),
                                                            &new_id,
                                                            SessionRestore::INTERACTIVE,
                                                        );
                                                        transcript
                                                            .push(format!("forked -> {label}"));
                                                    }
                                                    Err(e) => {
                                                        last_error =
                                                            Some(format!("fork failed: {e}"));
                                                        transcript.push_error(format!(
                                                            "fork failed: {e}"
                                                        ));
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                continue;
                            }
                            ActiveOverlay::Settings => {
                                if settings.is_some() {
                                    if ctrl && key.code == KeyCode::Char('c') {
                                        settings = None;
                                        quit_armed = None;
                                        continue;
                                    }
                                    macro_rules! apply_and_refresh {
                                        ($panel:expr, $path:expr, $value:expr) => {{
                                            if apply_setting(
                                                &mut cfg,
                                                &mut layers,
                                                &mut runner,
                                                &auth_snapshot,
                                                $panel,
                                                &paths,
                                                &load_opts,
                                                &db,
                                                &mut quota_status_summary,
                                                $path,
                                                $value,
                                            ) {
                                                auth_status =
                                                    auth_snapshot.active_status(Some(&cfg));
                                                signed_in = auth_status.signed_in;
                                                if let Some(theme) = cfg.theme.as_deref() {
                                                    let _ = style::set_theme(theme);
                                                }
                                                vim_mode = cfg.vim_mode;
                                                if !vim_mode {
                                                    vim_normal = false;
                                                    vim_pending_d = false;
                                                }
                                                freedas_skill::invalidate_discovery_cache();
                                                commands = None;
                                                slash_items = None;
                                                skill_items = None;
                                                slash_arg_cache.invalidate();
                                                help_text = None;
                                            }
                                        }};
                                    }

                                    // Esc leaves search/edit first; from the list it closes.
                                    let back = settings.as_ref().is_some_and(|panel| {
                                        panel.editing.is_some() || panel.searching
                                    });
                                    if key.code == KeyCode::Esc && !back {
                                        settings = None;
                                        continue;
                                    }
                                    let panel = settings.as_mut().expect("checked above");
                                    if let Some((path, buffer)) = panel.editing.clone() {
                                        let has_allowed =
                                            config_panel::allowed_values(&path).is_some();
                                        match key.code {
                                            KeyCode::Esc => panel.cancel_edit(),
                                            KeyCode::Tab | KeyCode::Char(' ')
                                                if has_allowed && !ctrl && !alt =>
                                            {
                                                if let Some(next) =
                                                    config_panel::cycle_allowed_value(
                                                        &path, &buffer, false,
                                                    )
                                                {
                                                    panel.set_edit_text(next);
                                                }
                                            }
                                            KeyCode::BackTab if has_allowed => {
                                                if let Some(prev) =
                                                    config_panel::cycle_allowed_value(
                                                        &path, &buffer, true,
                                                    )
                                                {
                                                    panel.set_edit_text(prev);
                                                }
                                            }
                                            KeyCode::Left if alt || ctrl => panel.edit_word_left(),
                                            KeyCode::Right if alt || ctrl => {
                                                panel.edit_word_right()
                                            }
                                            KeyCode::Char('b') if alt => panel.edit_word_left(),
                                            KeyCode::Char('f') if alt => panel.edit_word_right(),
                                            KeyCode::Left => panel.edit_left(),
                                            KeyCode::Char('b') if ctrl && !alt => panel.edit_left(),
                                            KeyCode::Right => panel.edit_right(),
                                            KeyCode::Char('f') if ctrl && !alt => {
                                                panel.edit_right()
                                            }
                                            KeyCode::Home => panel.edit_home(),
                                            KeyCode::Char('a') if ctrl => panel.edit_home(),
                                            KeyCode::End => panel.edit_end(),
                                            KeyCode::Char('e') if ctrl => panel.edit_end(),
                                            KeyCode::Backspace if alt => panel.edit_delete_word(),
                                            KeyCode::Char('w') if ctrl => panel.edit_delete_word(),
                                            KeyCode::Char('u') if ctrl => {
                                                panel.edit_clear_to_start()
                                            }
                                            KeyCode::Char('k') if ctrl => panel.edit_kill_to_end(),
                                            KeyCode::Char('h') if ctrl && !alt => {
                                                panel.edit_backspace()
                                            }
                                            KeyCode::Char('d') if ctrl && !alt => {
                                                panel.edit_delete()
                                            }
                                            KeyCode::Backspace => panel.edit_backspace(),
                                            KeyCode::Delete => panel.edit_delete(),
                                            KeyCode::Enter => {
                                                let row = panel
                                                    .rows
                                                    .iter()
                                                    .find(|r| r.path == path)
                                                    .cloned();
                                                let Some(row) = row else {
                                                    panel.cancel_edit();
                                                    continue;
                                                };
                                                let value = match config_panel::parse_edit_value(
                                                    &row, &buffer,
                                                ) {
                                                    Ok(v) => v,
                                                    Err(msg) => {
                                                        panel.notice = Some((msg, Instant::now()));
                                                        continue;
                                                    }
                                                };
                                                apply_and_refresh!(panel, &path, value);
                                            }
                                            KeyCode::Char(c) if !ctrl && !alt => {
                                                panel.edit_insert(c)
                                            }
                                            _ => {}
                                        }
                                        continue;
                                    }
                                    let mut dispatch_after_search = false;
                                    if panel.searching {
                                        match (key.code, ctrl) {
                                            (KeyCode::Esc, _) => {
                                                panel.searching = false;
                                                panel.query.clear();
                                                panel.selected = 0;
                                            }
                                            (
                                                KeyCode::Enter | KeyCode::Tab | KeyCode::BackTab,
                                                false,
                                            ) => {
                                                panel.searching = false;
                                                dispatch_after_search = true;
                                            }
                                            (KeyCode::Up, false) | (KeyCode::Char('p'), true)
                                                if !alt =>
                                            {
                                                panel.move_by(-1)
                                            }
                                            (KeyCode::Down, false) | (KeyCode::Char('n'), true)
                                                if !alt =>
                                            {
                                                panel.move_by(1)
                                            }
                                            _ if view::edit_overlay_search_query(
                                                &mut panel.query,
                                                key,
                                            ) =>
                                            {
                                                panel.selected = 0;
                                            }
                                            _ => {}
                                        }
                                        if !dispatch_after_search {
                                            continue;
                                        }
                                    }
                                    match (key.code, ctrl) {
                                        (KeyCode::Char('/'), false) => {
                                            panel.query.clear();
                                            panel.selected = 0;
                                            panel.searching = true;
                                        }
                                        (KeyCode::Up, false) | (KeyCode::Char('p'), true)
                                            if !alt =>
                                        {
                                            panel.move_by(-1)
                                        }
                                        (KeyCode::Down, false) | (KeyCode::Char('n'), true)
                                            if !alt =>
                                        {
                                            panel.move_by(1)
                                        }
                                        (KeyCode::PageUp, false) => panel.move_by(-8),
                                        (KeyCode::PageDown, false) => panel.move_by(8),
                                        (KeyCode::Home, _) => panel.select(0),
                                        (KeyCode::End, _) => panel.select(usize::MAX),
                                        (KeyCode::Left | KeyCode::BackTab, _) => {
                                            if let Some(row) = panel.selected_row()
                                                && let Some(prev) =
                                                    config_panel::cycle_allowed_value(
                                                        &row.path,
                                                        &config_panel::edit_text(&row),
                                                        true,
                                                    )
                                            {
                                                apply_and_refresh!(
                                                    panel,
                                                    &row.path,
                                                    serde_json::json!(prev)
                                                );
                                            }
                                        }
                                        (KeyCode::Right | KeyCode::Tab | KeyCode::Char(' '), _) => {
                                            if let Some(row) = panel.selected_row() {
                                                if key.code == KeyCode::Char(' ')
                                                    && row.kind == config_panel::Kind::Bool
                                                {
                                                    let value = serde_json::Value::Bool(
                                                        !row.value.as_bool().unwrap_or(false),
                                                    );
                                                    apply_and_refresh!(panel, &row.path, value);
                                                } else if let Some(next) =
                                                    config_panel::cycle_allowed_value(
                                                        &row.path,
                                                        &config_panel::edit_text(&row),
                                                        false,
                                                    )
                                                {
                                                    apply_and_refresh!(
                                                        panel,
                                                        &row.path,
                                                        serde_json::json!(next)
                                                    );
                                                }
                                            }
                                        }
                                        (KeyCode::Enter, _) => {
                                            let Some(row) = panel.selected_row() else {
                                                continue;
                                            };
                                            match row.kind {
                                                config_panel::Kind::ReadOnly => {
                                                    panel.notice = Some((
                                                        "edit rules in freedas.jsonc".to_string(),
                                                        Instant::now(),
                                                    ));
                                                }
                                                config_panel::Kind::Bool => {
                                                    let value = serde_json::Value::Bool(
                                                        !row.value.as_bool().unwrap_or(false),
                                                    );
                                                    apply_and_refresh!(panel, &row.path, value);
                                                }
                                                _ => {
                                                    panel.begin_edit();
                                                }
                                            }
                                        }
                                        _ => {}
                                    }
                                }
                                continue;
                            }
                            ActiveOverlay::Help => {
                                if help_open
                                    && handle_pager_overlay_key(
                                        &mut help_open,
                                        &mut help_scroll,
                                        key,
                                        5,
                                    )
                                {
                                    quit_armed = None;
                                }
                                continue;
                            }
                            ActiveOverlay::DiffView => {
                                if let Some(state) = diff_view.as_mut() {
                                    match state.handle_key_action(key) {
                                        view::DiffKeyAction::Keep => {}
                                        view::DiffKeyAction::Close => {
                                            diff_view = None;
                                            quit_armed = None;
                                        }
                                        view::DiffKeyAction::Copy(text) => {
                                            let sanitized = freedas_core::redact::redact(&text);
                                            state.notice =
                                                Some(match copy_to_clipboard(&sanitized) {
                                                    Ok(()) => format!(
                                                        "copied {} diff line(s)",
                                                        state.lines.len()
                                                    ),
                                                    Err(e) => format!("copy failed: {e}"),
                                                });
                                        }
                                    }
                                }
                                continue;
                            }
                            ActiveOverlay::TranscriptFind => {
                                if let Some((query, selected)) = transcript_find.clone() {
                                    if ctrl && key.code == KeyCode::Char('c') {
                                        transcript_find = None;
                                        quit_armed = None;
                                        continue;
                                    }
                                    let mut query = query;
                                    let mut selected = selected;
                                    let mut keep = true;
                                    let hits =
                                        transcript.find_display_hits(&query, last_frame_width);
                                    let jump_scroll =
                                        |total_lines: usize,
                                         sel: usize,
                                         h: &[(usize, String)]|
                                         -> Option<u16> {
                                            let (line_idx, _) = h.get(sel)?;
                                            let bottom_dist =
                                                total_lines.saturating_sub(*line_idx + 1);
                                            let centered =
                                                bottom_dist.saturating_sub(last_pane_height / 2);
                                            Some(centered.min(u16::MAX as usize) as u16)
                                        };
                                    let sync_find_scroll =
                            |tr: &mut Transcript,
                             target_sel: usize,
                             h: &[(usize, String)],
                             cur_scroll: &mut u16| {
                                let total = tr.display_segments("", last_frame_width)[0].len();
                                if let Some(s) = jump_scroll(total, target_sel, h) {
                                    *cur_scroll = s;
                                }
                            };
                                    match key.code {
                                        KeyCode::Esc => keep = false,
                                        KeyCode::Enter => {
                                            sync_find_scroll(
                                                &mut transcript,
                                                selected,
                                                &hits,
                                                &mut scroll,
                                            );
                                            keep = false;
                                        }
                                        KeyCode::Up | KeyCode::Char('p')
                                            if key.code == KeyCode::Up || ctrl || alt =>
                                        {
                                            selected = selected.saturating_sub(1);
                                            sync_find_scroll(
                                                &mut transcript,
                                                selected,
                                                &hits,
                                                &mut scroll,
                                            );
                                        }
                                        KeyCode::Down | KeyCode::Char('n')
                                            if key.code == KeyCode::Down || ctrl || alt =>
                                        {
                                            selected =
                                                (selected + 1).min(hits.len().saturating_sub(1));
                                            sync_find_scroll(
                                                &mut transcript,
                                                selected,
                                                &hits,
                                                &mut scroll,
                                            );
                                        }
                                        _ if view::edit_overlay_search_query(&mut query, key) => {
                                            selected = 0;
                                            let next_hits = transcript
                                                .find_display_hits(&query, last_frame_width);
                                            sync_find_scroll(
                                                &mut transcript,
                                                0,
                                                &next_hits,
                                                &mut scroll,
                                            );
                                        }
                                        _ => {}
                                    }
                                    if keep {
                                        transcript_find = Some((query, selected));
                                    } else {
                                        transcript_find = None;
                                    }
                                }
                                continue;
                            }
                            ActiveOverlay::Shortcuts => {
                                if shortcuts_open
                                    && handle_pager_overlay_key(
                                        &mut shortcuts_open,
                                        &mut shortcuts_scroll,
                                        key,
                                        3,
                                    )
                                {
                                    quit_armed = None;
                                }
                                continue;
                            }
                            ActiveOverlay::Search => {
                                if let Some(s) = search.as_mut() {
                                    if ctrl && key.code == KeyCode::Char('c') {
                                        search = None;
                                        quit_armed = None;
                                        continue;
                                    }
                                    let mut close = false;
                                    match key.code {
                                        KeyCode::Esc => close = true,
                                        KeyCode::Enter => {
                                            if let Some(m) = s.matches.get(s.selected) {
                                                composer.set(m.clone());
                                                prune_composer_draft(
                                                    &composer,
                                                    &mut large_pastes,
                                                    &mut attached_images,
                                                    &mut shell_mode,
                                                );
                                            }
                                            close = true;
                                        }
                                        KeyCode::Up | KeyCode::Char('p')
                                            if (key.code == KeyCode::Up || ctrl) && !alt =>
                                        {
                                            s.selected = s.selected.saturating_sub(1);
                                        }
                                        KeyCode::Down | KeyCode::Char('n')
                                            if (key.code == KeyCode::Down || ctrl) && !alt =>
                                        {
                                            s.selected = (s.selected + 1)
                                                .min(s.matches.len().saturating_sub(1));
                                        }
                                        KeyCode::Char('r') if ctrl && !alt => {
                                            s.selected = (s.selected + 1)
                                                .min(s.matches.len().saturating_sub(1));
                                        }
                                        KeyCode::Char('s') if ctrl && !alt => {
                                            s.selected = s.selected.saturating_sub(1);
                                        }
                                        KeyCode::Char('u') if ctrl && !alt => {
                                            s.clear_query(&history);
                                        }
                                        KeyCode::Char('w') if ctrl && !alt => {
                                            s.pop_word(&history);
                                        }
                                        KeyCode::Backspace if alt => {
                                            s.pop_word(&history);
                                        }
                                        KeyCode::Backspace | KeyCode::Char('h')
                                            if (key.code == KeyCode::Backspace || ctrl) && !alt =>
                                        {
                                            s.pop_char(&history);
                                        }
                                        KeyCode::Char(c) if !ctrl && !alt => {
                                            let mut buf = [0u8; 4];
                                            s.push_str(c.encode_utf8(&mut buf), &history);
                                        }
                                        _ => {}
                                    }
                                    if close {
                                        search = None;
                                    }
                                }
                                continue;
                            }
                            ActiveOverlay::TranscriptOverlay => {
                                if transcript_overlay.open {
                                    if ctrl && key.code == KeyCode::Char('c') {
                                        transcript_overlay.close();
                                        quit_armed = None;
                                        continue;
                                    }
                                    let live_snapshot = live_text.lock().unwrap().clone();
                                    let overlay_width = last_frame_width.saturating_sub(2).max(1);
                                    let segments =
                                        transcript.display_segments(&live_snapshot, overlay_width);
                                    transcript_overlay.handle_key(key, &segments);
                                }
                                continue;
                            }
                            ActiveOverlay::Picker => {
                                // Ctrl+L/O/M pickers: type to filter, Enter selects.
                                if let Some(active) = picker.as_mut() {
                                    if ctrl && key.code == KeyCode::Char('c') {
                                        picker = None;
                                        quit_armed = None;
                                        continue;
                                    }
                                    let mut close = false;
                                    match key.code {
                                        KeyCode::Esc => {
                                            if matches!(
                                                active.kind,
                                                popup::Kind::ReviewBranch
                                                    | popup::Kind::ReviewCommit
                                                    | popup::Kind::ReviewCustom
                                            ) {
                                                *active = open_review_picker(
                                                    popup::Kind::Review,
                                                    &project_root,
                                                );
                                            } else {
                                                close = true;
                                            }
                                        }
                                        KeyCode::Tab | KeyCode::BackTab => {
                                            // Only the Models picker uses Tab: it cycles
                                            // the selected model's reasoning level.
                                            models_picker_tab(active, key);
                                        }
                                        KeyCode::Enter => {
                                            if matches!(
                                                active.kind,
                                                popup::Kind::Review
                                                    | popup::Kind::ReviewBranch
                                                    | popup::Kind::ReviewCommit
                                                    | popup::Kind::ReviewCustom
                                            ) {
                                                match review_picker_enter_outcome(active) {
                                                    ReviewPickerEnter::OpenSubmenu(next_kind) => {
                                                        *active = open_review_picker(
                                                            next_kind,
                                                            &project_root,
                                                        );
                                                    }
                                                    ReviewPickerEnter::StartReview {
                                                        target,
                                                        custom_instructions,
                                                        label,
                                                    } => {
                                                        start_review!(
                                                            target,
                                                            custom_instructions,
                                                            label
                                                        );
                                                        close = true;
                                                    }
                                                    ReviewPickerEnter::StayOpen => {}
                                                }
                                            } else {
                                                let chosen = active.chosen().map(|row| {
                                                    (
                                                        active.kind,
                                                        row.value.clone(),
                                                        active
                                                            .variant_label()
                                                            .map(|s| s.to_string()),
                                                    )
                                                });
                                                match chosen {
                                                    Some((
                                                        popup::Kind::Models,
                                                        id,
                                                        picked_variant,
                                                    )) => {
                                                        if let Some(prev) = model.as_deref()
                                                            && !seen_custom_models
                                                                .iter()
                                                                .any(|m| m == prev)
                                                        {
                                                            seen_custom_models
                                                                .push(prev.to_string());
                                                        }
                                                        if !seen_custom_models.contains(&id) {
                                                            seen_custom_models.push(id.clone());
                                                        }
                                                        let mut failed = false;
                                                        match save_setting_with(
                                                            &paths,
                                                            &load_opts,
                                                            "model",
                                                            serde_json::json!(id),
                                                        ) {
                                                            Ok((next, next_layers)) => {
                                                                reload_into_with_quota(
                                                                    &mut cfg,
                                                                    &mut layers,
                                                                    &mut runner,
                                                                    &paths,
                                                                    &db,
                                                                    &auth_snapshot,
                                                                    &mut quota_status_summary,
                                                                    next,
                                                                    next_layers,
                                                                );
                                                                model = Some(id.clone());
                                                            }
                                                            Err(e) => {
                                                                transcript.push(format!(
                                                                    "model not saved: {e}"
                                                                ));
                                                                failed = true;
                                                            }
                                                        }
                                                        if !failed {
                                                            if let Some(v) = picked_variant.clone()
                                                            {
                                                                match save_setting_with(
                                                                    &paths,
                                                                    &load_opts,
                                                                    "variant",
                                                                    serde_json::json!(v),
                                                                ) {
                                                                    Ok((next, next_layers)) => {
                                                                        reload_into_with_quota(
                                                                &mut cfg,
                                                                &mut layers,
                                                                &mut runner,
                                                                &paths,
                                                                &db,
                                                                &auth_snapshot,
                                                                &mut quota_status_summary,
                                                                next,
                                                                next_layers,
                                                            );
                                                                        variant = Some(v);
                                                                    }
                                                                    Err(e) => {
                                                                        transcript.push(format!(
                                                                            "variant not saved: {e}"
                                                                        ));
                                                                        failed = true;
                                                                    }
                                                                }
                                                            } else {
                                                                match save_setting_with(
                                                        &paths,
                                                        &load_opts,
                                                        "variant",
                                                        serde_json::Value::Null,
                                                    ) {
                                                        Ok((next, next_layers)) => {
                                                            reload_into_with_quota(
                                                                &mut cfg,
                                                                &mut layers,
                                                                &mut runner,
                                                                &paths,
                                                                &db,
                                                                &auth_snapshot,
                                                                &mut quota_status_summary,
                                                                next,
                                                                next_layers,
                                                            );
                                                            variant = None;
                                                        }
                                                        Err(e) => transcript.push(format!(
                                                            "variant not cleared: {e}"
                                                        )),
                                                    }
                                                            }
                                                        }
                                                        if !failed {
                                                            sync_active_session_model(
                                                                &db,
                                                                current_session.as_deref(),
                                                                model.as_deref(),
                                                                variant.as_deref(),
                                                            );
                                                            slash_arg_cache.invalidate();
                                                            let suffix = picked_variant
                                                                .map(|v| format!(" ({v})"))
                                                                .unwrap_or_default();
                                                            transcript.push(format!(
                                                                "model -> {id}{suffix}"
                                                            ));
                                                        }
                                                    }
                                                    Some((popup::Kind::Agents, id, _)) => {
                                                        apply_agent_change(
                                                            id.clone(),
                                                            &mut collab_mode,
                                                            &mut agent,
                                                            &mut last_non_plan_agent,
                                                        );
                                                        let detail = primary_agents(
                                                            &project_root,
                                                            cfg.trust_project_code,
                                                        )
                                                        .into_iter()
                                                        .find(|a| a.id == agent)
                                                        .map(|a| {
                                                            format_agent_summary(
                                                                &a,
                                                                model
                                                                    .as_deref()
                                                                    .or(cfg.model.as_deref()),
                                                            )
                                                        })
                                                        .unwrap_or_else(|| {
                                                            format!("mode={}", collab_mode.label())
                                                        });
                                                        transcript.push(format!(
                                                            "agent -> {agent} (mode={} | {detail})",
                                                            collab_mode.label()
                                                        ));
                                                    }
                                                    Some((popup::Kind::Mcp, name, _)) => {
                                                        toggle_mcp(&mut disabled_mcps, &name);
                                                        let on_off = if disabled_mcps
                                                            .iter()
                                                            .any(|d| d == &name)
                                                        {
                                                            "off"
                                                        } else {
                                                            "on"
                                                        };
                                                        transcript
                                                            .push(format!("mcp {name}: {on_off}"));
                                                    }
                                                    Some((popup::Kind::Permissions, mode, _)) => {
                                                        if let Some(next_mode) =
                                                            PermissionMode::parse(&mode)
                                                        {
                                                            apply_permission_mode_change(
                                                                next_mode,
                                                                &paths,
                                                                &load_opts,
                                                                &db,
                                                                &auth_snapshot,
                                                                &mut cfg,
                                                                &mut layers,
                                                                &mut runner,
                                                                &mut auto,
                                                                &mut manual,
                                                                &mut transcript,
                                                            );
                                                            quota_status_summary =
                                                                refresh_quota_status_summary(
                                                                    &db, &cfg,
                                                                );
                                                        }
                                                    }
                                                    Some((_, _, _)) | None => {}
                                                }
                                                close = true;
                                            }
                                        }
                                        _ if active.handle_key(key, variant.as_deref()) => {}
                                        _ => {}
                                    }
                                    if close {
                                        picker = None;
                                        slash_arg_cache.invalidate();
                                    }
                                }
                                continue;
                            }
                        }
                    }

                    if ctrl && key.code == KeyCode::Char('c') {
                        if !running {
                            let mut cancelled_shell = false;
                            for job in &bg_jobs {
                                if job.tag == "shell"
                                    && let Some(token) = &job.cancel
                                    && !token.is_cancelled()
                                {
                                    token.cancel();
                                    cancelled_shell = true;
                                }
                            }
                            if cancelled_shell {
                                quit_armed = None;
                                transcript.push("cancelling command...".into());
                                continue;
                            }
                        }
                        match handle_ctrl_c_main(
                            running,
                            &cancel,
                            &review_cancel,
                            &mut activity,
                            &mut composer,
                            &mut paste_burst,
                            &mut large_pastes,
                            &mut attached_images,
                            &mut shell_mode,
                            &mut quit_armed,
                            ARMED,
                            &mut transcript,
                        ) {
                            CtrlCAction::Quit => break,
                            _ => continue,
                        }
                    }

                    if ctrl && key.code == KeyCode::Char('t') {
                        transcript_overlay.open();
                        continue;
                    }
                    if (ctrl && key.code == KeyCode::Char('r'))
                        || (ctrl && key.code == KeyCode::Char('s'))
                    {
                        ensure_prompt_history_loaded(
                            &db,
                            &project_id,
                            &mut history,
                            &mut history_loaded,
                        );
                        search = Some(HistorySearchState::new(&history));
                        continue;
                    }
                    if ctrl && key.code == KeyCode::Char('f') {
                        transcript_find = Some((String::new(), 0));
                        continue;
                    }
                    if selection::is_copy_key(key) && transcript_selection.is_active() {
                        copy_active_selection(
                            &transcript_selection,
                            &mut transcript,
                            &live_text,
                            last_frame_width,
                            &mut selection_copied_at,
                        );
                        continue;
                    }
                    if key.code == KeyCode::Char('r') && alt {
                        let raw = term_guard.toggle_raw();
                        transcript.push(if raw {
                            "raw mode on (mouse capture off - select text with terminal; Alt+R to restore)"
                        } else {
                            "raw mode off (mouse capture restored)"
                        }.to_string());
                        continue;
                    }

                    // Drain expired paste bursts before checking `?` so pasted `?`
                    // or post-burst `?` stays text instead of opening shortcuts.
                    if let Some(flushed) = paste_burst.tick(Instant::now()) {
                        apply_pasted_text(
                            &flushed,
                            &mut composer,
                            &mut large_pastes,
                            &mut attached_images,
                            &mut transcript,
                        );
                        shell_mode = composer.text().starts_with('!');
                    }
                    let next_event_ready = key.code == KeyCode::Char('?')
                        && !ctrl
                        && !alt
                        && composer.is_empty()
                        && event::poll(Duration::ZERO).unwrap_or(false);
                    if should_open_shortcuts_on_question(
                        key,
                        &composer,
                        pending_login.as_deref(),
                        pending_login_prompt.is_some(),
                        pending_login_manual.is_some(),
                        &paste_burst,
                        next_event_ready,
                    ) {
                        shortcuts_open = true;
                        shortcuts_scroll = 0;
                        paste_burst.reset();
                        continue;
                    }

                    // Flush any buffered PasteBurst before completion or Enter/submit
                    // so fast-typed `/status\r` never splits across partial matches.
                    let login_or_sync = pending_login.is_some()
                        || pending_login_prompt.is_some()
                        || pending_login_manual.is_some()
                        || pending_sync.is_some();
                    let more_input_follows = key.code == KeyCode::Enter
                        && !ctrl
                        && !alt
                        && !key.modifiers.contains(KeyModifiers::SHIFT)
                        && !login_or_sync
                        && paste_burst.is_active()
                        && event::poll(Duration::from_millis(2)).unwrap_or(false);
                    if flush_burst_for_key(
                        key,
                        vim_mode && vim_normal,
                        login_or_sync,
                        more_input_follows,
                        &mut paste_burst,
                        &mut composer,
                        &mut large_pastes,
                        &mut attached_images,
                        &mut transcript,
                    ) {
                        shell_mode = composer.text().starts_with('!');
                    }

                    // Composer completions: Tab completes, Enter runs top-level/arg
                    // commands (or inserts trailing space when inline args are required),
                    // Esc dismisses and keeps the text, Up/Down move.
                    if pending_login.is_none()
                        && pending_sync.is_none()
                        && !more_input_follows
                        && matches!(
                            {
                                let had_at_token =
                                    popup::at_token(composer.text(), composer.cursor()).is_some();
                                let prev_text = composer.text().to_string();
                                let needs_cmds = completion_visible
                                    && (popup::slash_query(composer.text()).is_some()
                                        || (!shell_mode
                                            && !composer.text().trim_start().starts_with('/')
                                            && popup::dollar_token(
                                                composer.text(),
                                                composer.cursor(),
                                            )
                                            .is_some()));
                                if needs_cmds {
                                    let _ = ensure_commands(
                                        &mut commands,
                                        &project_root,
                                        &paths,
                                        &cfg.skills,
                                        cfg.trust_project_code,
                                    );
                                }
                                let cmds_slice = commands.as_deref().unwrap_or(&[]);
                                let _ = ensure_skill_rows(&mut skill_items, cmds_slice);
                                let skills_slice = skill_items.as_deref().unwrap_or(&[]);
                                let action = handle_completion_key_cached(
                                    key,
                                    &mut composer,
                                    &mut slash_items,
                                    cmds_slice,
                                    |c, a| {
                                        slash_arg_rows_for_query(
                                            c,
                                            a,
                                            &paths,
                                            &project_root,
                                            &cfg,
                                            &db,
                                            &project_id,
                                            Some(&auth_snapshot),
                                            model.as_deref(),
                                            &seen_custom_models,
                                        )
                                    },
                                    &file_items,
                                    skills_slice,
                                    &mut slash_selected,
                                    &mut file_selected,
                                    &mut skill_selected,
                                    &mut slash_arg_navigated,
                                    &mut last_completion_draft,
                                    &mut slash_dismissed,
                                    &mut file_dismissed,
                                    &mut skill_dismissed,
                                    shell_mode,
                                    file_loading_visible,
                                    completion_visible,
                                    &mut popup_rank_cache,
                                    &mut slash_arg_cache,
                                    file_index_rev,
                                );
                                if action == CompletionKeyAction::Consumed
                                    && had_at_token
                                    && matches!(key.code, KeyCode::Tab | KeyCode::Enter)
                                    && composer.text() != prev_text
                                    && let Some(mention) =
                                        extract_at_mentions(composer.text()).last()
                                    && let Some(warn) =
                                        check_at_mention_warning(&project_root, mention)
                                {
                                    transcript.push(warn);
                                }
                                action
                            },
                            CompletionKeyAction::Consumed
                        )
                    {
                        continue;
                    }

                    if vim_mode
                        && vim_normal
                        && !ctrl
                        && pending_login.is_none()
                        && pending_sync.is_none()
                    {
                        match key.code {
                            KeyCode::Enter => {
                                vim_pending_d = false;
                            }
                            KeyCode::Char('i') => {
                                vim_normal = false;
                                vim_pending_d = false;
                                continue;
                            }
                            KeyCode::Char('a') => {
                                composer.right();
                                vim_normal = false;
                                vim_pending_d = false;
                                continue;
                            }
                            KeyCode::Char('I') => {
                                composer.home();
                                vim_normal = false;
                                vim_pending_d = false;
                                continue;
                            }
                            KeyCode::Char('A') => {
                                composer.end();
                                vim_normal = false;
                                vim_pending_d = false;
                                continue;
                            }
                            KeyCode::Char('o') => {
                                composer.end();
                                composer.newline();
                                vim_normal = false;
                                vim_pending_d = false;
                                continue;
                            }
                            KeyCode::Char('h') => {
                                composer.left();
                                vim_pending_d = false;
                                continue;
                            }
                            KeyCode::Char('l') => {
                                composer.right();
                                vim_pending_d = false;
                                continue;
                            }
                            KeyCode::Left | KeyCode::Right => {
                                apply_composer_horizontal_key(&mut composer, key);
                                vim_pending_d = false;
                                continue;
                            }
                            KeyCode::Char('0') => {
                                composer.home();
                                vim_pending_d = false;
                                continue;
                            }
                            KeyCode::Char('$') => {
                                composer.end();
                                vim_pending_d = false;
                                continue;
                            }
                            KeyCode::Char('w') => {
                                if vim_pending_d {
                                    composer.delete_word_forward();
                                    prune_composer_draft(
                                        &composer,
                                        &mut large_pastes,
                                        &mut attached_images,
                                        &mut shell_mode,
                                    );
                                    vim_pending_d = false;
                                } else {
                                    composer.word_forward();
                                }
                                continue;
                            }
                            KeyCode::Char('b') => {
                                composer.word_backward();
                                vim_pending_d = false;
                                continue;
                            }
                            KeyCode::Char('x') => {
                                composer_delete(
                                    &mut composer,
                                    &mut large_pastes,
                                    &mut attached_images,
                                    &mut shell_mode,
                                );
                                vim_pending_d = false;
                                continue;
                            }
                            KeyCode::Char('D') => {
                                composer.kill_to_end();
                                prune_composer_draft(
                                    &composer,
                                    &mut large_pastes,
                                    &mut attached_images,
                                    &mut shell_mode,
                                );
                                vim_pending_d = false;
                                continue;
                            }
                            KeyCode::Char('C') => {
                                composer.kill_to_end();
                                prune_composer_draft(
                                    &composer,
                                    &mut large_pastes,
                                    &mut attached_images,
                                    &mut shell_mode,
                                );
                                vim_normal = false;
                                vim_pending_d = false;
                                continue;
                            }
                            KeyCode::Char('u') => {
                                composer.undo_edit();
                                prune_composer_draft(
                                    &composer,
                                    &mut large_pastes,
                                    &mut attached_images,
                                    &mut shell_mode,
                                );
                                vim_pending_d = false;
                                continue;
                            }
                            KeyCode::Char('d') => {
                                if vim_pending_d {
                                    composer.clear();
                                    paste_burst.reset();
                                    prune_composer_draft(
                                        &composer,
                                        &mut large_pastes,
                                        &mut attached_images,
                                        &mut shell_mode,
                                    );
                                    vim_pending_d = false;
                                } else {
                                    vim_pending_d = true;
                                }
                                continue;
                            }
                            KeyCode::Char('k') if composer.is_empty() => {
                                ensure_prompt_history_loaded(
                                    &db,
                                    &project_id,
                                    &mut history,
                                    &mut history_loaded,
                                );
                                step_prompt_history_up(
                                    &history,
                                    &mut history_pos,
                                    &mut history_draft,
                                    &mut composer,
                                    &mut shell_mode,
                                );
                                vim_pending_d = false;
                                continue;
                            }
                            KeyCode::Char('j') if composer.is_empty() => {
                                step_prompt_history_down(
                                    &history,
                                    &mut history_pos,
                                    &mut history_draft,
                                    &mut composer,
                                    &mut shell_mode,
                                );
                                vim_pending_d = false;
                                continue;
                            }
                            KeyCode::Esc => {
                                vim_pending_d = false;
                            }
                            KeyCode::Char(_) => {
                                vim_pending_d = false;
                                continue;
                            }
                            _ => {
                                vim_pending_d = false;
                            }
                        }
                    }

                    match key.code {
                        KeyCode::Enter => {
                            if is_newline_enter(key) {
                                composer.newline();
                                continue;
                            }
                            if !login_or_sync && paste_burst.on_enter(Instant::now()) {
                                continue;
                            }
                            if let Some((root, entries)) = pending_sync.take() {
                                match freedas_sync::apply_plan(&root, &entries) {
                                    Ok((applied, skipped)) => transcript.push(format!(
                                        "sync: {applied} imported, {skipped} unchanged"
                                    )),
                                    Err(e) => {
                                        last_error = Some(format!("sync failed: {e}"));
                                        transcript.push(format!("sync failed: {e}"));
                                    }
                                }
                                continue;
                            }
                            if let Some((prompt, reply)) = pending_login_prompt.take() {
                                let answer = composer.take_trimmed();
                                let result = if answer.is_empty() && !prompt.allow_empty {
                                    Err("login cancelled".to_string())
                                } else {
                                    Ok(answer)
                                };
                                let _ = reply.send(result);
                                continue;
                            }
                            if let Some(reply) = pending_login_manual.take() {
                                let answer = composer.take_trimmed();
                                let result = if answer.is_empty() {
                                    Err("login cancelled".to_string())
                                } else {
                                    Ok(answer)
                                };
                                let _ = reply.send(result);
                                continue;
                            }
                            if let Some(provider) = pending_login.clone() {
                                if login_rx.is_none() {
                                    // Direct masked API-key paste path (`LoginMethodKind::ApiKey`
                                    // and providers outside the OAuth login table).
                                    let key = composer.take_trimmed();
                                    paste_burst.reset();
                                    large_pastes.clear();
                                    attached_images.clear();
                                    shell_mode = false;
                                    history_pos = None;
                                    if !key.is_empty() {
                                        match freedas_provider::credentials::save_api_key(
                                            &paths.data_dir,
                                            &provider,
                                            &key,
                                        ) {
                                            Ok(outcome) => {
                                                signed_in = refresh_auth_state(
                                                    &paths,
                                                    &cfg,
                                                    &db,
                                                    &mut auth_snapshot,
                                                    &mut auth_status,
                                                    &mut runner,
                                                    &mut slash_arg_cache,
                                                );
                                                startup_auth_status = None;
                                                transcript.push(format!(
                                                    "stored credential for {} ({})",
                                                    outcome.provider, outcome.masked_preview
                                                ));
                                            }
                                            Err(e) => {
                                                last_error = Some(format!("login failed: {e}"));
                                                transcript.push_error(format!("login failed: {e}"));
                                            }
                                        }
                                    } else {
                                        if !signed_in {
                                            pending_initial_submit = false;
                                            deferred_startup_extra = None;
                                        }
                                        transcript.push("login cancelled".into());
                                    }
                                    pending_login = None;
                                } else {
                                    transcript.push("login in progress…".into());
                                }
                                continue;
                            }
                            if let Some(flushed) = paste_burst.flush() {
                                apply_pasted_text(
                                    &flushed,
                                    &mut composer,
                                    &mut large_pastes,
                                    &mut attached_images,
                                    &mut transcript,
                                );
                            }
                            if running {
                                let draft = composer.text().trim().to_string();
                                if draft.is_empty() && attached_images.is_empty() {
                                    continue;
                                }
                                let safe_slash = is_safe_mid_run_slash(&draft);
                                let is_shell = draft.starts_with('!');
                                if !safe_slash && !is_shell {
                                    if draft.starts_with('/') {
                                        transcript.push(format!(
                                            "· {draft} waits for the current run: press Enter after completion"
                                        ));
                                        continue;
                                    }
                                    // Live mid-turn steering: injected at the next step boundary.
                                    let raw = composer.take_trimmed();
                                    shell_mode = false;
                                    let (steered, steered_images) = finalize_submission(
                                        &raw,
                                        &mut large_pastes,
                                        &mut attached_images,
                                    );
                                    for warn in check_at_mention_warnings(&project_root, &steered) {
                                        push_retained_warning(&mut retained_warnings, warn.clone());
                                        transcript.push(warn);
                                    }
                                    if !steered.is_empty() || !steered_images.is_empty() {
                                        steer_queue.lock().unwrap().push_back(
                                            freedas_session::SteerMessage {
                                                text: steered.clone(),
                                                images: Vec::new(),
                                                image_paths: steered_images.clone(),
                                            },
                                        );
                                        let note = if steered.is_empty() {
                                            format!("[{} image(s)]", steered_images.len())
                                        } else if steered_images.is_empty() {
                                            steered
                                        } else {
                                            format!(
                                                "{steered} [+{} image(s)]",
                                                steered_images.len()
                                            )
                                        };
                                        transcript.push(format!(
                                            "· steer queued (applied next step): {note}"
                                        ));
                                    }
                                    continue;
                                }
                            }
                            let raw_prompt = composer.take_trimmed();
                            shell_mode = false;
                            let (prompt, submitted_images) = finalize_submission(
                                &raw_prompt,
                                &mut large_pastes,
                                &mut attached_images,
                            );
                            if prompt.is_empty() && submitted_images.is_empty() {
                                continue;
                            }
                            let pending_run_images = submitted_images;
                            quit_armed = None;
                            esc_armed = None;
                            if history.last() != Some(&prompt) {
                                history.push(prompt.clone());
                            }
                            history_pos = None;
                            history_draft = None;
                            scroll = 0;
                            tail_mark = transcript.len();
                            last_prompt = Some(prompt.clone());
                            if let Some(cmd) = prompt.strip_prefix('/') {
                                let (name, args) = cmd
                                    .split_once(' ')
                                    .map(|(n, a)| (n, a.trim()))
                                    .unwrap_or((cmd, ""));
                                match name {
                                    "help" => {
                                        help_open = true;
                                        help_scroll = 0;
                                    }
                                    "keymap" | "shortcuts" => {
                                        shortcuts_open = true;
                                        shortcuts_scroll = 0;
                                    }
                                    "config" => {
                                        settings = Some(config_panel::Panel::new(&cfg));
                                    }
                                    "raw" => {
                                        let raw = term_guard.toggle_raw();
                                        transcript.push(if raw {
                                            "raw mode on (mouse capture off - select text with terminal; /raw or Alt+R to restore)"
                                        } else {
                                            "raw mode off (mouse capture restored)"
                                        }.to_string());
                                    }
                                    "new" | "clear" => {
                                        clear_session_state(session_ctx!());
                                        session_rules.lock().unwrap().clear();
                                        disabled_mcps.clear();
                                        show_thinking = false;
                                        thinking_flag.store(false, Ordering::Relaxed);
                                        large_pastes.clear();
                                        attached_images.clear();
                                        last_error = None;
                                        retained_warnings.clear();
                                        transcript.push("new session".into());
                                    }
                                    "sessions" | "resume" | "continue" => {
                                        let trimmed = args.trim();
                                        let (verb, verb_rest) =
                                            match trimmed.split_once(char::is_whitespace) {
                                                Some((v, r)) => (v, r.trim()),
                                                None => (trimmed, ""),
                                            };
                                        if trimmed.is_empty() {
                                            if running {
                                                transcript.push(
                                                    "session switching waits for the current run"
                                                        .into(),
                                                );
                                            } else {
                                                sessions_picker =
                                                    Some(sessions_picker::SessionsPicker::open(
                                                        &db,
                                                        &project_id,
                                                        project_root.clone(),
                                                        sessions_picker::SessionsPickerOptions {
                                                            scope:
                                                                sessions_picker::PickerScope::Repo,
                                                            fork_on_pick: false,
                                                            current_session_id: current_session
                                                                .clone(),
                                                            ..Default::default()
                                                        },
                                                    ));
                                            }
                                        } else if let Ok(sess) =
                                            resolve_tui_session(&db, &project_id, trimmed, None)
                                        {
                                            let sess_cwd = std::path::PathBuf::from(&sess.cwd);
                                            if onboarding::cwds_differ(&sess_cwd, &project_root) {
                                                cwd_mismatch_exit_on_cancel = false;
                                                cwd_mismatch = Some((
                                                    onboarding::CwdMismatchState::new(
                                                        &sess.id,
                                                        &sess.title,
                                                        sess_cwd,
                                                        project_root.clone(),
                                                        false,
                                                    ),
                                                    PendingCwdResolution::Resume(sess),
                                                ));
                                            } else {
                                                let label = activate_session_state(
                                                    session_ctx!(),
                                                    &sess.id,
                                                    SessionRestore::INTERACTIVE,
                                                );
                                                transcript.push(format!("session -> {label}"));
                                            }
                                        } else if !verb_rest.is_empty()
                                            && matches!(verb, "fork" | "delete" | "export")
                                        {
                                            match resolve_tui_session(
                                                &db,
                                                &project_id,
                                                verb_rest,
                                                None,
                                            ) {
                                                Ok(sess) => {
                                                    let sid = sess.id.clone();
                                                    match verb {
                                                        "fork" => {
                                                            let sess_cwd =
                                                                std::path::PathBuf::from(&sess.cwd);
                                                            if onboarding::cwds_differ(
                                                                &sess_cwd,
                                                                &project_root,
                                                            ) {
                                                                cwd_mismatch_exit_on_cancel = false;
                                                                cwd_mismatch = Some((
                                                                    onboarding::CwdMismatchState::new(
                                                                        &sess.id,
                                                                        &sess.title,
                                                                        sess_cwd,
                                                                        project_root.clone(),
                                                                        true,
                                                                    ),
                                                                    PendingCwdResolution::Fork(sess),
                                                                ));
                                                            } else {
                                                                match db.fork_session(
                                                                    &project_id,
                                                                    &sid,
                                                                    None,
                                                                ) {
                                                                    Ok(new) => {
                                                                        let label =
                                                                            activate_session_state(
                                                                                session_ctx!(),
                                                                                &new,
                                                                                SessionRestore::INTERACTIVE,
                                                                            );
                                                                        transcript.push(format!(
                                                                            "forked -> {label}"
                                                                        ));
                                                                    }
                                                                    Err(e) => transcript.push(
                                                                        format!("fork failed: {e}"),
                                                                    ),
                                                                }
                                                            }
                                                        }
                                                        "delete" => match db.delete_session(&sid) {
                                                            Ok(_) => {
                                                                if current_session.as_deref()
                                                                    == Some(sid.as_str())
                                                                {
                                                                    clear_session_state(
                                                                        session_ctx!(),
                                                                    );
                                                                } else {
                                                                    slash_arg_cache.invalidate();
                                                                }
                                                                transcript
                                                                    .push(format!("deleted {sid}"));
                                                            }
                                                            Err(e) => transcript.push(format!(
                                                                "delete failed: {e}"
                                                            )),
                                                        },
                                                        "export" => {
                                                            match freedas_db::export_session(
                                                                &db,
                                                                &paths,
                                                                &project_root,
                                                                Some(&sid),
                                                                true,
                                                                "json",
                                                            ) {
                                                                Ok(json) => {
                                                                    let dir = paths
                                                                        .data_dir
                                                                        .join("exports");
                                                                    let _ = std::fs::create_dir_all(
                                                                        &dir,
                                                                    );
                                                                    let path = dir.join(format!(
                                                                        "{sid}.json"
                                                                    ));
                                                                    match std::fs::write(
                                                                        &path, json,
                                                                    ) {
                                                                        Ok(()) => transcript.push(
                                                                            format!(
                                                                                "exported {}",
                                                                                path.display()
                                                                            ),
                                                                        ),
                                                                        Err(e) => transcript.push(
                                                                            format!(
                                                                                "export failed: {e}"
                                                                            ),
                                                                        ),
                                                                    }
                                                                }
                                                                Err(e) => transcript.push(format!(
                                                                    "export failed: {e}"
                                                                )),
                                                            }
                                                        }
                                                        _ => {}
                                                    }
                                                }
                                                Err(msg) => transcript.push(msg),
                                            }
                                        } else {
                                            match resolve_tui_session(
                                                &db,
                                                &project_id,
                                                trimmed,
                                                None,
                                            ) {
                                                Ok(_) => {}
                                                Err(msg) => transcript.push(msg),
                                            }
                                        }
                                    }
                                    "rename" | "title" => {
                                        if let Some(sid) = &current_session {
                                            if args.trim().is_empty() {
                                                let sid2 = sid.clone();
                                                let runner2 = ensure_runner(
                                                    &mut runner,
                                                    &db,
                                                    &paths,
                                                    &cfg,
                                                    &auth_snapshot,
                                                );
                                                let (tx, rx) = mpsc::channel();
                                                let handle = std::thread::spawn(move || {
                                                    let rt2 = match shared_runtime() {
                                                        Ok(rt2) => rt2,
                                                        Err(e) => {
                                                            let _ = tx.send(BgDone::RenameTitle {
                                                                sid: sid2,
                                                                result: Err(format!(
                                                                    "cannot start runtime: {e}"
                                                                )),
                                                            });
                                                            return;
                                                        }
                                                    };
                                                    let result = rt2
                                                        .block_on(runner2.generate_title(&sid2))
                                                        .map_err(|e| e.to_string());
                                                    let _ = tx.send(BgDone::RenameTitle {
                                                        sid: sid2,
                                                        result,
                                                    });
                                                });
                                                spawn_bg!("rename", rx, handle);
                                                transcript.push("renaming…".into());
                                            } else {
                                                match db.rename_session(sid, args) {
                                                    Ok(()) => {
                                                        slash_arg_cache.invalidate();
                                                        transcript.push(format!(
                                                            "renamed {sid} -> {args}"
                                                        ))
                                                    }
                                                    Err(e) => transcript
                                                        .push(format!("rename failed: {e}")),
                                                }
                                            }
                                        } else {
                                            transcript.push("no session".into());
                                        }
                                    }
                                    "fork" => {
                                        let target = args.trim();
                                        if target.eq_ignore_ascii_case("pick") {
                                            if running {
                                                transcript.push(
                                                    "session switching waits for the current run"
                                                        .into(),
                                                );
                                            } else {
                                                sessions_picker =
                                                    Some(sessions_picker::SessionsPicker::open(
                                                        &db,
                                                        &project_id,
                                                        project_root.clone(),
                                                        sessions_picker::SessionsPickerOptions {
                                                            scope:
                                                                sessions_picker::PickerScope::Repo,
                                                            fork_on_pick: true,
                                                            current_session_id: current_session
                                                                .clone(),
                                                            ..Default::default()
                                                        },
                                                    ));
                                            }
                                        } else if !target.is_empty() {
                                            if running {
                                                transcript.push(
                                                    "session switching waits for the current run"
                                                        .into(),
                                                );
                                            } else {
                                                match resolve_tui_session(
                                                    &db,
                                                    &project_id,
                                                    target,
                                                    None,
                                                ) {
                                                    Ok(sess) => {
                                                        let sess_cwd =
                                                            std::path::PathBuf::from(&sess.cwd);
                                                        if onboarding::cwds_differ(
                                                            &sess_cwd,
                                                            &project_root,
                                                        ) {
                                                            cwd_mismatch_exit_on_cancel = false;
                                                            cwd_mismatch = Some((
                                                                onboarding::CwdMismatchState::new(
                                                                    &sess.id,
                                                                    &sess.title,
                                                                    sess_cwd,
                                                                    project_root.clone(),
                                                                    true,
                                                                ),
                                                                PendingCwdResolution::Fork(sess),
                                                            ));
                                                        } else {
                                                            match db.fork_session(
                                                                &project_id,
                                                                &sess.id,
                                                                None,
                                                            ) {
                                                                Ok(id) => {
                                                                    let label =
                                                                        activate_session_state(
                                                                            session_ctx!(),
                                                                            &id,
                                                                            SessionRestore::INTERACTIVE,
                                                                        );
                                                                    transcript.push(format!(
                                                                        "forked {} -> {label}",
                                                                        sess.id
                                                                    ));
                                                                }
                                                                Err(e) => transcript.push(format!(
                                                                    "fork failed: {e}"
                                                                )),
                                                            }
                                                        }
                                                    }
                                                    Err(msg) => transcript.push(msg),
                                                }
                                            }
                                        } else if let Some(sid) = current_session.clone() {
                                            match db.fork_session(&project_id, &sid, None) {
                                                Ok(id) => {
                                                    let label = activate_session_state(
                                                        session_ctx!(),
                                                        &id,
                                                        SessionRestore::INTERACTIVE,
                                                    );
                                                    transcript
                                                        .push(format!("forked {sid} -> {label}"));
                                                }
                                                Err(e) => {
                                                    transcript.push(format!("fork failed: {e}"))
                                                }
                                            }
                                        } else if running {
                                            transcript.push(
                                                "session switching waits for the current run"
                                                    .into(),
                                            );
                                        } else {
                                            sessions_picker =
                                                Some(sessions_picker::SessionsPicker::open(
                                                    &db,
                                                    &project_id,
                                                    project_root.clone(),
                                                    sessions_picker::SessionsPickerOptions {
                                                        scope: sessions_picker::PickerScope::Repo,
                                                        fork_on_pick: true,
                                                        current_session_id: current_session.clone(),
                                                        ..Default::default()
                                                    },
                                                ));
                                        }
                                    }
                                    "compact" | "summarize" => {
                                        if running {
                                            transcript.push(
                                                "compaction waits for the current run".into(),
                                            );
                                        } else if bg_jobs.iter().any(|j| j.tag == "compact") {
                                            transcript
                                                .push("compaction already in progress".into());
                                        } else if let Some(sid) = &current_session {
                                            let sid2 = sid.clone();
                                            let focus2 = (!args.trim().is_empty())
                                                .then(|| args.trim().to_string());
                                            let has_focus = focus2.is_some();
                                            let runner2 = ensure_runner(
                                                &mut runner,
                                                &db,
                                                &paths,
                                                &cfg,
                                                &auth_snapshot,
                                            );
                                            let (tx, rx) = mpsc::channel();
                                            let handle = std::thread::spawn(move || {
                                                let rt2 = match shared_runtime() {
                                                    Ok(rt2) => rt2,
                                                    Err(e) => {
                                                        let _ = tx.send(BgDone::Compact {
                                                            sid: sid2,
                                                            result: Err(format!(
                                                                "cannot start runtime: {e}"
                                                            )),
                                                        });
                                                        return;
                                                    }
                                                };
                                                let result = rt2
                                                    .block_on(runner2.compact_with_focus(
                                                        &sid2,
                                                        focus2.as_deref(),
                                                    ))
                                                    .map_err(|e| e.to_string());
                                                let _ =
                                                    tx.send(BgDone::Compact { sid: sid2, result });
                                            });
                                            spawn_bg!("compact", rx, handle);
                                            transcript.push(if has_focus {
                                                "compacting with focus...".into()
                                            } else {
                                                "compacting…".into()
                                            });
                                        } else {
                                            transcript.push("no session".into());
                                        }
                                    }
                                    "undo" => {
                                        if let (Some(sid), Some(mid)) =
                                            (&current_session, &last_message)
                                        {
                                            let sid2 = sid.clone();
                                            let mid2 = mid.clone();
                                            let root2 = project_root.clone();
                                            let runner2 = ensure_runner(
                                                &mut runner,
                                                &db,
                                                &paths,
                                                &cfg,
                                                &auth_snapshot,
                                            );
                                            let (tx, rx) = mpsc::channel();
                                            let handle = std::thread::spawn(move || {
                                                let rt2 = match shared_runtime() {
                                                    Ok(rt2) => rt2,
                                                    Err(e) => {
                                                        let _ = tx.send(BgDone::Undo(Err(
                                                            format!("cannot start runtime: {e}"),
                                                        )));
                                                        return;
                                                    }
                                                };
                                                let result = rt2
                                                    .block_on(runner2.undo(&root2, &sid2, &mid2))
                                                    .map_err(|e| e.to_string());
                                                let _ = tx.send(BgDone::Undo(result));
                                            });
                                            spawn_bg!("undo", rx, handle);
                                            transcript.push("undoing…".into());
                                        } else {
                                            transcript.push("nothing to undo".to_string());
                                        }
                                    }
                                    "redo" => {
                                        if let Some(sid) = &current_session {
                                            let sid2 = sid.clone();
                                            let root2 = project_root.clone();
                                            let runner2 = ensure_runner(
                                                &mut runner,
                                                &db,
                                                &paths,
                                                &cfg,
                                                &auth_snapshot,
                                            );
                                            let (tx, rx) = mpsc::channel();
                                            let handle = std::thread::spawn(move || {
                                                let rt2 = match shared_runtime() {
                                                    Ok(rt2) => rt2,
                                                    Err(e) => {
                                                        let _ = tx.send(BgDone::Redo(Err(
                                                            format!("cannot start runtime: {e}"),
                                                        )));
                                                        return;
                                                    }
                                                };
                                                let result = rt2
                                                    .block_on(runner2.redo(&root2, &sid2))
                                                    .map_err(|e| e.to_string());
                                                let _ = tx.send(BgDone::Redo(result));
                                            });
                                            spawn_bg!("redo", rx, handle);
                                            transcript.push("redoing…".into());
                                        } else {
                                            transcript.push("nothing to redo".to_string());
                                        }
                                    }
                                    "export" => {
                                        if let Some(sid) = &current_session {
                                            let mut parts = args.split_whitespace();
                                            let fmt = parts.next().unwrap_or("markdown");
                                            // Redacted by default; --raw is the explicit opt-out.
                                            let sanitize = !parts.any(|f| f == "--raw");
                                            if fmt == "json" {
                                                match freedas_db::export_session(
                                                    &db,
                                                    &paths,
                                                    &project_root,
                                                    Some(sid),
                                                    sanitize,
                                                    "json",
                                                ) {
                                                    Ok(json) => {
                                                        // Exports can carry
                                                        // secrets; keep them
                                                        // out of the repo.
                                                        let dir = paths.data_dir.join("exports");
                                                        let _ = std::fs::create_dir_all(&dir);
                                                        let path = dir.join(format!("{sid}.json"));
                                                        match std::fs::write(&path, json) {
                                                            Ok(()) => transcript.push(format!(
                                                                "exported {}",
                                                                path.display()
                                                            )),
                                                            Err(e) => transcript.push(format!(
                                                                "export failed: {e}"
                                                            )),
                                                        }
                                                    }
                                                    Err(e) => transcript
                                                        .push(format!("export failed: {e}")),
                                                }
                                            } else {
                                                let mut out = markdown_export(&db, sid);
                                                if sanitize {
                                                    out = freedas_core::redact::redact(&out);
                                                }
                                                let dir = paths.data_dir.join("exports");
                                                let _ = std::fs::create_dir_all(&dir);
                                                let path = dir.join(format!("{sid}.md"));
                                                match std::fs::write(&path, out) {
                                                    Ok(()) => transcript.push(format!(
                                                        "exported {}",
                                                        path.display()
                                                    )),
                                                    Err(e) => transcript
                                                        .push(format!("export failed: {e}")),
                                                }
                                            }
                                        } else {
                                            transcript.push("no session".into());
                                        }
                                    }
                                    "copy" => {
                                        copy_transcript_target_with(
                                            &mut transcript,
                                            args,
                                            copy_to_clipboard,
                                        );
                                    }
                                    "status" => {
                                        let session_usage =
                                            usage_of(&db, current_session.as_deref());
                                        usage = session_usage;
                                        signed_in = refresh_auth_state(
                                            &paths,
                                            &cfg,
                                            &db,
                                            &mut auth_snapshot,
                                            &mut auth_status,
                                            &mut runner,
                                            &mut slash_arg_cache,
                                        );
                                        startup_auth_status = None;
                                        let (live_ctx_pct, ctx_used_tokens, ctx_limit) =
                                            context_usage_detail_with_config(
                                                &db,
                                                current_session.as_deref(),
                                                model.as_deref(),
                                                runner.as_ref().map(|r| r.catalog()).unwrap_or(&[]),
                                                Some(&cfg),
                                            );
                                        let mcp_statuses =
                                            freedas_mcp::status_from_config_with_paths(
                                                &paths, &cfg,
                                            );
                                        let relay = relay_state(&paths);
                                        let perm_mode = view::permission_mode_label(auto, manual);
                                        let status_session =
                                            active_session_label(&db, current_session.as_deref());
                                        let now_ms = freedas_core::paths::now_ms();
                                        let w5 = db
                                            .usage_window_at(now_ms, WINDOW_5H_MS, None, None)
                                            .unwrap_or_else(|_| UsageWindowSummary {
                                                window_ms: WINDOW_5H_MS,
                                                ..Default::default()
                                            });
                                        let w7 = db
                                            .usage_window_at(now_ms, WINDOW_7D_MS, None, None)
                                            .unwrap_or_else(|_| UsageWindowSummary {
                                                window_ms: WINDOW_7D_MS,
                                                ..Default::default()
                                            });
                                        if statusline_shows_quota(cfg.tui.statusline.as_deref()) {
                                            quota_status_summary = Some(
                                                format_quota_status_summary(&w5, &w7, &cfg.router),
                                            );
                                        }
                                        for line in format_status_lines(&StatusSummaryInput {
                                            session: status_session.as_deref(),
                                            project_root: &project_root,
                                            branch: &branch,
                                            agent: &agent,
                                            collab_mode: collab_mode.label(),
                                            model: model.as_deref(),
                                            variant: variant.as_deref(),
                                            auth_providers: &auth_status.providers,
                                            context_pct: context_pct.or(live_ctx_pct),
                                            context_used_tokens: ctx_used_tokens,
                                            context_limit: ctx_limit,
                                            usage: session_usage,
                                            permission_mode: perm_mode,
                                            trust_project_code: cfg.trust_project_code,
                                            cfg: &cfg,
                                            mcp_statuses: &mcp_statuses,
                                            disabled_mcps: &disabled_mcps,
                                            relay_running: relay["running"]
                                                .as_bool()
                                                .unwrap_or(false),
                                            bg_jobs_count: bg_jobs.len(),
                                            quota_windows: Some((now_ms, w5, w7)),
                                        }) {
                                            transcript.push(line);
                                        }
                                    }
                                    "init" => {
                                        match resolve_init_action(&project_root, args, signed_in) {
                                            InitOutcome::AlreadyExists { path, lines } => {
                                                transcript.push(format!(
                                                "{} already exists ({lines} lines). Run `/init --force` to update or regenerate it.",
                                                path.display()
                                            ));
                                            }
                                            InitOutcome::RefusedSymlink { path } => {
                                                transcript.push(format!(
                                                    "refusing to overwrite symlinked {}",
                                                    path.display()
                                                ));
                                            }
                                            InitOutcome::RunAgent { prompt } => {
                                                transcript.push_user("/init".into());
                                                transcript.push(
                                                    "generating repo-aware AGENTS.md...".into(),
                                                );
                                                let writable_agent = if is_plan_agent(&agent) {
                                                    last_non_plan_agent.clone()
                                                } else {
                                                    agent.clone()
                                                };
                                                run_prompt!(
                                                    prompt,
                                                    auto,
                                                    Vec::new(),
                                                    writable_agent,
                                                    freedas_session::interactive::CollaborationMode::Default,
                                                    false
                                                );
                                            }
                                            InitOutcome::WroteScaffold { lines, section } => {
                                                transcript.push(format!(
                                                    "AGENTS.md updated ({lines} lines)"
                                                ));
                                                transcript.push(section);
                                            }
                                            InitOutcome::Error(e) => {
                                                transcript
                                                    .push(format!("AGENTS.md write failed: {e}"));
                                            }
                                        }
                                    }
                                    "sync" | "adopt" => {
                                        let root = if args.is_empty() || args == "apply" {
                                            project_root.clone()
                                        } else {
                                            std::path::PathBuf::from(args)
                                        };
                                        if args == "apply" {
                                            match freedas_sync::apply(&root) {
                                                Ok((applied, skipped)) => transcript.push(format!(
                                                    "sync: {applied} imported, {skipped} unchanged"
                                                )),
                                                Err(e) => {
                                                    transcript.push(format!("sync failed: {e}"))
                                                }
                                            }
                                        } else {
                                            let entries = freedas_sync::detect(&root);
                                            if entries.is_empty() {
                                                transcript.push("sync: nothing detected".into());
                                            } else {
                                                for e in &entries {
                                                    transcript.push(format!(
                                                        "  {} → {} ({})",
                                                        e.source, e.target, e.kind
                                                    ));
                                                }
                                                transcript.push(format!(
                                                    "sync: {} sources - Enter imports, Esc cancels",
                                                    entries.len()
                                                ));
                                                pending_sync = Some((root.clone(), entries));
                                            }
                                        }
                                    }
                                    "agents" | "agent" => {
                                        let agents =
                                            primary_agents(&project_root, cfg.trust_project_code);
                                        if args.is_empty() {
                                            picker = Some(open_picker(
                                                popup::Kind::Agents,
                                                &paths,
                                                &project_root,
                                                &cfg,
                                                &disabled_mcps,
                                                &agent,
                                                model.as_deref(),
                                                &auth_snapshot,
                                            ));
                                        } else if matches!(args, "info" | "list" | "status") {
                                            push_agents_info(
                                                &project_root,
                                                &cfg,
                                                &agent,
                                                model.as_deref(),
                                                None,
                                                &mut transcript,
                                            );
                                        } else if let Some(target) = args
                                            .strip_prefix("info ")
                                            .or_else(|| args.strip_prefix("status "))
                                            .map(str::trim)
                                            .filter(|s| !s.is_empty())
                                        {
                                            push_agents_info(
                                                &project_root,
                                                &cfg,
                                                &agent,
                                                model.as_deref(),
                                                Some(target),
                                                &mut transcript,
                                            );
                                        } else if let Some(found) =
                                            agents.iter().find(|a| a.id == args).cloned()
                                        {
                                            apply_agent_change(
                                                args.to_string(),
                                                &mut collab_mode,
                                                &mut agent,
                                                &mut last_non_plan_agent,
                                            );
                                            let summary = format_agent_summary(
                                                &found,
                                                model.as_deref().or(cfg.model.as_deref()),
                                            );
                                            transcript.push(format!(
                                                "agent -> {agent} (mode: {} | {summary})",
                                                collab_mode.label()
                                            ));
                                        } else {
                                            transcript.push(format!("unknown agent: {args}"));
                                        }
                                    }
                                    "model" | "models" => {
                                        if args.is_empty() {
                                            open_models_picker!(true);
                                        } else {
                                            if let Some(prev) = model.as_deref()
                                                && !seen_custom_models.iter().any(|m| m == prev)
                                            {
                                                seen_custom_models.push(prev.to_string());
                                            }
                                            let catalog = configured_catalog_with_history(
                                                Some(&auth_snapshot),
                                                &paths,
                                                &cfg,
                                                &db,
                                                model.as_deref(),
                                                &seen_custom_models,
                                            );
                                            apply_model_command(
                                                args,
                                                &catalog,
                                                &paths,
                                                &load_opts,
                                                &db,
                                                &mut cfg,
                                                &mut layers,
                                                &mut runner,
                                                &auth_snapshot,
                                                &mut model,
                                                &mut variant,
                                                &mut transcript,
                                            );
                                            quota_status_summary =
                                                refresh_quota_status_summary(&db, &cfg);
                                            sync_active_session_model(
                                                &db,
                                                current_session.as_deref(),
                                                model.as_deref(),
                                                variant.as_deref(),
                                            );
                                            if let Some(cur) = model.as_deref()
                                                && !seen_custom_models.iter().any(|m| m == cur)
                                            {
                                                seen_custom_models.push(cur.to_string());
                                            }
                                            slash_arg_cache.invalidate();
                                        }
                                    }
                                    "sandbox" => {
                                        if args.is_empty() {
                                            transcript.push(format!(
                                                "sandbox: mode={} policy={} network={} writable_roots={}",
                                                cfg.sandbox.mode,
                                                cfg.sandbox.policy,
                                                cfg.sandbox.network,
                                                cfg.sandbox.writable_roots.len()
                                            ));
                                        } else {
                                            match resolve_sandbox_arg(args, &cfg.sandbox.policy) {
                                                Ok((mode, policy)) => {
                                                    load_opts.overrides.retain(|o| {
                                                        !o.starts_with("sandbox.policy=")
                                                            && !o.starts_with("sandbox.mode=")
                                                    });
                                                    load_opts
                                                        .overrides
                                                        .push(format!("sandbox.policy={policy}"));
                                                    load_opts
                                                        .overrides
                                                        .push(format!("sandbox.mode={mode}"));
                                                    match freedas_core::config::load_detailed(
                                                        &paths, &load_opts,
                                                    ) {
                                                        Ok((next, next_layers)) => {
                                                            reload_into_with_quota(
                                                                &mut cfg,
                                                                &mut layers,
                                                                &mut runner,
                                                                &paths,
                                                                &db,
                                                                &auth_snapshot,
                                                                &mut quota_status_summary,
                                                                next,
                                                                next_layers,
                                                            );
                                                            transcript.push(format!(
                                                                "sandbox -> {policy} (mode={mode})"
                                                            ));
                                                        }
                                                        Err(e) => transcript.push_error(format!(
                                                            "sandbox update failed: {e}"
                                                        )),
                                                    }
                                                }
                                                Err(e) => transcript.push(e),
                                            }
                                        }
                                    }
                                    "permissions" | "approvals" => {
                                        if args.is_empty() {
                                            picker = Some(open_picker(
                                                popup::Kind::Permissions,
                                                &paths,
                                                &project_root,
                                                &cfg,
                                                &disabled_mcps,
                                                &agent,
                                                model.as_deref(),
                                                &auth_snapshot,
                                            ));
                                        } else if let Some(next_mode) = PermissionMode::parse(args)
                                        {
                                            apply_permission_mode_change(
                                                next_mode,
                                                &paths,
                                                &load_opts,
                                                &db,
                                                &auth_snapshot,
                                                &mut cfg,
                                                &mut layers,
                                                &mut runner,
                                                &mut auto,
                                                &mut manual,
                                                &mut transcript,
                                            );
                                            quota_status_summary =
                                                refresh_quota_status_summary(&db, &cfg);
                                        } else {
                                            transcript.push(
                                                "usage: /permissions [bypass|auto|ask]".into(),
                                            );
                                        }
                                    }
                                    "variant" | "variants" => {
                                        let catalog = configured_catalog_with_history(
                                            Some(&auth_snapshot),
                                            &paths,
                                            &cfg,
                                            &db,
                                            model.as_deref(),
                                            &seen_custom_models,
                                        );
                                        apply_variant_command(
                                            args,
                                            &catalog,
                                            &paths,
                                            &load_opts,
                                            &db,
                                            &mut cfg,
                                            &mut layers,
                                            &mut runner,
                                            &auth_snapshot,
                                            model.as_deref(),
                                            &mut variant,
                                            &mut transcript,
                                        );
                                        quota_status_summary =
                                            refresh_quota_status_summary(&db, &cfg);
                                        sync_active_session_model(
                                            &db,
                                            current_session.as_deref(),
                                            model.as_deref(),
                                            variant.as_deref(),
                                        );
                                        slash_arg_cache.invalidate();
                                    }
                                    "mcps" | "mcp" => {
                                        if args.is_empty() {
                                            picker = Some(open_picker(
                                                popup::Kind::Mcp,
                                                &paths,
                                                &project_root,
                                                &cfg,
                                                &disabled_mcps,
                                                &agent,
                                                model.as_deref(),
                                                &auth_snapshot,
                                            ));
                                        } else if matches!(args, "info" | "status" | "list") {
                                            push_mcps_info(
                                                &paths,
                                                &cfg,
                                                &disabled_mcps,
                                                None,
                                                &mut transcript,
                                            );
                                        } else if let Some(target) = args
                                            .strip_prefix("info ")
                                            .or_else(|| args.strip_prefix("status "))
                                            .map(str::trim)
                                            .filter(|s| !s.is_empty())
                                        {
                                            push_mcps_info(
                                                &paths,
                                                &cfg,
                                                &disabled_mcps,
                                                Some(target),
                                                &mut transcript,
                                            );
                                        } else if cfg.mcp.contains_key(args) {
                                            toggle_mcp(&mut disabled_mcps, args);
                                            let on_off = if disabled_mcps.iter().any(|d| d == args)
                                            {
                                                "off"
                                            } else {
                                                "on"
                                            };
                                            transcript.push(format!("mcp {args}: {on_off}"));
                                            push_mcps_info(
                                                &paths,
                                                &cfg,
                                                &disabled_mcps,
                                                Some(args),
                                                &mut transcript,
                                            );
                                        } else {
                                            transcript.push(format!("unknown mcp server: {args}"));
                                        }
                                    }
                                    "workspace" | "billing" => {
                                        if args.is_empty() {
                                            transcript.push(format!(
                                                "workspace: {}",
                                                cfg.workspace
                                                    .clone()
                                                    .unwrap_or_else(|| "personal".into())
                                            ));
                                        } else {
                                            match save_setting_with(
                                                &paths,
                                                &load_opts,
                                                "workspace",
                                                serde_json::json!(args),
                                            ) {
                                                Ok((next, next_layers)) => {
                                                    reload_into_with_quota(
                                                        &mut cfg,
                                                        &mut layers,
                                                        &mut runner,
                                                        &paths,
                                                        &db,
                                                        &auth_snapshot,
                                                        &mut quota_status_summary,
                                                        next,
                                                        next_layers,
                                                    );
                                                    transcript.push(format!("workspace → {args}"));
                                                }
                                                Err(e) => transcript
                                                    .push(format!("workspace failed: {e}")),
                                            }
                                        }
                                    }
                                    "remote" | "rc" => {
                                        let Some(sid) = current_session.clone() else {
                                            transcript.push("no session to share".into());
                                            continue;
                                        };
                                        let exe = std::env::current_exe().unwrap_or_default();
                                        let relay = relay_state(&paths);
                                        if !relay["running"].as_bool().unwrap_or(false) {
                                            let _ = std::process::Command::new(&exe)
                                                .args(["relay", "start"])
                                                .stdout(std::process::Stdio::null())
                                                .stderr(std::process::Stdio::null())
                                                .spawn();
                                        }
                                        let out = std::process::Command::new(&exe)
                                            .args(["relay", "share", &sid])
                                            .output();
                                        match out {
                                            Ok(o) if o.status.success() => {
                                                let relay = relay_state(&paths);
                                                let url = format!(
                                                    "{}/sessions/{sid}",
                                                    relay["url"].as_str().unwrap_or("")
                                                );
                                                match copy_to_clipboard(&url) {
                                                    Ok(()) => transcript.push(format!(
                                                        "remote control on - link copied ({url})"
                                                    )),
                                                    Err(_) => transcript.push(format!(
                                                        "remote control on - {sid} shared at {url}"
                                                    )),
                                                }
                                            }
                                            Ok(o) => transcript.push(format!(
                                                "relay share failed: {}",
                                                String::from_utf8_lossy(&o.stderr).trim()
                                            )),
                                            Err(e) => {
                                                transcript.push(format!("relay share failed: {e}"))
                                            }
                                        }
                                    }
                                    "update" => {
                                        let (tx, rx) = mpsc::channel();
                                        let handle = std::thread::spawn(move || {
                                            let exe = std::env::current_exe().unwrap_or_default();
                                            let result = std::process::Command::new(&exe)
                                                .arg("upgrade")
                                                .output()
                                                .map(|o| {
                                                    let mut lines =
                                                        String::from_utf8_lossy(&o.stdout)
                                                            .to_string();
                                                    if !o.status.success() {
                                                        lines.push_str(&format!(
                                                            "upgrade failed: {}",
                                                            String::from_utf8_lossy(&o.stderr)
                                                                .trim()
                                                        ));
                                                    }
                                                    lines
                                                })
                                                .map_err(|e| e.to_string());
                                            let _ = tx.send(BgDone::Update(result));
                                        });
                                        spawn_bg!("update", rx, handle);
                                        transcript.push("upgrading…".into());
                                    }
                                    "review" => {
                                        if args.trim().is_empty() {
                                            picker = Some(open_review_picker(
                                                popup::Kind::Review,
                                                &project_root,
                                            ));
                                        } else {
                                            let target = args.trim().to_string();
                                            let label = target.clone();
                                            start_review!(Some(target), None, label);
                                        }
                                    }
                                    "standards-review" | "standards-audit" | "ui-review"
                                    | "ui-audit" => {
                                        let audit = name.ends_with("-audit");
                                        let scope = if audit {
                                            "the whole repository"
                                        } else {
                                            "the current changes"
                                        };
                                        transcript.push(format!(
                                            "/{name}: run the standards pass on {scope}"
                                        ));
                                        run_prompt!(
                                            format!(
                                                "Run the {name} pass: review {scope} for over-engineering, UI, or UX issues and return a delete list."
                                            ),
                                            false
                                        );
                                    }
                                    "quick-plan" | "plan-quick" => {
                                        let task = if args.trim().is_empty() {
                                            last_prompt.clone()
                                        } else {
                                            Some(args.to_string())
                                        };
                                        let Some(task) = task else {
                                            transcript.push(format!("usage: /{name} <task>"));
                                            continue;
                                        };
                                        let prev = agent.clone();
                                        agent = "plan-quick".into();
                                        run_prompt!(task, auto);
                                        agent = prev;
                                    }
                                    "deep-plan" | "plan-deep" => {
                                        let task = if args.trim().is_empty() {
                                            last_prompt.clone()
                                        } else {
                                            Some(args.to_string())
                                        };
                                        let Some(task) = task else {
                                            transcript.push(format!("usage: /{name} <task>"));
                                            continue;
                                        };
                                        let prev = agent.clone();
                                        agent = "plan".into();
                                        run_prompt!(task, auto);
                                        agent = prev;
                                    }
                                    "code-standards" => {
                                        run_prompt!(
                                    "Review the current changes against the code standards in .freedas/standards and the standards config; return violations as a list."
                                        .to_string(),
                                    false
                                );
                                    }
                                    "ui-standards" => {
                                        run_prompt!(
                                    "Review the current changes for UI and UX violations against the ui-review standards; return violations as a list."
                                        .to_string(),
                                    false
                                );
                                    }
                                    "login" => {
                                        if args.is_empty() {
                                            signed_in = refresh_auth_state(
                                                &paths,
                                                &cfg,
                                                &db,
                                                &mut auth_snapshot,
                                                &mut auth_status,
                                                &mut runner,
                                                &mut slash_arg_cache,
                                            );
                                            startup_auth_status = None;
                                            login_picker = Some(
                                                onboarding::LoginPickerState::from_auth_status(
                                                    &auth_status,
                                                    Some(&cfg),
                                                    false,
                                                ),
                                            );
                                        } else {
                                            let provider = args.to_string();
                                            let canonical =
                                                freedas_provider::normalize_provider_id(&provider);
                                            let methods =
                                                freedas_provider::provider_login_methods(canonical);
                                            if let Some(m) = methods.iter().find(|m| {
                                                m.kind
                                                    == freedas_provider::LoginMethodKind::LocalNoAuth
                                            }) && methods.len() == 1
                                            {
                                                signed_in = refresh_auth_state(
                                                    &paths,
                                                    &cfg,
                                                    &db,
                                                    &mut auth_snapshot,
                                                    &mut auth_status,
                                                    &mut runner,
                                                    &mut slash_arg_cache,
                                                );
                                                startup_auth_status = None;
                                                transcript.push(format!(
                                                    "{canonical} uses local endpoint ({}) - no API key needed",
                                                    m.label
                                                ));
                                            } else {
                                                let definition =
                                                    freedas_provider::oauth::find_provider(&provider);
                                                if let Some(definition) = definition {
                                                    let mut handled = false;
                                                    if matches!(
                                                        definition.login,
                                                        freedas_provider::oauth::LoginKind::ApiKey(_)
                                                    ) {
                                                        for env in definition.env {
                                                            if let Ok(key) = std::env::var(env)
                                                                && !key.trim().is_empty()
                                                            {
                                                                let stored =
                                                                    freedas_provider::oauth::credential_provider(
                                                                        &provider,
                                                                    );
                                                                match freedas_provider::credentials::store(
                                                                    &paths.data_dir,
                                                                    stored,
                                                                    key.trim(),
                                                                ) {
                                                                    Ok(()) => {
                                                                        signed_in = refresh_auth_state(
                                                                            &paths,
                                                                            &cfg,
                                                                            &db,
                                                                            &mut auth_snapshot,
                                                                            &mut auth_status,
                                                                            &mut runner,
                                                                            &mut slash_arg_cache,
                                                                        );
                                                                        startup_auth_status = None;
                                                                        transcript.push(format!(
                                                                            "stored credential for {provider} from {env}"
                                                                        ));
                                                                    }
                                                                    Err(e) => {
                                                                        last_error = Some(format!(
                                                                            "login failed: {e}"
                                                                        ));
                                                                        transcript.push(format!(
                                                                            "login failed: {e}"
                                                                        ));
                                                                    }
                                                                }
                                                                handled = true;
                                                                break;
                                                            }
                                                        }
                                                    }
                                                    if !handled {
                                                        start_login!(provider);
                                                    }
                                                } else {
                                                    let env_key = format!(
                                                        "{}_API_KEY",
                                                        canonical.to_uppercase()
                                                    );
                                                    match std::env::var(&env_key) {
                                                        Ok(key) if !key.trim().is_empty() => {
                                                            match freedas_provider::credentials::store(
                                                                &paths.data_dir,
                                                                canonical,
                                                                key.trim(),
                                                            ) {
                                                                Ok(()) => {
                                                                    signed_in = refresh_auth_state(
                                                                        &paths,
                                                                        &cfg,
                                                                        &db,
                                                                        &mut auth_snapshot,
                                                                        &mut auth_status,
                                                                        &mut runner,
                                                                        &mut slash_arg_cache,
                                                                    );
                                                                    startup_auth_status = None;
                                                                    transcript.push(format!(
                                                                        "stored credential for {canonical} from {env_key}"
                                                                    ));
                                                                }
                                                                Err(e) => {
                                                                    last_error = Some(format!(
                                                                        "login failed: {e}"
                                                                    ));
                                                                    transcript.push(format!(
                                                                        "login failed: {e}"
                                                                    ));
                                                                }
                                                            }
                                                        }
                                                        _ => {
                                                            pending_login =
                                                                Some(canonical.to_string());
                                                            transcript.push(format!(
                                                                "paste the {canonical} credential and press Enter (Esc cancels)"
                                                            ));
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    "logout" => {
                                        if args.is_empty() {
                                            signed_in = refresh_auth_state(
                                                &paths,
                                                &cfg,
                                                &db,
                                                &mut auth_snapshot,
                                                &mut auth_status,
                                                &mut runner,
                                                &mut slash_arg_cache,
                                            );
                                            let removable: Vec<String> = auth_status
                                                .providers
                                                .iter()
                                                .filter(|p| {
                                                    p.sources.iter().any(|s| {
                                                        matches!(
                                                            s,
                                                            freedas_provider::AuthSource::CredentialsFile
                                                                | freedas_provider::AuthSource::OAuthFile
                                                        )
                                                    })
                                                })
                                                .map(|p| p.provider.clone())
                                                .collect();
                                            if removable.is_empty() {
                                                transcript.push(
                                                    "no stored credentials or OAuth tokens found (usage: /logout <provider>|all)"
                                                        .into(),
                                                );
                                            } else {
                                                transcript.push(format!(
                                                    "stored providers: {} (run `/logout <provider>` or `/logout all`)",
                                                    removable.join(", ")
                                                ));
                                            }
                                        } else if args.eq_ignore_ascii_case("all") {
                                            let creds = freedas_provider::credentials::load(
                                                &paths.data_dir,
                                            )
                                            .unwrap_or_default();
                                            for k in creds.keys() {
                                                let _ = freedas_provider::credentials::remove(
                                                    &paths.data_dir,
                                                    k,
                                                );
                                            }
                                            let oauths = freedas_provider::oauth::load_oauth(
                                                &paths.data_dir,
                                            )
                                            .unwrap_or_default();
                                            for k in oauths.keys() {
                                                let _ = freedas_provider::oauth::remove_oauth(
                                                    &paths.data_dir,
                                                    k,
                                                );
                                            }
                                            signed_in = refresh_auth_state(
                                                &paths,
                                                &cfg,
                                                &db,
                                                &mut auth_snapshot,
                                                &mut auth_status,
                                                &mut runner,
                                                &mut slash_arg_cache,
                                            );
                                            startup_auth_status = None;
                                            transcript.push(
                                                "removed all stored provider credentials and OAuth tokens"
                                                    .into(),
                                            );
                                        } else {
                                            let target =
                                                freedas_provider::normalize_provider_id(args);
                                            let cred_id =
                                                freedas_provider::oauth::credential_provider(args);
                                            let _ = freedas_provider::credentials::remove(
                                                &paths.data_dir,
                                                target,
                                            );
                                            if cred_id != target {
                                                let _ = freedas_provider::credentials::remove(
                                                    &paths.data_dir,
                                                    cred_id,
                                                );
                                            }
                                            let _ = freedas_provider::oauth::remove_oauth(
                                                &paths.data_dir,
                                                target,
                                            );
                                            if cred_id != target {
                                                let _ = freedas_provider::oauth::remove_oauth(
                                                    &paths.data_dir,
                                                    cred_id,
                                                );
                                            }
                                            signed_in = refresh_auth_state(
                                                &paths,
                                                &cfg,
                                                &db,
                                                &mut auth_snapshot,
                                                &mut auth_status,
                                                &mut runner,
                                                &mut slash_arg_cache,
                                            );
                                            startup_auth_status = None;
                                            transcript.push(format!("signed out of {target}"));
                                        }
                                    }
                                    "credits" => {
                                        let paths2 = paths.clone();
                                        let (tx, rx) = mpsc::channel();
                                        let handle = std::thread::spawn(move || {
                                            let rt2 = match shared_runtime() {
                                                Ok(rt2) => rt2,
                                                Err(e) => {
                                                    let _ = tx.send(BgDone::Credits(Err(format!(
                                                        "cannot start runtime: {e}"
                                                    ))));
                                                    return;
                                                }
                                            };
                                            let result = rt2
                                                .block_on(
                                                    freedas_provider::credentials::control_get(
                                                        &paths2, "/wallet",
                                                    ),
                                                )
                                                .map_err(|e| e.to_string());
                                            let _ = tx.send(BgDone::Credits(result));
                                        });
                                        spawn_bg!("credits", rx, handle);
                                        transcript.push("checking balance…".into());
                                    }
                                    "usage" | "cost" | "quota" => {
                                        let now_ms = freedas_core::paths::now_ms();
                                        for line in format_usage_lines(
                                            &db,
                                            &project_id,
                                            &cfg.router,
                                            now_ms,
                                        ) {
                                            transcript.push(line);
                                        }
                                        quota_status_summary =
                                            refresh_quota_status_summary(&db, &cfg);
                                    }
                                    "org" | "orgs" | "switch-org" => {
                                        if !args.is_empty() {
                                            match save_setting_with(
                                                &paths,
                                                &load_opts,
                                                "workspace",
                                                serde_json::json!(args),
                                            ) {
                                                Ok((next, next_layers)) => {
                                                    reload_into_with_quota(
                                                        &mut cfg,
                                                        &mut layers,
                                                        &mut runner,
                                                        &paths,
                                                        &db,
                                                        &auth_snapshot,
                                                        &mut quota_status_summary,
                                                        next,
                                                        next_layers,
                                                    );
                                                    transcript
                                                        .push(format!("organization -> {args}"));
                                                }
                                                Err(e) => {
                                                    transcript.push(format!("org failed: {e}"))
                                                }
                                            }
                                        } else {
                                            let paths2 = paths.clone();
                                            let (tx, rx) = mpsc::channel();
                                            let handle = std::thread::spawn(move || {
                                                let rt2 = match shared_runtime() {
                                                    Ok(rt2) => rt2,
                                                    Err(e) => {
                                                        let _ = tx.send(BgDone::Orgs(Err(
                                                            format!("cannot start runtime: {e}"),
                                                        )));
                                                        return;
                                                    }
                                                };
                                                let result = rt2
                                                    .block_on(
                                                        freedas_provider::credentials::control_get(
                                                            &paths2,
                                                            "/workspaces",
                                                        ),
                                                    )
                                                    .map_err(|e| e.to_string());
                                                let _ = tx.send(BgDone::Orgs(result));
                                            });
                                            spawn_bg!("org", rx, handle);
                                            transcript.push("listing organizations...".into());
                                        }
                                    }
                                    "debug" => {
                                        transcript
                                            .push(format!("version {}", env!("CARGO_PKG_VERSION")));
                                        transcript
                                            .push(format!("project {}", project_root.display()));
                                        transcript
                                            .push(format!("db {}", paths.db_path().display()));
                                        transcript.push(format!(
                                            "config {}",
                                            paths.global_config().display()
                                        ));
                                        let debug_session =
                                            active_session_label(&db, current_session.as_deref());
                                        transcript.push(format!(
                                            "agent={agent} model={} session={}",
                                            model.clone().unwrap_or_else(|| "auto".into()),
                                            debug_session.as_deref().unwrap_or("new")
                                        ));
                                        transcript.push(format!(
                                            "last_error={}",
                                            last_error.as_deref().unwrap_or("none")
                                        ));
                                        for s in
                                            freedas_mcp::status_from_config_with_paths(&paths, &cfg)
                                        {
                                            let err_note = s
                                                .error
                                                .as_deref()
                                                .map(|e| format!(" err={}", one_line(e, 48)))
                                                .unwrap_or_default();
                                            transcript.push(format!(
                                                "mcp {} {} tools={} prompts={}{err_note}",
                                                s.name,
                                                s.state,
                                                s.tools_label(),
                                                s.prompts_label()
                                            ));
                                        }
                                    }
                                    "changelog" => transcript
                                        .push(include_str!("../../../CHANGELOG.md").into()),
                                    "editor" => {
                                        edit_in_editor(
                                            terminal,
                                            requested_alt_screen,
                                            alt_screen,
                                            term_guard.mouse_captured,
                                            &mut composer,
                                            &mut large_pastes,
                                            &mut attached_images,
                                            &mut shell_mode,
                                            &mut transcript,
                                        );
                                    }
                                    "image" => {
                                        let target = args.trim();
                                        if target.is_empty() {
                                            if let Some(badge) = attached_images.badge() {
                                                transcript.push(badge);
                                            } else {
                                                transcript
                                                    .push("usage: /image <path|clear>".into());
                                            }
                                        } else if target.eq_ignore_ascii_case("clear") {
                                            let mut next_text = composer.text().to_string();
                                            for item in &attached_images.items {
                                                next_text = next_text.replace(&item.chip(), "");
                                            }
                                            composer.set(next_text.trim_matches(' ').to_string());
                                            attached_images.clear();
                                            prune_composer_draft(
                                                &composer,
                                                &mut large_pastes,
                                                &mut attached_images,
                                                &mut shell_mode,
                                            );
                                            transcript.push("cleared attached images".into());
                                        } else {
                                            let unquoted = target
                                                .strip_prefix('"')
                                                .and_then(|s| s.strip_suffix('"'))
                                                .or_else(|| {
                                                    target
                                                        .strip_prefix('\'')
                                                        .and_then(|s| s.strip_suffix('\''))
                                                })
                                                .unwrap_or(target);
                                            let raw_path = std::path::PathBuf::from(unquoted);
                                            let resolved = if raw_path.is_absolute() {
                                                raw_path
                                            } else {
                                                project_root.join(raw_path)
                                            };
                                            if !resolved.is_file() {
                                                transcript.push_error(format!(
                                                    "image not found: {}",
                                                    resolved.display()
                                                ));
                                            } else if let Err(e) =
                                                freedas_provider::load_image_file(&resolved)
                                            {
                                                transcript.push_error(format!(
                                                    "invalid image `{}`: {e}",
                                                    resolved.display()
                                                ));
                                            } else {
                                                let added = attach_images_to_composer(
                                                    &mut composer,
                                                    &mut attached_images,
                                                    vec![resolved.clone()],
                                                );
                                                if added > 0 {
                                                    if let Some(badge) = attached_images.badge() {
                                                        transcript.push(format!(
                                                            "attached image ({badge})"
                                                        ));
                                                    } else {
                                                        transcript.push(format!(
                                                            "attached {}",
                                                            resolved.display()
                                                        ));
                                                    }
                                                } else {
                                                    transcript.push(format!(
                                                        "image limit reached (max {})",
                                                        freedas_provider::MAX_IMAGE_COUNT
                                                    ));
                                                }
                                            }
                                        }
                                    }
                                    "move" => {
                                        if args.is_empty() {
                                            transcript.push("usage: /move <project path>".into());
                                        } else if let Some(sid) = &current_session {
                                            let target = freedas_core::paths::find_project_root(
                                                &std::path::PathBuf::from(args),
                                            );
                                            if !target.is_dir() {
                                                transcript.push(format!(
                                                    "not a directory: {}",
                                                    target.display()
                                                ));
                                            } else {
                                                match db.ensure_project(&target).and_then(|pid| {
                                                    db.move_session(sid, &pid).map(|_| pid)
                                                }) {
                                                    Ok(pid) => {
                                                        project_root = target.clone();
                                                        paths =
                                                            Paths::resolve(project_root.clone());
                                                        project_id = pid;
                                                        if let Ok((next_cfg, next_layers)) =
                                                            freedas_core::config::load_detailed(
                                                                &paths, &load_opts,
                                                            )
                                                        {
                                                            reload_into_with_quota(
                                                                &mut cfg,
                                                                &mut layers,
                                                                &mut runner,
                                                                &paths,
                                                                &db,
                                                                &auth_snapshot,
                                                                &mut quota_status_summary,
                                                                next_cfg,
                                                                next_layers,
                                                            );
                                                        } else {
                                                            runner = None;
                                                            quota_status_summary =
                                                                refresh_quota_status_summary(
                                                                    &db, &cfg,
                                                                );
                                                        }
                                                        freedas_skill::invalidate_discovery_cache();
                                                        branch = branch_of(&project_root)
                                                            .unwrap_or_else(|| {
                                                                "no git".to_string()
                                                            });
                                                        usage = usage_of(
                                                            &db,
                                                            current_session.as_deref(),
                                                        );
                                                        file_items.clear();
                                                        file_index_rx = None;
                                                        file_index_started = false;
                                                        transcript.push(format!(
                                                            "moved {sid} → {}",
                                                            target.display()
                                                        ));
                                                    }
                                                    Err(e) => {
                                                        transcript.push(format!("move failed: {e}"))
                                                    }
                                                }
                                            }
                                        } else {
                                            transcript.push("no session".into());
                                        }
                                    }
                                    "timestamps" => {
                                        transcript.timestamps = !transcript.timestamps;
                                        transcript.push(format!(
                                            "timestamps: {}",
                                            if transcript.timestamps { "on" } else { "off" }
                                        ));
                                    }
                                    "thinking" => {
                                        show_thinking = !show_thinking;
                                        thinking_flag.store(show_thinking, Ordering::Relaxed);
                                        transcript.push(format!(
                                            "thinking: {}",
                                            if show_thinking { "shown" } else { "hidden" }
                                        ));
                                        if show_thinking
                                            && let Some(mid) = last_assistant_message_id(
                                                &db,
                                                current_session.as_deref(),
                                            )
                                        {
                                            for p in db
                                                .list_parts(
                                                    current_session.as_deref().unwrap_or_default(),
                                                    &mid,
                                                )
                                                .unwrap_or_default()
                                            {
                                                if p.kind == "reasoning" {
                                                    let text =
                                                        serde_json::from_str::<serde_json::Value>(
                                                            &p.data,
                                                        )
                                                        .ok()
                                                        .and_then(|v| {
                                                            v["text"].as_str().map(str::to_string)
                                                        })
                                                        .unwrap_or_default();
                                                    if !text.is_empty() {
                                                        transcript.push_reasoning(text);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    "diff" => {
                                        diff_generation = diff_generation.wrapping_add(1).max(1);
                                        let diff_gen = diff_generation;
                                        diff_view = Some(view::DiffOverlayState::loading());
                                        let root2 = project_root.clone();
                                        let snap_dir2 = paths.snapshot_dir(&project_id);
                                        let snapshots2 = current_session
                                            .as_deref()
                                            .and_then(|sid| db.list_snapshot_rows(sid).ok())
                                            .unwrap_or_default();
                                        let (tx, rx) = mpsc::channel();
                                        let handle = std::thread::spawn(move || {
                                            let lines = session_or_git_diff_lines(
                                                &root2,
                                                &snap_dir2,
                                                &snapshots2,
                                            );
                                            let _ = tx.send(BgDone::Diff {
                                                generation: diff_gen,
                                                lines,
                                            });
                                        });
                                        spawn_bg!("diff", rx, handle);
                                    }
                                    "search" => {
                                        transcript_find = Some((args.to_string(), 0));
                                    }
                                    "btw" | "side" => {
                                        if args.is_empty() {
                                            transcript.push("usage: /btw <question>".into());
                                        } else {
                                            let runner2 = ensure_runner(
                                                &mut runner,
                                                &db,
                                                &paths,
                                                &cfg,
                                                &auth_snapshot,
                                            );
                                            let sid2 = current_session.clone();
                                            let root2 = project_root.clone();
                                            let model2 = model.clone();
                                            let variant2 = variant.clone();
                                            let q = args.to_string();
                                            let (tx, rx) = mpsc::channel();
                                            let handle = std::thread::spawn(move || {
                                                let rt2 = match shared_runtime() {
                                                    Ok(rt2) => rt2,
                                                    Err(e) => {
                                                        let _ = tx.send(BgDone::Side(Err(
                                                            format!("cannot start runtime: {e}"),
                                                        )));
                                                        return;
                                                    }
                                                };
                                                let result = rt2
                                                    .block_on(runner2.ask_side(
                                                        sid2.as_deref(),
                                                        &root2,
                                                        model2.as_deref(),
                                                        variant2.as_deref(),
                                                        &q,
                                                        tokio_util::sync::CancellationToken::new(),
                                                    ))
                                                    .map_err(|e| e.to_string());
                                                let _ = tx.send(BgDone::Side(result));
                                            });
                                            spawn_bg!("btw", rx, handle);
                                            transcript.push(format!("[side?] {args}"));
                                        }
                                    }
                                    "recap" => {
                                        if let Some(sid) = current_session.clone() {
                                            let runner2 = ensure_runner(
                                                &mut runner,
                                                &db,
                                                &paths,
                                                &cfg,
                                                &auth_snapshot,
                                            );
                                            let model2 = model.clone();
                                            let (tx, rx) = mpsc::channel();
                                            let handle = std::thread::spawn(move || {
                                                let rt2 = match shared_runtime() {
                                                    Ok(rt2) => rt2,
                                                    Err(e) => {
                                                        let _ = tx.send(BgDone::Recap(Err(
                                                            format!("cannot start runtime: {e}"),
                                                        )));
                                                        return;
                                                    }
                                                };
                                                let result = rt2
                                                    .block_on(runner2.recap(
                                                        &sid,
                                                        model2.as_deref(),
                                                        tokio_util::sync::CancellationToken::new(),
                                                    ))
                                                    .map_err(|e| e.to_string());
                                                let _ = tx.send(BgDone::Recap(result));
                                            });
                                            spawn_bg!("recap", rx, handle);
                                            transcript.push("summarizing session...".into());
                                        } else {
                                            transcript.push("no active session to recap".into());
                                        }
                                    }
                                    "plan" => {
                                        apply_collab_mode_change(
                                            freedas_session::interactive::CollaborationMode::Plan,
                                            &mut collab_mode,
                                            &mut agent,
                                            &mut last_non_plan_agent,
                                        );
                                        transcript.push(format!(
                                            "agent -> {agent} (mode: {})",
                                            collab_mode.label()
                                        ));
                                        if !args.is_empty() {
                                            transcript.push_user(args.to_string());
                                            run_prompt!(args, auto);
                                        }
                                    }
                                    "ps" => {
                                        let procs = freedas_tools::bg::list_processes(None);
                                        if procs.is_empty() {
                                            transcript
                                                .push("no running background processes".into());
                                        } else {
                                            for p in procs {
                                                let state = if p.running {
                                                    "running".to_string()
                                                } else {
                                                    format!("exited({})", p.exit_code.unwrap_or(-1))
                                                };
                                                let pid = p
                                                    .pid
                                                    .map(|v| v.to_string())
                                                    .unwrap_or_else(|| "-".into());
                                                transcript.push(format!(
                                                    "· {} pid={} [{}] {}",
                                                    p.id,
                                                    pid,
                                                    state,
                                                    one_line(&p.command, 72)
                                                ));
                                            }
                                        }
                                    }
                                    "stop" | "clean" => {
                                        if let Some(token) = review_cancel.as_ref() {
                                            token.cancel();
                                        }
                                        for job in &bg_jobs {
                                            if let Some(token) = &job.cancel {
                                                token.cancel();
                                            }
                                        }
                                        let count = freedas_tools::bg::stop_all_blocking(None);
                                        transcript.push(format!(
                                            "stopped {count} background process(es)"
                                        ));
                                    }
                                    "hooks" => {
                                        let reg = freedas_session::hooks::HookRegistry::load(
                                            &paths.config_dir,
                                            &project_root,
                                            cfg.trust_project_code,
                                            cfg.hooks_enabled,
                                        );
                                        if reg.entries().is_empty() {
                                            transcript.push(format!(
                                                "hooks: none configured (hooks_enabled={})",
                                                cfg.hooks_enabled
                                            ));
                                        } else {
                                            for e in reg.entries() {
                                                let status =
                                                    if e.active { "active" } else { "blocked" };
                                                let matcher = e.matcher.as_deref().unwrap_or("*");
                                                transcript.push(format!(
                                                    "· {} [{}] ({status}) {} -> {}",
                                                    e.event,
                                                    matcher,
                                                    e.source,
                                                    one_line(&e.command, 64)
                                                ));
                                            }
                                        }
                                    }
                                    "memories" | "memory" => {
                                        push_memories_info(&db, &project_id, args, &mut transcript);
                                    }
                                    "plugins" | "plugin" => {
                                        push_plugins_info(
                                            &paths,
                                            &project_root,
                                            &cfg,
                                            args,
                                            &mut transcript,
                                        );
                                    }
                                    "warnings" => {
                                        if args.trim().eq_ignore_ascii_case("clear") {
                                            retained_warnings.clear();
                                            last_error = None;
                                            transcript.push("warnings cleared".into());
                                        } else {
                                            push_warnings_info(
                                                &retained_warnings,
                                                last_error.as_deref(),
                                                &mut transcript,
                                            );
                                        }
                                    }
                                    "presets" | "preset" => match parse_presets_command(args) {
                                        Ok(PresetsAction::OpenOrList) => {
                                            if cfg.tui.presets.is_empty() {
                                                for line in format_presets_lines(&cfg.tui.presets) {
                                                    transcript.push(line);
                                                }
                                            } else {
                                                composer.set("/presets ".to_string());
                                                slash_dismissed = None;
                                                slash_selected = 0;
                                                slash_scroll = 0;
                                            }
                                        }
                                        Ok(PresetsAction::List) => {
                                            for line in format_presets_lines(&cfg.tui.presets) {
                                                transcript.push(line);
                                            }
                                        }
                                        Ok(PresetsAction::Save { name, body }) => {
                                            let path = format!("tui.presets.{name}");
                                            let val = serde_json::Value::String(body.to_string());
                                            match save_setting_with(&paths, &load_opts, &path, val)
                                            {
                                                Ok((next, next_layers)) => {
                                                    reload_into_with_quota(
                                                        &mut cfg,
                                                        &mut layers,
                                                        &mut runner,
                                                        &paths,
                                                        &db,
                                                        &auth_snapshot,
                                                        &mut quota_status_summary,
                                                        next,
                                                        next_layers,
                                                    );
                                                    slash_arg_cache.invalidate();
                                                    transcript
                                                        .push(format!("preset '{name}' saved"));
                                                }
                                                Err(e) => {
                                                    cfg.tui
                                                        .presets
                                                        .insert(name.to_string(), body.to_string());
                                                    slash_arg_cache.invalidate();
                                                    transcript.push(format!(
                                                        "preset '{name}' saved (session only: {e})"
                                                    ));
                                                }
                                            }
                                        }
                                        Ok(PresetsAction::Delete { name }) => {
                                            if !cfg.tui.presets.contains_key(name) {
                                                transcript.push(format!("unknown preset '{name}'"));
                                            } else {
                                                let path = format!("tui.presets.{name}");
                                                match save_setting_with(
                                                    &paths,
                                                    &load_opts,
                                                    &path,
                                                    serde_json::Value::Null,
                                                ) {
                                                    Ok((next, next_layers)) => {
                                                        reload_into_with_quota(
                                                            &mut cfg,
                                                            &mut layers,
                                                            &mut runner,
                                                            &paths,
                                                            &db,
                                                            &auth_snapshot,
                                                            &mut quota_status_summary,
                                                            next,
                                                            next_layers,
                                                        );
                                                        slash_arg_cache.invalidate();
                                                        transcript.push(format!(
                                                            "preset '{name}' deleted"
                                                        ));
                                                    }
                                                    Err(e) => {
                                                        cfg.tui.presets.remove(name);
                                                        slash_arg_cache.invalidate();
                                                        transcript.push(format!(
                                                                "preset '{name}' deleted (session only: {e})"
                                                            ));
                                                    }
                                                }
                                            }
                                        }
                                        Ok(PresetsAction::Load { name }) => {
                                            if let Some(body) = cfg.tui.presets.get(name) {
                                                composer.set(body.clone());
                                                slash_dismissed = None;
                                                file_dismissed = None;
                                                skill_dismissed = None;
                                                transcript.push(format!(
                                                    "preset '{name}' loaded into composer"
                                                ));
                                            } else {
                                                transcript.push(format!(
                                                        "unknown preset '{name}' (run /presets list to inspect saved presets)"
                                                    ));
                                            }
                                        }
                                        Err(msg) => transcript.push(msg),
                                    },
                                    "statusline" => {
                                        if args.trim().is_empty() {
                                            transcript.push(format!(
                                                "statusline: {}",
                                                format_statusline_summary(
                                                    cfg.tui.statusline.as_deref()
                                                )
                                            ));
                                            let names: Vec<&str> = view::STATUSLINE_ITEMS
                                                .iter()
                                                .map(|(k, _)| *k)
                                                .collect();
                                            transcript.push(format!(
                                                "items: {} (usage: /statusline <items|default|off>)",
                                                names.join(", ")
                                            ));
                                        } else {
                                            match parse_statusline_args(args) {
                                                Ok(parsed) => {
                                                    let val = parsed
                                                        .as_ref()
                                                        .map(|items| serde_json::json!(items))
                                                        .unwrap_or(serde_json::Value::Null);
                                                    let label = format_statusline_summary(
                                                        parsed.as_deref(),
                                                    );
                                                    match save_setting_with(
                                                        &paths,
                                                        &load_opts,
                                                        "tui.statusline",
                                                        val,
                                                    ) {
                                                        Ok((next, next_layers)) => {
                                                            reload_into_with_quota(
                                                                &mut cfg,
                                                                &mut layers,
                                                                &mut runner,
                                                                &paths,
                                                                &db,
                                                                &auth_snapshot,
                                                                &mut quota_status_summary,
                                                                next,
                                                                next_layers,
                                                            );
                                                            transcript.push(format!(
                                                                "statusline -> {label}"
                                                            ));
                                                        }
                                                        Err(e) => {
                                                            cfg.tui.statusline = parsed;
                                                            quota_status_summary =
                                                                refresh_quota_status_summary(
                                                                    &db, &cfg,
                                                                );
                                                            transcript.push(format!(
                                                                "statusline -> {label} (session only: {e})"
                                                            ));
                                                        }
                                                    }
                                                }
                                                Err(msg) => transcript.push(msg),
                                            }
                                        }
                                    }
                                    "skills" | "skill" => {
                                        let cmds = ensure_commands(
                                            &mut commands,
                                            &project_root,
                                            &paths,
                                            &cfg.skills,
                                            cfg.trust_project_code,
                                        );
                                        let rows = skill_rows(cmds);
                                        match prepare_skills_command(args, &rows) {
                                            Ok(next_draft) => {
                                                composer.set(next_draft);
                                                skill_dismissed = None;
                                                slash_dismissed = None;
                                                skill_selected = 0;
                                                skill_scroll = 0;
                                            }
                                            Err(lines) => {
                                                for line in lines {
                                                    transcript.push(line);
                                                }
                                            }
                                        }
                                    }
                                    "mention" => {
                                        composer.set(prepare_mention_draft(args));
                                        file_dismissed = None;
                                        slash_dismissed = None;
                                        file_selected = 0;
                                        file_scroll = 0;
                                    }
                                    "pwd" => {
                                        transcript
                                            .push(format!("{} ({branch})", project_root.display()));
                                    }
                                    "cd" => {
                                        if args.is_empty() {
                                            transcript.push(format!(
                                                "{} (usage: /cd <path>)",
                                                project_root.display()
                                            ));
                                        } else {
                                            let candidate =
                                                resolve_cd_target(&project_root, &paths.home, args);
                                            match candidate.canonicalize() {
                                                Ok(target) if target.is_dir() => {
                                                    match switch_project_context(
                                                        ProjectSwitchCtx {
                                                            db: &db,
                                                            load_opts: &load_opts,
                                                            auth_snapshot: &auth_snapshot,
                                                            project_root: &mut project_root,
                                                            paths: &mut paths,
                                                            project_id: &mut project_id,
                                                            cfg: &mut cfg,
                                                            layers: &mut layers,
                                                            runner: &mut runner,
                                                            vim_mode: &mut vim_mode,
                                                            branch: &mut branch,
                                                            commands: &mut commands,
                                                            slash_items: &mut slash_items,
                                                            skill_items: &mut skill_items,
                                                            help_text: &mut help_text,
                                                            slash_arg_cache: &mut slash_arg_cache,
                                                            file_items: &mut file_items,
                                                            file_index_rev: &mut file_index_rev,
                                                            file_index_rx: &mut file_index_rx,
                                                            file_index_started:
                                                                &mut file_index_started,
                                                            current_session: &mut current_session,
                                                            last_message: &mut last_message,
                                                            last_prompt: &mut last_prompt,
                                                            context_pct: &mut context_pct,
                                                            last_error: &mut last_error,
                                                            history: &mut history,
                                                            history_loaded: &mut history_loaded,
                                                            history_pos: &mut history_pos,
                                                            history_draft: &mut history_draft,
                                                            usage: &mut usage,
                                                            quota_status_summary:
                                                                &mut quota_status_summary,
                                                            transcript: &mut transcript,
                                                            tail_mark: &mut tail_mark,
                                                            scroll: &mut scroll,
                                                            session_rules: &session_rules,
                                                            session_goal: &mut session_goal,
                                                            disabled_mcps: &mut disabled_mcps,
                                                            transcript_selection:
                                                                &mut transcript_selection,
                                                        },
                                                        target,
                                                    ) {
                                                        Ok(()) => {
                                                            transcript.push(format!(
                                                                "cwd -> {} ({branch})",
                                                                project_root.display()
                                                            ));
                                                        }
                                                        Err(e) => transcript
                                                            .push_error(format!("cd failed: {e}")),
                                                    }
                                                }
                                                Ok(_) => transcript.push(format!(
                                                    "not a directory: {}",
                                                    candidate.display()
                                                )),
                                                Err(e) => transcript.push(format!(
                                                    "cannot open {}: {e}",
                                                    candidate.display()
                                                )),
                                            }
                                        }
                                    }
                                    "archive" => {
                                        let target = if args.trim().is_empty() {
                                            current_session.clone().ok_or_else(|| {
                                                "no active session to archive".to_string()
                                            })
                                        } else {
                                            resolve_tui_session(&db, &project_id, args, None)
                                                .map(|s| s.id)
                                        };
                                        match target {
                                            Ok(sid) => match db.set_session_archived(&sid, true) {
                                                Ok(true) => {
                                                    if current_session.as_deref()
                                                        == Some(sid.as_str())
                                                    {
                                                        clear_session_state(session_ctx!());
                                                    } else {
                                                        slash_arg_cache.invalidate();
                                                    }
                                                    transcript.push(format!(
                                                        "archived {sid} (restore with `freedas session unarchive {sid}`)"
                                                    ));
                                                }
                                                Ok(false) => transcript
                                                    .push(format!("session not found: {sid}")),
                                                Err(e) => transcript
                                                    .push_error(format!("archive failed: {e}")),
                                            },
                                            Err(msg) => transcript.push(msg),
                                        }
                                    }
                                    "unarchive" => {
                                        let target = if args.trim().is_empty() {
                                            current_session.clone().ok_or_else(|| {
                                                "usage: /unarchive <session-id|title>".to_string()
                                            })
                                        } else {
                                            resolve_tui_session(&db, &project_id, args, Some(true))
                                                .map(|s| s.id)
                                        };
                                        match target {
                                            Ok(sid) => match db.unarchive_session(&sid) {
                                                Ok(true) => {
                                                    slash_arg_cache.invalidate();
                                                    transcript.push(format!("unarchived {sid}"))
                                                }
                                                Ok(false) => transcript
                                                    .push(format!("session not found: {sid}")),
                                                Err(e) => transcript
                                                    .push_error(format!("unarchive failed: {e}")),
                                            },
                                            Err(msg) => transcript.push(msg),
                                        }
                                    }
                                    "delete" => {
                                        let target = if args.trim().is_empty() {
                                            current_session.clone().ok_or_else(|| {
                                                "no active session to delete".to_string()
                                            })
                                        } else {
                                            resolve_tui_session(&db, &project_id, args, None)
                                                .map(|s| s.id)
                                        };
                                        match target {
                                            Ok(sid) => match db.delete_session(&sid) {
                                                Ok(_) => {
                                                    if current_session.as_deref()
                                                        == Some(sid.as_str())
                                                    {
                                                        clear_session_state(session_ctx!());
                                                    } else {
                                                        slash_arg_cache.invalidate();
                                                    }
                                                    transcript.push(format!("deleted {sid}"));
                                                }
                                                Err(e) => transcript
                                                    .push_error(format!("delete failed: {e}")),
                                            },
                                            Err(msg) => transcript.push(msg),
                                        }
                                    }
                                    "worktree" => {
                                        let wt_name = if args.is_empty() {
                                            format!("wt-{}", freedas_core::paths::now_ms() / 1000)
                                        } else {
                                            args.to_string()
                                        };
                                        let data_dir = paths.data_dir.clone();
                                        let pid = project_id.clone();
                                        let cwd = project_root.clone();
                                        let (tx, rx) = mpsc::channel();
                                        let handle = std::thread::spawn(move || {
                                            let result = create_worktree_sync(
                                                &data_dir, &pid, &wt_name, &cwd,
                                            );
                                            let _ = tx.send(BgDone::Worktree(result));
                                        });
                                        spawn_bg!("worktree", rx, handle);
                                        transcript.push("creating git worktree...".into());
                                    }
                                    "theme" => {
                                        if args.is_empty() {
                                            transcript.push(format!(
                                                "theme: {} (available: dark, light, high-contrast, mono)",
                                                style::current_theme()
                                            ));
                                        } else if let Some(canonical) = style::set_theme(args) {
                                            match save_setting_with(
                                                &paths,
                                                &load_opts,
                                                "theme",
                                                serde_json::json!(canonical),
                                            ) {
                                                Ok((next, next_layers)) => {
                                                    reload_into_with_quota(
                                                        &mut cfg,
                                                        &mut layers,
                                                        &mut runner,
                                                        &paths,
                                                        &db,
                                                        &auth_snapshot,
                                                        &mut quota_status_summary,
                                                        next,
                                                        next_layers,
                                                    );
                                                    transcript
                                                        .push(format!("theme -> {canonical}"));
                                                }
                                                Err(e) => transcript.push(format!(
                                                    "theme -> {canonical} (session only: {e})"
                                                )),
                                            }
                                        } else {
                                            transcript.push(format!(
                                                "unknown theme `{args}` (use: dark, light, high-contrast, mono)"
                                            ));
                                        }
                                    }
                                    "vim" => {
                                        vim_mode = !vim_mode;
                                        vim_normal = false;
                                        vim_pending_d = false;
                                        let state = if vim_mode { "on" } else { "off" };
                                        match save_setting_with(
                                            &paths,
                                            &load_opts,
                                            "vim_mode",
                                            serde_json::json!(vim_mode),
                                        ) {
                                            Ok((next, next_layers)) => {
                                                reload_into_with_quota(
                                                    &mut cfg,
                                                    &mut layers,
                                                    &mut runner,
                                                    &paths,
                                                    &db,
                                                    &auth_snapshot,
                                                    &mut quota_status_summary,
                                                    next,
                                                    next_layers,
                                                );
                                                transcript.push(format!("vim mode: {state}"));
                                            }
                                            Err(_) => transcript
                                                .push(format!("vim mode: {state} (session only)")),
                                        }
                                    }
                                    "goal" => {
                                        if args.is_empty() {
                                            match &session_goal {
                                                Some(g) => transcript.push(format!("goal: {g}")),
                                                None => transcript.push(
                                                    "no session goal set (usage: /goal <text> | /goal clear)"
                                                        .into(),
                                                ),
                                            }
                                        } else if args.eq_ignore_ascii_case("clear")
                                            || args.eq_ignore_ascii_case("off")
                                        {
                                            session_goal = None;
                                            transcript.push("session goal cleared".into());
                                        } else {
                                            session_goal = Some(args.to_string());
                                            transcript.push(format!("goal set: {args}"));
                                        }
                                    }
                                    "debug-config" => {
                                        transcript
                                            .push("Config layers (lowest to highest):".into());
                                        for layer in &layers {
                                            transcript.push(format!(
                                                "· [{}] {} ({})",
                                                layer.layer, layer.source, layer.status
                                            ));
                                        }
                                        transcript.push(format!(
                                            "profile={} overrides={} sandbox={}/{} writable_roots={}",
                                            opts.profile
                                                .as_deref()
                                                .or(cfg.profile.as_deref())
                                                .unwrap_or("default"),
                                            opts.config_overrides.len(),
                                            cfg.sandbox.mode,
                                            cfg.sandbox.policy,
                                            cfg.sandbox.writable_roots.len()
                                        ));
                                        let reg = freedas_session::hooks::HookRegistry::load(
                                            &paths.config_dir,
                                            &project_root,
                                            cfg.trust_project_code,
                                            cfg.hooks_enabled,
                                        );
                                        let rules_n = freedas_tools::execpolicy::load_for_project(
                                            &paths.config_dir,
                                            &project_root,
                                        )
                                        .map(|p| p.rules.len())
                                        .unwrap_or(0);
                                        transcript.push(format!(
                                            "hooks_enabled={} hooks={} execpolicy_rules={} mcp_defer_threshold={} vim_mode={}",
                                            cfg.hooks_enabled,
                                            reg.entries().len(),
                                            rules_n,
                                            cfg.mcp_defer_threshold,
                                            vim_mode
                                        ));
                                    }
                                    "exit" | "quit" | "q" => break,
                                    other => {
                                        let custom_cmd = ensure_commands(
                                            &mut commands,
                                            &project_root,
                                            &paths,
                                            &cfg.skills,
                                            cfg.trust_project_code,
                                        )
                                        .iter()
                                        .find(|c| c.name == other)
                                        .cloned();
                                        if let Some(c) = custom_cmd {
                                            let body = freedas_skill::expand_args(
                                                &c.body.clone().unwrap_or_default(),
                                                args,
                                            );
                                            let prev = agent.clone();
                                            let prev_model = model.clone();
                                            if let Some(a) = &c.agent {
                                                // Frontmatter routing must
                                                // resolve; an unknown id gets
                                                // dropped, not applied.
                                                if freedas_agent::find(
                                                    &freedas_agent::merged_agents(
                                                        &project_root,
                                                        cfg.trust_project_code,
                                                    ),
                                                    a,
                                                )
                                                .is_some()
                                                {
                                                    agent = a.clone();
                                                } else {
                                                    transcript.push(format!(
                                                        "! /{other}: unknown agent '{a}' ignored"
                                                    ));
                                                }
                                            }
                                            if let Some(m) = &c.model {
                                                let resolved = normalize_model_arg(m);
                                                match freedas_core::config::check_model(
                                                    resolved.as_ref(),
                                                ) {
                                                    Ok(()) => model = Some(resolved.into_owned()),
                                                    Err(_) => transcript.push(format!(
                                                        "! /{other}: invalid model '{m}' ignored"
                                                    )),
                                                }
                                            }
                                            // subtask runs the expanded body under the
                                            // general subagent instead of in-session.
                                            let body = if c.subtask {
                                                format!(
                                                    "Use the task tool to run this under the general agent: {body}"
                                                )
                                            } else {
                                                body
                                            };
                                            transcript.push_user(format!("/{other}"));
                                            run_prompt!(body, auto);
                                            agent = prev;
                                            model = prev_model;
                                        } else {
                                            transcript.push(format!(
                                                "unknown command: /{other} (try /help)"
                                            ));
                                        }
                                    }
                                }
                                commands = None;
                                slash_items = None;
                                skill_items = None;
                                slash_arg_cache.invalidate();
                                help_text = None;
                                continue;
                            }
                            if let Some(raw_cmd) = prompt.strip_prefix('!') {
                                let cmd = raw_cmd.trim().to_string();
                                if cmd.is_empty() {
                                    continue;
                                }
                                #[derive(Debug)]
                                struct InteractiveToolApprover(
                                    Arc<dyn freedas_session::interactive::InteractiveApprover>,
                                );
                                impl freedas_tools::PermissionApprover for InteractiveToolApprover {
                                    fn ask(
                                        &self,
                                        action: &str,
                                        resource: &str,
                                    ) -> freedas_tools::PermissionReply
                                    {
                                        self.ask_preview(action, resource, None)
                                    }
                                    fn ask_preview(
                                        &self,
                                        action: &str,
                                        resource: &str,
                                        preview: Option<&str>,
                                    ) -> freedas_tools::PermissionReply
                                    {
                                        self.ask_preview_with_feedback(action, resource, preview).0
                                    }
                                    fn ask_preview_with_feedback(
                                        &self,
                                        action: &str,
                                        resource: &str,
                                        preview: Option<&str>,
                                    ) -> (freedas_tools::PermissionReply, Option<String>)
                                    {
                                        let req =
                                            freedas_session::interactive::PermissionRequest::new(
                                                action, resource, preview,
                                            );
                                        let decision = self.0.ask_permission(&req);
                                        let fb = decision.feedback().map(str::to_string);
                                        (decision.as_reply(), fb)
                                    }
                                    fn ask_question(
                                        &self,
                                        prompt: &freedas_tools::QuestionPrompt,
                                    ) -> freedas_tools::QuestionReply
                                    {
                                        self.0.ask_question(prompt)
                                    }
                                }
                                let tool_ctx = freedas_tools::ToolContext {
                                    session_id: current_session
                                        .clone()
                                        .unwrap_or_else(|| "tui-shell".into()),
                                    project_root: project_root.clone(),
                                    cwd: project_root.clone(),
                                    config: cfg.clone(),
                                    agent_rules: Vec::new(),
                                    auto,
                                    manual,
                                    read_hashes: Default::default(),
                                    sandbox: tui_sandbox_enabled(&cfg),
                                    session_rules: session_rules.clone(),
                                    bypass: false,
                                    plans_dir: Some(paths.plans_dir()),
                                    approver: Some(Arc::new(InteractiveToolApprover(
                                        interactive_approver.clone(),
                                    ))),
                                    db: Some(db.clone()),
                                    project_id: Some(project_id.clone()),
                                    prefetch: None,
                                };
                                let cmd_for_worker = cmd.clone();
                                let exec_id = next_shell_id;
                                next_shell_id = next_shell_id.wrapping_add(1).max(1);
                                transcript.start_exec(exec_id, cmd.clone());
                                let shell_token = tokio_util::sync::CancellationToken::new();
                                let worker_token = shell_token.clone();
                                let chunk_tx = shell_chunk_tx.clone();
                                let sink: freedas_tools::BashStreamSink = Arc::new(move |chunk| {
                                    let _ = chunk_tx.send((exec_id, chunk));
                                });
                                let (tx, rx) = mpsc::channel();
                                let handle = std::thread::spawn(move || {
                                    let rt2 = match shared_runtime() {
                                        Ok(rt2) => rt2,
                                        Err(e) => {
                                            let _ = tx.send(BgDone::Shell {
                                                id: exec_id,
                                                cmd: cmd_for_worker,
                                                exit_code: None,
                                                cancelled: false,
                                                result: Err(format!("cannot start runtime: {e}")),
                                            });
                                            return;
                                        }
                                    };
                                    let bash = freedas_tools::Bash;
                                    let args = serde_json::json!({"command": cmd_for_worker});
                                    match rt2.block_on(bash.execute_streaming(
                                        &args,
                                        &tool_ctx,
                                        Some(worker_token.clone()),
                                        Some(sink),
                                    )) {
                                        Ok(out) => {
                                            let exit_code = out
                                                .metadata
                                                .get("exit")
                                                .and_then(|v| v.as_i64())
                                                .map(|n| n as i32);
                                            let _ = tx.send(BgDone::Shell {
                                                id: exec_id,
                                                cmd: cmd_for_worker,
                                                exit_code,
                                                cancelled: false,
                                                result: Ok(out.content),
                                            });
                                        }
                                        Err(freedas_core::FreedasError::Cancelled) => {
                                            let _ = tx.send(BgDone::Shell {
                                                id: exec_id,
                                                cmd: cmd_for_worker,
                                                exit_code: None,
                                                cancelled: true,
                                                result: Ok(String::new()),
                                            });
                                        }
                                        Err(e) => {
                                            let cancelled = worker_token.is_cancelled();
                                            let _ = tx.send(BgDone::Shell {
                                                id: exec_id,
                                                cmd: cmd_for_worker,
                                                exit_code: None,
                                                cancelled,
                                                result: Err(e.to_string()),
                                            });
                                        }
                                    }
                                });
                                spawn_bg!("shell", rx, handle, shell_token);
                                continue;
                            }
                            for warn in check_at_mention_warnings(&project_root, &prompt) {
                                push_retained_warning(&mut retained_warnings, warn.clone());
                                transcript.push(warn);
                            }
                            transcript
                                .push_user(user_prompt_display(&prompt, pending_run_images.len()));
                            let cmds_slice = if prompt.contains('$') {
                                ensure_commands(
                                    &mut commands,
                                    &project_root,
                                    &paths,
                                    &cfg.skills,
                                    cfg.trust_project_code,
                                )
                            } else {
                                commands.as_deref().unwrap_or(&[])
                            };
                            let expanded = expand_skill_mentions(&prompt, cmds_slice);
                            run_prompt!(expanded, auto, pending_run_images);
                        }
                        KeyCode::Backspace => {
                            if alt {
                                composer.delete_word();
                                prune_composer_draft(
                                    &composer,
                                    &mut large_pastes,
                                    &mut attached_images,
                                    &mut shell_mode,
                                );
                            } else {
                                composer_backspace(
                                    &mut composer,
                                    &mut large_pastes,
                                    &mut attached_images,
                                    &mut shell_mode,
                                );
                            }
                        }
                        KeyCode::Delete => {
                            composer_delete(
                                &mut composer,
                                &mut large_pastes,
                                &mut attached_images,
                                &mut shell_mode,
                            );
                        }
                        KeyCode::Left | KeyCode::Right => {
                            apply_composer_horizontal_key(&mut composer, key);
                        }
                        KeyCode::Home => {
                            if ctrl || (composer.is_empty() && scroll > 0) {
                                // `scroll` counts rendered lines back from the
                                // tail; the draw clamps it to the pane.
                                scroll = u16::MAX;
                            } else {
                                composer.home();
                            }
                        }
                        KeyCode::End => {
                            if ctrl || (composer.is_empty() && scroll > 0) {
                                scroll = 0;
                            } else {
                                composer.end();
                            }
                        }
                        KeyCode::Esc => {
                            // Pending offers win, then the live run/shell, then the draft,
                            // then the two-press backtrack / recall menu.
                            let armed = esc_armed.take().is_some_and(|t| t.elapsed() < ARMED);
                            let cancel_shell = |jobs: &[BgJob]| -> bool {
                                let mut did = false;
                                for job in jobs {
                                    if job.tag == "shell"
                                        && let Some(token) = &job.cancel
                                        && !token.is_cancelled()
                                    {
                                        token.cancel();
                                        did = true;
                                    }
                                }
                                did
                            };
                            if pending_sync.take().is_some() {
                                transcript.push("import cancelled".into());
                            } else if pending_login.is_some()
                                || pending_login_prompt.is_some()
                                || pending_login_manual.is_some()
                            {
                                cancel_pending_login(
                                    &mut pending_login,
                                    &mut pending_login_prompt,
                                    &mut pending_login_manual,
                                    &login_cancel,
                                    &mut login_generation,
                                    &mut composer,
                                    &mut paste_burst,
                                    &mut large_pastes,
                                    &mut attached_images,
                                    &mut shell_mode,
                                    &mut history_pos,
                                    &mut transcript,
                                );
                                history_draft = None;
                                pending_initial_submit = false;
                                deferred_startup_extra = None;
                            } else if running {
                                if let Some(token) = &cancel {
                                    token.cancel();
                                }
                                activity = "interrupting".to_string();
                            } else if cancel_shell(&bg_jobs) {
                                transcript.push("cancelling command...".into());
                            } else if transcript_selection.is_active() {
                                transcript_selection.clear();
                            } else if vim_mode && !vim_normal {
                                vim_normal = true;
                                vim_pending_d = false;
                            } else if !composer.is_empty()
                                || paste_burst.is_active()
                                || shell_mode
                                || !attached_images.is_empty()
                                || !large_pastes.is_empty()
                            {
                                clear_composer_draft(
                                    &mut composer,
                                    &mut paste_burst,
                                    &mut large_pastes,
                                    &mut attached_images,
                                    &mut shell_mode,
                                );
                                history_pos = None;
                                history_draft = None;
                            } else if armed {
                                let entries = collect_backtrack_entries(
                                    &db,
                                    current_session.as_deref(),
                                    last_prompt.as_deref(),
                                );
                                backtrack =
                                    BacktrackState::open(entries, current_session.is_some());
                            } else if last_prompt.is_some()
                                || (current_session.is_some() && last_message.is_some())
                            {
                                esc_armed = Some(Instant::now());
                            }
                        }
                        KeyCode::Up if alt => {
                            let _ = restore_queued_or_steered_prompt(
                                &mut queue,
                                &steer_queue,
                                &mut composer,
                                &mut attached_images,
                                &mut shell_mode,
                            );
                        }
                        KeyCode::Up => {
                            if composer.move_visual_up(last_frame_width) {
                                // Visual-row cursor stays within draft before cycling history.
                            } else {
                                ensure_prompt_history_loaded(
                                    &db,
                                    &project_id,
                                    &mut history,
                                    &mut history_loaded,
                                );
                                step_prompt_history_up(
                                    &history,
                                    &mut history_pos,
                                    &mut history_draft,
                                    &mut composer,
                                    &mut shell_mode,
                                );
                            }
                        }
                        KeyCode::Down => {
                            if composer.move_visual_down(last_frame_width) {
                                // Visual-row cursor stays within draft before cycling history.
                            } else {
                                step_prompt_history_down(
                                    &history,
                                    &mut history_pos,
                                    &mut history_draft,
                                    &mut composer,
                                    &mut shell_mode,
                                );
                            }
                        }
                        KeyCode::PageUp => scroll = scroll.saturating_add(5),
                        KeyCode::PageDown => scroll = scroll.saturating_sub(5),
                        KeyCode::BackTab => {
                            let next_mode = match collab_mode {
                                freedas_session::interactive::CollaborationMode::Default => {
                                    freedas_session::interactive::CollaborationMode::Plan
                                }
                                freedas_session::interactive::CollaborationMode::Plan => {
                                    freedas_session::interactive::CollaborationMode::Default
                                }
                            };
                            apply_collab_mode_change(
                                next_mode,
                                &mut collab_mode,
                                &mut agent,
                                &mut last_non_plan_agent,
                            );
                            transcript
                                .push(format!("mode -> {} (agent: {agent})", collab_mode.label()));
                        }
                        KeyCode::Tab => {
                            if running {
                                let draft = composer.text().trim();
                                if !draft.starts_with('/')
                                    && (!draft.is_empty() || !attached_images.is_empty())
                                {
                                    let raw = composer.take_trimmed();
                                    let (queued_text, queued_images) = finalize_submission(
                                        &raw,
                                        &mut large_pastes,
                                        &mut attached_images,
                                    );
                                    if !queued_text.is_empty() || !queued_images.is_empty() {
                                        shell_mode = false;
                                        history_pos = None;
                                        history_draft = None;
                                        queue.push_back(QueuedPrompt {
                                            session_id: current_session.clone(),
                                            text: queued_text,
                                            images: queued_images,
                                        });
                                    }
                                }
                                continue;
                            }
                            if !tab_cycles_agent(composer.text()) {
                                continue;
                            }
                            let agents: Vec<String> =
                                primary_agents(&project_root, cfg.trust_project_code)
                                    .into_iter()
                                    .map(|a| a.id)
                                    .collect();
                            if !agents.is_empty() {
                                let next = match agents.iter().position(|a| a == &agent) {
                                    Some(i) => (i + 1) % agents.len(),
                                    None => 0,
                                };
                                apply_agent_change(
                                    agents[next].clone(),
                                    &mut collab_mode,
                                    &mut agent,
                                    &mut last_non_plan_agent,
                                );
                                transcript.push(format!(
                                    "agent -> {agent} (mode: {})",
                                    collab_mode.label()
                                ));
                            }
                        }
                        KeyCode::F(1) => {
                            shortcuts_open = true;
                            shortcuts_scroll = 0;
                        }
                        KeyCode::Char('p') if ctrl => {
                            help_open = true;
                            help_scroll = 0;
                        }
                        KeyCode::Char('h') if ctrl => {
                            composer_backspace(
                                &mut composer,
                                &mut large_pastes,
                                &mut attached_images,
                                &mut shell_mode,
                            );
                        }
                        KeyCode::Char('a') if ctrl => composer.home(),
                        KeyCode::Char('e') if ctrl => composer.end(),
                        KeyCode::Char('b') if alt => composer.word_backward(),
                        KeyCode::Char('f') if alt => composer.word_forward(),
                        KeyCode::Char('g') if ctrl => {
                            edit_in_editor(
                                terminal,
                                requested_alt_screen,
                                alt_screen,
                                term_guard.mouse_captured,
                                &mut composer,
                                &mut large_pastes,
                                &mut attached_images,
                                &mut shell_mode,
                                &mut transcript,
                            );
                        }
                        KeyCode::Char('k') if ctrl => {
                            if composer.is_empty() {
                                if running {
                                    transcript
                                        .push("session switching waits for the current run".into());
                                } else {
                                    sessions_picker = Some(sessions_picker::SessionsPicker::open(
                                        &db,
                                        &project_id,
                                        project_root.clone(),
                                        sessions_picker::SessionsPickerOptions {
                                            scope: sessions_picker::PickerScope::Repo,
                                            fork_on_pick: false,
                                            current_session_id: current_session.clone(),
                                            ..Default::default()
                                        },
                                    ));
                                }
                            } else {
                                composer.kill_to_end();
                                prune_composer_draft(
                                    &composer,
                                    &mut large_pastes,
                                    &mut attached_images,
                                    &mut shell_mode,
                                );
                            }
                        }
                        KeyCode::Char('l') if ctrl => {
                            open_models_picker!(true);
                        }
                        KeyCode::Char('o') if ctrl => {
                            picker = Some(open_picker(
                                popup::Kind::Agents,
                                &paths,
                                &project_root,
                                &cfg,
                                &disabled_mcps,
                                &agent,
                                model.as_deref(),
                                &auth_snapshot,
                            ));
                        }
                        KeyCode::Char('m') if alt => {
                            picker = Some(open_picker(
                                popup::Kind::Mcp,
                                &paths,
                                &project_root,
                                &cfg,
                                &disabled_mcps,
                                &agent,
                                model.as_deref(),
                                &auth_snapshot,
                            ));
                        }
                        KeyCode::Char('v') if ctrl || alt => {
                            let clip_dir = paths.cache_dir.join("clipboard-images");
                            match clipboard::paste_image_from_clipboard(&clip_dir) {
                                Ok(Some(img_path)) => {
                                    let added = attach_images_to_composer(
                                        &mut composer,
                                        &mut attached_images,
                                        vec![img_path],
                                    );
                                    if added > 0 {
                                        if let Some(badge) = attached_images.badge() {
                                            transcript.push(format!("attached {badge}"));
                                        } else {
                                            transcript.push("attached clipboard image".into());
                                        }
                                    } else {
                                        transcript.push(format!(
                                            "image limit reached (max {})",
                                            freedas_provider::MAX_IMAGE_COUNT
                                        ));
                                    }
                                }
                                Ok(None) => {
                                    transcript.push(
                                        "clipboard has no image (use terminal paste for text)"
                                            .into(),
                                    );
                                }
                                Err(e) => transcript.push_error(e),
                            }
                        }
                        KeyCode::Char('y') if ctrl => {
                            copy_transcript_target_with(&mut transcript, "last", copy_to_clipboard);
                        }
                        KeyCode::Char('z') if alt => {
                            composer.redo_edit();
                            prune_composer_draft(
                                &composer,
                                &mut large_pastes,
                                &mut attached_images,
                                &mut shell_mode,
                            );
                        }
                        KeyCode::Char('z') if ctrl => {
                            composer.undo_edit();
                            prune_composer_draft(
                                &composer,
                                &mut large_pastes,
                                &mut attached_images,
                                &mut shell_mode,
                            );
                        }
                        KeyCode::Char('w') if ctrl => {
                            composer.delete_word();
                            prune_composer_draft(
                                &composer,
                                &mut large_pastes,
                                &mut attached_images,
                                &mut shell_mode,
                            );
                        }
                        KeyCode::Char('u') if ctrl => {
                            composer.clear_line();
                            prune_composer_draft(
                                &composer,
                                &mut large_pastes,
                                &mut attached_images,
                                &mut shell_mode,
                            );
                        }
                        KeyCode::Char('j') if ctrl => composer.newline(),
                        KeyCode::Char(c) if !ctrl && !alt => {
                            let dirty = apply_paste_burst_char(
                                &mut paste_burst,
                                c,
                                Instant::now(),
                                &mut composer,
                                &mut large_pastes,
                                &mut attached_images,
                                &mut transcript,
                                &mut shell_mode,
                            );
                            if !dirty {
                                redraw.dirty = prev_dirty;
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        // Remember where the tail was so a scrolled-up view can count arrivals.
        if scroll == 0 {
            tail_mark = transcript.len();
        }
    }
    // Stop the worker before the terminal is restored. Cancelling any pending
    // approvals fails the approver closed cleanly, then the token ends the run
    // so no tool process group outlives the TUI.
    let _ = approval_modal.cancel_all();
    drop(approval_rx.take());
    if let Some(token) = &cancel {
        token.cancel();
    }
    if let Some(rx) = pending.take() {
        let stopped = !matches!(
            rx.recv_timeout(Duration::from_secs(5)),
            Err(mpsc::RecvTimeoutError::Timeout)
        );
        if stopped && let Some(handle) = worker.take() {
            let _ = handle.join();
        }
    }
    login_cancel.store(true, Ordering::Relaxed);
    drop(login_rx.take());
    if let Some(handle) = login_worker.take()
        && handle.is_finished()
    {
        let _ = handle.join();
    }
    for mut job in bg_jobs.drain(..) {
        if let Some(token) = job.cancel.take() {
            token.cancel();
        }
        drop(job.rx);
        if let Some(handle) = job.worker.take()
            && handle.is_finished()
        {
            let _ = handle.join();
        }
    }
    let _ = freedas_tools::bg::stop_all_blocking(current_session.as_deref());
    Ok(())
}

fn append_remembered_rule(paths: &Paths, action: &str, resource: &str) -> std::io::Result<()> {
    freedas_core::config::remember_rule(paths, action, resource)
}

/// Toggle one server in the session's disabled list.
fn toggle_mcp(disabled: &mut Vec<String>, name: &str) {
    if let Some(pos) = disabled.iter().position(|d| d == name) {
        disabled.remove(pos);
    } else {
        disabled.push(name.to_string());
    }
}

pub fn not_interactive_message() -> String {
    "Interactive UI requires a TTY. Use `freedas run \"task\"` for headless runs.".into()
}

#[cfg(test)]
mod keymap_tests {
    use super::*;

    #[test]
    fn file_rows_include_project_files() {
        let dir = std::env::temp_dir().join(format!("freedas-files-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src/main.rs"), "fn main() {}").unwrap();
        std::fs::write(dir.join("README.md"), "hi").unwrap();
        let rows = project_file_rows(&dir);
        let keys: Vec<&str> = rows.iter().map(|r| r.key.as_str()).collect();
        assert!(keys.contains(&"src/main.rs"), "{keys:?}");
        assert!(keys.contains(&"README.md"), "{keys:?}");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn history_step_clamps_and_walks() {
        assert_eq!(history_step(0, None, true), None);
        assert_eq!(history_step(0, Some(3), false), None);
        assert_eq!(history_step(3, None, true), Some(2));
        assert_eq!(history_step(3, Some(2), true), Some(1));
        assert_eq!(history_step(3, Some(0), true), Some(0));
        // A stale position from a shorter history cannot index out of range.
        assert_eq!(history_step(2, Some(9), false), None);
        assert_eq!(history_step(3, Some(2), false), None);
        assert_eq!(history_step(3, Some(1), false), Some(2));
        assert_eq!(history_step(3, None, false), None);
    }

    #[test]
    fn undo_tail_drops_the_last_user_turn() {
        let mut transcript = Transcript::new();
        transcript.push_user("first".into());
        transcript.push_assistant("one".into());
        transcript.push_user("second".into());
        transcript.push_assistant("two".into());
        transcript.push_error("boom".into());
        assert!(transcript.truncate_user_tail());
        let text = transcript.text();
        assert!(text.contains("one"), "{text}");
        assert!(!text.contains("second"), "{text}");
        assert!(!text.contains("boom"), "{text}");

        let mut empty = Transcript::new();
        empty.push_assistant("only".into());
        assert!(!empty.truncate_user_tail());
        assert_eq!(empty.len(), 1);
    }

    fn temp_paths(tag: &str) -> Paths {
        let root = std::env::temp_dir().join(format!("freedas-tui-{tag}-{}", std::process::id()));
        std::fs::remove_dir_all(&root).ok();
        std::fs::create_dir_all(root.join("config")).unwrap();
        Paths {
            home: root.join("home"),
            config_dir: root.join("config"),
            data_dir: root.join("data"),
            state_dir: root.join("state"),
            cache_dir: root.join("cache"),
            bin_dir: root.join("bin"),
            project_root: root.clone(),
        }
    }

    #[test]
    fn save_setting_keeps_jsonc_and_reloads() {
        let paths = temp_paths("jsonc");
        std::fs::write(
            paths.global_config(),
            "{\n  // comment\n  \"model\": \"freedas/auto\",\n}\n",
        )
        .unwrap();
        let cfg = save_setting(&paths, "workspace", serde_json::json!("team")).unwrap();
        assert_eq!(cfg.workspace.as_deref(), Some("team"));
        let raw = std::fs::read_to_string(paths.global_config()).unwrap();
        assert!(raw.contains("// comment"), "{raw}");
        let reloaded = freedas_core::config::load(&paths, false).unwrap();
        assert_eq!(reloaded.model.as_deref(), Some("freedas/auto"));
        assert_eq!(reloaded.workspace.as_deref(), Some("team"));
        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn save_setting_removes_the_file_it_created_on_a_bad_value() {
        let paths = temp_paths("rollback");
        let err = save_setting(&paths, "model", serde_json::json!("not-a-model"));
        assert!(err.is_err());
        assert!(
            !paths.global_config().exists(),
            "rollback left {} behind",
            paths.global_config().display()
        );
        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn permission_mode_maps_to_run_flags() {
        assert_eq!(PermissionMode::Bypass.flags(), (true, false));
        assert_eq!(PermissionMode::Auto.flags(), (false, false));
        assert_eq!(PermissionMode::Ask.flags(), (false, true));
        assert_eq!(PermissionMode::parse("manual"), Some(PermissionMode::Ask));
        assert_eq!(
            PermissionMode::parse("bypass").map(|m| m.as_str()),
            Some("bypass")
        );
    }

    #[test]
    fn slash_commands_register_model_and_permissions() {
        let names: Vec<&str> = builtin_commands().iter().map(|(name, _)| *name).collect();
        assert!(names.contains(&"model"), "{names:?}");
        assert!(names.contains(&"permissions"), "{names:?}");
        // `/model` and `/permissions` complete like every other command.
        let rows = slash_rows(&[]);
        assert!(rows.iter().any(|r| r.value == "model"));
        assert!(rows.iter().any(|r| r.value == "permissions"));
    }

    #[test]
    fn model_label_joins_variant() {
        assert_eq!(view::model_label(Some("a/b"), Some("max")), "a/b · max");
        assert_eq!(view::model_label(Some("a/b"), None), "a/b");
        assert_eq!(view::model_label(None, None), "auto");
    }

    #[test]
    fn codex_slash_commands_are_registered() {
        let names: Vec<&str> = builtin_commands().iter().map(|(name, _)| *name).collect();
        for expected in [
            "diff",
            "btw",
            "side",
            "recap",
            "plan",
            "ps",
            "stop",
            "hooks",
            "memories",
            "plugins",
            "keymap",
            "shortcuts",
            "statusline",
            "warnings",
            "cd",
            "pwd",
            "archive",
            "delete",
            "worktree",
            "theme",
            "vim",
            "sandbox",
            "debug-config",
            "goal",
            "search",
            "skills",
            "mention",
            "resume",
            "clear",
            "quit",
        ] {
            assert!(
                names.contains(&expected),
                "missing builtin slash command /{expected}"
            );
        }
        let unique: std::collections::HashSet<&str> = names.iter().copied().collect();
        assert_eq!(unique.len(), names.len(), "duplicate builtin commands");
    }

    #[test]
    fn extract_last_code_block_picks_final_fence() {
        let md = "Intro\n```rust\nlet a = 1;\n```\nMiddle\n```bash\necho hi\n```\n";
        assert_eq!(extract_last_code_block(md).as_deref(), Some("echo hi"));
        assert_eq!(extract_last_code_block("plain text"), None);
    }

    #[test]
    fn transcript_helpers_find_lines_and_last_assistant() {
        let mut t = Transcript::new();
        t.push_user("hello world".into());
        t.push_assistant("first reply\n```rust\nfn one() {}\n```".into());
        t.push_assistant("second reply with Needle".into());
        assert_eq!(t.last_assistant(), Some("second reply with Needle"));
        assert_eq!(t.last_code_block().as_deref(), Some("fn one() {}"));
        let hits = t.find_lines("needle");
        assert_eq!(hits.len(), 1);
        assert!(hits[0].contains("Needle"));
    }

    #[test]
    fn fuzzy_popup_rank_matches_path_subsequences() {
        let rows = vec![
            popup::row("crates/freedas-tui/src/lib.rs", "lib", "lib"),
            popup::row("crates/freedas-core/src/config.rs", "cfg", "cfg"),
            popup::row("README.md", "readme", "readme"),
        ];
        let picks = popup::rank("ftlb", &rows, 8);
        assert_eq!(picks, vec![0]);
    }

    #[test]
    fn composer_vim_helpers_move_delete_and_undo() {
        let mut c = Composer::default();
        c.set("alpha beta gamma");
        c.home();
        c.word_forward();
        assert_eq!(c.cursor(), 6);
        c.delete_word_forward();
        assert_eq!(c.text(), "alpha gamma");
        assert!(c.undo_edit());
        assert_eq!(c.text(), "alpha beta gamma");
        c.end();
        c.word_backward();
        assert_eq!(c.cursor(), 11);
    }

    #[test]
    fn theme_switching_accepts_known_themes_and_rejects_invalid() {
        assert_eq!(style::set_theme("light"), Some("light"));
        assert_eq!(style::current_theme(), "light");
        assert_eq!(style::set_theme("high-contrast"), Some("high-contrast"));
        assert_eq!(style::set_theme("mono"), Some("mono"));
        assert_eq!(style::set_theme("nope"), None);
        assert_eq!(style::set_theme("dark"), Some("dark"));
        assert_eq!(style::current_theme(), "dark");
    }

    #[test]
    fn save_setting_with_preserves_cli_overrides_and_profile() {
        let paths = temp_paths("overrides-kept");
        let load_opts = freedas_core::config::LoadOptions {
            disable_project: false,
            profile: None,
            overrides: vec!["sandbox.policy=read-only".into()],
        };
        let (cfg, layers) =
            save_setting_with(&paths, &load_opts, "workspace", serde_json::json!("acme")).unwrap();
        assert_eq!(cfg.workspace.as_deref(), Some("acme"));
        assert_eq!(cfg.sandbox.policy, "read-only");
        assert!(layers.iter().any(|l| l.layer == "override"));
        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn transcript_render_cache_hits_and_invalidates() {
        let mut t = Transcript::new();
        t.push_assistant("**hello** world".into());
        let first = t.display_lines("", 40);
        assert!(!first.is_empty());
        assert_eq!(t.display_lines("", 40), first);
        // Changing width invalidates cached layout.
        let narrow = t.display_lines("", 12);
        assert!(narrow.len() >= first.len());
        // Mutating transcript bumps revision and invalidates cache.
        t.push_assistant("more text".into());
        assert!(t.display_lines("", 40).len() > first.len());
    }

    #[test]
    fn split_shell_command_handles_quotes_and_flags() {
        assert_eq!(
            split_shell_command("code --wait"),
            Some(("code".to_string(), vec!["--wait".to_string()]))
        );
        assert_eq!(
            split_shell_command("\"/Applications/My Editor\" -f"),
            Some((
                "/Applications/My Editor".to_string(),
                vec!["-f".to_string()]
            ))
        );
        assert_eq!(split_shell_command("   "), None);
    }

    #[test]
    fn finalize_submission_expands_pastes_and_filters_removed_images() {
        let mut store = paste::LargePasteStore::default();
        let big = "a".repeat(1200);
        let placeholder = store.collapse_if_large(&big, "");
        let draft = format!("{placeholder} [Image #1] [Image #2]");
        let mut images = AttachedImageStore::default();
        images.push(std::path::PathBuf::from("/tmp/a.png"));
        images.push(std::path::PathBuf::from("/tmp/b.png"));
        // Simulate removing chip #1 from the draft before submission.
        let edited = draft.replace("[Image #1]", "");
        let (prompt, kept) = finalize_submission(&edited, &mut store, &mut images);
        assert_eq!(prompt, big);
        assert_eq!(kept, vec![std::path::PathBuf::from("/tmp/b.png")]);
        assert!(images.is_empty());
        assert!(store.is_empty());
    }

    #[test]
    fn lazy_prompt_history_loads_oldest_first_from_db() {
        let paths = temp_paths("history");
        let db = Db::open(&paths.db_path()).unwrap();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let cwd = paths.project_root.to_string_lossy().to_string();
        db.record_prompt_history(Some(&pid), &cwd, "first").unwrap();
        db.record_prompt_history(Some(&pid), &cwd, "second")
            .unwrap();
        let mut history = Vec::new();
        let mut loaded = false;
        ensure_prompt_history_loaded(&db, &pid, &mut history, &mut loaded);
        assert!(loaded);
        assert_eq!(history, vec!["first".to_string(), "second".to_string()]);
        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn slash_arg_rows_populates_known_commands() {
        let paths = temp_paths("slash-args");
        let db = Db::open(&paths.db_path()).unwrap();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let cfg = Config::default();
        let theme_rows =
            slash_arg_rows("theme", &paths, &paths.project_root, &cfg, &db, &pid, None);
        assert!(theme_rows.iter().any(|r| r.value == "dark"));
        let sandbox_rows = slash_arg_rows(
            "sandbox",
            &paths,
            &paths.project_root,
            &cfg,
            &db,
            &pid,
            None,
        );
        assert!(sandbox_rows.iter().any(|r| r.value == "workspace-write"));
        let agent_rows =
            slash_arg_rows("agent", &paths, &paths.project_root, &cfg, &db, &pid, None);
        assert!(!agent_rows.is_empty());
        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn session_arg_rows_match_title_and_id_for_resume_family() {
        let paths = temp_paths("session-arg-title");
        let db = Db::open(&paths.db_path()).unwrap();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let sid = db
            .create_session(&pid, "build", "Quokka migration", None)
            .unwrap();
        let cfg = Config::default();
        let rows = slash_arg_rows(
            "sessions",
            &paths,
            &paths.project_root,
            &cfg,
            &db,
            &pid,
            None,
        );
        let row = rows.iter().find(|r| r.value == sid).expect("session row");
        assert!(row.key.contains("Quokka migration"), "{}", row.key);
        assert!(row.key.contains(&sid), "{}", row.key);
        let ranked = popup::rank("quokka", &rows, rows.len());
        assert_eq!(ranked.len(), 1, "title query must find the session");
        let by_id = popup::rank(&sid, &rows, rows.len());
        assert_eq!(by_id.len(), 1);
        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn tui_extra_options_defaults_and_startup_images_behave_cleanly() {
        let extra = TuiExtraOptions::default();
        assert!(extra.initial_prompt.is_none());
        assert!(!extra.open_resume_picker);
        assert!(!extra.fork_on_pick);
        assert!(!extra.resume_all_scopes);
        assert!(!extra.resume_include_archived);
        assert!(!extra.resume_include_non_interactive);
        assert!(!extra.no_alt_screen);
        assert!(extra.image_paths.is_empty());

        let populated = TuiExtraOptions {
            initial_prompt: Some("fix bug".into()),
            image_paths: vec![std::path::PathBuf::from("/tmp/shot.png")],
            ..Default::default()
        };
        let mut composer = Composer::default();
        let mut attached = AttachedImageStore::default();
        apply_startup_extra(&mut composer, &mut attached, &populated);
        assert!(composer.text().starts_with("fix bug"));
        assert!(composer.text().contains("[Image #1]"));
        assert_eq!(attached.len(), 1);

        let mut store = paste::LargePasteStore::default();
        let big = "x".repeat(1200);
        let ph = store.collapse_if_large(&big, composer.text());
        composer.insert_str(&ph);
        let (submitted, imgs) = finalize_submission(composer.text(), &mut store, &mut attached);
        assert!(submitted.contains("fix bug"));
        assert!(submitted.contains(&big));
        assert_eq!(imgs, vec![std::path::PathBuf::from("/tmp/shot.png")]);
    }

    #[test]
    fn slash_completion_separates_tab_from_enter_execution() {
        let paths = temp_paths("slash-enter");
        let db = Db::open(&paths.db_path()).unwrap();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let cfg = Config::default();
        let mut slash_items = Some(slash_rows(&[]));
        let file_items = Vec::new();
        let key_ev = |code: KeyCode| {
            crossterm::event::KeyEvent::new(code, crossterm::event::KeyModifiers::NONE)
        };

        // 1. `/theme light` + Enter -> executes immediately instead of looping.
        let mut composer = Composer::default();
        composer.set("/theme light");
        let (mut s_sel, mut f_sel, mut nav) = (0usize, 0usize, false);
        let mut last = String::new();
        let (mut s_dis, mut f_dis) = (None, None);
        let act = handle_completion_key(
            key_ev(KeyCode::Enter),
            &mut composer,
            &mut slash_items,
            &[],
            |cmd| slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None),
            &file_items,
            &mut s_sel,
            &mut f_sel,
            &mut nav,
            &mut last,
            &mut s_dis,
            &mut f_dis,
            false,
            true,
        );
        assert_eq!(act, CompletionKeyAction::ExecuteSlash);
        assert_eq!(composer.text(), "/theme light");

        // 2. `/theme l` + Enter -> completes "light" and executes immediately.
        composer.set("/theme l");
        let act = handle_completion_key(
            key_ev(KeyCode::Enter),
            &mut composer,
            &mut slash_items,
            &[],
            |cmd| slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None),
            &file_items,
            &mut s_sel,
            &mut f_sel,
            &mut nav,
            &mut last,
            &mut s_dis,
            &mut f_dis,
            false,
            true,
        );
        assert_eq!(act, CompletionKeyAction::ExecuteSlash);
        assert_eq!(composer.text(), "/theme light");

        // 3. `/theme ` + Tab -> completes "dark" without executing.
        composer.set("/theme ");
        let act = handle_completion_key(
            key_ev(KeyCode::Tab),
            &mut composer,
            &mut slash_items,
            &[],
            |cmd| slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None),
            &file_items,
            &mut s_sel,
            &mut f_sel,
            &mut nav,
            &mut last,
            &mut s_dis,
            &mut f_dis,
            false,
            true,
        );
        assert_eq!(act, CompletionKeyAction::Consumed);
        assert_eq!(composer.text(), "/theme dark");

        // 4. `/theme ` + Down + Enter -> chooses "light" and executes immediately.
        composer.set("/theme ");
        assert_eq!(
            handle_completion_key(
                key_ev(KeyCode::Down),
                &mut composer,
                &mut slash_items,
                &[],
                |cmd| slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None),
                &file_items,
                &mut s_sel,
                &mut f_sel,
                &mut nav,
                &mut last,
                &mut s_dis,
                &mut f_dis,
                false,
                true,
            ),
            CompletionKeyAction::Consumed
        );
        assert_eq!(
            handle_completion_key(
                key_ev(KeyCode::Enter),
                &mut composer,
                &mut slash_items,
                &[],
                |cmd| slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None),
                &file_items,
                &mut s_sel,
                &mut f_sel,
                &mut nav,
                &mut last,
                &mut s_dis,
                &mut f_dis,
                false,
                true,
            ),
            CompletionKeyAction::ExecuteSlash
        );
        assert_eq!(composer.text(), "/theme light");

        // 5. Top-level `/status` (or `/st`) + Enter executes directly; `/th` + Tab inserts space;
        // `/bt` + Enter inserts `/btw ` because `/btw` requires an inline arg.
        composer.set("/status");
        assert_eq!(
            handle_completion_key(
                key_ev(KeyCode::Enter),
                &mut composer,
                &mut slash_items,
                &[],
                |cmd| slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None),
                &file_items,
                &mut s_sel,
                &mut f_sel,
                &mut nav,
                &mut last,
                &mut s_dis,
                &mut f_dis,
                false,
                true,
            ),
            CompletionKeyAction::ExecuteSlash
        );
        assert_eq!(composer.text(), "/status");

        composer.set("/the");
        s_sel = 0;
        last.clear();
        assert_eq!(
            handle_completion_key(
                key_ev(KeyCode::Tab),
                &mut composer,
                &mut slash_items,
                &[],
                |cmd| slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None),
                &file_items,
                &mut s_sel,
                &mut f_sel,
                &mut nav,
                &mut last,
                &mut s_dis,
                &mut f_dis,
                false,
                true,
            ),
            CompletionKeyAction::Consumed
        );
        assert_eq!(composer.text(), "/theme ");

        composer.set("/bt");
        assert_eq!(
            handle_completion_key(
                key_ev(KeyCode::Enter),
                &mut composer,
                &mut slash_items,
                &[],
                |cmd| slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None),
                &file_items,
                &mut s_sel,
                &mut f_sel,
                &mut nav,
                &mut last,
                &mut s_dis,
                &mut f_dis,
                false,
                true,
            ),
            CompletionKeyAction::Consumed
        );
        assert_eq!(composer.text(), "/btw ");

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn paste_burst_flushes_before_slash_enter_and_gates_question_hotkey() {
        let paths = temp_paths("paste-slash");
        let db = Db::open(&paths.db_path()).unwrap();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let cfg = Config::default();
        let mut slash_items = Some(slash_rows(&[]));
        let file_items = Vec::new();

        let mut composer = Composer::default();
        let mut paste_burst = paste::PasteBurst::new();
        let mut large_pastes = paste::LargePasteStore::default();
        let mut attached_images = AttachedImageStore::default();
        let mut transcript = Transcript::new();
        let t0 = Instant::now();

        // Simulate fast-typed `/status\r` (<10ms/char).
        for (i, ch) in "/status".chars().enumerate() {
            let now = t0 + Duration::from_millis(i as u64 * 2);
            let mut shell_mode = false;
            let _ = apply_paste_burst_char(
                &mut paste_burst,
                ch,
                now,
                &mut composer,
                &mut large_pastes,
                &mut attached_images,
                &mut transcript,
                &mut shell_mode,
            );
        }
        assert_eq!(composer.text(), "");
        assert!(paste_burst.is_active());

        let enter_key =
            crossterm::event::KeyEvent::new(KeyCode::Enter, crossterm::event::KeyModifiers::NONE);
        assert!(flush_burst_for_key(
            enter_key,
            false,
            false,
            false,
            &mut paste_burst,
            &mut composer,
            &mut large_pastes,
            &mut attached_images,
            &mut transcript,
        ));
        assert_eq!(composer.text(), "/status");
        assert!(!paste_burst.is_active());

        let (mut s_sel, mut f_sel, mut nav) = (0usize, 0usize, false);
        let mut last = String::new();
        let (mut s_dis, mut f_dis) = (None, None);
        let act = handle_completion_key(
            enter_key,
            &mut composer,
            &mut slash_items,
            &[],
            |cmd| slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None),
            &file_items,
            &mut s_sel,
            &mut f_sel,
            &mut nav,
            &mut last,
            &mut s_dis,
            &mut f_dis,
            false,
            true,
        );
        assert_eq!(act, CompletionKeyAction::ExecuteSlash);
        assert_eq!(composer.text(), "/status");

        // `?` gating: blocked during login, active burst, or buffered paste input.
        let q_key = crossterm::event::KeyEvent::new(
            KeyCode::Char('?'),
            crossterm::event::KeyModifiers::NONE,
        );
        let empty = Composer::default();
        let clean_burst = paste::PasteBurst::new();
        assert!(should_open_shortcuts_on_question(
            q_key,
            &empty,
            None,
            false,
            false,
            &clean_burst,
            false,
        ));
        assert!(!should_open_shortcuts_on_question(
            q_key,
            &empty,
            Some("openai"),
            false,
            false,
            &clean_burst,
            false,
        ));
        assert!(!should_open_shortcuts_on_question(
            q_key,
            &empty,
            None,
            true,
            false,
            &clean_burst,
            false,
        ));
        assert!(!should_open_shortcuts_on_question(
            q_key,
            &empty,
            None,
            false,
            false,
            &clean_burst,
            true,
        ));
        let mut active_burst = paste::PasteBurst::new();
        for (i, ch) in "abc".chars().enumerate() {
            active_burst.on_char(ch, t0 + Duration::from_millis(i as u64));
        }
        assert!(active_burst.is_active());
        assert!(!should_open_shortcuts_on_question(
            q_key,
            &empty,
            None,
            false,
            false,
            &active_burst,
            false,
        ));

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn paste_burst_retro_captures_rapid_image_command_without_leaking_prefix() {
        let paths = temp_paths("paste-image-retro");
        let img_path = paths.project_root.join("test.png");
        std::fs::create_dir_all(&paths.project_root).unwrap();
        std::fs::write(&img_path, b"\x89PNG\r\n\x1a\n").unwrap();

        let mut composer = Composer::default();
        let mut paste_burst = paste::PasteBurst::new();
        let mut large_pastes = paste::LargePasteStore::default();
        let mut attached_images = AttachedImageStore::default();
        let mut transcript = Transcript::new();
        let mut shell_mode = false;
        let t0 = Instant::now();

        let cmd = format!("/image {}", img_path.display());
        let mut chars = cmd.chars().enumerate();
        // Char 0 ('/') and Char 1 ('i') emit initially, then Char 2 ('m') retro-captures `/i`.
        let (_, c0) = chars.next().unwrap();
        assert!(apply_paste_burst_char(
            &mut paste_burst,
            c0,
            t0,
            &mut composer,
            &mut large_pastes,
            &mut attached_images,
            &mut transcript,
            &mut shell_mode,
        ));
        assert_eq!(composer.text(), "/");

        let (_, c1) = chars.next().unwrap();
        assert!(apply_paste_burst_char(
            &mut paste_burst,
            c1,
            t0 + Duration::from_millis(2),
            &mut composer,
            &mut large_pastes,
            &mut attached_images,
            &mut transcript,
            &mut shell_mode,
        ));
        assert_eq!(composer.text(), "/i");

        let (_, c2) = chars.next().unwrap();
        assert!(apply_paste_burst_char(
            &mut paste_burst,
            c2,
            t0 + Duration::from_millis(4),
            &mut composer,
            &mut large_pastes,
            &mut attached_images,
            &mut transcript,
            &mut shell_mode,
        ));
        // Retro-capture reclaimed `/i` from composer cleanly without leaking `/i`.
        assert_eq!(composer.text(), "");
        assert!(paste_burst.is_active());

        for (i, ch) in chars {
            let dirty = apply_paste_burst_char(
                &mut paste_burst,
                ch,
                t0 + Duration::from_millis(i as u64 * 2),
                &mut composer,
                &mut large_pastes,
                &mut attached_images,
                &mut transcript,
                &mut shell_mode,
            );
            assert!(!dirty);
            assert_eq!(composer.text(), "");
        }

        // Tick after flush timeout restores the full `/image <path>` without stripping path into [Image #1].
        let flushed = paste_burst
            .tick(t0 + Duration::from_millis(500))
            .expect("burst flushes after timeout");
        apply_pasted_text(
            &flushed,
            &mut composer,
            &mut large_pastes,
            &mut attached_images,
            &mut transcript,
        );
        assert_eq!(composer.text(), cmd);
        assert!(attached_images.is_empty());

        // Also test exact literal `/image /tmp/test.png` char-by-char input.
        composer.clear();
        paste_burst.reset();
        for (i, ch) in "/image /tmp/test.png".chars().enumerate() {
            let _ = apply_paste_burst_char(
                &mut paste_burst,
                ch,
                t0 + Duration::from_secs(1) + Duration::from_millis(i as u64 * 2),
                &mut composer,
                &mut large_pastes,
                &mut attached_images,
                &mut transcript,
                &mut shell_mode,
            );
            assert!(
                !composer.text().starts_with("/im"),
                "unexpected prefix leak: {:?}",
                composer.text()
            );
        }
        assert_eq!(composer.text(), "");
        let enter_key =
            crossterm::event::KeyEvent::new(KeyCode::Enter, crossterm::event::KeyModifiers::NONE);
        assert!(flush_burst_for_key(
            enter_key,
            false,
            false,
            false,
            &mut paste_burst,
            &mut composer,
            &mut large_pastes,
            &mut attached_images,
            &mut transcript,
        ));
        assert_eq!(composer.text(), "/image /tmp/test.png");

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn unbracketed_multiline_slash_paste_defers_first_newline_while_input_follows() {
        let mut composer = Composer::default();
        let mut paste_burst = paste::PasteBurst::new();
        let mut large_pastes = paste::LargePasteStore::default();
        let mut attached_images = AttachedImageStore::default();
        let mut transcript = Transcript::new();
        let mut shell_mode = false;
        let t0 = Instant::now();

        for (i, ch) in "/usr/local/bin/foo".chars().enumerate() {
            let _ = apply_paste_burst_char(
                &mut paste_burst,
                ch,
                t0 + Duration::from_millis(i as u64 * 2),
                &mut composer,
                &mut large_pastes,
                &mut attached_images,
                &mut transcript,
                &mut shell_mode,
            );
        }
        assert!(paste_burst.is_active());
        assert_eq!(composer.text(), "");

        // First `\n` arrives while `--arg` follows in the terminal buffer (`more_input_follows = true`).
        let enter_key =
            crossterm::event::KeyEvent::new(KeyCode::Enter, crossterm::event::KeyModifiers::NONE);
        assert!(
            !flush_burst_for_key(
                enter_key,
                false,
                false,
                true,
                &mut paste_burst,
                &mut composer,
                &mut large_pastes,
                &mut attached_images,
                &mut transcript,
            ),
            "Enter must defer while buffered multiline paste input follows"
        );
        assert!(paste_burst.on_enter(t0 + Duration::from_millis(40)));
        assert_eq!(composer.text(), "");

        for (i, ch) in "--arg".chars().enumerate() {
            let _ = apply_paste_burst_char(
                &mut paste_burst,
                ch,
                t0 + Duration::from_millis(42 + i as u64 * 2),
                &mut composer,
                &mut large_pastes,
                &mut attached_images,
                &mut transcript,
                &mut shell_mode,
            );
        }
        let flushed = paste_burst
            .tick(t0 + Duration::from_millis(500))
            .expect("multiline slash paste flushes after burst timeout");
        apply_pasted_text(
            &flushed,
            &mut composer,
            &mut large_pastes,
            &mut attached_images,
            &mut transcript,
        );
        assert_eq!(composer.text(), "/usr/local/bin/foo\n--arg");
        assert!(transcript.entries.is_empty());
    }

    #[test]
    fn sandbox_completions_and_normalization_align_without_rejects() {
        let paths = temp_paths("sandbox-norm");
        let db = Db::open(&paths.db_path()).unwrap();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let cfg = Config::default();

        let rows = slash_arg_rows(
            "sandbox",
            &paths,
            &paths.project_root,
            &cfg,
            &db,
            &pid,
            None,
        );
        let values: Vec<&str> = rows.iter().map(|r| r.value.as_str()).collect();
        assert_eq!(values, vec!["read-only", "workspace-write", "full-access"]);
        for val in &values {
            assert!(
                resolve_sandbox_arg(val, &cfg.sandbox.policy).is_ok(),
                "suggested value `{val}` must be accepted"
            );
        }

        assert_eq!(
            resolve_sandbox_arg("on", "workspace-write").unwrap(),
            ("on".to_string(), "workspace-write".to_string())
        );
        assert_eq!(
            resolve_sandbox_arg("on", "full-access").unwrap(),
            ("on".to_string(), "workspace-write".to_string())
        );
        assert_eq!(
            resolve_sandbox_arg("auto", "read-only").unwrap(),
            ("auto".to_string(), "read-only".to_string())
        );
        assert_eq!(
            resolve_sandbox_arg("off", "workspace-write").unwrap(),
            ("off".to_string(), "full-access".to_string())
        );
        assert!(resolve_sandbox_arg("invalid-mode", "workspace-write").is_err());

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn redraw_tracker_skips_idle_frames_and_wakes_on_activity() {
        let mut tracker = RedrawTracker::default();
        let t0 = Instant::now();
        // Initial frame must paint once, then idle ticks skip drawing.
        assert!(tracker.take_redraw());
        tracker.sync_run(None, false, t0);
        assert!(!tracker.take_redraw());
        tracker.sync_run(None, false, t0 + Duration::from_millis(50));
        assert!(!tracker.take_redraw());

        // Active run redraws at 10Hz spinner boundary and on stream deltas.
        tracker.sync_run(Some(t0), false, t0 + Duration::from_millis(10));
        assert!(tracker.take_redraw());
        tracker.sync_run(Some(t0), false, t0 + Duration::from_millis(50));
        assert!(!tracker.take_redraw());
        tracker.sync_run(Some(t0), true, t0 + Duration::from_millis(60));
        assert!(tracker.take_redraw());
        tracker.sync_run(Some(t0), false, t0 + Duration::from_millis(110));
        assert!(tracker.take_redraw());

        // Ending a run triggers one cleanup frame, then returns to idle.
        tracker.sync_run(None, false, t0 + Duration::from_millis(150));
        assert!(tracker.take_redraw());
        tracker.sync_run(None, false, t0 + Duration::from_millis(200));
        assert!(!tracker.take_redraw());

        // Explicit dirty events wake immediately.
        tracker.mark_dirty();
        assert!(tracker.take_redraw());

        // Poll timeouts adapt to activity.
        assert_eq!(
            poll_timeout_for_state(true, false, false, false, false, false, false),
            Duration::ZERO
        );
        assert_eq!(
            poll_timeout_for_state(false, true, false, false, false, false, false),
            Duration::from_millis(20)
        );
        assert_eq!(
            poll_timeout_for_state(false, false, true, false, false, false, false),
            Duration::from_millis(50)
        );
        assert_eq!(
            poll_timeout_for_state(false, false, false, false, false, false, false),
            IDLE_POLL_TIMEOUT
        );

        let paths = temp_paths("relay-cache");
        std::fs::create_dir_all(&paths.state_dir).unwrap();
        let mut cache = RelayStateCache::default();
        assert!(!cache.is_running(&paths));
        assert!(!cache.is_running(&paths));
        assert_eq!(cache.reads, 0);

        let relay_path = paths.state_dir.join("relay.json");
        std::fs::write(&relay_path, r#"{"running":true}"#).unwrap();
        assert!(cache.is_running(&paths));
        assert!(cache.is_running(&paths));
        assert_eq!(cache.reads, 1);

        std::fs::write(&relay_path, r#"{"running":false,"note":"updated"}"#).unwrap();
        assert!(!cache.is_running(&paths));
        assert_eq!(cache.reads, 2);

        std::fs::remove_file(&relay_path).unwrap();
        assert!(!cache.is_running(&paths));
        assert_eq!(cache.reads, 2);
        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn post_frame1_probes_only_mark_dirty_when_visible_output_changes() {
        // Sub-cent usage that renders identically ($0.00) must not force Frame 2.
        assert!(!visible_usage_or_relay_changed(
            None,
            "proj",
            "main",
            "build",
            "freedas/auto",
            None,
            false,
            false,
            false,
            true,
            None,
            120,
            (0, 0, 0.0),
            (0, 0, 0.001),
            false,
            false,
        ));
        // Narrow terminal truncating before usage in header must not force Frame 2.
        assert!(!visible_usage_or_relay_changed(
            None,
            "very-long-project-name",
            "main",
            "build",
            "freedas/auto",
            None,
            false,
            false,
            false,
            true,
            None,
            30,
            (0, 0, 0.0),
            (1200, 300, 0.05),
            false,
            false,
        ));
        // Real visible usage on normal width must trigger redraw.
        assert!(visible_usage_or_relay_changed(
            None,
            "proj",
            "main",
            "build",
            "freedas/auto",
            None,
            false,
            false,
            false,
            true,
            None,
            120,
            (0, 0, 0.0),
            (1200, 300, 0.05),
            false,
            false,
        ));
        // Custom statusline hiding relay skips relay polling and ignores relay transitions.
        let hidden: Vec<String> = Vec::new();
        let no_relay = vec!["session".to_string(), "model".to_string()];
        assert!(!statusline_shows_relay(Some(&hidden)));
        assert!(!statusline_shows_relay(Some(&no_relay)));
        assert!(statusline_shows_relay(None));
        assert!(statusline_shows_relay(Some(&[
            "session".to_string(),
            "relay".to_string()
        ])));
        assert!(!visible_usage_or_relay_changed(
            Some(&no_relay),
            "proj",
            "main",
            "build",
            "freedas/auto",
            None,
            false,
            false,
            false,
            true,
            None,
            120,
            (0, 0, 0.0),
            (0, 0, 0.0),
            false,
            true,
        ));
        // Narrow width truncating default statusline before relay must not mark dirty.
        assert!(!visible_usage_or_relay_changed(
            None,
            "proj",
            "main",
            "build",
            "freedas/auto",
            None,
            false,
            false,
            false,
            true,
            None,
            20,
            (0, 0, 0.0),
            (0, 0, 0.0),
            false,
            true,
        ));
        // Default statusline on normal width marks dirty when relay flips.
        assert!(visible_usage_or_relay_changed(
            None,
            "proj",
            "main",
            "build",
            "freedas/auto",
            None,
            false,
            false,
            false,
            true,
            None,
            120,
            (0, 0, 0.0),
            (0, 0, 0.0),
            false,
            true,
        ));
    }

    #[test]
    fn login_method_dispatch_separates_api_key_from_oauth() {
        for provider in ["anthropic", "freedas", "openai-codex", "openai", "deepseek"] {
            let methods = freedas_provider::provider_login_methods(provider);
            let api_method = methods
                .iter()
                .find(|m| m.kind == freedas_provider::LoginMethodKind::ApiKey)
                .unwrap_or_else(|| panic!("missing ApiKey method for {provider}"));
            let dispatch = plan_login_method_dispatch_with(api_method, |_| None);
            assert!(
                matches!(dispatch, LoginMethodDispatch::PromptApiKey { .. }),
                "provider {provider} ApiKey method hijacked by OAuth: {dispatch:?}"
            );
            if let LoginMethodDispatch::PromptApiKey { stored_id } = dispatch {
                assert!(is_composer_secret(Some(&stored_id), false, None));
            }
            if !api_method.env_vars.is_empty() {
                let first_env = api_method.env_vars[0].clone();
                let env_dispatch = plan_login_method_dispatch_with(api_method, |var| {
                    (var == first_env).then(|| "sk-env-secret".to_string())
                });
                assert!(
                    matches!(env_dispatch, LoginMethodDispatch::StoreEnv { .. }),
                    "expected StoreEnv when env var present for {provider}: {env_dispatch:?}"
                );
            }
        }

        for (provider, expected_kind) in [
            ("anthropic", freedas_provider::LoginMethodKind::OAuthBrowser),
            (
                "openai-codex",
                freedas_provider::LoginMethodKind::OAuthBrowser,
            ),
            (
                "openai-codex",
                freedas_provider::LoginMethodKind::OAuthDevice,
            ),
        ] {
            let methods = freedas_provider::provider_login_methods(provider);
            let oauth_method = methods
                .iter()
                .find(|m| m.kind == expected_kind)
                .unwrap_or_else(|| panic!("missing {expected_kind:?} for {provider}"));
            assert_eq!(
                plan_login_method_dispatch_with(oauth_method, |_| None),
                LoginMethodDispatch::StartOAuth {
                    login_id: oauth_method.login_id.clone()
                }
            );
        }
    }

    #[test]
    fn esc_login_cancel_clears_composer_and_resets_secret_masking() {
        let mut pending_login = Some("deepseek".to_string());
        let (tx, rx) = mpsc::channel::<Result<String, String>>();
        let mut pending_login_prompt = Some((
            freedas_provider::oauth::OAuthPrompt {
                message: "Paste API key".into(),
                placeholder: Some("sk-...".into()),
                allow_empty: false,
                secret: true,
            },
            tx,
        ));
        let (manual_tx, manual_rx) = mpsc::channel::<Result<String, String>>();
        let mut pending_login_manual = Some(manual_tx);
        let login_cancel = AtomicBool::new(false);
        let mut login_generation = 1u64;
        let mut composer = Composer::default();
        composer.set("?sk-ds-1234-secret");
        let mut paste_burst = paste::PasteBurst::new();
        let t0 = Instant::now();
        for (i, ch) in "paste".chars().enumerate() {
            paste_burst.on_char(ch, t0 + Duration::from_millis(i as u64));
        }
        let mut large_pastes = paste::LargePasteStore::default();
        let mut attached_images = AttachedImageStore::default();
        attached_images.push(std::path::PathBuf::from("/tmp/img.png"));
        let mut shell_mode = true;
        let mut history_pos = Some(0);
        let mut transcript = Transcript::new();

        assert!(is_composer_secret(
            pending_login.as_deref(),
            true,
            pending_login_prompt.as_ref().map(|(p, _)| p)
        ));

        cancel_pending_login(
            &mut pending_login,
            &mut pending_login_prompt,
            &mut pending_login_manual,
            &login_cancel,
            &mut login_generation,
            &mut composer,
            &mut paste_burst,
            &mut large_pastes,
            &mut attached_images,
            &mut shell_mode,
            &mut history_pos,
            &mut transcript,
        );

        assert!(pending_login.is_none());
        assert!(pending_login_prompt.is_none());
        assert!(pending_login_manual.is_none());
        assert!(!is_composer_secret(pending_login.as_deref(), false, None));
        assert!(composer.is_empty(), "leaked secret: {:?}", composer.text());
        assert!(!paste_burst.is_active());
        assert!(!shell_mode);
        assert!(history_pos.is_none());
        assert!(attached_images.is_empty());
        assert!(login_cancel.load(Ordering::Relaxed));
        assert_eq!(login_generation, 2);
        assert_eq!(rx.recv().unwrap(), Err("login cancelled".into()));
        assert_eq!(manual_rx.recv().unwrap(), Err("login cancelled".into()));
        assert!(transcript.text().contains("login cancelled"));
    }

    #[test]
    fn unsigned_in_onboarding_defers_after_trust_and_delays_initial_prompt() {
        let paths = temp_paths("onboarding-flow");
        let cfg = Config::default();
        let mut signed_in = false;
        let mut pending_login_onboarding = true;
        let mut trust_prompt = Some(onboarding::TrustPromptState::new(&paths, &cfg));
        let cwd_mismatch = None;
        let sessions_picker = None;
        let mut login_picker = None;
        let mut pending_login = None;
        let mut deferred_startup_extra = Some(TuiExtraOptions {
            initial_prompt: Some("fix bug".into()),
            ..Default::default()
        });
        let mut composer = Composer::default();
        let mut attached_images = AttachedImageStore::default();
        let mut shell_mode = false;

        // While trust_prompt is open, neither login_picker nor initial_prompt opens.
        assert!(!sync_startup_onboarding_with(
            || (false, None),
            &mut signed_in,
            &mut pending_login_onboarding,
            &trust_prompt,
            &cwd_mismatch,
            &sessions_picker,
            &mut login_picker,
            &pending_login,
            false,
            false,
            &mut deferred_startup_extra,
            &mut composer,
            &mut attached_images,
            &mut shell_mode,
        ));
        assert!(login_picker.is_none());
        assert!(composer.is_empty());
        assert!(deferred_startup_extra.is_some());

        // Once trust_prompt clears and still !signed_in, login_picker opens in onboarding mode,
        // keeping initial_prompt deferred so the composer stays clean for any secret prompt.
        trust_prompt = None;
        assert!(sync_startup_onboarding_with(
            || {
                (
                    false,
                    Some(onboarding::LoginPickerState::load_onboarding(
                        &paths.data_dir,
                        Some(&cfg),
                    )),
                )
            },
            &mut signed_in,
            &mut pending_login_onboarding,
            &trust_prompt,
            &cwd_mismatch,
            &sessions_picker,
            &mut login_picker,
            &pending_login,
            false,
            false,
            &mut deferred_startup_extra,
            &mut composer,
            &mut attached_images,
            &mut shell_mode,
        ));
        assert!(login_picker.as_ref().is_some_and(|lp| lp.onboarding));
        assert!(!pending_login_onboarding);
        assert!(composer.is_empty());
        assert!(deferred_startup_extra.is_some());

        // Choosing an API key enters pending_login; initial_prompt remains deferred.
        login_picker = None;
        pending_login = Some("openai".into());
        assert!(!sync_startup_onboarding_with(
            || (false, None),
            &mut signed_in,
            &mut pending_login_onboarding,
            &trust_prompt,
            &cwd_mismatch,
            &sessions_picker,
            &mut login_picker,
            &pending_login,
            false,
            false,
            &mut deferred_startup_extra,
            &mut composer,
            &mut attached_images,
            &mut shell_mode,
        ));
        assert!(composer.is_empty());
        assert!(deferred_startup_extra.is_some());

        // Once login finishes (or login_picker is skipped via Esc), initial_prompt populates composer.
        pending_login = None;
        assert!(sync_startup_onboarding_with(
            || (true, None),
            &mut signed_in,
            &mut pending_login_onboarding,
            &trust_prompt,
            &cwd_mismatch,
            &sessions_picker,
            &mut login_picker,
            &pending_login,
            false,
            false,
            &mut deferred_startup_extra,
            &mut composer,
            &mut attached_images,
            &mut shell_mode,
        ));
        assert_eq!(composer.text(), "fix bug");
        assert!(deferred_startup_extra.is_none());

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn cli_resume_cwd_mismatch_opens_resume_and_fork_modals() {
        let paths = temp_paths("cli-cwd-mismatch");
        let p1 = paths.project_root.join("proj1");
        let p2 = paths.project_root.join("proj2");
        std::fs::create_dir_all(&p1).unwrap();
        std::fs::create_dir_all(&p2).unwrap();
        let db = Db::open(&paths.db_path()).unwrap();
        let pid1 = db.ensure_project(&p1).unwrap();
        let sid = db
            .create_session_with(
                &pid1,
                "build",
                "Work in p1",
                None,
                Some(p1.to_str().unwrap()),
                true,
            )
            .unwrap();

        // Same directory -> no mismatch modal.
        assert!(build_cli_resume_cwd_mismatch(&db, &p1, Some(&sid), Some(&p1), false).is_none());

        // Resume from p2 -> Resume resolution.
        let (state_r, res_r) =
            build_cli_resume_cwd_mismatch(&db, &p2, Some(&sid), Some(&p1), false)
                .expect("expected mismatch modal for resume");
        assert!(!state_r.for_fork);
        assert_eq!(state_r.session_id, sid);
        assert!(matches!(res_r, PendingCwdResolution::Resume(s) if s.id == sid));

        // Fork from p2 -> Fork resolution.
        let (state_f, res_f) = build_cli_resume_cwd_mismatch(&db, &p2, Some(&sid), Some(&p1), true)
            .expect("expected mismatch modal for fork");
        assert!(state_f.for_fork);
        assert!(matches!(res_f, PendingCwdResolution::Fork(s) if s.id == sid));

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn lazy_file_index_and_help_slash_caches_defer_until_first_use() {
        use std::sync::atomic::AtomicUsize;

        let mut file_started = false;
        let mut file_rx: Option<mpsc::Receiver<FileIndexResult>> = None;
        let spawn_count = AtomicUsize::new(0);
        let spawn_stub = || {
            spawn_count.fetch_add(1, Ordering::Relaxed);
            let (_tx, rx) = mpsc::channel();
            rx
        };

        // Idle, plain text, slash command, or modal-blocked `@` must NOT trigger indexing.
        maybe_trigger_file_index_with("", 0, true, &mut file_started, &mut file_rx, spawn_stub);
        maybe_trigger_file_index_with(
            "hello world",
            11,
            true,
            &mut file_started,
            &mut file_rx,
            spawn_stub,
        );
        maybe_trigger_file_index_with(
            "/status",
            7,
            true,
            &mut file_started,
            &mut file_rx,
            spawn_stub,
        );
        maybe_trigger_file_index_with(
            "@user",
            5,
            false,
            &mut file_started,
            &mut file_rx,
            spawn_stub,
        );
        assert!(!file_started);
        assert!(file_rx.is_none());
        assert_eq!(spawn_count.load(Ordering::Relaxed), 0);

        // First active `@` token triggers indexing exactly once.
        maybe_trigger_file_index_with(
            "inspect @src",
            12,
            true,
            &mut file_started,
            &mut file_rx,
            spawn_stub,
        );
        assert!(file_started);
        assert!(file_rx.is_some());
        assert_eq!(spawn_count.load(Ordering::Relaxed), 1);

        maybe_trigger_file_index_with(
            "@another",
            8,
            true,
            &mut file_started,
            &mut file_rx,
            spawn_stub,
        );
        assert_eq!(spawn_count.load(Ordering::Relaxed), 1);

        // Help lines & slash rows start None and populate lazily on first use.
        let mut help_cache: Option<Vec<String>> = None;
        let mut slash_cache: Option<Vec<popup::Row>> = None;
        assert!(help_cache.is_none());
        assert!(slash_cache.is_none());
        assert!(!ensure_help_lines(&mut help_cache, &[]).is_empty());
        assert!(!ensure_slash_rows(&mut slash_cache, &[]).is_empty());
        assert!(help_cache.is_some());
        // Steer markers commit the pre-steer streamed text ahead of the steered cell.
        let live = std::sync::Mutex::new("Working1... Done1".to_string());
        let events = std::sync::Mutex::new(Vec::new());
        push_live_marker(&live, &events, "steered: next".into());
        assert!(live.lock().unwrap().is_empty());
        assert_eq!(
            *events.lock().unwrap(),
            vec![
                "\u{4}Working1... Done1".to_string(),
                "steered: next".to_string()
            ]
        );
        // Tool markers and empty live text leave the stream untouched.
        let live = std::sync::Mutex::new("keep".to_string());
        let events = std::sync::Mutex::new(Vec::new());
        push_live_marker(&live, &events, "bash".into());
        push_live_marker(
            &std::sync::Mutex::new("  ".into()),
            &events,
            "steered: x".into(),
        );
        assert_eq!(*live.lock().unwrap(), "keep");
        assert_eq!(
            *events.lock().unwrap(),
            vec!["bash".to_string(), "steered: x".to_string()]
        );
        // Skill rows must not be cached from the unloaded (empty) command list.
        let mut skill_cache: Option<Vec<popup::Row>> = None;
        assert!(ensure_skill_rows(&mut skill_cache, &[]).is_empty());
        assert!(
            skill_cache.is_none(),
            "empty unloaded state must not be cached"
        );
        let loaded = vec![SlashCommand {
            name: "cold-skill".into(),
            description: "d".into(),
            body: Some("b".into()),
            agent: None,
            model: None,
            subtask: false,
            is_skill: true,
        }];
        assert_eq!(ensure_skill_rows(&mut skill_cache, &loaded).len(), 1);
        assert!(skill_cache.is_some());
        assert!(slash_cache.is_some());
    }

    #[test]
    fn dsr_fallback_tracks_alt_screen_and_inline_restore_moves_below_viewport() {
        let (val, alt) = resolve_terminal_init(
            false,
            || Err::<&'static str, &'static str>("dsr timeout"),
            || "alt",
        );
        assert_eq!(val, "alt");
        assert!(alt, "DSR fallback must track alt_screen=true");

        let (val_ok, alt_ok) = resolve_terminal_init(
            false,
            || Ok::<&'static str, &'static str>("inline"),
            || "alt",
        );
        assert_eq!(val_ok, "inline");
        assert!(!alt_ok);

        let mut buf = Vec::new();
        write_inline_restore(&mut buf, Some(Rect::new(0, 26, 120, 14))).unwrap();
        let seq = String::from_utf8_lossy(&buf);
        // MoveTo(0, 39) emits 1-based `\x1b[40;1H` followed by `\r\n`, Clear(FromCursorDown), Show.
        assert!(seq.contains("\x1b[40;1H"), "{seq:?}");
        assert!(seq.contains("\r\n"), "{seq:?}");
        assert!(seq.contains("\x1b[J"), "{seq:?}");
        assert!(seq.contains("\x1b[?25h"), "{seq:?}");
    }

    #[test]
    fn inline_viewport_dynamically_resizes_for_tall_modals_without_dsr() {
        use ratatui::backend::TestBackend;
        use std::sync::atomic::AtomicUsize;

        #[derive(Clone)]
        struct SharedTestBackend {
            inner: Arc<Mutex<TestBackend>>,
            dsr_calls: Arc<AtomicUsize>,
        }

        impl RatatuiBackend for SharedTestBackend {
            type Error = std::convert::Infallible;

            fn draw<'a, I>(&mut self, content: I) -> Result<(), Self::Error>
            where
                I: Iterator<Item = (u16, u16, &'a ratatui::buffer::Cell)>,
            {
                self.inner.lock().unwrap().draw(content)
            }

            fn append_lines(&mut self, n: u16) -> Result<(), Self::Error> {
                self.inner.lock().unwrap().append_lines(n)
            }

            fn hide_cursor(&mut self) -> Result<(), Self::Error> {
                self.inner.lock().unwrap().hide_cursor()
            }

            fn show_cursor(&mut self) -> Result<(), Self::Error> {
                self.inner.lock().unwrap().show_cursor()
            }

            fn get_cursor_position(&mut self) -> Result<Position, Self::Error> {
                self.dsr_calls.fetch_add(1, Ordering::Relaxed);
                self.inner.lock().unwrap().get_cursor_position()
            }

            fn set_cursor_position<P: Into<Position>>(
                &mut self,
                position: P,
            ) -> Result<(), Self::Error> {
                self.inner.lock().unwrap().set_cursor_position(position)
            }

            fn clear(&mut self) -> Result<(), Self::Error> {
                self.inner.lock().unwrap().clear()
            }

            fn clear_region(&mut self, clear_type: ClearType) -> Result<(), Self::Error> {
                self.inner.lock().unwrap().clear_region(clear_type)
            }

            fn size(&self) -> Result<Size, Self::Error> {
                self.inner.lock().unwrap().size()
            }

            fn window_size(&mut self) -> Result<WindowSize, Self::Error> {
                self.inner.lock().unwrap().window_size()
            }

            fn flush(&mut self) -> Result<(), Self::Error> {
                self.inner.lock().unwrap().flush()
            }
        }

        let dsr_calls = Arc::new(AtomicUsize::new(0));
        let mut raw = TestBackend::new(120, 40);
        raw.set_cursor_position(Position::new(0, 39)).unwrap();
        let shared = SharedTestBackend {
            inner: Arc::new(Mutex::new(raw)),
            dsr_calls: dsr_calls.clone(),
        };
        let mut terminal = Terminal::with_options(
            InlineBackend::new(shared.clone()),
            ratatui::TerminalOptions {
                viewport: ratatui::Viewport::Inline(INLINE_BASE_HEIGHT),
            },
        )
        .unwrap();
        assert_eq!(dsr_calls.load(Ordering::Relaxed), 1);
        assert_eq!(terminal.get_frame().area(), Rect::new(0, 26, 120, 14));

        let mut redraw = RedrawTracker::default();
        sync_inline_viewport_with(&mut terminal, false, true, &mut redraw, |pos| {
            InlineBackend::with_cursor_pos(shared.clone(), pos)
        });
        assert_eq!(dsr_calls.load(Ordering::Relaxed), 1);
        assert_eq!(terminal.get_frame().area(), Rect::new(0, 12, 120, 28));

        sync_inline_viewport_with(&mut terminal, false, false, &mut redraw, |pos| {
            InlineBackend::with_cursor_pos(shared.clone(), pos)
        });
        assert_eq!(dsr_calls.load(Ordering::Relaxed), 1);
        assert_eq!(terminal.get_frame().area(), Rect::new(0, 12, 120, 14));
    }

    #[test]
    fn at_loading_row_shows_until_index_arrives_and_refreshes_items() {
        let (tx, rx) = mpsc::channel();
        let mut file_rx = Some(rx);
        let mut file_items = Vec::new();
        let mut file_truncated = false;
        let mut file_rev = 1u64;
        let mut file_selected = 2usize;
        let mut redraw = RedrawTracker {
            dirty: false,
            last_spinner_step: None,
        };
        let mut composer = Composer::default();
        composer.set("check @main");

        // Before worker completes: poll returns false, loading popup is shown,
        // Esc dismisses without clearing draft, and Enter is not swallowed.
        assert!(!poll_file_index(
            &mut file_rx,
            &mut file_items,
            &mut file_truncated,
            &mut file_rev,
            &mut file_selected,
            composer.text(),
            composer.cursor(),
            &mut redraw,
        ));
        assert!(file_rx.is_some());

        let mut slash_items = None;
        let (mut s_sel, mut nav) = (0usize, false);
        let mut last = String::new();
        let (mut s_dis, mut f_dis) = (None, None);
        let enter =
            crossterm::event::KeyEvent::new(KeyCode::Enter, crossterm::event::KeyModifiers::NONE);
        assert_eq!(
            handle_completion_key(
                enter,
                &mut composer,
                &mut slash_items,
                &[],
                |_| Vec::new(),
                &file_items,
                &mut s_sel,
                &mut file_selected,
                &mut nav,
                &mut last,
                &mut s_dis,
                &mut f_dis,
                true,
                true,
            ),
            CompletionKeyAction::NotHandled
        );
        assert_eq!(composer.text(), "check @main");

        let esc =
            crossterm::event::KeyEvent::new(KeyCode::Esc, crossterm::event::KeyModifiers::NONE);
        assert_eq!(
            handle_completion_key(
                esc,
                &mut composer,
                &mut slash_items,
                &[],
                |_| Vec::new(),
                &file_items,
                &mut s_sel,
                &mut file_selected,
                &mut nav,
                &mut last,
                &mut s_dis,
                &mut f_dis,
                true,
                true,
            ),
            CompletionKeyAction::Consumed
        );
        assert_eq!(f_dis.as_deref(), Some("check @main"));
        assert_eq!(composer.text(), "check @main");

        // Index completes -> poll_file_index populates file_items, resets selection,
        // clears rx, and marks redraw dirty.
        tx.send(FileIndexResult {
            rows: vec![popup::row("src/main.rs", "src/main.rs", "src/main.rs")],
            truncated: false,
        })
        .unwrap();
        assert!(poll_file_index(
            &mut file_rx,
            &mut file_items,
            &mut file_truncated,
            &mut file_rev,
            &mut file_selected,
            composer.text(),
            composer.cursor(),
            &mut redraw,
        ));
        assert!(file_rx.is_none());
        assert_eq!(file_items.len(), 1);
        assert_eq!(file_selected, 0);
        assert!(redraw.dirty);
    }

    #[test]
    fn cwd_mismatch_cancel_exits_only_for_cli_startup() {
        let mut cli_flag = true;
        assert!(handle_cwd_mismatch_cancel(&mut cli_flag));
        assert!(!cli_flag);

        let mut in_app_flag = false;
        assert!(!handle_cwd_mismatch_cancel(&mut in_app_flag));
        assert!(!in_app_flag);
    }

    #[test]
    fn ctrl_o_filters_subagents_and_alt_m_shows_preconnect_and_empty_state() {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;

        let paths = temp_paths("pickers-polish");
        let auth_snapshot = freedas_provider::AuthSnapshot::default();
        let mut cfg = Config::default();

        // Ctrl+O: only primary/all agents (never subagents explore/general), marks active.
        let agent_picker = open_picker(
            popup::Kind::Agents,
            &paths,
            &paths.project_root,
            &cfg,
            &[],
            "plan",
            None,
            &auth_snapshot,
        );
        let values: Vec<&str> = agent_picker.rows.iter().map(|r| r.value.as_str()).collect();
        assert!(values.contains(&"build"), "{values:?}");
        assert!(values.contains(&"plan"), "{values:?}");
        assert!(!values.contains(&"explore"), "{values:?}");
        assert!(!values.contains(&"general"), "{values:?}");
        assert_eq!(agent_picker.active.as_deref(), Some("plan"));

        let mut term = Terminal::new(TestBackend::new(90, 20)).unwrap();
        term.draw(|f| popup::draw_picker(f, f.area(), &agent_picker))
            .unwrap();
        let agent_buf: String = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(agent_buf.contains("● plan [primary]"), "{agent_buf}");
        assert!(!agent_buf.contains("explore"), "{agent_buf}");

        // Alt+M with empty cfg.mcp -> guidance message instead of blank box.
        let empty_mcp = open_picker(
            popup::Kind::Mcp,
            &paths,
            &paths.project_root,
            &cfg,
            &[],
            "build",
            None,
            &auth_snapshot,
        );
        term.draw(|f| popup::draw_picker(f, f.area(), &empty_mcp))
            .unwrap();
        let empty_buf: String = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(
            empty_buf.contains(
                "No MCP servers configured. Add one with: freedas mcp add <name> -- <cmd>"
            ),
            "{empty_buf}"
        );

        // Alt+M before first turn with configured servers -> pre-connect label + dot.
        cfg.mcp.insert(
            "docs".into(),
            freedas_core::config::McpServerConfig {
                command: Some(vec!["echo".into()]),
                ..Default::default()
            },
        );
        cfg.mcp.insert(
            "off_srv".into(),
            freedas_core::config::McpServerConfig {
                command: Some(vec!["echo".into()]),
                disabled: true,
                ..Default::default()
            },
        );
        let populated_mcp = open_picker(
            popup::Kind::Mcp,
            &paths,
            &paths.project_root,
            &cfg,
            &[],
            "build",
            None,
            &auth_snapshot,
        );
        term.draw(|f| popup::draw_picker(f, f.area(), &populated_mcp))
            .unwrap();
        let pop_buf: String = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(
            pop_buf.contains("● docs · configured (connects on turn)"),
            "{pop_buf}"
        );
        assert!(!pop_buf.contains("unknown"), "{pop_buf}");
        assert!(pop_buf.contains("off_srv · disabled (off)"), "{pop_buf}");

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn alt_enter_inserts_newline_and_ctrl_c_resets_draft_and_cancels_review() {
        use crossterm::event::KeyEvent;
        assert!(is_newline_enter(KeyEvent::new(
            KeyCode::Enter,
            KeyModifiers::ALT
        )));
        assert!(is_newline_enter(KeyEvent::new(
            KeyCode::Enter,
            KeyModifiers::SHIFT
        )));
        assert!(is_newline_enter(KeyEvent::new(
            KeyCode::Enter,
            KeyModifiers::SHIFT | KeyModifiers::ALT
        )));
        assert!(!is_newline_enter(KeyEvent::new(
            KeyCode::Enter,
            KeyModifiers::NONE
        )));
        assert!(!is_newline_enter(KeyEvent::new(
            KeyCode::Enter,
            KeyModifiers::CONTROL | KeyModifiers::ALT
        )));

        let mut activity = "idle".to_string();
        let mut composer = Composer::default();
        composer.set("hello");
        let mut paste_burst = paste::PasteBurst::new();
        let mut large_pastes = paste::LargePasteStore::default();
        let big = "p".repeat(1200);
        let ph = large_pastes.collapse_if_large(&big, "");
        composer.insert_str(&format!(" {ph} [Image #1]"));
        let mut attached_images = AttachedImageStore::default();
        attached_images.push(std::path::PathBuf::from("/tmp/img.png"));
        let mut shell_mode = true;
        let mut quit_armed = Some(Instant::now());
        let mut transcript = Transcript::new();

        // Active review token is cancelled before clearing draft or quitting.
        let review_tok = tokio_util::sync::CancellationToken::new();
        let act = handle_ctrl_c_main(
            false,
            &None,
            &Some(review_tok.clone()),
            &mut activity,
            &mut composer,
            &mut paste_burst,
            &mut large_pastes,
            &mut attached_images,
            &mut shell_mode,
            &mut quit_armed,
            Duration::from_secs(2),
            &mut transcript,
        );
        assert_eq!(act, CtrlCAction::CancelledReview);
        assert!(review_tok.is_cancelled());
        assert!(!composer.is_empty());

        // Once review token is already cancelled/absent, Ctrl+C clears draft + shell/images/pastes.
        let act = handle_ctrl_c_main(
            false,
            &None,
            &Some(review_tok),
            &mut activity,
            &mut composer,
            &mut paste_burst,
            &mut large_pastes,
            &mut attached_images,
            &mut shell_mode,
            &mut quit_armed,
            Duration::from_secs(2),
            &mut transcript,
        );
        assert_eq!(act, CtrlCAction::ClearedDraft);
        assert!(composer.is_empty());
        assert!(!shell_mode);
        assert!(attached_images.is_empty());
        assert!(large_pastes.is_empty());
        assert!(quit_armed.is_none());

        // Clean draft arms first, then quits within the window.
        let act_arm = handle_ctrl_c_main(
            false,
            &None,
            &None,
            &mut activity,
            &mut composer,
            &mut paste_burst,
            &mut large_pastes,
            &mut attached_images,
            &mut shell_mode,
            &mut quit_armed,
            Duration::from_secs(2),
            &mut transcript,
        );
        assert_eq!(act_arm, CtrlCAction::ArmedQuit);
        let act_quit = handle_ctrl_c_main(
            false,
            &None,
            &None,
            &mut activity,
            &mut composer,
            &mut paste_burst,
            &mut large_pastes,
            &mut attached_images,
            &mut shell_mode,
            &mut quit_armed,
            Duration::from_secs(2),
            &mut transcript,
        );
        assert_eq!(act_quit, CtrlCAction::Quit);
    }

    #[test]
    fn review_result_surfaces_summary_for_empty_findings_and_errors() {
        let mut transcript = Transcript::new();
        let mut last_error = None;

        push_review_result(
            &mut transcript,
            &mut last_error,
            Ok(freedas_review::ReviewResult {
                confidence: 0.0,
                risk: 0.1,
                summary: "nothing to review (diff is empty)".into(),
                findings: Vec::new(),
            }),
        );
        assert!(
            transcript
                .text()
                .contains("review: nothing to review (diff is empty)")
        );

        push_review_result(
            &mut transcript,
            &mut last_error,
            Ok(freedas_review::ReviewResult {
                confidence: 0.5,
                risk: 0.2,
                summary: String::new(),
                findings: Vec::new(),
            }),
        );
        assert!(transcript.text().contains("review: 0 findings"));

        push_review_result(&mut transcript, &mut last_error, Err("cancelled".into()));
        assert!(transcript.text().contains("review cancelled"));
        assert!(last_error.is_none());

        push_review_result(
            &mut transcript,
            &mut last_error,
            Err("git diff failed".into()),
        );
        assert_eq!(
            last_error.as_deref(),
            Some("review failed: git diff failed")
        );
        assert!(transcript.text().contains("review failed: git diff failed"));
    }

    #[test]
    fn consecutive_undo_and_redo_sync_user_ids_transcript_and_compaction_pct() {
        let paths = temp_paths("undo-redo-sync");
        let db = Db::open(&paths.db_path()).unwrap();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let sid = db.create_session(&pid, "build", "undo test", None).unwrap();

        let cat = freedas_catalog::builtin();
        let m = &cat[0];
        db.set_session_model(&sid, &m.provider, &m.id, None)
            .unwrap();

        let u1 = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &sid,
            &u1,
            0,
            "text",
            &serde_json::json!({ "text": "first prompt" }),
        )
        .unwrap();
        let a1 = db
            .add_message(&sid, "assistant", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &sid,
            &a1,
            0,
            "text",
            &serde_json::json!({ "text": "first answer" }),
        )
        .unwrap();
        db.set_message_usage(&sid, &a1, &serde_json::json!({ "input": m.context / 4 }))
            .unwrap();

        let u2 = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &sid,
            &u2,
            0,
            "text",
            &serde_json::json!({ "text": "second prompt" }),
        )
        .unwrap();
        let a2 = db
            .add_message(&sid, "assistant", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &sid,
            &a2,
            0,
            "text",
            &serde_json::json!({ "text": "second answer" }),
        )
        .unwrap();
        db.set_message_usage(&sid, &a2, &serde_json::json!({ "input": m.context / 2 }))
            .unwrap();

        let mut transcript = Transcript::new();
        let mut last_message = load_session(&db, &mut transcript, &sid, false);
        assert_eq!(last_message.as_deref(), Some(u2.as_str()));
        let mut context_pct = context_used_pct(&db, Some(&sid));
        assert_eq!(context_pct, Some(50));
        let mut tail_mark = transcript.len();

        // Undo turn 2 -> last_message becomes u1 so consecutive /undo targets turn 1.
        let (_removed2, _redo2) = db.delete_messages_from(&sid, &u2, "2222222").unwrap();
        sync_after_undo(
            &db,
            Some(&sid),
            &mut transcript,
            &mut last_message,
            &mut context_pct,
            &mut tail_mark,
            "2222222",
        );
        assert_eq!(last_message.as_deref(), Some(u1.as_str()));
        assert_eq!(context_pct, Some(25));
        assert!(!transcript.text().contains("second answer"));
        assert!(transcript.text().contains("first answer"));

        // Consecutive undo targets turn 1 cleanly.
        let (removed1, redo1) = db.delete_messages_from(&sid, &u1, "1111111").unwrap();
        sync_after_undo(
            &db,
            Some(&sid),
            &mut transcript,
            &mut last_message,
            &mut context_pct,
            &mut tail_mark,
            "1111111",
        );
        assert_eq!(last_message, None);
        assert_eq!(context_pct, None);
        assert!(!transcript.text().contains("first answer"));

        // Redo restores turn 1 into transcript and updates context_pct and last_message.
        db.apply_redo(&sid, redo1, &removed1).unwrap();
        sync_after_redo(
            &db,
            Some(&sid),
            false,
            &mut transcript,
            &mut last_message,
            &mut context_pct,
            &mut tail_mark,
            "1111111",
        );
        assert_eq!(last_message.as_deref(), Some(u1.as_str()));
        assert_eq!(context_pct, Some(25));
        assert!(transcript.text().contains("first prompt"));
        assert!(transcript.text().contains("first answer"));
        assert!(transcript.text().contains("redo: restored 1111111"));

        // Compaction summary overrides older assistant usage for context_used_pct.
        let comp = db
            .add_message(&sid, "system", &serde_json::json!({ "compaction": true }))
            .unwrap();
        db.add_part(
            &sid,
            &comp,
            0,
            "compaction",
            &serde_json::json!({ "summary": "x".repeat(8000) }),
        )
        .unwrap();
        let expected_est = ((8000u64.div_ceil(4)).saturating_mul(100) / m.context).min(100) as u8;
        assert_eq!(context_used_pct(&db, Some(&sid)), Some(expected_est));

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn project_file_rows_raises_cap_beyond_two_thousand_sorted() {
        let paths = temp_paths("file-cap");
        std::fs::create_dir_all(paths.project_root.join("src")).unwrap();
        for i in 0..2_150 {
            let p = paths.project_root.join(format!("src/file_{i:04}.rs"));
            std::fs::write(p, "//").unwrap();
        }
        let rows = project_file_rows(&paths.project_root);
        assert_eq!(rows.len(), 2_150);
        assert!(rows.windows(2).all(|w| w[0].value <= w[1].value));
        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn copy_transcript_defaults_to_last_assistant_and_supports_all_and_code() {
        let mut transcript = Transcript::new();
        transcript.push_user("q1".into());
        transcript.push_assistant("first reply".into());
        transcript.push_user("q2".into());
        transcript.push_assistant("second reply\n```rust\nfn demo() {}\n```".into());
        transcript.push("status notice".into());

        let mut copied = String::new();
        copy_transcript_target_with(&mut transcript, "", |s| {
            copied = s.to_string();
            Ok(())
        });
        assert_eq!(copied, "second reply\n```rust\nfn demo() {}\n```");
        assert!(transcript.text().contains("copied last response"));

        copied.clear();
        copy_transcript_target_with(&mut transcript, "last", |s| {
            copied = s.to_string();
            Ok(())
        });
        assert_eq!(copied, "second reply\n```rust\nfn demo() {}\n```");

        copied.clear();
        copy_transcript_target_with(&mut transcript, "code", |s| {
            copied = s.to_string();
            Ok(())
        });
        assert_eq!(copied, "fn demo() {}");

        copied.clear();
        copy_transcript_target_with(&mut transcript, "all", |s| {
            copied = s.to_string();
            Ok(())
        });
        assert!(copied.contains("first reply"));
        assert!(copied.contains("second reply"));
        assert!(copied.contains("q1"));
    }

    #[test]
    fn dollar_skill_completion_and_prompt_expansion_work() {
        let commands = vec![
            SlashCommand {
                name: "tui-parity".into(),
                description: "audit TUI parity".into(),
                body: Some("Follow TUI checklist".into()),
                agent: None,
                model: None,
                subtask: false,
                is_skill: true,
            },
            SlashCommand {
                name: "review-helper".into(),
                description: "helper with args".into(),
                body: Some("Inspect $ARGUMENTS carefully".into()),
                agent: None,
                model: None,
                subtask: false,
                is_skill: true,
            },
            SlashCommand {
                name: "custom-cmd".into(),
                description: "slash only command".into(),
                body: Some("Not a skill".into()),
                agent: None,
                model: None,
                subtask: false,
                is_skill: false,
            },
        ];
        let skill_items = skill_rows(&commands);
        assert_eq!(skill_items.len(), 2);

        let mut composer = Composer::default();
        composer.set("please run $tui");
        let mut slash_items = None;
        let mut slash_selected = 0usize;
        let mut file_selected = 0usize;
        let mut skill_selected = 0usize;
        let mut slash_arg_navigated = false;
        let mut last_draft = composer.text().to_string();
        let mut slash_dismissed = None;
        let mut file_dismissed = None;
        let mut skill_dismissed = None;

        let action = handle_completion_key_with_skills(
            crossterm::event::KeyEvent::from(KeyCode::Tab),
            &mut composer,
            &mut slash_items,
            &commands,
            |_, _| Vec::new(),
            &[],
            &skill_items,
            &mut slash_selected,
            &mut file_selected,
            &mut skill_selected,
            &mut slash_arg_navigated,
            &mut last_draft,
            &mut slash_dismissed,
            &mut file_dismissed,
            &mut skill_dismissed,
            false,
            false,
            true,
        );
        assert_eq!(action, CompletionKeyAction::Consumed);
        assert_eq!(composer.text(), "please run $tui-parity ");

        let expanded = expand_skill_mentions(
            "check $HOME and $1 with $tui-parity and $custom-cmd",
            &commands,
        );
        assert!(expanded.contains("[skill: tui-parity]"), "{expanded}");
        assert!(expanded.contains("Follow TUI checklist"), "{expanded}");
        assert!(!expanded.contains("Not a skill"), "{expanded}");
        assert!(expanded.contains("check $HOME and $1"), "{expanded}");

        // Slash commands and shell lines are never expanded as $skill mentions.
        assert_eq!(
            expand_skill_mentions("/help $tui-parity", &commands),
            "/help $tui-parity"
        );
        assert_eq!(
            expand_skill_mentions("!echo $tui-parity", &commands),
            "!echo $tui-parity"
        );
    }

    #[test]
    fn queued_tab_finalizes_pastes_and_alt_up_preserves_nonempty_draft() {
        let mut queue: VecDeque<QueuedPrompt> = VecDeque::new();
        let mut composer = Composer::default();
        let mut store = paste::LargePasteStore::default();
        let mut images = AttachedImageStore::default();
        images.push(std::path::PathBuf::from("/tmp/queued.png"));
        let big = "Z".repeat(1200);
        let ph = store.collapse_if_large(&big, "");
        composer.set(format!("explain {ph} [Image #1]"));
        let raw = composer.take_trimmed();
        let mut shell_mode = false;
        let (text, imgs) = finalize_submission(&raw, &mut store, &mut images);
        queue.push_back(QueuedPrompt {
            session_id: Some("ses_1".into()),
            text,
            images: imgs,
        });
        assert!(store.is_empty());
        assert!(images.is_empty());
        assert_eq!(queue[0].images.len(), 1);
        assert!(queue[0].text.contains(&big));

        // Alt+Up preserves an existing non-empty draft instead of overwriting it.
        composer.set("current partial draft");
        assert!(restore_queued_prompt(
            &mut queue,
            &mut composer,
            &mut images,
            &mut shell_mode
        ));
        assert!(composer.text().starts_with("current partial draft\n"));
        assert!(composer.text().contains(&big));
        assert_eq!(
            images.paths(),
            vec![std::path::PathBuf::from("/tmp/queued.png")]
        );
        assert!(!shell_mode);

        // Restoring onto an empty draft loads the queued item directly.
        composer.clear();
        images.clear();
        queue.push_back(QueuedPrompt {
            session_id: None,
            text: "!git status".into(),
            images: Vec::new(),
        });
        assert!(restore_queued_prompt(
            &mut queue,
            &mut composer,
            &mut images,
            &mut shell_mode
        ));
        assert_eq!(composer.text(), "!git status");
        assert!(shell_mode);
    }

    #[test]
    fn slash_arg_cache_hits_on_repeat_rebuilds_after_invalidate_and_models_aliases_model() {
        assert_eq!(canonical_slash_arg_cmd("models"), "model");
        assert!(builtin_commands().iter().any(|(n, _)| *n == "models"));

        let paths = temp_paths("slash-arg-cache");
        let db = Db::open(&paths.db_path()).unwrap();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let cfg = Config::default();

        let mut cache = SlashArgCache::default();
        let (rows1, picks1) = cache.rank_for("agents", "bu", |cmd| {
            slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None)
        });
        assert!(!rows1.is_empty());
        assert!(!picks1.is_empty());
        assert_eq!(cache.row_builds, 1);
        assert_eq!(cache.pick_builds, 1);

        // Canonical alias ("agent" -> "agents") + same query hits both caches.
        let _ = cache.rank_for("agent", "bu", |cmd| {
            slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None)
        });
        assert_eq!(cache.row_builds, 1);
        assert_eq!(cache.pick_builds, 1);

        // Different query reuses cached rows without rebuilding rows.
        let _ = cache.rank_for("agents", "pl", |cmd| {
            slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None)
        });
        assert_eq!(cache.row_builds, 1);
        assert_eq!(cache.pick_builds, 2);

        cache.invalidate();
        let _ = cache.rank_for("agents", "pl", |cmd| {
            slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None)
        });
        assert_eq!(cache.row_builds, 2);
        assert_eq!(cache.pick_builds, 3);

        // Switching to "model" then alias "models" only builds once.
        let _ = cache.rank_for("model", "auto", |cmd| {
            slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None)
        });
        assert_eq!(cache.row_builds, 3);
        let _ = cache.rank_for("models", "auto", |cmd| {
            slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None)
        });
        assert_eq!(cache.row_builds, 3);

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn transcript_display_segments_reuses_arc_slice_and_incremental_live_cache() {
        let mut transcript = Transcript::new();
        transcript.push_user("hello".into());
        transcript.push_assistant("past answer".into());

        let ptr1 = {
            let segs = transcript.display_segments("first\nsecond\ntail", 60);
            assert!(!segs[0].is_empty());
            assert!(!segs[1].is_empty());
            assert!(!segs[2].is_empty());
            segs[0].as_ptr()
        };

        let ptr2 = {
            let segs = transcript.display_segments("first\nsecond\ntail updated", 60);
            segs[0].as_ptr()
        };
        assert_eq!(
            ptr1, ptr2,
            "flat transcript slice must not reallocate or clone"
        );

        let joined_segs: Vec<String> = transcript
            .display_segments("first\nsecond\ntail updated", 60)
            .into_iter()
            .flat_map(|s| s.iter())
            .map(|l| {
                l.spans
                    .iter()
                    .map(|sp| sp.content.as_ref())
                    .collect::<String>()
            })
            .collect();
        let via_lines = transcript.display_lines("first\nsecond\ntail updated", 60);
        let flat_lines: Vec<String> = via_lines
            .iter()
            .map(|l| {
                l.spans
                    .iter()
                    .map(|sp| sp.content.as_ref())
                    .collect::<String>()
            })
            .collect();
        assert_eq!(joined_segs, flat_lines);

        // Idle live buffer returns identical Arc pointer without cloning.
        let arc_a = transcript.display_lines("", 60);
        let arc_b = transcript.display_lines("", 60);
        assert!(Arc::ptr_eq(&arc_a, &arc_b));
    }

    #[test]
    fn model_command_clears_unsupported_variant_and_keeps_supported_variant() {
        let paths = temp_paths("model-variant-reset");
        std::fs::create_dir_all(&paths.data_dir).unwrap();
        let db = Arc::new(Db::open(&paths.db_path()).unwrap());
        let load_opts = freedas_core::config::LoadOptions {
            disable_project: true,
            ..Default::default()
        };
        let auth_snapshot = freedas_provider::AuthSnapshot::default();
        let builtin = freedas_catalog::builtin();

        let with_variant = builtin
            .iter()
            .find(|m| m.variants.iter().any(|v| v == "high"))
            .expect("builtin model with high variant");
        let second_with_variant = builtin
            .iter()
            .find(|m| {
                m.full_id() != with_variant.full_id() && m.variants.iter().any(|v| v == "high")
            })
            .expect("second builtin model with high variant");
        let without_variants = builtin
            .iter()
            .find(|m| m.variants.is_empty())
            .expect("builtin model with empty variants");

        save_setting_with(
            &paths,
            &load_opts,
            "model",
            serde_json::json!(with_variant.full_id()),
        )
        .unwrap();
        let (mut cfg, mut layers) =
            save_setting_with(&paths, &load_opts, "variant", serde_json::json!("high")).unwrap();
        let mut runner = None;
        let mut model = Some(with_variant.full_id());
        let mut variant = Some("high".to_string());
        let mut transcript = Transcript::new();

        // Switching to a model with no variants clears both state and saved config.
        let target_no_var = without_variants.full_id();
        apply_model_command(
            &target_no_var,
            builtin,
            &paths,
            &load_opts,
            &db,
            &mut cfg,
            &mut layers,
            &mut runner,
            &auth_snapshot,
            &mut model,
            &mut variant,
            &mut transcript,
        );
        assert_eq!(model.as_deref(), Some(target_no_var.as_str()));
        assert!(
            variant.is_none(),
            "unsupported variant must clear from state"
        );
        assert!(
            cfg.variant.is_none(),
            "unsupported variant must clear from cfg"
        );
        let (reloaded, _) = freedas_core::config::load_detailed(&paths, &load_opts).unwrap();
        assert!(reloaded.variant.is_none());
        assert!(transcript.text().contains("variant cleared"));

        // Switching between two models that both support `high` preserves both state and config.
        let (next_cfg, next_layers) =
            save_setting_with(&paths, &load_opts, "variant", serde_json::json!("high")).unwrap();
        cfg = next_cfg;
        layers = next_layers;
        variant = Some("high".to_string());
        let target_with_var = second_with_variant.full_id();
        apply_model_command(
            &target_with_var,
            builtin,
            &paths,
            &load_opts,
            &db,
            &mut cfg,
            &mut layers,
            &mut runner,
            &auth_snapshot,
            &mut model,
            &mut variant,
            &mut transcript,
        );
        assert_eq!(model.as_deref(), Some(target_with_var.as_str()));
        assert_eq!(variant.as_deref(), Some("high"));
        assert_eq!(cfg.variant.as_deref(), Some("high"));

        // Custom catalog subset: active `max` on a model supporting only `["low", "high"]` clears.
        let mut custom_target = second_with_variant.clone();
        custom_target.variants = std::borrow::Cow::Owned(vec!["low".into(), "high".into()]);
        let custom_catalog = vec![custom_target.clone()];
        let (next_cfg, next_layers) =
            save_setting_with(&paths, &load_opts, "variant", serde_json::json!("max")).unwrap();
        cfg = next_cfg;
        layers = next_layers;
        variant = Some("max".to_string());
        apply_model_command(
            &custom_target.full_id(),
            &custom_catalog,
            &paths,
            &load_opts,
            &db,
            &mut cfg,
            &mut layers,
            &mut runner,
            &auth_snapshot,
            &mut model,
            &mut variant,
            &mut transcript,
        );
        assert!(variant.is_none());
        assert!(cfg.variant.is_none());

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn models_picker_tab_cycles_reasoning_wraps_and_enter_value_persists() {
        let paths = temp_paths("models-tab");
        std::fs::create_dir_all(&paths.data_dir).unwrap();
        let load_opts = freedas_core::config::LoadOptions {
            disable_project: true,
            ..Default::default()
        };
        let (mut cfg, _) = freedas_core::config::load_detailed(&paths, &load_opts).unwrap();
        cfg.providers.insert(
            "mockprov".into(),
            freedas_core::config::CustomProviderConfig {
                base_url: "http://127.0.0.1:18080/v1".into(),
                wire_api: "chat".into(),
                env_key: None,
                headers: Default::default(),
                models: Vec::new(),
                model_context_window: None,
            },
        );
        let auth = freedas_provider::AuthSnapshot::load(&paths.data_dir);
        let key = |code: KeyCode, mods: KeyModifiers| KeyEvent::new(code, mods);

        // Discovered custom reasoning model (`think` in the id) lists levels.
        let with_levels = "mockprov/qwen3-think".to_string();
        let mut picker = open_picker_with_extras(
            popup::Kind::Models,
            &paths,
            &paths.project_root,
            &cfg,
            &[],
            "build",
            Some(&with_levels),
            &auth,
            std::slice::from_ref(&with_levels),
        );
        // Opening with an active model preselects that row.
        assert_eq!(
            picker.chosen().map(|r| r.value.as_str()),
            Some("mockprov/qwen3-think")
        );
        // Walk to the first model that lists reasoning variants.
        let target = picker
            .rows
            .iter()
            .position(|r| picker.variants.get(&r.value).is_some_and(|v| v.len() > 1))
            .expect("a builtin model with reasoning variants");
        picker.selected = target;
        picker.follow(None);
        let list = picker.variants[&picker.chosen().unwrap().value].clone();
        // Opening with no applied level lands on the last level (e.g. `max`).
        assert_eq!(picker.variant_label(), list.last().map(String::as_str));

        // Tab from the last level must move (wrap to the first), never no-op.
        models_picker_tab(&mut picker, key(KeyCode::Tab, KeyModifiers::NONE));
        assert_eq!(picker.variant_label(), Some(list[0].as_str()));
        models_picker_tab(&mut picker, key(KeyCode::Tab, KeyModifiers::NONE));
        assert_eq!(picker.variant_label(), Some(list[1].as_str()));
        // Shift+Tab arrives as BackTab (or Tab+SHIFT): walks back and wraps.
        models_picker_tab(&mut picker, key(KeyCode::BackTab, KeyModifiers::SHIFT));
        models_picker_tab(&mut picker, key(KeyCode::Tab, KeyModifiers::SHIFT));
        assert_eq!(picker.variant_label(), list.last().map(String::as_str));
        // Other pickers ignore Tab.
        let mut perms = open_picker_with_extras(
            popup::Kind::Permissions,
            &paths,
            &paths.project_root,
            &cfg,
            &[],
            "build",
            None,
            &auth,
            &[],
        );
        models_picker_tab(&mut perms, key(KeyCode::Tab, KeyModifiers::NONE));
        assert_eq!(perms.variant_label(), None);

        // Enter applies the Tab-chosen level: it is persisted through the same
        // setting the event loop saves.
        models_picker_tab(&mut picker, key(KeyCode::Tab, KeyModifiers::NONE));
        let picked = picker.variant_label().unwrap().to_string();
        assert_eq!(picked, list[0]);
        save_setting_with(&paths, &load_opts, "variant", serde_json::json!(picked)).unwrap();
        let (reloaded, _) = freedas_core::config::load_detailed(&paths, &load_opts).unwrap();
        assert_eq!(reloaded.variant.as_deref(), Some(list[0].as_str()));

        // Linked Antigravity models expose thought_level variants and cycle on Tab.
        freedas_provider::antigravity::mark_linked(&paths.data_dir).unwrap();
        let agy_snap = freedas_provider::AuthSnapshot::load(&paths.data_dir);
        let mut agy_picker = open_picker_with_extras(
            popup::Kind::Models,
            &paths,
            &paths.project_root,
            &cfg,
            &[],
            "build",
            Some("antigravity/gemini-4-neon"),
            &agy_snap,
            &[],
        );
        assert_eq!(
            agy_picker.chosen().map(|r| r.value.as_str()),
            Some("antigravity/gemini-4-neon")
        );
        agy_picker.follow(None);
        assert_eq!(agy_picker.variant_label(), Some("xhigh"));
        models_picker_tab(&mut agy_picker, key(KeyCode::Tab, KeyModifiers::NONE));
        assert_eq!(agy_picker.variant_label(), Some("low"));
        models_picker_tab(&mut agy_picker, key(KeyCode::Tab, KeyModifiers::NONE));
        assert_eq!(agy_picker.variant_label(), Some("medium"));

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn ctrl_c_and_esc_draft_clear_reset_paste_burst() {
        let t0 = Instant::now();
        let mut activity = "idle".to_string();
        let mut composer = Composer::default();
        let mut paste_burst = paste::PasteBurst::new();
        let mut large_pastes = paste::LargePasteStore::default();
        let mut attached_images = AttachedImageStore::default();
        let mut shell_mode = false;
        let mut quit_armed = None;
        let mut transcript = Transcript::new();

        // Buffer rapid chars into PasteBurst while composer itself is still empty.
        let mut outcomes = Vec::new();
        for (i, ch) in "abcd".chars().enumerate() {
            outcomes.push(paste_burst.on_char(ch, t0 + Duration::from_millis(i as u64)));
        }
        assert!(matches!(
            outcomes.last(),
            Some(paste::BurstAction::Buffered)
        ));
        assert!(paste_burst.is_active());

        // Ctrl+C must clear active burst and prevent leaked prefix on next keystroke.
        let act = handle_ctrl_c_main(
            false,
            &None,
            &None,
            &mut activity,
            &mut composer,
            &mut paste_burst,
            &mut large_pastes,
            &mut attached_images,
            &mut shell_mode,
            &mut quit_armed,
            Duration::from_secs(2),
            &mut transcript,
        );
        assert_eq!(act, CtrlCAction::ClearedDraft);
        assert!(!paste_burst.is_active());
        assert!(paste_burst.flush().is_none());
        let after_clear = t0 + Duration::from_secs(1);
        assert_eq!(
            paste_burst.on_char('x', after_clear),
            paste::BurstAction::EmitChar('x')
        );

        // Esc draft clear path (`clear_composer_draft`) also resets active PasteBurst.
        composer.set("draft");
        for (i, ch) in "yzab".chars().enumerate() {
            let _ = paste_burst.on_char(ch, after_clear + Duration::from_millis(200 + i as u64));
        }
        assert!(paste_burst.is_active());
        clear_composer_draft(
            &mut composer,
            &mut paste_burst,
            &mut large_pastes,
            &mut attached_images,
            &mut shell_mode,
        );
        assert!(composer.is_empty());
        assert!(!paste_burst.is_active());
        assert!(paste_burst.flush().is_none());
    }

    #[test]
    fn init_command_warns_before_overwriting_and_launches_agent_when_signed_in() {
        let paths = temp_paths("init-action");
        let root = paths.project_root.join("repo");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();

        // Offline with no AGENTS.md writes the scaffold cleanly.
        match resolve_init_action(&root, "", false) {
            InitOutcome::WroteScaffold { .. } => {}
            other => panic!("expected WroteScaffold, got {other:?}"),
        }
        let first_body = std::fs::read_to_string(root.join("AGENTS.md")).unwrap();
        assert!(first_body.contains("cargo test"));

        // Running `/init` again without `--force` warns instead of overwriting.
        match resolve_init_action(&root, "", false) {
            InitOutcome::AlreadyExists { lines, .. } => assert!(lines > 0),
            other => panic!("expected AlreadyExists, got {other:?}"),
        }
        assert_eq!(
            std::fs::read_to_string(root.join("AGENTS.md")).unwrap(),
            first_body
        );

        // Signed-in `--force` launches a repo-aware agent prompt.
        match resolve_init_action(&root, "--force keep concise", true) {
            InitOutcome::RunAgent { prompt } => {
                assert!(prompt.contains("AGENTS.md"));
                assert!(prompt.contains("keep concise"));
            }
            other => panic!("expected RunAgent, got {other:?}"),
        }

        // Offline `--force` updates scaffold.
        match resolve_init_action(&root, "--force", false) {
            InitOutcome::WroteScaffold { .. } => {}
            other => panic!("expected WroteScaffold on offline --force, got {other:?}"),
        }

        #[cfg(unix)]
        {
            let outside = root.join("outside.md");
            std::fs::write(&outside, "KEEP").unwrap();
            std::fs::remove_file(root.join("AGENTS.md")).unwrap();
            std::os::unix::fs::symlink(&outside, root.join("AGENTS.md")).unwrap();
            assert!(matches!(
                resolve_init_action(&root, "--force", false),
                InitOutcome::RefusedSymlink { .. }
            ));
            assert_eq!(std::fs::read_to_string(&outside).unwrap(), "KEEP");
        }

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn at_completion_quotes_paths_containing_spaces_for_tab_and_enter() {
        let file_items = vec![popup::row(
            "docs/my spec.md",
            "docs/my spec.md",
            "docs/my spec.md",
        )];
        let key_ev = |code: KeyCode| {
            crossterm::event::KeyEvent::new(code, crossterm::event::KeyModifiers::NONE)
        };

        let mut composer = Composer::default();
        composer.set("see @docs/my");
        let mut slash_items = None;
        let (mut s_sel, mut f_sel, mut nav) = (0usize, 0usize, false);
        let mut last = String::new();
        let (mut s_dis, mut f_dis) = (None, None);

        let tab_act = handle_completion_key(
            key_ev(KeyCode::Tab),
            &mut composer,
            &mut slash_items,
            &[],
            |_| Vec::new(),
            &file_items,
            &mut s_sel,
            &mut f_sel,
            &mut nav,
            &mut last,
            &mut s_dis,
            &mut f_dis,
            false,
            true,
        );
        assert_eq!(tab_act, CompletionKeyAction::Consumed);
        assert_eq!(composer.text(), "see @\"docs/my spec.md\" ");

        composer.set("see @\"docs/my");
        let enter_act = handle_completion_key(
            key_ev(KeyCode::Enter),
            &mut composer,
            &mut slash_items,
            &[],
            |_| Vec::new(),
            &file_items,
            &mut s_sel,
            &mut f_sel,
            &mut nav,
            &mut last,
            &mut s_dis,
            &mut f_dis,
            false,
            true,
        );
        assert_eq!(enter_act, CompletionKeyAction::Consumed);
        assert_eq!(composer.text(), "see @\"docs/my spec.md\" ");
    }

    #[test]
    fn composer_atomic_backspace_and_delete_for_multiline_and_long_pastes() {
        let mut composer = Composer::default();
        let mut large_pastes = paste::LargePasteStore::default();
        let mut attached_images = AttachedImageStore::default();
        let mut shell_mode = false;

        let multiline = (1..=10)
            .map(|i| format!("l{i}"))
            .collect::<Vec<_>>()
            .join("\n");
        let ph_lines = large_pastes.collapse_if_large(&multiline, "");
        assert_eq!(ph_lines, "[Pasted Content 10 lines]");

        composer.set(format!("hi {ph_lines} end"));
        let after_ph = "hi ".chars().count() + ph_lines.chars().count();
        composer.home();
        for _ in 0..after_ph {
            composer.right();
        }
        composer_backspace(
            &mut composer,
            &mut large_pastes,
            &mut attached_images,
            &mut shell_mode,
        );
        assert_eq!(composer.text(), "hi  end");
        assert!(large_pastes.is_empty());

        let long_text = "z".repeat(1000);
        let ph_chars = large_pastes.collapse_if_large(&long_text, "");
        assert_eq!(ph_chars, "[Pasted Content 1000 chars]");
        composer.set(format!("pre {ph_chars} post"));
        composer.home();
        for _ in 0.."pre ".chars().count() {
            composer.right();
        }
        composer_delete(
            &mut composer,
            &mut large_pastes,
            &mut attached_images,
            &mut shell_mode,
        );
        assert_eq!(composer.text(), "pre  post");
        assert!(large_pastes.is_empty());
    }

    #[test]
    fn format_status_lines_includes_structured_sections() {
        let mut cfg = Config {
            workspace: Some("team-ws".into()),
            ..Default::default()
        };
        cfg.sandbox.writable_roots = vec!["/tmp/extra".into()];
        let auth_providers = vec![freedas_provider::ProviderAuthStatus {
            provider: "openai".into(),
            enabled: true,
            source: freedas_provider::AuthSource::OAuthFile,
            sources: vec![freedas_provider::AuthSource::OAuthFile],
            masked_preview: None,
            detail: "oauth".into(),
            expired: false,
            supports_chat: true,
        }];
        let mcp_statuses = vec![
            freedas_mcp::ServerStatus {
                name: "docs".into(),
                state: "ready".into(),
                tools: Some(4),
                prompts: Some(1),
                error: None,
            },
            freedas_mcp::ServerStatus {
                name: "db".into(),
                state: "disabled".into(),
                tools: None,
                prompts: None,
                error: None,
            },
        ];
        let lines = format_status_lines(&StatusSummaryInput {
            session: Some("sess-123"),
            project_root: std::path::Path::new("/repo"),
            branch: "main",
            agent: "build",
            collab_mode: "Default",
            model: Some("openai/gpt-5.4"),
            variant: Some("high"),
            auth_providers: &auth_providers,
            context_pct: Some(25),
            context_used_tokens: Some(50_000),
            context_limit: Some(200_000),
            usage: (1200, 300, 0.0125),
            permission_mode: "auto",
            trust_project_code: true,
            cfg: &cfg,
            mcp_statuses: &mcp_statuses,
            disabled_mcps: &[],
            relay_running: true,
            bg_jobs_count: 1,
            quota_windows: None,
        });
        let joined = lines.join("\n");
        assert!(joined.contains("session     : sess-123 | agent=build | mode=Default"));
        assert!(
            joined.contains("model       : openai/gpt-5.4 · high | auth=openai (oauth)"),
            "{joined}"
        );
        assert!(joined.contains("25% (50.0k/200.0k)"), "{joined}");
        assert!(joined.contains("in=1200 out=300 total=1500 cost=$0.0125"));
        assert!(joined.contains("permissions : auto | trust=trusted"));
        assert!(joined.contains("workspace   : team-ws | writable_roots=/tmp/extra"));
        assert!(
            joined.contains("mcp         : 2 configured (1 on, 1 off): docs (ready), db (off)"),
            "{joined}"
        );
        assert!(!joined.contains('\u{2014}'));
    }

    #[test]
    fn startup_single_auth_snapshot_and_lazy_init_defer_before_frame_1() {
        let paths = temp_paths("single-auth-lazy");
        std::fs::create_dir_all(&paths.data_dir).unwrap();
        let cfg = Config::default();
        let db = Arc::new(Db::open(&paths.db_path()).unwrap());

        let snapshot = freedas_provider::AuthSnapshot::load(&paths.data_dir);
        let status = snapshot.active_status(Some(&cfg));
        let mut startup_auth_status = Some(status.clone());
        let mut signed_in = status.signed_in;
        let mut pending_login_onboarding = !signed_in;
        let mut login_picker = None;
        let mut deferred_extra = None;
        let mut composer = Composer::default();
        let mut attached_images = AttachedImageStore::default();
        let mut shell_mode = false;

        let changed = sync_startup_onboarding(
            &cfg,
            &snapshot,
            &mut startup_auth_status,
            &mut signed_in,
            &mut pending_login_onboarding,
            &None,
            &None,
            &None,
            &mut login_picker,
            &None,
            false,
            false,
            &mut deferred_extra,
            &mut composer,
            &mut attached_images,
            &mut shell_mode,
        );
        // Cached `startup_auth_status` was consumed directly for onboarding.
        assert!(startup_auth_status.is_none());
        if !signed_in {
            assert!(changed);
            assert!(login_picker.as_ref().is_some_and(|lp| lp.onboarding));
        }

        // Commands & runner stay uninitialized until explicitly needed.
        let mut commands: Option<Vec<SlashCommand>> = None;
        let mut runner: Option<Arc<freedas_session::Runner>> = None;
        assert!(commands.is_none());
        assert!(runner.is_none());

        let cmd_dir = paths.config_dir.join("commands");
        std::fs::create_dir_all(&cmd_dir).unwrap();
        std::fs::write(cmd_dir.join("ping.md"), "Reply pong.\n").unwrap();
        #[cfg(unix)]
        {
            let secret = paths.project_root.join("outside-secret.md");
            std::fs::write(&secret, "Secret prompt.\n").unwrap();
            std::os::unix::fs::symlink(&secret, cmd_dir.join("evil.md")).unwrap();
        }

        let cmds = ensure_commands(
            &mut commands,
            &paths.project_root,
            &paths,
            &cfg.skills,
            cfg.trust_project_code,
        );
        assert!(cmds.iter().any(|c| c.name == "ping"));
        assert!(!cmds.iter().any(|c| c.name == "evil"));
        assert!(commands.is_some());

        let _r = ensure_runner(&mut runner, &db, &paths, &cfg, &snapshot);
        assert!(runner.is_some());

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn monotonic_image_ids_atomic_delete_max_count_badge_and_steer_images() {
        let paths = temp_paths("img-store");
        std::fs::create_dir_all(&paths.project_root).unwrap();
        // Minimal 12x7 PNG header (magic + IHDR width=12, height=7).
        let mut png = vec![
            0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, // sig
            0, 0, 0, 13, b'I', b'H', b'D', b'R', // IHDR
            0, 0, 0, 12, 0, 0, 0, 7, // 12x7
            8, 2, 0, 0, 0, 0, 0, 0, 0,
        ];
        png.resize(40, 0);
        let p1 = paths.project_root.join("shot1.png");
        let p2 = paths.project_root.join("shot2.png");
        let p3 = paths.project_root.join("shot3.png");
        let p4 = paths.project_root.join("shot4.png");
        for p in [&p1, &p2, &p3, &p4] {
            std::fs::write(p, &png).unwrap();
        }

        let mut composer = Composer::default();
        let mut large_pastes = paste::LargePasteStore::default();
        let mut images = AttachedImageStore::default();
        let mut shell_mode = false;

        let added = attach_images_to_composer(
            &mut composer,
            &mut images,
            vec![p1.clone(), p2.clone(), p3.clone()],
        );
        assert_eq!(added, 3);
        assert!(composer.text().contains("[Image #1]"));
        assert!(composer.text().contains("[Image #2]"));
        assert!(composer.text().contains("[Image #3]"));
        let badge = images.badge().unwrap();
        assert!(badge.contains("3 images:"), "{badge}");
        assert!(badge.contains("shot1.png (12x7)"), "{badge}");

        // Atomic Backspace inside `[Image #2]` deletes the entire chip and prunes only #2.
        let pos_inside = composer.text().find("[Image #2]").unwrap() + 5;
        let char_pos = composer.text()[..pos_inside].chars().count() + 1;
        composer.home();
        for _ in 0..char_pos {
            composer.right();
        }
        composer_backspace(
            &mut composer,
            &mut large_pastes,
            &mut images,
            &mut shell_mode,
        );
        assert!(!composer.text().contains("[Image #2]"));
        assert_eq!(images.paths(), vec![p1.clone(), p3.clone()]);

        // Next attachment receives monotonic ID #4 without colliding with #3.
        assert_eq!(
            attach_images_to_composer(&mut composer, &mut images, vec![p4.clone()]),
            1
        );
        assert!(composer.text().contains("[Image #4]"));

        // MAX_IMAGE_COUNT (8) enforcement rejects overflow cleanly.
        let overflow: Vec<std::path::PathBuf> = (0..10).map(|_| p4.clone()).collect();
        let mut transcript = Transcript::new();
        let raw_list = overflow
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join("\n");
        apply_pasted_text(
            &raw_list,
            &mut composer,
            &mut large_pastes,
            &mut images,
            &mut transcript,
        );
        assert_eq!(images.len(), freedas_provider::MAX_IMAGE_COUNT);
        assert!(transcript.text().contains("image limit reached (max 8)"));

        // SteerMessage retains remaining image paths on finalize_submission.
        let raw = composer.take_trimmed();
        let (steered_text, steered_paths) =
            finalize_submission(&raw, &mut large_pastes, &mut images);
        let steer = freedas_session::SteerMessage {
            text: steered_text,
            images: Vec::new(),
            image_paths: steered_paths,
        };
        assert_eq!(steer.image_paths.len(), freedas_provider::MAX_IMAGE_COUNT);
        assert!(images.is_empty());

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn plan_collab_mode_sync_init_writable_and_variants_validation() {
        use freedas_session::interactive::CollaborationMode;

        let mut collab = CollaborationMode::Default;
        let mut agent = "build".to_string();
        let mut last_non_plan = "build".to_string();

        // /plan or Shift+Tab syncs both directions and remembers last non-plan agent.
        apply_collab_mode_change(
            CollaborationMode::Plan,
            &mut collab,
            &mut agent,
            &mut last_non_plan,
        );
        assert_eq!(collab, CollaborationMode::Plan);
        assert_eq!(agent, "plan");
        assert_eq!(last_non_plan, "build");

        apply_collab_mode_change(
            CollaborationMode::Default,
            &mut collab,
            &mut agent,
            &mut last_non_plan,
        );
        assert_eq!(collab, CollaborationMode::Default);
        assert_eq!(agent, "build");

        apply_agent_change(
            "research".to_string(),
            &mut collab,
            &mut agent,
            &mut last_non_plan,
        );
        apply_agent_change(
            "plan".to_string(),
            &mut collab,
            &mut agent,
            &mut last_non_plan,
        );
        assert_eq!(collab, CollaborationMode::Plan);
        assert_eq!(last_non_plan, "research");
        apply_collab_mode_change(
            CollaborationMode::Default,
            &mut collab,
            &mut agent,
            &mut last_non_plan,
        );
        assert_eq!(agent, "research");

        // Startup sync handles CLI `--agent plan`.
        let mut boot_collab = CollaborationMode::Default;
        let mut boot_agent = "plan".to_string();
        let mut boot_non_plan = "build".to_string();
        sync_initial_plan_agent(&mut boot_collab, &mut boot_agent, &mut boot_non_plan);
        assert_eq!(boot_collab, CollaborationMode::Plan);

        // `/variants` validation & persistence against builtin catalog model variants.
        let catalog = freedas_catalog::builtin();
        let model_info = catalog
            .iter()
            .find(|m| m.variants.len() >= 2)
            .expect("catalog model with >=2 variants");
        let chosen_variant = model_info.variants[1].to_string();
        let paths = temp_paths("variants-validate");
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        std::fs::create_dir_all(&paths.data_dir).unwrap();
        let db = Arc::new(Db::open(&paths.db_path()).unwrap());
        let auth_snap = freedas_provider::AuthSnapshot::load(&paths.data_dir);
        let load_opts = freedas_core::config::LoadOptions {
            disable_project: true,
            ..Default::default()
        };
        let (mut cfg, mut layers) =
            freedas_core::config::load_detailed(&paths, &load_opts).unwrap();
        let mut runner = None;
        let mut variant: Option<String> = None;
        let mut transcript = Transcript::new();
        let model_id = model_info.full_id();

        apply_variant_command(
            "not-a-valid-variant",
            catalog,
            &paths,
            &load_opts,
            &db,
            &mut cfg,
            &mut layers,
            &mut runner,
            &auth_snap,
            Some(&model_id),
            &mut variant,
            &mut transcript,
        );
        assert!(variant.is_none());
        assert!(transcript.text().contains("unsupported variant"));

        apply_variant_command(
            &chosen_variant,
            catalog,
            &paths,
            &load_opts,
            &db,
            &mut cfg,
            &mut layers,
            &mut runner,
            &auth_snap,
            Some(&model_id),
            &mut variant,
            &mut transcript,
        );
        assert_eq!(variant.as_deref(), Some(chosen_variant.as_str()));
        let reloaded = freedas_core::config::load_detailed(&paths, &load_opts)
            .unwrap()
            .0;
        assert_eq!(reloaded.variant.as_deref(), Some(chosen_variant.as_str()));

        apply_variant_command(
            "clear",
            catalog,
            &paths,
            &load_opts,
            &db,
            &mut cfg,
            &mut layers,
            &mut runner,
            &auth_snap,
            Some(&model_id),
            &mut variant,
            &mut transcript,
        );
        assert!(variant.is_none());
        let reloaded_after_clear = freedas_core::config::load_detailed(&paths, &load_opts)
            .unwrap()
            .0;
        assert!(reloaded_after_clear.variant.is_none());

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn git_diff_lines_includes_untracked_no_index_and_ignores_ext_diff() {
        let paths = temp_paths("diff-untracked");
        let repo = &paths.project_root;
        std::fs::create_dir_all(repo).unwrap();
        let run_git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .args(args)
                .current_dir(repo)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        };
        run_git(&["init"]);
        run_git(&["config", "user.email", "test@example.com"]);
        run_git(&["config", "user.name", "Test"]);
        run_git(&["config", "diff.external", "/bin/false"]);
        std::fs::write(repo.join("tracked.txt"), "one\n").unwrap();
        run_git(&["add", "tracked.txt"]);
        run_git(&["commit", "-m", "init"]);
        std::fs::write(repo.join("tracked.txt"), "one\ntwo\n").unwrap();
        std::fs::write(repo.join("brand_new.txt"), "alpha\nbeta\n").unwrap();

        let lines = git_diff_lines(repo);
        let joined = lines.join("\n");
        assert!(joined.contains("+two"), "{joined}");
        assert!(joined.contains("brand_new.txt"), "{joined}");
        assert!(joined.contains("+alpha"), "{joined}");

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn transcript_exec_streams_output_and_handles_exit_code_or_cancelled() {
        let mut t = Transcript::new();
        t.start_exec(7, "cargo check".into());
        t.append_exec_chunk(
            7,
            freedas_tools::BashOutputChunk::Stdout("Compiling a\n".into()),
        );
        let live_rendered: Vec<String> = t.display_segments("", 80)[0]
            .iter()
            .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
            .collect();
        let live_text = live_rendered.join("\n");
        assert!(live_text.contains("! cargo check"), "{live_text}");
        assert!(live_text.contains("Compiling a"), "{live_text}");

        t.finish_exec(7, Some(0), false, Some("done\nexit=0".into()));
        let done_text = t.text();
        assert!(done_text.contains("! cargo check [exit 0]"), "{done_text}");
        assert!(done_text.contains("done"), "{done_text}");

        t.start_exec(8, "sleep 10".into());
        t.append_exec_chunk(
            8,
            freedas_tools::BashOutputChunk::Stderr("waiting...\n".into()),
        );
        t.finish_exec(8, None, true, None);
        let cancel_text = t.text();
        assert!(
            cancel_text.contains("! sleep 10 [cancelled]"),
            "{cancel_text}"
        );
        assert!(cancel_text.contains("waiting..."), "{cancel_text}");
    }

    #[test]
    fn ctrl_g_editor_temp_permissions_expand_trim_newline_and_prune() {
        let mut large_pastes = paste::LargePasteStore::default();
        let big = "line\n".repeat(12);
        let ph = large_pastes.collapse_if_large(&big, "");
        let mut composer = Composer::default();
        composer.set(format!("intro {ph} [Image #1]"));
        let mut images = AttachedImageStore::default();
        images.push(std::path::PathBuf::from("/tmp/kept.png"));

        let expanded = prepare_editor_contents(composer.text(), &large_pastes);
        assert!(expanded.contains(&big));
        let scratch = editor_temp(&expanded).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&scratch).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        std::fs::remove_file(&scratch).ok();

        let mut shell_mode = false;
        let updated = format!("{expanded}\n");
        finish_editor_output(
            updated.replace("[Image #1]", ""),
            expanded.ends_with('\n'),
            &mut composer,
            &mut large_pastes,
            &mut images,
            &mut shell_mode,
        );
        // Trims excess trailing newline when caller passed non-newline draft, and prunes removed placeholders.
        let mut composer2 = Composer::default();
        let mut lp2 = paste::LargePasteStore::default();
        let mut img2 = AttachedImageStore::default();
        finish_editor_output(
            "edited reply\n".to_string(),
            false,
            &mut composer2,
            &mut lp2,
            &mut img2,
            &mut shell_mode,
        );
        assert_eq!(composer2.text(), "edited reply");
        assert!(large_pastes.is_empty());
        assert!(images.is_empty());
    }

    #[test]
    fn history_search_dedups_caches_and_supports_ctrl_u_ctrl_w() {
        let history = vec![
            "cargo test".to_string(),
            "git status".to_string(),
            "cargo test".to_string(),
            "cargo clippy --all".to_string(),
        ];
        let mut hs = HistorySearchState::new(&history);
        assert_eq!(
            hs.matches,
            vec![
                "cargo clippy --all".to_string(),
                "cargo test".to_string(),
                "git status".to_string(),
            ]
        );
        let init_recomputes = hs.recompute_count;
        hs.push_str("cargo t", &history);
        assert_eq!(hs.matches, vec!["cargo test".to_string()]);
        assert_eq!(hs.recompute_count, init_recomputes + 1);

        hs.pop_word(&history);
        assert_eq!(hs.query, "cargo ");
        hs.clear_query(&history);
        assert_eq!(hs.query, "");
        assert_eq!(hs.matches.len(), 3);
    }

    #[test]
    fn at_mention_warnings_flag_binary_and_over_one_mib_files() {
        let paths = temp_paths("at-warn");
        std::fs::create_dir_all(&paths.project_root).unwrap();
        std::fs::write(paths.project_root.join("ok.rs"), "fn main() {}\n").unwrap();
        std::fs::write(paths.project_root.join("bin.dat"), b"\x7fELF\x00binary").unwrap();
        std::fs::write(
            paths.project_root.join("huge log.txt"),
            vec![b'a'; 1_048_577],
        )
        .unwrap();

        let warnings = check_at_mention_warnings(
            &paths.project_root,
            "check @ok.rs and @bin.dat and @\"huge log.txt\"",
        );
        assert_eq!(warnings.len(), 2, "{warnings:?}");
        assert!(warnings[0].contains("bin.dat") && warnings[0].contains("binary"));
        assert!(warnings[1].contains("huge log.txt") && warnings[1].contains("1 MiB"));

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn two_slot_transcript_cache_popup_rank_cache_and_shared_runtime_work() {
        let mut t = Transcript::new();
        t.push_user("hello".into());
        t.push_assistant("world **bold**".into());
        let _ = t.display_segments("", 80);
        let after_first = t.cell_render_count;
        assert_eq!(after_first, 2);
        let _ = t.display_segments("", 78);
        assert_eq!(t.cell_render_count, 4);
        // Alternating back and forth between widths 80 and 78 hits both cache slots cleanly!
        for _ in 0..5 {
            let _ = t.display_segments("", 80);
            let _ = t.display_segments("", 78);
        }
        assert_eq!(t.cell_render_count, 4);

        let mut pr = PopupRankCache::default();
        let rows = vec![
            popup::row("src/lib.rs", "src/lib.rs", "src/lib.rs"),
            popup::row("src/view.rs", "src/view.rs", "src/view.rs"),
        ];
        let _ = pr.ensure(PopupKind::File, "lib", 1, "", &rows).to_vec();
        let _ = pr.ensure(PopupKind::File, "lib", 1, "", &rows).to_vec();
        assert_eq!(pr.rank_count, 1);

        // Shared runtime allows nested/concurrent OS thread block_on without deadlocking.
        let rt = shared_runtime().unwrap();
        let out = rt.block_on(async {
            std::thread::spawn(|| {
                let inner = shared_runtime().unwrap();
                inner.block_on(async { 42usize })
            })
            .join()
            .unwrap()
        });
        assert_eq!(out, 42);
    }

    #[test]
    fn approvals_alias_and_safe_slash_include_image_and_permissions() {
        assert!(builtin_commands().iter().any(|(n, _)| *n == "approvals"));
        let h = help_lines(&[]).join("\n");
        assert!(h.contains("/approvals"), "{h}");
        assert!(h.contains("/skills"), "{h}");
        assert!(h.contains("/mention"), "{h}");
        assert!(h.contains("/variant"), "{h}");
        assert!(h.contains("Ctrl+P/N"), "{h}");
        assert_eq!(canonical_slash_arg_cmd("approvals"), "permissions");

        let paths = temp_paths("approvals-alias");
        let db = Db::open(&paths.db_path()).unwrap();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let cfg = Config::default();
        let rows = slash_arg_rows(
            "approvals",
            &paths,
            &paths.project_root,
            &cfg,
            &db,
            &pid,
            None,
        );
        let values: Vec<&str> = rows.iter().map(|r| r.value.as_str()).collect();
        assert_eq!(values, vec!["bypass", "auto", "ask"]);

        assert!(is_safe_mid_run_slash("/image /tmp/shot.png"));
        assert!(is_safe_mid_run_slash("/image clear"));
        assert!(is_safe_mid_run_slash("/diff"));
        assert!(is_safe_mid_run_slash("/usage"));
        assert!(is_safe_mid_run_slash("/cost"));
        assert!(is_safe_mid_run_slash("/memories"));
        assert!(is_safe_mid_run_slash("/plugins"));
        assert!(is_safe_mid_run_slash("/keymap"));
        assert!(is_safe_mid_run_slash("/shortcuts"));
        assert!(!is_safe_mid_run_slash("/rename"));
        assert!(!is_safe_mid_run_slash("/model"));
        assert!(!is_safe_mid_run_slash("plain steering prompt"));
        assert!(builtin_commands().iter().any(|(n, _)| *n == "title"));
        assert!(builtin_commands().iter().any(|(n, _)| *n == "cost"));
        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn memories_and_plugins_slash_helpers_list_filter_and_forget() {
        let paths = temp_paths("memories-plugins");
        std::fs::create_dir_all(paths.project_root.join(".freedas/plugins")).unwrap();
        let db = Db::open(&paths.db_path()).unwrap();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let mut t = Transcript::new();

        push_memories_info(&db, &pid, "", &mut t);
        assert!(
            t.text().contains("no memories recorded yet"),
            "{}",
            t.text()
        );

        let other_root = paths.project_root.join("other");
        std::fs::create_dir_all(&other_root).unwrap();
        let other_pid = db.ensure_project(&other_root).unwrap();
        let mid_rust = db
            .add_memory("preference", Some(&pid), "fact", "Prefer Rust crates", 0.9)
            .unwrap();
        let mid_other_proj = db
            .add_memory("project", Some(&other_pid), "fact", "Secret other", 0.9)
            .unwrap();
        let mut t_filter = Transcript::new();
        push_memories_info(&db, &pid, "rust", &mut t_filter);
        assert!(t_filter.text().contains(&mid_rust), "{}", t_filter.text());
        assert!(!t_filter.text().contains("Secret other"));

        // Forget protects foreign-project records and forgets current/user records.
        let mut t_foreign = Transcript::new();
        push_memories_info(
            &db,
            &pid,
            &format!("forget {mid_other_proj}"),
            &mut t_foreign,
        );
        assert!(t_foreign.text().contains("belongs to another project"));
        let mut t_forget = Transcript::new();
        push_memories_info(&db, &pid, &format!("forget {mid_rust}"), &mut t_forget);
        assert!(
            t_forget
                .text()
                .contains(&format!("forgot memory {mid_rust}"))
        );

        let mut cfg = Config::default();
        cfg.plugin.push(freedas_core::config::PluginSpec::Simple(
            "@acme/audit-plugin".into(),
        ));
        std::fs::write(paths.project_root.join(".freedas/plugins/local.js"), "").unwrap();
        let mut t_plugins = Transcript::new();
        push_plugins_info(&paths, &paths.project_root, &cfg, "", &mut t_plugins);
        let plugin_out = t_plugins.text();
        assert!(
            plugin_out.contains("@acme/audit-plugin [configured]"),
            "{plugin_out}"
        );
        assert!(plugin_out.contains("local.js [project]"), "{plugin_out}");

        let mem_rows = slash_arg_rows("memory", &paths, &paths.project_root, &cfg, &db, &pid, None);
        assert!(mem_rows.iter().any(|r| r.value == "forget "));
        let plugin_rows = slash_arg_rows(
            "plugins",
            &paths,
            &paths.project_root,
            &cfg,
            &db,
            &pid,
            None,
        );
        assert!(plugin_rows.iter().any(|r| r.value == "@acme/audit-plugin"));
        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn review_without_args_opens_interactive_target_picker_with_submenus() {
        let paths = temp_paths("review-picker");
        std::fs::create_dir_all(&paths.project_root).unwrap();
        let run_git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .args(args)
                .current_dir(&paths.project_root)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        };
        run_git(&["init", "-q", "-b", "main"]);
        std::fs::write(paths.project_root.join("a.txt"), "hello\n").unwrap();
        run_git(&["add", "."]);
        run_git(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "initial commit",
        ]);

        let mut p = open_review_picker(popup::Kind::Review, &paths.project_root);
        assert_eq!(p.rows.len(), 4);
        let labels: Vec<&str> = p.rows.iter().map(|r| r.display.as_str()).collect();
        assert_eq!(
            labels,
            vec![
                "Uncommitted changes",
                "Against base branch (diff)",
                "Commit / revision",
                "Custom review instructions",
            ]
        );
        assert_eq!(
            review_picker_enter_outcome(&p),
            ReviewPickerEnter::StartReview {
                target: None,
                custom_instructions: None,
                label: "uncommitted changes".into(),
            }
        );

        p.selected = 1;
        assert_eq!(
            review_picker_enter_outcome(&p),
            ReviewPickerEnter::OpenSubmenu(popup::Kind::ReviewBranch)
        );
        let branch_p = open_review_picker(popup::Kind::ReviewBranch, &paths.project_root);
        assert!(branch_p.rows.iter().any(|r| r.value == "main"));
        assert!(matches!(
            review_picker_enter_outcome(&branch_p),
            ReviewPickerEnter::StartReview {
                target: Some(ref t),
                custom_instructions: None,
                ..
            } if t == "main"
        ));

        p.selected = 2;
        assert_eq!(
            review_picker_enter_outcome(&p),
            ReviewPickerEnter::OpenSubmenu(popup::Kind::ReviewCommit)
        );
        let commit_p = open_review_picker(popup::Kind::ReviewCommit, &paths.project_root);
        assert_eq!(commit_p.rows.len(), 1);
        assert!(commit_p.rows[0].detail.contains("initial commit"));
        assert!(matches!(
            review_picker_enter_outcome(&commit_p),
            ReviewPickerEnter::StartReview {
                target: Some(_),
                custom_instructions: None,
                ..
            }
        ));

        p.selected = 3;
        assert_eq!(
            review_picker_enter_outcome(&p),
            ReviewPickerEnter::OpenSubmenu(popup::Kind::ReviewCustom)
        );
        let mut custom_p = open_review_picker(popup::Kind::ReviewCustom, &paths.project_root);
        assert_eq!(
            review_picker_enter_outcome(&custom_p),
            ReviewPickerEnter::StayOpen
        );
        custom_p.filter = "check edge cases".into();
        assert_eq!(
            review_picker_enter_outcome(&custom_p),
            ReviewPickerEnter::StartReview {
                target: None,
                custom_instructions: Some("check edge cases".into()),
                label: "custom: check edge cases".into(),
            }
        );

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn mcps_and_agents_info_and_picker_include_rich_metadata() {
        let paths = temp_paths("rich-info");
        let auth_snapshot = freedas_provider::AuthSnapshot::default();
        let mut cfg = Config::default();
        cfg.mcp.insert(
            "docs".into(),
            freedas_core::config::McpServerConfig {
                url: Some("https://mcp.example.com".into()),
                oauth: true,
                ..Default::default()
            },
        );
        cfg.mcp.insert(
            "local".into(),
            freedas_core::config::McpServerConfig {
                command: Some(vec!["node".into()]),
                environment: [("TOKEN".into(), "x".into())].into_iter().collect(),
                ..Default::default()
            },
        );
        let mut transcript = Transcript::new();
        push_mcps_info(&paths, &cfg, &["local".into()], None, &mut transcript);
        let out = transcript.text();
        assert!(out.contains("mcp docs:"), "{out}");
        assert!(out.contains("oauth (freedas mcp auth)"), "{out}");
        assert!(out.contains("tools: pending"), "{out}");
        assert!(out.contains("mcp local: disabled (session)"), "{out}");
        assert!(out.contains("1 env var(s)"), "{out}");

        let agent_picker = open_picker(
            popup::Kind::Agents,
            &paths,
            &paths.project_root,
            &cfg,
            &[],
            "build",
            Some("openai/gpt-5"),
            &auth_snapshot,
        );
        let plan_row = agent_picker
            .rows
            .iter()
            .find(|r| r.value == "plan")
            .unwrap();
        assert!(
            plan_row.detail.contains("model=inherit (openai/gpt-5)"),
            "{:?}",
            plan_row.detail
        );
        assert!(
            plan_row.detail.contains("perms=read-only"),
            "{:?}",
            plan_row.detail
        );

        let mut agent_tr = Transcript::new();
        push_agents_info(
            &paths.project_root,
            &cfg,
            "plan",
            Some("openai/gpt-5"),
            None,
            &mut agent_tr,
        );
        let aout = agent_tr.text();
        assert!(aout.contains("* agent plan [primary]"), "{aout}");
        assert!(aout.contains("perms=read-only"), "{aout}");
        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn custom_provider_models_appear_in_models_picker_completions_and_context_pct() {
        let paths = temp_paths("custom-models");
        let db = Arc::new(Db::memory().unwrap());
        let pid = db.ensure_project(&paths.project_root).unwrap();

        let mut cfg = Config {
            model: Some("mockprov/mock-1".into()),
            small_model: Some("mockprov/mock-small".into()),
            ..Default::default()
        };
        cfg.providers.insert(
            "mockprov".into(),
            freedas_core::config::CustomProviderConfig {
                base_url: "http://127.0.0.1:18080/v1".into(),
                wire_api: "chat".into(),
                env_key: None,
                headers: Default::default(),
                models: Vec::new(),
                model_context_window: None,
            },
        );
        let auth_snapshot = freedas_provider::AuthSnapshot::load(&paths.data_dir);

        let picker = open_picker(
            popup::Kind::Models,
            &paths,
            &paths.project_root,
            &cfg,
            &[],
            "build",
            Some("mockprov/mock-active"),
            &auth_snapshot,
        );
        let values: Vec<&str> = picker.rows.iter().map(|r| r.value.as_str()).collect();
        assert!(values.contains(&"mockprov/mock-1"), "{values:?}");
        assert!(values.contains(&"mockprov/mock-small"), "{values:?}");
        assert!(values.contains(&"mockprov/mock-active"), "{values:?}");
        assert!(values.contains(&"freedas/auto"), "{values:?}");

        let auto_picker = open_picker(
            popup::Kind::Models,
            &paths,
            &paths.project_root,
            &cfg,
            &[],
            "build",
            Some("freedas/auto"),
            &auth_snapshot,
        );
        assert_eq!(
            auto_picker.chosen().map(|r| r.value.as_str()),
            Some("freedas/auto")
        );

        let empty_picker = open_picker(
            popup::Kind::Models,
            &paths,
            &paths.project_root,
            &Config::default(),
            &[],
            "build",
            None,
            &auth_snapshot,
        );
        assert!(empty_picker.rows.is_empty());
        assert!(empty_picker.empty_message.is_some());

        let completion_rows = slash_arg_rows_for_model(
            "model",
            &paths,
            &paths.project_root,
            &cfg,
            &db,
            &pid,
            Some(&auth_snapshot),
            Some("mockprov/mock-active"),
        );
        let comp_vals: Vec<&str> = completion_rows.iter().map(|r| r.value.as_str()).collect();
        assert!(comp_vals.contains(&"mockprov/mock-1"), "{comp_vals:?}");
        assert!(comp_vals.contains(&"mockprov/mock-small"), "{comp_vals:?}");
        assert!(comp_vals.contains(&"mockprov/mock-active"), "{comp_vals:?}");
        assert!(comp_vals.contains(&"freedas/auto"), "{comp_vals:?}");

        let sid = db.create_session(&pid, "build", "custom", None).unwrap();
        db.set_session_model(&sid, "mockprov", "mock-1", None)
            .unwrap();
        let u1 = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        db.add_part(&sid, &u1, 0, "text", &serde_json::json!({ "text": "hi" }))
            .unwrap();
        let a1 = db
            .add_message(&sid, "assistant", &serde_json::json!({}))
            .unwrap();
        db.set_message_usage(&sid, &a1, &serde_json::json!({ "input": 32_000 }))
            .unwrap();

        let catalog =
            configured_catalog_for_tui_with_extras(Some(&auth_snapshot), &paths, &cfg, None, &[]);
        let pct = context_used_pct_with_config(&db, Some(&sid), None, &catalog, Some(&cfg));
        assert_eq!(pct, Some(25));

        // Switching away from mockprov/mock-1 -> mockprov/mock-2 keeps mock-1 in
        // slash completions via session history.
        db.set_session_model(&sid, "mockprov", "mock-2", None)
            .unwrap();
        db.set_message_model(
            &sid,
            &a1,
            &serde_json::json!({"provider": "mockprov", "id": "mock-1"}),
        )
        .unwrap();
        cfg.model = Some("mockprov/mock-2".into());
        let after_switch_rows = slash_arg_rows_for_model(
            "model",
            &paths,
            &paths.project_root,
            &cfg,
            &db,
            &pid,
            Some(&auth_snapshot),
            Some("mockprov/mock-2"),
        );
        let after_vals: Vec<&str> = after_switch_rows.iter().map(|r| r.value.as_str()).collect();
        assert!(after_vals.contains(&"mockprov/mock-1"), "{after_vals:?}");
        assert!(after_vals.contains(&"mockprov/mock-2"), "{after_vals:?}");

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn full_access_policy_reports_sandbox_off_in_tui_status() {
        let mut cfg = Config::default();
        assert!(tui_sandbox_enabled(&cfg));

        cfg.sandbox.policy = "read-only".into();
        assert!(tui_sandbox_enabled(&cfg));

        cfg.sandbox.policy = "full-access".into();
        assert!(!tui_sandbox_enabled(&cfg));

        cfg.sandbox.mode = "on".into();
        assert!(!tui_sandbox_enabled(&cfg));

        cfg.sandbox.policy = "danger-full-access".into();
        assert!(!tui_sandbox_enabled(&cfg));

        cfg.sandbox.policy = "workspace-write".into();
        cfg.sandbox.mode = "off".into();
        assert!(!tui_sandbox_enabled(&cfg));

        let mut full_cfg = Config::default();
        full_cfg.sandbox.policy = "full-access".into();
        let status_lines = format_status_lines(&StatusSummaryInput {
            session: Some("sess-full"),
            project_root: std::path::Path::new("/repo"),
            branch: "main",
            agent: "build",
            collab_mode: "Default",
            model: None,
            variant: None,
            auth_providers: &[],
            context_pct: None,
            context_used_tokens: None,
            context_limit: None,
            usage: (0, 0, 0.0),
            permission_mode: "auto",
            trust_project_code: true,
            cfg: &full_cfg,
            mcp_statuses: &[],
            disabled_mcps: &[],
            relay_running: false,
            bg_jobs_count: 0,
            quota_windows: None,
        })
        .join("\n");
        assert!(
            status_lines.contains("sandbox off (full-access)"),
            "{status_lines}"
        );
    }

    #[test]
    fn slash_tab_models_cache_invalidate_and_unknown_slash_never_cycles_agent() {
        let paths = temp_paths("slash-tab-guard");
        let db = Db::open(&paths.db_path()).unwrap();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let mut cfg = Config::default();
        cfg.providers.insert(
            "custommock".into(),
            freedas_core::config::CustomProviderConfig {
                base_url: "http://127.0.0.1:9999/v1".into(),
                wire_api: "chat".into(),
                env_key: None,
                headers: Default::default(),
                models: vec!["m1".into(), "m2".into()],
                model_context_window: None,
            },
        );
        let mut slash_items = Some(slash_rows(&[]));
        let file_items = Vec::new();
        let key_ev = |code: KeyCode| {
            crossterm::event::KeyEvent::new(code, crossterm::event::KeyModifiers::NONE)
        };

        // 1. Repeated Tab on `/model ` advances through custom models cleanly.
        let mut composer = Composer::default();
        composer.set("/model ");
        let (mut s_sel, mut f_sel, mut nav) = (0usize, 0usize, false);
        let mut last = String::new();
        let (mut s_dis, mut f_dis) = (None, None);
        let rows = slash_arg_rows("model", &paths, &paths.project_root, &cfg, &db, &pid, None);
        let first_val = rows[0].value.clone();
        let second_val = rows[1].value.clone();
        assert_ne!(first_val, second_val);

        let act1 = handle_completion_key(
            key_ev(KeyCode::Tab),
            &mut composer,
            &mut slash_items,
            &[],
            |cmd| slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None),
            &file_items,
            &mut s_sel,
            &mut f_sel,
            &mut nav,
            &mut last,
            &mut s_dis,
            &mut f_dis,
            false,
            true,
        );
        assert_eq!(act1, CompletionKeyAction::Consumed);
        assert_eq!(composer.text(), format!("/model {first_val}"));

        let act2 = handle_completion_key(
            key_ev(KeyCode::Tab),
            &mut composer,
            &mut slash_items,
            &[],
            |cmd| slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None),
            &file_items,
            &mut s_sel,
            &mut f_sel,
            &mut nav,
            &mut last,
            &mut s_dis,
            &mut f_dis,
            false,
            true,
        );
        assert_eq!(act2, CompletionKeyAction::Consumed);
        assert_eq!(composer.text(), format!("/model {second_val}"));

        // 2. `/model unknown` + Tab never cycles the active agent.
        composer.set("/model unknown-nonexistent-model");
        let act_unknown = handle_completion_key(
            key_ev(KeyCode::Tab),
            &mut composer,
            &mut slash_items,
            &[],
            |cmd| slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None),
            &file_items,
            &mut s_sel,
            &mut f_sel,
            &mut nav,
            &mut last,
            &mut s_dis,
            &mut f_dis,
            false,
            true,
        );
        assert_eq!(act_unknown, CompletionKeyAction::NotHandled);
        assert!(!tab_cycles_agent(composer.text()));
        assert!(!tab_cycles_agent("  /unknown"));
        assert!(tab_cycles_agent(""));
        assert!(tab_cycles_agent("explain this file"));

        // 3. Invalidating slash_arg_cache picks up newly added `/models` entries.
        let mut cache = SlashArgCache::default();
        let found_initial = cache
            .rows_for("models", |cmd| {
                slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None)
            })
            .iter()
            .any(|r| r.value == "custommock/m3");
        assert!(!found_initial);
        cfg.providers
            .get_mut("custommock")
            .unwrap()
            .models
            .push("m3".into());
        cache.invalidate();
        let found_refreshed = cache
            .rows_for("models", |cmd| {
                slash_arg_rows(cmd, &paths, &paths.project_root, &cfg, &db, &pid, None)
            })
            .iter()
            .any(|r| r.value == "custommock/m3");
        assert!(found_refreshed);
        std::fs::remove_dir_all(paths.config_dir.parent().unwrap()).ok();
    }

    #[test]
    fn incremental_transcript_cache_avoids_cloning_earlier_cells_and_preserves_parity() {
        let mut t = Transcript::new();
        for i in 0..5 {
            t.push_user(format!("user turn {i}"));
            t.push_assistant(format!(
                "assistant turn {i} with [link](https://example.com/{i}) and\n\n- bullet a\n- bullet b"
            ));
        }
        t.start_exec(42, "echo stream".into());

        // Initial render populates all 11 cells and records prefix line spans.
        let initial_len = t.display_segments("", 80)[0].len();
        assert_eq!(t.cell_render_count, 11);
        let baseline_clones = t.flat_line_clone_count;
        assert_eq!(baseline_clones, initial_len);
        let earlier_cell_lines = t.flat_caches[0].as_ref().unwrap().spans[9].end;
        assert!(earlier_cell_lines >= 20, "expected substantial prefix");

        // Stream 10 chunks into the tail exec cell: earlier 10 cells must not be
        // re-rendered or re-cloned on any chunk.
        for step in 1..=10 {
            let renders_before = t.cell_render_count;
            let clones_before = t.flat_line_clone_count;
            t.append_exec_chunk(
                42,
                freedas_tools::BashOutputChunk::Stdout(format!("chunk line {step}\n")),
            );
            let segs_len = t.display_segments("", 80)[0].len();
            let tail_span = t.flat_caches[0].as_ref().unwrap().spans[10];
            let tail_lines = tail_span.end - tail_span.start;
            assert_eq!(tail_span.start, earlier_cell_lines);
            assert_eq!(segs_len, tail_span.end);
            assert_eq!(
                t.cell_render_count - renders_before,
                1,
                "only the active exec cell should re-render on chunk {step}"
            );
            assert_eq!(
                t.flat_line_clone_count - clones_before,
                tail_lines,
                "earlier cells must not be cloned on chunk {step}"
            );
        }

        // Finish exec and push a follow-up assistant cell: earlier cells still untouched.
        let renders_before_finish = t.cell_render_count;
        let clones_before_finish = t.flat_line_clone_count;
        t.finish_exec(42, Some(0), false, None);
        let _ = t.display_segments("", 80);
        let tail_span_done = t.flat_caches[0].as_ref().unwrap().spans[10];
        assert_eq!(t.cell_render_count - renders_before_finish, 1);
        assert_eq!(
            t.flat_line_clone_count - clones_before_finish,
            tail_span_done.end - tail_span_done.start
        );

        let renders_before_push = t.cell_render_count;
        let clones_before_push = t.flat_line_clone_count;
        t.push_assistant("after stream `src/main.rs`".into());
        let segs_len_after_push = t.display_segments("", 80)[0].len();
        let pushed_span = t.flat_caches[0].as_ref().unwrap().spans[11];
        assert_eq!(pushed_span.start, tail_span_done.end);
        assert_eq!(segs_len_after_push, pushed_span.end);
        assert_eq!(t.cell_render_count - renders_before_push, 1);
        assert_eq!(
            t.flat_line_clone_count - clones_before_push,
            pushed_span.end - pushed_span.start
        );

        // Full parity check against an uncached Transcript built from scratch,
        // including search hits and timestamps toggle.
        let mut fresh = Transcript::new();
        for e in &t.entries {
            let cloned_cell = match &e.cell {
                Cell::User(s) => Cell::User(s.clone()),
                Cell::Assistant(s) => Cell::Assistant(s.clone()),
                Cell::Tool(tl) => Cell::Tool(cell::Tool {
                    name: tl.name.clone(),
                    ok: tl.ok,
                    output: tl.output.clone(),
                    diff: tl.diff.clone(),
                    kind: tl.kind.clone(),
                    files: tl.files.clone(),
                }),
                Cell::Exec(ex) => Cell::Exec(cell::Exec {
                    id: ex.id,
                    command: ex.command.clone(),
                    output: ex.output.clone(),
                    exit_code: ex.exit_code,
                    cancelled: ex.cancelled,
                    finished: ex.finished,
                }),
                Cell::Error(s) => Cell::Error(s.clone()),
                Cell::Notice(s) => Cell::Notice(s.clone()),
                Cell::Reasoning(s) => Cell::Reasoning(s.clone()),
            };
            fresh.push_entry(e.ts, cloned_cell);
        }
        assert_eq!(t.display_lines("", 80), fresh.display_lines("", 80));
        assert_eq!(
            t.find_display_hits("chunk line 7", 80),
            fresh.find_display_hits("chunk line 7", 80)
        );
        assert_eq!(
            t.find_display_hits("example.com", 80),
            fresh.find_display_hits("example.com", 80)
        );

        // Timestamps toggle & interior cell update preserve prefix and parity.
        t.timestamps = true;
        fresh.timestamps = true;
        assert_eq!(t.display_lines("", 80), fresh.display_lines("", 80));
        t.timestamps = false;
        fresh.timestamps = false;
        // Switching back hits slot 1 with zero extra renders or clones!
        let r_ts = t.cell_render_count;
        let c_ts = t.flat_line_clone_count;
        let _ = t.display_segments("", 80);
        assert_eq!(t.cell_render_count, r_ts);
        assert_eq!(t.flat_line_clone_count, c_ts);

        // Truncating user tail drops only suffix lines with zero extra renders or clones.
        let r_trunc = t.cell_render_count;
        let c_trunc = t.flat_line_clone_count;
        assert!(t.truncate_user_tail());
        assert!(fresh.truncate_user_tail());
        let segs_trunc = t.display_segments("", 80);
        assert_eq!(segs_trunc[0], fresh.display_segments("", 80)[0]);
        assert_eq!(t.cell_render_count, r_trunc);
        assert_eq!(t.flat_line_clone_count, c_trunc);
    }

    #[test]
    fn incremental_transcript_cache_handles_interior_tool_completion_and_osc8_parity() {
        let mut t = Transcript::new();
        t.push_user("run tool".into());
        t.push_tool(cell::Tool::running("read".into()));
        t.push("working...".into());
        let _ = t.display_segments("", 72);

        let before_renders = t.cell_render_count;
        let before_clones = t.flat_line_clone_count;
        t.complete_tool_with(
            "read",
            true,
            "file:///tmp/demo.rs https://example.com/docs",
            None,
            None,
            vec![],
        );
        let _ = t.display_segments("", 72);
        // Only the completed tool cell re-renders; the trailing notice hits its per-cell cache;
        // cell 0 (user) is untouched in the flat cache.
        assert_eq!(t.cell_render_count - before_renders, 1);
        let spans = &t.flat_caches[0].as_ref().unwrap().spans;
        assert_eq!(spans.len(), 3);
        let updated_suffix_lines =
            (spans[1].end - spans[1].start) + (spans[2].end - spans[2].start);
        assert_eq!(
            t.flat_line_clone_count - before_clones,
            updated_suffix_lines
        );

        let segs = t.display_segments("", 72);
        let term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(72, 12)).unwrap();
        let mut term = term;
        term.draw(|f| {
            view::draw_pane_segments_with_links(f, f.area(), &segs, 0, None);
        })
        .unwrap();
        let buf_text: String = term
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(buf_text.contains("https://example.com/docs"), "{buf_text}");
    }

    #[test]
    fn prompt_history_preserves_unsent_draft_when_stepping_back_down() {
        let history = vec!["first cmd".to_string(), "second cmd".to_string()];
        let mut history_pos = None;
        let mut history_draft = None;
        let mut composer = Composer::default();
        let mut shell_mode = false;

        composer.set("unsent draft");
        step_prompt_history_up(
            &history,
            &mut history_pos,
            &mut history_draft,
            &mut composer,
            &mut shell_mode,
        );
        assert_eq!(history_pos, Some(1));
        assert_eq!(composer.text(), "second cmd");

        step_prompt_history_up(
            &history,
            &mut history_pos,
            &mut history_draft,
            &mut composer,
            &mut shell_mode,
        );
        assert_eq!(history_pos, Some(0));
        assert_eq!(composer.text(), "first cmd");

        step_prompt_history_down(
            &history,
            &mut history_pos,
            &mut history_draft,
            &mut composer,
            &mut shell_mode,
        );
        assert_eq!(history_pos, Some(1));
        assert_eq!(composer.text(), "second cmd");

        step_prompt_history_down(
            &history,
            &mut history_pos,
            &mut history_draft,
            &mut composer,
            &mut shell_mode,
        );
        assert_eq!(history_pos, None);
        assert_eq!(composer.text(), "unsent draft");
        assert!(history_draft.is_none());
    }

    #[test]
    fn compact_places_summary_before_kept_tail_using_keep_from_message_id() {
        let paths = temp_paths("compact-order");
        let db = Arc::new(Db::memory().unwrap());
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let sid = db.create_session(&pid, "build", "compact", None).unwrap();

        let m_old = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &sid,
            &m_old,
            0,
            "text",
            &serde_json::json!({"text": "OLD_TURN_1"}),
        )
        .unwrap();
        let m_keep = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &sid,
            &m_keep,
            0,
            "text",
            &serde_json::json!({"text": "KEPT_TAIL_USER"}),
        )
        .unwrap();
        let m_tail = db
            .add_message(&sid, "assistant", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &sid,
            &m_tail,
            0,
            "text",
            &serde_json::json!({"text": "KEPT_TAIL_REPLY"}),
        )
        .unwrap();

        let comp = db
            .add_message(
                &sid,
                "system",
                &serde_json::json!({"compaction": true, "keep_from_message_id": m_keep}),
            )
            .unwrap();
        db.add_part(
            &sid,
            &comp,
            0,
            "compaction",
            &serde_json::json!({"summary": "SUMMARY_OF_OLDER_TURNS"}),
        )
        .unwrap();

        let mut transcript = Transcript::new();
        let mut last_message = Some(m_old.clone());
        let mut context_pct = None;
        let mut tail_mark = 0;
        let mut scroll = 7;

        sync_after_compact(
            &db,
            &sid,
            "SUMMARY_OF_OLDER_TURNS",
            false,
            None,
            &[],
            None,
            &mut transcript,
            &mut last_message,
            &mut context_pct,
            &mut tail_mark,
            &mut scroll,
        );

        let rendered = transcript.text();
        let marker_pos = rendered
            .find("[context compacted")
            .expect("compaction marker");
        let sum_pos = rendered.find("SUMMARY_OF_OLDER_TURNS").expect("summary");
        let kept_u_pos = rendered.find("KEPT_TAIL_USER").expect("kept user");
        let kept_a_pos = rendered.find("KEPT_TAIL_REPLY").expect("kept reply");
        assert!(marker_pos < sum_pos, "{rendered}");
        assert!(
            sum_pos < kept_u_pos,
            "summary must appear before kept tail: {rendered}"
        );
        assert!(kept_u_pos < kept_a_pos, "{rendered}");
        assert!(
            !rendered.contains("OLD_TURN_1"),
            "compacted old turn must be hidden: {rendered}"
        );
        assert_eq!(last_message.as_deref(), Some(m_keep.as_str()));
        assert_eq!(scroll, 0);

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[tokio::test]
    async fn manual_compact_retains_tail_and_sync_after_compact_preserves_it() {
        let paths = temp_paths("manual-compact-sync");
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        let db = Arc::new(Db::memory().unwrap());
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let sid = db.create_session(&pid, "build", "compact", None).unwrap();

        let mut user_ids = Vec::new();
        for i in 0..10 {
            let role = if i % 2 == 0 { "user" } else { "assistant" };
            let mid = db.add_message(&sid, role, &serde_json::json!({})).unwrap();
            db.add_part(
                &sid,
                &mid,
                0,
                "text",
                &serde_json::json!({"text": format!("MSG_{i}_BODY")}),
            )
            .unwrap();
            if role == "user" {
                user_ids.push(mid);
            }
        }

        let runner = freedas_session::Runner::with_builtin_catalog(
            db.clone(),
            paths.clone(),
            Config::default(),
        );
        let summary = runner.compact_with_focus(&sid, None).await.unwrap();
        assert!(summary.contains("MSG_0_BODY"), "{summary}");
        assert!(summary.contains("MSG_1_BODY"), "{summary}");
        assert!(!summary.contains("MSG_2_BODY"), "{summary}");

        let mut transcript = Transcript::new();
        transcript.push_user("stale pre-compact line".into());
        let mut last_message = Some(user_ids[0].clone());
        let mut context_pct = None;
        let mut tail_mark = 0;
        let mut scroll = 4;

        sync_after_compact(
            &db,
            &sid,
            &summary,
            false,
            None,
            &[],
            None,
            &mut transcript,
            &mut last_message,
            &mut context_pct,
            &mut tail_mark,
            &mut scroll,
        );

        let rendered = transcript.text();
        assert!(!rendered.contains("stale pre-compact line"), "{rendered}");
        assert!(rendered.contains("[context compacted"), "{rendered}");
        assert!(rendered.contains("MSG_0_BODY"), "{rendered}");
        assert!(rendered.contains("MSG_2_BODY"), "{rendered}");
        assert!(rendered.contains("MSG_9_BODY"), "{rendered}");
        assert_eq!(
            last_message.as_deref(),
            Some(user_ids.last().unwrap().as_str())
        );
        assert_eq!(scroll, 0);

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn switch_project_context_resets_session_history_and_usage() {
        let paths1 = temp_paths("cd-one");
        let paths2 = temp_paths("cd-two");
        let target2 = paths2.project_root.canonicalize().unwrap();
        let db = Arc::new(Db::memory().unwrap());
        let pid1 = db.ensure_project(&paths1.project_root).unwrap();
        let sid1 = db.create_session(&pid1, "build", "s1", None).unwrap();
        db.record_usage(
            Some(&sid1),
            "openai",
            "gpt-4o",
            500,
            120,
            0,
            0,
            0.42,
            "turn",
        )
        .unwrap();
        let _ = db.record_prompt_history(
            Some(&pid1),
            &paths1.project_root.to_string_lossy(),
            "old prompt",
        );

        let mut project_root = paths1.project_root.clone();
        let mut paths = paths1;
        let mut project_id = pid1;
        let mut cfg = Config::default();
        let mut layers = Vec::new();
        let mut runner = None;
        let mut vim_mode = false;
        let mut branch = "main".to_string();
        let mut commands = None;
        let mut slash_items = None;
        let mut skill_items = None;
        let mut help_text = None;
        let mut slash_arg_cache = SlashArgCache::default();
        let mut file_items = Vec::new();
        let mut file_index_rev = 1u64;
        let mut file_index_rx = None;
        let mut file_index_started = true;
        let mut current_session = Some(sid1);
        let mut last_message = Some("msg_1".to_string());
        let mut last_prompt = Some("old prompt".to_string());
        let mut context_pct = Some(40);
        let mut last_error = Some("old error".to_string());
        let mut history = vec!["old prompt".to_string()];
        let mut history_loaded = true;
        let mut history_pos = Some(0);
        let mut history_draft = Some("wip".to_string());
        let mut usage = (500, 120, 0.42);
        let mut quota_status_summary = Some("stale quota".to_string());
        let mut transcript = Transcript::new();
        transcript.push_user("project A prompt".into());
        transcript.push_assistant("project A answer".into());
        let mut tail_mark = 2;
        let mut scroll = 5;
        let session_rules = Arc::new(Mutex::new(Vec::new()));
        let mut session_goal = Some("old goal".to_string());
        let mut disabled_mcps = vec!["srv".to_string()];
        let mut transcript_selection = selection::TranscriptSelection::default();
        let auth_snapshot = freedas_provider::AuthSnapshot::default();
        let load_opts = freedas_core::config::LoadOptions::default();

        switch_project_context(
            ProjectSwitchCtx {
                db: &db,
                load_opts: &load_opts,
                auth_snapshot: &auth_snapshot,
                project_root: &mut project_root,
                paths: &mut paths,
                project_id: &mut project_id,
                cfg: &mut cfg,
                layers: &mut layers,
                runner: &mut runner,
                vim_mode: &mut vim_mode,
                branch: &mut branch,
                commands: &mut commands,
                slash_items: &mut slash_items,
                skill_items: &mut skill_items,
                help_text: &mut help_text,
                slash_arg_cache: &mut slash_arg_cache,
                file_items: &mut file_items,
                file_index_rev: &mut file_index_rev,
                file_index_rx: &mut file_index_rx,
                file_index_started: &mut file_index_started,
                current_session: &mut current_session,
                last_message: &mut last_message,
                last_prompt: &mut last_prompt,
                context_pct: &mut context_pct,
                last_error: &mut last_error,
                history: &mut history,
                history_loaded: &mut history_loaded,
                history_pos: &mut history_pos,
                history_draft: &mut history_draft,
                usage: &mut usage,
                quota_status_summary: &mut quota_status_summary,
                transcript: &mut transcript,
                tail_mark: &mut tail_mark,
                scroll: &mut scroll,
                session_rules: &session_rules,
                session_goal: &mut session_goal,
                disabled_mcps: &mut disabled_mcps,
                transcript_selection: &mut transcript_selection,
            },
            target2.clone(),
        )
        .unwrap();

        assert_eq!(project_root, target2);
        assert_eq!(current_session, None);
        assert_eq!(last_message, None);
        assert_eq!(last_prompt, None);
        assert_eq!(context_pct, None);
        assert_eq!(last_error, None);
        assert_eq!(transcript.len(), 0);
        assert!(transcript.text().is_empty());
        assert_eq!(tail_mark, 0);
        assert_eq!(scroll, 0);
        assert!(history.is_empty());
        assert!(!history_loaded);
        assert_eq!(history_pos, None);
        assert_eq!(history_draft, None);
        assert_eq!(usage, (0, 0, 0.0));
        assert_eq!(quota_status_summary, None);
        assert_eq!(session_goal, None);
        assert!(disabled_mcps.is_empty());
        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[tokio::test]
    async fn session_or_git_diff_lines_uses_snapshots_and_inprocess_untracked() {
        let paths = temp_paths("tui-diff");
        let root = &paths.project_root;
        std::process::Command::new("git")
            .args(["init"])
            .current_dir(root)
            .status()
            .unwrap();
        std::process::Command::new("git")
            .args(["config", "user.email", "t@t.local"])
            .current_dir(root)
            .status()
            .unwrap();
        std::process::Command::new("git")
            .args(["config", "user.name", "Tester"])
            .current_dir(root)
            .status()
            .unwrap();
        std::fs::write(root.join("tracked.txt"), "base\n").unwrap();
        std::process::Command::new("git")
            .args(["add", "tracked.txt"])
            .current_dir(root)
            .status()
            .unwrap();
        std::process::Command::new("git")
            .args(["commit", "-m", "init"])
            .current_dir(root)
            .status()
            .unwrap();

        // Untracked file rendered in-process without git diff --no-index spawns.
        std::fs::write(root.join("untracked_note.txt"), "alpha\nbeta\n").unwrap();
        let wt_lines = git_diff_lines(root);
        let wt_joined = wt_lines.join("\n");
        assert!(
            wt_joined.contains("+++ b/untracked_note.txt"),
            "{wt_joined}"
        );
        assert!(wt_joined.contains("+alpha\n+beta"), "{wt_joined}");

        // Snapshot diff when snapshots exist.
        let db = Db::memory().unwrap();
        let pid = db.ensure_project(root).unwrap();
        let sid = db.create_session(&pid, "build", "snap", None).unwrap();
        let msg = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        let store = freedas_git::SnapshotStore::open(&paths.data_dir, &pid)
            .await
            .unwrap();
        let sha = store
            .snapshot(root, &tokio_util::sync::CancellationToken::new())
            .await
            .unwrap();
        db.record_snapshot(&sid, &msg, &sha).unwrap();
        std::fs::write(root.join("tracked.txt"), "base\nsnapshot-delta\n").unwrap();
        let snapshots = db.list_snapshot_rows(&sid).unwrap();
        let snap_lines = session_or_git_diff_lines(root, &paths.snapshot_dir(&pid), &snapshots);
        let snap_joined = snap_lines.join("\n");
        assert!(snap_joined.contains("+snapshot-delta"), "{snap_joined}");

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn composer_word_nav_accepts_alt_and_ctrl_arrows() {
        let mut c = Composer::default();
        c.set("one two three");
        assert_eq!(c.cursor(), 13);

        apply_composer_horizontal_key(&mut c, KeyEvent::new(KeyCode::Left, KeyModifiers::CONTROL));
        assert_eq!(c.cursor(), 8);
        apply_composer_horizontal_key(&mut c, KeyEvent::new(KeyCode::Left, KeyModifiers::ALT));
        assert_eq!(c.cursor(), 4);
        apply_composer_horizontal_key(&mut c, KeyEvent::new(KeyCode::Right, KeyModifiers::CONTROL));
        assert_eq!(c.cursor(), 8);
        apply_composer_horizontal_key(&mut c, KeyEvent::new(KeyCode::Right, KeyModifiers::ALT));
        assert_eq!(c.cursor(), 13);
        apply_composer_horizontal_key(&mut c, KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));
        assert_eq!(c.cursor(), 12);
        apply_composer_horizontal_key(&mut c, KeyEvent::new(KeyCode::Right, KeyModifiers::NONE));
        assert_eq!(c.cursor(), 13);
    }

    #[test]
    fn mouse_drag_outside_transcript_area_autoscrolls_and_extends_selection() {
        let mut transcript = Transcript::new();
        for i in 0..20 {
            transcript.push(format!("line-{i:02}"));
        }
        let live_text = std::sync::Mutex::new(String::new());
        let frame_width = 40usize;
        let total = {
            let live = live_text.lock().unwrap();
            transcript
                .display_segments(&live, frame_width)
                .iter()
                .map(|s| s.len())
                .sum::<usize>()
        };
        assert!(total >= 20);

        let area = Rect::new(0, 2, 40, 6); // visible rows 2..8
        let mut scroll: u16 = 0;
        let mut offset = total - area.height as usize;
        let mut sel = selection::TranscriptSelection::default();

        // Click near top of visible viewport (row 3 -> offset + 1).
        handle_transcript_mouse(
            &mut sel,
            &mut transcript,
            &live_text,
            frame_width,
            area,
            offset,
            total,
            0,
            3,
            false,
        );
        let anchor_line = sel.anchor.unwrap().line;
        assert_eq!(anchor_line, offset + 1);

        // Drag 1 row above `area.y` -> scrolls up 1 line and extends selection upward.
        handle_transcript_drag(
            &mut sel,
            &mut transcript,
            &live_text,
            frame_width,
            area,
            &mut offset,
            total,
            &mut scroll,
            0,
            1,
        );
        assert_eq!(scroll, 1);
        assert_eq!(offset, total - area.height as usize - 1);
        assert_eq!(sel.head.unwrap().line, offset);

        // Drag 2 rows above `area.y` -> scrolls up 2 more lines.
        handle_transcript_drag(
            &mut sel,
            &mut transcript,
            &live_text,
            frame_width,
            area,
            &mut offset,
            total,
            &mut scroll,
            0,
            0,
        );
        assert_eq!(scroll, 3);
        assert_eq!(sel.head.unwrap().line, offset);

        // Drag inside viewport -> no auto-scroll change.
        handle_transcript_drag(
            &mut sel,
            &mut transcript,
            &live_text,
            frame_width,
            area,
            &mut offset,
            total,
            &mut scroll,
            2,
            5,
        );
        assert_eq!(scroll, 3);

        // Drag 2 rows below `area.bottom()` (row 9 >= 8) -> scrolls back down by 2.
        handle_transcript_drag(
            &mut sel,
            &mut transcript,
            &live_text,
            frame_width,
            area,
            &mut offset,
            total,
            &mut scroll,
            5,
            9,
        );
        assert_eq!(scroll, 1);
        assert_eq!(sel.head.unwrap().line, offset + area.height as usize - 1);

        assert!(sel.finish_drag());
        let live = live_text.lock().unwrap();
        let segments = transcript.display_segments(&live, frame_width);
        let extracted = sel.extract_text(&segments);
        assert!(extracted.contains("line-"), "{extracted}");
    }

    #[test]
    fn requeue_unconsumed_steers_preserves_order_and_restore_falls_back_to_steer_queue() {
        let steer_queue = Arc::new(Mutex::new(VecDeque::new()));
        {
            let mut guard = steer_queue.lock().unwrap();
            guard.push_back(freedas_session::SteerMessage {
                text: "first steer".into(),
                images: Vec::new(),
                image_paths: vec![std::path::PathBuf::from("a.png")],
            });
            guard.push_back(freedas_session::SteerMessage {
                text: "   ".into(),
                images: Vec::new(),
                image_paths: Vec::new(),
            });
            guard.push_back(freedas_session::SteerMessage {
                text: "second steer".into(),
                images: Vec::new(),
                image_paths: Vec::new(),
            });
        }
        let mut queue = VecDeque::from([QueuedPrompt {
            session_id: Some("ses_1".into()),
            text: "queued third".into(),
            images: Vec::new(),
        }]);
        let moved = requeue_unconsumed_steers(&steer_queue, &mut queue, Some("ses_1"));
        assert_eq!(moved, 2);
        assert!(steer_queue.lock().unwrap().is_empty());
        assert_eq!(
            queue.iter().map(|q| q.text.as_str()).collect::<Vec<_>>(),
            vec!["first steer", "second steer", "queued third"]
        );
        assert_eq!(queue[0].images, vec![std::path::PathBuf::from("a.png")]);

        // When queue is empty, Alt+Up falls back to unconsumed steer_queue items without discarding them.
        let mut empty_queue = VecDeque::new();
        {
            let mut guard = steer_queue.lock().unwrap();
            guard.push_back(freedas_session::SteerMessage {
                text: "s1".into(),
                images: Vec::new(),
                image_paths: Vec::new(),
            });
            guard.push_back(freedas_session::SteerMessage {
                text: "!ls".into(),
                images: Vec::new(),
                image_paths: Vec::new(),
            });
        }
        let mut composer = Composer::default();
        let mut images = AttachedImageStore::default();
        let mut shell_mode = false;
        assert!(restore_queued_or_steered_prompt(
            &mut empty_queue,
            &steer_queue,
            &mut composer,
            &mut images,
            &mut shell_mode,
        ));
        assert_eq!(composer.text(), "!ls");
        assert!(shell_mode);
        assert_eq!(steer_queue.lock().unwrap().len(), 1);
    }

    #[test]
    fn scrollable_completion_navigates_past_eight_across_slash_and_at_items() {
        let key_ev = |code: KeyCode| {
            crossterm::event::KeyEvent::new(code, crossterm::event::KeyModifiers::NONE)
        };
        let mut composer = Composer::default();
        composer.set("/cmd");
        let commands: Vec<SlashCommand> = (0..15)
            .map(|i| SlashCommand {
                name: format!("cmd{i:02}"),
                description: format!("command {i}"),
                body: None,
                agent: None,
                model: None,
                subtask: false,
                is_skill: false,
            })
            .collect();
        let mut slash_items = None;
        let mut s_sel = 0usize;
        let mut f_sel = 0usize;
        let mut skill_sel = 0usize;
        let mut nav = false;
        let mut last = String::new();
        let (mut s_dis, mut f_dis, mut sk_dis) = (None, None, None);

        // PageDown jumps beyond MENU_ROWS = 8 cleanly.
        let act = handle_completion_key_with_skills(
            key_ev(KeyCode::PageDown),
            &mut composer,
            &mut slash_items,
            &commands,
            |_, _| Vec::new(),
            &[],
            &[],
            &mut s_sel,
            &mut f_sel,
            &mut skill_sel,
            &mut nav,
            &mut last,
            &mut s_dis,
            &mut f_dis,
            &mut sk_dis,
            false,
            false,
            true,
        );
        assert_eq!(act, CompletionKeyAction::Consumed);
        assert_eq!(s_sel, popup::MENU_ROWS);

        // Stepping down reaches the 15th matching item without wrapping back at 8.
        for _ in 0..6 {
            let _ = handle_completion_key_with_skills(
                key_ev(KeyCode::Down),
                &mut composer,
                &mut slash_items,
                &commands,
                |_, _| Vec::new(),
                &[],
                &[],
                &mut s_sel,
                &mut f_sel,
                &mut skill_sel,
                &mut nav,
                &mut last,
                &mut s_dis,
                &mut f_dis,
                &mut sk_dis,
                false,
                false,
                true,
            );
        }
        assert_eq!(s_sel, 14);
        assert_eq!(
            handle_completion_key_with_skills(
                key_ev(KeyCode::Tab),
                &mut composer,
                &mut slash_items,
                &commands,
                |_, _| Vec::new(),
                &[],
                &[],
                &mut s_sel,
                &mut f_sel,
                &mut skill_sel,
                &mut nav,
                &mut last,
                &mut s_dis,
                &mut f_dis,
                &mut sk_dis,
                false,
                false,
                true,
            ),
            CompletionKeyAction::Consumed
        );
        assert_eq!(composer.text(), "/cmd14 ");

        // '@' file completion also scrolls through >12 items.
        composer.set("@");
        let files: Vec<popup::Row> = (0..15)
            .map(|i| {
                popup::row(
                    format!("src/f{i:02}.rs"),
                    format!("src/f{i:02}.rs"),
                    format!("src/f{i:02}.rs"),
                )
            })
            .collect();
        f_sel = 0;
        let _ = handle_completion_key_with_skills(
            key_ev(KeyCode::PageDown),
            &mut composer,
            &mut slash_items,
            &commands,
            |_, _| Vec::new(),
            &files,
            &[],
            &mut s_sel,
            &mut f_sel,
            &mut skill_sel,
            &mut nav,
            &mut last,
            &mut s_dis,
            &mut f_dis,
            &mut sk_dis,
            false,
            false,
            true,
        );
        let _ = handle_completion_key_with_skills(
            key_ev(KeyCode::Down),
            &mut composer,
            &mut slash_items,
            &commands,
            |_, _| Vec::new(),
            &files,
            &[],
            &mut s_sel,
            &mut f_sel,
            &mut skill_sel,
            &mut nav,
            &mut last,
            &mut s_dis,
            &mut f_dis,
            &mut sk_dis,
            false,
            false,
            true,
        );
        assert_eq!(f_sel, popup::MENU_ROWS + 1);
    }

    #[test]
    fn tool_mutation_refresh_unarchive_and_cd_completions_work() {
        assert!(tool_may_mutate_files("write", None, &[], false));
        assert!(tool_may_mutate_files(
            "unknown",
            Some("file_change"),
            &[],
            false
        ));
        assert!(tool_may_mutate_files("bash", Some("command"), &[], false));
        assert!(tool_may_mutate_files("read", None, &["a.rs".into()], false));
        assert!(!tool_may_mutate_files("read", Some("read"), &[], false));

        let paths = temp_paths("cd-unarchive");
        let cfg = Config::default();
        let db = Db::open(&paths.db_path()).unwrap();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let archived_id = db
            .create_session(&pid, "build", "Archived Fix Task", None)
            .unwrap();
        db.set_session_archived(&archived_id, true).unwrap();
        let active_id = db
            .create_session(&pid, "build", "Active Live Task", None)
            .unwrap();

        let unarchive_rows = slash_arg_rows(
            "unarchive",
            &paths,
            &paths.project_root,
            &cfg,
            &db,
            &pid,
            None,
        );
        assert!(unarchive_rows.iter().any(|r| r.value == archived_id));
        assert!(!unarchive_rows.iter().any(|r| r.value == active_id));
        assert!(unarchive_rows[0].key.contains("Archived Fix Task"));

        // `/cd` completion lists directories (including nested subdirs) and skips regular files.
        std::fs::create_dir_all(paths.project_root.join("alpha/nested")).unwrap();
        std::fs::write(paths.project_root.join("plain.txt"), "hi").unwrap();
        let top_dirs = slash_arg_rows_for_query(
            "cd",
            "",
            &paths,
            &paths.project_root,
            &cfg,
            &db,
            &pid,
            None,
            None,
            &[],
        );
        assert!(
            top_dirs.iter().any(|r| r.value == "alpha/"),
            "{:?}",
            top_dirs.iter().map(|r| &r.value).collect::<Vec<_>>()
        );
        assert!(!top_dirs.iter().any(|r| r.value.contains("plain.txt")));

        let nested_dirs = cd_arg_rows(&paths.project_root, &paths.home, "alpha/");
        assert!(nested_dirs.iter().any(|r| r.value == "alpha/nested/"));
        assert_eq!(
            resolve_cd_target(&paths.project_root, &paths.home, "~/sub"),
            paths.home.join("sub")
        );

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn backtrack_state_steps_through_prior_turns_on_repeated_esc() {
        let paths = temp_paths("multi-backtrack");
        let db = Db::open(&paths.db_path()).unwrap();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let sid = db.create_session(&pid, "build", "bt", None).unwrap();

        let u1 = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &sid,
            &u1,
            0,
            "text",
            &serde_json::json!({ "text": "turn one" }),
        )
        .unwrap();
        let u2 = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &sid,
            &u2,
            0,
            "text",
            &serde_json::json!({ "text": "turn two" }),
        )
        .unwrap();
        let u3 = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &sid,
            &u3,
            0,
            "text",
            &serde_json::json!({ "text": "turn three" }),
        )
        .unwrap();

        // An image-only turn is a backtrack target too.
        let u_img = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        db.add_part(&sid, &u_img, 0, "text", &serde_json::json!({ "text": "" }))
            .unwrap();
        db.add_part(
            &sid,
            &u_img,
            1,
            "images",
            &serde_json::json!({ "images": [{"media_type": "image/png", "data_base64": "AA=="}] }),
        )
        .unwrap();
        let entries = collect_backtrack_entries(&db, Some(&sid), None);
        assert_eq!(entries.len(), 4);
        assert_eq!(entries[3].images, 1);
        assert_eq!(entries[3].preview(), "[1 image(s)]");
        let _ = db.delete_messages_from(&sid, &u_img, "deadbeef").unwrap();
        let entries = collect_backtrack_entries(&db, Some(&sid), None);
        assert_eq!(entries.len(), 3);
        let mut bt = BacktrackState::open(entries, true).unwrap();
        assert_eq!(bt.turn_idx, 2);
        assert_eq!(bt.current().prompt, "turn three");

        // Left/Right and Ctrl+B/Ctrl+F walk turns; Ctrl+N/Ctrl+P pick recall vs undo; Esc cancels.
        assert!(matches!(
            bt.handle_key(KeyEvent::from(KeyCode::Left)),
            BtChoice::None
        ));
        assert_eq!(bt.turn_idx, 1);
        assert_eq!(bt.current().prompt, "turn two");
        assert!(matches!(
            bt.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL)),
            BtChoice::None
        ));
        assert_eq!(bt.turn_idx, 2);
        assert!(matches!(
            bt.handle_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::CONTROL)),
            BtChoice::None
        ));
        assert_eq!(bt.turn_idx, 1);
        assert!(matches!(
            bt.handle_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL)),
            BtChoice::None
        ));
        assert_eq!(bt.selected, 1);
        assert!(matches!(
            bt.handle_key(KeyEvent::from(KeyCode::Enter)),
            BtChoice::UndoAndRecall
        ));
        assert!(matches!(
            bt.handle_key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL)),
            BtChoice::None
        ));
        assert_eq!(bt.selected, 0);
        assert!(matches!(
            bt.handle_key(KeyEvent::from(KeyCode::Right)),
            BtChoice::None
        ));
        assert_eq!(bt.turn_idx, 2);
        assert!(matches!(
            bt.handle_key(KeyEvent::from(KeyCode::Esc)),
            BtChoice::Cancel
        ));
        assert!(matches!(
            bt.handle_key(KeyEvent::from(KeyCode::Left)),
            BtChoice::None
        ));
        assert!(matches!(
            bt.handle_key(KeyEvent::from(KeyCode::Left)),
            BtChoice::None
        ));
        assert_eq!(bt.turn_idx, 0);
        assert_eq!(bt.current().prompt, "turn one");
        assert!(matches!(
            bt.handle_key(KeyEvent::from(KeyCode::Char('u'))),
            BtChoice::UndoAndRecall
        ));
        assert!(matches!(
            bt.handle_key(KeyEvent::from(KeyCode::Esc)),
            BtChoice::Cancel
        ));

        // Undo from selected middle turn u2 drops u2 and u3 while reloading u1 cleanly.
        let _ = db.delete_messages_from(&sid, &u2, "deadbeef").unwrap();
        let mut transcript = Transcript::new();
        let mut last_message = Some(u3);
        let mut context_pct = None;
        let mut tail_mark = 0;
        sync_after_undo(
            &db,
            Some(&sid),
            &mut transcript,
            &mut last_message,
            &mut context_pct,
            &mut tail_mark,
            "deadbeef",
        );
        assert_eq!(last_message.as_deref(), Some(u1.as_str()));
        assert!(transcript.text().contains("turn one"));
        assert!(!transcript.text().contains("turn two"));
        assert!(!transcript.text().contains("turn three"));

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn resolve_tui_session_supports_titles_prefixes_and_image_display_labels() {
        let paths = temp_paths("resolve-session");
        let db = Db::memory().unwrap();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let s1 = db
            .create_session(&pid, "build", "Quokka Plan", None)
            .unwrap();
        let s2 = db
            .create_session(&pid, "build", "Archived Alpha", None)
            .unwrap();
        db.set_session_archived(&s2, true).unwrap();
        let _dup1 = db
            .create_session(&pid, "build", "Repeated Title", None)
            .unwrap();
        let _dup2 = db
            .create_session(&pid, "build", "Repeated Title", None)
            .unwrap();

        // Exact and case-insensitive title match.
        assert_eq!(
            resolve_tui_session(&db, &pid, "Quokka Plan", None)
                .unwrap()
                .id,
            s1
        );
        assert_eq!(
            resolve_tui_session(&db, &pid, "quokka plan", None)
                .unwrap()
                .id,
            s1
        );
        // Archived session excluded or included according to `archived_only`.
        assert!(resolve_tui_session(&db, &pid, "Quokka Plan", Some(true)).is_err());
        assert_eq!(
            resolve_tui_session(&db, &pid, "Archived Alpha", Some(true))
                .unwrap()
                .id,
            s2
        );
        // Ambiguous titles error instead of picking arbitrarily.
        let amb = resolve_tui_session(&db, &pid, "Repeated Title", None).unwrap_err();
        assert!(amb.contains("ambiguous session title"), "{amb}");
        // Exact ID works for both active and archived sessions.
        assert_eq!(resolve_tui_session(&db, &pid, &s1, None).unwrap().id, s1);
        assert_eq!(
            resolve_tui_session(&db, &pid, &s2, Some(true)).unwrap().id,
            s2
        );

        // Image-only turns keep a visible transcript label instead of empty line.
        assert_eq!(user_prompt_display("", 1), "[image]");
        assert_eq!(user_prompt_display("   ", 2), "[2 images]");
        assert_eq!(user_prompt_display("inspect ui", 1), "inspect ui");

        // Per-session usage starts at 0 for new/unstarted sessions and stays isolated per session.
        assert_eq!(usage_of(&db, None), (0, 0, 0.0));
        db.record_usage(Some(&s1), "openai", "gpt-4o", 4000, 129, 0, 0, 0.01, "chat")
            .unwrap();
        assert_eq!(usage_of(&db, Some(&s1)), (4000, 129, 0.01));
        assert_eq!(usage_of(&db, Some(&s2)), (0, 0, 0.0));
        assert!(builtin_commands().iter().any(|(n, _)| *n == "mcp"));

        // Non-catalog reasoning models preserve variants without needing `providers.<id>` entries.
        assert!(model_supports_variant(&[], "openai/o3", "high"));
        assert!(active_model_variants(&[], Some("openai/o3")).is_some());
        assert!(!model_supports_variant(&[], "openai/gpt-4o", "high"));

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn activate_session_state_restores_model_variant_agent_usage_and_clears_goal() {
        let paths = temp_paths("activate-session");
        let db = Db::memory().unwrap();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let sid = db
            .create_session(&pid, "plan", "Sprint Roadmap", None)
            .unwrap();
        db.set_session_model(&sid, "openai", "o3", Some("high"))
            .unwrap();
        db.record_usage(Some(&sid), "openai", "o3", 1200, 340, 0, 0, 0.02, "chat")
            .unwrap();

        let mut cfg = Config::default();
        let mut current_session = Some("other".to_string());
        let mut transcript = Transcript::new();
        let mut transcript_selection = selection::TranscriptSelection::default();
        let mut last_message = Some("old".to_string());
        let mut usage = (999, 999, 9.0);
        let mut context_pct = Some(80);
        let mut quota_status_summary = Some("stale".to_string());
        let mut scroll = 12;
        let mut tail_mark = 5;
        let mut history_pos = Some(1);
        let mut history_draft = Some("draft".to_string());
        let mut session_goal = Some("stale goal".to_string());
        let mut queue = VecDeque::from([QueuedPrompt {
            text: "stale queued".into(),
            images: Vec::new(),
            session_id: Some("other".into()),
        }]);
        let steer_queue = Mutex::new(VecDeque::from([freedas_session::SteerMessage {
            text: "stale steer".into(),
            images: Vec::new(),
            image_paths: Vec::new(),
        }]));
        let mut slash_arg_cache = SlashArgCache::default();
        let mut model = Some("anthropic/claude-sonnet-4-5".to_string());
        let mut variant = Some("medium".to_string());
        let mut seen_custom_models = Vec::new();
        let mut agent = "build".to_string();
        let mut last_non_plan_agent = "build".to_string();
        let mut collab_mode = freedas_session::interactive::CollaborationMode::Default;

        // CLI `--model` override prevents startup restore from clobbering the pinned model.
        let label_pinned = activate_session_state(
            SessionSwitchCtx {
                db: &db,
                project_root: &paths.project_root,
                cfg: &cfg,
                catalog: &[],
                current_session: &mut current_session,
                transcript: &mut transcript,
                transcript_selection: &mut transcript_selection,
                last_message: &mut last_message,
                usage: &mut usage,
                context_pct: &mut context_pct,
                quota_status_summary: &mut quota_status_summary,
                scroll: &mut scroll,
                tail_mark: &mut tail_mark,
                history_pos: &mut history_pos,
                history_draft: &mut history_draft,
                session_goal: &mut session_goal,
                queue: &mut queue,
                steer_queue: &steer_queue,
                slash_arg_cache: &mut slash_arg_cache,
                model: &mut model,
                variant: &mut variant,
                seen_custom_models: &mut seen_custom_models,
                agent: &mut agent,
                last_non_plan_agent: &mut last_non_plan_agent,
                collab_mode: &mut collab_mode,
                show_thinking: false,
            },
            &sid,
            SessionRestore::for_startup(true, false),
        );
        assert_eq!(label_pinned, format!("Sprint Roadmap ({sid})"));
        assert_eq!(model.as_deref(), Some("anthropic/claude-sonnet-4-5"));
        assert_eq!(usage, (1200, 340, 0.02));
        assert_eq!(quota_status_summary, None);
        assert_eq!(session_goal, None);
        assert!(queue.is_empty());
        assert!(steer_queue.lock().unwrap().is_empty());

        // Enabling `quota` in `tui.statusline` refreshes the cached summary on session activation.
        cfg.tui.statusline = Some(vec!["quota".into()]);
        cfg.router.window_5h_turns = Some(5);

        // Interactive resume restores saved model, variant, and plan collaboration mode.
        let label_interactive = activate_session_state(
            SessionSwitchCtx {
                db: &db,
                project_root: &paths.project_root,
                cfg: &cfg,
                catalog: &[],
                current_session: &mut current_session,
                transcript: &mut transcript,
                transcript_selection: &mut transcript_selection,
                last_message: &mut last_message,
                usage: &mut usage,
                context_pct: &mut context_pct,
                quota_status_summary: &mut quota_status_summary,
                scroll: &mut scroll,
                tail_mark: &mut tail_mark,
                history_pos: &mut history_pos,
                history_draft: &mut history_draft,
                session_goal: &mut session_goal,
                queue: &mut queue,
                steer_queue: &steer_queue,
                slash_arg_cache: &mut slash_arg_cache,
                model: &mut model,
                variant: &mut variant,
                seen_custom_models: &mut seen_custom_models,
                agent: &mut agent,
                last_non_plan_agent: &mut last_non_plan_agent,
                collab_mode: &mut collab_mode,
                show_thinking: false,
            },
            &sid,
            SessionRestore::INTERACTIVE,
        );
        assert_eq!(label_interactive, format!("Sprint Roadmap ({sid})"));
        assert_eq!(model.as_deref(), Some("openai/o3"));
        assert_eq!(variant.as_deref(), Some("high"));
        assert_eq!(agent, "plan");
        assert!(collab_mode.is_plan());
        assert!(seen_custom_models.contains(&"openai/o3".to_string()));
        assert_eq!(
            quota_status_summary.as_deref(),
            Some("5h 1/5 7d 1t/1.5ktok")
        );

        clear_session_state(SessionSwitchCtx {
            db: &db,
            project_root: &paths.project_root,
            cfg: &cfg,
            catalog: &[],
            current_session: &mut current_session,
            transcript: &mut transcript,
            transcript_selection: &mut transcript_selection,
            last_message: &mut last_message,
            usage: &mut usage,
            context_pct: &mut context_pct,
            quota_status_summary: &mut quota_status_summary,
            scroll: &mut scroll,
            tail_mark: &mut tail_mark,
            history_pos: &mut history_pos,
            history_draft: &mut history_draft,
            session_goal: &mut session_goal,
            queue: &mut queue,
            steer_queue: &steer_queue,
            slash_arg_cache: &mut slash_arg_cache,
            model: &mut model,
            variant: &mut variant,
            seen_custom_models: &mut seen_custom_models,
            agent: &mut agent,
            last_non_plan_agent: &mut last_non_plan_agent,
            collab_mode: &mut collab_mode,
            show_thinking: false,
        });
        assert_eq!(
            quota_status_summary.as_deref(),
            Some("5h 1/5 7d 1t/1.5ktok")
        );
        assert_eq!(current_session, None);
        assert_eq!(usage, (0, 0, 0.0));
        assert_eq!(session_goal, None);

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn skills_and_mention_commands_trigger_composer_popups() {
        assert_eq!(prepare_mention_draft(""), "@");
        assert_eq!(prepare_mention_draft(" Cargo.toml "), "@Cargo.toml");
        assert!(popup::at_token(&prepare_mention_draft(""), 1).is_some());

        let err = prepare_skills_command("", &[]).unwrap_err();
        assert!(err[0].contains("no skills found"));

        let rows = vec![popup::row("tidy", "$tidy - Clean up", "tidy")];
        let draft = prepare_skills_command("", &rows).unwrap();
        assert_eq!(draft, "$");
        assert!(popup::dollar_token(&draft, draft.len()).is_some());
        let listed = prepare_skills_command("list", &rows).unwrap_err();
        assert_eq!(listed.len(), 2);
        assert!(listed[1].contains("$tidy"));
    }

    #[test]
    fn model_auto_normalization_and_session_model_sync_work() {
        assert_eq!(normalize_model_arg("auto").as_ref(), "freedas/auto");
        assert_eq!(normalize_model_arg(" default ").as_ref(), "freedas/auto");
        assert_eq!(normalize_model_arg("clear").as_ref(), "freedas/auto");
        assert_eq!(
            normalize_model_arg("auto-cheap").as_ref(),
            "freedas/auto-cheap"
        );
        assert_eq!(normalize_model_arg("openai/o3").as_ref(), "openai/o3");
        assert!(builtin_commands().iter().any(|(n, _)| *n == "variant"));

        let paths = temp_paths("sync-model");
        let db = Db::memory().unwrap();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let sid = db.create_session(&pid, "build", "Foxtrot", None).unwrap();
        sync_active_session_model(&db, Some(&sid), Some("openai/o3"), Some("high"));
        let full = db.session_full(&sid).unwrap().unwrap();
        assert_eq!(full.model_provider.as_deref(), Some("openai"));
        assert_eq!(full.model_id.as_deref(), Some("o3"));
        assert_eq!(full.model_variant.as_deref(), Some("high"));
        assert!(merged_custom_history_models(&db, &[]).contains(&"openai/o3".to_string()));
        assert_eq!(
            active_session_label(&db, Some(&sid)).as_deref(),
            Some(format!("Foxtrot ({sid})").as_str())
        );
        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn completion_popup_supports_ctrl_n_and_ctrl_p() {
        let mut composer = Composer::default();
        composer.set("/s");
        let mut slash_items = Some(slash_rows(&[]));
        let mut slash_selected = 0;
        let mut file_selected = 0;
        let mut skill_selected = 0;
        let mut slash_arg_navigated = false;
        let mut last_draft = String::new();
        let mut slash_dismissed = None;
        let mut file_dismissed = None;
        let mut skill_dismissed = None;

        let ctrl_n = KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL);
        let ctrl_p = KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL);
        assert_eq!(
            handle_completion_key_with_skills(
                ctrl_n,
                &mut composer,
                &mut slash_items,
                &[],
                |_, _| Vec::new(),
                &[],
                &[],
                &mut slash_selected,
                &mut file_selected,
                &mut skill_selected,
                &mut slash_arg_navigated,
                &mut last_draft,
                &mut slash_dismissed,
                &mut file_dismissed,
                &mut skill_dismissed,
                false,
                false,
                true,
            ),
            CompletionKeyAction::Consumed
        );
        assert_eq!(slash_selected, 1);
        assert_eq!(
            handle_completion_key_with_skills(
                ctrl_p,
                &mut composer,
                &mut slash_items,
                &[],
                |_, _| Vec::new(),
                &[],
                &[],
                &mut slash_selected,
                &mut file_selected,
                &mut skill_selected,
                &mut slash_arg_navigated,
                &mut last_draft,
                &mut slash_dismissed,
                &mut file_dismissed,
                &mut skill_dismissed,
                false,
                false,
                true,
            ),
            CompletionKeyAction::Consumed
        );
        assert_eq!(slash_selected, 0);
    }

    #[test]
    fn pager_overlay_and_search_query_support_emacs_and_vim_keys() {
        let mut open = true;
        let mut scroll = 0u16;
        assert!(!handle_pager_overlay_key(
            &mut open,
            &mut scroll,
            KeyEvent::from(KeyCode::Char('j')),
            5
        ));
        assert_eq!(scroll, 1);
        assert!(!handle_pager_overlay_key(
            &mut open,
            &mut scroll,
            KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL),
            5
        ));
        assert_eq!(scroll, 2);
        assert!(!handle_pager_overlay_key(
            &mut open,
            &mut scroll,
            KeyEvent::from(KeyCode::Char('G')),
            5
        ));
        assert_eq!(scroll, u16::MAX);
        assert!(!handle_pager_overlay_key(
            &mut open,
            &mut scroll,
            KeyEvent::from(KeyCode::Char('g')),
            5
        ));
        assert_eq!(scroll, 0);
        assert!(!handle_pager_overlay_key(
            &mut open,
            &mut scroll,
            KeyEvent::from(KeyCode::PageDown),
            5
        ));
        assert_eq!(scroll, 5);
        assert!(!handle_pager_overlay_key(
            &mut open,
            &mut scroll,
            KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL),
            5
        ));
        assert_eq!(scroll, 4);
        assert!(!handle_pager_overlay_key(
            &mut open,
            &mut scroll,
            KeyEvent::from(KeyCode::Char('q')),
            5
        ));
        assert!(!open);

        let mut open2 = true;
        assert!(handle_pager_overlay_key(
            &mut open2,
            &mut scroll,
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
            5
        ));
        assert!(!open2);

        let mut q = String::from("alpha beta");
        assert!(view::edit_overlay_search_query(
            &mut q,
            KeyEvent::new(KeyCode::Char('w'), KeyModifiers::CONTROL)
        ));
        assert_eq!(q, "alpha ");
        assert!(view::edit_overlay_search_query(
            &mut q,
            KeyEvent::new(KeyCode::Char('h'), KeyModifiers::CONTROL)
        ));
        assert_eq!(q, "alpha");
        assert!(view::edit_overlay_search_query(
            &mut q,
            KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL)
        ));
        assert_eq!(q, "");
    }

    #[test]
    fn statusline_and_warnings_helpers_validate_and_retain() {
        assert_eq!(parse_statusline_args("default"), Ok(None));
        assert_eq!(parse_statusline_args("off"), Ok(Some(Vec::new())));
        assert_eq!(
            parse_statusline_args("model, git_branch ctx mode model"),
            Ok(Some(vec![
                "model".to_string(),
                "branch".to_string(),
                "ctx".to_string(),
                "mode".to_string(),
            ]))
        );
        assert_eq!(
            parse_statusline_args("quota"),
            Ok(Some(vec!["quota".to_string()]))
        );
        assert_eq!(
            parse_statusline_args("5h, window_5h model"),
            Ok(Some(vec!["quota".to_string(), "model".to_string()]))
        );
        assert!(parse_statusline_args("unknown_seg").is_err());
        assert_eq!(format_statusline_summary(Some(&[])), "off");

        let mut warnings = Vec::new();
        push_retained_warning(&mut warnings, "first warning".into());
        push_retained_warning(&mut warnings, "first warning".into());
        push_retained_warning(&mut warnings, "second warning".into());
        assert_eq!(warnings.len(), 2);

        let mut transcript = Transcript::new();
        push_warnings_info(&warnings, Some("second warning"), &mut transcript);
        assert!(transcript.find_lines("first warning").len() == 1);
        assert!(transcript.find_lines("last_error:").is_empty());

        let mut empty = Transcript::new();
        push_warnings_info(&[], None, &mut empty);
        assert_eq!(empty.find_lines("no warnings").len(), 1);
    }

    #[test]
    fn presets_command_parses_saves_loads_and_lists() {
        assert_eq!(parse_presets_command(""), Ok(PresetsAction::OpenOrList));
        assert_eq!(parse_presets_command("  list "), Ok(PresetsAction::List));
        assert_eq!(
            parse_presets_command("save fix-tests cargo test --locked"),
            Ok(PresetsAction::Save {
                name: "fix-tests",
                body: "cargo test --locked",
            })
        );
        assert_eq!(
            parse_presets_command("delete fix-tests"),
            Ok(PresetsAction::Delete { name: "fix-tests" })
        );
        assert_eq!(
            parse_presets_command("rm fix-tests"),
            Ok(PresetsAction::Delete { name: "fix-tests" })
        );
        assert_eq!(
            parse_presets_command("fix-tests"),
            Ok(PresetsAction::Load { name: "fix-tests" })
        );
        assert!(parse_presets_command("save bad.name hi").is_err());
        assert!(parse_presets_command("save list hi").is_err());
        assert!(parse_presets_command("save missing-body").is_err());
        assert!(parse_presets_command("unknown extra").is_err());

        let mut presets = std::collections::BTreeMap::new();
        assert!(format_presets_lines(&presets)[0].contains("no presets saved"));
        presets.insert(
            "fix-tests".into(),
            "Run cargo test and explain the root cause".into(),
        );
        let rows = preset_arg_rows(&presets);
        assert_eq!(rows[0].value, "fix-tests");
        let lines = format_presets_lines(&presets);
        assert!(lines[0].contains("presets (1):"));
        assert!(lines[1].contains("fix-tests"));

        let paths = temp_paths("presets-persist");
        let saved = save_setting(
            &paths,
            "tui.presets.fix-tests",
            serde_json::json!("cargo test --locked"),
        )
        .unwrap();
        assert_eq!(
            saved.tui.presets.get("fix-tests").map(String::as_str),
            Some("cargo test --locked")
        );
        let cleared =
            save_setting(&paths, "tui.presets.fix-tests", serde_json::Value::Null).unwrap();
        assert!(!cleared.tui.presets.contains_key("fix-tests"));
        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn compacted_load_session_backtrack_and_markdown_export_scope_parts() {
        let paths = temp_paths("compacted-tui");
        let db = Db::memory().unwrap();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let sid = db
            .create_session(&pid, "build", "compacted-tui", None)
            .unwrap();

        let u_old = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &sid,
            &u_old,
            0,
            "text",
            &serde_json::json!({"text": "stale prompt"}),
        )
        .unwrap();
        let a_old = db
            .add_message(&sid, "assistant", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &sid,
            &a_old,
            0,
            "text",
            &serde_json::json!({"text": "stale answer"}),
        )
        .unwrap();

        let u_keep = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &sid,
            &u_keep,
            0,
            "text",
            &serde_json::json!({"text": "kept prompt"}),
        )
        .unwrap();
        let a_keep = db
            .add_message(&sid, "assistant", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &sid,
            &a_keep,
            0,
            "text",
            &serde_json::json!({"text": "kept answer"}),
        )
        .unwrap();
        db.add_part(
            &sid,
            &a_keep,
            1,
            "tool_result",
            &serde_json::json!({"output": "ignored raw tool blob"}),
        )
        .unwrap();
        db.add_part(
            &sid,
            &a_keep,
            2,
            "tool",
            &serde_json::json!({"calls": ["read", "grep"]}),
        )
        .unwrap();

        let comp = db
            .add_message(
                &sid,
                "system",
                &serde_json::json!({"compaction": true, "keep_from_message_id": u_keep}),
            )
            .unwrap();
        db.add_part(
            &sid,
            &comp,
            0,
            "compaction",
            &serde_json::json!({"summary": "compacted summary"}),
        )
        .unwrap();

        let mut transcript = Transcript::new();
        let last_uid = load_session(&db, &mut transcript, &sid, false);
        assert_eq!(last_uid.as_deref(), Some(u_keep.as_str()));
        let rendered = transcript.text();
        assert!(!rendered.contains("stale prompt"), "{rendered}");
        assert!(rendered.contains("compacted summary"), "{rendered}");
        assert!(rendered.contains("kept prompt"), "{rendered}");
        assert!(rendered.contains("kept answer"), "{rendered}");

        let bt = collect_backtrack_entries(&db, Some(&sid), None);
        assert_eq!(bt.len(), 1);
        assert_eq!(bt[0].prompt, "kept prompt");

        let md = markdown_export(&db, &sid);
        assert!(md.contains("tool calls: read, grep"), "{md}");
        assert!(!md.contains("ignored raw tool blob"), "{md}");
        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn completion_key_cached_reuses_popup_rank_and_slash_arg_caches() {
        let mut composer = Composer::default();
        composer.set("@view");
        let files = vec![
            popup::row("src/main.rs", "src/main.rs", "src/main.rs"),
            popup::row("src/view.rs", "src/view.rs", "src/view.rs"),
            popup::row(
                "src/view_helper.rs",
                "src/view_helper.rs",
                "src/view_helper.rs",
            ),
        ];
        let mut rank_cache = PopupRankCache::default();
        let mut arg_cache = SlashArgCache::default();
        let _ = rank_cache.ensure(PopupKind::File, "view", 7, "", &files);
        assert_eq!(rank_cache.rank_count, 1);

        let mut slash_items = None;
        let mut slash_sel = 0;
        let mut file_sel = 0;
        let mut skill_sel = 0;
        let mut arg_nav = false;
        let mut last_draft = composer.text().to_string();
        let mut slash_dismissed = None;
        let mut file_dismissed = None;
        let mut skill_dismissed = None;

        for code in [KeyCode::Down, KeyCode::Up, KeyCode::Down, KeyCode::Tab] {
            let act = handle_completion_key_cached(
                KeyEvent::new(code, KeyModifiers::NONE),
                &mut composer,
                &mut slash_items,
                &[],
                |_, _| Vec::new(),
                &files,
                &[],
                &mut slash_sel,
                &mut file_sel,
                &mut skill_sel,
                &mut arg_nav,
                &mut last_draft,
                &mut slash_dismissed,
                &mut file_dismissed,
                &mut skill_dismissed,
                false,
                false,
                true,
                &mut rank_cache,
                &mut arg_cache,
                7,
            );
            assert_eq!(act, CompletionKeyAction::Consumed);
        }
        assert_eq!(rank_cache.rank_count, 1);
        assert_eq!(composer.text(), "@src/view_helper.rs ");

        // Navigation + Tab on `/model ` hits SlashArgCache without rebuilding rows.
        composer.set("/model ");
        last_draft = composer.text().to_string();
        slash_sel = 0;
        let mut builds = 0usize;
        for code in [KeyCode::Down, KeyCode::Tab] {
            let act = handle_completion_key_cached(
                KeyEvent::new(code, KeyModifiers::NONE),
                &mut composer,
                &mut slash_items,
                &[],
                |_, _| {
                    builds += 1;
                    vec![
                        popup::row("gpt-5", "gpt-5", "gpt-5"),
                        popup::row("gpt-5-mini", "gpt-5-mini", "gpt-5-mini"),
                    ]
                },
                &[],
                &[],
                &mut slash_sel,
                &mut file_sel,
                &mut skill_sel,
                &mut arg_nav,
                &mut last_draft,
                &mut slash_dismissed,
                &mut file_dismissed,
                &mut skill_dismissed,
                false,
                false,
                true,
                &mut rank_cache,
                &mut arg_cache,
                7,
            );
            assert_eq!(act, CompletionKeyAction::Consumed);
        }
        assert_eq!(builds, 1);
        assert_eq!(composer.text(), "/model gpt-5-mini");
    }

    #[test]
    fn usage_and_quota_commands_format_project_and_global_windows() {
        let names: Vec<&str> = builtin_commands().iter().map(|(name, _)| *name).collect();
        assert!(names.contains(&"quota"), "{names:?}");
        let usage_desc = builtin_commands()
            .iter()
            .find(|(n, _)| *n == "usage")
            .map(|(_, d)| *d)
            .unwrap();
        assert!(usage_desc.contains("5h/7d quota"), "{usage_desc}");
        assert!(is_safe_mid_run_slash("/quota"));
        assert!(is_safe_mid_run_slash("/quota extra"));

        let paths = temp_paths("usage-quota");
        let p1_dir = paths.project_root.join("p1");
        let p2_dir = paths.project_root.join("p2");
        std::fs::create_dir_all(&p1_dir).unwrap();
        std::fs::create_dir_all(&p2_dir).unwrap();
        let db = Db::memory().unwrap();
        let p1 = db.ensure_project(&p1_dir).unwrap();
        let p2 = db.ensure_project(&p2_dir).unwrap();
        let s2 = db.create_session(&p2, "build", "other", None).unwrap();
        db.record_usage(
            Some(&s2),
            "anthropic",
            "claude-sonnet-4-5",
            600,
            200,
            50,
            0,
            0.045,
            "chat",
        )
        .unwrap();

        let router = RouterConfig {
            budget_usd: Some(5.0),
            window_5h_tokens: Some(10_000),
            weekly_tokens: Some(100_000),
            window_5h_turns: Some(5),
            weekly_turns: Some(50),
            ..Default::default()
        };
        let now_ms = freedas_core::paths::now_ms();
        let empty_p1 = format_usage_lines(&db, &p1, &router, now_ms).join("\n");
        assert!(
            empty_p1.contains("project usage: no recorded requests"),
            "{empty_p1}"
        );
        assert!(
            empty_p1.contains("quota 5h: turns=1/5 (4 left) tokens=800/10000 (9200 left) in=600 out=200 cache_read=50 $0.0450 resets in "),
            "{empty_p1}"
        );
        assert!(
            empty_p1.contains("  5h anthropic: turns=1 in=600 out=200 cache_read=50 $0.0450"),
            "{empty_p1}"
        );
        assert!(
            empty_p1.contains("quota 7d: turns=1/50 (49 left) tokens=800/100000 (99200 left)"),
            "{empty_p1}"
        );
        assert!(empty_p1.contains("quota budget: cap=$5.0000"), "{empty_p1}");
        assert!(!empty_p1.contains('\u{2014}'), "{empty_p1}");

        let s1 = db.create_session(&p1, "build", "cur", None).unwrap();
        db.record_usage(
            Some(&s1),
            "openai",
            "gpt-4o",
            300,
            100,
            10,
            0,
            0.015,
            "chat",
        )
        .unwrap();
        let with_p1 =
            format_usage_lines(&db, &p1, &router, freedas_core::paths::now_ms()).join("\n");
        assert!(
            with_p1.contains("openai gpt-4o in=300 out=100 $0.0150"),
            "{with_p1}"
        );
        assert!(
            with_p1.contains("quota 5h: turns=2/5 (3 left) tokens=1200/10000 (8800 left) in=900 out=300 cache_read=60 $0.0600"),
            "{with_p1}"
        );
        assert!(with_p1.contains("  5h openai: turns=1"), "{with_p1}");
        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn format_status_lines_includes_quota_when_caps_or_turns_exist() {
        let mut cfg = Config::default();
        cfg.router.window_5h_turns = Some(10);
        cfg.router.window_5h_tokens = Some(50_000);
        cfg.router.weekly_turns = Some(100);
        cfg.router.weekly_tokens = Some(500_000);

        let now_ms = 2_000_000_000i64;
        let w5 = UsageWindowSummary {
            window_ms: WINDOW_5H_MS,
            provider: None,
            turns: 3,
            input: 1_000,
            output: 500,
            cache_read: 50,
            cost: 0.0125,
            oldest_at_ms: Some(now_ms - 60 * 60 * 1_000),
        };
        let w7 = UsageWindowSummary {
            window_ms: WINDOW_7D_MS,
            provider: None,
            turns: 8,
            input: 4_000,
            output: 2_000,
            cache_read: 100,
            cost: 0.05,
            oldest_at_ms: Some(now_ms - 2 * 24 * 60 * 60 * 1_000),
        };
        let joined = format_status_lines(&StatusSummaryInput {
            session: Some("s1"),
            project_root: std::path::Path::new("/repo"),
            branch: "main",
            agent: "build",
            collab_mode: "Default",
            model: None,
            variant: None,
            auth_providers: &[],
            context_pct: None,
            context_used_tokens: None,
            context_limit: None,
            usage: (0, 0, 0.0),
            permission_mode: "auto",
            trust_project_code: true,
            cfg: &cfg,
            mcp_statuses: &[],
            disabled_mcps: &[],
            relay_running: false,
            bg_jobs_count: 0,
            quota_windows: Some((now_ms, w5, w7)),
        })
        .join("\n");
        assert!(
            joined.contains(
                "  quota       : 5h turns=3/10 (7 left) tok=1500/50000 (48500 left) $0.0125 (resets 4h) | 7d turns=8/100 (92 left) tok=6000/500000 (494000 left) $0.0500 (resets 5d)"
            ),
            "{joined}"
        );
        assert!(!joined.contains('\u{2014}'), "{joined}");

        let default_cfg = Config::default();
        let no_quota = format_status_lines(&StatusSummaryInput {
            session: Some("s1"),
            project_root: std::path::Path::new("/repo"),
            branch: "main",
            agent: "build",
            collab_mode: "Default",
            model: None,
            variant: None,
            auth_providers: &[],
            context_pct: None,
            context_used_tokens: None,
            context_limit: None,
            usage: (0, 0, 0.0),
            permission_mode: "auto",
            trust_project_code: true,
            cfg: &default_cfg,
            mcp_statuses: &[],
            disabled_mcps: &[],
            relay_running: false,
            bg_jobs_count: 0,
            quota_windows: None,
        })
        .join("\n");
        assert!(!no_quota.contains("quota"), "{no_quota}");
    }

    #[test]
    fn live_events_drain_renders_warning_as_transcript_notice_not_tool_card() {
        let live_text = Mutex::new(String::new());
        let live_events = Mutex::new(Vec::new());
        push_live_marker(
            &live_text,
            &live_events,
            "warning: 5h rolling turns at 80% (4/5)".to_string(),
        );
        push_live_marker(&live_text, &live_events, "read".to_string());
        live_events.lock().unwrap().push(format!(
            "\u{2}{}",
            serde_json::json!({"tool": "read", "ok": true, "output": "ok"})
        ));

        let mut transcript = Transcript::new();
        let mut activity = "Working".to_string();
        let mut file_index_started = true;
        let mut slash_arg_cache = SlashArgCache::default();
        let mut retained_warnings = Vec::new();

        assert!(drain_live_events(
            &live_events,
            &mut transcript,
            &mut activity,
            &mut file_index_started,
            &mut slash_arg_cache,
            &mut retained_warnings,
        ));
        assert!(!drain_live_events(
            &live_events,
            &mut transcript,
            &mut activity,
            &mut file_index_started,
            &mut slash_arg_cache,
            &mut retained_warnings,
        ));
        assert_eq!(activity, "read");
        assert_eq!(
            retained_warnings,
            vec!["warning: 5h rolling turns at 80% (4/5)".to_string()]
        );
        let tools: Vec<&cell::Tool> = transcript
            .entries
            .iter()
            .filter_map(|e| match &e.cell {
                Cell::Tool(t) => Some(t),
                _ => None,
            })
            .collect();
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].name, "read");
        assert_eq!(tools[0].ok, Some(true));
        let notices: Vec<&str> = transcript
            .entries
            .iter()
            .filter_map(|e| match &e.cell {
                Cell::Notice(s) => Some(s.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(notices, vec!["warning: 5h rolling turns at 80% (4/5)"]);
    }

    #[test]
    fn quota_statusline_summary_formats_real_windows_and_gates_by_config() {
        let w5 = UsageWindowSummary {
            window_ms: WINDOW_5H_MS,
            provider: None,
            turns: 4,
            input: 600,
            output: 200,
            cache_read: 50,
            cost: 0.02,
            oldest_at_ms: None,
        };
        let w7 = UsageWindowSummary {
            window_ms: WINDOW_7D_MS,
            provider: None,
            turns: 6,
            input: 900,
            output: 300,
            cache_read: 0,
            cost: 0.04,
            oldest_at_ms: None,
        };

        let turns_and_tok_caps = RouterConfig {
            window_5h_turns: Some(5),
            weekly_tokens: Some(100_000),
            ..Default::default()
        };
        let mixed = format_quota_status_summary(&w5, &w7, &turns_and_tok_caps);
        assert_eq!(mixed, "5h 4/5 7d 1.2k/100.0ktok");
        assert!(!mixed.contains('%'));
        assert!(!mixed.contains('\u{2014}'));

        let both_5h_caps = RouterConfig {
            window_5h_turns: Some(5),
            window_5h_tokens: Some(10_000),
            ..Default::default()
        };
        assert_eq!(
            format_quota_status_summary(&w5, &w7, &both_5h_caps),
            "5h 4/5 800/10.0ktok 7d 6t/1.2ktok"
        );

        let uncapped = RouterConfig::default();
        assert_eq!(
            format_quota_status_summary(&w5, &w7, &uncapped),
            "5h 4t/800tok 7d 6t/1.2ktok"
        );

        let empty_w5 = UsageWindowSummary {
            window_ms: WINDOW_5H_MS,
            ..Default::default()
        };
        let empty_w7 = UsageWindowSummary {
            window_ms: WINDOW_7D_MS,
            ..Default::default()
        };
        assert_eq!(
            format_quota_status_summary(&empty_w5, &empty_w7, &uncapped),
            "5h 0t/0tok 7d 0t/0tok"
        );
        assert_eq!(
            format_quota_status_summary(&empty_w5, &w7, &uncapped),
            "7d 6t/1.2ktok"
        );

        let paths = temp_paths("quota-statusline-gate");
        let db = Db::memory().unwrap();
        let pid = db.ensure_project(&paths.project_root).unwrap();
        let sid = db.create_session(&pid, "build", "q", None).unwrap();
        db.record_usage(Some(&sid), "openai", "gpt-4o", 600, 200, 0, 0, 0.01, "chat")
            .unwrap();

        let mut cfg = Config::default();
        assert!(!statusline_shows_quota(cfg.tui.statusline.as_deref()));
        assert_eq!(refresh_quota_status_summary(&db, &cfg), None);

        cfg.tui.statusline = Some(Vec::new());
        assert!(!statusline_shows_quota(cfg.tui.statusline.as_deref()));
        assert_eq!(refresh_quota_status_summary(&db, &cfg), None);

        cfg.tui.statusline = Some(vec!["model".into(), "ctx".into()]);
        assert!(!statusline_shows_quota(cfg.tui.statusline.as_deref()));
        assert_eq!(refresh_quota_status_summary(&db, &cfg), None);

        cfg.router.window_5h_turns = Some(5);
        for seg in ["quota", "5h", "window_5h"] {
            cfg.tui.statusline = Some(vec![seg.into()]);
            assert!(statusline_shows_quota(cfg.tui.statusline.as_deref()));
            assert_eq!(
                refresh_quota_status_summary(&db, &cfg).as_deref(),
                Some("5h 1/5 7d 1t/800tok")
            );
        }

        // Narrow width truncating after `quota` skips relay redraws; wider width catches it.
        let quota_then_relay = vec!["quota".to_string(), "relay".to_string()];
        assert!(!visible_usage_or_relay_changed_with_quota(
            Some(&quota_then_relay),
            "proj",
            "main",
            "build",
            "freedas/auto",
            None,
            false,
            false,
            false,
            true,
            None,
            Some("5h 1/5 7d 1t/800tok"),
            20,
            (0, 0, 0.0),
            (0, 0, 0.0),
            false,
            true,
        ));
        assert!(visible_usage_or_relay_changed_with_quota(
            Some(&quota_then_relay),
            "proj",
            "main",
            "build",
            "freedas/auto",
            None,
            false,
            false,
            false,
            true,
            None,
            Some("5h 1/5 7d 1t/800tok"),
            60,
            (0, 0, 0.0),
            (0, 0, 0.0),
            false,
            true,
        ));

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn modal_stack_precedence_top_to_bottom_and_approval_above_viewers() {
        let expected = [
            ActiveOverlay::TrustPrompt,
            ActiveOverlay::CwdMismatch,
            ActiveOverlay::ApprovalModal,
            ActiveOverlay::PlanPrompt,
            ActiveOverlay::LoginPicker,
            ActiveOverlay::Backtrack,
            ActiveOverlay::SessionsPicker,
            ActiveOverlay::Settings,
            ActiveOverlay::Help,
            ActiveOverlay::DiffView,
            ActiveOverlay::TranscriptFind,
            ActiveOverlay::Shortcuts,
            ActiveOverlay::Search,
            ActiveOverlay::TranscriptOverlay,
            ActiveOverlay::Picker,
        ];
        assert_eq!(OVERLAY_STACK_TOP_TO_BOTTOM, expected);

        let mut presence = OverlayPresence {
            trust_prompt: true,
            cwd_mismatch: true,
            approval_modal: true,
            plan_prompt: true,
            login_picker: true,
            backtrack: true,
            sessions_picker: true,
            settings: true,
            help: true,
            diff_view: true,
            transcript_find: true,
            shortcuts: true,
            search: true,
            transcript_overlay: true,
            picker: true,
        };

        for layer in expected {
            assert_eq!(top_active_overlay(presence), Some(layer));
            match layer {
                ActiveOverlay::TrustPrompt => presence.trust_prompt = false,
                ActiveOverlay::CwdMismatch => presence.cwd_mismatch = false,
                ActiveOverlay::ApprovalModal => presence.approval_modal = false,
                ActiveOverlay::PlanPrompt => presence.plan_prompt = false,
                ActiveOverlay::LoginPicker => presence.login_picker = false,
                ActiveOverlay::Backtrack => presence.backtrack = false,
                ActiveOverlay::SessionsPicker => presence.sessions_picker = false,
                ActiveOverlay::Settings => presence.settings = false,
                ActiveOverlay::Help => presence.help = false,
                ActiveOverlay::DiffView => presence.diff_view = false,
                ActiveOverlay::TranscriptFind => presence.transcript_find = false,
                ActiveOverlay::Shortcuts => presence.shortcuts = false,
                ActiveOverlay::Search => presence.search = false,
                ActiveOverlay::TranscriptOverlay => presence.transcript_overlay = false,
                ActiveOverlay::Picker => presence.picker = false,
            }
        }
        assert_eq!(top_active_overlay(presence), None);

        // Specifically verify approval_modal outranks all viewer/panel overlays.
        let over_viewers = OverlayPresence {
            approval_modal: true,
            settings: true,
            help: true,
            diff_view: true,
            transcript_find: true,
            shortcuts: true,
            search: true,
            transcript_overlay: true,
            picker: true,
            ..Default::default()
        };
        assert_eq!(
            top_active_overlay(over_viewers),
            Some(ActiveOverlay::ApprovalModal)
        );
    }

    #[test]
    fn approval_modal_draws_above_settings_diff_transcript_and_captures_key() {
        use freedas_session::interactive::{
            ApprovalDecision, InteractiveApprover, PermissionRequest, channel_approver,
        };
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;

        let paths = temp_paths("zorder-draw-key");
        let cfg = Config::default();
        let (approver, rx) = channel_approver();
        let handle = std::thread::spawn(move || {
            let req = PermissionRequest::new("bash", "echo approval-modal-on-top", None);
            approver.ask_permission(&req)
        });
        let mut approval_modal = approval::ApprovalModal::new();
        // Enqueue 1s in the past so the 300ms keypress guard has elapsed cleanly.
        approval_modal.enqueue_at(rx.recv().unwrap(), Instant::now() - Duration::from_secs(1));

        let settings = config_panel::Panel::new(&cfg);
        let mut diff_view = view::DiffOverlayState::new(vec![
            "+diff-background-line-1".to_string(),
            "+diff-background-line-2".to_string(),
        ]);
        let mut transcript_overlay = view::TranscriptOverlayState::default();
        transcript_overlay.open();
        let mut transcript = Transcript::new();
        transcript.push_assistant("transcript overlay background line".to_string());
        let search = HistorySearchState::new(&["history-search-background".to_string()]);
        let picker = popup::Picker::new(
            popup::Kind::Models,
            "Models",
            vec![popup::row("m1", "Model 1", "d1")],
        );
        let transcript_find = ("background".to_string(), 0usize);
        let mut config_max_scroll = 0u16;
        let mut help_text = None;
        let mut help_scroll = 0u16;
        let mut shortcuts_scroll = 0u16;

        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        term.draw(|f| {
            let area = f.area();
            draw_overlay_stack(
                f,
                OverlayStackDraw {
                    area,
                    composer_area: Rect::new(0, 25, 100, 3),
                    content_width: 100,
                    vim_mode: false,
                    live: "",
                    cmds_slice: &[],
                    transcript: &mut transcript,
                    trust_prompt: None,
                    cwd_mismatch: None,
                    approval_modal: &approval_modal,
                    plan_prompt: None,
                    login_picker: None,
                    backtrack: None,
                    sessions_picker: None,
                    settings: Some(&settings),
                    config_max_scroll: &mut config_max_scroll,
                    help_open: true,
                    help_text: &mut help_text,
                    help_scroll: &mut help_scroll,
                    diff_view: Some(&mut diff_view),
                    transcript_find: Some(&transcript_find),
                    shortcuts_open: true,
                    shortcuts_scroll: &mut shortcuts_scroll,
                    search: Some(&search),
                    transcript_overlay: &mut transcript_overlay,
                    picker: Some(&picker),
                },
            );
        })
        .unwrap();

        let buf = term.backend().buffer();
        let rows: Vec<String> = (0..30)
            .map(|y| (0..100).map(|x| buf[(x, y)].symbol()).collect())
            .collect();
        let rendered = rows.join("\n");
        assert!(rendered.contains("Permission"), "{rendered}");
        assert!(
            rendered.contains("echo approval-modal-on-top"),
            "{rendered}"
        );
        assert!(rendered.contains("[a] Allow once"), "{rendered}");
        let cmd_row = rows
            .iter()
            .find(|r| r.contains("echo approval-modal-on-top"))
            .unwrap();
        assert!(!cmd_row.contains("diff-background"), "{cmd_row}");
        assert!(!cmd_row.contains("Config"), "{cmd_row}");

        // Verify TrustPrompt still draws above ApprovalModal when both are open.
        let tp = onboarding::TrustPromptState::new(&paths, &cfg);
        term.draw(|f| {
            let area = f.area();
            draw_overlay_stack(
                f,
                OverlayStackDraw {
                    area,
                    composer_area: Rect::new(0, 25, 100, 3),
                    content_width: 100,
                    vim_mode: false,
                    live: "",
                    cmds_slice: &[],
                    transcript: &mut transcript,
                    trust_prompt: Some(&tp),
                    cwd_mismatch: None,
                    approval_modal: &approval_modal,
                    plan_prompt: None,
                    login_picker: None,
                    backtrack: None,
                    sessions_picker: None,
                    settings: Some(&settings),
                    config_max_scroll: &mut config_max_scroll,
                    help_open: false,
                    help_text: &mut help_text,
                    help_scroll: &mut help_scroll,
                    diff_view: Some(&mut diff_view),
                    transcript_find: None,
                    shortcuts_open: false,
                    shortcuts_scroll: &mut shortcuts_scroll,
                    search: None,
                    transcript_overlay: &mut transcript_overlay,
                    picker: None,
                },
            );
        })
        .unwrap();
        let tp_buf: String = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(tp_buf.contains("Trust"), "{tp_buf}");
        assert!(!tp_buf.contains("echo approval-modal-on-top"), "{tp_buf}");

        // When approval_modal is top overlay above diff_view/settings/transcript_overlay,
        // 'y' does NOT copy diff_view and 'a' resolves approval_modal.
        let presence = OverlayPresence {
            approval_modal: approval_modal.is_open(),
            settings: true,
            diff_view: true,
            transcript_overlay: transcript_overlay.open,
            picker: true,
            ..Default::default()
        };
        assert_eq!(
            top_active_overlay(presence),
            Some(ActiveOverlay::ApprovalModal)
        );
        let mut activity = "Working".to_string();
        let mut key_transcript = Transcript::new();
        handle_approval_modal_key(
            &mut approval_modal,
            KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE),
            &paths,
            None,
            &mut activity,
            &mut key_transcript,
        );
        assert!(approval_modal.is_open());
        assert!(diff_view.notice.is_none());

        handle_approval_modal_key(
            &mut approval_modal,
            KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE),
            &paths,
            None,
            &mut activity,
            &mut key_transcript,
        );
        assert!(!approval_modal.is_open());
        assert_eq!(handle.join().unwrap(), ApprovalDecision::Once);
        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn paste_routes_into_approval_modal_and_blocks_background_leak() {
        use freedas_mcp::{ElicitationRequest, ElicitationResponse};
        use freedas_session::interactive::{
            ApprovalDecision, InteractiveApprover, PermissionRequest, channel_approver,
        };
        use freedas_tools::{QuestionOption, QuestionPrompt, QuestionReply, QuestionResponse};

        let paths = temp_paths("zorder-paste");
        let cfg = Config::default();
        let db = Db::memory().unwrap();
        let live_text = Mutex::new(String::new());
        let mut transcript = Transcript::new();
        let mut scroll = 0u16;
        let history = vec!["prior prompt".to_string()];

        let make_bg = || {
            let mut settings = config_panel::Panel::new(&cfg);
            settings.searching = true;
            let picker = popup::Picker::new(
                popup::Kind::Models,
                "Models",
                vec![popup::row("m1", "Model 1", "d1")],
            );
            let search = HistorySearchState::new(&history);
            let mut diff_view = view::DiffOverlayState::new(vec!["+diff".to_string()]);
            diff_view.search_active = true;
            let mut transcript_overlay = view::TranscriptOverlayState::default();
            transcript_overlay.open();
            transcript_overlay.search_active = true;
            (settings, picker, search, diff_view, transcript_overlay)
        };

        // 1. Permission feedback mode: paste goes into feedback and does not leak.
        let (approver_p, rx_p) = channel_approver();
        let handle_p = std::thread::spawn(move || {
            let req = PermissionRequest::new("bash", "echo hi", None);
            approver_p.ask_permission(&req)
        });
        let mut modal_p = approval::ApprovalModal::new();
        modal_p.enqueue_at(
            rx_p.recv().unwrap(),
            Instant::now() - Duration::from_secs(1),
        );
        let (mut settings, mut picker, mut search, mut diff_view, mut transcript_overlay) =
            make_bg();

        // Even before pressing 'f', paste is owned by ApprovalModal and never leaks.
        assert!(route_overlay_paste(
            OverlayPasteTarget {
                trust_prompt: false,
                cwd_mismatch: false,
                approval_modal: &mut modal_p,
                plan_prompt: false,
                login_picker: None,
                backtrack: false,
                sessions_picker: None,
                settings: Some(&mut settings),
                help_open: false,
                diff_view: Some(&mut diff_view),
                transcript_find: None,
                shortcuts_open: false,
                search: Some(&mut search),
                transcript_overlay: &mut transcript_overlay,
                picker: Some(&mut picker),
                db: &db,
                history: &history,
                transcript: &mut transcript,
                live_text: &live_text,
                last_frame_width: 80,
                last_pane_height: 20,
                scroll: &mut scroll,
                variant: None,
            },
            "must-not-leak",
        ));
        assert!(picker.filter.text.is_empty());
        assert!(settings.query.is_empty());
        assert!(search.query.is_empty());
        assert!(diff_view.search_query.is_empty());
        assert!(transcript_overlay.search_query.is_empty());

        modal_p.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::NONE));
        assert!(route_overlay_paste(
            OverlayPasteTarget {
                trust_prompt: false,
                cwd_mismatch: false,
                approval_modal: &mut modal_p,
                plan_prompt: false,
                login_picker: None,
                backtrack: false,
                sessions_picker: None,
                settings: Some(&mut settings),
                help_open: false,
                diff_view: Some(&mut diff_view),
                transcript_find: None,
                shortcuts_open: false,
                search: Some(&mut search),
                transcript_overlay: &mut transcript_overlay,
                picker: Some(&mut picker),
                db: &db,
                history: &history,
                transcript: &mut transcript,
                live_text: &live_text,
                last_frame_width: 80,
                last_pane_height: 20,
                scroll: &mut scroll,
                variant: None,
            },
            "pasted-feedback\n",
        ));
        assert!(picker.filter.text.is_empty());
        assert!(settings.query.is_empty());
        assert!(search.query.is_empty());
        modal_p.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(
            handle_p.join().unwrap(),
            ApprovalDecision::RejectWithFeedback("pasted-feedback".into())
        );

        // 2. QuestionState freeform mode.
        let (approver_q, rx_q) = channel_approver();
        let prompt = QuestionPrompt {
            question: "Pick one".into(),
            options: vec![QuestionOption {
                label: "opt".into(),
                description: "".into(),
            }],
            allow_freeform: true,
        };
        let handle_q = std::thread::spawn(move || approver_q.ask_question(&prompt));
        let mut modal_q = approval::ApprovalModal::new();
        modal_q.enqueue(rx_q.recv().unwrap());
        modal_q.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::NONE));
        assert!(route_overlay_paste(
            OverlayPasteTarget {
                trust_prompt: false,
                cwd_mismatch: false,
                approval_modal: &mut modal_q,
                plan_prompt: false,
                login_picker: None,
                backtrack: false,
                sessions_picker: None,
                settings: Some(&mut settings),
                help_open: false,
                diff_view: None,
                transcript_find: None,
                shortcuts_open: false,
                search: Some(&mut search),
                transcript_overlay: &mut transcript_overlay,
                picker: Some(&mut picker),
                db: &db,
                history: &history,
                transcript: &mut transcript,
                live_text: &live_text,
                last_frame_width: 80,
                last_pane_height: 20,
                scroll: &mut scroll,
                variant: None,
            },
            "question-paste",
        ));
        assert!(picker.filter.text.is_empty());
        assert!(settings.query.is_empty());
        modal_q.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(
            handle_q.join().unwrap(),
            QuestionReply::Answered(QuestionResponse {
                selected: Vec::new(),
                text: Some("question-paste".into()),
                declined: false,
            })
        );

        // 3. ElicitationState active field.
        let (approver_e, rx_e) = channel_approver();
        let req_e = ElicitationRequest::Form {
            server: "srv".into(),
            message: "Fill".into(),
            requested_schema: serde_json::json!({
                "type": "object",
                "properties": { "name": { "type": "string" } },
                "required": ["name"]
            }),
        };
        let handle_e = std::thread::spawn(move || approver_e.elicit(&req_e));
        let mut modal_e = approval::ApprovalModal::new();
        modal_e.enqueue(rx_e.recv().unwrap());
        modal_e.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(route_overlay_paste(
            OverlayPasteTarget {
                trust_prompt: false,
                cwd_mismatch: false,
                approval_modal: &mut modal_e,
                plan_prompt: false,
                login_picker: None,
                backtrack: false,
                sessions_picker: None,
                settings: Some(&mut settings),
                help_open: false,
                diff_view: None,
                transcript_find: None,
                shortcuts_open: false,
                search: Some(&mut search),
                transcript_overlay: &mut transcript_overlay,
                picker: Some(&mut picker),
                db: &db,
                history: &history,
                transcript: &mut transcript,
                live_text: &live_text,
                last_frame_width: 80,
                last_pane_height: 20,
                scroll: &mut scroll,
                variant: None,
            },
            "elicit-paste",
        ));
        assert!(picker.filter.text.is_empty());
        assert!(settings.query.is_empty());
        modal_e.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        modal_e.handle_key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE));
        assert_eq!(
            handle_e.join().unwrap(),
            ElicitationResponse::accept(Some(serde_json::json!({ "name": "elicit-paste" })))
        );

        // 4. TrustPrompt and LoginPicker also block leaks into picker/settings underneath.
        let mut closed_modal = approval::ApprovalModal::new();
        assert!(route_overlay_paste(
            OverlayPasteTarget {
                trust_prompt: true,
                cwd_mismatch: false,
                approval_modal: &mut closed_modal,
                plan_prompt: false,
                login_picker: None,
                backtrack: false,
                sessions_picker: None,
                settings: Some(&mut settings),
                help_open: false,
                diff_view: None,
                transcript_find: None,
                shortcuts_open: false,
                search: Some(&mut search),
                transcript_overlay: &mut transcript_overlay,
                picker: Some(&mut picker),
                db: &db,
                history: &history,
                transcript: &mut transcript,
                live_text: &live_text,
                last_frame_width: 80,
                last_pane_height: 20,
                scroll: &mut scroll,
                variant: None,
            },
            "trust-leak-check",
        ));
        assert!(picker.filter.text.is_empty());
        assert!(settings.query.is_empty());

        let mut lp = onboarding::LoginPickerState::load(&paths.data_dir, Some(&cfg));
        assert!(route_overlay_paste(
            OverlayPasteTarget {
                trust_prompt: false,
                cwd_mismatch: false,
                approval_modal: &mut closed_modal,
                plan_prompt: false,
                login_picker: Some(&mut lp),
                backtrack: false,
                sessions_picker: None,
                settings: Some(&mut settings),
                help_open: false,
                diff_view: None,
                transcript_find: None,
                shortcuts_open: false,
                search: Some(&mut search),
                transcript_overlay: &mut transcript_overlay,
                picker: Some(&mut picker),
                db: &db,
                history: &history,
                transcript: &mut transcript,
                live_text: &live_text,
                last_frame_width: 80,
                last_pane_height: 20,
                scroll: &mut scroll,
                variant: None,
            },
            "openai",
        ));
        assert_eq!(lp.filter.text, "openai");
        assert!(picker.filter.text.is_empty());
        assert!(settings.query.is_empty());

        // 5. No overlay open -> returns false so Event::Paste routes to composer.
        let mut closed_overlay = view::TranscriptOverlayState::default();
        assert!(!route_overlay_paste(
            OverlayPasteTarget {
                trust_prompt: false,
                cwd_mismatch: false,
                approval_modal: &mut closed_modal,
                plan_prompt: false,
                login_picker: None,
                backtrack: false,
                sessions_picker: None,
                settings: None,
                help_open: false,
                diff_view: None,
                transcript_find: None,
                shortcuts_open: false,
                search: None,
                transcript_overlay: &mut closed_overlay,
                picker: None,
                db: &db,
                history: &history,
                transcript: &mut transcript,
                live_text: &live_text,
                last_frame_width: 80,
                last_pane_height: 20,
                scroll: &mut scroll,
                variant: None,
            },
            "composer-paste",
        ));

        std::fs::remove_dir_all(&paths.project_root).ok();
    }

    #[test]
    fn mouse_scroll_routes_to_top_overlay_instead_of_background_picker() {
        let cfg = Config::default();
        let make_picker = || {
            popup::Picker::new(
                popup::Kind::Models,
                "Models",
                vec![
                    popup::row("m1", "Model 1", "d1"),
                    popup::row("m2", "Model 2", "d2"),
                    popup::row("m3", "Model 3", "d3"),
                ],
            )
        };

        // 1. DiffView above Picker: wheel events scroll DiffView, never Picker underneath.
        let mut picker = make_picker();
        let mut diff_view = view::DiffOverlayState::new(vec![
            "+l1".to_string(),
            "+l2".to_string(),
            "+l3".to_string(),
            "+l4".to_string(),
        ]);
        let mut transcript_overlay = view::TranscriptOverlayState::default();
        let mut help_scroll = 0u16;
        let mut shortcuts_scroll = 0u16;
        let mut transcript_scroll = 0u16;

        assert!(route_mouse_scroll(
            OverlayScrollTarget {
                trust_prompt: false,
                cwd_mismatch: false,
                approval_modal: false,
                plan_prompt: false,
                login_picker: false,
                backtrack: false,
                sessions_picker: false,
                settings: None,
                help_open: false,
                help_scroll: &mut help_scroll,
                diff_view: Some(&mut diff_view),
                transcript_find: false,
                shortcuts_open: false,
                shortcuts_scroll: &mut shortcuts_scroll,
                search: false,
                transcript_overlay: &mut transcript_overlay,
                picker: Some(&mut picker),
                variant: None,
                transcript_scroll: &mut transcript_scroll,
            },
            false,
        ));
        assert_eq!(diff_view.scroll, 3);
        assert_eq!(picker.selected, 0);
        assert_eq!(transcript_scroll, 0);

        // 2. TranscriptOverlay above Picker: wheel events scroll TranscriptOverlay, never Picker.
        let mut transcript_overlay = view::TranscriptOverlayState::default();
        transcript_overlay.open();
        assert!(route_mouse_scroll(
            OverlayScrollTarget {
                trust_prompt: false,
                cwd_mismatch: false,
                approval_modal: false,
                plan_prompt: false,
                login_picker: false,
                backtrack: false,
                sessions_picker: false,
                settings: None,
                help_open: false,
                help_scroll: &mut help_scroll,
                diff_view: None,
                transcript_find: false,
                shortcuts_open: false,
                shortcuts_scroll: &mut shortcuts_scroll,
                search: false,
                transcript_overlay: &mut transcript_overlay,
                picker: Some(&mut picker),
                variant: None,
                transcript_scroll: &mut transcript_scroll,
            },
            true,
        ));
        assert_eq!(transcript_overlay.scroll, 3);
        assert_eq!(picker.selected, 0);

        // 3. Settings above DiffView and Picker: wheel events move Settings only.
        let mut settings = config_panel::Panel::new(&cfg);
        assert!(route_mouse_scroll(
            OverlayScrollTarget {
                trust_prompt: false,
                cwd_mismatch: false,
                approval_modal: false,
                plan_prompt: false,
                login_picker: false,
                backtrack: false,
                sessions_picker: false,
                settings: Some(&mut settings),
                help_open: false,
                help_scroll: &mut help_scroll,
                diff_view: Some(&mut diff_view),
                transcript_find: false,
                shortcuts_open: false,
                shortcuts_scroll: &mut shortcuts_scroll,
                search: false,
                transcript_overlay: &mut transcript_overlay,
                picker: Some(&mut picker),
                variant: None,
                transcript_scroll: &mut transcript_scroll,
            },
            false,
        ));
        assert_eq!(settings.selected, 3);
        assert_eq!(diff_view.scroll, 3);
        assert_eq!(picker.selected, 0);

        // 4. ApprovalModal above DiffView/TranscriptOverlay/Picker blocks wheel leaks.
        assert!(!route_mouse_scroll(
            OverlayScrollTarget {
                trust_prompt: false,
                cwd_mismatch: false,
                approval_modal: true,
                plan_prompt: false,
                login_picker: false,
                backtrack: false,
                sessions_picker: false,
                settings: Some(&mut settings),
                help_open: false,
                help_scroll: &mut help_scroll,
                diff_view: Some(&mut diff_view),
                transcript_find: false,
                shortcuts_open: false,
                shortcuts_scroll: &mut shortcuts_scroll,
                search: false,
                transcript_overlay: &mut transcript_overlay,
                picker: Some(&mut picker),
                variant: None,
                transcript_scroll: &mut transcript_scroll,
            },
            false,
        ));
        assert_eq!(settings.selected, 3);
        assert_eq!(diff_view.scroll, 3);
        assert_eq!(transcript_overlay.scroll, 3);
        assert_eq!(picker.selected, 0);
        assert_eq!(transcript_scroll, 0);

        // 5. Picker alone scrolls Picker, and no overlay scrolls transcript.
        let mut closed_overlay = view::TranscriptOverlayState::default();
        assert!(route_mouse_scroll(
            OverlayScrollTarget {
                trust_prompt: false,
                cwd_mismatch: false,
                approval_modal: false,
                plan_prompt: false,
                login_picker: false,
                backtrack: false,
                sessions_picker: false,
                settings: None,
                help_open: false,
                help_scroll: &mut help_scroll,
                diff_view: None,
                transcript_find: false,
                shortcuts_open: false,
                shortcuts_scroll: &mut shortcuts_scroll,
                search: false,
                transcript_overlay: &mut closed_overlay,
                picker: Some(&mut picker),
                variant: None,
                transcript_scroll: &mut transcript_scroll,
            },
            false,
        ));
        assert_eq!(picker.selected, 1);

        assert!(route_mouse_scroll(
            OverlayScrollTarget {
                trust_prompt: false,
                cwd_mismatch: false,
                approval_modal: false,
                plan_prompt: false,
                login_picker: false,
                backtrack: false,
                sessions_picker: false,
                settings: None,
                help_open: false,
                help_scroll: &mut help_scroll,
                diff_view: None,
                transcript_find: false,
                shortcuts_open: false,
                shortcuts_scroll: &mut shortcuts_scroll,
                search: false,
                transcript_overlay: &mut closed_overlay,
                picker: None,
                variant: None,
                transcript_scroll: &mut transcript_scroll,
            },
            true,
        ));
        assert_eq!(transcript_scroll, 3);
    }
}
