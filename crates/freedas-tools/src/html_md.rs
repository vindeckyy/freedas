//! Minimal pure-Rust HTML-to-Markdown converter used by `webfetch` and `websearch`.

use std::borrow::Cow;

/// Convert an HTML document or fragment into clean, LLM-friendly Markdown.
pub fn parse_html(html: &str) -> String {
    let mut conv = Converter::new();
    conv.run(html);
    conv.finish()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ListKind {
    Unordered,
    Ordered(usize),
}

struct ListState {
    kind: ListKind,
    marker_width: usize,
    item_open: bool,
    item_block_depth: usize,
}

#[derive(Clone, PartialEq, Eq)]
enum InlineKind {
    Strong,
    Em,
    Code,
    Link { href: String },
}

struct InlineFrame {
    kind: InlineKind,
    block_depth: usize,
    emit_markers: bool,
    buf: String,
    leading_space: bool,
    pending_space: bool,
}

struct TableState {
    emitted_sep: bool,
}

struct CellState {
    is_th: bool,
    inline_base: usize,
    buf: String,
    pending_space: bool,
}

struct HeadingState {
    level: u8,
    inline_base: usize,
    buf: String,
    pending_space: bool,
}

struct Converter {
    out: String,
    pending_breaks: u8,
    pending_space: bool,
    at_line_start: bool,
    after_list_marker: bool,
    pending_list_marker: Option<(usize, String)>,
    blockquote_depth: usize,
    last_line_bq_depth: usize,
    list_stack: Vec<ListState>,
    heading: Option<HeadingState>,
    in_pre: bool,
    pre_lang: Option<String>,
    pre_buf: String,
    pre_code_depth: usize,
    in_row: bool,
    in_cell: Option<CellState>,
    row_cells: Vec<(bool, String)>,
    table_stack: Vec<TableState>,
    lone_table_sep: bool,
    inline_stack: Vec<InlineFrame>,
    block_depth: usize,
}

impl Converter {
    fn new() -> Self {
        Self {
            out: String::new(),
            pending_breaks: 0,
            pending_space: false,
            at_line_start: true,
            after_list_marker: false,
            pending_list_marker: None,
            blockquote_depth: 0,
            last_line_bq_depth: 0,
            list_stack: Vec::new(),
            heading: None,
            in_pre: false,
            pre_lang: None,
            pre_buf: String::new(),
            pre_code_depth: 0,
            in_row: false,
            in_cell: None,
            row_cells: Vec::new(),
            table_stack: Vec::new(),
            lone_table_sep: false,
            inline_stack: Vec::new(),
            block_depth: 0,
        }
    }

    fn run(&mut self, html: &str) {
        let bytes = html.as_bytes();
        let mut i = 0;

        while i < bytes.len() {
            let Some(rel_lt) = bytes[i..].iter().position(|&b| b == b'<') else {
                self.push_text(&html[i..]);
                break;
            };
            if rel_lt > 0 {
                self.push_text(&html[i..i + rel_lt]);
                i += rel_lt;
            }

            if bytes[i..].starts_with(b"<!--") {
                i = skip_comment(html, i);
                continue;
            }
            if bytes[i..].starts_with(b"<![CDATA[") {
                if let Some(end) = html[i + 9..].find("]]>") {
                    self.push_raw_text(&html[i + 9..i + 9 + end]);
                    i = i + 9 + end + 3;
                } else {
                    self.push_raw_text(&html[i + 9..]);
                    break;
                }
                continue;
            }
            if bytes[i..].starts_with(b"<!") || bytes[i..].starts_with(b"<?") {
                i = skip_declaration(bytes, i);
                continue;
            }
            if bytes[i..].starts_with(b"</") {
                if bytes.get(i + 2).is_some_and(u8::is_ascii_alphabetic) {
                    if let Some((raw_name, next_i)) = parse_end_tag(html, i) {
                        let mut name_buf = [0u8; 32];
                        let name = ascii_lower_cow(raw_name, &mut name_buf);
                        self.handle_end_tag(&name);
                        i = next_i;
                    } else {
                        break;
                    }
                    continue;
                }
                self.push_text("<");
                i += 1;
                continue;
            }
            if bytes.get(i + 1).is_some_and(u8::is_ascii_alphabetic) {
                if let Some((tag, next_i)) = parse_start_tag(html, i, true) {
                    i = next_i;
                    let mut name_buf = [0u8; 32];
                    let name = ascii_lower_cow(tag.name, &mut name_buf);
                    if is_rawtext_skip_tag(&name) {
                        i = skip_rawtext_tag(html, i, &name);
                        continue;
                    }
                    if is_nested_skip_tag(&name) {
                        if !tag.self_closing {
                            i = skip_nested_tag(html, i, &name);
                        }
                        continue;
                    }
                    self.handle_start_tag(&name, tag);
                } else {
                    break;
                }
                continue;
            }

            self.push_text("<");
            i += 1;
        }
    }

    fn finish(mut self) -> String {
        if self.in_pre {
            self.finish_pre();
        }
        self.flush_inline_from(0);
        self.finish_heading();
        if self.in_cell.is_some() {
            self.finish_cell();
        }
        if self.in_row {
            self.finish_row();
        }
        self.pending_list_marker = None;
        self.out.trim().to_string()
    }

    fn inside_link(&self) -> bool {
        self.inline_stack
            .iter()
            .any(|f| matches!(f.kind, InlineKind::Link { .. }))
    }

    fn handle_start_tag(&mut self, name: &str, tag: StartTag<'_>) {
        if self.in_pre {
            match name {
                "br" => self.pre_buf.push('\n'),
                "code" => {
                    if self.pre_lang.is_none() {
                        self.pre_lang = extract_code_lang(&tag.attrs);
                    }
                    if !tag.self_closing {
                        self.pre_code_depth += 1;
                    }
                }
                _ => {}
            }
            return;
        }

        if is_void_tag(name) {
            match name {
                "br" => self.handle_br(),
                "hr" => self.handle_hr(),
                "img" => self.handle_img(&tag.attrs),
                _ => {}
            }
            return;
        }

        match name {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                let level = name.as_bytes()[1] - b'0';
                if self.inside_link() || self.in_cell.is_some() {
                    self.inline_space_sep();
                    return;
                }
                self.flush_inline_at_block();
                self.finish_heading();
                self.request_break(2);
                self.block_depth += 1;
                self.heading = Some(HeadingState {
                    level,
                    inline_base: self.inline_stack.len(),
                    buf: String::new(),
                    pending_space: false,
                });
            }
            "p" | "div" | "section" | "article" | "header" | "footer" | "main" | "nav"
            | "aside" | "figure" | "figcaption" | "address" | "title" | "dl" | "dt" | "dd" => {
                if self.inside_link() || self.in_cell.is_some() || self.heading.is_some() {
                    self.inline_space_sep();
                    return;
                }
                self.flush_inline_at_block();
                self.finish_heading();
                if self.pending_list_marker.is_none() && !self.after_list_marker {
                    self.request_break(2);
                }
                self.block_depth += 1;
            }
            "blockquote" => {
                if self.inside_link() || self.in_cell.is_some() {
                    self.inline_space_sep();
                    return;
                }
                self.flush_inline_at_block();
                self.finish_heading();
                self.request_break(2);
                self.block_depth += 1;
                self.blockquote_depth = self.blockquote_depth.saturating_add(1).min(16);
            }
            "pre" => {
                if self.inside_link() || self.in_cell.is_some() {
                    self.inline_space_sep();
                    return;
                }
                self.flush_inline_at_block();
                self.finish_heading();
                if !self.after_list_marker {
                    self.request_break(2);
                }
                self.block_depth += 1;
                self.in_pre = true;
                self.pre_lang = extract_code_lang(&tag.attrs);
                self.pre_buf.clear();
                self.pre_code_depth = 0;
            }
            "ul" | "ol" => {
                if self.inside_link() || self.in_cell.is_some() {
                    self.inline_space_sep();
                    return;
                }
                self.flush_inline_at_block();
                self.finish_heading();
                if self.list_stack.is_empty() {
                    self.request_break(2);
                } else {
                    self.request_break(1);
                }
                self.block_depth += 1;
                let kind = if name == "ul" {
                    ListKind::Unordered
                } else {
                    let start = tag
                        .attr("start")
                        .and_then(|v| v.trim().parse::<usize>().ok())
                        .unwrap_or(1);
                    ListKind::Ordered(start)
                };
                self.list_stack.push(ListState {
                    kind,
                    marker_width: 0,
                    item_open: false,
                    item_block_depth: 0,
                });
            }
            "li" => {
                if self.inside_link() || self.in_cell.is_some() {
                    self.inline_space_sep();
                    return;
                }
                self.flush_inline_at_block();
                self.finish_heading();
                if self.list_stack.is_empty() {
                    self.request_break(2);
                    self.list_stack.push(ListState {
                        kind: ListKind::Unordered,
                        marker_width: 0,
                        item_open: false,
                        item_block_depth: 0,
                    });
                }
                let prev_open = self.list_stack.last().is_some_and(|l| l.item_open);
                if prev_open {
                    self.close_current_li();
                }
                let indent: usize = self
                    .list_stack
                    .iter()
                    .take(self.list_stack.len().saturating_sub(1))
                    .map(|l| l.marker_width)
                    .sum();
                self.block_depth += 1;
                let li_depth = self.block_depth;
                let marker = {
                    let top = self.list_stack.last_mut().expect("non-empty list_stack");
                    top.item_open = true;
                    top.item_block_depth = li_depth;
                    let m = match top.kind {
                        ListKind::Unordered => "- ".to_string(),
                        ListKind::Ordered(n) => {
                            let s = format!("{n}. ");
                            top.kind = ListKind::Ordered(n + 1);
                            s
                        }
                    };
                    top.marker_width = m.len();
                    m
                };
                self.request_break(1);
                self.pending_list_marker = Some((indent, marker));
            }
            "table" => {
                if self.inside_link() {
                    self.inline_space_sep();
                    return;
                }
                self.flush_inline_at_block();
                self.finish_heading();
                if self.table_stack.is_empty() {
                    self.request_break(2);
                    self.lone_table_sep = false;
                }
                self.block_depth += 1;
                self.table_stack.push(TableState { emitted_sep: false });
            }
            "tr" => {
                if self.inside_link() || self.table_stack.len() > 1 {
                    self.inline_space_sep();
                    return;
                }
                self.flush_inline_at_block();
                self.finish_heading();
                if self.in_cell.is_some() {
                    self.finish_cell();
                }
                if self.in_row {
                    self.finish_row();
                }
                self.block_depth += 1;
                self.in_row = true;
                self.row_cells.clear();
            }
            "td" | "th" => {
                if self.inside_link() || self.table_stack.len() > 1 {
                    self.inline_space_sep();
                    return;
                }
                self.flush_inline_at_block();
                self.finish_heading();
                if self.in_cell.is_some() {
                    self.finish_cell();
                }
                if !self.in_row {
                    self.in_row = true;
                    self.row_cells.clear();
                }
                self.block_depth += 1;
                self.in_cell = Some(CellState {
                    is_th: name == "th",
                    inline_base: self.inline_stack.len(),
                    buf: String::new(),
                    pending_space: false,
                });
            }
            "strong" | "b" if !tag.self_closing => self.push_inline(InlineKind::Strong),
            "em" | "i" if !tag.self_closing => self.push_inline(InlineKind::Em),
            "code" if !tag.self_closing => self.push_inline(InlineKind::Code),
            "a" if !tag.self_closing => {
                let href = tag
                    .attr("href")
                    .map(|v| normalize_href(v).into_owned())
                    .filter(|h| !h.is_empty())
                    .unwrap_or_default();
                if self.inside_link() {
                    self.close_inline_kind(|k| matches!(k, InlineKind::Link { .. }));
                }
                self.push_inline(InlineKind::Link { href });
            }
            _ => {}
        }
    }

    fn handle_end_tag(&mut self, name: &str) {
        if self.in_pre {
            if name == "pre" {
                self.finish_pre();
                self.block_depth = self.block_depth.saturating_sub(1);
            } else if name == "code" {
                self.pre_code_depth = self.pre_code_depth.saturating_sub(1);
            }
            return;
        }

        match name {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                if self.inside_link() || self.in_cell.is_some() {
                    self.inline_space_sep();
                    return;
                }
                self.finish_heading();
                self.block_depth = self.block_depth.saturating_sub(1);
                self.request_break(2);
            }
            "p" | "div" | "section" | "article" | "header" | "footer" | "main" | "nav"
            | "aside" | "figure" | "figcaption" | "address" | "title" | "dl" | "dt" | "dd" => {
                if self.inside_link() || self.in_cell.is_some() || self.heading.is_some() {
                    self.inline_space_sep();
                    return;
                }
                self.flush_inline_at_depth(self.block_depth);
                self.block_depth = self.block_depth.saturating_sub(1);
                self.request_break(2);
            }
            "blockquote" => {
                if self.inside_link() || self.in_cell.is_some() {
                    self.inline_space_sep();
                    return;
                }
                self.flush_inline_at_depth(self.block_depth);
                self.block_depth = self.block_depth.saturating_sub(1);
                self.blockquote_depth = self.blockquote_depth.saturating_sub(1);
                self.request_break(2);
            }
            "ul" | "ol" => {
                if self.inside_link() || self.in_cell.is_some() {
                    self.inline_space_sep();
                    return;
                }
                self.flush_inline_at_depth(self.block_depth);
                if self.list_stack.last().is_some_and(|l| l.item_open) {
                    self.close_current_li();
                }
                self.list_stack.pop();
                self.block_depth = self.block_depth.saturating_sub(1);
                if self.list_stack.is_empty() {
                    self.request_break(2);
                } else {
                    self.request_break(1);
                }
            }
            "li" => {
                if self.inside_link() || self.in_cell.is_some() {
                    self.inline_space_sep();
                    return;
                }
                self.close_current_li();
            }
            "table" => {
                if self.inside_link() || self.table_stack.len() > 1 {
                    self.table_stack.pop();
                    if !self.inside_link() && self.in_cell.is_none() {
                        self.block_depth = self.block_depth.saturating_sub(1);
                    }
                    self.inline_space_sep();
                    return;
                }
                if self.in_cell.is_some() {
                    self.finish_cell();
                }
                if self.in_row {
                    self.finish_row();
                }
                self.table_stack.pop();
                self.lone_table_sep = false;
                self.block_depth = self.block_depth.saturating_sub(1);
                self.request_break(2);
            }
            "tr" => {
                if self.inside_link() || self.table_stack.len() > 1 {
                    self.inline_space_sep();
                    return;
                }
                if self.in_cell.is_some() {
                    self.finish_cell();
                }
                if self.in_row {
                    self.finish_row();
                }
                self.block_depth = self.block_depth.saturating_sub(1);
            }
            "td" | "th" => {
                if self.inside_link() || self.table_stack.len() > 1 {
                    self.inline_space_sep();
                    return;
                }
                if self.in_cell.is_some() {
                    self.finish_cell();
                }
                self.block_depth = self.block_depth.saturating_sub(1);
            }
            "strong" | "b" => self.close_inline_kind(|k| matches!(k, InlineKind::Strong)),
            "em" | "i" => self.close_inline_kind(|k| matches!(k, InlineKind::Em)),
            "code" => self.close_inline_kind(|k| matches!(k, InlineKind::Code)),
            "a" => self.close_inline_kind(|k| matches!(k, InlineKind::Link { .. })),
            _ => {}
        }
    }

    fn close_current_li(&mut self) {
        let li_depth = self
            .list_stack
            .last()
            .map(|l| l.item_block_depth)
            .unwrap_or(self.block_depth);
        self.flush_inline_at_depth(li_depth);
        self.pending_list_marker = None;
        self.after_list_marker = false;
        if let Some(top) = self.list_stack.last_mut() {
            top.item_open = false;
            top.item_block_depth = 0;
        }
        self.block_depth = li_depth.saturating_sub(1);
        self.request_break(1);
    }

    fn handle_br(&mut self) {
        if let Some(frame) = self.inline_stack.last_mut() {
            if !frame.buf.is_empty() {
                frame.pending_space = true;
            }
            return;
        }
        if let Some(cell) = self.in_cell.as_mut() {
            if !cell.buf.is_empty() {
                cell.pending_space = true;
            }
            return;
        }
        if let Some(heading) = self.heading.as_mut() {
            if !heading.buf.is_empty() {
                heading.pending_space = true;
            }
            return;
        }
        if self.pending_breaks < 2
            && !self.at_line_start
            && !self.after_list_marker
            && self.pending_list_marker.is_none()
        {
            self.pending_breaks += 1;
            self.pending_space = false;
        }
    }

    fn handle_hr(&mut self) {
        if self.inside_link() || self.in_cell.is_some() {
            self.inline_space_sep();
            return;
        }
        self.flush_inline_at_block();
        self.finish_heading();
        self.request_break(2);
        self.flush_breaks_and_prefix();
        self.out.push_str("---");
        self.at_line_start = false;
        self.after_list_marker = false;
        self.last_line_bq_depth = self.blockquote_depth;
        self.request_break(2);
    }

    fn handle_img(&mut self, attrs: &[(&'static str, String)]) {
        let alt = attrs
            .iter()
            .find(|(k, _)| *k == "alt")
            .map(|(_, v)| collapse_inline_whitespace(v))
            .unwrap_or_default();
        if alt.is_empty() {
            return;
        }
        let src = attrs
            .iter()
            .find(|(k, _)| *k == "src")
            .map(|(_, v)| normalize_href(v))
            .unwrap_or(Cow::Borrowed(""));
        let md = if !src.is_empty() && !freedas_core::starts_with_ascii_ci(&src, "data:") {
            format!("![{alt}]({src})")
        } else {
            alt
        };
        self.push_collapsed_piece(&md);
    }

    fn inline_space_sep(&mut self) {
        if let Some(frame) = self.inline_stack.last_mut() {
            if !frame.buf.is_empty() {
                frame.pending_space = true;
            }
        } else if let Some(cell) = self.in_cell.as_mut() {
            if !cell.buf.is_empty() {
                cell.pending_space = true;
            }
        } else if let Some(heading) = self.heading.as_mut()
            && !heading.buf.is_empty()
        {
            heading.pending_space = true;
        }
    }

    fn push_inline(&mut self, kind: InlineKind) {
        if self.inline_stack.len() >= 64 {
            return;
        }
        let in_code = self
            .inline_stack
            .iter()
            .any(|f| matches!(f.kind, InlineKind::Code));
        let emit_markers = match &kind {
            InlineKind::Strong => {
                !in_code
                    && !self
                        .inline_stack
                        .iter()
                        .any(|f| matches!(f.kind, InlineKind::Strong))
            }
            InlineKind::Em => {
                !in_code
                    && !self
                        .inline_stack
                        .iter()
                        .any(|f| matches!(f.kind, InlineKind::Em))
            }
            InlineKind::Code => !in_code,
            InlineKind::Link { .. } => true,
        };
        self.inline_stack.push(InlineFrame {
            kind,
            block_depth: self.block_depth,
            emit_markers,
            buf: String::new(),
            leading_space: false,
            pending_space: false,
        });
    }

    fn close_inline_kind<F>(&mut self, pred: F)
    where
        F: Fn(&InlineKind) -> bool,
    {
        if let Some(pos) = self.inline_stack.iter().rposition(|f| pred(&f.kind)) {
            self.flush_inline_from(pos);
        }
    }

    fn flush_inline_at_block(&mut self) {
        if let Some(pos) = self
            .inline_stack
            .iter()
            .position(|f| !matches!(f.kind, InlineKind::Link { .. }))
        {
            self.flush_inline_from(pos);
        }
    }

    fn flush_inline_at_depth(&mut self, depth: usize) {
        if let Some(pos) = self
            .inline_stack
            .iter()
            .position(|f| f.block_depth >= depth)
        {
            self.flush_inline_from(pos);
        }
    }

    fn flush_inline_from(&mut self, pos: usize) {
        while self.inline_stack.len() > pos {
            if let Some(frame) = self.inline_stack.pop() {
                self.emit_inline_frame(frame);
            }
        }
    }

    fn emit_inline_frame(&mut self, frame: InlineFrame) {
        let trimmed = frame.buf.trim();
        if trimmed.is_empty() {
            if frame.leading_space || frame.pending_space {
                self.push_space();
            }
            return;
        }
        let formatted = if !frame.emit_markers {
            trimmed.to_string()
        } else {
            match &frame.kind {
                InlineKind::Strong => format!("**{trimmed}**"),
                InlineKind::Em => format!("*{trimmed}*"),
                InlineKind::Code => format_inline_code(trimmed),
                InlineKind::Link { href } => {
                    if href.is_empty() {
                        trimmed.to_string()
                    } else if href.contains(' ')
                        || has_unbalanced_parens(href)
                        || href.contains('<')
                        || href.contains('>')
                    {
                        let safe = href.replace(['<', '>'], "");
                        format!("[{trimmed}](<{safe}>)")
                    } else {
                        format!("[{trimmed}]({href})")
                    }
                }
            }
        };

        if frame.leading_space {
            self.push_space();
        }
        self.push_collapsed_piece(&formatted);
        if frame.pending_space {
            self.push_space();
        }
    }

    fn finish_heading(&mut self) {
        let Some(heading) = self.heading.take() else {
            return;
        };
        if self.inline_stack.len() > heading.inline_base {
            // Put heading back temporarily while closing frames into it.
            let inline_base = heading.inline_base;
            self.heading = Some(heading);
            self.flush_inline_from(inline_base);
            let Some(heading) = self.heading.take() else {
                return;
            };
            self.emit_heading(heading);
            return;
        }
        self.emit_heading(heading);
    }

    fn emit_heading(&mut self, heading: HeadingState) {
        let text = heading.buf.trim();
        if text.is_empty() {
            return;
        }
        self.flush_breaks_and_prefix();
        for _ in 0..heading.level {
            self.out.push('#');
        }
        self.out.push(' ');
        self.out.push_str(text);
        self.at_line_start = false;
        self.after_list_marker = false;
        self.last_line_bq_depth = self.blockquote_depth;
    }

    fn finish_pre(&mut self) {
        self.in_pre = false;
        let lang = self.pre_lang.take().unwrap_or_default();
        let raw = self.pre_buf.replace("\r\n", "\n");
        self.pre_buf.clear();
        self.pre_code_depth = 0;

        let trimmed = raw
            .strip_prefix('\n')
            .unwrap_or(&raw)
            .trim_end_matches('\n');
        if trimmed.trim().is_empty() {
            return;
        }

        let max_ticks = max_backtick_run(trimmed);
        let fence = "`".repeat(max_ticks.max(2) + 1);

        self.flush_breaks_and_prefix();
        if self.after_list_marker {
            self.out.push('\n');
            self.at_line_start = true;
            self.after_list_marker = false;
            self.emit_line_prefix(false);
        }
        self.out.push_str(&fence);
        self.out.push_str(&lang);
        for line in trimmed.split('\n') {
            self.out.push('\n');
            self.at_line_start = true;
            self.emit_line_prefix(false);
            self.out.push_str(line);
            self.at_line_start = false;
        }
        self.out.push('\n');
        self.at_line_start = true;
        self.emit_line_prefix(false);
        self.out.push_str(&fence);
        self.at_line_start = false;
        self.last_line_bq_depth = self.blockquote_depth;
        self.request_break(2);
    }

    fn finish_cell(&mut self) {
        let Some(cell) = self.in_cell.take() else {
            return;
        };
        let cell = if self.inline_stack.len() > cell.inline_base {
            let inline_base = cell.inline_base;
            self.in_cell = Some(cell);
            self.flush_inline_from(inline_base);
            let Some(cell) = self.in_cell.take() else {
                return;
            };
            cell
        } else {
            cell
        };
        let cleaned = cell
            .buf
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .replace('|', "\\|");
        self.row_cells.push((cell.is_th, cleaned));
    }

    fn finish_row(&mut self) {
        self.in_row = false;
        if self.row_cells.is_empty() {
            return;
        }
        let all_empty = self.row_cells.iter().all(|(_, s)| s.is_empty());
        if all_empty {
            self.row_cells.clear();
            return;
        }

        let has_th = self.row_cells.iter().any(|(is_th, _)| *is_th);
        let cols = self.row_cells.len();

        self.request_break(1);
        self.flush_breaks_and_prefix();
        self.out.push('|');
        for (_, text) in self.row_cells.drain(..) {
            self.out.push(' ');
            if !text.is_empty() {
                self.out.push_str(&text);
                self.out.push(' ');
            }
            self.out.push('|');
        }
        self.at_line_start = false;
        self.after_list_marker = false;
        self.last_line_bq_depth = self.blockquote_depth;

        let already_sep = self
            .table_stack
            .last()
            .map(|t| t.emitted_sep)
            .unwrap_or(self.lone_table_sep);
        if has_th && !already_sep {
            self.out.push('\n');
            self.at_line_start = true;
            self.emit_line_prefix(false);
            self.out.push('|');
            for _ in 0..cols {
                self.out.push_str(" --- |");
            }
            self.at_line_start = false;
            self.last_line_bq_depth = self.blockquote_depth;
            if let Some(t) = self.table_stack.last_mut() {
                t.emitted_sep = true;
            } else {
                self.lone_table_sep = true;
            }
        }
        self.request_break(1);
    }

    fn push_raw_text(&mut self, text: &str) {
        if self.in_pre {
            self.pre_buf.push_str(text);
        } else {
            self.push_collapsed_str(text);
        }
    }

    fn push_text(&mut self, text: &str) {
        if self.in_pre {
            let decoded = decode_entities(text, true);
            self.pre_buf.push_str(&decoded);
            return;
        }
        let decoded = decode_entities(text, true);
        self.push_collapsed_str(&decoded);
    }

    fn push_collapsed_str(&mut self, s: &str) {
        let mut iter = s.char_indices().peekable();
        while let Some((start, ch)) = iter.next() {
            if is_html_space(ch) {
                while iter.peek().is_some_and(|&(_, c)| is_html_space(c)) {
                    iter.next();
                }
                self.push_space();
            } else {
                let mut end = start + ch.len_utf8();
                while let Some(&(next_idx, next_ch)) = iter.peek() {
                    if is_html_space(next_ch) {
                        break;
                    }
                    end = next_idx + next_ch.len_utf8();
                    iter.next();
                }
                self.push_collapsed_piece(&s[start..end]);
            }
        }
    }

    fn push_space(&mut self) {
        if let Some(frame) = self.inline_stack.last_mut() {
            if frame.buf.is_empty() {
                frame.leading_space = true;
            } else {
                frame.pending_space = true;
            }
            return;
        }
        if let Some(cell) = self.in_cell.as_mut() {
            if !cell.buf.is_empty() {
                cell.pending_space = true;
            }
            return;
        }
        if let Some(heading) = self.heading.as_mut() {
            if !heading.buf.is_empty() {
                heading.pending_space = true;
            }
            return;
        }
        if !self.at_line_start
            && self.pending_breaks == 0
            && !self.after_list_marker
            && self.pending_list_marker.is_none()
        {
            self.pending_space = true;
        }
    }

    fn push_collapsed_piece(&mut self, piece: &str) {
        if piece.is_empty() {
            return;
        }
        if let Some(frame) = self.inline_stack.last_mut() {
            if frame.pending_space {
                frame.buf.push(' ');
                frame.pending_space = false;
            }
            frame.buf.push_str(piece);
            return;
        }
        if let Some(cell) = self.in_cell.as_mut() {
            if cell.pending_space {
                cell.buf.push(' ');
                cell.pending_space = false;
            }
            cell.buf.push_str(piece);
            return;
        }
        if let Some(heading) = self.heading.as_mut() {
            if heading.pending_space {
                heading.buf.push(' ');
                heading.pending_space = false;
            }
            heading.buf.push_str(piece);
            return;
        }
        self.flush_breaks_and_prefix();
        if self.pending_space {
            self.out.push(' ');
            self.pending_space = false;
        }
        self.out.push_str(piece);
        self.at_line_start = false;
        self.after_list_marker = false;
        self.last_line_bq_depth = self.blockquote_depth;
    }

    fn request_break(&mut self, count: u8) {
        if !self.out.is_empty() && count > self.pending_breaks {
            self.pending_breaks = count;
        }
        self.pending_space = false;
    }

    fn flush_breaks_and_prefix(&mut self) {
        if self.out.is_empty() {
            self.pending_breaks = 0;
        } else if self.pending_breaks > 0 {
            let breaks = self.pending_breaks;
            self.pending_breaks = 0;
            self.out.push('\n');
            if breaks >= 2 {
                let blank_bq = self.last_line_bq_depth.min(self.blockquote_depth);
                if blank_bq > 0 {
                    for idx in 0..blank_bq {
                        if idx > 0 {
                            self.out.push(' ');
                        }
                        self.out.push('>');
                    }
                }
                self.out.push('\n');
            }
            self.at_line_start = true;
            self.after_list_marker = false;
        }

        self.emit_line_prefix(true);
    }

    fn emit_line_prefix(&mut self, consume_list_marker: bool) {
        if !self.at_line_start {
            return;
        }
        for _ in 0..self.blockquote_depth {
            self.out.push_str("> ");
        }
        if consume_list_marker && let Some((indent, marker)) = self.pending_list_marker.take() {
            for _ in 0..indent {
                self.out.push(' ');
            }
            self.out.push_str(&marker);
            self.after_list_marker = true;
            self.at_line_start = false;
            return;
        }
        let cont_indent: usize = self
            .list_stack
            .iter()
            .filter(|l| l.item_open)
            .map(|l| l.marker_width)
            .sum();
        for _ in 0..cont_indent {
            self.out.push(' ');
        }
        if self.blockquote_depth > 0 || cont_indent > 0 {
            self.at_line_start = false;
        }
    }
}

struct StartTag<'a> {
    name: &'a str,
    attrs: Vec<(&'static str, String)>,
    self_closing: bool,
}

impl<'a> StartTag<'a> {
    fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| v.as_str())
    }
}

