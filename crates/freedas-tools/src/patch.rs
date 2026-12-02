//! `patch` (unified diff via platform `patch`) and `apply_patch` (pure-Rust
//! Codex-format multi-file patch engine).
//!
//! Both resolve every target path through `resolve_path_as`, containment, and
//! `check_perm_path` first, and enforce stale-read hash verification.
//! `apply_patch` validates every hunk and target in memory before touching disk
//! and commits each file via `atomic_write`. `patch` delegates to the platform
//! `patch` binary with a dry-run first and post-apply containment verification.

use async_trait::async_trait;
use freedas_core::{FreedasError, Result};
use serde_json::{Value, json};

use crate::{Tool, ToolContext, ToolOutput, resolve_path_as};
use std::borrow::Cow;
use std::path::{Component, Path, PathBuf};

/// `patch`: apply a unified diff. Input: `{diff}` (required) or `{path, diff}`
/// to pin a single file. `-p1` strips `a/`/`b/` prefixes; `-d` scopes to the
/// project root.
pub struct PatchTool;

#[async_trait]
impl Tool for PatchTool {
    fn name(&self) -> &str {
        "patch"
    }
    fn description(&self) -> &str {
        "Apply unified diff"
    }
    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "diff": {"type": "string"},
                "path": {"type": "string"}
            },
            "required": ["diff"]
        })
    }
    fn permission_action(&self) -> &str {
        "edit"
    }
    async fn execute(&self, input: &Value, ctx: &ToolContext) -> Result<ToolOutput> {
        let diff = input["diff"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("diff required".into()))?;
        let pinned = input["path"].as_str();
        // Permission is checked for every path the diff touches, or the pinned
        // single-file target when `path` is supplied.
        let targets = if let Some(p) = pinned {
            if p.trim().is_empty() {
                return Err(FreedasError::Tool(
                    "patch target path must not be empty".into(),
                ));
            }
            if p.starts_with('-') {
                return Err(FreedasError::Tool(format!(
                    "patch target must not start with '-': {p}"
                )));
            }
            let headers = scan_diff_headers(diff);
            if diff_section_count(&headers) > 1 || has_rename_headers(&headers) {
                return Err(FreedasError::Tool(
                    "path parameter only supports single-file unified diffs".into(),
                ));
            }
            vec![p.to_string()]
        } else {
            let t = diff_targets(diff);
            if t.is_empty() {
                return Err(FreedasError::Tool("diff names no target files".into()));
            }
            t
        };
        // A target starting with `-` would be parsed as a flag by the `patch`
        // binary; reject it before it reaches `apply_via_patch_bin`.
        for t in &targets {
            if t.starts_with('-') {
                return Err(FreedasError::Tool(format!(
                    "patch target must not start with '-': {t}"
                )));
            }
        }
        let preview = crate::preview_cap(diff);
        // Resolve once and hash each existing target: the stale-read guard
        // write/edit enforce applies here too -- a file changed since the last
        // `read` fails instead of being silently clobbered.
        let mut target_hashes: Vec<(PathBuf, String)> = Vec::new();
        let mut pinned_abs: Option<PathBuf> = None;
        for t in &targets {
            let abs = resolve_path_as(ctx, t, "edit")?;
            // The target must land inside an allowed root: `patch -p1` honours
            // `../` in a header, so an escaping diff would write outside the
            // tree. Containment is checked before the write, not after it.
            crate::require_inside_project(ctx, &abs, t)?;
            crate::check_perm_path(ctx, "edit", t, &abs, Some(&preview))?;
            if pinned == Some(t.as_str()) && pinned_abs.is_none() {
                pinned_abs = Some(abs.clone());
            }
            if let Ok(bytes) = tokio::fs::read(&abs).await {
                let h = crate::hash_bytes(&bytes);
                if crate::is_stale(ctx, &abs, &h) {
                    return Err(FreedasError::StaleRead(format!("{t} changed on disk")));
                }
                target_hashes.push((abs, h));
            }
        }
        // Re-compare right before the real `patch` run: drift between the
        // permission check and the spawn is a lost-update, not a patch
        // conflict the binary can see.
        for (abs, h) in &target_hashes {
            if let Ok(bytes) = tokio::fs::read(abs).await {
                let now = crate::hash_bytes(&bytes);
                if now != *h {
                    return Err(FreedasError::StaleRead(
                        "patch target changed before apply".into(),
                    ));
                }
            }
        }
        let out = apply_via_patch_bin(ctx, diff, pinned_abs.as_deref()).await?;
        for (abs, _) in &target_hashes {
            if let Ok(bytes) = tokio::fs::read(abs).await {
                crate::record_hash(ctx, abs, crate::hash_bytes(&bytes));
            }
        }
        // TOCTOU: a symlink swap during the external `patch` run could redirect
        // writes outside the project; re-canonicalize each target post-apply and
        // re-verify containment.
        crate::verify_targets_contained(ctx, &targets)?;
        Ok(out)
    }
}

/// `apply_patch`: Codex-style multi-hunk patch (`*** Begin Patch` ... blocks of
/// `*** Update File: <path>` (with optional `*** Move to: <dest>`),
/// `*** Add File:`, and `*** Delete File:`). Validated in memory across all
/// targets before writing atomically in pure Rust.
pub struct ApplyPatchTool;

#[async_trait]
impl Tool for ApplyPatchTool {
    fn name(&self) -> &str {
        "apply_patch"
    }
    fn description(&self) -> &str {
        "Apply *** Begin/End Patch"
    }
    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "patch": {"type": "string"}
            },
            "required": ["patch"]
        })
    }
    fn permission_action(&self) -> &str {
        "edit"
    }
    async fn execute(&self, input: &Value, ctx: &ToolContext) -> Result<ToolOutput> {
        let text = input["patch"]
            .as_str()
            .ok_or_else(|| FreedasError::Tool("patch required".into()))?;
        let ops =
            parse_codex_patch(text).map_err(|e| FreedasError::Tool(format!("apply_patch: {e}")))?;
        if ops.is_empty() {
            return Err(FreedasError::Tool("patch has no file operations".into()));
        }
        let preview = crate::preview_cap(text);

        // Staged file mutations verified in memory before touching disk.
        enum Staged {
            Write {
                rel: String,
                abs: PathBuf,
                bytes: Vec<u8>,
                old_text: String,
                new_text: String,
            },
            MoveWrite {
                old_rel: String,
                old_abs: PathBuf,
                new_rel: String,
                new_abs: PathBuf,
                bytes: Vec<u8>,
                old_text: String,
                new_text: String,
            },
            Delete {
                rel: String,
                abs: PathBuf,
                old_text: String,
            },
        }

        let mut target_hashes: Vec<(PathBuf, String)> = Vec::new();
        let mut staged: Vec<Staged> = Vec::new();
        let mut touched_sources: Vec<PathBuf> = Vec::new();
        let mut write_targets: Vec<PathBuf> = Vec::new();

        for op in &ops {
            let path = op.path();
            if std::path::Path::new(path).is_absolute() {
                return Err(FreedasError::Tool(format!(
                    "apply_patch: absolute path rejected: {path}"
                )));
            }
            let abs = resolve_path_as(ctx, path, "edit")?;
            crate::require_inside_project(ctx, &abs, path)?;
            crate::check_perm_path(ctx, "edit", path, &abs, Some(&preview))?;

            match op {
                CodexOp::Add { path, lines } => {
                    if write_targets.contains(&abs) {
                        return Err(FreedasError::Tool(format!(
                            "apply_patch: multiple operations write {path}"
                        )));
                    }
                    if touched_sources.contains(&abs) {
                        return Err(FreedasError::Tool(format!(
                            "apply_patch: conflicting operations on {path}"
                        )));
                    }
                    if tokio::fs::symlink_metadata(&abs).await.is_ok() {
                        return Err(FreedasError::Tool(format!(
                            "add target already exists: {path}"
                        )));
                    }
                    touched_sources.push(abs.clone());
                    write_targets.push(abs.clone());
                    let mut new_text = lines.join("\n");
                    if !lines.is_empty() {
                        new_text.push('\n');
                    }
                    staged.push(Staged::Write {
                        rel: path.clone(),
                        abs,
                        bytes: new_text.as_bytes().to_vec(),
                        old_text: String::new(),
                        new_text,
                    });
                }
                CodexOp::Delete { path } => {
                    if touched_sources.contains(&abs) || write_targets.contains(&abs) {
                        return Err(FreedasError::Tool(format!(
                            "apply_patch: conflicting operations on {path}"
                        )));
                    }
                    let exists = tokio::fs::metadata(&abs)
                        .await
                        .map(|m| m.is_file())
                        .unwrap_or(false);
                    if !exists {
                        return Err(FreedasError::Tool(format!("delete target missing: {path}")));
                    }
                    let bytes = tokio::fs::read(&abs).await.map_err(|e| {
                        FreedasError::Tool(format!("delete target unreadable: {path}: {e}"))
                    })?;
                    let h = crate::hash_bytes(&bytes);
                    if crate::is_stale(ctx, &abs, &h) {
                        return Err(FreedasError::StaleRead(format!("{path} changed on disk")));
                    }
                    touched_sources.push(abs.clone());
                    target_hashes.push((abs.clone(), h));
                    staged.push(Staged::Delete {
                        rel: path.clone(),
                        abs,
                        old_text: String::from_utf8_lossy(&bytes).to_string(),
                    });
                }
                CodexOp::Update {
                    path,
                    move_to,
                    hunks,
                } => {
                    if touched_sources.contains(&abs) {
                        return Err(FreedasError::Tool(format!(
                            "apply_patch: conflicting operations on {path}"
                        )));
                    }
                    if move_to.is_none() && write_targets.contains(&abs) {
                        return Err(FreedasError::Tool(format!(
                            "apply_patch: multiple operations write {path}"
                        )));
                    }
                    let raw = tokio::fs::read(&abs).await.map_err(|e| {
                        FreedasError::Tool(format!("update target unreadable: {path}: {e}"))
                    })?;
                    let h = crate::hash_bytes(&raw);
                    if crate::is_stale(ctx, &abs, &h) {
                        return Err(FreedasError::StaleRead(format!("{path} changed on disk")));
                    }
                    target_hashes.push((abs.clone(), h));
                    let old_text = String::from_utf8(raw).map_err(|_| {
                        FreedasError::Tool(format!("apply_patch: {path} is not valid UTF-8"))
                    })?;
                    let new_text = apply_hunks_in_memory(path, &old_text, hunks)?;
                    if let Some(dest) = move_to {
                        if std::path::Path::new(dest).is_absolute() {
                            return Err(FreedasError::Tool(format!(
                                "apply_patch: absolute destination rejected: {dest}"
                            )));
                        }
                        let dest_abs = resolve_path_as(ctx, dest, "edit")?;
                        crate::require_inside_project(ctx, &dest_abs, dest)?;
                        crate::check_perm_path(ctx, "edit", dest, &dest_abs, Some(&preview))?;
                        if dest_abs == abs {
                            return Err(FreedasError::Tool(format!(
                                "apply_patch: move destination is the source: {dest}"
                            )));
                        }
                        if write_targets.contains(&dest_abs) {
                            return Err(FreedasError::Tool(format!(
                                "apply_patch: multiple operations write {dest}"
                            )));
                        }
                        if touched_sources.contains(&dest_abs) {
                            return Err(FreedasError::Tool(format!(
                                "apply_patch: conflicting operations on {dest}"
                            )));
                        }
                        if tokio::fs::symlink_metadata(&dest_abs).await.is_ok() {
                            return Err(FreedasError::Tool(format!(
                                "move destination already exists: {dest}"
                            )));
                        }
                        touched_sources.push(abs.clone());
                        write_targets.push(dest_abs.clone());
                        staged.push(Staged::MoveWrite {
                            old_rel: path.clone(),
                            old_abs: abs,
                            new_rel: dest.clone(),
                            new_abs: dest_abs,
                            bytes: new_text.as_bytes().to_vec(),
                            old_text,
                            new_text,
                        });
                    } else {
                        touched_sources.push(abs.clone());
                        write_targets.push(abs.clone());
                        staged.push(Staged::Write {
                            rel: path.clone(),
                            abs,
                            bytes: new_text.as_bytes().to_vec(),
                            old_text,
                            new_text,
                        });
                    }
                }
            }
        }

        // Re-verify hashes right before commit so concurrent writes fail closed.
        for (abs, h) in &target_hashes {
            if let Ok(bytes) = tokio::fs::read(abs).await
                && crate::hash_bytes(&bytes) != *h
            {
                return Err(FreedasError::StaleRead(
                    "patch target changed before apply".into(),
                ));
            }
        }

        let mut summary = Vec::new();
        let mut diffs = Vec::new();
        for item in staged {
            match item {
                Staged::Write {
                    rel,
                    abs,
                    bytes,
                    old_text,
                    new_text,
                } => {
                    crate::atomic_write(&abs, &bytes, ctx).await?;
                    crate::record_hash(ctx, &abs, crate::hash_bytes(&bytes));
                    let d = crate::unified_diff(&rel, &old_text, &new_text, 200);
                    if !d.is_empty() {
                        diffs.push(d);
                    }
                    summary.push(format!(
                        "{} {rel}",
                        if old_text.is_empty() { "A" } else { "M" }
                    ));
                }
                Staged::MoveWrite {
                    old_rel,
                    old_abs,
                    new_rel,
                    new_abs,
                    bytes,
                    old_text,
                    new_text,
                } => {
                    crate::atomic_write(&new_abs, &bytes, ctx).await?;
                    crate::record_hash(ctx, &new_abs, crate::hash_bytes(&bytes));
                    if old_abs != new_abs {
                        crate::reverify_abs(ctx, &old_abs, &old_rel)?;
                        let _ = tokio::fs::remove_file(&old_abs).await;
                    }
                    let d = crate::unified_diff(&new_rel, &old_text, &new_text, 200);
                    if !d.is_empty() {
                        diffs.push(d);
                    }
                    summary.push(format!("R {old_rel} -> {new_rel}"));
                }
                Staged::Delete { rel, abs, old_text } => {
                    crate::reverify_abs(ctx, &abs, &rel)?;
                    tokio::fs::remove_file(&abs)
                        .await
                        .map_err(|e| FreedasError::Tool(format!("delete failed: {rel}: {e}")))?;
                    let d = crate::unified_diff(&rel, &old_text, "", 200);
                    if !d.is_empty() {
                        diffs.push(d);
                    }
                    summary.push(format!("D {rel}"));
                }
            }
        }
        let combined_diff = crate::cap_lines(&diffs.join("\n"), 200);
        let mut metadata = json!({"files": summary});
        if !combined_diff.is_empty() {
            metadata["diff"] = Value::String(combined_diff);
        }
        Ok(ToolOutput {
            content: format!("patch applied:\n{}", summary.join("\n")),
            metadata,
            truncated: false,
        })
    }
}

