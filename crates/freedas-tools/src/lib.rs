//! Built-in file/shell tools.

pub mod bg;
mod cdp;
mod html_md;
mod patch;

use async_trait::async_trait;
use freedas_core::config::Config;
use freedas_core::{FreedasError, Result};
use freedas_permission::{Effect, combine};
pub use freedas_permission::{execpolicy, explicit_bash_allow, scan_shell};
pub use patch::{ApplyPatchTool, PatchParseError, PatchTool};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Content hashes from successful reads, shared across tool calls and steps so
/// `write`/`edit` can reject a file that changed on disk after it was read.
/// An empty map means "never read"; the first write is allowed.
pub type ReadHashes = Arc<Mutex<HashMap<PathBuf, String>>>;

/// How the caller answered a permission prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionReply {
    Once,
    Always,
    Reject,
}

fn default_allow_freeform() -> bool {
    true
}

/// Selectable option for [`QuestionPrompt`].
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct QuestionOption {
    pub label: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
}

/// Structured interactive question payload sent to [`PermissionApprover`].
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct QuestionPrompt {
    pub question: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<QuestionOption>,
    #[serde(default = "default_allow_freeform")]
    pub allow_freeform: bool,
}

impl QuestionPrompt {
    /// Parse a [`QuestionPrompt`] from `question` tool JSON arguments, accepting
    /// both `{label, description}` objects and plain string options.
    pub fn from_input(input: &Value) -> Result<Self> {
        let question = input["question"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("question required".into()))?
            .to_string();
        let mut options = Vec::new();
        if let Some(arr) = input.get("options").and_then(|v| v.as_array()) {
            for item in arr {
                match item {
                    Value::String(label) => {
                        if !label.trim().is_empty() {
                            options.push(QuestionOption {
                                label: label.clone(),
                                description: String::new(),
                            });
                        }
                    }
                    Value::Object(map) => {
                        let label = map
                            .get("label")
                            .and_then(|v| v.as_str())
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .ok_or_else(|| {
                                FreedasError::Tool(
                                    "question option requires a non-empty `label`".into(),
                                )
                            })?;
                        let description = map
                            .get("description")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        options.push(QuestionOption {
                            label: label.to_string(),
                            description,
                        });
                    }
                    _ => {
                        return Err(FreedasError::Tool(
                            "question option must be an object `{label, description}` or string"
                                .into(),
                        ));
                    }
                }
            }
        }
        let allow_freeform = input
            .get("allow_freeform")
            .or_else(|| input.get("allow_custom"))
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        Ok(Self {
            question,
            options,
            allow_freeform,
        })
    }

    /// Serialize this question prompt cleanly as JSON for permission/question payloads.
    pub fn to_payload(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| self.question.clone())
    }

    /// Parse a serialized [`QuestionPrompt`] from a permission/question preview payload.
    pub fn parse_payload(payload: &str) -> Option<Self> {
        serde_json::from_str::<Self>(payload.trim()).ok()
    }

    /// Human-readable representation for plain text or fallback UIs.
    pub fn display_text(&self) -> String {
        let mut out = self.question.clone();
        for opt in &self.options {
            out.push_str("\n- ");
            out.push_str(&opt.label);
            if !opt.description.is_empty() {
                out.push_str(": ");
                out.push_str(&opt.description);
            }
        }
        if !self.allow_freeform && !self.options.is_empty() {
            out.push_str("\n(choose one of the listed options)");
        }
        out
    }
}

/// Structured user response for [`QuestionTool`].
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct QuestionResponse {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub selected: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default)]
    pub declined: bool,
}

/// Reply returned by [`PermissionApprover::ask_question`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuestionReply {
    Answered(QuestionResponse),
    Approved,
    Declined,
}

impl QuestionReply {
    /// Parse a structured JSON response, option choice, plain Approve/Deny reply,
    /// or freeform text answer into a [`QuestionReply`].
    pub fn parse(raw: &str, prompt: Option<&QuestionPrompt>) -> Self {
        let trimmed = raw.trim();
        if trimmed.starts_with('{')
            && let Ok(v) = serde_json::from_str::<Value>(trimmed)
        {
            if v.get("declined").and_then(|x| x.as_bool()) == Some(true) {
                return Self::Declined;
            }
            let mut selected = Vec::new();
            if let Some(arr) = v
                .get("selected")
                .or_else(|| v.get("options"))
                .and_then(|x| x.as_array())
            {
                for item in arr {
                    if let Some(s) = item.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                        selected.push(s.to_string());
                    }
                }
            } else if let Some(s) = v
                .get("selected")
                .or_else(|| v.get("choice"))
                .or_else(|| v.get("option"))
                .and_then(|x| x.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                selected.push(s.to_string());
            }
            let text = v
                .get("text")
                .or_else(|| v.get("answer"))
                .or_else(|| v.get("freeform"))
                .and_then(|x| x.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            if !selected.is_empty() || text.is_some() {
                return Self::Answered(QuestionResponse {
                    selected,
                    text,
                    declined: false,
                });
            }
            if v.get("approved").and_then(|x| x.as_bool()) == Some(true)
                || v.get("declined").and_then(|x| x.as_bool()) == Some(false)
            {
                return Self::Approved;
            }
        }
        if trimmed.is_empty() {
            return Self::Declined;
        }
        if let Some(p) = prompt {
            if let Some(opt) = p
                .options
                .iter()
                .find(|o| o.label.eq_ignore_ascii_case(trimmed))
            {
                return Self::Answered(QuestionResponse {
                    selected: vec![opt.label.clone()],
                    text: None,
                    declined: false,
                });
            }
            if let Ok(idx) = trimmed.parse::<usize>()
                && idx >= 1
                && let Some(opt) = p.options.get(idx - 1)
            {
                return Self::Answered(QuestionResponse {
                    selected: vec![opt.label.clone()],
                    text: None,
                    declined: false,
                });
            }
        }
        if freedas_core::eq_any_ascii_ci(
            trimmed,
            &["once", "always", "approve", "approved", "y", "yes"],
        ) {
            Self::Approved
        } else if freedas_core::eq_any_ascii_ci(
            trimmed,
            &[
                "reject", "rejected", "deny", "denied", "decline", "declined", "cancel", "n", "no",
            ],
        ) {
            Self::Declined
        } else if prompt.is_none_or(|p| p.allow_freeform) {
            Self::Answered(QuestionResponse {
                selected: Vec::new(),
                text: Some(trimmed.to_string()),
                declined: false,
            })
        } else {
            Self::Declined
        }
    }
}

/// Interactive approver: the UI layer supplies one; headless runs leave it
/// `None` and `ask` resolves to a blocked/rejected path instead of a prompt.
/// `remember` persists an "always" answer (global config, session rules).
pub trait PermissionApprover: Send + Sync + std::fmt::Debug {
    fn ask(&self, action: &str, resource: &str) -> PermissionReply;
    /// Like `ask`, but carries an optional preview of the proposed change so
    /// the UI can show it before the answer. Defaults to ignoring the preview.
    fn ask_preview(&self, action: &str, resource: &str, _preview: Option<&str>) -> PermissionReply {
        self.ask(action, resource)
    }
    /// Like `ask_preview`, also returning optional user rejection feedback when denied.
    fn ask_preview_with_feedback(
        &self,
        action: &str,
        resource: &str,
        preview: Option<&str>,
    ) -> (PermissionReply, Option<String>) {
        (self.ask_preview(action, resource, preview), None)
    }
    /// Ask a structured question; defaults to passing serialized JSON payload via
    /// `ask_preview` so plain Approve/Deny approvers remain compatible.
    fn ask_question(&self, prompt: &QuestionPrompt) -> QuestionReply {
        let payload = prompt.to_payload();
        match self.ask_preview("question", &prompt.question, Some(&payload)) {
            PermissionReply::Once | PermissionReply::Always => QuestionReply::Approved,
            PermissionReply::Reject => QuestionReply::Declined,
        }
    }
    fn remember(&self, _action: &str, _resource: &str) {}
}

#[derive(Debug, Clone)]
pub struct ToolContext {
    pub session_id: String,
    pub project_root: PathBuf,
    pub cwd: PathBuf,
    pub config: Config,
    pub agent_rules: Vec<freedas_core::config::PermissionRule>,
    /// Rules remembered with "allow always" during this run; appended after
    /// agent rules so they win for the rest of the session.
    pub session_rules: std::sync::Arc<std::sync::Mutex<Vec<freedas_core::config::PermissionRule>>>,
    pub auto: bool,
    pub manual: bool,
    pub read_hashes: ReadHashes,
    pub sandbox: bool,
    /// Skip all permission checks for one re-executed call after a "once"
    /// grant.
    pub bypass: bool,
    /// Plan agents may write under this directory.
    pub plans_dir: Option<PathBuf>,
    /// Interactive approver; `None` means no human is answering (headless).
    pub approver: Option<std::sync::Arc<dyn PermissionApprover>>,
    /// Memory store, when the caller has one.
    pub db: Option<std::sync::Arc<freedas_db::Db>>,
    /// Project scope for memory writes and recall.
    pub project_id: Option<String>,
    /// Speculative read cache filled while the model streams; `read` serves a
    /// hit only when the file's mtime and length still match.
    pub prefetch: Option<std::sync::Arc<ReadPrefetch>>,
}

#[derive(Debug, Clone)]
pub struct ToolOutput {
    pub content: String,
    pub metadata: Value,
    pub truncated: bool,
}

#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn schema(&self) -> Value;
    fn permission_action(&self) -> &str;
    fn parallel_safe(&self) -> bool {
        false
    }
    async fn execute(&self, input: &Value, ctx: &ToolContext) -> Result<ToolOutput>;
}

/// Single-hunk unified diff `old` → `new` for TUI display, capped at `max_lines`
/// output lines. Empty when the contents are equal. Display only: it omits
/// `\ No newline at end of file` markers and lumps distant changes into one
/// hunk, so it must never be fed to `patch`.
pub fn unified_diff(path: &str, old: &str, new: &str, max_lines: usize) -> String {
    use std::fmt::Write;

    if old == new {
        return String::new();
    }
    let a: Vec<&str> = old.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    let mut pre = 0;
    while pre < a.len() && pre < b.len() && a[pre] == b[pre] {
        pre += 1;
    }
    let mut suf = 0;
    while suf < a.len() - pre && suf < b.len() - pre && a[a.len() - 1 - suf] == b[b.len() - 1 - suf]
    {
        suf += 1;
    }
    let ctx = 3;
    let start = pre.saturating_sub(ctx);
    let tail = ctx.min(suf);
    let a_end = a.len() - suf;
    let b_end = b.len() - suf;
    let old_start = if a.is_empty() { 0 } else { start + 1 };
    let old_len = (a_end - start) + tail;
    let new_start = if b.is_empty() { 0 } else { start + 1 };
    let new_len = (b_end - start) + tail;

    let total_lines = 3 + (pre - start) + (a_end - pre) + (b_end - pre) + tail;
    if max_lines == 0 {
        return format!("\n... ({total_lines} more lines)");
    }

    let kept = total_lines.min(max_lines);
    let mut out = String::with_capacity(kept * 32);
    let mut emitted = 0usize;
    if old.is_empty() {
        out.push_str("--- /dev/null");
    } else {
        let _ = write!(out, "--- a/{path}");
    }
    emitted += 1;
    if emitted < max_lines {
        if new.is_empty() {
            out.push_str("\n+++ /dev/null");
        } else {
            let _ = write!(out, "\n+++ b/{path}");
        }
        emitted += 1;
    }
    if emitted < max_lines {
        let _ = write!(out, "\n@@ -{old_start},{old_len} +{new_start},{new_len} @@");
        emitted += 1;
    }
    'emit: for (prefix, slice) in [
        (" ", &a[start..pre]),
        ("-", &a[pre..a_end]),
        ("+", &b[pre..b_end]),
        (" ", &a[a_end..a_end + tail]),
    ] {
        for l in slice {
            if emitted >= max_lines {
                break 'emit;
            }
            out.push('\n');
            out.push_str(prefix);
            out.push_str(l);
            emitted += 1;
        }
    }
    if total_lines > max_lines {
        let _ = write!(out, "\n... ({} more lines)", total_lines - max_lines);
    }
    out
}

/// First `max` lines of `text`, with a marker line when anything was dropped.
pub(crate) fn cap_lines(text: &str, max: usize) -> String {
    use std::fmt::Write;

    let mut out = String::new();
    let mut extra = 0usize;
    for (idx, line) in text.lines().enumerate() {
        if idx < max {
            if idx > 0 {
                out.push('\n');
            }
            out.push_str(line);
        } else {
            extra += 1;
        }
    }
    if extra > 0 {
        let _ = write!(out, "\n... ({extra} more lines)");
    }
    out
}

/// Attach `diff` to tool metadata, skipping empty diffs.
fn with_diff(mut metadata: Value, diff: String) -> Value {
    if !diff.is_empty() {
        metadata["diff"] = Value::String(diff);
    }
    metadata
}

/// Maximum lines and bytes of a preview handed to the approval dialog. The
/// dialog scrolls, so these only bound memory, not what a reviewer can read.
pub(crate) const PREVIEW_MAX_LINES: usize = 400;
pub(crate) const PREVIEW_MAX_BYTES: usize = 40_000;

/// Cap a preview at 400 lines and 40k bytes for the approval dialog, marking
/// the cut so a truncated preview is never mistaken for the whole change.
pub(crate) fn preview_cap(text: &str) -> String {
    let mut truncated = false;
    let mut lines = text.lines();
    let mut out = String::new();
    for (n, line) in lines.by_ref().take(PREVIEW_MAX_LINES).enumerate() {
        if n > 0 {
            out.push('\n');
        }
        out.push_str(line);
        if out.len() > PREVIEW_MAX_BYTES {
            break;
        }
    }
    if out.len() > PREVIEW_MAX_BYTES {
        let mut cut = PREVIEW_MAX_BYTES;
        while cut > 0 && !out.is_char_boundary(cut) {
            cut -= 1;
        }
        out.truncate(cut);
        truncated = true;
    } else if lines.next().is_some() {
        truncated = true;
    }
    if truncated {
        out.push_str("\n... (preview truncated)");
    }
    out
}

/// Prefix every line of `text`, used to mark added (`+`) and removed (`-`)
/// lines in an edit preview.
fn prefixed(text: &str, prefix: char) -> String {
    text.lines()
        .map(|l| format!("{prefix}{l}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Cap on the output kept from one command.
pub const MAX_OUTPUT: usize = 1024 * 1024;

/// Stream bytes from `reader` in bounded chunks, passing at most `cap` bytes to
/// `on_slice` while draining any remaining output so the child never blocks on a
/// full pipe buffer.
async fn drain_pipe_capped_with<R, F>(reader: &mut R, cap: usize, mut on_slice: F)
where
    R: tokio::io::AsyncRead + Unpin,
    F: FnMut(&[u8]),
{
    use tokio::io::AsyncReadExt;
    let mut kept_len = 0usize;
    let mut chunk = [0u8; 16 * 1024];
    while let Ok(n) = reader.read(&mut chunk).await {
        if n == 0 {
            break;
        }
        if kept_len < cap {
            let room = cap - kept_len;
            let slice = &chunk[..n.min(room)];
            kept_len += slice.len();
            on_slice(slice);
        }
    }
}

/// Read a pipe to EOF, keeping at most `cap` bytes in memory and draining any
/// excess bytes so the child process cannot deadlock on a full pipe.
pub(crate) async fn read_pipe_capped<R>(reader: &mut R, cap: usize) -> Vec<u8>
where
    R: tokio::io::AsyncRead + Unpin,
{
    let mut out = Vec::new();
    drain_pipe_capped_with(reader, cap, |slice| out.extend_from_slice(slice)).await;
    out
}

/// Read a pipe to the end into `shared`, keeping at most `cap` bytes while
/// streaming decoded UTF-8 chunks to `on_bytes`. Sharing `shared` lets timeout
/// or cancellation paths recover already-captured bytes even if a grandchild
/// holds the pipe FD past `kill_group`.
async fn read_capped_streaming_into<R, F>(
    reader: &mut R,
    cap: usize,
    shared: Arc<Mutex<Vec<u8>>>,
    mut on_bytes: F,
) -> Vec<u8>
where
    R: tokio::io::AsyncRead + Unpin,
    F: FnMut(&str),
{
    let mut utf8_tail: Vec<u8> = Vec::new();
    drain_pipe_capped_with(reader, cap, |slice| {
        if let Ok(mut guard) = shared.lock() {
            guard.extend_from_slice(slice);
        }
        utf8_tail.extend_from_slice(slice);
        match std::str::from_utf8(&utf8_tail) {
            Ok(s) => {
                if !s.is_empty() {
                    on_bytes(s);
                }
                utf8_tail.clear();
            }
            Err(e) if e.error_len().is_none() => {
                let valid = e.valid_up_to();
                if valid > 0 {
                    if let Ok(s) = std::str::from_utf8(&utf8_tail[..valid]) {
                        on_bytes(s);
                    }
                    utf8_tail.drain(..valid);
                }
            }
            Err(_) => {
                let text = String::from_utf8_lossy(&utf8_tail).into_owned();
                if !text.is_empty() {
                    on_bytes(&text);
                }
                utf8_tail.clear();
            }
        }
    })
    .await;
    if !utf8_tail.is_empty() {
        let text = String::from_utf8_lossy(&utf8_tail).into_owned();
        if !text.is_empty() {
            on_bytes(&text);
        }
    }
    shared.lock().map(|g| g.clone()).unwrap_or_default()
}

/// Drain a bash stdout or stderr reader task briefly after `kill_group`,
/// falling back to the shared partial buffer if an orphaned descriptor keeps
/// the pipe open past the grace window.
async fn drain_bash_pipe(
    mut handle: tokio::task::JoinHandle<Vec<u8>>,
    shared: &Arc<Mutex<Vec<u8>>>,
) -> Vec<u8> {
    match tokio::time::timeout(std::time::Duration::from_millis(200), &mut handle).await {
        Ok(Ok(bytes)) => bytes,
        Ok(Err(_)) => shared.lock().map(|g| g.clone()).unwrap_or_default(),
        Err(_) => {
            handle.abort();
            shared.lock().map(|g| g.clone()).unwrap_or_default()
        }
    }
}

fn format_timed_out_output(stdout_bytes: &[u8], stderr_bytes: &[u8]) -> String {
    let stdout = String::from_utf8_lossy(stdout_bytes);
    let stdout = stdout.trim_end();
    let stderr = String::from_utf8_lossy(stderr_bytes);
    let stderr = stderr.trim_end();
    let combined = match (stdout.is_empty(), stderr.is_empty()) {
        (true, true) => String::new(),
        (false, true) => stdout.to_string(),
        (true, false) => format!("[stderr]\n{stderr}"),
        (false, false) => format!("{stdout}\n[stderr]\n{stderr}"),
    };
    if combined.is_empty() {
        combined
    } else {
        truncate_text(&combined, MAX_OUTPUT).0
    }
}

pub fn truncate_text(text: &str, max_bytes: usize) -> (String, bool) {
    if text.len() <= max_bytes {
        (text.to_string(), false)
    } else {
        let mut cut = max_bytes;
        while cut > 0 && !text.is_char_boundary(cut) {
            cut -= 1;
        }
        (format!("{}\n[truncated]", &text[..cut]), true)
    }
}

pub fn hash_bytes(b: &[u8]) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    b.hash(&mut h);
    format!("{:x}", h.finish())
}

/// True when `abs` was read before and its bytes changed since.
fn is_stale(ctx: &ToolContext, abs: &Path, hash: &str) -> bool {
    ctx.read_hashes
        .lock()
        .ok()
        .and_then(|m| m.get(abs).cloned())
        .is_some_and(|prev| prev != hash)
}

fn record_hash(ctx: &ToolContext, abs: &Path, hash: String) {
    if let Ok(mut map) = ctx.read_hashes.lock() {
        map.insert(abs.to_path_buf(), hash);
    }
}

/// Temp-file + rename with the original mode copied over, fsynced file and
/// parent, and the temp removed when anything fails. Re-verifies containment
/// against allowed roots post-rename.
pub(crate) async fn atomic_write(abs: &Path, bytes: &[u8], ctx: &ToolContext) -> Result<()> {
    let parent = abs
        .parent()
        .ok_or_else(|| FreedasError::Tool("path has no parent directory".into()))?;
    tokio::fs::create_dir_all(parent).await?;
    let name = abs.file_name().and_then(|n| n.to_str()).unwrap_or("file");
    let tmp = parent.join(format!(".{name}.freedas-tmp-{}", ulid::Ulid::generate()));
    let result = async {
        tokio::fs::write(&tmp, bytes).await?;
        if let Ok(meta) = tokio::fs::metadata(abs).await {
            tokio::fs::set_permissions(&tmp, meta.permissions()).await?;
        }
        let file = tokio::fs::OpenOptions::new().write(true).open(&tmp).await?;
        file.sync_all().await?;
        tokio::fs::rename(&tmp, abs).await?;
        // TOCTOU: a symlink swap between resolve and rename could redirect the
        // write outside allowed roots; re-canonicalize the landed path and
        // re-verify containment before reporting success.
        let canon = canonicalize_lenient(abs);
        if !bypassed(ctx, "edit") && !in_allowed_roots(ctx, &canon) {
            return Err(FreedasError::PermissionDenied {
                action: "edit".into(),
                resource: abs.to_string_lossy().to_string(),
            });
        }
        if let Ok(dir) = tokio::fs::File::open(parent).await {
            let _ = dir.sync_all().await;
        }
        Ok::<(), FreedasError>(())
    }
    .await;
    if result.is_err() {
        let _ = tokio::fs::remove_file(&tmp).await;
    }
    result
}

/// All non-overlapping byte offsets of `needle` in `hay`.
fn find_occurrences(hay: &[u8], needle: &[u8]) -> Vec<usize> {
    let mut out = Vec::new();
    if needle.is_empty() || needle.len() > hay.len() {
        return out;
    }
    let first = needle[0];
    let nlen = needle.len();
    let max_start = hay.len() - nlen;
    let mut i = 0;
    while i <= max_start {
        let Some(rel) = hay[i..=max_start].iter().position(|&b| b == first) else {
            break;
        };
        let pos = i + rel;
        if nlen == 1 || &hay[pos..pos + nlen] == needle {
            out.push(pos);
            i = pos + nlen;
        } else {
            i = pos + 1;
        }
    }
    out
}

/// Replace `old_len`-byte spans at `hits` with `new`; all or first hit only.
fn replace_at(hay: &[u8], hits: &[usize], old_len: usize, new: &[u8], all: bool) -> Vec<u8> {
    let used = if all { hits.len() } else { hits.len().min(1) };
    let extra = (used * new.len()).saturating_sub(used * old_len);
    let mut out = Vec::with_capacity(hay.len() + extra);
    let mut last = 0;
    for &at in &hits[..used] {
        out.extend_from_slice(&hay[last..at]);
        out.extend_from_slice(new);
        last = at + old_len;
    }
    out.extend_from_slice(&hay[last..]);
    out
}

/// Replace `old` with `new` in raw bytes; `all` or the first occurrence only.
#[cfg_attr(not(test), allow(dead_code))]
fn replace_bytes(hay: &[u8], old: &[u8], new: &[u8], all: bool) -> Vec<u8> {
    let hits = find_occurrences(hay, old);
    replace_at(hay, &hits, old.len(), new, all)
}

pub fn resolve_path(ctx: &ToolContext, input: &str) -> Result<PathBuf> {
    resolve_path_as(ctx, input, "read")
}

/// Resolve `input` and enforce containment for `action`. `action` decides
/// whether the plans-dir `bypass` applies: only file tools (`read`, `write`,
/// `edit`) may use it, never `bash`.
pub(crate) fn resolve_path_as(ctx: &ToolContext, input: &str, action: &str) -> Result<PathBuf> {
    let canon = resolve_abs(&ctx.cwd, input)?;
    // `.git` is denied for every tool action: writes would forge hooks (RCE
    // on next commit) and reads leak remotes/credentials/object contents.
    if has_git_component(&canon) {
        return Err(FreedasError::PermissionDenied {
            action: action.into(),
            resource: input.into(),
        });
    }
    if !in_allowed_roots(ctx, &canon) {
        if bypassed(ctx, action) {
            return Ok(canon);
        }
        let resource = canon.to_string_lossy().to_string();
        let effect = combine(
            &[("external_directory".into(), resource.clone())],
            &ctx.config,
            &rules_for(ctx),
        );
        finish(
            ctx,
            effect,
            ("external_directory".into(), resource),
            None,
            false,
            false,
        )?;
    }
    Ok(canon)
}

/// Join `input` onto `cwd`, normalize `.`/`..` lexically, then canonicalize the
/// nearest existing ancestor and re-append the missing tail. This makes a
/// non-existent `../x` land where it will actually be created instead of
/// falling back to the raw path and passing `starts_with(project_root)`.
pub(crate) fn resolve_abs(cwd: &Path, input: &str) -> Result<PathBuf> {
    let p = Path::new(input);
    let joined = if p.is_absolute() {
        p.to_path_buf()
    } else {
        cwd.join(p)
    };
    let Some(normalized) = normalize_lexical(&joined) else {
        return Err(FreedasError::PermissionDenied {
            action: "external_directory".into(),
            resource: input.into(),
        });
    };
    let canon = canonicalize_lenient(&normalized);
    if canon.components().any(|c| c == Component::ParentDir) {
        return Err(FreedasError::PermissionDenied {
            action: "external_directory".into(),
            resource: input.into(),
        });
    }
    Ok(canon)
}

/// Opaque handle keeping synthetic sandbox mount points alive for a child's lifetime.
pub struct SandboxMountGuard(#[allow(dead_code)] freedas_sandbox::SyntheticMountGuard);

/// Lifetime guard holding sandbox mount cleanups and per-run temporary directories.
pub struct SandboxKeepAlive {
    _mount_guard: Option<SandboxMountGuard>,
    private_tmp: Option<PathBuf>,
}

impl Drop for SandboxKeepAlive {
    fn drop(&mut self) {
        if let Some(t) = self.private_tmp.take() {
            let _ = std::fs::remove_dir_all(t);
        }
    }
}

/// Prepared sandboxed command argv, sanitized environment, and mount/tmp guard.
pub struct TerminalExec {
    pub argv: Vec<String>,
    pub env: Vec<(String, String)>,
    pub keep_alive: SandboxKeepAlive,
}

/// True unless sandbox execution is explicitly disabled in config.
pub fn sandbox_enabled(config: &Config) -> bool {
    !matches!(config.sandbox.mode.as_str(), "off" | "false" | "disabled")
}

/// Apply `.rules` execpolicy and read-only write guards for ACP terminals.
pub fn check_terminal_execpolicy(
    ctx: &ToolContext,
    commands: &[String],
    writes: &[String],
) -> Result<()> {
    if ctx.config.sandbox.policy == "read-only" && !writes.is_empty() {
        return Err(FreedasError::PermissionDenied {
            action: "edit".into(),
            resource: writes[0].clone(),
        });
    }
    let Some(ep) = load_execpolicy_for_ctx(ctx) else {
        return Ok(());
    };
    let rules = rules_for(ctx);
    for sub in commands {
        if let Some(hit) = ep.check_command(sub, ctx.config.trust_project_code) {
            match hit.decision.to_effect() {
                Effect::Deny => {
                    return Err(FreedasError::PermissionDenied {
                        action: "bash".into(),
                        resource: sub.clone(),
                    });
                }
                Effect::Ask => {
                    if combine(&[("bash".into(), sub.clone())], &ctx.config, &rules)
                        != Effect::Allow
                    {
                        return Err(FreedasError::PermissionAsked {
                            action: "bash".into(),
                            resource: sub.clone(),
                        });
                    }
                }
                Effect::Allow => {}
            }
        }
    }
    Ok(())
}

fn next_private_tmp() -> Option<PathBuf> {
    static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "freedas-run-{}-{nanos:x}-{seq}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).ok().map(|()| dir)
}

struct SandboxParts {
    argv: Vec<String>,
    mount_guard: Option<freedas_sandbox::SyntheticMountGuard>,
    private_tmp: Option<PathBuf>,
    sandboxed: bool,
}

fn prepare_sandbox_parts(
    ctx: &ToolContext,
    cwd: &Path,
    program: &str,
    args: &[&str],
    timeout_ms: u64,
) -> Result<SandboxParts> {
    // The all-reads hatch is a debug escape and must never apply under
    // `sandbox.mode = "on"`, which is the strict isolation contract.
    let allow_all_reads = ctx.config.sandbox.mode != "on"
        && std::env::var("FREEDAS_SANDBOX_ALLOW_ALL_READS")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
    // Per-run scratch: keeps staged secrets and build artifacts out of
    // the host-shared /tmp so other runs (sandboxed or not) cannot see
    // them. Added as a write root so both backends grant access.
    let private_tmp = next_private_tmp();
    let extra_tmp: Vec<PathBuf> = private_tmp.iter().cloned().collect();
    let policy = build_sandbox_policy(
        ctx,
        cwd,
        &ctx.config.sandbox.network,
        timeout_ms,
        allow_all_reads,
        &extra_tmp,
    );
    let opted_out = freedas_sandbox::opted_out();
    let full_access = matches!(
        ctx.config.sandbox.policy.as_str(),
        "full-access" | "danger-full-access"
    );
    let sandbox_off = !ctx.sandbox || opted_out || full_access;
    let no_backend_err = |ctx: &ToolContext| -> FreedasError {
        if ctx.config.sandbox.mode == "on" {
            FreedasError::SandboxUnavailable(
                "sandbox.mode = \"on\" but no sandbox backend (sandbox-exec/bwrap) is installed"
                    .into(),
            )
        } else {
            FreedasError::SandboxUnavailable(
                "no sandbox backend and no interactive approver; refusing unsandboxed exec \
                 (set FREEDAS_EXPERIMENTAL_SANDBOX=false to opt out explicitly)"
                    .into(),
            )
        }
    };
    let direct = || {
        let mut out = Vec::with_capacity(args.len() + 1);
        out.push(program.to_string());
        out.extend(args.iter().map(|s| (*s).to_string()));
        out
    };
    let mut sandboxed = false;
    let res = if sandbox_off {
        // `!ctx.sandbox` while sandboxing was configured (not mode="off",
        // not the env opt-out) means no working backend. With nobody to
        // warn, refuse instead of running bare.
        if !ctx.sandbox
            && !opted_out
            && ctx.config.sandbox.mode != "off"
            && !full_access
            && ctx.approver.is_none()
        {
            Err(no_backend_err(ctx))
        } else {
            Ok((direct(), None))
        }
    } else {
        // Single-check containment: the wrap result below is what actually
        // runs, so a backend that vanishes between the permission check
        // and spawn fails closed instead of silently running unsandboxed.
        match freedas_sandbox::wrap_command_with_cleanup(&policy, program, args) {
            Some((wrapped, guard)) => {
                sandboxed = true;
                Ok((wrapped, Some(guard)))
            }
            None if ctx.config.sandbox.mode == "on" || ctx.approver.is_none() => {
                Err(no_backend_err(ctx))
            }
            None => {
                eprintln!(
                    "freedas: sandbox: no backend available; running bash without OS sandbox"
                );
                Ok((direct(), None))
            }
        }
    };
    match res {
        Ok((argv, mount_guard)) => Ok(SandboxParts {
            argv,
            mount_guard,
            private_tmp,
            sandboxed,
        }),
        Err(e) => {
            if let Some(t) = private_tmp {
                let _ = std::fs::remove_dir_all(t);
            }
            Err(e)
        }
    }
}

/// Build the sandboxed argv and sanitized environment for an ACP terminal command.
pub fn prepare_terminal_exec(
    ctx: &ToolContext,
    cwd: &Path,
    direct: Option<&[String]>,
    command: &str,
    timeout_ms: u64,
) -> Result<TerminalExec> {
    let shell_args = ["--noprofile", "--norc", "-c", command];
    let (program, arg_refs): (&str, Vec<&str>) = match direct {
        Some(parts) if !parts.is_empty() => (
            parts[0].as_str(),
            parts[1..].iter().map(String::as_str).collect(),
        ),
        _ => ("/bin/bash", shell_args.to_vec()),
    };
    let parts = prepare_sandbox_parts(ctx, cwd, program, &arg_refs, timeout_ms)?;
    let mut env = env_allowlist(&ctx.config);
    env.push(("TERM".into(), "dumb".into()));
    env.push(("NO_COLOR".into(), "1".into()));
    env.push(("CI".into(), "1".into()));
    if let Some(t) = &parts.private_tmp {
        let s = t.to_string_lossy().into_owned();
        env.push(("TMPDIR".into(), s.clone()));
        env.push(("TMP".into(), s.clone()));
        env.push(("TEMP".into(), s));
    }
    Ok(TerminalExec {
        argv: parts.argv,
        env,
        keep_alive: SandboxKeepAlive {
            _mount_guard: parts.mount_guard.map(SandboxMountGuard),
            private_tmp: parts.private_tmp,
        },
    })
}

pub(crate) fn canonical_root(ctx: &ToolContext) -> PathBuf {
    ctx.project_root
        .canonicalize()
        .unwrap_or_else(|_| ctx.project_root.clone())
}

fn resolve_writable_root(ctx: &ToolContext, extra: &str) -> PathBuf {
    let p = Path::new(extra);
    let joined = if p.is_relative() {
        ctx.project_root.join(p)
    } else {
        p.to_path_buf()
    };
    let normalized = normalize_lexical(&joined).unwrap_or(joined);
    canonicalize_lenient(&normalized)
}

/// Canonical project root plus any operator-granted `sandbox.writable_roots`
/// (`--add-dir`). Paths under these roots do not trigger `external_directory`.
pub(crate) fn allowed_roots(ctx: &ToolContext) -> Vec<PathBuf> {
    let mut roots = vec![canonical_root(ctx)];
    for extra in &ctx.config.sandbox.writable_roots {
        let canon = resolve_writable_root(ctx, extra);
        if !roots.contains(&canon) {
            roots.push(canon);
        }
    }
    roots
}

/// Build the sandbox policy shared by `Bash` and `PatchTool`, preserving
/// `read-only` restrictions and `sandbox.writable_roots` (`--add-dir`).
pub(crate) fn build_sandbox_policy(
    ctx: &ToolContext,
    cwd: &Path,
    network: &str,
    timeout_ms: u64,
    allow_all_reads: bool,
    extra_write_roots: &[PathBuf],
) -> freedas_sandbox::SandboxPolicy {
    let root = canonical_root(ctx);
    let mut write_roots = Vec::new();
    if ctx.config.sandbox.policy != "read-only" {
        write_roots.push(root.clone());
        for extra in &ctx.config.sandbox.writable_roots {
            let canon = resolve_writable_root(ctx, extra);
            if !write_roots.contains(&canon) {
                write_roots.push(canon);
            }
        }
    }
    for extra in extra_write_roots {
        if !write_roots.contains(extra) {
            write_roots.push(extra.clone());
        }
    }
    freedas_sandbox::SandboxPolicy {
        read: vec![root],
        write: write_roots,
        network: network.to_string(),
        env_allowlist: Vec::new(),
        timeout_ms,
        cwd: Some(cwd.to_path_buf()),
        allow_all_reads,
    }
}

fn in_allowed_roots(ctx: &ToolContext, canon: &Path) -> bool {
    allowed_roots(ctx).iter().any(|r| canon.starts_with(r))
}

fn normalize_lexical(path: &Path) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    return None;
                }
            }
            other => out.push(other),
        }
    }
    Some(out)
}

