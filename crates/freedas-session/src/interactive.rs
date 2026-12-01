//! Interactive approvals and structured run events.
//!
//! Front-ends that want more than the plain Approve/Deny contract of
//! [`freedas_tools::PermissionApprover`] implement [`InteractiveApprover`]:
//! permission asks carry a suggested execpolicy prefix and a danger reason,
//! the reply may amend the policy with an `allow prefix` rule, structured
//! questions get structured answers, and MCP elicitation prompts reach the
//! user. [`ChannelApprover`] adapts the same contract to a channel so a UI
//! thread can answer asks raised on the runner thread.
//!
//! [`RunEvent`]s are emitted on the optional [`RunEventSink`]; they are
//! additive to the legacy string `ProgressSink` protocol, which keeps its
//! exact framing for existing subscribers.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use freedas_core::config::PermissionRule;
use freedas_mcp::{ElicitationAction, ElicitationHandler, ElicitationRequest, ElicitationResponse};
use freedas_tools::execpolicy;
use freedas_tools::{
    PermissionApprover, PermissionReply, QuestionPrompt, QuestionReply, QuestionResponse,
};

use crate::instructions::{InstructionSource, ProjectTrust};

/// Turn posture selected by the user (TUI `Shift+Tab`).
///
/// `Plan` is a read-only planning posture layered on top of whatever agent
/// runs the turn: the plan agent's permission rules apply, the filesystem
/// policy becomes read-only, and only the plans directory stays writable.
/// The `plan`/`plan-quick` agents keep working unchanged in either mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CollaborationMode {
    #[default]
    Default,
    Plan,
}

impl CollaborationMode {
    pub fn is_plan(self) -> bool {
        self == Self::Plan
    }

    /// The other mode (the `Shift+Tab` cycle).
    pub fn toggled(self) -> Self {
        match self {
            Self::Default => Self::Plan,
            Self::Plan => Self::Default,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Plan => "plan",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if ["default", "build", "code", "normal"]
            .iter()
            .any(|v| trimmed.eq_ignore_ascii_case(v))
        {
            Some(Self::Default)
        } else if ["plan", "planning", "read-only", "readonly"]
            .iter()
            .any(|v| trimmed.eq_ignore_ascii_case(v))
        {
            Some(Self::Plan)
        } else {
            None
        }
    }

    /// Whether this turn should run with the read-only planning posture.
    /// The `plan` agents already are read-only; the flag adds the posture to
    /// any other agent.
    pub(crate) fn plan_posture(self, agent: &str) -> bool {
        self.is_plan() || is_plan_agent(agent)
    }
}

pub(crate) fn is_plan_agent(agent: &str) -> bool {
    agent == "plan" || agent == "plan-quick"
}

/// One permission ask, enriched for UIs.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PermissionRequest {
    pub action: String,
    pub resource: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview: Option<String>,
    /// Execpolicy prefix the UI may offer as `[p] Allow prefix`; never a
    /// banned broad prefix and never set for dangerous commands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_prefix: Option<Vec<String>>,
    /// Why the command is considered destructive, when it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub danger_reason: Option<String>,
}

impl PermissionRequest {
    /// Build a request; shell asks get a prefix suggestion and danger check.
    pub fn new(action: &str, resource: &str, preview: Option<&str>) -> Self {
        let mut req = Self {
            action: action.to_string(),
            resource: resource.to_string(),
            preview: preview.map(str::to_string),
            suggested_prefix: None,
            danger_reason: None,
        };
        if action == "bash" {
            req.danger_reason = shell_danger_reason(resource);
            if req.danger_reason.is_none() {
                req.suggested_prefix = suggest_shell_prefix(resource);
            }
        }
        req
    }

    /// Whether `[p] Allow prefix` can be offered.
    pub fn can_allow_prefix(&self) -> bool {
        self.suggested_prefix.is_some()
    }

    /// Whether an `always` answer may be remembered (dangerous commands are
    /// approved one call at a time).
    pub fn can_remember(&self) -> bool {
        self.danger_reason.is_none()
    }
}

/// Destructive-command explanation for a raw shell command line.
pub fn shell_danger_reason(command: &str) -> Option<String> {
    if let Some(reason) = execpolicy::dangerous_command_str_reason(command) {
        return Some(reason.to_string());
    }
    execpolicy::split_shell_commands(command)
        .iter()
        .find_map(|seg| execpolicy::dangerous_command_reason(seg))
        .map(str::to_string)
}

/// A persistable prefix for `command`, when every simple command in it
/// yields the same safe suggestion (`bash -lc 'cargo test'` and `cargo test`
/// both suggest `["cargo", "test"]`; `a && b` with different heads yields
/// none, since one rule would not cover the whole line).
pub fn suggest_shell_prefix(command: &str) -> Option<Vec<String>> {
    let segments = execpolicy::split_shell_commands(command);
    let mut chosen: Option<Vec<String>> = None;
    for seg in &segments {
        let s = execpolicy::suggest_prefix_for_command(seg)?;
        match &chosen {
            Some(c) if *c != s => return None,
            Some(_) => {}
            None => chosen = Some(s),
        }
    }
    chosen.filter(|p| !execpolicy::is_banned_prefix_suggestion(p))
}