/// Run `patch` with `--dry-run` then for real. Returns combined output.
async fn apply_via_patch_bin(
    ctx: &ToolContext,
    diff: &str,
    pinned_abs: Option<&Path>,
) -> Result<ToolOutput> {
    let inv = prepare_patch_invocation(ctx, diff, pinned_abs)?;
    let mut base = vec![
        "patch".to_string(),
        "--forward".to_string(),
        "-p1".to_string(),
        "-d".to_string(),
        inv.work_dir.to_string_lossy().to_string(),
    ];
    if let Some(p) = &inv.pinned_rel {
        if p.starts_with('-') {
            return Err(FreedasError::Tool(format!(
                "patch target must not start with '-': {p}"
            )));
        }
        base.push("--".to_string());
        base.push(p.clone());
    }
    // Confine `patch` to allowed writable roots with network denied; the
    // permission gate already refused to upgrade `ask` when no backend exists,
    // so the direct fallback below runs only after an explicit approval.
    let wrap =
        |args: &[String]| -> Result<(Vec<String>, Option<freedas_sandbox::SyntheticMountGuard>)> {
            let opted_out = freedas_sandbox::opted_out();
            let full_access = matches!(
                ctx.config.sandbox.policy.as_str(),
                "full-access" | "danger-full-access"
            );
            if !ctx.sandbox || opted_out || full_access {
                // `!ctx.sandbox` while sandboxing was configured means no working
                // backend; refuse headless rather than run bare.
                if !ctx.sandbox
                    && !opted_out
                    && ctx.config.sandbox.mode != "off"
                    && !full_access
                    && ctx.approver.is_none()
                {
                    return Err(FreedasError::SandboxUnavailable(
                        "no sandbox backend; refusing to run external patch unsandboxed".into(),
                    ));
                }
                return Ok((args.to_vec(), None));
            }
            let policy =
                crate::build_sandbox_policy(ctx, &inv.work_dir, "deny", 60_000, false, &[]);
            let prog = args[0].clone();
            let rest: Vec<&str> = args[1..].iter().map(|s| s.as_str()).collect();
            match freedas_sandbox::wrap_command_with_cleanup(&policy, &prog, &rest) {
                Some((wrapped, guard)) => Ok((wrapped, Some(guard))),
                None if ctx.config.sandbox.mode == "on" || ctx.approver.is_none() => {
                    Err(FreedasError::SandboxUnavailable(
                        "no sandbox backend; refusing to run external patch unsandboxed".into(),
                    ))
                }
                None => {
                    eprintln!(
                        "freedas: sandbox: no backend available; running patch without OS sandbox"
                    );
                    Ok((args.to_vec(), None))
                }
            }
        };
    let mut dry = base.clone();
    dry.insert(1, "--dry-run".to_string());
    let (dry, dry_guard) = wrap(&dry)?;
    let (ok, stdout, stderr) = run_patch(ctx, &dry, inv.diff.as_ref()).await?;
    drop(dry_guard);
    if !ok {
        return Err(FreedasError::Tool(format!(
            "patch rejected (dry-run):\n{stdout}{stderr}"
        )));
    }
    let (base, apply_guard) = wrap(&base)?;
    let (ok, stdout, stderr) = run_patch(ctx, &base, inv.diff.as_ref()).await?;
    drop(apply_guard);
    if !ok {
        return Err(FreedasError::Tool(format!(
            "patch failed:\n{stdout}{stderr}"
        )));
    }
    Ok(ToolOutput {
        content: if stdout.is_empty() {
            "patch applied".to_string()
        } else {
            stdout
        },
        metadata: json!({"diff": crate::cap_lines(diff, 200)}),
        truncated: false,
    })
}

struct PatchInvocation<'a> {
    work_dir: PathBuf,
    pinned_rel: Option<String>,
    diff: Cow<'a, str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HeaderKind {
    GitDiff,
    Minus,
    Plus,
    RenameFrom,
    RenameTo,
    Index,
}

#[derive(Debug, Clone)]
struct DiffHeader<'a> {
    line_idx: usize,
    kind: HeaderKind,
    raw: &'a str,
}

/// Parse unified diff hunk line counts `@@ -a[,b] +c[,d] @@`. Bare `@@`
/// returns `(0, 0)` so following header detection still works on synthetic diffs.
fn parse_hunk_counts(line: &str) -> Option<(usize, usize)> {
    let rest = line.strip_prefix("@@")?;
    let trimmed = rest.trim_start();
    if trimmed.is_empty() || trimmed.starts_with("@@") {
        return Some((0, 0));
    }
    let body = trimmed.split("@@").next()?.trim();
    let mut old_count = 1usize;
    let mut new_count = 1usize;
    for part in body.split_whitespace() {
        if let Some(spec) = part.strip_prefix('-') {
            old_count = spec
                .split_once(',')
                .and_then(|(_, c)| c.parse::<usize>().ok())
                .unwrap_or(1);
        } else if let Some(spec) = part.strip_prefix('+') {
            new_count = spec
                .split_once(',')
                .and_then(|(_, c)| c.parse::<usize>().ok())
                .unwrap_or(1);
        }
    }
    Some((old_count, new_count))
}

/// Scan unified diff header lines while skipping lines inside hunk bodies so
/// literal `--- ` / `+++ ` payload lines in hunks are never treated as headers.
fn scan_diff_headers(diff: &str) -> Vec<DiffHeader<'_>> {
    let mut headers = Vec::new();
    let mut old_rem = 0usize;
    let mut new_rem = 0usize;
    for (line_idx, raw_line) in diff.split_inclusive('\n').enumerate() {
        let line = raw_line.strip_suffix('\n').unwrap_or(raw_line);
        let line = line.strip_suffix('\r').unwrap_or(line);
        if old_rem > 0 || new_rem > 0 {
            if line.starts_with(' ') || line.is_empty() {
                old_rem = old_rem.saturating_sub(1);
                new_rem = new_rem.saturating_sub(1);
                continue;
            } else if line.starts_with('-') {
                old_rem = old_rem.saturating_sub(1);
                continue;
            } else if line.starts_with('+') {
                new_rem = new_rem.saturating_sub(1);
                continue;
            } else if line.starts_with('\\') {
                continue;
            }
            old_rem = 0;
            new_rem = 0;
        }
        if let Some((o, n)) = parse_hunk_counts(line) {
            old_rem = o;
            new_rem = n;
            continue;
        }
        if let Some(raw) = line.strip_prefix("diff --git ") {
            headers.push(DiffHeader {
                line_idx,
                kind: HeaderKind::GitDiff,
                raw,
            });
        } else if let Some(raw) = line.strip_prefix("--- ") {
            headers.push(DiffHeader {
                line_idx,
                kind: HeaderKind::Minus,
                raw,
            });
        } else if let Some(raw) = line.strip_prefix("+++ ") {
            headers.push(DiffHeader {
                line_idx,
                kind: HeaderKind::Plus,
                raw,
            });
        } else if let Some(raw) = line.strip_prefix("rename from ") {
            headers.push(DiffHeader {
                line_idx,
                kind: HeaderKind::RenameFrom,
                raw,
            });
        } else if let Some(raw) = line.strip_prefix("rename to ") {
            headers.push(DiffHeader {
                line_idx,
                kind: HeaderKind::RenameTo,
                raw,
            });
        } else if let Some(raw) = line.strip_prefix("Index: ") {
            headers.push(DiffHeader {
                line_idx,
                kind: HeaderKind::Index,
                raw,
            });
        }
    }
    headers
}

