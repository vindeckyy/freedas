use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use crate::error::FreedasError;
use crate::paths::Paths;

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
        match s.trim().to_ascii_lowercase().as_str() {
            "bypass" => Some(PermissionMode::Bypass),
            "auto" => Some(PermissionMode::Auto),
            "ask" | "ask-every-time" | "manual" => Some(PermissionMode::Ask),
            _ => None,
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
    /// Optional command run after a turn completes (e.g. desktop notifier).
    pub notify: Option<Vec<String>>,
    pub vim_mode: bool,
    pub telemetry: bool,
    pub workspace: Option<String>,
    pub theme: Option<String>,
    pub max_steps: u32,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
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
            notify: None,
            vim_mode: false,
            telemetry: false,
            workspace: None,
            theme: None,
            max_steps: 50,
            extra: BTreeMap::new(),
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
    match rule.effect.to_ascii_lowercase().as_str() {
        "allow" | "ask" | "deny" => Ok(()),
        other => Err(format!(
            "permission: unknown effect `{other}` for {} `{}` (expected allow, ask, or deny)",
            rule.action, rule.resource
        )),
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
}

impl Default for RouterConfig {
    fn default() -> Self {
        Self {
            mode: "auto".into(),
            quality_floor: 0.80,
            max_escalations: 2,
            learn: true,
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
    /// Wire protocol: "chat" (OpenAI Chat Completions) or "responses" (OpenAI Responses API).
    pub wire_api: String,
    /// Optional environment variable holding the bearer token.
    pub env_key: Option<String>,
    /// Extra static HTTP headers sent with every request.
    pub headers: BTreeMap<String, String>,
}

impl Default for CustomProviderConfig {
    fn default() -> Self {
        Self {
            base_url: String::new(),
            wire_api: "chat".into(),
            env_key: None,
            headers: BTreeMap::new(),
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
) -> Result<(), FreedasError> {
    if !cand.exists() {
        return Ok(());
    }
    warn_permissive_config(cand, layer);
    let text = std::fs::read_to_string(cand)
        .map_err(|e| FreedasError::Config(format!("{}: {e}", cand.display())))?;
    let json = parse_jsonc(&text, cand)?;
    if !json.is_object() {
        return Err(FreedasError::Config(format!(
            "{}: expected a JSON object",
            cand.display()
        )));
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
            check_model_in(cand, key, m)?;
        }
    }
    deep_merge(merged, substituted);
    Ok(())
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
    // Unknown keys ride through `extra` silently; name them for project files.
    const KNOWN: &[&str] = &[
        "$schema",
        "schema",
        "model",
        "small_model",
        "variant",
        "permission_mode",
        "default_agent",
        "subagent_depth",
        "disabled_providers",
        "instructions",
        "skills",
        "permission",
        "memory",
        "router",
        "standards",
        "sandbox",
        "snapshots",
        "trust_project_code",
        "mcp",
        "mcp_defer_threshold",
        "plugin",
        "server",
        "websearch",
        "providers",
        "profiles",
        "profile",
        "hooks_enabled",
        "notify",
        "vim_mode",
        "telemetry",
        "workspace",
        "theme",
        "max_steps",
    ];
    let unknown: Vec<&str> = obj
        .keys()
        .map(|k| k.as_str())
        .filter(|k| !KNOWN.contains(k))
        .collect();
    if !unknown.is_empty() {
        eprintln!(
            "warning: {}: unknown config keys (ignored unless consumed downstream): {}",
            cand.display(),
            unknown.join(", ")
        );
    }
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

fn check_model_in(cand: &Path, key: &str, model: &str) -> Result<(), FreedasError> {
    if check_model(model).is_err() {
        return Err(FreedasError::Config(format!(
            "{}: invalid `{key}` `{model}`: expected provider/model or freedas/auto",
            cand.display()
        )));
    }
    Ok(())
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

fn parse_jsonc(text: &str, path: &Path) -> Result<serde_json::Value, FreedasError> {
    let json: serde_json::Value =
        jsonc_parser::parse_to_serde_value(text, &jsonc_parser::ParseOptions::default())
            .map_err(|e| FreedasError::Config(format!("{}: {e}", path.display())))?;
    Ok(json)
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

pub fn load_detailed(
    paths: &Paths,
    opts: &LoadOptions,
) -> Result<(Config, Vec<ConfigLayerInfo>), FreedasError> {
    let mut merged = serde_json::json!({});
    let mut layers = Vec::new();
    // Precedence: system and global files, then cached organization settings,
    // then project files (unless disabled), then profile, env, and -c overrides.
    if let Ok(explicit) = std::env::var("FREEDAS_CONFIG") {
        tracing::warn!("FREEDAS_CONFIG={explicit}: this file replaces all config layers");
        let path = Path::new(&explicit);
        let existed = path.exists();
        load_into(path, &mut merged, Layer::Global, true)?;
        layers.push(ConfigLayerInfo {
            layer: "explicit".into(),
            source: explicit,
            status: if existed { "loaded" } else { "missing" }.into(),
        });
    } else {
        for cand in global_candidates(paths) {
            let layer = if cand.starts_with("/etc/") {
                Layer::System
            } else {
                Layer::Global
            };
            let existed = cand.exists();
            load_into(&cand, &mut merged, layer, false)?;
            if existed {
                layers.push(ConfigLayerInfo {
                    layer: match layer {
                        Layer::System => "system",
                        _ => "global",
                    }
                    .into(),
                    source: cand.display().to_string(),
                    status: "loaded".into(),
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
                    });
                }
            }
        }
        if !opts.disable_project {
            let trusted = project_trust_enabled(&merged);
            for cand in project_candidates(paths, ancestors_enabled()) {
                let existed = cand.exists();
                load_into(&cand, &mut merged, Layer::Project, trusted)?;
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
                    });
                }
            }
        } else {
            layers.push(ConfigLayerInfo {
                layer: "project".into(),
                source: paths.project_root.display().to_string(),
                status: "disabled".into(),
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
        tracing::info!("FREEDAS_MODEL overrides configured model: {m}");
        check_model_in(Path::new("FREEDAS_MODEL"), "model", &m)?;
        merged["model"] = serde_json::json!(m);
        layers.push(ConfigLayerInfo {
            layer: "env".into(),
            source: "FREEDAS_MODEL".into(),
            status: "applied".into(),
        });
    }

    for expr in &opts.overrides {
        apply_override(&mut merged, expr)?;
        layers.push(ConfigLayerInfo {
            layer: "override".into(),
            source: expr.clone(),
            status: "applied".into(),
        });
    }

    let user_permission = merged.get("permission").is_some();
    let mut config: Config =
        serde_json::from_value(merged).map_err(|e| FreedasError::Config(format!("{e}")))?;
    for (key, value) in [
        ("model", &config.model),
        ("small_model", &config.small_model),
    ] {
        if let Some(m) = value.as_deref()
            && check_model(m).is_err()
        {
            return Err(FreedasError::Config(format!(
                "invalid `{key}` `{m}`: expected provider/model or freedas/auto"
            )));
        }
    }
    if user_permission {
        // A user `permission` block is parsed on its own, so re-attach the
        // built-in defaults ahead of it; last match wins.
        let mut rules = PermissionConfig::default().rules;
        rules.append(&mut config.permission.rules);
        config.permission.rules = rules;
    }
    config.sandbox.network = normalize_network(&config.sandbox.network)?;
    config.sandbox.policy = normalize_sandbox_policy(&config.sandbox.policy)?;
    for (name, prov) in &mut config.providers {
        prov.wire_api = normalize_wire_api(name, &prov.wire_api)?;
    }
    // Cap the gate fix loop: attempts x GATE_TIMEOUT is unbounded otherwise.
    config.standards.max_attempts = config.standards.max_attempts.min(10);
    // The env opt-in mirrors the global-config flag; project layers can never
    // set the field, so folding it in here cannot be widened by a repo.
    if std::env::var("FREEDAS_TRUST_PROJECT_CODE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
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

/// Only the exact value `allow` opens the sandbox network; every other value
/// is rejected so a typo cannot silently widen the sandbox.
fn normalize_network(network: &str) -> Result<String, FreedasError> {
    match network.trim().to_ascii_lowercase().as_str() {
        "allow" => Ok("allow".into()),
        "deny" => Ok("deny".into()),
        other => Err(FreedasError::Config(format!(
            "sandbox.network: `{other}` is not valid; use \"allow\" or \"deny\""
        ))),
    }
}

/// Fail-closed validation of `sandbox.policy`.
pub fn normalize_sandbox_policy(policy: &str) -> Result<String, FreedasError> {
    match policy.trim().to_ascii_lowercase().as_str() {
        "read-only" | "readonly" => Ok("read-only".into()),
        "workspace-write" | "workspace" => Ok("workspace-write".into()),
        "full-access" | "danger-full-access" => Ok("full-access".into()),
        other => Err(FreedasError::Config(format!(
            "sandbox.policy: `{other}` is not valid; use \"read-only\", \"workspace-write\", or \"full-access\""
        ))),
    }
}

fn normalize_wire_api(provider: &str, wire: &str) -> Result<String, FreedasError> {
    match wire.trim().to_ascii_lowercase().as_str() {
        "" | "chat" | "chat-completions" => Ok("chat".into()),
        "responses" => Ok("responses".into()),
        other => Err(FreedasError::Config(format!(
            "providers.{provider}.wire_api: `{other}` is not valid; use \"chat\" or \"responses\""
        ))),
    }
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

/// The global config file that was actually loaded: `.jsonc` overlays `.json`,
/// so write to whichever one exists, defaulting to `freedas.json`.
fn loaded_global_config(paths: &crate::paths::Paths) -> PathBuf {
    let jsonc = paths.config_dir.join("freedas.jsonc");
    if jsonc.exists() {
        jsonc
    } else {
        paths.global_config()
    }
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
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    // Read as JSONC so comment-bearing config files still parse. A parse error
    // is propagated rather than replaced, so a corrupt file is never lost.
    let mut root: serde_json::Value = if path.exists() {
        let text = std::fs::read_to_string(&path)?;
        jsonc_parser::parse_to_serde_value(&text, &jsonc_parser::ParseOptions::default()).map_err(
            |e| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("{}: {e}", path.display()),
                )
            },
        )?
    } else {
        serde_json::json!({})
    };
    if !root.is_object() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("{}: expected a JSON object", path.display()),
        ));
    }
    if !root["permission"].is_object() && !root["permission"].is_null() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("{}: `permission` must be an object", path.display()),
        ));
    }
    if !root["permission"]["rules"].is_array() {
        root["permission"]["rules"] = serde_json::json!([]);
    }
    if let Some(arr) = root["permission"]["rules"].as_array_mut() {
        arr.push(serde_json::json!({
            "action": action,
            "resource": resource,
            "effect": "allow",
        }));
    }
    // The write back is plain JSON, which strips comments (documented tradeoff).
    let body = serde_json::to_vec_pretty(&root)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;
    write_atomic(&path, &body)
}

fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let dir = path.parent().unwrap_or(Path::new("."));
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = dir.join(format!(
        ".{}.tmp-{}-{stamp}",
        path.file_name().unwrap_or_default().to_string_lossy(),
        std::process::id()
    ));
    {
        // Config files can hold credentials (mcp headers/environment), so
        // create them owner-only rather than inheriting a permissive umask.
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut f = options.open(&tmp)?;
        if let Err(e) = f.write_all(bytes).and_then(|_| f.sync_all()) {
            let _ = std::fs::remove_file(&tmp);
            return Err(e);
        }
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    if let Ok(d) = std::fs::File::open(dir) {
        let _ = d.sync_all();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let v = parse_jsonc(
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
        assert_eq!(normalize_network(" Allow ").unwrap(), "allow");
        assert_eq!(normalize_network("deny").unwrap(), "deny");
        assert!(normalize_network("none").is_err());
        assert!(normalize_network("").is_err());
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
        load_into(&path, &mut merged, Layer::Global, false).unwrap();
        assert!(serde_json::from_value::<Config>(merged).is_err());
    }

    #[test]
    fn overrides_and_profiles_apply_with_layer_provenance() {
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
}