/// Whether `prefix` is a token prefix of one of the simple commands in
/// `command` (leading `NAME=value` assignments ignored).
pub fn prefix_matches_command(prefix: &[String], command: &str) -> bool {
    if prefix.is_empty() {
        return false;
    }
    execpolicy::split_shell_commands(command).iter().any(|seg| {
        let start = seg.iter().take_while(|t| is_env_assignment(t)).count();
        seg[start..].starts_with(prefix)
    })
}

fn is_env_assignment(token: &str) -> bool {
    match token.split_once('=') {
        Some((name, _)) => {
            !name.is_empty()
                && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                && !name.starts_with(|c: char| c.is_ascii_digit())
        }
        None => false,
    }
}

/// How the user answered a [`PermissionRequest`]. A superset of
/// [`PermissionReply`]: `AllowPrefix` approves this call and persists an
/// execpolicy `allow` rule for the prefix.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalDecision {
    Once,
    Always,
    Reject,
    RejectWithFeedback(String),
    AllowPrefix(Vec<String>),
}

impl ApprovalDecision {
    /// Parse a wire/keyboard reply: `once`/`y`, `always`/`a`, `reject`/`n`,
    /// `reject:<feedback>`, `p`/`prefix` (the request's suggested prefix), or `prefix:<words>`.
    pub fn parse(raw: &str, request: Option<&PermissionRequest>) -> Self {
        let trimmed = raw.trim();
        for prefix in ["reject:", "deny:"] {
            if freedas_core::starts_with_ascii_ci(trimmed, prefix) {
                let fb = trimmed[prefix.len()..].trim();
                return if fb.is_empty() {
                    Self::Reject
                } else {
                    Self::RejectWithFeedback(fb.to_string())
                };
            }
        }
        for prefix in ["prefix:", "allow_prefix:"] {
            if freedas_core::starts_with_ascii_ci(trimmed, prefix) {
                let words: Vec<String> = trimmed[prefix.len()..]
                    .split_whitespace()
                    .map(str::to_string)
                    .collect();
                return if words.is_empty() {
                    Self::Reject
                } else {
                    Self::AllowPrefix(words)
                };
            }
        }
        let eq_any = |opts: &[&str]| opts.iter().any(|o| trimmed.eq_ignore_ascii_case(o));
        if eq_any(&["y", "yes", "once", "allow", "allow_once", "approve"]) {
            Self::Once
        } else if eq_any(&["a", "always", "allow_always"]) {
            Self::Always
        } else if eq_any(&["p", "prefix", "allow_prefix"]) {
            request
                .and_then(|r| r.suggested_prefix.clone())
                .map(Self::AllowPrefix)
                .unwrap_or(Self::Reject)
        } else {
            Self::Reject
        }
    }

    /// The tool-layer reply this decision maps to (`AllowPrefix` approves
    /// the current call once; the rule covers later calls).
    pub fn as_reply(&self) -> PermissionReply {
        match self {
            Self::Once | Self::AllowPrefix(_) => PermissionReply::Once,
            Self::Always => PermissionReply::Always,
            Self::Reject | Self::RejectWithFeedback(_) => PermissionReply::Reject,
        }
    }

    pub fn feedback(&self) -> Option<&str> {
        match self {
            Self::RejectWithFeedback(fb) => {
                let trimmed = fb.trim();
                (!trimmed.is_empty()).then_some(trimmed)
            }
            _ => None,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Once => "once",
            Self::Always => "always",
            Self::Reject | Self::RejectWithFeedback(_) => "reject",
            Self::AllowPrefix(_) => "allow_prefix",
        }
    }
}

impl From<PermissionReply> for ApprovalDecision {
    fn from(r: PermissionReply) -> Self {
        match r {
            PermissionReply::Once => Self::Once,
            PermissionReply::Always => Self::Always,
            PermissionReply::Reject => Self::Reject,
        }
    }
}

/// Rich interactive approver. Methods are synchronous (they run on the tool
/// path, like [`PermissionApprover`]); defaults fail closed.
pub trait InteractiveApprover: Send + Sync + std::fmt::Debug {
    fn ask_permission(&self, request: &PermissionRequest) -> ApprovalDecision;

    fn ask_question(&self, _prompt: &QuestionPrompt) -> QuestionReply {
        QuestionReply::Declined
    }

    fn elicit(&self, _request: &ElicitationRequest) -> ElicitationResponse {
        ElicitationResponse::decline()
    }

    /// An `always` answer was accepted for `(action, resource)`; persist it
    /// wherever the front-end keeps remembered rules.
    fn remember(&self, _action: &str, _resource: &str) {}
}

/// Category of a tool call, for UIs that render commands and file changes
/// differently from other tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolKind {
    Command,
    FileChange,
    Mcp,
    Tool,
}

impl ToolKind {
    pub fn for_tool(name: &str) -> Self {
        match name {
            "bash" => Self::Command,
            "write" | "edit" | "patch" | "apply_patch" => Self::FileChange,
            n if n.starts_with("mcp_")
                || matches!(
                    n,
                    "list_mcp_resources" | "list_mcp_resource_templates" | "read_mcp_resource"
                ) =>
            {
                Self::Mcp
            }
            _ => Self::Tool,
        }
    }
}

