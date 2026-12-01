//! Composer popups (slash commands, `@` files, `$` skills) and the Ctrl+K/L/O/M pickers.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::style;

pub(crate) const MENU_ROWS: usize = 8;

#[derive(Clone)]
pub(crate) struct Row {
    /// Text the typed filter matches against.
    #[cfg_attr(not(test), allow(dead_code))]
    pub key: String,
    /// Pre-lowercased `key` so repeated ranking over large file lists avoids allocations.
    pub key_lower: String,
    pub display: String,
    /// Dim detail shown after `display` on the same line.
    pub detail: String,
    /// Payload applied when the row is accepted.
    pub value: String,
}

pub(crate) fn row(
    key: impl Into<String>,
    display: impl Into<String>,
    value: impl Into<String>,
) -> Row {
    detailed_row(key, display, "", value)
}

pub(crate) fn detailed_row(
    key: impl Into<String>,
    display: impl Into<String>,
    detail: impl Into<String>,
    value: impl Into<String>,
) -> Row {
    let key = key.into();
    let key_lower = key.to_lowercase();
    Row {
        key,
        key_lower,
        display: display.into(),
        detail: detail.into(),
        value: value.into(),
    }
}

#[derive(Default)]
struct DpBuffers {
    pos_scores: Vec<i32>,
    prev: Vec<i32>,
    curr: Vec<i32>,
}

/// Reusable DP and sort scratch buffers for [`rank_with_scratch`].
#[derive(Default)]
pub(crate) struct RankScratch {
    nchars: Vec<char>,
    hchars: Vec<char>,
    dp: DpBuffers,
    prefix: Vec<(bool, bool, usize, usize, usize)>,
    fuzzy_candidates: Vec<usize>,
    fuzzy: Vec<(i32, usize, usize, usize)>,
}

/// Prefix matches first, then optimal fuzzy subsequence matches scored by
/// basename/stem relevance, contiguous runs, path-segment/subword boundaries,
/// shallower depth, and shorter length, capped at `limit`.
pub(crate) fn rank(query: &str, rows: &[Row], limit: usize) -> Vec<usize> {
    let mut scratch = RankScratch::default();
    rank_with_scratch(query, rows, limit, &mut scratch)
}

#[inline]
fn char_len(s: &str) -> usize {
    if s.is_ascii() {
        s.len()
    } else {
        s.chars().count()
    }
}

#[inline]
fn take_top_sorted<T, F>(items: &mut Vec<T>, limit: usize, cmp: F)
where
    F: Fn(&T, &T) -> std::cmp::Ordering + Copy,
{
    if limit == 0 || items.is_empty() {
        items.clear();
        return;
    }
    if items.len() > limit {
        items.select_nth_unstable_by(limit - 1, cmp);
        items.truncate(limit);
    }
    items.sort_by(cmp);
}

pub(crate) fn rank_with_scratch(
    query: &str,
    rows: &[Row],
    limit: usize,
    scratch: &mut RankScratch,
) -> Vec<usize> {
    if limit == 0 || rows.is_empty() {
        return Vec::new();
    }
    let query_cow: std::borrow::Cow<'_, str> =
        if query.is_ascii() && !query.bytes().any(|b| b.is_ascii_uppercase()) {
            std::borrow::Cow::Borrowed(query)
        } else {
            std::borrow::Cow::Owned(query.to_lowercase())
        };
    let query = query_cow.as_ref();
    if query.is_empty() {
        return (0..rows.len().min(limit)).collect();
    }

    scratch.prefix.clear();
    scratch.fuzzy_candidates.clear();
    scratch.fuzzy.clear();
    scratch.nchars.clear();

    for (i, row) in rows.iter().enumerate() {
        let key = row.key_lower.as_str();
        if key.starts_with(query) {
            let depth = key.bytes().filter(|&b| b == b'/').count();
            let len = char_len(key);
            let basename = key.rsplit('/').next().unwrap_or(key);
            let stem = basename.split('.').next().unwrap_or(basename);
            let exact_key = key == query;
            let exact_stem = basename == query || stem == query;
            scratch.prefix.push((exact_key, exact_stem, depth, len, i));
        } else if scratch.prefix.len() < limit && is_subsequence(query, key) {
            // Once `limit` prefix hits are collected, no fuzzy match can make the cut.
            scratch.fuzzy_candidates.push(i);
        }
    }

    let prefix_cmp = |a: &(bool, bool, usize, usize, usize),
                      b: &(bool, bool, usize, usize, usize)| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| a.2.cmp(&b.2))
            .then_with(|| a.3.cmp(&b.3))
            .then_with(|| a.4.cmp(&b.4))
    };

    if scratch.prefix.len() >= limit {
        take_top_sorted(&mut scratch.prefix, limit, prefix_cmp);
        return scratch.prefix.iter().map(|&(_, _, _, _, i)| i).collect();
    }

    scratch.prefix.sort_by(prefix_cmp);
    let mut out: Vec<usize> = scratch.prefix.iter().map(|&(_, _, _, _, i)| i).collect();

    let remaining = limit - out.len();
    if remaining > 0 && !scratch.fuzzy_candidates.is_empty() {
        for idx in 0..scratch.fuzzy_candidates.len() {
            let row_idx = scratch.fuzzy_candidates[idx];
            let key = rows[row_idx].key_lower.as_str();
            if let Some((score, depth, len)) = fuzzy_score_with_scratch(query, key, scratch) {
                scratch.fuzzy.push((score, depth, len, row_idx));
            }
        }
        let fuzzy_cmp = |a: &(i32, usize, usize, usize), b: &(i32, usize, usize, usize)| {
            b.0.cmp(&a.0)
                .then_with(|| a.1.cmp(&b.1))
                .then_with(|| a.2.cmp(&b.2))
                .then_with(|| a.3.cmp(&b.3))
        };
        take_top_sorted(&mut scratch.fuzzy, remaining, fuzzy_cmp);
        out.extend(scratch.fuzzy.iter().map(|&(_, _, _, i)| i));
    }
    out
}

fn has_boundary_match(key: &str, needle: &str) -> bool {
    let mut start = 0usize;
    while let Some(rel) = key[start..].find(needle) {
        let pos = start + rel;
        if pos == 0
            || key[..pos]
                .chars()
                .next_back()
                .is_some_and(|c| matches!(c, '/' | '_' | '-' | '.' | ' '))
        {
            return true;
        }
        let step = key[pos..].chars().next().map_or(1, char::len_utf8);
        start = pos + step;
    }
    false
}

fn is_subsequence(needle: &str, hay: &str) -> bool {
    if needle.is_ascii() && hay.is_ascii() {
        let mut h = hay.as_bytes();
        for &nb in needle.as_bytes() {
            let Some(pos) = h.iter().position(|&hb| hb == nb) else {
                return false;
            };
            h = &h[pos + 1..];
        }
        return true;
    }
    let mut hchars = hay.chars();
    for nc in needle.chars() {
        if !hchars.any(|hc| hc == nc) {
            return false;
        }
    }
    true
}

