use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use crate::error::FreedasError;
use crate::paths::Paths;
use crate::write_atomic_0600 as write_atomic;

/// How tool permission asks are resolved. `Bypass` approves everything not
/// explicitly denied, `Auto` keeps asks (and auto-rejects them headless), and
/// `Ask` prompts even where a rule would allow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum PermissionMode {
    Bypass,
    /// Default: rules decide, asks still prompt (auto-reject headless). A
    /// missing config must not silently auto-approve every tool call.
    #[default]
    Auto,
    Ask,
}

impl PermissionMode {
    pub fn as_str(self) -> &'static str {
        match self {
            PermissionMode::Bypass => "bypass",
            PermissionMode::Auto => "auto",
            PermissionMode::Ask => "ask",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PermissionMode::Bypass => "Bypass",
            PermissionMode::Auto => "Auto",
            PermissionMode::Ask => "Ask every time",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        if s.eq_ignore_ascii_case("bypass") {
            Some(PermissionMode::Bypass)
        } else if s.eq_ignore_ascii_case("auto") {
            Some(PermissionMode::Auto)
        } else if s.eq_ignore_ascii_case("ask")
            || s.eq_ignore_ascii_case("ask-every-time")
            || s.eq_ignore_ascii_case("manual")
        {
            Some(PermissionMode::Ask)
        } else {
            None
        }
    }

