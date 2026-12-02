//! Interactive approval, question, and MCP elicitation modals.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use freedas_mcp::{ElicitationRequest, ElicitationResponse};
use freedas_session::interactive::{
    ApprovalDecision, ApprovalRequest, ApprovalResponse, PendingApproval, PermissionRequest,
};
use freedas_tools::{QuestionPrompt, QuestionReply, QuestionResponse};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::composer::wrap_words;
use crate::style;
use crate::view::centered;

/// Delay after showing a permission prompt before decision hotkeys accept input,
/// so a keypress buffered from the active session cannot accidentally approve.
pub(crate) const KEYPRESS_GUARD: Duration = Duration::from_millis(300);

/// Strip ESC/CSI/OSC escape sequences, C0/C1 controls (keeping `\n` and `\t`),
/// BiDi overrides, and zero-width characters from untrusted terminal text.
pub(crate) fn sanitize_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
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
        if (c.is_control() && c != '\n' && c != '\t') || c == '\x7f' {
            continue;
        }
        if matches!(
            c,
            '\u{202A}'..='\u{202E}'
                | '\u{2066}'..='\u{2069}'
                | '\u{200B}'
                | '\u{200C}'
                | '\u{200D}'
                | '\u{FEFF}'
                | '\u{061C}'
                | '\u{115F}'..='\u{1160}'
        ) {
            continue;
        }
        out.push(c);
    }
    out
}

/// Truncate `s` to fit within `max_width` terminal cells, appending `…`.
pub(crate) fn truncate_display(s: &str, max_width: usize) -> String {
    if max_width == 0 {
        return String::new();
    }
    if UnicodeWidthStr::width(s) <= max_width {
        return s.to_string();
    }
    if max_width == 1 {
        return "…".to_string();
    }
    let mut out = String::new();
    let mut used = 0usize;
    let limit = max_width - 1;
    for ch in s.chars() {
        let w = ch.width().unwrap_or(1).max(1);
        if used + w > limit {
            break;
        }
        out.push(ch);
        used += w;
    }
    out.push('…');
    out
}

/// Single-line UTF-8 text input buffer with char-indexed cursor.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct TextField {
    pub text: String,
    pub cursor: usize,
}

impl From<&str> for TextField {
    fn from(s: &str) -> Self {
        Self::with_text(s)
    }
}

impl From<String> for TextField {
    fn from(s: String) -> Self {
        Self::with_text(s)
    }
}

impl TextField {
    pub(crate) fn with_text(text: impl Into<String>) -> Self {
        let text = text.into();
        let cursor = text.chars().count();
        Self { text, cursor }
    }

    pub(crate) fn char_len(&self) -> usize {
        if self.text.is_ascii() {
            self.text.len()
        } else {
            self.text.chars().count()
        }
    }

    fn byte_idx(&self, char_idx: usize) -> usize {
        if self.text.is_ascii() {
            return char_idx.min(self.text.len());
        }
        self.text
            .char_indices()
            .nth(char_idx)
            .map_or(self.text.len(), |(i, _)| i)
    }

    pub(crate) fn insert_char(&mut self, c: char) {
        let idx = self.byte_idx(self.cursor.min(self.char_len()));
        self.text.insert(idx, c);
        self.cursor = (self.cursor + 1).min(self.char_len());
    }

    pub(crate) fn insert_str(&mut self, s: &str) {
        if s.is_empty() {
            return;
        }
        let pos = self.cursor.min(self.char_len());
        let idx = self.byte_idx(pos);
        self.text.insert_str(idx, s);
        self.cursor = pos + s.chars().count();
    }

    pub(crate) fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        let len = self.char_len();
        let cur = self.cursor.min(len);
        let from = self.byte_idx(cur - 1);
        let to = self.byte_idx(cur);
        self.text.replace_range(from..to, "");
        self.cursor = cur - 1;
    }

    pub(crate) fn delete(&mut self) {
        let len = self.char_len();
        if self.cursor >= len {
            return;
        }
        let from = self.byte_idx(self.cursor);
        let to = self.byte_idx(self.cursor + 1);
        self.text.replace_range(from..to, "");
    }

    fn prev_word_start(&self) -> usize {
        let cur = self.cursor.min(self.char_len());
        let cur_byte = self.byte_idx(cur);
        cur.saturating_sub(crate::composer::word_left_char_steps(
            &self.text[..cur_byte],
        ))
    }

    pub(crate) fn delete_word(&mut self) {
        let cur = self.cursor.min(self.char_len());
        let start = self.prev_word_start();
        if start == cur {
            return;
        }
        let from = self.byte_idx(start);
        let to = self.byte_idx(cur);
        self.text.replace_range(from..to, "");
        self.cursor = start;
    }

    pub(crate) fn word_backward(&mut self) {
        self.cursor = self.prev_word_start();
    }

    pub(crate) fn word_forward(&mut self) {
        let cur = self.cursor.min(self.char_len());
        let cur_byte = self.byte_idx(cur);
        self.cursor = cur + crate::composer::word_right_char_steps(&self.text[cur_byte..]);
    }

    pub(crate) fn kill_to_end(&mut self) {
        let idx = self.byte_idx(self.cursor.min(self.char_len()));
        self.text.truncate(idx);
    }

    pub(crate) fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub(crate) fn right(&mut self) {
        if self.cursor < self.char_len() {
            self.cursor += 1;
        }
    }

    pub(crate) fn home(&mut self) {
        self.cursor = 0;
    }

    pub(crate) fn end(&mut self) {
        self.cursor = self.char_len();
    }

    pub(crate) fn clear(&mut self) {
        self.text.clear();
        self.cursor = 0;
    }

    /// Handle standard single-line editing keys; returns `true` when consumed.
    pub(crate) fn handle_key(&mut self, key: KeyEvent) -> bool {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        match key.code {
            KeyCode::Backspace => {
                if alt && !ctrl {
                    self.delete_word();
                } else {
                    self.backspace();
                }
                true
            }
            KeyCode::Delete => {
                self.delete();
                true
            }
            KeyCode::Left if !ctrl => {
                if alt {
                    self.word_backward();
                } else {
                    self.left();
                }
                true
            }
            KeyCode::Right if !ctrl => {
                if alt {
                    self.word_forward();
                } else {
                    self.right();
                }
                true
            }
            KeyCode::Home => {
                self.home();
                true
            }
            KeyCode::End => {
                self.end();
                true
            }
            KeyCode::Char('h') if ctrl && !alt => {
                self.backspace();
                true
            }
            KeyCode::Char('d') if ctrl && !alt => {
                self.delete();
                true
            }
            KeyCode::Char('b') if ctrl && !alt => {
                self.left();
                true
            }
            KeyCode::Char('f') if ctrl && !alt => {
                self.right();
                true
            }
            KeyCode::Char('b') if alt && !ctrl => {
                self.word_backward();
                true
            }
            KeyCode::Char('f') if alt && !ctrl => {
                self.word_forward();
                true
            }
            KeyCode::Char('k') if ctrl && !alt => {
                self.kill_to_end();
                true
            }
            KeyCode::Char('u') if ctrl => {
                self.clear();
                true
            }
            KeyCode::Char('w') if ctrl => {
                self.delete_word();
                true
            }
            KeyCode::Char('a') if ctrl => {
                self.home();
                true
            }
            KeyCode::Char('e') if ctrl => {
                self.end();
                true
            }
            KeyCode::Char(c) if !ctrl && !alt && !c.is_control() => {
                self.insert_char(c);
                true
            }
            _ => false,
        }
    }

    /// Slice of text visible inside `max_width` cells and the cursor's display
    /// column relative to the start of that slice.
    pub(crate) fn visible_slice(&self, max_width: usize) -> (String, usize) {
        let (before, after, col) = self.visible_parts(max_width);
        (format!("{before}{after}"), col)
    }

    /// Visible text split around the cursor (`before`, `after`, `cursor_col`)
    /// so inline cursor indicators track left/right cursor edits.
    pub(crate) fn visible_parts(&self, max_width: usize) -> (String, String, usize) {
        if max_width == 0 {
            return (String::new(), String::new(), 0);
        }
        let chars: Vec<char> = self.text.chars().collect();
        let cur = self.cursor.min(chars.len());
        let prefix_w: usize = chars[..cur]
            .iter()
            .map(|c| c.width().unwrap_or(1).max(1))
            .sum();
        let total_w: usize = chars.iter().map(|c| c.width().unwrap_or(1).max(1)).sum();
        if total_w <= max_width {
            let before: String = chars[..cur].iter().collect();
            let after: String = chars[cur..].iter().collect();
            return (before, after, prefix_w);
        }
        let start_target = prefix_w.saturating_sub(max_width.saturating_sub(1));
        let mut skipped_w = 0usize;
        let mut start_idx = 0usize;
        while start_idx < cur && skipped_w < start_target {
            skipped_w += chars[start_idx].width().unwrap_or(1).max(1);
            start_idx += 1;
        }
        let mut before = String::new();
        let mut after = String::new();
        let mut used = 0usize;
        for (offset, &ch) in chars[start_idx..].iter().enumerate() {
            let w = ch.width().unwrap_or(1).max(1);
            if used + w > max_width {
                break;
            }
            if start_idx + offset < cur {
                before.push(ch);
            } else {
                after.push(ch);
            }
            used += w;
        }
        let cursor_col = prefix_w.saturating_sub(skipped_w).min(max_width);
        (before, after, cursor_col)
    }
}

/// Summary returned when an approval modal finishes resolving one request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ResolvedSummary {
    pub summary: String,
    pub cancel_run: bool,
    pub rejected: bool,
    pub remember: Option<(String, String)>,
}

/// Result of feeding a `KeyEvent` to [`ApprovalModal`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct ApprovalResolution {
    pub handled: bool,
    pub outcome: Option<ResolvedSummary>,
}

/// Direction delta (`-1` up, `+1` down) shared by modal selectors and preview scroll.
fn modal_nav_dir(code: KeyCode, ctrl: bool, alt: bool) -> Option<i8> {
    if alt {
        return None;
    }
    match (code, ctrl) {
        (KeyCode::Up | KeyCode::Char('k'), false) | (KeyCode::Char('p'), true) => Some(-1),
        (KeyCode::Down | KeyCode::Char('j'), false) | (KeyCode::Char('n'), true) => Some(1),
        _ => None,
    }
}

fn paste_into_field(field: &mut TextField, notice: &mut Option<String>, text: &str) -> bool {
    let clean = crate::sanitize_single_line_paste(text);
    if clean.is_empty() {
        return false;
    }
    field.insert_str(&clean);
    *notice = None;
    true
}

#[derive(Debug, Clone)]
pub(crate) struct QuestionState {
    pub prompt: QuestionPrompt,
    pub highlighted: usize,
    pub freeform_active: bool,
    pub input: TextField,
    pub notice: Option<String>,
}

impl QuestionState {
    pub(crate) fn new(prompt: QuestionPrompt) -> Self {
        let freeform_active = prompt.options.is_empty() && prompt.allow_freeform;
        Self {
            prompt,
            highlighted: 0,
            freeform_active,
            input: TextField::default(),
            notice: None,
        }
    }