fn is_html_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0c' | '\u{00a0}')
}

fn is_void_tag(name: &str) -> bool {
    matches!(
        name,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

fn is_rawtext_skip_tag(name: &str) -> bool {
    matches!(name, "script" | "style")
}

fn is_nested_skip_tag(name: &str) -> bool {
    matches!(name, "noscript" | "template" | "svg")
}

fn skip_comment(html: &str, start: usize) -> usize {
    let bytes = html.as_bytes();
    if bytes.get(start + 4) == Some(&b'>') {
        return start + 5;
    }
    if html[start + 4..].starts_with("->") {
        return start + 6;
    }
    if let Some(end) = html[start + 4..].find("-->") {
        start + 4 + end + 3
    } else {
        html.len()
    }
}

fn skip_declaration(bytes: &[u8], start: usize) -> usize {
    let mut i = start + 2;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None if b == b'"' || b == b'\'' => quote = Some(b),
            None if b == b'>' => return i + 1,
            None => {}
        }
        i += 1;
    }
    bytes.len()
}

fn ascii_lower_cow<'a>(raw: &'a str, scratch: &'a mut [u8; 32]) -> Cow<'a, str> {
    if let Some(first_upper) = raw.bytes().position(|b| b.is_ascii_uppercase()) {
        if raw.len() <= scratch.len() && raw.is_ascii() {
            scratch[..first_upper].copy_from_slice(&raw.as_bytes()[..first_upper]);
            for (dst, &src) in scratch[first_upper..raw.len()]
                .iter_mut()
                .zip(&raw.as_bytes()[first_upper..])
            {
                *dst = src.to_ascii_lowercase();
            }
            let s = std::str::from_utf8(&scratch[..raw.len()]).expect("ascii");
            Cow::Borrowed(s)
        } else {
            Cow::Owned(raw.to_ascii_lowercase())
        }
    } else {
        Cow::Borrowed(raw)
    }
}

