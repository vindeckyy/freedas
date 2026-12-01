//! Typed transcript cells and their terminal rendering.

use ratatui::text::{Line, Span};

use crate::composer::wrap;
use crate::markdown;
use crate::style;

pub(crate) enum Cell {
    User(String),
    Assistant(String),
    Tool(Tool),
    Exec(Exec),
    Error(String),
    Notice(String),
    Reasoning(String),
}

pub(crate) struct Tool {
    pub name: String,
    /// `None` while the tool runs, `Some(ok)` once the result event arrives.
    pub ok: Option<bool>,
    pub output: String,
    pub diff: Option<String>,
    pub kind: Option<String>,
    pub files: Vec<String>,
}

impl Tool {
    pub(crate) fn running(name: String) -> Self {
        Self {
            name,
            ok: None,
            output: String::new(),
            diff: None,
            kind: None,
            files: Vec::new(),
        }
    }
}

pub(crate) struct Exec {
    pub id: u64,
    pub command: String,
    pub output: String,
    pub exit_code: Option<i32>,
    pub cancelled: bool,
    pub finished: bool,
}

impl Exec {
    pub(crate) fn running(id: u64, command: String) -> Self {
        Self {
            id,
            command,
            output: String::new(),
            exit_code: None,
            cancelled: false,
            finished: false,
        }
    }
}

impl Cell {
    pub(crate) fn lines(&self, width: usize) -> Vec<Line<'static>> {
        match self {
            Cell::User(text) => user_lines(text, width),
            Cell::Assistant(text) => markdown::render(text, width),
            Cell::Tool(tool) => tool_lines(tool, width),
            Cell::Exec(exec) => exec_lines(exec, width),
            Cell::Error(text) => styled_wrap(text, width, style::error()),
            Cell::Notice(text) => styled_wrap(text, width, style::dim()),
            Cell::Reasoning(text) => styled_wrap(
                text,
                width,
                style::dim().add_modifier(ratatui::style::Modifier::ITALIC),
            ),
        }
    }

    /// Plain text for `/copy` and `/export`.
    pub(crate) fn plain(&self) -> String {
        match self {
            Cell::User(text) => format!("> {text}"),
            Cell::Assistant(text) => text.clone(),
            Cell::Tool(tool) => {
                let edits = summarize_file_edits(tool);
                let mut out = if edits.len() == 1 {
                    let (file, adds, dels) = &edits[0];
                    format!("{} Edited {file} (+{adds} -{dels})", tool_icon(tool.ok))
                } else if edits.len() > 1 {
                    let total_a: usize = edits.iter().map(|(_, a, _)| *a).sum();
                    let total_r: usize = edits.iter().map(|(_, _, r)| *r).sum();
                    let mut head = format!(
                        "{} Edited {} files (+{total_a} -{total_r})",
                        tool_icon(tool.ok),
                        edits.len()
                    );
                    for (file, adds, dels) in &edits {
                        head.push_str(&format!("\n  Edited {file} (+{adds} -{dels})"));
                    }
                    head
                } else {
                    format!("{} {}", tool_icon(tool.ok), tool.name)
                };
                if edits.is_empty() && !tool.output.is_empty() {
                    out.push('\n');
                    out.push_str(&tool.output);
                }
                if let Some(diff) = &tool.diff {
                    out.push('\n');
                    out.push_str(diff);
                }
                out
            }
            Cell::Exec(exec) => {
                let mut out = exec_header_plain(exec);
                if !exec.output.is_empty() {
                    out.push('\n');
                    out.push_str(exec.output.trim_end_matches('\n'));
                }
                out
            }
            Cell::Error(text) | Cell::Notice(text) | Cell::Reasoning(text) => text.clone(),
        }
    }
}

fn tool_icon(ok: Option<bool>) -> &'static str {
    match ok {
        None => "⏺",
        Some(true) => "✔",
        Some(false) => "✖",
    }
}