    pub(crate) fn handle_key(&mut self, key: KeyEvent) -> Option<QuestionReply> {
        if key.kind == KeyEventKind::Release {
            return None;
        }
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        if key.code == KeyCode::Esc {
            return Some(QuestionReply::Declined);
        }
        if self.freeform_active {
            match key.code {
                KeyCode::Tab if !self.prompt.options.is_empty() => {
                    self.freeform_active = false;
                    self.notice = None;
                    return None;
                }
                KeyCode::Enter => {
                    let trimmed = self.input.text.trim();
                    if trimmed.is_empty() {
                        if self.prompt.options.is_empty() && !self.prompt.allow_freeform {
                            return Some(QuestionReply::Approved);
                        }
                        self.notice = Some(if self.prompt.options.is_empty() {
                            "Enter an answer or press Esc to decline".to_string()
                        } else {
                            "Enter an answer, press Tab for options, or Esc to decline".to_string()
                        });
                        return None;
                    }
                    return Some(QuestionReply::Answered(QuestionResponse {
                        selected: Vec::new(),
                        text: Some(trimmed.to_string()),
                        declined: false,
                    }));
                }
                _ => {
                    if self.input.handle_key(key) {
                        self.notice = None;
                    }
                    return None;
                }
            }
        }

        if self.prompt.options.is_empty() {
            if key.code == KeyCode::Enter {
                return Some(QuestionReply::Approved);
            }
            return None;
        }

        let len = self.prompt.options.len();
        if let Some(dir) = modal_nav_dir(key.code, ctrl, alt) {
            self.highlighted = if dir < 0 {
                self.highlighted.saturating_sub(1)
            } else {
                (self.highlighted + 1).min(len - 1)
            };
            self.notice = None;
            return None;
        }
        match key.code {
            KeyCode::Char(c @ '1'..='9') if !ctrl && !alt => {
                let idx = (c as usize) - ('1' as usize);
                if idx < len {
                    self.highlighted = idx;
                    self.notice = None;
                }
            }
            KeyCode::Char('f') | KeyCode::Tab if !ctrl && !alt && self.prompt.allow_freeform => {
                self.freeform_active = true;
                self.notice = None;
            }
            KeyCode::Enter => {
                let chosen = self.prompt.options[self.highlighted.min(len - 1)]
                    .label
                    .clone();
                self.input.clear();
                return Some(QuestionReply::Answered(QuestionResponse {
                    selected: vec![chosen],
                    text: None,
                    declined: false,
                }));
            }
            _ => {}
        }
        None
    }

