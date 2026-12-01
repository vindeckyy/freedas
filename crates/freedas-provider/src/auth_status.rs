//! Unified authentication inspection, login-method discovery, and local provider
//! catalog helpers.
//!
//! All startup and status queries in this module are strictly synchronous and
//! perform zero network calls so TUI, CLI, server, and session share one source
//! of truth without affecting startup latency or RSS.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use freedas_catalog::ModelInfo;
use freedas_core::config::Config;
use serde::{Deserialize, Serialize};

use crate::credentials::{
    env_api_key_for, env_var_names, load as load_credentials, masked_key_preview,
    normalize_provider_id,
};
use crate::oauth::{load_oauth, providers as oauth_providers};
use crate::{
    ProviderError, endpoint_url_ok, http_client, http_error_for_provider, normalize_v1_base,
};

/// How a provider credential or endpoint was configured.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthSource {
    /// Stored plain API key in `credentials.json`.
    CredentialsFile,
    /// Stored OAuth grant in `oauth.json`.
    OAuthFile,
    /// Ambient environment variable (carries the exact env var name).
    EnvVar(String),
    /// Configured via `config.providers.<id>`.
    CustomConfig,
    /// Test-only fake provider (`FREEDAS_TEST_PROVIDER`).
    TestProvider,
}

/// Aggregated auth/configuration status for one provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderAuthStatus {
    /// Canonical provider id (e.g. `openai`, `openai-codex`, `lmstudio`).
    pub provider: String,
    /// Whether the provider is enabled in config (`!disabled_providers.contains(id)`).
    pub enabled: bool,
    /// Primary active auth/config source.
    pub source: AuthSource,
    /// All active sources discovered for this provider.
    pub sources: Vec<AuthSource>,
    /// Safe masked preview of a secret credential (e.g. `sk-***1234`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub masked_preview: Option<String>,
    /// Human-readable status summary suitable for CLI/TUI/doctor output.
    pub detail: String,
    /// True if an OAuth grant exists and is expired without a refresh token.
    pub expired: bool,
    /// True if this provider serves chat/LLM completions (vs search-only APIs).
    pub supports_chat: bool,
}

/// Snapshot of active provider authentication across all configuration sources.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveAuthStatus {
    /// True when at least one enabled chat/LLM provider has valid auth or local config.
    pub signed_in: bool,
    /// Active providers sorted canonically by provider id.
    pub providers: Vec<ProviderAuthStatus>,
}

/// Supported authentication method for a provider login flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoginMethodKind {
    ApiKey,
    OAuthBrowser,
    OAuthDevice,
    LocalNoAuth,
}

/// Descriptor for one login method offered by a provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginMethodInfo {
    pub kind: LoginMethodKind,
    pub login_id: String,
    pub label: String,
    pub env_vars: Vec<String>,
}

const CORE_CHAT_PROVIDERS: &[&str] = &[
    "openai",
    "openai-codex",
    "anthropic",
    "google",
    "antigravity",
    "openrouter",
    "deepseek",
    "meta",
    "opencode-go",
    "opencode-zen",
    "freedas",
    "ollama",
    "lmstudio",
    "vllm",
    "llama.cpp",
    "litellm",
];

fn is_chat_provider(id: &str) -> bool {
    !matches!(id, "exa" | "kagi" | "tavily" | "parallel")
}

fn is_local_no_auth_provider(id: &str) -> bool {
    matches!(
        normalize_provider_id(id),
        "ollama" | "lmstudio" | "vllm" | "llama.cpp" | "litellm"
    )
}

fn is_auxiliary_credential_key(key: &str) -> bool {
    matches!(key, "control_url" | "control" | "github" | "relay")
        || key.starts_with("mcp-")
        || key.ends_with("-refresh")
        || key.ends_with("-token-url")
}

/// Default loopback endpoint for a local OpenAI-compatible provider.
pub(crate) fn local_provider_default_url(provider: &str) -> Option<&'static str> {
    match normalize_provider_id(provider) {
        "ollama" => Some("http://127.0.0.1:11434/v1"),
        "lmstudio" => Some("http://127.0.0.1:1234/v1"),
        "vllm" => Some("http://127.0.0.1:8000/v1"),
        "llama.cpp" => Some("http://127.0.0.1:8080/v1"),
        "litellm" => Some("http://127.0.0.1:4000/v1"),
        _ => None,
    }
}

fn local_provider_env_vars(provider: &str) -> &'static [&'static str] {
    match normalize_provider_id(provider) {
        "ollama" => &["OLLAMA_HOST"],
        "lmstudio" => &["LMSTUDIO_BASE_URL", "LM_STUDIO_BASE_URL"],
        "vllm" => &["VLLM_BASE_URL"],
        "llama.cpp" => &["LLAMA_CPP_BASE_URL"],
        "litellm" => &["LITELLM_BASE_URL"],
        _ => &[],
    }
}

/// Resolve an explicitly configured local-provider URL from its env var, returning
/// `(normalized_v1_url, env_var_name)` if set, non-empty, and HTTPS/loopback.
pub(crate) fn local_provider_env_url(provider: &str) -> Option<(String, &'static str)> {
    let canonical = normalize_provider_id(provider);
    for &var in local_provider_env_vars(canonical) {
        if let Ok(raw) = std::env::var(var) {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                continue;
            }
            let with_scheme = if canonical == "ollama" && !trimmed.contains("://") {
                format!("http://{trimmed}")
            } else {
                trimmed.to_string()
            };
            let normalized = normalize_v1_base(&with_scheme);
            if endpoint_url_ok(&normalized) {
                return Some((normalized, var));
            }
        }
    }
    None
}

fn loopback_provider_env_url(provider: &str) -> Option<&'static str> {
    let var = match normalize_provider_id(provider) {
        "openai" | "openai-responses" => "OPENAI_BASE_URL",
        "anthropic" => "ANTHROPIC_BASE_URL",
        "openai-codex" => "OPENAI_CODEX_BASE_URL",
        "google" => "GEMINI_BASE_URL",
        _ => return None,
    };
    let raw = std::env::var(var).ok()?;
    let trimmed = raw.trim();
    if !trimmed.is_empty() && crate::is_loopback_url(trimmed) {
        Some(var)
    } else {
        None
    }
}

/// Resolve the effective `/v1` base URL for a local provider (env override, else loopback default).
pub(crate) fn resolve_local_base_url(provider: &str) -> Option<String> {
    if let Some((url, _)) = local_provider_env_url(provider) {
        return Some(url);
    }
    local_provider_default_url(provider).map(str::to_string)
}

/// Return all known canonical provider IDs without duplicates (excluding non-chat
/// search tools unless `include_search` is needed by callers).
pub fn known_provider_ids() -> Vec<&'static str> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for &id in CORE_CHAT_PROVIDERS {
        if seen.insert(id) {
            out.push(id);
        }
    }
    for p in oauth_providers() {
        let canonical = normalize_provider_id(p.id);
        if is_chat_provider(canonical) && seen.insert(canonical) {
            out.push(canonical);
        }
    }
    out
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Inspect active authentication and provider configuration across:
/// - `FREEDAS_TEST_PROVIDER` (debug builds)
/// - Ambient environment variables (`OPENAI_API_KEY`, `ANTHROPIC_API_KEY`,
///   `GEMINI_API_KEY`/`GOOGLE_API_KEY`, `OPENROUTER_API_KEY`, `META_MODEL_API_KEY`/
///   `META_API_KEY`, `OPENCODE_API_KEY`, `OLLAMA_HOST`, `LMSTUDIO_BASE_URL`, etc.)
/// - `credentials.json`
/// - `oauth.json`
/// - Custom `config.providers`
///
/// Zero network calls. Safe and fast for CLI/TUI/server startup.
#[derive(Default)]
struct ProviderAcc {
    sources: Vec<AuthSource>,
    masked_preview: Option<String>,
    details: Vec<String>,
    expired: bool,
    usable: bool,
}

fn ensure_acc<'a>(map: &'a mut BTreeMap<String, ProviderAcc>, id: &str) -> &'a mut ProviderAcc {
    map.entry(id.to_string()).or_default()
}

