//! Paste handling: burst detection for non-bracketed terminals, large-paste
//! placeholder management, line-ending normalization, and image path extraction.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Minimum consecutive rapid characters required to trigger a paste burst.
pub(crate) const PASTE_BURST_MIN_CHARS: usize = 3;
/// Maximum interval between consecutive characters to count toward a paste burst.
pub(crate) const PASTE_BURST_CHAR_INTERVAL: Duration = Duration::from_millis(10);
/// Idle window after the last burst event before buffered paste text flushes.
pub(crate) const PASTE_BURST_FLUSH_TIMEOUT: Duration = Duration::from_millis(120);
/// Character count at or above which pasted text collapses to a placeholder.
pub(crate) const LARGE_PASTE_CHAR_THRESHOLD: usize = 1000;
/// Line count at or above which pasted text collapses to a placeholder.
pub(crate) const LARGE_PASTE_LINE_THRESHOLD: usize = 10;

/// Outcome of feeding a character into [`PasteBurst::on_char`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum BurstAction {
    /// Normal typing: insert this character into the composer immediately.
    EmitChar(char),
    /// Burst mode engaged: the caller must reclaim the last `retro_chars` chars
    /// emitted before the cursor; all of them (plus this char) are now held
    /// inside [`PasteBurst`].
    RetroCapture { retro_chars: usize },
    /// Active paste burst: the character was buffered inside [`PasteBurst`].
    Buffered,
    /// A prior burst had already timed out when this normal keystroke arrived;
    /// handle `flushed` as pasted text first, then insert `ch`.
    FlushAndEmit { flushed: String, ch: char },
}

/// Pure-Rust detector for rapid character bursts from terminals without
/// bracketed paste support.
#[derive(Debug, Clone)]
pub(crate) struct PasteBurst {
    char_interval: Duration,
    flush_timeout: Duration,
    min_chars: usize,
    last_char_at: Option<Instant>,
    consecutive_fast: usize,
    retro_window: String,
    active: bool,
    last_burst_at: Option<Instant>,
    buffer: String,
}

impl Default for PasteBurst {
    fn default() -> Self {
        Self::new()
    }
}

impl PasteBurst {
    /// Create a burst detector with the default timing thresholds.
    pub(crate) fn new() -> Self {
        Self::with_timings(
            PASTE_BURST_CHAR_INTERVAL,
            PASTE_BURST_FLUSH_TIMEOUT,
            PASTE_BURST_MIN_CHARS,
        )
    }

    /// Create a burst detector with explicit timing thresholds.
    pub(crate) fn with_timings(
        char_interval: Duration,
        flush_timeout: Duration,
        min_chars: usize,
    ) -> Self {
        Self {
            char_interval,
            flush_timeout,
            min_chars: min_chars.max(1),
            last_char_at: None,
            consecutive_fast: 0,
            retro_window: String::new(),
            active: false,
            last_burst_at: None,
            buffer: String::new(),
        }
    }

    /// Whether a paste burst is currently active.
    pub(crate) fn is_active(&self) -> bool {
        self.active
    }

    /// Process a typed character at timestamp `now`.
    pub(crate) fn on_char(&mut self, ch: char, now: Instant) -> BurstAction {
        let ch = if ch == '\r' { '\n' } else { ch };

        if self.active {
            let within_window = self
                .last_burst_at
                .is_some_and(|last| now.saturating_duration_since(last) <= self.flush_timeout);
            if within_window {
                self.buffer.push(ch);
                self.last_burst_at = Some(now);
                self.last_char_at = Some(now);
                return BurstAction::Buffered;
            }
            let flushed = self.flush();
            self.last_char_at = Some(now);
            self.consecutive_fast = 1;
            self.retro_window.clear();
            self.retro_window.push(ch);
            return match flushed {
                Some(text) => BurstAction::FlushAndEmit { flushed: text, ch },
                None => BurstAction::EmitChar(ch),
            };
        }

        let is_fast = self
            .last_char_at
            .is_some_and(|last| now.saturating_duration_since(last) <= self.char_interval);
        if is_fast {
            self.consecutive_fast += 1;
        } else {
            self.consecutive_fast = 1;
            self.retro_window.clear();
        }
        self.last_char_at = Some(now);

        if self.consecutive_fast >= self.min_chars {
            self.active = true;
            self.last_burst_at = Some(now);
            let retro_chars = self.retro_window.chars().count();
            self.buffer.push_str(&self.retro_window);
            self.retro_window.clear();
            self.buffer.push(ch);
            if retro_chars > 0 {
                BurstAction::RetroCapture { retro_chars }
            } else {
                BurstAction::Buffered
            }
        } else {
            self.retro_window.push(ch);
            BurstAction::EmitChar(ch)
        }
    }