    pub(crate) fn handle_paste(&mut self, text: &str) -> bool {
        if !self.freeform_active {
            return false;
        }
        paste_into_field(&mut self.input, &mut self.notice, text)
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ElicitationField {
    pub name: String,
    pub field_type: String,
    pub description: String,
    pub required: bool,
    pub enum_values: Vec<String>,
    pub input: TextField,
}

#[derive(Debug, Clone)]
pub(crate) struct ElicitationState {
    pub request: ElicitationRequest,
    pub fields: Vec<ElicitationField>,
    /// Index in `0..=fields.len()`; `fields.len()` focuses the action row.
    pub focus: usize,
    pub action_idx: usize,
    pub editing: bool,
    pub raw_mode: bool,
    pub raw_input: TextField,
    pub notice: Option<String>,
}

impl ElicitationState {
    pub(crate) fn new(request: ElicitationRequest) -> Self {
        let fields = match &request {
            ElicitationRequest::Form {
                requested_schema, ..
            } => extract_schema_fields(requested_schema),
            ElicitationRequest::Url { .. } => Vec::new(),
        };
        Self {
            request,
            fields,
            focus: 0,
            action_idx: 0,
            editing: false,
            raw_mode: false,
            raw_input: TextField::with_text("{}"),
            notice: None,
        }
    }

    fn is_form(&self) -> bool {
        matches!(self.request, ElicitationRequest::Form { .. })
    }

    fn on_actions(&self) -> bool {
        !self.raw_mode && (self.fields.is_empty() || self.focus >= self.fields.len())
    }

    fn wrap_focus(&mut self, forward: bool) {
        let total_stops = self.fields.len() + 1;
        self.focus = if forward {
            (self.focus + 1) % total_stops
        } else if self.focus == 0 {
            total_stops - 1
        } else {
            self.focus - 1
        };
    }

    fn build_accept_response(&self) -> Result<ElicitationResponse, (String, Option<usize>)> {
        match &self.request {
            ElicitationRequest::Url { .. } => Ok(ElicitationResponse::accept(None)),
            ElicitationRequest::Form { .. } => {
                if self.raw_mode {
                    let trimmed = self.raw_input.text.trim();
                    let val = serde_json::from_str::<serde_json::Value>(trimmed)
                        .map_err(|e| (format!("invalid JSON: {e}"), None))?;
                    if !val.is_object() {
                        return Err(("JSON response must be an object".to_string(), None));
                    }
                    return Ok(ElicitationResponse::accept(Some(val)));
                }
                if self.fields.is_empty() {
                    return Ok(ElicitationResponse::accept(Some(serde_json::json!({}))));
                }
                let mut map = serde_json::Map::new();
                for (idx, field) in self.fields.iter().enumerate() {
                    let trimmed = field.input.text.trim();
                    if trimmed.is_empty() {
                        if field.required {
                            return Err((
                                format!("required field `{}` cannot be empty", field.name),
                                Some(idx),
                            ));
                        }
                        continue;
                    }
                    let val = parse_field_value(&field.field_type, trimmed)
                        .map_err(|msg| (format!("{}: {msg}", field.name), Some(idx)))?;
                    map.insert(field.name.clone(), val);
                }
                Ok(ElicitationResponse::accept(Some(
                    serde_json::Value::Object(map),
                )))
            }
        }
    }

    pub(crate) fn handle_key(&mut self, key: KeyEvent) -> Option<ElicitationResponse> {
        if key.kind == KeyEventKind::Release {
            return None;
        }
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);

        // Esc is strictly Cancel for MCP elicitations.
        if key.code == KeyCode::Esc {
            return Some(ElicitationResponse::cancel());
        }

        if self.raw_mode {
            match key.code {
                KeyCode::F(2) => {
                    self.raw_mode = false;
                    self.notice = None;
                }
                KeyCode::Enter => match self.build_accept_response() {
                    Ok(resp) => return Some(resp),
                    Err((msg, _)) => self.notice = Some(msg),
                },
                _ => {
                    if self.raw_input.handle_key(key) {
                        self.notice = None;
                    }
                }
            }
            return None;
        }

        if self.editing && self.focus < self.fields.len() {
            match key.code {
                KeyCode::Enter => {
                    self.editing = false;
                    self.focus = (self.focus + 1).min(self.fields.len());
                    self.notice = None;
                }
                KeyCode::Tab => {
                    self.editing = false;
                    self.wrap_focus(true);
                    self.notice = None;
                }
                KeyCode::BackTab => {
                    self.editing = false;
                    self.wrap_focus(false);
                    self.notice = None;
                }
                _ => {
                    if self.fields[self.focus].input.handle_key(key) {
                        self.notice = None;
                    }
                }
            }
            return None;
        }

        // Alt+a/d/c or plain a/d/c when not typing into a field.
        if (alt || (!ctrl && !self.editing))
            && let KeyCode::Char(c) = key.code
        {
            match c {
                'a' => match self.build_accept_response() {
                    Ok(resp) => return Some(resp),
                    Err((msg, jump_to)) => {
                        self.notice = Some(msg);
                        if let Some(idx) = jump_to {
                            self.focus = idx;
                            self.editing = true;
                        }
                        return None;
                    }
                },
                'd' => return Some(ElicitationResponse::decline()),
                'c' => return Some(ElicitationResponse::cancel()),
                _ => {}
            }
        }

        let total_stops = self.fields.len() + 1;
        if let Some(dir) = modal_nav_dir(key.code, ctrl, alt) {
            self.focus = if dir < 0 {
                self.focus.saturating_sub(1)
            } else {
                (self.focus + 1).min(total_stops - 1)
            };
            self.notice = None;
            return None;
        }
        match key.code {
            KeyCode::F(2) if self.is_form() => {
                self.raw_mode = true;
                self.notice = None;
            }
            KeyCode::Tab => {
                self.wrap_focus(true);
                self.notice = None;
            }
            KeyCode::BackTab => {
                self.wrap_focus(false);
                self.notice = None;
            }
            KeyCode::Left if self.on_actions() => {
                self.action_idx = self.action_idx.saturating_sub(1);
            }
            KeyCode::Right if self.on_actions() => {
                self.action_idx = (self.action_idx + 1).min(2);
            }
            KeyCode::Char(' ') if self.focus < self.fields.len() => {
                let field = &mut self.fields[self.focus];
                if field.field_type == "boolean" {
                    let next = if field.input.text.trim().eq_ignore_ascii_case("true") {
                        "false"
                    } else {
                        "true"
                    };
                    field.input = TextField::with_text(next);
                    self.notice = None;
                } else {
                    self.editing = true;
                }
            }
            KeyCode::Char('e') | KeyCode::Char('i')
                if !ctrl && !alt && self.focus < self.fields.len() =>
            {
                self.editing = true;
                self.notice = None;
            }
            KeyCode::Enter => {
                if self.focus < self.fields.len() {
                    self.editing = true;
                    self.notice = None;
                } else {
                    match self.action_idx {
                        0 => match self.build_accept_response() {
                            Ok(resp) => return Some(resp),
                            Err((msg, jump_to)) => {
                                self.notice = Some(msg);
                                if let Some(idx) = jump_to {
                                    self.focus = idx;
                                    self.editing = true;
                                }
                            }
                        },
                        1 => return Some(ElicitationResponse::decline()),
                        _ => return Some(ElicitationResponse::cancel()),
                    }
                }
            }
            _ => {}
        }
        None
    }

    pub(crate) fn handle_paste(&mut self, text: &str) -> bool {
        if self.raw_mode {
            paste_into_field(&mut self.raw_input, &mut self.notice, text)
        } else if self.editing && self.focus < self.fields.len() {
            paste_into_field(&mut self.fields[self.focus].input, &mut self.notice, text)
        } else {
            false
        }
    }
}

fn parse_field_value(field_type: &str, trimmed: &str) -> Result<serde_json::Value, String> {
    match field_type {
        "boolean" => {
            if crate::eq_any_ascii_ci(trimmed, &["true", "1", "yes", "y"]) {
                Ok(serde_json::Value::Bool(true))
            } else if crate::eq_any_ascii_ci(trimmed, &["false", "0", "no", "n"]) {
                Ok(serde_json::Value::Bool(false))
            } else {
                Err("expected true or false".to_string())
            }
        }
        "integer" => trimmed
            .parse::<i64>()
            .map(|n| serde_json::Value::Number(n.into()))
            .map_err(|_| "expected integer".to_string()),
        "number" => trimmed
            .parse::<f64>()
            .ok()
            .and_then(serde_json::Number::from_f64)
            .map(serde_json::Value::Number)
            .ok_or_else(|| "expected number".to_string()),
        "array" | "object" => serde_json::from_str::<serde_json::Value>(trimmed)
            .or_else(|_| Ok(serde_json::Value::String(trimmed.to_string()))),
        _ => Ok(serde_json::Value::String(trimmed.to_string())),
    }
}

fn extract_schema_fields(schema: &serde_json::Value) -> Vec<ElicitationField> {
    let required: Vec<String> = schema
        .get("required")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let Some(props) = schema.get("properties").and_then(|v| v.as_object()) else {
        return Vec::new();
    };
    let mut fields = Vec::with_capacity(props.len());
    for (name, prop) in props {
        let field_type = prop
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("string")
            .to_string();
        let description = prop
            .get("description")
            .or_else(|| prop.get("title"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let enum_values = prop
            .get("enum")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .map(|x| match x {
                        serde_json::Value::String(s) => s.clone(),
                        other => other.to_string(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let default_str = match prop.get("default") {
            Some(serde_json::Value::String(s)) => s.clone(),
            Some(serde_json::Value::Bool(b)) => b.to_string(),
            Some(serde_json::Value::Number(n)) => n.to_string(),
            _ => String::new(),
        };
        fields.push(ElicitationField {
            required: required.iter().any(|r| r == name),
            name: name.clone(),
            field_type,
            description,
            enum_values,
            input: TextField::with_text(default_str),
        });
    }
    fields
}

/// Scrollable permission approval state with optional deny-with-feedback input.
#[derive(Debug, Clone)]
pub(crate) struct PermissionModalState {
    pub request: PermissionRequest,
    pub scroll: usize,
    pub last_max_scroll: std::cell::Cell<usize>,
    pub feedback_active: bool,
    pub feedback: TextField,
    pub notice: Option<String>,
}

impl PermissionModalState {
    pub(crate) fn new(request: PermissionRequest) -> Self {
        Self {
            request,
            scroll: 0,
            last_max_scroll: std::cell::Cell::new(0),
            feedback_active: false,
            feedback: TextField::default(),
            notice: None,
        }
    }
}

/// UI state for a single [`ApprovalRequest`] (usable standalone or via [`ApprovalModal`]).
#[derive(Debug, Clone)]
pub(crate) enum ApprovalState {
    Permission(PermissionModalState),
    Question(QuestionState),
    Elicitation(ElicitationState),
}

impl ApprovalState {
    pub(crate) fn from_request(req: &ApprovalRequest) -> Self {
        match req {
            ApprovalRequest::Permission(p) => {
                Self::Permission(PermissionModalState::new(p.clone()))
            }
            ApprovalRequest::Question(q) => Self::Question(QuestionState::new(q.clone())),
            ApprovalRequest::Elicitation(e) => Self::Elicitation(ElicitationState::new(e.clone())),
        }
    }

    pub(crate) fn handle_key_at(
        &mut self,
        key: KeyEvent,
        shown_at: Instant,
        now: Instant,
    ) -> Option<ApprovalResponse> {
        if key.kind == KeyEventKind::Release {
            return None;
        }
        match self {
            Self::Permission(state) => {
                let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
                let alt = key.modifiers.contains(KeyModifiers::ALT);
                if state.feedback_active {
                    match key.code {
                        KeyCode::Esc | KeyCode::Tab => {
                            state.feedback_active = false;
                            state.notice = None;
                        }
                        KeyCode::Enter => {
                            let fb = state.feedback.text.trim();
                            if fb.is_empty() {
                                state.notice = Some(
                                    "Enter feedback for the model, or Esc to go back".to_string(),
                                );
                            } else {
                                return Some(ApprovalResponse::Permission(
                                    ApprovalDecision::RejectWithFeedback(fb.to_string()),
                                ));
                            }
                        }
                        _ => {
                            if state.feedback.handle_key(key) {
                                state.notice = None;
                            }
                        }
                    }
                    return None;
                }
                if key.code == KeyCode::Esc {
                    return Some(ApprovalResponse::Permission(ApprovalDecision::Reject));
                }
                if let Some(dir) = modal_nav_dir(key.code, ctrl, alt) {
                    state.scroll = if dir < 0 {
                        state.scroll.saturating_sub(1)
                    } else {
                        state
                            .scroll
                            .saturating_add(1)
                            .min(state.last_max_scroll.get())
                    };
                    return None;
                }
                if !ctrl && !alt {
                    match key.code {
                        KeyCode::PageUp => {
                            state.scroll = state.scroll.saturating_sub(8);
                            return None;
                        }
                        KeyCode::PageDown => {
                            state.scroll = state
                                .scroll
                                .saturating_add(8)
                                .min(state.last_max_scroll.get());
                            return None;
                        }
                        KeyCode::Home => {
                            state.scroll = 0;
                            return None;
                        }
                        KeyCode::End => {
                            state.scroll = state.last_max_scroll.get();
                            return None;
                        }
                        _ => {}
                    }
                }
                let is_decision = matches!(
                    key.code,
                    KeyCode::Char('a')
                        | KeyCode::Char('A')
                        | KeyCode::Char('p')
                        | KeyCode::Char('d')
                        | KeyCode::Char('f')
                        | KeyCode::Char('n')
                        | KeyCode::Char('1')
                        | KeyCode::Char('2')
                        | KeyCode::Char('3')
                        | KeyCode::Char('4')
                        | KeyCode::Tab
                );
                if now.saturating_duration_since(shown_at) < KEYPRESS_GUARD && is_decision && !ctrl
                {
                    return None;
                }
                if ctrl || alt {
                    return None;
                }
                if matches!(
                    key.code,
                    KeyCode::Char('f') | KeyCode::Char('n') | KeyCode::Tab
                ) {
                    state.feedback_active = true;
                    state.notice = None;
                    return None;
                }
                let req = &state.request;
                let is_unsandboxed = req.action == "bash_unsandboxed";
                let decision = match key.code {
                    KeyCode::Char('a') | KeyCode::Char('1') => Some(ApprovalDecision::Once),
                    KeyCode::Char('A') | KeyCode::Char('2') if !is_unsandboxed => {
                        Some(ApprovalDecision::Always)
                    }
                    KeyCode::Char('p') | KeyCode::Char('3')
                        if !is_unsandboxed && req.can_allow_prefix() =>
                    {
                        req.suggested_prefix
                            .clone()
                            .map(ApprovalDecision::AllowPrefix)
                    }
                    KeyCode::Char('d') | KeyCode::Char('4') => Some(ApprovalDecision::Reject),
                    _ => None,
                };
                decision.map(ApprovalResponse::Permission)
            }
            Self::Question(state) => state.handle_key(key).map(ApprovalResponse::Question),
            Self::Elicitation(state) => state.handle_key(key).map(ApprovalResponse::Elicitation),
        }
    }

    pub(crate) fn handle_paste(&mut self, text: &str) -> bool {
        match self {
            Self::Permission(state) => {
                if !state.feedback_active {
                    return false;
                }
                paste_into_field(&mut state.feedback, &mut state.notice, text)
            }
            Self::Question(state) => state.handle_paste(text),
            Self::Elicitation(state) => state.handle_paste(text),
        }
    }

    pub(crate) fn footer_hint(&self) -> &'static str {
        match self {
            Self::Permission(state) => {
                if state.feedback_active {
                    return "Type feedback · Enter deny with feedback · Esc/Tab back";
                }
                let req = &state.request;
                if req.action == "bash_unsandboxed" {
                    "a/1 retry unsandboxed · d/4/Esc deny"
                } else if !req.can_remember() {
                    "a/1 allow once · d/4/Esc deny · f feedback"
                } else if req.can_allow_prefix() {
                    "a/1 allow once · A/2 always · p/3 allow prefix · d/4/Esc deny · f feedback"
                } else {
                    "a/1 allow once · A/2 always · d/4/Esc deny · f feedback"
                }
            }
            Self::Question(state) => {
                if state.freeform_active {
                    if state.prompt.options.is_empty() {
                        "Type answer · Enter submit · Esc decline"
                    } else {
                        "Type answer · Tab options · Enter submit · Esc decline"
                    }
                } else if state.prompt.allow_freeform {
                    "Up/Down or j/k move · Enter submit · f/Tab free-text · Esc decline"
                } else {
                    "Up/Down or j/k move · Enter submit · Esc decline"
                }
            }
            Self::Elicitation(state) => {
                if state.raw_mode {
                    "Edit JSON · Enter accept · F2 form · Esc cancel"
                } else if state.editing {
                    "Type value · Enter/Tab next · Esc cancel"
                } else if state.fields.is_empty() {
                    "a accept · d decline · c/Esc cancel"
                } else {
                    "Up/Down move · Enter edit/select · a accept · d decline · F2 raw JSON · Esc cancel"
                }
            }
        }
    }

    pub(crate) fn draw(&self, f: &mut Frame, area: Rect) {
        match self {
            Self::Permission(state) => draw_permission_modal(f, area, state),
            Self::Question(state) => draw_question_modal(f, area, state),
            Self::Elicitation(state) => draw_elicitation_modal(f, area, state),
        }
    }
}

/// Queue-aware modal coordinator for [`PendingApproval`] requests from `ChannelApprover`.
#[derive(Debug)]
pub(crate) struct ApprovalModal {
    current: Option<(PendingApproval, ApprovalState)>,
    queue: VecDeque<PendingApproval>,
    shown_at: Instant,
}

impl Default for ApprovalModal {
    fn default() -> Self {
        Self::new()
    }
}

impl ApprovalModal {
    pub(crate) fn new() -> Self {
        Self {
            current: None,
            queue: VecDeque::new(),
            shown_at: Instant::now(),
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.current.is_some()
    }

    #[cfg(test)]
    pub(crate) fn queue_len(&self) -> usize {
        self.queue.len()
    }

    pub(crate) fn enqueue(&mut self, pending: PendingApproval) {
        self.enqueue_at(pending, Instant::now());
    }

    pub(crate) fn enqueue_at(&mut self, pending: PendingApproval, now: Instant) {
        if self.current.is_none() {
            let state = ApprovalState::from_request(&pending.request);
            self.current = Some((pending, state));
            self.shown_at = now;
        } else {
            self.queue.push_back(pending);
        }
    }

    pub(crate) fn handle_key(&mut self, key: KeyEvent) -> ApprovalResolution {
        self.handle_key_at(key, Instant::now())
    }

    pub(crate) fn handle_key_at(&mut self, key: KeyEvent, now: Instant) -> ApprovalResolution {
        if key.kind == KeyEventKind::Release {
            return ApprovalResolution::default();
        }
        let Some((pending, mut state)) = self.current.take() else {
            return ApprovalResolution::default();
        };

        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl && key.code == KeyCode::Char('c') {
            let desc = request_label(&pending.request);
            let _ = pending.respond(fail_closed_response(&state));
            self.drain_fail_closed();
            return ApprovalResolution {
                handled: true,
                outcome: Some(ResolvedSummary {
                    summary: format!("cancelled: {desc}"),
                    cancel_run: true,
                    rejected: true,
                    remember: None,
                }),
            };
        }

        if let Some(response) = state.handle_key_at(key, self.shown_at, now) {
            let summary = summarize_resolution(&pending.request, &response);
            let _ = pending.respond(response);
            if summary.rejected && matches!(state, ApprovalState::Permission(_)) {
                self.drain_fail_closed();
            } else {
                self.advance_at(now);
            }
            return ApprovalResolution {
                handled: true,
                outcome: Some(summary),
            };
        }

        self.current = Some((pending, state));
        ApprovalResolution {
            handled: true,
            outcome: None,
        }
    }

    pub(crate) fn handle_paste(&mut self, text: &str) -> bool {
        let Some((_, state)) = self.current.as_mut() else {
            return false;
        };
        state.handle_paste(text)
    }

    pub(crate) fn cancel_all(&mut self) -> Option<String> {
        let mut first_desc = None;
        if let Some((pending, state)) = self.current.take() {
            first_desc = Some(request_label(&pending.request));
            let _ = pending.respond(fail_closed_response(&state));
        }
        self.drain_fail_closed();
        first_desc
    }

    pub(crate) fn footer_hint(&self) -> Option<&'static str> {
        self.current.as_ref().map(|(_, state)| state.footer_hint())
    }

    pub(crate) fn draw(&self, f: &mut Frame, area: Rect) {
        if let Some((_, state)) = &self.current {
            state.draw(f, area);
        }
    }

    fn advance_at(&mut self, now: Instant) {
        if let Some(next) = self.queue.pop_front() {
            let state = ApprovalState::from_request(&next.request);
            self.current = Some((next, state));
            self.shown_at = now;
        }
    }

    fn drain_fail_closed(&mut self) {
        for queued in self.queue.drain(..) {
            let resp = match &queued.request {
                ApprovalRequest::Permission(_) => {
                    ApprovalResponse::Permission(ApprovalDecision::Reject)
                }
                ApprovalRequest::Question(_) => ApprovalResponse::Question(QuestionReply::Declined),
                ApprovalRequest::Elicitation(_) => {
                    ApprovalResponse::Elicitation(ElicitationResponse::cancel())
                }
            };
            let _ = queued.respond(resp);
        }
    }
}

fn fail_closed_response(state: &ApprovalState) -> ApprovalResponse {
    match state {
        ApprovalState::Permission(_) => ApprovalResponse::Permission(ApprovalDecision::Reject),
        ApprovalState::Question(_) => ApprovalResponse::Question(QuestionReply::Declined),
        ApprovalState::Elicitation(_) => {
            ApprovalResponse::Elicitation(ElicitationResponse::cancel())
        }
    }
}

fn request_label(req: &ApprovalRequest) -> String {
    match req {
        ApprovalRequest::Permission(p) => {
            format!(
                "{} {}",
                sanitize_text(&p.action),
                sanitize_text(&p.resource)
            )
        }
        ApprovalRequest::Question(q) => format!("question: {}", sanitize_text(&q.question)),
        ApprovalRequest::Elicitation(ElicitationRequest::Form { server, .. })
        | ApprovalRequest::Elicitation(ElicitationRequest::Url { server, .. }) => {
            format!("mcp elicitation ({})", sanitize_text(server))
        }
    }
}

fn summarize_resolution(req: &ApprovalRequest, resp: &ApprovalResponse) -> ResolvedSummary {
    match (req, resp) {
        (ApprovalRequest::Permission(p), ApprovalResponse::Permission(d)) => {
            let action = sanitize_text(&p.action);
            let resource = sanitize_text(&p.resource);
            if p.action == "bash_unsandboxed" {
                return match d {
                    ApprovalDecision::Reject => ResolvedSummary {
                        summary: format!("denied unsandboxed retry: {resource}"),
                        cancel_run: false,
                        rejected: true,
                        remember: None,
                    },
                    ApprovalDecision::RejectWithFeedback(fb) => ResolvedSummary {
                        summary: format!(
                            "denied unsandboxed retry ({}): {resource}",
                            truncate_display(&sanitize_text(fb), 48)
                        ),
                        cancel_run: false,
                        rejected: true,
                        remember: None,
                    },
                    ApprovalDecision::Once
                    | ApprovalDecision::Always
                    | ApprovalDecision::AllowPrefix(_) => ResolvedSummary {
                        summary: format!("retrying unsandboxed: {resource}"),
                        cancel_run: false,
                        rejected: false,
                        remember: None,
                    },
                };
            }
            match d {
                ApprovalDecision::Once => ResolvedSummary {
                    summary: format!("allowed once: {action} {resource}"),
                    cancel_run: false,
                    rejected: false,
                    remember: None,
                },
                ApprovalDecision::Always => ResolvedSummary {
                    summary: if p.action == "mcp_trust" {
                        format!("always trusted MCP server: {resource}")
                    } else if p.can_remember() {
                        format!("always allowed: {action} {resource}")
                    } else {
                        format!("allowed once (dangerous command not saved): {action} {resource}")
                    },
                    cancel_run: false,
                    rejected: false,
                    remember: (p.can_remember() && p.action != "mcp_trust")
                        .then(|| (p.action.clone(), p.resource.clone())),
                },
                ApprovalDecision::AllowPrefix(prefix) => ResolvedSummary {
                    summary: format!(
                        "allowed prefix: {action} ({})",
                        sanitize_text(&prefix.join(" "))
                    ),
                    cancel_run: false,
                    rejected: false,
                    remember: None,
                },
                ApprovalDecision::Reject => ResolvedSummary {
                    summary: format!("denied: {action} {resource}"),
                    cancel_run: false,
                    rejected: true,
                    remember: None,
                },
                ApprovalDecision::RejectWithFeedback(fb) => ResolvedSummary {
                    summary: format!(
                        "denied ({}): {action} {resource}",
                        truncate_display(&sanitize_text(fb), 48)
                    ),
                    cancel_run: false,
                    rejected: true,
                    remember: None,
                },
            }
        }
        (ApprovalRequest::Question(q), ApprovalResponse::Question(reply)) => {
            let qtext = truncate_display(&sanitize_text(&q.question), 48);
            let rejected = matches!(reply, QuestionReply::Declined)
                || matches!(reply, QuestionReply::Answered(r) if r.declined);
            ResolvedSummary {
                summary: if rejected {
                    format!("declined question: {qtext}")
                } else {
                    format!("answered question: {qtext}")
                },
                cancel_run: false,
                rejected,
                remember: None,
            }
        }
        (ApprovalRequest::Elicitation(e), ApprovalResponse::Elicitation(r)) => {
            let server = match e {
                ElicitationRequest::Form { server, .. }
                | ElicitationRequest::Url { server, .. } => sanitize_text(server),
            };
            let verb = match r.action {
                freedas_mcp::ElicitationAction::Accept => "accepted",
                freedas_mcp::ElicitationAction::Decline => "declined",
                freedas_mcp::ElicitationAction::Cancel => "cancelled",
            };
            ResolvedSummary {
                summary: format!("{verb} elicitation from {server}"),
                cancel_run: false,
                rejected: r.action != freedas_mcp::ElicitationAction::Accept,
                remember: None,
            }
        }
        _ => ResolvedSummary {
            summary: "resolved".into(),
            cancel_run: false,
            rejected: true,
            remember: None,
        },
    }
}

fn overlay_block(title: &str) -> Block<'_> {
    Block::new()
        .borders(Borders::ALL)
        .title(format!(" {title} "))
        .border_style(style::accent())
}

fn preview_row(row: &str) -> Line<'static> {
    let s = if row.starts_with("@@") {
        style::dim()
    } else if row.starts_with('+') {
        style::success()
    } else if row.starts_with('-') {
        style::error()
    } else {
        ratatui::style::Style::default()
    };
    Line::styled(row.to_string(), s)
}

fn danger_warning_box(reason: &str, box_width: usize) -> Vec<Line<'static>> {
    let safe_reason = sanitize_text(reason);
    if box_width < 8 {
        let mut out = vec![Line::styled(
            "DANGER WARNING",
            style::error().add_modifier(Modifier::BOLD),
        )];
        for row in wrap_words(&safe_reason, box_width.max(1)) {
            out.push(Line::styled(
                row,
                style::warning().add_modifier(Modifier::BOLD),
            ));
        }
        return out;
    }

    let inner_w = box_width - 4;
    let top = if box_width >= 20 {
        format!("┌─ DANGER WARNING {}┐", "─".repeat(box_width - 19))
    } else {
        format!("┌{}┐", "─".repeat(box_width - 2))
    };
    let mut out = vec![Line::styled(
        top,
        style::error().add_modifier(Modifier::BOLD),
    )];

    let mut push_box_rows = |text: &str, row_style: ratatui::style::Style| {
        for row in wrap_words(text, inner_w) {
            let used = UnicodeWidthStr::width(row.as_str());
            let pad = " ".repeat(inner_w.saturating_sub(used));
            out.push(Line::from(vec![
                Span::styled("│ ", style::error()),
                Span::styled(row, row_style),
                Span::styled(format!("{pad} │"), style::error()),
            ]));
        }
    };
    push_box_rows(&safe_reason, style::warning().add_modifier(Modifier::BOLD));
    push_box_rows(
        "Permanent always-allow is disabled for destructive commands.",
        style::dim(),
    );
    out.push(Line::styled(
        format!("└{}┘", "─".repeat(box_width - 2)),
        style::error(),
    ));
    out
}

fn draw_permission_modal(f: &mut Frame, area: Rect, state: &PermissionModalState) {
    if area.width < 4 || area.height < 4 {
        return;
    }
    let req = &state.request;
    let is_unsandboxed = req.action == "bash_unsandboxed";
    let has_preview = req.preview.is_some();
    let has_danger = req.danger_reason.is_some();
    let prefix_display = req
        .suggested_prefix
        .as_ref()
        .filter(|p| !p.is_empty())
        .map(|p| truncate_display(&sanitize_text(&p.join(" ")), 28));
    let prefix_action_len = prefix_display
        .as_ref()
        .map_or(0, |w| format!("   [p] Allow prefix ({w})").len());
    let min_consent_w = if is_unsandboxed {
        ("[a] Retry unsandboxed   [d] Deny".len() + 4).min(area.width as usize)
    } else {
        ("[a] Allow once   [A] Always   [d] Deny".len() + prefix_action_len + 4)
            .min(area.width as usize)
    };
    let base_w = if has_preview || has_danger { 84 } else { 72 };
    let width = (base_w.max(min_consent_w) as u16).min(area.width);
    let content_width = width.saturating_sub(2).max(1) as usize;

    let action = sanitize_text(&req.action);
    let resource = sanitize_text(&req.resource);
    let mut lines: Vec<Line<'static>> = Vec::new();

    if let Some(reason) = req.danger_reason.as_deref() {
        lines.extend(danger_warning_box(reason, content_width));
        lines.push(Line::raw(""));
    }

    if is_unsandboxed {
        for row in wrap_words("Sandbox blocked command: retry unsandboxed?", content_width) {
            lines.push(Line::styled(
                row,
                style::warning().add_modifier(Modifier::BOLD),
            ));
        }
        lines.push(Line::raw(""));
        for row in wrap_words(&format!("Command: {resource}"), content_width) {
            lines.push(Line::styled(row, style::bold()));
        }
    } else {
        for row in wrap_words(&format!("{action}: {resource}"), content_width) {
            lines.push(Line::styled(row, style::bold()));
        }
    }

    if let Some(preview) = req.preview.as_deref() {
        let safe_preview = sanitize_text(preview);
        let stripped_preview = if is_unsandboxed {
            let rest = safe_preview
                .strip_prefix("Retry unsandboxed?")
                .map(|s| s.trim_start_matches(['\r', '\n']).trim())
                .unwrap_or(safe_preview.as_str());
            if rest.is_empty() {
                safe_preview.as_str()
            } else {
                rest
            }
        } else {
            safe_preview.as_str()
        };
        lines.push(Line::raw(""));
        lines.push(Line::styled(
            if is_unsandboxed { "Details" } else { "Preview" },
            style::accent(),
        ));
        for row in stripped_preview.lines() {
            for wrapped in wrap_words(row, content_width) {
                lines.push(preview_row(&wrapped));
            }
        }
    } else if action == "bash" && !has_danger {
        lines.push(Line::raw(""));
        lines.push(Line::styled(
            "! bash commands run on your machine: review the command first",
            style::warning(),
        ));
    }

    if let Some(prefix) = req.suggested_prefix.as_ref().filter(|p| !p.is_empty()) {
        lines.push(Line::raw(""));
        let prefix_str = sanitize_text(&prefix.join(" "));
        for row in wrap_words(&format!("Safe prefix: {prefix_str}"), content_width) {
            lines.push(Line::styled(row, style::accent()));
        }
    }

    let always_label = if req.can_remember() {
        "[A] Always"
    } else {
        "[A] Allow (once)"
    };
    let always_style = if req.can_remember() {
        style::success()
    } else {
        style::dim()
    };
    let single_line_actions_len = "[a] Allow once   ".len()
        + always_label.len()
        + prefix_display
            .as_ref()
            .map_or(0, |w| format!("   [p] Allow prefix ({w})").len())
        + "   [d] Deny".len();

    let mut consent: Vec<Line> = Vec::new();
    let mut feedback_cursor: Option<(usize, usize)> = None;
    if state.feedback_active {
        let prefix = "Feedback> ";
        let avail = content_width.saturating_sub(prefix.len()).max(1);
        let (before, after, col) = state.feedback.visible_parts(avail);
        feedback_cursor = Some((consent.len(), prefix.len() + col));
        consent.push(Line::from(vec![
            Span::styled(prefix, style::accent().add_modifier(Modifier::BOLD)),
            Span::raw(before),
            Span::styled("▏", style::accent()),
            Span::raw(after),
        ]));
        if let Some(notice) = &state.notice {
            consent.push(Line::styled(
                truncate_display(notice, content_width),
                style::warning(),
            ));
        }
        consent.push(Line::styled(
            truncate_display("Enter deny with feedback · Esc/Tab back", content_width),
            style::dim(),
        ));
    } else if is_unsandboxed {
        consent.push(Line::from(vec![
            Span::styled(
                "[a] Retry unsandboxed",
                style::success().add_modifier(Modifier::BOLD),
            ),
            Span::raw("   "),
            Span::styled("[d] Deny", style::error().add_modifier(Modifier::BOLD)),
            Span::raw("   "),
            Span::styled("[f] Feedback", style::dim()),
        ]));
        consent.push(Line::styled(
            truncate_display(
                "1 retry unsandboxed · 4/Esc deny · f feedback",
                content_width,
            ),
            style::dim(),
        ));
        consent.push(Line::styled(
            truncate_display(
                "retries this single command outside the sandbox",
                content_width,
            ),
            style::dim(),
        ));
    } else {
        if single_line_actions_len + "   [f] Feedback".len() <= content_width {
            let mut action_spans = vec![
                Span::styled(
                    "[a] Allow once",
                    style::success().add_modifier(Modifier::BOLD),
                ),
                Span::raw("   "),
                Span::styled(always_label, always_style),
            ];
            if let Some(prefix_words) = &prefix_display {
                action_spans.push(Span::raw("   "));
                action_spans.push(Span::styled(
                    format!("[p] Allow prefix ({prefix_words})"),
                    style::accent().add_modifier(Modifier::BOLD),
                ));
            }
            action_spans.push(Span::raw("   "));
            action_spans.push(Span::styled(
                "[d] Deny",
                style::error().add_modifier(Modifier::BOLD),
            ));
            action_spans.push(Span::raw("   "));
            action_spans.push(Span::styled("[f] Feedback", style::dim()));
            consent.push(Line::from(action_spans));
        } else if single_line_actions_len <= content_width {
            let mut action_spans = vec![
                Span::styled(
                    "[a] Allow once",
                    style::success().add_modifier(Modifier::BOLD),
                ),
                Span::raw("   "),
                Span::styled(always_label, always_style),
            ];
            if let Some(prefix_words) = &prefix_display {
                action_spans.push(Span::raw("   "));
                action_spans.push(Span::styled(
                    format!("[p] Allow prefix ({prefix_words})"),
                    style::accent().add_modifier(Modifier::BOLD),
                ));
            }
            action_spans.push(Span::raw("   "));
            action_spans.push(Span::styled(
                "[d] Deny",
                style::error().add_modifier(Modifier::BOLD),
            ));
            consent.push(Line::from(action_spans));
        } else {
            consent.push(Line::from(vec![
                Span::styled(
                    "[a] Allow once",
                    style::success().add_modifier(Modifier::BOLD),
                ),
                Span::raw("   "),
                Span::styled(always_label, always_style),
                Span::raw("   "),
                Span::styled("[d] Deny", style::error().add_modifier(Modifier::BOLD)),
            ]));
            if let Some(prefix_words) = &prefix_display {
                consent.push(Line::styled(
                    truncate_display(&format!("[p] Allow prefix ({prefix_words})"), content_width),
                    style::accent().add_modifier(Modifier::BOLD),
                ));
            }
        }

        let key_hint = if !req.can_remember() {
            "1 allow once · 4/Esc deny · f feedback"
        } else if req.can_allow_prefix() {
            "1 allow once · 2 always · 3 allow prefix · 4/Esc deny · f feedback"
        } else {
            "1 allow once · 2 always · 4/Esc deny · f feedback"
        };
        let note_line = if req.action == "mcp_trust" {
            "always saves this server approval hash to trusted_mcp.json"
        } else if req.can_remember() {
            "always saves this exact rule; edit global config to revoke"
        } else {
            "destructive commands are approved one call at a time"
        };
        consent.push(Line::styled(
            truncate_display(key_hint, content_width),
            style::dim(),
        ));
        consent.push(Line::styled(
            truncate_display(note_line, content_width),
            style::dim(),
        ));
    }

    let consent_h = consent.len() as u16;
    let desired_h = (lines.len() as u16)
        .saturating_add(consent_h)
        .saturating_add(4)
        .min(area.height);
    let rect = centered(area, width, desired_h);
    let inner_h = rect.height.saturating_sub(2);
    let ch = consent_h.min(inner_h);
    let content_h = inner_h.saturating_sub(ch + 1);
    let total_lines = lines.len();
    let max_scroll = if content_h > 0 {
        total_lines.saturating_sub(content_h as usize)
    } else {
        0
    };
    state.last_max_scroll.set(max_scroll);
    let skip = state.scroll.min(max_scroll);

    let mut block = if has_danger {
        Block::new()
            .borders(Borders::ALL)
            .title(" Permission (Danger) ")
            .border_style(style::error())
    } else if is_unsandboxed {
        overlay_block("Sandbox Retry")
    } else {
        overlay_block("Permission")
    };
    if max_scroll > 0 && content_h > 0 && rect.width >= 24 {
        let end = (skip + content_h as usize).min(total_lines);
        let label = truncate_display(
            &format!("lines {}-{end}/{total_lines} · Up/Down scroll", skip + 1),
            rect.width.saturating_sub(4) as usize,
        );
        block =
            block.title_bottom(Line::styled(format!(" {label} "), style::dim()).right_aligned());
    }
    let inner = block.inner(rect);

    // Clear BEFORE rendering border and content so nothing overwrites our widgets.
    f.render_widget(Clear, rect);
    f.render_widget(block, rect);
    if inner.height == 0 || inner.width == 0 {
        return;
    }

    let content_area = Rect {
        height: content_h,
        ..inner
    };
    let consent_area = Rect {
        y: inner.y + inner.height.saturating_sub(ch),
        height: ch,
        ..inner
    };

    if content_h > 0 {
        let end = (skip + content_h as usize).min(total_lines);
        let visible: Vec<Line> = lines.into_iter().skip(skip).take(end - skip).collect();
        f.render_widget(Paragraph::new(visible), content_area);
    }
    f.render_widget(Paragraph::new(consent), consent_area);

    if let Some((row_rel, col)) = feedback_cursor
        && (row_rel as u16) < consent_area.height
    {
        let cx = consent_area
            .x
            .saturating_add(col as u16)
            .min(consent_area.x + consent_area.width.saturating_sub(1));
        let cy = consent_area.y + row_rel as u16;
        f.set_cursor_position((cx, cy));
    }
}

fn draw_question_modal(f: &mut Frame, area: Rect, state: &QuestionState) {
    if area.width < 4 || area.height < 4 {
        return;
    }
    let width = 76u16.min(area.width);
    let content_w = width.saturating_sub(4).max(1) as usize;

    let mut body: Vec<Line<'static>> = Vec::new();
    let q = sanitize_text(&state.prompt.question);
    for row in wrap_words(&q, content_w) {
        body.push(Line::styled(row, style::bold()));
    }
    body.push(Line::raw(""));

    let mut selected_option_row: Option<usize> = None;
    if !state.prompt.options.is_empty() {
        for (i, opt) in state.prompt.options.iter().enumerate() {
            let is_sel = !state.freeform_active && i == state.highlighted;
            if is_sel {
                selected_option_row = Some(body.len());
            }
            let marker = if is_sel { "▸ " } else { "  " };
            let label = sanitize_text(&opt.label);
            let mut spans = vec![
                Span::styled(
                    format!("{marker}{}. ", i + 1),
                    if is_sel {
                        style::selected()
                    } else {
                        style::accent()
                    },
                ),
                Span::styled(
                    label,
                    if is_sel {
                        style::selected().add_modifier(Modifier::BOLD)
                    } else {
                        ratatui::style::Style::default()
                    },
                ),
            ];
            if !opt.description.is_empty() {
                spans.push(Span::styled(
                    format!(": {}", sanitize_text(&opt.description)),
                    if is_sel {
                        style::selected()
                    } else {
                        style::dim()
                    },
                ));
            }
            body.push(Line::from(spans));
        }
    }

    let freeform_row_offset = if state.prompt.allow_freeform {
        if !state.prompt.options.is_empty() {
            body.push(Line::raw(""));
        }
        let row_idx = body.len();
        let prefix = if state.freeform_active {
            "Answer> "
        } else {
            "[f/Tab] Custom answer: "
        };
        let avail = content_w.saturating_sub(prefix.len()).max(1);
        let (before, after, _) = state.input.visible_parts(avail);
        body.push(Line::from(vec![
            Span::styled(
                prefix,
                if state.freeform_active {
                    style::accent().add_modifier(Modifier::BOLD)
                } else {
                    style::dim()
                },
            ),
            Span::raw(before),
            Span::styled(
                if state.freeform_active { "▏" } else { "" },
                style::accent(),
            ),
            Span::raw(after),
        ]));
        Some((row_idx, prefix.len()))
    } else {
        None
    };

    if let Some(notice) = &state.notice {
        body.push(Line::raw(""));
        body.push(Line::styled(notice.clone(), style::warning()));
    }

    let hint = if state.freeform_active {
        if state.prompt.options.is_empty() {
            "Type answer · Enter submit · Esc decline"
        } else {
            "Type answer · Tab options · Enter submit · Esc decline"
        }
    } else if state.prompt.allow_freeform {
        "Up/Down or j/k move · Enter submit · f/Tab free-text · Esc decline"
    } else {
        "Up/Down or j/k move · Enter submit · Esc decline"
    };

    let height = (body.len() as u16 + 4).min(area.height);
    let rect = centered(area, width, height);
    let block = overlay_block("Question");
    let inner = block.inner(rect);

    f.render_widget(Clear, rect);
    f.render_widget(block, rect);
    if inner.height < 2 || inner.width == 0 {
        return;
    }

    let [body_area, footer_area] =
        Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(inner);
    let body_h = body_area.height as usize;
    let focus_row = if state.freeform_active {
        freeform_row_offset.map(|(idx, _)| idx)
    } else {
        selected_option_row
    }
    .unwrap_or(0);
    let max_skip = body.len().saturating_sub(body_h);
    let skip = if body.len() <= body_h || focus_row < body_h / 2 {
        0
    } else {
        focus_row.saturating_sub(body_h / 2).min(max_skip)
    };
    let visible: Vec<Line> = body.into_iter().skip(skip).collect();
    f.render_widget(Paragraph::new(visible), body_area);
    f.render_widget(
        Paragraph::new(truncate_display(hint, footer_area.width as usize)).style(style::dim()),
        footer_area,
    );

    if state.freeform_active
        && let Some((row_idx, prefix_len)) = freeform_row_offset
        && row_idx >= skip
    {
        let rel_y = (row_idx - skip) as u16;
        if rel_y < body_area.height {
            let avail = (body_area.width as usize).saturating_sub(prefix_len).max(1);
            let (_, col) = state.input.visible_slice(avail);
            let cx = body_area
                .x
                .saturating_add(prefix_len as u16 + col as u16)
                .min(body_area.x + body_area.width.saturating_sub(1));
            let cy = body_area.y + rel_y;
            f.set_cursor_position((cx, cy));
        }
    }
}

fn draw_elicitation_modal(f: &mut Frame, area: Rect, state: &ElicitationState) {
    if area.width < 4 || area.height < 4 {
        return;
    }
    let width = 80u16.min(area.width);
    let content_w = width.saturating_sub(4).max(1) as usize;

    let (server, message, url_opt, id_opt) = match &state.request {
        ElicitationRequest::Form {
            server, message, ..
        } => (server.as_str(), message.as_str(), None, None),
        ElicitationRequest::Url {
            server,
            message,
            url,
            elicitation_id,
        } => (
            server.as_str(),
            message.as_str(),
            Some(url.as_str()),
            Some(elicitation_id.as_str()),
        ),
    };

    let mut lines: Vec<Line<'static>> = Vec::new();
    lines.push(Line::from(vec![
        Span::styled("MCP server: ", style::dim()),
        Span::styled(
            sanitize_text(server),
            style::accent().add_modifier(Modifier::BOLD),
        ),
    ]));
    lines.push(Line::raw(""));
    for row in wrap_words(&sanitize_text(message), content_w) {
        lines.push(Line::styled(row, style::bold()));
    }

    if let Some(url) = url_opt {
        lines.push(Line::raw(""));
        lines.push(Line::styled("Verification URL:", style::dim()));
        for row in wrap_words(&sanitize_text(url), content_w) {
            lines.push(Line::styled(row, style::accent()));
        }
        if let Some(eid) = id_opt.filter(|s| !s.is_empty()) {
            lines.push(Line::styled(
                format!("Request ID: {}", sanitize_text(eid)),
                style::dim(),
            ));
        }
    }

    let mut cursor_target: Option<(usize, usize)> = None;
    if state.raw_mode {
        lines.push(Line::raw(""));
        lines.push(Line::styled("Raw JSON object:", style::accent()));
        let row_idx = lines.len();
        let avail = content_w.saturating_sub(2).max(1);
        let (before, after, col) = state.raw_input.visible_parts(avail);
        lines.push(Line::from(vec![
            Span::styled("> ", style::accent()),
            Span::raw(before),
            Span::styled("▏", style::accent()),
            Span::raw(after),
        ]));
        cursor_target = Some((row_idx, 2 + col));
    } else if !state.fields.is_empty() {
        lines.push(Line::raw(""));
        for (idx, field) in state.fields.iter().enumerate() {
            let focused = idx == state.focus;
            let req_mark = if field.required { "*" } else { "" };
            let header = format!(
                "{}{} ({}){}",
                field.name,
                req_mark,
                field.field_type,
                if field.description.is_empty() {
                    String::new()
                } else {
                    format!(": {}", sanitize_text(&field.description))
                }
            );
            for row in wrap_words(&header, content_w) {
                lines.push(Line::styled(
                    row,
                    if focused {
                        style::accent()
                    } else {
                        style::dim()
                    },
                ));
            }
            if !field.enum_values.is_empty() {
                lines.push(Line::styled(
                    format!("  allowed: {}", field.enum_values.join(", ")),
                    style::dim(),
                ));
            }
            let row_idx = lines.len();
            let prefix = if focused && state.editing {
                "  > "
            } else if focused {
                "  ▸ "
            } else {
                "    "
            };
            let avail = content_w.saturating_sub(prefix.len()).max(1);
            let (before, after, col) = field.input.visible_parts(avail);
            let value_style = if focused && state.editing {
                style::bold()
            } else if focused {
                style::selected()
            } else {
                ratatui::style::Style::default()
            };
            let mut row_spans = vec![Span::styled(
                prefix,
                if focused {
                    style::accent()
                } else {
                    style::dim()
                },
            )];
            if field.input.text.is_empty() && !(focused && state.editing) {
                row_spans.push(Span::styled("(empty)".to_string(), style::dim()));
            } else if focused && state.editing {
                row_spans.push(Span::styled(before, value_style));
                row_spans.push(Span::styled("▏", style::accent()));
                row_spans.push(Span::styled(after, value_style));
            } else {
                row_spans.push(Span::styled(format!("{before}{after}"), value_style));
            }
            lines.push(Line::from(row_spans));
            if focused && state.editing {
                cursor_target = Some((row_idx, prefix.len() + col));
            }
        }
    }

    if let Some(notice) = &state.notice {
        lines.push(Line::raw(""));
        lines.push(Line::styled(notice.clone(), style::error()));
    }

    let on_actions = state.on_actions();
    let act_style = |idx: usize, base: ratatui::style::Style| {
        if on_actions && state.action_idx == idx {
            style::selected().add_modifier(Modifier::BOLD)
        } else {
            base.add_modifier(Modifier::BOLD)
        }
    };
    let actions = Line::from(vec![
        Span::styled("[a] Accept", act_style(0, style::success())),
        Span::raw("   "),
        Span::styled("[d] Decline", act_style(1, style::warning())),
        Span::raw("   "),
        Span::styled("[c] Cancel", act_style(2, style::error())),
    ]);
    let hint = truncate_display(
        ApprovalState::Elicitation(state.clone()).footer_hint(),
        content_w,
    );

    let footer_h = 2u16;
    let height = (lines.len() as u16 + footer_h + 4).min(area.height);
    let rect = centered(area, width, height);
    let block = overlay_block("MCP Elicitation");
    let inner = block.inner(rect);

    f.render_widget(Clear, rect);
    f.render_widget(block, rect);
    if inner.height < 3 || inner.width == 0 {
        return;
    }

    let [body_area, footer_area] =
        Layout::vertical([Constraint::Min(0), Constraint::Length(footer_h)]).areas(inner);
    let skip = lines.len().saturating_sub(body_area.height as usize);
    let visible: Vec<Line> = lines.into_iter().skip(skip).collect();
    f.render_widget(
        Paragraph::new(visible).wrap(Wrap { trim: false }),
        body_area,
    );
    f.render_widget(
        Paragraph::new(vec![actions, Line::styled(hint, style::dim())]),
        footer_area,
    );

    if let Some((row_idx, col)) = cursor_target
        && row_idx >= skip
    {
        let rel_y = (row_idx - skip) as u16;
        if rel_y < body_area.height {
            let cx = body_area
                .x
                .saturating_add(col as u16)
                .min(body_area.x + body_area.width.saturating_sub(1));
            let cy = body_area.y + rel_y;
            f.set_cursor_position((cx, cy));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use freedas_session::interactive::InteractiveApprover;
    use freedas_session::interactive::channel_approver;
    use freedas_tools::QuestionOption;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn render_rows(modal: &ApprovalModal, width: u16, height: u16) -> Vec<String> {
        let mut term = Terminal::new(TestBackend::new(width, height)).unwrap();
        term.draw(|f| {
            let junk = vec![Line::raw("JUNK_".repeat((width as usize / 5) + 1)); height as usize];
            f.render_widget(Paragraph::new(junk), f.area());
            modal.draw(f, f.area());
        })
        .unwrap();
        let buf = term.backend().buffer();
        (0..height)
            .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect::<String>())
            .collect()
    }

    fn render_modal(modal: &ApprovalModal, width: u16, height: u16) -> String {
        render_rows(modal, width, height).join("\n")
    }

    #[test]
    fn permission_clears_background_first_and_shows_prefix_and_danger() {
        let (approver, rx) = channel_approver();
        let handle = std::thread::spawn(move || {
            let req = PermissionRequest::new("bash", "cargo test --all", None);
            approver.ask_permission(&req)
        });
        let pending = rx.recv().unwrap();
        let mut modal = ApprovalModal::new();
        let t0 = Instant::now();
        modal.enqueue_at(pending, t0);

        let rows = render_rows(&modal, 90, 24);
        let top = rows.iter().position(|r| r.contains('┌')).unwrap();
        let bot = rows.iter().position(|r| r.contains('└')).unwrap();
        let left = rows[top][..rows[top].find('┌').unwrap()].chars().count();
        let right = rows[top][..rows[top].find('┐').unwrap()].chars().count();
        for row in &rows[top..=bot] {
            let inside: String = row.chars().skip(left).take(right - left + 1).collect();
            assert!(!inside.contains("JUNK"), "cleared area kept junk: {inside}");
        }
        let text = rows.join("\n");
        assert!(text.contains("cargo test --all"), "{text}");
        assert!(text.contains("[p] Allow prefix (cargo test)"), "{text}");
        assert!(text.contains("[d] Deny"), "{text}");

        // Within 300ms guard, decision keys are ignored.
        let r_early = modal.handle_key_at(key(KeyCode::Char('p')), t0 + Duration::from_millis(50));
        assert!(r_early.outcome.is_none());
        assert!(modal.is_open());

        // Past 300ms guard, [p] / 3 returns AllowPrefix.
        let r_ok = modal.handle_key_at(key(KeyCode::Char('p')), t0 + Duration::from_millis(350));
        assert!(!modal.is_open());
        assert!(r_ok.outcome.is_some());
        assert_eq!(
            handle.join().unwrap(),
            ApprovalDecision::AllowPrefix(vec!["cargo".into(), "test".into()])
        );
    }

    #[test]
    fn dangerous_permission_shows_warning_box_and_hides_prefix() {
        let (approver, rx) = channel_approver();
        let handle = std::thread::spawn(move || {
            let req = PermissionRequest::new("bash", "rm -rf /tmp/something", None);
            approver.ask_permission(&req)
        });
        let pending = rx.recv().unwrap();
        assert!(!matches!(
            &pending.request,
            ApprovalRequest::Permission(r) if r.can_allow_prefix()
        ));
        let mut modal = ApprovalModal::new();
        let t0 = Instant::now();
        modal.enqueue_at(pending, t0);

        let text = render_modal(&modal, 90, 24);
        assert!(text.contains("DANGER WARNING"), "{text}");
        assert!(!text.contains("[p] Allow prefix"), "{text}");

        // Pressing p or 3 when prefix is disallowed is a no-op.
        let past = t0 + Duration::from_millis(350);
        assert!(
            modal
                .handle_key_at(key(KeyCode::Char('p')), past)
                .outcome
                .is_none()
        );
        assert!(
            modal
                .handle_key_at(key(KeyCode::Char('3')), past)
                .outcome
                .is_none()
        );

        // Pressing 4 or Esc denies.
        assert!(
            modal
                .handle_key_at(key(KeyCode::Char('4')), past)
                .outcome
                .is_some()
        );
        assert_eq!(handle.join().unwrap(), ApprovalDecision::Reject);
    }

    #[test]
    fn question_modal_selects_option_or_free_text_or_declines() {
        let (approver, rx) = channel_approver();
        let prompt = QuestionPrompt {
            question: "Which storage backend?".into(),
            options: vec![
                QuestionOption {
                    label: "SQLite".into(),
                    description: "Embedded local DB".into(),
                },
                QuestionOption {
                    label: "Postgres".into(),
                    description: "Network DB".into(),
                },
            ],
            allow_freeform: true,
        };
        let p2 = prompt.clone();
        let handle = std::thread::spawn(move || approver.ask_question(&p2));
        let pending = rx.recv().unwrap();
        let mut modal = ApprovalModal::new();
        modal.enqueue(pending);

        let text = render_modal(&modal, 80, 20);
        assert!(text.contains("Which storage backend?"), "{text}");
        assert!(text.contains("SQLite"), "{text}");
        assert!(text.contains("Postgres"), "{text}");

        // Navigate with Ctrl+P / Ctrl+N / 'j' and submit.
        modal.handle_key(key(KeyCode::Char('j')));
        modal.handle_key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL));
        modal.handle_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL));
        modal.handle_key(key(KeyCode::Enter));
        assert_eq!(
            handle.join().unwrap(),
            QuestionReply::Answered(QuestionResponse {
                selected: vec!["Postgres".into()],
                text: None,
                declined: false,
            })
        );