fn custom_env_key_value(custom: &freedas_core::config::CustomProviderConfig) -> Option<String> {
    custom
        .env_key
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .and_then(|var| std::env::var(var).ok())
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// Single-read snapshot of `credentials.json` and `oauth.json` from `data_dir`.
///
/// Construct once per startup or refresh cycle and reuse across status checks,
/// catalog filtering, and credential lookups so auth files are opened and parsed
/// at most once instead of once per provider.
#[derive(Debug, Clone, Default)]
pub struct AuthSnapshot {
    creds: BTreeMap<String, String>,
    oauth: BTreeMap<String, crate::oauth::OAuthCredentials>,
}

impl AuthSnapshot {
    /// Load `credentials.json` and `oauth.json` once from `data_dir`.
    pub fn load(data_dir: &Path) -> Self {
        Self {
            creds: load_credentials(data_dir).unwrap_or_default(),
            oauth: load_oauth(data_dir).unwrap_or_default(),
        }
    }

    /// Construct a snapshot from pre-loaded maps.
    pub fn from_maps(
        creds: BTreeMap<String, String>,
        oauth: BTreeMap<String, crate::oauth::OAuthCredentials>,
    ) -> Self {
        Self { creds, oauth }
    }

    /// Raw parsed `credentials.json` entries.
    pub fn credentials(&self) -> &BTreeMap<String, String> {
        &self.creds
    }

    /// Raw parsed `oauth.json` grants.
    pub fn oauth_grants(&self) -> &BTreeMap<String, crate::oauth::OAuthCredentials> {
        &self.oauth
    }

    /// Resolve a plain API key for `provider` (ambient env var first, then snapshot).
    pub fn api_key_for(&self, provider: &str) -> Option<String> {
        crate::credentials::api_key_from_map(&self.creds, provider)
    }

    /// Resolve an active credential (API key or unexpired OAuth token) for `provider`.
    pub fn credential_key_for(&self, provider: &str) -> Option<String> {
        if let Some(k) = self.api_key_for(provider) {
            return Some(k);
        }
        crate::oauth::credential_key_from_map(&self.oauth, provider)
    }

    /// True when Antigravity ACP is explicitly linked via the non-secret sentinel.
    pub fn is_antigravity_linked(&self) -> bool {
        crate::antigravity::is_linked_in_map(&self.creds)
    }

    /// True if `provider` has a non-empty API key, unexpired OAuth token, or
    /// active official ACP link in this snapshot.
    pub fn has_credential_for(&self, provider: &str) -> bool {
        if normalize_provider_id(provider) == crate::antigravity::PROVIDER_ID {
            return self.is_antigravity_linked();
        }
        self.credential_key_for(provider)
            .is_some_and(|k| !k.trim().is_empty())
    }

    /// True if a custom `config.providers.<id>` entry has a valid endpoint URL
    /// and (when `env_key` is declared on a non-loopback endpoint) an active
    /// key in env or stored credential in this snapshot.
    pub fn is_custom_provider_usable(
        &self,
        provider_id: &str,
        custom: &freedas_core::config::CustomProviderConfig,
    ) -> bool {
        if custom.base_url.trim().is_empty() || !endpoint_url_ok(&custom.base_url) {
            return false;
        }
        if crate::is_loopback_url(&custom.base_url) || custom.env_key.is_none() {
            return true;
        }
        custom_env_key_value(custom).is_some() || self.has_credential_for(provider_id)
    }

    /// Stored OAuth `account_id` for `provider` without re-reading `oauth.json`.
    pub fn oauth_account_id(&self, provider: &str) -> Option<String> {
        crate::oauth::lookup_oauth_entry(&self.oauth, provider)
            .and_then(|(_, grant)| grant.account_id.clone())
    }

    /// Compute [`ActiveAuthStatus`] from this snapshot without re-reading disk.
    pub fn active_status(&self, config: Option<&Config>) -> ActiveAuthStatus {
        active_auth_status_from_maps(&self.creds, &self.oauth, config)
    }

    /// True when `provider` is enabled and has an active configuration/credential in this snapshot.
    pub fn is_provider_configured(&self, config: Option<&Config>, provider: &str) -> bool {
        let canonical = normalize_provider_id(provider);
        self.active_status(config)
            .providers
            .iter()
            .any(|p| p.provider == canonical && p.enabled && !p.expired)
    }

    /// Build the configured model catalog from this snapshot without re-reading disk.
    pub fn configured_catalog_with_home(
        &self,
        home: Option<&Path>,
        config: Option<&Config>,
    ) -> Vec<ModelInfo> {
        configured_catalog_from_status(&self.active_status(config), home, config, &[])
    }

    /// Build the configured model catalog from this snapshot, also preserving
    /// any extra `provider/model` identifiers (e.g. from session history) for
    /// enabled custom providers.
    pub fn configured_catalog_with_extras<'a>(
        &self,
        home: Option<&Path>,
        config: Option<&Config>,
        extra_models: impl IntoIterator<Item = &'a str>,
    ) -> Vec<ModelInfo> {
        let extras: Vec<&str> = extra_models.into_iter().collect();
        configured_catalog_from_status(&self.active_status(config), home, config, &extras)
    }
}

pub fn active_auth_status(data_dir: &Path, config: Option<&Config>) -> ActiveAuthStatus {
    AuthSnapshot::load(data_dir).active_status(config)
}