fn kept_tag_attr(tag_raw: &str, raw_attr: &str) -> Option<&'static str> {
    if tag_raw.eq_ignore_ascii_case("a") && raw_attr.eq_ignore_ascii_case("href") {
        Some("href")
    } else if tag_raw.eq_ignore_ascii_case("img") {
        if raw_attr.eq_ignore_ascii_case("alt") {
            Some("alt")
        } else if raw_attr.eq_ignore_ascii_case("src") {
            Some("src")
        } else {
            None
        }
    } else if tag_raw.eq_ignore_ascii_case("ol") && raw_attr.eq_ignore_ascii_case("start") {
        Some("start")
    } else if (tag_raw.eq_ignore_ascii_case("pre") || tag_raw.eq_ignore_ascii_case("code"))
        && raw_attr.eq_ignore_ascii_case("class")
    {
        Some("class")
    } else {
        None
    }
}

fn parse_end_tag(html: &str, start: usize) -> Option<(&str, usize)> {
    let bytes = html.as_bytes();
    let mut i = start + 2;
    let name_start = i;
    while i < bytes.len() && is_tag_name_byte(bytes[i]) {
        i += 1;
    }
    let name = &html[name_start..i];
    while i < bytes.len() {
        if bytes[i] == b'>' {
            return Some((name, i + 1));
        }
        i += 1;
    }
    None
}

