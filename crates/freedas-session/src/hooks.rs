//! Declarative lifecycle hooks (`hooks.json`), compatible with Codex and
//! Claude hook schemas.
//!
//! Global hooks live at `<config_dir>/hooks.json`. Project hooks live at
//! `<project_root>/.freedas/hooks.json` and fail closed unless
//! `trust_project_code` is enabled.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub const HOOK_EVENTS: &[&str] = &[
    "SessionStart",
    "SessionEnd",
    "UserPromptSubmit",
    "PreToolUse",
    "PostToolUse",
    "PermissionRequest",
    "PreCompact",
    "PostCompact",
    "SubagentStart",
    "SubagentStop",
    "Stop",
    "Interrupt",
];

const DEFAULT_TIMEOUT_SECS: u64 = 10;
const MAX_TIMEOUT_SECS: u64 = 60;
const MAX_HOOK_OUTPUT: usize = 64 * 1024;

#[derive(Debug, Clone, Deserialize)]
struct HookFileRaw {
    #[serde(default)]
    hooks: Option<BTreeMap<String, Vec<HookGroupRaw>>>,
    #[serde(flatten)]
    top: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
struct HookGroupRaw {
    #[serde(default)]
    matcher: Option<String>,
    #[serde(default)]
    hooks: Vec<HookHandlerRaw>,
}

#[derive(Debug, Clone, Deserialize)]
struct HookHandlerRaw {
    #[serde(rename = "type", default = "default_type")]
    kind: String,
    command: String,
    #[serde(default)]
    timeout: Option<u64>,
}

fn default_type() -> String {
    "command".into()
}

#[derive(Debug, Clone, Serialize)]
pub struct HookEntry {
    pub event: String,
    pub matcher: Option<String>,
    pub command: String,
    pub timeout_secs: u64,
    pub source: String,
    pub from_project: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Default)]
pub struct HookOutcome {
    pub blocked: bool,
    pub allowed: bool,
    pub stop: bool,
    pub reason: Option<String>,
    pub additional_context: Vec<String>,
    pub updated_input: Option<Value>,
}

#[derive(Debug, Clone, Default)]
pub struct HookRegistry {
    entries: Vec<HookEntry>,
}

