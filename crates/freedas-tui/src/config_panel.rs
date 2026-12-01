//! `/config` settings browser: grouped effective-config rows, search, cursor
//! editing, and a comment-preserving `0600` merge into the global config file.

use std::path::{Path, PathBuf};
use std::time::Instant;

use freedas_core::config::Config;
use freedas_core::paths::Paths;
use serde_json::{Value, json};
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Bool,
    Number,
    Text,
    List,
    ReadOnly,
}

#[derive(Clone, Debug)]
pub(crate) struct Row {
    pub category: &'static str,
    /// Key as shown inside its category, e.g. `recall.limit`.
    pub key: String,
    /// Dotted config path used when saving; empty for read-only rows.
    pub path: String,
    pub value: Value,
    pub kind: Kind,
}

pub(crate) struct Panel {
    pub rows: Vec<Row>,
    pub query: String,
    pub searching: bool,
    pub selected: usize,
    /// `(config path, edit buffer)` while the inline editor is open.
    pub editing: Option<(String, String)>,
    /// Character index of the cursor inside the active `editing` buffer.
    pub edit_cursor: usize,
    /// `(message, shown_at)`; the view drops it after a few seconds.
    pub notice: Option<(String, Instant)>,
}

/// Category/keys exposed by the browser, in display order.
const KEYS: [(&str, &[(&str, &str)]); 9] = [
    (
        "model",
        &[
            ("model", "model"),
            ("small_model", "small_model"),
            ("variant", "variant"),
            ("default_agent", "default_agent"),
            ("subagent_depth", "subagent_depth"),
            ("max_steps", "max_steps"),
            ("disabled_providers", "disabled_providers"),
        ],
    ),
    (
        "memory",
        &[
            ("enabled", "memory.enabled"),
            ("profile", "memory.profile"),
            ("recall.limit", "memory.recall.limit"),
            ("distill.enabled", "memory.distill.enabled"),
        ],
    ),
    (
        "router",
        &[
            ("mode", "router.mode"),
            ("quality_floor", "router.quality_floor"),
            ("max_escalations", "router.max_escalations"),
            ("learn", "router.learn"),
            ("budget_usd", "router.budget_usd"),
            ("window_5h_tokens", "router.window_5h_tokens"),
            ("weekly_tokens", "router.weekly_tokens"),
            ("window_5h_turns", "router.window_5h_turns"),
            ("weekly_turns", "router.weekly_turns"),
        ],
    ),
    (
        "standards",
        &[
            ("enabled", "standards.enabled"),
            ("commands", "standards.commands"),
            ("max_attempts", "standards.max_attempts"),
            ("block_on_failure", "standards.block_on_failure"),
            ("review", "standards.review"),
        ],
    ),
    (
        "sandbox",
        &[
            ("mode", "sandbox.mode"),
            ("policy", "sandbox.policy"),
            ("network", "sandbox.network"),
            ("writable_roots", "sandbox.writable_roots"),
        ],
    ),
    (
        "ui",
        &[
            ("theme", "theme"),
            ("vim_mode", "vim_mode"),
            ("no_alt_screen", "tui.no_alt_screen"),
            ("statusline", "tui.statusline"),
            ("collaboration_mode", "tui.collaboration_mode"),
            ("notifications", "tui.notifications"),
            ("notification_method", "tui.notification_method"),
            ("hooks_enabled", "hooks_enabled"),
            ("notify", "notify"),
            ("mcp_defer_threshold", "mcp_defer_threshold"),
            ("snapshots", "snapshots"),
            ("telemetry", "telemetry"),
        ],
    ),
    (
        "project",
        &[
            ("trust_project_code", "trust_project_code"),
            ("workspace", "workspace"),
            ("profile", "profile"),
            ("instructions", "instructions"),
            ("skills", "skills"),
            ("doc_max_bytes", "project_doc_max_bytes"),
            ("doc_fallbacks", "project_doc_fallback_filenames"),
            ("root_markers", "project_root_markers"),
        ],
    ),
    (
        "server",
        &[
            ("hostname", "server.hostname"),
            ("port", "server.port"),
            ("websearch.provider", "websearch.provider"),
        ],
    ),
    ("permissions", &[("permission_mode", "permission_mode")]),
];

const NULL: Value = Value::Null;

pub(crate) fn flatten(cfg: &Config) -> Vec<Row> {
    let snapshot = serde_json::to_value(cfg).unwrap_or_else(|_| json!({}));
    let mut rows = Vec::new();
    for (category, keys) in KEYS {
        for (key, path) in keys {
            let value = get(&snapshot, path);
            rows.push(Row {
                category,
                key: (*key).to_string(),
                path: (*path).to_string(),
                value: value.clone(),
                kind: kind_for(path, value),
            });
        }
    }
    for rule in snapshot["permission"]["rules"]
        .as_array()
        .into_iter()
        .flatten()
    {
        let field =
            |name: &str, fallback: &str| rule[name].as_str().unwrap_or(fallback).to_string();
        rows.push(Row {
            category: "permissions",
            key: format!("{} {}", field("action", "*"), field("resource", "*")),
            path: String::new(),
            value: json!(field("effect", "allow")),
            kind: Kind::ReadOnly,
        });
    }
    rows
}

fn is_nullable_router_u64(path: &str) -> bool {
    matches!(
        path,
        "router.window_5h_tokens"
            | "router.weekly_tokens"
            | "router.window_5h_turns"
            | "router.weekly_turns"
    )
}