fn canonicalize_lenient(abs: &Path) -> PathBuf {
    canonicalize_lenient_depth(abs, 0)
}

/// Canonicalize what exists and keep the missing tail. A symlink is resolved
/// even when its target does not exist: the shell follows it on write, so a
/// dangling link must not read as a path inside the project.
fn canonicalize_lenient_depth(abs: &Path, depth: usize) -> PathBuf {
    if depth > 8 {
        return abs.to_path_buf();
    }
    if let Ok(link) = std::fs::read_link(abs) {
        let base = abs.parent().unwrap_or_else(|| Path::new("/"));
        let joined = if link.is_absolute() {
            link
        } else {
            base.join(link)
        };
        let normalized = normalize_lexical(&joined).unwrap_or(joined);
        return canonicalize_lenient_depth(&normalized, depth + 1);
    }
    let mut existing = abs.to_path_buf();
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    loop {
        if let Ok(mut canon) = existing.canonicalize() {
            for part in tail.iter().rev() {
                canon.push(part);
            }
            return canon;
        }
        match (existing.parent(), existing.file_name()) {
            (Some(parent), Some(name)) => {
                tail.push(name.to_os_string());
                existing = parent.to_path_buf();
            }
            _ => return abs.to_path_buf(),
        }
    }
}
/// Re-verify an absolute path still lands inside the project after it was
/// created or modified (symlink-swap detection for write and patch paths).
/// `display` is the user-supplied spelling reported on failure — never the
/// canonical absolute path, which leaks the host layout to the model.
pub(crate) fn reverify_abs(ctx: &ToolContext, abs: &Path, display: &str) -> Result<()> {
    let canon = canonicalize_lenient(abs);
    if !in_allowed_roots(ctx, &canon) {
        return Err(FreedasError::PermissionDenied {
            action: "edit".into(),
            resource: display.to_string(),
        });
    }
    Ok(())
}

/// Re-resolve raw diff/patch targets against the post-apply filesystem and
/// verify each still lands inside allowed roots.
pub(crate) fn verify_targets_contained(ctx: &ToolContext, targets: &[String]) -> Result<()> {
    if bypassed(ctx, "edit") {
        return Ok(());
    }
    for t in targets {
        let abs = resolve_abs(&ctx.cwd, t)?;
        let canon = canonicalize_lenient(&abs);
        if !in_allowed_roots(ctx, &canon) {
            return Err(FreedasError::PermissionDenied {
                action: "edit".into(),
                resource: t.clone(),
            });
        }
    }
    Ok(())
}

/// `allow always` must not persist a `*`-style pattern as a global allow:
/// glob/grep patterns, skill IDs, task agents, and question text are matched
/// as globs, so a remembered pattern would over-grant later calls. Only
/// narrow literals persist; patterns degrade to allow-once.
fn persistable_remember(action: &str, resource: &str) -> bool {
    if matches!(action, "read" | "skill" | "task" | "question") && has_glob(resource) {
        return false;
    }
    true
}

fn has_git_component(path: &Path) -> bool {
    // Case-insensitive: macOS and Windows volumes are case-insensitive by
    // default, so `.GIT/hooks/pre-commit` is the same directory as
    // `.git/hooks/pre-commit` and would run on the next commit.
    path.components()
        .any(|c| c.as_os_str().to_string_lossy().eq_ignore_ascii_case(".git"))
}

/// A patch target must land inside the project root. The external-directory
/// rule is an *ask* (`--auto` approves it), but the patch tools treat an
/// out-of-project target as a hard error — so that check has to run before
/// the write, not after it. The plans-dir bypass stays exempt.
pub(crate) fn require_inside_project(ctx: &ToolContext, abs: &Path, display: &str) -> Result<()> {
    if bypassed(ctx, "edit") {
        return Ok(());
    }
    if !in_allowed_roots(ctx, abs) {
        return Err(FreedasError::PermissionDenied {
            action: "edit".into(),
            resource: display.to_string(),
        });
    }
    Ok(())
}

/// `bypass` is set by the plan-agent plans-dir exception. Only file tools may
/// use it; `bash` (and anything else) still runs the full permission check.
pub(crate) fn bypassed(ctx: &ToolContext, action: &str) -> bool {
    ctx.bypass && matches!(action, "read" | "edit" | "write")
}

/// True when `action` resolves to `Deny` for `*` under the active config and
/// agent rules (i.e. no invocation of a tool using this action is permitted).
pub fn is_tool_unconditionally_denied(
    config: &Config,
    agent_rules: &[freedas_core::config::PermissionRule],
    action: &str,
) -> bool {
    freedas_permission::resolve(config, action, "*", agent_rules) == Effect::Deny
}

fn load_execpolicy_for_ctx(ctx: &ToolContext) -> Option<execpolicy::ExecPolicy> {
    let cfg_dir = freedas_core::paths::Paths::resolve(ctx.project_root.clone()).config_dir;
    let ep = match freedas_permission::execpolicy::load_for_project_with(
        &cfg_dir,
        &ctx.project_root,
        ctx.config.ignore_rules,
    ) {
        Ok(ep) => ep,
        Err(err) => {
            eprintln!("freedas: execpolicy load warning: {err}");
            if ctx.config.ignore_rules {
                return None;
            }
            freedas_permission::execpolicy::load_user_rules(&cfg_dir).ok()?
        }
    };
    (!ep.rules.is_empty()).then_some(ep)
}

fn apply_execpolicy(
    ctx: &ToolContext,
    commands: &[String],
    effect: &mut Effect,
    bash_asks: &mut [bool],
) {
    let Some(ep) = load_execpolicy_for_ctx(ctx) else {
        return;
    };
    for (idx, sub) in commands.iter().enumerate() {
        if let Some(hit) = ep.check_command(sub, ctx.config.trust_project_code) {
            match hit.decision.to_effect() {
                Effect::Deny => *effect = Effect::Deny,
                Effect::Ask if *effect == Effect::Allow => *effect = Effect::Ask,
                Effect::Allow if idx < bash_asks.len() => {
                    bash_asks[idx] = false;
                }
                Effect::Allow => {}
                _ => {}
            }
        }
    }
}

/// All rules that apply to this context: config, then agent rules, then rules
/// remembered during the session ("allow always").
fn rules_for(ctx: &ToolContext) -> std::borrow::Cow<'_, [freedas_core::config::PermissionRule]> {
    if let Ok(session) = ctx.session_rules.lock()
        && !session.is_empty()
    {
        let mut rules = Vec::with_capacity(ctx.agent_rules.len() + session.len());
        rules.extend_from_slice(&ctx.agent_rules);
        rules.extend_from_slice(&session);
        return std::borrow::Cow::Owned(rules);
    }
    std::borrow::Cow::Borrowed(&ctx.agent_rules)
}

/// Apply manual/sandbox/auto shaping and the interactive approver to a
/// resolved effect. `ask_for` describes the prompt to show (action, resource);
/// `preview` is the proposed change, when there is one. `dynamic` marks a call
/// the shell scanner could not fully resolve, which must ask rather than be
/// absorbed by a sandbox's write containment.
fn finish(
    ctx: &ToolContext,
    effect: Effect,
    ask_for: (String, String),
    preview: Option<&str>,
    dynamic: bool,
    nonbash_ask: bool,
) -> Result<()> {
    // The OS sandbox only bounds subprocess actions (bash and anything it
    // spawns), and only when it also denies the network; an `ask` for a fully
    // contained command is redundant. Unresolved (dynamic) commands keep their
    // ask because the sandbox cannot vouch for what they will touch. The
    // upgrade applies only when a backend exists; otherwise the later
    // `wrap_command` fallback runs unsandboxed and the prompt must stand.
    // `nonbash_ask` marks Asks raised by read/edit/external_directory
    // sub-resources — the sandbox cannot vouch for what a command reads, so
    // those asks survive the upgrade.
    let contained = ctx.sandbox
        && ctx.config.sandbox.network == "deny"
        && !matches!(
            ctx.config.sandbox.policy.as_str(),
            "full-access" | "danger-full-access"
        )
        && !dynamic
        && !nonbash_ask
        && freedas_sandbox::available();
    let effect = if contained && ask_for.0 == "bash" && effect == Effect::Ask {
        Effect::Allow
    } else {
        effect
    };
    let effect = if ctx.manual && effect == Effect::Allow {
        Effect::Ask
    } else {
        effect
    };
    match effect {
        Effect::Allow => Ok(()),
        Effect::Deny => Err(FreedasError::PermissionDenied {
            action: ask_for.0,
            resource: ask_for.1,
        }),
        Effect::Ask => {
            if ctx.auto {
                return Ok(());
            }
            if let Some(approver) = &ctx.approver {
                let (reply, feedback) =
                    approver.ask_preview_with_feedback(&ask_for.0, &ask_for.1, preview);
                return match reply {
                    PermissionReply::Once => Ok(()),
                    PermissionReply::Always => {
                        // Broad patterns never become global allows; treat as once.
                        if !persistable_remember(&ask_for.0, &ask_for.1) {
                            return Ok(());
                        }
                        if let Ok(mut session) = ctx.session_rules.lock() {
                            session.push(freedas_core::config::PermissionRule {
                                action: ask_for.0.clone(),
                                resource: ask_for.1.clone(),
                                effect: "allow".into(),
                                source: Some("remembered".into()),
                            });
                        }
                        approver.remember(&ask_for.0, &ask_for.1);
                        Ok(())
                    }
                    PermissionReply::Reject => {
                        let resource =
                            match feedback.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                                Some(fb) => format!("{} (denied with feedback: {fb})", ask_for.1),
                                None => ask_for.1,
                            };
                        Err(FreedasError::PermissionDenied {
                            action: ask_for.0,
                            resource,
                        })
                    }
                };
            }
            Err(FreedasError::PermissionAsked {
                action: ask_for.0,
                resource: ask_for.1,
            })
        }
    }
}

pub fn check_perm(ctx: &ToolContext, action: &str, resource: Option<&str>) -> Result<()> {
    check_perm_with_preview(ctx, action, resource, None)
}

/// Like `check_perm`, but the approval prompt can show a preview of the
/// proposed change.
pub(crate) fn check_perm_with_preview(
    ctx: &ToolContext,
    action: &str,
    resource: Option<&str>,
    preview: Option<&str>,
) -> Result<()> {
    if bypassed(ctx, action) {
        return Ok(());
    }
    if ctx.config.sandbox.policy == "read-only" && matches!(action, "edit" | "write") {
        return Err(FreedasError::PermissionDenied {
            action: action.to_string(),
            resource: format!("{} (sandbox policy is read-only)", resource.unwrap_or("*")),
        });
    }
    let res = resource.unwrap_or("*").to_string();
    let effect = combine(
        &[(action.to_string(), res.clone())],
        &ctx.config,
        &rules_for(ctx),
    );
    finish(
        ctx,
        effect,
        (action.to_string(), res),
        preview,
        false,
        false,
    )
}
fn resolve_pair(
    config: &Config,
    action: &str,
    primary: &str,
    canonical: &str,
    rules: &[freedas_core::config::PermissionRule],
) -> Effect {
    let first = freedas_permission::resolve(config, action, primary, rules);
    if first == Effect::Deny || canonical == primary {
        return first;
    }
    match freedas_permission::resolve(config, action, canonical, rules) {
        Effect::Deny => Effect::Deny,
        Effect::Ask => Effect::Ask,
        Effect::Allow => first,
    }
}

/// Check both the user-supplied spelling and the canonical absolute path, so a
/// rule matching either form (`*.env`, an absolute allow, `..` tricks) still
/// applies after `resolve_path` normalization.
pub(crate) fn check_perm_path(
    ctx: &ToolContext,
    action: &str,
    input: &str,
    abs: &std::path::Path,
    preview: Option<&str>,
) -> Result<()> {
    if bypassed(ctx, action) {
        return Ok(());
    }
    if ctx.config.sandbox.policy == "read-only" && matches!(action, "edit" | "write") {
        return Err(FreedasError::PermissionDenied {
            action: action.to_string(),
            resource: format!("{input} (sandbox policy is read-only)"),
        });
    }
    let canon = abs.to_string_lossy();
    let rules = rules_for(ctx);
    let effect = resolve_pair(&ctx.config, action, input, canon.as_ref(), rules.as_ref());
    finish(
        ctx,
        effect,
        (action.to_string(), input.to_string()),
        preview,
        false,
        false,
    )
}

/// Like `check_perm`, but `ask` passes: only an explicit `deny` blocks. Used
/// for operations that read the page without interacting with it. `--manual`
/// still turns every allow into a prompt.
pub fn check_perm_readonly(ctx: &ToolContext, action: &str, resource: Option<&str>) -> Result<()> {
    if bypassed(ctx, action) {
        return Ok(());
    }
    let res = resource.unwrap_or("*").to_string();
    let effect = combine(
        &[(action.to_string(), res.clone())],
        &ctx.config,
        &rules_for(ctx),
    );
    let effect = if ctx.manual || effect != Effect::Ask {
        effect
    } else {
        Effect::Allow
    };
    finish(ctx, effect, (action.to_string(), res), None, false, false)
}

/// Cap speculative reads: at most this many files and this many bytes each.
pub const PREFETCH_MAX_FILES: usize = 8;
const PREFETCH_MAX_BYTES: u64 = 1024 * 1024;

/// (mtime, len, bytes) captured at prefetch time.
type Prefetched = (Option<std::time::SystemTime>, u64, std::sync::Arc<Vec<u8>>);

/// Speculative read cache: files fetched in the background while the model
/// streams. A `read` call serves cached bytes only when the on-disk file is
/// unchanged — verified by mtime and length at call time — so a prefetch can
/// never hand the model stale content.

#[derive(Default, Debug)]
pub struct ReadPrefetch {
    inner: std::sync::Mutex<std::collections::HashMap<PathBuf, Prefetched>>,
}

impl ReadPrefetch {
    /// Read `candidates` (canonical absolute paths) in the background. Tasks
    /// die with the run's runtime, so a cancelled run leaves nothing behind.
    pub fn spawn(candidates: Vec<PathBuf>) -> std::sync::Arc<Self> {
        let cache = std::sync::Arc::new(Self::default());
        for path in candidates.into_iter().take(PREFETCH_MAX_FILES) {
            let cache = cache.clone();
            tokio::spawn(async move {
                let Ok(meta) = tokio::fs::metadata(&path).await else {
                    return;
                };
                if !meta.is_file() || meta.len() > PREFETCH_MAX_BYTES {
                    return;
                }
                let Ok(bytes) = tokio::fs::read(&path).await else {
                    return;
                };
                cache.inner.lock().expect("prefetch cache").insert(
                    path,
                    (meta.modified().ok(), meta.len(), std::sync::Arc::new(bytes)),
                );
            });
        }
        cache
    }

    /// Fresh bytes for `abs` when a prefetch captured them and `meta` — just
    /// stat'ed by the caller — shows the file unchanged since.
    pub fn lookup(&self, abs: &Path, meta: &std::fs::Metadata) -> Option<std::sync::Arc<Vec<u8>>> {
        let map = self.inner.lock().expect("prefetch cache");
        let (mtime, len, bytes) = map.get(abs)?;
        (*mtime == meta.modified().ok() && *len == meta.len()).then(|| bytes.clone())
    }
}

#[inline]
fn decimal_digits(n: usize) -> usize {
    if n == 0 { 1 } else { (n.ilog10() as usize) + 1 }
}

#[inline]
fn push_formatted_line(out: &mut String, line_num: usize, line: &str, line_numbers: bool) {
    use std::fmt::Write as _;
    if line_numbers {
        let _ = write!(out, "{line_num}: {line}");
    } else {
        out.push_str(line);
    }
}

struct ReadWindow {
    offset: Option<u64>,
    limit: Option<u64>,
    line_numbers: bool,
    cap: usize,
}

async fn read_line_window_streaming(
    abs: &Path,
    path: &str,
    file_len: u64,
    win: ReadWindow,
    ctx: &ToolContext,
) -> Result<ToolOutput> {
    use tokio::io::{AsyncBufReadExt, BufReader};
    const DEFAULT_LINE_LIMIT: usize = 2_000;
    let ReadWindow {
        offset,
        limit,
        line_numbers,
        cap,
    } = win;
    let first_line_num = offset.unwrap_or(1).max(1) as usize;
    let start = first_line_num - 1;
    let effective_limit = limit.map(|l| l as usize).unwrap_or(DEFAULT_LINE_LIMIT);

    let file = tokio::fs::File::open(abs).await?;
    let mut reader = BufReader::with_capacity(8192, file);
    let first_buf = reader.fill_buf().await?;
    if first_buf.is_empty() {
        let hash = hash_bytes(&[]);
        record_hash(ctx, abs, hash.clone());
        return Ok(ToolOutput {
            content: String::new(),
            metadata: json!({
                "path": path,
                "hash": hash,
                "offset": first_line_num,
                "lines_returned": 0,
                "has_more": false,
                "line_numbers": line_numbers,
            }),
            truncated: false,
        });
    }
    if freedas_provider::sniff_image_mime(first_buf, abs).is_some()
        && let Ok(img) = freedas_provider::load_image_file(abs)
    {
        return Ok(ToolOutput {
            content: format!("[image: {path} ({}, {} bytes)]", img.media_type, file_len),
            metadata: json!({
                "path": path,
                "image": {
                    "media_type": img.media_type,
                    "data_base64": img.data_base64,
                }
            }),
            truncated: false,
        });
    }
    if first_buf.iter().take(8192).any(|&b| b == 0) {
        return Ok(ToolOutput {
            content: format!("[binary file: {} bytes]", file_len.min(cap as u64)),
            metadata: json!({"binary": true, "size": file_len.min(cap as u64)}),
            truncated: false,
        });
    }

    let mut raw_line = Vec::with_capacity(256);
    let mut line_idx = 0usize;
    let mut lines_returned = 0usize;
    let mut text = String::new();
    let mut has_more = false;
    let mut hit_byte_cap = false;
    loop {
        raw_line.clear();
        let n = reader.read_until(b'\n', &mut raw_line).await?;
        if n == 0 {
            break;
        }
        if raw_line.ends_with(b"\n") {
            raw_line.pop();
            if raw_line.ends_with(b"\r") {
                raw_line.pop();
            }
        }
        if line_idx >= start {
            if lines_returned >= effective_limit {
                has_more = true;
                break;
            }
            let line = String::from_utf8_lossy(&raw_line);
            let line_num = line_idx + 1;
            let formatted_len = line.len()
                + if line_numbers {
                    decimal_digits(line_num) + 2
                } else {
                    0
                };
            let sep = usize::from(lines_returned > 0);
            if lines_returned > 0 && text.len() + sep + formatted_len > cap {
                hit_byte_cap = true;
                has_more = true;
                break;
            }
            if lines_returned > 0 {
                text.push('\n');
            }
            push_formatted_line(&mut text, line_num, &line, line_numbers);
            lines_returned += 1;
        }
        line_idx += 1;
    }

    let mut truncated_lines = false;
    if (limit.is_none() && has_more) || hit_byte_cap {
        truncated_lines = true;
        let shown_end = start + lines_returned;
        text.push_str(&format!(
            "\n\n[truncated after {lines_returned} lines (showing {}-{shown_end}); pass offset={} and limit={DEFAULT_LINE_LIMIT} to read more]",
            first_line_num,
            shown_end + 1
        ));
    }
    let (text, truncated_text) = truncate_text(&text, cap);
    Ok(ToolOutput {
        content: text,
        metadata: json!({
            "path": path,
            "offset": first_line_num,
            "lines_returned": lines_returned,
            "has_more": has_more,
            "line_numbers": line_numbers,
        }),
        truncated: truncated_lines || truncated_text,
    })
}

pub struct Read;
#[async_trait]
impl Tool for Read {
    fn name(&self) -> &str {
        "read"
    }
    fn description(&self) -> &str {
        "Read file"
    }
    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "offset": {"type": "integer"},
                "limit": {"type": "integer"},
                "line_numbers": {"type": "boolean"}
            },
            "required": ["path"]
        })
    }
    fn permission_action(&self) -> &str {
        "read"
    }
    fn parallel_safe(&self) -> bool {
        true
    }
    async fn execute(&self, input: &Value, ctx: &ToolContext) -> Result<ToolOutput> {
        use tokio::io::AsyncReadExt;
        const CAP: u64 = 1024 * 1024;
        const DEFAULT_LINE_LIMIT: usize = 2_000;
        let path = input["path"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("path required".into()))?;
        let abs = resolve_path(ctx, path)?;
        check_perm_path(ctx, "read", path, &abs, None)?;
        let meta = tokio::fs::metadata(&abs).await?;
        if !meta.is_file() {
            return Err(FreedasError::Tool(format!("not a regular file: {path}")));
        }
        let offset = input.get("offset").and_then(|v| v.as_u64());
        let limit = input.get("limit").and_then(|v| v.as_u64());
        let line_numbers = input
            .get("line_numbers")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if offset.is_some() || limit.is_some() {
            return read_line_window_streaming(
                &abs,
                path,
                meta.len(),
                ReadWindow {
                    offset,
                    limit,
                    line_numbers,
                    cap: CAP as usize,
                },
                ctx,
            )
            .await;
        }
        // Speculative hit: bytes prefetched while the model streamed, served
        // only when `meta` proves the file is unchanged since the prefetch.
        let mut bytes = match ctx.prefetch.as_ref().and_then(|p| p.lookup(&abs, &meta)) {
            Some(bytes) => (*bytes).clone(),
            None => {
                let mut bytes = Vec::new();
                let mut file = tokio::fs::File::open(&abs).await?;
                // Take one byte past the cap so truncation is detectable while
                // the read stays bounded.
                let mut bounded = (&mut file).take(CAP + 1);
                bounded.read_to_end(&mut bytes).await?;
                bytes
            }
        };
        let truncated_read = bytes.len() as u64 > CAP;
        if truncated_read {
            bytes.truncate(CAP as usize);
        }
        let hash = hash_bytes(&bytes);
        // A truncated read cannot vouch for the whole file; recording its hash
        // would make every later edit of a large file look stale.
        if !truncated_read {
            record_hash(ctx, &abs, hash.clone());
        }
        if bytes.is_empty() {
            return Ok(ToolOutput {
                content: String::new(),
                metadata: json!({
                    "path": path,
                    "hash": hash,
                    "offset": 1,
                    "lines_returned": 0,
                    "has_more": false,
                    "line_numbers": line_numbers,
                }),
                truncated: false,
            });
        }
        // Image files: load validated base64 image metadata for vision-capable models.
        if freedas_provider::sniff_image_mime(&bytes, &abs).is_some()
            && let Ok(img) = freedas_provider::load_image_file(&abs)
        {
            return Ok(ToolOutput {
                content: format!("[image: {path} ({}, {} bytes)]", img.media_type, meta.len()),
                metadata: json!({
                    "path": path,
                    "hash": hash,
                    "image": {
                        "media_type": img.media_type,
                        "data_base64": img.data_base64,
                    }
                }),
                truncated: false,
            });
        }
        // Binary heuristic: NUL byte in first 8KiB.
        if bytes.iter().take(8192).any(|&b| b == 0) {
            return Ok(ToolOutput {
                content: format!("[binary file: {} bytes]", bytes.len()),
                metadata: json!({"binary": true, "size": bytes.len(), "hash": hash}),
                truncated: false,
            });
        }
        let raw_text = String::from_utf8_lossy(&bytes);
        let mut total_lines = 0usize;
        let mut shown = 0usize;
        let mut text = String::with_capacity(bytes.len().min(CAP as usize));
        for line in raw_text.lines() {
            total_lines += 1;
            if shown < DEFAULT_LINE_LIMIT {
                if shown > 0 {
                    text.push('\n');
                }
                push_formatted_line(&mut text, total_lines, line, line_numbers);
                shown += 1;
            }
        }
        let mut truncated_lines = false;
        if total_lines > DEFAULT_LINE_LIMIT {
            truncated_lines = true;
            text.push_str(&format!(
                "\n\n[truncated after {DEFAULT_LINE_LIMIT} lines (showing 1-{DEFAULT_LINE_LIMIT} of {total_lines}); pass offset={} and limit={DEFAULT_LINE_LIMIT} to read more]",
                DEFAULT_LINE_LIMIT + 1
            ));
        }
        let (text, truncated_text) = truncate_text(&text, CAP as usize);
        let has_more = truncated_read || truncated_lines || truncated_text;
        Ok(ToolOutput {
            content: text,
            metadata: json!({
                "path": path,
                "hash": hash,
                "offset": 1,
                "lines_returned": shown,
                "has_more": has_more,
                "line_numbers": line_numbers,
            }),
            truncated: has_more,
        })
    }
}

pub struct Write;
#[async_trait]
impl Tool for Write {
    fn name(&self) -> &str {
        "write"
    }
    fn description(&self) -> &str {
        "Write file"
    }
    fn schema(&self) -> Value {
        json!({"type":"object","properties":{"path":{"type":"string"},"content":{"type":"string"},"force":{"type":"boolean"}},"required":["path","content"]})
    }
    fn permission_action(&self) -> &str {
        "edit"
    }
    async fn execute(&self, input: &Value, ctx: &ToolContext) -> Result<ToolOutput> {
        let path = input["path"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("path required".into()))?;
        let content = input["content"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("content required".into()))?;
        let abs = resolve_path_as(ctx, path, "edit")?;
        let preview = if abs.exists() {
            let old_len = std::fs::metadata(&abs).map(|m| m.len()).unwrap_or(0);
            format!(
                "overwrite {path} ({old_len} → {} bytes)\n{}",
                content.len(),
                prefixed(content, '+')
            )
        } else {
            prefixed(content, '+')
        };
        check_perm_path(ctx, "edit", path, &abs, Some(&preview_cap(&preview)))?;
        let old_bytes = if abs.exists() {
            tokio::fs::read(&abs).await?
        } else {
            Vec::new()
        };
        if abs.exists() {
            let force = input
                .get("force")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let h = hash_bytes(&old_bytes);
            if !force && is_stale(ctx, &abs, &h) {
                return Err(FreedasError::StaleRead(path.into()));
            }
        }
        let old = String::from_utf8_lossy(&old_bytes).into_owned();
        atomic_write(&abs, content.as_bytes(), ctx).await?;
        record_hash(ctx, &abs, hash_bytes(content.as_bytes()));
        Ok(ToolOutput {
            content: format!("wrote {path} ({} bytes)", content.len()),
            metadata: with_diff(
                json!({"path": path}),
                unified_diff(path, &old, content, 200),
            ),
            truncated: false,
        })
    }
}