    /// Process an `Enter` key at timestamp `now`.
    ///
    /// Returns `true` when the `Enter` belongs to an active multi-line paste
    /// (buffer already holds a newline, or the key arrives at paste speed) and
    /// was appended to the burst buffer as `'\n'` (suppressing submit). When
    /// `true` is returned, the caller must neither submit nor insert an extra
    /// newline directly into the composer.
    pub(crate) fn on_enter(&mut self, now: Instant) -> bool {
        if !self.active {
            return false;
        }
        let within_window = self
            .last_burst_at
            .is_some_and(|last| now.saturating_duration_since(last) <= self.flush_timeout);
        // A real Enter right after a short single-line burst must submit.
        // Treat Enter as a pasted newline only when the burst already holds a
        // newline (a multi-line paste in progress) or the Enter arrives at
        // paste speed, inside the per-character burst interval.
        let at_paste_speed = self
            .last_char_at
            .is_some_and(|last| now.saturating_duration_since(last) <= self.char_interval);
        if within_window && (self.buffer.contains('\n') || at_paste_speed) {
            self.buffer.push('\n');
            self.last_burst_at = Some(now);
            self.last_char_at = Some(now);
            true
        } else {
            false
        }
    }

    /// Drain the burst buffer if `flush_timeout` has elapsed since the last
    /// burst event.
    pub(crate) fn tick(&mut self, now: Instant) -> Option<String> {
        if !self.active && self.buffer.is_empty() {
            return None;
        }
        let expired = self
            .last_burst_at
            .is_none_or(|last| now.saturating_duration_since(last) >= self.flush_timeout);
        if expired { self.flush() } else { None }
    }

    /// Immediately drain any buffered burst text and reset active burst state.
    pub(crate) fn flush(&mut self) -> Option<String> {
        self.active = false;
        self.consecutive_fast = 0;
        self.retro_window.clear();
        self.last_char_at = None;
        self.last_burst_at = None;
        if self.buffer.is_empty() {
            None
        } else {
            Some(std::mem::take(&mut self.buffer))
        }
    }

    /// Discard any buffered state without returning text.
    pub(crate) fn reset(&mut self) {
        self.active = false;
        self.consecutive_fast = 0;
        self.retro_window.clear();
        self.last_char_at = None;
        self.last_burst_at = None;
        self.buffer.clear();
    }
}

/// Normalize pasted line endings by converting `\r\n` and bare `\r` to `\n`.
pub(crate) fn normalize_pasted_text(text: &str) -> String {
    if !text.contains('\r') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            out.push('\n');
        } else {
            out.push(c);
        }
    }
    out
}

/// Stored full content paired with its compact composer placeholder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PendingPaste {
    pub(crate) placeholder: String,
    pub(crate) content: String,
    pub(crate) char_count: usize,
}

/// Tracks large pastes represented by `[Pasted Content {n} lines]` or
/// `[Pasted Content {n} chars]` placeholders inside the composer draft.
#[derive(Debug, Default, Clone)]
pub(crate) struct LargePasteStore {
    entries: Vec<PendingPaste>,
}