fn diff_section_count(headers: &[DiffHeader<'_>]) -> usize {
    let mut sections = 0usize;
    let mut i = 0usize;
    while i < headers.len() {
        match headers[i].kind {
            HeaderKind::GitDiff => {
                sections += 1;
                i += 1;
                let mut saw_minus = false;
                let mut saw_plus = false;
                while i < headers.len() {
                    match headers[i].kind {
                        HeaderKind::Index | HeaderKind::RenameFrom | HeaderKind::RenameTo => {
                            i += 1;
                        }
                        HeaderKind::Minus if !saw_minus && !saw_plus => {
                            saw_minus = true;
                            i += 1;
                        }
                        HeaderKind::Plus if !saw_plus => {
                            saw_plus = true;
                            i += 1;
                        }
                        _ => break,
                    }
                }
            }
            HeaderKind::Index => {
                sections += 1;
                i += 1;
                if i < headers.len() && headers[i].kind == HeaderKind::Minus {
                    i += 1;
                }
                if i < headers.len() && headers[i].kind == HeaderKind::Plus {
                    i += 1;
                }
            }
            HeaderKind::Minus => {
                sections += 1;
                if i + 1 < headers.len()
                    && headers[i + 1].kind == HeaderKind::Plus
                    && headers[i + 1].line_idx == headers[i].line_idx + 1
                {
                    i += 2;
                } else {
                    i += 1;
                }
            }
            HeaderKind::Plus => {
                sections += 1;
                i += 1;
            }
            HeaderKind::RenameFrom | HeaderKind::RenameTo => {
                i += 1;
            }
        }
    }
    sections
}

fn has_rename_headers(headers: &[DiffHeader<'_>]) -> bool {
    headers
        .iter()
        .any(|h| matches!(h.kind, HeaderKind::RenameFrom | HeaderKind::RenameTo))
}

fn take_diff_token(s: &str) -> Option<(&str, &str)> {
    if s.is_empty() {
        return None;
    }
    if s.starts_with('"') {
        let mut escaped = false;
        for (idx, ch) in s.char_indices().skip(1) {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                let end = idx + ch.len_utf8();
                return Some((&s[..end], &s[end..]));
            }
        }
        return None;
    }
    let end = s
        .char_indices()
        .find(|(_, c)| c.is_ascii_whitespace())
        .map(|(i, _)| i)
        .unwrap_or(s.len());
    Some((&s[..end], &s[end..]))
}

fn parse_git_diff_header(raw: &str) -> Option<(&str, &str)> {
    let (left, after_left) = take_diff_token(raw.trim_start())?;
    let (right, trailing) = take_diff_token(after_left.trim_start())?;
    if !trailing.trim().is_empty() {
        return None;
    }
    Some((left, right))
}

fn p1_stripped_path(unescaped: &str) -> Option<&str> {
    if unescaped.is_empty() || unescaped == "/dev/null" {
        return None;
    }
    if let Some((_, rest)) = unescaped.split_once('/') {
        if rest.is_empty() || rest == "dev/null" {
            None
        } else {
            Some(rest)
        }
    } else {
        Some(unescaped)
    }
}

fn has_parent_traversal(path: &str) -> bool {
    Path::new(path)
        .components()
        .any(|c| c == Component::ParentDir)
}

fn token_needs_rebase(kind: HeaderKind, raw: &str) -> bool {
    let Some((unescaped, _)) = unescape_diff_path(raw) else {
        return false;
    };
    if unescaped == "/dev/null" {
        return false;
    }
    if unescaped.starts_with('/') || has_parent_traversal(&unescaped) {
        return true;
    }
    if matches!(
        kind,
        HeaderKind::Minus | HeaderKind::Plus | HeaderKind::GitDiff | HeaderKind::Index
    ) && let Some(stripped) = p1_stripped_path(&unescaped)
    {
        return stripped.starts_with('/') || has_parent_traversal(stripped);
    }
    false
}

fn header_has_unsafe_path(h: &DiffHeader<'_>) -> bool {
    if h.kind == HeaderKind::GitDiff {
        if let Some((left, right)) = parse_git_diff_header(h.raw) {
            return token_needs_rebase(h.kind, left) || token_needs_rebase(h.kind, right);
        }
        return false;
    }
    token_needs_rebase(h.kind, h.raw)
}

fn resolve_header_token(ctx: &ToolContext, kind: HeaderKind, raw: &str) -> Result<Option<PathBuf>> {
    let Some((unescaped, _)) = unescape_diff_path(raw) else {
        return Ok(None);
    };
    if unescaped == "/dev/null" {
        return Ok(None);
    }
    let abs = match kind {
        HeaderKind::RenameFrom | HeaderKind::RenameTo => crate::resolve_abs(&ctx.cwd, &unescaped)?,
        HeaderKind::Minus | HeaderKind::Plus | HeaderKind::GitDiff | HeaderKind::Index => {
            if unescaped.starts_with('/') {
                let direct = crate::resolve_abs(&ctx.cwd, &unescaped)?;
                if crate::allowed_roots(ctx)
                    .iter()
                    .any(|r| direct.starts_with(r))
                {
                    direct
                } else if let Some(stripped) = p1_stripped_path(&unescaped) {
                    crate::resolve_abs(&ctx.cwd, stripped)?
                } else {
                    direct
                }
            } else if let Some(stripped) = p1_stripped_path(&unescaped) {
                crate::resolve_abs(&ctx.cwd, stripped)?
            } else {
                return Ok(None);
            }
        }
    };
    Ok(Some(abs))
}

fn push_path_slashes(path: &Path, out: &mut String) {
    let mut first = true;
    for comp in path.components() {
        if let Component::Normal(s) = comp {
            if !first {
                out.push('/');
            }
            first = false;
            out.push_str(&s.to_string_lossy());
        }
    }
}

fn path_to_slash_string(path: &Path) -> String {
    let mut out = String::with_capacity(path.as_os_str().len());
    push_path_slashes(path, &mut out);
    out
}

fn format_diff_path(prefix: &str, rel: &Path) -> String {
    let mut full = String::with_capacity(prefix.len() + rel.as_os_str().len());
    full.push_str(prefix);
    push_path_slashes(rel, &mut full);
    if full
        .chars()
        .any(|c| c.is_whitespace() || c == '"' || c == '\\')
    {
        let mut out = String::with_capacity(full.len() + 4);
        out.push('"');
        for c in full.chars() {
            match c {
                '\\' => out.push_str("\\\\"),
                '"' => out.push_str("\\\""),
                other => out.push(other),
            }
        }
        out.push('"');
        out
    } else {
        full
    }
}

fn resolve_work_dir_and_rel(ctx: &ToolContext, abs: &Path) -> Result<(PathBuf, PathBuf)> {
    if abs.is_dir() {
        return Err(FreedasError::Tool(
            "patch target must be a file, not a directory".into(),
        ));
    }
    let allowed = crate::allowed_roots(ctx);
    if let Some(root) = allowed
        .iter()
        .filter(|r| r.is_dir() && abs.starts_with(r) && abs != r.as_path())
        .max_by_key(|r| r.as_os_str().len())
    {
        let rel = abs
            .strip_prefix(root)
            .map_err(|_| FreedasError::Tool("invalid patch target".into()))?
            .to_path_buf();
        return Ok((root.clone(), rel));
    }
    if crate::bypassed(ctx, "edit")
        && let (Some(parent), Some(name)) = (abs.parent(), abs.file_name())
        && parent.is_dir()
    {
        return Ok((parent.to_path_buf(), PathBuf::from(name)));
    }
    Err(FreedasError::Tool(
        "patch target must be a file inside an allowed writable directory".into(),
    ))
}

fn rewrite_diff_headers(diff: &str, replacements: &[(usize, String)]) -> String {
    let mut by_line: std::collections::HashMap<usize, &str> = std::collections::HashMap::new();
    for (idx, text) in replacements {
        by_line.insert(*idx, text.as_str());
    }
    let mut out = String::with_capacity(diff.len());
    for (idx, raw_line) in diff.split_inclusive('\n').enumerate() {
        if let Some(new_line) = by_line.get(&idx) {
            let (nl, cr) = if raw_line.ends_with("\r\n") {
                ("\n", "\r")
            } else if raw_line.ends_with('\n') {
                ("\n", "")
            } else {
                ("", "")
            };
            out.push_str(new_line);
            out.push_str(cr);
            out.push_str(nl);
        } else {
            out.push_str(raw_line);
        }
    }
    out
}

fn format_header_with_rel(
    prefix: &str,
    diff_prefix: &str,
    raw: &str,
    rel: &Path,
) -> Option<String> {
    let (unescaped, suffix) = unescape_diff_path(raw)?;
    if unescaped == "/dev/null" {
        return Some(format!("{prefix}{raw}"));
    }
    Some(format!(
        "{prefix}{}{suffix}",
        format_diff_path(diff_prefix, rel)
    ))
}

fn format_header_replacement(h: &DiffHeader<'_>, rels: &[&Path]) -> Option<String> {
    match h.kind {
        HeaderKind::GitDiff => {
            let left = rels.first()?;
            let right = rels.get(1).copied().unwrap_or(*left);
            Some(format!(
                "diff --git {} {}",
                format_diff_path("a/", left),
                format_diff_path("b/", right)
            ))
        }
        HeaderKind::Minus => format_header_with_rel("--- ", "a/", h.raw, rels.first()?),
        HeaderKind::Plus => format_header_with_rel("+++ ", "b/", h.raw, rels.first()?),
        HeaderKind::RenameFrom => Some(format!(
            "rename from {}",
            format_diff_path("", rels.first()?)
        )),
        HeaderKind::RenameTo => Some(format!("rename to {}", format_diff_path("", rels.first()?))),
        HeaderKind::Index => Some(format!("Index: {}", format_diff_path("", rels.first()?))),
    }
}

/// Resolve the `-d` working directory, optional pinned relative path, and
/// GNU/BSD `patch`-safe diff text (no `..` or absolute header paths when targets
/// land inside an allowed root).
fn prepare_patch_invocation<'a>(
    ctx: &ToolContext,
    diff: &'a str,
    pinned_abs: Option<&Path>,
) -> Result<PatchInvocation<'a>> {
    let headers = scan_diff_headers(diff);

    if let Some(abs) = pinned_abs {
        let (work_dir, rel) = resolve_work_dir_and_rel(ctx, abs)?;
        let rel_str = path_to_slash_string(&rel);
        if rel_str.is_empty() {
            return Err(FreedasError::Tool(
                "patch target must be a file, not a directory".into(),
            ));
        }
        let needs_rewrite = headers.iter().any(header_has_unsafe_path);
        let effective_diff = if needs_rewrite {
            let replacements: Vec<(usize, String)> = headers
                .iter()
                .filter(|h| !matches!(h.kind, HeaderKind::RenameFrom | HeaderKind::RenameTo))
                .filter_map(|h| {
                    format_header_replacement(h, &[rel.as_path()]).map(|line| (h.line_idx, line))
                })
                .collect();
            Cow::Owned(rewrite_diff_headers(diff, &replacements))
        } else {
            Cow::Borrowed(diff)
        };
        return Ok(PatchInvocation {
            work_dir,
            pinned_rel: Some(rel_str),
            diff: effective_diff,
        });
    }

    let proj_canon = crate::canonical_root(ctx);
    let mut needs_rebase = ctx.cwd != ctx.project_root;
    let mut any_unsafe = false;
    let mut resolved_per_header: Vec<(&DiffHeader<'_>, Vec<PathBuf>)> =
        Vec::with_capacity(headers.len());

    for h in &headers {
        if header_has_unsafe_path(h) {
            needs_rebase = true;
            any_unsafe = true;
        }
        let mut paths = Vec::new();
        if h.kind == HeaderKind::GitDiff {
            if let Some((left, right)) = parse_git_diff_header(h.raw) {
                for tok in [left, right] {
                    if let Some(p) = resolve_header_token(ctx, h.kind, tok)? {
                        if !p.starts_with(&proj_canon) {
                            needs_rebase = true;
                        }
                        paths.push(p);
                    }
                }
            }
        } else if let Some(p) = resolve_header_token(ctx, h.kind, h.raw)? {
            if !p.starts_with(&proj_canon) {
                needs_rebase = true;
            }
            paths.push(p);
        }
        resolved_per_header.push((h, paths));
    }

    if !needs_rebase {
        return Ok(PatchInvocation {
            work_dir: ctx.project_root.clone(),
            pinned_rel: None,
            diff: Cow::Borrowed(diff),
        });
    }

    let all_abs: Vec<&Path> = resolved_per_header
        .iter()
        .flat_map(|(_, ps)| ps.iter().map(PathBuf::as_path))
        .collect();
    if all_abs.iter().any(|p| p.is_dir()) {
        return Err(FreedasError::Tool(
            "patch target must be a file, not a directory".into(),
        ));
    }
    let allowed = crate::allowed_roots(ctx);
    let Some(work_dir) = allowed
        .iter()
        .filter(|r| {
            r.is_dir()
                && all_abs
                    .iter()
                    .all(|p| p.starts_with(r) && *p != r.as_path())
        })
        .max_by_key(|r| r.as_os_str().len())
        .cloned()
    else {
        if !any_unsafe && ctx.cwd == ctx.project_root {
            return Ok(PatchInvocation {
                work_dir: ctx.project_root.clone(),
                pinned_rel: None,
                diff: Cow::Borrowed(diff),
            });
        }
        return Err(FreedasError::Tool(
            "unified diff spans multiple writable roots with parent or absolute paths; apply separate diffs per root or use apply_patch / path".into(),
        ));
    };

    let replacements: Vec<(usize, String)> = resolved_per_header
        .iter()
        .filter_map(|(h, paths)| {
            let rels: Vec<&Path> = paths
                .iter()
                .filter_map(|p| p.strip_prefix(&work_dir).ok())
                .collect();
            if rels.len() != paths.len() || rels.is_empty() {
                return None;
            }
            format_header_replacement(h, &rels).map(|line| (h.line_idx, line))
        })
        .collect();

    Ok(PatchInvocation {
        work_dir,
        pinned_rel: None,
        diff: Cow::Owned(rewrite_diff_headers(diff, &replacements)),
    })
}