pub struct Edit;
#[async_trait]
impl Tool for Edit {
    fn name(&self) -> &str {
        "edit"
    }
    fn description(&self) -> &str {
        "Exact string replace in file"
    }
    fn schema(&self) -> Value {
        json!({"type":"object","properties":{"path":{"type":"string"},"old":{"type":"string"},"new":{"type":"string"},"replace_all":{"type":"boolean"}},"required":["path","old","new"]})
    }
    fn permission_action(&self) -> &str {
        "edit"
    }
    async fn execute(&self, input: &Value, ctx: &ToolContext) -> Result<ToolOutput> {
        let path = input["path"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("path required".into()))?;
        let old = input["old"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("old required".into()))?;
        let new = input["new"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("new required".into()))?;
        let replace_all = input
            .get("replace_all")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let abs = resolve_path_as(ctx, path, "edit")?;
        let preview = preview_cap(&format!("{}\n{}", prefixed(old, '-'), prefixed(new, '+')));
        check_perm_path(ctx, "edit", path, &abs, Some(&preview))?;
        let bytes = tokio::fs::read(&abs).await?;
        let h = hash_bytes(&bytes);
        if is_stale(ctx, &abs, &h) {
            return Err(FreedasError::StaleRead(format!("{path} changed on disk")));
        }
        let hits = find_occurrences(&bytes, old.as_bytes());
        if hits.is_empty() {
            return Err(FreedasError::Tool(if old.is_empty() {
                "edit: old pattern must not be empty".into()
            } else {
                format!("edit: pattern not found in {path}")
            }));
        }
        if hits.len() > 1 && !replace_all {
            return Err(FreedasError::Tool(format!(
                "edit: {} matches in {path}; set replace_all",
                hits.len()
            )));
        }
        let updated = replace_at(&bytes, &hits, old.len(), new.as_bytes(), replace_all);
        atomic_write(&abs, &updated, ctx).await?;
        record_hash(ctx, &abs, hash_bytes(&updated));
        let old_text = String::from_utf8_lossy(&bytes);
        let new_text = String::from_utf8_lossy(&updated);
        Ok(ToolOutput {
            content: format!("edited {path}"),
            metadata: with_diff(
                json!({"path": path, "replacements": hits.len()}),
                unified_diff(path, &old_text, &new_text, 200),
            ),
            truncated: false,
        })
    }
}

/// Environment a tool subprocess may inherit: a small allowlist plus
/// `environment` from config `extra` (top-level config has no dedicated field).
pub(crate) fn env_allowlist(config: &Config) -> Vec<(String, String)> {
    const KEYS: &[&str] = &[
        "PATH", "HOME", "TMPDIR", "TMP", "TEMP", "LANG", "TERM", "SHELL", "USER", "LOGNAME", "PWD",
    ];
    let mut out = Vec::new();
    for (k, v) in std::env::vars() {
        if KEYS.contains(&k.as_str()) || k.starts_with("LC_") {
            out.push((k, v));
        }
    }
    if let Some(Value::Object(map)) = config.extra.get("environment") {
        for (k, v) in map {
            if let Some(v) = v.as_str()
                && is_safe_env_key(k)
            {
                out.push((k.clone(), v.to_string()));
            }
        }
    }
    out
}

/// Config-provided env keys must be plain names without linker/loader or
/// interpreter hooks (`LD_PRELOAD`, `DYLD_INSERT_LIBRARIES` and friends).
fn is_safe_env_key(k: &str) -> bool {
    if k.is_empty() || k.len() > 128 {
        return false;
    }
    if !k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return false;
    }
    if k.starts_with("LD_") || k.starts_with("DYLD_") {
        return false;
    }
    !matches!(
        k,
        "BASH_ENV"
            | "ENV"
            | "SHELLOPTS"
            | "IFS"
            | "PYTHONPATH"
            | "PYTHONHOME"
            | "NODE_OPTIONS"
            | "NODE_PATH"
            | "PERL5LIB"
            | "RUBYOPT"
            | "JAVA_TOOL_OPTIONS"
            | "JDK_JAVA_OPTIONS"
    )
}

fn looks_secret(path: &str) -> bool {
    [".env", "id_rsa", "credentials", ".aws"]
        .iter()
        .any(|kw| freedas_core::contains_ascii_ci(path, kw))
        || freedas_core::ends_with_ascii_ci(path, ".pem")
        || freedas_core::ends_with_ascii_ci(path, ".key")
}

/// A target the shell scanner left as a pattern, so its real reads are
/// unknowable before execution.
fn has_glob(path: &str) -> bool {
    path.contains(['*', '?', '[', '{'])
}

/// In-order commands with the cwd in effect for each, after applying `cd`
/// targets. Duplicates are dropped because the scanner repeats `cd` lines.
/// The third value is `true` when a `cd` target could not be resolved
/// statically: the caller must then treat the command as dynamic.
fn track_commands(commands: &[String], start: &Path) -> (Vec<(String, PathBuf)>, PathBuf, bool) {
    let mut cwd = start.to_path_buf();
    let mut seen: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    let mut unresolved = false;
    for command in commands {
        if seen.contains(&command.as_str()) {
            continue;
        }
        seen.push(command);
        let parts: Vec<&str> = command.split_whitespace().collect();
        if parts.first() == Some(&"cd") {
            let target = parts.get(1).copied();
            // `cd` with no argument goes home.
            let joined = match target {
                Some(t) => match expand_shell_path(t, &cwd) {
                    Some(p) => {
                        if p.is_absolute() {
                            p
                        } else {
                            cwd.join(p)
                        }
                    }
                    None => {
                        unresolved = true;
                        continue;
                    }
                },
                None => match std::env::var("HOME") {
                    Ok(h) => PathBuf::from(h),
                    Err(_) => {
                        unresolved = true;
                        continue;
                    }
                },
            };
            cwd = normalize_lexical(&joined).unwrap_or(joined);
            continue;
        }
        out.push((command.clone(), cwd.clone()));
    }
    (out, cwd, unresolved)
}

/// Expand `~` and `$VAR`/`${VAR}` in a shell path operand the way the shell
/// does. `$PWD` resolves to the tracked cwd, not the process environment, so
/// `cd $PWD/..` lands where the shell lands. `None` when a variable is
/// unknown: the caller must fail closed instead of guessing.
fn expand_shell_path(target: &str, cwd: &Path) -> Option<PathBuf> {
    let mut out = String::new();
    let mut chars = target.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '~' if out.is_empty() && matches!(chars.peek(), None | Some('/') | Some('\\')) => {
                out.push_str(&std::env::var("HOME").ok()?);
            }
            '$' => {
                let braced = chars.peek() == Some(&'{');
                if braced {
                    chars.next();
                }
                let mut name = String::new();
                while let Some(&n) = chars.peek() {
                    if n.is_ascii_alphanumeric() || n == '_' {
                        name.push(n);
                        chars.next();
                    } else {
                        break;
                    }
                }
                if braced {
                    if chars.peek() == Some(&'}') {
                        chars.next();
                    } else {
                        return None;
                    }
                }
                if name.is_empty() {
                    return None;
                }
                let value = if name == "PWD" {
                    cwd.to_string_lossy().to_string()
                } else {
                    std::env::var(&name).ok()?
                };
                out.push_str(&value);
            }
            _ => out.push(c),
        }
    }
    Some(PathBuf::from(out))
}

/// Strip quotes and collapse whitespace for deny-list matching.
fn normalize_command(command: &str) -> String {
    command
        .chars()
        .filter(|c| *c != '\'' && *c != '"')
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Catastrophic deny list. The shared parser handles wrappers, `mkfs.*`,
/// `dd of=/dev/` and `bash -c`; `rm -rf ~` is the one form it still misses.
pub fn catastrophic_hit(command: &str) -> Option<String> {
    if let Some(hit) = freedas_permission::catastrophic_match(command) {
        return Some(hit);
    }
    let flat = normalize_command(command);
    for segment in flat.split([';', '|', '&']) {
        let mut words: Vec<&str> = segment.split_whitespace().collect();
        loop {
            match words.first().copied() {
                Some("sudo" | "env" | "nice" | "nohup" | "command" | "time" | "exec") => {
                    words.remove(0);
                }
                Some(w) if w.contains('=') && !w.starts_with('/') => {
                    words.remove(0);
                }
                Some("bash" | "sh" | "zsh") if words.get(1) == Some(&"-c") => {
                    words.drain(..2);
                }
                _ => break,
            }
        }
        if words.first() != Some(&"rm") {
            continue;
        }
        let recursive = words.iter().any(|w| {
            *w == "--recursive"
                || (w.starts_with('-') && !w.starts_with("--") && w.contains(['r', 'R']))
        });
        let force = words
            .iter()
            .any(|w| *w == "--force" || (w.starts_with('-') && w.contains('f')));
        let home = words.iter().any(|w| *w == "~" || *w == "~/");
        if recursive && force && home {
            return Some("rm -rf ~".into());
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BashApplyPatch {
    cmd_name: String,
    cd_target: Option<String>,
    patch_text: String,
    trailing_command: Option<String>,
}

/// Parse one shell word (`'...'`, `"..."`, or bare word), returning `(word, rest)`.
fn parse_simple_shell_word(s: &str) -> Option<(String, &str)> {
    let s = s.trim_start_matches([' ', '\t']);
    if s.is_empty() {
        return None;
    }
    let mut out = String::new();
    let mut chars = s.char_indices().peekable();
    let (_, first) = chars.next()?;
    match first {
        '\'' => {
            for (idx, c) in chars {
                if c == '\'' {
                    return Some((out, &s[idx + 1..]));
                }
                out.push(c);
            }
            None
        }
        '"' => {
            while let Some((idx, c)) = chars.next() {
                if c == '"' {
                    return Some((out, &s[idx + 1..]));
                }
                if c == '\\'
                    && let Some(&(_, next)) = chars.peek()
                    && matches!(next, '"' | '\\' | '$' | '`')
                {
                    out.push(next);
                    chars.next();
                    continue;
                }
                out.push(c);
            }
            None
        }
        _ => {
            let mut end = first.len_utf8();
            if first == '\\'
                && let Some((_, next)) = chars.next()
            {
                out.push(next);
                end = first.len_utf8() + next.len_utf8();
            } else {
                out.push(first);
            }
            while let Some(&(idx, c)) = chars.peek() {
                if c.is_whitespace() || matches!(c, ';' | '&' | '|' | '<' | '>') {
                    break;
                }
                if c == '\\' {
                    chars.next();
                    if let Some((n_idx, n)) = chars.next() {
                        out.push(n);
                        end = n_idx + n.len_utf8();
                    } else {
                        end = idx + 1;
                    }
                    continue;
                }
                out.push(c);
                end = idx + c.len_utf8();
                chars.next();
            }
            Some((out, &s[end..]))
        }
    }
}

/// Parse optional leading `cd <dir> (&&|;|\n)` returning `(cd_target, rest)`.
/// Rejects dynamic substitutions or extra redirections so those keep going through `scan_shell`.
fn strip_leading_cd(s: &str) -> (Option<String>, &str) {
    let trimmed = s.trim_start();
    let Some(after_cd) = trimmed.strip_prefix("cd") else {
        return (None, trimmed);
    };
    if !after_cd.starts_with([' ', '\t']) {
        return (None, trimmed);
    }
    let Some((target, rest)) = parse_simple_shell_word(after_cd) else {
        return (None, trimmed);
    };
    if target.is_empty()
        || target.contains("$(")
        || target.contains('`')
        || target.contains([';', '&', '|', '<', '>'])
    {
        return (None, trimmed);
    }
    let rest_h = rest.trim_start_matches([' ', '\t']);
    let after_sep = if let Some(r) = rest_h.strip_prefix("&&") {
        r
    } else if let Some(r) = rest_h.strip_prefix(';') {
        r
    } else if let Some(r) = rest_h.strip_prefix("\r\n") {
        r
    } else if let Some(r) = rest_h.strip_prefix('\n') {
        r
    } else {
        return (None, trimmed);
    };
    (Some(target), after_sep.trim_start())
}

/// Strip optional trailing `&&` or `;` command chains; returns `None` when a pipe or redirect is present.
fn clean_trailing_chain(raw: &str) -> Option<Option<String>> {
    let mut t = raw.trim();
    while let Some(after_hash) = t.strip_prefix('#') {
        match after_hash.split_once('\n') {
            Some((_, rest)) => t = rest.trim(),
            None => return Some(None),
        }
    }
    if t.is_empty() {
        return Some(None);
    }
    if t.starts_with("||") || t.starts_with('|') || t.starts_with('>') || t.starts_with('<') {
        return None;
    }
    if let Some(r) = t.strip_prefix("&&") {
        let r = r.trim();
        return (!r.is_empty()).then(|| Some(r.to_string()));
    }
    if let Some(r) = t.strip_prefix(';') {
        let r = r.trim();
        return if r.is_empty() {
            Some(None)
        } else {
            Some(Some(r.to_string()))
        };
    }
    if t.starts_with('&') {
        return None;
    }
    Some(Some(t.to_string()))
}

fn parse_heredoc_delim(s: &str) -> Option<(String, &str)> {
    let s = s.trim_start_matches([' ', '\t']);
    if let Some(rest) = s.strip_prefix('\'') {
        let end = rest.find('\'')?;
        let delim = &rest[..end];
        if delim.is_empty() {
            return None;
        }
        return Some((delim.to_string(), &rest[end + 1..]));
    }
    if let Some(rest) = s.strip_prefix('"') {
        let end = rest.find('"')?;
        let delim = &rest[..end];
        if delim.is_empty() {
            return None;
        }
        return Some((delim.to_string(), &rest[end + 1..]));
    }
    let stripped = s.strip_prefix('\\').unwrap_or(s);
    let end = stripped
        .find(|c: char| c.is_whitespace() || matches!(c, ';' | '&' | '|' | '<' | '>'))
        .unwrap_or(stripped.len());
    let delim = &stripped[..end];
    if delim.is_empty() {
        return None;
    }
    Some((delim.to_string(), &stripped[end..]))
}

/// Detect and extract a `bash` invocation of `apply_patch` / `applypatch`
/// (heredoc or quoted argument, with optional leading `cd` and trailing `&&`/`;` chain).
fn parse_bash_apply_patch(command: &str) -> Result<Option<BashApplyPatch>> {
    let (cd_target, mut s) = strip_leading_cd(command);
    if let Some(after_cmd) = s.strip_prefix("command")
        && after_cmd.starts_with([' ', '\t'])
    {
        let after_ws = after_cmd.trim_start_matches([' ', '\t']);
        s = after_ws
            .strip_prefix("--")
            .filter(|r| r.starts_with([' ', '\t']))
            .map(|r| r.trim_start_matches([' ', '\t']))
            .unwrap_or(after_ws);
    }
    let cmd_name = if let Some(rest) = s.strip_prefix("apply_patch") {
        if rest.is_empty() || rest.starts_with([' ', '\t', '<']) {
            s = rest;
            "apply_patch"
        } else {
            return Ok(None);
        }
    } else if let Some(rest) = s.strip_prefix("applypatch") {
        if rest.is_empty() || rest.starts_with([' ', '\t', '<']) {
            s = rest;
            "applypatch"
        } else {
            return Ok(None);
        }
    } else {
        return Ok(None);
    };

    let rest = s.trim_start_matches([' ', '\t']);
    if let Some(after_lt) = rest.strip_prefix("<<") {
        let (strip_tabs, after_dash) = match after_lt.strip_prefix('-') {
            Some(r) => (true, r),
            None => (false, after_lt),
        };
        let Some((delim, after_delim)) = parse_heredoc_delim(after_dash) else {
            return Ok(None);
        };
        let (opener_tail, body_start) = match after_delim.split_once('\n') {
            Some((line_tail, body)) => (line_tail.strip_suffix('\r').unwrap_or(line_tail), body),
            None => {
                return Err(FreedasError::Tool(format!(
                    "{cmd_name}: unclosed heredoc `{delim}`"
                )));
            }
        };
        let Some(inline_trailing) = clean_trailing_chain(opener_tail) else {
            return Ok(None);
        };
        let mut body_lines = Vec::new();
        let mut closed_rest: Option<&str> = None;
        let mut offset = 0usize;
        for chunk in body_start.split_inclusive('\n') {
            let line = chunk.strip_suffix('\n').unwrap_or(chunk);
            let no_cr = line.strip_suffix('\r').unwrap_or(line);
            let candidate = if strip_tabs {
                no_cr.trim_start_matches('\t')
            } else {
                no_cr
            };
            offset += chunk.len();
            if candidate == delim {
                closed_rest = Some(&body_start[offset..]);
                break;
            }
            body_lines.push(candidate);
        }
        let Some(after_close) = closed_rest else {
            return Err(FreedasError::Tool(format!(
                "{cmd_name}: unclosed heredoc `{delim}`"
            )));
        };
        let Some(after_trailing) = clean_trailing_chain(after_close) else {
            return Ok(None);
        };
        let trailing_command = match (inline_trailing, after_trailing) {
            (Some(a), Some(b)) => Some(format!("{a}\n{b}")),
            (Some(a), None) | (None, Some(a)) => Some(a),
            (None, None) => None,
        };
        let mut patch_text = body_lines.join("\n");
        if !patch_text.is_empty() {
            patch_text.push('\n');
        }
        return Ok(Some(BashApplyPatch {
            cmd_name: cmd_name.to_string(),
            cd_target,
            patch_text,
            trailing_command,
        }));
    }

    if rest.starts_with(['\'', '"'])
        && let Some((patch_text, after_arg)) = parse_simple_shell_word(rest)
    {
        let after_h = after_arg.trim_start_matches([' ', '\t']);
        if !(after_h.is_empty()
            || after_h.starts_with('\n')
            || after_h.starts_with("\r\n")
            || after_h.starts_with("&&")
            || after_h.starts_with(';'))
        {
            return Ok(None);
        }
        let Some(trailing_command) = clean_trailing_chain(after_arg) else {
            return Ok(None);
        };
        return Ok(Some(BashApplyPatch {
            cmd_name: cmd_name.to_string(),
            cd_target,
            patch_text,
            trailing_command,
        }));
    }

    Ok(None)
}

/// Live output chunk emitted by [`Bash::execute_streaming`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BashOutputChunk {
    Stdout(String),
    Stderr(String),
}

/// Callback receiving incremental stdout/stderr text chunks from [`Bash::execute_streaming`].
pub type BashStreamSink = std::sync::Arc<dyn Fn(BashOutputChunk) + Send + Sync>;

pub struct Bash;

impl Bash {
    /// Execute a shell command with optional live streaming output and
    /// cooperative cancellation (for interactive TUI `!cmd` execution).
    pub async fn execute_streaming(
        &self,
        input: &Value,
        ctx: &ToolContext,
        cancel: Option<tokio_util::sync::CancellationToken>,
        on_chunk: Option<BashStreamSink>,
    ) -> Result<ToolOutput> {
        self.execute_inner(input, ctx, cancel, on_chunk).await
    }
}

#[async_trait]
impl Tool for Bash {
    fn name(&self) -> &str {
        "bash"
    }
    fn description(&self) -> &str {
        "Run shell command"
    }
    fn schema(&self) -> Value {
        json!({
            "type":"object",
            "properties":{
                "command":{"type":"string"},
                "cwd":{"type":"string"},
                "timeout_ms":{"type":"integer"},
                "background":{"type":"boolean"},
                "session_id":{"type":"string"},
                "input":{"type":"string"},
                "kill":{"type":"boolean"}
            }
        })
    }
    fn permission_action(&self) -> &str {
        "bash"
    }
    async fn execute(&self, input: &Value, ctx: &ToolContext) -> Result<ToolOutput> {
        self.execute_inner(input, ctx, None, None).await
    }
}

impl Bash {
    async fn execute_inner(
        &self,
        input: &Value,
        ctx: &ToolContext,
        cancel: Option<tokio_util::sync::CancellationToken>,
        on_chunk: Option<BashStreamSink>,
    ) -> Result<ToolOutput> {
        if let Some(bg_id) = input.get("session_id").and_then(|v| v.as_str()) {
            let stdin_data = input.get("input").and_then(|v| v.as_str());
            let kill = input.get("kill").and_then(|v| v.as_bool()).unwrap_or(false);
            let wait_ms = input
                .get("timeout_ms")
                .and_then(|v| v.as_u64())
                .unwrap_or(500);
            if let Some(data) = stdin_data {
                let res = format!("stdin:{bg_id}:{data}");
                let effect = combine(
                    &[("bash".into(), res.clone())],
                    &ctx.config,
                    &rules_for(ctx),
                );
                finish(ctx, effect, ("bash".into(), res), None, false, false)?;
            }
            let poll = bg::interact(bg_id, &ctx.session_id, stdin_data, wait_ms, kill).await?;
            let status_line = if poll.running {
                format!("session_id={} status=running", poll.id)
            } else {
                format!(
                    "session_id={} status=exited exit={}",
                    poll.id,
                    poll.exit_code.unwrap_or(-1)
                )
            };
            let content = if poll.output.is_empty() {
                format!("(no new output)\n{status_line}")
            } else {
                format!("{}\n{status_line}", poll.output)
            };
            return Ok(ToolOutput {
                content,
                metadata: json!({
                    "session_id": poll.id,
                    "running": poll.running,
                    "exit": poll.exit_code,
                }),
                truncated: false,
            });
        }

        let command = input["command"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("command or session_id required".into()))?;
        if let Some(parsed) = parse_bash_apply_patch(command)? {
            let base_cwd = match input.get("cwd").and_then(|v| v.as_str()) {
                Some(c) => resolve_path_as(ctx, c, "bash")?,
                None => ctx.cwd.clone(),
            };
            let effective_cwd = match &parsed.cd_target {
                Some(target) => {
                    let expanded = expand_shell_path(target, &base_cwd).ok_or_else(|| {
                        FreedasError::PermissionDenied {
                            action: "bash".into(),
                            resource: command.to_string(),
                        }
                    })?;
                    let joined = if expanded.is_absolute() {
                        expanded
                    } else {
                        base_cwd.join(expanded)
                    };
                    let norm = normalize_lexical(&joined).unwrap_or(joined);
                    let canon = canonicalize_lenient(&norm);
                    if has_git_component(&canon) {
                        return Err(FreedasError::PermissionDenied {
                            action: "bash".into(),
                            resource: target.clone(),
                        });
                    }
                    if !in_allowed_roots(ctx, &canon) {
                        let resource = canon.to_string_lossy().to_string();
                        let effect = combine(
                            &[("external_directory".into(), resource.clone())],
                            &ctx.config,
                            &rules_for(ctx),
                        );
                        finish(
                            ctx,
                            effect,
                            ("external_directory".into(), resource),
                            None,
                            false,
                            false,
                        )?;
                    }
                    canon
                }
                None => base_cwd.clone(),
            };
            let mut bash_cmds = Vec::new();
            if let Some(cd_dir) = &parsed.cd_target {
                bash_cmds.push(format!("cd {cd_dir}"));
            }
            bash_cmds.push(parsed.cmd_name.clone());
            let bash_resources: Vec<(String, String)> = bash_cmds
                .iter()
                .map(|c| ("bash".to_string(), c.clone()))
                .collect();
            let rules = rules_for(ctx);
            let mut bash_effect = combine(&bash_resources, &ctx.config, &rules);
            let mut bash_asks: Vec<bool> = bash_cmds
                .iter()
                .map(|sub| {
                    freedas_permission::resolve(&ctx.config, "bash", sub, &rules) == Effect::Ask
                })
                .collect();
            apply_execpolicy(ctx, &bash_cmds, &mut bash_effect, &mut bash_asks);
            if bash_effect == Effect::Ask && !bash_asks.iter().any(|ask| *ask) {
                bash_effect = Effect::Allow;
            }
            finish(
                ctx,
                bash_effect,
                ("bash".into(), parsed.cmd_name.clone()),
                Some(&preview_cap(&parsed.patch_text)),
                false,
                false,
            )?;

            let mut patch_ctx = ctx.clone();
            patch_ctx.cwd = effective_cwd.clone();
            // Never let `bash` inherit plan-mode `bypass` privilege.
            patch_ctx.bypass = false;
            let patch_out = ApplyPatchTool
                .execute(&json!({ "patch": parsed.patch_text }), &patch_ctx)
                .await?;

            if let Some(rest_cmd) = parsed.trailing_command {
                let mut next_input = input.clone();
                if let Some(obj) = next_input.as_object_mut() {
                    obj.insert("command".into(), Value::String(rest_cmd));
                    obj.insert(
                        "cwd".into(),
                        Value::String(effective_cwd.to_string_lossy().to_string()),
                    );
                }
                let mut rest_out = Box::pin(self.execute(&next_input, &patch_ctx)).await?;
                let combined_content = if rest_out.content.is_empty() {
                    patch_out.content
                } else {
                    format!("{}\n{}", patch_out.content, rest_out.content)
                };
                if let Some(meta) = rest_out.metadata.as_object_mut() {
                    meta.insert("command".into(), Value::String(command.to_string()));
                    meta.insert("kind".into(), Value::String("file_change".into()));
                    if let Some(files) = patch_out.metadata.get("files") {
                        meta.insert("files".into(), files.clone());
                    }
                    if let Some(diff) = patch_out.metadata.get("diff")
                        && !meta.contains_key("diff")
                    {
                        meta.insert("diff".into(), diff.clone());
                    }
                }
                rest_out.content = combined_content;
                return Ok(rest_out);
            }

            let background = input
                .get("background")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let mut metadata = json!({
                "command": command,
                "exit": 0,
                "success": true,
                "kind": "file_change",
            });
            if let Some(files) = patch_out.metadata.get("files") {
                metadata["files"] = files.clone();
            }
            if let Some(diff) = patch_out.metadata.get("diff") {
                metadata["diff"] = diff.clone();
            }
            let content = if background {
                metadata["session_id"] = Value::String("patch".to_string());
                metadata["running"] = Value::Bool(false);
                format!(
                    "{}\nsession_id=patch status=exited exit=0",
                    patch_out.content
                )
            } else {
                format!("{}\nexit=0", patch_out.content)
            };
            return Ok(ToolOutput {
                content,
                metadata,
                truncated: patch_out.truncated,
            });
        }
        // Catastrophic commands are denied outright unless an explicit
        // (non-`*`) bash rule allows this exact command — `--auto`, `* allow`
        // and the plans-dir bypass never cover them.
        if let Some(hit) = catastrophic_hit(command)
            && !freedas_permission::explicit_bash_allow(&ctx.config, command, &rules_for(ctx))
        {
            return Err(FreedasError::PermissionDenied {
                action: "bash".into(),
                resource: hit,
            });
        }
        let scan = scan_shell(command);
        // The read-only filesystem posture is a tool-contract, not merely an
        // OS-sandbox tuning knob: even when interactive mode is intentionally
        // unsandboxed, a statically visible shell write must be denied here.
        if ctx.config.sandbox.policy == "read-only" && !scan.writes.is_empty() {
            return Err(FreedasError::PermissionDenied {
                action: "edit".into(),
                resource: format!("{} (sandbox policy is read-only)", scan.writes[0]),
            });
        }
        // The caller-supplied cwd goes through the same containment rules as
        // any other path; relative values resolve against ctx.cwd.
        let cwd = match input.get("cwd").and_then(|v| v.as_str()) {
            Some(c) => resolve_path_as(ctx, c, "bash")?,
            None => ctx.cwd.clone(),
        };
        let (sequenced, final_cwd, unresolved_cd) = track_commands(&scan.commands, &cwd);
        let root = canonical_root(ctx);
        // Resolve every extracted subcommand, read target and write target:
        // any deny denies, any ask asks. Writes become `edit` checks inside
        // the project and `external_directory` checks outside it. File targets
        // resolve against every cwd observed for this command (initial, each
        // sequenced step, final): the scanner strips redirects/`cd` so a
        // target's originating step is unknowable, and checking all cwds is
        // fail-closed when `cd` moves the resolution.
        let mut resources: Vec<(String, String)> = scan
            .commands
            .iter()
            .map(|c| ("bash".to_string(), c.clone()))
            .collect();
        let mut cwds = vec![cwd.clone()];
        for (_, c) in &sequenced {
            if !cwds.contains(c) {
                cwds.push(c.clone());
            }
        }
        if !cwds.contains(&final_cwd) {
            cwds.push(final_cwd.clone());
        }
        for w in &scan.writes {
            for base in &cwds {
                let abs = resolve_abs(base, w)?;
                // Same hard-deny as write/edit/patch: a bash redirect into
                // .git (hooks → RCE) must never degrade to a generic edit.
                if has_git_component(&abs) {
                    return Err(FreedasError::PermissionDenied {
                        action: "edit".into(),
                        resource: w.clone(),
                    });
                }
                if abs.starts_with(&root) {
                    // Check both spellings: the raw input (e.g. `*.env`) and the
                    // canonical absolute path, so a rule matching either form
                    // still applies after resolution.
                    resources.push(("edit".into(), w.clone()));
                    let canon = abs.to_string_lossy().to_string();
                    if canon != *w {
                        resources.push(("edit".into(), canon));
                    }
                } else {
                    resources.push((
                        "external_directory".into(),
                        abs.to_string_lossy().to_string(),
                    ));
                }
            }
        }
        let mut unresolved_reads = false;
        for target in &scan.reads {
            if has_glob(target) {
                unresolved_reads = true;
                // A glob that would sweep secret files is not something
                // `--auto` may silently approve.
                if ctx.auto && looks_secret(target) {
                    return Err(FreedasError::PermissionDenied {
                        action: "read".into(),
                        resource: target.clone(),
                    });
                }
                resources.push(("read".into(), target.clone()));
                continue;
            }
            for base in &cwds {
                let abs = resolve_abs(base, target)?;
                if has_git_component(&abs) {
                    return Err(FreedasError::PermissionDenied {
                        action: "read".into(),
                        resource: target.clone(),
                    });
                }
                if abs.starts_with(&root) {
                    resources.push(("read".into(), target.clone()));
                    let canon = abs.to_string_lossy().to_string();
                    if canon != *target {
                        resources.push(("read".into(), canon));
                    }
                } else {
                    resources.push((
                        "external_directory".into(),
                        abs.to_string_lossy().to_string(),
                    ));
                }
            }
        }
        let rules = rules_for(ctx);
        let mut effect = combine(&resources, &ctx.config, &rules);
        // The sandbox containment upgrade covers only the subprocess's own
        // action; an Ask raised by a read/edit/external_directory operand is
        // about host files the sandbox cannot vouch for and must survive. It
        // must also survive an execpolicy allow for one shell subcommand.
        let nonbash_ask = resources.iter().any(|(a, r)| {
            a != "bash" && freedas_permission::resolve(&ctx.config, a, r, &rules) == Effect::Ask
        });
        let mut bash_asks: Vec<bool> = scan
            .commands
            .iter()
            .map(|sub| freedas_permission::resolve(&ctx.config, "bash", sub, &rules) == Effect::Ask)
            .collect();
        // Fold Codex-style `.rules` execpolicy decisions: forbidden always
        // denies, prompt escalates allow to ask, and operator allow satisfies
        // only the bash ask for the subcommand it actually matched. It never
        // erases an unrelated read/write/external-directory ask.
        apply_execpolicy(ctx, &scan.commands, &mut effect, &mut bash_asks);
        if effect == Effect::Ask && !nonbash_ask && !bash_asks.iter().any(|ask| *ask) {
            effect = Effect::Allow;
        }
        // Dynamic constructs the scanner cannot resolve statically always ask
        // unless a rule already denied the command. An unresolved `cd` target
        // is such a construct: the write targets after it cannot be placed.
        let dynamic = scan.needs_ask || unresolved_reads || unresolved_cd;
        if dynamic && effect == Effect::Allow {
            effect = Effect::Ask;
        }
        finish(
            ctx,
            effect,
            ("bash".into(), command.to_string()),
            command
                .trim()
                .contains('\n')
                .then(|| preview_cap(command))
                .as_deref(),
            dynamic,
            nonbash_ask,
        )?;
        let timeout_ms = input
            .get("timeout_ms")
            .and_then(|v| v.as_u64())
            .unwrap_or(120_000);
        let background = input
            .get("background")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let parts = prepare_sandbox_parts(
            ctx,
            &final_cwd,
            "/bin/bash",
            &["--noprofile", "--norc", "-c", command],
            timeout_ms,
        )?;
        let wrapped = parts.argv;
        let sandboxed = parts.sandboxed;
        let mut exec_guard = BashExecutionGuard::new(parts.private_tmp, parts.mount_guard);
        let (program, args) = wrapped.split_first().expect("non-empty");
        let mut cmd = tokio::process::Command::new(program);
        // Dropping the future on cancellation kills the process group via `exec_guard`.
        cmd.kill_on_drop(true);
        cmd.args(args)
            .current_dir(&final_cwd)
            // Never inherit the parent environment: provider keys and tokens
            // must not reach a shell the model wrote.
            .env_clear()
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        for (k, v) in env_allowlist(&ctx.config) {
            cmd.env(k, v);
        }
        cmd.env("TERM", "dumb").env("NO_COLOR", "1").env("CI", "1");
        if let Some(t) = exec_guard.private_tmp() {
            cmd.env("TMPDIR", t).env("TMP", t).env("TEMP", t);
        }
        #[cfg(unix)]
        cmd.process_group(0);
        if background {
            let yield_ms = input
                .get("timeout_ms")
                .and_then(|v| v.as_u64())
                .unwrap_or(bg::DEFAULT_YIELD_MS);
            let (private_tmp, mount_guard) = exec_guard.take_resources();
            let poll = bg::spawn_background(
                &ctx.session_id,
                command,
                cmd,
                private_tmp,
                mount_guard,
                yield_ms,
            )
            .await?;
            let status_line = if poll.running {
                format!("session_id={} status=running", poll.id)
            } else {
                format!(
                    "session_id={} status=exited exit={}",
                    poll.id,
                    poll.exit_code.unwrap_or(-1)
                )
            };
            let mut content = if poll.output.is_empty() {
                format!("(no output yet)\n{status_line}")
            } else {
                format!("{}\n{status_line}", poll.output)
            };
            if !poll.running
                && let Some(hint) = sandbox_failure_hint(
                    sandboxed,
                    &ctx.config.sandbox.policy,
                    poll.exit_code,
                    &poll.output,
                    "",
                )
            {
                content.push('\n');
                content.push_str(&hint);
            }
            return Ok(ToolOutput {
                content,
                metadata: json!({
                    "command": command,
                    "session_id": poll.id,
                    "running": poll.running,
                    "exit": poll.exit_code,
                }),
                truncated: false,
            });
        }
        // Foreground commands must not read from an inherited TTY or piped stdin.
        cmd.stdin(std::process::Stdio::null());
        if cancel.as_ref().is_some_and(|c| c.is_cancelled()) {
            return Err(FreedasError::Cancelled);
        }
        let child = cmd
            .spawn()
            .map_err(|e| FreedasError::Tool(format!("spawn: {e}")))?;
        exec_guard.attach_child(child);
        let mut stdout_pipe = exec_guard
            .child_mut()
            .and_then(|c| c.stdout.take())
            .ok_or_else(|| FreedasError::Tool("no stdout pipe".into()))?;
        let mut stderr_pipe = exec_guard
            .child_mut()
            .and_then(|c| c.stderr.take())
            .ok_or_else(|| FreedasError::Tool("no stderr pipe".into()))?;
        // Drain both pipes while the process runs; writing a large patch or
        // log to a full pipe would otherwise deadlock. Only the first
        // `MAX_OUTPUT` bytes are kept: a command that prints without limit
        // must not exhaust the memory of the session. The rest is drained and
        // dropped so the child never blocks.
        let stdout_buf = Arc::new(Mutex::new(Vec::with_capacity(4096)));
        let out_shared = stdout_buf.clone();
        let out_sink = on_chunk.clone();
        let stdout_task = tokio::spawn(async move {
            read_capped_streaming_into(&mut stdout_pipe, MAX_OUTPUT, out_shared, move |s| {
                if let Some(sink) = &out_sink {
                    sink(BashOutputChunk::Stdout(s.to_string()));
                }
            })
            .await
        });
        exec_guard.push_task(stdout_task.abort_handle());
        let stderr_buf = Arc::new(Mutex::new(Vec::with_capacity(4096)));
        let err_shared = stderr_buf.clone();
        let err_sink = on_chunk;
        let stderr_task = tokio::spawn(async move {
            read_capped_streaming_into(&mut stderr_pipe, MAX_OUTPUT, err_shared, move |s| {
                if let Some(sink) = &err_sink {
                    sink(BashOutputChunk::Stderr(s.to_string()));
                }
            })
            .await
        });
        exec_guard.push_task(stderr_task.abort_handle());
        enum WaitOutcome {
            Exited(std::io::Result<std::process::ExitStatus>),
            TimedOut,
            Cancelled,
        }
        let outcome = {
            let child = exec_guard.child_mut().expect("bash child");
            let wait_fut =
                tokio::time::timeout(std::time::Duration::from_millis(timeout_ms), child.wait());
            tokio::select! {
                res = wait_fut => match res {
                    Ok(r) => WaitOutcome::Exited(r),
                    Err(_) => WaitOutcome::TimedOut,
                },
                _ = async {
                    match &cancel {
                        Some(tok) => tok.cancelled().await,
                        None => std::future::pending::<()>().await,
                    }
                } => WaitOutcome::Cancelled,
            }
        };
        let status = match outcome {
            WaitOutcome::Exited(r) => r?,
            WaitOutcome::TimedOut | WaitOutcome::Cancelled => {
                if let Some(child) = exec_guard.child_mut() {
                    kill_group(child).await;
                }
                exec_guard.disarm_process();
                let (out_bytes, err_bytes) = tokio::join!(
                    drain_bash_pipe(stdout_task, &stdout_buf),
                    drain_bash_pipe(stderr_task, &stderr_buf),
                );
                exec_guard.finish();
                if matches!(outcome, WaitOutcome::Cancelled) {
                    return Err(FreedasError::Cancelled);
                }
                let partial = format_timed_out_output(&out_bytes, &err_bytes);
                let msg = if partial.is_empty() {
                    "command timed out".to_string()
                } else {
                    format!("command timed out\n{partial}")
                };
                return Err(FreedasError::Tool(msg));
            }
        };
        exec_guard.disarm_child_only();
        let (out_res, err_res) = tokio::join!(stdout_task, stderr_task);
        exec_guard.finish();
        let stdout = String::from_utf8_lossy(&out_res.unwrap_or_default()).to_string();
        let stderr = String::from_utf8_lossy(&err_res.unwrap_or_default()).to_string();
        let (out, t1) = truncate_text(&stdout, MAX_OUTPUT);
        let (err, t2) = truncate_text(&stderr, MAX_OUTPUT);
        let mut content = String::new();
        if !out.is_empty() {
            content.push_str(&out);
        }
        if !err.is_empty() {
            if !content.is_empty() {
                content.push_str("\n--- stderr ---\n");
            }
            content.push_str(&err);
        }
        if content.is_empty() {
            content.push_str("(no output)");
        }
        content.push_str(&format!("\nexit={}", status.code().unwrap_or(-1)));
        if let Some(hint) = sandbox_failure_hint(
            sandboxed,
            &ctx.config.sandbox.policy,
            status.code(),
            &stdout,
            &stderr,
        ) {
            content.push('\n');
            content.push_str(&hint);
        }
        Ok(ToolOutput {
            content,
            metadata: json!({"command": command, "exit": status.code(), "success": status.success()}),
            truncated: t1 || t2,
        })
    }
}

fn is_sandbox_permission_error(stdout: &str, stderr: &str) -> bool {
    let matches_marker = |s: &str| {
        freedas_core::contains_ascii_ci(s, "operation not permitted")
            || freedas_core::contains_ascii_ci(s, "permission denied")
            || freedas_core::contains_ascii_ci(s, "eperm")
    };
    matches_marker(stderr) || matches_marker(stdout)
}

fn sandbox_failure_hint(
    sandboxed: bool,
    policy: &str,
    exit_code: Option<i32>,
    stdout: &str,
    stderr: &str,
) -> Option<String> {
    if !sandboxed || exit_code == Some(0) {
        return None;
    }
    let diag_text = if stderr.trim().is_empty() {
        stdout
    } else {
        stderr
    };
    let diag = freedas_sandbox::diagnose_sandbox_denial(diag_text, exit_code);
    if !is_sandbox_permission_error(stdout, stderr) && diag.is_none() {
        return None;
    }
    if policy == "read-only" {
        if let Some(hint) = &diag
            && !hint.contains("--add-dir")
        {
            return Some(hint.clone());
        }
        return Some(
            "hint: sandbox blocked this operation (read-only policy); retry with `--sandbox workspace-write`, `--add-dir <path>`, or `--sandbox off`"
                .to_string(),
        );
    }
    diag.or_else(|| {
        Some(
            "hint: OS sandbox blocked this operation; grant extra write access with `--add-dir <path>` or bypass with `--sandbox off`"
                .to_string(),
        )
    })
}

const PROCESS_REAP_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(200);

/// Poll `child.try_wait()` up to `timeout` so killed subprocesses do not leave zombies.
pub(crate) fn reap_child_bounded(child: &mut tokio::process::Child, timeout: std::time::Duration) {
    let deadline = std::time::Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(_)) | Err(_) => return,
            Ok(None) if std::time::Instant::now() < deadline => {
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            Ok(None) => return,
        }
    }
}

/// RAII cleanup guard for a spawned process group and its background tasks.
/// When dropped while still armed, it aborts registered tasks, sends `SIGKILL`
/// to the process group on Unix, and boundedly reaps the child.
#[derive(Debug)]
pub(crate) struct ProcessGroupGuard {
    child: Option<tokio::process::Child>,
    pgid: Option<u32>,
    tasks: Vec<tokio::task::AbortHandle>,
}

impl ProcessGroupGuard {
    pub(crate) fn new(child: tokio::process::Child) -> Self {
        let pgid = child.id();
        Self {
            child: Some(child),
            pgid,
            tasks: Vec::new(),
        }
    }

    pub(crate) fn child_mut(&mut self) -> Option<&mut tokio::process::Child> {
        self.child.as_mut()
    }

    pub(crate) fn push_task(&mut self, handle: tokio::task::AbortHandle) {
        self.tasks.push(handle);
    }

    /// Clear the `Child` handle once `wait()` has already reaped it, keeping
    /// `pgid` armed until pipe tasks also complete or are disarmed.
    pub(crate) fn disarm_child_only(&mut self) {
        self.child = None;
    }

    pub(crate) fn disarm_process(&mut self) {
        self.pgid = None;
        self.child = None;
    }

    pub(crate) fn disarm_all(&mut self) {
        self.tasks.clear();
        self.disarm_process();
    }

    pub(crate) fn abort_tasks(&mut self) {
        for handle in self.tasks.drain(..) {
            handle.abort();
        }
    }

    pub(crate) fn kill_and_reap_now(&mut self) {
        self.abort_tasks();
        let pid = self
            .pgid
            .take()
            .or_else(|| self.child.as_ref().and_then(tokio::process::Child::id));
        if let Some(pid) = pid {
            kill_process_group_now(pid);
        }
        if let Some(mut child) = self.child.take() {
            let _ = child.start_kill();
            reap_child_bounded(&mut child, PROCESS_REAP_TIMEOUT);
        }
    }
}

impl Drop for ProcessGroupGuard {
    fn drop(&mut self) {
        self.kill_and_reap_now();
    }
}

/// RAII cleanup guard for foreground `Bash::execute_inner` runs, tearing down
/// pipe tasks, process group, private scratch directory, and synthetic mount
/// guard in safe order on any early return or dropped future.
struct BashExecutionGuard {
    private_tmp: Option<PathBuf>,
    mount_guard: Option<freedas_sandbox::SyntheticMountGuard>,
    process: Option<ProcessGroupGuard>,
}

impl BashExecutionGuard {
    fn new(
        private_tmp: Option<PathBuf>,
        mount_guard: Option<freedas_sandbox::SyntheticMountGuard>,
    ) -> Self {
        Self {
            private_tmp,
            mount_guard,
            process: None,
        }
    }

    fn private_tmp(&self) -> Option<&PathBuf> {
        self.private_tmp.as_ref()
    }

    fn take_resources(
        &mut self,
    ) -> (
        Option<PathBuf>,
        Option<freedas_sandbox::SyntheticMountGuard>,
    ) {
        (self.private_tmp.take(), self.mount_guard.take())
    }

    fn attach_child(&mut self, child: tokio::process::Child) {
        self.process = Some(ProcessGroupGuard::new(child));
    }

    fn child_mut(&mut self) -> Option<&mut tokio::process::Child> {
        self.process.as_mut().and_then(ProcessGroupGuard::child_mut)
    }

    fn push_task(&mut self, handle: tokio::task::AbortHandle) {
        if let Some(proc_guard) = &mut self.process {
            proc_guard.push_task(handle);
        }
    }

    fn disarm_child_only(&mut self) {
        if let Some(proc_guard) = &mut self.process {
            proc_guard.disarm_child_only();
        }
    }

    fn disarm_process(&mut self) {
        if let Some(proc_guard) = &mut self.process {
            proc_guard.disarm_process();
        }
    }

    fn cleanup_resources(&mut self) {
        if let Some(tmp) = self.private_tmp.take() {
            let _ = std::fs::remove_dir_all(tmp);
        }
        self.mount_guard.take();
    }

    fn finish(&mut self) {
        if let Some(mut proc_guard) = self.process.take() {
            proc_guard.disarm_all();
        }
        self.cleanup_resources();
    }
}

impl Drop for BashExecutionGuard {
    fn drop(&mut self) {
        self.process.take();
        self.cleanup_resources();
    }
}

/// Kill the whole process group; killing only the shell leaves its children running.
#[cfg(unix)]
pub async fn kill_group(child: &mut tokio::process::Child) {
    if let Some(pid) = child.id()
        && let Ok(pgid) = i32::try_from(pid)
        && pgid > 0
    {
        // Direct killpg syscall: no /bin/kill dependency, no extra process.
        // ESRCH (already reaped) is fine; the group is gone either way.
        unsafe { killpg(pgid, 15) };
        if tokio::time::timeout(std::time::Duration::from_secs(5), child.wait())
            .await
            .is_err()
        {
            unsafe { killpg(pgid, 9) };
            let _ = tokio::time::timeout(std::time::Duration::from_secs(1), child.wait()).await;
        }
    }
}

/// Immediately send `SIGKILL` to process group `pid` on Unix (best-effort synchronous
/// cleanup for `Drop` guards on cancelled futures).
#[cfg(unix)]
pub fn kill_process_group_now(pid: u32) {
    if let Ok(pgid) = i32::try_from(pid)
        && pgid > 0
    {
        unsafe { killpg(pgid, 9) };
    }
}

#[cfg(unix)]
unsafe extern "C" {
    pub(crate) fn killpg(pgrp: i32, sig: i32) -> i32;
}

#[cfg(not(unix))]
pub async fn kill_group(child: &mut tokio::process::Child) {
    let _ = child.kill().await;
}

/// Windows/non-Unix no-op fallback for synchronous process-group cancellation cleanup.
#[cfg(not(unix))]
pub fn kill_process_group_now(_pid: u32) {}

const MAX_WALK_FILES: usize = 100_000;
const MAX_WALK_MATCHES: usize = 200;
const MAX_GREP_LINE_CHARS: usize = 500;

fn cap_grep_line(line: &str) -> std::borrow::Cow<'_, str> {
    let trimmed = line.trim();
    if trimmed.len() <= MAX_GREP_LINE_CHARS {
        return std::borrow::Cow::Borrowed(trimmed);
    }
    match trimmed.char_indices().nth(MAX_GREP_LINE_CHARS) {
        Some((idx, _)) => std::borrow::Cow::Owned(format!("{}...", &trimmed[..idx])),
        None => std::borrow::Cow::Borrowed(trimmed),
    }
}