impl LargePasteStore {
    /// Collapse `text` into a unique placeholder when its line count meets or
    /// exceeds [`LARGE_PASTE_LINE_THRESHOLD`] OR its character count meets or
    /// exceeds [`LARGE_PASTE_CHAR_THRESHOLD`]; otherwise return `text` as-is.
    pub(crate) fn collapse_if_large(&mut self, text: &str, existing_draft: &str) -> String {
        let line_count = text.lines().count();
        let char_count = text.chars().count();
        if line_count < LARGE_PASTE_LINE_THRESHOLD && char_count < LARGE_PASTE_CHAR_THRESHOLD {
            return text.to_string();
        }
        self.record(text.to_string(), existing_draft)
    }

    /// Store `content` and return a disambiguated placeholder string that does
    /// not collide with existing entries or text already in `existing_draft`.
    pub(crate) fn record(&mut self, content: String, existing_draft: &str) -> String {
        let line_count = content.lines().count();
        let char_count = content.chars().count();
        let metric = if line_count >= LARGE_PASTE_LINE_THRESHOLD {
            format!("{line_count} lines")
        } else {
            format!("{char_count} chars")
        };
        let mut idx = 1usize;
        let placeholder = loop {
            let candidate = if idx == 1 {
                format!("[Pasted Content {metric}]")
            } else {
                format!("[Pasted Content {metric} #{idx}]")
            };
            let collides = self.entries.iter().any(|e| e.placeholder == candidate)
                || existing_draft.contains(&candidate);
            if !collides {
                break candidate;
            }
            idx += 1;
        };
        self.entries.push(PendingPaste {
            placeholder: placeholder.clone(),
            content,
            char_count,
        });
        placeholder
    }

    /// Remove and return entries whose placeholder is no longer present verbatim
    /// in `draft` (for example after partial deletion or clearing the draft).
    pub(crate) fn prune_missing(&mut self, draft: &str) -> Vec<PendingPaste> {
        let mut kept = Vec::with_capacity(self.entries.len());
        let mut removed = Vec::new();
        for entry in self.entries.drain(..) {
            if draft.contains(&entry.placeholder) {
                kept.push(entry);
            } else {
                removed.push(entry);
            }
        }
        self.entries = kept;
        removed
    }

    /// If `char_idx` falls within a stored placeholder in `draft`, return its
    /// `(start_char, end_char)` range so callers can support atomic edits.
    pub(crate) fn placeholder_span_at(
        &self,
        draft: &str,
        char_idx: usize,
    ) -> Option<(usize, usize)> {
        if self.entries.is_empty() {
            return None;
        }
        for entry in &self.entries {
            let mut search_from = 0usize;
            while let Some(rel) = draft[search_from..].find(&entry.placeholder) {
                let byte_start = search_from + rel;
                let byte_end = byte_start + entry.placeholder.len();
                let start_char = draft[..byte_start].chars().count();
                let end_char = start_char + entry.placeholder.chars().count();
                if char_idx >= start_char && char_idx < end_char {
                    return Some((start_char, end_char));
                }
                search_from = byte_end;
            }
        }
        None
    }

    /// Expand stored placeholders in a single left-to-right pass so literal
    /// placeholder-like text inside pasted content is never re-expanded.
    pub(crate) fn expand(&self, text: &str) -> String {
        if self.entries.is_empty() {
            return text.to_string();
        }
        let mut out = String::with_capacity(text.len());
        let mut i = 0usize;
        while i < text.len() {
            if text.as_bytes()[i] == b'['
                && let Some(entry) = self
                    .entries
                    .iter()
                    .find(|e| text[i..].starts_with(&e.placeholder))
            {
                out.push_str(&entry.content);
                i += entry.placeholder.len();
                continue;
            }
            if let Some(ch) = text[i..].chars().next() {
                out.push(ch);
                i += ch.len_utf8();
            } else {
                break;
            }
        }
        out
    }

    /// Expand stored placeholders in `text` and clear the store.
    pub(crate) fn expand_and_clear(&mut self, text: &str) -> String {
        let expanded = self.expand(text);
        self.entries.clear();
        expanded
    }

    /// Clear all stored paste entries.
    pub(crate) fn clear(&mut self) {
        self.entries.clear();
    }