/// Structured result of one tool call.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ToolEvent {
    pub call_id: String,
    pub tool: String,
    pub kind: Option<ToolKind>,
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diff: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sandbox_hint: Option<String>,
    pub output: String,
}

/// Structured runner event. Serialized with a `type` tag.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RunEvent {
    PermissionAsked {
        #[serde(flatten)]
        request: PermissionRequest,
    },
    PermissionResolved {
        action: String,
        resource: String,
        decision: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        persisted_prefix: Option<Vec<String>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        feedback: Option<String>,
    },
    QuestionAsked {
        prompt: QuestionPrompt,
    },
    QuestionAnswered {
        #[serde(skip_serializing_if = "Option::is_none")]
        response: Option<QuestionResponse>,
        declined: bool,
    },
    ElicitationRequested {
        request: ElicitationRequest,
    },
    ElicitationResolved {
        server: String,
        action: ElicitationAction,
    },
    Warning {
        message: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        source: Option<String>,
    },
    InstructionsLoaded {
        sources: Vec<InstructionSource>,
        truncated: bool,
        trust: ProjectTrust,
    },
    CollaborationMode {
        mode: CollaborationMode,
    },
    ToolStarted {
        call_id: String,
        tool: String,
        kind: ToolKind,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        command: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        path: Option<String>,
    },
    ToolCompleted(ToolEvent),
}

/// Receiver of [`RunEvent`]s.
pub type RunEventSink = Arc<dyn Fn(&RunEvent) + Send + Sync>;

pub(crate) fn emit(sink: &Option<RunEventSink>, event: RunEvent) {
    if let Some(s) = sink {
        s(&event);
    }
}

/// Request routed through a [`ChannelApprover`].
#[derive(Debug, Clone)]
pub enum ApprovalRequest {
    Permission(PermissionRequest),
    Question(QuestionPrompt),
    Elicitation(ElicitationRequest),
}

/// Answer to an [`ApprovalRequest`].
#[derive(Debug, Clone)]
pub enum ApprovalResponse {
    Permission(ApprovalDecision),
    Question(QuestionReply),
    Elicitation(ElicitationResponse),
}

/// One outstanding ask; answer it with [`PendingApproval::respond`].
/// Dropping it unanswered resolves the ask fail-closed.
#[derive(Debug)]
pub struct PendingApproval {
    pub request: ApprovalRequest,
    reply: std::sync::mpsc::Sender<ApprovalResponse>,
}

impl PendingApproval {
    /// Deliver the answer; `false` when the runner stopped waiting.
    pub fn respond(self, response: ApprovalResponse) -> bool {
        self.reply.send(response).is_ok()
    }
}

/// [`InteractiveApprover`] that forwards every ask over a channel and blocks
/// until a reply arrives. With no receiver (non-TTY, UI gone) or an
/// unanswered ask, permissions are rejected, questions declined, and
/// elicitations declined.
#[derive(Debug)]
pub struct ChannelApprover {
    tx: std::sync::mpsc::Sender<PendingApproval>,
    timeout: Option<std::time::Duration>,
}

/// Create a [`ChannelApprover`] and the receiver a UI loop drains.
pub fn channel_approver() -> (
    Arc<ChannelApprover>,
    std::sync::mpsc::Receiver<PendingApproval>,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    (Arc::new(ChannelApprover { tx, timeout: None }), rx)
}

impl ChannelApprover {
    /// Resolve unanswered asks fail-closed after `timeout`.
    pub fn with_timeout(self: Arc<Self>, timeout: std::time::Duration) -> Arc<Self> {
        Arc::new(Self {
            tx: self.tx.clone(),
            timeout: Some(timeout),
        })
    }

    fn roundtrip(&self, request: ApprovalRequest) -> Option<ApprovalResponse> {
        let (reply, rx) = std::sync::mpsc::channel();
        self.tx.send(PendingApproval { request, reply }).ok()?;
        match self.timeout {
            Some(t) => rx.recv_timeout(t).ok(),
            None => rx.recv().ok(),
        }
    }
}

impl InteractiveApprover for ChannelApprover {
    fn ask_permission(&self, request: &PermissionRequest) -> ApprovalDecision {
        match self.roundtrip(ApprovalRequest::Permission(request.clone())) {
            Some(ApprovalResponse::Permission(d)) => d,
            _ => ApprovalDecision::Reject,
        }
    }

    fn ask_question(&self, prompt: &QuestionPrompt) -> QuestionReply {
        match self.roundtrip(ApprovalRequest::Question(prompt.clone())) {
            Some(ApprovalResponse::Question(q)) => q,
            _ => QuestionReply::Declined,
        }
    }

    fn elicit(&self, request: &ElicitationRequest) -> ElicitationResponse {
        match self.roundtrip(ApprovalRequest::Elicitation(request.clone())) {
            Some(ApprovalResponse::Elicitation(e)) => e,
            _ => ElicitationResponse::decline(),
        }
    }
}

/// Fallback for runs with nobody at the keyboard: every ask is rejected and
/// every question declined, so the model gets an honest answer.
#[derive(Debug, Default, Clone, Copy)]
pub struct NonInteractiveApprover;

