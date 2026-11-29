//! Unified diff rendering with wrapping, continuation markers, and light
//! keyword emphasis inferred from file header extensions.

use std::borrow::Cow;

use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use crate::markdown::{CodePalette, Lang, detect_lang, highlight_line, wrap_spans_prefixed};
use crate::style;

pub(crate) fn render_diff(lines: &[String], width: usize) -> Vec<Line<'static>> {
    render_diff_lines(lines.iter().map(String::as_str), width)
}

#[cfg(test)]
pub(crate) fn render_unified(diff: &str, width: usize) -> Vec<Line<'static>> {
    render_diff_lines(diff.lines(), width)
}

fn render_diff_lines<'a>(lines: impl Iterator<Item = &'a str>, width: usize) -> Vec<Line<'static>> {
    let width = width.max(1);
    let mut out = Vec::new();
    let mut current_lang: Option<Lang> = None;
    let mut hunk_rem: Option<(usize, usize)> = None;

    for raw in lines {
        let line = raw.trim_end_matches('\r');
        let in_hunk = hunk_rem.is_some();

        if line.starts_with("diff --git") {
            hunk_rem = None;
            current_lang = lang_from_diff_git(line);
            emit_wrapped(
                &mut out,
                vec![Span::styled(expand_tabs(line).into_owned(), header_style())],
                width,
            );
            continue;
        }

        if is_explicit_file_header(line, in_hunk) {
            hunk_rem = None;
            if let Some(path) = line.get(4..)
                && !path.trim().starts_with("/dev/null")
            {
                current_lang = lang_from_header_path(path);
            }
            emit_wrapped(
                &mut out,
                vec![Span::styled(expand_tabs(line).into_owned(), header_style())],
                width,
            );
            continue;
        }

        if !in_hunk
            && (line.starts_with("new file")
                || line.starts_with("deleted file")
                || line.starts_with("rename from ")
                || line.starts_with("rename to ")
                || line.starts_with("copy from ")
                || line.starts_with("copy to "))
        {
            emit_wrapped(
                &mut out,
                vec![Span::styled(expand_tabs(line).into_owned(), header_style())],
                width,
            );
            continue;
        }

        if line.starts_with("@@") {
            hunk_rem = parse_hunk_counts(line).or(Some((usize::MAX, usize::MAX)));
            if hunk_rem == Some((0, 0)) {
                hunk_rem = None;
            }
            let spans = style_hunk_header(line);
            emit_wrapped(&mut out, spans, width);
            continue;
        }

        if !in_hunk
            && (line.starts_with("index ")
                || line.starts_with("old mode ")
                || line.starts_with("new mode ")
                || line.starts_with("similarity index ")
                || line.starts_with("dissimilarity index ")
                || line.starts_with("Binary files ")
                || line.starts_with("GIT binary patch")
                || line.starts_with("... diff truncated")
                || line.starts_with("Working tree clean")
                || line.starts_with("Not a git repository")
                || line.starts_with("git unavailable"))
        {
            emit_wrapped(
                &mut out,
                vec![Span::styled(expand_tabs(line).into_owned(), style::dim())],
                width,
            );
            continue;
        }

        if !in_hunk && (line.starts_with("?? ") || line.starts_with("Untracked")) {
            emit_wrapped(
                &mut out,
                vec![Span::styled(
                    expand_tabs(line).into_owned(),
                    style::warning(),
                )],
                width,
            );
            continue;
        }

        if line.starts_with("\\ No newline at end of file") {
            emit_wrapped(
                &mut out,
                vec![Span::styled(expand_tabs(line).into_owned(), style::dim())],
                width,
            );
            continue;
        }

        if let Some(code) = line.strip_prefix('+') {
            consume_hunk_line(&mut hunk_rem, true, false);
            let spans = style_prefixed_code("+", code, current_lang, add_palette());
            emit_wrapped(&mut out, spans, width);
            continue;
        }

        if let Some(code) = line.strip_prefix('-') {
            consume_hunk_line(&mut hunk_rem, false, true);
            let spans = style_prefixed_code("-", code, current_lang, del_palette());
            emit_wrapped(&mut out, spans, width);
            continue;
        }

        if let Some(code) = line.strip_prefix(' ') {
            if in_hunk {
                consume_hunk_line(&mut hunk_rem, true, true);
            }
            let spans = if in_hunk {
                style_prefixed_code(" ", code, current_lang, context_palette())
            } else {
                vec![Span::raw(expand_tabs(line).into_owned())]
            };
            emit_wrapped(&mut out, spans, width);
            continue;
        }

        emit_wrapped(
            &mut out,
            vec![Span::raw(expand_tabs(line).into_owned())],
            width,
        );
    }

    out
}

