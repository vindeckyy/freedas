//! Safe terminal OSC 8 clickable hyperlinks applied at the Ratatui `Buffer`
//! level without mutating `Span` strings or wrapping widths.

use std::io::IsTerminal;
use std::num::NonZeroU16;
use std::path::Path;

use ratatui::buffer::{Buffer, CellDiffOption, CellWidth};
use ratatui::layout::Rect;

#[derive(Debug, Clone, PartialEq, Eq)]
struct LinkSpan {
    start_byte: usize,
    end_byte: usize,
    uri: String,
}

#[derive(Debug, Clone)]
struct CellPos {
    byte_start: usize,
    byte_end: usize,
    x: u16,
    width: u16,
}

/// True when stdout is a capable interactive TTY and not `TERM=dumb`.
pub(crate) fn osc8_supported() -> bool {
    std::io::stdout().is_terminal()
        && std::env::var("TERM").is_ok_and(|t| !t.trim().is_empty() && t.trim() != "dumb")
}

/// Annotate cells matching `http(s)://` URLs and existing file references
/// inside `area` of `buf` with OSC 8 hyperlinks, preserving each cell's exact
/// layout column width via [`CellDiffOption::ForcedWidth`].
pub(crate) fn apply_osc8_to_buffer(buf: &mut Buffer, area: Rect, project_root: Option<&Path>) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    for dy in 0..area.height {
        let y = area.y + dy;
        let (row_text, cells) = collect_row_cells(buf, area.x, y, area.width);
        if row_text.trim().is_empty() {
            continue;
        }
        let links = find_links_in_line(&row_text, project_root);
        if links.is_empty() {
            continue;
        }
        for (idx, link) in links.iter().enumerate() {
            let link_id = format!("fd_{y}_{idx}");
            for cp in &cells {
                if cp.byte_end <= link.start_byte || cp.byte_start >= link.end_byte {
                    continue;
                }
                let Some(nz_w) = NonZeroU16::new(cp.width) else {
                    continue;
                };
                if let Some(cell) = buf.cell_mut((cp.x, y)) {
                    let sym = cell.symbol();
                    if sym.contains('\x1b') {
                        continue;
                    }
                    let wrapped = format!("\x1b]8;id={link_id};{}\x07{sym}\x1b]8;;\x07", link.uri);
                    cell.set_symbol(&wrapped);
                    cell.set_diff_option(CellDiffOption::ForcedWidth(nz_w));
                }
            }
        }
    }
}

fn collect_row_cells(buf: &Buffer, start_x: u16, y: u16, width: u16) -> (String, Vec<CellPos>) {
    let mut row_text = String::with_capacity(width as usize);
    let mut cells = Vec::with_capacity(width as usize);
    let max_x = start_x.saturating_add(width);
    let mut x = start_x;
    while x < max_x {
        let Some(cell) = buf.cell((x, y)) else {
            break;
        };
        let cell_w = cell.cell_width().max(1);
        let sym = cell.symbol();
        let byte_start = row_text.len();
        row_text.push_str(sym);
        let byte_end = row_text.len();
        cells.push(CellPos {
            byte_start,
            byte_end,
            x,
            width: cell_w,
        });
        x = x.saturating_add(cell_w);
    }
    (row_text, cells)
}

fn find_links_in_line(line: &str, project_root: Option<&Path>) -> Vec<LinkSpan> {
    let mut spans = Vec::new();
    collect_http_urls(line, &mut spans);
    if let Some(root) = project_root {
        collect_file_refs(line, root, &mut spans);
    }
    spans.sort_by_key(|s| (s.start_byte, s.end_byte));
    spans
}

fn collect_http_urls(line: &str, out: &mut Vec<LinkSpan>) {
    let mut pos = 0usize;
    while pos < line.len() {
        let next_https = line[pos..].find("https://").map(|i| pos + i);
        let next_http = line[pos..].find("http://").map(|i| pos + i);
        let start = match (next_https, next_http) {
            (Some(a), Some(b)) => a.min(b),
            (Some(a), None) => a,
            (None, Some(b)) => b,
            (None, None) => break,
        };
        if start > 0 {
            let prev = line[..start].chars().next_back();
            if prev.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                pos = start + 4;
                continue;
            }
        }
        let raw_end = scan_url_end(line, start);
        let end = trim_url_trailing_punct(&line[start..raw_end]) + start;
        let scheme_len = if line[start..].starts_with("https://") {
            8
        } else {
            7
        };
        if end > start + scheme_len && !line[start..end].chars().any(char::is_control) {
            let uri = line[start..end].to_string();
            out.push(LinkSpan {
                start_byte: start,
                end_byte: end,
                uri,
            });
        }
        pos = end.max(start + scheme_len);
    }
}

fn scan_url_end(line: &str, start: usize) -> usize {
    let mut end = line.len();
    for (rel, ch) in line[start..].char_indices() {
        if ch.is_whitespace()
            || ch.is_control()
            || matches!(ch, '<' | '>' | '"' | '\'' | '`' | '{' | '}' | '|')
        {
            end = start + rel;
            break;
        }
    }
    end
}

