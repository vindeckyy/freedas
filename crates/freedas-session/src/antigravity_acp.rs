//! Thin-client Antigravity ACP runtime (`agy acp --stdio`).
//!
//! To stay strictly within Google Antigravity's Terms of Service:
//! - Only executes unmodified official `agy acp --stdio` when explicitly pinned
//!   to `antigravity/<model>`.
//! - Never injects custom `freedas` system instructions or replays synthetic
//!   transcripts over consumer OAuth; follow-up turns resume Antigravity's own
//!   native session (`session/resume` + `antigravity_session_id`).
//! - Blocks automated subagent loops and autonomous `/goal` loops cleanly.
//! - Prompts/tool approvals bridge interactively through `session/request_permission`.

use std::collections::HashMap;
use std::path::Path;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use freedas_core::{FreedasError, Result};
use freedas_provider::{ImageInput, ProviderError};
use serde_json::{Value, json};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{ChildStdin, ChildStdout, Command};
use tokio_util::sync::CancellationToken;

use crate::hooks::{self, HookRegistry};
use crate::interactive::{
    self, ApprovalDecision, InteractiveApprover, PermissionRequest, RunEventSink,
};
use crate::{
    ChildGroupGuard as AcpChildGuard, ProgressSink, QuotaWarnState, RunResult, Runner, StepBuffer,
    UsageTotals, actionable_provider_error, build_tool_event, configure_process_group,
    report_tool_started, tool_event_chunk,
};

const ACP_INIT_TIMEOUT: Duration = Duration::from_secs(20);
const ACP_CONTROL_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_STDERR_BYTES: usize = 8 * 1024;

pub(crate) fn is_antigravity_provider(provider_id: &str) -> bool {
    freedas_provider::normalize_provider_id(provider_id)
        == freedas_provider::antigravity::PROVIDER_ID
}

pub(crate) struct AntigravityTurnArgs<'a> {
    pub session_id: &'a str,
    pub user_msg: &'a str,
    pub project_root: &'a Path,
    pub agent: &'a str,
    pub model_id: &'a str,
    pub variant: Option<&'a str>,
    pub prompt: &'a str,
    pub images: &'a [ImageInput],
    pub auto: bool,
    pub manual: bool,
    pub plan_posture: bool,
    pub headless: bool,
    pub is_subagent: bool,
    pub goal: Option<&'a str>,
    pub progress: &'a Option<ProgressSink>,
    pub events: &'a Option<RunEventSink>,
    pub interactive: &'a Option<Arc<dyn InteractiveApprover>>,
    pub approver: &'a Option<Arc<dyn freedas_tools::PermissionApprover>>,
    pub plugins: &'a [freedas_plugin::ConfiguredPlugin],
    pub hook_reg: &'a HookRegistry,
    pub cancel: &'a CancellationToken,
}

#[derive(Clone, Default)]
struct ActiveAcpTool {
    name: String,
    args: Value,
    kind: String,
}

fn spawn_stderr_drain<R: AsyncRead + Unpin + Send + 'static>(
    mut stream: R,
) -> tokio::task::JoinHandle<String> {
    tokio::spawn(async move {
        let mut buf = Vec::with_capacity(1024);
        let mut chunk = [0u8; 1024];
        loop {
            match stream.read(&mut chunk).await {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let take = n.min(MAX_STDERR_BYTES.saturating_sub(buf.len()));
                    if take > 0 {
                        buf.extend_from_slice(&chunk[..take]);
                    }
                }
            }
        }
        String::from_utf8_lossy(&buf).trim().to_string()
    })
}

async fn send_rpc(stdin: &mut ChildStdin, payload: &Value) -> Result<()> {
    let mut line =
        serde_json::to_string(payload).map_err(|e| FreedasError::Other(e.to_string()))?;
    line.push('\n');
    stdin
        .write_all(line.as_bytes())
        .await
        .map_err(|e| FreedasError::Provider(format!("failed writing to agy acp: {e}")))?;
    stdin
        .flush()
        .await
        .map_err(|e| FreedasError::Provider(format!("failed flushing agy acp: {e}")))?;
    Ok(())
}

async fn send_rpc_bounded(stdin: &mut ChildStdin, payload: &Value, timeout: Duration) {
    let _ = tokio::time::timeout(timeout, send_rpc(stdin, payload)).await;
}