fn is_nullable_router_number(path: &str) -> bool {
    path == "router.budget_usd" || is_nullable_router_u64(path)
}

fn kind_for(path: &str, value: &Value) -> Kind {
    match value {
        Value::Bool(_) => Kind::Bool,
        Value::Number(_) => Kind::Number,
        Value::Array(_) => Kind::List,
        // Nullable list/number fields serialize as null when unset; treat them
        // with their target kind so inline editing writes arrays/numbers rather
        // than bare strings.
        Value::Null if matches!(path, "notify" | "tui.statusline") => Kind::List,
        Value::Null if is_nullable_router_number(path) => Kind::Number,
        _ => Kind::Text,
    }
}

fn get<'a>(root: &'a Value, path: &str) -> &'a Value {
    let mut node = root;
    for key in path.split('.') {
        match node.get(key) {
            Some(next) => node = next,
            None => return &NULL,
        }
    }
    node
}

/// Text shown after a row's key. `read_only` permission rows render as
/// `= effect`.
pub(crate) fn value_text(row: &Row) -> String {
    if row.kind == Kind::ReadOnly {
        return format!("= {}", row.value.as_str().unwrap_or_default());
    }
    let text = edit_text(row);
    if text.is_empty() {
        "-".to_string()
    } else {
        text
    }
}

/// Format JSON numbers cleanly, trimming `f32`-to-`f64` cast precision noise
/// such as `0.800000011920929` back to `0.8`.
pub(crate) fn format_number(n: &serde_json::Number) -> String {
    if n.is_u64() || n.is_i64() {
        return n.to_string();
    }
    if let Some(f) = n.as_f64() {
        let f32_val = f as f32;
        if f.is_finite() && f64::from(f32_val) == f && f.fract() != 0.0 {
            let short = f32_val.to_string();
            let raw = n.to_string();
            if short.len() + 2 < raw.len() {
                return short;
            }
        }
    }
    n.to_string()
}

/// Prefill for the inline editor, without the display-only placeholder.
pub(crate) fn edit_text(row: &Row) -> String {
    match &row.value {
        Value::Bool(on) => (if *on { "on" } else { "off" }).to_string(),
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        Value::Array(items) => items
            .iter()
            .map(|item| item.as_str().unwrap_or_default().to_string())
            .collect::<Vec<_>>()
            .join(", "),
        Value::Number(n) => format_number(n),
        other => other.to_string(),
    }
}

/// Known discrete values for enum-like string settings, in cycle order.
pub(crate) fn allowed_values(path: &str) -> Option<&'static [&'static str]> {
    match path {
        "permission_mode" => Some(&["auto", "ask", "bypass"]),
        "sandbox.mode" => Some(&["auto", "on", "off"]),
        "sandbox.policy" => Some(&["workspace-write", "read-only", "full-access"]),
        "sandbox.network" => Some(&["deny", "allow"]),
        "variant" => Some(&["low", "medium", "high", "max"]),
        "theme" => Some(&["dark", "light", "high-contrast", "mono"]),
        "tui.collaboration_mode" => Some(&["default", "plan"]),
        "tui.notification_method" => Some(&["auto", "osc9", "bel", "off"]),
        _ => None,
    }
}

/// Step to the next (or previous) value in [`allowed_values`] for `path`.
pub(crate) fn cycle_allowed_value(path: &str, current: &str, back: bool) -> Option<&'static str> {
    let vals = allowed_values(path)?;
    if vals.is_empty() {
        return None;
    }
    let trimmed = current.trim();
    let idx = vals.iter().position(|v| trimmed.eq_ignore_ascii_case(v));
    let next = match (idx, back) {
        (Some(i), false) => (i + 1) % vals.len(),
        (Some(i), true) => (i + vals.len() - 1) % vals.len(),
        (None, false) => 0,
        (None, true) => vals.len() - 1,
    };
    Some(vals[next])
}