impl InteractiveApprover for NonInteractiveApprover {
    fn ask_permission(&self, _request: &PermissionRequest) -> ApprovalDecision {
        ApprovalDecision::Reject
    }
}

/// Session-side approver handed to tools. Enriches asks, routes them to the
/// interactive or legacy approver, applies prefix amendments, and reports
/// everything on the event sink.
pub(crate) struct SessionApprover {
    pub(crate) legacy: Option<Arc<dyn PermissionApprover>>,
    pub(crate) interactive: Option<Arc<dyn InteractiveApprover>>,
    pub(crate) events: Option<RunEventSink>,
    /// Operator `.rules` file that `allow prefix` amends.
    pub(crate) rules_path: PathBuf,
    pub(crate) session_rules: Arc<Mutex<Vec<PermissionRule>>>,
}

impl std::fmt::Debug for SessionApprover {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SessionApprover")
            .field("legacy", &self.legacy)
            .field("interactive", &self.interactive)
            .field("rules_path", &self.rules_path)
            .finish_non_exhaustive()
    }
}

impl SessionApprover {
    /// `None` when nobody can answer: tools then keep their headless path.
    pub(crate) fn wrap(
        legacy: Option<Arc<dyn PermissionApprover>>,
        interactive: Option<Arc<dyn InteractiveApprover>>,
        events: Option<RunEventSink>,
        rules_path: PathBuf,
        session_rules: Arc<Mutex<Vec<PermissionRule>>>,
    ) -> Option<Arc<dyn PermissionApprover>> {
        if legacy.is_none() && interactive.is_none() {
            return None;
        }
        Some(Arc::new(Self {
            legacy,
            interactive,
            events,
            rules_path,
            session_rules,
        }))
    }

    fn warn(&self, message: String) {
        emit(
            &self.events,
            RunEvent::Warning {
                message,
                source: Some("permission".into()),
            },
        );
    }

    /// Persist an `allow prefix` amendment. Returns the persisted prefix, or
    /// `None` when it was refused (banned, unrelated, or dangerous).
    fn apply_prefix(&self, request: &PermissionRequest, prefix: &[String]) -> Option<Vec<String>> {
        if request.action != "bash" || request.danger_reason.is_some() {
            self.warn("prefix rules are not offered for dangerous commands; approved once".into());
            return None;
        }
        let prefix: Vec<String> = prefix
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if prefix.is_empty() || execpolicy::is_banned_prefix_suggestion(&prefix) {
            self.warn(format!(
                "refusing overly broad prefix rule {prefix:?}; approved once"
            ));
            return None;
        }
        if !prefix_matches_command(&prefix, &request.resource) {
            self.warn(format!(
                "prefix {prefix:?} does not match the command; approved once"
            ));
            return None;
        }
        if let Err(e) = execpolicy::append_prefix_rule(&self.rules_path, &prefix) {
            self.warn(format!("could not persist prefix rule: {e}"));
        }
        // Session rules take effect immediately, even if the file write failed.
        if let Ok(mut rules) = self.session_rules.lock() {
            let joined = prefix.join(" ");
            for resource in [joined.clone(), format!("{joined} *")] {
                rules.push(PermissionRule {
                    action: "bash".into(),
                    resource,
                    effect: "allow".into(),
                    source: Some("prefix".into()),
                });
            }
        }
        Some(prefix)
    }
}

impl PermissionApprover for SessionApprover {
    fn ask(&self, action: &str, resource: &str) -> PermissionReply {
        self.ask_preview(action, resource, None)
    }

    fn ask_preview(&self, action: &str, resource: &str, preview: Option<&str>) -> PermissionReply {
        self.ask_preview_with_feedback(action, resource, preview).0
    }

    fn ask_preview_with_feedback(
        &self,
        action: &str,
        resource: &str,
        preview: Option<&str>,
    ) -> (PermissionReply, Option<String>) {
        let request = PermissionRequest::new(action, resource, preview);
        emit(
            &self.events,
            RunEvent::PermissionAsked {
                request: request.clone(),
            },
        );
        let decision = if let Some(i) = &self.interactive {
            i.ask_permission(&request)
        } else if let Some(l) = &self.legacy {
            return l.ask_preview_with_feedback(action, resource, preview);
        } else {
            ApprovalDecision::Reject
        };
        let mut persisted = None;
        let feedback = decision.feedback().map(str::to_string);
        let reply = match &decision {
            ApprovalDecision::AllowPrefix(prefix) => {
                persisted = self.apply_prefix(&request, prefix);
                PermissionReply::Once
            }
            // Destructive commands are approved one call at a time.
            ApprovalDecision::Always if !request.can_remember() => PermissionReply::Once,
            other => other.as_reply(),
        };
        emit(
            &self.events,
            RunEvent::PermissionResolved {
                action: action.to_string(),
                resource: resource.to_string(),
                decision: decision.label().to_string(),
                persisted_prefix: persisted,
                feedback: feedback.clone(),
            },
        );
        (reply, feedback)
    }