impl HookRegistry {
    /// Load hooks from user config and (if present) project `.freedas/hooks.json`.
    /// When `enabled` is false or no files exist, returns an empty registry with
    /// minimal filesystem overhead.
    pub fn load(
        config_dir: &Path,
        project_root: &Path,
        trust_project: bool,
        enabled: bool,
    ) -> Self {
        let mut entries = Vec::new();
        let user_path = config_dir.join("hooks.json");
        if user_path.is_file() {
            load_file(&user_path, false, enabled, &mut entries);
        }
        let proj_path = project_root.join(".freedas").join("hooks.json");
        if proj_path.is_file() {
            load_file(&proj_path, true, enabled && trust_project, &mut entries);
        }
        Self { entries }
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn entries(&self) -> &[HookEntry] {
        &self.entries
    }

    pub fn has_event(&self, event: &str) -> bool {
        self.entries.iter().any(|e| e.active && e.event == event)
    }

    /// Run all active hooks matching `(event, target)` sequentially.
    pub async fn run(
        &self,
        event: &str,
        target: Option<&str>,
        session_id: &str,
        project_root: &Path,
        payload: Value,
    ) -> HookOutcome {
        let mut outcome = HookOutcome::default();
        if self.entries.is_empty() {
            return outcome;
        }
        let matching: Vec<&HookEntry> = self
            .entries
            .iter()
            .filter(|e| e.active && e.event == event && matcher_hits(e.matcher.as_deref(), target))
            .collect();
        if matching.is_empty() {
            return outcome;
        }

        let mut input = match payload {
            Value::Object(map) => map,
            other => {
                let mut m = serde_json::Map::new();
                m.insert("data".into(), other);
                m
            }
        };
        input.insert("hook_event_name".into(), json!(event));
        input.insert("session_id".into(), json!(session_id));
        input.insert("cwd".into(), json!(project_root.to_string_lossy()));
        let stdin_json = Value::Object(input).to_string();

        for entry in matching {
            match run_one(entry, session_id, project_root, &stdin_json).await {
                Ok((0, stdout, _stderr)) => {
                    apply_hook_stdout(&stdout, &mut outcome);
                    if outcome.blocked || outcome.stop {
                        break;
                    }
                }
                Ok((2, stdout, stderr)) => {
                    outcome.blocked = true;
                    let msg = if !stderr.trim().is_empty() {
                        stderr.trim().to_string()
                    } else if !stdout.trim().is_empty() {
                        stdout.trim().to_string()
                    } else {
                        format!("blocked by {event} hook")
                    };
                    outcome.reason = Some(msg);
                    break;
                }
                Ok((code, _, stderr)) => {
                    eprintln!(
                        "warning: hook {event} ({}) exited {code}: {}",
                        entry.source,
                        stderr.trim()
                    );
                }
                Err(e) => {
                    eprintln!("warning: hook {event} ({}) failed: {e}", entry.source);
                }
            }
        }
        outcome
    }
}

fn load_file(path: &Path, from_project: bool, active: bool, out: &mut Vec<HookEntry>) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return;
    };
    let Ok(raw) = serde_json::from_str::<HookFileRaw>(&text) else {
        eprintln!("warning: {}: invalid hooks.json; ignoring", path.display());
        return;
    };
    let groups_map: BTreeMap<String, Vec<HookGroupRaw>> = if let Some(h) = raw.hooks {
        h
    } else {
        raw.top
            .into_iter()
            .filter_map(|(k, v)| {
                serde_json::from_value::<Vec<HookGroupRaw>>(v)
                    .ok()
                    .map(|g| (k, g))
            })
            .collect()
    };
    let source = path.display().to_string();
    for (event, groups) in groups_map {
        if !HOOK_EVENTS.contains(&event.as_str()) {
            continue;
        }
        for group in groups {
            for handler in group.hooks {
                if handler.kind != "command" || handler.command.trim().is_empty() {
                    continue;
                }
                out.push(HookEntry {
                    event: event.clone(),
                    matcher: group.matcher.clone().filter(|m| !m.trim().is_empty()),
                    command: handler.command,
                    timeout_secs: handler
                        .timeout
                        .unwrap_or(DEFAULT_TIMEOUT_SECS)
                        .clamp(1, MAX_TIMEOUT_SECS),
                    source: source.clone(),
                    from_project,
                    active,
                });
            }
        }
    }
}

fn matcher_hits(matcher: Option<&str>, target: Option<&str>) -> bool {
    let Some(pat) = matcher else {
        return true;
    };
    let pat = pat.trim();
    if pat == "*" || pat == ".*" || pat.is_empty() {
        return true;
    }
    let Some(val) = target else {
        return true;
    };
    pat.split('|').any(|raw| {
        let alt = raw
            .trim()
            .trim_start_matches('^')
            .trim_end_matches('$')
            .replace(".*", "*");
        wildcard_match(&alt, val)
    })
}

