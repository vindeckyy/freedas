/// The largest draft the composer keeps. A prompt is a prompt: a paste of
/// megabytes must not make every frame re-wrap the whole text.
pub(crate) const MAX_COMPOSER_CHARS: usize = 100_000;

#[derive(Default)]
pub(crate) struct Composer {
    text: String,
    cursor: usize,
    cursor_byte: usize,
    char_len: usize,
    desired_col: Option<usize>,
    undo: Vec<(String, usize)>,
    redo: Vec<(String, usize)>,
}

impl Composer {
    fn sync_cursor_cache(&mut self) {
        self.char_len = if self.text.is_ascii() {
            self.text.len()
        } else {
            self.text.chars().count()
        };
        self.cursor = self.cursor.min(self.char_len);
        self.cursor_byte = self.compute_byte_idx(self.cursor);
        self.desired_col = None;
    }

    fn set_cursor(&mut self, char_idx: usize) {
        let next = char_idx.min(self.char_len);
        self.cursor_byte = self.byte_idx(next);
        self.cursor = next;
        self.desired_col = None;
    }

    fn compute_byte_idx(&self, char_idx: usize) -> usize {
        if self.char_len == self.text.len() {
            return char_idx.min(self.text.len());
        }
        self.text
            .char_indices()
            .nth(char_idx)
            .map_or(self.text.len(), |(i, _)| i)
    }

    fn snapshot(&mut self) {
        if self.undo.len() >= 64 {
            self.undo.remove(0);
        }
        self.undo.push((self.text.clone(), self.cursor));
        self.redo.clear();
    }

    /// Push a snapshot only if the draft differs from the top of the undo stack.
    pub(crate) fn checkpoint(&mut self) {
        if self
            .undo
            .last()
            .is_some_and(|(t, _)| t.as_str() == self.text.as_str())
        {
            return;
        }
        self.snapshot();
    }

    pub(crate) fn undo_edit(&mut self) -> bool {
        if let Some((prev, cur)) = self.undo.pop() {
            if self.redo.len() >= 64 {
                self.redo.remove(0);
            }
            self.redo.push((self.text.clone(), self.cursor));
            self.text = prev;
            self.cursor = cur;
            self.sync_cursor_cache();
            true
        } else {
            false
        }
    }

    pub(crate) fn redo_edit(&mut self) -> bool {
        if let Some((next, cur)) = self.redo.pop() {
            if self.undo.len() >= 64 {
                self.undo.remove(0);
            }
            self.undo.push((self.text.clone(), self.cursor));
            self.text = next;
            self.cursor = cur;
            self.sync_cursor_cache();
            true
        } else {
            false
        }
    }

    pub(crate) fn word_forward(&mut self) {
        let mut step = 0usize;
        let mut iter = self.text[self.cursor_byte..].chars().peekable();
        while iter.peek().is_some_and(|ch| !ch.is_whitespace()) {
            iter.next();
            step += 1;
        }
        while iter.peek().is_some_and(|ch| ch.is_whitespace()) {
            iter.next();
            step += 1;
        }
        self.set_cursor(self.cursor + step);
    }

    pub(crate) fn word_backward(&mut self) {
        let mut step = 0usize;
        let mut iter = self.text[..self.cursor_byte].chars().rev().peekable();
        while iter.peek().is_some_and(|ch| ch.is_whitespace()) {
            iter.next();
            step += 1;
        }
        while iter.peek().is_some_and(|ch| !ch.is_whitespace()) {
            iter.next();
            step += 1;
        }
        self.set_cursor(self.cursor.saturating_sub(step));
    }