    fn ask_question(&self, prompt: &QuestionPrompt) -> QuestionReply {
        emit(
            &self.events,
            RunEvent::QuestionAsked {
                prompt: prompt.clone(),
            },
        );
        let reply = if let Some(i) = &self.interactive {
            i.ask_question(prompt)
        } else if let Some(l) = &self.legacy {
            l.ask_question(prompt)
        } else {
            QuestionReply::Declined
        };
        let (response, declined) = match &reply {
            QuestionReply::Answered(r) => (Some(r.clone()), r.declined),
            QuestionReply::Approved => (None, false),
            QuestionReply::Declined => (None, true),
        };
        emit(
            &self.events,
            RunEvent::QuestionAnswered { response, declined },
        );
        reply
    }

    fn remember(&self, action: &str, resource: &str) {
        if let Some(i) = &self.interactive {
            i.remember(action, resource);
        } else if let Some(l) = &self.legacy {
            l.remember(action, resource);
        }
    }
}

fn schema_properties(requested_schema: &serde_json::Value) -> Vec<String> {
    requested_schema
        .get("properties")
        .and_then(|p| p.as_object())
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default()
}

fn schema_property_type<'a>(requested_schema: &'a serde_json::Value, key: &str) -> Option<&'a str> {
    requested_schema
        .get("properties")
        .and_then(|p| p.get(key))
        .and_then(|s| s.get("type"))
        .and_then(|t| t.as_str())
}

fn coerce_schema_scalar(
    requested_schema: &serde_json::Value,
    key: &str,
    raw: &str,
) -> serde_json::Value {
    let trimmed = raw.trim();
    match schema_property_type(requested_schema, key) {
        Some("boolean") => {
            if ["true", "yes", "1"]
                .iter()
                .any(|v| trimmed.eq_ignore_ascii_case(v))
            {
                serde_json::json!(true)
            } else if ["false", "no", "0"]
                .iter()
                .any(|v| trimmed.eq_ignore_ascii_case(v))
            {
                serde_json::json!(false)
            } else {
                serde_json::Value::String(raw.to_string())
            }
        }
        Some("integer") => trimmed
            .parse::<i64>()
            .map(serde_json::Value::from)
            .unwrap_or_else(|_| serde_json::Value::String(raw.to_string())),
        Some("number") => trimmed
            .parse::<f64>()
            .ok()
            .and_then(serde_json::Number::from_f64)
            .map(serde_json::Value::Number)
            .unwrap_or_else(|| serde_json::Value::String(raw.to_string())),
        _ => serde_json::Value::String(raw.to_string()),
    }
}

fn parse_kv_segment<'a>(props: &[String], seg: &'a str) -> Option<(&'a str, &'a str)> {
    let seg = seg.trim();
    if seg.is_empty() {
        return None;
    }
    let idx = match (seg.find('='), seg.find(':')) {
        (Some(a), Some(b)) => a.min(b),
        (Some(a), None) | (None, Some(a)) => a,
        (None, None) => return None,
    };
    let key = seg[..idx].trim();
    let val = seg[idx + 1..].trim();
    props.iter().any(|p| p == key).then_some((key, val))
}

fn parse_elicitation_kv_pairs(
    props: &[String],
    requested_schema: &serde_json::Value,
    text: &str,
) -> Option<serde_json::Map<String, serde_json::Value>> {
    let parse_segments =
        |segments: Vec<&str>| -> Option<serde_json::Map<String, serde_json::Value>> {
            let non_empty: Vec<&str> = segments
                .into_iter()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            if non_empty.is_empty() {
                return None;
            }
            let mut map = serde_json::Map::new();
            for seg in non_empty {
                let (key, val) = parse_kv_segment(props, seg)?;
                map.insert(
                    key.to_string(),
                    coerce_schema_scalar(requested_schema, key, val),
                );
            }
            (!map.is_empty()).then_some(map)
        };

    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if lines.len() > 1
        && let Some(map) = parse_segments(lines.clone())
    {
        return Some(map);
    }
    let delim_parts: Vec<&str> = text.split([',', ';']).collect();
    if delim_parts.len() > 1
        && let Some(map) = parse_segments(delim_parts)
    {
        return Some(map);
    }
    parse_segments(lines)
}

/// Build the free-text fallback [`QuestionPrompt`] for an MCP form elicitation.
pub fn elicitation_form_prompt(
    server: &str,
    message: &str,
    requested_schema: &serde_json::Value,
) -> QuestionPrompt {
    let props = schema_properties(requested_schema);
    let question = if props.is_empty() {
        format!("[mcp server: {server}] {message}")
    } else if props.len() == 1 {
        format!("[mcp server: {server}] {message} (field: {})", props[0])
    } else {
        format!(
            "[mcp server: {server}] {message}\n(reply with JSON or key=value for fields: {})",
            props.join(", ")
        )
    };
    QuestionPrompt {
        question,
        options: Vec::new(),
        allow_freeform: true,
    }
}