    /// Number of tracked large pastes.
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the store has no tracked large pastes.
    pub(crate) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Extract existing regular local image paths (`.png`, `.jpg`, `.jpeg`, `.webp`,
/// `.gif`) from pasted text and return `(found_images, remaining_text)`.
///
/// Supports single-quoted, double-quoted, and unquoted tokens, unescaping Unix
/// backslash escapes and checking `metadata` / `S_ISREG` without opening FIFOs.
pub(crate) fn extract_pasted_image_paths(text: &str) -> (Vec<PathBuf>, String) {
    let tokens = scan_tokens(text);
    let mut found = Vec::new();
    let mut removed_spans = Vec::new();

    for token in tokens {
        if let Some(path) = resolve_regular_image_path(&token.value, token.was_quoted) {
            found.push(path);
            removed_spans.push((token.start, token.end));
        }
    }

    if found.is_empty() {
        return (found, text.to_string());
    }

    let remaining = splice_removed_spans(text, &removed_spans);
    (found, remaining)
}

struct ScannedToken {
    start: usize,
    end: usize,
    value: String,
    was_quoted: bool,
}

fn scan_tokens(text: &str) -> Vec<ScannedToken> {
    let mut tokens = Vec::new();
    let mut i = 0usize;
    let len = text.len();

    while i < len {
        let Some(ch) = text[i..].chars().next() else {
            break;
        };
        if ch.is_whitespace() {
            i += ch.len_utf8();
            continue;
        }

        let start = i;
        if ch == '\''
            && let Some((end, value)) = scan_single_quoted(text, i)
        {
            tokens.push(ScannedToken {
                start,
                end,
                value,
                was_quoted: true,
            });
            i = end;
            continue;
        }
        if ch == '"'
            && let Some((end, value)) = scan_double_quoted(text, i)
        {
            tokens.push(ScannedToken {
                start,
                end,
                value,
                was_quoted: true,
            });
            i = end;
            continue;
        }

        let (end, value) = scan_unquoted(text, i);
        tokens.push(ScannedToken {
            start,
            end,
            value,
            was_quoted: false,
        });
        i = end;
    }

    tokens
}

fn scan_single_quoted(text: &str, start: usize) -> Option<(usize, String)> {
    let mut i = start + 1;
    let mut value = String::new();
    while i < text.len() {
        let ch = text[i..].chars().next()?;
        if ch == '\'' {
            let after = i + 1;
            let boundary = after == text.len()
                || text[after..]
                    .chars()
                    .next()
                    .is_some_and(char::is_whitespace);
            if boundary {
                return Some((after, value));
            }
            return None;
        }
        value.push(ch);
        i += ch.len_utf8();
    }
    None
}

fn scan_double_quoted(text: &str, start: usize) -> Option<(usize, String)> {
    let mut i = start + 1;
    let mut value = String::new();
    while i < text.len() {
        let ch = text[i..].chars().next()?;
        if ch == '"' {
            let after = i + 1;
            let boundary = after == text.len()
                || text[after..]
                    .chars()
                    .next()
                    .is_some_and(char::is_whitespace);
            if boundary {
                return Some((after, value));
            }
            return None;
        }
        if ch == '\\' && i + 1 < text.len() {
            let next = text[i + 1..].chars().next()?;
            #[cfg(unix)]
            let escaped = matches!(next, '"' | '\\' | '$' | '`');
            #[cfg(not(unix))]
            let escaped = next == '"';
            if escaped {
                value.push(next);
                i += 1 + next.len_utf8();
                continue;
            }
        }
        value.push(ch);
        i += ch.len_utf8();
    }
    None
}

fn scan_unquoted(text: &str, start: usize) -> (usize, String) {
    let mut i = start;
    let mut value = String::new();
    while i < text.len() {
        let Some(ch) = text[i..].chars().next() else {
            break;
        };
        if ch.is_whitespace() {
            break;
        }
        #[cfg(unix)]
        if ch == '\\'
            && i + 1 < text.len()
            && let Some(next) = text[i + 1..].chars().next()
            && !matches!(next, '\n' | '\r')
        {
            value.push(next);
            i += 1 + next.len_utf8();
            continue;
        }
        value.push(ch);
        i += ch.len_utf8();
    }
    (i, value)
}

fn resolve_regular_image_path(candidate: &str, was_quoted: bool) -> Option<PathBuf> {
    if candidate.is_empty() || candidate.contains("://") {
        return None;
    }
    let expanded = if !was_quoted
        && let Some(rest) = candidate.strip_prefix("~/")
        && let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty())
    {
        PathBuf::from(home).join(rest)
    } else {
        PathBuf::from(candidate)
    };

    if !has_supported_image_ext(&expanded) {
        return None;
    }
    if is_safe_regular_file(&expanded) {
        Some(expanded)
    } else {
        None
    }
}

fn has_supported_image_ext(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| {
            ext.eq_ignore_ascii_case("png")
                || ext.eq_ignore_ascii_case("jpg")
                || ext.eq_ignore_ascii_case("jpeg")
                || ext.eq_ignore_ascii_case("webp")
                || ext.eq_ignore_ascii_case("gif")
        })
}