fn user_lines(text: &str, width: usize) -> Vec<Line<'static>> {
    let body = width.saturating_sub(2).max(1);
    let mut out = Vec::new();
    for (i, row) in wrap(text, body).into_iter().enumerate() {
        let marker = if i == 0 { "› " } else { "  " };
        out.push(Line::from(vec![
            Span::styled(
                marker.to_string(),
                style::accent().add_modifier(ratatui::style::Modifier::BOLD),
            ),
            Span::styled(row, style::bold()),
        ]));
    }
    out.push(Line::raw(""));
    out
}

fn styled_wrap(text: &str, width: usize, style: ratatui::style::Style) -> Vec<Line<'static>> {
    wrap(text, width)
        .into_iter()
        .map(|row| Line::styled(row, style))
        .collect()
}

const TOOL_OUTPUT_LINES: usize = 6;
const EXEC_OUTPUT_LINES: usize = 12;
const DIFF_LINES: usize = 20;
const EDITED_FILES_LIMIT: usize = 6;

fn diff_header_path(line: &str, prefix: &str) -> Option<String> {
    let rest = line.get(4..)?;
    let path = freedas_git::parse_diff_header_path(rest, prefix);
    (!path.is_empty() && path != "/dev/null").then_some(path)
}

fn summarize_file_edits(tool: &Tool) -> Vec<(String, usize, usize)> {
    if tool.ok != Some(true) {
        return Vec::new();
    }
    let is_edit_tool = matches!(tool.name.as_str(), "edit" | "patch" | "apply_patch")
        || (tool.name == "bash" && tool.kind.as_deref() == Some("file_change"));
    if !is_edit_tool {
        return Vec::new();
    }

    let mut stats: Vec<(String, usize, usize)> = Vec::new();
    let mut has_diff_headers = false;
    let mut current: Option<String> = None;
    let mut pending_old: Option<String> = None;
    let mut in_hunk = false;

    let bump = |stats: &mut Vec<(String, usize, usize)>, file: &str, add: usize, del: usize| {
        if let Some(entry) = stats.iter_mut().find(|(f, _, _)| f == file) {
            entry.1 += add;
            entry.2 += del;
        } else {
            stats.push((file.to_string(), add, del));
        }
    };

    if let Some(diff) = &tool.diff {
        let mut lines = diff.lines().peekable();
        while let Some(raw) = lines.next() {
            let line = raw.trim_end_matches('\r');
            if let Some(rest) = line.strip_prefix("diff --git ") {
                has_diff_headers = true;
                in_hunk = false;
                pending_old = None;
                current = freedas_git::parse_diff_git_b_path(rest);
                if let Some(f) = current.as_deref() {
                    bump(&mut stats, f, 0, 0);
                }
                continue;
            }
            let next_is_plus_header = lines
                .peek()
                .is_some_and(|n| n.trim_end_matches('\r').starts_with("+++ "));
            let is_file_old_header = (!in_hunk && line.starts_with("--- "))
                || (next_is_plus_header
                    && (line.starts_with("--- a/")
                        || line.starts_with("--- \"a/")
                        || line == "--- /dev/null"));
            if is_file_old_header {
                has_diff_headers = true;
                in_hunk = false;
                pending_old = diff_header_path(line, "a/");
                continue;
            }
            if !in_hunk && line.starts_with("+++ ") {
                has_diff_headers = true;
                let next = diff_header_path(line, "b/").or_else(|| pending_old.take());
                current = next;
                if let Some(f) = current.as_deref() {
                    bump(&mut stats, f, 0, 0);
                }
                continue;
            }
            if line.starts_with("@@") {
                in_hunk = true;
                continue;
            }
            if in_hunk {
                let target = current
                    .as_deref()
                    .or_else(|| tool.files.first().map(String::as_str));
                if line.starts_with('+')
                    && !line.starts_with("+++ ")
                    && let Some(f) = target
                {
                    bump(&mut stats, f, 1, 0);
                } else if line.starts_with('-')
                    && !line.starts_with("--- ")
                    && let Some(f) = target
                {
                    bump(&mut stats, f, 0, 1);
                }
            }
        }
    }

    if tool.files.is_empty() && !has_diff_headers {
        return Vec::new();
    }

    let mut out = Vec::new();
    for file in &tool.files {
        if let Some((_, a, r)) = stats.iter().find(|(f, _, _)| f == file) {
            out.push((file.clone(), *a, *r));
        } else {
            out.push((file.clone(), 0, 0));
        }
    }
    for (file, a, r) in stats {
        if !out.iter().any(|(f, _, _)| f == &file) {
            out.push((file, a, r));
        }
    }
    out
}