fn parse_start_tag(html: &str, start: usize, parse_attrs: bool) -> Option<(StartTag<'_>, usize)> {
    let bytes = html.as_bytes();
    let mut i = start + 1;
    let name_start = i;
    while i < bytes.len() && is_tag_name_byte(bytes[i]) {
        i += 1;
    }
    let name = &html[name_start..i];
    let mut attrs = Vec::new();
    let mut self_closing = false;

    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            return None;
        }
        if bytes[i] == b'>' {
            return Some((
                StartTag {
                    name,
                    attrs,
                    self_closing,
                },
                i + 1,
            ));
        }
        if bytes[i] == b'/' {
            if bytes.get(i + 1) == Some(&b'>') {
                self_closing = true;
                return Some((
                    StartTag {
                        name,
                        attrs,
                        self_closing,
                    },
                    i + 2,
                ));
            }
            self_closing = false;
            i += 1;
            continue;
        }
        self_closing = false;

        let attr_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && !matches!(bytes[i], b'=' | b'>' | b'/')
        {
            i += 1;
        }
        let kept_attr = parse_attrs
            .then(|| kept_tag_attr(name, &html[attr_start..i]))
            .flatten();

        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i < bytes.len() && bytes[i] == b'=' {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i >= bytes.len() {
                return None;
            }
            if matches!(bytes[i], b'"' | b'\'') {
                let q = bytes[i];
                i += 1;
                let val_start = i;
                while i < bytes.len() && bytes[i] != q {
                    i += 1;
                }
                if i >= bytes.len() {
                    return None;
                }
                if let Some(attr_name) = kept_attr {
                    attrs.push((
                        attr_name,
                        decode_entities(&html[val_start..i], true).into_owned(),
                    ));
                }
                i += 1;
            } else {
                let val_start = i;
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                    i += 1;
                }
                if let Some(attr_name) = kept_attr {
                    attrs.push((
                        attr_name,
                        decode_entities(&html[val_start..i], true).into_owned(),
                    ));
                }
            }
        } else if let Some(attr_name) = kept_attr {
            attrs.push((attr_name, String::new()));
        }
    }
    None
}