/// Verify `path` resolves to a regular file via `stat` (`metadata`) without
/// opening it, so FIFOs, sockets, and device nodes are rejected safely.
fn is_safe_regular_file(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::{FileTypeExt, MetadataExt};
        let ft = meta.file_type();
        if ft.is_fifo() || ft.is_socket() || ft.is_char_device() || ft.is_block_device() {
            return false;
        }
        (meta.mode() & 0o170000) == 0o100000 && meta.is_file()
    }
    #[cfg(not(unix))]
    {
        meta.is_file()
    }
}

fn splice_removed_spans(text: &str, spans: &[(usize, usize)]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0usize;
    let mut just_removed = false;

    for &(start, end) in spans {
        let chunk = &text[cursor..start];
        push_kept_chunk(&mut out, chunk, just_removed, true);
        cursor = end;
        just_removed = true;
    }
    let tail = &text[cursor..];
    push_kept_chunk(&mut out, tail, just_removed, false);

    if out.trim().is_empty() {
        return String::new();
    }
    out
}

fn push_kept_chunk(out: &mut String, chunk: &str, just_removed: bool, followed_by_removed: bool) {
    if chunk.trim().is_empty() {
        if !followed_by_removed && just_removed {
            trim_trailing_splice_ws(out);
        }
        if !just_removed && !followed_by_removed {
            out.push_str(chunk);
        }
        return;
    }

    if !just_removed {
        out.push_str(chunk);
        return;
    }

    let ws_end = chunk
        .find(|c: char| !c.is_whitespace())
        .unwrap_or(chunk.len());
    let leading_ws = &chunk[..ws_end];
    let rest = &chunk[ws_end..];

    if out.is_empty() {
        out.push_str(rest);
        return;
    }

    if out.ends_with('\n') {
        if let Some(nl_pos) = leading_ws.find('\n') {
            out.push_str(&chunk[nl_pos + 1..]);
        } else {
            out.push_str(rest);
        }
        return;
    }

    if let Some(nl_pos) = leading_ws.find('\n') {
        while out.ends_with([' ', '\t']) {
            out.pop();
        }
        out.push_str(&chunk[nl_pos..]);
        return;
    }

    if out.ends_with(char::is_whitespace) {
        out.push_str(rest);
    } else {
        out.push_str(chunk);
    }
}