    pub(crate) fn delete_word_forward(&mut self) {
        let chars: Vec<char> = self.text.chars().collect();
        let start = self.cursor.min(chars.len());
        let mut end = start;
        while end < chars.len() && !chars[end].is_whitespace() {
            end += 1;
        }
        while end < chars.len() && chars[end].is_whitespace() {
            end += 1;
        }
        if end > start {
            self.snapshot();
            let (from, to) = (self.byte_idx(start), self.byte_idx(end));
            self.text.replace_range(from..to, "");
            self.char_len -= end - start;
            self.cursor = start;
            self.cursor_byte = from;
        }
        self.desired_col = None;
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn text_before_cursor(&self) -> &str {
        &self.text[..self.cursor_byte]
    }

    /// Reclaim up to `count` chars immediately before the cursor (used by `PasteBurst` retro-capture).
    pub(crate) fn take_chars_before_cursor(&mut self, count: usize) -> String {
        if count == 0 || self.cursor == 0 {
            return String::new();
        }
        let end = self.cursor.min(self.char_len);
        let start = end.saturating_sub(count);
        let (from, to) = (self.byte_idx(start), self.byte_idx(end));
        let taken = self.text[from..to].to_string();
        self.text.replace_range(from..to, "");
        self.char_len -= end - start;
        self.cursor = start;
        self.cursor_byte = from;
        self.desired_col = None;
        taken
    }

    pub(crate) fn cursor(&self) -> usize {
        self.cursor
    }

    pub(crate) fn set(&mut self, text: impl Into<String>) {
        self.snapshot();
        self.text = text.into();
        self.char_len = if self.text.is_ascii() {
            self.text.len()
        } else {
            self.text.chars().count()
        };
        self.cursor = self.char_len;
        self.cursor_byte = self.text.len();
        self.desired_col = None;
    }

    pub(crate) fn clear(&mut self) {
        if !self.text.is_empty() {
            self.snapshot();
        }
        self.text.clear();
        self.cursor = 0;
        self.cursor_byte = 0;
        self.char_len = 0;
        self.desired_col = None;
    }

    /// Replace the char range `start..end`; the cursor lands after the insert.
    pub(crate) fn replace_range(&mut self, start: usize, end: usize, text: &str) {
        let total = self.char_len;
        let start = start.min(total);
        let end = end.clamp(start, total);
        let (from, to) = (self.byte_idx(start), self.byte_idx(end));
        let added = if text.is_ascii() {
            text.len()
        } else {
            text.chars().count()
        };
        self.text.replace_range(from..to, text);
        self.char_len = self.char_len - (end - start) + added;
        self.cursor = start + added;
        self.cursor_byte = from + text.len();
        self.desired_col = None;
    }

    /// Delete the char range `start..end` as one undoable edit, placing cursor at `start`.
    pub(crate) fn delete_range(&mut self, start: usize, end: usize) {
        let total = self.char_len;
        let start = start.min(total);
        let end = end.clamp(start, total);
        if start == end {
            return;
        }
        self.snapshot();
        let (from, to) = (self.byte_idx(start), self.byte_idx(end));
        self.text.replace_range(from..to, "");
        self.char_len -= end - start;
        self.cursor = start;
        self.cursor_byte = from;
        self.desired_col = None;
    }

    pub(crate) fn take_trimmed(&mut self) -> String {
        let out = self.text.trim().to_string();
        self.clear();
        out
    }

    /// Move cursor one visual row up (handling both hard newlines and soft-wrapped lines),
    /// preserving preferred display column across ragged lines. Returns `false` if on row 0.
    pub(crate) fn move_visual_up(&mut self, width: usize) -> bool {
        self.move_visual_vertical(width, -1)
    }

    /// Move cursor one visual row down (handling both hard newlines and soft-wrapped lines),
    /// preserving preferred display column across ragged lines. Returns `false` if on the last row.
    pub(crate) fn move_visual_down(&mut self, width: usize) -> bool {
        self.move_visual_vertical(width, 1)
    }

    fn move_visual_vertical(&mut self, width: usize, delta: isize) -> bool {
        let rows = visual_rows(&self.text, width);
        if rows.len() <= 1 {
            return false;
        }
        let cur_row = rows
            .iter()
            .position(|r| {
                if r.hard_break {
                    self.cursor >= r.start_char && self.cursor <= r.end_char
                } else {
                    self.cursor >= r.start_char && self.cursor < r.end_char
                }
            })
            .unwrap_or(rows.len() - 1);
        let target_row_idx = if delta < 0 {
            if cur_row == 0 {
                return false;
            }
            cur_row - 1
        } else if cur_row + 1 >= rows.len() {
            return false;
        } else {
            cur_row + 1
        };

        let cur_start_byte = self.byte_idx(rows[cur_row].start_char);
        let cur_col: usize = self.text[cur_start_byte..self.cursor_byte]
            .chars()
            .map(|ch| ch.width().unwrap_or(1).max(1))
            .sum();
        let target_col = self.desired_col.unwrap_or(cur_col);

        let target = rows[target_row_idx];
        let max_char = if target.hard_break {
            target.end_char
        } else {
            target.end_char.saturating_sub(1).max(target.start_char)
        };
        let target_start_byte = self.byte_idx(target.start_char);
        let mut pos = target.start_char;
        let mut byte_pos = target_start_byte;
        let mut used = 0usize;
        for ch in self.text[target_start_byte..].chars() {
            if pos >= max_char {
                break;
            }
            let w = ch.width().unwrap_or(1).max(1);
            if used + w > target_col {
                break;
            }
            used += w;
            pos += 1;
            byte_pos += ch.len_utf8();
        }
        self.cursor = pos;
        self.cursor_byte = byte_pos;
        self.desired_col = Some(target_col);
        true
    }

    /// Move cursor one logical line up, preserving column offset when possible.
    /// Returns `false` if already on the first logical line.
    #[allow(dead_code)]
    pub(crate) fn move_line_up(&mut self) -> bool {
        let start = self.line_start();
        if start == 0 {
            return false;
        }
        let col = self.cursor.saturating_sub(start);
        let target_col = self.desired_col.unwrap_or(col);
        let prev_end = start - 1;
        let prev_byte_end = self.byte_idx(prev_end);
        let prev_start = match self.text[..prev_byte_end].rfind('\n') {
            Some(i) => self.text[..=i].chars().count(),
            None => 0,
        };
        let prev_len = prev_end.saturating_sub(prev_start);
        self.set_cursor(prev_start + target_col.min(prev_len));
        self.desired_col = Some(target_col);
        true
    }

    /// Move cursor one logical line down, preserving column offset when possible.
    /// Returns `false` if already on the last logical line.
    #[allow(dead_code)]
    pub(crate) fn move_line_down(&mut self) -> bool {
        let end = self.line_end();
        let total = self.char_count();
        if end >= total {
            return false;
        }
        let start = self.line_start();
        let col = self.cursor.saturating_sub(start);
        let target_col = self.desired_col.unwrap_or(col);
        let next_start = end + 1;
        let next_byte_start = self.byte_idx(next_start);
        let next_end = match self.text[next_byte_start..].find('\n') {
            Some(i) => self.text[..next_byte_start + i].chars().count(),
            None => total,
        };
        let next_len = next_end.saturating_sub(next_start);
        self.set_cursor(next_start + target_col.min(next_len));
        self.desired_col = Some(target_col);
        true
    }

    #[allow(dead_code)]
    pub(crate) fn is_multiline(&self) -> bool {
        self.text.contains('\n')
    }

    pub(crate) fn insert_char(&mut self, c: char) {
        if c == '\n' || c.is_whitespace() {
            self.checkpoint();
        } else if self.undo.is_empty() {
            self.snapshot();
        }
        let at = self.cursor_byte;
        self.text.insert(at, c);
        self.cursor += 1;
        self.cursor_byte += c.len_utf8();
        self.char_len += 1;
        self.desired_col = None;
    }

    /// A draft is a prompt, not a file: the composer keeps a bounded
    /// length so a large paste cannot make every frame re-wrap megabytes of
    /// text.
    pub(crate) fn insert_str(&mut self, s: &str) {
        let room = MAX_COMPOSER_CHARS.saturating_sub(self.char_len);
        if room == 0 {
            return;
        }
        self.snapshot();
        let s: String = s.chars().take(room).collect();
        let added = if s.is_ascii() {
            s.len()
        } else {
            s.chars().count()
        };
        let at = self.cursor_byte;
        self.text.insert_str(at, &s);
        self.cursor += added;
        self.cursor_byte += s.len();
        self.char_len += added;
        self.desired_col = None;
    }

    pub(crate) fn newline(&mut self) {
        self.insert_char('\n');
    }

    pub(crate) fn backspace(&mut self) {
        if self.cursor == 0 {
            self.desired_col = None;
            return;
        }
        self.checkpoint();
        let Some(ch) = self.text[..self.cursor_byte].chars().next_back() else {
            return;
        };
        let from = self.cursor_byte - ch.len_utf8();
        self.text.replace_range(from..self.cursor_byte, "");
        self.cursor -= 1;
        self.cursor_byte = from;
        self.char_len -= 1;
        self.desired_col = None;
    }

    pub(crate) fn delete(&mut self) {
        if self.cursor >= self.char_len {
            self.desired_col = None;
            return;
        }
        self.checkpoint();
        let Some(ch) = self.text[self.cursor_byte..].chars().next() else {
            return;
        };
        let to = self.cursor_byte + ch.len_utf8();
        self.text.replace_range(self.cursor_byte..to, "");
        self.char_len -= 1;
        self.desired_col = None;
    }

    pub(crate) fn left(&mut self) {
        self.desired_col = None;
        if self.cursor == 0 {
            return;
        }
        if let Some(ch) = self.text[..self.cursor_byte].chars().next_back() {
            self.cursor -= 1;
            self.cursor_byte -= ch.len_utf8();
        }
    }

    pub(crate) fn right(&mut self) {
        self.desired_col = None;
        if self.cursor >= self.char_len {
            return;
        }
        if let Some(ch) = self.text[self.cursor_byte..].chars().next() {
            self.cursor += 1;
            self.cursor_byte += ch.len_utf8();
        }
    }

    pub(crate) fn home(&mut self) {
        let start = self.line_start();
        self.set_cursor(start);
    }

    pub(crate) fn end(&mut self) {
        let end = self.line_end();
        self.set_cursor(end);
    }

    pub(crate) fn delete_word(&mut self) {
        let chars: Vec<char> = self.text.chars().collect();
        let mut start = self.cursor.min(chars.len());
        while start > 0 && chars[start - 1].is_whitespace() {
            start -= 1;
        }
        while start > 0 && !chars[start - 1].is_whitespace() {
            start -= 1;
        }
        if start == self.cursor {
            self.desired_col = None;
            return;
        }
        self.snapshot();
        let from = self.byte_idx(start);
        let to = self.cursor_byte;
        self.text.replace_range(from..to, "");
        self.char_len -= self.cursor - start;
        self.cursor = start;
        self.cursor_byte = from;
        self.desired_col = None;
    }

    pub(crate) fn clear_line(&mut self) {
        let start = self.line_start();
        if start < self.cursor {
            self.snapshot();
            let from = self.byte_idx(start);
            let to = self.cursor_byte;
            self.text.replace_range(from..to, "");
            self.char_len -= self.cursor - start;
            self.cursor = start;
            self.cursor_byte = from;
        } else if self.cursor > 0 {
            self.snapshot();
            let Some(ch) = self.text[..self.cursor_byte].chars().next_back() else {
                self.desired_col = None;
                return;
            };
            let from = self.cursor_byte - ch.len_utf8();
            self.text.replace_range(from..self.cursor_byte, "");
            self.cursor -= 1;
            self.cursor_byte = from;
            self.char_len -= 1;
        }
        self.desired_col = None;
    }

    /// Kill from the cursor to the end of the line. At the end of the line
    /// this is a no-op: killing the newline would join the lines.
    pub(crate) fn kill_to_end(&mut self) {
        let end = self.line_end();
        if end > self.cursor {
            self.snapshot();
            let from = self.cursor_byte;
            let to = self.byte_idx(end);
            self.text.replace_range(from..to, "");
            self.char_len -= end - self.cursor;
        }
        self.desired_col = None;
    }

    fn char_count(&self) -> usize {
        self.char_len
    }

    fn byte_idx(&self, char_idx: usize) -> usize {
        if self.char_len == self.text.len() {
            return char_idx.min(self.text.len());
        }
        if char_idx == self.cursor {
            return self.cursor_byte;
        }
        if char_idx >= self.char_len {
            return self.text.len();
        }
        if char_idx > self.cursor {
            self.text[self.cursor_byte..]
                .char_indices()
                .nth(char_idx - self.cursor)
                .map_or(self.text.len(), |(i, _)| self.cursor_byte + i)
        } else if self.cursor - char_idx < char_idx {
            self.text[..self.cursor_byte]
                .char_indices()
                .rev()
                .nth(self.cursor - char_idx - 1)
                .map_or(0, |(i, _)| i)
        } else {
            self.text
                .char_indices()
                .nth(char_idx)
                .map_or(self.text.len(), |(i, _)| i)
        }
    }

    fn line_start(&self) -> usize {
        let at = self.cursor_byte;
        match self.text[..at].rfind('\n') {
            Some(i) => {
                if self.char_len == self.text.len() {
                    i + 1
                } else {
                    self.text[..=i].chars().count()
                }
            }
            None => 0,
        }
    }

    fn line_end(&self) -> usize {
        let at = self.cursor_byte;
        match self.text[at..].find('\n') {
            Some(i) => {
                if self.char_len == self.text.len() {
                    at + i
                } else {
                    self.text[..at + i].chars().count()
                }
            }
            None => self.char_len,
        }
    }
}

#[derive(Clone, Copy)]
struct VisualRow {
    start_char: usize,
    end_char: usize,
    hard_break: bool,
}

fn visual_rows(text: &str, width: usize) -> Vec<VisualRow> {
    let width = width.max(1);
    let mut rows = Vec::new();
    let mut char_idx = 0usize;
    for line in text.split('\n') {
        if line.is_empty() {
            rows.push(VisualRow {
                start_char: char_idx,
                end_char: char_idx,
                hard_break: true,
            });
            char_idx += 1;
            continue;
        }
        let mut row_start = char_idx;
        let mut used = 0usize;
        for ch in line.chars() {
            let w = ch.width().unwrap_or(1).max(1);
            if used + w > width && char_idx > row_start {
                rows.push(VisualRow {
                    start_char: row_start,
                    end_char: char_idx,
                    hard_break: false,
                });
                row_start = char_idx;
                used = 0;
            }
            used += w;
            char_idx += 1;
        }
        rows.push(VisualRow {
            start_char: row_start,
            end_char: char_idx,
            hard_break: true,
        });
        char_idx += 1;
    }
    rows
}

use unicode_width::UnicodeWidthChar;
use unicode_width::UnicodeWidthStr;

pub(crate) fn wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut rows = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            rows.push(String::new());
            continue;
        }
        let mut row = String::new();
        let mut used = 0usize;
        for ch in line.chars() {
            let w = ch.width().unwrap_or(1).max(1);
            // Keep a single wide glyph on an empty row instead of emitting a
            // leading blank row when the pane is one column wide.
            if used + w > width && !row.is_empty() {
                rows.push(std::mem::take(&mut row));
                used = 0;
            }
            row.push(ch);
            used += w;
        }
        rows.push(row);
    }
    rows
}