fn is_tag_name_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b':')
}

fn skip_rawtext_tag(html: &str, mut i: usize, tag_name: &str) -> usize {
    let bytes = html.as_bytes();
    let tag_bytes = tag_name.as_bytes();
    while i < bytes.len() {
        let Some(rel) = bytes[i..].iter().position(|&b| b == b'<') else {
            return html.len();
        };
        i += rel;
        if bytes.get(i + 1) == Some(&b'/') {
            let name_start = i + 2;
            let name_end = name_start + tag_bytes.len();
            if name_end <= bytes.len()
                && bytes[name_start..name_end].eq_ignore_ascii_case(tag_bytes)
                && bytes
                    .get(name_end)
                    .is_some_and(|&b| b.is_ascii_whitespace() || b == b'>' || b == b'/')
            {
                let mut end = name_end;
                while end < bytes.len() && bytes[end] != b'>' {
                    end += 1;
                }
                return if end < bytes.len() {
                    end + 1
                } else {
                    html.len()
                };
            }
        }
        i += 1;
    }
    html.len()
}

fn skip_nested_tag(html: &str, mut i: usize, target: &str) -> usize {
    let bytes = html.as_bytes();
    let mut depth = 1usize;
    while i < bytes.len() {
        let Some(rel) = bytes[i..].iter().position(|&b| b == b'<') else {
            return html.len();
        };
        i += rel;
        if bytes[i..].starts_with(b"<!--") {
            i = skip_comment(html, i);
            continue;
        }
        if bytes[i..].starts_with(b"<![CDATA[") {
            if let Some(end) = html[i + 9..].find("]]>") {
                i = i + 9 + end + 3;
                continue;
            }
            return html.len();
        }
        if bytes[i..].starts_with(b"</") && bytes.get(i + 2).is_some_and(u8::is_ascii_alphabetic) {
            if let Some((name, next_i)) = parse_end_tag(html, i) {
                i = next_i;
                if name.eq_ignore_ascii_case(target) {
                    depth -= 1;
                    if depth == 0 {
                        return i;
                    }
                }
                continue;
            }
            return html.len();
        }
        if bytes.get(i + 1).is_some_and(u8::is_ascii_alphabetic) {
            if let Some((tag, next_i)) = parse_start_tag(html, i, false) {
                i = next_i;
                let mut name_buf = [0u8; 32];
                let name = ascii_lower_cow(tag.name, &mut name_buf);
                if is_rawtext_skip_tag(&name) {
                    i = skip_rawtext_tag(html, i, &name);
                } else if name == target && !tag.self_closing {
                    depth += 1;
                }
                continue;
            }
            return html.len();
        }
        i += 1;
    }
    html.len()
}