/// Parse and normalize an edited buffer string into a config JSON value.
pub(crate) fn parse_edit_value(row: &Row, raw: &str) -> Result<Value, String> {
    let text = raw.trim();
    match row.kind {
        Kind::ReadOnly => Err("read-only setting; edit freedas.jsonc directly".to_string()),
        Kind::Bool => {
            if crate::eq_any_ascii_ci(text, &["on", "true", "1", "yes"]) {
                Ok(json!(true))
            } else if crate::eq_any_ascii_ci(text, &["off", "false", "0", "no"]) {
                Ok(json!(false))
            } else {
                Err(format!("expected on/off or true/false, got `{text}`"))
            }
        }
        Kind::Number if is_nullable_router_number(&row.path) => {
            if text.is_empty()
                || text.eq_ignore_ascii_case("null")
                || text.eq_ignore_ascii_case("none")
            {
                return Ok(Value::Null);
            }
            if row.path == "router.budget_usd" {
                return match text.parse::<f64>() {
                    Ok(n) if n.is_finite() && n >= 0.0 => Ok(json!(n)),
                    _ => Err(format!(
                        "invalid router.budget_usd `{text}` (expected non-negative finite number or null)"
                    )),
                };
            }
            text.parse::<u64>()
                .map(|n| json!(n))
                .map_err(|_| format!("not a non-negative integer: {text}"))
        }
        Kind::Number if row.value.is_u64() => text
            .parse::<u64>()
            .map(|n| json!(n))
            .map_err(|_| format!("not a non-negative integer: {text}")),
        Kind::Number if row.value.is_i64() => text
            .parse::<i64>()
            .map(|n| json!(n))
            .map_err(|_| format!("not an integer: {text}")),
        Kind::Number => match text.parse::<f64>() {
            Ok(n) if n.is_finite() => Ok(json!(n)),
            _ => Err(format!("not a number: {text}")),
        },
        Kind::List => {
            if row.path == "tui.statusline"
                && (text.eq_ignore_ascii_case("default") || text.eq_ignore_ascii_case("null"))
            {
                return Ok(Value::Null);
            }
            let items: Vec<&str> = text
                .split(',')
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .collect();
            if row.path == "notify" && items.is_empty() {
                return Ok(Value::Null);
            }
            Ok(json!(items))
        }
        Kind::Text => match row.path.as_str() {
            "permission_mode" => {
                if text.eq_ignore_ascii_case("prompt") {
                    Ok(json!("ask"))
                } else {
                    freedas_core::config::PermissionMode::parse(text)
                        .map(|mode| json!(mode.as_str()))
                        .ok_or_else(|| {
                            format!(
                                "invalid permission_mode `{text}` (expected auto, ask/prompt/manual, or bypass)"
                            )
                        })
                }
            }
            "sandbox.mode" => {
                if text.eq_ignore_ascii_case("auto") {
                    Ok(json!("auto"))
                } else if crate::eq_any_ascii_ci(text, &["on", "true", "enabled"]) {
                    Ok(json!("on"))
                } else if crate::eq_any_ascii_ci(text, &["off", "false", "disabled"]) {
                    Ok(json!("off"))
                } else {
                    Err(format!(
                        "invalid sandbox.mode `{text}` (expected auto, on, or off)"
                    ))
                }
            }
            "sandbox.policy" => freedas_core::config::normalize_sandbox_policy(text)
                .map(|s| json!(s))
                .map_err(|e| e.to_string()),
            "sandbox.network" => freedas_core::config::normalize_sandbox_network(text)
                .map(|s| json!(s))
                .map_err(|e| e.to_string()),
            "tui.notification_method" => {
                if text.eq_ignore_ascii_case("none") {
                    Ok(json!("off"))
                } else {
                    freedas_core::config::normalize_notification_method(text)
                        .map(|s| json!(s))
                        .map_err(|e| e.to_string())
                }
            }
            "model" | "small_model" => {
                if text.is_empty() {
                    Ok(Value::Null)
                } else {
                    Ok(json!(freedas_core::config::normalize_model_alias(text)))
                }
            }
            "variant" | "theme" | "workspace" | "profile" | "tui.collaboration_mode"
                if text.is_empty() =>
            {
                Ok(Value::Null)
            }
            _ => Ok(json!(text)),
        },
    }
}

/// Set a dotted path, creating intermediate objects. Empty paths are ignored
/// so read-only rows cannot write.
pub(crate) fn set_path(root: &mut Value, path: &str, value: Value) {
    let mut parts = path.split('.').filter(|p| !p.is_empty());
    let Some(first) = parts.next() else { return };
    if !root.is_object() {
        *root = json!({});
    }
    let mut node = root;
    let mut part = first;
    for next in parts {
        let map = node.as_object_mut().expect("object built above");
        node = map.entry(part.to_string()).or_insert_with(|| json!({}));
        if !node.is_object() {
            *node = json!({});
        }
        part = next;
    }
    if let Some(map) = node.as_object_mut() {
        map.insert(part.to_string(), value);
    }
}

pub(crate) fn filter(query: &str, rows: &[Row]) -> Vec<Row> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return rows.to_vec();
    }
    let unicode_q = (!trimmed.is_ascii()).then(|| trimmed.to_lowercase());
    let uq = unicode_q.as_deref();
    rows.iter()
        .filter(|row| {
            crate::contains_query_ci(row.category, trimmed, uq)
                || crate::contains_query_ci(&row.key, trimmed, uq)
                || crate::contains_query_ci(&row.path, trimmed, uq)
                || crate::contains_query_ci(&value_text(row), trimmed, uq)
        })
        .cloned()
        .collect()
}

#[allow(dead_code)]
fn byte_index_at(s: &str, char_idx: usize) -> usize {
    s.char_indices().nth(char_idx).map_or(s.len(), |(i, _)| i)
}

impl Panel {
    pub(crate) fn new(cfg: &Config) -> Self {
        Self {
            rows: flatten(cfg),
            query: String::new(),
            searching: false,
            selected: 0,
            editing: None,
            edit_cursor: 0,
            notice: None,
        }
    }

    pub(crate) fn reload(&mut self, cfg: &Config) {
        self.rows = flatten(cfg);
        self.select(self.selected);
    }

    pub(crate) fn matches(&self) -> Vec<Row> {
        filter(&self.query, &self.rows)
    }

    pub(crate) fn selected_row(&self) -> Option<Row> {
        self.matches().get(self.selected).cloned()
    }

    pub(crate) fn move_by(&mut self, delta: isize) {
        let len = self.matches().len();
        if len == 0 {
            self.selected = 0;
            return;
        }
        self.selected = (self.selected as isize + delta).clamp(0, (len - 1) as isize) as usize;
    }

    pub(crate) fn select(&mut self, index: usize) {
        self.selected = index.min(self.matches().len().saturating_sub(1));
    }