/// Core DP subsequence scorer operating over `&[u8]` (ASCII fast path) or `&[char]`,
/// returning `(dp_score, depth, hay_char_len)`.
fn fuzzy_dp_score<T: Copy + Eq>(
    needle: &[T],
    hay: &[T],
    slash: T,
    is_subword: impl Fn(T) -> bool,
    dp: &mut DpBuffers,
) -> Option<(i32, usize, usize)> {
    const NEG_INF: i32 = i32::MIN / 4;
    const BASE_MATCH: i32 = 10;
    const CONTIGUOUS_BONUS: i32 = 24;
    const SEGMENT_BOUNDARY: i32 = 16;
    const SUBWORD_BOUNDARY: i32 = 12;
    const BASENAME_BONUS: i32 = 10;
    const GAP_PENALTY: i32 = 4;

    if needle.is_empty() {
        let depth = hay.iter().filter(|&&c| c == slash).count();
        return Some((0, depth, hay.len()));
    }
    let hlen = hay.len();
    if needle.len() > hlen {
        return None;
    }

    let basename_start = hay
        .iter()
        .rposition(|&c| c == slash)
        .map_or(0, |idx| idx + 1);
    let depth = hay.iter().filter(|&&c| c == slash).count();
    dp.pos_scores.clear();
    for j in 0..hlen {
        let mut s = BASE_MATCH;
        if j == 0 || hay[j - 1] == slash {
            s += SEGMENT_BOUNDARY;
        } else if is_subword(hay[j - 1]) {
            s += SUBWORD_BOUNDARY;
        }
        if j >= basename_start {
            s += BASENAME_BONUS;
        }
        dp.pos_scores.push(s);
    }

    dp.prev.clear();
    dp.prev.resize(hlen, NEG_INF);
    dp.curr.clear();
    dp.curr.resize(hlen, NEG_INF);
    let n0 = needle[0];
    for (j, &hc) in hay.iter().enumerate() {
        if hc == n0 {
            dp.prev[j] = dp.pos_scores[j];
        }
    }

    for &nc in &needle[1..] {
        dp.curr.fill(NEG_INF);
        let mut best_before = NEG_INF;
        for (j, &hc) in hay.iter().enumerate() {
            if hc == nc {
                let from_contig = if j > 0 && dp.prev[j - 1] > NEG_INF {
                    dp.prev[j - 1] + CONTIGUOUS_BONUS
                } else {
                    NEG_INF
                };
                let best_prev = from_contig.max(best_before);
                if best_prev > NEG_INF {
                    dp.curr[j] = best_prev + dp.pos_scores[j];
                }
            }
            let decayed = if best_before > NEG_INF {
                best_before - GAP_PENALTY
            } else {
                NEG_INF
            };
            best_before = decayed.max(dp.prev[j]);
        }
        std::mem::swap(&mut dp.prev, &mut dp.curr);
    }

    let best = dp.prev.iter().copied().max().filter(|&s| s > NEG_INF)?;
    Some((best, depth, hlen))
}

/// Optimal DP subsequence matcher rewarding contiguous runs, path-segment and
/// basename boundaries, shallower depth, and shorter paths.
fn fuzzy_score_with_scratch(
    needle: &str,
    hay: &str,
    scratch: &mut RankScratch,
) -> Option<(i32, usize, usize)> {
    let (best, depth, hlen) = if needle.is_ascii() && hay.is_ascii() {
        fuzzy_dp_score(
            needle.as_bytes(),
            hay.as_bytes(),
            b'/',
            |b| matches!(b, b'_' | b'-' | b'.' | b' '),
            &mut scratch.dp,
        )?
    } else {
        if scratch.nchars.is_empty() && !needle.is_empty() {
            scratch.nchars.extend(needle.chars());
        }
        scratch.hchars.clear();
        scratch.hchars.extend(hay.chars());
        fuzzy_dp_score(
            &scratch.nchars,
            &scratch.hchars,
            '/',
            |c| matches!(c, '_' | '-' | '.' | ' '),
            &mut scratch.dp,
        )?
    };

    let basename = hay.rsplit('/').next().unwrap_or(hay);
    let stem = basename.split('.').next().unwrap_or(basename);
    let q_tail = needle.rsplit('/').next().unwrap_or(needle);
    let mut bonus = 0i32;
    if !q_tail.is_empty() {
        if basename == q_tail || stem == q_tail {
            bonus += 48;
        } else if basename.starts_with(q_tail) {
            bonus += 28;
        } else if basename.contains(q_tail) {
            bonus += 10;
        }
    }
    if hay.contains(needle) {
        bonus += if has_boundary_match(hay, needle) {
            24
        } else {
            10
        };
    }
    Some((
        best + bonus - (depth as i32) * 3 - (hlen as i32 / 6),
        depth,
        hlen,
    ))
}

pub(crate) fn clamp(picks: &[usize], selected: usize) -> usize {
    selected.min(picks.len().saturating_sub(1))
}

/// The `/command` being typed: the draft is a single token starting with `/`.
pub(crate) fn slash_query(draft: &str) -> Option<&str> {
    let token = draft.trim_start();
    if !token.starts_with('/') || token.chars().any(char::is_whitespace) {
        return None;
    }
    Some(&token[1..])
}

/// Inline `/command arg` completion query: returns `(cmd_name, arg_prefix, arg_start_char, arg_end_char)`
/// when the draft starts with `/<cmd> <arg>` and there is no second space yet.
pub(crate) fn slash_arg_query(draft: &str) -> Option<(&str, &str, usize, usize)> {
    let leading_chars = draft.len() - draft.trim_start().len();
    let trimmed = draft.trim_start();
    let rest = trimmed.strip_prefix('/')?;
    let space_byte = rest.find(char::is_whitespace)?;
    let cmd = &rest[..space_byte];
    if cmd.is_empty() {
        return None;
    }
    let after_cmd = &rest[space_byte..];
    let arg_offset_bytes = after_cmd.len() - after_cmd.trim_start().len();
    if arg_offset_bytes == 0 {
        return None;
    }
    let arg = &after_cmd[arg_offset_bytes..];
    // Stop completing once the user moves past the first argument token.
    if arg.chars().any(char::is_whitespace) {
        return None;
    }
    let start_byte = leading_chars + 1 + space_byte + arg_offset_bytes;
    let start_char = draft[..start_byte].chars().count();
    let end_char = draft.chars().count();
    Some((cmd, arg, start_char, end_char))
}

/// Format a file path as an `@` mention, quoting paths containing whitespace.
pub(crate) fn format_at_mention(path: &str) -> String {
    if path.chars().any(char::is_whitespace) || path.contains('"') {
        format!("@\"{}\"", path.replace('"', "\\\""))
    } else {
        format!("@{path}")
    }
}

/// The `@path` token around the cursor: `(start, end, query)` in chars.
/// Supports both unquoted (`@src/main.rs`) and quoted (`@"docs/my notes.md"`) tokens.
pub(crate) fn at_token(text: &str, cursor: usize) -> Option<(usize, usize, String)> {
    let chars: Vec<char> = text.chars().collect();
    let cursor = cursor.min(chars.len());
    let mut i = 0usize;
    while i < chars.len() {
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i >= chars.len() {
            break;
        }
        let start = i;
        if chars[start] == '@' {
            if start + 1 < chars.len() && chars[start + 1] == '"' {
                let mut j = start + 2;
                let mut query = String::new();
                let mut closed = false;
                while j < chars.len() {
                    if chars[j] == '\n' {
                        break;
                    }
                    if chars[j] == '\\' && j + 1 < chars.len() && chars[j + 1] == '"' {
                        query.push('"');
                        j += 2;
                        continue;
                    }
                    if chars[j] == '"' {
                        j += 1;
                        closed = true;
                        break;
                    }
                    query.push(chars[j]);
                    j += 1;
                }
                let end = j;
                let valid_after = !closed
                    || end == chars.len()
                    || chars[end].is_whitespace()
                    || matches!(chars[end], ',' | '.' | ';' | ':' | ')' | ']' | '!' | '?');
                if valid_after && cursor >= start && cursor <= end {
                    return Some((start, end, query));
                }
                i = end;
                if !valid_after {
                    while i < chars.len() && !chars[i].is_whitespace() {
                        i += 1;
                    }
                }
            } else {
                let mut end = start + 1;
                while end < chars.len() && !chars[end].is_whitespace() {
                    end += 1;
                }
                let query: String = chars[start + 1..end].iter().collect();
                if !query.contains('"') && cursor >= start && cursor <= end {
                    return Some((start, end, query));
                }
                i = end;
            }
        } else {
            while i < chars.len() && !chars[i].is_whitespace() {
                i += 1;
            }
        }
    }
    None
}