fn wildcard_match(pat: &str, val: &str) -> bool {
    let (p, v): (Vec<char>, Vec<char>) = (pat.chars().collect(), val.chars().collect());
    let (mut pi, mut vi, mut star_p, mut star_v) = (0, 0, usize::MAX, 0);
    while vi < v.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == v[vi]) {
            pi += 1;
            vi += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_p = pi;
            star_v = vi;
            pi += 1;
        } else if star_p != usize::MAX {
            pi = star_p + 1;
            star_v += 1;
            vi = star_v;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

fn apply_hook_stdout(stdout: &str, out: &mut HookOutcome) {
    let trimmed = stdout.trim();
    if trimmed.is_empty() {
        return;
    }
    let Ok(v) = serde_json::from_str::<Value>(trimmed) else {
        return;
    };
    if v.get("continue").and_then(Value::as_bool) == Some(false) {
        out.stop = true;
        if let Some(r) = v
            .get("stopReason")
            .or_else(|| v.get("reason"))
            .and_then(Value::as_str)
        {
            out.reason = Some(r.to_string());
        }
    }
    if let Some(decision) = v.get("decision").and_then(Value::as_str) {
        if matches!(decision, "block" | "deny") {
            out.blocked = true;
            if let Some(r) = v.get("reason").and_then(Value::as_str) {
                out.reason = Some(r.to_string());
            }
        } else if decision == "allow" {
            out.allowed = true;
        }
    }
    if let Some(specific) = v.get("hookSpecificOutput") {
        if let Some(d) = specific
            .get("permissionDecision")
            .or_else(|| specific.get("decision").and_then(|x| x.get("behavior")))
            .and_then(Value::as_str)
        {
            if matches!(d, "deny" | "block") {
                out.blocked = true;
                if let Some(r) = specific
                    .get("permissionDecisionReason")
                    .or_else(|| specific.get("message"))
                    .and_then(Value::as_str)
                {
                    out.reason = Some(r.to_string());
                }
            } else if d == "allow" {
                out.allowed = true;
            }
        }
        if let Some(ctx) = specific.get("additionalContext").and_then(Value::as_str)
            && !ctx.trim().is_empty()
        {
            out.additional_context.push(ctx.to_string());
        }
        if let Some(upd) = specific.get("updatedInput")
            && upd.is_object()
        {
            out.updated_input = Some(upd.clone());
        }
    }
    for key in ["additionalContext", "systemMessage"] {
        if let Some(ctx) = v.get(key).and_then(Value::as_str)
            && !ctx.trim().is_empty()
        {
            out.additional_context.push(ctx.to_string());
        }
    }
}

/// Drain a hook pipe completely while retaining only `cap` bytes. Simply
/// stopping at the cap would leave the pipe full, block a noisy hook writer,
/// and turn an otherwise successful hook into a timeout.
async fn drain_capped<R: tokio::io::AsyncRead + Unpin>(
    pipe: &mut R,
    buf: &mut Vec<u8>,
    cap: usize,
) {
    let mut chunk = [0u8; 8192];
    loop {
        match pipe.read(&mut chunk).await {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                let keep = cap.saturating_sub(buf.len()).min(n);
                if keep > 0 {
                    buf.extend_from_slice(&chunk[..keep]);
                }
            }
        }
    }
}

async fn run_one(
    entry: &HookEntry,
    session_id: &str,
    project_root: &Path,
    stdin_json: &str,
) -> std::result::Result<(i32, String, String), String> {
    let mut cmd = tokio::process::Command::new("/bin/sh");
    cmd.args(["-c", &entry.command])
        .current_dir(project_root)
        .env_clear()
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);
    // Keep only safe runtime env vars; never pass provider keys into hooks.
    for key in ["PATH", "HOME", "USER", "LANG", "LC_ALL", "TERM", "TMPDIR"] {
        if let Ok(val) = std::env::var(key) {
            cmd.env(key, val);
        }
    }
    cmd.env("FREEDAS_HOOK_EVENT", &entry.event)
        .env("FREEDAS_SESSION_ID", session_id)
        .env("FREEDAS_PROJECT_ROOT", project_root);

    let mut child = cmd.spawn().map_err(|e| format!("spawn hook: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        let bytes = stdin_json.as_bytes().to_vec();
        tokio::spawn(async move {
            let _ = stdin.write_all(&bytes).await;
            let _ = stdin.shutdown().await;
        });
    }
    let mut out_pipe = child.stdout.take();
    let mut err_pipe = child.stderr.take();
    let out_task = tokio::spawn(async move {
        let mut buf = Vec::new();
        if let Some(p) = out_pipe.as_mut() {
            drain_capped(p, &mut buf, MAX_HOOK_OUTPUT).await;
        }
        buf
    });
    let err_task = tokio::spawn(async move {
        let mut buf = Vec::new();
        if let Some(p) = err_pipe.as_mut() {
            drain_capped(p, &mut buf, MAX_HOOK_OUTPUT).await;
        }
        buf
    });

    let status =
        match tokio::time::timeout(Duration::from_secs(entry.timeout_secs), child.wait()).await {
            Ok(Ok(s)) => s,
            Ok(Err(e)) => return Err(format!("wait hook: {e}")),
            Err(_) => {
                let _ = child.kill().await;
                let _ = child.wait().await;
                out_task.abort();
                err_task.abort();
                return Err(format!("hook timed out after {}s", entry.timeout_secs));
            }
        };
    let stdout = String::from_utf8_lossy(&out_task.await.unwrap_or_default()).to_string();
    let stderr = String::from_utf8_lossy(&err_task.await.unwrap_or_default()).to_string();
    Ok((status.code().unwrap_or(1), stdout, stderr))
}