fn extract_code_lang(attrs: &[(&'static str, String)]) -> Option<String> {
    let class = attrs
        .iter()
        .find(|(k, _)| *k == "class")
        .map(|(_, v)| v.as_str())?;
    for token in class.split_whitespace() {
        let Some(raw) = token
            .strip_prefix("language-")
            .or_else(|| token.strip_prefix("lang-"))
        else {
            continue;
        };
        let clean: String = raw
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '+'))
            .collect();
        if !clean.is_empty() {
            return Some(clean);
        }
    }
    None
}

fn normalize_href(raw: &str) -> Cow<'_, str> {
    let trimmed = raw.trim();
    if !trimmed.bytes().any(|b| matches!(b, b'\r' | b'\n' | b'\t')) {
        return Cow::Borrowed(trimmed);
    }
    let cleaned: String = trimmed
        .chars()
        .filter(|&c| !matches!(c, '\r' | '\n' | '\t'))
        .collect();
    Cow::Owned(cleaned.trim().to_string())
}

fn has_unbalanced_parens(s: &str) -> bool {
    let mut depth = 0i32;
    for ch in s.chars() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth < 0 {
                    return true;
                }
            }
            _ => {}
        }
    }
    depth != 0
}

fn collapse_inline_whitespace(s: &str) -> String {
    let mut out = String::new();
    let mut pending_space = false;
    for ch in s.chars() {
        if is_html_space(ch) {
            if !out.is_empty() {
                pending_space = true;
            }
        } else {
            if pending_space {
                out.push(' ');
                pending_space = false;
            }
            out.push(ch);
        }
    }
    out
}