fn trim_url_trailing_punct(slice: &str) -> usize {
    let mut end = slice.len();
    while let Some(last) = slice[..end].chars().next_back() {
        if matches!(last, '.' | ',' | ';' | ':' | '!' | '?') {
            end -= last.len_utf8();
            continue;
        }
        if last == ')' {
            let prefix = &slice[..end];
            let opens = prefix.bytes().filter(|&b| b == b'(').count();
            let closes = prefix.bytes().filter(|&b| b == b')').count();
            if closes > opens {
                end -= 1;
                continue;
            }
        }
        if last == ']' {
            let prefix = &slice[..end];
            let opens = prefix.bytes().filter(|&b| b == b'[').count();
            let closes = prefix.bytes().filter(|&b| b == b']').count();
            if closes > opens {
                end -= 1;
                continue;
            }
        }
        break;
    }
    end
}

fn overlaps_existing(existing: &[LinkSpan], start: usize, end: usize) -> bool {
    existing
        .iter()
        .any(|s| start < s.end_byte && end > s.start_byte)
}

fn collect_file_refs(line: &str, root: &Path, out: &mut Vec<LinkSpan>) {
    let mut i = 0usize;
    while i < line.len() {
        let Some(ch) = line[i..].chars().next() else {
            break;
        };
        if !is_path_token_char(ch) {
            i += ch.len_utf8();
            continue;
        }
        let token_start = i;
        while i < line.len() {
            let Some(c2) = line[i..].chars().next() else {
                break;
            };
            if !is_path_token_char(c2) {
                break;
            }
            i += c2.len_utf8();
        }
        let token_end = i;
        let raw_token = &line[token_start..token_end];
        let trimmed = raw_token.trim_matches(|c| matches!(c, '.' | ',' | ';' | ':' | '(' | ')'));
        if trimmed.is_empty() {
            continue;
        }
        let trim_offset = raw_token.find(trimmed).unwrap_or(0);
        let span_start = token_start + trim_offset;
        let span_end = span_start + trimmed.len();
        if overlaps_existing(out, span_start, span_end) {
            continue;
        }
        if let Some(uri) = resolve_existing_file_uri(trimmed, root) {
            out.push(LinkSpan {
                start_byte: span_start,
                end_byte: span_end,
                uri,
            });
        }
    }
}

fn is_path_token_char(ch: char) -> bool {
    !ch.is_whitespace()
        && !ch.is_control()
        && !matches!(
            ch,
            '<' | '>' | '"' | '\'' | '`' | '{' | '}' | '[' | ']' | '|' | '*' | '?'
        )
}

fn resolve_existing_file_uri(token: &str, root: &Path) -> Option<String> {
    if token.contains("://") {
        return None;
    }
    let path_part = strip_line_fragment(token);
    if path_part.len() < 2 {
        return None;
    }
    if !path_part.contains('/') && !path_part.contains('.') {
        return None;
    }
    let p = Path::new(path_part);
    let candidate = if p.is_absolute() {
        p.to_path_buf()
    } else {
        root.join(p)
    };
    if !candidate.exists() {
        return None;
    }
    let abs = std::fs::canonicalize(&candidate).unwrap_or(candidate);
    Some(path_to_file_uri(&abs))
}

fn strip_line_fragment(token: &str) -> &str {
    let base = token
        .split_once("#L")
        .filter(|(_, frag)| {
            !frag.is_empty()
                && frag
                    .trim_start_matches(|c: char| c.is_ascii_digit() || c == '-' || c == 'L')
                    .is_empty()
        })
        .map(|(head, _)| head)
        .unwrap_or(token);
    // Trim trailing `:line` or `:line:col` suffixes.
    let parts: Vec<&str> = base.rsplitn(3, ':').collect();
    match parts.as_slice() {
        [col, line, head]
            if !col.is_empty()
                && !line.is_empty()
                && col.bytes().all(|b| b.is_ascii_digit())
                && line.bytes().all(|b| b.is_ascii_digit()) =>
        {
            head
        }
        [line, head] if !line.is_empty() && line.bytes().all(|b| b.is_ascii_digit()) => head,
        _ => base,
    }
}