/// The `$skill` token around the cursor: `(start, end, query)` in chars.
/// Ignores uppercase environment variables (e.g. `$HOME`, `$API_KEY`) and
/// numeric/shell parameters (e.g. `$1`, `$$`, `$(`, `${`).
pub(crate) fn dollar_token(text: &str, cursor: usize) -> Option<(usize, usize, String)> {
    let (start, end, query) = prefixed_token(text, cursor, '$')?;
    if !query.is_empty() {
        let first = query.chars().next()?;
        if first.is_ascii_digit() {
            return None;
        }
        if !query
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':'))
        {
            return None;
        }
        let all_upper_env = query.chars().any(|c| c.is_ascii_uppercase())
            && query
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
        if all_upper_env {
            return None;
        }
    }
    Some((start, end, query))
}

fn prefixed_token(text: &str, cursor: usize, prefix: char) -> Option<(usize, usize, String)> {
    let chars: Vec<char> = text.chars().collect();
    let cursor = cursor.min(chars.len());
    let start = (0..cursor)
        .rev()
        .find(|&i| chars[i].is_whitespace())
        .map_or(0, |i| i + 1);
    let end = (cursor..chars.len())
        .find(|&i| chars[i].is_whitespace())
        .unwrap_or(chars.len());
    let token: String = chars[start..end].iter().collect();
    let query = token.strip_prefix(prefix)?;
    Some((start, end, query.to_string()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Models,
    Agents,
    Mcp,
    Permissions,
    Review,
    ReviewBranch,
    ReviewCommit,
    ReviewCustom,
}

pub(crate) struct Picker {
    pub kind: Kind,
    pub title: &'static str,
    pub rows: Vec<Row>,
    pub filter: crate::approval::TextField,
    pub selected: usize,
    /// Reasoning variants per row value (Models only).
    pub variants: std::collections::BTreeMap<String, Vec<String>>,
    /// Active variant index into the chosen row's list; `None` = no variants.
    pub variant: Option<usize>,
    /// Value the variant state belongs to, so moving rows resets it once.
    pub last_value: Option<String>,
    /// Row value that is the currently applied setting (Permissions, Agents, Models).
    pub active: Option<String>,
    /// Multiple active values (e.g. enabled MCP servers).
    pub active_values: std::collections::BTreeSet<String>,
    /// Guidance shown when `rows` is empty.
    pub empty_message: Option<&'static str>,
}

impl Picker {
    pub(crate) fn new(kind: Kind, title: &'static str, rows: Vec<Row>) -> Self {
        Self {
            kind,
            title,
            rows,
            filter: crate::approval::TextField::default(),
            selected: 0,
            variants: std::collections::BTreeMap::new(),
            variant: None,
            last_value: None,
            active: None,
            active_values: std::collections::BTreeSet::new(),
            empty_message: None,
        }
    }

    pub(crate) fn picks(&self) -> Vec<usize> {
        rank(&self.filter.text, &self.rows, self.rows.len())
    }

    pub(crate) fn chosen(&self) -> Option<&Row> {
        let picks = self.picks();
        picks
            .get(clamp(&picks, self.selected))
            .map(|&i| &self.rows[i])
    }

    fn chosen_variants(&self) -> &[String] {
        self.chosen()
            .and_then(|row| self.variants.get(&row.value))
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    /// The variant label the chosen row would apply.
    pub(crate) fn variant_label(&self) -> Option<&str> {
        self.variant
            .and_then(|i| self.chosen_variants().get(i))
            .map(String::as_str)
    }

    /// Point the variant state at the chosen row. Only a row change resets it:
    /// prefer `preferred` (the applied variant) when that model has it, else
    /// the model's last variant (typically `max`).
    pub(crate) fn follow(&mut self, preferred: Option<&str>) {
        let value = self.chosen().map(|row| row.value.clone());
        if value == self.last_value && (self.variant.is_some() || self.chosen_variants().is_empty())
        {
            return;
        }
        self.last_value = value.clone();
        let list = value
            .as_ref()
            .and_then(|v| self.variants.get(v))
            .map(Vec::as_slice)
            .unwrap_or_default();
        self.variant = if list.is_empty() {
            None
        } else {
            Some(
                preferred
                    .and_then(|p| list.iter().position(|v| v == p))
                    .unwrap_or(list.len() - 1),
            )
        };
    }

    /// Carry the browsing state (filter, chosen row, cycled variant) over from
    /// `old` after the rows were rebuilt, so a background refresh never wipes
    /// what the user typed or Tab-selected.
    pub(crate) fn restore_browsing(&mut self, old: &Picker) {
        let old_value = old.chosen().map(|row| row.value.clone());
        let old_label = old.variant_label().map(str::to_string);
        self.filter = old.filter.clone();
        let picks = self.picks();
        let at = old_value
            .as_ref()
            .and_then(|v| picks.iter().position(|&i| &self.rows[i].value == v));
        self.selected = at.unwrap_or(0);
        self.last_value = self.chosen().map(|row| row.value.clone());
        if at.is_some() {
            self.variant = old_label
                .and_then(|l| self.chosen_variants().iter().position(|v| *v == l))
                .or_else(|| {
                    (!self.chosen_variants().is_empty()).then(|| self.chosen_variants().len() - 1)
                });
        } else {
            self.last_value = None;
        }
    }

    /// Tab/Shift+Tab over the chosen model's variants; wraps at both ends.
    pub(crate) fn cycle_variant(&mut self, back: bool) {
        let len = self.chosen_variants().len();
        if len == 0 {
            self.variant = None;
            return;
        }
        self.variant = Some(match self.variant {
            None => {
                if back {
                    len - 1
                } else {
                    0
                }
            }
            Some(i) => {
                let index = i.min(len - 1);
                if back {
                    (index + len - 1) % len
                } else {
                    (index + 1) % len
                }
            }
        });
    }

    fn move_selection(&mut self, next: usize, default_variant: Option<&str>) -> bool {
        self.selected = next;
        self.follow(default_variant);
        true
    }

    /// Handle navigation (`Up`/`Down`/`Ctrl+P`/`Ctrl+N`/`PageUp`/`PageDown`/`Home`/`End`) and
    /// inline filter cursor editing; returns `true` when consumed.
    pub(crate) fn handle_key(&mut self, key: KeyEvent, default_variant: Option<&str>) -> bool {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        match (key.code, ctrl) {
            (KeyCode::Up, false) | (KeyCode::Char('p'), true) if !alt => {
                self.move_selection(self.selected.saturating_sub(1), default_variant)
            }
            (KeyCode::Down, false) | (KeyCode::Char('n'), true) if !alt => {
                let max = self.picks().len().saturating_sub(1);
                self.move_selection((self.selected + 1).min(max), default_variant)
            }
            (KeyCode::PageUp, false) if !alt => {
                let picks = self.picks();
                self.move_selection(
                    clamp(&picks, self.selected).saturating_sub(10),
                    default_variant,
                )
            }
            (KeyCode::PageDown, false) if !alt => {
                let picks = self.picks();
                let max = picks.len().saturating_sub(1);
                self.move_selection(
                    (clamp(&picks, self.selected) + 10).min(max),
                    default_variant,
                )
            }
            (KeyCode::Home, _) if ctrl || self.filter.text.is_empty() => {
                self.move_selection(0, default_variant)
            }
            (KeyCode::End, _) if ctrl || self.filter.text.is_empty() => {
                let max = self.picks().len().saturating_sub(1);
                self.move_selection(max, default_variant)
            }
            _ => {
                let prev_text = self.filter.text.clone();
                if self.filter.handle_key(key) {
                    if self.filter.text != prev_text {
                        self.selected = 0;
                        self.follow(default_variant);
                    }
                    true
                } else {
                    false
                }
            }
        }
    }
}

fn block(title: &str) -> Block<'_> {
    Block::new()
        .borders(Borders::ALL)
        .title(format!(" {title} "))
        .border_style(style::dim())
}

/// Compute the completion popup rectangle above `anchor`, strictly inside
/// `area` and below the TUI header row (`area.y`). Returns `None` when fewer
/// than 3 rows (borders + at least 1 row) fit.
pub(crate) fn completion_rect(anchor: Rect, area: Rect, shown: usize) -> Option<Rect> {
    if shown == 0 {
        return None;
    }
    let shown = shown.min(MENU_ROWS);
    // Leave the header row (`area.y`) alone and stay inside the frame on inline/short terminals.
    let min_y = area.y.saturating_add(1);
    let avail_above = anchor.y.saturating_sub(min_y);
    let height = (shown as u16 + 2).min(avail_above).min(area.height);
    if height < 3 {
        return None;
    }
    let y = anchor.y.saturating_sub(height);
    let rect = Rect::new(anchor.x, y, anchor.width.min(80), height).intersection(area);
    (rect.height >= 3 && rect.width >= 3).then_some(rect)
}

/// Would the completion list fit above the composer? The key handler and
/// the renderer must agree: a list that cannot be drawn must not own the
/// keys, or Enter would complete an invisible list instead of sending the
/// prompt.
pub(crate) fn completion_visible(anchor: Rect, area: Rect, shown: usize) -> bool {
    completion_rect(anchor, area, shown).is_some()
}

fn truncate_width(s: &str, max_width: usize) -> String {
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

/// Compute the viewport start offset so `selected` stays inside `[offset, offset + visible)`.
pub(crate) fn completion_window_offset(
    total: usize,
    visible: usize,
    selected: usize,
    prev_offset: usize,
) -> usize {
    if total <= visible || visible == 0 {
        return 0;
    }
    let sel = selected.min(total - 1);
    let max_off = total - visible;
    let mut off = prev_offset.min(max_off);
    if sel < off {
        off = sel;
    } else if sel >= off + visible {
        off = sel + 1 - visible;
    }
    off
}

/// Slash and `@` completion list, drawn just above the composer.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn draw_completion(
    f: &mut Frame,
    anchor: Rect,
    rows: &[Row],
    picks: &[usize],
    selected: usize,
) {
    let mut off = 0usize;
    draw_completion_scrollable(f, anchor, rows, picks, selected, &mut off, None);
}

/// Slash and `@` completion list with an optional border hint (e.g. file-index cap).
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn draw_completion_with_hint(
    f: &mut Frame,
    anchor: Rect,
    rows: &[Row],
    picks: &[usize],
    selected: usize,
    hint: Option<&str>,
) {
    let mut off = 0usize;
    draw_completion_scrollable(f, anchor, rows, picks, selected, &mut off, hint);
}

fn format_row_line(
    prefix: Option<Span<'static>>,
    row: &Row,
    max_w: usize,
    is_selected: bool,
) -> Line<'static> {
    let prefix_w = prefix
        .as_ref()
        .map_or(0, |s| UnicodeWidthStr::width(s.content.as_ref()));
    let body_w = max_w.saturating_sub(prefix_w);
    let mut spans = Vec::with_capacity(3);
    if let Some(p) = prefix {
        spans.push(p);
    }
    if row.detail.is_empty() || body_w == 0 {
        spans.push(Span::raw(truncate_width(&row.display, body_w)));
    } else {
        let disp = truncate_width(&row.display, body_w);
        let disp_w = UnicodeWidthStr::width(disp.as_str());
        spans.push(Span::raw(disp));
        let rem = body_w.saturating_sub(disp_w + 2);
        if rem >= 4 {
            spans.push(Span::styled(
                format!("  {}", truncate_width(&row.detail, rem)),
                style::dim(),
            ));
        }
    }
    let line = Line::from(spans);
    if is_selected {
        line.style(style::selected())
    } else {
        line
    }
}

/// Scrollable slash/`@`/`$` completion popup keeping `MENU_ROWS` as a viewport
/// window over all ranked matches and showing a range indicator (`1-8/N`).
pub(crate) fn draw_completion_scrollable(
    f: &mut Frame,
    anchor: Rect,
    rows: &[Row],
    picks: &[usize],
    selected: usize,
    scroll_offset: &mut usize,
    hint: Option<&str>,
) {
    if picks.is_empty() {
        *scroll_offset = 0;
        return;
    }
    let shown = picks.len().min(MENU_ROWS);
    let Some(rect) = completion_rect(anchor, f.area(), shown) else {
        return;
    };
    let inner_h = rect.height.saturating_sub(2) as usize;
    if inner_h == 0 {
        return;
    }
    let sel = clamp(picks, selected);
    let offset = completion_window_offset(picks.len(), inner_h, sel, *scroll_offset);
    *scroll_offset = offset;
    let end = (offset + inner_h).min(picks.len());

    let title = if picks.len() > inner_h {
        format!("Complete ({}-{}/{})", offset + 1, end, picks.len())
    } else {
        "Complete".to_string()
    };
    let mut block = block(&title);
    if let Some(h) = hint.filter(|s| !s.is_empty())
        && rect.width >= 20
    {
        let label = truncate_width(h, rect.width.saturating_sub(4) as usize);
        block =
            block.title_bottom(Line::styled(format!(" {label} "), style::dim()).right_aligned());
    }
    let inner = block.inner(rect);
    let max_w = inner.width as usize;
    let lines: Vec<Line> = picks[offset..end]
        .iter()
        .enumerate()
        .map(|(rel, &i)| format_row_line(None, &rows[i], max_w, offset + rel == sel))
        .collect();
    f.render_widget(Clear, rect);
    f.render_widget(block, rect);
    f.render_widget(Paragraph::new(lines), inner);
}

/// Non-interactive loading placeholder for `@` completion while the background
/// file index is still running.
pub(crate) fn draw_completion_loading(f: &mut Frame, anchor: Rect) {
    let Some(rect) = completion_rect(anchor, f.area(), 1) else {
        return;
    };
    f.render_widget(Clear, rect);
    let block = block("Complete");
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    if inner.height > 0 && inner.width > 0 {
        f.render_widget(
            Paragraph::new(Line::styled("Indexing files...", style::dim())),
            inner,
        );
    }
}

fn footer_height(kind: Kind) -> u16 {
    match kind {
        Kind::Models | Kind::Agents | Kind::Mcp | Kind::Review => 2,
        Kind::Permissions | Kind::ReviewBranch | Kind::ReviewCommit | Kind::ReviewCustom => 1,
    }
}

/// `Reasoning: low · medium · high · max`, active level bold, others dim.
fn reasoning_line(picker: &Picker) -> Line<'static> {
    let list = picker.chosen_variants();
    let mut spans = vec![Span::styled("Reasoning: ", style::dim())];
    if list.is_empty() {
        spans.push(Span::styled("none", style::dim()));
        return Line::from(spans);
    }
    for (i, variant) in list.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled(" · ", style::dim()));
        }
        let hl = if picker.variant == Some(i) {
            style::accent().add_modifier(Modifier::BOLD)
        } else {
            style::dim()
        };
        spans.push(Span::styled(variant.clone(), hl));
    }
    Line::from(spans)
}