fn max_backtick_run(s: &str) -> usize {
    let mut best = 0;
    let mut cur = 0;
    for b in s.bytes() {
        if b == b'`' {
            cur += 1;
            if cur > best {
                best = cur;
            }
        } else {
            cur = 0;
        }
    }
    best
}

fn format_inline_code(code: &str) -> String {
    let ticks = "`".repeat(max_backtick_run(code) + 1);
    if code.starts_with('`') || code.ends_with('`') {
        format!("{ticks} {code} {ticks}")
    } else {
        format!("{ticks}{code}{ticks}")
    }
}

fn decode_entities(s: &str, nbsp_as_space: bool) -> Cow<'_, str> {
    if !s.contains('&') {
        return Cow::Borrowed(s);
    }
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < bytes.len() {
        let Some(rel) = bytes[i..].iter().position(|&b| b == b'&') else {
            out.push_str(&s[i..]);
            break;
        };
        out.push_str(&s[i..i + rel]);
        i += rel;

        let search_end = (i + 32).min(bytes.len());
        let semi = bytes[i + 1..search_end]
            .iter()
            .position(|&b| b == b';')
            .map(|p| i + 1 + p);

        if let Some(j) = semi {
            let ent = &s[i + 1..j];
            if let Some(decoded) = decode_entity_token(ent, nbsp_as_space) {
                out.push_str(&decoded);
                i = j + 1;
                continue;
            }
        }
        out.push('&');
        i += 1;
    }
    Cow::Owned(out)
}

fn decode_entity_token(ent: &str, nbsp_as_space: bool) -> Option<Cow<'static, str>> {
    if let Some(rest) = ent.strip_prefix('#') {
        let code = if let Some(hex) = rest.strip_prefix(['x', 'X']) {
            if hex.is_empty() || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
            u32::from_str_radix(hex, 16).ok()?
        } else {
            if rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            rest.parse::<u32>().ok()?
        };
        if code == 0 {
            return Some(Cow::Borrowed("\u{FFFD}"));
        }
        if code == 0xA0 && nbsp_as_space {
            return Some(Cow::Borrowed(" "));
        }
        let ch = char::from_u32(code)?;
        return Some(Cow::Owned(ch.to_string()));
    }

    let mapped = match ent {
        "amp" | "AMP" => "&",
        "lt" | "LT" => "<",
        "gt" | "GT" => ">",
        "quot" | "QUOT" => "\"",
        "apos" => "'",
        "nbsp" => {
            if nbsp_as_space {
                " "
            } else {
                "\u{00A0}"
            }
        }
        "ndash" => "-",
        "mdash" => "--",
        "hellip" => "...",
        "lsquo" | "rsquo" | "sbquo" => "'",
        "ldquo" | "rdquo" | "bdquo" => "\"",
        "bull" => "*",
        "copy" => "\u{00A9}",
        "reg" => "\u{00AE}",
        "trade" => "\u{2122}",
        "rarr" => "->",
        "larr" => "<-",
        "times" => "\u{00D7}",
        "middot" => "\u{00B7}",
        _ => return None,
    };
    Some(Cow::Borrowed(mapped))
}

#[cfg(test)]
mod tests {
    use super::parse_html;

    #[test]
    fn headings_and_blocks() {
        let html = "<div><h1>Main Title</h1>\n<p>First   paragraph\n  with lines.</p>\n\
                    <h2>Sub <em>Heading</em></h2>\n<section><article>Second block</article></section>\n\
                    <h6>Tiny</h6></div>";
        assert_eq!(
            parse_html(html),
            "# Main Title\n\nFirst paragraph with lines.\n\n## Sub *Heading*\n\nSecond block\n\n###### Tiny"
        );
    }

    #[test]
    fn br_and_hr_and_zero_em_dashes() {
        let html = "<p>Line one<br>Line two<br/><br/>Line three</p><hr><p>After rule</p>";
        let md = parse_html(html);
        assert_eq!(md, "Line one\nLine two\n\nLine three\n\n---\n\nAfter rule");
        assert!(!md.contains('\u{2014}'));
    }

    #[test]
    fn links_and_inline_formatting() {
        let html = "<p>Read <a href=\"https://example.com/a?x=1&amp;y=2\"><strong>bold </strong>docs</a> \
                    and <i>italics</i> or <b>strong</b>.</p>";
        assert_eq!(
            parse_html(html),
            "Read [**bold** docs](https://example.com/a?x=1&y=2) and *italics* or **strong**."
        );

        let empty_href =
            "<p>Plain <a>anchor</a> and <a href=\"\">empty</a> and <a href=\"/x\"></a>.</p>";
        assert_eq!(parse_html(empty_href), "Plain anchor and empty and .");

        let card = "<a href=\"/post\"><h3>Card Title</h3><p>Card summary</p></a>";
        assert_eq!(parse_html(card), "[Card Title Card summary](/post)");

        let spaced = "<p>See<a href=\"/a\">  here </a>for info</p>";
        assert_eq!(parse_html(spaced), "See [here](/a) for info");
    }

    #[test]
    fn code_inline_and_fenced_blocks() {
        let inline = "<p>Run <code>cargo test</code> or <code>`nested`</code>.</p>";
        assert_eq!(parse_html(inline), "Run `cargo test` or `` `nested` ``.");

        let fenced = "<pre><code class=\"language-rust\">\nfn main() {\n    println!(\"&lt;ok&gt;\");\n}\n</code></pre>";
        assert_eq!(
            parse_html(fenced),
            "```rust\nfn main() {\n    println!(\"<ok>\");\n}\n```"
        );

        let fence_with_ticks = "<pre><code>```\nhello\n```</code></pre>";
        assert_eq!(parse_html(fence_with_ticks), "````\n```\nhello\n```\n````");
    }