const PATCH_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);

/// Feed `diff` to the patch binary on stdin while draining its output, with a
/// hard timeout; blocking writes can otherwise deadlock on a large patch.
async fn run_patch(
    ctx: &ToolContext,
    args: &[String],
    diff: &str,
) -> Result<(bool, String, String)> {
    run_patch_with_limits(ctx, args, diff, PATCH_TIMEOUT, crate::MAX_OUTPUT).await
}

async fn run_patch_with_limits(
    ctx: &ToolContext,
    args: &[String],
    diff: &str,
    timeout: std::time::Duration,
    output_cap: usize,
) -> Result<(bool, String, String)> {
    use tokio::io::AsyncWriteExt;
    let Some((program, rest)) = args.split_first() else {
        return Err(FreedasError::Tool("patch command required".into()));
    };
    let mut cmd = tokio::process::Command::new(program);
    cmd.args(rest)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        // Never inherit provider keys/tokens into the patch subprocess.
        .env_clear()
        .kill_on_drop(true);
    for (k, v) in crate::env_allowlist(&ctx.config) {
        cmd.env(k, v);
    }
    #[cfg(unix)]
    cmd.process_group(0);
    let child = cmd
        .spawn()
        .map_err(|e| FreedasError::Tool(format!("patch binary unavailable: {e}")))?;
    let mut guard = crate::ProcessGroupGuard::new(child);
    let mut stdin = guard
        .child_mut()
        .and_then(|c| c.stdin.take())
        .ok_or_else(|| FreedasError::Tool("patch stdin unavailable".into()))?;
    let data = diff.as_bytes().to_vec();
    let writer = tokio::spawn(async move {
        let _ = stdin.write_all(&data).await;
        let _ = stdin.shutdown().await;
    });
    guard.push_task(writer.abort_handle());
    let mut out_pipe = guard
        .child_mut()
        .and_then(|c| c.stdout.take())
        .ok_or_else(|| FreedasError::Tool("patch stdout unavailable".into()))?;
    let mut err_pipe = guard
        .child_mut()
        .and_then(|c| c.stderr.take())
        .ok_or_else(|| FreedasError::Tool("patch stderr unavailable".into()))?;
    let out_task =
        tokio::spawn(async move { crate::read_pipe_capped(&mut out_pipe, output_cap).await });
    guard.push_task(out_task.abort_handle());
    let err_task =
        tokio::spawn(async move { crate::read_pipe_capped(&mut err_pipe, output_cap).await });
    guard.push_task(err_task.abort_handle());
    let wait_res = {
        let child = guard.child_mut().expect("patch child");
        tokio::time::timeout(timeout, child.wait()).await
    };
    let status = match wait_res {
        Ok(status) => status?,
        Err(_) => {
            if let Some(child) = guard.child_mut() {
                crate::kill_group(child).await;
            }
            guard.disarm_process();
            guard.abort_tasks();
            return Err(FreedasError::Tool("patch timed out".into()));
        }
    };
    guard.disarm_child_only();
    let _ = writer.await;
    let (out_res, err_res) = tokio::join!(out_task, err_task);
    guard.disarm_all();
    let stdout = String::from_utf8_lossy(&out_res.unwrap_or_default()).to_string();
    let stderr = String::from_utf8_lossy(&err_res.unwrap_or_default()).to_string();
    Ok((status.success(), stdout, stderr))
}

/// File paths a unified diff touches: both `---` and `+++` sides, so
/// deletions (`+++ /dev/null`) and renames are still checked.
fn diff_targets(diff: &str) -> Vec<String> {
    let lines: Vec<&str> = diff.lines().collect();
    let mut out = Vec::new();
    let push = |raw: &str, out: &mut Vec<String>| {
        for path in target_variants(raw) {
            if !out.contains(&path) {
                out.push(path);
            }
        }
    };
    let mut i = 0;
    while i + 1 < lines.len() {
        if let (Some(old), Some(new)) = (
            lines[i].strip_prefix("--- "),
            lines[i + 1].strip_prefix("+++ "),
        ) {
            for raw in [old, new] {
                push(raw, &mut out);
            }
            i += 2;
            continue;
        }
        i += 1;
    }
    // Some producers emit only the `+++` side.
    if out.is_empty() {
        for line in &lines {
            if let Some(raw) = line.strip_prefix("+++ ") {
                push(raw, &mut out);
            }
        }
    }
    // Git rename headers bypass the `---`/`+++` pair, so check them too;
    // resolve_path downstream rejects any traversal they name.
    for line in &lines {
        if let Some(raw) = line
            .strip_prefix("rename from ")
            .or_else(|| line.strip_prefix("rename to "))
        {
            push(raw, &mut out);
        }
    }
    out
}

/// The paths one diff header can name. `strip_diff_path` normalizes the
/// `a/`/`b/` convention, but `patch -p1` strips the first component of the
/// header whatever it is called: a header `x/secret.rs` is written as
/// `secret.rs`. The file that is written is the one `patch` picks, so both
/// spellings are checked.
fn target_variants(raw: &str) -> Vec<String> {
    let Some(primary) = strip_diff_path(raw) else {
        return Vec::new();
    };
    let mut out = vec![primary];
    let raw_path = raw.split('\t').next().unwrap_or(raw).trim();
    if let Some((_, rest)) = raw_path.split_once('/')
        && !rest.is_empty()
        && rest != "dev/null"
    {
        let rest = rest.to_string();
        if !out.contains(&rest) {
            out.push(rest);
        }
    }
    out
}

/// Split a diff header path from any trailing `\t<timestamp>` suffix and
/// unquote/unescape GNU `patch`'s `"..."` quoting.
fn unescape_diff_path(raw: &str) -> Option<(String, &str)> {
    let (head, suffix) = match raw.split_once('\t') {
        Some((h, _)) => (h, &raw[h.len()..]),
        None => (raw, ""),
    };
    let p = head.trim();
    if p.is_empty() {
        return None;
    }
    // GNU patch strips one surrounding quote pair and unescapes `\\`/`\"`.
    let inner = p
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(p);
    let mut unescaped = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('\\') => unescaped.push('\\'),
                Some('"') => unescaped.push('"'),
                Some(next) => {
                    unescaped.push('\\');
                    unescaped.push(next);
                }
                None => unescaped.push('\\'),
            }
        } else {
            unescaped.push(c);
        }
    }
    if unescaped.is_empty() {
        None
    } else {
        Some((unescaped, suffix))
    }
}

/// One header path: cut git/timestamp suffixes, drop `/dev/null`, unquote one
/// surrounding `"..."` pair (GNU patch unquotes), strip exactly one `a/` or
/// `b/` prefix.
fn strip_diff_path(raw: &str) -> Option<String> {
    let (unescaped, _) = unescape_diff_path(raw)?;
    if unescaped == "/dev/null" {
        return None;
    }
    let p = unescaped
        .strip_prefix("b/")
        .or_else(|| unescaped.strip_prefix("a/"))
        .unwrap_or(&unescaped)
        .trim();
    if p.is_empty() {
        None
    } else {
        Some(p.to_string())
    }
}

#[derive(Debug)]
enum CodexOp {
    Update {
        path: String,
        move_to: Option<String>,
        hunks: Vec<CodexHunk>,
    },
    Add {
        path: String,
        lines: Vec<String>,
    },
    Delete {
        path: String,
    },
}

impl CodexOp {
    fn path(&self) -> &str {
        match self {
            Self::Update { path, .. } | Self::Add { path, .. } | Self::Delete { path } => path,
        }
    }
}

#[derive(Debug)]
struct CodexHunk {
    /// Optional context anchor after `@@ ` (e.g. `@@ fn main()`).
    anchor: Option<String>,
    /// `-` lines must match the original file; ` ` lines are kept; `+` added.
    lines: Vec<(char, String)>,
    /// Set when the hunk ends with `*** End of File`.
    end_of_file: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatchParseError {
    InvalidPatchError(String),
    InvalidHunkError { line_number: usize, message: String },
}

impl std::fmt::Display for PatchParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidPatchError(msg) => write!(f, "invalid patch: {msg}"),
            Self::InvalidHunkError {
                line_number,
                message,
            } => write!(f, "invalid hunk at line {line_number}: {message}"),
        }
    }
}

impl std::error::Error for PatchParseError {}

/// Parse a `<<'EOF'`, `<<"EOF"`, or `<<EOF` (with optional `-` and whitespace) heredoc opener,
/// returning the unquoted delimiter name (currently `EOF`).
fn parse_heredoc_opener(line: &str) -> Option<&'static str> {
    let rest = line.trim().strip_prefix("<<")?;
    let rest = rest.strip_prefix('-').unwrap_or(rest).trim();
    match rest {
        "EOF" | "'EOF'" | "\"EOF\"" => Some("EOF"),
        _ => None,
    }
}