async fn cancel_acp_turn(
    stdin: &mut ChildStdin,
    stdout: &mut BufReader<ChildStdout>,
    next_id: &mut u64,
    agy_sid: &str,
    prompt_req_id: u64,
) {
    let cancel_id = *next_id;
    *next_id += 1;
    send_rpc_bounded(
        stdin,
        &json!({
            "jsonrpc": "2.0",
            "id": cancel_id,
            "method": "session/cancel",
            "params": { "sessionId": agy_sid }
        }),
        Duration::from_millis(500),
    )
    .await;
    let _ = tokio::time::timeout(Duration::from_millis(800), async {
        while let Ok(Some(line)) = freedas_provider::antigravity::read_acp_line(stdout).await {
            if let Ok(v) = serde_json::from_str::<Value>(line.trim())
                && v.get("id").and_then(Value::as_u64) == Some(prompt_req_id)
            {
                break;
            }
        }
    })
    .await;
}

async fn wait_rpc_response(
    stdout: &mut BufReader<ChildStdout>,
    target_id: u64,
    timeout: Duration,
    cancel: &CancellationToken,
) -> Result<Value> {
    tokio::time::timeout(timeout, async {
        loop {
            tokio::select! {
                _ = cancel.cancelled() => return Err(FreedasError::Cancelled),
                line = freedas_provider::antigravity::read_acp_line(stdout) => {
                    let Some(raw) = line.map_err(|e| FreedasError::Provider(format!("agy acp read error: {e}")))? else {
                        return Err(FreedasError::Provider("agy acp closed stdout unexpectedly".into()));
                    };
                    let trimmed = raw.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    let Ok(msg) = serde_json::from_str::<Value>(trimmed) else {
                        continue;
                    };
                    if msg.get("id").and_then(Value::as_u64) == Some(target_id)
                        && (msg.get("result").is_some() || msg.get("error").is_some())
                    {
                        return Ok(msg);
                    }
                }
            }
        }
    })
    .await
    .map_err(|_| FreedasError::Provider("timed out waiting for `agy acp` response".into()))?
}

fn split_model_and_effort<'a>(
    raw_model: &'a str,
    explicit_variant: Option<&'a str>,
    config_options: Option<&[Value]>,
) -> (String, Option<String>) {
    let model_options: Vec<&str> = config_options
        .and_then(|opts| {
            opts.iter()
                .find(|o| o.get("id").and_then(Value::as_str) == Some("model"))
        })
        .and_then(|o| o.get("options"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|item| item.get("value").and_then(Value::as_str))
                .collect()
        })
        .unwrap_or_default();

    let (base_model, suffix_effort) = if model_options.contains(&raw_model) {
        (raw_model.to_string(), None)
    } else {
        let mut split = (raw_model.to_string(), None);
        for level in ["xhigh", "high", "medium", "low"] {
            let suffix = format!("-{level}");
            if let Some(stem) = raw_model.strip_suffix(&suffix)
                && (model_options.is_empty() || model_options.contains(&stem))
            {
                split = (stem.to_string(), Some(level.to_string()));
                break;
            }
        }
        split
    };

    let thought_options: Vec<&str> = config_options
        .and_then(|opts| {
            opts.iter()
                .find(|o| o.get("id").and_then(Value::as_str) == Some("thought_level"))
        })
        .and_then(|o| o.get("options"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|item| item.get("value").and_then(Value::as_str))
                .collect()
        })
        .unwrap_or_default();

    let desired_effort = explicit_variant
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_string)
        .or(suffix_effort)
        .map(|eff| {
            let norm = if eff.eq_ignore_ascii_case("max") {
                if thought_options.is_empty() || thought_options.contains(&"xhigh") {
                    "xhigh".to_string()
                } else {
                    "high".to_string()
                }
            } else {
                eff.to_ascii_lowercase()
            };
            // Models like Claude 5.5 or Carbon cap at `high` even when session options list `xhigh`.
            let clamp_to_high = norm == "xhigh"
                && (base_model.contains("claude")
                    || base_model.contains("carbon")
                    || (!thought_options.is_empty()
                        && !thought_options.contains(&"xhigh")
                        && thought_options.contains(&"high")));
            if clamp_to_high {
                "high".to_string()
            } else {
                norm
            }
        });

    (base_model, desired_effort)
}