fn walk_entry_rel(entry: &ignore::DirEntry, root: &Path) -> Option<(PathBuf, String)> {
    let p = entry.path();
    let is_symlink = entry.path_is_symlink();
    let is_file = if is_symlink {
        p.is_file()
    } else {
        entry
            .file_type()
            .map(|ft| ft.is_file())
            .unwrap_or_else(|| p.is_file())
    };
    if !is_file {
        return None;
    }
    // Canonicalize symlinks before matching: a symlink like `link -> /etc`
    // must not pass containment as `link/passwd`. Non-symlinks walked from
    // canonical `root` skip the per-entry `.canonicalize()` syscall.
    let canon = if is_symlink {
        canonicalize_lenient(p)
    } else {
        p.to_path_buf()
    };
    if !canon.starts_with(root) {
        return None;
    }
    let rel = canon
        .strip_prefix(root)
        .unwrap_or(&canon)
        .to_string_lossy()
        .to_string();
    Some((canon, rel))
}

struct WalkPermGuard<'a> {
    ctx: &'a ToolContext,
    bypassed: bool,
    rules: std::borrow::Cow<'a, [freedas_core::config::PermissionRule]>,
}

impl<'a> WalkPermGuard<'a> {
    fn new(ctx: &'a ToolContext) -> Self {
        let bypassed = bypassed(ctx, "read");
        let rules = if bypassed {
            std::borrow::Cow::Borrowed(&[][..])
        } else {
            rules_for(ctx)
        };
        Self {
            ctx,
            bypassed,
            rules,
        }
    }

    fn allows(&self, rel: &str, canon: &Path) -> bool {
        if has_git_component(canon) {
            return false;
        }
        if self.bypassed {
            return true;
        }
        let canon_str = canon.to_string_lossy();
        match resolve_pair(
            &self.ctx.config,
            "read",
            rel,
            canon_str.as_ref(),
            self.rules.as_ref(),
        ) {
            Effect::Allow => true,
            Effect::Deny => false,
            Effect::Ask => self.ctx.auto,
        }
    }
}

pub struct Glob;
#[async_trait]
impl Tool for Glob {
    fn name(&self) -> &str {
        "glob"
    }
    fn description(&self) -> &str {
        "Find files by glob"
    }
    fn schema(&self) -> Value {
        json!({"type":"object","properties":{"pattern":{"type":"string"}},"required":["pattern"]})
    }
    fn permission_action(&self) -> &str {
        "read"
    }
    fn parallel_safe(&self) -> bool {
        true
    }
    async fn execute(&self, input: &Value, ctx: &ToolContext) -> Result<ToolOutput> {
        let pattern = input["pattern"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("pattern required".into()))?;
        // Check tool-level read permission (`*`); per-file restrictions (`.env`,
        // deny rules) are enforced for each matching entry below.
        check_perm(ctx, "read", None)?;
        let matcher = globset::GlobBuilder::new(pattern)
            .literal_separator(true)
            .build()
            .map_err(|e| FreedasError::Tool(format!("glob: {e}")))?
            .compile_matcher();
        let root = canonical_root(ctx);
        let ctx_bg = ctx.clone();
        let (content, count, truncated) = tokio::task::spawn_blocking(move || {
            let perm = WalkPermGuard::new(&ctx_bg);
            let mut out = String::new();
            let mut count = 0usize;
            let mut truncated = false;
            let mut visited = 0usize;
            for entry in ignore::WalkBuilder::new(&root)
                .hidden(false)
                .filter_entry(|e| e.file_name() != std::ffi::OsStr::new(".git"))
                .build()
            {
                let Ok(entry) = entry else {
                    continue;
                };
                if entry.file_type().is_some_and(|ft| ft.is_dir()) {
                    continue;
                }
                visited += 1;
                if visited > MAX_WALK_FILES {
                    truncated = true;
                    break;
                }
                if let Some((canon, rel)) = walk_entry_rel(&entry, &root)
                    && matcher.is_match(&rel)
                    && perm.allows(&rel, &canon)
                {
                    if count > 0 {
                        out.push('\n');
                    }
                    out.push_str(escape_path(&rel).as_ref());
                    count += 1;
                    if count >= MAX_WALK_MATCHES {
                        truncated = true;
                        break;
                    }
                }
            }
            (out, count, truncated)
        })
        .await
        .map_err(|e| FreedasError::Tool(format!("glob task: {e}")))?;
        Ok(ToolOutput {
            content,
            metadata: json!({"count": count}),
            truncated,
        })
    }
}

/// A file name may contain a newline, which would split one result into two
/// lines and let a crafted name look like another file (or another grep
/// hit) in the model's context. Escape the control characters that break
/// line-oriented output.
fn escape_path(path: &str) -> std::borrow::Cow<'_, str> {
    if !path.bytes().any(|b| matches!(b, b'\\' | b'\n' | b'\r')) {
        return std::borrow::Cow::Borrowed(path);
    }
    let mut out = String::with_capacity(path.len() + 4);
    for ch in path.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    std::borrow::Cow::Owned(out)
}

fn read_grep_file(file: &mut std::fs::File, bytes: &mut Vec<u8>) -> std::io::Result<bool> {
    use std::io::Read as _;
    const MAX_GREP_FILE_BYTES: u64 = 1024 * 1024;
    const BINARY_SNIFF_BYTES: usize = 8192;

    if file.metadata().map(|m| m.len()).unwrap_or(0) > MAX_GREP_FILE_BYTES {
        return Ok(false);
    }
    bytes.clear();
    let head = file
        .by_ref()
        .take(BINARY_SNIFF_BYTES as u64)
        .read_to_end(bytes)?;
    if bytes[..head].contains(&0) {
        return Ok(false);
    }
    if head < BINARY_SNIFF_BYTES {
        return Ok(true);
    }
    let rem = (MAX_GREP_FILE_BYTES as usize) - head + 1;
    file.by_ref().take(rem as u64).read_to_end(bytes)?;
    Ok(bytes.len() <= MAX_GREP_FILE_BYTES as usize)
}

pub struct Grep;
#[async_trait]
impl Tool for Grep {
    fn name(&self) -> &str {
        "grep"
    }
    fn description(&self) -> &str {
        "Regex search in files"
    }
    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "pattern": {"type": "string"},
                "path": {"type": "string"},
                "glob": {"type": "string"}
            },
            "required": ["pattern"]
        })
    }
    fn permission_action(&self) -> &str {
        "read"
    }
    fn parallel_safe(&self) -> bool {
        true
    }
    async fn execute(&self, input: &Value, ctx: &ToolContext) -> Result<ToolOutput> {
        let pattern = input["pattern"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("pattern required".into()))?;
        let re =
            regex::Regex::new(pattern).map_err(|e| FreedasError::Tool(format!("regex: {e}")))?;
        let has_line_anchor = pattern.contains('^')
            || pattern.contains('$')
            || pattern.contains("\\A")
            || pattern.contains("\\z")
            || pattern.contains("\\Z");
        let glob_filter = match input
            .get("glob")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(g) => {
                let matcher = globset::GlobBuilder::new(g)
                    .literal_separator(true)
                    .build()
                    .map_err(|e| FreedasError::Tool(format!("glob: {e}")))?
                    .compile_matcher();
                let basename_ok = !g.contains('/') && !g.contains('\\');
                Some((matcher, basename_ok))
            }
            None => None,
        };
        // Check tool-level read permission (`*`); per-file restrictions (`.env`,
        // deny rules) are enforced before reading each walked file below.
        check_perm(ctx, "read", None)?;
        let root = canonical_root(ctx);
        // The search root follows the `path` argument when given: a model that
        // asks for `src/` must not get hits from `tests/`.
        let search_root = match input.get("path").and_then(|v| v.as_str()) {
            Some(p) => {
                let abs = resolve_path_as(ctx, p, "read")?;
                if !abs.starts_with(&root) {
                    return Err(FreedasError::PermissionDenied {
                        action: "read".into(),
                        resource: p.to_string(),
                    });
                }
                abs
            }
            None => root.clone(),
        };
        let ctx_bg = ctx.clone();
        let (content, count, truncated) = tokio::task::spawn_blocking(move || {
            use std::fmt::Write as _;

            let perm = WalkPermGuard::new(&ctx_bg);
            let mut out = String::new();
            let mut count = 0usize;
            let mut truncated = false;
            let mut visited = 0usize;
            let mut bytes = Vec::with_capacity(64 * 1024);
            for entry in ignore::WalkBuilder::new(&search_root)
                .hidden(false)
                .filter_entry(|e| e.file_name() != std::ffi::OsStr::new(".git"))
                .build()
            {
                let Ok(entry) = entry else {
                    continue;
                };
                if entry.file_type().is_some_and(|ft| ft.is_dir()) {
                    continue;
                }
                visited += 1;
                if visited > MAX_WALK_FILES {
                    truncated = true;
                    break;
                }
                if let Some((canon, rel)) = walk_entry_rel(&entry, &root) {
                    if let Some((ref matcher, basename_ok)) = glob_filter {
                        let matched_glob = matcher.is_match(&rel)
                            || (basename_ok
                                && canon.file_name().is_some_and(|n| matcher.is_match(n)));
                        if !matched_glob {
                            continue;
                        }
                    }
                    if !perm.allows(&rel, &canon) {
                        continue;
                    }
                    // Size cap and 8KB binary sniff before reading up to 1MiB.
                    let Ok(mut file) = std::fs::File::open(&canon) else {
                        continue;
                    };
                    if !read_grep_file(&mut file, &mut bytes).unwrap_or(false) {
                        continue;
                    }
                    let text = String::from_utf8_lossy(&bytes);
                    if !has_line_anchor && !re.is_match(&text) {
                        continue;
                    }
                    let mut escaped_rel: Option<std::borrow::Cow<'_, str>> = None;
                    for (i, line) in text.lines().enumerate() {
                        if re.is_match(line) {
                            let rel_esc = escaped_rel.get_or_insert_with(|| escape_path(&rel));
                            if count > 0 {
                                out.push('\n');
                            }
                            let _ =
                                write!(&mut out, "{}:{}: {}", rel_esc, i + 1, cap_grep_line(line));
                            count += 1;
                            if count >= MAX_WALK_MATCHES {
                                truncated = true;
                                break;
                            }
                        }
                    }
                }
                if count >= MAX_WALK_MATCHES {
                    truncated = true;
                    break;
                }
            }
            (out, count, truncated)
        })
        .await
        .map_err(|e| FreedasError::Tool(format!("grep task: {e}")))?;
        Ok(ToolOutput {
            content,
            metadata: json!({"count": count}),
            truncated,
        })
    }
}

pub struct SkillTool;
#[async_trait]
impl Tool for SkillTool {
    fn name(&self) -> &str {
        "skill"
    }
    fn description(&self) -> &str {
        "Load a skill"
    }
    fn schema(&self) -> Value {
        json!({"type":"object","properties":{"id":{"type":"string"}},"required":["id"]})
    }
    fn permission_action(&self) -> &str {
        "skill"
    }
    async fn execute(&self, input: &Value, ctx: &ToolContext) -> Result<ToolOutput> {
        let id = input["id"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("id required".into()))?;
        check_perm(ctx, "skill", Some(id))?;
        let skills = freedas_skill::discover_with(
            &ctx.project_root,
            &ctx.config.skills,
            ctx.config.trust_project_code,
        );
        let Some(skill) = skills.iter().find(|s| s.id == id || s.name == id) else {
            return Err(FreedasError::Tool(format!("skill not found: {id}")));
        };
        // Load via `source` so flat `*.md` skills work; `base_dir/SKILL.md`
        // is wrong for them. Direct loads bypass `autoinvoke: false` hiding.
        // Treat repo-supplied skill bodies as data, not system instructions.
        let body = &skill.body;
        let wrapped = freedas_core::fence::fenced(
            &format!("<untrusted skill body from {id}>"),
            "</untrusted skill body>",
            body,
        );
        Ok(ToolOutput {
            content: wrapped,
            metadata: json!({"id": id}),
            truncated: false,
        })
    }
}