/// Strip an optional outer shell heredoc wrapper (`<<'EOF' ... EOF`, `<<EOF ... EOF`,
/// `<<"EOF" ... EOF`) around `*** Begin Patch` ... `*** End Patch`.
fn strip_heredoc_wrapper(text: &str) -> std::result::Result<&str, PatchParseError> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(PatchParseError::InvalidPatchError(
            "the first line of the patch must be '*** Begin Patch'".into(),
        ));
    }
    let Some((first_raw, after_first)) = trimmed.split_once('\n') else {
        return Ok(trimmed);
    };
    let first = first_raw.trim_end_matches('\r').trim();
    if first == "*** Begin Patch" {
        return Ok(trimmed);
    }
    if let Some(delim) = parse_heredoc_opener(first) {
        if let Some((middle, last_raw)) = after_first.rsplit_once('\n') {
            if last_raw.trim_end_matches('\r').trim() == delim {
                return Ok(middle.trim());
            }
        } else if after_first.trim_end_matches('\r').trim() == delim {
            return Err(PatchParseError::InvalidPatchError(
                "the first line of the patch must be '*** Begin Patch'".into(),
            ));
        }
        return Err(PatchParseError::InvalidPatchError(format!(
            "unclosed heredoc wrapper `{first}`: expected closing `{delim}` line"
        )));
    }
    Ok(trimmed)
}

fn is_file_header(line: &str) -> bool {
    line.starts_with("*** Update File:")
        || line.starts_with("*** Add File:")
        || line.starts_with("*** Delete File:")
}

fn parse_codex_patch(text: &str) -> std::result::Result<Vec<CodexOp>, PatchParseError> {
    let inner = strip_heredoc_wrapper(text)?;
    let lines: Vec<&str> = inner.lines().collect();
    if lines.is_empty() {
        return Err(PatchParseError::InvalidPatchError(
            "the first line of the patch must be '*** Begin Patch'".into(),
        ));
    }
    let first = lines[0].trim();
    if first != "*** Begin Patch" {
        return Err(PatchParseError::InvalidPatchError(format!(
            "the first line of the patch must be '*** Begin Patch', found `{first}`"
        )));
    }

    let mut ops = Vec::new();
    let mut i = 1usize;
    let mut ended = false;

    while i < lines.len() {
        let line_number = i + 1;
        let line = lines[i].trim_end();
        let trimmed = line.trim();
        if trimmed == "*** End Patch" {
            ended = true;
            i += 1;
            if i < lines.len() {
                let trailing_line = i + 1;
                let trailing = lines[i].trim();
                return Err(PatchParseError::InvalidHunkError {
                    line_number: trailing_line,
                    message: format!("unexpected content after '*** End Patch': `{trailing}`"),
                });
            }
            break;
        }
        if trimmed.is_empty() {
            i += 1;
            continue;
        }
        if let Some(raw_path) = line.strip_prefix("*** Update File:") {
            let header_line = line_number;
            let path = raw_path.trim().to_string();
            if path.is_empty() {
                return Err(PatchParseError::InvalidHunkError {
                    line_number,
                    message: "update file path cannot be empty".into(),
                });
            }
            i += 1;
            let mut move_to: Option<String> = None;
            if i < lines.len()
                && let Some(dest) = lines[i].trim_end().strip_prefix("*** Move to:")
            {
                let dest = dest.trim().to_string();
                if dest.is_empty() {
                    return Err(PatchParseError::InvalidHunkError {
                        line_number: i + 1,
                        message: format!(
                            "update {path}: '*** Move to:' destination path cannot be empty"
                        ),
                    });
                }
                move_to = Some(dest);
                i += 1;
            }
            let mut hunks = Vec::new();
            let mut current: Option<(usize, CodexHunk)> = None;
            while i < lines.len() {
                let lno = i + 1;
                let next = lines[i].trim_end();
                let next_trimmed = next.trim();
                if next_trimmed == "*** End Patch" || is_file_header(next_trimmed) {
                    break;
                }
                if next_trimmed == "*** End of File" {
                    let Some((_, h)) = current.as_mut() else {
                        return Err(PatchParseError::InvalidHunkError {
                            line_number: lno,
                            message: format!(
                                "update {path}: '*** End of File' must follow an update hunk"
                            ),
                        });
                    };
                    h.end_of_file = true;
                    i += 1;
                    continue;
                }
                if next_trimmed.starts_with("*** ") {
                    return Err(PatchParseError::InvalidHunkError {
                        line_number: lno,
                        message: format!(
                            "update {path}: unexpected marker `{next_trimmed}` (expected '@@', '*** End of File', or next file header)"
                        ),
                    });
                }
                i += 1;
                if let Some(rest) = next.strip_prefix("@@") {
                    if let Some((start_lno, h)) = current.take() {
                        if h.lines.is_empty() {
                            return Err(PatchParseError::InvalidHunkError {
                                line_number: start_lno,
                                message: format!(
                                    "update {path}: empty hunk after '@@' (expected ' ', '-', or '+' lines)"
                                ),
                            });
                        }
                        hunks.push(h);
                    }
                    let anchor = rest.trim();
                    current = Some((
                        lno,
                        CodexHunk {
                            anchor: (!anchor.is_empty()).then(|| anchor.to_string()),
                            lines: Vec::new(),
                            end_of_file: false,
                        },
                    ));
                    continue;
                }
                if current.as_ref().is_some_and(|(_, h)| h.end_of_file) {
                    if next.is_empty() {
                        continue;
                    }
                    return Err(PatchParseError::InvalidHunkError {
                        line_number: lno,
                        message: format!(
                            "update {path}: unexpected line after '*** End of File': `{next}`"
                        ),
                    });
                }
                let (_, h) = current.get_or_insert_with(|| {
                    (
                        lno,
                        CodexHunk {
                            anchor: None,
                            lines: Vec::new(),
                            end_of_file: false,
                        },
                    )
                });
                if let Some(body) = next.strip_prefix('-') {
                    h.lines.push(('-', body.to_string()));
                } else if let Some(body) = next.strip_prefix('+') {
                    h.lines.push(('+', body.to_string()));
                } else if let Some(body) = next.strip_prefix(' ') {
                    h.lines.push((' ', body.to_string()));
                } else if next.is_empty() {
                    h.lines.push((' ', String::new()));
                } else {
                    return Err(PatchParseError::InvalidHunkError {
                        line_number: lno,
                        message: format!(
                            "update {path}: bad hunk line `{next}` (expected ' ', '-', '+', or '@@')"
                        ),
                    });
                }
            }
            if let Some((start_lno, h)) = current.take() {
                if h.lines.is_empty() {
                    return Err(PatchParseError::InvalidHunkError {
                        line_number: start_lno,
                        message: format!(
                            "update {path}: empty hunk after '@@' (expected ' ', '-', or '+' lines)"
                        ),
                    });
                }
                hunks.push(h);
            }
            if hunks.is_empty() {
                return Err(PatchParseError::InvalidHunkError {
                    line_number: header_line,
                    message: format!(
                        "update {path}: update hunk is empty (expected '@@' and diff lines starting with ' ', '-', or '+')"
                    ),
                });
            }
            ops.push(CodexOp::Update {
                path,
                move_to,
                hunks,
            });
        } else if let Some(raw_path) = line.strip_prefix("*** Add File:") {
            let path = raw_path.trim().to_string();
            if path.is_empty() {
                return Err(PatchParseError::InvalidHunkError {
                    line_number,
                    message: "add file path cannot be empty".into(),
                });
            }
            i += 1;
            let mut body = Vec::new();
            while i < lines.len() {
                let lno = i + 1;
                let n = lines[i].trim_end();
                let n_trimmed = n.trim();
                if n_trimmed == "*** End Patch" || is_file_header(n_trimmed) {
                    break;
                }
                if n_trimmed.starts_with("*** ") {
                    return Err(PatchParseError::InvalidHunkError {
                        line_number: lno,
                        message: format!("add {path}: unexpected marker `{n_trimmed}`"),
                    });
                }
                i += 1;
                if let Some(l) = n.strip_prefix('+') {
                    body.push(l.to_string());
                } else if n.is_empty() {
                    body.push(String::new());
                } else {
                    return Err(PatchParseError::InvalidHunkError {
                        line_number: lno,
                        message: format!("add {path}: bad line `{n}` (expected '+' prefix)"),
                    });
                }
            }
            ops.push(CodexOp::Add { path, lines: body });
        } else if let Some(raw_path) = line.strip_prefix("*** Delete File:") {
            let path = raw_path.trim().to_string();
            if path.is_empty() {
                return Err(PatchParseError::InvalidHunkError {
                    line_number,
                    message: "delete file path cannot be empty".into(),
                });
            }
            i += 1;
            ops.push(CodexOp::Delete { path });
        } else {
            return Err(PatchParseError::InvalidHunkError {
                line_number,
                message: format!(
                    "'{trimmed}' is not a valid hunk header; expected '*** Add File: <path>', '*** Update File: <path>', '*** Delete File: <path>', or '*** End Patch'"
                ),
            });
        }
    }

    if !ended {
        return Err(PatchParseError::InvalidPatchError(
            "the last line of the patch must be '*** End Patch'".into(),
        ));
    }
    if ops.is_empty() {
        return Err(PatchParseError::InvalidPatchError(
            "patch contains no file operations".into(),
        ));
    }
    Ok(ops)
}

/// Apply parsed Codex hunks to `original` in memory, preserving line endings
/// and trailing newline state.
fn apply_hunks_in_memory(path: &str, original: &str, hunks: &[CodexHunk]) -> Result<String> {
    if hunks.is_empty() {
        return Ok(original.to_string());
    }
    let crlf = original.contains("\r\n");
    let had_trailing_nl = original.ends_with('\n');
    let mut file_lines: Vec<String> = original
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
        .collect();
    if had_trailing_nl && file_lines.last().is_some_and(String::is_empty) {
        file_lines.pop();
    }

    let mut cursor = 0usize;
    let mut replacements: Vec<(usize, usize, Vec<String>)> = Vec::new();

    for (idx, h) in hunks.iter().enumerate() {
        if let Some(anchor) = &h.anchor {
            if let Some(found) = seek_sequence(&file_lines, &[anchor.as_str()], cursor, false)
                .or_else(|| {
                    (cursor..file_lines.len()).find(|&i| file_lines[i].contains(anchor.as_str()))
                })
            {
                cursor = found + 1;
            } else {
                return Err(FreedasError::Tool(format!(
                    "apply_patch: {path}: hunk {} anchor not found: `{anchor}`",
                    idx + 1
                )));
            }
        }
        let old_lines: Vec<&str> = h
            .lines
            .iter()
            .filter(|(k, _)| *k != '+')
            .map(|(_, l)| l.as_str())
            .collect();
        let new_lines: Vec<String> = h
            .lines
            .iter()
            .filter(|(k, _)| *k != '-')
            .map(|(_, l)| l.clone())
            .collect();

        if old_lines.is_empty() {
            let at = if h.end_of_file {
                file_lines.len()
            } else {
                cursor.min(file_lines.len())
            };
            replacements.push((at, 0, new_lines));
            continue;
        }
        let start = seek_sequence(&file_lines, &old_lines, cursor, h.end_of_file)
            .or_else(|| seek_sequence(&file_lines, &old_lines, 0, h.end_of_file))
            .ok_or_else(|| {
                FreedasError::Tool(format!(
                    "apply_patch: {path}: hunk {} failed to match target file",
                    idx + 1
                ))
            })?;
        replacements.push((start, old_lines.len(), new_lines));
        cursor = start + old_lines.len();
    }

    // Apply from bottom to top so earlier indices remain valid.
    replacements.sort_by_key(|(start, _, _)| *start);
    for pair in replacements.windows(2) {
        if pair[0].0 + pair[0].1 > pair[1].0 {
            return Err(FreedasError::Tool(format!(
                "apply_patch: {path}: overlapping hunks"
            )));
        }
    }
    for (start, old_len, new_lines) in replacements.into_iter().rev() {
        file_lines.splice(start..start + old_len, new_lines);
    }

    let sep = if crlf { "\r\n" } else { "\n" };
    let mut out = file_lines.join(sep);
    if had_trailing_nl || original.is_empty() {
        out.push_str(sep);
    }
    Ok(out)
}