/// Convert a [`QuestionReply`] into an MCP [`ElicitationResponse`] for a form
/// elicitation, supporting JSON objects, single-field plain strings, `Approved`
/// on single/empty forms, and `key=value`/`key: value` multi-field responses.
pub fn resolve_elicitation_form_reply(
    requested_schema: &serde_json::Value,
    reply: QuestionReply,
) -> ElicitationResponse {
    let props = schema_properties(requested_schema);
    match reply {
        QuestionReply::Answered(r) if !r.declined => {
            let text = r
                .text
                .clone()
                .or_else(|| r.selected.first().cloned())
                .unwrap_or_default();
            let trimmed = text.trim();
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(trimmed)
                && v.is_object()
            {
                return ElicitationResponse::accept(Some(v));
            }
            if props.len() == 1 {
                let key = &props[0];
                return ElicitationResponse::accept(Some(serde_json::json!({
                    key: coerce_schema_scalar(requested_schema, key, &text),
                })));
            }
            if props.is_empty() {
                return ElicitationResponse::accept(Some(serde_json::json!({})));
            }
            if let Some(map) = parse_elicitation_kv_pairs(&props, requested_schema, &text) {
                return ElicitationResponse::accept(Some(serde_json::Value::Object(map)));
            }
            if !trimmed.is_empty()
                && let Some(req) = requested_schema.get("required").and_then(|v| v.as_array())
            {
                let req_keys: Vec<&str> = req
                    .iter()
                    .filter_map(|v| v.as_str())
                    .filter(|k| props.iter().any(|p| p == k))
                    .collect();
                if req_keys.len() == 1 {
                    let key = req_keys[0];
                    return ElicitationResponse::accept(Some(serde_json::json!({
                        key: coerce_schema_scalar(requested_schema, key, &text),
                    })));
                }
            }
            ElicitationResponse::decline()
        }
        QuestionReply::Approved if props.is_empty() => {
            ElicitationResponse::accept(Some(serde_json::json!({})))
        }
        QuestionReply::Approved if props.len() == 1 => {
            let key = &props[0];
            let val = if schema_property_type(requested_schema, key) == Some("boolean") {
                serde_json::json!(true)
            } else {
                serde_json::json!("yes")
            };
            ElicitationResponse::accept(Some(serde_json::json!({ key: val })))
        }
        _ => ElicitationResponse::decline(),
    }
}

/// Resolve an elicitation through a legacy Approve/Deny approver: URL asks
/// become approvals; form asks become a free-text question whose answer is
/// JSON (or the value of a single-field form / key=value form).
fn legacy_elicit(
    approver: &dyn PermissionApprover,
    request: &ElicitationRequest,
) -> ElicitationResponse {
    match request {
        ElicitationRequest::Url {
            server,
            message,
            url,
            ..
        } => match approver.ask_preview(
            "mcp_elicitation",
            &format!("{server}: {message}"),
            Some(url),
        ) {
            PermissionReply::Once | PermissionReply::Always => ElicitationResponse::accept(None),
            PermissionReply::Reject => ElicitationResponse::decline(),
        },
        ElicitationRequest::Form {
            server,
            message,
            requested_schema,
        } => {
            let prompt = elicitation_form_prompt(server, message, requested_schema);
            let reply = approver.ask_question(&prompt);
            resolve_elicitation_form_reply(requested_schema, reply)
        }
    }
}

fn elicitation_server(request: &ElicitationRequest) -> String {
    match request {
        ElicitationRequest::Form { server, .. } | ElicitationRequest::Url { server, .. } => {
            server.clone()
        }
    }
}