/// Centered picker overlay with a filter input line and a per-kind footer.
pub(crate) fn draw_picker(f: &mut Frame, area: Rect, picker: &Picker) {
    let picks = picker.picks();
    let footer = footer_height(picker.kind);
    let box_width = 80u16.min(area.width);
    let inner_width = box_width.saturating_sub(2).max(1) as usize;
    let empty_lines: Vec<Line<'static>> = if picks.is_empty() {
        let msg = if picker.rows.is_empty() {
            picker.empty_message.unwrap_or("No items")
        } else {
            "No matches"
        };
        crate::composer::wrap_words(msg, inner_width)
            .into_iter()
            .map(|row| Line::styled(row, style::dim()))
            .collect()
    } else {
        Vec::new()
    };
    let list_rows = if picks.is_empty() {
        empty_lines.len().max(1)
    } else {
        picks.len().min(10)
    };
    let height = list_rows as u16 + 3 + footer;
    let sel = clamp(&picks, picker.selected);
    let list_h = (list_rows).min(area.height as usize);
    let offset = if picks.len() <= list_rows {
        0
    } else {
        sel.saturating_sub(list_rows / 2)
            .min(picks.len().saturating_sub(list_rows))
    };
    let end = (offset + list_rows).min(picks.len());
    let title = if picks.len() > list_rows && list_h > 0 {
        format!("{} ({}-{}/{})", picker.title, offset + 1, end, picks.len())
    } else {
        picker.title.to_string()
    };
    let rect = crate::view::centered(area, 80, height);
    f.render_widget(Clear, rect);
    let block = block(&title);
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    if inner.height == 0 {
        return;
    }
    let [input_area, list_area, footer_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(footer),
    ])
    .areas(inner);
    let keep = input_area.width.saturating_sub(4).max(1) as usize;
    let (before, after, cursor_col) = picker.filter.visible_parts(keep);
    let input = Line::from(vec![
        Span::styled("> ", style::accent()),
        Span::raw(before),
        Span::styled("▏", style::dim()),
        Span::raw(after),
    ]);
    f.render_widget(Paragraph::new(input), input_area);
    let cx = input_area
        .x
        .saturating_add(2 + cursor_col as u16)
        .min(input_area.x + input_area.width.saturating_sub(1));
    f.set_cursor_position((cx, input_area.y));
    if picks.is_empty() {
        if list_area.height > 0 {
            f.render_widget(Paragraph::new(empty_lines), list_area);
        }
    } else if list_area.height > 0 {
        let vis_h = list_area.height as usize;
        let vis_offset = if picks.len() <= vis_h {
            0
        } else {
            sel.saturating_sub(vis_h / 2).min(picks.len() - vis_h)
        };
        let vis_end = (vis_offset + vis_h).min(picks.len());
        let show_dot = picker.kind == Kind::Permissions
            || picker.kind == Kind::Agents
            || picker.kind == Kind::Mcp
            || picker.active.is_some()
            || !picker.active_values.is_empty();
        let max_w = list_area.width as usize;
        let lines: Vec<Line> = picks[vis_offset..vis_end]
            .iter()
            .enumerate()
            .map(|(rel, &i)| {
                let row = &picker.rows[i];
                let prefix = if show_dot {
                    let on = picker.active.as_deref() == Some(row.value.as_str())
                        || picker.active_values.contains(row.value.as_str());
                    Some(Span::styled(
                        if on { "● " } else { "  " },
                        if on { style::accent() } else { style::dim() },
                    ))
                } else {
                    None
                };
                format_row_line(prefix, row, max_w, vis_offset + rel == sel)
            })
            .collect();
        f.render_widget(Paragraph::new(lines), list_area);
    }
    match picker.kind {
        Kind::Models => {
            let [reasoning_area, hint_area] =
                Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(footer_area);
            f.render_widget(Paragraph::new(reasoning_line(picker)), reasoning_area);
            f.render_widget(
                Paragraph::new("Up/Down move · Tab reasoning · Enter apply · Esc cancel")
                    .style(style::dim()),
                hint_area,
            );
        }
        Kind::Agents | Kind::Mcp => {
            let [detail_area, hint_area] =
                Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(footer_area);
            let detail_text = picker
                .chosen()
                .map(|row| truncate_width(&row.detail, footer_area.width as usize))
                .unwrap_or_default();
            f.render_widget(Paragraph::new(detail_text).style(style::dim()), detail_area);
            f.render_widget(
                Paragraph::new("Up/Down move · Enter apply · Esc cancel").style(style::dim()),
                hint_area,
            );
        }
        Kind::Review => {
            let [detail_area, hint_area] =
                Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(footer_area);
            let detail_text = picker
                .chosen()
                .map(|row| truncate_width(&row.detail, footer_area.width as usize))
                .unwrap_or_default();
            f.render_widget(Paragraph::new(detail_text).style(style::dim()), detail_area);
            f.render_widget(
                Paragraph::new("Up/Down move · Enter select · Esc cancel").style(style::dim()),
                hint_area,
            );
        }
        Kind::ReviewBranch | Kind::ReviewCommit => {
            f.render_widget(
                Paragraph::new("Up/Down move · Type name/ref · Enter review · Esc back")
                    .style(style::dim()),
                footer_area,
            );
        }
        Kind::ReviewCustom => {
            f.render_widget(
                Paragraph::new("Type instructions · Enter start review · Esc back")
                    .style(style::dim()),
                footer_area,
            );
        }
        Kind::Permissions => {
            f.render_widget(
                Paragraph::new("Up/Down move · Enter apply · Esc cancel").style(style::dim()),
                footer_area,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows() -> Vec<Row> {
        vec![
            row("new", "/new - start a session", "new"),
            row("sessions", "/sessions - resume", "sessions"),
            row("news", "/news - fake", "news"),
            row("review", "/review - review the diff", "review"),
        ]
    }

    #[test]
    fn slash_query_needs_a_lone_slash_token() {
        assert_eq!(slash_query("/"), Some(""));
        assert_eq!(slash_query("/new"), Some("new"));
        assert_eq!(slash_query("  /re"), Some("re"));
        assert_eq!(slash_query("/new "), None);
        assert_eq!(slash_query("hello /new"), None);
        assert_eq!(slash_query(""), None);
    }

    #[test]
    fn rank_puts_prefix_matches_before_substrings() {
        let picks = rank("new", &rows(), MENU_ROWS);
        assert_eq!(picks, vec![0, 2]);
        let picks = rank("view", &rows(), MENU_ROWS);
        assert_eq!(picks, vec![3]);
        assert_eq!(rank("", &rows(), 2), vec![0, 1]);
        assert_eq!(rank("zzz", &rows(), 8), Vec::<usize>::new());
    }

    #[test]
    fn at_token_finds_the_path_being_typed() {
        assert_eq!(
            at_token("look at @src/ma", 15),
            Some((8, 15, "src/ma".to_string()))
        );
        assert_eq!(at_token("@a", 2), Some((0, 2, "a".to_string())));
        assert_eq!(at_token("email@x", 7), None);
        assert_eq!(at_token("plain", 5), None);
        // Cursor inside the token still matches the whole token.
        assert_eq!(at_token("x @abc y", 5), Some((2, 6, "abc".to_string())));
    }

    #[test]
    fn at_token_parses_and_validates_quoted_paths_with_spaces() {
        assert_eq!(format_at_mention("src/main.rs"), "@src/main.rs");
        assert_eq!(
            format_at_mention("docs/my notes.md"),
            "@\"docs/my notes.md\""
        );

        // Unclosed quoted query with spaces while typing.
        let unclosed = "inspect @\"docs/my no";
        assert_eq!(
            at_token(unclosed, unclosed.chars().count()),
            Some((8, 20, "docs/my no".to_string()))
        );

        // Closed quoted mention with cursor inside or at closing quote.
        let closed = "read @\"docs/my notes.md\" next";
        assert_eq!(
            at_token(closed, 15),
            Some((5, 24, "docs/my notes.md".to_string()))
        );
        assert_eq!(
            at_token(closed, 24),
            Some((5, 24, "docs/my notes.md".to_string()))
        );
        // After the trailing space or inside `next`, token is inactive.
        assert_eq!(at_token(closed, 25), None);
        assert_eq!(at_token(closed, 28), None);

        // Invalid boundaries and stray unquoted quotes are rejected.
        assert_eq!(at_token("email@\"my file.md\"", 18), None);
        assert_eq!(at_token("@\"a b\"junk", 4), None);
        assert_eq!(at_token("@foo\"bar", 8), None);

        // Unclosed quote does not bleed across newline onto a second `@` token.
        let multi = "@\"unclosed\n@src/lib.rs";
        assert_eq!(at_token(multi, 5), Some((0, 10, "unclosed".to_string())));
        assert_eq!(
            at_token(multi, multi.chars().count()),
            Some((11, 22, "src/lib.rs".to_string()))
        );
    }

    #[test]
    fn choice_is_clamped_to_the_filtered_rows() {
        let mut picker = Picker::new(Kind::Agents, "Agents", rows());
        picker.filter = "review".into();
        picker.selected = 9;
        assert_eq!(picker.chosen().map(|r| r.value.as_str()), Some("review"));
        picker.filter = "zzz".into();
        assert_eq!(picker.chosen().map(|r| r.value.as_str()), None);
    }

    fn models_picker() -> Picker {
        let mut picker = Picker::new(
            Kind::Models,
            "Models",
            vec![
                detailed_row("a/x", "a/x", "X · mid · 200K · $1/$2 per 1M", "a/x"),
                detailed_row("b/y", "b/y", "Y · frontier · 128K · $3/$9 per 1M", "b/y"),
                detailed_row("c/z", "c/z", "Z · cheap · 32K · $0/$0 per 1M", "c/z"),
            ],
        );
        picker.variants.insert(
            "a/x".into(),
            vec!["low".into(), "medium".into(), "high".into(), "max".into()],
        );
        picker.variants.insert("c/z".into(), vec![]);
        picker
    }

    #[test]
    fn variant_cycling_wraps_and_resets_on_row_change() {
        let mut picker = models_picker();
        picker.follow(Some("max"));
        assert_eq!(picker.variant_label(), Some("max"));
        // Tab wraps from the last variant to the first, then walks up.
        picker.cycle_variant(false);
        assert_eq!(picker.variant_label(), Some("low"));
        picker.cycle_variant(false);
        assert_eq!(picker.variant_label(), Some("medium"));
        // Shift+Tab walks down and wraps from the first to the last.
        picker.cycle_variant(true);
        assert_eq!(picker.variant_label(), Some("low"));
        picker.cycle_variant(true);
        assert_eq!(picker.variant_label(), Some("max"));
        picker.cycle_variant(true);
        assert_eq!(picker.variant_label(), Some("high"));
        // A full lap of Tab returns to the start.
        for _ in 0..4 {
            picker.cycle_variant(false);
        }
        assert_eq!(picker.variant_label(), Some("high"));
        // A stale out-of-range index recovers instead of panicking.
        picker.variant = Some(99);
        picker.cycle_variant(false);
        assert_eq!(picker.variant_label(), Some("low"));
        picker.cycle_variant(true);
        assert_eq!(picker.variant_label(), Some("max"));

        // When variant is None, cycling starts cleanly: forward picks 0, backward picks len - 1.
        picker.variant = None;
        picker.cycle_variant(false);
        assert_eq!(picker.variant_label(), Some("low"));
        picker.variant = None;
        picker.cycle_variant(true);
        assert_eq!(picker.variant_label(), Some("max"));

        // Moving to another model resets: the preferred variant wins when the
        // new model lists it; a model with no variants selects none.
        picker.selected = 2;
        picker.follow(Some("high"));
        assert_eq!(picker.variant_label(), None);
        picker.selected = 0;
        picker.follow(Some("high"));
        assert_eq!(picker.variant_label(), Some("high"));
        // Without a preferred match the last variant wins.
        picker.selected = 1;
        picker.follow(Some("turbo"));
        assert_eq!(picker.variant_label(), None);
        picker.selected = 0;
        picker.follow(Some("turbo"));
        assert_eq!(picker.variant_label(), Some("max"));
    }

    #[test]
    fn restore_browsing_keeps_filter_row_and_cycled_variant() {
        let mut old = models_picker();
        old.follow(Some("max"));
        old.cycle_variant(false);
        assert_eq!(old.variant_label(), Some("low"));
        // Refresh adds a row in front; the chosen model and level survive.
        let mut next = models_picker();
        next.rows.insert(
            0,
            detailed_row("0/new", "0/new", "N · mid · 1K · $0/$0 per 1M", "0/new"),
        );
        next.restore_browsing(&old);
        next.follow(Some("max"));
        assert_eq!(next.chosen().map(|r| r.value.as_str()), Some("a/x"));
        assert_eq!(next.variant_label(), Some("low"));
        // A typed filter survives too.
        let mut old = models_picker();
        old.filter.insert_str("b/y");
        old.follow(None);
        let mut next = models_picker();
        next.restore_browsing(&old);
        assert_eq!(next.filter.text, "b/y");
        assert_eq!(next.chosen().map(|r| r.value.as_str()), Some("b/y"));
    }

    fn render(picker: &Picker) -> String {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;

        let mut terminal = Terminal::new(TestBackend::new(90, 24)).unwrap();
        terminal.draw(|f| draw_picker(f, f.area(), picker)).unwrap();
        let buffer = terminal.backend().buffer().clone();
        buffer.content.iter().map(|cell| cell.symbol()).collect()
    }

    #[test]
    fn models_overlay_shows_reasoning_footer() {
        let mut picker = models_picker();
        picker.follow(Some("max"));
        let text = render(&picker);
        assert!(text.contains("Models"), "{text}");
        assert!(
            text.contains("Reasoning: low · medium · high · max"),
            "{text}"
        );
        assert!(
            text.contains("Tab reasoning · Enter apply · Esc cancel"),
            "{text}"
        );
        // A model without variants still shows the footer cleanly.
        picker.selected = 2;
        picker.follow(Some("max"));
        let text = render(&picker);
        assert!(text.contains("Reasoning: none"), "{text}");
    }

    #[test]
    fn permissions_overlay_marks_the_active_mode() {
        let mut picker = Picker::new(
            Kind::Permissions,
            "Permissions",
            vec![
                detailed_row("bypass", "bypass", "Bypass", "bypass"),
                detailed_row("auto", "auto", "Auto", "auto"),
                detailed_row("ask", "ask", "Ask", "ask"),
            ],
        );
        picker.active = Some("auto".into());
        let text = render(&picker);
        assert!(text.contains("Permissions"), "{text}");
        assert!(text.contains("●"), "{text}");
        assert!(text.contains("Enter apply · Esc cancel"), "{text}");
    }

    #[test]
    fn inline_completion_respects_nonzero_area_origin_and_preserves_header() {
        use ratatui::backend::{Backend, TestBackend};
        use ratatui::layout::Position;
        use ratatui::{Terminal, TerminalOptions, Viewport};

        let mut backend = TestBackend::new(120, 40);
        backend.set_cursor_position(Position::new(0, 39)).unwrap();
        let mut terminal = Terminal::with_options(
            backend,
            TerminalOptions {
                viewport: Viewport::Inline(14),
            },
        )
        .unwrap();

        let many: Vec<Row> = (0..8)
            .map(|i| {
                row(
                    format!("cmd{i}"),
                    format!("/cmd{i} - action {i}"),
                    format!("cmd{i}"),
                )
            })
            .collect();
        let picks: Vec<usize> = (0..8).collect();
        let mut got_rect = None;

        terminal
            .draw(|f| {
                let area = f.area();
                assert!(area.y > 0, "inline viewport should start below row 0");
                let header = Rect::new(area.x, area.y, area.width, 1);
                let anchor = Rect::new(area.x, area.y + 10, area.width, 3);
                f.render_widget(Paragraph::new("freedas · header"), header);
                got_rect = completion_rect(anchor, area, picks.len());
                assert!(completion_visible(anchor, area, picks.len()));
                draw_completion(f, anchor, &many, &picks, 0);
            })
            .unwrap();

        let rect = got_rect.expect("completion popup should fit above composer");
        let area = terminal.get_frame().area();
        assert!(rect.y > area.y, "rect={rect:?} area={area:?}");
        assert!(rect.bottom() <= area.y + 10, "rect={rect:?}");
        assert!(rect.bottom() <= area.bottom(), "rect={rect:?}");

        let buf = terminal.backend().buffer();
        let header_row: String = (0..20).map(|x| buf[(x, area.y)].symbol()).collect();
        assert!(header_row.contains("freedas · header"), "{header_row:?}");

        // Loading placeholder also stays strictly below header and inside inline area.
        terminal
            .draw(|f| {
                let area = f.area();
                let header = Rect::new(area.x, area.y, area.width, 1);
                let anchor = Rect::new(area.x, area.y + 10, area.width, 3);
                f.render_widget(Paragraph::new("freedas · header"), header);
                draw_completion_loading(f, anchor);
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        let header_row: String = (0..20).map(|x| buf[(x, area.y)].symbol()).collect();
        assert!(header_row.contains("freedas · header"), "{header_row:?}");
        let all: String = buf.content.iter().map(|c| c.symbol()).collect();
        assert!(all.contains("Indexing files..."), "{all}");

        // Tall composer leaving only 1 row under header hides completion cleanly.
        let tight_anchor = Rect::new(area.x, area.y + 2, area.width, 11);
        assert!(!completion_visible(tight_anchor, area, picks.len()));
    }

    #[test]
    fn agents_models_and_mcp_overlays_render_active_dot_and_empty_guidance() {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;

        let mut agents = Picker::new(
            Kind::Agents,
            "Agents",
            vec![
                detailed_row("build", "build [primary]", "Default", "build"),
                detailed_row("plan", "plan [primary]", "Deep Plan", "plan"),
            ],
        );
        agents.active = Some("plan".into());
        let text = render(&agents);
        assert!(text.contains("● plan [primary]"), "{text}");
        assert!(!text.contains("● build [primary]"), "{text}");

        let mut models = models_picker();
        models.active = Some("b/y".into());
        let text = render(&models);
        assert!(text.contains("● b/y"), "{text}");
        assert!(!text.contains("● a/x"), "{text}");

        let mut mcp = Picker::new(
            Kind::Mcp,
            "MCP servers",
            vec![
                row("fs", "fs · configured (connects on turn)", "fs"),
                row("gh", "gh · disabled (off)", "gh"),
            ],
        );
        mcp.active_values.insert("fs".into());
        let text = render(&mcp);
        assert!(text.contains("● fs"), "{text}");
        assert!(!text.contains("● gh"), "{text}");

        let mut empty_mcp = Picker::new(Kind::Mcp, "MCP servers", Vec::new());
        empty_mcp.empty_message =
            Some("No MCP servers configured. Add one with: freedas mcp add <name> -- <cmd>");
        let wide_text = render(&empty_mcp);
        assert!(
            wide_text.contains(
                "No MCP servers configured. Add one with: freedas mcp add <name> -- <cmd>"
            ),
            "{wide_text}"
        );
        let mut narrow = Terminal::new(TestBackend::new(60, 14)).unwrap();
        narrow
            .draw(|f| draw_picker(f, f.area(), &empty_mcp))
            .unwrap();
        let narrow_text: String = narrow
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(
            narrow_text.contains("No MCP servers configured."),
            "{narrow_text}"
        );
        assert!(narrow_text.contains("freedas mcp add"), "{narrow_text}");
        assert!(narrow_text.contains("<name> -- <cmd>"), "{narrow_text}");
    }

    #[test]
    fn rank_favors_segment_boundaries_and_shallower_paths_for_tui_view() {
        let rows = vec![
            row(
                "docs/architecture/tui/overview.md",
                "docs/architecture/tui/overview.md",
                "docs/architecture/tui/overview.md",
            ),
            row(
                "crates/freedas-core/src/tui_view_legacy.rs",
                "crates/freedas-core/src/tui_view_legacy.rs",
                "crates/freedas-core/src/tui_view_legacy.rs",
            ),
            row(
                "crates/freedas-tui/src/review_panel.rs",
                "crates/freedas-tui/src/review_panel.rs",
                "crates/freedas-tui/src/review_panel.rs",
            ),
            row(
                "crates/freedas-tui/src/view.rs",
                "crates/freedas-tui/src/view.rs",
                "crates/freedas-tui/src/view.rs",
            ),
            row(
                "tests/fixtures/deep/tui/view/snapshot.txt",
                "tests/fixtures/deep/tui/view/snapshot.txt",
                "tests/fixtures/deep/tui/view/snapshot.txt",
            ),
        ];
        let picks = rank("tui/view", &rows, 10);
        assert_eq!(rows[picks[0]].value, "crates/freedas-tui/src/view.rs");

        let depth_rows = vec![
            row("a/b/c/view.rs", "a/b/c/view.rs", "a/b/c/view.rs"),
            row("a/view.rs", "a/view.rs", "a/view.rs"),
            row(
                "crates/longer/view_helper.rs",
                "x",
                "crates/longer/view_helper.rs",
            ),
        ];
        let view_picks = rank("view", &depth_rows, 10);
        assert_eq!(depth_rows[view_picks[0]].value, "a/view.rs");
    }

    #[test]
    fn dollar_token_matches_skills_and_ignores_env_and_positional_vars() {
        assert_eq!(
            dollar_token("run $tui-p", 10),
            Some((4, 10, "tui-p".into()))
        );
        assert_eq!(dollar_token("run $", 5), Some((4, 5, String::new())));
        assert_eq!(
            dollar_token("use $freedas:debug next", 16),
            Some((4, 18, "freedas:debug".into()))
        );
        assert_eq!(dollar_token("echo $HOME", 10), None);
        assert_eq!(dollar_token("echo $API_KEY", 13), None);
        assert_eq!(dollar_token("echo $1", 7), None);
        assert_eq!(dollar_token("echo $$", 7), None);
        assert_eq!(dollar_token("echo $(pwd)", 11), None);
        assert_eq!(dollar_token("echo ${FOO}", 11), None);
    }

    #[test]
    fn draw_completion_renders_row_detail_and_index_cap_hint() {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;

        let mut terminal = Terminal::new(TestBackend::new(90, 20)).unwrap();
        let rows = vec![
            detailed_row(
                "openai/gpt-5.4",
                "openai/gpt-5.4",
                "GPT 5.4 · mid · 400K",
                "openai/gpt-5.4",
            ),
            detailed_row(
                "workspace-write",
                "workspace-write",
                "write inside workspace only",
                "workspace-write",
            ),
        ];
        let picks = vec![0, 1];
        terminal
            .draw(|f| {
                let anchor = Rect::new(0, 14, 90, 3);
                draw_completion_with_hint(
                    f,
                    anchor,
                    &rows,
                    &picks,
                    0,
                    Some("capped at 10,000 files"),
                );
            })
            .unwrap();
        let text: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(text.contains("GPT 5.4 · mid · 400K"), "{text}");
        assert!(text.contains("write inside workspace only"), "{text}");
        assert!(text.contains("10,000"), "{text}");
    }

    #[test]
    fn rank_with_scratch_matches_rank_across_repeated_calls() {
        let rows = vec![
            row("Crates/Freedas-Tui/src/View.rs", "View.rs", "View.rs"),
            row("crates/freedas-core/src/lib.rs", "lib.rs", "lib.rs"),
            row("README.md", "README.md", "README.md"),
        ];
        let mut scratch = RankScratch::default();
        let p1 = rank_with_scratch("ftv", &rows, 8, &mut scratch);
        let p2 = rank_with_scratch("corelib", &rows, 8, &mut scratch);
        assert_eq!(p1, rank("ftv", &rows, 8));
        assert_eq!(p2, rank("corelib", &rows, 8));
        assert_eq!(p1, vec![0]);
        assert_eq!(p2, vec![1]);
    }

    #[test]
    fn draw_completion_scrollable_tracks_selection_beyond_eight_items() {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;

        let mut terminal = Terminal::new(TestBackend::new(90, 20)).unwrap();
        let rows: Vec<Row> = (0..15)
            .map(|i| {
                row(
                    format!("item-{i:02}"),
                    format!("item-{i:02}"),
                    format!("item-{i:02}"),
                )
            })
            .collect();
        let picks: Vec<usize> = (0..15).collect();

        let render_sel =
            |term: &mut Terminal<TestBackend>, sel: usize, mut off: usize| -> (String, usize) {
                term.draw(|f| {
                    let anchor = Rect::new(0, 14, 90, 3);
                    draw_completion_scrollable(f, anchor, &rows, &picks, sel, &mut off, None);
                })
                .unwrap();
                let text: String = term
                    .backend()
                    .buffer()
                    .content
                    .iter()
                    .map(|c| c.symbol())
                    .collect();
                (text, off)
            };

        let (top_text, off0) = render_sel(&mut terminal, 0, 0);
        assert_eq!(off0, 0);
        assert!(top_text.contains("Complete (1-8/15)"), "{top_text}");
        assert!(top_text.contains("item-00"), "{top_text}");
        assert!(!top_text.contains("item-14"), "{top_text}");

        let (mid_text, off1) = render_sel(&mut terminal, 10, off0);
        assert_eq!(off1, 3);
        assert!(mid_text.contains("Complete (4-11/15)"), "{mid_text}");
        assert!(mid_text.contains("item-10"), "{mid_text}");

        let (bot_text, off2) = render_sel(&mut terminal, 14, off1);
        assert_eq!(off2, 7);
        assert!(bot_text.contains("Complete (8-15/15)"), "{bot_text}");
        assert!(bot_text.contains("item-14"), "{bot_text}");
        assert!(!bot_text.contains("item-00"), "{bot_text}");
    }

    #[test]
    fn picker_supports_paging_home_end_and_midstring_filter_cursor() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;

        let kev = |code: KeyCode, mods: KeyModifiers| KeyEvent::new(code, mods);
        let rows: Vec<Row> = (0..25)
            .map(|i| {
                row(
                    format!("opt-{i:02}"),
                    format!("Option {i:02}"),
                    format!("opt-{i:02}"),
                )
            })
            .collect();
        let mut picker = Picker::new(Kind::Agents, "Agents", rows);

        assert!(picker.handle_key(kev(KeyCode::PageDown, KeyModifiers::NONE), None));
        assert_eq!(picker.selected, 10);
        assert!(picker.handle_key(kev(KeyCode::End, KeyModifiers::NONE), None));
        assert_eq!(picker.selected, 24);
        assert!(picker.handle_key(kev(KeyCode::PageUp, KeyModifiers::NONE), None));
        assert_eq!(picker.selected, 14);
        assert!(picker.handle_key(kev(KeyCode::Home, KeyModifiers::NONE), None));
        assert_eq!(picker.selected, 0);

        for c in "ac".chars() {
            assert!(picker.handle_key(kev(KeyCode::Char(c), KeyModifiers::NONE), None));
        }
        assert!(picker.handle_key(kev(KeyCode::Left, KeyModifiers::NONE), None));
        assert!(picker.handle_key(kev(KeyCode::Char('b'), KeyModifiers::NONE), None));
        assert_eq!(picker.filter.text, "abc");
        assert_eq!(picker.filter.cursor, 2);

        // Ctrl+End moves list selection when filter is non-empty; plain Home moves filter cursor.
        picker.filter = "".into();
        assert!(picker.handle_key(kev(KeyCode::Char('a'), KeyModifiers::NONE), None));
        assert!(picker.handle_key(kev(KeyCode::Char('c'), KeyModifiers::NONE), None));
        assert!(picker.handle_key(kev(KeyCode::Left, KeyModifiers::NONE), None));
        picker.filter.text = "opt".into();
        picker.filter.cursor = 2;
        assert!(picker.handle_key(kev(KeyCode::End, KeyModifiers::CONTROL), None));
        assert_eq!(picker.selected, 24);
        assert!(picker.handle_key(kev(KeyCode::Home, KeyModifiers::NONE), None));
        assert_eq!(picker.filter.cursor, 0);
        assert!(picker.handle_key(kev(KeyCode::Right, KeyModifiers::NONE), None));
        assert!(picker.handle_key(kev(KeyCode::Char('X'), KeyModifiers::NONE), None));
        assert_eq!(picker.filter.text, "oXpt");

        picker.filter = crate::approval::TextField {
            text: "opt".into(),
            cursor: 1,
        };
        let mut terminal = Terminal::new(TestBackend::new(90, 24)).unwrap();
        terminal
            .draw(|f| draw_picker(f, f.area(), &picker))
            .unwrap();
        let pos = terminal.get_cursor_position().unwrap();
        assert_eq!(pos.x, 9); // centered 80 inside 90 -> x=5, inner.x=6, "> " (2) + cursor_col 1 = 9
        let screen: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(screen.contains("> o▏pt"), "{screen}");
        assert!(screen.contains("(1-10/25)"), "{screen}");

        // Ctrl+N and Ctrl+P move selection even when filter text is non-empty.
        assert_eq!(picker.selected, 0);
        assert!(picker.handle_key(kev(KeyCode::Char('n'), KeyModifiers::CONTROL), None));
        assert_eq!(picker.selected, 1);
        assert!(picker.handle_key(kev(KeyCode::Char('p'), KeyModifiers::CONTROL), None));
        assert_eq!(picker.selected, 0);
    }

    #[test]
    fn draw_picker_truncates_long_details_cleanly_within_area() {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;

        let mut picker = Picker::new(
            Kind::Models,
            "Models",
            vec![detailed_row(
                "m1",
                "provider/model-name",
                "very long model description that overflows a 40-column modal list",
                "m1",
            )],
        );
        picker.active = Some("m1".into());
        let mut terminal = Terminal::new(TestBackend::new(40, 12)).unwrap();
        terminal
            .draw(|f| draw_picker(f, f.area(), &picker))
            .unwrap();
        let screen: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(screen.contains("● provider/model-name"), "{screen}");
        assert!(
            screen.contains('…'),
            "overflowing detail must truncate with ellipsis: {screen}"
        );
        assert!(!screen.contains("40-column modal list"), "{screen}");
    }

    #[test]
    fn rank_with_scratch_handles_prefix_saturation_unicode_and_partial_top_k() {
        // When prefix hits fill `limit`, fuzzy hits are skipped without changing top-K order.
        let mut rows = vec![
            row("src/alpha_deep/z/file.rs", "deep", "deep"),
            row("deep/alpha_fuzzy.rs", "fuzzy", "fuzzy"),
        ];
        for i in (0..12).rev() {
            rows.push(row(
                format!("src/{}/alpha_{i:02}.rs", "nested/".repeat(i % 3)),
                format!("p{i}"),
                format!("p{i}"),
            ));
        }
        rows.push(row("src/alpha.rs", "exact", "exact"));
        let mut scratch = RankScratch::default();
        let top5 = rank_with_scratch("src/alpha", &rows, 5, &mut scratch);
        assert_eq!(top5.len(), 5);
        assert_eq!(rows[top5[0]].key_lower, "src/alpha.rs");
        assert!(
            !top5
                .iter()
                .any(|&i| rows[i].key_lower == "deep/alpha_fuzzy.rs")
        );

        // Non-saturated `limit` includes fuzzy matches scored identically across scratch reuse.
        let all = rank_with_scratch("alpha", &rows, rows.len(), &mut scratch);
        assert_eq!(all.len(), rows.len());
        assert_eq!(all, rank("alpha", &rows, rows.len()));

        // Mixed ASCII and Unicode paths rank consistently across repeated scratch queries.
        let unicode_rows = vec![
            row("docs/notes_plain.rs", "plain", "plain"),
            row("café/naïve_lib.rs", "naive", "naive"),
            row("docs/über_view.rs", "uber", "uber"),
        ];
        let u1 = rank_with_scratch("ÜBer", &unicode_rows, 8, &mut scratch);
        let u2 = rank_with_scratch("café/naïve", &unicode_rows, 8, &mut scratch);
        assert_eq!(u1, vec![2]);
        assert_eq!(u2, vec![1]);
    }
}