fn push_diff_preview(out: &mut Vec<Line<'static>>, diff: &str, width: usize) {
    out.push(Line::styled("╭─ diff", style::dim()));
    let lines: Vec<&str> = diff.lines().collect();
    let body_width = width.saturating_sub(2).max(1);
    let preview_raw: Vec<String> = lines
        .iter()
        .take(DIFF_LINES)
        .map(|l| (*l).to_string())
        .collect();
    let rendered = crate::diff_render::render_diff(&preview_raw, body_width);
    for line in rendered {
        let mut spans = Vec::with_capacity(line.spans.len() + 1);
        spans.push(Span::styled("│ ", style::dim()));
        spans.extend(line.spans);
        out.push(Line::from(spans));
    }
    if lines.len() > DIFF_LINES {
        out.push(Line::styled(
            format!("│ … +{} lines", lines.len() - DIFF_LINES),
            style::dim(),
        ));
    }
    out.push(Line::styled("╰─", style::dim()));
}

fn tool_lines(tool: &Tool, width: usize) -> Vec<Line<'static>> {
    let width = width.max(1);
    let status_style = match tool.ok {
        None => style::accent(),
        Some(true) => style::success(),
        Some(false) => style::error(),
    };

    let edits = summarize_file_edits(tool);
    if !edits.is_empty() {
        let mut out = Vec::new();
        if edits.len() == 1 {
            let (file, adds, dels) = &edits[0];
            out.push(Line::from(vec![
                Span::styled(format!("{} ", tool_icon(tool.ok)), status_style),
                Span::styled(format!("Edited {file} "), style::bold()),
                Span::styled(format!("(+{adds}"), style::success()),
                Span::raw(" "),
                Span::styled(format!("-{dels})"), style::error()),
            ]));
        } else {
            let total_a: usize = edits.iter().map(|(_, a, _)| *a).sum();
            let total_r: usize = edits.iter().map(|(_, _, r)| *r).sum();
            out.push(Line::from(vec![
                Span::styled(format!("{} ", tool_icon(tool.ok)), status_style),
                Span::styled(format!("Edited {} files ", edits.len()), style::bold()),
                Span::styled(format!("(+{total_a}"), style::success()),
                Span::raw(" "),
                Span::styled(format!("-{total_r})"), style::error()),
            ]));
            for (file, adds, dels) in edits.iter().take(EDITED_FILES_LIMIT) {
                out.push(Line::from(vec![
                    Span::styled("  Edited ", style::dim()),
                    Span::styled(file.clone(), style::bold()),
                    Span::styled(format!(" (+{adds}"), style::success()),
                    Span::raw(" "),
                    Span::styled(format!("-{dels})"), style::error()),
                ]));
            }
            if edits.len() > EDITED_FILES_LIMIT {
                out.push(Line::styled(
                    format!("  … +{} more files", edits.len() - EDITED_FILES_LIMIT),
                    style::dim(),
                ));
            }
        }
        if let Some(diff) = &tool.diff {
            push_diff_preview(&mut out, diff, width);
        }
        return out;
    }

    let mut out = vec![Line::from(vec![
        Span::styled(format!("{} ", tool_icon(tool.ok)), status_style),
        Span::styled(tool.name.clone(), style::bold()),
    ])];
    let body: Vec<&str> = tool.output.lines().collect();
    for line in body.iter().take(TOOL_OUTPUT_LINES) {
        out.extend(styled_wrap(line, width, ratatui::style::Style::default()));
    }
    if body.len() > TOOL_OUTPUT_LINES {
        out.push(Line::styled(
            format!("… +{} lines", body.len() - TOOL_OUTPUT_LINES),
            style::dim(),
        ));
    }
    if let Some(diff) = &tool.diff {
        push_diff_preview(&mut out, diff, width);
    }
    out
}