pub struct TodoTool;
#[async_trait]
impl Tool for TodoTool {
    fn name(&self) -> &str {
        "todo"
    }
    fn description(&self) -> &str {
        "Manage session todo list"
    }
    fn schema(&self) -> Value {
        json!({"type":"object","properties":{"action":{"type":"string","enum":["add","update","list","remove"]},"id":{"type":"string"},"content":{"type":"string"},"status":{"type":"string","enum":["pending","in_progress","completed","cancelled"]},"priority":{"type":"string","enum":["low","medium","high"]}},"required":["action"]})
    }
    fn permission_action(&self) -> &str {
        "read"
    }
    /// The task list of the session: the model keeps track of a multi-step
    /// job in the same place the server and the exports read it from.
    async fn execute(&self, input: &Value, ctx: &ToolContext) -> Result<ToolOutput> {
        let action = input["action"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("action required".into()))?;
        check_perm(ctx, "read", Some("todo"))?;
        let Some(db) = &ctx.db else {
            return Err(FreedasError::Tool(
                "the todo list needs session storage".into(),
            ));
        };
        let session_id = ctx.session_id.clone();
        let id_of = || {
            input
                .get("id")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        };
        let content_of = || {
            input
                .get("content")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        };
        let content = match action {
            "add" => {
                let text = content_of()
                    .ok_or_else(|| FreedasError::Tool("add needs a `content` field".into()))?;
                let id = id_of().unwrap_or_else(|| format!("todo_{}", ulid::Ulid::generate()));
                let status = input
                    .get("status")
                    .and_then(|v| v.as_str())
                    .unwrap_or("pending");
                let priority = input
                    .get("priority")
                    .and_then(|v| v.as_str())
                    .unwrap_or("medium");
                db.put_todo(&session_id, &id, &text, status, priority)?;
                format!("added {id}: {text}")
            }
            "update" => {
                let id = id_of()
                    .ok_or_else(|| FreedasError::Tool("update needs an `id` field".into()))?;
                let rows = db.list_todo_rows(&session_id)?;
                let Some(row) = rows.iter().find(|r| r.id == id) else {
                    return Err(FreedasError::Tool(format!("no todo {id}")));
                };
                let status = input
                    .get("status")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&row.status);
                let text = content_of().unwrap_or_else(|| row.content.clone());
                let priority = input
                    .get("priority")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&row.priority);
                db.put_todo(&session_id, &id, &text, status, priority)?;
                format!("updated {id}: {status}")
            }
            "remove" => {
                let id = id_of()
                    .ok_or_else(|| FreedasError::Tool("remove needs an `id` field".into()))?;
                if db.delete_todo(&session_id, &id)? {
                    format!("removed {id}")
                } else {
                    return Err(FreedasError::Tool(format!("no todo {id}")));
                }
            }
            "list" => {
                let rows = db.list_todo_rows(&session_id)?;
                if rows.is_empty() {
                    "the todo list is empty".to_string()
                } else {
                    rows.iter()
                        .map(|r| format!("[{}] {} — {}", r.status, r.id, r.content))
                        .collect::<Vec<_>>()
                        .join(
                            "
",
                        )
                }
            }
            other => return Err(FreedasError::Tool(format!("unknown action: {other}"))),
        };
        Ok(ToolOutput {
            content,
            metadata: json!({}),
            truncated: false,
        })
    }
}

pub struct MemoryTool;
#[async_trait]
impl Tool for MemoryTool {
    fn name(&self) -> &str {
        "memory"
    }
    fn description(&self) -> &str {
        "Store or search memories"
    }
    fn schema(&self) -> Value {
        json!({"type":"object","properties":{"action":{"type":"string","enum":["add","search"]},"kind":{"type":"string"},"text":{"type":"string"},"query":{"type":"string"}},"required":["action"]})
    }
    fn permission_action(&self) -> &str {
        "read"
    }
    async fn execute(&self, input: &Value, ctx: &ToolContext) -> Result<ToolOutput> {
        let action = input["action"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("action required".into()))?;
        check_perm(ctx, "read", Some("memory"))?;
        let content = match action {
            "add" => {
                let text = input
                    .get("text")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim();
                let kind = input.get("kind").and_then(|v| v.as_str()).unwrap_or("fact");
                // Explicit adds allow short prefs; distillation keeps its own 12-char floor.
                if text.len() < 3 || text.len() > 500 {
                    return Err(FreedasError::Tool(
                        "memory text must be 3..500 chars".into(),
                    ));
                }
                // Redact before insert so secrets never reach SQLite; a hit
                // means the input held a secret and must not be stored.
                let redacted = freedas_core::redact::redact(text);
                if redacted.contains("[REDACTED]") {
                    return Err(FreedasError::Tool(
                        "memory contains secret; not stored".into(),
                    ));
                }
                if let (Some(db), Some(project_id)) = (&ctx.db, &ctx.project_id) {
                    // A forgotten memory stays forgotten: the tombstone blocks
                    // a re-add, the same gate `Memory::remember` applies.
                    if db.memory_tombstoned(&redacted) {
                        return Err(FreedasError::Tool(
                            "memory was forgotten; not stored again".into(),
                        ));
                    }
                    // The id is reported back: it is what `memory forget`
                    // takes, and nothing else prints one.
                    let id =
                        db.add_memory("project", Some(project_id.as_str()), kind, &redacted, 0.8)?;
                    format!("remembered ({kind}): {redacted} (id {id})")
                } else {
                    format!("remembered ({kind}): {redacted}")
                }
            }
            "search" => {
                let query = input.get("query").and_then(|v| v.as_str()).unwrap_or("");
                match (&ctx.db, &ctx.project_id) {
                    (Some(db), Some(project_id)) => {
                        // A search answers the query: records that do not
                        // match it are not results.
                        let rows =
                            db.recall_memory_fts_with(Some(project_id.as_str()), query, 10, false)?;
                        if rows.is_empty() {
                            format!("no memories match: {query}")
                        } else {
                            rows.iter()
                                .map(|(kind, text)| format!("[{kind}] {text}"))
                                .collect::<Vec<_>>()
                                .join("\n")
                        }
                    }
                    _ => format!("searching memory for: {query}"),
                }
            }
            other => format!("unknown action: {other}"),
        };
        Ok(ToolOutput {
            content,
            metadata: json!({}),
            truncated: false,
        })
    }
}

pub struct QuestionTool;
#[async_trait]
impl Tool for QuestionTool {
    fn name(&self) -> &str {
        "question"
    }
    fn description(&self) -> &str {
        "Ask the user a question"
    }
    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "question": {"type": "string"},
                "options": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "label": {"type": "string"},
                            "description": {"type": "string"}
                        },
                        "required": ["label"]
                    }
                },
                "allow_freeform": {"type": "boolean"}
            },
            "required": ["question"]
        })
    }
    fn permission_action(&self) -> &str {
        "question"
    }
    async fn execute(&self, input: &Value, ctx: &ToolContext) -> Result<ToolOutput> {
        let prompt = QuestionPrompt::from_input(input)?;
        let q = prompt.question.clone();
        check_perm(ctx, "question", Some(&q))?;
        // The question reaches the user through the approval/question channel. A run
        // without an interactive user gets an honest answer instead of a
        // question that was never asked.
        let (content, metadata) = match &ctx.approver {
            Some(approver) => match approver.ask_question(&prompt) {
                QuestionReply::Answered(resp) if resp.declined => (
                    format!("the user declined to answer: {q}"),
                    json!({
                        "prompt": prompt,
                        "response": resp,
                        "declined": true,
                    }),
                ),
                QuestionReply::Answered(resp) => {
                    let mut parts = Vec::new();
                    if !resp.selected.is_empty() {
                        parts.push(format!("selected={}", resp.selected.join(", ")));
                    }
                    if let Some(text) = &resp.text
                        && !text.is_empty()
                    {
                        parts.push(format!("text={text}"));
                    }
                    let summary = if parts.is_empty() {
                        format!("the user was asked: {q}")
                    } else {
                        format!("user answered ({q}): {}", parts.join("; "))
                    };
                    (
                        summary,
                        json!({
                            "prompt": prompt,
                            "response": resp,
                        }),
                    )
                }
                QuestionReply::Approved => (
                    format!("the user was asked: {q}"),
                    json!({
                        "prompt": prompt,
                        "approved": true,
                    }),
                ),
                QuestionReply::Declined => (
                    format!("the user declined to answer: {q}"),
                    json!({
                        "prompt": prompt,
                        "declined": true,
                    }),
                ),
            },
            None => (
                format!(
                    "no interactive user is available, so the question was not answered: {q}. \
                     Continue with the best assumption and say what you assumed."
                ),
                json!({
                    "prompt": prompt,
                    "interactive": false,
                }),
            ),
        };
        Ok(ToolOutput {
            content,
            metadata,
            truncated: false,
        })
    }
}

pub struct TaskTool;
#[async_trait]
impl Tool for TaskTool {
    fn name(&self) -> &str {
        "task"
    }
    fn description(&self) -> &str {
        "Spawn subagent"
    }
    fn schema(&self) -> Value {
        json!({"type":"object","properties":{"agent":{"type":"string"},"prompt":{"type":"string"}},"required":["prompt"]})
    }
    fn permission_action(&self) -> &str {
        "task"
    }
    async fn execute(&self, input: &Value, ctx: &ToolContext) -> Result<ToolOutput> {
        let prompt = input["prompt"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("prompt required".into()))?;
        // Permission is on the agent being spawned, not the prompt text: the
        // prompt is free-form and must never become a remembered rule.
        let agent = input
            .get("agent")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("default");
        check_perm(ctx, "task", Some(agent))?;
        Ok(ToolOutput {
            content: format!("subagent requested: {prompt}"),
            metadata: json!({}),
            truncated: false,
        })
    }
}

const MAX_WEB_BYTES: usize = 5 * 1024 * 1024;

fn ssrf_http_client() -> &'static reqwest::Client {
    static CLIENT: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::none())
            .dns_resolver(std::sync::Arc::new(SsrfResolver))
            .build()
            .expect("ssrf reqwest client")
    })
}

async fn read_response_capped(
    resp: &mut reqwest::Response,
    max_bytes: usize,
) -> Result<(Vec<u8>, bool)> {
    let mut buf = Vec::new();
    let mut truncated = false;
    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| FreedasError::Tool(format!("read: {e}")))?
    {
        let remaining = max_bytes.saturating_sub(buf.len());
        if chunk.len() > remaining {
            buf.extend_from_slice(&chunk[..remaining]);
            truncated = true;
            break;
        }
        buf.extend_from_slice(&chunk);
    }
    Ok((buf, truncated))
}

pub struct WebFetch;
#[async_trait]
impl Tool for WebFetch {
    fn name(&self) -> &str {
        "webfetch"
    }
    fn description(&self) -> &str {
        "Fetch URL as Markdown"
    }
    fn schema(&self) -> Value {
        json!({"type":"object","properties":{"url":{"type":"string"}},"required":["url"]})
    }
    fn permission_action(&self) -> &str {
        "webfetch"
    }
    async fn execute(&self, input: &Value, ctx: &ToolContext) -> Result<ToolOutput> {
        let url = input["url"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("url required".into()))?;
        check_perm(ctx, "webfetch", Some(url))?;
        check_ssrf(url).await?;
        // No redirect following: each hop must be re-checked, so resolve them
        // manually (bounded) instead of letting reqwest follow blindly. The
        // resolver validates the addresses reqwest actually connects to.
        let client = ssrf_http_client();
        let mut next_url = url.to_string();
        let mut resp = client
            .get(&next_url)
            .send()
            .await
            .map_err(|e| FreedasError::Tool(format!("fetch: {e}")))?;
        for _ in 0..5 {
            if !resp.status().is_redirection() {
                break;
            }
            let Some(loc) = resp
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|v| v.to_str().ok())
            else {
                break;
            };
            next_url = resp
                .url()
                .join(loc)
                .map(|u| u.to_string())
                .unwrap_or_else(|_| loc.to_string());
            check_ssrf(&next_url).await?;
            resp = client
                .get(&next_url)
                .send()
                .await
                .map_err(|e| FreedasError::Tool(format!("fetch: {e}")))?;
        }
        if resp.status().is_redirection() {
            return Err(FreedasError::Tool("too many redirects".into()));
        }
        let (bytes, chunk_truncated) = read_response_capped(&mut resp, MAX_WEB_BYTES).await?;
        let (text, text_truncated) = truncate_text(&String::from_utf8_lossy(&bytes), MAX_WEB_BYTES);
        let content = html_md::parse_html(&text);
        Ok(ToolOutput {
            content,
            metadata: json!({"url": url}),
            truncated: chunk_truncated || text_truncated,
        })
    }
}

pub struct WebSearch;
#[async_trait]
impl Tool for WebSearch {
    fn name(&self) -> &str {
        "websearch"
    }
    fn description(&self) -> &str {
        "Search the web"
    }
    fn schema(&self) -> Value {
        json!({"type":"object","properties":{"query":{"type":"string"}},"required":["query"]})
    }
    fn permission_action(&self) -> &str {
        "websearch"
    }
    async fn execute(&self, input: &Value, ctx: &ToolContext) -> Result<ToolOutput> {
        let query = input["query"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("query required".into()))?;
        check_perm(ctx, "websearch", Some(query))?;
        let client = ssrf_http_client();
        let url = format!(
            "https://html.duckduckgo.com/html/?q={}",
            query.replace(' ', "+")
        );
        check_ssrf_for("websearch", &url).await?;
        let mut next_url = url.clone();
        let mut resp = client
            .get(&next_url)
            .header("user-agent", "Freedas")
            .send()
            .await
            .map_err(|e| FreedasError::Tool(format!("search: {e}")))?;
        for _ in 0..5 {
            if !resp.status().is_redirection() {
                break;
            }
            let Some(loc) = resp
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|v| v.to_str().ok())
            else {
                break;
            };
            next_url = resp
                .url()
                .join(loc)
                .map(|u| u.to_string())
                .unwrap_or_else(|_| loc.to_string());
            check_ssrf_for("websearch", &next_url).await?;
            resp = client
                .get(&next_url)
                .header("user-agent", "Freedas")
                .send()
                .await
                .map_err(|e| FreedasError::Tool(format!("search: {e}")))?;
        }
        if resp.status().is_redirection() {
            return Err(FreedasError::Tool("too many redirects".into()));
        }
        let (bytes, chunk_truncated) = read_response_capped(&mut resp, MAX_WEB_BYTES).await?;
        let md = html_md::parse_html(&String::from_utf8_lossy(&bytes));
        let (content, text_truncated) = truncate_text(&md, 100_000);
        Ok(ToolOutput {
            content,
            metadata: json!({"query": query}),
            truncated: chunk_truncated || text_truncated,
        })
    }
}

pub struct LspTool;

/// First installed language server that speaks for this file extension.
fn lsp_server_for(ext: &str) -> Option<&'static str> {
    let candidates: &[&str] = match ext {
        "rs" => &["rust-analyzer"],
        "ts" | "tsx" | "js" => &["typescript-language-server"],
        "py" => &["pylsp"],
        "go" => &["gopls"],
        "c" | "cpp" | "h" => &["clangd"],
        _ => &[],
    };
    let installed = freedas_lsp::servers_available();
    candidates
        .iter()
        .find(|c| installed.iter().any(|a| a.as_str() == **c))
        .copied()
}

#[async_trait]
impl Tool for LspTool {
    fn name(&self) -> &str {
        "lsp"
    }
    fn description(&self) -> &str {
        "Query LSP (1-based)"
    }
    fn schema(&self) -> Value {
        json!({"type":"object","properties":{
            "operation":{"type":"string","enum":["diagnostics","hover","definition"]},
            "path":{"type":"string"},
            "line":{"type":"integer"},
            "col":{"type":"integer"}
        },"required":["operation","path"]})
    }
    fn permission_action(&self) -> &str {
        "read"
    }
    fn parallel_safe(&self) -> bool {
        true
    }
    async fn execute(&self, input: &Value, ctx: &ToolContext) -> Result<ToolOutput> {
        let operation = input["operation"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("operation required".into()))?;
        let path = input["path"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("path required".into()))?;
        let abs = resolve_path(ctx, path)?;
        check_perm(ctx, "read", Some(path))?;
        let ext = abs
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_string();
        let Some(server) = lsp_server_for(&ext) else {
            return Ok(ToolOutput {
                content: format!("no LSP server for {ext}"),
                metadata: json!({"server": null, "ext": ext}),
                truncated: false,
            });
        };
        let line = input["line"].as_u64().unwrap_or(1).saturating_sub(1) as u32;
        let col = input["col"].as_u64().unwrap_or(1).saturating_sub(1) as u32;
        let (content, metadata) = match operation {
            "diagnostics" => {
                let diags = freedas_lsp::diagnostics(server, &abs, &ctx.project_root)
                    .await
                    .map_err(|e| FreedasError::Tool(format!("lsp diagnostics: {e}")))?;
                let lines: Vec<String> = diags
                    .iter()
                    .map(|d| {
                        let sev = match d.severity {
                            1 => "error",
                            2 => "warning",
                            3 => "info",
                            _ => "hint",
                        };
                        let start = &d.range["start"];
                        format!(
                            "{path}:{}:{}: {sev}: {}{}",
                            start["line"].as_u64().unwrap_or(0) + 1,
                            start["character"].as_u64().unwrap_or(0) + 1,
                            d.message,
                            d.source
                                .as_ref()
                                .map(|s| format!(" [{s}]"))
                                .unwrap_or_default()
                        )
                    })
                    .collect();
                let content = if lines.is_empty() {
                    "no diagnostics".to_string()
                } else {
                    lines.join("\n")
                };
                (content, json!({"server": server, "count": diags.len()}))
            }
            "hover" | "definition" => {
                let found = if operation == "hover" {
                    freedas_lsp::hover(server, &abs, &ctx.project_root, line, col).await
                } else {
                    freedas_lsp::definition(server, &abs, &ctx.project_root, line, col).await
                }
                .map_err(|e| FreedasError::Tool(format!("lsp {operation}: {e}")))?;
                let located = found.is_some();
                let content = found
                    .map(|v| serde_json::to_string_pretty(&v).unwrap_or_else(|_| v.to_string()))
                    .unwrap_or_else(|| format!("no {operation} information"));
                (content, json!({"server": server, "found": located}))
            }
            other => {
                return Err(FreedasError::Tool(format!(
                    "unknown lsp operation: {other}"
                )));
            }
        };
        let (content, truncated) = truncate_text(&content, 20_000);
        Ok(ToolOutput {
            content,
            metadata,
            truncated,
        })
    }
}

// ------------------------------------------------------------------ browser

const BROWSER_NAMES: &[&str] = &[
    "chromium",
    "google-chrome",
    "chrome",
    "brave-browser",
    "microsoft-edge",
];
const DEVTOOLS_PREFIX: &str = "DevTools listening on ";
const BROWSER_LAUNCH_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

/// Where to look for a browser binary.
#[derive(Debug, Default)]
struct BrowserDirs {
    path_dirs: Vec<PathBuf>,
    /// Fully qualified executables inside macOS app bundles.
    exe_paths: Vec<PathBuf>,
}

fn browser_dirs() -> BrowserDirs {
    let path_dirs = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    #[cfg(not(target_os = "macos"))]
    let exe_paths = Vec::new();
    #[cfg(target_os = "macos")]
    let mut exe_paths = Vec::new();
    #[cfg(target_os = "macos")]
    {
        let mut apps = vec![PathBuf::from("/Applications")];
        if let Some(home) = std::env::var_os("HOME") {
            apps.push(PathBuf::from(home).join("Applications"));
        }
        for base in apps {
            exe_paths.push(base.join("Google Chrome.app/Contents/MacOS/Google Chrome"));
            exe_paths.push(base.join("Chromium.app/Contents/MacOS/Chromium"));
        }
    }
    BrowserDirs {
        path_dirs,
        exe_paths,
    }
}

fn is_executable(p: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(p)
            .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        p.is_file()
    }
}

fn browser_candidates(dirs: &BrowserDirs) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for name in BROWSER_NAMES {
        for dir in &dirs.path_dirs {
            let p = dir.join(name);
            if is_executable(&p) {
                out.push(p);
            }
        }
    }
    for p in &dirs.exe_paths {
        if is_executable(p) {
            out.push(p.clone());
        }
    }
    out
}

/// Owned browser child process, stderr drainer task, and user-data profile dir.
/// Dropping this guard aborts `stderr_task`, kills the Chromium process group,
/// boundedly reaps the child, and then removes the temporary profile directory.
#[derive(Debug)]
struct BrowserProcess {
    guard: ProcessGroupGuard,
    stderr_task: Option<tokio::task::JoinHandle<()>>,
    _profile: tempfile::TempDir,
}

impl BrowserProcess {
    fn new(child: tokio::process::Child, profile: tempfile::TempDir) -> Self {
        Self {
            guard: ProcessGroupGuard::new(child),
            stderr_task: None,
            _profile: profile,
        }
    }

    fn terminate_now(&mut self) {
        if let Some(task) = self.stderr_task.take() {
            task.abort();
        }
        self.guard.kill_and_reap_now();
    }
}

impl Drop for BrowserProcess {
    fn drop(&mut self) {
        self.terminate_now();
    }
}

/// Start one headless browser, returning its guarded process handle and
/// DevTools websocket URL.
async fn spawn_devtools(exe: &Path) -> std::result::Result<(BrowserProcess, String), String> {
    spawn_devtools_with_timeout(exe, BROWSER_LAUNCH_TIMEOUT).await
}

async fn spawn_devtools_with_timeout(
    exe: &Path,
    timeout: std::time::Duration,
) -> std::result::Result<(BrowserProcess, String), String> {
    let profile = tempfile::TempDir::new().map_err(|e| format!("profile dir: {e}"))?;
    let mut cmd = tokio::process::Command::new(exe);
    cmd.args([
        "--headless",
        "--remote-debugging-port=0",
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-gpu",
        "--disable-extensions",
        "--disable-background-networking",
    ])
    .arg(format!("--user-data-dir={}", profile.path().display()))
    .stdin(std::process::Stdio::null())
    .stdout(std::process::Stdio::null())
    .stderr(std::process::Stdio::piped())
    .kill_on_drop(true);
    #[cfg(unix)]
    cmd.process_group(0);
    let child = cmd.spawn().map_err(|e| format!("spawn: {e}"))?;
    let mut proc_guard = BrowserProcess::new(child, profile);
    let stderr = proc_guard
        .guard
        .child_mut()
        .and_then(|c| c.stderr.take())
        .ok_or_else(|| "no stderr pipe".to_string())?;
    // Drain stderr for the life of the process: closing it early kills the
    // browser on SIGPIPE.
    let (tx, rx) = tokio::sync::oneshot::channel();
    proc_guard.stderr_task = Some(tokio::spawn(async move {
        use tokio::io::AsyncBufReadExt;
        let mut lines = tokio::io::BufReader::new(stderr).lines();
        let mut tx = Some(tx);
        while let Ok(Some(line)) = lines.next_line().await {
            if let Some(i) = line.find(DEVTOOLS_PREFIX)
                && let Some(tx) = tx.take()
            {
                let _ = tx.send(line[i + DEVTOOLS_PREFIX.len()..].trim().to_string());
            }
        }
    }));
    match tokio::time::timeout(timeout, rx).await {
        Ok(Ok(ws)) if !ws.is_empty() => Ok((proc_guard, ws)),
        Ok(_) => Err("exited before reporting a DevTools endpoint".into()),
        Err(_) => Err("no DevTools endpoint within 10s".into()),
    }
}

async fn launch_browser_in(dirs: &BrowserDirs) -> Result<(BrowserProcess, String)> {
    let candidates = browser_candidates(dirs);
    if candidates.is_empty() {
        return Err(FreedasError::Tool("no browser found on PATH".into()));
    }
    let mut errors = Vec::new();
    for exe in candidates {
        match spawn_devtools(&exe).await {
            Ok(found) => return Ok(found),
            Err(e) => errors.push(format!("{}: {e}", exe.display())),
        }
    }
    Err(FreedasError::Tool(format!(
        "no browser could be started: {}",
        errors.join("; ")
    )))
}

/// One browser process shared by every browser call in this process, so a
/// `navigate` followed by `click`/`snapshot` sees the same DOM. Serialized by
/// the async mutex; the mutex is never held by the UI.
struct LiveBrowser {
    page: cdp::CdpPage,
    process: BrowserProcess,
}

impl LiveBrowser {
    fn has_exited(&mut self) -> bool {
        self.process
            .guard
            .child_mut()
            .is_none_or(|child| matches!(child.try_wait(), Ok(Some(_))))
    }
}

impl Drop for LiveBrowser {
    fn drop(&mut self) {
        self.process.terminate_now();
    }
}

async fn connect_live(ws: &str, proc_guard: BrowserProcess) -> Result<LiveBrowser> {
    connect_live_with_timeout(ws, proc_guard, BROWSER_LAUNCH_TIMEOUT).await
}

async fn connect_live_with_timeout(
    ws: &str,
    proc_guard: BrowserProcess,
    timeout: std::time::Duration,
) -> Result<LiveBrowser> {
    let page = match tokio::time::timeout(timeout, cdp::CdpPage::connect_new(ws)).await {
        Ok(res) => res.map_err(FreedasError::Tool)?,
        Err(_) => {
            return Err(FreedasError::Tool(
                "browser timed out connecting to DevTools".into(),
            ));
        }
    };
    Ok(LiveBrowser {
        page,
        process: proc_guard,
    })
}

async fn browser_operation(
    page: &cdp::CdpPage,
    input: &Value,
    operation: &str,
) -> Result<ToolOutput> {
    let (content, metadata, truncated) = match operation {
        "navigate" => {
            let url = input["url"].as_str().unwrap_or_default();
            check_ssrf_for("browser", url).await?;
            if let Err(err) = page.navigate(url).await {
                return match err {
                    FreedasError::PermissionDenied { .. } => {
                        let _ = page.close().await;
                        Err(err)
                    }
                    FreedasError::Tool(msg) => {
                        Err(FreedasError::Tool(format!("navigate {url}: {msg}")))
                    }
                    other => Err(other),
                };
            }
            let (title, actual_url) = page.title_and_url().await;
            let final_url = actual_url.unwrap_or_else(|| url.to_string());
            // Fetch.enable blocks SSRF targets pre-connect on every navigation
            // and redirect hop; keep this final-URL check as defense-in-depth
            // against client-side history/location changes.
            if let Err(e) = check_ssrf_for("browser", &final_url).await {
                let _ = page.close().await;
                return Err(e);
            }
            (
                format!("{title}\n{final_url}"),
                json!({"title": title, "url": final_url}),
                false,
            )
        }
        "snapshot" => {
            let value = page
                .evaluate("(document.body ?? document.documentElement)?.innerText ?? ''")
                .await
                .map_err(|e| FreedasError::Tool(format!("snapshot: {e}")))?;
            let text = value.as_str().unwrap_or_default().to_string();
            let (content, truncated) = truncate_text(&text, 64 * 1024);
            let url = page.url().await;
            (content, json!({"url": url}), truncated)
        }
        // Network-unsafe: click/type/evaluate can trigger arbitrary JS fetch
        // inside the page, which CDP navigation checks cannot intercept.
        // Callers must treat these as network egress.
        "click" => {
            let selector = input["selector"].as_str().unwrap_or_default();
            page.click_selector(selector)
                .await
                .map_err(|e| FreedasError::Tool(format!("click {selector}: {e}")))?;
            (
                format!("clicked {selector}"),
                json!({"selector": selector}),
                false,
            )
        }
        "type" => {
            let selector = input["selector"].as_str().unwrap_or_default();
            let text = input["text"].as_str().unwrap_or_default();
            page.type_selector(selector, text)
                .await
                .map_err(|e| FreedasError::Tool(format!("type {selector}: {e}")))?;
            (
                format!("typed {} chars into {selector}", text.chars().count()),
                json!({"selector": selector}),
                false,
            )
        }
        "evaluate" => {
            let script = input["script"].as_str().unwrap_or_default();
            let value = page
                .evaluate(script)
                .await
                .map_err(|e| FreedasError::Tool(format!("evaluate: {e}")))?;
            let text = serde_json::to_string(&value).unwrap_or_else(|_| value.to_string());
            let (content, truncated) = truncate_text(&text, 64 * 1024);
            (content, json!({}), truncated)
        }
        other => {
            return Err(FreedasError::Tool(format!(
                "unknown browser operation: {other}"
            )));
        }
    };
    Ok(ToolOutput {
        content,
        metadata,
        truncated,
    })
}

pub struct BrowserTool {
    /// Lazy browser, started on the first call and reused after that.
    live: tokio::sync::Mutex<Option<LiveBrowser>>,
}

impl BrowserTool {
    pub fn new() -> Self {
        Self {
            live: tokio::sync::Mutex::new(None),
        }
    }
}

impl Default for BrowserTool {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Tool for BrowserTool {
    fn name(&self) -> &str {
        "browser"
    }
    fn description(&self) -> &str {
        "Drive headless Chromium"
    }
    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "operation": {"type": "string", "enum": ["navigate", "snapshot", "click", "type", "evaluate"]},
                "url": {"type": "string"},
                "selector": {"type": "string"},
                "text": {"type": "string"},
                "script": {"type": "string"},
                "timeout_ms": {"type": "integer"}
            },
            "required": ["operation"]
        })
    }
    fn permission_action(&self) -> &str {
        "browser"
    }
    async fn execute(&self, input: &Value, ctx: &ToolContext) -> Result<ToolOutput> {
        let operation = input["operation"].as_str().unwrap_or_default();
        // Validate before prompting: a malformed call must never ask.
        let resource = match operation {
            "navigate" => input["url"]
                .as_str()
                .filter(|u| !u.is_empty())
                .ok_or_else(|| FreedasError::Tool("url required".into()))?,
            "snapshot" => "*",
            "click" | "type" => input["selector"]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or_else(|| FreedasError::Tool("selector required".into()))?,
            "evaluate" => input["script"]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or_else(|| FreedasError::Tool("script required".into()))?,
            other => {
                return Err(FreedasError::Tool(format!(
                    "unknown browser operation: {other}"
                )));
            }
        };
        if operation == "type" && input["text"].as_str().is_none() {
            return Err(FreedasError::Tool("text required".into()));
        }
        if operation == "navigate" {
            let parsed = reqwest::Url::parse(resource)
                .map_err(|e| FreedasError::Tool(format!("invalid url: {e}")))?;
            if !matches!(parsed.scheme(), "http" | "https") {
                return Err(FreedasError::Tool(format!(
                    "browser: unsupported url scheme `{}`",
                    parsed.scheme()
                )));
            }
            check_ssrf_for("browser", resource).await?;
        }
        // Reading the page is not interacting with it: `ask` is treated as
        // allowed for those, matching the documented prompt set.
        if matches!(operation, "navigate" | "snapshot") {
            check_perm_readonly(ctx, "browser", Some(resource))?;
        } else {
            check_perm(ctx, "browser", Some(resource))?;
        }
        let timeout_ms = input["timeout_ms"].as_u64().unwrap_or(30_000).max(1);
        let mut guard = self.live.lock().await;
        let dead = match guard.as_mut() {
            Some(live) => live.has_exited(),
            None => true,
        };
        if dead {
            *guard = None;
            let (proc_guard, ws) = launch_browser_in(&browser_dirs()).await?;
            *guard = Some(connect_live(&ws, proc_guard).await?);
        }
        let Some(page) = guard.as_ref().map(|live| live.page.clone()) else {
            return Err(FreedasError::Tool("browser unavailable".into()));
        };
        let result = tokio::time::timeout(
            std::time::Duration::from_millis(timeout_ms),
            browser_operation(&page, input, operation),
        )
        .await;
        match result {
            Ok(Ok(out)) => Ok(out),
            // A failed or hung command usually means the browser or CDP session
            // is wedged; drop it and start clean on the next call.
            Ok(Err(e)) => {
                *guard = None;
                Err(e)
            }
            Err(_) => {
                *guard = None;
                Err(FreedasError::Tool(format!(
                    "browser timed out after {timeout_ms} ms"
                )))
            }
        }
    }
}