        // Freeform mode via [f] / Tab.
        let (approver2, rx2) = channel_approver();
        let p3 = prompt.clone();
        let handle2 = std::thread::spawn(move || approver2.ask_question(&p3));
        let mut modal2 = ApprovalModal::new();
        modal2.enqueue(rx2.recv().unwrap());
        modal2.handle_key(key(KeyCode::Char('f')));
        for c in "DuckDB".chars() {
            modal2.handle_key(key(KeyCode::Char(c)));
        }
        modal2.handle_key(key(KeyCode::Enter));
        assert_eq!(
            handle2.join().unwrap(),
            QuestionReply::Answered(QuestionResponse {
                selected: Vec::new(),
                text: Some("DuckDB".into()),
                declined: false,
            })
        );

        // Esc declines.
        let (approver3, rx3) = channel_approver();
        let handle3 = std::thread::spawn(move || approver3.ask_question(&prompt));
        let mut modal3 = ApprovalModal::new();
        modal3.enqueue(rx3.recv().unwrap());
        modal3.handle_key(key(KeyCode::Esc));
        assert_eq!(handle3.join().unwrap(), QuestionReply::Declined);
    }

    #[test]
    fn elicitation_modal_builds_schema_json_and_handles_cancel_decline() {
        let (approver, rx) = channel_approver();
        let req = ElicitationRequest::Form {
            server: "linear".into(),
            message: "Provide ticket metadata".into(),
            requested_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "count": { "type": "integer", "default": 2 },
                    "title": { "type": "string" }
                },
                "required": ["title"]
            }),
        };
        let req2 = req.clone();
        let handle = std::thread::spawn(move || approver.elicit(&req2));
        let mut modal = ApprovalModal::new();
        modal.enqueue(rx.recv().unwrap());

        let rendered = render_modal(&modal, 84, 24);
        assert!(rendered.contains("linear"), "{rendered}");
        assert!(rendered.contains("Provide ticket metadata"), "{rendered}");
        assert!(rendered.contains("title*"), "{rendered}");

        // Ctrl+N/Ctrl+P navigate stops, and BackTab while editing field 0 wraps to action bar.
        modal.handle_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL));
        modal.handle_key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL));
        modal.handle_key(key(KeyCode::Enter));
        modal.handle_key(key(KeyCode::BackTab));
        assert!(matches!(
            modal.current.as_ref().map(|(_, s)| s),
            Some(ApprovalState::Elicitation(st)) if st.focus == 2 && !st.editing
        ));
        modal.handle_key(key(KeyCode::Tab));

        // Accepting before filling required field fails validation and opens field edit.
        let early = modal.handle_key(key(KeyCode::Char('a')));
        assert!(early.outcome.is_none());
        assert!(modal.is_open());

        // Type into `title` (focused by validation jump), commit with Enter, then accept with 'a'.
        for c in "Bug fix".chars() {
            modal.handle_key(key(KeyCode::Char(c)));
        }
        modal.handle_key(key(KeyCode::Enter));
        let res = modal.handle_key(key(KeyCode::Char('a')));
        assert!(res.outcome.is_some());
        let resp = handle.join().unwrap();
        assert_eq!(
            resp,
            ElicitationResponse::accept(Some(serde_json::json!({
                "count": 2,
                "title": "Bug fix"
            })))
        );

        // URL elicitation decline and cancel.
        let (approver_u, rx_u) = channel_approver();
        let url_req = ElicitationRequest::Url {
            server: "github".into(),
            message: "Authorize OAuth".into(),
            url: "https://example.com/auth".into(),
            elicitation_id: "el_1".into(),
        };
        let handle_u = std::thread::spawn(move || approver_u.elicit(&url_req));
        let mut modal_u = ApprovalModal::new();
        modal_u.enqueue(rx_u.recv().unwrap());
        let txt_u = render_modal(&modal_u, 80, 20);
        assert!(txt_u.contains("https://example.com/auth"), "{txt_u}");
        modal_u.handle_key(key(KeyCode::Esc));
        assert_eq!(handle_u.join().unwrap(), ElicitationResponse::cancel());
    }

    #[test]
    fn ctrl_c_rejects_queued_asks_and_tiny_terminal_does_not_panic() {
        let (approver, rx) = channel_approver();
        let a1 = approver.clone();
        let h1 = std::thread::spawn(move || {
            a1.ask_permission(&PermissionRequest::new("bash", "echo 1", None))
        });
        let a2 = approver;
        let h2 = std::thread::spawn(move || {
            a2.ask_question(&QuestionPrompt {
                question: "Continue?".into(),
                options: Vec::new(),
                allow_freeform: false,
            })
        });
        let p1 = rx.recv().unwrap();
        let p2 = rx.recv().unwrap();
        let mut modal = ApprovalModal::new();
        modal.enqueue(p1);
        modal.enqueue(p2);
        assert_eq!(modal.queue_len(), 1);

        // Rendering on tiny 4x2 terminal must not panic.
        let _ = render_modal(&modal, 4, 2);

        let res = modal.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert!(res.outcome.as_ref().is_some_and(|o| o.cancel_run));
        assert!(!modal.is_open());
        assert_eq!(modal.queue_len(), 0);
        assert_eq!(h1.join().unwrap(), ApprovalDecision::Reject);
        assert_eq!(h2.join().unwrap(), QuestionReply::Declined);
    }

    #[test]
    fn elicitation_raw_json_mode_and_question_restricted_freeform() {
        let (approver, rx) = channel_approver();
        let req = ElicitationRequest::Form {
            server: "srv".into(),
            message: "Send JSON".into(),
            requested_schema: serde_json::json!({}),
        };
        let handle = std::thread::spawn(move || approver.elicit(&req));
        let mut modal = ApprovalModal::new();
        modal.enqueue(rx.recv().unwrap());

        modal.handle_key(key(KeyCode::F(2)));
        modal.handle_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL));
        for c in r#"{"ok":true}"#.chars() {
            modal.handle_key(key(KeyCode::Char(c)));
        }
        modal.handle_key(key(KeyCode::Enter));
        assert_eq!(
            handle.join().unwrap(),
            ElicitationResponse::accept(Some(serde_json::json!({"ok": true})))
        );

        let (approver_q, rx_q) = channel_approver();
        let prompt = QuestionPrompt {
            question: "Pick".into(),
            options: vec![QuestionOption {
                label: "Only".into(),
                description: String::new(),
            }],
            allow_freeform: false,
        };
        let handle_q = std::thread::spawn(move || approver_q.ask_question(&prompt));
        let mut modal_q = ApprovalModal::new();
        modal_q.enqueue(rx_q.recv().unwrap());
        // f and Tab must NOT enter freeform when allow_freeform is false.
        modal_q.handle_key(key(KeyCode::Char('f')));
        modal_q.handle_key(key(KeyCode::Tab));
        modal_q.handle_key(key(KeyCode::Enter));
        assert_eq!(
            handle_q.join().unwrap(),
            QuestionReply::Answered(QuestionResponse {
                selected: vec!["Only".into()],
                text: None,
                declined: false,
            })
        );
    }

    #[test]
    fn question_option_enter_clears_and_ignores_stale_freeform_buffer() {
        let (approver, rx) = channel_approver();
        let prompt = QuestionPrompt {
            question: "Deploy target?".into(),
            options: vec![
                QuestionOption {
                    label: "Staging".into(),
                    description: String::new(),
                },
                QuestionOption {
                    label: "Production".into(),
                    description: String::new(),
                },
            ],
            allow_freeform: true,
        };
        let handle = std::thread::spawn(move || approver.ask_question(&prompt));
        let mut modal = ApprovalModal::new();
        modal.enqueue(rx.recv().unwrap());

        // Enter freeform, type text, switch back to options with Tab, pick option 2.
        modal.handle_key(key(KeyCode::Char('f')));
        for c in "canary".chars() {
            modal.handle_key(key(KeyCode::Char(c)));
        }
        modal.handle_key(key(KeyCode::Tab));
        modal.handle_key(key(KeyCode::Char('j')));
        modal.handle_key(key(KeyCode::Enter));
        assert_eq!(
            handle.join().unwrap(),
            QuestionReply::Answered(QuestionResponse {
                selected: vec!["Production".into()],
                text: None,
                declined: false,
            })
        );
    }

    #[test]
    fn dangerous_permission_omits_always_hint_and_draws_right_border_on_warning_box() {
        let (approver, rx) = channel_approver();
        let handle = std::thread::spawn(move || {
            let req = PermissionRequest::new("bash", "rm -rf /tmp/something", None);
            approver.ask_permission(&req)
        });
        let mut modal = ApprovalModal::new();
        let t0 = Instant::now();
        modal.enqueue_at(rx.recv().unwrap(), t0);

        let hint = modal.footer_hint().unwrap();
        assert!(!hint.contains("always"), "{hint}");

        let rows = render_rows(&modal, 90, 24);
        let text = rows.join("\n");
        assert!(!text.contains("2 always"), "{text}");
        let top_warn = rows.iter().find(|r| r.contains("DANGER WARNING")).unwrap();
        let bot_warn = rows.iter().find(|r| r.contains("└──────")).unwrap();
        assert!(top_warn.contains('┐'), "{top_warn}");
        assert!(bot_warn.contains('┘'), "{bot_warn}");

        modal.handle_key_at(key(KeyCode::Char('4')), t0 + Duration::from_millis(350));
        assert_eq!(handle.join().unwrap(), ApprovalDecision::Reject);
    }

    #[test]
    fn allow_prefix_summary_formats_action_then_prefix_in_parens() {
        let (approver, rx) = channel_approver();
        let handle = std::thread::spawn(move || {
            let req = PermissionRequest::new("bash", "cargo test --all", None);
            approver.ask_permission(&req)
        });
        let mut modal = ApprovalModal::new();
        let t0 = Instant::now();
        modal.enqueue_at(rx.recv().unwrap(), t0);

        let res = modal.handle_key_at(key(KeyCode::Char('p')), t0 + Duration::from_millis(350));
        assert_eq!(
            res.outcome.unwrap().summary,
            "allowed prefix: bash (cargo test)"
        );
        assert!(matches!(
            handle.join().unwrap(),
            ApprovalDecision::AllowPrefix(_)
        ));
    }

    #[test]
    fn bash_unsandboxed_modal_displays_prompt_and_retries_once_or_denies() {
        let (approver, rx) = channel_approver();
        let handle = std::thread::spawn(move || {
            let req = PermissionRequest::new(
                "bash_unsandboxed",
                "npm test",
                Some("Retry unsandboxed?\nhint: OS sandbox blocked operation"),
            );
            approver.ask_permission(&req)
        });
        let mut modal = ApprovalModal::new();
        let t0 = Instant::now();
        modal.enqueue_at(rx.recv().unwrap(), t0);

        let hint = modal.footer_hint().unwrap();
        assert_eq!(hint, "a/1 retry unsandboxed · d/4/Esc deny");

        let rendered = render_modal(&modal, 90, 24);
        assert!(rendered.contains("Sandbox Retry"), "{rendered}");
        assert!(
            rendered.contains("Sandbox blocked command: retry unsandboxed?"),
            "{rendered}"
        );
        assert!(rendered.contains("Command: npm test"), "{rendered}");
        assert!(
            rendered.contains("hint: OS sandbox blocked operation"),
            "{rendered}"
        );
        assert!(rendered.contains("[a] Retry unsandboxed"), "{rendered}");
        assert!(rendered.contains("[d] Deny"), "{rendered}");
        assert!(!rendered.contains("[A] Always"), "{rendered}");

        let past = t0 + Duration::from_millis(350);
        // 'A' / '2' and 'p' / '3' are disabled on one-shot unsandboxed retries.
        assert!(
            modal
                .handle_key_at(key(KeyCode::Char('A')), past)
                .outcome
                .is_none()
        );
        assert!(
            modal
                .handle_key_at(key(KeyCode::Char('2')), past)
                .outcome
                .is_none()
        );
        assert!(modal.is_open());

        let res = modal.handle_key_at(key(KeyCode::Char('1')), past);
        let outcome = res.outcome.unwrap();
        assert_eq!(outcome.summary, "retrying unsandboxed: npm test");
        assert!(!outcome.rejected);
        assert!(outcome.remember.is_none());
        assert_eq!(handle.join().unwrap(), ApprovalDecision::Once);

        // Esc / 'd' denies cleanly.
        let (approver2, rx2) = channel_approver();
        let handle2 = std::thread::spawn(move || {
            let req = PermissionRequest::new(
                "bash_unsandboxed",
                "curl https://example.com",
                Some("Retry unsandboxed?\nhint: network blocked"),
            );
            approver2.ask_permission(&req)
        });
        let mut modal2 = ApprovalModal::new();
        modal2.enqueue_at(rx2.recv().unwrap(), t0);
        let deny_res = modal2.handle_key_at(key(KeyCode::Esc), past);
        let deny_outcome = deny_res.outcome.unwrap();
        assert!(deny_outcome.rejected);
        assert_eq!(
            deny_outcome.summary,
            "denied unsandboxed retry: curl https://example.com"
        );
        assert_eq!(handle2.join().unwrap(), ApprovalDecision::Reject);
    }

    #[test]
    fn mcp_trust_always_renders_trusted_mcp_note_and_skips_config_rule_persist() {
        let (approver, rx) = channel_approver();
        let handle = std::thread::spawn(move || {
            let req = PermissionRequest::new(
                "mcp_trust",
                "proj-mcp",
                Some("command: npx -y @acme/mcp-server"),
            );
            approver.ask_permission(&req)
        });
        let mut modal = ApprovalModal::new();
        let t0 = Instant::now();
        modal.enqueue_at(rx.recv().unwrap(), t0);

        let rendered = render_modal(&modal, 90, 24);
        assert!(
            rendered.contains("always saves this server approval hash to trusted_mcp.json"),
            "{rendered}"
        );

        let past = t0 + Duration::from_millis(350);
        let res = modal.handle_key_at(key(KeyCode::Char('A')), past);
        let outcome = res.outcome.expect("outcome");
        assert_eq!(outcome.summary, "always trusted MCP server: proj-mcp");
        assert!(outcome.remember.is_none());
        assert!(!outcome.rejected);
        assert_eq!(handle.join().unwrap(), ApprovalDecision::Always);
    }

    #[test]
    fn approval_modal_scrolls_long_preview_and_rejects_with_feedback() {
        let preview = (1..=30)
            .map(|i| format!("line-{i:02}: echo step-{i}"))
            .collect::<Vec<_>>()
            .join("\n");
        let (approver, rx) = channel_approver();
        let handle = std::thread::spawn(move || {
            let req = PermissionRequest::new("bash", "script.sh", Some(&preview));
            approver.ask_permission(&req)
        });
        let mut modal = ApprovalModal::new();
        let t0 = Instant::now();
        modal.enqueue_at(rx.recv().unwrap(), t0);

        let top = render_modal(&modal, 90, 22);
        assert!(top.contains("line-01: echo step-1"), "{top}");
        assert!(!top.contains("line-30: echo step-30"), "{top}");
        assert!(top.contains("lines 1-"), "{top}");

        let past = t0 + Duration::from_millis(350);
        modal.handle_key_at(
            KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL),
            past,
        );
        let mid = render_modal(&modal, 90, 22);
        assert!(mid.contains("lines 2-"), "{mid}");
        modal.handle_key_at(
            KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL),
            past,
        );
        let back_top = render_modal(&modal, 90, 22);
        assert!(back_top.contains("lines 1-"), "{back_top}");

        modal.handle_key_at(key(KeyCode::End), past);
        let bottom = render_modal(&modal, 90, 22);
        assert!(bottom.contains("line-30: echo step-30"), "{bottom}");
        assert!(bottom.contains("/35"), "{bottom}");

        // Enter feedback mode via 'f', edit mid-string, and submit with Enter.
        assert!(
            modal
                .handle_key_at(key(KeyCode::Char('f')), past)
                .outcome
                .is_none()
        );
        for c in "use cargo tst".chars() {
            modal.handle_key_at(key(KeyCode::Char(c)), past);
        }
        modal.handle_key_at(key(KeyCode::Left), past);
        modal.handle_key_at(key(KeyCode::Left), past);
        modal.handle_key_at(key(KeyCode::Char('e')), past);
        let fb_render = render_modal(&modal, 90, 22);
        assert!(fb_render.contains("Feedback>"), "{fb_render}");
        assert!(fb_render.contains("use cargo te▏st"), "{fb_render}");

        let res = modal.handle_key_at(key(KeyCode::Enter), past);
        let outcome = res.outcome.expect("deny-with-feedback outcome");
        assert!(outcome.rejected);
        assert!(
            outcome.summary.contains("use cargo test"),
            "{}",
            outcome.summary
        );
        assert_eq!(
            handle.join().unwrap(),
            ApprovalDecision::RejectWithFeedback("use cargo test".into())
        );
    }

    #[test]
    fn text_field_supports_emacs_navigation_and_word_edits() {
        let ctrl = |c: char| KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL);
        let alt = |code: KeyCode| KeyEvent::new(code, KeyModifiers::ALT);
        let mut field = TextField::with_text("alpha 界beta gamma");

        // Ctrl+B / Alt+B / Alt+Left / Alt+F / Alt+Right / Ctrl+F / Ctrl+K / Ctrl+D / Ctrl+H.
        assert!(field.handle_key(alt(KeyCode::Char('b'))));
        assert!(field.handle_key(alt(KeyCode::Left)));
        assert_eq!(field.cursor, 6); // start of "界beta"
        assert!(field.handle_key(ctrl('f')));
        assert_eq!(field.cursor, 7);
        assert!(field.handle_key(ctrl('b')));
        assert_eq!(field.cursor, 6);
        assert!(field.handle_key(ctrl('d')));
        assert_eq!(field.text, "alpha beta gamma");
        assert!(field.handle_key(alt(KeyCode::Right)));
        assert_eq!(field.cursor, 11); // start of "gamma"
        assert!(field.handle_key(ctrl('k')));
        assert_eq!(field.text, "alpha beta ");
        assert!(field.handle_key(ctrl('h')));
        assert_eq!(field.text, "alpha beta");
        assert!(field.handle_key(ctrl('w')));
        assert_eq!(field.text, "alpha ");
        assert!(field.handle_key(ctrl('a')));
        assert!(field.handle_key(alt(KeyCode::Char('f'))));
        assert_eq!(field.cursor, 6);
        assert!(field.handle_key(ctrl('u')));
        assert_eq!(field.text, "");
    }

    #[test]
    fn approval_modal_handle_paste_routes_into_active_fields_and_sanitizes() {
        let mut closed = ApprovalModal::new();
        assert!(!closed.handle_paste("ignored"));

        // 1. PermissionModalState: ignored until feedback_active, then inserts sanitized paste.
        let (approver_p, rx_p) = channel_approver();
        let handle_p = std::thread::spawn(move || {
            let req = PermissionRequest::new("bash", "echo hi", None);
            approver_p.ask_permission(&req)
        });
        let mut modal_p = ApprovalModal::new();
        let t0 = Instant::now();
        modal_p.enqueue_at(rx_p.recv().unwrap(), t0);
        assert!(!modal_p.handle_paste("should not paste yet"));

        let past = t0 + Duration::from_millis(350);
        modal_p.handle_key_at(key(KeyCode::Char('f')), past);
        // Empty after stripping newline/escape sequences does not modify field.
        assert!(!modal_p.handle_paste("\r\n\x1b[31m\x1b[0m\t"));
        assert!(modal_p.handle_paste("use --locked\r\nplease\x1b[31m!\x1b[0m"));
        let res_p = modal_p.handle_key_at(key(KeyCode::Enter), past);
        assert!(res_p.outcome.is_some());
        assert_eq!(
            handle_p.join().unwrap(),
            ApprovalDecision::RejectWithFeedback("use --lockedplease!".into())
        );

        // 2. QuestionState: ignored when choosing options, pastes into freeform input.
        let (approver_q, rx_q) = channel_approver();
        let prompt = QuestionPrompt {
            question: "Target crate?".into(),
            options: vec![QuestionOption {
                label: "freedas-tui".into(),
                description: "".into(),
            }],
            allow_freeform: true,
        };
        let handle_q = std::thread::spawn(move || approver_q.ask_question(&prompt));
        let mut modal_q = ApprovalModal::new();
        modal_q.enqueue(rx_q.recv().unwrap());
        assert!(!modal_q.handle_paste("ignored in option mode"));
        modal_q.handle_key(key(KeyCode::Char('f')));
        assert!(modal_q.handle_paste("freedas-core\n"));
        modal_q.handle_key(key(KeyCode::Enter));
        assert_eq!(
            handle_q.join().unwrap(),
            QuestionReply::Answered(QuestionResponse {
                selected: Vec::new(),
                text: Some("freedas-core".into()),
                declined: false,
            })
        );

        // 3. ElicitationState: ignored when not editing, pastes into active field or raw JSON.
        let (approver_e, rx_e) = channel_approver();
        let req_e = ElicitationRequest::Form {
            server: "srv".into(),
            message: "Fill form".into(),
            requested_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "note": { "type": "string" }
                },
                "required": ["note"]
            }),
        };
        let handle_e = std::thread::spawn(move || approver_e.elicit(&req_e));
        let mut modal_e = ApprovalModal::new();
        modal_e.enqueue(rx_e.recv().unwrap());
        assert!(!modal_e.handle_paste("not editing yet"));
        modal_e.handle_key(key(KeyCode::Enter));
        assert!(modal_e.handle_paste("line1\r\nline2"));
        modal_e.handle_key(key(KeyCode::Enter));
        modal_e.handle_key(key(KeyCode::Char('a')));
        assert_eq!(
            handle_e.join().unwrap(),
            ElicitationResponse::accept(Some(serde_json::json!({ "note": "line1line2" })))
        );

        // 4. ElicitationState raw JSON mode.
        let (approver_r, rx_r) = channel_approver();
        let req_r = ElicitationRequest::Form {
            server: "srv".into(),
            message: "Raw JSON".into(),
            requested_schema: serde_json::json!({}),
        };
        let handle_r = std::thread::spawn(move || approver_r.elicit(&req_r));
        let mut modal_r = ApprovalModal::new();
        modal_r.enqueue(rx_r.recv().unwrap());
        modal_r.handle_key(key(KeyCode::F(2)));
        modal_r.handle_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL));
        assert!(modal_r.handle_paste(r#"{"k":"v"}"#));
        modal_r.handle_key(key(KeyCode::Enter));
        assert_eq!(
            handle_r.join().unwrap(),
            ElicitationResponse::accept(Some(serde_json::json!({ "k": "v" })))
        );
    }
}