fn header_style() -> Style {
    style::accent().add_modifier(Modifier::BOLD)
}

fn add_palette() -> CodePalette {
    let base = style::success();
    CodePalette {
        normal: base,
        keyword: base.add_modifier(Modifier::BOLD),
        comment: base.add_modifier(Modifier::DIM),
        string: base,
        number: base,
        json_key: base.add_modifier(Modifier::BOLD),
    }
}

fn del_palette() -> CodePalette {
    let base = style::error();
    CodePalette {
        normal: base,
        keyword: base.add_modifier(Modifier::BOLD),
        comment: base.add_modifier(Modifier::DIM),
        string: base,
        number: base,
        json_key: base.add_modifier(Modifier::BOLD),
    }
}

fn context_palette() -> CodePalette {
    CodePalette {
        normal: Style::default(),
        keyword: style::accent(),
        comment: style::dim(),
        string: Style::default(),
        number: style::warning(),
        json_key: style::accent(),
    }
}

fn style_prefixed_code(
    prefix: &str,
    code: &str,
    lang: Option<Lang>,
    palette: CodePalette,
) -> Vec<Span<'static>> {
    let expanded = expand_tabs(code);
    let body = expanded.as_ref();
    let mut spans = vec![Span::styled(prefix.to_string(), palette.normal)];
    match lang {
        Some(lang) if !body.is_empty() => {
            let mut in_block_comment = false;
            spans.extend(highlight_line(body, lang, &mut in_block_comment, palette));
        }
        _ if !body.is_empty() => {
            spans.push(Span::styled(body.to_string(), palette.normal));
        }
        _ => {}
    }
    spans
}

fn style_hunk_header(line: &str) -> Vec<Span<'static>> {
    let expanded = expand_tabs(line);
    let text = expanded.as_ref();
    if let Some(end) = text[2..].find("@@") {
        let split = 2 + end + 2;
        let head = &text[..split];
        let tail = &text[split..];
        let mut spans = vec![Span::styled(head.to_string(), style::accent())];
        if !tail.is_empty() {
            spans.push(Span::styled(tail.to_string(), style::dim()));
        }
        spans
    } else {
        vec![Span::styled(text.to_string(), style::accent())]
    }
}

fn emit_wrapped(out: &mut Vec<Line<'static>>, spans: Vec<Span<'static>>, width: usize) {
    let cont = continuation_prefix(width);
    out.extend(wrap_spans_prefixed(spans, width, Vec::new(), cont));
}

fn continuation_prefix(width: usize) -> Vec<Span<'static>> {
    if width >= 3 {
        vec![Span::styled("↳ ", style::dim())]
    } else if width == 2 {
        vec![Span::styled("↳", style::dim())]
    } else {
        Vec::new()
    }
}

fn expand_tabs(s: &str) -> Cow<'_, str> {
    if !s.contains('\t') {
        return Cow::Borrowed(s);
    }
    Cow::Owned(s.replace('\t', "    "))
}

fn is_explicit_file_header(line: &str, in_hunk: bool) -> bool {
    if !in_hunk {
        return line == "---"
            || line == "+++"
            || line.starts_with("--- ")
            || line.starts_with("+++ ");
    }
    line.starts_with("--- a/")
        || line.starts_with("--- /dev/null")
        || line.starts_with("+++ b/")
        || line.starts_with("+++ /dev/null")
}