fn active_auth_status_from_maps(
    creds: &BTreeMap<String, String>,
    oauth_map: &BTreeMap<String, crate::oauth::OAuthCredentials>,
    config: Option<&Config>,
) -> ActiveAuthStatus {
    let mut by_provider: BTreeMap<String, ProviderAcc> = BTreeMap::new();

    #[cfg(debug_assertions)]
    if let Ok(test_prov) = std::env::var("FREEDAS_TEST_PROVIDER") {
        let trimmed = test_prov.trim();
        if !trimmed.is_empty() {
            let acc = ensure_acc(&mut by_provider, "fake");
            acc.sources.push(AuthSource::TestProvider);
            acc.details.push(format!("test ({trimmed})"));
            acc.usable = true;
        }
    }

    // Build candidate provider set from core providers, OAuth roster, creds, oauth, and custom cfg.
    let mut candidates: BTreeSet<&str> = known_provider_ids().into_iter().collect();
    for p in oauth_providers() {
        candidates.insert(normalize_provider_id(p.id));
    }
    for k in creds.keys() {
        let custom_has = config.is_some_and(|c| c.providers.contains_key(k));
        if custom_has || !is_auxiliary_credential_key(k) {
            candidates.insert(normalize_provider_id(k));
        }
    }
    for k in oauth_map.keys() {
        candidates.insert(normalize_provider_id(k));
    }
    if let Some(cfg) = config {
        for k in cfg.providers.keys() {
            candidates.insert(k.as_str());
        }
    }

    // 1. Ambient env vars (API keys and local endpoint hosts).
    for &id in &candidates {
        if let Some((var_name, val)) = env_api_key_for(id) {
            let preview = masked_key_preview(&val);
            let acc = ensure_acc(&mut by_provider, id);
            acc.details.push(if preview.is_empty() {
                format!("env {var_name}")
            } else {
                format!("env {var_name} ({preview})")
            });
            acc.sources.push(AuthSource::EnvVar(var_name));
            if acc.masked_preview.is_none() && !preview.is_empty() {
                acc.masked_preview = Some(preview);
            }
            acc.usable = true;
        }
        if let Some((_, var_name)) = local_provider_env_url(id) {
            let acc = ensure_acc(&mut by_provider, id);
            acc.sources.push(AuthSource::EnvVar(var_name.to_string()));
            acc.details.push(format!("local ({var_name})"));
            acc.usable = true;
        }
        if let Some(var_name) = loopback_provider_env_url(id) {
            let acc = ensure_acc(&mut by_provider, id);
            acc.sources.push(AuthSource::EnvVar(var_name.to_string()));
            acc.details.push(format!("local ({var_name})"));
            acc.usable = true;
        }
    }

    // 2. Stored credentials.json entries.
    for (raw_key, val) in creds {
        let custom_has = config.is_some_and(|c| c.providers.contains_key(raw_key));
        if !custom_has && is_auxiliary_credential_key(raw_key) {
            continue;
        }
        let id = if custom_has {
            raw_key.as_str()
        } else {
            normalize_provider_id(raw_key)
        };
        let trimmed = val.trim();
        if id == crate::antigravity::PROVIDER_ID {
            if !crate::antigravity::is_linked_sentinel(trimmed) {
                continue;
            }
            let acc = ensure_acc(&mut by_provider, id);
            if !acc.sources.contains(&AuthSource::CredentialsFile) {
                acc.sources.push(AuthSource::CredentialsFile);
            }
            acc.masked_preview = None;
            acc.details
                .push("ACP via agy (native Google OAuth, zero stored tokens)".into());
            acc.usable = true;
            continue;
        }
        let local_empty = trimmed.is_empty() && is_local_no_auth_provider(id);
        if trimmed.is_empty() && !local_empty {
            continue;
        }
        let acc = ensure_acc(&mut by_provider, id);
        if !acc.sources.contains(&AuthSource::CredentialsFile) {
            acc.sources.push(AuthSource::CredentialsFile);
        }
        if !trimmed.is_empty() {
            let preview = masked_key_preview(trimmed);
            if acc.masked_preview.is_none() && !preview.is_empty() {
                acc.masked_preview = Some(preview.clone());
            }
            acc.details.push(if preview.is_empty() {
                "stored".into()
            } else {
                format!("stored ({preview})")
            });
        } else {
            acc.details.push("stored (local)".into());
        }
        acc.usable = true;
    }

    // 3. Stored oauth.json grants.
    let now = now_ms();
    for (raw_key, grant) in oauth_map {
        if grant.access.trim().is_empty() && grant.refresh.trim().is_empty() {
            continue;
        }
        let id = normalize_provider_id(raw_key);
        if id == crate::antigravity::PROVIDER_ID {
            continue;
        }
        let expired_unrefreshable = now >= grant.expires && grant.refresh.trim().is_empty();
        let acc = ensure_acc(&mut by_provider, id);
        if !acc.sources.contains(&AuthSource::OAuthFile) {
            acc.sources.push(AuthSource::OAuthFile);
        }
        if !grant.access.trim().is_empty() && acc.masked_preview.is_none() {
            let preview = masked_key_preview(&grant.access);
            if !preview.is_empty() {
                acc.masked_preview = Some(preview);
            }
        }
        if expired_unrefreshable {
            acc.expired = !acc.usable;
            acc.details.push("oauth (expired)".into());
        } else {
            acc.expired = false;
            acc.usable = true;
            if let Some(email) = grant.email.as_deref().filter(|e| !e.is_empty()) {
                acc.details.push(format!("oauth ({email})"));
            } else {
                acc.details.push("oauth".into());
            }
        }
    }

    // 4. Custom config.providers entries.
    if let Some(cfg) = config {
        for (id, custom) in &cfg.providers {
            if custom.base_url.trim().is_empty() || !endpoint_url_ok(&custom.base_url) {
                continue;
            }
            let env_val = custom_env_key_value(custom);
            let acc = ensure_acc(&mut by_provider, id);
            acc.sources.push(AuthSource::CustomConfig);
            if let Some(val) = env_val.as_deref() {
                let preview = masked_key_preview(val);
                if acc.masked_preview.is_none() && !preview.is_empty() {
                    acc.masked_preview = Some(preview);
                }
            }
            acc.details
                .push(format!("custom ({}, {})", custom.wire_api, custom.base_url));
            let has_custom_auth = crate::is_loopback_url(&custom.base_url)
                || custom.env_key.is_none()
                || env_val.is_some()
                || acc.usable;
            if has_custom_auth {
                acc.usable = true;
            }
        }
    }

    let providers: Vec<ProviderAuthStatus> = by_provider
        .into_iter()
        .filter_map(|(provider, acc)| {
            if !acc.usable && !acc.expired {
                return None;
            }
            let primary = acc.sources.first()?.clone();
            let enabled = config.is_none_or(|c| c.provider_enabled(&provider));
            let supports_chat = is_chat_provider(&provider)
                || config.is_some_and(|c| c.providers.contains_key(&provider));
            let detail = acc.details.join(", ");
            Some(ProviderAuthStatus {
                provider,
                enabled,
                source: primary,
                sources: acc.sources,
                masked_preview: acc.masked_preview,
                detail,
                expired: acc.expired && !acc.usable,
                supports_chat,
            })
        })
        .collect();

    let signed_in = providers
        .iter()
        .any(|p| p.enabled && p.supports_chat && !p.expired);

    ActiveAuthStatus {
        signed_in,
        providers,
    }
}

/// Return all active/configured providers (same source of truth as [`active_auth_status`]).
pub fn configured_providers(data_dir: &Path, config: Option<&Config>) -> Vec<ProviderAuthStatus> {
    active_auth_status(data_dir, config).providers
}

/// True when `provider` is enabled and has an active, non-expired configuration/credential.
pub fn is_provider_configured(data_dir: &Path, config: Option<&Config>, provider: &str) -> bool {
    let canonical = normalize_provider_id(provider);
    active_auth_status(data_dir, config)
        .providers
        .iter()
        .any(|p| p.provider == canonical && p.enabled && !p.expired)
}

/// Return the available login methods for `provider` (for CLI/TUI login pickers).
pub fn provider_login_methods(provider: &str) -> Vec<LoginMethodInfo> {
    let canonical = normalize_provider_id(provider.trim());
    let mut out = Vec::new();
    match canonical {
        "openai" => {
            out.push(LoginMethodInfo {
                kind: LoginMethodKind::ApiKey,
                login_id: "openai".into(),
                label: "OpenAI API key (OPENAI_API_KEY)".into(),
                env_vars: env_var_names("openai"),
            });
            out.push(LoginMethodInfo {
                kind: LoginMethodKind::OAuthBrowser,
                login_id: "openai-codex".into(),
                label: "ChatGPT Plus/Pro OAuth (browser)".into(),
                env_vars: Vec::new(),
            });
            out.push(LoginMethodInfo {
                kind: LoginMethodKind::OAuthDevice,
                login_id: "openai-codex-device".into(),
                label: "ChatGPT Plus/Pro OAuth (device code)".into(),
                env_vars: Vec::new(),
            });
        }
        "openai-codex" => {
            out.push(LoginMethodInfo {
                kind: LoginMethodKind::OAuthBrowser,
                login_id: "openai-codex".into(),
                label: "ChatGPT Plus/Pro OAuth (browser)".into(),
                env_vars: Vec::new(),
            });
            out.push(LoginMethodInfo {
                kind: LoginMethodKind::OAuthDevice,
                login_id: "openai-codex-device".into(),
                label: "ChatGPT Plus/Pro OAuth (device code)".into(),
                env_vars: Vec::new(),
            });
            out.push(LoginMethodInfo {
                kind: LoginMethodKind::ApiKey,
                login_id: "openai-codex".into(),
                label: "OpenAI API key".into(),
                env_vars: vec!["OPENAI_CODEX_API_KEY".into(), "OPENAI_API_KEY".into()],
            });
        }
        "anthropic" => {
            out.push(LoginMethodInfo {
                kind: LoginMethodKind::ApiKey,
                login_id: "anthropic".into(),
                label: "Anthropic API key (ANTHROPIC_API_KEY)".into(),
                env_vars: vec!["ANTHROPIC_API_KEY".into()],
            });
            out.push(LoginMethodInfo {
                kind: LoginMethodKind::OAuthBrowser,
                login_id: "anthropic".into(),
                label: "Claude Pro/Max OAuth (browser)".into(),
                env_vars: vec!["ANTHROPIC_OAUTH_TOKEN".into()],
            });
        }
        "freedas" => {
            out.push(LoginMethodInfo {
                kind: LoginMethodKind::OAuthDevice,
                login_id: "freedas".into(),
                label: "Freedas control plane device login".into(),
                env_vars: Vec::new(),
            });
            out.push(LoginMethodInfo {
                kind: LoginMethodKind::ApiKey,
                login_id: "freedas".into(),
                label: "Freedas API key (FREEDAS_API_KEY)".into(),
                env_vars: env_var_names("freedas"),
            });
        }
        "antigravity" => {
            out.push(LoginMethodInfo {
                kind: LoginMethodKind::OAuthBrowser,
                login_id: "antigravity".into(),
                label: "Antigravity Google OAuth via official `agy acp` (zero stored tokens)"
                    .into(),
                env_vars: Vec::new(),
            });
        }
        _ => {
            if let Some(def) = crate::oauth::find_provider(canonical) {
                let kind = match &def.login {
                    crate::oauth::LoginKind::ApiKey(_) => {
                        if is_local_no_auth_provider(canonical) {
                            LoginMethodKind::LocalNoAuth
                        } else {
                            LoginMethodKind::ApiKey
                        }
                    }
                    crate::oauth::LoginKind::OAuthCode(_) => LoginMethodKind::OAuthBrowser,
                    crate::oauth::LoginKind::DeviceCode(_) => LoginMethodKind::OAuthDevice,
                    crate::oauth::LoginKind::Custom(_) => LoginMethodKind::OAuthBrowser,
                };
                out.push(LoginMethodInfo {
                    kind,
                    login_id: def.id.to_string(),
                    label: def.name.to_string(),
                    env_vars: env_var_names(canonical),
                });
            } else {
                out.push(LoginMethodInfo {
                    kind: LoginMethodKind::ApiKey,
                    login_id: canonical.to_string(),
                    label: format!("{canonical} API key"),
                    env_vars: env_var_names(canonical),
                });
            }
        }
    }
    out
}