/// Fold Unicode punctuation/whitespace variants to ASCII without allocating.
#[inline]
fn fold_punct_char(c: char) -> char {
    match c {
        '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}' => '\'',
        '\u{201C}' | '\u{201D}' | '\u{201E}' | '\u{201F}' => '"',
        '\u{2010}'..='\u{2015}' | '\u{2212}' => '-',
        '\u{00A0}' | '\u{2002}'..='\u{200A}' | '\u{202F}' | '\u{205F}' | '\u{3000}' => ' ',
        other => other,
    }
}

#[inline]
fn eq_normalized_punct(a: &str, b: &str) -> bool {
    a.trim()
        .chars()
        .map(fold_punct_char)
        .eq(b.trim().chars().map(fold_punct_char))
}

/// 4-tier sequence matcher: exact -> trim_end -> trim -> Unicode punctuation fold.
fn seek_sequence(lines: &[String], needle: &[&str], from: usize, eof: bool) -> Option<usize> {
    if needle.is_empty() {
        return Some(from.min(lines.len()));
    }
    if needle.len() > lines.len() {
        return None;
    }
    let start_at = if eof {
        lines.len().saturating_sub(needle.len())
    } else {
        from
    };
    if start_at > lines.len() - needle.len() {
        return None;
    }
    let mut range = start_at..=lines.len() - needle.len();

    if let Some(i) = range
        .clone()
        .find(|&i| (0..needle.len()).all(|j| lines[i + j] == needle[j]))
    {
        return Some(i);
    }
    if let Some(i) = range
        .clone()
        .find(|&i| (0..needle.len()).all(|j| lines[i + j].trim_end() == needle[j].trim_end()))
    {
        return Some(i);
    }
    if let Some(i) = range
        .clone()
        .find(|&i| (0..needle.len()).all(|j| lines[i + j].trim() == needle[j].trim()))
    {
        return Some(i);
    }
    range.find(|&i| (0..needle.len()).all(|j| eq_normalized_punct(&lines[i + j], needle[j])))
}

