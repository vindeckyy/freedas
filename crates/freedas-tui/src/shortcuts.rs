//! Responsive 1/2/3-column keyboard shortcut cheat sheet overlay.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::style;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Shortcut {
    pub keys: &'static str,
    pub desc: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Category {
    pub title: &'static str,
    pub items: &'static [Shortcut],
}

const COMPOSER_ITEMS: &[Shortcut] = &[
    Shortcut {
        keys: "Enter",
        desc: "Send prompt (or steer while running)",
    },
    Shortcut {
        keys: "Shift+Enter / Alt+Enter / Ctrl+J",
        desc: "Insert newline",
    },
    Shortcut {
        keys: "Ctrl+A / Home",
        desc: "Move to start of line",
    },
    Shortcut {
        keys: "Ctrl+E / End",
        desc: "Move to end of line",
    },
    Shortcut {
        keys: "Alt+Left/Right",
        desc: "Move by word",
    },
    Shortcut {
        keys: "Alt+B / Alt+F",
        desc: "Move backward / forward a word",
    },
    Shortcut {
        keys: "Alt+Backspace / Ctrl+W",
        desc: "Kill previous word",
    },
    Shortcut {
        keys: "Ctrl+U",
        desc: "Kill to start of line",
    },
    Shortcut {
        keys: "Ctrl+K",
        desc: "Kill to end (or Sessions if empty)",
    },
    Shortcut {
        keys: "Ctrl+D",
        desc: "Delete char (or exit if empty)",
    },
    Shortcut {
        keys: "Ctrl+Z / Alt+Z",
        desc: "Undo / redo edit",
    },
    Shortcut {
        keys: "Ctrl+G",
        desc: "Edit draft in $EDITOR",
    },
    Shortcut {
        keys: "Ctrl+V / Alt+V",
        desc: "Paste image from clipboard",
    },
];

const NAVIGATION_ITEMS: &[Shortcut] = &[
    Shortcut {
        keys: "Up / Down",
        desc: "Move line or cycle prompt history",
    },
    Shortcut {
        keys: "Ctrl+R / Ctrl+S",
        desc: "Search prompt history",
    },
    Shortcut {
        keys: "Ctrl+F",
        desc: "Find in transcript",
    },
    Shortcut {
        keys: "PgUp / PgDn",
        desc: "Scroll transcript or overlay",
    },
    Shortcut {
        keys: "Home / End (Ctrl)",
        desc: "Jump to top / tail of transcript",
    },
    Shortcut {
        keys: "Mouse wheel",
        desc: "Scroll active pane",
    },
    Shortcut {
        keys: "Ctrl+Y",
        desc: "Copy last response to clipboard",
    },
    Shortcut {
        keys: "Alt+R",
        desc: "Toggle raw selectable view",
    },
];

const SESSION_ITEMS: &[Shortcut] = &[
    Shortcut {
        keys: "!",
        desc: "Shell mode (run local command)",
    },
    Shortcut {
        keys: "Shift+Tab",
        desc: "Toggle mode (Default / Plan)",
    },
    Shortcut {
        keys: "Tab",
        desc: "Queue prompt while running / next agent",
    },
    Shortcut {
        keys: "Alt+Up",
        desc: "Pop queued prompt to edit",
    },
    Shortcut {
        keys: "Esc",
        desc: "Interrupt run or clear draft",
    },
    Shortcut {
        keys: "Esc-Esc",
        desc: "Backtrack / edit previous prompt",
    },
    Shortcut {
        keys: "Ctrl+C",
        desc: "Cancel run / clear (twice to quit)",
    },
    Shortcut {
        keys: "/vim",
        desc: "Toggle Vim modal editing",
    },
];

const PANELS_ITEMS: &[Shortcut] = &[
    Shortcut {
        keys: "? (empty) / F1",
        desc: "Open shortcuts sheet",
    },
    Shortcut {
        keys: "Ctrl+P / /help",
        desc: "Open command help",
    },
    Shortcut {
        keys: "Ctrl+T",
        desc: "Open full transcript overlay",
    },
    Shortcut {
        keys: "Ctrl+K",
        desc: "Sessions picker (when empty)",
    },
    Shortcut {
        keys: "Ctrl+L",
        desc: "Models and reasoning picker",
    },
    Shortcut {
        keys: "Ctrl+O",
        desc: "Agents picker",
    },
    Shortcut {
        keys: "Alt+M",
        desc: "MCP servers picker",
    },
];