/// Zero-allocation summary of available login method kinds for `provider`.
pub fn provider_login_method_summary(provider: &str) -> &'static str {
    let canonical = normalize_provider_id(provider.trim());
    match canonical {
        "openai" => "API key · OAuth browser · device code",
        "openai-codex" => "OAuth browser · device code · API key",
        "anthropic" => "API key · OAuth browser",
        "freedas" => "device code · API key",
        "antigravity" => "OAuth via official agy acp",
        _ => match crate::oauth::find_provider(canonical).map(|d| &d.login) {
            Some(crate::oauth::LoginKind::ApiKey(_)) => {
                if is_local_no_auth_provider(canonical) {
                    "local endpoint"
                } else {
                    "API key"
                }
            }
            Some(crate::oauth::LoginKind::OAuthCode(_) | crate::oauth::LoginKind::Custom(_)) => {
                "OAuth browser"
            }
            Some(crate::oauth::LoginKind::DeviceCode(_)) => "device code",
            None => "API key",
        },
    }
}

/// Build the configured model catalog synchronously without any network calls.
/// Includes `builtin()` entries for active providers and local models (from
/// `<home>/.ollama/models/manifests` when `home` is given, or defaults) for
/// configured `ollama`/`lmstudio`.
pub fn configured_catalog(data_dir: &Path, config: Option<&Config>) -> Vec<ModelInfo> {
    configured_catalog_with_home(data_dir, None, config)
}

/// Same as [`configured_catalog`], also scanning `home/.ollama/models/manifests`
/// when `ollama` is configured and `home` is provided.
pub fn configured_catalog_with_home(
    data_dir: &Path,
    home: Option<&Path>,
    config: Option<&Config>,
) -> Vec<ModelInfo> {
    AuthSnapshot::load(data_dir).configured_catalog_with_home(home, config)
}

/// Same as [`configured_catalog_with_home`], while also preserving custom-provider
/// models from `extra_models` (such as previously used session-history models).
pub fn configured_catalog_with_extras<'a>(
    data_dir: &Path,
    home: Option<&Path>,
    config: Option<&Config>,
    extra_models: impl IntoIterator<Item = &'a str>,
) -> Vec<ModelInfo> {
    AuthSnapshot::load(data_dir).configured_catalog_with_extras(home, config, extra_models)
}

fn push_custom_model_if_active(
    out: &mut Vec<ModelInfo>,
    status: &ActiveAuthStatus,
    cfg: &Config,
    prov: &str,
    raw_model_id: &str,
) {
    let trimmed = raw_model_id.trim();
    if trimmed.is_empty() {
        return;
    }
    let model_id = trimmed
        .strip_prefix(prov)
        .and_then(|rest| rest.strip_prefix('/'))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(trimmed);
    if cfg.provider_enabled(prov)
        && status
            .providers
            .iter()
            .any(|p| p.provider == prov && p.enabled && p.supports_chat && !p.expired)
        && freedas_catalog::get_model_parts(out, prov, model_id).is_none()
    {
        let context_override = cfg
            .providers
            .get(prov)
            .and_then(|p| p.model_context_window)
            .or(cfg.model_context_window);
        out.push(freedas_catalog::model_info_for_discovered_with_context(
            prov,
            model_id,
            context_override,
        ));
    }
}

fn append_configured_custom_models(
    out: &mut Vec<ModelInfo>,
    status: &ActiveAuthStatus,
    config: Option<&Config>,
    extra_models: &[&str],
) {
    let Some(cfg) = config else {
        return;
    };
    for (prov, custom) in &cfg.providers {
        for model_id in &custom.models {
            push_custom_model_if_active(out, status, cfg, prov, model_id);
        }
    }
    for candidate in [cfg.model.as_deref(), cfg.small_model.as_deref()]
        .into_iter()
        .flatten()
        .chain(extra_models.iter().copied())
    {
        let Some((prov, model_id)) = candidate.split_once('/') else {
            continue;
        };
        push_custom_model_if_active(out, status, cfg, prov, model_id);
    }
}

/// Apply `providers.<name>.model_context_window` or top-level `model_context_window`
/// (aliased as `context_limit`) onto matching catalog entries.
pub fn apply_context_window_overrides(models: &mut [ModelInfo], config: Option<&Config>) {
    let Some(cfg) = config else {
        return;
    };
    for m in models {
        let override_ctx = cfg
            .providers
            .get(m.provider.as_ref())
            .and_then(|p| p.model_context_window)
            .or(cfg.model_context_window);
        if let Some(ctx) = override_ctx.filter(|&c| c > 0) {
            m.context = ctx;
            m.max_output = m.max_output.min(ctx);
        }
    }
}