/// MCP elicitation handler backed by the run's approvers, or `None` when
/// nobody can answer (servers then see no elicitation capability).
pub(crate) fn elicitation_handler(
    interactive: Option<Arc<dyn InteractiveApprover>>,
    legacy: Option<Arc<dyn PermissionApprover>>,
    events: Option<RunEventSink>,
) -> Option<ElicitationHandler> {
    if interactive.is_none() && legacy.is_none() {
        return None;
    }
    Some(Arc::new(move |request: ElicitationRequest| {
        let interactive = interactive.clone();
        let legacy = legacy.clone();
        let events = events.clone();
        Box::pin(async move {
            emit(
                &events,
                RunEvent::ElicitationRequested {
                    request: request.clone(),
                },
            );
            let server = elicitation_server(&request);
            // Approvers block on the user; keep that off the async workers.
            let resolved = tokio::task::spawn_blocking(move || {
                if let Some(i) = &interactive {
                    i.elicit(&request)
                } else if let Some(l) = &legacy {
                    legacy_elicit(l.as_ref(), &request)
                } else {
                    ElicitationResponse::decline()
                }
            })
            .await
            .unwrap_or_else(|_| ElicitationResponse::cancel());
            emit(
                &events,
                RunEvent::ElicitationResolved {
                    server,
                    action: resolved.action,
                },
            );
            resolved
        })
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct Scripted(ApprovalDecision);
    impl InteractiveApprover for Scripted {
        fn ask_permission(&self, _request: &PermissionRequest) -> ApprovalDecision {
            self.0.clone()
        }
        fn ask_question(&self, prompt: &QuestionPrompt) -> QuestionReply {
            QuestionReply::Answered(QuestionResponse {
                selected: vec![prompt.options[0].label.clone()],
                text: None,
                declined: false,
            })
        }
    }

    fn approver(
        decision: ApprovalDecision,
        dir: &std::path::Path,
    ) -> (SessionApprover, Arc<Mutex<Vec<RunEvent>>>) {
        let seen: Arc<Mutex<Vec<RunEvent>>> = Arc::default();
        let sink = seen.clone();
        (
            SessionApprover {
                legacy: None,
                interactive: Some(Arc::new(Scripted(decision))),
                events: Some(Arc::new(move |e: &RunEvent| {
                    sink.lock().unwrap().push(e.clone())
                })),
                rules_path: dir.join("rules").join("default.rules"),
                session_rules: Arc::default(),
            },
            seen,
        )
    }

    #[test]
    fn shell_asks_carry_prefix_suggestions_and_danger_reasons() {
        let safe = PermissionRequest::new("bash", "cargo test --all", None);
        assert_eq!(
            safe.suggested_prefix,
            Some(vec!["cargo".to_string(), "test".to_string()])
        );
        assert!(safe.danger_reason.is_none());
        let wrapped = PermissionRequest::new("bash", "bash -lc 'cargo test'", None);
        assert_eq!(wrapped.suggested_prefix, safe.suggested_prefix);
        let mixed = PermissionRequest::new("bash", "cargo build && npm test", None);
        assert!(mixed.suggested_prefix.is_none());
        let danger = PermissionRequest::new("bash", "rm -rf build", None);
        assert!(danger.danger_reason.is_some());
        assert!(danger.suggested_prefix.is_none());
        assert!(!danger.can_remember());
        let edit = PermissionRequest::new("edit", "src/lib.rs", Some("diff"));
        assert!(edit.suggested_prefix.is_none() && edit.danger_reason.is_none());
        let json = serde_json::to_value(RunEvent::PermissionAsked { request: safe }).unwrap();
        assert_eq!(json["type"], "permission_asked");
        assert_eq!(json["suggested_prefix"][1], "test");
    }

    #[test]
    fn decisions_parse_from_wire_replies() {
        let req = PermissionRequest::new("bash", "cargo test", None);
        assert_eq!(ApprovalDecision::parse("y", None), ApprovalDecision::Once);
        assert_eq!(
            ApprovalDecision::parse("always", None),
            ApprovalDecision::Always
        );
        assert_eq!(
            ApprovalDecision::parse("p", Some(&req)),
            ApprovalDecision::AllowPrefix(vec!["cargo".into(), "test".into()])
        );
        assert_eq!(
            ApprovalDecision::parse("prefix: Cargo Test", None),
            ApprovalDecision::AllowPrefix(vec!["Cargo".into(), "Test".into()])
        );
        assert_eq!(
            ApprovalDecision::parse("Allow_Prefix:  cargo   fmt ", None),
            ApprovalDecision::AllowPrefix(vec!["cargo".into(), "fmt".into()])
        );
        assert_eq!(
            ApprovalDecision::parse("REJECT: use cargo clippy", None),
            ApprovalDecision::RejectWithFeedback("use cargo clippy".into())
        );
        assert_eq!(
            ApprovalDecision::parse("Deny:   ", None),
            ApprovalDecision::Reject
        );
        assert_eq!(
            ApprovalDecision::parse("ALLOW_ALWAYS", None),
            ApprovalDecision::Always
        );
        assert_eq!(ApprovalDecision::parse("p", None), ApprovalDecision::Reject);
        assert_eq!(
            ApprovalDecision::parse("nope", None),
            ApprovalDecision::Reject
        );
        assert_eq!(
            ApprovalDecision::from(PermissionReply::Always).as_reply(),
            PermissionReply::Always
        );
    }

    #[test]
    fn allow_prefix_persists_a_rule_and_approves_once() {
        let dir = tempfile::tempdir().unwrap();
        let (a, seen) = approver(
            ApprovalDecision::AllowPrefix(vec!["cargo".into(), "test".into()]),
            dir.path(),
        );
        assert_eq!(a.ask("bash", "cargo test -p x"), PermissionReply::Once);
        let rules = std::fs::read_to_string(&a.rules_path).unwrap();
        assert!(rules.contains("\"cargo\", \"test\""), "{rules}");
        assert!(rules.contains("allow"), "{rules}");
        assert_eq!(a.session_rules.lock().unwrap().len(), 2);
        let events = seen.lock().unwrap();
        assert!(matches!(events[0], RunEvent::PermissionAsked { .. }));
        assert!(matches!(
            &events[1],
            RunEvent::PermissionResolved { persisted_prefix: Some(p), .. } if p.len() == 2
        ));
    }

    #[test]
    fn banned_or_unrelated_prefixes_are_never_persisted() {
        let dir = tempfile::tempdir().unwrap();
        for (prefix, command) in [
            (vec!["bash".to_string()], "bash -lc 'echo hi'"),
            (vec!["git".to_string()], "git status"),
            (vec!["npm".to_string(), "test".to_string()], "cargo test"),
        ] {
            let (a, seen) = approver(ApprovalDecision::AllowPrefix(prefix), dir.path());
            assert_eq!(a.ask("bash", command), PermissionReply::Once);
            assert!(!a.rules_path.exists(), "{command}");
            assert!(a.session_rules.lock().unwrap().is_empty());
            assert!(
                seen.lock()
                    .unwrap()
                    .iter()
                    .any(|e| matches!(e, RunEvent::Warning { .. }))
            );
        }
        // Dangerous commands: `always` degrades to once, prefixes refused.
        let (a, _) = approver(ApprovalDecision::Always, dir.path());
        assert_eq!(a.ask("bash", "rm -rf target"), PermissionReply::Once);
        let (a, _) = approver(
            ApprovalDecision::AllowPrefix(vec!["rm".into(), "-rf".into()]),
            dir.path(),
        );
        assert_eq!(a.ask("bash", "rm -rf target"), PermissionReply::Once);
        assert!(!a.rules_path.exists());
    }

    #[test]
    fn questions_route_to_the_interactive_approver_with_events() {
        let dir = tempfile::tempdir().unwrap();
        let (a, seen) = approver(ApprovalDecision::Reject, dir.path());
        let prompt = QuestionPrompt::from_input(&serde_json::json!({
            "question": "Which db?",
            "options": ["sqlite", "postgres"]
        }))
        .unwrap();
        match a.ask_question(&prompt) {
            QuestionReply::Answered(r) => assert_eq!(r.selected, vec!["sqlite".to_string()]),
            other => panic!("{other:?}"),
        }
        let events = seen.lock().unwrap();
        assert!(matches!(events[0], RunEvent::QuestionAsked { .. }));
        assert!(matches!(
            events[1],
            RunEvent::QuestionAnswered {
                declined: false,
                ..
            }
        ));
    }

    #[test]
    fn channel_approver_round_trips_and_fails_closed_without_a_ui() {
        let (approver, rx) = channel_approver();
        let req = PermissionRequest::new("bash", "cargo test", None);
        let worker = {
            let approver = approver.clone();
            let req = req.clone();
            std::thread::spawn(move || approver.ask_permission(&req))
        };
        let pending = rx.recv().unwrap();
        assert!(matches!(pending.request, ApprovalRequest::Permission(_)));
        assert!(
            pending.respond(ApprovalResponse::Permission(ApprovalDecision::parse(
                "p",
                Some(&req)
            )))
        );
        assert_eq!(
            worker.join().unwrap(),
            ApprovalDecision::AllowPrefix(vec!["cargo".into(), "test".into()])
        );
        drop(rx);
        assert_eq!(approver.ask_permission(&req), ApprovalDecision::Reject);
        let prompt = QuestionPrompt::from_input(&serde_json::json!({"question": "q"})).unwrap();
        assert_eq!(approver.ask_question(&prompt), QuestionReply::Declined);
        assert_eq!(
            NonInteractiveApprover.ask_permission(&req),
            ApprovalDecision::Reject
        );
    }

    #[test]
    fn collaboration_mode_toggles_and_parses() {
        assert_eq!(CollaborationMode::default(), CollaborationMode::Default);
        assert_eq!(
            CollaborationMode::Default.toggled(),
            CollaborationMode::Plan
        );
        assert_eq!(
            CollaborationMode::parse("PLAN"),
            Some(CollaborationMode::Plan)
        );
        assert!(CollaborationMode::Default.plan_posture("plan"));
        assert!(!CollaborationMode::Default.plan_posture("build"));
        assert!(CollaborationMode::Plan.plan_posture("build"));
    }

    #[test]
    fn tool_kinds_classify_commands_and_file_changes() {
        assert_eq!(ToolKind::for_tool("bash"), ToolKind::Command);
        assert_eq!(ToolKind::for_tool("apply_patch"), ToolKind::FileChange);
        assert_eq!(ToolKind::for_tool("mcp_x__y"), ToolKind::Mcp);
        assert_eq!(ToolKind::for_tool("read_mcp_resource"), ToolKind::Mcp);
        assert_eq!(ToolKind::for_tool("read"), ToolKind::Tool);
    }

    #[tokio::test]
    async fn elicitation_uses_the_interactive_approver_off_thread() {
        #[derive(Debug)]
        struct Accept;
        impl InteractiveApprover for Accept {
            fn ask_permission(&self, _r: &PermissionRequest) -> ApprovalDecision {
                ApprovalDecision::Reject
            }
            fn elicit(&self, _r: &ElicitationRequest) -> ElicitationResponse {
                ElicitationResponse::accept(Some(serde_json::json!({"name": "x"})))
            }
        }
        assert!(elicitation_handler(None, None, None).is_none());
        let seen: Arc<Mutex<Vec<RunEvent>>> = Arc::default();
        let sink = seen.clone();
        let handler = elicitation_handler(
            Some(Arc::new(Accept)),
            None,
            Some(Arc::new(move |e: &RunEvent| {
                sink.lock().unwrap().push(e.clone())
            })),
        )
        .unwrap();
        let resp = handler(ElicitationRequest::Form {
            server: "srv".into(),
            message: "name?".into(),
            requested_schema: serde_json::json!({"type": "object"}),
        })
        .await;
        assert_eq!(resp.action, ElicitationAction::Accept);
        let events = seen.lock().unwrap();
        assert!(matches!(events[0], RunEvent::ElicitationRequested { .. }));
        assert!(matches!(
            &events[1],
            RunEvent::ElicitationResolved { server, action: ElicitationAction::Accept } if server == "srv"
        ));
    }
}