    #[test]
    fn lists_ordered_unordered_and_nested() {
        let html = "<ul>\
                      <li>Alpha</li>\
                      <li>Beta\
                        <ol start=\"3\">\
                          <li>Third</li>\
                          <li>Fourth</li>\
                        </ol>\
                      </li>\
                      <li><p>Para 1</p><p>Para 2</p></li>\
                    </ul>";
        assert_eq!(
            parse_html(html),
            "- Alpha\n- Beta\n  3. Third\n  4. Fourth\n- Para 1\n\n  Para 2"
        );
    }

    #[test]
    fn blockquotes_and_nested_blockquotes() {
        let html = "<blockquote><p>First line.</p><p>Second line.</p></blockquote>";
        assert_eq!(parse_html(html), "> First line.\n>\n> Second line.");

        let nested = "<blockquote><p>Outer</p><blockquote><p>Inner</p></blockquote></blockquote>";
        assert_eq!(parse_html(nested), "> Outer\n>\n> > Inner");
    }

    #[test]
    fn tables_with_and_without_headers() {
        let html = "<table><thead><tr><th>Name</th><th>Role</th></tr></thead>\
                    <tbody><tr><td>Ada</td><td>Dev | Ops</td></tr></tbody></table>";
        assert_eq!(
            parse_html(html),
            "| Name | Role |\n| --- | --- |\n| Ada | Dev \\| Ops |"
        );

        let no_head = "<tr><td>1</td><td>2</td></tr><tr><td>3</td><td>4</td></tr>";
        assert_eq!(parse_html(no_head), "| 1 | 2 |\n| 3 | 4 |");
    }

    #[test]
    fn entities_decoded_and_invalid_preserved() {
        let html = "<p>&amp; &lt; &gt; &quot; &apos; &#39; a&nbsp;b &#65; &#x42; &#x1F680; &mdash; &unknown; x &amp y</p>";
        let md = parse_html(html);
        assert_eq!(md, "& < > \" ' ' a b A B \u{1F680} -- &unknown; x &amp y");
        assert!(!md.contains('\u{2014}'));
    }

    #[test]
    fn script_style_noscript_template_svg_stripped() {
        let html = "<html><head>\
                    <style>body{color:red} .a > .b{}</style>\
                    <script>if (a < b && c > d) { const x = \"</p><p>fake</p>\"; }</script>\
                    </head><body>\
                    <noscript><p>No JS</p></noscript>\
                    <template><script>const t = '</template>';</script><div>Hidden <template>nested</template></div></template>\
                    <svg viewBox=\"0 0 10 10\"><svg><text>Inner SVG</text></svg><text>Outer SVG</text></svg>\
                    <svg class=\"icon\" />\
                    <p>Real content</p>\
                    </body></html>";
        assert_eq!(parse_html(html), "Real content");
    }

    #[test]
    fn malformed_tags_and_whitespace_collapsed() {
        assert_eq!(parse_html("<p>2 < 3 and 5 > 4</p>"), "2 < 3 and 5 > 4");
        assert_eq!(parse_html("<p>unclosed <b>bold"), "unclosed **bold**");
        assert_eq!(parse_html("<p>orphan</b> close</p>"), "orphan close");
        assert_eq!(parse_html("<p>one<p>two"), "one\n\ntwo");
        assert_eq!(parse_html("<ul><li>one<li>two</ul>"), "- one\n- two");
        assert_eq!(parse_html("<p>ok</p><div class=\"unclosed"), "ok");
        assert_eq!(parse_html("<!-- unclosed comment"), "");
        assert_eq!(parse_html("<script>unclosed script"), "");
        assert_eq!(
            parse_html("<p>  excess  \n\n\t  whitespace  </p>\n\n\n<p>next</p>"),
            "excess whitespace\n\nnext"
        );
        // Deeply nested tags must not overflow the stack.
        let deep = format!("{}leaf{}", "<div>".repeat(5000), "</div>".repeat(5000));
        assert_eq!(parse_html(&deep), "leaf");
    }

    #[test]
    fn edge_cases_utf8_images_pre_blockquote_and_unclosed_blocks() {
        let bq_pre = "<blockquote><pre><code class=\"lang-python\"><span class=\"k\">def</span> f():\n    return 1</code></pre></blockquote>";
        assert_eq!(
            parse_html(bq_pre),
            "> ```python\n> def f():\n>     return 1\n> ```"
        );

        let imgs = "<p><img src=\"logo.png\" alt=\"Logo\"> <img src=\"data:image/png;base64,AAA\" alt=\"Inline\"> <img src=\"pixel.gif\"></p>";
        assert_eq!(parse_html(imgs), "![Logo](logo.png) Inline");

        let unclosed = "<ul><li><p>first<li><p>second</ul><table><tr><td><p><b>cell</b><br>two</td></tr></table>";
        assert_eq!(
            parse_html(unclosed),
            "- first\n- second\n\n| **cell** two |"
        );

        let heading_edge = "<h1><svg><path/></svg></h1><h2>Line 1<br>Line 2</h2>";
        assert_eq!(parse_html(heading_edge), "## Line 1 Line 2");

        let utf8 = "<p title=\"caf\u{00E9}\">\u{65E5}\u{672C}\u{8A9E} <a href=\"https://example.com/a(1\">l\u{00ED}nk</a></p>";
        assert_eq!(
            parse_html(utf8),
            "\u{65E5}\u{672C}\u{8A9E} [l\u{00ED}nk](<https://example.com/a(1>)"
        );

        let nested_code = "<p><code><b>plain</b></code> and <b><b>once</b></b></p>";
        assert_eq!(parse_html(nested_code), "`plain` and **once**");

        let link_with_svg = "<a href=\"/home\"><svg><text>ignored</text></svg>Home</a>";
        assert_eq!(parse_html(link_with_svg), "[Home](/home)");

        let bad_entities = "<p>&#x; &#; &#xD800; &#99999999999; &#0;</p>";
        assert_eq!(
            parse_html(bad_entities),
            "&#x; &#; &#xD800; &#99999999999; \u{FFFD}"
        );

        let mixed_case = "<DIV CLASS=\"flex gap-2\" DATA-TEST=\"&amp;\"><A HREF=\"https://example.com\" REL=\"noopener\">Link</A></DIV>\
                          <OL START=\"4\"><LI>Item</LI></OL>\
                          <PRE><CODE CLASS=\"hljs language-rust\">let x = 1;</CODE></PRE>\
                          <IMG SRC=\"DATA:image/png;base64,AAA\" ALT=\"Pic\">";
        assert_eq!(
            parse_html(mixed_case),
            "[Link](https://example.com)\n\n4. Item\n\n```rust\nlet x = 1;\n```\n\nPic"
        );
    }
}