const COMPLETION_ITEMS: &[Shortcut] = &[
    Shortcut {
        keys: "/ / @ / $",
        desc: "Slash commands / project files / skills",
    },
    Shortcut {
        keys: "Up / Down / Ctrl+N / Ctrl+P",
        desc: "Move selection",
    },
    Shortcut {
        keys: "Tab / Enter",
        desc: "Accept completion",
    },
    Shortcut {
        keys: "Esc",
        desc: "Dismiss popup",
    },
];

const PERMISSION_ITEMS: &[Shortcut] = &[
    Shortcut {
        keys: "a / 1",
        desc: "Allow once",
    },
    Shortcut {
        keys: "A / 2",
        desc: "Always allow exact rule",
    },
    Shortcut {
        keys: "p / 3",
        desc: "Allow suggested prefix",
    },
    Shortcut {
        keys: "d / 4 / Esc",
        desc: "Deny tool call",
    },
];

const VIM_ITEMS: &[Shortcut] = &[
    Shortcut {
        keys: "i / a / I / A / o",
        desc: "Enter Insert mode",
    },
    Shortcut {
        keys: "h / l / 0 / $",
        desc: "Move char / line start / line end",
    },
    Shortcut {
        keys: "w / b",
        desc: "Next / previous word",
    },
    Shortcut {
        keys: "x / dw / D / C / dd",
        desc: "Delete char / word / line",
    },
    Shortcut {
        keys: "u",
        desc: "Undo edit",
    },
    Shortcut {
        keys: "j / k",
        desc: "History when composer empty",
    },
];

/// Return 1, 2, or 3 columns depending on terminal width.
pub(crate) fn column_count(width: u16) -> usize {
    if width >= 114 {
        3
    } else if width >= 72 {
        2
    } else {
        1
    }
}

/// Ordered shortcut categories, adding Vim Normal bindings when enabled.
pub(crate) fn categories(vim_enabled: bool) -> Vec<Category> {
    let mut cats = vec![
        Category {
            title: "Composer",
            items: COMPOSER_ITEMS,
        },
        Category {
            title: "Navigation",
            items: NAVIGATION_ITEMS,
        },
        Category {
            title: "Session & Modes",
            items: SESSION_ITEMS,
        },
        Category {
            title: "Panels & Pickers",
            items: PANELS_ITEMS,
        },
        Category {
            title: "Completion",
            items: COMPLETION_ITEMS,
        },
        Category {
            title: "Approvals",
            items: PERMISSION_ITEMS,
        },
    ];
    if vim_enabled {
        cats.push(Category {
            title: "Vim Normal",
            items: VIM_ITEMS,
        });
    }
    cats
}

fn wrap_str(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut rows = Vec::new();
    let mut current = String::new();
    let mut used = 0usize;

    for word in text.split_whitespace() {
        let w = UnicodeWidthStr::width(word);
        if used == 0 {
            if w <= width {
                current.push_str(word);
                used = w;
            } else {
                push_broken_word(word, width, &mut current, &mut used, &mut rows);
            }
        } else if used + 1 + w <= width {
            current.push(' ');
            current.push_str(word);
            used += 1 + w;
        } else {
            rows.push(std::mem::take(&mut current));
            used = 0;
            if w <= width {
                current.push_str(word);
                used = w;
            } else {
                push_broken_word(word, width, &mut current, &mut used, &mut rows);
            }
        }
    }
    if !current.is_empty() || rows.is_empty() {
        rows.push(current);
    }
    rows
}

fn push_broken_word(
    word: &str,
    width: usize,
    current: &mut String,
    used: &mut usize,
    rows: &mut Vec<String>,
) {
    for ch in word.chars() {
        let cw = ch.width().unwrap_or(1).max(1);
        if *used + cw > width && !current.is_empty() {
            rows.push(std::mem::take(current));
            *used = 0;
        }
        current.push(ch);
        *used += cw;
    }
}