fn consume_hunk_line(hunk_rem: &mut Option<(usize, usize)>, adds: bool, dels: bool) {
    if let Some((old_rem, new_rem)) = hunk_rem {
        if dels && *old_rem != usize::MAX {
            *old_rem = old_rem.saturating_sub(1);
        }
        if adds && *new_rem != usize::MAX {
            *new_rem = new_rem.saturating_sub(1);
        }
        if *old_rem == 0 && *new_rem == 0 {
            *hunk_rem = None;
        }
    }
}

fn parse_hunk_counts(line: &str) -> Option<(usize, usize)> {
    let rest = line.strip_prefix("@@")?.trim_start();
    let end = rest.find("@@")?;
    let range_part = rest[..end].trim();
    let mut old_count = None;
    let mut new_count = None;
    for tok in range_part.split_whitespace() {
        if let Some(old) = tok.strip_prefix('-') {
            old_count = Some(parse_range_count(old)?);
        } else if let Some(new) = tok.strip_prefix('+') {
            new_count = Some(parse_range_count(new)?);
        }
    }
    Some((old_count?, new_count?))
}

fn parse_range_count(spec: &str) -> Option<usize> {
    match spec.split_once(',') {
        Some((start, count)) => {
            let _ = start.parse::<usize>().ok()?;
            count.parse::<usize>().ok()
        }
        None => {
            let _ = spec.parse::<usize>().ok()?;
            Some(1)
        }
    }
}

fn lang_from_diff_git(line: &str) -> Option<Lang> {
    let rest = line.strip_prefix("diff --git ")?.trim();
    let mut parts = split_git_paths(rest);
    let a = parts.next();
    let b = parts.next();
    b.and_then(lang_from_path_str)
        .or_else(|| a.and_then(lang_from_path_str))
}

fn split_git_paths(rest: &str) -> impl Iterator<Item = &str> {
    // Handle `a/foo b/foo` and quoted `"a/foo bar" "b/foo bar"`.
    let mut tokens = Vec::new();
    let mut i = 0usize;
    let bytes = rest.as_bytes();
    while i < bytes.len() {
        while i < bytes.len() && bytes[i] == b' ' {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        if bytes[i] == b'"' {
            let start = i + 1;
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    break;
                }
                i += 1;
            }
            tokens.push(&rest[start..i]);
            if i < bytes.len() {
                i += 1;
            }
        } else {
            let start = i;
            while i < bytes.len() && bytes[i] != b' ' {
                i += 1;
            }
            tokens.push(&rest[start..i]);
        }
    }
    tokens.into_iter()
}

fn lang_from_header_path(raw: &str) -> Option<Lang> {
    let path = raw.split('\t').next().unwrap_or(raw).trim();
    let path = path
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(path);
    if path == "/dev/null" {
        return None;
    }
    lang_from_path_str(path)
}

fn lang_from_path_str(path: &str) -> Option<Lang> {
    let trimmed = path.trim();
    let file = trimmed.rsplit('/').next().unwrap_or(trimmed);
    let (_, ext) = file.rsplit_once('.')?;
    detect_lang(ext)
}

#[cfg(test)]
mod tests {
    use super::*;
    use unicode_width::UnicodeWidthStr;

    fn flat(line: &Line<'_>) -> String {
        line.spans.iter().map(|s| s.content.as_ref()).collect()
    }

    #[test]
    fn styles_headers_hunks_additions_deletions_and_context() {
        let diff = "\
diff --git a/src/app.rs b/src/app.rs
new file mode 100644
--- a/src/app.rs
+++ b/src/app.rs
@@ -1,3 +1,3 @@ fn demo()
 context_call();
-let old = 1;
+let new = 2;";

        let lines = render_unified(diff, 80);
        let text: Vec<String> = lines.iter().map(flat).collect();
        assert_eq!(text.len(), 8);

        let bold_accent = style::accent().add_modifier(Modifier::BOLD);
        assert_eq!(lines[0].spans[0].style, bold_accent);
        assert_eq!(lines[1].spans[0].style, bold_accent);
        assert_eq!(lines[2].spans[0].style, bold_accent);
        assert_eq!(lines[3].spans[0].style, bold_accent);

        assert_eq!(lines[4].spans[0].content, "@@ -1,3 +1,3 @@");
        assert_eq!(lines[4].spans[0].style, style::accent());
        assert_eq!(lines[4].spans[1].style, style::dim());

        assert_eq!(lines[5].spans[0].style, Style::default());

        assert_eq!(lines[6].spans[0].style, style::error());
        assert!(
            lines[6]
                .spans
                .iter()
                .any(|s| s.content == "let"
                    && s.style == style::error().add_modifier(Modifier::BOLD))
        );

        assert_eq!(lines[7].spans[0].style, style::success());
        assert!(lines[7].spans.iter().any(
            |s| s.content == "let" && s.style == style::success().add_modifier(Modifier::BOLD)
        ));
    }