    /// Open the inline editor on the selected row when it is text/number/list
    /// editable, placing `edit_cursor` at the end of the prefilled value.
    #[allow(dead_code)]
    pub(crate) fn begin_edit(&mut self) -> bool {
        let Some(row) = self.selected_row() else {
            return false;
        };
        if matches!(row.kind, Kind::ReadOnly | Kind::Bool) {
            return false;
        }
        let text = edit_text(&row);
        self.edit_cursor = text.chars().count();
        self.editing = Some((row.path, text));
        true
    }

    #[allow(dead_code)]
    pub(crate) fn cancel_edit(&mut self) {
        self.editing = None;
        self.edit_cursor = 0;
    }

    #[allow(dead_code)]
    pub(crate) fn edit_left(&mut self) {
        let Some((_, buf)) = &self.editing else {
            return;
        };
        let len = buf.chars().count();
        self.edit_cursor = self.edit_cursor.min(len).saturating_sub(1);
    }

    #[allow(dead_code)]
    pub(crate) fn edit_right(&mut self) {
        let Some((_, buf)) = &self.editing else {
            return;
        };
        let len = buf.chars().count();
        self.edit_cursor = (self.edit_cursor.min(len) + 1).min(len);
    }

    #[allow(dead_code)]
    pub(crate) fn edit_home(&mut self) {
        if self.editing.is_some() {
            self.edit_cursor = 0;
        }
    }

    #[allow(dead_code)]
    pub(crate) fn edit_end(&mut self) {
        if let Some((_, buf)) = &self.editing {
            self.edit_cursor = buf.chars().count();
        }
    }

    #[allow(dead_code)]
    pub(crate) fn edit_insert(&mut self, ch: char) {
        let Some((_, buf)) = &mut self.editing else {
            return;
        };
        let len = buf.chars().count();
        let pos = self.edit_cursor.min(len);
        let at = byte_index_at(buf, pos);
        buf.insert(at, ch);
        self.edit_cursor = pos + 1;
    }

    pub(crate) fn edit_insert_str(&mut self, s: &str) {
        if s.is_empty() {
            return;
        }
        let Some((_, buf)) = &mut self.editing else {
            return;
        };
        let len = buf.chars().count();
        let pos = self.edit_cursor.min(len);
        let at = byte_index_at(buf, pos);
        buf.insert_str(at, s);
        self.edit_cursor = pos + s.chars().count();
    }

    #[allow(dead_code)]
    pub(crate) fn edit_backspace(&mut self) {
        let Some((_, buf)) = &mut self.editing else {
            return;
        };
        let len = buf.chars().count();
        let pos = self.edit_cursor.min(len);
        if pos == 0 {
            self.edit_cursor = 0;
            return;
        }
        let from = byte_index_at(buf, pos - 1);
        let to = byte_index_at(buf, pos);
        buf.replace_range(from..to, "");
        self.edit_cursor = pos - 1;
    }

    #[allow(dead_code)]
    pub(crate) fn edit_delete(&mut self) {
        let Some((_, buf)) = &mut self.editing else {
            return;
        };
        let len = buf.chars().count();
        let pos = self.edit_cursor.min(len);
        if pos >= len {
            self.edit_cursor = len;
            return;
        }
        let from = byte_index_at(buf, pos);
        let to = byte_index_at(buf, pos + 1);
        buf.replace_range(from..to, "");
        self.edit_cursor = pos;
    }

    #[allow(dead_code)]
    pub(crate) fn edit_word_left(&mut self) {
        let Some((_, buf)) = &self.editing else {
            return;
        };
        let pos = self.edit_cursor.min(buf.chars().count());
        let at = byte_index_at(buf, pos);
        self.edit_cursor = pos.saturating_sub(crate::composer::word_left_char_steps(&buf[..at]));
    }

    #[allow(dead_code)]
    pub(crate) fn edit_word_right(&mut self) {
        let Some((_, buf)) = &self.editing else {
            return;
        };
        let pos = self.edit_cursor.min(buf.chars().count());
        let at = byte_index_at(buf, pos);
        self.edit_cursor = pos + crate::composer::word_right_char_steps(&buf[at..]);
    }

    #[allow(dead_code)]
    pub(crate) fn edit_delete_word(&mut self) {
        let Some((_, buf)) = &mut self.editing else {
            return;
        };
        let pos = self.edit_cursor.min(buf.chars().count());
        let to = byte_index_at(buf, pos);
        let step = crate::composer::word_left_char_steps(&buf[..to]);
        if step == 0 {
            return;
        }
        let start = pos - step;
        let from = byte_index_at(buf, start);
        buf.replace_range(from..to, "");
        self.edit_cursor = start;
    }

    #[allow(dead_code)]
    pub(crate) fn edit_clear_to_start(&mut self) {
        let Some((_, buf)) = &mut self.editing else {
            return;
        };
        let pos = self.edit_cursor.min(buf.chars().count());
        if pos == 0 {
            return;
        }
        let to = byte_index_at(buf, pos);
        buf.replace_range(..to, "");
        self.edit_cursor = 0;
    }

    #[allow(dead_code)]
    pub(crate) fn edit_kill_to_end(&mut self) {
        let Some((_, buf)) = &mut self.editing else {
            return;
        };
        let pos = self.edit_cursor.min(buf.chars().count());
        let from = byte_index_at(buf, pos);
        buf.truncate(from);
        self.edit_cursor = pos;
    }