/// Translate Codex ops into a unified diff `patch -p1` can consume. Kept for
/// diagnostic formatting and tests.
#[cfg(test)]
fn codex_to_unified(ops: &[CodexOp], root: &Path) -> Result<String> {
    let mut out = String::new();
    for op in ops {
        if std::path::Path::new(op.path()).is_absolute() {
            return Err(FreedasError::Tool(format!(
                "absolute path rejected: {}",
                op.path()
            )));
        }
        match op {
            CodexOp::Delete { path } => {
                let content = std::fs::read_to_string(root.join(path)).unwrap_or_default();
                let lines: Vec<&str> = content.lines().collect();
                out.push_str(&format!("--- a/{path}\n+++ /dev/null\n"));
                if !lines.is_empty() {
                    out.push_str(&format!("@@ -1,{} +0,0 @@\n", lines.len()));
                    for l in lines {
                        out.push('-');
                        out.push_str(l);
                        out.push('\n');
                    }
                }
            }
            CodexOp::Add { path, lines } => {
                out.push_str(&format!("--- /dev/null\n+++ b/{path}\n"));
                out.push_str(&format!("@@ -0,0 +1,{} @@\n", lines.len()));
                for l in lines {
                    out.push('+');
                    out.push_str(l);
                    out.push('\n');
                }
            }
            CodexOp::Update { path, hunks, .. } => {
                out.push_str(&format!("--- a/{path}\n+++ b/{path}\n"));
                let file = std::fs::read_to_string(root.join(path)).unwrap_or_default();
                let file_lines: Vec<&str> = file.lines().collect();
                let mut cursor = 0;
                for h in hunks {
                    let old_lines: Vec<&str> = h
                        .lines
                        .iter()
                        .filter(|(k, _)| *k != '+')
                        .map(|(_, l)| l.as_str())
                        .collect();
                    let start = match locate(&file_lines, &old_lines, cursor) {
                        Some(i) => {
                            cursor = i + old_lines.len();
                            i + 1
                        }
                        None => 1,
                    };
                    let old = old_lines.len();
                    let new = h.lines.iter().filter(|(k, _)| *k != '-').count();
                    out.push_str(&format!("@@ -{start},{old} +{start},{new} @@\n"));
                    for (k, l) in &h.lines {
                        out.push(*k);
                        out.push_str(l);
                        out.push('\n');
                    }
                }
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
fn locate(lines: &[&str], needle: &[&str], from: usize) -> Option<usize> {
    if needle.is_empty() || needle.len() > lines.len() || from > lines.len() - needle.len() {
        return None;
    }
    (from..=lines.len() - needle.len()).find(|&i| lines[i..i + needle.len()] == *needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_from_diff() {
        let d = "--- a/src/a.rs\n+++ b/src/a.rs\n@@ -1 +1 @@\n-x\n+y\n--- /dev/null\n+++ b/new.rs\n@@\n+z";
        let t = diff_targets(d);
        assert!(t.contains(&"src/a.rs".to_string()));
        assert!(t.contains(&"new.rs".to_string()));
        assert!(!t.iter().any(|p| p.contains("/dev/null")));
    }

    #[test]
    fn targets_include_deletions_renames_and_timestamps() {
        let d = "--- a/gone.rs\n+++ /dev/null\n@@ -1 +0,0 @@\n-x\n--- a/old.rs\t2024-01-01 00:00:00\n+++ b/new.rs\t2024-01-01 00:00:01\n@@\n+file\n";
        let t = diff_targets(d);
        assert!(t.contains(&"gone.rs".to_string()), "{t:?}");
        assert!(t.contains(&"old.rs".to_string()), "{t:?}");
        assert!(t.contains(&"new.rs".to_string()), "{t:?}");
        // Exactly one prefix is stripped, so `b/a/x.rs` keeps its `a/`.
        let d = "--- a/a/x.rs\n+++ b/a/x.rs\n@@\n+x\n";
        assert!(diff_targets(d).contains(&"a/x.rs".to_string()));
    }

    #[test]
    fn codex_update_uses_real_start_line() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(
            root.join("src/main.rs"),
            "fn helper() {}\n\nfn main() {\n    old\n}\n",
        )
        .unwrap();
        let p = "*** Begin Patch\n*** Update File: src/main.rs\n@@\n fn main() {\n-    old\n+    new\n }\n*** End Patch\n";
        let ops = parse_codex_patch(p).unwrap();
        let u = codex_to_unified(&ops, root).unwrap();
        assert!(u.contains("@@ -3,3 +3,3 @@"), "{u}");
        assert!(u.contains("--- a/src/main.rs"));
        assert!(u.contains("-    old"));
        assert!(u.contains("+    new"));
    }

    #[test]
    fn codex_add_rejects_malformed_line() {
        let p = "*** Begin Patch\n*** Add File: foo.txt\n+hello\nnot-a-plus\n*** End Patch\n";
        let err = parse_codex_patch(p).unwrap_err();
        assert_eq!(
            err,
            PatchParseError::InvalidHunkError {
                line_number: 4,
                message: "add foo.txt: bad line `not-a-plus` (expected '+' prefix)".into(),
            }
        );
        assert!(err.to_string().contains("bad line"), "{err}");
    }

    #[test]
    fn codex_patch_strips_heredoc_wrappers() {
        for (open, close) in [
            ("<<'EOF'", "EOF"),
            ("<<EOF", "EOF"),
            ("<<\"EOF\"", "EOF"),
            ("<<-'EOF'", "EOF"),
        ] {
            let p = format!(
                "{open}\n*** Begin Patch\n*** Add File: hello.txt\n+hi\n*** End Patch\n{close}\n"
            );
            let ops = parse_codex_patch(&p).unwrap();
            assert_eq!(ops.len(), 1, "failed for {open}");
            assert_eq!(ops[0].path(), "hello.txt");
        }
        // Unclosed heredoc gives a clear error.
        let unclosed = "<<'EOF'\n*** Begin Patch\n*** Add File: a.txt\n+x\n*** End Patch\n";
        let err = parse_codex_patch(unclosed).unwrap_err();
        assert!(
            matches!(err, PatchParseError::InvalidPatchError(_)),
            "{err:?}"
        );
        assert!(err.to_string().contains("unclosed heredoc"), "{err}");
    }

    #[test]
    fn codex_patch_validates_boundaries_and_reports_line_numbers() {
        let missing_begin = "*** Add File: a.txt\n+x\n*** End Patch\n";
        assert!(matches!(
            parse_codex_patch(missing_begin),
            Err(PatchParseError::InvalidPatchError(ref m)) if m.contains("*** Begin Patch")
        ));

        let missing_end = "*** Begin Patch\n*** Add File: a.txt\n+x\n";
        assert!(matches!(
            parse_codex_patch(missing_end),
            Err(PatchParseError::InvalidPatchError(ref m)) if m.contains("*** End Patch")
        ));

        let empty_patch = "*** Begin Patch\n*** End Patch\n";
        assert!(matches!(
            parse_codex_patch(empty_patch),
            Err(PatchParseError::InvalidPatchError(_))
        ));

        let bad_header = "*** Begin Patch\n*** Unknown: a.txt\n*** End Patch\n";
        assert_eq!(
            parse_codex_patch(bad_header).unwrap_err(),
            PatchParseError::InvalidHunkError {
                line_number: 2,
                message: "'*** Unknown: a.txt' is not a valid hunk header; expected '*** Add File: <path>', '*** Update File: <path>', '*** Delete File: <path>', or '*** End Patch'".into(),
            }
        );

        let empty_update = "*** Begin Patch\n*** Update File: a.txt\n*** End Patch\n";
        assert!(matches!(
            parse_codex_patch(empty_update),
            Err(PatchParseError::InvalidHunkError { line_number: 2, .. })
        ));

        let bad_hunk_line =
            "*** Begin Patch\n*** Update File: a.txt\n@@\n-old\nwhoami\n*** End Patch\n";
        assert!(matches!(
            parse_codex_patch(bad_hunk_line),
            Err(PatchParseError::InvalidHunkError { line_number: 5, .. })
        ));

        let trailing = "*** Begin Patch\n*** Delete File: a.txt\n*** End Patch\nextra\n";
        assert!(matches!(
            parse_codex_patch(trailing),
            Err(PatchParseError::InvalidHunkError { line_number: 4, .. })
        ));
    }

    fn ctx(root: &std::path::Path) -> ToolContext {
        ToolContext {
            session_id: "ses_1".into(),
            project_root: root.to_path_buf(),
            cwd: root.to_path_buf(),
            config: {
                let mut c = freedas_core::config::Config::default();
                c.sandbox.mode = "off".into();
                c
            },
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
        }
    }

    #[tokio::test]
    async fn apply_patch_must_not_write_outside_the_project_root() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("project");
        std::fs::create_dir(&root).unwrap();
        let root = root.canonicalize().unwrap();
        let patch = "*** Begin Patch\n*** Add File: ../escaped.txt\n+pwned\n*** End Patch\n";
        let res = ApplyPatchTool
            .execute(&json!({ "patch": patch }), &ctx(&root))
            .await;
        assert!(res.is_err(), "the patch was accepted: {res:?}");
        assert!(
            !root.parent().unwrap().join("escaped.txt").exists(),
            "apply_patch wrote outside the project root"
        );
    }

    #[tokio::test]
    async fn a_unified_diff_must_not_write_outside_the_project_root() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("project");
        std::fs::create_dir(&root).unwrap();
        let root = root.canonicalize().unwrap();
        let diff = "--- a/../escaped.txt\n+++ b/../escaped.txt\n@@ -0,0 +1 @@\n+pwned\n";
        let res = PatchTool
            .execute(&json!({ "diff": diff }), &ctx(&root))
            .await;
        assert!(res.is_err(), "the patch was accepted: {res:?}");
        assert!(
            !root.parent().unwrap().join("escaped.txt").exists(),
            "patch wrote outside the project root"
        );
    }

    #[tokio::test]
    async fn patch_honours_absolute_path_deny_rules() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let f = root.join("secret.rs");
        std::fs::write(&f, "old\n").unwrap();
        let mut c = ctx(&root);
        c.config
            .permission
            .rules
            .push(freedas_core::config::PermissionRule::new(
                "edit",
                &f.to_string_lossy(),
                "deny",
            ));
        let diff = "--- a/secret.rs\n+++ b/secret.rs\n@@ -1 +1 @@\n-old\n+new\n";
        let err = PatchTool
            .execute(&json!({ "diff": diff }), &c)
            .await
            .unwrap_err();
        assert!(
            matches!(err, FreedasError::PermissionDenied { .. }),
            "{err:?}"
        );
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "old\n");
    }

    #[tokio::test]
    async fn patch_checks_the_file_it_actually_writes() {
        // `patch -p1` strips the first component of the header, so a header
        // `x/secret.rs` is written as `secret.rs`. The file that is written
        // must be the file that was checked.
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::create_dir_all(root.join("x")).unwrap();
        std::fs::write(root.join("secret.rs"), "old\n").unwrap();
        std::fs::write(root.join("x/secret.rs"), "old\n").unwrap();
        let mut c = ctx(&root);
        c.config
            .permission
            .rules
            .push(freedas_core::config::PermissionRule::new(
                "edit",
                &root.join("secret.rs").to_string_lossy(),
                "deny",
            ));
        let diff = "--- x/secret.rs\n+++ x/secret.rs\n@@ -1 +1 @@\n-old\n+new\n";
        let err = PatchTool
            .execute(&json!({ "diff": diff }), &c)
            .await
            .unwrap_err();
        assert!(
            matches!(err, FreedasError::PermissionDenied { .. }),
            "{err:?}"
        );
        assert_eq!(
            std::fs::read_to_string(root.join("secret.rs")).unwrap(),
            "old\n"
        );
    }

    #[tokio::test]
    async fn applies_unified_diff_and_rejects_bad_hunk() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::write(root.join("a.txt"), "hello\n").unwrap();
        let good = "--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-hello\n+world\n";
        PatchTool
            .execute(&json!({ "diff": good }), &ctx(root))
            .await
            .unwrap();
        assert_eq!(
            std::fs::read_to_string(root.join("a.txt")).unwrap(),
            "world\n"
        );

        // A hunk that does not match must fail and leave the file untouched.
        let bad = "--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-nope\n+other\n";
        assert!(
            PatchTool
                .execute(&json!({ "diff": bad }), &ctx(root))
                .await
                .is_err()
        );
        assert_eq!(
            std::fs::read_to_string(root.join("a.txt")).unwrap(),
            "world\n"
        );
    }

    #[tokio::test]
    async fn codex_patch_adds_updates_and_deletes() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::write(root.join("keep.txt"), "old\n").unwrap();
        std::fs::write(root.join("gone.txt"), "bye\n").unwrap();
        let patch = "*** Begin Patch\n\
*** Add File: new.txt\n\
+added\n\
*** Update File: keep.txt\n\
@@\n\
-old\n\
+new\n\
*** Delete File: gone.txt\n\
*** End Patch\n";
        ApplyPatchTool
            .execute(&json!({ "patch": patch }), &ctx(root))
            .await
            .unwrap();
        assert_eq!(
            std::fs::read_to_string(root.join("new.txt")).unwrap(),
            "added\n"
        );
        assert_eq!(
            std::fs::read_to_string(root.join("keep.txt")).unwrap(),
            "new\n"
        );
        assert!(!root.join("gone.txt").exists());
    }

    #[tokio::test]
    async fn codex_delete_only_patch_applies() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::write(root.join("gone.txt"), "bye\n").unwrap();
        ApplyPatchTool
            .execute(
                &json!({"patch": "*** Begin Patch\n*** Delete File: gone.txt\n*** End Patch\n"}),
                &ctx(root),
            )
            .await
            .unwrap();
        assert!(!root.join("gone.txt").exists());

        // A missing delete target is rejected before anything is written.
        std::fs::write(root.join("keep.txt"), "old\n").unwrap();
        let patch = "*** Begin Patch\n*** Update File: keep.txt\n@@\n-old\n+new\n*** Delete File: missing.txt\n*** End Patch\n";
        assert!(
            ApplyPatchTool
                .execute(&json!({ "patch": patch }), &ctx(root))
                .await
                .is_err()
        );
        assert_eq!(
            std::fs::read_to_string(root.join("keep.txt")).unwrap(),
            "old\n"
        );
    }

    #[test]
    fn codex_add() {
        let dir = tempfile::tempdir().unwrap();
        let p = "*** Begin Patch\n*** Add File: foo.txt\n+hello\n+world\n*** End Patch\n";
        let ops = parse_codex_patch(p).unwrap();
        let u = codex_to_unified(&ops, dir.path()).unwrap();
        assert!(u.contains("--- /dev/null"));
        assert!(u.contains("+hello"));
    }

    #[tokio::test]
    async fn codex_patch_supports_move_anchor_crlf_and_fuzzy_match() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::write(
            root.join("old.rs"),
            "fn alpha() {\r\n    let x = 1;  \r\n}\r\n\r\nfn beta() {\r\n    let x = 1;\r\n}\r\n",
        )
        .unwrap();
        let patch = "*** Begin Patch\n\
*** Update File: old.rs\n\
*** Move to: sub/renamed.rs\n\
@@ fn beta()\n\
-    let x = 1;\n\
+    let x = 2;\n\
*** End Patch\n";
        ApplyPatchTool
            .execute(&json!({ "patch": patch }), &ctx(&root))
            .await
            .unwrap();
        assert!(!root.join("old.rs").exists());
        let body = std::fs::read_to_string(root.join("sub/renamed.rs")).unwrap();
        assert!(
            body.contains("\r\n"),
            "CRLF line endings should be preserved"
        );
        assert!(body.contains("fn alpha() {\r\n    let x = 1;"));
        assert!(body.contains("fn beta() {\r\n    let x = 2;"));
    }

    #[test]
    fn hunks_preserve_missing_trailing_newline() {
        let hunks = vec![CodexHunk {
            anchor: None,
            lines: vec![('-', "old".into()), ('+', "new".into())],
            end_of_file: false,
        }];
        let out = apply_hunks_in_memory("f.txt", "old", &hunks).unwrap();
        assert_eq!(out, "new", "no trailing newline may be added");
        let out = apply_hunks_in_memory("f.txt", "old\n", &hunks).unwrap();
        assert_eq!(out, "new\n");
    }

    #[tokio::test]
    async fn codex_add_and_move_never_overwrite_existing_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::write(root.join("exists.txt"), "keep\n").unwrap();
        std::fs::write(root.join("src.txt"), "one\n").unwrap();
        let add = "*** Begin Patch\n*** Add File: exists.txt\n+replacement\n*** End Patch\n";
        assert!(
            ApplyPatchTool
                .execute(&json!({ "patch": add }), &ctx(&root))
                .await
                .is_err()
        );
        assert_eq!(
            std::fs::read_to_string(root.join("exists.txt")).unwrap(),
            "keep\n"
        );

        let mv = "*** Begin Patch\n*** Update File: src.txt\n*** Move to: exists.txt\n@@\n-one\n+two\n*** End Patch\n";
        assert!(
            ApplyPatchTool
                .execute(&json!({ "patch": mv }), &ctx(&root))
                .await
                .is_err()
        );
        assert_eq!(
            std::fs::read_to_string(root.join("exists.txt")).unwrap(),
            "keep\n"
        );
        assert_eq!(
            std::fs::read_to_string(root.join("src.txt")).unwrap(),
            "one\n"
        );
    }

    #[tokio::test]
    async fn codex_patch_is_atomic_across_files_on_bad_hunk() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::write(root.join("a.txt"), "one\n").unwrap();
        std::fs::write(root.join("b.txt"), "two\n").unwrap();
        let patch = "*** Begin Patch\n\
*** Update File: a.txt\n\
@@\n\
-one\n\
+ONE\n\
*** Update File: b.txt\n\
@@\n\
-DOES_NOT_EXIST\n\
+TWO\n\
*** End Patch\n";
        assert!(
            ApplyPatchTool
                .execute(&json!({ "patch": patch }), &ctx(&root))
                .await
                .is_err()
        );
        assert_eq!(
            std::fs::read_to_string(root.join("a.txt")).unwrap(),
            "one\n"
        );
    }

    #[tokio::test]
    async fn patch_tool_builds_policy_with_relative_writable_roots() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let proj = root.join("proj");
        let extra = root.join("extra");
        let nested = proj.join("nested");
        std::fs::create_dir_all(&proj).unwrap();
        std::fs::create_dir_all(&extra).unwrap();
        std::fs::create_dir_all(&nested).unwrap();

        let mut c = ctx(&proj);
        c.config.sandbox.writable_roots = vec!["../extra".into(), "./nested".into()];
        let pol = crate::build_sandbox_policy(&c, &proj, "deny", 60_000, false, &[]);
        assert!(pol.write.contains(&proj), "{:?}", pol.write);
        assert!(pol.write.contains(&extra), "{:?}", pol.write);
        assert!(pol.write.contains(&nested), "{:?}", pol.write);

        // 1. Explicit `path` inside `../extra` runs `-d <extra> -- f.txt` cleanly
        // on both GNU and BSD `patch`, leaving any same-named `proj/f.txt` intact.
        c.auto = true;
        std::fs::write(proj.join("f.txt"), "keep-proj\n").unwrap();
        std::fs::write(extra.join("f.txt"), "old\n").unwrap();
        let clean_diff = "--- a/f.txt\n+++ b/f.txt\n@@ -1 +1 @@\n-old\n+via-path\n";
        let out = PatchTool
            .execute(
                &json!({ "path": extra.join("f.txt"), "diff": clean_diff }),
                &c,
            )
            .await
            .unwrap();
        assert!(out.content.contains("patch") || !out.content.is_empty());
        assert_eq!(
            std::fs::read_to_string(extra.join("f.txt")).unwrap(),
            "via-path\n"
        );
        assert_eq!(
            std::fs::read_to_string(proj.join("f.txt")).unwrap(),
            "keep-proj\n"
        );

        // 2. Unified diff using `../extra/f.txt` headers is rebased to `-d <extra>`
        // without `..` segments so GNU `patch` accepts it on Linux as well as macOS.
        let rel_diff =
            "--- a/../extra/f.txt\n+++ b/../extra/f.txt\n@@ -1 +1 @@\n-via-path\n+rebased\n";
        let inv = prepare_patch_invocation(&c, rel_diff, None).unwrap();
        assert_eq!(inv.work_dir, extra);
        assert!(!inv.diff.contains(".."), "{}", inv.diff);
        PatchTool
            .execute(&json!({ "diff": rel_diff }), &c)
            .await
            .unwrap();
        assert_eq!(
            std::fs::read_to_string(extra.join("f.txt")).unwrap(),
            "rebased\n"
        );

        // 3. Relative `./nested` writable root works via `PatchTool` (both diff
        // and pinned `path`) and via `ApplyPatchTool` alongside `../extra`.
        std::fs::write(nested.join("n.txt"), "n1\n").unwrap();
        let nested_diff = "--- a/nested/n.txt\n+++ b/nested/n.txt\n@@ -1 +1 @@\n-n1\n+n2\n";
        PatchTool
            .execute(&json!({ "diff": nested_diff }), &c)
            .await
            .unwrap();
        assert_eq!(
            std::fs::read_to_string(nested.join("n.txt")).unwrap(),
            "n2\n"
        );

        let codex_patch = "*** Begin Patch\n\
*** Update File: ../extra/f.txt\n\
@@\n\
-rebased\n\
+codex-extra\n\
*** Update File: nested/n.txt\n\
@@\n\
-n2\n\
+n3\n\
*** End Patch\n";
        ApplyPatchTool
            .execute(&json!({ "patch": codex_patch }), &c)
            .await
            .unwrap();
        assert_eq!(
            std::fs::read_to_string(extra.join("f.txt")).unwrap(),
            "codex-extra\n"
        );
        assert_eq!(
            std::fs::read_to_string(nested.join("n.txt")).unwrap(),
            "n3\n"
        );

        // 4. Verify real OS sandbox execution when available.
        if freedas_sandbox::available() {
            let mut sc = c.clone();
            sc.sandbox = true;
            sc.config.sandbox.mode = "on".into();
            sc.config.sandbox.policy = "workspace-write".into();
            let sbx_diff = "--- a/f.txt\n+++ b/f.txt\n@@ -1 +1 @@\n-codex-extra\n+sandboxed\n";
            PatchTool
                .execute(
                    &json!({ "path": extra.join("f.txt"), "diff": sbx_diff }),
                    &sc,
                )
                .await
                .unwrap();
            assert_eq!(
                std::fs::read_to_string(extra.join("f.txt")).unwrap(),
                "sandboxed\n"
            );
        }
    }

    #[tokio::test]
    async fn patch_invocation_rebases_headers_and_preserves_hunk_payload() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let proj = root.join("proj");
        let extra = root.join("extra");
        std::fs::create_dir_all(&proj).unwrap();
        std::fs::create_dir_all(&extra).unwrap();

        let mut c = ctx(&proj);
        c.config.sandbox.writable_roots = vec!["../extra".into()];

        let diff = "--- a/../extra/notes.md\n\
+++ b/../extra/notes.md\n\
@@ -1,2 +1,2 @@\n\
--- a/../keep_literal\n\
+++ b/../keep_literal\n\
 context\n";
        let inv = prepare_patch_invocation(&c, diff, None).unwrap();
        assert_eq!(inv.work_dir, extra);
        assert!(inv.diff.starts_with("--- a/notes.md\n+++ b/notes.md\n"));
        assert!(
            inv.diff
                .contains("--- a/../keep_literal\n+++ b/../keep_literal\n")
        );

        // Reject combining `path` with a multi-file diff.
        std::fs::write(proj.join("a.txt"), "a\n").unwrap();
        std::fs::write(proj.join("b.txt"), "b\n").unwrap();
        let multi = "--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-a\n+A\n\
--- a/b.txt\n+++ b/b.txt\n@@ -1 +1 @@\n-b\n+B\n";
        let err = PatchTool
            .execute(&json!({ "path": "a.txt", "diff": multi }), &c)
            .await
            .unwrap_err();
        assert!(err.to_string().contains("single-file"), "{err}");

        // Reject a single diff whose `..` traversal spans two distinct writable roots.
        let cross_root = "--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-a\n+A\n\
--- a/../extra/f.txt\n+++ b/../extra/f.txt\n@@ -1 +1 @@\n-old\n+new\n";
        std::fs::write(extra.join("f.txt"), "old\n").unwrap();
        let err = PatchTool
            .execute(&json!({ "diff": cross_root }), &c)
            .await
            .unwrap_err();
        assert!(err.to_string().contains("multiple writable roots"), "{err}");
    }

    #[tokio::test]
    async fn codex_patch_rejects_conflicting_multi_ops_atomically_and_folds_unicode_punct() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::write(root.join("a.txt"), "one\n").unwrap();
        std::fs::write(root.join("b.txt"), "two\n").unwrap();

        let cases = [
            // Duplicate delete after valid update to another file.
            "*** Begin Patch\n\
*** Update File: a.txt\n\
@@\n\
-one\n\
+ONE\n\
*** Delete File: b.txt\n\
*** Delete File: b.txt\n\
*** End Patch\n",
            // Update followed by delete on the same file.
            "*** Begin Patch\n\
*** Update File: a.txt\n\
@@\n\
-one\n\
+ONE\n\
*** Update File: b.txt\n\
@@\n\
-two\n\
+TWO\n\
*** Delete File: b.txt\n\
*** End Patch\n",
            // Same source moved twice to distinct destinations.
            "*** Begin Patch\n\
*** Update File: b.txt\n\
*** Move to: c.txt\n\
@@\n\
-two\n\
+C\n\
*** Update File: b.txt\n\
*** Move to: d.txt\n\
@@\n\
-two\n\
+D\n\
*** End Patch\n",
        ];

        for patch in cases {
            let err = ApplyPatchTool
                .execute(&json!({ "patch": patch }), &ctx(&root))
                .await
                .unwrap_err();
            assert!(
                err.to_string().contains("conflicting operations"),
                "unexpected error for conflicting ops: {err}"
            );
            assert_eq!(
                std::fs::read_to_string(root.join("a.txt")).unwrap(),
                "one\n"
            );
            assert_eq!(
                std::fs::read_to_string(root.join("b.txt")).unwrap(),
                "two\n"
            );
            assert!(!root.join("c.txt").exists());
            assert!(!root.join("d.txt").exists());
        }

        let lines = vec!["\u{00A0}let s = \u{201C}hi\u{201D}; // a \u{2014} b ".to_string()];
        assert_eq!(
            seek_sequence(&lines, &["let s = \"hi\"; // a - b"], 0, false),
            Some(0)
        );
    }

    #[cfg(unix)]
    fn pid_alive(pid: i32) -> bool {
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
    async fn wait_until_pid_dead(pid: i32) -> bool {
        for _ in 0..100 {
            if !pid_alive(pid) {
                return true;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        !pid_alive(pid)
    }

    #[cfg(unix)]
    async fn wait_for_marker(path: &std::path::Path, lines_needed: usize) -> Vec<i32> {
        for _ in 0..300 {
            if let Ok(text) = std::fs::read_to_string(path) {
                let parsed: Vec<i32> = text
                    .lines()
                    .filter_map(|l| l.trim().parse::<i32>().ok())
                    .collect();
                if parsed.len() >= lines_needed {
                    return parsed;
                }
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        panic!("timed out waiting for marker file {}", path.display());
    }

    #[cfg(unix)]
    struct TestPidGuard(Vec<i32>);

    #[cfg(unix)]
    impl Drop for TestPidGuard {
        fn drop(&mut self) {
            for &pid in &self.0 {
                if let Ok(pgid) = u32::try_from(pid) {
                    crate::kill_process_group_now(pgid);
                }
            }
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn run_patch_timeout_and_drop_kill_process_group_and_cap_output() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let c = ctx(&root);

        // 1. Timeout kills both the patch wrapper and its forked grandchild.
        let marker_timeout = root.join("timeout_pids.txt");
        let timeout_script = format!(
            "sleep 30 &\nchild=$!\nprintf '%s\\n%s\\n' \"$$\" \"$child\" > \"{0}.tmp\"\nmv \"{0}.tmp\" \"{0}\"\nwait",
            marker_timeout.display()
        );
        let args = vec!["/bin/sh".into(), "-c".into(), timeout_script];
        let err = run_patch_with_limits(
            &c,
            &args,
            "diff",
            std::time::Duration::from_millis(150),
            crate::MAX_OUTPUT,
        )
        .await
        .unwrap_err();
        assert!(err.to_string().contains("patch timed out"), "{err}");
        let pids = wait_for_marker(&marker_timeout, 2).await;
        let _guard_timeout = TestPidGuard(pids.clone());
        assert!(
            wait_until_pid_dead(pids[0]).await,
            "shell pid {} survived timeout",
            pids[0]
        );
        assert!(
            wait_until_pid_dead(pids[1]).await,
            "grandchild pid {} survived timeout",
            pids[1]
        );

        // 2. Dropping an in-flight run_patch future kills its forked process group.
        let marker_drop = root.join("drop_pids.txt");
        let drop_script = format!(
            "sleep 30 &\nchild=$!\nprintf '%s\\n%s\\n' \"$$\" \"$child\" > \"{0}.tmp\"\nmv \"{0}.tmp\" \"{0}\"\nwait",
            marker_drop.display()
        );
        let drop_args = vec!["/bin/sh".into(), "-c".into(), drop_script];
        let drop_pids = {
            let mut fut = Box::pin(run_patch_with_limits(
                &c,
                &drop_args,
                "diff",
                std::time::Duration::from_secs(30),
                crate::MAX_OUTPUT,
            ));
            tokio::select! {
                biased;
                res = &mut fut => panic!("expected run_patch to wait until dropped, got {res:?}"),
                pids = wait_for_marker(&marker_drop, 2) => pids,
            }
        };
        let _guard_drop = TestPidGuard(drop_pids.clone());
        assert!(
            wait_until_pid_dead(drop_pids[0]).await,
            "shell pid {} survived future drop",
            drop_pids[0]
        );
        assert!(
            wait_until_pid_dead(drop_pids[1]).await,
            "grandchild pid {} survived future drop",
            drop_pids[1]
        );

        // 3. Runaway stdout/stderr output is capped without OOM or pipe deadlock.
        let cap_args = vec![
            "/bin/sh".into(),
            "-c".into(),
            "head -c 65536 /dev/zero | tr '\\0' 'A'; head -c 65536 /dev/zero | tr '\\0' 'B' >&2"
                .into(),
        ];
        let (ok, stdout, stderr) =
            run_patch_with_limits(&c, &cap_args, "", std::time::Duration::from_secs(5), 512)
                .await
                .unwrap();
        assert!(ok);
        assert_eq!(stdout.len(), 512);
        assert_eq!(stderr.len(), 512);
        assert!(stdout.bytes().all(|b| b == b'A'));
        assert!(stderr.bytes().all(|b| b == b'B'));
    }
}