/// Optional turn-completion notify hook (`config.notify`), spawned detached
/// with a compact JSON summary argument (never blocks turn completion).
pub fn fire_notify(notify: Option<&[String]>, project_root: &Path, payload: Value) {
    let Some(argv) = notify else {
        return;
    };
    let Some((prog, args)) = argv.split_first() else {
        return;
    };
    let mut cmd = std::process::Command::new(prog);
    cmd.args(args)
        .arg(payload.to_string())
        .current_dir(project_root)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let _ = cmd.spawn();
}

/// Canonical project path helper for hooks display.
pub fn project_hooks_path(project_root: &Path) -> PathBuf {
    project_root.join(".freedas").join("hooks.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn hooks_block_on_exit_2_and_respect_project_trust_gate() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = dir.path().join("cfg");
        let proj = dir.path().join("proj");
        std::fs::create_dir_all(&cfg).unwrap();
        std::fs::create_dir_all(proj.join(".freedas")).unwrap();

        std::fs::write(
            cfg.join("hooks.json"),
            r#"{
                "hooks": {
                    "PreToolUse": [{
                        "matcher": "bash",
                        "hooks": [{ "type": "command", "command": "echo 'blocked by policy' >&2; exit 2" }]
                    }],
                    "UserPromptSubmit": [{
                        "hooks": [{ "type": "command", "command": "echo '{\"additionalContext\":\"ctx note\"}'" }]
                    }]
                }
            }"#,
        )
        .unwrap();
        std::fs::write(
            proj.join(".freedas/hooks.json"),
            r#"{
                "hooks": {
                    "PreToolUse": [{
                        "matcher": "read",
                        "hooks": [{ "type": "command", "command": "exit 2" }]
                    }]
                }
            }"#,
        )
        .unwrap();

        // Untrusted project: user hooks run, project hook is loaded inactive.
        let reg = HookRegistry::load(&cfg, &proj, false, true);
        assert_eq!(reg.entries().len(), 3);
        let read_out = reg
            .run("PreToolUse", Some("read"), "ses_1", &proj, json!({}))
            .await;
        assert!(!read_out.blocked, "untrusted project hook must not execute");

        let bash_out = reg
            .run("PreToolUse", Some("bash"), "ses_1", &proj, json!({}))
            .await;
        assert!(bash_out.blocked);
        assert_eq!(bash_out.reason.as_deref(), Some("blocked by policy"));

        let prompt_out = reg
            .run(
                "UserPromptSubmit",
                None,
                "ses_1",
                &proj,
                json!({"prompt": "hi"}),
            )
            .await;
        assert!(!prompt_out.blocked);
        assert_eq!(prompt_out.additional_context, vec!["ctx note".to_string()]);

        // Trusted project: project hook executes too.
        let trusted = HookRegistry::load(&cfg, &proj, true, true);
        let read_out = trusted
            .run("PreToolUse", Some("read"), "ses_1", &proj, json!({}))
            .await;
        assert!(read_out.blocked);
    }

    #[tokio::test]
    async fn noisy_hook_output_is_capped_without_timing_out() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = dir.path().join("cfg");
        let proj = dir.path().join("proj");
        std::fs::create_dir_all(&cfg).unwrap();
        std::fs::create_dir_all(&proj).unwrap();
        std::fs::write(
            cfg.join("hooks.json"),
            serde_json::json!({
                "hooks": {
                    "UserPromptSubmit": [{
                        "hooks": [{
                            "type": "command",
                            "command": "python3 -c \"import sys; sys.stdout.write('x'*200000)\"",
                            "timeout": 5
                        }]
                    }]
                }
            })
            .to_string(),
        )
        .unwrap();
        let reg = HookRegistry::load(&cfg, &proj, false, true);
        let out = reg
            .run("UserPromptSubmit", None, "ses_noise", &proj, json!({}))
            .await;
        assert!(
            !out.blocked && !out.stop,
            "noisy hook must complete: {out:?}"
        );
    }
}