    /// Replace the inline edit buffer and move `edit_cursor` to the end.
    pub(crate) fn set_edit_text(&mut self, next: &str) {
        if let Some((_, buf)) = &mut self.editing {
            *buf = next.to_string();
            self.edit_cursor = buf.chars().count();
        }
    }

    /// Character index of the active `edit_cursor` clamped to the buffer.
    pub(crate) fn edit_cursor_char(&self) -> usize {
        self.editing
            .as_ref()
            .map_or(0, |(_, buf)| self.edit_cursor.min(buf.chars().count()))
    }

    /// Terminal display column width of the edit buffer prefix before `edit_cursor`.
    pub(crate) fn edit_cursor_col(&self) -> usize {
        let Some((_, buf)) = &self.editing else {
            return 0;
        };
        let pos = self.edit_cursor.min(buf.chars().count());
        let byte_end = byte_index_at(buf, pos);
        UnicodeWidthStr::width(&buf[..byte_end])
    }
}

fn build_patch(path: &str, value: Value) -> std::io::Result<Value> {
    if path.trim().is_empty() || path.split('.').any(|seg| seg.is_empty()) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("invalid config path `{path}`"),
        ));
    }
    let mut patch = json!({});
    set_path(&mut patch, path, value);
    Ok(patch)
}

/// Merge one dotted key into the active global config file atomically with
/// `0600` permissions while preserving JSONC comments and formatting.
///
/// Returns the file written plus its previous bytes (`None` when the file did
/// not exist) so a failed reload can undo the write exactly.
pub(crate) fn save(
    paths: &Paths,
    path: &str,
    value: Value,
) -> std::io::Result<(PathBuf, Option<Vec<u8>>)> {
    let patch = build_patch(path, value)?;
    freedas_core::config::save_config_patch(paths, &patch)
}

/// Merge one dotted key into an explicit config file atomically with `0600`
/// permissions while preserving JSONC comments and formatting.
#[allow(dead_code)]
pub(crate) fn save_to_file(
    target: &Path,
    path: &str,
    value: Value,
) -> std::io::Result<Option<Vec<u8>>> {
    let patch = build_patch(path, value)?;
    freedas_core::config::save_config_patch_to_file(target, &patch)
}

#[cfg(test)]
mod tests {
    use super::*;
    use freedas_core::config::PermissionRule;

    #[test]
    fn flatten_covers_every_category() {
        let rows = flatten(&Config::default());
        let categories: Vec<&str> = rows.iter().map(|r| r.category).collect();
        for category in [
            "model",
            "memory",
            "router",
            "standards",
            "sandbox",
            "ui",
            "project",
            "server",
            "permissions",
        ] {
            assert!(categories.contains(&category), "missing {category}");
        }
        let recall = rows
            .iter()
            .find(|r| r.path == "memory.recall.limit")
            .unwrap();
        assert_eq!(recall.key, "recall.limit");
        assert_eq!(recall.kind, Kind::Number);
        assert_eq!(value_text(recall), "8");
        let theme = rows.iter().find(|r| r.path == "theme").unwrap();
        assert_eq!(value_text(theme), "-");
        let snapshots = rows.iter().find(|r| r.path == "snapshots").unwrap();
        assert_eq!(snapshots.kind, Kind::Bool);
        assert_eq!(value_text(snapshots), "on");
    }

    #[test]
    fn flatten_includes_expected_config_fields() {
        let rows = flatten(&Config::default());
        let find = |path: &str| rows.iter().find(|r| r.path == path).unwrap();

        assert_eq!(find("permission_mode").kind, Kind::Text);
        assert_eq!(value_text(find("permission_mode")), "auto");
        assert_eq!(find("sandbox.mode").kind, Kind::Text);
        assert_eq!(value_text(find("sandbox.mode")), "auto");
        assert_eq!(find("variant").kind, Kind::Text);
        assert_eq!(find("trust_project_code").kind, Kind::Bool);
        assert_eq!(value_text(find("trust_project_code")), "off");
        assert_eq!(find("max_steps").kind, Kind::Number);
        assert_eq!(value_text(find("max_steps")), "50");
        assert_eq!(find("notify").kind, Kind::List);
        assert_eq!(find("tui.no_alt_screen").kind, Kind::Bool);
        assert_eq!(find("tui.statusline").kind, Kind::List);
        assert_eq!(find("tui.collaboration_mode").kind, Kind::Text);
        assert_eq!(find("tui.notifications").kind, Kind::Bool);
        assert_eq!(find("tui.notification_method").kind, Kind::Text);
        assert_eq!(value_text(find("tui.notification_method")), "auto");
        assert_eq!(find("project_doc_max_bytes").kind, Kind::Number);
        assert_eq!(find("project_doc_fallback_filenames").kind, Kind::List);
        assert_eq!(find("project_root_markers").kind, Kind::List);
        assert_eq!(find("standards.block_on_failure").kind, Kind::Bool);
        assert_eq!(find("standards.review").kind, Kind::Bool);
        assert_eq!(find("sandbox.writable_roots").kind, Kind::List);
        assert_eq!(find("websearch.provider").kind, Kind::Text);
    }

    #[test]
    fn permission_rules_are_read_only_rows() {
        let mut cfg = Config::default();
        cfg.permission.rules = vec![PermissionRule::new("bash", "git push", "ask")];
        let rows = flatten(&cfg);
        let rule = rows
            .iter()
            .find(|r| r.category == "permissions" && r.kind == Kind::ReadOnly)
            .unwrap();
        assert_eq!(rule.key, "bash git push");
        assert!(rule.path.is_empty());
        assert_eq!(value_text(rule), "= ask");
    }