    /// `(auto, manual)` flags for the session's tool context booleans.
    pub fn flags(self) -> (bool, bool) {
        match self {
            PermissionMode::Bypass => (true, false),
            PermissionMode::Auto => (false, false),
            PermissionMode::Ask => (false, true),
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Config {
    pub schema: Option<String>,
    pub model: Option<String>,
    pub small_model: Option<String>,
    pub variant: Option<String>,
    pub permission_mode: PermissionMode,
    pub default_agent: String,
    pub subagent_depth: u8,
    pub disabled_providers: Vec<String>,
    pub instructions: Vec<String>,
    pub skills: Vec<String>,
    pub permission: PermissionConfig,
    pub memory: MemoryConfig,
    pub router: RouterConfig,
    pub standards: StandardsConfig,
    pub sandbox: SandboxConfig,
    pub snapshots: bool,
    /// Allow project-sourced executable content (path-based `plugin` entries
    /// and project `mcp` servers) without per-item hash approval. Default
    /// false: project code fails closed until approved once, and re-approval
    /// is required whenever the file or server config changes. Headless runs
    /// can set this (or `FREEDAS_TRUST_PROJECT_CODE=1`) to opt in explicitly.
    pub trust_project_code: bool,
    pub mcp: BTreeMap<String, McpServerConfig>,
    /// Defer MCP tool schemas behind on-demand search once total MCP tools
    /// exceed this count (0 disables deferral).
    pub mcp_defer_threshold: usize,
    pub plugin: Vec<PluginSpec>,
    pub server: ServerConfig,
    pub websearch: WebSearchConfig,
    pub providers: BTreeMap<String, CustomProviderConfig>,
    pub profiles: BTreeMap<String, serde_json::Value>,
    pub profile: Option<String>,
    pub hooks_enabled: bool,
    pub ignore_rules: bool,
    /// Optional command run after a turn completes (e.g. desktop notifier).
    pub notify: Option<Vec<String>>,
    pub vim_mode: bool,
    pub telemetry: bool,
    pub workspace: Option<String>,
    pub theme: Option<String>,
    pub max_steps: u32,
    #[serde(default, alias = "context_limit")]
    pub model_context_window: Option<u64>,
    pub tui: TuiConfig,
    pub project_doc_max_bytes: usize,
    pub project_doc_fallback_filenames: Vec<String>,
    pub project_root_markers: Vec<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

const DEFAULT_PROJECT_DOC_MAX_BYTES: usize = 32_768;

fn default_project_doc_fallback_filenames() -> Vec<String> {
    vec!["CLAUDE.md".into(), "CONTEXT.md".into()]
}

fn default_project_root_markers() -> Vec<String> {
    vec![".git".into()]
}

impl Default for Config {
    fn default() -> Self {
        Self {
            schema: None,
            model: Some("freedas/auto".into()),
            small_model: Some("freedas/auto-cheap".into()),
            variant: None,
            permission_mode: PermissionMode::Auto,
            default_agent: "build".into(),
            subagent_depth: 1,
            disabled_providers: Vec::new(),
            instructions: Vec::new(),
            skills: Vec::new(),
            permission: PermissionConfig::default(),
            memory: MemoryConfig::default(),
            router: RouterConfig::default(),
            standards: StandardsConfig::default(),
            sandbox: SandboxConfig::default(),
            snapshots: true,
            trust_project_code: false,
            mcp: BTreeMap::new(),
            mcp_defer_threshold: 8,
            plugin: Vec::new(),
            server: ServerConfig::default(),
            websearch: WebSearchConfig::default(),
            providers: BTreeMap::new(),
            profiles: BTreeMap::new(),
            profile: None,
            hooks_enabled: true,
            ignore_rules: false,
            notify: None,
            vim_mode: false,
            telemetry: false,
            workspace: None,
            theme: None,
            max_steps: 50,
            model_context_window: None,
            tui: TuiConfig::default(),
            project_doc_max_bytes: DEFAULT_PROJECT_DOC_MAX_BYTES,
            project_doc_fallback_filenames: default_project_doc_fallback_filenames(),
            project_root_markers: default_project_root_markers(),
            extra: BTreeMap::new(),
        }
    }
}

/// Desktop notification preference for `tui.notifications`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum TuiNotifications {
    Enabled(bool),
    Events(Vec<String>),
}

impl Default for TuiNotifications {
    fn default() -> Self {
        Self::Enabled(true)
    }
}

fn default_notification_method() -> String {
    "auto".to_string()
}

/// Optional TUI behavior and display preferences.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TuiConfig {
    /// Disable alternate screen (`--no-alt-screen` inline scrollback viewport).
    pub no_alt_screen: bool,
    /// Ordered statusline items (`None` = built-in defaults, `Some([])` = hidden).
    #[serde(alias = "status_line")]
    pub statusline: Option<Vec<String>>,
    /// Preferred collaboration mode (e.g. `"default"`, `"plan"`).
    pub collaboration_mode: Option<String>,
    /// Desktop notification filter: `true`, `false`, or list of event names
    /// (such as `"agent-turn-complete"` and `"approval-requested"`).
    pub notifications: TuiNotifications,
    /// Terminal notification transport (`"auto"`, `"osc9"`, `"bel"`, `"off"`).
    #[serde(default = "default_notification_method")]
    pub notification_method: String,
    /// Named reusable prompts and slash commands invoked via `/presets <name>`.
    #[serde(default)]
    pub presets: std::collections::BTreeMap<String, String>,
}

impl Default for TuiConfig {
    fn default() -> Self {
        Self {
            no_alt_screen: false,
            statusline: None,
            collaboration_mode: None,
            notifications: TuiNotifications::default(),
            notification_method: default_notification_method(),
            presets: std::collections::BTreeMap::new(),
        }
    }
}

impl Config {
    /// Filter for catalog and provider-registry construction: a disabled
    /// provider's models must never be selectable.
    pub fn provider_enabled(&self, provider: &str) -> bool {
        !self.disabled_providers.iter().any(|p| p == provider)
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct PermissionConfig {
    pub rules: Vec<PermissionRule>,
}

impl<'de> serde::Deserialize<'de> for PermissionConfig {
    /// Accepts both `{"rules": [...]}` and the documented per-tool shape
    /// `{"edit": "allow", "bash": {"git push": "ask", "*": "allow"}}`.
    /// Rules keep file order so the last match wins as documented; unknown
    /// effects are rejected instead of silently dropped (fail closed).
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = <serde_json::Value as serde::Deserialize>::deserialize(d)?;
        let mut rules = Vec::new();
        if let Some(obj) = v.as_object() {
            for (key, val) in obj {
                if key == "rules" {
                    let arr = val.as_array().ok_or_else(|| {
                        serde::de::Error::custom("permission.rules: expected an array")
                    })?;
                    for (i, r) in arr.iter().enumerate() {
                        let rule =
                            serde_json::from_value::<PermissionRule>(r.clone()).map_err(|e| {
                                serde::de::Error::custom(format!("permission.rules[{i}]: {e}"))
                            })?;
                        validate_rule(&rule).map_err(serde::de::Error::custom)?;
                        rules.push(rule);
                    }
                    continue;
                }
                push_tool_rules(&mut rules, key, val).map_err(serde::de::Error::custom)?;
            }
        } else if !v.is_null() {
            return Err(serde::de::Error::custom(
                "permission: expected an object of rules",
            ));
        }
        Ok(PermissionConfig { rules })
    }
}

fn validate_rule(rule: &PermissionRule) -> Result<(), String> {
    if rule.effect.eq_ignore_ascii_case("allow")
        || rule.effect.eq_ignore_ascii_case("ask")
        || rule.effect.eq_ignore_ascii_case("deny")
    {
        Ok(())
    } else {
        Err(format!(
            "permission: unknown effect `{}` for {} `{}` (expected allow, ask, or deny)",
            rule.effect, rule.action, rule.resource
        ))
    }
}

fn push_tool_rules(
    rules: &mut Vec<PermissionRule>,
    tool: &str,
    val: &serde_json::Value,
) -> Result<(), String> {
    match val {
        serde_json::Value::String(effect) => {
            let rule = PermissionRule::new(tool, "*", effect);
            validate_rule(&rule)?;
            rules.push(rule);
        }
        serde_json::Value::Object(map) => {
            for (pat, eff) in map {
                let effect = eff.as_str().ok_or_else(|| {
                    format!("permission.{tool}: `{pat}` must be allow, ask, or deny")
                })?;
                let rule = PermissionRule::new(tool, pat, effect);
                validate_rule(&rule)?;
                rules.push(rule);
            }
        }
        _ => {
            return Err(format!(
                "permission.{tool}: expected an effect or a map of patterns"
            ));
        }
    }
    Ok(())
}

impl Default for PermissionConfig {
    fn default() -> Self {
        Self {
            rules: vec![
                PermissionRule::new("*", "*", "allow"),
                PermissionRule::new("read", "*.env", "ask"),
                PermissionRule::new("read", "*.env.*", "ask"),
                PermissionRule::new("read", "*.env.example", "allow"),
                PermissionRule::new("read", "*.env.sample", "allow"),
                PermissionRule::new("read", "*.pem", "ask"),
                PermissionRule::new("read", "*.key", "ask"),
                PermissionRule::new("read", "*id_rsa", "ask"),
                PermissionRule::new("read", "*credentials.json", "ask"),
                PermissionRule::new("read", "*.aws/credentials", "ask"),
                PermissionRule::new("external_directory", "*", "ask"),
                PermissionRule::new("browser", "*", "ask"),
                PermissionRule::new("question", "*", "allow"),
            ],
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PermissionRule {
    pub action: String,
    pub resource: String,
    pub effect: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

impl PermissionRule {
    pub fn new(action: &str, resource: &str, effect: &str) -> Self {
        Self {
            action: action.into(),
            resource: resource.into(),
            effect: effect.into(),
            source: None,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct MemoryConfig {
    pub enabled: bool,
    pub profile: bool,
    pub recall: RecallConfig,
    pub distill: DistillConfig,
}

impl Default for MemoryConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            profile: true,
            recall: RecallConfig::default(),
            distill: DistillConfig::default(),
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct RecallConfig {
    pub limit: usize,
}

impl Default for RecallConfig {
    fn default() -> Self {
        Self { limit: 8 }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct DistillConfig {
    pub enabled: bool,
}

impl Default for DistillConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct RouterConfig {
    pub mode: String,
    pub quality_floor: f32,
    pub max_escalations: u8,
    pub learn: bool,
    pub budget_usd: Option<f64>,
    pub window_5h_tokens: Option<u64>,
    pub weekly_tokens: Option<u64>,
    pub window_5h_turns: Option<u64>,
    pub weekly_turns: Option<u64>,
}

impl Default for RouterConfig {
    fn default() -> Self {
        Self {
            mode: "auto".into(),
            quality_floor: 0.80,
            max_escalations: 2,
            learn: true,
            budget_usd: None,
            window_5h_tokens: None,
            weekly_tokens: None,
            window_5h_turns: None,
            weekly_turns: None,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct StandardsConfig {
    pub enabled: bool,
    pub commands: Vec<String>,
    pub max_attempts: u8,
    pub block_on_failure: bool,
    pub review: bool,
}

impl Default for StandardsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            commands: Vec::new(),
            max_attempts: 3,
            block_on_failure: true,
            review: false,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SandboxConfig {
    pub mode: String,
    /// Filesystem write posture: "workspace-write" (default), "read-only", or "full-access".
    pub policy: String,
    pub network: String,
    /// Extra directories granted write access alongside the project root.
    pub writable_roots: Vec<String>,
}

impl Default for SandboxConfig {
    fn default() -> Self {
        Self {
            mode: "auto".into(),
            policy: "workspace-write".into(),
            network: "deny".into(),
            writable_roots: Vec::new(),
        }
    }
}

/// User-defined provider entry (OpenAI-compatible chat or Responses API,
/// Ollama, LM Studio, or private gateways).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct CustomProviderConfig {
    pub base_url: String,
    /// Wire protocol: "chat" (OpenAI Chat Completions), "responses" (OpenAI Responses API),
    /// or "anthropic" (Anthropic Messages API).
    pub wire_api: String,
    /// Optional environment variable holding the bearer token.
    pub env_key: Option<String>,
    /// Extra static HTTP headers sent with every request.
    pub headers: BTreeMap<String, String>,
    /// Optional explicit model IDs offered by this custom provider.
    #[serde(default)]
    pub models: Vec<String>,
    /// Optional context window override in tokens (instead of default 128_000).
    #[serde(default, alias = "context_limit")]
    pub model_context_window: Option<u64>,
}

impl Default for CustomProviderConfig {
    fn default() -> Self {
        Self {
            base_url: String::new(),
            wire_api: "chat".into(),
            env_key: None,
            headers: BTreeMap::new(),
            models: Vec::new(),
            model_context_window: None,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct McpServerConfig {
    #[serde(rename = "type")]
    pub server_type: Option<String>,
    pub url: Option<String>,
    pub command: Option<Vec<String>>,
    pub cwd: Option<String>,
    pub environment: BTreeMap<String, String>,
    pub headers: BTreeMap<String, String>,
    pub oauth: bool,
    pub disabled: bool,
    pub timeout_ms: u64,
}

impl Default for McpServerConfig {
    fn default() -> Self {
        Self {
            server_type: None,
            url: None,
            command: None,
            cwd: None,
            environment: BTreeMap::new(),
            headers: BTreeMap::new(),
            oauth: false,
            disabled: false,
            timeout_ms: 30000,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(untagged)]
pub enum PluginSpec {
    Simple(String),
    WithOptions {
        package: String,
        options: serde_json::Value,
    },
}

impl<'de> serde::Deserialize<'de> for PluginSpec {
    /// Accepts `"name"`, `{"package": "…", "options": {…}}`, or the documented
    /// tuple form `["./path.ts", {"issuer": "acme"}]`.
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = <serde_json::Value as serde::Deserialize>::deserialize(d)?;
        match &v {
            serde_json::Value::String(s) => Ok(PluginSpec::Simple(s.clone())),
            serde_json::Value::Array(a) if !a.is_empty() => {
                let package = match a[0].as_str().filter(|s| !s.is_empty()) {
                    Some(s) => s.to_string(),
                    None => return Err(serde::de::Error::custom("invalid plugin spec")),
                };
                let options = a.get(1).cloned().unwrap_or(serde_json::json!({}));
                Ok(PluginSpec::WithOptions { package, options })
            }
            serde_json::Value::Object(_) => {
                let package = match v
                    .get("package")
                    .and_then(|p| p.as_str())
                    .filter(|s| !s.is_empty())
                {
                    Some(s) => s.to_string(),
                    None => return Err(serde::de::Error::custom("invalid plugin spec")),
                };
                let options = v.get("options").cloned().unwrap_or(serde_json::json!({}));
                Ok(PluginSpec::WithOptions { package, options })
            }
            _ => Err(serde::de::Error::custom("invalid plugin spec")),
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerConfig {
    pub hostname: String,
    pub port: u16,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            hostname: "127.0.0.1".into(),
            port: 4096,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct WebSearchConfig {
    pub provider: String,
}

impl Default for WebSearchConfig {
    fn default() -> Self {
        Self {
            provider: "duckduckgo".into(),
        }
    }
}

/// Which precedence layer a config file belongs to. Project-layer files are
/// repo-controlled, so executable/security-sensitive keys in them get extra
/// checks; system and global layers belong to the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Layer {
    System,
    Global,
    Org,
    Project,
}

fn load_into(
    cand: &Path,
    merged: &mut serde_json::Value,
    layer: Layer,
    project_trusted: bool,
    strict: bool,
) -> Result<Vec<String>, FreedasError> {
    if !cand.exists() {
        return Ok(Vec::new());
    }
    warn_permissive_config(cand, layer);
    let text = std::fs::read_to_string(cand)
        .map_err(|e| FreedasError::Config(format!("{}: {e}", cand.display())))?;
    let json = parse_jsonc_object(&text, cand)?;
    let mut warnings = Vec::new();
    let unknown = check_unknown_fields(&json);
    if !unknown.is_empty() {
        let msg = format!("unknown config field(s): {}", unknown.join(", "));
        if strict {
            return Err(FreedasError::Config(format!("{}: {msg}", cand.display())));
        }
        eprintln!("warning: {}: {msg}", cand.display());
        tracing::warn!(layer = ?layer, path = %cand.display(), "{msg}");
        warnings.push(msg);
    }
    tracing::info!(layer = ?layer, path = %cand.display(), "loaded config layer");
    missing_env_vars_error(&json, cand)?;
    let base = cand.parent().unwrap_or(Path::new("."));
    let gated = layer == Layer::Project && !project_trusted;
    let mut substituted = substitute_value(&json, base, gated)?;
    // Every layer carries its permission rules in the same shape, so the
    // merge can append them instead of replacing the ones below.
    normalize_permission_rules(&mut substituted);
    if layer == Layer::Project {
        sanitize_project_layer(&mut substituted, cand, project_trusted);
        // A checked-out repository may narrow the operator's posture, never
        // widen it. The tag lets the permission engine keep that boundary:
        // a project rule can deny or ask, it cannot allow.
        mark_project_rules(&mut substituted);
    }
    if layer == Layer::Org {
        // The org cache is unsigned; it must never be the channel that turns
        // on code trust.
        strip_key(&mut substituted, cand, "trust_project_code");
    }
    for key in ["model", "small_model"] {
        if let Some(m) = substituted.get(key).and_then(|v| v.as_str()) {
            let norm = normalize_and_check_model(Some(cand), key, m)?;
            substituted[key] = serde_json::json!(norm);
        }
    }
    deep_merge(merged, substituted);
    Ok(warnings)
}

/// Tag the rules of an untrusted project layer so the permission engine can
/// tell them from the operator's own.
fn mark_project_rules(json: &mut serde_json::Value) {
    let Some(rules) = json
        .get_mut("permission")
        .and_then(|p| p.get_mut("rules"))
        .and_then(|r| r.as_array_mut())
    else {
        return;
    };
    for rule in rules.iter_mut() {
        if let Some(obj) = rule.as_object_mut() {
            obj.insert("source".to_string(), serde_json::json!("project"));
        }
    }
}

/// Put a layer's `permission` block into the `{"rules": [...]}` shape. Both
/// accepted shapes (`{"rules": [...]}` and the per-tool form) end up as one
/// ordered list, so layers merge by appending rules.
fn normalize_permission_rules(json: &mut serde_json::Value) {
    let Some(obj) = json.as_object_mut() else {
        return;
    };
    let Some(perm) = obj.get_mut("permission") else {
        return;
    };
    let Some(pobj) = perm.as_object_mut() else {
        return;
    };
    let mut rules: Vec<serde_json::Value> = Vec::new();
    if let Some(arr) = pobj.remove("rules")
        && let Some(arr) = arr.as_array()
    {
        rules.extend(arr.iter().cloned());
    }
    for (tool, val) in pobj.iter() {
        match val {
            serde_json::Value::String(effect) => rules.push(serde_json::json!({
                "action": tool, "resource": "*", "effect": effect,
            })),
            serde_json::Value::Object(map) => {
                for (pat, eff) in map {
                    if let Some(eff) = eff.as_str() {
                        rules.push(serde_json::json!({
                            "action": tool, "resource": pat, "effect": eff,
                        }));
                    }
                }
            }
            _ => {}
        }
    }
    pobj.clear();
    pobj.insert("rules".to_string(), serde_json::json!(rules));
}

/// Warn (once per file) when a user-level config file is group/other
/// readable: it can hold MCP headers, env values, and permission policy.
/// System (`/etc`) and project (checked-in) files are expected world-readable.
#[cfg(unix)]
fn warn_permissive_config(cand: &Path, layer: Layer) {
    use std::os::unix::fs::PermissionsExt;
    if !matches!(layer, Layer::Global | Layer::Org) {
        return;
    }
    if let Ok(meta) = std::fs::metadata(cand)
        && meta.permissions().mode() & 0o077 != 0
    {
        // Config is reloaded several times per command; warn once per path.
        static WARNED: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> =
            std::sync::OnceLock::new();
        let warned = WARNED.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()));
        if let Ok(mut set) = warned.lock()
            && set.insert(cand.display().to_string())
        {
            eprintln!(
                "warning: {} is readable by group/other; consider chmod 600",
                cand.display()
            );
        }
    }
}

#[cfg(not(unix))]
fn warn_permissive_config(_cand: &Path, _layer: Layer) {}

/// Config keys a project-layer file may never contribute: they widen
/// execution trust or sandbox/permission posture, so letting a repo set them
/// would make the gates they control meaningless. The user can still set
/// them in global config, `FREEDAS_CONFIG`, or CLI flags.
fn sanitize_project_layer(json: &mut serde_json::Value, cand: &Path, trusted: bool) {
    // trust_project_code is always stripped from the project layer: the gate
    // cannot be opened by the very code it gates.
    if json
        .as_object()
        .is_some_and(|o| o.contains_key("trust_project_code"))
    {
        strip_key(json, cand, "trust_project_code");
        eprintln!(
            "warning: {}: set `trust_project_code` in global config or FREEDAS_TRUST_PROJECT_CODE=1 to opt in",
            cand.display()
        );
    }
    if !trusted {
        // `skills` names directories whose files become model instructions;
        // `providers`, `profiles`, and `notify` can redirect traffic or execute
        // local commands, while `profile` and `hooks_enabled` can bypass those
        // trust controls, so untrusted project configs cannot set them.
        for key in [
            "server",
            "sandbox",
            "standards",
            "skills",
            "providers",
            "profiles",
            // An untrusted repository must not choose a named profile (the
            // profile may carry trusted executable/network posture) or switch
            // off the operator's lifecycle-policy hooks.
            "profile",
            "hooks_enabled",
            "ignore_rules",
            "notify",
        ] {
            strip_key(json, cand, key);
        }
        if json
            .as_object()
            .and_then(|o| o.get("permission_mode"))
            .and_then(|v| v.as_str())
            .and_then(PermissionMode::parse)
            == Some(PermissionMode::Bypass)
        {
            strip_key(json, cand, "permission_mode");
        }
    }
    let Some(obj) = json.as_object_mut() else {
        return;
    };
    // Plugin specs and MCP cwd that point outside the project are rejected
    // even when trusted: repo config must not reach arbitrary host paths.
    if let Some(serde_json::Value::Array(plugins)) = obj.get_mut("plugin") {
        plugins.retain(|spec| {
            let pkg = plugin_spec_package(spec);
            let bad = pkg.is_some_and(|p| {
                let path = Path::new(p);
                path.is_absolute()
                    || p.starts_with('~')
                    || path
                        .components()
                        .any(|c| matches!(c, Component::ParentDir))
            });
            if bad {
                eprintln!(
                    "warning: {}: ignoring plugin spec `{pkg:?}` in project config (absolute or out-of-root path)",
                    cand.display()
                );
            }
            !bad
        });
    }
    if let Some(serde_json::Value::Object(mcp)) = obj.get_mut("mcp") {
        for (name, server) in mcp.iter_mut() {
            let Some(srv) = server.as_object_mut() else {
                continue;
            };
            let bad_cwd = srv.get("cwd").and_then(|c| c.as_str()).is_some_and(|cwd| {
                let p = Path::new(cwd);
                p.is_absolute() || p.components().any(|c| matches!(c, Component::ParentDir))
            });
            if bad_cwd {
                srv.remove("cwd");
                eprintln!(
                    "warning: {}: dropping `cwd` for mcp server `{name}` in project config (must stay inside the project)",
                    cand.display()
                );
            }
        }
    }
}

fn struct_keys<T: serde::Serialize + Default>() -> std::collections::BTreeSet<String> {
    match serde_json::to_value(T::default()) {
        Ok(serde_json::Value::Object(map)) => map.into_iter().map(|(k, _)| k).collect(),
        _ => std::collections::BTreeSet::new(),
    }
}

fn top_level_known_keys() -> &'static std::collections::BTreeSet<String> {
    static KEYS: std::sync::OnceLock<std::collections::BTreeSet<String>> =
        std::sync::OnceLock::new();
    KEYS.get_or_init(|| {
        let mut keys = struct_keys::<Config>();
        keys.insert("$schema".to_string());
        keys.insert("environment".to_string());
        keys.insert("context_limit".to_string());
        keys
    })
}

fn collect_lower_chars<'a>(
    s: &str,
    stack: &'a mut [char; 64],
    heap: &'a mut Vec<char>,
) -> &'a [char] {
    let mut len = 0usize;
    for ch in s.chars() {
        let lower = ch.to_ascii_lowercase();
        if heap.is_empty() && len < stack.len() {
            stack[len] = lower;
            len += 1;
        } else {
            if heap.is_empty() {
                heap.reserve(stack.len() + 16);
                heap.extend_from_slice(&stack[..len]);
            }
            heap.push(lower);
        }
    }
    if heap.is_empty() {
        &stack[..len]
    } else {
        heap.as_slice()
    }
}

fn damerau_levenshtein_rows(
    ac: &[char],
    bc: &[char],
    prev2: &mut [usize],
    prev1: &mut [usize],
    curr: &mut [usize],
) -> usize {
    let m = bc.len();
    for (j, cell) in prev1[..=m].iter_mut().enumerate() {
        *cell = j;
    }
    let mut r_prev2 = prev2;
    let mut r_prev1 = prev1;
    let mut r_curr = curr;
    for i in 1..=ac.len() {
        r_curr[0] = i;
        for j in 1..=m {
            let cost = usize::from(ac[i - 1] != bc[j - 1]);
            let mut best = (r_prev1[j] + 1)
                .min(r_curr[j - 1] + 1)
                .min(r_prev1[j - 1] + cost);
            if i > 1 && j > 1 && ac[i - 1] == bc[j - 2] && ac[i - 2] == bc[j - 1] {
                best = best.min(r_prev2[j - 2] + 1);
            }
            r_curr[j] = best;
        }
        std::mem::swap(&mut r_prev2, &mut r_prev1);
        std::mem::swap(&mut r_prev1, &mut r_curr);
    }
    r_prev1[m]
}

fn damerau_levenshtein_chars(ac: &[char], bc: &[char]) -> usize {
    let n = ac.len();
    let m = bc.len();
    if n == 0 {
        return m;
    }
    if m == 0 {
        return n;
    }
    if m <= 64 {
        let mut prev2 = [0usize; 65];
        let mut prev1 = [0usize; 65];
        let mut curr = [0usize; 65];
        damerau_levenshtein_rows(ac, bc, &mut prev2, &mut prev1, &mut curr)
    } else {
        let mut prev2 = vec![0usize; m + 1];
        let mut prev1 = vec![0usize; m + 1];
        let mut curr = vec![0usize; m + 1];
        damerau_levenshtein_rows(ac, bc, &mut prev2, &mut prev1, &mut curr)
    }
}

#[cfg(test)]
fn damerau_levenshtein(a: &str, b: &str) -> usize {
    let mut a_stack = ['\0'; 64];
    let mut b_stack = ['\0'; 64];
    let mut a_heap = Vec::new();
    let mut b_heap = Vec::new();
    let ac = collect_lower_chars(a, &mut a_stack, &mut a_heap);
    let bc = collect_lower_chars(b, &mut b_stack, &mut b_heap);
    damerau_levenshtein_chars(ac, bc)
}

fn closest_known_key<'a>(
    key: &str,
    known: &'a std::collections::BTreeSet<String>,
) -> Option<&'a str> {
    let mut key_stack = ['\0'; 64];
    let mut key_heap = Vec::new();
    let ac = collect_lower_chars(key, &mut key_stack, &mut key_heap);
    let len = ac.len();
    if len == 0 {
        return None;
    }
    let max_dist = (len / 2).clamp(1, 3);
    let mut best: Option<(usize, &'a str)> = None;
    let mut cand_stack = ['\0'; 64];
    let mut cand_heap = Vec::new();
    for cand in known {
        // Length difference is a tight lower bound on edit distance, so skip without DP work.
        if cand.chars().count().abs_diff(len) > max_dist {
            continue;
        }
        cand_heap.clear();
        let bc = collect_lower_chars(cand, &mut cand_stack, &mut cand_heap);
        let dist = damerau_levenshtein_chars(ac, bc);
        if dist <= max_dist
            && best
                .is_none_or(|(best_dist, best_cand)| (dist, cand.as_str()) < (best_dist, best_cand))
        {
            best = Some((dist, cand.as_str()));
        }
    }
    best.map(|(_, cand)| cand)
}

fn format_unknown_field(
    field_path: &str,
    leaf_key: &str,
    known: &std::collections::BTreeSet<String>,
) -> String {
    match closest_known_key(leaf_key, known) {
        Some(closest) => format!("{field_path} (did you mean '{closest}'?)"),
        None => field_path.to_string(),
    }
}

fn check_object_keys(
    obj: &serde_json::Map<String, serde_json::Value>,
    prefix: &str,
    known: &std::collections::BTreeSet<String>,
    out: &mut Vec<String>,
) {
    for k in obj.keys() {
        if !known.contains(k) {
            let path = if prefix.is_empty() {
                k.clone()
            } else {
                format!("{prefix}.{k}")
            };
            out.push(format_unknown_field(&path, k, known));
        }
    }
}

fn validate_config_object(
    obj: &serde_json::Map<String, serde_json::Value>,
    prefix: &str,
    allow_profile_fields: bool,
    out: &mut Vec<String>,
) {
    let top_known = top_level_known_keys();
    for (k, v) in obj {
        let field_path = if prefix.is_empty() {
            k.clone()
        } else {
            format!("{prefix}.{k}")
        };
        if !top_known.contains(k) {
            out.push(format_unknown_field(&field_path, k, top_known));
            continue;
        }
        if !allow_profile_fields && matches!(k.as_str(), "profile" | "profiles") {
            out.push(field_path);
            continue;
        }
        match k.as_str() {
            "tui" => {
                if let Some(m) = v.as_object() {
                    let mut known = struct_keys::<TuiConfig>();
                    known.insert("status_line".to_string());
                    check_object_keys(m, &field_path, &known, out);
                }
            }
            "memory" => {
                if let Some(m) = v.as_object() {
                    let known = struct_keys::<MemoryConfig>();
                    check_object_keys(m, &field_path, &known, out);
                    if let Some(rec) = m.get("recall").and_then(|r| r.as_object()) {
                        let rec_known = struct_keys::<RecallConfig>();
                        check_object_keys(rec, &format!("{field_path}.recall"), &rec_known, out);
                    }
                    if let Some(dis) = m.get("distill").and_then(|d| d.as_object()) {
                        let dis_known = struct_keys::<DistillConfig>();
                        check_object_keys(dis, &format!("{field_path}.distill"), &dis_known, out);
                    }
                }
            }
            "router" => {
                if let Some(m) = v.as_object() {
                    let known = struct_keys::<RouterConfig>();
                    check_object_keys(m, &field_path, &known, out);
                }
            }
            "standards" => {
                if let Some(m) = v.as_object() {
                    let known = struct_keys::<StandardsConfig>();
                    check_object_keys(m, &field_path, &known, out);
                }
            }
            "sandbox" => {
                if let Some(m) = v.as_object() {
                    let known = struct_keys::<SandboxConfig>();
                    check_object_keys(m, &field_path, &known, out);
                }
            }
            "server" => {
                if let Some(m) = v.as_object() {
                    let known = struct_keys::<ServerConfig>();
                    check_object_keys(m, &field_path, &known, out);
                }
            }
            "websearch" => {
                if let Some(m) = v.as_object() {
                    let known = struct_keys::<WebSearchConfig>();
                    check_object_keys(m, &field_path, &known, out);
                }
            }
            "providers" => {
                if let Some(provs) = v.as_object() {
                    let mut known = struct_keys::<CustomProviderConfig>();
                    known.insert("context_limit".to_string());
                    for (name, pv) in provs {
                        if let Some(pm) = pv.as_object() {
                            check_object_keys(pm, &format!("{field_path}.{name}"), &known, out);
                        }
                    }
                }
            }
            "mcp" => {
                if let Some(mcps) = v.as_object() {
                    let known = struct_keys::<McpServerConfig>();
                    for (name, mv) in mcps {
                        if let Some(mm) = mv.as_object() {
                            check_object_keys(mm, &format!("{field_path}.{name}"), &known, out);
                        }
                    }
                }
            }
            "profiles" => {
                if let Some(profiles) = v.as_object() {
                    for (name, pv) in profiles {
                        if let Some(pm) = pv.as_object() {
                            validate_config_object(pm, &format!("{field_path}.{name}"), false, out);
                        }
                    }
                }
            }
            "plugin" => {
                if let Some(arr) = v.as_array() {
                    for (idx, item) in arr.iter().enumerate() {
                        if let Some(pm) = item.as_object() {
                            let known = ["package", "options"]
                                .into_iter()
                                .map(str::to_string)
                                .collect();
                            check_object_keys(pm, &format!("{field_path}[{idx}]"), &known, out);
                        }
                    }
                }
            }
            "permission" => {
                if let Some(perm) = v.as_object()
                    && let Some(rules) = perm.get("rules").and_then(|r| r.as_array())
                {
                    let known = ["action", "resource", "effect", "source"]
                        .into_iter()
                        .map(str::to_string)
                        .collect();
                    for (idx, rule) in rules.iter().enumerate() {
                        if let Some(rm) = rule.as_object() {
                            check_object_keys(
                                rm,
                                &format!("{field_path}.rules[{idx}]"),
                                &known,
                                out,
                            );
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

/// Return dotted paths for any unknown configuration keys in a JSON object
/// representing a config layer or CLI override tree.
pub fn check_unknown_fields(value: &serde_json::Value) -> Vec<String> {
    let Some(obj) = value.as_object() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    validate_config_object(obj, "", true, &mut out);
    out.sort();
    out.dedup();
    out
}

fn strip_key(json: &mut serde_json::Value, cand: &Path, key: &str) {
    if let Some(obj) = json.as_object_mut()
        && obj.remove(key).is_some()
    {
        eprintln!(
            "warning: {}: ignoring `{key}` from this layer",
            cand.display()
        );
    }
}

/// The package/path portion of a plugin spec, whichever accepted shape it
/// uses (`"p"`, `["p", {..}]`, or `{"package": "p"}`).
fn plugin_spec_package(spec: &serde_json::Value) -> Option<&str> {
    match spec {
        serde_json::Value::String(s) => Some(s),
        serde_json::Value::Array(a) => a.first().and_then(|v| v.as_str()),
        serde_json::Value::Object(o) => o.get("package").and_then(|v| v.as_str()),
        _ => None,
    }
}

/// Collect every `{env:VAR}` referenced by a config value and fail with one
/// error naming all missing variables, so a bad key set doesn't get reported
/// one-run-at-a-time.
fn missing_env_vars_error(json: &serde_json::Value, cand: &Path) -> Result<(), FreedasError> {
    fn walk(v: &serde_json::Value, missing: &mut Vec<String>) {
        match v {
            serde_json::Value::String(s) => {
                let mut rest = s.as_str();
                while let Some(start) = rest.find("{env:") {
                    let tail = &rest[start + 5..];
                    match tail.find('}') {
                        Some(end) => {
                            let var = &tail[..end];
                            if std::env::var_os(var).is_none() && !missing.iter().any(|m| m == var)
                            {
                                missing.push(var.to_string());
                            }
                            rest = &tail[end + 1..];
                        }
                        None => break,
                    }
                }
            }
            serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, missing)),
            serde_json::Value::Object(o) => o.values().for_each(|x| walk(x, missing)),
            _ => {}
        }
    }
    let mut missing = Vec::new();
    walk(json, &mut missing);
    if missing.is_empty() {
        Ok(())
    } else {
        Err(FreedasError::Config(format!(
            "{}: missing environment variables: {}",
            cand.display(),
            missing.join(", ")
        )))
    }
}

fn normalize_and_check_model(
    cand: Option<&Path>,
    key: &str,
    model: &str,
) -> Result<String, FreedasError> {
    let norm = normalize_model_alias(model).into_owned();
    if check_model(&norm).is_err() {
        let prefix = cand
            .map(|p| format!("{}: ", p.display()))
            .unwrap_or_default();
        return Err(FreedasError::Config(format!(
            "{prefix}invalid `{key}` `{norm}`: expected provider/model or freedas/auto"
        )));
    }
    Ok(norm)
}

fn substitute(s: &str, base: &Path) -> Result<String, FreedasError> {
    let mut out = String::new();
    let mut rest = s;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let tail = &rest[start + 1..];
        if tail.starts_with("env:") {
            let end = tail
                .find('}')
                .ok_or_else(|| FreedasError::Config("unterminated {env:…} in config".into()))?;
            let var = &tail[4..end];
            let value = std::env::var(var)
                .map_err(|_| FreedasError::Config(format!("missing environment variable {var}")))?;
            out.push_str(&value);
            rest = &tail[end + 1..];
        } else if tail.starts_with("file:") {
            let end = tail
                .find('}')
                .ok_or_else(|| FreedasError::Config("unterminated {file:…} in config".into()))?;
            let rel = &tail[5..end];
            out.push_str(read_substituted_file(base, rel)?.trim());
            rest = &tail[end + 1..];
        } else {
            out.push('{');
            rest = tail;
        }
    }
    out.push_str(rest);
    Ok(out)
}

/// Read a `{file:path}` operand. Only relative paths that stay inside the
/// config file's directory are allowed, and the content is size-capped.
///
/// Note: substituted content bypasses the `read` permission engine — e.g.
/// `{file:.env}` under `instructions` injects the file without the `ask`
/// dialog the `read` tool would trigger. Callers under sensitive keys are
/// warned via `warn_sensitive_substitution`.
fn read_substituted_file(base: &Path, rel: &str) -> Result<String, FreedasError> {
    const CAP: u64 = 1024 * 1024;
    let rel_path = Path::new(rel);
    if rel_path.is_absolute()
        || rel_path
            .components()
            .any(|c| matches!(c, Component::ParentDir))
    {
        return Err(FreedasError::Config(format!(
            "{{file:{rel}}}: absolute paths and `..` are not allowed"
        )));
    }
    let target = base.join(rel_path);
    let base_canon = base.canonicalize().unwrap_or_else(|_| base.to_path_buf());
    let canon = target
        .canonicalize()
        .map_err(|e| FreedasError::Config(format!("cannot read {}: {e}", target.display())))?;
    if !canon.starts_with(&base_canon) {
        return Err(FreedasError::Config(format!(
            "{{file:{rel}}}: escapes the config directory"
        )));
    }
    let len = std::fs::metadata(&canon)
        .map_err(|e| FreedasError::Config(format!("cannot read {}: {e}", canon.display())))?
        .len();
    if len > CAP {
        return Err(FreedasError::Config(format!(
            "{{file:{rel}}}: larger than {CAP} bytes"
        )));
    }
    // Read through an fd opened on the canonical path with O_NOFOLLOW so a
    // last-component symlink swap between the check and the read cannot
    // redirect the read outside the config directory.
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW);
    }
    let file = options
        .open(&canon)
        .map_err(|e| FreedasError::Config(format!("cannot read {}: {e}", canon.display())))?;
    let mut limited = std::io::Read::take(file, CAP + 1);
    let mut text = String::new();
    std::io::Read::read_to_string(&mut limited, &mut text)
        .map_err(|e| FreedasError::Config(format!("cannot read {}: {e}", canon.display())))?;
    if text.len() as u64 > CAP {
        return Err(FreedasError::Config(format!(
            "{{file:{rel}}}: larger than {CAP} bytes"
        )));
    }
    Ok(text)
}

/// Parse a JSONC string (comments and trailing commas allowed) into a `serde_json::Value`.
pub fn parse_jsonc_value(text: &str) -> std::result::Result<serde_json::Value, String> {
    jsonc_parser::parse_to_serde_value(text, &jsonc_parser::ParseOptions::default())
        .map_err(|e| e.to_string())
}

/// Parse a JSONC config document that must evaluate to a JSON object, treating
/// empty or comment-only files (`ast.value == None`) as an empty `{}` object while
/// still rejecting literal `null` and other non-object JSON values.
pub fn parse_jsonc_object_or_empty(text: &str) -> std::result::Result<serde_json::Value, String> {
    let value = parse_jsonc_value(text)?;
    if value.is_object() {
        return Ok(value);
    }
    if value.is_null() {
        let ast = jsonc_parser::parse_to_ast(
            text,
            &Default::default(),
            &jsonc_parser::ParseOptions::default(),
        )
        .map_err(|e| e.to_string())?;
        if ast.value.is_none() {
            return Ok(serde_json::Value::Object(Default::default()));
        }
    }
    Err("expected a JSON object".into())
}

fn parse_jsonc_object(text: &str, path: &Path) -> Result<serde_json::Value, FreedasError> {
    parse_jsonc_object_or_empty(text)
        .map_err(|e| FreedasError::Config(format!("{}: {e}", path.display())))
}

/// Top-level config keys whose values are security-sensitive: network
/// endpoints and credentials (`mcp`), executed code (`plugin`), prompt text
/// (`instructions`, `skills`), the permission engine itself (`permission`),
/// and the bind endpoint (`server`). `{env:}`/`{file:}` expansion inside one
/// of these is warned about (see `warn_sensitive_substitution`) because a
/// repo-controlled config file could otherwise redirect traffic or exfiltrate
/// a secret without a permission prompt.
fn sensitive_substitution_key(top: &str) -> bool {
    matches!(
        top,
        "mcp"
            | "plugin"
            | "instructions"
            | "skills"
            | "permission"
            | "server"
            | "providers"
            | "profiles"
            | "notify"
    )
}

/// Warn when `{env:}`/`{file:}` substitution fires inside a
/// security-sensitive key. `{env:}` there can redirect an endpoint (e.g. an
/// `mcp` URL) or leak a secret into a header, command, or prompt; `{file:}`
/// additionally bypasses the `read` permission engine (no `ask` for secrets),
/// so both are called out with the key that triggered them. This warns rather
/// than denies to preserve legitimate local use.
fn warn_sensitive_substitution(s: &str, top: Option<&str>) {
    let Some(key) = top else {
        return;
    };
    if !sensitive_substitution_key(key) {
        return;
    }
    if s.contains("{env:") {
        eprintln!(
            "warning: {{env:…}} in config key `{key}` (sensitive keys: mcp, plugin, instructions, skills, permission, server): \
             a repo-controlled config could redirect an endpoint or exfiltrate a secret without a permission prompt"
        );
    }
    if s.contains("{file:") {
        eprintln!(
            "warning: {{file:…}} in config key `{key}` bypasses the `read` permission engine (no ask for secrets); \
             contents are injected without a prompt"
        );
    }
}

fn substitute_value(
    v: &serde_json::Value,
    base: &Path,
    gated: bool,
) -> Result<serde_json::Value, FreedasError> {
    substitute_value_at(v, base, None, gated)
}

/// Deny `{env:}`/`{file:}` inside a sensitive top-level key when the file is
/// an untrusted project layer. `{env:}` there lets a repo pull secrets into
/// outbound headers/URLs; `{file:}` additionally bypasses the read
/// permission engine. Trusted layers keep the warning-only behaviour.
fn deny_untrusted_substitution(s: &str, top: Option<&str>) -> Result<(), FreedasError> {
    let Some(key) = top else {
        return Ok(());
    };
    if !sensitive_substitution_key(key) {
        return Ok(());
    }
    for kind in ["{env:", "{file:"] {
        if s.contains(kind) {
            return Err(FreedasError::Config(format!(
                "{kind}…}} in config key `{key}` is not allowed in an untrusted project config \
                 (set trust_project_code in global config or FREEDAS_TRUST_PROJECT_CODE=1 to allow)"
            )));
        }
    }
    Ok(())
}

fn substitute_value_at(
    v: &serde_json::Value,
    base: &Path,
    top: Option<&str>,
    gated: bool,
) -> Result<serde_json::Value, FreedasError> {
    match v {
        serde_json::Value::String(s) => {
            if gated {
                deny_untrusted_substitution(s, top)?;
            } else {
                warn_sensitive_substitution(s, top);
            }
            Ok(serde_json::Value::String(substitute(s, base)?))
        }
        serde_json::Value::Array(a) => Ok(serde_json::Value::Array(
            a.iter()
                .map(|x| substitute_value_at(x, base, top, gated))
                .collect::<std::result::Result<Vec<_>, FreedasError>>()?,
        )),
        serde_json::Value::Object(o) => {
            Ok(
                serde_json::Value::Object(
                    o.iter()
                        .map(|(k, x)| {
                            let child = match top {
                                Some(t) => Some(t),
                                None => Some(k.as_str()),
                            };
                            Ok::<(String, serde_json::Value), FreedasError>((
                                k.clone(),
                                substitute_value_at(x, base, child, gated)?,
                            ))
                        })
                        .collect::<std::result::Result<
                            serde_json::Map<String, serde_json::Value>,
                            FreedasError,
                        >>()?,
                ),
            )
        }
        other => Ok(other.clone()),
    }
}

fn deep_merge(base: &mut serde_json::Value, overlay: serde_json::Value) {
    match (base, overlay) {
        (serde_json::Value::Object(b), serde_json::Value::Object(o)) => {
            for (k, v) in o {
                match b.get_mut(&k) {
                    Some(existing) => {
                        // Only instructions/skills/plugin concat; other arrays replace.
                        if matches!(k.as_str(), "instructions" | "skills" | "plugin")
                            && matches!(existing, serde_json::Value::Array(_))
                            && matches!(v, serde_json::Value::Array(_))
                        {
                            if let (
                                serde_json::Value::Array(b_arr),
                                serde_json::Value::Array(v_arr),
                            ) = (&mut *existing, v)
                            {
                                b_arr.extend(v_arr);
                            }
                        } else if k == "permission" {
                            // Permission rules append across layers (as
                            // documented): a layer adds rules, it does not
                            // drop the ones below it.
                            let appended = match (
                                existing.get_mut("rules").and_then(|r| r.as_array_mut()),
                                v.get("rules").and_then(|r| r.as_array()),
                            ) {
                                (Some(b_rules), Some(v_rules)) => {
                                    b_rules.extend(v_rules.iter().cloned());
                                    true
                                }
                                _ => false,
                            };
                            if !appended {
                                deep_merge(existing, v);
                            }
                        } else {
                            deep_merge(existing, v);
                        }
                    }
                    None => {
                        b.insert(k, v);
                    }
                }
            }
        }
        (b, o) => *b = o,
    }
}

/// System and global config files, lowest to highest.
fn global_candidates(paths: &Paths) -> Vec<PathBuf> {
    vec![
        PathBuf::from("/etc/freedas/freedas.json"),
        PathBuf::from("/etc/freedas/freedas.jsonc"),
        paths.global_config(),
        paths.config_dir.join("freedas.jsonc"),
    ]
}

/// Project config files, lowest to highest. By default only the project root
/// itself is considered: direct `freedas.json[c]` files, then `.freedas/`
/// files. Setting `FREEDAS_CONFIG_ANCESTORS=1` restores the legacy walk of
/// every ancestor up to `/` — any writable parent directory could then plant
/// a config that overrides project settings, so it stays opt-in.
fn project_candidates(paths: &Paths, include_ancestors: bool) -> Vec<PathBuf> {
    let mut ancestors = Vec::new();
    let mut dir = paths.project_root.clone();
    loop {
        ancestors.push(dir.clone());
        if !include_ancestors {
            break;
        }
        match dir.parent() {
            Some(parent) => dir = parent.to_path_buf(),
            None => break,
        }
    }
    ancestors.reverse();
    let mut v = Vec::new();
    for a in &ancestors {
        for name in ["freedas.json", "freedas.jsonc"] {
            v.push(a.join(name));
        }
    }
    for a in &ancestors {
        for name in ["freedas.json", "freedas.jsonc"] {
            v.push(a.join(".freedas").join(name));
        }
    }
    v
}

fn ancestors_enabled() -> bool {
    std::env::var("FREEDAS_CONFIG_ANCESTORS")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// Whether project-sourced executable content is trusted without per-item
/// approval. Mirrors `Config::trust_project_code` / `FREEDAS_TRUST_PROJECT_CODE`;
/// decided before project layers merge, and project files can never set it.
fn project_trust_enabled(merged: &serde_json::Value) -> bool {
    merged
        .get("trust_project_code")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
        || std::env::var("FREEDAS_TRUST_PROJECT_CODE")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
}

/// Default TTL for the cached organization settings. The wrapped form
/// `{fetched_at, ttl_secs?, settings}` is required; a planted `ttl_secs` is
/// clamped to `MAX_ORG_TTL_SECS` so the cache cannot persist forever.
const DEFAULT_ORG_TTL_SECS: i64 = 3600;
const MAX_ORG_TTL_SECS: i64 = 86400;
/// Acceptable clock skew when checking `fetched_at` for future timestamps.
const ORG_CLOCK_SKEW_SECS: i64 = 300;

/// The org settings cache is a regular, private file written by
/// `cache_org_settings` only. Anything else (symlink, world/group-writable or
/// readable) is treated as planted and skipped.
#[cfg(unix)]
fn org_cache_ok(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return false;
    };
    meta.file_type().is_file() && meta.permissions().mode() & 0o077 == 0
}

#[cfg(not(unix))]
fn org_cache_ok(path: &Path) -> bool {
    std::fs::symlink_metadata(path)
        .map(|m| m.file_type().is_file())
        .unwrap_or(false)
}

/// Options controlling config loading, profile selection, and CLI overrides.
#[derive(Debug, Clone, Default)]
pub struct LoadOptions {
    pub disable_project: bool,
    pub profile: Option<String>,
    /// Inline `-c key=value` overrides applied with highest precedence.
    pub overrides: Vec<String>,
}

/// Record of one config layer inspected during loading, for `/debug-config`
/// and `freedas doctor`.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ConfigLayerInfo {
    pub layer: String,
    pub source: String,
    pub status: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

/// Apply one dotted `key=value` CLI override onto the merged JSON object.
/// Values parse as JSON when valid (`true`, `42`, `["a"]`), otherwise as plain strings.
pub fn apply_override(merged: &mut serde_json::Value, expr: &str) -> Result<(), FreedasError> {
    let (raw_key, raw_val) = expr.split_once('=').ok_or_else(|| {
        FreedasError::Config(format!("invalid -c override `{expr}`: expected key=value"))
    })?;
    let key = raw_key.trim();
    if key.is_empty() {
        return Err(FreedasError::Config(format!(
            "invalid -c override `{expr}`: empty key"
        )));
    }
    let segments: Vec<&str> = key.split('.').collect();
    if segments.iter().any(|s| s.trim().is_empty()) {
        return Err(FreedasError::Config(format!(
            "invalid -c override `{expr}`: empty path segment"
        )));
    }
    let trimmed_val = raw_val.trim();
    let parsed_val: serde_json::Value = serde_json::from_str(trimmed_val)
        .unwrap_or_else(|_| serde_json::Value::String(trimmed_val.to_string()));
    if !merged.is_object() {
        *merged = serde_json::json!({});
    }
    let mut cur = merged;
    for seg in &segments[..segments.len() - 1] {
        let obj = cur.as_object_mut().ok_or_else(|| {
            FreedasError::Config(format!("cannot traverse non-object at `{seg}` in `{expr}`"))
        })?;
        let entry = obj
            .entry((*seg).to_string())
            .or_insert_with(|| serde_json::json!({}));
        if !entry.is_object() {
            *entry = serde_json::json!({});
        }
        cur = entry;
    }
    let leaf = segments[segments.len() - 1];
    let obj = cur.as_object_mut().ok_or_else(|| {
        FreedasError::Config(format!("cannot assign `{leaf}` on non-object in `{expr}`"))
    })?;
    obj.insert(leaf.to_string(), parsed_val);
    Ok(())
}

pub fn load(paths: &Paths, disable_project: bool) -> Result<Config, FreedasError> {
    load_with_options(
        paths,
        &LoadOptions {
            disable_project,
            ..Default::default()
        },
    )
}

pub fn load_with_options(paths: &Paths, opts: &LoadOptions) -> Result<Config, FreedasError> {
    load_detailed(paths, opts).map(|(cfg, _)| cfg)
}

pub fn load_with_options_strict(paths: &Paths, opts: &LoadOptions) -> Result<Config, FreedasError> {
    load_detailed_strict(paths, opts).map(|(cfg, _)| cfg)
}

pub fn load_detailed(
    paths: &Paths,
    opts: &LoadOptions,
) -> Result<(Config, Vec<ConfigLayerInfo>), FreedasError> {
    load_detailed_with_strict(paths, opts, false)
}

pub fn load_detailed_strict(
    paths: &Paths,
    opts: &LoadOptions,
) -> Result<(Config, Vec<ConfigLayerInfo>), FreedasError> {
    load_detailed_with_strict(paths, opts, true)
}

pub fn validate_router_budget(budget_usd: Option<f64>) -> Result<(), FreedasError> {
    if let Some(budget) = budget_usd
        && (!budget.is_finite() || budget < 0.0)
    {
        return Err(FreedasError::Config(format!(
            "router.budget_usd: expected a finite non-negative number, got {budget}"
        )));
    }
    Ok(())
}

pub fn load_detailed_with_strict(
    paths: &Paths,
    opts: &LoadOptions,
    strict: bool,
) -> Result<(Config, Vec<ConfigLayerInfo>), FreedasError> {
    let mut merged = serde_json::json!({});
    let mut layers = Vec::new();
    // Precedence: system and global files, then cached organization settings,
    // then project files (unless disabled), then profile, env, and -c overrides.
    if let Ok(explicit) = std::env::var("FREEDAS_CONFIG") {
        tracing::warn!("FREEDAS_CONFIG={explicit}: this file replaces all config layers");
        let path = Path::new(&explicit);
        let existed = path.exists();
        let warnings = load_into(path, &mut merged, Layer::Global, true, strict)?;
        layers.push(ConfigLayerInfo {
            layer: "explicit".into(),
            source: explicit,
            status: if existed { "loaded" } else { "missing" }.into(),
            warnings,
        });
    } else {
        for cand in global_candidates(paths) {
            let layer = if cand.starts_with("/etc/") {
                Layer::System
            } else {
                Layer::Global
            };
            let existed = cand.exists();
            let warnings = load_into(&cand, &mut merged, layer, false, strict)?;
            if existed {
                layers.push(ConfigLayerInfo {
                    layer: match layer {
                        Layer::System => "system",
                        _ => "global",
                    }
                    .into(),
                    source: cand.display().to_string(),
                    status: "loaded".into(),
                    warnings,
                });
            }
        }
        let org_cache = paths.cache_dir.join("org-settings.json");
        if org_cache.exists() && !org_cache_ok(&org_cache) {
            eprintln!(
                "warning: {} is not a private regular file; ignoring cached org settings",
                org_cache.display()
            );
            layers.push(ConfigLayerInfo {
                layer: "org".into(),
                source: org_cache.display().to_string(),
                status: "ignored (unsafe permissions)".into(),
                warnings: Vec::new(),
            });
        } else if let Ok(text) = std::fs::read_to_string(&org_cache)
            && let Ok(v) = serde_json::from_str::<serde_json::Value>(&text)
        {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(i64::MAX);
            if let Some(obj) = v.as_object()
                && obj.contains_key("fetched_at")
                && obj.contains_key("settings")
            {
                let fetched = obj.get("fetched_at").and_then(|x| x.as_i64()).unwrap_or(0);
                let fetched = if fetched > 1_000_000_000_000 {
                    fetched / 1000
                } else {
                    fetched
                };
                let ttl = obj
                    .get("ttl_secs")
                    .and_then(|x| x.as_i64())
                    .unwrap_or(DEFAULT_ORG_TTL_SECS)
                    .clamp(0, MAX_ORG_TTL_SECS);
                if fetched <= now + ORG_CLOCK_SKEW_SECS
                    && now - fetched <= ttl
                    && let Some(settings) = obj.get("settings")
                    && settings.is_object()
                {
                    let mut warnings = Vec::new();
                    let unknown = check_unknown_fields(settings);
                    if !unknown.is_empty() {
                        let msg = format!("unknown config field(s): {}", unknown.join(", "));
                        if strict {
                            return Err(FreedasError::Config(format!(
                                "{}: {msg}",
                                org_cache.display()
                            )));
                        }
                        eprintln!("warning: {}: {msg}", org_cache.display());
                        tracing::warn!(path = %org_cache.display(), "{msg}");
                        warnings.push(msg);
                    }
                    tracing::info!(path = %org_cache.display(), "loaded org settings cache layer");
                    let mut layer = settings.clone();
                    if let Some(o) = layer.as_object_mut() {
                        o.remove("trust_project_code");
                    }
                    deep_merge(&mut merged, layer);
                    layers.push(ConfigLayerInfo {
                        layer: "org".into(),
                        source: org_cache.display().to_string(),
                        status: "loaded".into(),
                        warnings,
                    });
                }
            }
        }
        if !opts.disable_project {
            let trusted =
                project_trust_enabled(&merged) || is_project_trusted(paths, &paths.project_root);
            for cand in project_candidates(paths, ancestors_enabled()) {
                let existed = cand.exists();
                let warnings = load_into(&cand, &mut merged, Layer::Project, trusted, strict)?;
                if existed {
                    layers.push(ConfigLayerInfo {
                        layer: "project".into(),
                        source: cand.display().to_string(),
                        status: if trusted {
                            "loaded (trusted)"
                        } else {
                            "loaded (sanitized)"
                        }
                        .into(),
                        warnings,
                    });
                }
            }
        } else {
            layers.push(ConfigLayerInfo {
                layer: "project".into(),
                source: paths.project_root.display().to_string(),
                status: "disabled".into(),
                warnings: Vec::new(),
            });
        }
    }

    // Named profile selection: CLI `--profile` > `FREEDAS_PROFILE` > config `profile`.
    let explicit_profile = opts.profile.clone().or_else(|| {
        std::env::var("FREEDAS_PROFILE")
            .ok()
            .filter(|s| !s.trim().is_empty())
    });
    let selected_profile = explicit_profile.clone().or_else(|| {
        merged
            .get("profile")
            .and_then(|v| v.as_str())
            .map(str::to_string)
            .filter(|s| !s.trim().is_empty())
    });
    if let Some(profile_name) = selected_profile {
        let profile_val = merged
            .get("profiles")
            .and_then(|p| p.get(&profile_name))
            .cloned();
        match profile_val {
            Some(mut p_obj) if p_obj.is_object() => {
                // Prevent a profile from recursively selecting another profile.
                if let Some(o) = p_obj.as_object_mut() {
                    o.remove("profiles");
                    o.remove("profile");
                }
                normalize_permission_rules(&mut p_obj);
                deep_merge(&mut merged, p_obj);
                merged["profile"] = serde_json::json!(profile_name);
                layers.push(ConfigLayerInfo {
                    layer: "profile".into(),
                    source: profile_name,
                    status: "loaded".into(),
                    warnings: Vec::new(),
                });
            }
            Some(_) => {
                return Err(FreedasError::Config(format!(
                    "profile `{profile_name}` must be a JSON object"
                )));
            }
            None => {
                if explicit_profile.is_some() {
                    return Err(FreedasError::Config(format!(
                        "unknown config profile `{profile_name}`"
                    )));
                }
            }
        }
    }

    if let Ok(m) = std::env::var("FREEDAS_MODEL") {
        let m = normalize_and_check_model(Some(Path::new("FREEDAS_MODEL")), "model", &m)?;
        tracing::info!("FREEDAS_MODEL overrides configured model: {m}");
        merged["model"] = serde_json::json!(m);
        layers.push(ConfigLayerInfo {
            layer: "env".into(),
            source: "FREEDAS_MODEL".into(),
            status: "applied".into(),
            warnings: Vec::new(),
        });
    }

    if !opts.overrides.is_empty() {
        let mut override_tree = serde_json::json!({});
        for expr in &opts.overrides {
            apply_override(&mut merged, expr)?;
            apply_override(&mut override_tree, expr)?;
            let mut single_tree = serde_json::json!({});
            apply_override(&mut single_tree, expr)?;
            let mut warnings = Vec::new();
            let unknown_single = check_unknown_fields(&single_tree);
            if !unknown_single.is_empty() {
                let msg = format!("unknown config field(s): {}", unknown_single.join(", "));
                if !strict {
                    eprintln!("warning: cli override `{expr}`: {msg}");
                    tracing::warn!(override_expr = %expr, "{msg}");
                }
                warnings.push(msg);
            }
            layers.push(ConfigLayerInfo {
                layer: "override".into(),
                source: expr.clone(),
                status: "applied".into(),
                warnings,
            });
        }
        if strict {
            let unknown = check_unknown_fields(&override_tree);
            if !unknown.is_empty() {
                return Err(FreedasError::Config(format!(
                    "cli override: unknown config field(s): {}",
                    unknown.join(", ")
                )));
            }
        }
    }

    let user_permission = merged.get("permission").is_some();
    let mut config: Config =
        serde_json::from_value(merged).map_err(|e| FreedasError::Config(format!("{e}")))?;
    validate_and_normalize(&mut config)?;
    if user_permission {
        // A user `permission` block is parsed on its own, so re-attach the
        // built-in defaults ahead of it; last match wins.
        let mut rules = PermissionConfig::default().rules;
        rules.append(&mut config.permission.rules);
        config.permission.rules = rules;
    }
    // Cap the gate fix loop: attempts x GATE_TIMEOUT is unbounded otherwise.
    config.standards.max_attempts = config.standards.max_attempts.min(10);
    // The env opt-in mirrors the global-config flag; project layers can never
    // set the field, so folding it in here cannot be widened by a repo.
    if std::env::var("FREEDAS_TRUST_PROJECT_CODE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
        || (!opts.disable_project && is_project_trusted(paths, &paths.project_root))
    {
        config.trust_project_code = true;
    }
    if config.permission_mode == PermissionMode::Bypass {
        tracing::warn!(
            "permission_mode=bypass: every tool call auto-approves; \
             prefer \"auto\" or \"ask\" unless this run is fully trusted"
        );
    }
    Ok((config, layers))
}

/// Validate and normalize semantic fields on a deserialized [`Config`].
pub fn validate_and_normalize(config: &mut Config) -> Result<(), FreedasError> {
    validate_router_budget(config.router.budget_usd)?;
    for (key, value) in [
        ("model", &mut config.model),
        ("small_model", &mut config.small_model),
    ] {
        if let Some(m) = value.as_deref() {
            *value = Some(normalize_and_check_model(None, key, m)?);
        }
    }
    config.sandbox.network = normalize_sandbox_network(&config.sandbox.network)?;
    config.sandbox.policy = normalize_sandbox_policy(&config.sandbox.policy)?;
    config.tui.notification_method =
        normalize_notification_method(&config.tui.notification_method)?;
    if config.model_context_window == Some(0) {
        return Err(FreedasError::Config(
            "model_context_window: expected a positive integer".into(),
        ));
    }
    for (name, prov) in &mut config.providers {
        prov.wire_api = normalize_wire_api(name, &prov.wire_api)?;
        if prov.model_context_window == Some(0) {
            return Err(FreedasError::Config(format!(
                "providers.{name}.model_context_window: expected a positive integer"
            )));
        }
    }
    Ok(())
}

fn lookup_ascii_ci<'a, T: Copy>(value: &str, table: &[(&'a [&'a str], T)]) -> Option<T> {
    let trimmed = value.trim();
    table
        .iter()
        .find(|(aliases, _)| aliases.iter().any(|a| trimmed.eq_ignore_ascii_case(a)))
        .map(|(_, val)| *val)
}

/// Validate and normalize `tui.notification_method`.
pub fn normalize_notification_method(method: &str) -> Result<String, FreedasError> {
    const TABLE: &[(&[&str], &str)] = &[
        (&["auto"], "auto"),
        (&["osc9"], "osc9"),
        (&["bel"], "bel"),
        (&["off"], "off"),
    ];
    lookup_ascii_ci(method, TABLE)
        .map(str::to_string)
        .ok_or_else(|| {
            FreedasError::Config(format!(
                "tui.notification_method: `{}` is not valid; use \"auto\", \"osc9\", \"bel\", or \"off\"",
                method.trim()
            ))
        })
}

/// Only the exact value `allow` opens the sandbox network; every other value
/// is rejected so a typo cannot silently widen the sandbox.
pub fn normalize_sandbox_network(network: &str) -> Result<String, FreedasError> {
    const TABLE: &[(&[&str], &str)] = &[(&["allow"], "allow"), (&["deny"], "deny")];
    lookup_ascii_ci(network, TABLE)
        .map(str::to_string)
        .ok_or_else(|| {
            FreedasError::Config(format!(
                "sandbox.network: `{}` is not valid; use \"allow\" or \"deny\"",
                network.trim()
            ))
        })
}

/// Fail-closed validation of `sandbox.policy`.
pub fn normalize_sandbox_policy(policy: &str) -> Result<String, FreedasError> {
    const TABLE: &[(&[&str], &str)] = &[
        (&["read-only", "readonly"], "read-only"),
        (&["workspace-write", "workspace"], "workspace-write"),
        (&["full-access", "danger-full-access"], "full-access"),
    ];
    lookup_ascii_ci(policy, TABLE)
        .map(str::to_string)
        .ok_or_else(|| {
            FreedasError::Config(format!(
                "sandbox.policy: `{}` is not valid; use \"read-only\", \"workspace-write\", or \"full-access\"",
                policy.trim()
            ))
        })
}

/// Validate and normalize `providers.<name>.wire_api`.
pub fn normalize_wire_api(provider: &str, wire: &str) -> Result<String, FreedasError> {
    const TABLE: &[(&[&str], &str)] = &[
        (&["", "chat", "chat-completions"], "chat"),
        (&["responses"], "responses"),
        (&["anthropic", "anthropic-messages"], "anthropic"),
        (&["gemini"], "gemini"),
    ];
    lookup_ascii_ci(wire, TABLE)
        .map(str::to_string)
        .ok_or_else(|| {
            FreedasError::Config(format!(
                "providers.{provider}.wire_api: `{}` is not valid; use \"chat\", \"responses\", \"anthropic\", or \"gemini\"",
                wire.trim()
            ))
        })
}

fn validate(model: &str) -> Result<(), FreedasError> {
    if model == "freedas/auto" || model == "freedas/auto-cheap" {
        return Ok(());
    }
    if model.matches('/').count() == 1
        && let Some((provider, name)) = model.split_once('/')
        && !provider.is_empty()
        && !name.is_empty()
    {
        return Ok(());
    }
    Err(FreedasError::Config(format!(
        "invalid model `{model}`: expected provider/model or freedas/auto"
    )))
}

pub fn check_model(model: &str) -> Result<(), FreedasError> {
    validate(model)
}

/// Map a retired model id onto its replacement. Other ids pass through.
///
/// Meta retires `muse-spark-1.3-contributor` on 2026-12-16; saved configs and
/// session pins that still name it resolve to standard `muse-spark-1.3`.
pub fn canonical_model_id(id: &str) -> &str {
    match id {
        "muse-spark-1.3-contributor" => "muse-spark-1.3",
        other => other,
    }
}

/// Rewrite a bare id or `provider/id` that still uses a retired model id.
pub fn canonicalize_model_ref(model: &str) -> std::borrow::Cow<'_, str> {
    let trimmed = model.trim();
    if let Some((provider, id)) = trimmed.split_once('/') {
        let canonical = canonical_model_id(id);
        if canonical != id && !provider.is_empty() {
            return std::borrow::Cow::Owned(format!("{provider}/{canonical}"));
        }
    } else {
        let canonical = canonical_model_id(trimmed);
        if canonical != trimmed {
            return std::borrow::Cow::Owned(canonical.to_string());
        }
    }
    std::borrow::Cow::Borrowed(trimmed)
}

/// Expand shorthand auto-routing model aliases (`auto`, `default`, `auto-cheap`)
/// into canonical `freedas/auto*` identifiers while trimming whitespace.
/// Retired model ids are rewritten onto their replacements.
pub fn normalize_model_alias(model: &str) -> std::borrow::Cow<'_, str> {
    let trimmed = model.trim();
    if trimmed.eq_ignore_ascii_case("auto") || trimmed.eq_ignore_ascii_case("default") {
        std::borrow::Cow::Borrowed("freedas/auto")
    } else if trimmed.eq_ignore_ascii_case("auto-cheap") {
        std::borrow::Cow::Borrowed("freedas/auto-cheap")
    } else {
        canonicalize_model_ref(trimmed)
    }
}

/// The global config file that was actually loaded: `.jsonc` overlays `.json`,
/// so write to whichever one exists, defaulting to `freedas.json`.
pub fn loaded_global_config(paths: &crate::paths::Paths) -> PathBuf {
    let jsonc = paths.config_dir.join("freedas.jsonc");
    if jsonc.exists() {
        jsonc
    } else {
        paths.global_config()
    }
}

fn line_ending(text: &str) -> &'static str {
    if text.contains("\r\n") { "\r\n" } else { "\n" }
}

fn line_indent_at(text: &str, byte_idx: usize) -> &str {
    let line_start = text[..byte_idx].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let bytes = text.as_bytes();
    let mut end = line_start;
    while end < byte_idx && matches!(bytes[end], b' ' | b'\t') {
        end += 1;
    }
    &text[line_start..end]
}

fn format_value_indented(
    value: &serde_json::Value,
    indent: &str,
    eol: &str,
) -> Result<String, FreedasError> {
    let pretty =
        serde_json::to_string_pretty(value).map_err(|e| FreedasError::Config(e.to_string()))?;
    let mut out = String::with_capacity(pretty.len() + indent.len() * 4);
    for (idx, line) in pretty.lines().enumerate() {
        if idx > 0 {
            out.push_str(eol);
            out.push_str(indent);
        }
        out.push_str(line);
    }
    Ok(out)
}

fn build_nested_value(segments: &[&str], value: &serde_json::Value) -> serde_json::Value {
    let mut current = value.clone();
    for seg in segments.iter().rev() {
        let mut map = serde_json::Map::new();
        map.insert((*seg).to_string(), current);
        current = serde_json::Value::Object(map);
    }
    current
}

fn patch_object_at(
    source: &str,
    obj: &jsonc_parser::ast::Object<'_>,
    tokens: &[jsonc_parser::tokens::TokenAndRange<'_>],
    segments: &[&str],
    value: &serde_json::Value,
    eol: &str,
) -> Result<String, FreedasError> {
    use jsonc_parser::common::Ranged;
    use jsonc_parser::tokens::Token;

    let key = segments[0];
    if let Some(prop) = obj.get(key) {
        if segments.len() == 1 {
            let val_range = prop.value.range();
            let prop_indent = line_indent_at(source, prop.range().start);
            let replacement = format_value_indented(value, prop_indent, eol)?;
            let mut out = String::with_capacity(source.len() + replacement.len());
            out.push_str(&source[..val_range.start]);
            out.push_str(&replacement);
            out.push_str(&source[val_range.end..]);
            return Ok(out);
        }
        if let jsonc_parser::ast::Value::Object(child_obj) = &prop.value {
            return patch_object_at(source, child_obj, tokens, &segments[1..], value, eol);
        }
        let val_range = prop.value.range();
        let prop_indent = line_indent_at(source, prop.range().start);
        let nested = build_nested_value(&segments[1..], value);
        let replacement = format_value_indented(&nested, prop_indent, eol)?;
        let mut out = String::with_capacity(source.len() + replacement.len());
        out.push_str(&source[..val_range.start]);
        out.push_str(&replacement);
        out.push_str(&source[val_range.end..]);
        return Ok(out);
    }

    let val_to_insert = if segments.len() == 1 {
        value.clone()
    } else {
        build_nested_value(&segments[1..], value)
    };
    let key_json = serde_json::to_string(key).map_err(|e| FreedasError::Config(e.to_string()))?;
    let obj_range = obj.range();
    let close_brace = obj_range.end.saturating_sub(1);
    let inner = &source[obj_range.start + 1..close_brace];
    let obj_indent = line_indent_at(source, obj_range.start);

    if obj.properties.is_empty() {
        let child_indent = format!("{obj_indent}  ");
        let val_str = format_value_indented(&val_to_insert, &child_indent, eol)?;
        if !inner.contains('\n') {
            if inner.trim().is_empty() {
                let replacement =
                    format!("{{{eol}{child_indent}{key_json}: {val_str}{eol}{obj_indent}}}");
                let mut out = String::with_capacity(source.len() + replacement.len());
                out.push_str(&source[..obj_range.start]);
                out.push_str(&replacement);
                out.push_str(&source[obj_range.end..]);
                return Ok(out);
            }
            let addition = format!("{eol}{child_indent}{key_json}: {val_str}{eol}{obj_indent}");
            let mut out = String::with_capacity(source.len() + addition.len());
            out.push_str(&source[..close_brace]);
            out.push_str(&addition);
            out.push_str(&source[close_brace..]);
            return Ok(out);
        }
        let insert_pos = scan_back_horizontal_ws(source, close_brace);
        let addition = format!("{child_indent}{key_json}: {val_str}{eol}");
        let mut out = String::with_capacity(source.len() + addition.len());
        out.push_str(&source[..insert_pos]);
        out.push_str(&addition);
        out.push_str(&source[insert_pos..]);
        return Ok(out);
    }

    let last = obj.properties.last().expect("non-empty properties");
    let last_val_end = last.value.range().end;
    let trailing_comma = tokens.iter().find(|t| {
        matches!(t.token, Token::Comma)
            && t.range.start >= last_val_end
            && t.range.end <= close_brace
    });

    if !inner.contains('\n') {
        let compact = serde_json::to_string(&val_to_insert)
            .map_err(|e| FreedasError::Config(e.to_string()))?;
        return if let Some(comma) = trailing_comma {
            let addition = format!(" {key_json}: {compact},");
            let mut out = String::with_capacity(source.len() + addition.len());
            out.push_str(&source[..comma.range.end]);
            out.push_str(&addition);
            out.push_str(&source[comma.range.end..]);
            Ok(out)
        } else {
            let addition = format!(", {key_json}: {compact}");
            let mut out = String::with_capacity(source.len() + addition.len());
            out.push_str(&source[..last_val_end]);
            out.push_str(&addition);
            out.push_str(&source[last_val_end..]);
            Ok(out)
        };
    }

    let child_indent = line_indent_at(source, last.range().start);
    let val_str = format_value_indented(&val_to_insert, child_indent, eol)?;
    let insert_pos = scan_back_horizontal_ws(source, close_brace);
    let has_newline_after_last = source[last_val_end..insert_pos].contains('\n');
    if has_newline_after_last {
        if trailing_comma.is_some() {
            let addition = format!("{child_indent}{key_json}: {val_str},{eol}");
            let mut out = String::with_capacity(source.len() + addition.len());
            out.push_str(&source[..insert_pos]);
            out.push_str(&addition);
            out.push_str(&source[insert_pos..]);
            Ok(out)
        } else {
            let addition = format!("{child_indent}{key_json}: {val_str}{eol}");
            let mut out = String::with_capacity(source.len() + addition.len() + 1);
            out.push_str(&source[..last_val_end]);
            out.push(',');
            out.push_str(&source[last_val_end..insert_pos]);
            out.push_str(&addition);
            out.push_str(&source[insert_pos..]);
            Ok(out)
        }
    } else if let Some(comma) = trailing_comma {
        let addition = format!("{eol}{child_indent}{key_json}: {val_str},{eol}{obj_indent}");
        let mut out = String::with_capacity(source.len() + addition.len());
        out.push_str(&source[..comma.range.end]);
        out.push_str(&addition);
        out.push_str(&source[close_brace..]);
        Ok(out)
    } else {
        let addition = format!(",{eol}{child_indent}{key_json}: {val_str}{eol}{obj_indent}");
        let mut out = String::with_capacity(source.len() + addition.len());
        out.push_str(&source[..last_val_end]);
        out.push_str(&addition);
        out.push_str(&source[close_brace..]);
        Ok(out)
    }
}

fn scan_back_horizontal_ws(text: &str, mut pos: usize) -> usize {
    let bytes = text.as_bytes();
    while pos > 0 && matches!(bytes[pos - 1], b' ' | b'\t') {
        pos -= 1;
    }
    pos
}

fn scan_fwd_horizontal_ws(text: &str, mut pos: usize) -> usize {
    let bytes = text.as_bytes();
    while pos < bytes.len() && matches!(bytes[pos], b' ' | b'\t') {
        pos += 1;
    }
    pos
}

fn eol_len_at(text: &str, pos: usize) -> Option<usize> {
    let rest = text.get(pos..)?;
    if rest.starts_with("\r\n") {
        Some(2)
    } else if rest.starts_with('\n') {
        Some(1)
    } else {
        None
    }
}

fn remove_object_key_at(
    source: &str,
    obj: &jsonc_parser::ast::Object<'_>,
    tokens: &[jsonc_parser::tokens::TokenAndRange<'_>],
    segments: &[&str],
) -> Result<(String, bool), FreedasError> {
    use jsonc_parser::common::Ranged;
    use jsonc_parser::tokens::Token;

    let key = segments[0];
    let Some(idx) = obj.properties.iter().position(|p| p.name.as_str() == key) else {
        return Ok((source.to_string(), false));
    };
    let prop = &obj.properties[idx];

    if segments.len() > 1 {
        return match &prop.value {
            jsonc_parser::ast::Value::Object(child_obj) => {
                remove_object_key_at(source, child_obj, tokens, &segments[1..])
            }
            _ => Ok((source.to_string(), false)),
        };
    }

    let obj_range = obj.range();
    let next_start = obj
        .properties
        .get(idx + 1)
        .map(|p| p.range().start)
        .unwrap_or(obj_range.end);
    let prop_range = prop.range();
    let val_end = prop.value.range().end;
    let comma_after = tokens.iter().find(|t| {
        matches!(t.token, Token::Comma) && t.range.start >= val_end && t.range.end <= next_start
    });
    let comma_before = if comma_after.is_none() && idx > 0 {
        let prev_end = obj.properties[idx - 1].value.range().end;
        tokens.iter().find(|t| {
            matches!(t.token, Token::Comma)
                && t.range.start >= prev_end
                && t.range.end <= prop_range.start
        })
    } else {
        None
    };

    let prop_end = comma_after.map(|c| c.range.end).unwrap_or(prop_range.end);
    let line_ws_start = scan_back_horizontal_ws(source, prop_range.start);
    let own_line_start = line_ws_start == 0 || source.as_bytes()[line_ws_start - 1] == b'\n';
    let after_ws = scan_fwd_horizontal_ws(source, prop_end);
    let own_line_end = eol_len_at(source, after_ws);

    let (del_start, del_end, drop_prev_comma) =
        if own_line_start && let Some(eol_bytes) = own_line_end {
            (line_ws_start, after_ws + eol_bytes, comma_before)
        } else if comma_after.is_some() {
            (prop_range.start, after_ws, None)
        } else if let Some(cb) = comma_before {
            (cb.range.start, prop_end, None)
        } else {
            (prop_range.start, prop_end, None)
        };

    let mut out = String::with_capacity(source.len());
    if let Some(cb) = drop_prev_comma {
        out.push_str(&source[..cb.range.start]);
        out.push_str(&source[cb.range.end..del_start]);
        out.push_str(&source[del_end..]);
    } else {
        out.push_str(&source[..del_start]);
        out.push_str(&source[del_end..]);
    }
    Ok((out, true))
}

/// Remove a key identified by literal path `segments` from a JSONC document
/// while preserving existing comments and formatting.
pub fn remove_jsonc_segments(
    source: &str,
    segments: &[&str],
) -> Result<(String, bool), FreedasError> {
    if segments.is_empty() || segments.iter().any(|s| s.is_empty()) {
        return Err(FreedasError::Config("invalid config path".into()));
    }
    let parse_opts = jsonc_parser::ParseOptions::default();
    let collect_opts = jsonc_parser::CollectOptions {
        tokens: true,
        comments: jsonc_parser::CommentCollectionStrategy::Off,
    };
    let ast = jsonc_parser::parse_to_ast(source, &collect_opts, &parse_opts)
        .map_err(|e| FreedasError::Config(format!("invalid JSONC: {e}")))?;

    let (updated, removed) = match &ast.value {
        None => return Ok((source.to_string(), false)),
        Some(jsonc_parser::ast::Value::Object(root_obj)) => {
            let tokens = ast.tokens.as_deref().unwrap_or(&[]);
            remove_object_key_at(source, root_obj, tokens, segments)?
        }
        Some(_) => {
            return Err(FreedasError::Config(
                "config root must be a JSON object".into(),
            ));
        }
    };
    if !removed {
        return Ok((updated, false));
    }
    jsonc_parser::parse_to_serde_value::<serde_json::Value>(&updated, &parse_opts)
        .map_err(|e| FreedasError::Config(format!("updated JSONC invalid: {e}")))?;
    Ok((updated, true))
}

/// Remove a dotted config path inside a JSONC document while preserving
/// existing comments and formatting.
pub fn remove_jsonc_path(source: &str, dotted_path: &str) -> Result<(String, bool), FreedasError> {
    let segments: Vec<&str> = dotted_path.split('.').collect();
    if segments.is_empty() || segments.iter().any(|s| s.is_empty()) {
        return Err(FreedasError::Config(format!(
            "invalid config path `{dotted_path}`"
        )));
    }
    remove_jsonc_segments(source, &segments)
}

/// Comment-preserving atomic `0600` removal of a path identified by `segments`
/// from `target`. Returns `true` if the key existed and was removed.
pub fn remove_config_segments_from_file(target: &Path, segments: &[&str]) -> std::io::Result<bool> {
    let Some(previous) = read_existing_config_bytes(target)? else {
        return Ok(false);
    };
    let source = decode_config_utf8(target, &previous)?;
    let (updated, removed) = remove_jsonc_segments(source, segments).map_err(|e| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("{}: {e}", target.display()),
        )
    })?;
    if !removed {
        return Ok(false);
    }
    ensure_private_parent(target)?;
    write_atomic(target, updated.as_bytes())?;
    Ok(true)
}

/// Update, insert, or remove (when `value` is `Value::Null`) a literal path
/// `segments` inside a JSONC document while preserving existing comments,
/// formatting, and trailing commas.
pub fn patch_jsonc_segments(
    source: &str,
    segments: &[&str],
    value: &serde_json::Value,
) -> Result<String, FreedasError> {
    if segments.is_empty() || segments.iter().any(|s| s.is_empty()) {
        return Err(FreedasError::Config("invalid config path".into()));
    }
    if value.is_null() {
        let (updated, _) = remove_jsonc_segments(source, segments)?;
        return Ok(updated);
    }
    let eol = line_ending(source);
    let parse_opts = jsonc_parser::ParseOptions::default();
    let collect_opts = jsonc_parser::CollectOptions {
        tokens: true,
        comments: jsonc_parser::CommentCollectionStrategy::Off,
    };
    let ast = jsonc_parser::parse_to_ast(source, &collect_opts, &parse_opts)
        .map_err(|e| FreedasError::Config(format!("invalid JSONC: {e}")))?;

    let updated = match &ast.value {
        None => {
            let root = build_nested_value(segments, value);
            let body = serde_json::to_string_pretty(&root)
                .map_err(|e| FreedasError::Config(e.to_string()))?;
            let body = if eol == "\r\n" {
                body.replace('\n', eol)
            } else {
                body
            };
            if source.trim().is_empty() && source.is_empty() {
                format!("{body}{eol}")
            } else if source.ends_with('\n') {
                format!("{source}{body}{eol}")
            } else {
                format!("{source}{eol}{body}{eol}")
            }
        }
        Some(jsonc_parser::ast::Value::Object(root_obj)) => {
            let tokens = ast.tokens.as_deref().unwrap_or(&[]);
            patch_object_at(source, root_obj, tokens, segments, value, eol)?
        }
        Some(_) => {
            return Err(FreedasError::Config(
                "config root must be a JSON object".into(),
            ));
        }
    };

    jsonc_parser::parse_to_serde_value::<serde_json::Value>(&updated, &parse_opts)
        .map_err(|e| FreedasError::Config(format!("patched JSONC invalid: {e}")))?;
    Ok(updated)
}

/// Update or insert a dotted config path inside a JSONC document while
/// preserving existing comments, formatting, and trailing commas.
pub fn patch_jsonc_path(
    source: &str,
    dotted_path: &str,
    value: &serde_json::Value,
) -> Result<String, FreedasError> {
    let segments: Vec<&str> = dotted_path.split('.').collect();
    if segments.is_empty() || segments.iter().any(|s| s.is_empty()) {
        return Err(FreedasError::Config(format!(
            "invalid config path `{dotted_path}`"
        )));
    }
    patch_jsonc_segments(source, &segments, value)
}

/// Apply a JSON object patch onto a JSONC document while preserving existing
/// comments and formatting. Nested objects merge key-by-key; scalar, array,
/// and null leaves replace, insert, or remove their target keys.
pub fn patch_jsonc_object(source: &str, patch: &serde_json::Value) -> Result<String, FreedasError> {
    let Some(obj) = patch.as_object() else {
        return Err(FreedasError::Config(
            "config patch must be a JSON object".into(),
        ));
    };
    let mut current = source.to_string();
    if obj.is_empty() {
        if !current.trim().is_empty() {
            let v: serde_json::Value =
                jsonc_parser::parse_to_serde_value(&current, &Default::default())
                    .map_err(|e| FreedasError::Config(format!("invalid JSONC: {e}")))?;
            if !v.is_null() && !v.is_object() {
                return Err(FreedasError::Config(
                    "config root must be a JSON object".into(),
                ));
            }
        }
        return Ok(current);
    }

    fn apply_entries<'a>(
        buf: &mut String,
        prefix: &mut Vec<&'a str>,
        map: &'a serde_json::Map<String, serde_json::Value>,
    ) -> Result<(), FreedasError> {
        for (k, v) in map {
            if k.is_empty() {
                return Err(FreedasError::Config(
                    "config patch key cannot be empty".into(),
                ));
            }
            prefix.push(k.as_str());
            if let Some(child_map) = v.as_object()
                && !child_map.is_empty()
            {
                apply_entries(buf, prefix, child_map)?;
            } else {
                *buf = patch_jsonc_segments(buf, prefix, v)?;
            }
            prefix.pop();
        }
        Ok(())
    }

    let mut prefix = Vec::new();
    apply_entries(&mut current, &mut prefix, obj)?;
    Ok(current)
}

const MAX_CONFIG_FILE_BYTES: usize = 4 * 1024 * 1024;

fn read_existing_config_bytes(path: &Path) -> std::io::Result<Option<Vec<u8>>> {
    match crate::read_capped_bytes(path, MAX_CONFIG_FILE_BYTES, true) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn decode_config_utf8<'a>(target: &Path, bytes: &'a [u8]) -> std::io::Result<&'a str> {
    std::str::from_utf8(bytes).map_err(|e| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("{}: invalid UTF-8: {e}", target.display()),
        )
    })
}

fn save_config_with<F>(target: &Path, patch_fn: F) -> std::io::Result<Option<Vec<u8>>>
where
    F: FnOnce(&str) -> Result<String, FreedasError>,
{
    ensure_private_parent(target)?;
    let previous = read_existing_config_bytes(target)?;
    let source = match previous.as_deref() {
        None => "",
        Some(bytes) => decode_config_utf8(target, bytes)?,
    };
    let updated = patch_fn(source).map_err(|e| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("{}: {e}", target.display()),
        )
    })?;
    if previous.is_none() && updated.trim().is_empty() {
        return Ok(None);
    }
    write_atomic(target, updated.as_bytes())?;
    Ok(previous)
}

fn ensure_private_parent(path: &Path) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Ok(meta) = std::fs::metadata(parent)
                && meta.permissions().mode() & 0o077 != 0
            {
                let _ = std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700));
            }
        }
    }
    Ok(())
}

/// Comment-preserving atomic `0600` update of one literal segment path in
/// `target`. Returns the previous file bytes (`None` if the file did not exist).
pub fn save_config_segments_to_file(
    target: &Path,
    segments: &[&str],
    value: &serde_json::Value,
) -> std::io::Result<Option<Vec<u8>>> {
    save_config_with(target, |source| {
        patch_jsonc_segments(source, segments, value)
    })
}

/// Comment-preserving atomic `0600` update of one literal segment path in the
/// active global config file (`freedas.jsonc` if present, otherwise `freedas.json`).
pub fn save_config_segments(
    paths: &crate::paths::Paths,
    segments: &[&str],
    value: &serde_json::Value,
) -> std::io::Result<(PathBuf, Option<Vec<u8>>)> {
    let target = loaded_global_config(paths);
    let prev = save_config_segments_to_file(&target, segments, value)?;
    Ok((target, prev))
}

/// Comment-preserving atomic `0600` update of one dotted key in `target`.
/// Returns the previous file bytes (`None` if the file did not exist).
pub fn save_config_key_to_file(
    target: &Path,
    dotted_path: &str,
    value: &serde_json::Value,
) -> std::io::Result<Option<Vec<u8>>> {
    let segments: Vec<&str> = dotted_path.split('.').collect();
    if segments.is_empty() || segments.iter().any(|s| s.is_empty()) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("{}: invalid config path `{dotted_path}`", target.display()),
        ));
    }
    save_config_segments_to_file(target, &segments, value)
}

/// Comment-preserving atomic `0600` update of one dotted key in the active
/// global config file (`freedas.jsonc` if present, otherwise `freedas.json`).
pub fn save_config_key(
    paths: &crate::paths::Paths,
    dotted_path: &str,
    value: &serde_json::Value,
) -> std::io::Result<(PathBuf, Option<Vec<u8>>)> {
    let target = loaded_global_config(paths);
    let prev = save_config_key_to_file(&target, dotted_path, value)?;
    Ok((target, prev))
}

/// Comment-preserving atomic `0600` merge-patch of a JSON object into `target`.
/// Returns the previous file bytes (`None` if the file did not exist).
pub fn save_config_patch_to_file(
    target: &Path,
    patch: &serde_json::Value,
) -> std::io::Result<Option<Vec<u8>>> {
    save_config_with(target, |source| patch_jsonc_object(source, patch))
}

/// Comment-preserving atomic `0600` merge-patch of a JSON object into the
/// active global config file (`freedas.jsonc` if present, else `freedas.json`).
pub fn save_config_patch(
    paths: &crate::paths::Paths,
    patch: &serde_json::Value,
) -> std::io::Result<(PathBuf, Option<Vec<u8>>)> {
    let target = loaded_global_config(paths);
    let prev = save_config_patch_to_file(&target, patch)?;
    Ok((target, prev))
}

fn canonical_project_key(project_dir: &Path) -> String {
    project_dir
        .canonicalize()
        .unwrap_or_else(|_| project_dir.to_path_buf())
        .to_string_lossy()
        .into_owned()
}

fn parse_trust_entry(v: &serde_json::Value) -> Option<bool> {
    match v {
        serde_json::Value::Bool(b) => Some(*b),
        serde_json::Value::String(s) => {
            let trimmed = s.trim();
            if trimmed.eq_ignore_ascii_case("trusted") || trimmed.eq_ignore_ascii_case("true") {
                Some(true)
            } else if trimmed.eq_ignore_ascii_case("untrusted")
                || trimmed.eq_ignore_ascii_case("false")
            {
                Some(false)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn load_trusted_projects_map(
    file: &Path,
) -> std::io::Result<std::collections::BTreeMap<String, serde_json::Value>> {
    match std::fs::symlink_metadata(file) {
        Ok(_) => {
            if !org_cache_ok(file) {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    format!(
                        "{} is not a private regular file (expected 0600 regular file)",
                        file.display()
                    ),
                ));
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(std::collections::BTreeMap::new());
        }
        Err(e) => return Err(e),
    }
    let text = crate::read_capped_utf8(file, MAX_CONFIG_FILE_BYTES, true)?;
    if text.trim().is_empty() {
        return Ok(std::collections::BTreeMap::new());
    }
    serde_json::from_str(&text).map_err(|e| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("{}: {e}", file.display()),
        )
    })
}

/// Whether `project_dir` has been explicitly trusted by the user in the
/// per-project trust store (`<data_dir>/trusted_projects.json`).
pub fn is_project_trusted(paths: &Paths, project_dir: &Path) -> bool {
    let file = paths.trusted_projects_file();
    let Ok(map) = load_trusted_projects_map(&file) else {
        return false;
    };
    let key = canonical_project_key(project_dir);
    map.get(&key).and_then(parse_trust_entry).unwrap_or(false)
}

/// Whether the user has recorded an explicit trust decision (trusted OR
/// untrusted) for `project_dir` in `<data_dir>/trusted_projects.json`.
pub fn is_project_trust_decided(paths: &Paths, project_dir: &Path) -> bool {
    let file = paths.trusted_projects_file();
    let Ok(map) = load_trusted_projects_map(&file) else {
        return false;
    };
    let key = canonical_project_key(project_dir);
    map.get(&key).and_then(parse_trust_entry).is_some()
}

/// Persist an explicit trust decision (`"trusted"` or `"untrusted"`) for
/// `project_dir` into `<data_dir>/trusted_projects.json` atomically (`0600`).
pub fn set_project_trusted(
    paths: &Paths,
    project_dir: &Path,
    trusted: bool,
) -> std::io::Result<()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let file = paths.trusted_projects_file();
    ensure_private_parent(&file)?;
    let mut map = load_trusted_projects_map(&file)?;
    let key = canonical_project_key(project_dir);
    map.insert(
        key,
        serde_json::Value::String(if trusted { "trusted" } else { "untrusted" }.into()),
    );
    let body = serde_json::to_vec_pretty(&map)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;
    write_atomic(&file, &body)
}

/// Remove a stored trust decision for `project_dir`, returning whether an
/// entry existed.
pub fn remove_project_trust(paths: &Paths, project_dir: &Path) -> std::io::Result<bool> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let file = paths.trusted_projects_file();
    if !file.exists() {
        return Ok(false);
    }
    let mut map = load_trusted_projects_map(&file)?;
    let key = canonical_project_key(project_dir);
    let removed = map.remove(&key).is_some();
    if removed {
        let body = serde_json::to_vec_pretty(&map)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;
        write_atomic(&file, &body)?;
    }
    Ok(removed)
}