fn permission_request_from_acp(params: &Value) -> PermissionRequest {
    let tc = params.get("toolCall");
    let raw_kind = tc
        .and_then(|v| v.get("kind"))
        .and_then(Value::as_str)
        .unwrap_or("tool");
    let title = tc
        .and_then(|v| v.get("title"))
        .and_then(Value::as_str)
        .unwrap_or(raw_kind);
    let raw_input = tc.and_then(|v| v.get("rawInput"));

    let action = match raw_kind {
        "execute" | "command" | "bash" => "bash",
        "edit" | "write" | "delete" => "edit",
        _ => raw_kind,
    };
    let resource = if action == "bash" {
        raw_input
            .and_then(|v| v.get("command").or_else(|| v.get("cmd")))
            .and_then(Value::as_str)
            .unwrap_or(title)
            .to_string()
    } else {
        raw_input
            .and_then(|v| v.get("path").or_else(|| v.get("file")))
            .and_then(Value::as_str)
            .unwrap_or(title)
            .to_string()
    };
    let preview = raw_input
        .filter(|v| !v.is_null())
        .and_then(|v| serde_json::to_string_pretty(v).ok())
        .or_else(|| {
            if resource != title {
                Some(title.to_string())
            } else {
                None
            }
        });
    PermissionRequest::new(action, &resource, preview.as_deref())
}

fn pick_acp_permission_option(options: &[Value], allow: bool, always: bool) -> Option<String> {
    let find_kind = |target: &str| {
        options.iter().find_map(|o| {
            (o.get("kind").and_then(Value::as_str) == Some(target))
                .then(|| {
                    o.get("optionId")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                })
                .flatten()
        })
    };
    if allow {
        if always {
            find_kind("allow_always").or_else(|| find_kind("allow_once"))
        } else {
            find_kind("allow_once").or_else(|| find_kind("allow_always"))
        }
    } else if always {
        find_kind("reject_always").or_else(|| find_kind("reject_once"))
    } else {
        find_kind("reject_once").or_else(|| find_kind("reject_always"))
    }
}

async fn resolve_acp_permission(
    params: &Value,
    auto: bool,
    manual: bool,
    interactive: Option<Arc<dyn InteractiveApprover>>,
    approver: Option<Arc<dyn freedas_tools::PermissionApprover>>,
    blocked: &mut Vec<String>,
) -> Value {
    let options = params
        .get("options")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let req = permission_request_from_acp(params);

    let (allow, always) = if auto && !manual {
        (true, false)
    } else if let Some(i) = interactive {
        let req_clone = req.clone();
        let decision = tokio::task::spawn_blocking(move || i.ask_permission(&req_clone))
            .await
            .unwrap_or(ApprovalDecision::Reject);
        match decision {
            ApprovalDecision::Once | ApprovalDecision::AllowPrefix(_) => (true, false),
            ApprovalDecision::Always => (true, true),
            ApprovalDecision::Reject | ApprovalDecision::RejectWithFeedback(_) => {
                blocked.push(format!("{}: {}", req.action, req.resource));
                (false, false)
            }
        }
    } else if let Some(a) = approver {
        let action = req.action.clone();
        let resource = req.resource.clone();
        let preview = req.preview.clone();
        let reply = tokio::task::spawn_blocking(move || {
            a.ask_preview(&action, &resource, preview.as_deref())
        })
        .await
        .unwrap_or(freedas_tools::PermissionReply::Reject);
        match reply {
            freedas_tools::PermissionReply::Once => (true, false),
            freedas_tools::PermissionReply::Always => (true, true),
            freedas_tools::PermissionReply::Reject => {
                blocked.push(format!("{}: {}", req.action, req.resource));
                (false, false)
            }
        }
    } else {
        blocked.push(format!("{}: {}", req.action, req.resource));
        (false, false)
    };

    match pick_acp_permission_option(options, allow, always) {
        Some(option_id) => json!({
            "outcome": {
                "outcome": "selected",
                "optionId": option_id,
            }
        }),
        None => json!({
            "outcome": {
                "outcome": "cancelled",
            }
        }),
    }
}

fn extract_tool_output(update: &Value) -> String {
    if let Some(raw_out) = update.get("rawOutput") {
        if let Some(s) = raw_out.as_str() {
            return s.to_string();
        }
        if let Ok(s) = serde_json::to_string(raw_out) {
            return s;
        }
    }
    if let Some(content) = update.get("content").and_then(Value::as_array) {
        let mut parts = Vec::new();
        for item in content {
            if let Some(t) = item
                .get("content")
                .and_then(|c| c.get("text"))
                .and_then(Value::as_str)
                .or_else(|| item.get("text").and_then(Value::as_str))
            {
                parts.push(t.to_string());
            }
        }
        if !parts.is_empty() {
            return parts.join("\n");
        }
    }
    String::new()
}