    #[test]
    fn set_path_creates_and_overwrites() {
        let mut root = json!({});
        set_path(&mut root, "memory.recall.limit", json!(12));
        assert_eq!(root["memory"]["recall"]["limit"], json!(12));
        set_path(&mut root, "memory.recall.limit", json!(4));
        assert_eq!(root["memory"]["recall"]["limit"], json!(4));
        set_path(&mut root, "snapshots", json!(false));
        assert_eq!(root["snapshots"], json!(false));
        // A scalar mid-path is replaced by the object the write needs.
        set_path(&mut root, "theme.name", json!("dark"));
        assert_eq!(root["theme"]["name"], json!("dark"));
        // Empty paths (read-only rows) never write.
        set_path(&mut root, "", json!("nope"));
        assert!(root.get("").is_none());
    }

    #[test]
    fn filter_matches_key_category_path_and_value() {
        let rows = flatten(&Config::default());
        let keys = |query: &str| -> Vec<String> {
            filter(query, &rows).iter().map(|r| r.key.clone()).collect()
        };
        assert!(keys("recall").contains(&"recall.limit".to_string()));
        assert!(keys("router").contains(&"quality_floor".to_string()));
        assert!(keys("standards").iter().all(|k| k != "quality_floor"));
        assert!(keys("deny").contains(&"network".to_string()));
        assert!(keys("tui.no_alt_screen").contains(&"no_alt_screen".to_string()));
        assert_eq!(filter("no-such-key", &rows).len(), 0);
        assert_eq!(filter("", &rows).len(), rows.len());
    }

    #[test]
    fn panel_cursor_editing_moves_inserts_and_deletes() {
        let mut panel = Panel::new(&Config::default());
        let model_idx = panel
            .matches()
            .iter()
            .position(|r| r.path == "model")
            .unwrap();
        panel.select(model_idx);
        assert!(panel.begin_edit());
        assert_eq!(panel.editing.as_ref().unwrap().1, "freedas/auto");
        assert_eq!(panel.edit_cursor, "freedas/auto".chars().count());

        panel.edit_home();
        assert_eq!(panel.edit_cursor, 0);
        panel.edit_right();
        panel.edit_insert('X');
        assert_eq!(panel.editing.as_ref().unwrap().1, "fXreedas/auto");
        assert_eq!(panel.edit_cursor, 2);

        panel.edit_left();
        panel.edit_delete();
        assert_eq!(panel.editing.as_ref().unwrap().1, "freedas/auto");
        assert_eq!(panel.edit_cursor, 1);

        panel.edit_backspace();
        assert_eq!(panel.editing.as_ref().unwrap().1, "reedas/auto");
        assert_eq!(panel.edit_cursor, 0);

        panel.edit_end();
        assert_eq!(panel.edit_cursor, "reedas/auto".chars().count());
        panel.edit_insert('é');
        assert_eq!(panel.editing.as_ref().unwrap().1, "reedas/autoé");
        panel.edit_left();
        panel.edit_insert('!');
        assert_eq!(panel.editing.as_ref().unwrap().1, "reedas/auto!é");
        assert_eq!(panel.edit_cursor_col(), "reedas/auto!".len());

        panel.edit_clear_to_start();
        assert_eq!(panel.editing.as_ref().unwrap().1, "é");
        assert_eq!(panel.edit_cursor, 0);

        panel.edit_insert('a');
        panel.edit_kill_to_end();
        assert_eq!(panel.editing.as_ref().unwrap().1, "a");

        panel.editing = Some(("notify".into(), "alpha beta gamma".into()));
        panel.edit_home();
        panel.edit_word_right();
        assert_eq!(panel.edit_cursor, 6);
        panel.edit_word_right();
        assert_eq!(panel.edit_cursor, 11);
        panel.edit_word_left();
        assert_eq!(panel.edit_cursor, 6);
        panel.edit_delete_word();
        assert_eq!(panel.editing.as_ref().unwrap().1, "beta gamma");

        assert!(allowed_values("permission_mode").is_some());
        assert!(allowed_values("sandbox.mode").is_some());
        assert!(allowed_values("model").is_none());

        panel.cancel_edit();
        assert!(panel.editing.is_none());
        assert_eq!(panel.edit_cursor, 0);
    }

    #[test]
    fn begin_edit_rejects_bool_and_readonly_rows() {
        let mut cfg = Config::default();
        cfg.permission.rules = vec![PermissionRule::new("bash", "git push", "ask")];
        let mut panel = Panel::new(&cfg);

        let bool_idx = panel
            .matches()
            .iter()
            .position(|r| r.path == "snapshots")
            .unwrap();
        panel.select(bool_idx);
        assert!(!panel.begin_edit());

        let ro_idx = panel
            .matches()
            .iter()
            .position(|r| r.kind == Kind::ReadOnly)
            .unwrap();
        panel.select(ro_idx);
        assert!(!panel.begin_edit());
    }