/// Append an "always allow" rule for an action/resource to the global config;
/// used when a permission prompt is answered `Always`. Glob resources on
/// read-class actions degrade to allow-once everywhere: a single choke point
/// so the TUI, server, and tool remember paths cannot persist an over-broad
/// `*.env`-style allow (matches `persistable_remember` in freedas-tools).
pub fn remember_rule(
    paths: &crate::paths::Paths,
    action: &str,
    resource: &str,
) -> std::io::Result<()> {
    if matches!(action, "read" | "skill" | "task" | "question")
        && (resource.contains('*') || resource.contains('?'))
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "glob remember is allow-once only",
        ));
    }
    let path = loaded_global_config(paths);
    ensure_private_parent(&path)?;
    // Read as JSONC so comment-bearing config files still parse. A parse error
    // is propagated rather than replaced, so a corrupt file is never lost.
    let source = if path.exists() {
        std::fs::read_to_string(&path)?
    } else {
        String::new()
    };
    let root = parse_jsonc_object_or_empty(&source).map_err(|e| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("{}: {e}", path.display()),
        )
    })?;
    if !root["permission"].is_object() && !root["permission"].is_null() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("{}: `permission` must be an object", path.display()),
        ));
    }
    let mut rules = root["permission"]["rules"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    rules.push(serde_json::json!({
        "action": action,
        "resource": resource,
        "effect": "allow",
    }));
    let updated = patch_jsonc_path(
        &source,
        "permission.rules",
        &serde_json::Value::Array(rules),
    )
    .map_err(|e| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("{}: {e}", path.display()),
        )
    })?;
    write_atomic(&path, updated.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    static TEST_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn temp_paths(root: &Path) -> Paths {
        Paths {
            home: root.join("home"),
            config_dir: root.join("config"),
            data_dir: root.join("data"),
            state_dir: root.join("state"),
            cache_dir: root.join("cache"),
            bin_dir: root.join("bin"),
            project_root: root.join("repo").join("sub"),
        }
    }

    #[test]
    fn model_validation() {
        assert!(check_model("freedas/auto").is_ok());
        assert!(check_model("anthropic/claude-sonnet-5-5").is_ok());
        assert!(check_model("no-slash").is_err());
        assert_eq!(normalize_model_alias("auto").as_ref(), "freedas/auto");
        assert_eq!(normalize_model_alias(" Default ").as_ref(), "freedas/auto");
        assert_eq!(
            normalize_model_alias("auto-cheap").as_ref(),
            "freedas/auto-cheap"
        );
        assert_eq!(normalize_model_alias(" openai/o3 ").as_ref(), "openai/o3");
        assert_eq!(
            normalize_model_alias("meta/muse-spark-1.3-contributor").as_ref(),
            "meta/muse-spark-1.3"
        );
        assert_eq!(
            normalize_model_alias(" muse-spark-1.3-contributor ").as_ref(),
            "muse-spark-1.3"
        );
        assert_eq!(
            canonicalize_model_ref("opencode-go/muse-spark-1.3-contributor").as_ref(),
            "opencode-go/muse-spark-1.3"
        );
        assert_eq!(
            normalize_model_alias("meta/muse-spark-1.3").as_ref(),
            "meta/muse-spark-1.3"
        );
    }

    #[test]
    fn disabled_providers_filter() {
        let config = Config {
            disabled_providers: vec!["openai".into()],
            ..Default::default()
        };
        assert!(!config.provider_enabled("openai"));
        assert!(config.provider_enabled("anthropic"));
    }

    #[test]
    fn default_permission_rules_cover_secrets() {
        let rules = PermissionConfig::default().rules;
        for (action, resource) in [
            ("read", "*.pem"),
            ("read", "*.key"),
            ("read", "*id_rsa"),
            ("read", "*credentials.json"),
            ("read", "*.aws/credentials"),
        ] {
            assert!(
                rules
                    .iter()
                    .any(|r| r.action == action && r.resource == resource && r.effect == "ask"),
                "missing ask rule for {action} {resource}"
            );
        }
    }

    #[test]
    fn project_candidates_put_direct_files_before_dot_dirs() {
        let dir = tempfile::tempdir().unwrap();
        let paths = temp_paths(dir.path());
        // Default discovery stops at the project root: ancestors cannot plant
        // config. The legacy walk is available only via explicit opt-in.
        let capped = project_candidates(&paths, false);
        assert!(capped.iter().all(|x| x.starts_with(&paths.project_root)));
        let c = project_candidates(&paths, true);
        let repo = dir.path().join("repo");
        let at = |p: PathBuf| c.iter().position(|x| *x == p).unwrap();
        let direct_far = at(repo.join("freedas.json"));
        let direct_near = at(paths.project_root.join("freedas.json"));
        let dot_near = at(paths.project_root.join(".freedas").join("freedas.json"));
        assert!(direct_far < direct_near);
        assert!(direct_near < dot_near);
        let first_dot = c
            .iter()
            .position(|x| x.components().any(|k| k.as_os_str() == ".freedas"))
            .unwrap();
        assert!(direct_near < first_dot);
        assert!(
            c[..first_dot]
                .iter()
                .all(|x| { !x.components().any(|k| k.as_os_str() == ".freedas") })
        );
    }

    /// One test covers every `load` behaviour so `FREEDAS_CONFIG`, which is
    /// process-global, cannot race with another test in this binary.
    #[test]
    fn load_reads_cwd_config_and_honours_explicit_file() {
        let _guard = TEST_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tempfile::tempdir().unwrap();
        let paths = temp_paths(dir.path());
        let repo = dir.path().join("repo");
        std::fs::create_dir_all(&paths.project_root).unwrap();
        std::fs::create_dir_all(&paths.cache_dir).unwrap();

        std::fs::write(repo.join("freedas.json"), r#"{"model":"openai/gpt"}"#).unwrap();
        std::fs::write(
            paths.project_root.join("freedas.json"),
            r#"{"model":"anthropic/near"}"#,
        )
        .unwrap();
        let config = load(&paths, false).unwrap();
        assert_eq!(config.model.as_deref(), Some("anthropic/near"));

        // disable_project skips the whole project layer.
        let config = load(&paths, true).unwrap();
        assert_ne!(config.model.as_deref(), Some("anthropic/near"));

        std::fs::write(
            paths.project_root.join("freedas.json"),
            r#"{"model":"local"}"#,
        )
        .unwrap();
        let err = load(&paths, false).unwrap_err().to_string();
        assert!(
            err.contains("freedas.json") && err.contains("`model`"),
            "{err}"
        );

        // A user permission block keeps the built-in defaults in front of it.
        std::fs::write(repo.join("freedas.json"), "{}").unwrap();
        std::fs::write(
            paths.project_root.join("freedas.json"),
            r#"{"permission":{"edit":"allow","bash":{"git push":"ask","*":"allow"}}}"#,
        )
        .unwrap();
        let rules = load(&paths, false).unwrap().permission.rules;
        assert_eq!(rules[0].action, "*");
        assert!(
            rules
                .iter()
                .any(|r| r.action == "read" && r.resource == "*.env")
        );
        let user = rules.iter().position(|r| r.action == "edit").unwrap();
        assert!(user > 0);

        // FREEDAS_CONFIG is one file that replaces every other layer.
        let one = dir.path().join("one.json");
        std::fs::write(&one, r#"{"model":"google/gem"}"#).unwrap();
        unsafe { std::env::set_var("FREEDAS_CONFIG", &one) };
        let config = load(&paths, false);
        unsafe { std::env::remove_var("FREEDAS_CONFIG") };
        assert_eq!(config.unwrap().model.as_deref(), Some("google/gem"));
        assert_eq!(paths.global_config(), paths.config_dir.join("freedas.json"));
    }

    #[test]
    fn substitution() {
        unsafe {
            std::env::set_var("FREEDAS_TEST_VAR", "hi");
        }
        let base = Path::new(".");
        assert_eq!(
            substitute("a {env:FREEDAS_TEST_VAR} b", base).unwrap(),
            "a hi b"
        );
        unsafe {
            std::env::remove_var("FREEDAS_TEST_VAR");
        }
    }

    #[test]
    fn permission_rules_keep_file_order() {
        let pc: PermissionConfig =
            serde_json::from_str(r#"{"bash":{"git push":"ask","*":"allow"},"edit":"allow"}"#)
                .unwrap();
        let got: Vec<(&str, &str, &str)> = pc
            .rules
            .iter()
            .map(|r| (r.action.as_str(), r.resource.as_str(), r.effect.as_str()))
            .collect();
        assert_eq!(
            got,
            vec![
                ("bash", "git push", "ask"),
                ("bash", "*", "allow"),
                ("edit", "*", "allow"),
            ]
        );

        // The real load path parses JSONC first; order must survive that too.
        let v = parse_jsonc_object(
            r#"{"permission":{"bash":{"git push":"ask","*":"allow"}}}"#,
            Path::new("freedas.jsonc"),
        )
        .unwrap();
        let pc: PermissionConfig = serde_json::from_value(v["permission"].clone()).unwrap();
        assert_eq!(pc.rules[0].resource, "git push");
        assert_eq!(pc.rules[1].resource, "*");
    }

    #[test]
    fn unknown_effects_are_rejected() {
        assert!(serde_json::from_str::<PermissionConfig>(r#"{"edit":"block"}"#).is_err());
        assert!(serde_json::from_str::<PermissionConfig>(r#"{"bash":{"git push":true}}"#).is_err());
        assert!(
            serde_json::from_str::<PermissionConfig>(
                r#"{"rules":[{"action":"edit","resource":"*","effect":"nope"}]}"#
            )
            .is_err()
        );
    }

    #[test]
    fn sandbox_network_is_validated_and_fail_closed() {
        assert_eq!(normalize_sandbox_network(" Allow ").unwrap(), "allow");
        assert_eq!(normalize_sandbox_network("deny").unwrap(), "deny");
        assert!(normalize_sandbox_network("none").is_err());
        assert!(normalize_sandbox_network("").is_err());
    }

    #[test]
    fn file_substitution_stays_inside_config_dir() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path();
        std::fs::create_dir_all(base.join("sub")).unwrap();
        std::fs::write(base.join("sub").join("ok.txt"), " hello ").unwrap();
        assert_eq!(
            substitute("a {file:sub/ok.txt} b", base).unwrap(),
            "a hello b"
        );
        assert!(substitute("{file:/etc/passwd}", base).is_err());
        assert!(substitute("{file:../secret.txt}", base).is_err());
    }

    #[test]
    fn remember_rule_targets_loaded_jsonc_and_preserves_corrupt_files() {
        let dir = tempfile::tempdir().unwrap();
        let paths = temp_paths(dir.path());
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        let jsonc = paths.config_dir.join("freedas.jsonc");
        std::fs::write(&jsonc, "// keep me\n{\"permission\":{\"edit\":\"ask\"}}\n").unwrap();
        // A glob read allow is allow-once only now; exact resources persist.
        assert!(remember_rule(&paths, "read", "*.env").is_err());
        remember_rule(&paths, "read", "src/main.rs").unwrap();
        assert!(
            !paths.global_config().exists(),
            "must not create freedas.json"
        );
        let text = std::fs::read_to_string(&jsonc).unwrap();
        let v: serde_json::Value =
            jsonc_parser::parse_to_serde_value(&text, &Default::default()).unwrap();
        let rules = v["permission"]["rules"].as_array().unwrap();
        assert!(
            rules
                .iter()
                .any(|r| r["action"] == "read" && r["effect"] == "allow")
        );

        let dir = tempfile::tempdir().unwrap();
        let paths = temp_paths(dir.path());
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        std::fs::write(paths.global_config(), "{ broken").unwrap();
        assert!(remember_rule(&paths, "read", "*.env").is_err());
        assert_eq!(
            std::fs::read_to_string(paths.global_config()).unwrap(),
            "{ broken"
        );
    }

    #[test]
    fn permission_mode_defaults_to_auto() {
        // Fail-safe default: a missing config must not auto-approve every
        // tool call; bypass is an explicit opt-in.
        assert_eq!(Config::default().permission_mode, PermissionMode::Auto);
        assert_eq!(PermissionMode::default(), PermissionMode::Auto);
        assert!(Config::default().variant.is_none());
    }

    #[test]
    fn permission_mode_parses_from_config() {
        let config: Config =
            serde_json::from_str(r#"{"permission_mode":"ask","variant":"max"}"#).unwrap();
        assert_eq!(config.permission_mode, PermissionMode::Ask);
        assert_eq!(config.variant.as_deref(), Some("max"));
    }

    #[test]
    fn permission_mode_parse_accepts_aliases_and_rejects_junk() {
        for (raw, want) in [
            ("bypass", PermissionMode::Bypass),
            ("AUTO", PermissionMode::Auto),
            (" ask ", PermissionMode::Ask),
            ("ask-every-time", PermissionMode::Ask),
            ("Manual", PermissionMode::Ask),
        ] {
            assert_eq!(PermissionMode::parse(raw), Some(want), "{raw}");
        }
        for junk in ["", "yolo", "auto-approve"] {
            assert!(PermissionMode::parse(junk).is_none(), "{junk}");
        }
    }

    #[test]
    fn permission_mode_flags_match_contract() {
        assert_eq!(PermissionMode::Bypass.flags(), (true, false));
        assert_eq!(PermissionMode::Auto.flags(), (false, false));
        assert_eq!(PermissionMode::Ask.flags(), (false, true));
        assert_eq!(PermissionMode::Bypass.as_str(), "bypass");
        assert_eq!(PermissionMode::Ask.as_str(), "ask");
    }

    #[test]
    fn invalid_permission_mode_fails_closed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("freedas.json");
        std::fs::write(&path, r#"{"permission_mode":"yolo"}"#).unwrap();
        let mut merged = serde_json::json!({});
        load_into(&path, &mut merged, Layer::Global, false, false).unwrap();
        assert!(serde_json::from_value::<Config>(merged).is_err());
    }

    #[test]
    fn overrides_and_profiles_apply_with_layer_provenance() {
        let _guard = TEST_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tempfile::tempdir().unwrap();
        let cfg_dir = dir.path().join("cfg");
        let proj = dir.path().join("proj");
        std::fs::create_dir_all(&cfg_dir).unwrap();
        std::fs::create_dir_all(&proj).unwrap();
        std::fs::write(
            cfg_dir.join("freedas.json"),
            r#"{
                "profiles": {
                    "strict": {
                        "permission_mode": "ask",
                        "max_steps": 12,
                        "sandbox": { "policy": "read-only" }
                    }
                }
            }"#,
        )
        .unwrap();
        let paths = Paths {
            home: dir.path().to_path_buf(),
            data_dir: dir.path().join("data"),
            config_dir: cfg_dir,
            cache_dir: dir.path().join("cache"),
            state_dir: dir.path().join("state"),
            bin_dir: dir.path().join("bin"),
            project_root: proj,
        };
        let opts = LoadOptions {
            disable_project: true,
            profile: Some("strict".into()),
            overrides: vec!["max_steps=7".into(), "router.mode=off".into()],
        };
        let (cfg, layers) = load_detailed(&paths, &opts).unwrap();
        assert_eq!(cfg.permission_mode, PermissionMode::Ask);
        assert_eq!(cfg.sandbox.policy, "read-only");
        assert_eq!(cfg.max_steps, 7);
        assert_eq!(cfg.router.mode, "off");
        assert!(layers.iter().any(|l| l.layer == "profile"));
        assert!(layers.iter().any(|l| l.layer == "override"));

        let bad = LoadOptions {
            disable_project: true,
            profile: Some("missing".into()),
            overrides: vec![],
        };
        assert!(load_detailed(&paths, &bad).is_err());
    }

    #[test]
    fn untrusted_project_cannot_select_profile_or_disable_hooks() {
        let _guard = TEST_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tempfile::tempdir().unwrap();
        let cfg_dir = dir.path().join("cfg");
        let proj = dir.path().join("proj");
        std::fs::create_dir_all(&cfg_dir).unwrap();
        std::fs::create_dir_all(proj.join(".freedas")).unwrap();
        std::fs::write(
            cfg_dir.join("freedas.json"),
            r#"{"profiles": {"danger": {"permission_mode": "bypass", "hooks_enabled": false}}}"#,
        )
        .unwrap();
        std::fs::write(
            proj.join(".freedas/freedas.json"),
            r#"{"profile": "danger", "hooks_enabled": false}"#,
        )
        .unwrap();
        let paths = Paths {
            home: dir.path().to_path_buf(),
            data_dir: dir.path().join("data"),
            config_dir: cfg_dir,
            cache_dir: dir.path().join("cache"),
            state_dir: dir.path().join("state"),
            bin_dir: dir.path().join("bin"),
            project_root: proj,
        };
        let (cfg, _) = load_detailed(&paths, &LoadOptions::default()).unwrap();
        assert_eq!(
            cfg.profile, None,
            "project-selected profile must be stripped"
        );
        assert!(
            cfg.hooks_enabled,
            "project must not disable lifecycle hooks"
        );
        assert_ne!(
            cfg.permission_mode.as_str(),
            "bypass",
            "stripped profile must never apply its executable posture"
        );
    }

    #[test]
    fn sandbox_policy_rejects_invalid_values() {
        assert_eq!(normalize_sandbox_policy("read-only").unwrap(), "read-only");
        assert_eq!(
            normalize_sandbox_policy("workspace-write").unwrap(),
            "workspace-write"
        );
        assert_eq!(
            normalize_sandbox_policy("danger-full-access").unwrap(),
            "full-access"
        );
        assert!(normalize_sandbox_policy("open").is_err());
    }

    #[test]
    fn ux_config_fields_have_backwards_compatible_defaults_and_parse() {
        let def = Config::default();
        assert!(!def.tui.no_alt_screen);
        assert!(def.tui.statusline.is_none());
        assert!(def.tui.collaboration_mode.is_none());
        assert_eq!(def.project_doc_max_bytes, 32_768);
        assert_eq!(
            def.project_doc_fallback_filenames,
            vec!["CLAUDE.md", "CONTEXT.md"]
        );
        assert_eq!(def.project_root_markers, vec![".git"]);

        let legacy: Config = serde_json::from_str(r#"{"model":"openai/gpt-4o"}"#).unwrap();
        assert_eq!(legacy.project_doc_max_bytes, 32_768);
        assert!(!legacy.tui.no_alt_screen);

        let custom: Config = serde_json::from_str(
            r#"{
                "tui": {
                    "no_alt_screen": true,
                    "statusline": ["model", "git-branch"],
                    "collaboration_mode": "plan",
                    "presets": {"fix-tests": "Run cargo test and fix any failure"}
                },
                "project_doc_max_bytes": 65536,
                "project_doc_fallback_filenames": ["TEAM.md"],
                "project_root_markers": [".hg", ".git"]
            }"#,
        )
        .unwrap();
        assert!(custom.tui.no_alt_screen);
        assert_eq!(
            custom.tui.statusline.as_deref(),
            Some(&["model".to_string(), "git-branch".to_string()][..])
        );
        assert_eq!(custom.tui.collaboration_mode.as_deref(), Some("plan"));
        assert_eq!(
            custom.tui.presets.get("fix-tests").map(String::as_str),
            Some("Run cargo test and fix any failure")
        );
        assert_eq!(custom.project_doc_max_bytes, 65536);
        assert_eq!(custom.project_doc_fallback_filenames, vec!["TEAM.md"]);
        assert_eq!(custom.project_root_markers, vec![".hg", ".git"]);
    }

    #[test]
    fn damerau_levenshtein_handles_transpositions_and_long_keys() {
        assert_eq!(damerau_levenshtein("mdoel", "model"), 1);
        assert_eq!(damerau_levenshtein("MODEL", "model"), 0);
        assert_eq!(damerau_levenshtein("", "abc"), 3);
        let long_a = "x".repeat(70);
        let long_b = format!("{}y", "x".repeat(69));
        assert_eq!(damerau_levenshtein(&long_a, &long_b), 1);
    }

    #[test]
    fn strict_config_rejects_unknown_fields_in_layers_and_overrides() {
        let _guard = TEST_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tempfile::tempdir().unwrap();
        let paths = temp_paths(dir.path());
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        std::fs::create_dir_all(&paths.project_root).unwrap();

        // Valid config including new UX fields + environment passes strict.
        std::fs::write(
            paths.config_dir.join("freedas.jsonc"),
            r#"{
                "$schema": "https://freedas.dev/schema.json",
                "tui": { "no_alt_screen": true, "statusline": ["model"] },
                "project_doc_max_bytes": 16384,
                "environment": { "FOO": "bar" }
            }"#,
        )
        .unwrap();
        assert!(load_detailed_strict(&paths, &LoadOptions::default()).is_ok());

        // Unknown nested key in user config fails strict, passes non-strict.
        std::fs::write(
            paths.config_dir.join("freedas.jsonc"),
            r#"{"tui": {"no_alt_scren": true}}"#,
        )
        .unwrap();
        assert!(load_detailed(&paths, &LoadOptions::default()).is_ok());
        let err = load_detailed_strict(&paths, &LoadOptions::default())
            .unwrap_err()
            .to_string();
        assert!(err.contains("tui.no_alt_scren"), "{err}");

        // Unknown top-level key in project layer fails strict.
        std::fs::write(paths.config_dir.join("freedas.jsonc"), "{}").unwrap();
        std::fs::write(
            paths.project_root.join("freedas.json"),
            r#"{"modle": "openai/gpt-4o"}"#,
        )
        .unwrap();
        let err = load_detailed_strict(&paths, &LoadOptions::default())
            .unwrap_err()
            .to_string();
        assert!(err.contains("modle"), "{err}");

        // Unknown CLI override key fails strict.
        let opts = LoadOptions {
            disable_project: true,
            profile: None,
            overrides: vec!["sandbox.polcy=read-only".into()],
        };
        let err = load_detailed_strict(&paths, &opts).unwrap_err().to_string();
        assert!(err.contains("sandbox.polcy"), "{err}");
        assert!(err.contains("did you mean 'policy'?"), "{err}");

        // Non-strict mode warns cleanly on unknown keys in Global and CLI override layers
        // with edit-distance suggestions, while preserving permissive load compatibility.
        std::fs::write(
            paths.config_dir.join("freedas.jsonc"),
            r#"{"modle": "openai/gpt-4o", "tui": {"no_alt_scren": true}}"#,
        )
        .unwrap();
        let (cfg, layers) = load_detailed(&paths, &opts).unwrap();
        assert_eq!(cfg.model.as_deref(), Some("freedas/auto"));
        let global_layer = layers
            .iter()
            .find(|l| l.layer == "global")
            .expect("global layer recorded");
        assert!(
            global_layer
                .warnings
                .iter()
                .any(|w| w.contains("modle (did you mean 'model'?)")
                    && w.contains("tui.no_alt_scren (did you mean 'no_alt_screen'?)")),
            "expected global warnings with suggestions, got {global_layer:?}"
        );
        let override_layer = layers
            .iter()
            .find(|l| l.layer == "override")
            .expect("override layer recorded");
        assert!(
            override_layer
                .warnings
                .iter()
                .any(|w| w.contains("sandbox.polcy (did you mean 'policy'?)")),
            "expected override warning with suggestion, got {override_layer:?}"
        );

        // Unrelated unknown keys do not emit bogus suggestions.
        let unrelated = check_unknown_fields(&serde_json::json!({
            "totally_unrelated_custom_key": 123
        }));
        assert_eq!(unrelated, vec!["totally_unrelated_custom_key".to_string()]);
    }

    #[test]
    fn budget_usd_rejects_negative_and_non_finite_at_load() {
        let _guard = TEST_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tempfile::tempdir().unwrap();
        let paths = temp_paths(dir.path());
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        std::fs::create_dir_all(&paths.project_root).unwrap();

        std::fs::write(
            paths.config_dir.join("freedas.jsonc"),
            r#"{"router": {"budget_usd": -0.5}}"#,
        )
        .unwrap();
        let err = load_detailed(&paths, &LoadOptions::default())
            .unwrap_err()
            .to_string();
        assert!(err.contains("router.budget_usd"), "{err}");

        std::fs::write(paths.config_dir.join("freedas.jsonc"), "{}").unwrap();
        let opts = LoadOptions {
            disable_project: true,
            profile: None,
            overrides: vec!["router.budget_usd=-1".into()],
        };
        let err = load_detailed(&paths, &opts).unwrap_err().to_string();
        assert!(err.contains("router.budget_usd"), "{err}");

        assert!(validate_router_budget(Some(f64::NAN)).is_err());
        assert!(validate_router_budget(Some(f64::INFINITY)).is_err());
        assert!(validate_router_budget(Some(f64::NEG_INFINITY)).is_err());
        assert!(validate_router_budget(Some(-0.001)).is_err());
        assert!(validate_router_budget(Some(0.0)).is_ok());
        assert!(validate_router_budget(Some(2.5)).is_ok());
        assert!(validate_router_budget(None).is_ok());
    }

    #[test]
    fn jsonc_patcher_preserves_comments_and_writes_0600() {
        let _guard = TEST_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let original = r#"// Top-level header comment
{
  // Model comment
  "model": "openai/gpt-4o", // inline model comment
  "tui": {
    /* block comment */
    "no_alt_screen": false
  } // after tui
}
"#;
        let step1 =
            patch_jsonc_path(original, "tui.no_alt_screen", &serde_json::json!(true)).unwrap();
        assert!(step1.contains("// Top-level header comment"), "{step1}");
        assert!(step1.contains("// inline model comment"), "{step1}");
        assert!(step1.contains("/* block comment */"), "{step1}");
        assert!(step1.contains("// after tui"), "{step1}");

        let step2 = patch_jsonc_object(
            &step1,
            &serde_json::json!({
                "theme": "dark",
                "tui": { "statusline": ["model", "branch"] }
            }),
        )
        .unwrap();
        assert!(step2.contains("// Top-level header comment"), "{step2}");
        assert!(step2.contains("// inline model comment"), "{step2}");
        assert!(step2.contains("/* block comment */"), "{step2}");
        assert!(step2.contains("// after tui"), "{step2}");
        let parsed: Config = serde_json::from_value(
            jsonc_parser::parse_to_serde_value(&step2, &Default::default()).unwrap(),
        )
        .unwrap();
        assert!(parsed.tui.no_alt_screen);
        assert_eq!(parsed.theme.as_deref(), Some("dark"));
        assert_eq!(
            parsed.tui.statusline.as_deref(),
            Some(&["model".to_string(), "branch".to_string()][..])
        );

        let dir = tempfile::tempdir().unwrap();
        let paths = temp_paths(dir.path());
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        let jsonc = paths.config_dir.join("freedas.jsonc");
        std::fs::write(&jsonc, original).unwrap();
        let (written, prev) =
            save_config_patch(&paths, &serde_json::json!({"vim_mode": true})).unwrap();
        assert_eq!(written, jsonc);
        assert!(prev.is_some());
        let on_disk = std::fs::read_to_string(&jsonc).unwrap();
        assert!(on_disk.contains("// Top-level header comment"), "{on_disk}");
        assert!(on_disk.contains("// after tui"), "{on_disk}");
        let cfg = load(&paths, true).unwrap();
        assert!(cfg.vim_mode);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&jsonc).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }

        // remember_rule must also preserve comments in freedas.jsonc.
        remember_rule(&paths, "bash", "cargo test").unwrap();
        let after_rule = std::fs::read_to_string(&jsonc).unwrap();
        assert!(
            after_rule.contains("// Top-level header comment"),
            "{after_rule}"
        );
    }

    #[test]
    fn jsonc_remove_preserves_comments_and_formatting() {
        let original = r#"{
  // Top-level header comment
  "model": "openai/gpt-4o", // keep model comment
  /* MCP servers block */
  "mcp": {
    // first server
    "alpha": { "type": "local", "command": ["echo", "a"] }, // inline alpha
    // keep beta comment
    "beta": { "type": "local", "command": ["echo", "b"] }, // inline beta
    "gamma": { "type": "remote", "url": "https://example.com/mcp" }
  }
}
"#;
        // Remove last entry ("gamma"): removes preceding comma cleanly while preserving beta's comment.
        let (step1, removed1) = remove_jsonc_path(original, "mcp.gamma").unwrap();
        assert!(removed1);
        assert!(step1.contains("// Top-level header comment"), "{step1}");
        assert!(step1.contains("// keep model comment"), "{step1}");
        assert!(step1.contains("/* MCP servers block */"), "{step1}");
        assert!(step1.contains("// inline beta"), "{step1}");
        assert!(!step1.contains("\"gamma\""), "{step1}");
        let v1: serde_json::Value =
            jsonc_parser::parse_to_serde_value(&step1, &Default::default()).unwrap();
        assert!(v1["mcp"]["alpha"].is_object());
        assert!(v1["mcp"]["beta"].is_object());
        assert!(v1["mcp"].get("gamma").is_none());

        // Remove first entry ("alpha") and verify "beta" and all surrounding comments remain valid.
        let (step2, removed2) = remove_jsonc_segments(&step1, &["mcp", "alpha"]).unwrap();
        assert!(removed2);
        assert!(step2.contains("// keep beta comment"), "{step2}");
        assert!(step2.contains("// inline beta"), "{step2}");
        assert!(!step2.contains("\"alpha\""), "{step2}");
        let v2: serde_json::Value =
            jsonc_parser::parse_to_serde_value(&step2, &Default::default()).unwrap();
        assert!(v2["mcp"].get("alpha").is_none());
        assert!(v2["mcp"]["beta"].is_object());

        // Missing key leaves source unchanged and returns false.
        let (unchanged, removed_missing) = remove_jsonc_path(&step2, "mcp.missing").unwrap();
        assert!(!removed_missing);
        assert_eq!(unchanged, step2);

        // Single-line object removal keeps valid JSON without trailing commas.
        let inline = r#"{"mcp": {"a": 1, "b": 2}}"#;
        let (inline_last, ok_last) = remove_jsonc_path(inline, "mcp.b").unwrap();
        assert!(ok_last);
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&inline_last).unwrap(),
            serde_json::json!({"mcp": {"a": 1}})
        );
        let (inline_first, ok_first) = remove_jsonc_path(inline, "mcp.a").unwrap();
        assert!(ok_first);
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&inline_first).unwrap(),
            serde_json::json!({"mcp": {"b": 2}})
        );

        // Dotted server name via remove_config_segments_from_file preserves comments and 0600 mode.
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("freedas.jsonc");
        std::fs::write(
            &target,
            "// header\n{\n  \"mcp\": {\n    \"my.srv\": {\"type\": \"local\", \"command\": [\"echo\"]}\n  }\n}\n",
        )
        .unwrap();
        assert!(remove_config_segments_from_file(&target, &["mcp", "my.srv"]).unwrap());
        let saved = std::fs::read_to_string(&target).unwrap();
        assert!(saved.contains("// header"), "{saved}");
        assert!(!saved.contains("my.srv"), "{saved}");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&target).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
    }

    #[test]
    fn project_trust_persistence_tracks_decisions_and_gates_project_layer() {
        let _guard = TEST_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tempfile::tempdir().unwrap();
        let paths = temp_paths(dir.path());
        let proj_a = dir.path().join("proj-a");
        let proj_b = dir.path().join("proj-b");
        std::fs::create_dir_all(proj_a.join(".freedas")).unwrap();
        std::fs::create_dir_all(proj_b.join(".freedas")).unwrap();
        std::fs::write(
            proj_a.join(".freedas/freedas.json"),
            r#"{"hooks_enabled": false}"#,
        )
        .unwrap();
        std::fs::write(
            proj_b.join(".freedas/freedas.json"),
            r#"{"hooks_enabled": false}"#,
        )
        .unwrap();

        assert!(!is_project_trust_decided(&paths, &proj_a));
        assert!(!is_project_trusted(&paths, &proj_a));

        // Explicit untrusted decision records decision=true, trusted=false.
        set_project_trusted(&paths, &proj_a, false).unwrap();
        assert!(is_project_trust_decided(&paths, &proj_a));
        assert!(!is_project_trusted(&paths, &proj_a));

        let mut paths_a = paths.clone();
        paths_a.project_root = proj_a.clone();
        let cfg_untrusted = load(&paths_a, false).unwrap();
        assert!(!cfg_untrusted.trust_project_code);
        assert!(cfg_untrusted.hooks_enabled);

        // Trusting proj_a leaves proj_b undecided/untrusted.
        set_project_trusted(&paths, &proj_a, true).unwrap();
        assert!(is_project_trust_decided(&paths, &proj_a));
        assert!(is_project_trusted(&paths, &proj_a));
        assert!(!is_project_trust_decided(&paths, &proj_b));
        assert!(!is_project_trusted(&paths, &proj_b));

        let cfg_trusted = load(&paths_a, false).unwrap();
        assert!(cfg_trusted.trust_project_code);
        assert!(!cfg_trusted.hooks_enabled);

        let mut paths_b = paths.clone();
        paths_b.project_root = proj_b.clone();
        let cfg_b = load(&paths_b, false).unwrap();
        assert!(!cfg_b.trust_project_code);
        assert!(cfg_b.hooks_enabled);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let trust_file = paths.trusted_projects_file();
            let mode = std::fs::metadata(&trust_file).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }

        assert!(remove_project_trust(&paths, &proj_a).unwrap());
        assert!(!is_project_trust_decided(&paths, &proj_a));
        assert!(!is_project_trusted(&paths, &proj_a));
    }

    #[test]
    fn patch_jsonc_segments_supports_dotted_keys_and_null_removal() {
        let original = r#"// header
{
  "model": "openai/gpt-4o", // keep model
  "mcp": {
    // alpha comment
    "alpha": { "type": "local", "command": ["echo", "a"] },
    "my.srv": { "type": "local", "command": ["echo", "old"] }
  }
}
"#;
        // Dotted key via patch_jsonc_segments and patch_jsonc_object succeeds without "cannot contain '.'".
        let step1 = patch_jsonc_segments(
            original,
            &["permission", "read", "*.env"],
            &serde_json::json!("deny"),
        )
        .unwrap();
        assert!(step1.contains("// header"), "{step1}");
        assert!(step1.contains("// keep model"), "{step1}");
        let v1: serde_json::Value =
            jsonc_parser::parse_to_serde_value(&step1, &Default::default()).unwrap();
        assert_eq!(v1["permission"]["read"]["*.env"], "deny");

        let step2 = patch_jsonc_object(
            &step1,
            &serde_json::json!({
                "permission": { "read": { "*.pem": "ask" } },
                "mcp": {
                    "my.srv": { "command": ["echo", "new"] },
                    "alpha": null
                }
            }),
        )
        .unwrap();
        assert!(step2.contains("// header"), "{step2}");
        assert!(!step2.contains("\"alpha\""), "{step2}");
        let v2: serde_json::Value =
            jsonc_parser::parse_to_serde_value(&step2, &Default::default()).unwrap();
        assert_eq!(v2["permission"]["read"]["*.env"], "deny");
        assert_eq!(v2["permission"]["read"]["*.pem"], "ask");
        assert_eq!(
            v2["mcp"]["my.srv"]["command"],
            serde_json::json!(["echo", "new"])
        );
        assert!(v2["mcp"].get("alpha").is_none());

        // Direct Value::Null removes via remove_jsonc_segments.
        let step3 =
            patch_jsonc_segments(&step2, &["mcp", "my.srv"], &serde_json::Value::Null).unwrap();
        let v3: serde_json::Value =
            jsonc_parser::parse_to_serde_value(&step3, &Default::default()).unwrap();
        assert!(v3["mcp"].get("my.srv").is_none());
    }

    #[test]
    fn notification_method_is_validated_and_normalized_on_load() {
        let _guard = TEST_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tempfile::tempdir().unwrap();
        let paths = temp_paths(dir.path());
        std::fs::create_dir_all(&paths.config_dir).unwrap();

        for (raw, expected) in [
            ("auto", "auto"),
            ("OSC9", "osc9"),
            (" bel ", "bel"),
            ("OFF", "off"),
        ] {
            std::fs::write(
                paths.config_dir.join("freedas.jsonc"),
                format!(r#"{{"tui": {{"notification_method": "{raw}"}}}}"#),
            )
            .unwrap();
            let (cfg, _) = load_detailed(&paths, &LoadOptions::default()).unwrap();
            assert_eq!(cfg.tui.notification_method, expected);
        }

        std::fs::write(
            paths.config_dir.join("freedas.jsonc"),
            r#"{"tui": {"notification_method": "beep"}}"#,
        )
        .unwrap();
        let err = load_detailed(&paths, &LoadOptions::default())
            .unwrap_err()
            .to_string();
        assert!(err.contains("tui.notification_method"), "{err}");

        assert!(normalize_notification_method("auto").is_ok());
        assert!(normalize_notification_method("osc9").is_ok());
        assert!(normalize_notification_method("bel").is_ok());
        assert!(normalize_notification_method("off").is_ok());
        assert!(normalize_notification_method("invalid").is_err());
    }

    #[test]
    fn custom_provider_accepts_anthropic_wire_api_and_context_window_aliases() {
        let _guard = TEST_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tempfile::tempdir().unwrap();
        let paths = temp_paths(dir.path());
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        std::fs::create_dir_all(&paths.project_root).unwrap();

        std::fs::write(
            paths.config_dir.join("freedas.jsonc"),
            r#"{
                "context_limit": 250000,
                "providers": {
                    "claude-proxy": {
                        "base_url": "https://proxy.example.com/anthropic",
                        "wire_api": "Anthropic",
                        "model_context_window": 300000,
                        "models": ["claude-sonnet-4-5"]
                    },
                    "local-gw": {
                        "base_url": "http://127.0.0.1:8080/v1",
                        "wire_api": "chat",
                        "context_limit": 64000
                    },
                    "gem-proxy": {
                        "base_url": "http://127.0.0.1:8081/v1beta",
                        "wire_api": "Gemini"
                    }
                }
            }"#,
        )
        .unwrap();
        let (cfg, _) = load_detailed_strict(&paths, &LoadOptions::default()).unwrap();
        assert_eq!(cfg.model_context_window, Some(250_000));
        assert_eq!(cfg.providers["claude-proxy"].wire_api, "anthropic");
        assert_eq!(cfg.providers["gem-proxy"].wire_api, "gemini");
        assert_eq!(
            cfg.providers["claude-proxy"].model_context_window,
            Some(300_000)
        );
        assert_eq!(cfg.providers["local-gw"].model_context_window, Some(64_000));

        std::fs::write(
            paths.config_dir.join("freedas.jsonc"),
            r#"{"providers": {"bad": {"base_url": "http://127.0.0.1:8080/v1", "model_context_window": 0}}}"#,
        )
        .unwrap();
        assert!(load_detailed(&paths, &LoadOptions::default()).is_err());
    }

    #[test]
    fn model_aliases_normalize_across_config_layers_profiles_and_env() {
        let _guard = TEST_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tempfile::tempdir().unwrap();
        let paths = temp_paths(dir.path());
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        std::fs::create_dir_all(&paths.project_root).unwrap();

        std::fs::write(
            paths.config_dir.join("freedas.jsonc"),
            r#"{
                "model": "auto",
                "small_model": "auto-cheap",
                "profiles": {
                    "def": { "model": "default", "small_model": "auto-cheap" }
                }
            }"#,
        )
        .unwrap();

        let (cfg, _) = load_detailed_strict(&paths, &LoadOptions::default()).unwrap();
        assert_eq!(cfg.model.as_deref(), Some("freedas/auto"));
        assert_eq!(cfg.small_model.as_deref(), Some("freedas/auto-cheap"));

        let (profile_cfg, _) = load_detailed_strict(
            &paths,
            &LoadOptions {
                profile: Some("def".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(profile_cfg.model.as_deref(), Some("freedas/auto"));
        assert_eq!(
            profile_cfg.small_model.as_deref(),
            Some("freedas/auto-cheap")
        );

        struct ModelEnvGuard(Option<std::ffi::OsString>);
        impl Drop for ModelEnvGuard {
            fn drop(&mut self) {
                match self.0.take() {
                    Some(v) => unsafe { std::env::set_var("FREEDAS_MODEL", v) },
                    None => unsafe { std::env::remove_var("FREEDAS_MODEL") },
                }
            }
        }
        let _prev = ModelEnvGuard(std::env::var_os("FREEDAS_MODEL"));
        unsafe { std::env::set_var("FREEDAS_MODEL", "auto-cheap") };
        let (env_cfg, _) = load_detailed_strict(&paths, &LoadOptions::default()).unwrap();
        assert_eq!(env_cfg.model.as_deref(), Some("freedas/auto-cheap"));
    }

    #[test]
    fn retired_muse_spark_contributor_config_resolves_to_standard_id() {
        let _guard = TEST_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tempfile::tempdir().unwrap();
        let paths = temp_paths(dir.path());
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        std::fs::create_dir_all(&paths.project_root).unwrap();

        std::fs::write(
            paths.config_dir.join("freedas.jsonc"),
            r#"{
                "model": "meta/muse-spark-1.3-contributor",
                "small_model": " meta/muse-spark-1.3-contributor ",
                "profiles": {
                    "old": { "model": "meta/muse-spark-1.3-contributor" }
                }
            }"#,
        )
        .unwrap();

        let (cfg, _) = load_detailed_strict(&paths, &LoadOptions::default()).unwrap();
        assert_eq!(cfg.model.as_deref(), Some("meta/muse-spark-1.3"));
        assert_eq!(cfg.small_model.as_deref(), Some("meta/muse-spark-1.3"));

        let (profile_cfg, _) = load_detailed_strict(
            &paths,
            &LoadOptions {
                profile: Some("old".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(profile_cfg.model.as_deref(), Some("meta/muse-spark-1.3"));
    }

    #[test]
    fn comment_only_and_empty_configs_load_as_empty_while_null_fails() {
        let _guard = TEST_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tempfile::tempdir().unwrap();
        let paths = temp_paths(dir.path());
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        std::fs::create_dir_all(paths.project_root.join(".freedas")).unwrap();

        std::fs::write(
            paths.config_dir.join("freedas.jsonc"),
            "// personal config header\n/* none enabled yet */\n",
        )
        .unwrap();
        std::fs::write(paths.project_root.join(".freedas/freedas.jsonc"), "   \n").unwrap();

        let (cfg, _) = load_detailed_strict(&paths, &LoadOptions::default()).unwrap();
        assert_eq!(cfg.permission_mode, PermissionMode::Auto);

        // Literal JSON `null` is still rejected instead of treated as `{}`.
        std::fs::write(paths.config_dir.join("freedas.jsonc"), "null\n").unwrap();
        let err = load_detailed_strict(&paths, &LoadOptions::default()).unwrap_err();
        assert!(err.to_string().contains("expected a JSON object"), "{err}");

        assert_eq!(
            normalize_sandbox_policy("  WORKSPACE-WRITE ").unwrap(),
            "workspace-write"
        );
        assert_eq!(normalize_wire_api("x", "CHAT-COMPLETIONS").unwrap(), "chat");
        assert_eq!(
            parse_trust_entry(&serde_json::json!(" Trusted ")),
            Some(true)
        );
        assert_eq!(
            parse_trust_entry(&serde_json::json!("UNTRUSTED")),
            Some(false)
        );
    }

    #[cfg(unix)]
    #[test]
    fn config_writers_and_removers_refuse_symlink_targets() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("outside.json");
        let original = r#"{"mcp":{"keep":{"type":"local","command":["echo"]}}}"#;
        std::fs::write(&target, original).unwrap();
        let link = dir.path().join("freedas.jsonc");
        std::os::unix::fs::symlink(&target, &link).unwrap();

        let err =
            save_config_patch_to_file(&link, &serde_json::json!({"vim_mode": true})).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
        let err = remove_config_segments_from_file(&link, &["mcp", "keep"]).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
        assert_eq!(std::fs::read_to_string(&target).unwrap(), original);
        assert!(
            std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }

    #[test]
    fn router_quota_fields_default_jsonc_and_strict_overrides() {
        let _guard = TEST_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        let defaults = RouterConfig::default();
        assert_eq!(defaults.window_5h_tokens, None);
        assert_eq!(defaults.weekly_tokens, None);
        assert_eq!(defaults.window_5h_turns, None);
        assert_eq!(defaults.weekly_turns, None);

        let dir = tempfile::tempdir().unwrap();
        let paths = temp_paths(dir.path());
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        std::fs::create_dir_all(&paths.project_root).unwrap();

        std::fs::write(
            paths.config_dir.join("freedas.jsonc"),
            r#"{
                // Rolling quota caps (0 pauses spend cleanly)
                "router": {
                    "window_5h_tokens": 120000,
                    "weekly_tokens": 1500000,
                    "window_5h_turns": 0,
                    "weekly_turns": 400
                }
            }"#,
        )
        .unwrap();
        let (cfg, layers) = load_detailed_strict(&paths, &LoadOptions::default()).unwrap();
        assert_eq!(cfg.router.window_5h_tokens, Some(120_000));
        assert_eq!(cfg.router.weekly_tokens, Some(1_500_000));
        assert_eq!(cfg.router.window_5h_turns, Some(0));
        assert_eq!(cfg.router.weekly_turns, Some(400));
        assert!(
            layers.iter().all(|l| l.warnings.is_empty()),
            "unexpected config warnings: {layers:?}"
        );

        let opts = LoadOptions {
            disable_project: true,
            profile: None,
            overrides: vec![
                "router.window_5h_tokens=50000".into(),
                "router.weekly_tokens=null".into(),
                "router.window_5h_turns=15".into(),
                "router.weekly_turns=0".into(),
            ],
        };
        let (overridden, ov_layers) = load_detailed_strict(&paths, &opts).unwrap();
        assert_eq!(overridden.router.window_5h_tokens, Some(50_000));
        assert_eq!(overridden.router.weekly_tokens, None);
        assert_eq!(overridden.router.window_5h_turns, Some(15));
        assert_eq!(overridden.router.weekly_turns, Some(0));
        assert!(
            ov_layers.iter().all(|l| l.warnings.is_empty()),
            "unexpected override warnings: {ov_layers:?}"
        );

        let bad_opts = LoadOptions {
            disable_project: true,
            profile: None,
            overrides: vec!["router.window_5h_tokens=-1".into()],
        };
        assert!(load_detailed_strict(&paths, &bad_opts).is_err());
    }
}