    #[test]
    fn wraps_long_lines_with_dim_marker_and_preserves_diff_color() {
        let input = vec![
            "+++ b/main.py".to_string(),
            "@@ -1,1 +1,2 @@".to_string(),
            "+def very_long_function_name(): return True".to_string(),
            "-old_removed_value = False".to_string(),
        ];
        let lines = render_diff(&input, 20);
        assert!(
            lines
                .iter()
                .all(|l| UnicodeWidthStr::width(flat(l).as_str()) <= 20)
        );

        let add_cont = lines
            .iter()
            .find(|l| flat(l).starts_with("↳ ") && flat(l).contains("return"))
            .expect("addition continuation line");
        assert_eq!(add_cont.spans[0].content, "↳ ");
        assert_eq!(add_cont.spans[0].style, style::dim());
        assert!(
            add_cont.spans[1..]
                .iter()
                .any(|s| s.content.contains("return")
                    && s.style == style::success().add_modifier(Modifier::BOLD))
        );

        let del_cont = lines
            .iter()
            .find(|l| flat(l).starts_with("↳ ") && flat(l).contains("False"))
            .expect("deletion continuation line");
        assert_eq!(del_cont.spans[0].style, style::dim());
        assert!(
            del_cont.spans[1..]
                .iter()
                .any(|s| s.style.fg == style::error().fg)
        );
    }

    #[test]
    fn handles_deleted_sql_comment_inside_hunk_as_deletion() {
        let diff = "\
--- a/query.rs
+++ b/query.rs
@@ -1,1 +1,0 @@
--- deleted line";
        let lines = render_unified(diff, 80);
        assert_eq!(lines[3].spans[0].style, style::error());
    }

    #[test]
    fn handles_untracked_and_deleted_file_headers_and_zero_width() {
        let lines = render_diff(
            &[
                "deleted file mode 100644".to_string(),
                "--- a/old.ts".to_string(),
                "+++ /dev/null".to_string(),
                "@@ -1,1 +0,0 @@".to_string(),
                "-const gone = 1;".to_string(),
                "Untracked files:".to_string(),
                "?? extra.txt".to_string(),
            ],
            80,
        );
        assert_eq!(
            lines[0].spans[0].style,
            style::accent().add_modifier(Modifier::BOLD)
        );
        assert!(lines[4].spans.iter().any(
            |s| s.content == "const" && s.style == style::error().add_modifier(Modifier::BOLD)
        ));
        assert_eq!(lines[5].spans[0].style, style::warning());
        assert_eq!(lines[6].spans[0].style, style::warning());

        let narrow = render_unified("+abc", 0);
        assert_eq!(narrow.len(), 4);
    }

    #[test]
    fn switching_to_non_code_deleted_file_resets_language_and_expands_tabs() {
        let diff = "\
--- a/one.rs
+++ b/one.rs
@@ -1 +1 @@
-\tlet x = 1;
+\tlet x = 2;
--- a/notes.md
+++ /dev/null
@@ -1 +0,0 @@
-fn not rust";
        let lines = render_unified(diff, 80);
        assert_eq!(flat(&lines[3]), "-    let x = 1;");
        assert!(
            lines[3]
                .spans
                .iter()
                .any(|s| s.content == "let"
                    && s.style == style::error().add_modifier(Modifier::BOLD))
        );
        assert!(
            !lines[8].spans.iter().any(
                |s| s.content == "fn" && s.style == style::error().add_modifier(Modifier::BOLD)
            )
        );
    }
}