    #[test]
    fn parse_edit_value_validates_and_normalizes_settings() {
        let rows = flatten(&Config::default());
        let row = |path: &str| rows.iter().find(|r| r.path == path).unwrap();

        assert_eq!(
            parse_edit_value(row("permission_mode"), "prompt").unwrap(),
            json!("ask")
        );
        assert_eq!(
            parse_edit_value(row("permission_mode"), "manual").unwrap(),
            json!("ask")
        );
        assert_eq!(
            parse_edit_value(row("permission_mode"), "auto").unwrap(),
            json!("auto")
        );
        assert!(parse_edit_value(row("permission_mode"), "invalid").is_err());

        assert_eq!(
            parse_edit_value(row("sandbox.mode"), "on").unwrap(),
            json!("on")
        );
        assert!(parse_edit_value(row("sandbox.mode"), "nope").is_err());

        assert_eq!(
            parse_edit_value(row("notify"), "osascript, -e, beep").unwrap(),
            json!(["osascript", "-e", "beep"])
        );
        assert_eq!(parse_edit_value(row("notify"), "").unwrap(), Value::Null);
        assert_eq!(
            parse_edit_value(row("tui.statusline"), "default").unwrap(),
            Value::Null
        );
        assert_eq!(
            parse_edit_value(row("tui.statusline"), "").unwrap(),
            json!([])
        );
        assert_eq!(parse_edit_value(row("max_steps"), "25").unwrap(), json!(25));
        assert!(parse_edit_value(row("max_steps"), "-5").is_err());
        assert_eq!(parse_edit_value(row("variant"), "").unwrap(), Value::Null);
        assert_eq!(
            parse_edit_value(row("model"), "Auto").unwrap(),
            json!("freedas/auto")
        );
        assert_eq!(
            parse_edit_value(row("small_model"), "auto-cheap").unwrap(),
            json!("freedas/auto-cheap")
        );
        assert_eq!(
            parse_edit_value(row("sandbox.network"), "ALLOW").unwrap(),
            json!("allow")
        );
        assert_eq!(
            parse_edit_value(row("tui.notification_method"), "none").unwrap(),
            json!("off")
        );
    }

