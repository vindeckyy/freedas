//! Transcript mouse text selection: click-drag, word/line multi-click,
//! buffer highlighting, and text extraction for clipboard/OSC 52 copy.

use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::text::Line;
use unicode_width::UnicodeWidthChar;

const MULTI_CLICK_WINDOW: Duration = Duration::from_millis(400);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct TextPos {
    pub line: usize,
    pub col: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum SelectionMode {
    #[default]
    Char,
    Word,
    Line,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct TranscriptSelection {
    pub anchor: Option<TextPos>,
    pub head: Option<TextPos>,
    pub dragging: bool,
    pub mode: SelectionMode,
    word_anchor: Option<(u16, u16)>,
    last_click: Option<(Instant, u16, u16, u8)>,
}

impl TranscriptSelection {
    pub(crate) fn clear(&mut self) {
        self.anchor = None;
        self.head = None;
        self.dragging = false;
        self.mode = SelectionMode::Char;
        self.word_anchor = None;
    }

    pub(crate) fn is_active(&self) -> bool {
        matches!((self.anchor, self.head), (Some(a), Some(h)) if a != h)
    }

    pub(crate) fn normalized_range(&self) -> Option<(TextPos, TextPos)> {
        match (self.anchor, self.head) {
            (Some(a), Some(h)) if a != h => Some((a.min(h), a.max(h))),
            _ => None,
        }
    }

    fn record_click_count(&mut self, screen_col: u16, screen_row: u16) -> u8 {
        let now = Instant::now();
        let clicks = self
            .last_click
            .filter(|(at, x, y, _)| {
                now.duration_since(*at) < MULTI_CLICK_WINDOW && *x == screen_col && *y == screen_row
            })
            .map_or(1, |(_, _, _, prev)| (prev % 3) + 1);
        self.last_click = Some((now, screen_col, screen_row, clicks));
        clicks
    }

    /// Start a mouse selection at logical transcript coordinate `(line, col)`.
    pub(crate) fn begin_click(
        &mut self,
        line: usize,
        col: u16,
        screen_col: u16,
        screen_row: u16,
        clicked_line: Option<&Line<'_>>,
        area_width: u16,
    ) {
        let clicks = self.record_click_count(screen_col, screen_row);
        self.dragging = true;
        match clicks {
            2 => {
                self.mode = SelectionMode::Word;
                let bounds = word_range_or_cell(clicked_line, col, area_width);
                self.word_anchor = Some(bounds);
                self.anchor = Some(TextPos {
                    line,
                    col: bounds.0,
                });
                self.head = Some(TextPos {
                    line,
                    col: bounds.1,
                });
            }
            3 => {
                self.mode = SelectionMode::Line;
                self.word_anchor = None;
                self.anchor = Some(TextPos { line, col: 0 });
                self.head = Some(TextPos {
                    line,
                    col: area_width,
                });
            }
            _ => {
                self.mode = SelectionMode::Char;
                self.word_anchor = None;
                let pos = TextPos { line, col };
                self.anchor = Some(pos);
                self.head = Some(pos);
            }
        }
    }

    /// Extend the active drag selection to logical coordinate `(line, col)`.
    pub(crate) fn update_drag(
        &mut self,
        line: usize,
        col: u16,
        hovered_line: Option<&Line<'_>>,
        area_width: u16,
    ) {
        if !self.dragging {
            return;
        }
        let anchor_line = self.anchor.map_or(line, |a| a.line);
        match self.mode {
            SelectionMode::Char => {
                self.head = Some(TextPos { line, col });
            }
            SelectionMode::Word => {
                let (ws, we) = self.word_anchor.unwrap_or((col, col));
                let (hs, he) = word_range_or_cell(hovered_line, col, area_width);
                if (line, col) < (anchor_line, ws) {
                    self.anchor = Some(TextPos {
                        line: anchor_line,
                        col: we,
                    });
                    self.head = Some(TextPos { line, col: hs });
                } else {
                    self.anchor = Some(TextPos {
                        line: anchor_line,
                        col: ws,
                    });
                    self.head = Some(TextPos { line, col: he });
                }
            }
            SelectionMode::Line => {
                if line < anchor_line {
                    self.anchor = Some(TextPos {
                        line: anchor_line,
                        col: area_width,
                    });
                    self.head = Some(TextPos { line, col: 0 });
                } else {
                    self.anchor = Some(TextPos {
                        line: anchor_line,
                        col: 0,
                    });
                    self.head = Some(TextPos {
                        line,
                        col: area_width,
                    });
                }
            }
        }
    }

    pub(crate) fn finish_drag(&mut self) -> bool {
        self.dragging = false;
        self.is_active()
    }

    /// Highlight the visible selected cells in `buf` using reversed video so
    /// selection remains legible across dark, light, high-contrast, and mono themes.
    pub(crate) fn highlight_buffer(&self, buf: &mut Buffer, area: Rect, offset: usize) {
        let Some((start, end)) = self.normalized_range() else {
            return;
        };
        if area.width == 0 || area.height == 0 {
            return;
        }
        for dy in 0..area.height {
            let line_idx = offset + dy as usize;
            if line_idx < start.line || line_idx > end.line {
                continue;
            }
            let c0 = if line_idx == start.line {
                start.col.min(area.width)
            } else {
                0
            };
            let c1 = if line_idx == end.line {
                end.col.min(area.width)
            } else {
                area.width
            };
            for dx in c0..c1 {
                if let Some(cell) = buf.cell_mut((area.x + dx, area.y + dy)) {
                    let styled = cell.style().add_modifier(Modifier::REVERSED);
                    cell.set_style(styled);
                }
            }
        }
    }

    /// Extract the selected plain text across rendered transcript segments.
    pub(crate) fn extract_text(&self, segments: &[&[Line<'static>]]) -> String {
        let Some((start, end)) = self.normalized_range() else {
            return String::new();
        };
        let mut lines_out = Vec::with_capacity(end.line.saturating_sub(start.line) + 1);
        for line_idx in start.line..=end.line {
            let Some(line) = line_at_segments(segments, line_idx) else {
                break;
            };
            let c0 = if line_idx == start.line { start.col } else { 0 };
            let c1 = if line_idx == end.line {
                end.col
            } else {
                u16::MAX
            };
            lines_out.push(extract_line_slice(line, c0, c1));
        }
        lines_out.join("\n")
    }
}

pub(crate) fn line_at_segments<'a>(
    segments: &'a [&[Line<'static>]],
    mut idx: usize,
) -> Option<&'a Line<'static>> {
    for seg in segments {
        if idx < seg.len() {
            return Some(&seg[idx]);
        }
        idx -= seg.len();
    }
    None
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CharClass {
    Word,
    Space,
    Other,
}

fn char_class(ch: char) -> CharClass {
    if ch.is_whitespace() {
        CharClass::Space
    } else if ch.is_alphanumeric() || ch == '_' {
        CharClass::Word
    } else {
        CharClass::Other
    }
}

fn word_range_or_cell(line: Option<&Line<'_>>, col: u16, area_width: u16) -> (u16, u16) {
    line.and_then(|l| word_bounds_at_col(l, col))
        .unwrap_or((col, col.saturating_add(1).min(area_width)))
}

pub(crate) fn word_bounds_at_col(line: &Line<'_>, col: u16) -> Option<(u16, u16)> {
    let mut x = 0usize;
    let mut active_class: Option<CharClass> = None;
    let mut run_start = 0usize;
    let mut run_end = 0usize;
    let mut found = false;

    for span in &line.spans {
        for ch in span.content.chars() {
            let w = ch.width().unwrap_or(0);
            if w == 0 {
                continue;
            }
            let cls = char_class(ch);
            let next_x = x + w;
            if active_class != Some(cls) {
                if found {
                    return Some((run_start as u16, run_end as u16));
                }
                active_class = Some(cls);
                run_start = x;
            }
            run_end = next_x;
            if (col as usize) >= x && (col as usize) < next_x {
                found = true;
            }
            x = next_x;
        }
    }
    if found {
        Some((run_start as u16, run_end as u16))
    } else {
        None
    }
}

fn extract_line_slice(line: &Line<'_>, col_start: u16, col_end: u16) -> String {
    if col_start >= col_end {
        return String::new();
    }
    let c0 = col_start as usize;
    let c1 = col_end as usize;
    let mut x = 0usize;
    let mut out = String::new();
    let mut last_included = false;
    for span in &line.spans {
        for ch in span.content.chars() {
            let w = ch.width().unwrap_or(0);
            if w == 0 {
                if last_included {
                    out.push(ch);
                }
                continue;
            }
            let next_x = x + w;
            let included = next_x > c0 && x < c1;
            if included {
                out.push(ch);
            }
            last_included = included;
            x = next_x;
        }
    }
    out
}

/// Detect standard copy shortcuts that do not collide with `Ctrl+C` quit/abort
/// (`Cmd+C`, `Ctrl+Shift+C`, `Ctrl+Insert`).
pub(crate) fn is_copy_key(key: KeyEvent) -> bool {
    if key.kind == KeyEventKind::Release {
        return false;
    }
    match key.code {
        KeyCode::Char('c') | KeyCode::Char('C') => {
            key.modifiers.contains(KeyModifiers::SUPER)
                || key.modifiers == (KeyModifiers::CONTROL | KeyModifiers::SHIFT)
                || (key.code == KeyCode::Char('C') && key.modifiers == KeyModifiers::CONTROL)
        }
        KeyCode::Insert => key.modifiers == KeyModifiers::CONTROL,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::text::Span;

    #[test]
    fn drag_selection_highlights_and_extracts_multiline_and_wide_text() {
        let l0 = Line::from("hello 界 world");
        let l1 = Line::from("second line here");
        let seg0 = [l0];
        let seg1 = [l1];
        let segments: [&[Line<'static>]; 2] = [&seg0, &seg1];

        let mut sel = TranscriptSelection::default();
        sel.begin_click(0, 6, 6, 1, Some(&seg0[0]), 40);
        sel.update_drag(1, 6, Some(&seg1[0]), 40);
        assert!(sel.finish_drag());
        assert_eq!(sel.extract_text(&segments), "界 world\nsecond");

        // Highlighting applies REVERSED only on selected range within viewport offset.
        let area = Rect::new(0, 0, 20, 2);
        let mut buf = Buffer::empty(area);
        sel.highlight_buffer(&mut buf, area, 0);
        assert!(
            !buf[(5, 0)]
                .style()
                .add_modifier
                .contains(Modifier::REVERSED)
                && buf[(6, 0)]
                    .style()
                    .add_modifier
                    .contains(Modifier::REVERSED)
        );
        assert!(
            buf[(5, 1)]
                .style()
                .add_modifier
                .contains(Modifier::REVERSED)
        );
        assert!(
            !buf[(6, 1)]
                .style()
                .add_modifier
                .contains(Modifier::REVERSED)
        );
    }

    #[test]
    fn double_and_triple_click_select_word_and_line() {
        let l0 = Line::from(vec![Span::raw("alpha_beta gamma")]);
        let seg = [l0];
        let segments: [&[Line<'static>]; 1] = [&seg];

        let mut sel = TranscriptSelection::default();
        sel.begin_click(0, 2, 2, 1, Some(&seg[0]), 40);
        assert!(!sel.finish_drag()); // single click without drag is empty

        // Second click within 400ms selects the full word.
        sel.begin_click(0, 2, 2, 1, Some(&seg[0]), 40);
        assert!(sel.finish_drag());
        assert_eq!(sel.extract_text(&segments), "alpha_beta");

        // Third click within 400ms selects the full line.
        sel.begin_click(0, 2, 2, 1, Some(&seg[0]), 40);
        assert!(sel.finish_drag());
        assert_eq!(sel.extract_text(&segments), "alpha_beta gamma");
    }

    #[test]
    fn copy_key_detects_cmd_c_ctrl_shift_c_and_ctrl_insert_without_hijacking_ctrl_c() {
        assert!(!is_copy_key(KeyEvent::new(
            KeyCode::Char('c'),
            KeyModifiers::CONTROL
        )));
        assert!(is_copy_key(KeyEvent::new(
            KeyCode::Char('c'),
            KeyModifiers::SUPER
        )));
        assert!(is_copy_key(KeyEvent::new(
            KeyCode::Char('c'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT
        )));
        assert!(is_copy_key(KeyEvent::new(
            KeyCode::Char('C'),
            KeyModifiers::CONTROL
        )));
        assert!(is_copy_key(KeyEvent::new(
            KeyCode::Insert,
            KeyModifiers::CONTROL
        )));
    }
}