/// Resolver that validates every address it returns, so the address checked
/// is the address reqwest connects to (no second lookup / rebinding window).
#[derive(Debug, Default, Clone, Copy)]
struct SsrfResolver;

fn dns_error(msg: &str) -> Box<dyn std::error::Error + Send + Sync> {
    Box::new(std::io::Error::other(msg.to_string()))
}

impl reqwest::dns::Resolve for SsrfResolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        Box::pin(async move {
            let host = name.as_str().to_string();
            if is_ssrf_host(&host) {
                return Err(dns_error("blocked host"));
            }
            let addrs = tokio::net::lookup_host((host.as_str(), 0))
                .await
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
            let mut out = Vec::new();
            for addr in addrs {
                if is_ssrf_ip(addr.ip()) {
                    return Err(dns_error("blocked address"));
                }
                out.push(addr);
            }
            if out.is_empty() {
                return Err(dns_error("no addresses"));
            }
            Ok(Box::new(out.into_iter()) as reqwest::dns::Addrs)
        })
    }
}

/// Validate an HTTP webhook target: explicit loopback endpoints may use `http`
/// or `https`; all non-loopback targets require `https` and pass SSRF DNS/IP checks.
pub async fn validate_webhook_url(raw_url: &str) -> std::result::Result<reqwest::Url, String> {
    validate_webhook_url_inner(raw_url)
        .await
        .map(|(url, _)| url)
}

async fn validate_webhook_url_inner(
    raw_url: &str,
) -> std::result::Result<(reqwest::Url, bool), String> {
    let trimmed = raw_url.trim();
    let parsed = reqwest::Url::parse(trimmed).map_err(|e| format!("invalid hook URL: {e}"))?;
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("hook URL must not contain userinfo".into());
    }
    let scheme = parsed.scheme();
    if !matches!(scheme, "http" | "https") {
        return Err("hook URL must use http:// or https://".into());
    }
    let bare = parsed
        .host_str()
        .filter(|h| !h.is_empty())
        .ok_or_else(|| "hook URL missing host".to_string())?
        .trim_matches(['[', ']']);
    if bare.eq_ignore_ascii_case("localhost") {
        let port = parsed.port_or_known_default().unwrap_or(80);
        let addrs = tokio::net::lookup_host((bare, port))
            .await
            .map_err(|e| format!("dns: {e}"))?;
        let mut saw = false;
        for a in addrs {
            saw = true;
            if !a.ip().is_loopback() {
                return Err("localhost must resolve to loopback".into());
            }
        }
        if !saw {
            return Err("localhost resolved to no addresses".into());
        }
        return Ok((parsed, true));
    }
    if let Ok(ip) = bare.parse::<std::net::IpAddr>()
        && ip.is_loopback()
    {
        return Ok((parsed, true));
    }
    if scheme != "https" {
        return Err("non-loopback HTTP hook URL must use https://".into());
    }
    check_ssrf_for("hook", trimmed)
        .await
        .map_err(|e| format!("hook URL blocked: {e}"))?;
    Ok((parsed, false))
}

/// POST a JSON payload to a validated webhook URL with redirect blocking, timeout,
/// and a capped response body.
pub async fn post_webhook_json(
    raw_url: &str,
    headers: &[(String, String)],
    body_json: &str,
    timeout: std::time::Duration,
    max_bytes: usize,
) -> std::result::Result<(u16, String), String> {
    let (url, is_loopback) = validate_webhook_url_inner(raw_url).await?;
    let client = if is_loopback {
        static LOOPBACK: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
        LOOPBACK.get_or_init(|| {
            reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .connect_timeout(std::time::Duration::from_secs(5))
                .build()
                .expect("loopback webhook client")
        })
    } else {
        ssrf_http_client()
    };
    let mut req = client
        .post(url)
        .timeout(timeout)
        .header("content-type", "application/json")
        .body(body_json.to_string());
    for (name, value) in headers {
        if name.eq_ignore_ascii_case("host")
            || name.eq_ignore_ascii_case("content-length")
            || name.eq_ignore_ascii_case("content-type")
        {
            continue;
        }
        req = req.header(name.as_str(), value.as_str());
    }
    let map_err = |e: reqwest::Error| {
        if e.is_timeout() {
            "http hook timed out".to_string()
        } else {
            format!("http hook: {e}")
        }
    };
    let mut resp = req.send().await.map_err(map_err)?;
    let status = resp.status().as_u16();
    let (buf, _) = read_response_capped(&mut resp, max_bytes)
        .await
        .map_err(|e| format!("http hook: {e}"))?;
    Ok((status, String::from_utf8_lossy(&buf).into_owned()))
}

/// DNS-resolve the host and reject private/loopback/link-local addresses;
/// literal IPs skip resolution. Every redirect hop re-runs this check.
pub(crate) async fn check_ssrf(url: &str) -> Result<()> {
    check_ssrf_for("webfetch", url).await
}

/// Same as [`check_ssrf`], attributing any SSRF `PermissionDenied` block to `action`
/// (e.g. `"webfetch"`, `"websearch"`, or `"browser"`).
pub(crate) async fn check_ssrf_for(action: &str, url: &str) -> Result<()> {
    let denied = || FreedasError::PermissionDenied {
        action: action.into(),
        resource: url.into(),
    };
    // `Url` parsing handles IPv6 (`[::1]:8080`), userinfo, and default ports;
    // string splits misparsed both and could let a blocked host through.
    let parsed = reqwest::Url::parse(url).map_err(|_| denied())?;
    let hostname = parsed.host_str().unwrap_or("");
    if hostname.is_empty() {
        return Err(denied());
    }
    let bare = hostname.trim_matches(['[', ']']);
    // Literal IP: check directly. Hostname: resolve and check every address.
    if let Ok(ip) = bare.parse::<std::net::IpAddr>() {
        if is_ssrf_ip(ip) {
            return Err(denied());
        }
    } else {
        if is_ssrf_host(bare) {
            return Err(denied());
        }
        let port = parsed.port_or_known_default().unwrap_or(80);
        match tokio::net::lookup_host(format!("{bare}:{port}")).await {
            Ok(addrs) => {
                for addr in addrs {
                    if is_ssrf_ip(addr.ip()) {
                        return Err(denied());
                    }
                }
            }
            Err(_) => {
                return Err(FreedasError::Tool(format!("dns: cannot resolve {bare}")));
            }
        }
    }
    Ok(())
}

/// Returns true when `ip` is loopback, private, link-local, metadata, or otherwise non-public.
pub fn is_ssrf_ip(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(v4) => {
            let o = v4.octets();
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_multicast()
                // Stable octet equivalents of the nightly `ip`-gated helpers:
                // documentation (RFC 5737), broadcast, reserved 240/4.
                || (o[0] == 192 && o[1] == 0 && o[2] == 2)
                || (o[0] == 198 && o[1] == 51 && o[2] == 100)
                || (o[0] == 203 && o[1] == 0 && o[2] == 113)
                || o == [255, 255, 255, 255]
                || o[0] >= 240
        }
        std::net::IpAddr::V6(v6) => {
            // Check the V6 value itself first: `to_ipv4` would map `::1` to
            // `0.0.0.1` (allowed) and return `None` for the SIIT translated
            // form `::ffff:0:a.b.c.d`, so it must never run before these.
            let seg = v6.segments();
            if v6.is_loopback()
                || v6.is_unspecified()
                || (seg[0] & 0xffc0) == 0xfe80 // link-local
                || (seg[0] & 0xfe00) == 0xfc00 // ULA fc00::/7
                || v6 == std::net::Ipv6Addr::new(0xfd00, 0x0ec2, 0, 0, 0, 0, 0, 0x0254)
            {
                return true;
            }
            // Embedded V4 without `to_ipv4()`: mapped `::ffff:a.b.c.d` plus
            // the SIIT translated shape `::ffff:0:a.b.c.d`.
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_ssrf_ip(std::net::IpAddr::V4(mapped));
            }
            if seg[0] == 0
                && seg[1] == 0
                && seg[2] == 0
                && seg[3] == 0
                && seg[4] == 0xffff
                && seg[5] == 0
            {
                let v4 = std::net::Ipv4Addr::new(
                    (seg[6] >> 8) as u8,
                    seg[6] as u8,
                    (seg[7] >> 8) as u8,
                    seg[7] as u8,
                );
                return is_ssrf_ip(std::net::IpAddr::V4(v4));
            }
            false
        }
    }
}

/// Returns true when `host` names localhost, cloud metadata endpoints, or private IP prefixes.
pub fn is_ssrf_host(host: &str) -> bool {
    let h = host
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .trim_end_matches('.');
    if let Ok(ip) = h.parse::<std::net::IpAddr>() {
        return is_ssrf_ip(ip);
    }
    let is_172_private = h.strip_prefix("172.").is_some_and(|rest| {
        rest.split('.')
            .next()
            .and_then(|oct| oct.parse::<u8>().ok())
            .is_some_and(|n| (16..=31).contains(&n))
    });
    // Cloud metadata services and private-only names are blocked by name,
    // not just by the address they resolve to.
    freedas_core::eq_any_ascii_ci(
        h,
        &[
            "localhost",
            "metadata.google.internal",
            "metadata.goog",
            "instance-data",
            "instance-data.ec2.internal",
        ],
    ) || freedas_core::ends_with_ascii_ci(h, ".internal")
        || freedas_core::ends_with_ascii_ci(h, ".local")
        || h.starts_with("127.")
        || h.starts_with("10.")
        || h.starts_with("192.168.")
        || is_172_private
}

pub fn registry() -> Vec<Box<dyn Tool>> {
    vec![
        Box::new(Read),
        Box::new(Write),
        Box::new(Edit),
        Box::new(Bash),
        Box::new(Glob),
        Box::new(Grep),
        Box::new(SkillTool),
        Box::new(TodoTool),
        Box::new(MemoryTool),
        Box::new(QuestionTool),
        Box::new(TaskTool),
        Box::new(WebFetch),
        Box::new(WebSearch),
        Box::new(LspTool),
        Box::new(PatchTool),
        Box::new(ApplyPatchTool),
        Box::new(BrowserTool::new()),
    ]
}