    #[test]
    fn jsonc_config_round_trips_through_save() {
        let root = std::env::temp_dir().join(format!("freedas-config-{}", std::process::id()));
        std::fs::remove_dir_all(&root).ok();
        std::fs::create_dir_all(root.join("config")).unwrap();
        let paths = Paths {
            home: root.join("home"),
            config_dir: root.join("config"),
            data_dir: root.join("data"),
            state_dir: root.join("state"),
            cache_dir: root.join("cache"),
            bin_dir: root.join("bin"),
            project_root: root.clone(),
        };
        std::fs::write(
            paths.global_config(),
            "{\n  // keep me\n  \"model\": \"freedas/auto\",\n  \"snapshots\": true,\n}\n",
        )
        .unwrap();
        save(&paths, "snapshots", json!(false)).unwrap();
        let raw = std::fs::read_to_string(paths.global_config()).unwrap();
        assert!(raw.contains("// keep me"), "comment lost:\n{raw}");
        let written: Value = freedas_core::config::parse_jsonc_value(&raw).unwrap();
        assert_eq!(written["snapshots"], json!(false));
        assert_eq!(written["model"], json!("freedas/auto"));
        let reloaded = freedas_core::config::load(&paths, true).unwrap();
        assert!(!reloaded.snapshots);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(paths.global_config())
                .unwrap()
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);
        }
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn save_targets_jsonc_and_explicit_file_preserving_comments() {
        let root =
            std::env::temp_dir().join(format!("freedas-config-jsonc-{}", std::process::id()));
        std::fs::remove_dir_all(&root).ok();
        std::fs::create_dir_all(root.join("config")).unwrap();
        let paths = Paths {
            home: root.join("home"),
            config_dir: root.join("config"),
            data_dir: root.join("data"),
            state_dir: root.join("state"),
            cache_dir: root.join("cache"),
            bin_dir: root.join("bin"),
            project_root: root.clone(),
        };
        let jsonc = paths.config_dir.join("freedas.jsonc");
        std::fs::write(
            &jsonc,
            "// header\n{\n  /* block */\n  \"model\": \"freedas/auto\",\n}\n",
        )
        .unwrap();
        let (written_path, prev) = save(&paths, "tui.no_alt_screen", json!(true)).unwrap();
        assert_eq!(written_path, jsonc);
        assert!(prev.is_some());
        let on_disk = std::fs::read_to_string(&jsonc).unwrap();
        assert!(on_disk.contains("// header"), "{on_disk}");
        assert!(on_disk.contains("/* block */"), "{on_disk}");
        let loaded = freedas_core::config::load(&paths, true).unwrap();
        assert!(loaded.tui.no_alt_screen);

        let custom_file = root.join("custom.jsonc");
        std::fs::write(&custom_file, "// custom\n{}\n").unwrap();
        save_to_file(&custom_file, "max_steps", json!(30)).unwrap();
        let custom_raw = std::fs::read_to_string(&custom_file).unwrap();
        assert!(custom_raw.contains("// custom"), "{custom_raw}");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&jsonc).unwrap().permissions().mode() & 0o777,
                0o600
            );
            assert_eq!(
                std::fs::metadata(&custom_file)
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o600
            );
        }
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn save_refuses_unparseable_config() {
        let root = std::env::temp_dir().join(format!("freedas-config-bad-{}", std::process::id()));
        std::fs::remove_dir_all(&root).ok();
        std::fs::create_dir_all(root.join("config")).unwrap();
        let paths = Paths {
            home: root.join("home"),
            config_dir: root.join("config"),
            data_dir: root.join("data"),
            state_dir: root.join("state"),
            cache_dir: root.join("cache"),
            bin_dir: root.join("bin"),
            project_root: root.clone(),
        };
        let original = "{not json";
        std::fs::write(paths.global_config(), original).unwrap();
        assert!(save(&paths, "snapshots", json!(false)).is_err());
        assert_eq!(
            std::fs::read_to_string(paths.global_config()).unwrap(),
            original
        );
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn formats_f32_cleanly_and_cycles_allowed_values() {
        let rows = flatten(&Config::default());
        let quality = rows
            .iter()
            .find(|r| r.path == "router.quality_floor")
            .unwrap();
        assert_eq!(value_text(quality), "0.8");

        assert_eq!(cycle_allowed_value("theme", "", false), Some("dark"));
        assert_eq!(cycle_allowed_value("theme", "dark", false), Some("light"));
        assert_eq!(cycle_allowed_value("theme", "dark", true), Some("mono"));
        assert_eq!(cycle_allowed_value("variant", "", false), Some("low"));
        assert_eq!(cycle_allowed_value("variant", "high", false), Some("max"));
        assert_eq!(cycle_allowed_value("variant", "low", true), Some("max"));
        assert_eq!(
            cycle_allowed_value("sandbox.policy", "workspace-write", false),
            Some("read-only")
        );
        assert_eq!(
            cycle_allowed_value("permission_mode", "ask", true),
            Some("auto")
        );
        assert_eq!(cycle_allowed_value("model", "freedas/auto", false), None);

        let readonly = Row {
            category: "permissions",
            key: "bash git push".into(),
            path: String::new(),
            value: json!("ask"),
            kind: Kind::ReadOnly,
        };
        let err = parse_edit_value(&readonly, "allow").unwrap_err();
        assert!(err.contains("freedas.jsonc"), "{err}");
    }

    #[test]
    fn router_quota_keys_flatten_filter_parse_and_clear() {
        let rows = flatten(&Config::default());
        let expected_paths = [
            ("budget_usd", "router.budget_usd"),
            ("window_5h_tokens", "router.window_5h_tokens"),
            ("weekly_tokens", "router.weekly_tokens"),
            ("window_5h_turns", "router.window_5h_turns"),
            ("weekly_turns", "router.weekly_turns"),
        ];
        let filtered = filter("router", &rows);
        for (key, path) in expected_paths {
            let row = rows
                .iter()
                .find(|r| r.path == path)
                .unwrap_or_else(|| panic!("missing config row for {path}"));
            assert_eq!(row.category, "router");
            assert_eq!(row.key, key);
            assert_eq!(row.kind, Kind::Number);
            assert_eq!(value_text(row), "-");
            assert!(
                filtered.iter().any(|r| r.path == path),
                "router filter missed {path}"
            );
        }

        let row = |path: &str| rows.iter().find(|r| r.path == path).unwrap();
        assert_eq!(
            parse_edit_value(row("router.budget_usd"), "12.5").unwrap(),
            json!(12.5)
        );
        assert_eq!(
            parse_edit_value(row("router.budget_usd"), "0").unwrap(),
            json!(0.0)
        );
        assert_eq!(
            parse_edit_value(row("router.budget_usd"), "").unwrap(),
            Value::Null
        );
        assert_eq!(
            parse_edit_value(row("router.budget_usd"), "null").unwrap(),
            Value::Null
        );
        assert!(parse_edit_value(row("router.budget_usd"), "-0.5").is_err());
        assert!(parse_edit_value(row("router.budget_usd"), "NaN").is_err());

        for path in [
            "router.window_5h_tokens",
            "router.weekly_tokens",
            "router.window_5h_turns",
            "router.weekly_turns",
        ] {
            let r = row(path);
            assert_eq!(parse_edit_value(r, "0").unwrap(), json!(0));
            assert_eq!(parse_edit_value(r, "120000").unwrap(), json!(120_000));
            assert_eq!(parse_edit_value(r, "").unwrap(), Value::Null);
            assert_eq!(parse_edit_value(r, "none").unwrap(), Value::Null);
            assert!(parse_edit_value(r, "-1").is_err());
            assert!(parse_edit_value(r, "1.5").is_err());
        }

        let root =
            std::env::temp_dir().join(format!("freedas-config-quota-{}", std::process::id()));
        std::fs::remove_dir_all(&root).ok();
        let paths = Paths {
            home: root.join("home"),
            config_dir: root.join("config"),
            data_dir: root.join("data"),
            state_dir: root.join("state"),
            cache_dir: root.join("cache"),
            bin_dir: root.join("bin"),
            project_root: root.clone(),
        };
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        std::fs::write(paths.global_config(), "// router\n{}\n").unwrap();
        save(&paths, "router.window_5h_turns", json!(0)).unwrap();
        save(&paths, "router.budget_usd", json!(2.5)).unwrap();
        let loaded = freedas_core::config::load(&paths, true).unwrap();
        assert_eq!(loaded.router.window_5h_turns, Some(0));
        assert_eq!(loaded.router.budget_usd, Some(2.5));
        save(&paths, "router.window_5h_turns", Value::Null).unwrap();
        let cleared = freedas_core::config::load(&paths, true).unwrap();
        assert_eq!(cleared.router.window_5h_turns, None);
        std::fs::remove_dir_all(&root).ok();
    }
}