fn render_category(cat: &Category, width: usize) -> Vec<Line<'static>> {
    let width = width.max(1);
    let mut lines = Vec::new();
    let header_style = style::accent().add_modifier(Modifier::BOLD);
    for chunk in wrap_str(&cat.title.to_uppercase(), width) {
        lines.push(Line::styled(chunk, header_style));
    }

    let key_style = style::bold();
    let desc_style = Style::default();
    let max_inline_key = (width / 2).clamp(8, 23);
    let col_key_w = cat
        .items
        .iter()
        .map(|s| UnicodeWidthStr::width(s.keys))
        .filter(|&w| w <= max_inline_key)
        .max()
        .unwrap_or(10)
        .min(max_inline_key);

    for item in cat.items {
        let kw = UnicodeWidthStr::width(item.keys);
        if kw <= col_key_w && col_key_w + 2 < width {
            let pad = " ".repeat(col_key_w - kw + 2);
            let desc_w = width - col_key_w - 2;
            let wrapped = wrap_str(item.desc, desc_w);
            let indent = " ".repeat(col_key_w + 2);
            for (idx, part) in wrapped.into_iter().enumerate() {
                if idx == 0 {
                    lines.push(Line::from(vec![
                        Span::styled(item.keys, key_style),
                        Span::raw(pad.clone()),
                        Span::styled(part, desc_style),
                    ]));
                } else {
                    lines.push(Line::from(vec![
                        Span::raw(indent.clone()),
                        Span::styled(part, desc_style),
                    ]));
                }
            }
        } else {
            for part in wrap_str(item.keys, width) {
                lines.push(Line::styled(part, key_style));
            }
            let desc_indent = if width > 4 { "  " } else { "" };
            let desc_w = width.saturating_sub(desc_indent.len()).max(1);
            for part in wrap_str(item.desc, desc_w) {
                lines.push(Line::from(vec![
                    Span::raw(desc_indent),
                    Span::styled(part, desc_style),
                ]));
            }
        }
    }

    lines.push(Line::raw(""));
    lines
}

fn build_columns(area_width: u16, inner_width: u16, vim_enabled: bool) -> Vec<Vec<Line<'static>>> {
    let cols = column_count(area_width);
    let gap: usize = if cols > 1 { 2 } else { 0 };
    let total_gap = gap * (cols - 1);
    let col_w = ((inner_width as usize).saturating_sub(total_gap) / cols).max(1);

    let mut columns: Vec<Vec<Line<'static>>> = vec![Vec::new(); cols];
    for cat in categories(vim_enabled) {
        let block = render_category(&cat, col_w);
        let target = columns
            .iter()
            .enumerate()
            .min_by_key(|(_, col)| col.len())
            .map(|(i, _)| i)
            .unwrap_or(0);
        columns[target].extend(block);
    }

    for col in &mut columns {
        while col.last().is_some_and(|l| l.spans.is_empty()) {
            col.pop();
        }
    }
    columns
}