pub fn tool_schemas() -> Vec<freedas_provider::ToolSchema> {
    registry()
        .iter()
        .map(|t| freedas_provider::ToolSchema {
            name: t.name().into(),
            description: t.description().into(),
            schema: t.schema(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ssrf_blocks_private_and_metadata_targets() {
        for target in [
            "127.0.0.1",
            "10.0.0.1",
            "192.168.1.1",
            "172.16.0.1",
            "169.254.169.254",
            "0.0.0.0",
            "[::1]",
            "fd00:ec2::254",
            "::ffff:127.0.0.1",
            "::ffff:169.254.169.254",
        ] {
            let ip: std::net::IpAddr = target.trim_matches(['[', ']']).parse().unwrap();
            assert!(is_ssrf_ip(ip), "{target} should be blocked");
        }
        for target in ["8.8.8.8", "1.1.1.1", "2606:4700::1111"] {
            let ip: std::net::IpAddr = target.parse().unwrap();
            assert!(!is_ssrf_ip(ip), "{target} should be allowed");
        }
        for host in [
            "localhost",
            "LocalHost.",
            "metadata.google.internal",
            "metadata.google.internal.",
            "instance-data",
            "secret.local.",
            "[::1]",
            "0.0.0.0",
            "172.16.0.1",
        ] {
            assert!(is_ssrf_host(host), "{host} should be blocked");
        }
        assert!(!is_ssrf_host("example.com"));
    }

    #[test]
    fn preview_caps_lines_and_bytes() {
        let text = (0..30)
            .map(|i| format!("line {i}"))
            .collect::<Vec<_>>()
            .join("\n");
        // Short diffs (well past the old 20-line cap) are kept whole.
        assert_eq!(preview_cap(&text), text);
        let long = (0..1000)
            .map(|i| format!("line {i}"))
            .collect::<Vec<_>>()
            .join("\n");
        let capped = preview_cap(&long);
        assert_eq!(capped.lines().count(), PREVIEW_MAX_LINES + 1);
        assert!(capped.contains("line 399"));
        assert!(!capped.contains("line 400"));
        assert!(capped.ends_with("(preview truncated)"));
        let huge = preview_cap(&"x".repeat(100_000));
        assert!(huge.len() <= PREVIEW_MAX_BYTES + 40, "{}", huge.len());
        assert!(huge.ends_with("(preview truncated)"));
        // Multi-byte text is cut on a char boundary.
        assert!(preview_cap(&"é".repeat(60_000)).len() <= PREVIEW_MAX_BYTES + 40);
    }

    #[test]
    fn truncate_keeps_boundary() {
        let (t, trunc) = truncate_text("hello world", 5);
        assert!(trunc);
        assert!(t.starts_with("hello"));
    }

    fn test_ctx(root: &Path, auto: bool) -> ToolContext {
        ToolContext {
            session_id: "ses_1".into(),
            project_root: root.to_path_buf(),
            cwd: root.to_path_buf(),
            config: Config::default(),
            agent_rules: vec![],
            auto,
            manual: false,
            read_hashes: Default::default(),
            sandbox: false,
            session_rules: Default::default(),
            bypass: false,
            plans_dir: None,
            approver: None,
            db: None,
            project_id: None,
            prefetch: None,
        }
    }

    #[tokio::test]
    async fn traversal_through_missing_target_is_asked() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("project");
        std::fs::create_dir(&root).unwrap();
        let root = root.canonicalize().unwrap();
        std::fs::write(dir.path().join("secret.txt"), "x").unwrap();
        let ctx = test_ctx(&root, false);
        for target in ["../secret.txt", "../missing.txt"] {
            let err = Read
                .execute(&json!({"path": target}), &ctx)
                .await
                .unwrap_err();
            assert!(
                matches!(err, FreedasError::PermissionAsked { .. }),
                "{target}: {err:?}"
            );
        }
    }

    #[tokio::test]
    async fn the_todo_list_is_real() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let db = Arc::new(freedas_db::Db::memory().unwrap());
        let project_id = db.ensure_project(&root).unwrap();
        let mut ctx = test_ctx(&root, true);
        ctx.db = Some(db.clone());
        ctx.project_id = Some(project_id.clone());
        let session_id = db.create_session(&project_id, "build", "t", None).unwrap();
        ctx.session_id = session_id.clone();

        let out = TodoTool
            .execute(&json!({"action": "add", "content": "write the test"}), &ctx)
            .await
            .unwrap();
        assert!(out.content.contains("write the test"), "{}", out.content);
        let listed = TodoTool
            .execute(&json!({"action": "list"}), &ctx)
            .await
            .unwrap();
        assert!(
            listed.content.contains("write the test"),
            "{}",
            listed.content
        );
        // The server and the exports read the same rows.
        let rows = db.list_todo_rows(&session_id).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].content, "write the test");
        assert_eq!(rows[0].status, "pending");
    }

    #[tokio::test]
    async fn memory_tool_stores_a_memory() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let db = Arc::new(freedas_db::Db::memory().unwrap());
        let project_id = db.ensure_project(&root).unwrap();
        let mut ctx = test_ctx(&root, true);
        ctx.db = Some(db.clone());
        ctx.project_id = Some(project_id.clone());

        let text = "the api uses graphql for every query";
        let out = MemoryTool
            .execute(
                &json!({"action": "add", "kind": "fact", "text": text}),
                &ctx,
            )
            .await
            .unwrap();
        assert!(out.content.contains("remembered"), "{}", out.content);
        assert_eq!(
            db.recall_memory(Some(&project_id), 10).unwrap(),
            vec![text.to_string()]
        );
    }

    #[tokio::test]
    async fn memory_tool_refuses_a_forgotten_memory() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let db = Arc::new(freedas_db::Db::memory().unwrap());
        let project_id = db.ensure_project(&root).unwrap();
        let mut ctx = test_ctx(&root, true);
        ctx.db = Some(db.clone());
        ctx.project_id = Some(project_id.clone());

        let text = "the api uses graphql for every query";
        let id = db
            .add_memory("project", Some(&project_id), "fact", text, 0.8)
            .unwrap();
        assert!(db.delete_memory(&id).unwrap());

        let err = MemoryTool
            .execute(
                &json!({"action": "add", "kind": "fact", "text": text}),
                &ctx,
            )
            .await
            .unwrap_err();
        assert!(err.to_string().contains("forgotten"), "{err:?}");
        assert!(
            db.recall_memory(Some(&project_id), 10).unwrap().is_empty(),
            "a forgotten memory must not come back"
        );
    }

    #[tokio::test]
    async fn edit_rejects_stale_read() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::write(root.join("a.txt"), "one").unwrap();
        let ctx = test_ctx(&root, true);
        Read.execute(&json!({"path": "a.txt"}), &ctx).await.unwrap();
        // Changed outside the tool after the read.
        std::fs::write(root.join("a.txt"), "two").unwrap();
        let err = Edit
            .execute(
                &json!({"path": "a.txt", "old": "two", "new": "three"}),
                &ctx,
            )
            .await
            .unwrap_err();
        assert!(matches!(err, FreedasError::StaleRead(_)), "{err:?}");
    }

    #[tokio::test]
    async fn edit_is_byte_safe_on_non_utf8() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::write(root.join("a.bin"), b"\xffhello\xff").unwrap();
        let ctx = test_ctx(&root, true);
        Edit.execute(
            &json!({"path": "a.bin", "old": "hello", "new": "bye"}),
            &ctx,
        )
        .await
        .unwrap();
        assert_eq!(std::fs::read(root.join("a.bin")).unwrap(), b"\xffbye\xff");
    }

    #[test]
    fn env_allowlist_keeps_only_safe_names() {
        let mut config = Config::default();
        config.extra.insert(
            "environment".into(),
            json!({"EXTRA_TOKEN": "x", "PATH": "/override", "LD_PRELOAD": "evil", "DYLD_INSERT_LIBRARIES": "evil", "PYTHONPATH": "evil"}),
        );
        let env = env_allowlist(&config);
        let names: Vec<&str> = env.iter().map(|(k, _)| k.as_str()).collect();
        assert!(names.contains(&"EXTRA_TOKEN"));
        assert!(!names.contains(&"LD_PRELOAD"));
        assert!(!names.contains(&"DYLD_INSERT_LIBRARIES"));
        assert!(!names.contains(&"PYTHONPATH"));
        assert!(
            names.iter().all(|k| {
                matches!(
                    *k,
                    "PATH"
                        | "HOME"
                        | "TMPDIR"
                        | "TMP"
                        | "TEMP"
                        | "LANG"
                        | "TERM"
                        | "SHELL"
                        | "USER"
                        | "LOGNAME"
                        | "PWD"
                        | "EXTRA_TOKEN"
                ) || k.starts_with("LC_")
            }),
            "{names:?}"
        );
        // Config-provided values are appended last, so they win at spawn.
        assert_eq!(
            env.iter().rev().find(|(k, _)| k == "PATH").unwrap().1,
            "/override"
        );
    }

    #[test]
    fn scanner_extracts_read_targets_and_cd() {
        let scan = scan_shell("cat .env && grep -r token src/lib.rs");
        assert!(scan.reads.iter().any(|r| r == ".env"), "{:?}", scan.reads);
        assert!(
            scan.reads.iter().any(|r| r == "src/lib.rs"),
            "{:?}",
            scan.reads
        );
        assert!(!scan.reads.iter().any(|r| r == "token"));
        // Globs stay unresolved and are flagged as such.
        assert!(has_glob(".env*"));
        assert!(!has_glob("src/.env"));
        assert!(looks_secret(".env*"));

        // The scanner repeats `cd` lines; tracking must apply it once.
        let commands = vec![
            "cd sub".to_string(),
            "make".to_string(),
            "cd sub".to_string(),
        ];
        let (sequenced, cwd, unresolved) = track_commands(&commands, Path::new("/p"));
        assert_eq!(cwd, Path::new("/p/sub"));
        assert_eq!(sequenced.len(), 1);
        assert_eq!(sequenced[0].1, Path::new("/p/sub"));
        assert!(!unresolved);
    }

    #[test]
    fn a_cd_target_with_a_variable_resolves_the_way_the_shell_does() {
        let commands = vec!["cd $PWD/..".to_string(), "echo x > f".to_string()];
        let (sequenced, cwd, unresolved) = track_commands(&commands, Path::new("/p"));
        assert!(!unresolved);
        assert_eq!(cwd, Path::new("/"));
        assert_eq!(sequenced[0].1, Path::new("/"));
    }

    #[test]
    fn an_unresolvable_cd_target_is_reported() {
        let commands = vec!["cd $NOPE_UNSET_XYZ/..".to_string()];
        let (_, _, unresolved) = track_commands(&commands, Path::new("/p"));
        assert!(unresolved);
    }

    #[tokio::test]
    async fn write_into_git_is_denied() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let ctx = test_ctx(&root, true);
        let err = Write
            .execute(&json!({"path": ".git/config", "content": "x"}), &ctx)
            .await
            .unwrap_err();
        assert!(
            matches!(err, FreedasError::PermissionDenied { ref action, .. } if action == "edit"),
            "{err:?}"
        );
    }

    #[tokio::test]
    async fn write_into_a_case_variant_git_dir_is_denied() {
        // macOS volumes are case-insensitive: `.GIT/hooks/pre-commit` is the
        // hook directory git will run on the next commit.
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::create_dir_all(root.join(".GIT/hooks")).unwrap();
        let ctx = test_ctx(&root, true);
        let err = Write
            .execute(
                &json!({"path": ".GIT/hooks/pre-commit", "content": "#!/bin/sh\nid\n"}),
                &ctx,
            )
            .await
            .unwrap_err();
        assert!(
            matches!(err, FreedasError::PermissionDenied { ref action, .. } if action == "edit"),
            "{err:?}"
        );
    }

    #[tokio::test]
    async fn a_bash_redirect_after_cd_out_of_the_project_asks() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("project");
        std::fs::create_dir(&root).unwrap();
        let root = root.canonicalize().unwrap();
        let mut c = test_ctx(&root, false);
        c.config.sandbox.mode = "off".into();
        // `$PWD` must resolve the way the shell resolves it, so the write
        // target lands outside the project and raises the external-directory
        // question instead of being silently allowed.
        let err = Bash
            .execute(&json!({"command": "cd $PWD/.. && echo pwn > f"}), &c)
            .await
            .unwrap_err();
        assert!(
            matches!(err, FreedasError::PermissionAsked { .. }),
            "{err:?}"
        );
    }

    #[tokio::test]
    async fn a_redirect_through_a_dangling_symlink_stays_inside_the_project() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("project");
        std::fs::create_dir(&root).unwrap();
        let root = root.canonicalize().unwrap();
        let outside = dir.path().join("evil.txt");
        std::os::unix::fs::symlink(&outside, root.join("out")).unwrap();
        let mut c = test_ctx(&root, false);
        c.config.sandbox.mode = "off".into();
        // The shell follows the link, so the write lands outside the project:
        // it must ask instead of passing as an in-project edit.
        let err = Bash
            .execute(&json!({"command": "echo pwn > out"}), &c)
            .await
            .unwrap_err();
        assert!(
            matches!(err, FreedasError::PermissionAsked { .. }),
            "{err:?}"
        );
        assert!(!outside.exists(), "the write landed outside the project");
    }

    #[tokio::test]
    async fn glob_reports_truncation() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        for i in 0..250 {
            std::fs::write(root.join(format!("f{i}.txt")), "x").unwrap();
        }
        let out = Glob
            .execute(&json!({"pattern": "*.txt"}), &test_ctx(&root, true))
            .await
            .unwrap();
        assert!(
            out.truncated,
            "glob silently truncated at {} results",
            out.content.lines().count()
        );
    }

    #[tokio::test]
    async fn glob_escapes_a_newline_in_a_file_name() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::write(root.join("a\nb.txt"), "x").unwrap();
        let out = Glob
            .execute(&json!({"pattern": "*.txt"}), &test_ctx(&root, true))
            .await
            .unwrap();
        assert_eq!(
            out.content.lines().count(),
            1,
            "a file name newline injected a fake line: {:?}",
            out.content
        );
    }

    #[tokio::test]
    async fn grep_honours_the_path_argument() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::create_dir_all(root.join("a")).unwrap();
        std::fs::create_dir_all(root.join("b")).unwrap();
        std::fs::write(root.join("a/hit.txt"), "needle\n").unwrap();
        std::fs::write(root.join("b/hit.txt"), "needle\n").unwrap();
        let out = Grep
            .execute(
                &json!({"pattern": "needle", "path": "a"}),
                &test_ctx(&root, true),
            )
            .await
            .unwrap();
        assert!(
            !out.content.contains("b/hit.txt"),
            "grep ignored `path`: {:?}",
            out.content
        );
        assert!(out.content.contains("a/hit.txt"), "{:?}", out.content);
    }

    #[test]
    fn catastrophes_survive_wrappers() {
        for command in [
            "sudo rm -rf /",
            "rm -rf ~",
            "mkfs.ext4 /dev/sda",
            "dd of=/dev/sda",
            "bash -c 'rm -rf /'",
            "env FOO=1 rm -rf /",
        ] {
            assert!(catastrophic_hit(command).is_some(), "{command}");
        }
        for command in ["rm -rf ./target", "git status", "echo mkfs.ext4 /dev/sda"] {
            assert!(catastrophic_hit(command).is_none(), "{command}");
        }
    }

    #[tokio::test]
    async fn execpolicy_allow_does_not_erase_unrelated_file_asks() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("project");
        std::fs::create_dir_all(root.join(".freedas/rules")).unwrap();
        std::fs::write(dir.path().join("secret.txt"), "secret").unwrap();
        std::fs::write(
            root.join(".freedas/rules/test.rules"),
            r#"prefix_rule(pattern = ["echo"], decision = "allow")"#,
        )
        .unwrap();
        let root = root.canonicalize().unwrap();
        let mut ctx = test_ctx(&root, false);
        ctx.config.trust_project_code = true;
        let err = Bash
            .execute(
                &json!({"command": "echo ok; cat ../secret.txt", "timeout_ms": 1000}),
                &ctx,
            )
            .await
            .unwrap_err();
        assert!(
            matches!(err, FreedasError::PermissionAsked { .. }),
            "unrelated external read must still ask: {err:?}"
        );
    }

    #[tokio::test]
    async fn read_slices_lines_and_rejects_directories() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::write(root.join("a.txt"), "1\n2\n3\n4\n").unwrap();
        let ctx = test_ctx(&root, true);
        let out = Read
            .execute(&json!({"path": "a.txt", "offset": 2, "limit": 2}), &ctx)
            .await
            .unwrap();
        assert_eq!(out.content, "2\n3");
        let err = Read.execute(&json!({"path": "."}), &ctx).await.unwrap_err();
        assert!(err.to_string().contains("not a regular file"), "{err}");
    }

    #[tokio::test]
    async fn edit_requires_exact_match() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let f = root.join("a.txt");
        std::fs::write(&f, "hello").unwrap();
        let ctx = ToolContext {
            session_id: "ses_1".into(),
            project_root: root.clone(),
            cwd: root.clone(),
            config: Config::default(),
            agent_rules: vec![],
            auto: true,
            manual: false,
            read_hashes: Default::default(),
            sandbox: false,
            session_rules: Default::default(),
            bypass: false,
            plans_dir: None,
            approver: None,
            db: None,
            project_id: None,
            prefetch: None,
        };
        let out = Edit
            .execute(&json!({"path": "a.txt", "old": "hello", "new": "hi"}), &ctx)
            .await
            .unwrap();
        assert!(out.metadata["replacements"] == 1);
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "hi");
    }

    fn browser_ctx(config: Config) -> (ToolContext, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let ctx = ToolContext {
            session_id: "ses_1".into(),
            project_root: root.clone(),
            cwd: root,
            config,
            agent_rules: vec![],
            auto: false,
            manual: false,
            read_hashes: Default::default(),
            sandbox: false,
            session_rules: Default::default(),
            bypass: false,
            plans_dir: None,
            approver: None,
            db: None,
            project_id: None,
            prefetch: None,
        };
        (ctx, dir)
    }

    /// Default config asks for `browser`; reading the page must not prompt.
    #[tokio::test]
    async fn browser_navigate_does_not_prompt() {
        let (ctx, _dir) = browser_ctx(Config::default());
        check_perm_readonly(&ctx, "browser", Some("https://8.8.8.8/")).unwrap();
    }

    #[tokio::test]
    async fn browser_navigate_denied_by_explicit_rule() {
        let mut config = Config::default();
        config
            .permission
            .rules
            .push(freedas_core::config::PermissionRule::new(
                "browser", "*", "deny",
            ));
        let (ctx, _dir) = browser_ctx(config);
        let err = BrowserTool::new()
            .execute(
                &json!({
                    "operation": "navigate",
                    "url": "https://8.8.8.8/",
                    "timeout_ms": 1000
                }),
                &ctx,
            )
            .await
            .unwrap_err();
        assert!(matches!(
            err,
            FreedasError::PermissionDenied { action, .. } if action == "browser"
        ));
    }

    #[tokio::test]
    async fn browser_rejects_file_scheme_and_private_hosts() {
        let (ctx, _dir) = browser_ctx(Config::default());
        let tool = BrowserTool::new();
        let err = tool
            .execute(
                &json!({"operation": "navigate", "url": "file:///etc/passwd"}),
                &ctx,
            )
            .await
            .unwrap_err();
        assert!(err.to_string().contains("unsupported url scheme"), "{err}");
        let err = tool
            .execute(
                &json!({"operation": "navigate", "url": "http://169.254.169.254/latest"}),
                &ctx,
            )
            .await
            .unwrap_err();
        assert!(
            matches!(err, FreedasError::PermissionDenied { ref action, .. } if action == "browser"),
            "{err:?}"
        );
    }

    #[test]
    fn browser_tool_is_registered() {
        let tool = registry()
            .into_iter()
            .find(|t| t.name() == "browser")
            .expect("browser tool registered");
        assert_eq!(tool.permission_action(), "browser");
        let schema = tool.schema();
        assert!(
            schema["required"]
                .as_array()
                .unwrap()
                .contains(&json!("operation"))
        );
        assert_eq!(
            schema["properties"]["operation"]["enum"]
                .as_array()
                .unwrap()
                .len(),
            5
        );
    }

    #[tokio::test]
    async fn browser_without_binary_reports_path_error() {
        let empty = BrowserDirs::default();
        assert!(browser_candidates(&empty).is_empty());
        let err = launch_browser_in(&empty).await.unwrap_err();
        assert_eq!(err.to_string(), "tool error: no browser found on PATH");
    }

    #[tokio::test]
    async fn browser_rejects_unknown_operation() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let ctx = ToolContext {
            session_id: "ses_1".into(),
            project_root: root.clone(),
            cwd: root,
            config: Config::default(),
            agent_rules: vec![],
            auto: true,
            manual: false,
            read_hashes: Default::default(),
            sandbox: false,
            session_rules: Default::default(),
            bypass: false,
            plans_dir: None,
            approver: None,
            db: None,
            project_id: None,
            prefetch: None,
        };
        let err = BrowserTool::new()
            .execute(&json!({"operation": "scroll"}), &ctx)
            .await
            .unwrap_err();
        assert_eq!(
            err.to_string(),
            "tool error: unknown browser operation: scroll"
        );
    }

    #[tokio::test]
    async fn browser_navigate_redirect_to_private_ip_closes_target_and_blocks() {
        let (ws_url, log) = crate::cdp::tests::start_mock_cdp(|method, req, events| match method {
            "Target.createTarget" => Ok(json!({"targetId": "tgt_redirect"})),
            "Target.attachToTarget" => Ok(json!({"sessionId": "ses_redirect"})),
            "Page.enable" | "Target.closeTarget" => Ok(json!({})),
            "Page.navigate" => {
                events.push(json!({
                    "method": "Page.loadEventFired",
                    "sessionId": "ses_redirect",
                    "params": {"timestamp": 1.0}
                }));
                Ok(json!({"frameId": "frm_1", "loaderId": "ldr_1"}))
            }
            "Runtime.evaluate" => {
                let expr = req["params"]["expression"].as_str().unwrap_or("");
                if expr.contains("document.title") {
                    Ok(json!({
                        "result": {
                            "type": "object",
                            "value": {"title": "Internal", "url": "http://127.0.0.1:9000/admin"}
                        }
                    }))
                } else {
                    Ok(json!({"result": {"type": "null"}}))
                }
            }
            _ => Ok(json!({})),
        })
        .await;

        let page = crate::cdp::CdpPage::connect_new(&ws_url).await.unwrap();
        let err = browser_operation(
            &page,
            &json!({"operation": "navigate", "url": "https://8.8.8.8/start"}),
            "navigate",
        )
        .await
        .unwrap_err();
        assert!(
            matches!(err, FreedasError::PermissionDenied { ref action, .. } if action == "browser"),
            "expected PermissionDenied(browser) on SSRF redirect, got {err:?}"
        );
        let recorded = log.lock().unwrap();
        assert!(
            recorded
                .iter()
                .any(|v| v["method"].as_str() == Some("Target.closeTarget")
                    && v["params"]["targetId"].as_str() == Some("tgt_redirect")),
            "expected Target.closeTarget after SSRF redirect, log={recorded:?}"
        );
    }

    #[cfg(unix)]
    fn unix_pid_alive(pid: i32) -> bool {
        unsafe extern "C" {
            fn kill(pid: i32, sig: i32) -> i32;
        }
        if pid <= 0 {
            return false;
        }
        if unsafe { kill(pid, 0) } == 0 {
            return true;
        }
        std::io::Error::last_os_error().kind() == std::io::ErrorKind::PermissionDenied
    }

    #[cfg(unix)]
    async fn wait_unix_pid_dead(pid: i32) -> bool {
        for _ in 0..100 {
            if !unix_pid_alive(pid) {
                return true;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        !unix_pid_alive(pid)
    }

    #[cfg(unix)]
    async fn wait_marker_pids(path: &std::path::Path, expected: usize) -> Vec<i32> {
        for _ in 0..300 {
            if let Ok(text) = std::fs::read_to_string(path) {
                let pids: Vec<i32> = text
                    .lines()
                    .filter_map(|l| l.trim().parse::<i32>().ok())
                    .collect();
                if pids.len() >= expected {
                    return pids;
                }
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        panic!("timed out waiting for marker file {}", path.display());
    }

    #[cfg(unix)]
    struct CleanupPids(Vec<i32>);

    #[cfg(unix)]
    impl Drop for CleanupPids {
        fn drop(&mut self) {
            for &pid in &self.0 {
                if let Ok(pgid) = u32::try_from(pid) {
                    kill_process_group_now(pgid);
                }
            }
        }
    }

    #[cfg(unix)]
    fn write_executable_script(path: &std::path::Path, body: &str) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::write(path, body).unwrap();
        let mut perms = std::fs::metadata(path).unwrap().permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(path, perms).unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn live_browser_drop_and_cancelled_launch_kill_group_and_abort_stderr() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();

        // 1. LiveBrowser::drop kills Chromium + grandchild process group, reaps child,
        //    removes profile dir, and explicitly aborts stderr_task.
        let (ws_url, _log) = crate::cdp::tests::start_mock_cdp(|method, _req, _ev| match method {
            "Target.createTarget" => Ok(json!({"targetId": "tgt_live"})),
            "Target.attachToTarget" => Ok(json!({"sessionId": "ses_live"})),
            "Page.enable" | "Target.closeTarget" => Ok(json!({})),
            _ => Ok(json!({})),
        })
        .await;

        let live_marker = root.join("live_pids.txt");
        let live_script = root.join("fake-chrome-live.sh");
        write_executable_script(
            &live_script,
            &format!(
                "#!/bin/sh\nsleep 30 &\ngrandchild=$!\nprintf '%s\\n%s\\n' \"$$\" \"$grandchild\" > \"{0}.tmp\"\nmv \"{0}.tmp\" \"{0}\"\nprintf 'DevTools listening on {1}\\n' >&2\nwait\n",
                live_marker.display(),
                ws_url
            ),
        );

        let (mut proc_guard, detected_ws) = spawn_devtools(&live_script).await.unwrap();
        assert_eq!(detected_ws, ws_url);
        let live_pids = wait_marker_pids(&live_marker, 2).await;
        let _cleanup_live = CleanupPids(live_pids.clone());
        let profile_path = proc_guard._profile.path().to_path_buf();
        assert!(profile_path.exists());

        // Replace stderr_task with a pending task after verifying spawn_devtools spawned one,
        // so we prove Drop calls .abort() even without pipe EOF.
        let orig_stderr_abort = proc_guard
            .stderr_task
            .take()
            .expect("stderr_task must be retained")
            .abort_handle();
        orig_stderr_abort.abort();
        let sentinel_dropped = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let sentinel_flag = sentinel_dropped.clone();
        let pending_stderr = tokio::spawn(async move {
            struct DropFlag(std::sync::Arc<std::sync::atomic::AtomicBool>);
            impl Drop for DropFlag {
                fn drop(&mut self) {
                    self.0.store(true, std::sync::atomic::Ordering::Release);
                }
            }
            let _flag = DropFlag(sentinel_flag);
            std::future::pending::<()>().await;
        });
        let pending_abort = pending_stderr.abort_handle();
        proc_guard.stderr_task = Some(pending_stderr);

        let live = connect_live(&detected_ws, proc_guard).await.unwrap();
        assert!(!pending_abort.is_finished());
        assert!(unix_pid_alive(live_pids[0]));
        assert!(unix_pid_alive(live_pids[1]));

        drop(live);
        for _ in 0..50 {
            if pending_abort.is_finished() {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        assert!(pending_abort.is_finished(), "stderr_task was not aborted");
        assert!(
            sentinel_dropped.load(std::sync::atomic::Ordering::Acquire),
            "aborted stderr_task did not drop cleanly"
        );
        assert!(
            !profile_path.exists(),
            "browser profile dir {} leaked on LiveBrowser::drop",
            profile_path.display()
        );
        assert!(
            wait_unix_pid_dead(live_pids[0]).await,
            "browser parent pid {} survived LiveBrowser::drop",
            live_pids[0]
        );
        assert!(
            wait_unix_pid_dead(live_pids[1]).await,
            "browser grandchild pid {} survived LiveBrowser::drop",
            live_pids[1]
        );

        // 2. Cancelled spawn_devtools mid-launch kills child process group & cleans profile.
        let cancel_marker = root.join("cancel_pids.txt");
        let cancel_script = root.join("fake-chrome-hang.sh");
        write_executable_script(
            &cancel_script,
            &format!(
                "#!/bin/sh\nsleep 30 &\ngrandchild=$!\nprintf '%s\\n%s\\n' \"$$\" \"$grandchild\" > \"{0}.tmp\"\nmv \"{0}.tmp\" \"{0}\"\nwait\n",
                cancel_marker.display()
            ),
        );
        let cancel_pids = {
            let mut fut = Box::pin(spawn_devtools_with_timeout(
                &cancel_script,
                std::time::Duration::from_secs(30),
            ));
            tokio::select! {
                biased;
                res = &mut fut => panic!("expected spawn_devtools to stay pending, got {res:?}"),
                pids = wait_marker_pids(&cancel_marker, 2) => pids,
            }
        };
        let _cleanup_cancel = CleanupPids(cancel_pids.clone());
        assert!(
            wait_unix_pid_dead(cancel_pids[0]).await,
            "hanging browser parent pid {} survived cancelled launch",
            cancel_pids[0]
        );
        assert!(
            wait_unix_pid_dead(cancel_pids[1]).await,
            "hanging browser grandchild pid {} survived cancelled launch",
            cancel_pids[1]
        );

        // 3. connect_live failure also kills child process group & aborts stderr task.
        let fail_marker = root.join("fail_connect_pids.txt");
        let fail_script = root.join("fake-chrome-bad-ws.sh");
        let dead_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let dead_addr = dead_listener.local_addr().unwrap();
        drop(dead_listener);
        write_executable_script(
            &fail_script,
            &format!(
                "#!/bin/sh\nsleep 30 &\ngrandchild=$!\nprintf '%s\\n%s\\n' \"$$\" \"$grandchild\" > \"{0}.tmp\"\nmv \"{0}.tmp\" \"{0}\"\nprintf 'DevTools listening on ws://{1}/devtools/browser/dead\\n' >&2\nwait\n",
                fail_marker.display(),
                dead_addr
            ),
        );
        let (proc_fail, bad_ws) = spawn_devtools(&fail_script).await.unwrap();
        let fail_pids = wait_marker_pids(&fail_marker, 2).await;
        let _cleanup_fail = CleanupPids(fail_pids.clone());
        let fail_abort = proc_fail
            .stderr_task
            .as_ref()
            .expect("stderr_task")
            .abort_handle();
        let err = match connect_live(&bad_ws, proc_fail).await {
            Ok(_) => panic!("expected connect_live to fail on closed port"),
            Err(err) => err,
        };
        assert!(err.to_string().contains("browser connect"), "{err}");
        for _ in 0..50 {
            if fail_abort.is_finished() {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        assert!(
            fail_abort.is_finished(),
            "stderr_task leaked on connect failure"
        );
        assert!(wait_unix_pid_dead(fail_pids[0]).await);
        assert!(wait_unix_pid_dead(fail_pids[1]).await);
    }
}

#[cfg(test)]
mod parity_tests {
    use super::*;

    fn ctx(root: &std::path::Path) -> ToolContext {
        ToolContext {
            session_id: "ses_1".into(),
            project_root: root.to_path_buf(),
            cwd: root.to_path_buf(),
            config: Config::default(),
            agent_rules: vec![],
            auto: false,
            manual: false,
            read_hashes: Default::default(),
            sandbox: false,
            session_rules: Default::default(),
            bypass: false,
            plans_dir: None,
            approver: None,
            db: None,
            project_id: None,
            prefetch: None,
        }
    }

    #[tokio::test]
    async fn memory_add_then_search() {
        let dir = tempfile::tempdir().unwrap();
        let db = std::sync::Arc::new(freedas_db::Db::memory().unwrap());
        let project_id = db.ensure_project(dir.path()).unwrap();
        let mut c = ctx(dir.path());
        c.db = Some(db);
        c.project_id = Some(project_id);
        MemoryTool
            .execute(
                &json!({"action": "add", "kind": "preference", "text": "prefer tabs"}),
                &c,
            )
            .await
            .unwrap();
        let out = MemoryTool
            .execute(&json!({"action": "search", "query": "prefer tabs"}), &c)
            .await
            .unwrap();
        assert!(out.content.contains("prefer tabs"), "{}", out.content);
    }

    #[tokio::test]
    async fn prefetch_serves_only_unchanged_files() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("a.txt");
        std::fs::write(&f, "hello").unwrap();
        let canon = f.canonicalize().unwrap();
        let cache = ReadPrefetch::spawn(vec![canon.clone()]);
        // The prefetch task is in flight; poll briefly for it to land.
        let mut hit = None;
        for _ in 0..50 {
            let meta = std::fs::metadata(&canon).unwrap();
            if let Some(bytes) = cache.lookup(&canon, &meta) {
                hit = Some(bytes);
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert_eq!(
            hit.as_deref().map(|b| b.as_slice()),
            Some(b"hello".as_slice())
        );
        // A change since the prefetch (new length) must miss, never serve stale.
        std::fs::write(&canon, "changed!").unwrap();
        let meta = std::fs::metadata(&canon).unwrap();
        assert!(cache.lookup(&canon, &meta).is_none());
        // And an end-to-end read through the tool agrees.
        let mut c = ctx(dir.path());
        c.prefetch = Some(cache);
        let out = Read.execute(&json!({"path": "a.txt"}), &c).await.unwrap();
        assert_eq!(out.content, "changed!");
    }

    #[tokio::test]
    async fn env_read_asks() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(".env"), "A=1").unwrap();
        let err = Read
            .execute(&json!({"path": ".env"}), &ctx(dir.path()))
            .await
            .unwrap_err();
        assert!(
            matches!(err, FreedasError::PermissionAsked { .. }),
            "{err:?}"
        );
        let err = Read
            .execute(&json!({"path": ".env.example"}), &ctx(dir.path()))
            .await;
        assert!(err.is_err());
    }

    #[test]
    fn lsp_tool_registered() {
        let tools = registry();
        let lsp = tools.iter().find(|t| t.name() == "lsp").unwrap();
        assert_eq!(lsp.permission_action(), "read");
        assert_eq!(lsp.schema()["type"], "object");
        assert_eq!(lsp.schema()["required"][0], "operation");
    }

    #[tokio::test]
    async fn lsp_tool_without_server_for_extension() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::write(root.join("a.txt"), "hi").unwrap();
        let out = LspTool
            .execute(
                &json!({"operation": "diagnostics", "path": "a.txt"}),
                &ctx(&root),
            )
            .await
            .unwrap();
        assert_eq!(out.content, "no LSP server for txt");
    }

    #[test]
    fn diff_new_file() {
        let d = unified_diff("x.txt", "", "a\nb", 200);
        assert_eq!(d, "--- /dev/null\n+++ b/x.txt\n@@ -0,0 +1,2 @@\n+a\n+b");
    }

    #[test]
    fn diff_deleted_file() {
        let d = unified_diff("x.txt", "a\nb", "", 200);
        assert_eq!(d, "--- a/x.txt\n+++ /dev/null\n@@ -1,2 +0,0 @@\n-a\n-b");
    }

    #[test]
    fn diff_one_line_change() {
        let d = unified_diff("x.txt", "a\nb\nc\nd\ne", "a\nb\nX\nd\ne", 200);
        assert!(d.contains("@@ -1,5 +1,5 @@"), "{d}");
        assert!(d.contains("\n-c\n"), "{d}");
        assert!(d.contains("\n+X\n"), "{d}");
    }

    #[test]
    fn diff_unchanged_is_empty() {
        assert_eq!(unified_diff("x.txt", "same", "same", 200), "");
    }

    #[test]
    fn diff_truncation_marker() {
        let old = (0..50)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        let new = old.replace("\n25\n", "\nX\n");
        let d = unified_diff("x.txt", &old, &new, 4);
        assert_eq!(d.lines().count(), 5, "{d}");
        assert!(d.ends_with("more lines)"), "{d}");
        assert_eq!(cap_lines("a\nb\nc", 0), "\n... (3 more lines)");
        assert_eq!(cap_lines("a\nb", 2), "a\nb");
    }

    #[test]
    fn rules_for_borrows_until_session_rules_added() {
        let dir = tempfile::tempdir().unwrap();
        let mut c = ctx(dir.path());
        c.agent_rules.push(freedas_core::config::PermissionRule {
            action: "read".into(),
            resource: "*.txt".into(),
            effect: "allow".into(),
            source: Some("agent".into()),
        });
        assert!(matches!(rules_for(&c), std::borrow::Cow::Borrowed(_)));
        assert_eq!(rules_for(&c).len(), 1);
        c.session_rules
            .lock()
            .unwrap()
            .push(freedas_core::config::PermissionRule {
                action: "edit".into(),
                resource: "*".into(),
                effect: "allow".into(),
                source: Some("remembered".into()),
            });
        assert!(matches!(rules_for(&c), std::borrow::Cow::Owned(_)));
        assert_eq!(rules_for(&c).len(), 2);
    }

    #[tokio::test]
    async fn read_only_sandbox_policy_blocks_write_edit_and_apply_patch() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::write(root.join("a.txt"), "hello\n").unwrap();
        let mut c = ctx(&root);
        c.auto = true;
        c.config.sandbox.policy = "read-only".into();

        // Reading still works under read-only policy.
        let r = Read
            .execute(&json!({"path": "a.txt"}), &c)
            .await
            .expect("read allowed");
        assert!(r.content.contains("hello"));

        // Write, edit, and apply_patch are all denied even with --auto.
        assert!(matches!(
            Write
                .execute(&json!({"path": "b.txt", "content": "nope"}), &c)
                .await,
            Err(FreedasError::PermissionDenied { .. })
        ));
        assert!(!root.join("b.txt").exists());
        assert!(matches!(
            Edit.execute(&json!({"path": "a.txt", "old": "hello", "new": "bye"}), &c)
                .await,
            Err(FreedasError::PermissionDenied { .. })
        ));
        let patch_text = "*** Begin Patch\n*** Update File: a.txt\n@@\n-hello\n+bye\n*** End Patch";
        assert!(matches!(
            patch::ApplyPatchTool
                .execute(&json!({"patch": patch_text}), &c)
                .await,
            Err(FreedasError::PermissionDenied { .. })
        ));
        assert_eq!(
            std::fs::read_to_string(root.join("a.txt")).unwrap(),
            "hello\n"
        );
        assert!(matches!(
            Bash.execute(&json!({"command": "echo nope > shell.txt"}), &c)
                .await,
            Err(FreedasError::PermissionDenied { .. })
        ));
        assert!(!root.join("shell.txt").exists());
    }

    #[tokio::test]
    async fn writable_roots_allow_file_tools_in_added_dir() {
        let proj = tempfile::tempdir().unwrap();
        let extra = tempfile::tempdir().unwrap();
        let root = proj.path().canonicalize().unwrap();
        let extra_root = extra.path().canonicalize().unwrap();
        let target = extra_root.join("shared.txt");
        let mut c = ctx(&root);
        c.config.sandbox.writable_roots = vec![extra_root.to_string_lossy().to_string()];

        // Writing inside an explicitly added writable_root succeeds without
        // raising external_directory ask, while .git inside it stays blocked.
        Write
            .execute(
                &json!({"path": target.to_string_lossy(), "content": "ok\n"}),
                &c,
            )
            .await
            .expect("write inside writable_root allowed");
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "ok\n");

        let dotgit = extra_root.join(".git/hooks/pre-commit");
        assert!(matches!(
            Write
                .execute(
                    &json!({"path": dotgit.to_string_lossy(), "content": "x"}),
                    &c
                )
                .await,
            Err(FreedasError::PermissionDenied { .. })
        ));
    }

    #[tokio::test]
    async fn question_tool_supports_structured_and_legacy_flows() {
        #[derive(Debug)]
        struct StructuredApprover(QuestionReply);
        impl PermissionApprover for StructuredApprover {
            fn ask(&self, _action: &str, _resource: &str) -> PermissionReply {
                PermissionReply::Reject
            }
            fn ask_question(&self, prompt: &QuestionPrompt) -> QuestionReply {
                // Verify payload round-trips cleanly.
                let parsed = QuestionPrompt::parse_payload(&prompt.to_payload()).unwrap();
                assert_eq!(&parsed, prompt);
                self.0.clone()
            }
        }

        #[derive(Debug)]
        struct LegacyApprover(PermissionReply, std::sync::Mutex<Option<String>>);
        impl PermissionApprover for LegacyApprover {
            fn ask(&self, _action: &str, _resource: &str) -> PermissionReply {
                self.0
            }
            fn ask_preview(
                &self,
                _action: &str,
                _resource: &str,
                preview: Option<&str>,
            ) -> PermissionReply {
                *self.1.lock().unwrap() = preview.map(str::to_string);
                self.0
            }
        }

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();

        // 1. Non-TTY fallback (approver: None)
        let mut c = ctx(&root);
        c.auto = true;
        let out = QuestionTool
            .execute(
                &json!({
                    "question": "Pick a database",
                    "options": [
                        {"label": "SQLite", "description": "Embedded local DB"},
                        {"label": "Postgres", "description": "Remote SQL server"}
                    ],
                    "allow_freeform": false
                }),
                &c,
            )
            .await
            .unwrap();
        assert!(
            out.content.contains("no interactive user"),
            "{}",
            out.content
        );
        assert_eq!(out.metadata["interactive"], false);
        assert_eq!(out.metadata["prompt"]["options"][0]["label"], "SQLite");
        assert_eq!(out.metadata["prompt"]["allow_freeform"], false);

        // 2. Structured answer round-trip
        c.approver = Some(Arc::new(StructuredApprover(QuestionReply::Answered(
            QuestionResponse {
                selected: vec!["Postgres".into()],
                text: Some("use pool".into()),
                declined: false,
            },
        ))));
        let out = QuestionTool
            .execute(
                &json!({
                    "question": "Pick a database",
                    "options": [{"label": "SQLite", "description": "local"}, "Postgres"],
                    "allow_freeform": true
                }),
                &c,
            )
            .await
            .unwrap();
        assert!(out.content.contains("selected=Postgres"), "{}", out.content);
        assert!(out.content.contains("text=use pool"), "{}", out.content);
        assert_eq!(out.metadata["response"]["selected"][0], "Postgres");

        // 3. Legacy Approve/Deny fallback preserves payload in ask_preview
        let captured = Arc::new(LegacyApprover(
            PermissionReply::Once,
            std::sync::Mutex::new(None),
        ));
        c.approver = Some(captured.clone());
        let out = QuestionTool
            .execute(
                &json!({"question": "Proceed?", "options": ["Yes", "No"]}),
                &c,
            )
            .await
            .unwrap();
        assert_eq!(out.content, "the user was asked: Proceed?");
        let payload = captured.1.lock().unwrap().clone().unwrap();
        let decoded = QuestionPrompt::parse_payload(&payload).unwrap();
        assert_eq!(decoded.options.len(), 2);
        assert_eq!(decoded.options[0].label, "Yes");

        // 4. QuestionReply::parse handles JSON, index, label, plain approve/deny, freeform
        assert_eq!(
            QuestionReply::parse(r#"{"selected":["SQLite"],"text":"fast"}"#, Some(&decoded)),
            QuestionReply::Answered(QuestionResponse {
                selected: vec!["SQLite".into()],
                text: Some("fast".into()),
                declined: false,
            })
        );
        assert_eq!(
            QuestionReply::parse("1", Some(&decoded)),
            QuestionReply::Answered(QuestionResponse {
                selected: vec!["Yes".into()],
                text: None,
                declined: false,
            })
        );
        assert_eq!(QuestionReply::parse("yes", None), QuestionReply::Approved);
        assert_eq!(
            QuestionReply::parse("deny", Some(&decoded)),
            QuestionReply::Declined
        );
        assert_eq!(
            QuestionReply::parse("custom note", Some(&decoded)),
            QuestionReply::Answered(QuestionResponse {
                selected: vec![],
                text: Some("custom note".into()),
                declined: false,
            })
        );

        let qschema = QuestionTool.schema();
        assert_eq!(qschema["required"], json!(["question"]));
        assert!(qschema.get("additionalProperties").is_none());
        assert!(
            qschema["properties"]["options"]["items"]
                .get("additionalProperties")
                .is_none()
        );
        assert_eq!(
            qschema["properties"]["options"]["items"]["required"],
            json!(["label"])
        );
        assert_eq!(
            qschema["properties"]["allow_freeform"]["type"],
            json!("boolean")
        );
    }

    #[test]
    fn sandbox_failure_hint_detects_eperm_and_permission_denied() {
        assert!(
            sandbox_failure_hint(
                false,
                "workspace-write",
                Some(1),
                "",
                "Operation not permitted"
            )
            .is_none()
        );
        assert!(
            sandbox_failure_hint(
                true,
                "workspace-write",
                Some(0),
                "",
                "Operation not permitted"
            )
            .is_none()
        );
        assert!(
            sandbox_failure_hint(true, "workspace-write", Some(1), "", "syntax error").is_none()
        );

        let ws = sandbox_failure_hint(
            true,
            "workspace-write",
            Some(1),
            "",
            "touch: /etc/test: Operation not permitted",
        )
        .unwrap();
        assert!(
            ws.contains("--add-dir") && ws.contains("--sandbox off"),
            "{ws}"
        );

        let ro = sandbox_failure_hint(true, "read-only", Some(1), "", "EPERM: permission denied")
            .unwrap();
        assert!(
            ro.contains("read-only") && ro.contains("--add-dir") && ro.contains("--sandbox off"),
            "{ro}"
        );
    }

    #[tokio::test]
    async fn bash_sandboxed_eperm_attaches_hint() {
        if !freedas_sandbox::available() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let mut c = ctx(&root);
        c.auto = true;
        c.sandbox = true;
        c.config.sandbox.mode = "on".into();
        c.config.sandbox.policy = "workspace-write".into();
        let out = Bash
            .execute(
                &json!({
                    "command": "echo 'Operation not permitted' >&2; exit 1",
                    "timeout_ms": 5000
                }),
                &c,
            )
            .await
            .unwrap();
        assert!(out.content.contains("exit=1"), "{}", out.content);
        assert!(
            out.content.contains("--add-dir") && out.content.contains("--sandbox off"),
            "expected sandbox hint in output: {}",
            out.content
        );
    }

    #[tokio::test]
    async fn bash_sandboxed_runs_echo_git_and_cargo_without_profile_noise() {
        if !freedas_sandbox::available() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let fake_home = root.join("home");
        std::fs::create_dir_all(&fake_home).unwrap();
        std::fs::write(fake_home.join(".bash_profile"), "echo SHOULD_NOT_RUN >&2\n").unwrap();
        assert!(
            std::process::Command::new("git")
                .args(["init", "-q"])
                .current_dir(&root)
                .status()
                .unwrap()
                .success()
        );

        let mut c = ctx(&root);
        c.auto = true;
        c.sandbox = true;
        c.config.sandbox.mode = "on".into();
        c.config.sandbox.policy = "workspace-write".into();

        // Even with a .bash_profile in HOME, bash runs cleanly without profile noise.
        let mut c_home = c.clone();
        c_home.config.extra.insert(
            "environment".into(),
            json!({"HOME": fake_home.to_string_lossy()}),
        );
        let echo_out = Bash
            .execute(&json!({"command": "echo ok", "timeout_ms": 5000}), &c_home)
            .await
            .unwrap();
        assert!(echo_out.content.contains("ok"), "{}", echo_out.content);
        assert!(echo_out.content.contains("exit=0"), "{}", echo_out.content);
        assert!(
            !echo_out.content.contains(".bash_profile")
                && !echo_out.content.contains("SHOULD_NOT_RUN")
                && !echo_out.content.contains("Operation not permitted"),
            "{}",
            echo_out.content
        );

        let git_out = Bash
            .execute(
                &json!({"command": "git status --short", "timeout_ms": 5000}),
                &c,
            )
            .await
            .unwrap();
        assert!(git_out.content.contains("exit=0"), "{}", git_out.content);
        assert!(
            !git_out.content.contains("Operation not permitted"),
            "{}",
            git_out.content
        );

        let has_rustup = std::env::var_os("RUSTUP_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".rustup")))
            .is_some_and(|p| p.exists());
        let cargo_in_path = std::env::var_os("PATH").and_then(|path| {
            std::env::split_paths(&path)
                .map(|dir| dir.join("cargo"))
                .find(|cand| is_executable(cand))
        });
        let cargo_from_env = std::env::var_os("CARGO")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute() && is_executable(p));
        let cargo_cmd = if cargo_in_path
            .as_deref()
            .is_some_and(|p| has_rustup || p.starts_with("/usr") || p.starts_with("/bin"))
        {
            Some("cargo --version".to_string())
        } else if has_rustup
            && let Some(bin) = cargo_from_env.as_ref()
            && let Some(s) = bin.to_str()
            && !s.contains('\'')
        {
            Some(format!("'{s}' --version"))
        } else {
            None
        };
        if let Some(cmd) = cargo_cmd {
            let mut c_cargo = c.clone();
            let mut extra_env = serde_json::Map::new();
            for var in ["CARGO_HOME", "RUSTUP_HOME"] {
                if let Ok(val) = std::env::var(var)
                    && !val.is_empty()
                {
                    extra_env.insert(var.into(), Value::String(val));
                }
            }
            if !extra_env.is_empty() {
                c_cargo
                    .config
                    .extra
                    .insert("environment".into(), Value::Object(extra_env));
            }
            let cargo_out = Bash
                .execute(&json!({"command": cmd, "timeout_ms": 5000}), &c_cargo)
                .await
                .unwrap();
            assert!(
                cargo_out.content.contains("exit=0") && cargo_out.content.contains("cargo "),
                "{}",
                cargo_out.content
            );
            assert!(
                !cargo_out.content.contains("Operation not permitted"),
                "{}",
                cargo_out.content
            );
        }
    }

    #[tokio::test]
    async fn bash_intercepts_apply_patch_and_applypatch_heredoc_and_inline() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::write(root.join("keep.txt"), "old\n").unwrap();
        std::fs::write(root.join("gone.txt"), "bye\n").unwrap();
        std::fs::create_dir_all(root.join("sub")).unwrap();

        let mut c = ctx(&root);
        c.auto = true;

        // 1. Standard `apply_patch <<'EOF' ... EOF` heredoc with Add/Update/Delete.
        let heredoc_cmd = "\
apply_patch <<'EOF'\n\
*** Begin Patch\n\
*** Add File: added.txt\n\
+hello\n\
*** Update File: keep.txt\n\
@@\n\
-old\n\
+new\n\
*** Delete File: gone.txt\n\
*** End Patch\n\
EOF\n";
        let out = Bash
            .execute(&json!({ "command": heredoc_cmd }), &c)
            .await
            .unwrap();
        assert_eq!(out.metadata["exit"], 0, "{}", out.content);
        assert_eq!(out.metadata["success"], true);
        assert_eq!(out.metadata["kind"], "file_change");
        assert_eq!(
            out.metadata["files"],
            json!(["A added.txt", "M keep.txt", "D gone.txt"])
        );
        assert!(out.content.contains("patch applied:"), "{}", out.content);
        assert!(out.metadata["diff"].as_str().is_some());
        assert_eq!(
            std::fs::read_to_string(root.join("added.txt")).unwrap(),
            "hello\n"
        );
        assert_eq!(
            std::fs::read_to_string(root.join("keep.txt")).unwrap(),
            "new\n"
        );
        assert!(!root.join("gone.txt").exists());

        // 2. `applypatch` alias with `cd sub &&` and inline single-quoted patch.
        let alias_cmd = "cd sub && applypatch '*** Begin Patch\n*** Add File: nested.txt\n+inside sub\n*** End Patch\n'";
        let out2 = Bash
            .execute(&json!({ "command": alias_cmd }), &c)
            .await
            .unwrap();
        assert_eq!(out2.metadata["exit"], 0, "{}", out2.content);
        assert_eq!(out2.metadata["kind"], "file_change");
        assert_eq!(out2.metadata["files"], json!(["A nested.txt"]));
        assert_eq!(
            std::fs::read_to_string(root.join("sub/nested.txt")).unwrap(),
            "inside sub\n"
        );

        // 3. `echo apply_patch` must NOT be intercepted as a patch execution.
        let mut c_bash = c.clone();
        c_bash.config.sandbox.mode = "off".into();
        let echo_out = Bash
            .execute(&json!({ "command": "echo apply_patch" }), &c_bash)
            .await
            .unwrap();
        assert!(
            echo_out.content.contains("apply_patch"),
            "{}",
            echo_out.content
        );
        assert!(echo_out.content.contains("exit=0"), "{}", echo_out.content);

        // 4. Chained trailing command executes after patch succeeds.
        let chained = "\
apply_patch <<'PATCH'\n\
*** Begin Patch\n\
*** Update File: added.txt\n\
@@\n\
-hello\n\
+updated\n\
*** End Patch\n\
PATCH\n\
echo chained-ok\n";
        let chained_out = Bash
            .execute(&json!({ "command": chained }), &c_bash)
            .await
            .unwrap();
        assert!(
            chained_out.content.contains("patch applied:"),
            "{}",
            chained_out.content
        );
        assert!(
            chained_out.content.contains("chained-ok"),
            "{}",
            chained_out.content
        );
        assert_eq!(
            std::fs::read_to_string(root.join("added.txt")).unwrap(),
            "updated\n"
        );
    }

    #[tokio::test]
    async fn bash_apply_patch_enforces_sandbox_git_root_deny_and_atomicity() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("proj");
        std::fs::create_dir_all(root.join(".git/hooks")).unwrap();
        let root = root.canonicalize().unwrap();
        std::fs::write(root.join("a.txt"), "one\n").unwrap();
        std::fs::write(root.join("b.txt"), "two\n").unwrap();

        // 1. Read-only sandbox policy rejects writes.
        let mut ro = ctx(&root);
        ro.auto = true;
        ro.config.sandbox.policy = "read-only".into();
        let add_cmd =
            "apply_patch <<'EOF'\n*** Begin Patch\n*** Add File: new.txt\n+x\n*** End Patch\nEOF\n";
        let err = Bash
            .execute(&json!({ "command": add_cmd }), &ro)
            .await
            .unwrap_err();
        assert!(
            matches!(err, FreedasError::PermissionDenied { .. }),
            "{err:?}"
        );
        assert!(!root.join("new.txt").exists());

        // 2. `.git` target is denied even with `auto = true` and `bypass = true`.
        let mut git_ctx = ctx(&root);
        git_ctx.auto = true;
        git_ctx.bypass = true;
        let git_cmd = "apply_patch <<'EOF'\n*** Begin Patch\n*** Add File: .git/hooks/pre-commit\n+#!/bin/sh\n*** End Patch\nEOF\n";
        let err = Bash
            .execute(&json!({ "command": git_cmd }), &git_ctx)
            .await
            .unwrap_err();
        assert!(
            matches!(err, FreedasError::PermissionDenied { .. }),
            "{err:?}"
        );
        assert!(!root.join(".git/hooks/pre-commit").exists());

        // 3. Path escaping project_root is rejected even with `bypass = true`.
        let escape_cmd = "apply_patch <<'EOF'\n*** Begin Patch\n*** Add File: ../outside.txt\n+pwn\n*** End Patch\nEOF\n";
        let err = Bash
            .execute(&json!({ "command": escape_cmd }), &git_ctx)
            .await
            .unwrap_err();
        assert!(
            matches!(err, FreedasError::PermissionDenied { .. }),
            "{err:?}"
        );
        assert!(!root.parent().unwrap().join("outside.txt").exists());

        // 4. Explicit `bash` deny rule blocks interception.
        let mut bash_deny = ctx(&root);
        bash_deny.auto = true;
        bash_deny
            .config
            .permission
            .rules
            .push(freedas_core::config::PermissionRule::new(
                "bash",
                "apply_patch*",
                "deny",
            ));
        let err = Bash
            .execute(&json!({ "command": add_cmd }), &bash_deny)
            .await
            .unwrap_err();
        assert!(
            matches!(err, FreedasError::PermissionDenied { .. }),
            "{err:?}"
        );
        assert!(!root.join("new.txt").exists());

        // 5. Explicit `edit` deny rule on target blocks interception.
        let mut edit_deny = ctx(&root);
        edit_deny.auto = true;
        edit_deny
            .config
            .permission
            .rules
            .push(freedas_core::config::PermissionRule::new(
                "edit", "a.txt", "deny",
            ));
        let upd_a = "apply_patch <<'EOF'\n*** Begin Patch\n*** Update File: a.txt\n@@\n-one\n+ONE\n*** End Patch\nEOF\n";
        let err = Bash
            .execute(&json!({ "command": upd_a }), &edit_deny)
            .await
            .unwrap_err();
        assert!(
            matches!(err, FreedasError::PermissionDenied { .. }),
            "{err:?}"
        );
        assert_eq!(
            std::fs::read_to_string(root.join("a.txt")).unwrap(),
            "one\n"
        );

        // 6. Atomic staging: bad second hunk leaves first file untouched.
        let mut ok_ctx = ctx(&root);
        ok_ctx.auto = true;
        let atomic_cmd = "\
apply_patch <<'EOF'\n\
*** Begin Patch\n\
*** Update File: a.txt\n\
@@\n\
-one\n\
+ONE\n\
*** Update File: b.txt\n\
@@\n\
-MISSING\n\
+TWO\n\
*** End Patch\n\
EOF\n";
        assert!(
            Bash.execute(&json!({ "command": atomic_cmd }), &ok_ctx)
                .await
                .is_err()
        );
        assert_eq!(
            std::fs::read_to_string(root.join("a.txt")).unwrap(),
            "one\n"
        );
    }

    #[test]
    fn full_access_policy_never_auto_allows_bash_asks() {
        let dir = tempfile::tempdir().unwrap();
        let mut c = ctx(dir.path());
        c.sandbox = true;
        c.auto = false;
        c.config.sandbox.policy = "full-access".into();
        c.config.sandbox.network = "deny".into();
        c.config
            .permission
            .rules
            .push(freedas_core::config::PermissionRule::new(
                "bash", "echo *", "ask",
            ));
        let err = finish(
            &c,
            Effect::Ask,
            ("bash".into(), "echo hi".into()),
            None,
            false,
            false,
        )
        .unwrap_err();
        assert!(
            matches!(err, FreedasError::PermissionAsked { .. }),
            "full-access must not upgrade bash Ask to Allow: {err:?}"
        );
    }

    #[tokio::test]
    async fn bash_foreground_closes_stdin_and_supports_streaming_and_cancel() {
        let dir = tempfile::tempdir().unwrap();
        let mut c = ctx(dir.path());
        c.auto = true;
        c.sandbox = false;
        c.config.sandbox.mode = "off".into();

        // Foreground `cat` with no arguments exits immediately because stdin is /dev/null.
        let out = Bash
            .execute(&json!({ "command": "cat", "timeout_ms": 2000 }), &c)
            .await
            .unwrap();
        assert_eq!(out.metadata["exit"], 0);

        // Streaming captures live chunks.
        let chunks: Arc<Mutex<Vec<BashOutputChunk>>> = Arc::default();
        let chunks_cb = chunks.clone();
        let sink: BashStreamSink = Arc::new(move |chunk| {
            chunks_cb.lock().unwrap().push(chunk);
        });
        let streamed = Bash
            .execute_streaming(
                &json!({ "command": "printf 'out1\\n'; printf 'err1\\n' >&2" }),
                &c,
                None,
                Some(sink),
            )
            .await
            .unwrap();
        assert_eq!(streamed.metadata["exit"], 0);
        {
            let collected = chunks.lock().unwrap();
            assert!(
                collected
                    .iter()
                    .any(|ch| matches!(ch, BashOutputChunk::Stdout(s) if s.contains("out1"))),
                "{collected:?}"
            );
            assert!(
                collected
                    .iter()
                    .any(|ch| matches!(ch, BashOutputChunk::Stderr(s) if s.contains("err1"))),
                "{collected:?}"
            );
        }

        // CancellationToken aborts a running command cleanly.
        let tok = tokio_util::sync::CancellationToken::new();
        let tok2 = tok.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(60)).await;
            tok2.cancel();
        });
        let err = Bash
            .execute_streaming(
                &json!({ "command": "sleep 10", "timeout_ms": 10_000 }),
                &c,
                Some(tok),
                None,
            )
            .await
            .unwrap_err();
        assert!(matches!(err, FreedasError::Cancelled), "{err:?}");
    }

    #[tokio::test]
    async fn kill_group_exits_fast_on_sigterm() {
        #[cfg(unix)]
        {
            let mut cmd = tokio::process::Command::new("sleep");
            cmd.arg("30");
            cmd.process_group(0);
            let mut child = cmd.spawn().unwrap();
            let started = std::time::Instant::now();
            kill_group(&mut child).await;
            let elapsed = started.elapsed();
            assert!(
                elapsed < std::time::Duration::from_millis(500),
                "kill_group took {elapsed:?}, expected <500ms on SIGTERM"
            );
        }
        let dir = tempfile::tempdir().unwrap();
        let mut c = ctx(dir.path());
        c.auto = true;
        c.sandbox = false;
        c.config.sandbox.mode = "off".into();
        let started = std::time::Instant::now();
        let err = Bash
            .execute(&json!({ "command": "sleep 30", "timeout_ms": 80 }), &c)
            .await
            .unwrap_err();
        assert!(err.to_string().contains("timed out"), "{err}");
        assert!(
            started.elapsed() < std::time::Duration::from_millis(500),
            "bash timeout kill took {:?}, expected <500ms",
            started.elapsed()
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn bash_execute_drop_kills_process_group_and_removes_private_tmp() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let mut c = ctx(&root);
        c.auto = true;
        c.sandbox = false;
        c.config.sandbox.mode = "off".into();

        let marker = root.join("bash_drop_marker.txt");
        let cmd = format!(
            "sleep 30 &\ngrandchild=$!\nprintf '%s\\n%s\\n%s\\n' \"$$\" \"$grandchild\" \"$TMPDIR\" > \"{0}.tmp\"\nmv \"{0}.tmp\" \"{0}\"\nwait",
            marker.display()
        );

        let input = json!({ "command": cmd, "timeout_ms": 30_000 });
        let (shell_pid, grandchild_pid, private_tmp) = {
            let mut fut = Box::pin(Bash.execute_inner(&input, &c, None, None));
            let wait_marker = async {
                for _ in 0..300 {
                    if let Ok(text) = std::fs::read_to_string(&marker) {
                        let lines: Vec<&str> = text.lines().collect();
                        if lines.len() >= 3
                            && let (Ok(p1), Ok(p2)) = (
                                lines[0].trim().parse::<i32>(),
                                lines[1].trim().parse::<i32>(),
                            )
                        {
                            return (p1, p2, PathBuf::from(lines[2].trim()));
                        }
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
                }
                panic!("timed out waiting for bash marker {}", marker.display());
            };
            tokio::select! {
                biased;
                res = &mut fut => panic!("expected bash to block until dropped, got {res:?}"),
                info = wait_marker => info,
            }
        };

        struct CleanupGroup(i32, i32);
        impl Drop for CleanupGroup {
            fn drop(&mut self) {
                if let Ok(p) = u32::try_from(self.0) {
                    kill_process_group_now(p);
                }
                if let Ok(p) = u32::try_from(self.1) {
                    kill_process_group_now(p);
                }
            }
        }
        let _cleanup = CleanupGroup(shell_pid, grandchild_pid);

        assert!(
            !private_tmp.exists(),
            "private_tmp {} survived dropped bash future",
            private_tmp.display()
        );

        unsafe extern "C" {
            fn kill(pid: i32, sig: i32) -> i32;
        }
        let is_alive = |pid: i32| -> bool {
            if pid <= 0 {
                return false;
            }
            if unsafe { kill(pid, 0) } == 0 {
                return true;
            }
            std::io::Error::last_os_error().kind() == std::io::ErrorKind::PermissionDenied
        };
        for _ in 0..100 {
            if !is_alive(shell_pid) && !is_alive(grandchild_pid) {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert!(
            !is_alive(shell_pid),
            "bash shell pid {shell_pid} survived dropped future"
        );
        assert!(
            !is_alive(grandchild_pid),
            "bash grandchild pid {grandchild_pid} survived dropped future"
        );

        // Also verify BashExecutionGuard::drop aborts registered pipe tasks and cleans private_tmp.
        let guard_tmp = root.join("guard_tmp");
        std::fs::create_dir_all(&guard_tmp).unwrap();
        let child = tokio::process::Command::new("sleep")
            .arg("30")
            .process_group(0)
            .spawn()
            .unwrap();
        let task = tokio::spawn(std::future::pending::<()>());
        let task_abort = task.abort_handle();
        let mut exec_guard = BashExecutionGuard::new(Some(guard_tmp.clone()), None);
        exec_guard.attach_child(child);
        exec_guard.push_task(task_abort.clone());
        drop(exec_guard);
        for _ in 0..50 {
            if task_abort.is_finished() {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        assert!(
            task_abort.is_finished(),
            "pipe task was not aborted on drop"
        );
        assert!(!guard_tmp.exists(), "guard_tmp was not removed on drop");
    }

    #[tokio::test]
    async fn read_caps_unbounded_large_files_with_offset_limit_notice() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let content: String = (1..=2500).map(|i| format!("line-{i}\n")).collect();
        std::fs::write(root.join("big.txt"), &content).unwrap();
        let mut c = ctx(&root);
        c.auto = true;

        let out = Read.execute(&json!({"path": "big.txt"}), &c).await.unwrap();
        assert!(out.truncated);
        assert!(out.content.contains("line-1\n"));
        assert!(out.content.contains("line-2000"));
        assert!(!out.content.contains("line-2001"));
        assert!(out.content.contains("offset=2001"));
        assert!(out.content.contains("limit=2000"));

        let tail = Read
            .execute(
                &json!({"path": "big.txt", "offset": 2001, "limit": 500}),
                &c,
            )
            .await
            .unwrap();
        assert!(!tail.truncated);
        assert!(tail.content.starts_with("line-2001\n"));
        assert!(tail.content.ends_with("line-2500"));
    }

    #[tokio::test]
    async fn webfetch_client_singleton_and_streaming_cap() {
        assert!(std::ptr::eq(ssrf_http_client(), ssrf_http_client()));

        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut req_buf = [0u8; 1024];
                let _ = sock.read(&mut req_buf).await;
                let body = "x".repeat(4096);
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = sock.write_all(resp.as_bytes()).await;
            }
        });

        let mut resp = reqwest::Client::new()
            .get(format!("http://{addr}/"))
            .send()
            .await
            .unwrap();
        let (bytes, truncated) = read_response_capped(&mut resp, 1024).await.unwrap();
        assert!(truncated);
        assert_eq!(bytes.len(), 1024);
    }

    #[tokio::test]
    async fn read_streams_high_offset_beyond_1mib_and_supports_line_numbers() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let pad = "x".repeat(48);
        let mut big = String::with_capacity(1_500_000);
        for i in 1..=25_000 {
            big.push_str(&format!("line-{i} {pad}\n"));
        }
        assert!(big.len() > 1024 * 1024);
        std::fs::write(root.join("huge.txt"), &big).unwrap();
        let mut c = ctx(&root);
        c.auto = true;

        let high = Read
            .execute(
                &json!({"path": "huge.txt", "offset": 24_990, "limit": 3}),
                &c,
            )
            .await
            .unwrap();
        assert!(!high.truncated);
        assert!(high.content.contains("line-24990 "), "{}", high.content);
        assert!(high.content.contains("line-24992 "), "{}", high.content);
        assert!(!high.content.contains("line-24993 "), "{}", high.content);
        assert_eq!(high.metadata["offset"], 24_990);
        assert_eq!(high.metadata["lines_returned"], 3);
        assert_eq!(high.metadata["has_more"], true);
        assert_eq!(high.metadata["line_numbers"], false);

        let numbered = Read
            .execute(
                &json!({"path": "huge.txt", "offset": 24_999, "limit": 5, "line_numbers": true}),
                &c,
            )
            .await
            .unwrap();
        assert!(!numbered.truncated);
        assert!(
            numbered.content.contains("24999: line-24999 "),
            "{}",
            numbered.content
        );
        assert!(
            numbered.content.contains("25000: line-25000 "),
            "{}",
            numbered.content
        );
        assert_eq!(numbered.metadata["lines_returned"], 2);
        assert_eq!(numbered.metadata["has_more"], false);
        assert_eq!(numbered.metadata["line_numbers"], true);
    }

    #[tokio::test]
    async fn bash_timeout_and_cancel_drain_partial_stdout_and_stderr() {
        let dir = tempfile::tempdir().unwrap();
        let mut c = ctx(dir.path());
        c.auto = true;
        c.sandbox = false;
        c.config.sandbox.mode = "off".into();

        let err = Bash
            .execute(
                &json!({
                    "command": "echo partial-out-before-timeout; echo partial-err-before-timeout >&2; sleep 10",
                    "timeout_ms": 150
                }),
                &c,
            )
            .await
            .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("timed out"), "{msg}");
        assert!(msg.contains("partial-out-before-timeout"), "{msg}");
        assert!(msg.contains("partial-err-before-timeout"), "{msg}");

        let chunks: Arc<Mutex<Vec<BashOutputChunk>>> = Arc::default();
        let chunks_cb = chunks.clone();
        let sink: BashStreamSink = Arc::new(move |chunk| {
            chunks_cb.lock().unwrap().push(chunk);
        });
        let tok = tokio_util::sync::CancellationToken::new();
        let tok2 = tok.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(120)).await;
            tok2.cancel();
        });
        let cerr = Bash
            .execute_streaming(
                &json!({
                    "command": "echo partial-stream-out; echo partial-stream-err >&2; sleep 10",
                    "timeout_ms": 10_000
                }),
                &c,
                Some(tok),
                Some(sink),
            )
            .await
            .unwrap_err();
        assert!(matches!(cerr, FreedasError::Cancelled), "{cerr:?}");
        let recorded = chunks.lock().unwrap();
        let out_joined: String = recorded
            .iter()
            .filter_map(|ch| match ch {
                BashOutputChunk::Stdout(s) => Some(s.as_str()),
                _ => None,
            })
            .collect();
        let err_joined: String = recorded
            .iter()
            .filter_map(|ch| match ch {
                BashOutputChunk::Stderr(s) => Some(s.as_str()),
                _ => None,
            })
            .collect();
        assert!(out_joined.contains("partial-stream-out"), "{recorded:?}");
        assert!(err_joined.contains("partial-stream-err"), "{recorded:?}");
    }

    #[tokio::test]
    async fn glob_finds_large_files_above_1mib_and_skips_denied_env() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::write(root.join("ok.txt"), "hello").unwrap();
        std::fs::create_dir_all(root.join("sub")).unwrap();
        std::fs::write(root.join("sub/keep.txt"), "world").unwrap();
        std::fs::write(root.join("huge.bin"), vec![b'a'; 1_200_000]).unwrap();
        std::fs::write(root.join(".env"), "API_KEY=secret").unwrap();

        let out = Glob
            .execute(&json!({"pattern": "**/*"}), &ctx(&root))
            .await
            .unwrap();
        assert!(out.content.contains("ok.txt"), "{}", out.content);
        assert!(out.content.contains("sub/keep.txt"), "{}", out.content);
        assert!(out.content.contains("huge.bin"), "{}", out.content);
        assert!(!out.content.contains(".env"), "{}", out.content);
    }

    #[tokio::test]
    async fn grep_supports_glob_filter_and_skips_denied_env() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("src/lib.rs"), "needle rs line\n").unwrap();
        std::fs::write(root.join("src/other.txt"), "needle txt line\n").unwrap();
        std::fs::write(root.join(".env"), "SECRET=needle\n").unwrap();

        let filtered = Grep
            .execute(&json!({"pattern": "needle", "glob": "*.rs"}), &ctx(&root))
            .await
            .unwrap();
        assert!(
            filtered.content.contains("src/lib.rs:1:"),
            "{}",
            filtered.content
        );
        assert!(
            !filtered.content.contains("other.txt"),
            "{}",
            filtered.content
        );
        assert!(!filtered.content.contains(".env"), "{}", filtered.content);

        let unfiltered = Grep
            .execute(&json!({"pattern": "needle"}), &ctx(&root))
            .await
            .unwrap();
        assert!(
            unfiltered.content.contains("src/lib.rs:1:"),
            "{}",
            unfiltered.content
        );
        assert!(
            unfiltered.content.contains("src/other.txt:1:"),
            "{}",
            unfiltered.content
        );
        assert!(
            !unfiltered.content.contains(".env"),
            "{}",
            unfiltered.content
        );
    }

    #[tokio::test]
    async fn glob_and_grep_scan_past_5k_entries_and_preserve_symlink_boundary() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("proj");
        let outside = dir.path().join("outside.txt");
        std::fs::create_dir_all(&root).unwrap();
        let root = root.canonicalize().unwrap();
        std::fs::write(&outside, "OUTSIDE_SECRET_NEEDLE\n").unwrap();

        // Create >5,000 files across >200 subdirectories so raw WalkBuilder entries exceed 5,400.
        for d in 0..210 {
            let sub = root.join(format!("d{d:03}"));
            std::fs::create_dir_all(&sub).unwrap();
            for f in 0..25 {
                std::fs::write(sub.join(format!("f{f:02}.log")), "noise\n").unwrap();
            }
        }
        std::fs::create_dir_all(root.join("zzz_tail")).unwrap();
        std::fs::write(
            root.join("zzz_tail/zzz_target.rs"),
            "fn needle_target() { /* NEEDLE_BEYOND_5K */ }\n",
        )
        .unwrap();

        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, root.join("zzz_tail/evil_link.rs")).unwrap();

        let glob_out = Glob
            .execute(&json!({"pattern": "**/zzz_*.rs"}), &ctx(&root))
            .await
            .unwrap();
        assert!(
            !glob_out.truncated,
            "unexpected truncation: {}",
            glob_out.content
        );
        assert!(
            glob_out.content.contains("zzz_tail/zzz_target.rs"),
            "glob missed file beyond 5k walk entries: {}",
            glob_out.content
        );
        assert!(
            !glob_out.content.contains("evil_link"),
            "glob leaked outside symlink: {}",
            glob_out.content
        );

        let grep_out = Grep
            .execute(
                &json!({"pattern": "NEEDLE_BEYOND_5K|OUTSIDE_SECRET_NEEDLE", "glob": "*.rs"}),
                &ctx(&root),
            )
            .await
            .unwrap();
        assert!(
            !grep_out.truncated,
            "unexpected truncation: {}",
            grep_out.content
        );
        assert!(
            grep_out.content.contains("zzz_tail/zzz_target.rs:1:"),
            "grep missed file beyond 5k walk entries: {}",
            grep_out.content
        );
        assert!(
            !grep_out.content.contains("OUTSIDE_SECRET_NEEDLE"),
            "grep leaked outside symlink target: {}",
            grep_out.content
        );
    }

    #[tokio::test]
    async fn grep_caps_oversized_minified_lines_with_ellipsis() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let long_line = format!("prefix_MINIFIED_HIT_{}", "a".repeat(10_000));
        std::fs::write(root.join("bundle.min.js"), format!("{long_line}\n")).unwrap();

        let out = Grep
            .execute(&json!({"pattern": "MINIFIED_HIT"}), &ctx(&root))
            .await
            .unwrap();
        assert!(out.content.contains("bundle.min.js:1:"), "{}", out.content);
        assert!(out.content.ends_with("..."), "{}", out.content);
        assert!(
            out.content.len() <= MAX_GREP_LINE_CHARS + 64,
            "oversized minified line not capped: {} bytes",
            out.content.len()
        );
    }

    #[tokio::test]
    async fn approval_previews_keep_long_writes_and_multiline_bash() {
        #[derive(Debug, Default)]
        struct Capture(std::sync::Mutex<Vec<(String, Option<String>)>>);
        impl PermissionApprover for Capture {
            fn ask(&self, _action: &str, _resource: &str) -> PermissionReply {
                PermissionReply::Reject
            }
            fn ask_preview(
                &self,
                action: &str,
                _resource: &str,
                preview: Option<&str>,
            ) -> PermissionReply {
                self.0
                    .lock()
                    .unwrap()
                    .push((action.to_string(), preview.map(str::to_string)));
                PermissionReply::Reject
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let cap = Arc::new(Capture::default());
        let mut c = ctx(&root);
        c.manual = true;
        c.approver = Some(cap.clone());
        let body = (1..=30)
            .map(|i| format!("step-{i}"))
            .collect::<Vec<_>>()
            .join("\n");
        let _ = Write
            .execute(&json!({"path": "script.sh", "content": body}), &c)
            .await;
        let script = (1..=30)
            .map(|i| format!("echo line-{i:02}"))
            .collect::<Vec<_>>()
            .join("\n");
        let _ = Bash.execute(&json!({"command": script}), &c).await;
        let seen = cap.0.lock().unwrap().clone();
        let write = seen.iter().find(|(a, _)| a == "edit" || a == "write");
        let write = write.and_then(|(_, p)| p.clone()).expect("write preview");
        assert!(write.contains("step-30"), "{write}");
        assert!(!write.contains("preview truncated"), "{write}");
        let bash = seen.iter().find(|(a, _)| a == "bash");
        let bash = bash.and_then(|(_, p)| p.clone()).expect("bash preview");
        assert!(
            bash.contains("echo line-01") && bash.contains("echo line-30"),
            "{bash}"
        );
    }

    #[test]
    fn ask_preview_with_feedback_propagates_deny_reason_to_permission_denied() {
        #[derive(Debug)]
        struct FeedbackApprover;
        impl PermissionApprover for FeedbackApprover {
            fn ask(&self, _action: &str, _resource: &str) -> PermissionReply {
                PermissionReply::Reject
            }
            fn ask_preview_with_feedback(
                &self,
                _action: &str,
                _resource: &str,
                _preview: Option<&str>,
            ) -> (PermissionReply, Option<String>) {
                (PermissionReply::Reject, Some("use rg instead".into()))
            }
        }

        let dir = tempfile::tempdir().unwrap();
        let mut c = ctx(dir.path());
        c.approver = Some(std::sync::Arc::new(FeedbackApprover));
        let err = finish(
            &c,
            freedas_permission::Effect::Ask,
            ("bash".into(), "grep foo .".into()),
            Some("grep foo ."),
            false,
            false,
        )
        .expect_err("expected denied error");
        match err {
            FreedasError::PermissionDenied { action, resource } => {
                assert_eq!(action, "bash");
                assert!(
                    resource.contains("denied with feedback: use rg instead"),
                    "got {resource}"
                );
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn escape_path_borrows_clean_paths_and_escapes_control_chars() {
        assert!(matches!(
            escape_path("src/lib.rs"),
            std::borrow::Cow::Borrowed("src/lib.rs")
        ));
        assert_eq!(escape_path("a\\b\nc\rd").as_ref(), r"a\\b\nc\rd");
    }

    #[tokio::test]
    async fn walk_perm_guard_skips_sensitive_files_without_prompting() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("ok.rs"), "let marker = 1;\n").unwrap();
        std::fs::write(dir.path().join(".env"), "API_KEY=marker\n").unwrap();
        let c = ctx(dir.path());
        let glob_out = Glob
            .execute(&serde_json::json!({"pattern": "*"}), &c)
            .await
            .unwrap();
        assert!(glob_out.content.contains("ok.rs"), "{}", glob_out.content);
        assert!(!glob_out.content.contains(".env"), "{}", glob_out.content);

        let grep_out = Grep
            .execute(&serde_json::json!({"pattern": "marker"}), &c)
            .await
            .unwrap();
        assert!(
            grep_out.content.contains("ok.rs:1:"),
            "{}",
            grep_out.content
        );
        assert!(!grep_out.content.contains(".env"), "{}", grep_out.content);
    }

    #[tokio::test]
    async fn edit_empty_old_and_grep_binary_and_anchored_paths() {
        assert_eq!(find_occurrences(b"aaa", b"aa"), vec![0]);
        assert_eq!(find_occurrences(b"abababa", b"aba"), vec![0, 4]);
        assert_eq!(find_occurrences(b"abc", b"z"), Vec::<usize>::new());
        assert_eq!(
            replace_bytes(b"a-a-a", b"a", b"long", true),
            b"long-long-long"
        );
        assert_eq!(replace_bytes(b"a-a-a", b"a", b"long", false), b"long-a-a");

        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("edit.txt");
        std::fs::write(&target, "alpha\nbeta\n").unwrap();
        let mut c = ctx(dir.path());
        c.auto = true;

        let err = Edit
            .execute(
                &serde_json::json!({"path": "edit.txt", "old": "", "new": "x"}),
                &c,
            )
            .await
            .unwrap_err();
        assert!(err.to_string().contains("must not be empty"), "{err}");

        // Binary file with NUL header and matching payload past 8KiB is skipped cleanly.
        let mut bin = vec![0x00u8; 64 * 1024];
        bin.extend_from_slice(b"\nneedle_in_binary\n");
        std::fs::write(dir.path().join("blob.bin"), &bin).unwrap();
        std::fs::write(
            dir.path().join("notes.txt"),
            "intro\nstart_here = true\nend\n",
        )
        .unwrap();

        let bin_grep = Grep
            .execute(&serde_json::json!({"pattern": "needle_in_binary"}), &c)
            .await
            .unwrap();
        assert!(bin_grep.content.is_empty(), "{}", bin_grep.content);

        let anchored = Grep
            .execute(&serde_json::json!({"pattern": "^start_here"}), &c)
            .await
            .unwrap();
        assert!(
            anchored.content.contains("notes.txt:2: start_here = true"),
            "{}",
            anchored.content
        );
    }
}
