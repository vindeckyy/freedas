/// The largest draft the composer keeps. A prompt is a prompt: a paste of
/// megabytes must not make every frame re-wrap the whole text.
pub(crate) const MAX_COMPOSER_CHARS: usize = 100_000;

#[derive(Default)]
pub(crate) struct Composer {
    text: String,
    cursor: usize,
    undo: Vec<(String, usize)>,
    redo: Vec<(String, usize)>,
}

impl Composer {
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
            self.cursor = cur.min(self.text.chars().count());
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
            self.cursor = cur.min(self.text.chars().count());
            true
        } else {
            false
        }
    }

    pub(crate) fn word_forward(&mut self) {
        let chars: Vec<char> = self.text.chars().collect();
        let mut i = self.cursor.min(chars.len());
        while i < chars.len() && !chars[i].is_whitespace() {
            i += 1;
        }
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        self.cursor = i;
    }

    pub(crate) fn word_backward(&mut self) {
        let chars: Vec<char> = self.text.chars().collect();
        let mut i = self.cursor.min(chars.len());
        while i > 0 && chars[i - 1].is_whitespace() {
            i -= 1;
        }
        while i > 0 && !chars[i - 1].is_whitespace() {
            i -= 1;
        }
        self.cursor = i;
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
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn text_before_cursor(&self) -> &str {
        let end = self.byte_idx(self.cursor);
        &self.text[..end]
    }

    /// Reclaim up to `count` chars immediately before the cursor (used by `PasteBurst` retro-capture).
    pub(crate) fn take_chars_before_cursor(&mut self, count: usize) -> String {
        if count == 0 || self.cursor == 0 {
            return String::new();
        }
        let end = self.cursor.min(self.char_count());
        let start = end.saturating_sub(count);
        let (from, to) = (self.byte_idx(start), self.byte_idx(end));
        let taken = self.text[from..to].to_string();
        self.text.replace_range(from..to, "");
        self.cursor = start;
        taken
    }

    pub(crate) fn cursor(&self) -> usize {
        self.cursor
    }

    pub(crate) fn set(&mut self, text: impl Into<String>) {
        self.snapshot();
        self.text = text.into();
        self.cursor = self.text.chars().count();
    }

    pub(crate) fn clear(&mut self) {
        if !self.text.is_empty() {
            self.snapshot();
        }
        self.text.clear();
        self.cursor = 0;
    }

    /// Replace the char range `start..end`; the cursor lands after the insert.
    pub(crate) fn replace_range(&mut self, start: usize, end: usize, text: &str) {
        let total = self.char_count();
        let start = start.min(total);
        let end = end.clamp(start, total);
        let (from, to) = (self.byte_idx(start), self.byte_idx(end));
        self.text.replace_range(from..to, text);
        self.cursor = start + text.chars().count();
    }

    /// Delete the char range `start..end` as one undoable edit, placing cursor at `start`.
    pub(crate) fn delete_range(&mut self, start: usize, end: usize) {
        let total = self.char_count();
        let start = start.min(total);
        let end = end.clamp(start, total);
        if start == end {
            return;
        }
        self.snapshot();
        let (from, to) = (self.byte_idx(start), self.byte_idx(end));
        self.text.replace_range(from..to, "");
        self.cursor = start;
    }

    pub(crate) fn take_trimmed(&mut self) -> String {
        let out = self.text.trim().to_string();
        self.clear();
        out
    }

    /// Move cursor one logical line up, preserving column offset when possible.
    /// Returns `false` if already on the first logical line.
    pub(crate) fn move_line_up(&mut self) -> bool {
        let start = self.line_start();
        if start == 0 {
            return false;
        }
        let col = self.cursor.saturating_sub(start);
        let prev_end = start - 1;
        let prev_byte_end = self.byte_idx(prev_end);
        let prev_start = match self.text[..prev_byte_end].rfind('\n') {
            Some(i) => self.text[..=i].chars().count(),
            None => 0,
        };
        let prev_len = prev_end.saturating_sub(prev_start);
        self.cursor = prev_start + col.min(prev_len);
        true
    }

    /// Move cursor one logical line down, preserving column offset when possible.
    /// Returns `false` if already on the last logical line.
    pub(crate) fn move_line_down(&mut self) -> bool {
        let end = self.line_end();
        let total = self.char_count();
        if end >= total {
            return false;
        }
        let start = self.line_start();
        let col = self.cursor.saturating_sub(start);
        let next_start = end + 1;
        let next_byte_start = self.byte_idx(next_start);
        let next_end = match self.text[next_byte_start..].find('\n') {
            Some(i) => self.text[..next_byte_start + i].chars().count(),
            None => total,
        };
        let next_len = next_end.saturating_sub(next_start);
        self.cursor = next_start + col.min(next_len);
        true
    }

    pub(crate) fn is_multiline(&self) -> bool {
        self.text.contains('\n')
    }

    pub(crate) fn insert_char(&mut self, c: char) {
        if c == '\n' || c.is_whitespace() {
            self.checkpoint();
        } else if self.undo.is_empty() {
            self.snapshot();
        }
        let at = self.byte_idx(self.cursor);
        self.text.insert(at, c);
        self.cursor += 1;
    }

    /// A draft is a prompt, not a file: the composer keeps a bounded
    /// length so a large paste cannot make every frame re-wrap megabytes of
    /// text.
    pub(crate) fn insert_str(&mut self, s: &str) {
        let room = MAX_COMPOSER_CHARS.saturating_sub(self.char_count());
        if room == 0 {
            return;
        }
        self.snapshot();
        let s: String = s.chars().take(room).collect();
        let at = self.byte_idx(self.cursor);
        self.text.insert_str(at, &s);
        self.cursor += s.chars().count();
    }

    pub(crate) fn newline(&mut self) {
        self.insert_char('\n');
    }

    pub(crate) fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        self.checkpoint();
        let (from, to) = (self.byte_idx(self.cursor - 1), self.byte_idx(self.cursor));
        self.text.replace_range(from..to, "");
        self.cursor -= 1;
    }

    pub(crate) fn delete(&mut self) {
        if self.cursor >= self.char_count() {
            return;
        }
        self.checkpoint();
        let (from, to) = (self.byte_idx(self.cursor), self.byte_idx(self.cursor + 1));
        self.text.replace_range(from..to, "");
    }

    pub(crate) fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub(crate) fn right(&mut self) {
        if self.cursor < self.char_count() {
            self.cursor += 1;
        }
    }

    pub(crate) fn home(&mut self) {
        self.cursor = self.line_start();
    }

    pub(crate) fn end(&mut self) {
        self.cursor = self.line_end();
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
            return;
        }
        self.snapshot();
        let (from, to) = (self.byte_idx(start), self.byte_idx(self.cursor));
        self.text.replace_range(from..to, "");
        self.cursor = start;
    }

    pub(crate) fn clear_line(&mut self) {
        let start = self.line_start();
        if start < self.cursor {
            self.snapshot();
            let (from, to) = (self.byte_idx(start), self.byte_idx(self.cursor));
            self.text.replace_range(from..to, "");
            self.cursor = start;
        } else if self.cursor > 0 {
            self.snapshot();
            let (from, to) = (self.byte_idx(self.cursor - 1), self.byte_idx(self.cursor));
            self.text.replace_range(from..to, "");
            self.cursor -= 1;
        }
    }

    /// Kill from the cursor to the end of the line. At the end of the line
    /// this is a no-op: killing the newline would join the lines.
    pub(crate) fn kill_to_end(&mut self) {
        let end = self.line_end();
        if end > self.cursor {
            self.snapshot();
            let (from, to) = (self.byte_idx(self.cursor), self.byte_idx(end));
            self.text.replace_range(from..to, "");
        }
    }

    fn char_count(&self) -> usize {
        self.text.chars().count()
    }

    fn byte_idx(&self, char_idx: usize) -> usize {
        self.text
            .char_indices()
            .nth(char_idx)
            .map_or(self.text.len(), |(i, _)| i)
    }

    fn line_start(&self) -> usize {
        let at = self.byte_idx(self.cursor);
        match self.text[..at].rfind('\n') {
            Some(i) => self.text[..=i].chars().count(),
            None => 0,
        }
    }

    fn line_end(&self) -> usize {
        let at = self.byte_idx(self.cursor);
        match self.text[at..].find('\n') {
            Some(i) => self.text[..at + i].chars().count(),
            None => self.char_count(),
        }
    }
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
}