/// Render the responsive shortcut cheat sheet and return `max_scroll`.
pub(crate) fn draw_shortcuts(f: &mut Frame, area: Rect, scroll: u16, vim_enabled: bool) -> u16 {
    if area.width == 0 || area.height == 0 {
        return 0;
    }

    f.render_widget(Clear, area);
    let block = Block::new()
        .borders(Borders::ALL)
        .border_style(style::dim())
        .title(Span::styled(
            " Shortcuts ",
            style::accent().add_modifier(Modifier::BOLD),
        ));
    let inner = block.inner(area);
    if inner.width == 0 || inner.height == 0 {
        f.render_widget(block, area);
        return 0;
    }

    let (body_area, footer_area) = if inner.height >= 2 {
        let [body, footer] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(inner);
        (body, Some(footer))
    } else {
        (inner, None)
    };

    let columns = build_columns(area.width, body_area.width, vim_enabled);
    let max_rows = columns.iter().map(Vec::len).max().unwrap_or(0);
    let max_scroll = (max_rows.min(u16::MAX as usize) as u16).saturating_sub(body_area.height);
    let offset = scroll.min(max_scroll);

    let block = if max_scroll > 0 && area.width >= 28 {
        let top = offset + 1;
        let bot = (offset + body_area.height).min(max_rows as u16);
        block.title_bottom(
            Line::styled(format!(" {top}-{bot} / {max_rows} "), style::dim()).right_aligned(),
        )
    } else {
        block
    };
    f.render_widget(block, area);

    let cols = columns.len();
    if cols == 1 {
        f.render_widget(
            Paragraph::new(columns.into_iter().next().unwrap_or_default()).scroll((offset, 0)),
            body_area,
        );
    } else {
        let gap = 2u16;
        let total_gap = gap * (cols as u16 - 1);
        let base_w = body_area.width.saturating_sub(total_gap) / cols as u16;
        let mut constraints = Vec::with_capacity(cols * 2 - 1);
        for idx in 0..cols {
            if idx > 0 {
                constraints.push(Constraint::Length(gap));
            }
            if idx + 1 == cols {
                constraints.push(Constraint::Min(base_w));
            } else {
                constraints.push(Constraint::Length(base_w));
            }
        }
        let rects = Layout::horizontal(constraints).split(body_area);
        for (idx, col_lines) in columns.into_iter().enumerate() {
            let rect = rects[idx * 2];
            if rect.width > 0 {
                f.render_widget(Paragraph::new(col_lines).scroll((offset, 0)), rect);
            }
        }
    }

    if let Some(footer) = footer_area {
        let hint = crate::approval::truncate_display(
            "Esc/?/q close · Up/Down/PgUp/PgDn scroll · Home/End jump",
            footer.width as usize,
        );
        f.render_widget(Paragraph::new(hint).style(style::dim()), footer);
    }

    max_scroll
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn render_to_string(width: u16, height: u16, scroll: u16, vim_enabled: bool) -> (String, u16) {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        let mut max_scroll = 0;
        terminal
            .draw(|f| {
                max_scroll = draw_shortcuts(f, f.area(), scroll, vim_enabled);
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let mut out = String::new();
        for y in 0..height {
            for x in 0..width {
                out.push_str(buffer[(x, y)].symbol());
            }
            out.push('\n');
        }
        (out, max_scroll)
    }

    #[test]
    fn column_count_matches_responsive_breakpoints() {
        assert_eq!(column_count(0), 1);
        assert_eq!(column_count(40), 1);
        assert_eq!(column_count(71), 1);
        assert_eq!(column_count(72), 2);
        assert_eq!(column_count(100), 2);
        assert_eq!(column_count(113), 2);
        assert_eq!(column_count(114), 3);
        assert_eq!(column_count(160), 3);
    }

    #[test]
    fn shortcuts_omit_ctrl_h_and_em_dashes() {
        for vim in [false, true] {
            for cat in categories(vim) {
                assert!(!cat.title.contains('\u{2014}'));
                for item in cat.items {
                    assert!(!item.keys.contains("Ctrl+H"), "{}", item.keys);
                    assert!(!item.desc.contains("Ctrl+H"), "{}", item.desc);
                    assert!(!item.keys.contains('\u{2014}'), "{}", item.keys);
                    assert!(!item.desc.contains('\u{2014}'), "{}", item.desc);
                }
            }
        }
    }

    #[test]
    fn draw_shortcuts_renders_key_groups_at_all_widths() {
        for (width, height) in [(60, 70), (90, 40), (130, 30)] {
            let (text, max_scroll) = render_to_string(width, height, 0, false);
            assert_eq!(max_scroll, 0, "expected full fit at {width}x{height}");
            assert!(text.contains("Esc/?/q close"), "{text}");
            for expected in [
                "Shortcuts",
                "? (empty) / F1",
                "Ctrl+G",
                "Ctrl+E",
                "Ctrl+A",
                "Alt+Left/Right",
                "Alt+B / Alt+F",
                "Alt+Backspace / Ctrl+W",
                "Ctrl+U",
                "Ctrl+Z / Alt+Z",
                "Ctrl+D",
                "Ctrl+R / Ctrl+S",
                "Ctrl+V / Alt+V",
                "Shift+Tab",
                "Alt+Up",
                "Esc-Esc",
                "Alt+R",
                "!",
                "Ctrl+K",
                "Ctrl+L",
                "Ctrl+O",
                "Alt+M",
                "Ctrl+F",
                "Ctrl+Y",
            ] {
                assert!(
                    text.contains(expected),
                    "missing `{expected}` at {width}x{height}:\n{text}"
                );
            }
            assert!(!text.contains("Ctrl+H"));
            assert!(!text.contains("VIM NORMAL"));
        }
    }

    #[test]
    fn vim_category_toggles_and_scrolling_clamps() {
        let (vim_text, _) = render_to_string(130, 32, 0, true);
        assert!(vim_text.contains("VIM NORMAL"), "{vim_text}");

        let (top_text, max_scroll) = render_to_string(80, 12, 0, true);
        assert!(max_scroll > 0);
        assert!(top_text.contains("COMPOSER"), "{top_text}");

        let (scrolled_text, _) = render_to_string(80, 12, u16::MAX, true);
        let (clamped_text, _) = render_to_string(80, 12, max_scroll, true);
        assert_eq!(scrolled_text, clamped_text);
        assert_ne!(top_text, scrolled_text);
        assert!(scrolled_text.contains("/ "), "{scrolled_text}");
    }

    #[test]
    fn tiny_areas_degrade_without_panicking() {
        let _ = render_to_string(4, 2, 0, false);
        let _ = render_to_string(1, 1, 5, true);
        let mut terminal = Terminal::new(TestBackend::new(10, 10)).unwrap();
        terminal
            .draw(|f| {
                assert_eq!(draw_shortcuts(f, Rect::new(0, 0, 0, 0), 3, false), 0);
            })
            .unwrap();
    }
}