fn path_to_file_uri(path: &Path) -> String {
    let s = path.to_string_lossy();
    let mut out = String::with_capacity(7 + s.len());
    out.push_str("file://");
    if !s.starts_with('/') {
        out.push('/');
    }
    for byte in s.as_bytes() {
        let b = *byte;
        let safe = b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'_' | b'.' | b'~');
        if safe {
            out.push(b as char);
        } else {
            use std::fmt::Write;
            let _ = write!(&mut out, "%{b:02X}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::style::Style;
    use ratatui::text::{Line, Span};
    use ratatui::widgets::Paragraph;
    use unicode_width::UnicodeWidthStr;

    #[test]
    fn osc8_preserves_span_cell_width_including_wide_chars_and_wraps_cleanly() {
        let dir = std::env::temp_dir().join(format!(
            "freedas-osc8-test-{}-{}",
            std::process::id(),
            line!()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let file = dir.join("src").join("demo.rs");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "fn main() {}\n").unwrap();

        let md_lines = crate::markdown::render(
            "✔ あ [docs](https://example.com/a(b)) and src/demo.rs:12.",
            120,
        );
        let original_widths: Vec<usize> = md_lines.iter().map(Line::width).collect();
        assert_eq!(original_widths.len(), 1);
        assert_eq!(
            original_widths[0],
            UnicodeWidthStr::width("✔ あ docs (https://example.com/a(b)) and src/demo.rs:12.")
        );

        let mut backend = TestBackend::new(90, 4);
        let area = Rect::new(0, 0, 90, 2);
        let prev = Buffer::empty(Rect::new(0, 0, 90, 4));
        {
            let mut term = Terminal::new(backend).unwrap();
            term.draw(|f| {
                f.render_widget(Paragraph::new(md_lines.clone()), area);
            })
            .unwrap();
            backend = term.backend().clone();
        }
        // Buffer width before annotation matches cell sums cleanly.
        let mut buf = backend.buffer().clone();
        apply_osc8_to_buffer(&mut buf, area, Some(&dir));

        // Find the 'h' cell of https://example.com/a(b) and verify ForcedWidth(1)
        // plus untouched punctuation ')' and '.'.
        let url_cell = (0..90u16)
            .filter_map(|x| buf.cell((x, 0)).map(|c| (x, c)))
            .find(|(_, c)| c.symbol().contains("https://example.com/a(b)"))
            .expect("url cell annotated with OSC 8");
        assert_eq!(
            url_cell.1.diff_option,
            CellDiffOption::ForcedWidth(NonZeroU16::new(1).unwrap())
        );
        assert!(url_cell.1.symbol().starts_with("\x1b]8;id="));
        assert!(url_cell.1.symbol().ends_with("h\x1b]8;;\x07"));
        let url_len = "https://example.com/a(b)".len() as u16;
        assert!(
            !buf.cell((url_cell.0 + url_len, 0))
                .unwrap()
                .symbol()
                .contains("\x1b]8;")
        );

        let file_cell = (0..90u16)
            .filter_map(|x| buf.cell((x, 0)).map(|c| (x, c)))
            .find(|(_, c)| c.symbol().contains("file://") && c.symbol().contains("demo.rs"))
            .expect("file cell annotated with OSC 8");
        assert_eq!(
            file_cell.1.diff_option,
            CellDiffOption::ForcedWidth(NonZeroU16::new(1).unwrap())
        );

        // Diff against empty buffer must place subsequent wide/plain cells at exact columns!
        let diff_items: Vec<(u16, u16, &str)> = prev
            .diff(&buf)
            .into_iter()
            .map(|(x, y, c)| (x, y, c.symbol()))
            .collect();
        // Verify wide char 'あ' sits at col 2 and trailing col 3 is skipped cleanly, leaving 'd' of "docs" at col 5.
        assert!(
            diff_items
                .iter()
                .any(|(x, y, s)| *x == 2 && *y == 0 && *s == "あ")
        );
        assert!(
            diff_items
                .iter()
                .any(|(x, y, s)| *x == 5 && *y == 0 && *s == "d")
        );
        assert!(
            diff_items
                .iter()
                .any(|(x, _, s)| *x == url_cell.0 && s.starts_with("\x1b]8;"))
        );

        // Span strings in `md_lines` themselves were NEVER mutated!
        let combined: String = md_lines[0]
            .spans
            .iter()
            .map(|s| s.content.as_ref())
            .collect();
        assert!(!combined.contains('\x1b'));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn wide_glyph_inside_file_url_preserves_forced_width_two() {
        let dir = std::env::temp_dir().join(format!(
            "freedas-osc8-wide-{}-{}",
            std::process::id(),
            line!()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("あ.txt");
        std::fs::write(&file, "hi").unwrap();

        let area = Rect::new(0, 0, 30, 1);
        let mut buf = Buffer::empty(area);
        buf.set_line(
            0,
            0,
            &Line::from(Span::styled("open あ.txt", Style::default())),
            30,
        );
        apply_osc8_to_buffer(&mut buf, area, Some(&dir));

        let wide_cell = buf.cell((5, 0)).unwrap();
        assert!(
            wide_cell.symbol().contains("%E3%81%82.txt"),
            "{}",
            wide_cell.symbol()
        );
        assert_eq!(
            wide_cell.diff_option,
            CellDiffOption::ForcedWidth(NonZeroU16::new(2).unwrap())
        );
        // Next visible '.' must sit at x=7 (after 2-column 'あ'), and diff must jump cleanly over x=6.
        let empty = Buffer::empty(area);
        let xs: Vec<u16> = empty.diff(&buf).into_iter().map(|(x, _, _)| x).collect();
        assert!(xs.contains(&5));
        assert!(
            !xs.contains(&6),
            "trailing cell of wide char should be skipped: {xs:?}"
        );
        assert!(xs.contains(&7));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