fn configured_catalog_from_status(
    status: &ActiveAuthStatus,
    home: Option<&Path>,
    config: Option<&Config>,
    extra_models: &[&str],
) -> Vec<ModelInfo> {
    #[cfg(debug_assertions)]
    if status
        .providers
        .iter()
        .any(|p| p.provider == "fake" && p.enabled)
    {
        let mut out: Vec<ModelInfo> = freedas_catalog::builtin()
            .iter()
            .filter(|m| config.is_none_or(|c| c.provider_enabled(&m.provider)))
            .cloned()
            .collect();
        append_configured_custom_models(&mut out, status, config, extra_models);
        apply_context_window_overrides(&mut out, config);
        return out;
    }

    let configured_ids: Vec<&str> = status
        .providers
        .iter()
        .filter(|p| p.enabled && p.supports_chat && !p.expired)
        .map(|p| p.provider.as_str())
        .collect();
    let disabled = config
        .map(|c| c.disabled_providers.as_slice())
        .unwrap_or(&[]);
    let extra = if configured_ids.contains(&"ollama") {
        home.map(freedas_catalog::installed_ollama_models_in)
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let mut out = freedas_catalog::catalog_for_configured(&configured_ids, disabled, &extra);
    append_configured_custom_models(&mut out, status, config, extra_models);
    apply_context_window_overrides(&mut out, config);
    out
}

fn has_header_ignore_ascii_case(headers: &BTreeMap<String, String>, target: &str) -> bool {
    crate::has_header_ignore_ascii_case(headers.keys().map(String::as_str), target)
}

async fn fetch_models_endpoint(
    provider_id: &str,
    resolved_base: &str,
    bearer_key: Option<&str>,
    extra_headers: &BTreeMap<String, String>,
    timeout: Duration,
    context_override: Option<u64>,
    wire_api: Option<&str>,
) -> Result<Vec<ModelInfo>, ProviderError> {
    if !endpoint_url_ok(resolved_base) {
        return Err(ProviderError {
            kind: "config".into(),
            status: None,
            message: format!("refusing non-https non-loopback local provider URL: {resolved_base}"),
            retryable: false,
        });
    }
    let timeout = if timeout.is_zero() {
        Duration::from_millis(400)
    } else {
        timeout
    };
    let url = format!("{resolved_base}/models");
    let mut req = http_client().get(&url);
    let is_anthropic = wire_api == Some("anthropic");
    let is_gemini = wire_api == Some("gemini");
    if is_anthropic && !has_header_ignore_ascii_case(extra_headers, "anthropic-version") {
        req = req.header("anthropic-version", "2023-06-01");
    }
    if let Some(key) = bearer_key.map(str::trim).filter(|k| !k.is_empty()) {
        if is_anthropic {
            if key.starts_with("sk-ant-oat") {
                if !has_header_ignore_ascii_case(extra_headers, "authorization") {
                    req = req.bearer_auth(key);
                }
                if !has_header_ignore_ascii_case(extra_headers, "anthropic-beta") {
                    req = req.header("anthropic-beta", "oauth-2025-04-20");
                }
            } else if !has_header_ignore_ascii_case(extra_headers, "x-api-key")
                && !has_header_ignore_ascii_case(extra_headers, "authorization")
            {
                req = req.header("x-api-key", key);
            }
        } else if is_gemini {
            if !has_header_ignore_ascii_case(extra_headers, "x-goog-api-key")
                && !has_header_ignore_ascii_case(extra_headers, "authorization")
            {
                req = req.header("x-goog-api-key", key);
            }
        } else if !has_header_ignore_ascii_case(extra_headers, "authorization") {
            req = req.bearer_auth(key);
        }
    }
    for (name, value) in extra_headers {
        req = req.header(name.as_str(), value.as_str());
    }
    let resp = tokio::time::timeout(timeout, req.send())
        .await
        .map_err(|_| ProviderError {
            kind: "network".into(),
            status: None,
            message: format!("timed out probing {provider_id} models at {url}"),
            retryable: true,
        })?
        .map_err(|e| crate::network_error(&e))?;
    if !resp.status().is_success() {
        let status = resp.status().as_u16();
        let body = crate::credentials::read_text_capped(resp, "models endpoint error")
            .await
            .unwrap_or_default();
        return Err(http_error_for_provider(Some(provider_id), status, &body));
    }
    let body = crate::credentials::read_json_capped(resp, "models endpoint")
        .await
        .map_err(|message| ProviderError {
            kind: "decode".into(),
            status: None,
            message: crate::truncate_body(&message),
            retryable: false,
        })?;
    let mut out = Vec::new();
    if let Some(arr) = body.get("data").and_then(|d| d.as_array()) {
        for row in arr {
            if let Some(id) = row
                .get("id")
                .and_then(|s| s.as_str())
                .filter(|s| !s.is_empty())
            {
                out.push(freedas_catalog::model_info_for_discovered_with_context(
                    provider_id,
                    id,
                    context_override,
                ));
            }
        }
    } else if let Some(arr) = body.get("models").and_then(|d| d.as_array()) {
        for row in arr {
            if let Some(id) = row
                .get("name")
                .or_else(|| row.get("model"))
                .and_then(|s| s.as_str())
                .filter(|s| !s.is_empty())
            {
                out.push(freedas_catalog::model_info_for_discovered_with_context(
                    provider_id,
                    id,
                    context_override,
                ));
            }
        }
    }
    Ok(out)
}

/// On-demand async model discovery for a local OpenAI-compatible server
/// (`ollama`, `lmstudio`, `vllm`, `llama.cpp`, `litellm`). Never called at startup.
pub async fn discover_local_models(
    provider_id: &str,
    base_url: Option<&str>,
    timeout: Duration,
) -> Result<Vec<ModelInfo>, ProviderError> {
    let canonical = normalize_provider_id(provider_id);
    let resolved_base = match base_url.map(str::trim).filter(|u| !u.is_empty()) {
        Some(u) => normalize_v1_base(u),
        None => resolve_local_base_url(canonical).ok_or_else(|| ProviderError {
            kind: "unknown_provider".into(),
            status: None,
            message: format!("provider '{provider_id}' is not a known local model server"),
            retryable: false,
        })?,
    };
    fetch_models_endpoint(
        canonical,
        &resolved_base,
        None,
        &BTreeMap::new(),
        timeout,
        None,
        None,
    )
    .await
}

/// On-demand async model discovery for a configured custom provider
/// (`GET <base_url>/models`) using its configured `env_key`/stored key and headers.
pub async fn discover_custom_models(
    data_dir: &Path,
    provider_id: &str,
    custom: &freedas_core::config::CustomProviderConfig,
    timeout: Duration,
) -> Result<Vec<ModelInfo>, ProviderError> {
    let trimmed = custom.base_url.trim();
    if trimmed.is_empty() {
        return Err(ProviderError {
            kind: "config".into(),
            status: None,
            message: format!("custom provider '{provider_id}' has empty base_url"),
            retryable: false,
        });
    }
    let resolved_base = normalize_v1_base(trimmed);
    let snapshot = AuthSnapshot::load(data_dir);
    let bearer_key = custom
        .env_key
        .as_deref()
        .and_then(|var| std::env::var(var).ok())
        .filter(|v| !v.trim().is_empty())
        .or_else(|| snapshot.credential_key_for(provider_id));
    fetch_models_endpoint(
        provider_id,
        &resolved_base,
        bearer_key.as_deref(),
        &custom.headers,
        timeout,
        custom.model_context_window,
        Some(custom.wire_api.as_str()),
    )
    .await
}

/// On-demand concurrent `/v1/models` lookup across all enabled custom providers
/// in `config.providers`. Unreachable endpoints are skipped without failing the rest.
pub async fn discover_configured_custom_models(
    data_dir: &Path,
    config: &Config,
    timeout: Duration,
) -> Vec<ModelInfo> {
    if config.providers.is_empty() {
        return Vec::new();
    }
    let snapshot = AuthSnapshot::load(data_dir);
    let futs = config
        .providers
        .iter()
        .filter(|(prov, custom)| {
            config.provider_enabled(prov)
                && !custom.base_url.trim().is_empty()
                && endpoint_url_ok(&normalize_v1_base(custom.base_url.trim()))
        })
        .map(|(prov, custom)| {
            let resolved_base = normalize_v1_base(custom.base_url.trim());
            let bearer_key = custom
                .env_key
                .as_deref()
                .and_then(|var| std::env::var(var).ok())
                .filter(|v| !v.trim().is_empty())
                .or_else(|| snapshot.credential_key_for(prov));
            let headers = &custom.headers;
            let context_override = custom.model_context_window.or(config.model_context_window);
            let wire_api = custom.wire_api.as_str();
            async move {
                fetch_models_endpoint(
                    prov,
                    &resolved_base,
                    bearer_key.as_deref(),
                    headers,
                    timeout,
                    context_override,
                    Some(wire_api),
                )
                .await
                .unwrap_or_default()
            }
        });
    let lists = futures::future::join_all(futs).await;
    let mut out = Vec::new();
    for list in lists {
        for model in list {
            if freedas_catalog::get_model_parts(&out, &model.provider, &model.id).is_none() {
                out.push(model);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::credentials::{save_api_key, store};
    use crate::oauth::{OAuthCredentials, store_oauth};
    use std::path::PathBuf;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const TEST_ENV_VARS: &[&str] = &[
        "FREEDAS_TEST_PROVIDER",
        "OPENAI_API_KEY",
        "OPENAI_BASE_URL",
        "OPENAI_CODEX_API_KEY",
        "OPENAI_CODEX_BASE_URL",
        "ANTHROPIC_API_KEY",
        "ANTHROPIC_OAUTH_TOKEN",
        "ANTHROPIC_BASE_URL",
        "GEMINI_API_KEY",
        "GOOGLE_API_KEY",
        "GEMINI_BASE_URL",
        "OPENROUTER_API_KEY",
        "DEEPSEEK_API_KEY",
        "META_MODEL_API_KEY",
        "META_API_KEY",
        "OPENCODE_API_KEY",
        "OPENCODE_GO_API_KEY",
        "OPENCODE_ZEN_API_KEY",
        "OLLAMA_HOST",
        "OLLAMA_API_KEY",
        "LMSTUDIO_BASE_URL",
        "LM_STUDIO_BASE_URL",
        "LMSTUDIO_API_KEY",
        "LM_STUDIO_API_KEY",
        "TAVILY_API_KEY",
        "FREEDAS_API_KEY",
    ];

    fn temp_dir(tag: &str) -> PathBuf {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "freedas-auth-status-{}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            tag
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn empty_state_and_auxiliary_keys_do_not_report_signed_in() {
        let _lock = crate::test_env::LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let env = crate::test_env::EnvGuard::clear(TEST_ENV_VARS);
        let dir = temp_dir("empty");

        let status = active_auth_status(&dir, None);
        assert!(!status.signed_in);
        assert!(status.providers.is_empty());
        assert!(configured_catalog(&dir, None).is_empty());

        // Auxiliary and non-chat keys do not satisfy LLM sign-in.
        store(&dir, "control_url", "http://127.0.0.1:8080").unwrap();
        store(&dir, "mcp-linear", "tok-1234567890").unwrap();
        store(&dir, "github", "ghp_1234567890abcdef").unwrap();
        store(&dir, "relay", "rel-1234567890").unwrap();
        env.set("TAVILY_API_KEY", "tvly-1234567890abcd");

        let status = active_auth_status(&dir, None);
        assert!(!status.signed_in);
        assert_eq!(status.providers.len(), 1);
        assert_eq!(status.providers[0].provider, "tavily");
        assert!(!status.providers[0].supports_chat);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unifies_env_credentials_oauth_local_and_custom_config() {
        let _lock = crate::test_env::LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let env = crate::test_env::EnvGuard::clear(TEST_ENV_VARS);
        let dir = temp_dir("unified");

        env.set("OPENCODE_API_KEY", "sk-opencode-secret-9999");
        env.set("OLLAMA_HOST", "http://127.0.0.1:11434");
        env.set("LMSTUDIO_BASE_URL", "http://127.0.0.1:1234/v1");
        save_api_key(&dir, "openai", "sk-openai-test-1234").unwrap();
        store_oauth(
            &dir,
            "openai-codex",
            &OAuthCredentials {
                access: "eyJhbGciOiJub25lIn0.e30.sig1234".into(),
                refresh: "rt-1234".into(),
                expires: now_ms() + 3_600_000,
                email: Some("dev@example.com".into()),
                ..Default::default()
            },
        )
        .unwrap();

        let mut cfg = Config::default();
        cfg.disabled_providers.push("opencode-go".into());
        cfg.providers.insert(
            "local-vllm".into(),
            freedas_core::config::CustomProviderConfig {
                base_url: "http://127.0.0.1:8000/v1".into(),
                wire_api: "chat".into(),
                env_key: None,
                headers: Default::default(),
                models: Vec::new(),
                model_context_window: None,
            },
        );

        let status = active_auth_status(&dir, Some(&cfg));
        assert!(status.signed_in);
        assert!(is_provider_configured(&dir, Some(&cfg), "openai"));
        assert!(is_provider_configured(&dir, Some(&cfg), "openai-codex"));
        assert!(is_provider_configured(&dir, Some(&cfg), "opencode-zen"));
        assert!(!is_provider_configured(&dir, Some(&cfg), "opencode-go"));
        assert!(is_provider_configured(&dir, Some(&cfg), "ollama"));
        assert!(is_provider_configured(&dir, Some(&cfg), "lmstudio"));
        assert!(is_provider_configured(&dir, Some(&cfg), "lm-studio"));
        assert!(is_provider_configured(&dir, Some(&cfg), "local-vllm"));

        let openai = status
            .providers
            .iter()
            .find(|p| p.provider == "openai")
            .unwrap();
        assert_eq!(openai.masked_preview.as_deref(), Some("sk-***1234"));

        let catalog = configured_catalog(&dir, Some(&cfg));
        assert!(freedas_catalog::get_model(&catalog, "openai/gpt-4o").is_some());
        assert!(freedas_catalog::get_model(&catalog, "openai-codex/gpt-5.3-codex").is_some());
        assert!(freedas_catalog::get_model(&catalog, "opencode-zen/big-pickle").is_some());
        assert!(freedas_catalog::get_model(&catalog, "opencode-go/big-pickle").is_none());
        assert!(catalog.iter().any(|m| m.provider == "ollama"));
        assert!(catalog.iter().any(|m| m.provider == "lmstudio"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn expired_unrefreshable_oauth_is_flagged_as_not_signed_in() {
        let _lock = crate::test_env::LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let _env = crate::test_env::EnvGuard::clear(TEST_ENV_VARS);
        let dir = temp_dir("expired");

        store_oauth(
            &dir,
            "openai-codex",
            &OAuthCredentials {
                access: "expired-tok-123456".into(),
                refresh: String::new(),
                expires: now_ms() - 10_000,
                ..Default::default()
            },
        )
        .unwrap();

        let status = active_auth_status(&dir, None);
        assert!(!status.signed_in);
        assert_eq!(status.providers.len(), 1);
        assert!(status.providers[0].expired);
        assert!(status.providers[0].detail.contains("expired"));
        assert!(configured_catalog(&dir, None).is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn login_methods_and_known_ids_are_consistent() {
        let ids = known_provider_ids();
        assert!(ids.contains(&"openai"));
        assert!(ids.contains(&"openai-codex"));
        assert!(ids.contains(&"opencode-zen"));
        assert!(ids.contains(&"lmstudio"));
        assert!(!ids.contains(&"lm-studio"));

        let openai_methods = provider_login_methods("openai");
        assert!(
            openai_methods
                .iter()
                .any(|m| m.kind == LoginMethodKind::ApiKey)
        );
        assert!(
            openai_methods
                .iter()
                .any(|m| m.kind == LoginMethodKind::OAuthBrowser && m.login_id == "openai-codex")
        );

        let ollama_methods = provider_login_methods("ollama");
        assert_eq!(ollama_methods[0].kind, LoginMethodKind::LocalNoAuth);
    }

    #[tokio::test]
    async fn discover_local_models_parses_openai_and_ollama_shapes() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v1/models"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "data": [{"id": "qwen2.5-coder:7b"}]
            })))
            .mount(&server)
            .await;

        let found =
            discover_local_models("lm-studio", Some(&server.uri()), Duration::from_millis(500))
                .await
                .unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].provider, "lmstudio");
        assert_eq!(found[0].id, "qwen2.5-coder:7b");

        let ollama_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v1/models"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "models": [{"name": "llama3.2"}]
            })))
            .mount(&ollama_server)
            .await;
        let found_ollama = discover_local_models(
            "ollama",
            Some(&ollama_server.uri()),
            Duration::from_millis(500),
        )
        .await
        .unwrap();
        assert_eq!(found_ollama.len(), 1);
        assert_eq!(found_ollama[0].full_id(), "ollama/llama3.2");

        let err = discover_local_models(
            "ollama",
            Some("http://example.com/v1"),
            Duration::from_millis(200),
        )
        .await
        .unwrap_err();
        assert_eq!(err.kind, "config");
    }

    #[test]
    fn auth_snapshot_serves_multiple_providers_without_rereading_disk() {
        let _lock = crate::test_env::LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let _env = crate::test_env::EnvGuard::clear(TEST_ENV_VARS);
        let dir = temp_dir("snapshot-once");

        save_api_key(&dir, "openai", "sk-openai-snap-1234").unwrap();
        save_api_key(&dir, "anthropic", "sk-ant-snap-5678").unwrap();
        store_oauth(
            &dir,
            "openai-codex",
            &OAuthCredentials {
                access: "codex-tok-9999".into(),
                refresh: "rt-1".into(),
                expires: now_ms() + 3_600_000,
                account_id: Some("acct_snap".into()),
                ..Default::default()
            },
        )
        .unwrap();

        let snap = AuthSnapshot::load(&dir);
        // Remove the backing files after loading: every subsequent query must use the snapshot.
        std::fs::remove_dir_all(&dir).unwrap();

        assert!(snap.has_credential_for("openai"));
        assert!(snap.has_credential_for("anthropic"));
        assert!(snap.has_credential_for("openai-codex"));
        assert!(!snap.has_credential_for("google"));
        assert_eq!(
            snap.oauth_account_id("openai-codex").as_deref(),
            Some("acct_snap")
        );
        let status = snap.active_status(None);
        assert!(status.signed_in);
        assert!(snap.is_provider_configured(None, "openai"));
        assert!(snap.is_provider_configured(None, "anthropic"));
        let cat = snap.configured_catalog_with_home(None, None);
        assert!(freedas_catalog::get_model(&cat, "openai/gpt-4o").is_some());
        assert!(
            snap.provider_for_auth("openai", None, "https://freedas.dev", None)
                .is_some()
        );
    }

    #[test]
    fn synthesizes_custom_provider_pinned_and_small_models_in_configured_catalog() {
        let _lock = crate::test_env::LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let _env = crate::test_env::EnvGuard::clear(TEST_ENV_VARS);
        let dir = temp_dir("custom-models");

        let mut cfg = Config {
            model: Some("mockprov/mock-1".into()),
            small_model: Some("mockprov/mock-small".into()),
            ..Default::default()
        };
        cfg.providers.insert(
            "mockprov".into(),
            freedas_core::config::CustomProviderConfig {
                base_url: "http://127.0.0.1:18080/v1".into(),
                wire_api: "chat".into(),
                env_key: None,
                headers: Default::default(),
                models: Vec::new(),
                model_context_window: None,
            },
        );
        // Invalid non-loopback plain HTTP custom provider must not synthesize models.
        cfg.providers.insert(
            "insecureprov".into(),
            freedas_core::config::CustomProviderConfig {
                base_url: "http://example.com/v1".into(),
                wire_api: "chat".into(),
                env_key: None,
                headers: Default::default(),
                models: Vec::new(),
                model_context_window: None,
            },
        );

        let cat = configured_catalog(&dir, Some(&cfg));
        let main_m = freedas_catalog::get_model(&cat, "mockprov/mock-1")
            .expect("custom pinned model synthesized");
        assert!(main_m.routable());
        assert_eq!(main_m.context, 128_000);
        assert!(
            freedas_catalog::get_model(&cat, "mockprov/mock-small").is_some(),
            "custom small_model synthesized"
        );

        // Deduplicates when model == small_model and excludes disabled or invalid custom providers.
        cfg.small_model = Some("mockprov/mock-1".into());
        let dedup_cat = configured_catalog(&dir, Some(&cfg));
        assert_eq!(
            dedup_cat
                .iter()
                .filter(|m| m.provider == "mockprov" && m.id == "mock-1")
                .count(),
            1
        );

        cfg.model = Some("insecureprov/bad-1".into());
        let bad_cat = configured_catalog(&dir, Some(&cfg));
        assert!(freedas_catalog::get_model(&bad_cat, "insecureprov/bad-1").is_none());

        cfg.model = Some("mockprov/mock-1".into());
        cfg.disabled_providers.push("mockprov".into());
        let disabled_cat = configured_catalog(&dir, Some(&cfg));
        assert!(freedas_catalog::get_model(&disabled_cat, "mockprov/mock-1").is_none());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn explicit_custom_models_and_session_history_survive_model_switch() {
        let _lock = crate::test_env::LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let _env = crate::test_env::EnvGuard::clear(TEST_ENV_VARS);
        let dir = temp_dir("custom-explicit-history");

        let mut cfg = Config {
            model: Some("custommock/m2".into()),
            ..Default::default()
        };
        cfg.providers.insert(
            "custommock".into(),
            freedas_core::config::CustomProviderConfig {
                base_url: "http://127.0.0.1:18081/v1".into(),
                wire_api: "chat".into(),
                env_key: None,
                headers: Default::default(),
                models: vec!["m1".into(), "custommock/m2".into(), "m3".into()],
                model_context_window: None,
            },
        );

        let cat = configured_catalog(&dir, Some(&cfg));
        for expected in ["custommock/m1", "custommock/m2", "custommock/m3"] {
            assert!(
                freedas_catalog::get_model(&cat, expected).is_some(),
                "expected {expected} in explicit custom models catalog"
            );
        }
        assert_eq!(cat.iter().filter(|m| m.provider == "custommock").count(), 3);

        // Even when `providers.<name>.models` is absent and user switched from m1 -> m2,
        // passing session history models keeps m1 in the catalog.
        cfg.providers.get_mut("custommock").unwrap().models.clear();
        let without_history = configured_catalog(&dir, Some(&cfg));
        assert!(freedas_catalog::get_model(&without_history, "custommock/m1").is_none());
        assert!(freedas_catalog::get_model(&without_history, "custommock/m2").is_some());

        let with_history = configured_catalog_with_extras(
            &dir,
            None,
            Some(&cfg),
            ["custommock/m1", "custommock/m2", "disabled/nope"],
        );
        assert!(freedas_catalog::get_model(&with_history, "custommock/m1").is_some());
        assert!(freedas_catalog::get_model(&with_history, "custommock/m2").is_some());
        assert!(freedas_catalog::get_model(&with_history, "disabled/nope").is_none());

        // Active built-in providers also retain non-catalog session/config models (e.g. openai/o3).
        crate::credentials::save_api_key(&dir, "openai", "sk-openai-1").unwrap();
        let mut builtin_cfg = Config {
            model: Some("openai/o3".into()),
            ..Default::default()
        };
        let cat_builtin = configured_catalog_with_extras(&dir, None, Some(&builtin_cfg), []);
        let o3 = freedas_catalog::get_model(&cat_builtin, "openai/o3")
            .expect("active builtin provider keeps configured non-catalog reasoning model");
        assert!(o3.reasoning);
        assert!(!o3.variants.is_empty());
        builtin_cfg.model = Some("disabled/nope".into());
        let cat_disabled = configured_catalog_with_extras(&dir, None, Some(&builtin_cfg), []);
        assert!(freedas_catalog::get_model(&cat_disabled, "disabled/nope").is_none());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn discover_custom_models_queries_v1_models_with_headers_and_auth() {
        let dir = temp_dir("discover-custom");
        crate::credentials::save_api_key(&dir, "custommock", "sk-custom-99").unwrap();
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v1/models"))
            .and(wiremock::matchers::header(
                "authorization",
                "Bearer sk-custom-99",
            ))
            .and(wiremock::matchers::header("x-custom-hdr", "yes"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "data": [{"id": "m1"}, {"id": "m2"}]
            })))
            .mount(&server)
            .await;

        let mut headers = BTreeMap::new();
        headers.insert("x-custom-hdr".into(), "yes".into());
        let mut cfg = Config::default();
        cfg.providers.insert(
            "custommock".into(),
            freedas_core::config::CustomProviderConfig {
                base_url: format!("{}/v1", server.uri()),
                wire_api: "chat".into(),
                env_key: None,
                headers,
                models: Vec::new(),
                model_context_window: Some(262_144),
            },
        );
        let found = discover_configured_custom_models(&dir, &cfg, Duration::from_millis(500)).await;
        let ids: Vec<String> = found.iter().map(|m| m.full_id()).collect();
        assert_eq!(ids, vec!["custommock/m1", "custommock/m2"]);
        assert_eq!(found[0].context, 262_144);
        assert_eq!(found[1].context, 262_144);

        // Also propagates into configured_catalog for explicit and top-level overrides.
        cfg.providers.get_mut("custommock").unwrap().models = vec!["m1".into()];
        let cat = configured_catalog(&dir, Some(&cfg));
        assert_eq!(
            freedas_catalog::get_model(&cat, "custommock/m1")
                .unwrap()
                .context,
            262_144
        );
        cfg.providers
            .get_mut("custommock")
            .unwrap()
            .model_context_window = None;
        cfg.model_context_window = Some(300_000);
        let cat_top = configured_catalog(&dir, Some(&cfg));
        assert_eq!(
            freedas_catalog::get_model(&cat_top, "custommock/m1")
                .unwrap()
                .context,
            300_000
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn discover_anthropic_wire_api_custom_models_sends_x_api_key_and_version() {
        let dir = temp_dir("discover-anthropic-custom");
        crate::credentials::save_api_key(&dir, "anthproxy", "sk-ant-proxy-77").unwrap();
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v1/models"))
            .and(wiremock::matchers::header("x-api-key", "sk-ant-proxy-77"))
            .and(wiremock::matchers::header(
                "anthropic-version",
                "2023-06-01",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "data": [{"id": "claude-proxy-sonnet"}]
            })))
            .mount(&server)
            .await;

        let mut cfg = Config {
            model_context_window: Some(250_000),
            ..Default::default()
        };
        cfg.providers.insert(
            "anthproxy".into(),
            freedas_core::config::CustomProviderConfig {
                base_url: format!("{}/v1", server.uri()),
                wire_api: "anthropic".into(),
                env_key: None,
                headers: BTreeMap::new(),
                models: Vec::new(),
                model_context_window: None,
            },
        );
        let found = discover_configured_custom_models(&dir, &cfg, Duration::from_millis(500)).await;
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].full_id(), "anthproxy/claude-proxy-sonnet");
        assert_eq!(found[0].context, 250_000);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn loopback_base_urls_configure_providers_without_api_keys() {
        let _lock = crate::test_env::LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let env = crate::test_env::EnvGuard::clear(TEST_ENV_VARS);
        let dir = temp_dir("loopback-env");

        // Non-loopback URLs without an API key must NOT mark providers usable.
        env.set("OPENAI_BASE_URL", "https://api.example.com/v1");
        env.set("ANTHROPIC_BASE_URL", "http://example.com/v1");
        env.set("OPENAI_CODEX_BASE_URL", "https://codex.example.com");
        env.set("GEMINI_BASE_URL", "https://gemini.example.com/v1beta");
        let non_loop = active_auth_status(&dir, None);
        assert!(!non_loop.signed_in);
        assert!(non_loop.providers.is_empty());

        // Loopback URLs mark OpenAI, Anthropic, Codex, and Gemini usable without API keys.
        env.set("OPENAI_BASE_URL", "http://127.0.0.1:4100/v1");
        env.set("ANTHROPIC_BASE_URL", "http://localhost:4101/v1");
        env.set("OPENAI_CODEX_BASE_URL", "http://127.0.0.1:4102");
        env.set("GEMINI_BASE_URL", "http://[::1]:4103/v1beta");
        let status = active_auth_status(&dir, None);
        assert!(status.signed_in);
        for prov in ["openai", "anthropic", "openai-codex", "google"] {
            assert!(
                is_provider_configured(&dir, None, prov),
                "{prov} should be configured for loopback URL without API key"
            );
        }
        let catalog = configured_catalog(&dir, None);
        assert!(freedas_catalog::get_model(&catalog, "openai/gpt-4o").is_some());
        assert!(freedas_catalog::get_model(&catalog, "anthropic/claude-sonnet-4-5").is_some());
        assert!(freedas_catalog::get_model(&catalog, "openai-codex/gpt-5.3-codex").is_some());
        assert!(catalog.iter().any(|m| m.provider == "google"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn custom_provider_with_unset_env_key_requires_credential_on_non_loopback() {
        let _lock = crate::test_env::LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let env = crate::test_env::EnvGuard::clear(&[
            "FREEDAS_TEST_PROVIDER",
            "FREEDAS_CUSTOM_TEST_KEY",
            "FREEDAS_CUSTOM_LOOPBACK_KEY",
        ]);
        let dir = temp_dir("custom-env-key");

        let mut cfg = Config::default();
        cfg.providers.insert(
            "remote_env".into(),
            freedas_core::config::CustomProviderConfig {
                base_url: "https://api.example.com/v1".into(),
                wire_api: "chat".into(),
                env_key: Some("FREEDAS_CUSTOM_TEST_KEY".into()),
                headers: BTreeMap::new(),
                models: vec!["m-remote".into()],
                model_context_window: None,
            },
        );
        cfg.providers.insert(
            "loopback_env".into(),
            freedas_core::config::CustomProviderConfig {
                base_url: "http://127.0.0.1:18099/v1".into(),
                wire_api: "chat".into(),
                env_key: Some("FREEDAS_CUSTOM_LOOPBACK_KEY".into()),
                headers: BTreeMap::new(),
                models: vec!["m-local".into()],
                model_context_window: None,
            },
        );

        // 1. Unset env_key on non-loopback -> unusable; loopback remains usable without key.
        let status = active_auth_status(&dir, Some(&cfg));
        assert!(!is_provider_configured(&dir, Some(&cfg), "remote_env"));
        assert!(is_provider_configured(&dir, Some(&cfg), "loopback_env"));
        let cat = configured_catalog(&dir, Some(&cfg));
        assert!(freedas_catalog::get_model(&cat, "remote_env/m-remote").is_none());
        assert!(freedas_catalog::get_model(&cat, "loopback_env/m-local").is_some());
        assert!(
            !status.providers.iter().any(|p| p.provider == "remote_env"),
            "unset non-loopback custom provider must not appear usable"
        );

        // 2. Setting env_key makes remote_env usable.
        env.set("FREEDAS_CUSTOM_TEST_KEY", "sk-custom-env-1234");
        assert!(is_provider_configured(&dir, Some(&cfg), "remote_env"));
        let status_env = active_auth_status(&dir, Some(&cfg));
        let remote_status = status_env
            .providers
            .iter()
            .find(|p| p.provider == "remote_env")
            .expect("remote_env should be configured when env_key is set");
        assert_eq!(remote_status.masked_preview.as_deref(), Some("sk-***1234"));
        let cat_env = configured_catalog(&dir, Some(&cfg));
        assert!(freedas_catalog::get_model(&cat_env, "remote_env/m-remote").is_some());

        // 3. Clearing env_key again, storing credential in credentials.json also satisfies auth.
        env.set("FREEDAS_CUSTOM_TEST_KEY", "");
        assert!(!is_provider_configured(&dir, Some(&cfg), "remote_env"));
        save_api_key(&dir, "remote_env", "sk-stored-9876").unwrap();
        assert!(is_provider_configured(&dir, Some(&cfg), "remote_env"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn discover_local_models_rejects_oversized_response() {
        use wiremock::{
            Mock, MockServer, ResponseTemplate,
            matchers::{method, path},
        };
        let server = MockServer::start().await;
        let big = format!(
            "{{\"data\":[],\"pad\":\"{}\"}}",
            "x".repeat(4 * 1024 * 1024 + 128)
        );
        Mock::given(method("GET"))
            .and(path("/v1/models"))
            .respond_with(ResponseTemplate::new(200).set_body_string(big))
            .mount(&server)
            .await;

        let err = discover_local_models("ollama", Some(&server.uri()), Duration::from_secs(5))
            .await
            .unwrap_err();
        assert_eq!(err.kind, "decode");
        assert!(err.message.contains("exceeds"), "unexpected: {err:?}");
    }

    #[tokio::test]
    async fn antigravity_uses_sentinel_without_secrets_and_blocks_raw_http_stream() {
        let dir = temp_dir("antigravity-status");
        assert!(known_provider_ids().contains(&"antigravity"));
        let methods = provider_login_methods("antigravity");
        assert_eq!(methods.len(), 1);
        assert_eq!(methods[0].kind, LoginMethodKind::OAuthBrowser);
        assert!(methods[0].env_vars.is_empty());

        // Raw API keys are refused for consumer Antigravity OAuth.
        assert!(save_api_key(&dir, "antigravity", "sk-bogus").is_err());

        // Linking writes only the non-secret sentinel; arbitrary strings are ignored.
        crate::credentials::store(&dir, "antigravity", "ya29.fake-raw-oauth").unwrap();
        assert!(!is_provider_configured(&dir, None, "antigravity"));

        crate::antigravity::mark_linked(&dir).unwrap();
        assert!(is_provider_configured(&dir, None, "antigravity"));
        let snap = AuthSnapshot::load(&dir);
        assert!(snap.is_antigravity_linked());
        assert!(snap.has_credential_for("antigravity"));
        assert!(snap.api_key_for("antigravity").is_none());
        assert!(snap.credential_key_for("antigravity").is_none());

        let status = active_auth_status(&dir, None);
        let row = status
            .providers
            .iter()
            .find(|p| p.provider == "antigravity")
            .expect("antigravity active status row");
        assert!(row.masked_preview.is_none());
        assert!(row.detail.contains("zero stored tokens"));

        let cat = configured_catalog(&dir, None);
        let agy_models: Vec<_> = cat.iter().filter(|m| m.provider == "antigravity").collect();
        assert!(!agy_models.is_empty());
        assert!(agy_models.iter().all(|m| !m.routable()));

        let provider = snap
            .provider_for_auth(
                "antigravity",
                Some("gemini-4-neon"),
                "http://127.0.0.1:8081/v1",
                None,
            )
            .expect("sentinel provider");
        let err = provider
            .stream(
                crate::ChatRequest {
                    model: crate::ModelRef {
                        provider: "antigravity".into(),
                        id: "gemini-4-neon".into(),
                        variant: None,
                    },
                    system: Vec::new(),
                    messages: Vec::new(),
                    tools: Vec::new(),
                    temperature: None,
                    max_tokens: None,
                    metadata: BTreeMap::new(),
                    output_schema: None,
                },
                tokio_util::sync::CancellationToken::new(),
            )
            .await
            .err()
            .expect("raw stream must fail by policy");
        assert_eq!(err.kind, "auth_policy");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