fn exec_header_plain(exec: &Exec) -> String {
    if !exec.finished {
        format!("⏺ ! {}", exec.command)
    } else if exec.cancelled {
        format!("✖ ! {} [cancelled]", exec.command)
    } else if let Some(code) = exec.exit_code {
        let icon = if code == 0 { "✔" } else { "✖" };
        format!("{icon} ! {} [exit {code}]", exec.command)
    } else {
        format!("✖ ! {} [failed]", exec.command)
    }
}

fn exec_lines(exec: &Exec, width: usize) -> Vec<Line<'static>> {
    let width = width.max(1);
    let (icon, icon_style, badge, badge_style) = if !exec.finished {
        ("⏺ ", style::accent(), String::new(), style::dim())
    } else if exec.cancelled {
        (
            "✖ ",
            style::error(),
            " [cancelled]".to_string(),
            style::warning().add_modifier(ratatui::style::Modifier::BOLD),
        )
    } else if let Some(code) = exec.exit_code {
        if code == 0 {
            (
                "✔ ",
                style::success(),
                format!(" [exit {code}]"),
                style::dim(),
            )
        } else {
            (
                "✖ ",
                style::error(),
                format!(" [exit {code}]"),
                style::error(),
            )
        }
    } else {
        (
            "✖ ",
            style::error(),
            " [failed]".to_string(),
            style::error(),
        )
    };

    let mut header_spans = vec![
        Span::styled(icon, icon_style),
        Span::styled(format!("! {}", exec.command), style::bold()),
    ];
    if !badge.is_empty() {
        header_spans.push(Span::styled(badge, badge_style));
    }
    let mut out = vec![Line::from(header_spans)];

    let raw = exec.output.trim_end_matches('\n');
    if !raw.is_empty() {
        let body: Vec<&str> = raw.lines().collect();
        if !exec.finished && body.len() > EXEC_OUTPUT_LINES {
            let hidden = body.len() - EXEC_OUTPUT_LINES;
            out.push(Line::styled(
                format!("… +{hidden} earlier lines"),
                style::dim(),
            ));
            for line in &body[hidden..] {
                out.extend(styled_wrap(line, width, ratatui::style::Style::default()));
            }
        } else {
            for line in body.iter().take(EXEC_OUTPUT_LINES) {
                out.extend(styled_wrap(line, width, ratatui::style::Style::default()));
            }
            if body.len() > EXEC_OUTPUT_LINES {
                out.push(Line::styled(
                    format!("… +{} lines", body.len() - EXEC_OUTPUT_LINES),
                    style::dim(),
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(line: &Line<'_>) -> String {
        line.spans.iter().map(|s| s.content.as_ref()).collect()
    }

    #[test]
    fn tool_states_use_their_glyph() {
        let cell = |ok| {
            Cell::Tool(Tool {
                name: "edit".into(),
                ok,
                output: String::new(),
                diff: None,
                kind: None,
                files: Vec::new(),
            })
        };
        assert_eq!(flat(&cell(None).lines(40)[0]), "⏺ edit");
        assert_eq!(flat(&cell(Some(true)).lines(40)[0]), "✔ edit");
        assert_eq!(flat(&cell(Some(false)).lines(40)[0]), "✖ edit");
    }

    #[test]
    fn tool_output_wraps_instead_of_clipping() {
        let cell = Cell::Tool(Tool {
            name: "read".into(),
            ok: Some(true),
            output: "abcdefgh".into(),
            diff: Some("+0123456789".into()),
            kind: None,
            files: Vec::new(),
        });
        let rows: Vec<String> = cell.lines(4).iter().map(flat).collect();
        assert_eq!(rows[0], "✔ read");
        assert!(rows.contains(&"abcd".to_string()), "{rows:?}");
        assert!(rows.contains(&"efgh".to_string()), "{rows:?}");
        // The diff body is prefixed with `│ ` and continuation lines wrap with `↳`.
        assert!(rows.iter().any(|r| r == "│ +0"), "{rows:?}");
        assert!(rows.iter().any(|r| r == "│ ↳1"), "{rows:?}");
        assert!(rows.iter().all(|r| r != "│ +0123456789"));
    }

    #[test]
    fn tool_output_is_capped_at_six_lines() {
        let tool = Tool {
            name: "bash".into(),
            ok: Some(true),
            output: (1..=9)
                .map(|i| i.to_string())
                .collect::<Vec<_>>()
                .join("\n"),
            diff: None,
            kind: None,
            files: Vec::new(),
        };
        let text: Vec<String> = Cell::Tool(tool).lines(40).iter().map(flat).collect();
        assert_eq!(text.len(), 1 + 6 + 1);
        assert_eq!(text[7], "… +3 lines");
    }

    #[test]
    fn diff_is_previewed_with_a_border_and_cap() {
        let diff: String = (1..=25)
            .map(|i| {
                if i % 3 == 0 {
                    format!("+line {i}")
                } else {
                    format!("-line {i}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let cell = Cell::Tool(Tool {
            name: "edit".into(),
            ok: Some(true),
            output: "edited path".into(),
            diff: Some(diff),
            kind: None,
            files: Vec::new(),
        });
        let text: Vec<String> = cell.lines(60).iter().map(flat).collect();
        assert_eq!(text[0], "✔ edit");
        assert_eq!(text[1], "edited path");
        assert_eq!(text[2], "╭─ diff");
        assert_eq!(text[3], "│ -line 1");
        assert_eq!(text[23], "│ … +5 lines");
        assert_eq!(text[24], "╰─");
    }

    #[test]
    fn edit_patch_and_apply_patch_render_edited_summary_cards() {
        let single = Cell::Tool(Tool {
            name: "edit".into(),
            ok: Some(true),
            output: "edited src/main.rs".into(),
            diff: Some(
                "--- a/src/main.rs\n+++ b/src/main.rs\n@@ -1,2 +1,3 @@\n fn main() {}\n-old();\n+new();\n+extra();".into(),
            ),
            kind: Some("file_change".into()),
            files: vec!["src/main.rs".into()],
        });
        let rows: Vec<String> = single.lines(80).iter().map(flat).collect();
        assert_eq!(rows[0], "✔ Edited src/main.rs (+2 -1)");
        assert_eq!(rows[1], "╭─ diff");

        let multi = Cell::Tool(Tool {
            name: "apply_patch".into(),
            ok: Some(true),
            output: "patch applied".into(),
            diff: Some(
                "--- a/a.rs\n+++ b/a.rs\n@@ -1 +1 @@\n-old\n+new\n--- a/b.rs\n+++ b/b.rs\n@@ -0,0 +1,2 @@\n+one\n+two".into(),
            ),
            kind: Some("file_change".into()),
            files: vec!["a.rs".into(), "b.rs".into()],
        });
        let multi_rows: Vec<String> = multi.lines(80).iter().map(flat).collect();
        assert_eq!(multi_rows[0], "✔ Edited 2 files (+3 -1)");
        assert_eq!(multi_rows[1], "  Edited a.rs (+1 -1)");
        assert_eq!(multi_rows[2], "  Edited b.rs (+2 -0)");
        assert!(multi.plain().contains("Edited 2 files (+3 -1)"));

        let quoted = Cell::Tool(Tool {
            name: "patch".into(),
            ok: Some(true),
            output: String::new(),
            diff: Some(concat!(
                "diff --git \"a/dir with spaces/file \\\"one\\\".txt\" \"b/dir with spaces/file \\\"one\\\".txt\"\n",
                "--- \"a/dir with spaces/file \\\"one\\\".txt\"\n",
                "+++ \"b/dir with spaces/file \\\"one\\\".txt\"\n",
                "@@ -1 +1 @@\n-old\n+new\n",
                "diff --git a/foo b/bar.txt b/foo b/bar.txt\n",
                "--- a/foo b/bar.txt\n",
                "+++ b/foo b/bar.txt\n",
                "@@ -1 +1,2 @@\n keep\n+added\n",
                "diff --git \"a/caf\\303\\251.md\" \"b/caf\\303\\251.md\"\n",
                "--- /dev/null\n",
                "+++ \"b/caf\\303\\251.md\"\n",
                "@@ -0,0 +1 @@\n+hi\n",
            ).into()),
            kind: Some("file_change".into()),
            files: Vec::new(),
        });
        let quoted_rows: Vec<String> = quoted.lines(80).iter().map(flat).collect();
        assert_eq!(quoted_rows[0], "✔ Edited 3 files (+3 -1)");
        assert_eq!(
            quoted_rows[1],
            "  Edited dir with spaces/file \"one\".txt (+1 -1)"
        );
        assert_eq!(quoted_rows[2], "  Edited foo b/bar.txt (+1 -0)");
        assert_eq!(quoted_rows[3], "  Edited café.md (+1 -0)");
    }

    #[test]
    fn exec_cell_renders_streaming_exit_code_and_cancelled_states() {
        let mut exec = Exec::running(1, "echo hi".into());
        exec.output = "hi\n".into();
        let live: Vec<String> = Cell::Exec(exec).lines(60).iter().map(flat).collect();
        assert_eq!(live, vec!["⏺ ! echo hi", "hi"]);

        let done_ok = Cell::Exec(Exec {
            id: 2,
            command: "cargo test".into(),
            output: "ok".into(),
            exit_code: Some(0),
            cancelled: false,
            finished: true,
        });
        assert_eq!(flat(&done_ok.lines(60)[0]), "✔ ! cargo test [exit 0]");

        let cancelled = Cell::Exec(Exec {
            id: 3,
            command: "sleep 10".into(),
            output: "partial".into(),
            exit_code: None,
            cancelled: true,
            finished: true,
        });
        let cancel_rows: Vec<String> = cancelled.lines(60).iter().map(flat).collect();
        assert_eq!(cancel_rows[0], "✖ ! sleep 10 [cancelled]");
        assert_eq!(cancel_rows[1], "partial");
        assert!(cancelled.plain().contains("[cancelled]"));
    }

    #[test]
    fn user_cell_has_a_marker_and_a_trailing_blank() {
        let lines = Cell::User("hi there".into()).lines(40);
        let text: Vec<String> = lines.iter().map(flat).collect();
        assert_eq!(text, vec!["› hi there", ""]);
        assert!(
            lines[0].spans[1]
                .style
                .add_modifier
                .contains(ratatui::style::Modifier::BOLD)
        );
    }

    #[test]
    fn user_cell_wraps_under_the_marker() {
        let text: Vec<String> = Cell::User("abcdef".into())
            .lines(5)
            .iter()
            .map(flat)
            .collect();
        assert_eq!(text, vec!["› abc", "  def", ""]);
    }

    #[test]
    fn plain_text_keeps_what_copy_expects() {
        assert_eq!(Cell::User("hi".into()).plain(), "> hi");
        assert_eq!(Cell::Notice("note".into()).plain(), "note");
        assert_eq!(Cell::Reasoning("think".into()).plain(), "think");
    }
}