/// Word-boundary wrapper for modal prose and previews; falls back to character
/// splitting only for individual tokens wider than `width`.
pub(crate) fn wrap_words(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut rows = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            rows.push(String::new());
            continue;
        }
        let indent_chars: String = line.chars().take_while(|c| *c == ' ').collect();
        let indent_w = UnicodeWidthStr::width(indent_chars.as_str());
        let body = &line[indent_chars.len()..];
        if body.is_empty() {
            rows.push(String::new());
            continue;
        }

        let mut row = if indent_w < width {
            indent_chars
        } else {
            String::new()
        };
        let mut used = UnicodeWidthStr::width(row.as_str());
        let mut first_word = true;

        for word in body.split_whitespace() {
            let w = UnicodeWidthStr::width(word);
            if first_word {
                first_word = false;
                if used + w <= width {
                    row.push_str(word);
                    used += w;
                } else if used == 0 {
                    push_broken_word(word, width, &mut row, &mut used, &mut rows);
                } else {
                    rows.push(std::mem::take(&mut row));
                    used = 0;
                    if w <= width {
                        row.push_str(word);
                        used = w;
                    } else {
                        push_broken_word(word, width, &mut row, &mut used, &mut rows);
                    }
                }
            } else if used + 1 + w <= width {
                row.push(' ');
                row.push_str(word);
                used += 1 + w;
            } else {
                rows.push(std::mem::take(&mut row));
                used = 0;
                if w <= width {
                    row.push_str(word);
                    used = w;
                } else {
                    push_broken_word(word, width, &mut row, &mut used, &mut rows);
                }
            }
        }
        if !row.is_empty() {
            rows.push(row);
        }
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
        let w = ch.width().unwrap_or(1).max(1);
        if *used + w > width && !current.is_empty() {
            rows.push(std::mem::take(current));
            *used = 0;
        }
        current.push(ch);
        *used += w;
    }
}