fn parse_prompt_usage(result: &Value, fallback: UsageTotals) -> UsageTotals {
    let Some(u) = result.get("usage") else {
        return fallback;
    };
    let input = u
        .get("inputTokens")
        .and_then(Value::as_u64)
        .unwrap_or(fallback.input);
    let output = u
        .get("outputTokens")
        .and_then(Value::as_u64)
        .unwrap_or(fallback.output);
    let cache_read = u
        .get("cachedReadTokens")
        .and_then(Value::as_u64)
        .unwrap_or(fallback.cache_read);
    let cache_write = u
        .get("cachedWriteTokens")
        .and_then(Value::as_u64)
        .unwrap_or(fallback.cache_write);
    UsageTotals {
        input,
        output,
        cache_read,
        cache_write,
        cost: 0.0,
    }
}

impl Runner {
    pub(crate) async fn run_antigravity_acp_turn(
        &self,
        args: AntigravityTurnArgs<'_>,
    ) -> Result<RunResult> {
        let AntigravityTurnArgs {
            session_id,
            user_msg,
            project_root,
            agent,
            model_id,
            variant,
            prompt,
            images,
            auto,
            manual,
            plan_posture,
            headless,
            is_subagent,
            goal,
            progress,
            events,
            interactive,
            approver,
            plugins,
            hook_reg,
            cancel,
        } = args;

        if is_subagent {
            return Err(FreedasError::Provider(
                "refusing automated subagent task on Antigravity (`antigravity/*`): Google Antigravity consumer OAuth permits interactive single-user `agy acp` turns only. Configure an API-key provider (e.g. GEMINI_API_KEY) or `freedas/auto` for subagents."
                    .into(),
            ));
        }
        if goal.is_some_and(|g| !g.trim().is_empty()) {
            return Err(FreedasError::Provider(
                "refusing autonomous /goal loop on Antigravity (`antigravity/*`) under Google Antigravity Terms of Service. Use an API-key provider or `freedas/auto` for automated loops."
                    .into(),
            ));
        }
        if cancel.is_cancelled() {
            return Err(FreedasError::Cancelled);
        }
        let mut quota_warned = QuotaWarnState::default();
        self.enforce_quota_and_budget(Some(session_id), progress, events, &mut quota_warned)?;

        self.ensure_provider_credential("antigravity").await?;
        let bin =
            freedas_provider::antigravity::resolve_agy_binary().map_err(FreedasError::Provider)?;

        let mut cmd = Command::new(&bin);
        cmd.args(["acp", "--stdio"])
            .current_dir(project_root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        configure_process_group(&mut cmd);
        let child = cmd.spawn().map_err(|e| {
            FreedasError::Provider(format!(
                "failed to spawn `{}` acp --stdio: {e}",
                bin.display()
            ))
        })?;
        let mut guard = AcpChildGuard::new(child);
        let mut stdin = guard
            .child_mut()
            .and_then(|c| c.stdin.take())
            .ok_or_else(|| FreedasError::Provider("agy acp missing stdin".into()))?;
        let mut stdout = BufReader::new(
            guard
                .child_mut()
                .and_then(|c| c.stdout.take())
                .ok_or_else(|| FreedasError::Provider("agy acp missing stdout".into()))?,
        );
        let mut stderr_task = Some(
            guard
                .child_mut()
                .and_then(|c| c.stderr.take())
                .map(spawn_stderr_drain)
                .unwrap_or_else(|| tokio::spawn(async { String::new() })),
        );
        if let Some(task) = stderr_task.as_ref() {
            guard.set_stderr_task(task.abort_handle());
        }

        let mut next_id: u64 = 1;
        let init_id = next_id;
        next_id += 1;
        send_rpc(
            &mut stdin,
            &json!({
                "jsonrpc": "2.0",
                "id": init_id,
                "method": "initialize",
                "params": {
                    "protocolVersion": 1,
                    "clientInfo": {
                        "name": "freedas",
                        "version": env!("CARGO_PKG_VERSION"),
                    },
                    "clientCapabilities": {},
                }
            }),
        )
        .await?;
        let init_resp = wait_rpc_response(&mut stdout, init_id, ACP_INIT_TIMEOUT, cancel).await?;
        if let Some(err) = init_resp.get("error") {
            let msg = err
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("initialize failed");
            return Err(FreedasError::Provider(format!("antigravity: {msg}")));
        }
        let image_supported = init_resp
            .get("result")
            .and_then(|r| r.get("agentCapabilities"))
            .and_then(|c| c.get("promptCapabilities"))
            .and_then(|p| p.get("image"))
            .and_then(Value::as_bool)
            .unwrap_or(false);

        let cwd_str = project_root.display().to_string();
        let existing_agy_sid = self.db.session_antigravity_id(session_id).ok().flatten();

        let mut session_resp = None;
        if let Some(prev_sid) = existing_agy_sid {
            let resume_id = next_id;
            next_id += 1;
            send_rpc(
                &mut stdin,
                &json!({
                    "jsonrpc": "2.0",
                    "id": resume_id,
                    "method": "session/resume",
                    "params": {
                        "sessionId": prev_sid,
                        "cwd": cwd_str,
                        "mcpServers": [],
                    }
                }),
            )
            .await?;
            let resp =
                wait_rpc_response(&mut stdout, resume_id, ACP_CONTROL_TIMEOUT, cancel).await?;
            if resp.get("result").is_some() {
                session_resp = Some(resp);
            }
        }

        if session_resp.is_none() {
            let new_id = next_id;
            next_id += 1;
            send_rpc(
                &mut stdin,
                &json!({
                    "jsonrpc": "2.0",
                    "id": new_id,
                    "method": "session/new",
                    "params": {
                        "cwd": cwd_str,
                        "mcpServers": [],
                    }
                }),
            )
            .await?;
            session_resp =
                Some(wait_rpc_response(&mut stdout, new_id, ACP_CONTROL_TIMEOUT, cancel).await?);
        }

        let session_resp = session_resp.expect("session response");
        if let Some(err) = session_resp.get("error") {
            let code = err.get("code").and_then(Value::as_i64);
            let msg = err
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("Antigravity ACP session failed");
            let provider_err = ProviderError {
                kind: if code == Some(-32000) {
                    "auth".into()
                } else {
                    "provider".into()
                },
                status: if code == Some(-32000) {
                    Some(401)
                } else {
                    None
                },
                message: msg.into(),
                retryable: false,
            };
            return Err(FreedasError::Provider(actionable_provider_error(
                "antigravity",
                &provider_err,
            )));
        }

        let result_obj = session_resp.get("result").cloned().unwrap_or(Value::Null);
        let agy_sid = result_obj
            .get("sessionId")
            .and_then(Value::as_str)
            .ok_or_else(|| FreedasError::Provider("agy acp returned no sessionId".into()))?
            .to_string();
        let _ = self.db.set_session_antigravity_id(session_id, &agy_sid);

        let config_options = result_obj
            .get("configOptions")
            .and_then(Value::as_array)
            .map(Vec::as_slice);
        let (base_model, desired_effort) =
            split_model_and_effort(model_id, variant, config_options);

        let desired_mode = if plan_posture {
            "plan"
        } else if !manual && auto && !headless {
            "auto"
        } else if !manual && auto {
            "accept-edits"
        } else {
            "default"
        };

        let has_opt = |id: &str| {
            config_options.is_some_and(|opts| {
                opts.iter()
                    .any(|o| o.get("id").and_then(Value::as_str) == Some(id))
            })
        };

        if has_opt("mode") {
            let req_id = next_id;
            next_id += 1;
            send_rpc(
                &mut stdin,
                &json!({
                    "jsonrpc": "2.0",
                    "id": req_id,
                    "method": "session/set_config_option",
                    "params": {
                        "sessionId": agy_sid,
                        "configId": "mode",
                        "value": desired_mode,
                    }
                }),
            )
            .await?;
            let _ = wait_rpc_response(&mut stdout, req_id, ACP_CONTROL_TIMEOUT, cancel).await?;
        }

        if has_opt("model") {
            let req_id = next_id;
            next_id += 1;
            send_rpc(
                &mut stdin,
                &json!({
                    "jsonrpc": "2.0",
                    "id": req_id,
                    "method": "session/set_config_option",
                    "params": {
                        "sessionId": agy_sid,
                        "configId": "model",
                        "value": base_model,
                    }
                }),
            )
            .await?;
            let _ = wait_rpc_response(&mut stdout, req_id, ACP_CONTROL_TIMEOUT, cancel).await?;
        } else {
            let req_id = next_id;
            next_id += 1;
            send_rpc(
                &mut stdin,
                &json!({
                    "jsonrpc": "2.0",
                    "id": req_id,
                    "method": "session/set_model",
                    "params": {
                        "sessionId": agy_sid,
                        "modelId": model_id,
                    }
                }),
            )
            .await?;
            let _ = wait_rpc_response(&mut stdout, req_id, ACP_CONTROL_TIMEOUT, cancel).await?;
        }

        if let Some(effort) = desired_effort.as_deref()
            && has_opt("thought_level")
        {
            let req_id = next_id;
            next_id += 1;
            send_rpc(
                &mut stdin,
                &json!({
                    "jsonrpc": "2.0",
                    "id": req_id,
                    "method": "session/set_config_option",
                    "params": {
                        "sessionId": agy_sid,
                        "configId": "thought_level",
                        "value": effort,
                    }
                }),
            )
            .await?;
            let _ = wait_rpc_response(&mut stdout, req_id, ACP_CONTROL_TIMEOUT, cancel).await?;
        }

        let chosen = format!("antigravity/{model_id}");
        for plugin in plugins {
            let _ = plugin.plugin.hook(
                "model.request",
                &json!({"model": chosen, "step": 0}).to_string(),
            );
        }

        let assistant_msg = self.db.add_message(
            session_id,
            "assistant",
            &json!({"router": {"mode": "antigravity-acp", "model": chosen}}),
        )?;
        let recorded = json!({
            "provider": "antigravity",
            "id": model_id,
            "variant": variant,
        });
        let _ = self
            .db
            .set_message_model(session_id, &assistant_msg, &recorded);
        let _ = self
            .db
            .set_session_model(session_id, "antigravity", model_id, variant);

        let mut prompt_blocks = vec![json!({ "type": "text", "text": prompt })];
        if image_supported {
            for img in images {
                prompt_blocks.push(json!({
                    "type": "image",
                    "data": img.data_base64,
                    "mimeType": img.media_type,
                }));
            }
        }

        let prompt_req_id = next_id;
        next_id += 1;
        send_rpc(
            &mut stdin,
            &json!({
                "jsonrpc": "2.0",
                "id": prompt_req_id,
                "method": "session/prompt",
                "params": {
                    "sessionId": agy_sid,
                    "prompt": prompt_blocks,
                }
            }),
        )
        .await?;

        let mut buf = StepBuffer::default();
        let mut active_tools: HashMap<String, ActiveAcpTool> = HashMap::new();
        let mut finished_tools: Vec<(String, String, Value)> = Vec::new();
        let mut blocked: Vec<String> = Vec::new();
        let mut usage = UsageTotals::default();
        let mut completed = false;
        let mut run_error: Option<FreedasError> = None;

        loop {
            tokio::select! {
                biased;
                _ = cancel.cancelled() => {
                    cancel_acp_turn(
                        &mut stdin,
                        &mut stdout,
                        &mut next_id,
                        &agy_sid,
                        prompt_req_id,
                    )
                    .await;
                    run_error = Some(FreedasError::Cancelled);
                    break;
                }
                line_res = freedas_provider::antigravity::read_acp_line(&mut stdout) => {
                    let line = match line_res {
                        Ok(Some(l)) => l,
                        Ok(None) => {
                            let _ = guard.shutdown_process(Duration::from_millis(200)).await;
                            let stderr = match stderr_task.take() {
                                Some(task) => tokio::time::timeout(
                                    Duration::from_millis(300),
                                    task,
                                )
                                .await
                                .ok()
                                .and_then(Result::ok)
                                .unwrap_or_default(),
                                None => String::new(),
                            };
                            guard.abort_stderr_task();
                            let detail = if stderr.is_empty() {
                                "agy acp terminated before finishing turn".to_string()
                            } else {
                                format!("agy acp terminated early: {stderr}")
                            };
                            run_error = Some(FreedasError::Provider(detail));
                            break;
                        }
                        Err(e) => {
                            run_error = Some(FreedasError::Provider(format!("agy acp read error: {e}")));
                            break;
                        }
                    };
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    let Ok(msg) = serde_json::from_str::<Value>(trimmed) else {
                        continue;
                    };

                    if msg.get("id").and_then(Value::as_u64) == Some(prompt_req_id)
                        && (msg.get("result").is_some() || msg.get("error").is_some())
                    {
                        if let Some(err) = msg.get("error") {
                            let code = err.get("code").and_then(Value::as_i64);
                            let err_msg = err
                                .get("message")
                                .and_then(Value::as_str)
                                .unwrap_or("Antigravity ACP turn failed");
                            let pe = ProviderError {
                                kind: if code == Some(-32000) {
                                    "auth".into()
                                } else {
                                    "provider".into()
                                },
                                status: if code == Some(-32000) { Some(401) } else { None },
                                message: err_msg.into(),
                                retryable: false,
                            };
                            run_error = Some(FreedasError::Provider(actionable_provider_error(
                                "antigravity",
                                &pe,
                            )));
                        } else if let Some(res) = msg.get("result") {
                            usage = parse_prompt_usage(res, usage);
                            completed = true;
                        }
                        break;
                    }

                    let Some(method) = msg.get("method").and_then(Value::as_str) else {
                        continue;
                    };
                    let params = msg.get("params").cloned().unwrap_or(Value::Null);

                    if let Some(req_id) = msg.get("id").cloned().filter(|v| !v.is_null()) {
                        if method == "session/request_permission" {
                            let outcome = tokio::select! {
                                biased;
                                _ = cancel.cancelled() => None,
                                res = resolve_acp_permission(
                                    &params,
                                    auto,
                                    manual,
                                    interactive.clone(),
                                    approver.clone(),
                                    &mut blocked,
                                ) => Some(res),
                            };
                            let Some(outcome) = outcome else {
                                send_rpc_bounded(
                                    &mut stdin,
                                    &json!({
                                        "jsonrpc": "2.0",
                                        "id": req_id,
                                        "result": { "outcome": { "outcome": "cancelled" } },
                                    }),
                                    Duration::from_millis(500),
                                )
                                .await;
                                cancel_acp_turn(
                                    &mut stdin,
                                    &mut stdout,
                                    &mut next_id,
                                    &agy_sid,
                                    prompt_req_id,
                                )
                                .await;
                                run_error = Some(FreedasError::Cancelled);
                                break;
                            };
                            let _ = send_rpc(
                                &mut stdin,
                                &json!({
                                    "jsonrpc": "2.0",
                                    "id": req_id,
                                    "result": outcome,
                                }),
                            )
                            .await;
                        } else {
                            let _ = send_rpc(
                                &mut stdin,
                                &json!({
                                    "jsonrpc": "2.0",
                                    "id": req_id,
                                    "error": {
                                        "code": -32601,
                                        "message": format!("method not supported by host client: {method}")
                                    }
                                }),
                            )
                            .await;
                        }
                        continue;
                    }

                    if method == "session/update" {
                        let update = params.get("update").unwrap_or(&Value::Null);
                        match update.get("sessionUpdate").and_then(Value::as_str) {
                            Some("agent_message_chunk") => {
                                if let Some(t) = update
                                    .get("content")
                                    .and_then(|c| c.get("text"))
                                    .and_then(Value::as_str)
                                {
                                    buf.text.push_str(t);
                                    if let Some(p) = progress {
                                        p(t.to_string());
                                    }
                                }
                            }
                            Some("agent_thought_chunk") => {
                                if let Some(t) = update
                                    .get("content")
                                    .and_then(|c| c.get("text"))
                                    .and_then(Value::as_str)
                                {
                                    buf.reasoning.push_str(t);
                                    if let Some(p) = progress {
                                        p(format!("\u{3}{t}"));
                                    }
                                }
                            }
                            Some("tool_call") => {
                                let tid = update
                                    .get("toolCallId")
                                    .and_then(Value::as_str)
                                    .unwrap_or("call")
                                    .to_string();
                                let kind = update
                                    .get("kind")
                                    .and_then(Value::as_str)
                                    .unwrap_or("tool")
                                    .to_string();
                                let name = update
                                    .get("title")
                                    .and_then(Value::as_str)
                                    .unwrap_or(&kind)
                                    .to_string();
                                let raw_args =
                                    update.get("rawInput").cloned().unwrap_or(Value::Null);
                                report_tool_started(progress, events, &tid, &name, &raw_args);
                                active_tools.insert(
                                    tid,
                                    ActiveAcpTool {
                                        name,
                                        args: raw_args,
                                        kind,
                                    },
                                );
                            }
                            Some("tool_call_update") => {
                                let tid = update
                                    .get("toolCallId")
                                    .and_then(Value::as_str)
                                    .unwrap_or("call")
                                    .to_string();
                                let entry = active_tools.entry(tid.clone()).or_default();
                                if let Some(k) = update.get("kind").and_then(Value::as_str)
                                    && entry.kind.is_empty()
                                {
                                    entry.kind = k.to_string();
                                }
                                if let Some(t) = update.get("title").and_then(Value::as_str)
                                    && entry.name.is_empty()
                                {
                                    entry.name = t.to_string();
                                }
                                if let Some(inp) = update.get("rawInput")
                                    && !inp.is_null()
                                {
                                    entry.args = inp.clone();
                                }
                                let status = update
                                    .get("status")
                                    .and_then(Value::as_str)
                                    .unwrap_or("");
                                if matches!(status, "completed" | "failed" | "error") {
                                    let ok = status == "completed";
                                    let name = if entry.name.is_empty() {
                                        "tool".to_string()
                                    } else {
                                        entry.name.clone()
                                    };
                                    let raw_args = entry.args.clone();
                                    let output = extract_tool_output(update);
                                    let ev = build_tool_event(
                                        &tid,
                                        &name,
                                        &raw_args,
                                        ok,
                                        &output,
                                        None,
                                        None,
                                        None,
                                        false,
                                    );
                                    if let Some(p) = progress {
                                        p(tool_event_chunk(&ev));
                                    }
                                    interactive::emit(
                                        events,
                                        interactive::RunEvent::ToolCompleted(ev),
                                    );
                                    finished_tools.push((tid, name, raw_args));
                                }
                            }
                            Some("usage_update") => {
                                if let Some(used) = update.get("used").and_then(Value::as_u64)
                                    && usage.input == 0
                                {
                                    usage.input = used;
                                }
                            }
                            Some("session_info_update") => {
                                if let Some(title) =
                                    update.get("title").and_then(Value::as_str).map(str::trim)
                                    && !title.is_empty()
                                {
                                    let _ = self.db.rename_session(session_id, title);
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }

        if run_error.is_none() {
            let close_id = next_id;
            let _ = send_rpc(
                &mut stdin,
                &json!({
                    "jsonrpc": "2.0",
                    "id": close_id,
                    "method": "session/close",
                    "params": { "sessionId": agy_sid }
                }),
            )
            .await;
            let _ = wait_rpc_response(
                &mut stdout,
                close_id,
                Duration::from_secs(2),
                &CancellationToken::new(),
            )
            .await;
        }
        drop(stdin);
        let shutdown_grace = if run_error.is_none() {
            Duration::from_secs(2)
        } else {
            Duration::from_millis(200)
        };
        let _ = guard.shutdown(shutdown_grace).await;

        self.persist_part(
            session_id,
            &assistant_msg,
            "text",
            &json!({"text": buf.text}),
        );
        self.persist_part(
            session_id,
            &assistant_msg,
            "reasoning",
            &json!({"text": buf.reasoning}),
        );
        if !finished_tools.is_empty() {
            let calls: Vec<Value> = finished_tools
                .iter()
                .map(|(id, name, a)| json!({"id": id, "name": name, "arguments": a.to_string()}))
                .collect();
            self.persist_part(session_id, &assistant_msg, "tool", &json!({"calls": calls}));
        }
        buf.finish();

        let _ = self.db.set_message_usage(
            session_id,
            &assistant_msg,
            &json!({
                "input": usage.input,
                "output": usage.output,
                "cacheRead": usage.cache_read,
                "cacheWrite": usage.cache_write,
                "costUsd": 0.0,
            }),
        );
        let _ = self.db.record_usage(
            Some(session_id),
            "antigravity",
            model_id,
            usage.input,
            usage.output,
            usage.cache_read,
            usage.cache_write,
            0.0,
            "primary",
        );

        for plugin in plugins {
            let _ = plugin.plugin.hook(
                "model.response",
                &json!({
                    "model": chosen,
                    "usage": {"input": usage.input, "output": usage.output, "cost": 0.0},
                    "tools": finished_tools.len()
                })
                .to_string(),
            );
            let _ = plugin.plugin.hook(
                "session.end",
                &json!({"sessionID": session_id, "completed": completed}).to_string(),
            );
        }

        if cancel.is_cancelled() {
            let _ = hook_reg
                .run(
                    "Interrupt",
                    None,
                    session_id,
                    project_root,
                    json!({"agent": agent}),
                )
                .await;
        } else {
            let _ = hook_reg
                .run(
                    "Stop",
                    None,
                    session_id,
                    project_root,
                    json!({"agent": agent, "completed": completed}),
                )
                .await;
        }
        let _ = hook_reg
            .run(
                "SessionEnd",
                Some(agent),
                session_id,
                project_root,
                json!({"agent": agent, "completed": completed}),
            )
            .await;
        hooks::fire_notify(
            self.config.notify.as_deref(),
            project_root,
            json!({
                "type": "turn.completed",
                "session_id": session_id,
                "completed": completed,
                "last_message": buf.final_text.chars().take(240).collect::<String>(),
            }),
        );

        if let Some(err) = run_error {
            return Err(err);
        }
        Ok(RunResult {
            session_id: session_id.to_string(),
            message_id: user_msg.to_string(),
            text: buf.final_text,
            completed,
            blocked,
            files_read: Vec::new(),
        })
    }
}