fn trim_trailing_splice_ws(out: &mut String) {
    while out.ends_with([' ', '\t']) {
        out.pop();
    }
    if out.ends_with('\n') {
        out.pop();
    }
    if out.ends_with('\r') {
        out.pop();
    }
    while out.ends_with([' ', '\t']) {
        out.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_DIR_SEQ: AtomicU64 = AtomicU64::new(0);

    struct TestDir(PathBuf);

    impl TestDir {
        fn new(tag: &str) -> Self {
            let seq = TEST_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "freedas-tui-paste-{tag}-{}-{seq}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn normal_typing_emits_immediately() {
        let mut burst = PasteBurst::new();
        let t0 = Instant::now();
        assert_eq!(burst.on_char('a', t0), BurstAction::EmitChar('a'));
        assert!(!burst.is_active());
        assert_eq!(
            burst.on_char('b', t0 + Duration::from_millis(40)),
            BurstAction::EmitChar('b')
        );
        assert!(!burst.is_active());
        assert!(!burst.on_enter(t0 + Duration::from_millis(45)));
    }

    #[test]
    fn rapid_chars_activate_burst_and_suppress_enter_submit() {
        let mut burst = PasteBurst::new();
        let t0 = Instant::now();
        assert_eq!(burst.on_char('a', t0), BurstAction::EmitChar('a'));
        assert_eq!(
            burst.on_char('b', t0 + Duration::from_millis(2)),
            BurstAction::EmitChar('b')
        );
        assert!(!burst.is_active());

        // 3rd rapid char triggers burst mode and retro-captures the prior 2 chars.
        assert_eq!(
            burst.on_char('c', t0 + Duration::from_millis(4)),
            BurstAction::RetroCapture { retro_chars: 2 }
        );
        assert!(burst.is_active());
        assert_eq!(
            burst.on_char('d', t0 + Duration::from_millis(6)),
            BurstAction::Buffered
        );

        // Interleaved Enter inside flush_timeout becomes a newline.
        assert!(burst.on_enter(t0 + Duration::from_millis(12)));
        assert_eq!(
            burst.on_char('e', t0 + Duration::from_millis(15)),
            BurstAction::Buffered
        );

        // Not yet expired at +50ms.
        assert_eq!(burst.tick(t0 + Duration::from_millis(50)), None);
        assert!(burst.is_active());

        // Trailing Enter within 120ms is also converted to newline.
        assert!(burst.on_enter(t0 + Duration::from_millis(100)));
        assert_eq!(burst.tick(t0 + Duration::from_millis(150)), None);

        // Expires 120ms after the last burst event (t0 + 100ms).
        assert_eq!(
            burst.tick(t0 + Duration::from_millis(220)),
            Some("abcd\ne\n".to_string())
        );
        assert!(!burst.is_active());
        assert!(!burst.on_enter(t0 + Duration::from_millis(225)));
    }

    #[test]
    fn slow_enter_after_short_single_line_burst_is_not_swallowed() {
        let mut burst = PasteBurst::new();
        let t0 = Instant::now();
        burst.on_char('a', t0);
        burst.on_char('b', t0 + Duration::from_millis(2));
        burst.on_char('c', t0 + Duration::from_millis(4));
        assert!(burst.is_active());
        // A human Enter 60ms later (inside the 120ms flush window) must submit.
        assert!(!burst.on_enter(t0 + Duration::from_millis(64)));
        // The burst text still flushes intact, without an injected newline.
        assert_eq!(
            burst.tick(t0 + Duration::from_millis(200)),
            Some("abc".to_string())
        );

        // A pasted newline at paste speed, then more text, stays one paste;
        // later Enters inside the window continue the multi-line paste.
        let mut burst = PasteBurst::new();
        burst.on_char('a', t0);
        burst.on_char('b', t0 + Duration::from_millis(2));
        burst.on_char('c', t0 + Duration::from_millis(4));
        assert!(burst.on_enter(t0 + Duration::from_millis(6)));
        burst.on_char('d', t0 + Duration::from_millis(8));
        assert!(burst.on_enter(t0 + Duration::from_millis(70)));
        assert_eq!(
            burst.tick(t0 + Duration::from_millis(300)),
            Some("abc\nd\n".to_string())
        );
    }

    #[test]
    fn burst_flush_and_timeout_on_late_char() {
        let mut burst = PasteBurst::new();
        let t0 = Instant::now();
        burst.on_char('1', t0);
        burst.on_char('2', t0 + Duration::from_millis(2));
        assert_eq!(
            burst.on_char('3', t0 + Duration::from_millis(4)),
            BurstAction::RetroCapture { retro_chars: 2 }
        );
        assert!(burst.is_active());

        let late = burst.on_char('x', t0 + Duration::from_millis(200));
        assert_eq!(
            late,
            BurstAction::FlushAndEmit {
                flushed: "123".to_string(),
                ch: 'x',
            }
        );
        assert!(!burst.is_active());
    }

    #[test]
    fn manual_flush_drains_and_clears_active_state() {
        let mut burst = PasteBurst::new();
        let t0 = Instant::now();
        burst.on_char('x', t0);
        burst.on_char('y', t0 + Duration::from_millis(1));
        assert_eq!(
            burst.on_char('z', t0 + Duration::from_millis(2)),
            BurstAction::RetroCapture { retro_chars: 2 }
        );
        assert_eq!(burst.flush(), Some("xyz".to_string()));
        assert!(!burst.is_active());
        assert_eq!(burst.flush(), None);
    }

    #[test]
    fn retro_capture_recovers_after_slow_gap_and_prefix() {
        let mut burst = PasteBurst::new();
        let t0 = Instant::now();
        // Two fast chars followed by a slow pause must NOT retro-capture on the 3rd char.
        assert_eq!(burst.on_char('a', t0), BurstAction::EmitChar('a'));
        assert_eq!(
            burst.on_char('b', t0 + Duration::from_millis(2)),
            BurstAction::EmitChar('b')
        );
        assert_eq!(
            burst.on_char('c', t0 + Duration::from_millis(40)),
            BurstAction::EmitChar('c')
        );
        assert!(!burst.is_active());

        // Followed immediately by 2 more rapid chars: retro-captures 'c' and 'd', holding "cde".
        assert_eq!(
            burst.on_char('d', t0 + Duration::from_millis(42)),
            BurstAction::EmitChar('d')
        );
        assert_eq!(
            burst.on_char('e', t0 + Duration::from_millis(44)),
            BurstAction::RetroCapture { retro_chars: 2 }
        );
        assert!(burst.is_active());
        assert_eq!(burst.flush(), Some("cde".to_string()));
    }

    #[test]
    fn normalizes_cr_and_crlf_line_endings() {
        assert_eq!(normalize_pasted_text("plain text"), "plain text");
        assert_eq!(
            normalize_pasted_text("one\r\ntwo\rthree\nfour\r"),
            "one\ntwo\nthree\nfour\n"
        );
    }

    #[test]
    fn large_paste_store_disambiguates_prunes_and_expands_safely() {
        let mut store = LargePasteStore::default();
        assert_eq!(store.collapse_if_large("short", ""), "short");
        assert!(store.is_empty());

        let big1 = "a".repeat(LARGE_PASTE_CHAR_THRESHOLD);
        // Content itself mentions a placeholder-looking string; must not double-expand.
        let big2 = format!(
            "[Pasted Content 1000 chars] {}",
            "b".repeat(LARGE_PASTE_CHAR_THRESHOLD - 28)
        );
        assert_eq!(big2.chars().count(), LARGE_PASTE_CHAR_THRESHOLD);

        let p1 = store.collapse_if_large(&big1, "");
        assert_eq!(p1, "[Pasted Content 1000 chars]");
        let p2 = store.collapse_if_large(&big2, &p1);
        assert_eq!(p2, "[Pasted Content 1000 chars #2]");

        let draft = format!("first {p1} second {p2}");
        let expanded = store.expand(&draft);
        assert_eq!(expanded, format!("first {big1} second {big2}"));

        // Partial deletion invalidates only the damaged placeholder.
        let damaged = format!("first [Pasted Content 1000 chars second {p2}");
        let pruned = store.prune_missing(&damaged);
        assert_eq!(pruned.len(), 1);
        assert_eq!(pruned[0].placeholder, p1);
        assert_eq!(store.len(), 1);

        let final_out = store.expand_and_clear(&damaged);
        assert_eq!(
            final_out,
            format!("first [Pasted Content 1000 chars second {big2}")
        );
        assert!(store.is_empty());
    }

    #[test]
    fn placeholder_span_detects_cursor_inside_placeholder() {
        let mut store = LargePasteStore::default();
        let big = "z".repeat(LARGE_PASTE_CHAR_THRESHOLD);
        let ph = store.collapse_if_large(&big, "");
        let draft = format!("hi {ph} end");
        assert_eq!(store.placeholder_span_at(&draft, 1), None);
        assert_eq!(
            store.placeholder_span_at(&draft, 3),
            Some((3, 3 + ph.len()))
        );
        assert_eq!(
            store.placeholder_span_at(&draft, 3 + ph.len() - 1),
            Some((3, 3 + ph.len()))
        );
        assert_eq!(store.placeholder_span_at(&draft, 3 + ph.len()), None);
    }

    #[test]
    fn multiline_paste_collapses_at_ten_lines_even_under_char_threshold() {
        let mut store = LargePasteStore::default();
        let nine_lines = (1..=9)
            .map(|i| format!("line {i}"))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(store.collapse_if_large(&nine_lines, ""), nine_lines);
        assert!(store.is_empty());

        let ten_lines = (1..=10)
            .map(|i| format!("line {i}"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(ten_lines.chars().count() < LARGE_PASTE_CHAR_THRESHOLD);
        let p1 = store.collapse_if_large(&ten_lines, "");
        assert_eq!(p1, "[Pasted Content 10 lines]");
        let p2 = store.collapse_if_large(&ten_lines, &p1);
        assert_eq!(p2, "[Pasted Content 10 lines #2]");
        assert_eq!(
            store.expand(&format!("{p1} / {p2}")),
            format!("{ten_lines} / {ten_lines}")
        );
    }

    #[test]
    fn extracts_quoted_escaped_and_unquoted_image_paths() {
        let dir = TestDir::new("extract");
        let plain = dir.path().join("shot.png");
        let spaced = dir.path().join("my photo (1).jpeg");
        let webp = dir.path().join("pic.WEBP");
        let gif = dir.path().join("anim.gif");
        let txt = dir.path().join("notes.txt");
        let fake_dir = dir.path().join("folder.png");
        std::fs::create_dir_all(&fake_dir).unwrap();
        for f in [&plain, &spaced, &webp, &gif, &txt] {
            std::fs::write(f, b"data").unwrap();
        }

        // Single/double quoted and trailing whitespace collapse cleanly.
        let single = format!("'{}'", spaced.display());
        let (imgs, rest) = extract_pasted_image_paths(&single);
        assert_eq!(imgs, vec![spaced.clone()]);
        assert_eq!(rest, "");

        let double = format!("\"{}\" ", webp.display());
        let (imgs, rest) = extract_pasted_image_paths(&double);
        assert_eq!(imgs, vec![webp.clone()]);
        assert_eq!(rest, "");

        // Directory with .png suffix must not be accepted.
        let (imgs, rest) = extract_pasted_image_paths(&fake_dir.display().to_string());
        assert!(imgs.is_empty());
        assert_eq!(rest, fake_dir.display().to_string());

        // Mixed text, valid images, non-image file, and missing image.
        let missing = dir.path().join("missing.png");
        let mixed = format!(
            "inspect {} and {} keep {} and {}",
            plain.display(),
            gif.display(),
            txt.display(),
            missing.display()
        );
        let (imgs, rest) = extract_pasted_image_paths(&mixed);
        assert_eq!(imgs, vec![plain, gif]);
        assert_eq!(
            rest,
            format!(
                "inspect and keep {} and {}",
                txt.display(),
                missing.display()
            )
        );

        #[cfg(unix)]
        {
            let escaped = spaced
                .display()
                .to_string()
                .replace(' ', "\\ ")
                .replace('(', "\\(")
                .replace(')', "\\)");
            let (imgs, rest) = extract_pasted_image_paths(&escaped);
            assert_eq!(imgs, vec![spaced]);
            assert_eq!(rest, "");
        }
    }

    #[cfg(unix)]
    #[test]
    fn ignores_fifo_without_blocking() {
        let dir = TestDir::new("fifo");
        let fifo = dir.path().join("trap.png");
        let status = std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap();
        assert!(status.success());

        let input = fifo.display().to_string();
        let (imgs, rest) = extract_pasted_image_paths(&input);
        assert!(imgs.is_empty());
        assert_eq!(rest, input);
    }
}