pub(crate) fn wrapped_height(text: &str, width: usize) -> usize {
    wrap(text, width).len()
}

pub(crate) fn cursor_row_col(text: &str, cursor: usize, width: usize) -> (usize, usize) {
    let width = width.max(1);
    let mut row = 0;
    let mut remaining = cursor;
    for line in text.split('\n') {
        let count = line.chars().count();
        if remaining <= count {
            // Same wrapper as the renderer, so the cursor cannot land on a
            // different row than the text it marks.
            let prefix: String = line.chars().take(remaining).collect();
            let rows = wrap(&prefix, width);
            let last = rows.len() - 1;
            let last_width = UnicodeWidthStr::width(rows[last].as_str());
            if remaining == count || last_width < width {
                return (row + last, last_width);
            }
            // The cursor sits exactly at a wrap boundary: it starts the next
            // painted row.
            return (row + rows.len(), 0);
        }
        remaining -= count + 1;
        row += wrap(line, width).len();
    }
    let rows = wrap(text, width);
    let last = rows.len() - 1;
    (last, UnicodeWidthStr::width(rows[last].as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_draft_is_bounded() {
        let mut c = Composer::default();
        c.insert_str(&"x".repeat(MAX_COMPOSER_CHARS * 2));
        assert!(
            c.text().chars().count() <= MAX_COMPOSER_CHARS,
            "the draft grew past the cap"
        );
    }

    #[test]
    fn kill_to_end_at_the_end_of_a_line_keeps_the_newline() {
        let mut c = Composer::default();
        c.set("one\ntwo");
        // The cursor sits at the end of the first line: killing to the end
        // is a no-op, not the deletion of the newline.
        for _ in 0..4 {
            c.left();
        }
        c.kill_to_end();
        assert_eq!(c.text(), "one\ntwo");
        // In the middle of a line it still kills the rest of the line.
        c.set("one two");
        c.home();
        c.right();
        c.kill_to_end();
        assert_eq!(c.text(), "o");
    }

    #[test]
    fn backspace_at_zero_is_noop() {
        let mut c = Composer::default();
        c.backspace();
        assert_eq!(c.text(), "");
        assert_eq!(c.cursor(), 0);
    }

    #[test]
    fn edits_around_multibyte_chars() {
        let mut c = Composer::default();
        c.set("héllo");
        assert_eq!(c.cursor(), 5);
        for _ in 0..4 {
            c.left();
        }
        assert_eq!(c.cursor(), 1);
        c.insert_char('X');
        assert_eq!(c.text(), "hXéllo");
        assert_eq!(c.cursor(), 2);
        c.delete();
        assert_eq!(c.text(), "hXllo");
        assert_eq!(c.cursor(), 2);
        c.backspace();
        assert_eq!(c.text(), "hllo");
        assert_eq!(c.cursor(), 1);
    }

    #[test]
    fn delete_word_drops_trailing_space_then_word() {
        let mut c = Composer::default();
        c.set("foo bar  ");
        c.delete_word();
        assert_eq!(c.text(), "foo ");
        assert_eq!(c.cursor(), 4);
        c.delete_word();
        assert_eq!(c.text(), "");
        assert_eq!(c.cursor(), 0);
    }

    #[test]
    fn height_and_cursor_follow_the_same_wrapper() {
        let text = "ab界cd\nef";
        let width = 3;
        let rows = wrap(text, width);
        assert_eq!(rows.len(), wrapped_height(text, width));
        for cursor in 0..=text.chars().count() {
            let (row, _) = cursor_row_col(text, cursor, width);
            assert!(
                row < rows.len(),
                "cursor {cursor} landed on row {row} of {}",
                rows.len()
            );
        }
    }

    #[test]
    fn narrow_pane_keeps_a_wide_glyph_on_one_row() {
        assert_eq!(wrap("界", 1), vec!["界".to_string()]);
        assert_eq!(cursor_row_col("界", 1, 1), (0, 2));
    }

    #[test]
    fn home_end_stay_on_the_logical_line() {
        let mut c = Composer::default();
        c.set("one\ntwo");
        c.left();
        c.left();
        assert_eq!(c.cursor(), 5);
        c.home();
        assert_eq!(c.cursor(), 4);
        c.end();
        assert_eq!(c.cursor(), 7);
        c.home();
        c.home();
        assert_eq!(c.cursor(), 4);
        c.left();
        c.end();
        assert_eq!(c.cursor(), 3);
    }

    #[test]
    fn clear_line_at_line_start_joins_lines() {
        let mut c = Composer::default();
        c.set("one\ntwo");
        c.home();
        c.clear_line();
        assert_eq!(c.text(), "onetwo");
        assert_eq!(c.cursor(), 3);
    }

    #[test]
    fn clear_line_mid_line_keeps_line_prefix() {
        let mut c = Composer::default();
        c.set("one\ntwo");
        c.left();
        c.clear_line();
        assert_eq!(c.text(), "one\no");
        assert_eq!(c.cursor(), 4);
    }

    #[test]
    fn replace_range_swaps_the_at_token() {
        let mut c = Composer::default();
        c.set("see @sr now");
        c.replace_range(4, 7, "@src/lib.rs ");
        assert_eq!(c.text(), "see @src/lib.rs  now");
        assert_eq!(c.cursor(), 4 + "@src/lib.rs ".chars().count());
    }

    #[test]
    fn wrap_and_cursor_row_col_agree() {
        assert_eq!(wrap("a\n\nb", 3), vec!["a", "", "b"]);
        assert_eq!(wrap("abcd", 2), vec!["ab", "cd"]);
        assert_eq!(wrapped_height("a\n\nb", 3), 3);
        assert_eq!(wrapped_height("abcd", 2), 2);
        assert_eq!(cursor_row_col("abcd", 0, 2), (0, 0));
        assert_eq!(cursor_row_col("abcd", 1, 2), (0, 1));
        assert_eq!(cursor_row_col("abcd", 2, 2), (1, 0));
        assert_eq!(cursor_row_col("abcd", 3, 2), (1, 1));
        assert_eq!(cursor_row_col("abcd", 4, 2), (1, 2));
    }

    #[test]
    fn zero_width_never_panics() {
        assert_eq!(wrap("ab", 0), vec!["a", "b"]);
        assert_eq!(wrapped_height("", 0), 1);
        let mut c = Composer::default();
        c.set("");
        c.delete();
        c.kill_to_end();
        c.clear_line();
        assert_eq!(c.text(), "");
        assert_eq!(cursor_row_col("ab\n\ncd", 0, 0), (0, 0));
        assert_eq!(cursor_row_col("ab\n\ncd", 99, 0), (4, 1));
    }

    #[test]
    fn wrap_words_keeps_words_intact_and_breaks_long_tokens() {
        assert_eq!(
            wrap_words("Check files in untrusted directory", 18),
            vec!["Check files in", "untrusted", "directory"]
        );
        assert_eq!(
            wrap_words("line one\n\n  indented words here", 16),
            vec!["line one", "", "  indented words", "here"]
        );
        assert_eq!(wrap_words("abcdefghij", 4), vec!["abcd", "efgh", "ij"]);
        assert_eq!(wrap_words("ab", 0), vec!["a", "b"]);
    }

    #[test]
    fn visual_up_and_down_traverse_soft_wrapped_rows_before_history() {
        let mut c = Composer::default();
        c.set("abcdefghij"); // wraps at width 4 into "abcd" / "efgh" / "ij"
        assert_eq!(cursor_row_col(c.text(), c.cursor(), 4), (2, 2));

        // Up from end of row 2 ("ij") lands on row 1 ("efgh", col 2 -> 'g', idx 6).
        assert!(c.move_visual_up(4));
        assert_eq!(cursor_row_col(c.text(), c.cursor(), 4), (1, 2));

        // Up again lands on row 0 ("abcd", col 2 -> 'c', idx 2).
        assert!(c.move_visual_up(4));
        assert_eq!(cursor_row_col(c.text(), c.cursor(), 4), (0, 2));

        // Up at top visual row yields false so caller navigates history.
        assert!(!c.move_visual_up(4));

        // Down moves back through row 1 and row 2, then returns false at bottom.
        assert!(c.move_visual_down(4));
        assert_eq!(cursor_row_col(c.text(), c.cursor(), 4), (1, 2));
        assert!(c.move_visual_down(4));
        assert_eq!(cursor_row_col(c.text(), c.cursor(), 4), (2, 2));
        assert!(!c.move_visual_down(4));

        // Exact end of soft-wrapped row ("abcdefgh" at width 4 -> cursor 8 at (1, 4))
        // steps cleanly to row 0 instead of remaining on row 1.
        c.set("abcdefgh");
        assert_eq!(cursor_row_col(c.text(), c.cursor(), 4), (1, 4));
        assert!(c.move_visual_up(4));
        assert_eq!(cursor_row_col(c.text(), c.cursor(), 4).0, 0);
        assert!(!c.move_visual_up(4));

        // Unwrapped single line returns false immediately for both Up and Down.
        c.set("short");
        assert!(!c.move_visual_up(20));
        assert!(!c.move_visual_down(20));
    }

    #[test]
    fn cursor_byte_cache_matches_multibyte_and_ascii_edits() {
        let mut c = Composer::default();
        c.insert_str("a界b");
        c.left();
        c.insert_char('é');
        assert_eq!(c.text(), "a界éb");
        assert_eq!(c.text_before_cursor(), "a界é");
        c.left();
        c.delete();
        assert_eq!(c.text(), "a界b");
        c.right();
        c.backspace();
        assert_eq!(c.text(), "a界");
        c.undo_edit();
        assert_eq!(c.text(), "a界b");
        c.redo_edit();
        assert_eq!(c.text(), "a界");
    }

    #[test]
    fn word_navigation_and_preferred_column_across_ragged_and_wrapped_lines() {
        let mut c = Composer::default();
        c.set("hello   world\n界a  test");
        c.home(); // line 2 start ("界a  test", char idx 14)
        c.word_forward();
        assert_eq!(c.cursor(), 18); // start of "test"
        c.word_backward();
        assert_eq!(c.cursor(), 14); // back to "界a"
        c.word_backward();
        assert_eq!(c.cursor(), 8); // "world" on previous line
        c.word_backward();
        assert_eq!(c.cursor(), 0); // "hello"
        c.word_forward();
        assert_eq!(c.cursor(), 8); // skips spaces to "world"

        // Preferred column (`desired_col`) survives a shorter middle line.
        c.set("12345678\nx\nabcdefgh");
        assert_eq!(c.cursor(), 19); // line 2 col 8
        assert!(c.move_visual_up(40));
        assert_eq!(c.cursor(), 10); // line 1 ("x"), clamped to col 1
        assert!(c.move_visual_up(40));
        assert_eq!(c.cursor(), 8); // line 0 restored to col 8!
        assert!(c.move_visual_down(40));
        assert_eq!(c.cursor(), 10); // line 1 ("x"), clamped to col 1
        assert!(c.move_visual_down(40));
        assert_eq!(c.cursor(), 19); // line 2 restored to col 8!

        // Horizontal movement clears desired_col so subsequent vertical moves use the new col.
        assert!(c.move_visual_up(40));
        assert_eq!(c.cursor(), 10); // col 1 on "x"
        c.left();
        assert_eq!(c.cursor(), 9); // col 0 on "x"
        assert!(c.move_visual_down(40));
        assert_eq!(c.cursor(), 11); // col 0 on "abcdefgh"

        // Soft-wrapped ragged lines keep desired_col when passing through short lines.
        c.set("12345678\nxy\nabcdef");
        c.set_cursor(4); // row 0 ("12345") col 4 ('5')
        assert!(c.move_visual_down(5));
        assert_eq!(c.cursor(), 8); // row 1 ("678") col 3 (end)
        assert!(c.move_visual_down(5));
        assert_eq!(c.cursor(), 11); // row 2 ("xy") col 2 (end)
        assert!(c.move_visual_down(5));
        assert_eq!(c.cursor(), 16); // row 3 ("abcde") col 4 ('e')!
    }
}
