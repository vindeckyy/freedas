//! Provider abstraction: normalized chat streaming across providers.

use async_trait::async_trait;
use freedas_core::FreedasError;
use futures::Stream;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::pin::Pin;
use std::time::Duration;

pub type BoxStream = Pin<Box<dyn Stream<Item = Result<ChatEvent, ProviderError>> + Send>>;

#[derive(Debug, Clone)]
pub struct ProviderError {
    pub kind: String,
    pub status: Option<u16>,
    pub message: String,
    pub retryable: bool,
}

impl std::fmt::Display for ProviderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.kind, self.message)
    }
}
impl std::error::Error for ProviderError {}

impl From<ProviderError> for freedas_core::FreedasError {
    fn from(e: ProviderError) -> Self {
        FreedasError::Provider(format!("{}: {}", e.kind, e.message))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelRef {
    pub provider: String,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
}

/// Maximum raw size accepted for one attached image (10 MiB).
pub const MAX_IMAGE_BYTES: u64 = 10 * 1024 * 1024;
/// Maximum number of images carried in one run/step batch.
pub const MAX_IMAGE_COUNT: usize = 8;
/// Maximum combined decoded image payload in one run/step batch (20 MiB).
pub const MAX_TOTAL_IMAGE_BYTES: usize = 20 * 1024 * 1024;

/// Conservative decoded-size estimate for base64 image data.
pub fn image_decoded_size_estimate(img: &ImageInput) -> usize {
    img.data_base64.len() / 4 * 3
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImageInput {
    pub media_type: String,
    pub data_base64: String,
}

/// Read an image file from disk, validate its size and MIME type from magic
/// bytes (with extension fallback), and base64-encode it.
pub fn load_image_file(path: &std::path::Path) -> Result<ImageInput, String> {
    use base64::Engine;
    let meta = std::fs::metadata(path).map_err(|e| format!("cannot stat image: {e}"))?;
    if !meta.is_file() {
        return Err("image path is not a regular file".into());
    }
    if meta.len() > MAX_IMAGE_BYTES {
        return Err(format!(
            "image exceeds {} MiB limit ({} bytes)",
            MAX_IMAGE_BYTES / (1024 * 1024),
            meta.len()
        ));
    }
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read image: {e}"))?;
    if bytes.len() as u64 > MAX_IMAGE_BYTES {
        return Err("image exceeds size limit".into());
    }
    let media_type = sniff_image_mime(&bytes, path)
        .ok_or_else(|| "unsupported image format (expected png, jpeg, webp, or gif)".to_string())?;
    let data_base64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
    Ok(ImageInput {
        media_type: media_type.to_string(),
        data_base64,
    })
}

/// Detect standard vision image MIME types via magic bytes first, then extension.
pub fn sniff_image_mime(bytes: &[u8], path: &std::path::Path) -> Option<&'static str> {
    if bytes.len() >= 8 && bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("image/png");
    }
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("image/jpeg");
    }
    if bytes.len() >= 6 && (bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a")) {
        return Some("image/gif");
    }
    if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        return Some("image/webp");
    }
    match path.extension().and_then(|e| e.to_str()) {
        Some(ext) if ext.eq_ignore_ascii_case("png") => Some("image/png"),
        Some(ext) if ext.eq_ignore_ascii_case("jpg") || ext.eq_ignore_ascii_case("jpeg") => {
            Some("image/jpeg")
        }
        Some(ext) if ext.eq_ignore_ascii_case("gif") => Some("image/gif"),
        Some(ext) if ext.eq_ignore_ascii_case("webp") => Some("image/webp"),
        _ => None,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
    /// Assistant tool calls, in the OpenAI shape.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<ToolCallRef>,
    /// Set on a tool result so OpenAI-compatible APIs can pair it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    /// Optional multimodal image attachments on user messages.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<ImageInput>,
    /// Optional provider-native reasoning items (e.g. OpenAI Responses
    /// `type: "reasoning"` with `encrypted_content`) for multi-step replay.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reasoning_items: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCallRef {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

impl ChatMessage {
    pub fn new(role: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: role.into(),
            content: content.into(),
            tool_calls: Vec::new(),
            tool_call_id: None,
            images: Vec::new(),
            reasoning_items: Vec::new(),
        }
    }

    pub fn with_images(mut self, images: Vec<ImageInput>) -> Self {
        self.images = images;
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolSchema {
    pub name: String,
    pub description: String,
    pub schema: serde_json::Value,
}

#[derive(Debug, Clone)]
pub struct ChatRequest {
    pub model: ModelRef,
    pub system: Vec<String>,
    pub messages: Vec<ChatMessage>,
    pub tools: Vec<ToolSchema>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
    pub metadata: std::collections::BTreeMap<String, String>,
    /// Optional JSON Schema enforcing structured final output.
    pub output_schema: Option<serde_json::Value>,
}

#[derive(Debug, Clone)]
pub enum ChatEvent {
    Start,
    TextDelta(String),
    ReasoningDelta(String),
    ReasoningItem(serde_json::Value),
    ToolCallStart {
        id: String,
        name: String,
    },
    ToolCallArgsDelta {
        id: String,
        delta: String,
    },
    ToolCallEnd {
        id: String,
        args: serde_json::Value,
    },
    Usage {
        input: u64,
        output: u64,
        cache_read: u64,
        cache_write: u64,
        cost: f64,
        estimated: bool,
    },
    Finish {
        reason: String,
    },
    Error(ProviderError),
}

#[derive(Debug, Clone)]
pub enum AuthMethod {
    ApiKey,
    OAuthDevice,
    OAuthBrowser,
    Command,
    Env,
}

#[async_trait]
pub trait Provider: Send + Sync {
    fn id(&self) -> &str;
    async fn models(&self) -> Result<Vec<String>, ProviderError>;
    async fn stream(
        &self,
        request: ChatRequest,
        cancel: tokio_util::sync::CancellationToken,
    ) -> Result<BoxStream, ProviderError>;
}

/// OpenAI-compatible provider dispatch table: `(id, default_base_url, optional_base_url_env)`.
const COMPAT_PROVIDERS: &[(&str, &str, Option<&str>)] = &[
    ("openrouter", "https://openrouter.ai/api/v1", None),
    ("deepseek", "https://api.deepseek.com/v1", None),
    ("meta", "https://api.meta.ai/v1", None),
    ("xai", "https://api.x.ai/v1", None),
    ("xai-oauth", "https://api.x.ai/v1", None),
    ("mistral", "https://api.mistral.ai/v1", None),
    ("cerebras", "https://api.cerebras.ai/v1", None),
    ("fireworks", "https://api.fireworks.ai/inference/v1", None),
    ("firepass", "https://api.fireworks.ai/inference/v1", None),
    ("together", "https://api.together.xyz/v1", None),
    ("deepinfra", "https://api.deepinfra.com/v1/openai", None),
    ("nvidia", "https://integrate.api.nvidia.com/v1", None),
    ("sambanova", "https://api.sambanova.ai/v1", None),
    ("siliconflow", "https://api.siliconflow.com/v1", None),
    ("siliconflow-cn", "https://api.siliconflow.cn/v1", None),
    (
        "moonshot",
        "https://api.moonshot.ai/v1",
        Some("MOONSHOT_BASE_URL"),
    ),
    ("baseten", "https://inference.baseten.co/v1", None),
    ("novita", "https://api.novita.ai/openai/v1", None),
    ("huggingface", "https://router.huggingface.co/v1", None),
    ("inception", "https://api.inceptionlabs.ai/v1", None),
    ("stepfun", "https://api.stepfun.ai/v1", None),
    ("venice", "https://api.venice.ai/api/v1", None),
    ("zai", "https://api.z.ai/api/coding/paas/v4", None),
    (
        "zai-coding-plan",
        "https://api.z.ai/api/coding/paas/v4",
        None,
    ),
    (
        "zhipu-coding-plan",
        "https://open.bigmodel.cn/api/coding/paas/v4",
        None,
    ),
    ("qwen-portal", "https://portal.qwen.ai/v1", None),
    ("sakana", "https://api.sakana.ai/v1", None),
    ("zenmux", "https://zenmux.ai/api/v1", None),
    ("scaleway", "https://api.scaleway.ai/v1", None),
    ("nanogpt", "https://nano-gpt.com/api/v1", None),
    ("modular", "https://api.modular.com/v1", None),
    ("gmi-cloud", "https://api.gmi-serving.com/v1", None),
    ("helmcode", "https://api.helmcode.com/v1", None),
    ("abliteration", "https://api.abliteration.ai/v1", None),
    ("aiand", "https://api.aiand.com/v1", None),
    ("coralbricks", "https://inference.coralbricks.ai/v1", None),
    ("coreweave", "https://api.inference.wandb.ai/v1", None),
    (
        "otari",
        "https://api.otari.ai/api/v1",
        Some("OTARI_BASE_URL"),
    ),
    ("qianfan", "https://qianfan.baidubce.com/v2", None),
    ("synthetic", "https://api.synthetic.new/openai/v1", None),
    (
        "typesafe",
        "https://api.typesafe.ai/v1",
        Some("TYPESAFE_BASE_URL"),
    ),
    ("wafer-serverless", "https://pass.wafer.ai/v1", None),
    ("yolo-auto", "https://yolo-auto.com/v1", None),
    (
        "xiaomi-token-plan-ams",
        "https://token-plan-ams.xiaomimimo.com/v1",
        None,
    ),
    (
        "xiaomi-token-plan-cn",
        "https://token-plan-cn.xiaomimimo.com/v1",
        None,
    ),
    (
        "xiaomi-token-plan-sgp",
        "https://token-plan-sgp.xiaomimimo.com/v1",
        None,
    ),
    ("devin", "https://api.devin.ai/v1", None),
];

/// Anthropic-messages compatible providers: `(id, base_url)`.
const ANTHROPIC_COMPAT_PROVIDERS: &[(&str, &str)] = &[
    ("minimax-code", "https://api.minimax.io/anthropic/v1"),
    ("minimax-code-cn", "https://api.minimaxi.com/anthropic/v1"),
    ("umans", "https://api.code.umans.ai/v1"),
];

/// Build a provider from an already-resolved key. Extracted from session
/// `provider_for` so callers can refresh once on auth failure and rebuild
/// without duplicating the match: resolve with `oauth::credential_key_for`,
/// on `auth` error call `oauth::access_token_for` once, then rebuild here
/// and retry the stream once.
pub fn provider_with_key(
    provider_id: &str,
    key: Option<String>,
    gateway_base: &str,
) -> Option<std::sync::Arc<dyn Provider>> {
    provider_for_config(provider_id, key, gateway_base, None)
}

/// Build a provider from an already-resolved key plus optional custom provider
/// config (`config.providers.<id>`). Rejects non-HTTPS non-loopback endpoints.
pub fn provider_for_config(
    provider_id: &str,
    key: Option<String>,
    gateway_base: &str,
    custom: Option<&freedas_core::config::CustomProviderConfig>,
) -> Option<std::sync::Arc<dyn Provider>> {
    provider_for_model_config_inner(provider_id, None, key, None, gateway_base, custom)
}

/// Model-aware provider builder: routes `openai` Codex models (`*codex*`) and
/// `openai-codex` automatically through the OpenAI Responses API while keeping
/// full compatibility with `provider_for_config`.
pub fn provider_for_model_config(
    provider_id: &str,
    model_id: &str,
    key: Option<String>,
    gateway_base: &str,
    custom: Option<&freedas_core::config::CustomProviderConfig>,
) -> Option<std::sync::Arc<dyn Provider>> {
    provider_for_model_config_inner(provider_id, Some(model_id), key, None, gateway_base, custom)
}

/// Resolve credentials (env, `credentials.json`, `oauth.json`, and custom config)
/// and construct a [`Provider`] in one step (single-read snapshot).
pub fn provider_for_auth(
    data_dir: &std::path::Path,
    provider_id: &str,
    model_id: Option<&str>,
    gateway_base: &str,
    custom: Option<&freedas_core::config::CustomProviderConfig>,
) -> Option<std::sync::Arc<dyn Provider>> {
    AuthSnapshot::load(data_dir).provider_for_auth(provider_id, model_id, gateway_base, custom)
}

impl AuthSnapshot {
    /// Construct a [`Provider`] from this snapshot without re-reading credential files.
    pub fn provider_for_auth(
        &self,
        provider_id: &str,
        model_id: Option<&str>,
        gateway_base: &str,
        custom: Option<&freedas_core::config::CustomProviderConfig>,
    ) -> Option<std::sync::Arc<dyn Provider>> {
        let canonical = credentials::normalize_provider_id(provider_id);
        let mut key = self.credential_key_for(provider_id);
        if key.is_none() && canonical == "openai-codex" {
            key = self.api_key_for("openai");
        }
        let account_id = if canonical == "openai-codex" {
            self.oauth_account_id("openai-codex")
        } else {
            None
        };
        provider_for_model_config_inner(
            provider_id,
            model_id,
            key,
            account_id,
            gateway_base,
            custom,
        )
    }
}

fn provider_for_model_config_inner(
    provider_id: &str,
    model_id: Option<&str>,
    key: Option<String>,
    account_id: Option<String>,
    gateway_base: &str,
    custom: Option<&freedas_core::config::CustomProviderConfig>,
) -> Option<std::sync::Arc<dyn Provider>> {
    if let Some(cfg) = custom
        && !cfg.base_url.trim().is_empty()
    {
        if !endpoint_url_ok(&cfg.base_url) {
            return None;
        }
        let env_var = cfg
            .env_key
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty());
        let resolved_key = env_var
            .and_then(|var| std::env::var(var).ok())
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .or(key);
        let require_key = env_var.is_some() && !is_loopback_url(&cfg.base_url);
        let extra_headers: Vec<(String, String)> = cfg
            .headers
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        if cfg.wire_api == "responses" {
            let client = responses::OpenAiResponses::new(&cfg.base_url, resolved_key)
                .with_extra_headers(extra_headers);
            return Some(std::sync::Arc::new(if require_key {
                client.with_required_auth_env(provider_id, env_var)
            } else {
                client
            }));
        }
        if cfg.wire_api == "anthropic" {
            let mut client = anthropic::Anthropic::with_base_url(&cfg.base_url, resolved_key)
                .with_provider_auth_env(provider_id, env_var, require_key);
            client.headers = extra_headers;
            return Some(std::sync::Arc::new(client));
        }
        if cfg.wire_api == "gemini" {
            let mut client = gemini::Gemini::with_base_url(&cfg.base_url, resolved_key)
                .with_provider_auth_env(provider_id, env_var, require_key);
            client.headers = extra_headers;
            return Some(std::sync::Arc::new(client));
        }
        let mut client = openai_compatible::OpenAiCompatible::new(&cfg.base_url, resolved_key)
            .with_provider_auth(provider_id, require_key)
            .with_env_key_hint(env_var);
        client.headers = extra_headers;
        return Some(std::sync::Arc::new(client));
    }
    let canonical = credentials::normalize_provider_id(provider_id);
    match canonical {
        "anthropic" => {
            let base =
                resolve_env_compat_base("ANTHROPIC_BASE_URL", "https://api.anthropic.com/v1")?;
            let require_key = !is_loopback_url(&base);
            Some(std::sync::Arc::new(
                anthropic::Anthropic::with_base_url(&base, key).with_required_auth(require_key),
            ))
        }
        "google" => {
            let base = resolve_env_compat_base(
                "GEMINI_BASE_URL",
                "https://generativelanguage.googleapis.com/v1beta",
            )?;
            let require_key = !is_loopback_url(&base);
            Some(std::sync::Arc::new(
                gemini::Gemini::with_base_url(&base, key).with_required_auth(require_key),
            ))
        }
        "antigravity" => Some(std::sync::Arc::new(antigravity::AntigravityAcpProvider)),
        #[cfg(debug_assertions)]
        "fake" => Some(std::sync::Arc::new(fake::FakeProvider)),
        "opencode-go" => Some(std::sync::Arc::new(
            openai_compatible::OpenAiCompatible::opencode(
                "https://opencode.ai/inference/go/v1",
                key,
            )
            .with_provider_auth("opencode-go", true),
        )),
        "opencode-zen" => Some(std::sync::Arc::new(
            openai_compatible::OpenAiCompatible::opencode("https://opencode.ai/zen/v1", key)
                .with_provider_auth("opencode-zen", true),
        )),
        "openai" => {
            let base = resolve_env_compat_base("OPENAI_BASE_URL", "https://api.openai.com/v1")?;
            let env_responses = std::env::var("FREEDAS_OPENAI_WIRE_API")
                .map(|v| v.eq_ignore_ascii_case("responses"))
                .unwrap_or(false);
            let codex_model =
                model_id.is_some_and(|id| freedas_core::contains_ascii_ci(id, "codex"));
            if env_responses || codex_model {
                let client = responses::OpenAiResponses::new(&base, key);
                Some(std::sync::Arc::new(if is_loopback_url(&base) {
                    client
                } else {
                    client.with_required_auth("openai")
                }))
            } else {
                let require_key = !is_loopback_url(&base);
                Some(std::sync::Arc::new(
                    openai_compatible::OpenAiCompatible::new(&base, key)
                        .with_provider_auth("openai", require_key),
                ))
            }
        }
        "openai-responses" => {
            let base = resolve_env_compat_base("OPENAI_BASE_URL", "https://api.openai.com/v1")?;
            let client = responses::OpenAiResponses::new(&base, key);
            Some(std::sync::Arc::new(if is_loopback_url(&base) {
                client
            } else {
                client.with_required_auth("openai")
            }))
        }
        "openai-codex" => {
            let env_base = match std::env::var("OPENAI_CODEX_BASE_URL") {
                Ok(raw) => {
                    let trimmed = raw.trim().trim_end_matches('/');
                    if trimmed.is_empty() {
                        None
                    } else if !endpoint_url_ok(trimmed) {
                        return None;
                    } else {
                        Some(trimmed.to_string())
                    }
                }
                Err(_) => None,
            };
            let is_api_key = key.as_deref().is_some_and(|k| k.trim().starts_with("sk-"));
            if is_api_key {
                let base = env_base.unwrap_or_else(|| "https://api.openai.com/v1".into());
                let client = responses::OpenAiResponses::new(&base, key);
                Some(std::sync::Arc::new(if is_loopback_url(&base) {
                    client
                } else {
                    client.with_required_auth("openai-codex")
                }))
            } else {
                let base =
                    env_base.unwrap_or_else(|| "https://chatgpt.com/backend-api/codex".into());
                Some(std::sync::Arc::new(
                    responses::OpenAiResponses::chatgpt_codex(&base, key, account_id),
                ))
            }
        }
        "ollama" | "lmstudio" | "vllm" | "llama.cpp" | "litellm" => {
            let base = auth_status::resolve_local_base_url(canonical)?;
            Some(std::sync::Arc::new(
                openai_compatible::OpenAiCompatible::new(&base, key)
                    .with_provider_auth(canonical, false),
            ))
        }
        "freedas" => Some(std::sync::Arc::new(
            openai_compatible::OpenAiCompatible::new(gateway_base, key)
                .with_provider_auth("freedas", false),
        )),
        other => {
            if let Some(&(id, default_base, env_override)) =
                COMPAT_PROVIDERS.iter().find(|&&(id, _, _)| id == other)
            {
                let base = env_override
                    .and_then(|var| std::env::var(var).ok())
                    .map(|v| v.trim().trim_end_matches('/').to_string())
                    .filter(|v| !v.is_empty() && endpoint_url_ok(v))
                    .unwrap_or_else(|| default_base.to_string());
                return Some(std::sync::Arc::new(
                    openai_compatible::OpenAiCompatible::new(&base, key)
                        .with_provider_auth(id, true),
                ));
            }
            if let Some(&(_id, base)) = ANTHROPIC_COMPAT_PROVIDERS
                .iter()
                .find(|&&(id, _)| id == other)
            {
                return Some(std::sync::Arc::new(anthropic::Anthropic::with_base_url(
                    base, key,
                )));
            }
            None
        }
    }
}
/// Shared client: connect and idle timeouts keep a stalled provider from
/// hanging a step forever, and redirect policy blocks cross-host and
/// HTTPS-to-HTTP downgrade redirects so API keys and custom auth headers
/// (`x-api-key`, `x-goog-api-key`) cannot leak via 302 responses.
pub fn http_client() -> reqwest::Client {
    static CLIENT: std::sync::LazyLock<reqwest::Client> = std::sync::LazyLock::new(|| {
        let policy = reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() >= 5 {
                return attempt.stop();
            }
            let url = attempt.url();
            if !matches!(url.scheme(), "http" | "https") {
                return attempt.stop();
            }
            let first = attempt.previous().first();
            if first.is_some_and(|u| u.scheme() == "https") && url.scheme() != "https" {
                return attempt.stop();
            }
            if url.host_str() != first.and_then(|u| u.host_str()) {
                return attempt.stop();
            }
            attempt.follow()
        });
        reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(30))
            .read_timeout(Duration::from_secs(300))
            .redirect(policy)
            .build()
            .expect("build reqwest client")
    });
    CLIENT.clone()
}

const MAX_ERROR_BODY: usize = 2048;

/// Raw provider bodies land in user-visible errors; cap them and take the
/// secrets out. A provider that echoes the request (or the key it was
/// given) in its error body must not put it in the transcript.
pub fn truncate_body(body: &str) -> String {
    let redacted = freedas_core::redact::redact(body);
    if redacted.len() <= MAX_ERROR_BODY {
        return redacted;
    }
    let mut end = MAX_ERROR_BODY;
    while !redacted.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}… [truncated {} bytes]", &redacted[..end], redacted.len())
}

/// Statuses worth another attempt. Auth and context overflow never are.
pub fn retryable_status(status: u16) -> bool {
    matches!(status, 408 | 429 | 500 | 502 | 503 | 504 | 529)
}

/// Actionable auth remediation text naming both env vars and `freedas login` commands.
pub fn auth_remediation_hint(provider_id: &str) -> String {
    let canonical = credentials::normalize_provider_id(provider_id);
    if canonical == "freedas" {
        return "Run `freedas login freedas` (or `freedas providers login freedas`) or set FREEDAS_API_KEY.".into();
    }
    if canonical == "openai-codex" {
        return "Run `freedas login openai-codex` (or `freedas providers login openai-codex`), or set OPENAI_CODEX_API_KEY / OPENAI_API_KEY.".into();
    }
    if canonical == "antigravity" {
        return "Run `freedas login antigravity` (or `freedas providers login antigravity`) to authenticate via official `agy acp` (zero tokens copied).".into();
    }
    let envs = credentials::env_var_names(canonical);
    let env_hint = match envs.as_slice() {
        [] => String::new(),
        [only] => format!("Export {only} or "),
        [first, second, ..] => format!("Export {first} (or {second}) or "),
    };
    format!("{env_hint}run `freedas login {canonical}` (or `freedas providers login {canonical}`).")
}

/// Concise missing-credential error naming the exact env var and login command.
pub fn missing_auth_message(provider_id: &str) -> String {
    let canonical = credentials::normalize_provider_id(provider_id);
    if canonical == "openai-codex" || canonical == "freedas" {
        return format!(
            "{canonical} credential is not set. {}",
            auth_remediation_hint(canonical)
        );
    }
    let primary_env = credentials::env_var_names(canonical)
        .into_iter()
        .next()
        .unwrap_or_else(|| {
            format!(
                "{}_API_KEY",
                canonical.to_uppercase().replace(['-', '.'], "_")
            )
        });
    format!(
        "{primary_env} is not set. {}",
        auth_remediation_hint(canonical)
    )
}

/// Concise missing-credential error for a custom provider declaring `env_key`.
pub fn missing_custom_auth_message(provider_id: &str, env_key: &str) -> String {
    let var = env_key.trim();
    if var.is_empty() {
        return missing_auth_message(provider_id);
    }
    format!(
        "{var} is not set for provider `{provider_id}`. Export {var} or run `freedas login {provider_id}` (or `freedas providers login {provider_id}`)."
    )
}

pub(crate) fn missing_auth_message_for(provider_id: &str, env_key: Option<&str>) -> String {
    match env_key.map(str::trim).filter(|v| !v.is_empty()) {
        Some(var) => missing_custom_auth_message(provider_id, var),
        None => missing_auth_message(provider_id),
    }
}

pub fn http_error(status: u16, body: &str) -> ProviderError {
    http_error_for_provider(None, status, body)
}

pub(crate) fn is_context_overflow_message(msg: &str) -> bool {
    const PATTERNS: &[&str] = &[
        "context_length_exceeded",
        "maximum context length",
        "context_window_exceeded",
        "exceeds the maximum number of tokens",
        "prompt is too long",
        "input is too long",
    ];
    PATTERNS
        .iter()
        .any(|p| freedas_core::contains_ascii_ci(msg, p))
}

pub fn http_error_for_provider(
    provider_id: Option<&str>,
    status: u16,
    body: &str,
) -> ProviderError {
    let kind = if is_context_overflow_message(body) {
        "context_overflow"
    } else if status == 401
        || status == 403
        || freedas_core::contains_ascii_ci(body, "api key not valid")
        || freedas_core::contains_ascii_ci(body, "api_key_invalid")
    {
        "auth"
    } else if status == 429 {
        "rate_limit"
    } else {
        "http"
    };
    let sanitized = truncate_body(body);
    let message = if kind == "auth" {
        let hint = match provider_id {
            Some(id) => auth_remediation_hint(id),
            None => "Check your API key env var (e.g. OPENAI_API_KEY, ANTHROPIC_API_KEY, GEMINI_API_KEY) or run `freedas login <provider>` (or `freedas providers login`).".into(),
        };
        if sanitized.trim().is_empty() {
            format!("HTTP {status} unauthorized. {hint}")
        } else {
            format!("{sanitized} ({hint})")
        }
    } else {
        sanitized
    };
    ProviderError {
        kind: kind.into(),
        status: Some(status),
        message,
        retryable: kind != "context_overflow" && kind != "auth" && retryable_status(status),
    }
}

fn cancelled_error() -> ProviderError {
    ProviderError {
        kind: "cancelled".into(),
        status: None,
        message: "request cancelled".into(),
        retryable: false,
    }
}

pub(crate) fn network_error(e: &reqwest::Error) -> ProviderError {
    let mut message = e.to_string();
    if let Some(url) = e.url() {
        let mut sanitized = url.clone();
        sanitized.set_query(None);
        message = message.replace(url.as_str(), sanitized.as_str());
    }
    ProviderError {
        kind: "network".into(),
        status: None,
        message: truncate_body(&message),
        retryable: true,
    }
}

fn retry_after(resp: &reqwest::Response) -> Option<Duration> {
    let value = resp
        .headers()
        .get(reqwest::header::RETRY_AFTER)?
        .to_str()
        .ok()?;
    let trimmed = value.trim();
    if let Ok(secs) = trimmed.parse::<f64>() {
        if !secs.is_finite() {
            return None;
        }
        return Some(Duration::from_secs_f64(secs.max(0.0)));
    }
    // HTTP-date form (IMF-fixdate, e.g. `Wed, 21 Oct 2015 07:28:00 GMT`).
    parse_http_date_delay(trimmed)
}

fn parse_http_date_delay(value: &str) -> Option<Duration> {
    // Minimal IMF-fixdate parser; no new deps. Returns clamped delay.
    let s = value.strip_suffix("GMT")?.trim();
    let s = s.split_once(',')?.1.trim();
    let mut it = s.split_whitespace();
    let day: i64 = it.next()?.parse().ok()?;
    let mon = match it.next()? {
        "Jan" => 1,
        "Feb" => 2,
        "Mar" => 3,
        "Apr" => 4,
        "May" => 5,
        "Jun" => 6,
        "Jul" => 7,
        "Aug" => 8,
        "Sep" => 9,
        "Oct" => 10,
        "Nov" => 11,
        "Dec" => 12,
        _ => return None,
    };
    let year: i64 = it.next()?.parse().ok()?;
    let hms = it.next()?;
    if it.next().is_some() {
        return None;
    }
    let mut hms_it = hms.split(':');
    let hh: i64 = hms_it.next()?.parse().ok()?;
    let mm: i64 = hms_it.next()?.parse().ok()?;
    let ss: i64 = hms_it.next()?.parse().ok()?;
    if hms_it.next().is_some() {
        return None;
    }
    let days = days_from_civil(year, mon, day)?;
    let target = days * 86_400 + hh * 3600 + mm * 60 + ss;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(target);
    let delay = (target - now).max(0);
    Some(Duration::from_secs(delay as u64))
}

fn days_from_civil(y: i64, m: i64, d: i64) -> Option<i64> {
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = (m + 9).rem_euclid(12);
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}

/// Full-jitter backoff: uniform in `[0, min(8s, 500ms * 2^attempt)]`.
fn jitter_delay(attempt: u32) -> Duration {
    let cap = 500u64
        .saturating_mul(1u64 << (attempt.saturating_sub(1)).min(4))
        .min(8_000);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as u64)
        .unwrap_or(0);
    // Mix attempt + pid so concurrent retries do not correlate.
    let pid = std::process::id() as u64;
    let mut x = nanos
        .wrapping_add((attempt as u64).wrapping_mul(0x9E3779B97F4A7C15))
        .wrapping_add(pid.wrapping_mul(0xBF58476D1CE4E5B9))
        .wrapping_add(0x9E3779B97F4A7C15);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58476D1CE4E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D049BB133111EB);
    x ^= x >> 31;
    Duration::from_millis(x % (cap + 1))
}

/// Send one request with bounded retries: 5 attempts, full jitter, honoring
/// `Retry-After` up to `MAX_HONORED_RETRY_SECS`. A longer server ask (a
/// monthly quota reset, not a rate limit) fails fast with the real error
/// instead of sleeping through it. `ContextOverflow` and auth failures are
/// returned at once.
pub(crate) async fn send_with_retry_for(
    cancel: &tokio_util::sync::CancellationToken,
    provider_id: Option<&str>,
    build: impl Fn() -> reqwest::RequestBuilder,
) -> Result<reqwest::Response, ProviderError> {
    const MAX_ATTEMPTS: u32 = 5;
    /// Longest `Retry-After` worth honoring; larger values are quota resets,
    /// not rate limits, and waiting them out would hang the session.
    const MAX_HONORED_RETRY: std::time::Duration = std::time::Duration::from_secs(60);
    let mut attempt = 0;
    loop {
        attempt += 1;
        if cancel.is_cancelled() {
            return Err(cancelled_error());
        }
        let mut retry_at = None;
        let error = tokio::select! {
            // A cancelled run must not wait for a request that is already in
            // flight: the socket would stay open until the read timeout.
            _ = cancel.cancelled() => return Err(cancelled_error()),
            resp = build().send() => match resp {
                Ok(resp) if resp.status().is_success() => return Ok(resp),
                Ok(resp) => {
                    retry_at = retry_after(&resp);
                    let status = resp.status().as_u16();
                    let body = crate::credentials::read_text_capped(resp, "error response")
                        .await
                        .unwrap_or_else(|e| e);
                    http_error_for_provider(provider_id, status, &body)
                }
                Err(e) => network_error(&e),
            },
        };
        if !error.retryable || attempt >= MAX_ATTEMPTS {
            return Err(error);
        }
        // A hopeless wait (monthly quota, not a rate limit) fails fast with
        // the server's message instead of sleeping through it.
        let delay = match retry_at {
            Some(d) if d > MAX_HONORED_RETRY => return Err(error),
            Some(d) => d,
            None => jitter_delay(attempt),
        };
        tokio::select! {
            _ = tokio::time::sleep(delay) => {}
            _ = cancel.cancelled() => return Err(cancelled_error()),
        }
    }
}

fn estimate_input_tokens(request: &ChatRequest) -> u64 {
    let chars: usize = request.system.iter().map(|s| s.len()).sum::<usize>()
        + request
            .messages
            .iter()
            .map(|m| {
                m.content.len()
                    + m.tool_calls
                        .iter()
                        .map(|c| c.arguments.len())
                        .sum::<usize>()
            })
            .sum::<usize>();
    (chars as u64).div_ceil(4)
}

/// Cost from the bundled catalog; unknown models report zero rather than a
/// fabricated number. The match is on `provider/id` only — an id-only
/// fallback would attribute one provider's spend to a same-named model
/// elsewhere.
pub(crate) fn usage_cost(
    model: &ModelRef,
    input: u64,
    output: u64,
    cache_read: u64,
    cache_write: u64,
) -> f64 {
    // The catalog is borrowed and matched without string allocation on every
    // provider response.
    let Some(info) =
        freedas_catalog::get_model_parts(freedas_catalog::builtin(), &model.provider, &model.id)
    else {
        return 0.0;
    };
    info.usage_cost(input, cache_read, cache_write, output)
}

pub fn is_loopback_url(url: &str) -> bool {
    reqwest::Url::parse(url).ok().is_some_and(|u| {
        matches!(u.scheme(), "http" | "https")
            && u.username().is_empty()
            && u.password().is_none()
            && u.host_str().is_some_and(|h| {
                h.eq_ignore_ascii_case("localhost")
                    || h.strip_prefix('[')
                        .and_then(|s| s.strip_suffix(']'))
                        .unwrap_or(h)
                        .parse::<std::net::IpAddr>()
                        .is_ok_and(|ip| ip.is_loopback())
            })
    })
}

/// Strictly validate an explicit URL (must use `https://` without userinfo, or
/// verified loopback `http://` for local dev servers/mocks).
pub fn strict_endpoint_url_ok(url: &str) -> bool {
    let Ok(u) = reqwest::Url::parse(url) else {
        return false;
    };
    if !u.username().is_empty() || u.password().is_some() {
        return false;
    }
    if u.scheme() == "https" && u.host_str().is_some() {
        return true;
    }
    is_loopback_url(url)
}

/// Resolved endpoint URLs must be `https://`, except `http://` loopback for
/// local dev servers and mocks (matching oauth's `check_endpoint_url`). Values
/// without a `://` scheme marker pass through only when they look like bare
/// hosts (no scheme-like `:` or leading `-`).
pub fn endpoint_url_ok(url: &str) -> bool {
    if !url.contains("://") {
        let trimmed = url.trim();
        return !trimmed.is_empty() && !trimmed.contains(':') && !trimmed.starts_with('-');
    }
    strict_endpoint_url_ok(url)
}

/// Normalize a gateway base so `FREEDAS_GATEWAY_URL=https://host` and
/// `.../v1` both reach the same endpoints.
pub fn normalize_v1_base(url: &str) -> String {
    let url = url.trim_end_matches('/');
    if url.ends_with("/v1") || url.contains("/v1/") {
        url.to_string()
    } else {
        format!("{url}/v1")
    }
}

fn has_explicit_version_path(url: &str) -> bool {
    let after_scheme = url.split_once("://").map(|(_, rest)| rest).unwrap_or(url);
    let Some((_, path)) = after_scheme.split_once('/') else {
        return false;
    };
    let last = path.rsplit('/').next().unwrap_or("");
    let Some(rest) = last.strip_prefix('v') else {
        return false;
    };
    let digit_end = rest
        .bytes()
        .position(|b| !b.is_ascii_digit())
        .unwrap_or(rest.len());
    if digit_end == 0 {
        return false;
    }
    let tail = &rest[digit_end..];
    if tail.is_empty() {
        return true;
    }
    let suffix = tail
        .strip_prefix("alpha")
        .or_else(|| tail.strip_prefix("beta"));
    suffix.is_some_and(|s| s.bytes().all(|b| b.is_ascii_digit()))
}

pub(crate) fn normalize_openai_compat_base(url: &str) -> String {
    let trimmed = url.trim_end_matches('/');
    if has_explicit_version_path(trimmed) {
        trimmed.to_string()
    } else {
        normalize_v1_base(trimmed)
    }
}

fn resolve_env_base_with(
    env_var: &str,
    default_base: &str,
    normalize: fn(&str) -> String,
) -> Option<String> {
    let Ok(raw) = std::env::var(env_var) else {
        return Some(default_base.to_string());
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Some(default_base.to_string());
    }
    let normalized = normalize(trimmed);
    if !endpoint_url_ok(&normalized) {
        return None;
    }
    Some(normalized)
}

fn resolve_env_compat_base(env_var: &str, default_base: &str) -> Option<String> {
    resolve_env_base_with(env_var, default_base, normalize_openai_compat_base)
}

pub(crate) fn has_header_ignore_ascii_case<'a>(
    names: impl IntoIterator<Item = &'a str>,
    target: &str,
) -> bool {
    names.into_iter().any(|k| k.eq_ignore_ascii_case(target))
}

/// True for OpenAI reasoning and GPT-5 family models on Chat Completions
/// (`o1*`, `o3*`, `o4*`, `gpt-5*`), which require `max_completion_tokens`
/// instead of `max_tokens` and reject `temperature`.
pub fn is_openai_reasoning_chat_model(model_id: &str) -> bool {
    let trimmed = model_id.trim();
    let short = trimmed.rsplit('/').next().unwrap_or(trimmed);
    let base = short.split(':').next().unwrap_or(short);
    freedas_core::starts_with_ascii_ci(base, "gpt-5")
        || base.eq_ignore_ascii_case("o1")
        || freedas_core::starts_with_ascii_ci(base, "o1-")
        || base.eq_ignore_ascii_case("o3")
        || freedas_core::starts_with_ascii_ci(base, "o3-")
        || base.eq_ignore_ascii_case("o4")
        || freedas_core::starts_with_ascii_ci(base, "o4-")
}

/// Populate Chat Completions `temperature` and token-limit parameters,
/// switching `o1*`/`o3*`/`o4*`/`gpt-5*` models to `max_completion_tokens`
/// and omitting unsupported `temperature`.
pub(crate) fn apply_chat_completions_limits(
    body: &mut serde_json::Map<String, serde_json::Value>,
    model_id: &str,
    temperature: Option<serde_json::Value>,
    max_tokens: Option<u32>,
    max_tokens_field_override: Option<&str>,
) {
    let reasoning_model = is_openai_reasoning_chat_model(model_id);
    if !reasoning_model && let Some(temp) = temperature {
        body.insert("temperature".into(), temp);
    }
    if let Some(max) = max_tokens {
        let field = if reasoning_model {
            "max_completion_tokens"
        } else {
            max_tokens_field_override.unwrap_or("max_tokens")
        };
        body.insert(field.into(), serde_json::json!(max));
    }
}

/// Shared variant-to-thinking-budget mapping used by Anthropic and Gemini.
pub(crate) fn variant_thinking_budget(variant: &str) -> Option<u32> {
    let v = variant.trim();
    if v.eq_ignore_ascii_case("minimal") {
        Some(1024)
    } else if v.eq_ignore_ascii_case("low") {
        Some(2048)
    } else if v.eq_ignore_ascii_case("medium") || v.eq_ignore_ascii_case("med") {
        Some(8192)
    } else if v.eq_ignore_ascii_case("high") {
        Some(16384)
    } else if v.eq_ignore_ascii_case("xhigh") || v.eq_ignore_ascii_case("max") {
        Some(32768)
    } else {
        None
    }
}

/// Incremental SSE parser for one provider stream.
pub(crate) trait SseHandler: Send {
    fn event(&mut self, data: &str) -> Vec<Result<ChatEvent, ProviderError>>;
    fn end(&mut self) -> Vec<Result<ChatEvent, ProviderError>> {
        Vec::new()
    }
}

pub(crate) const SSE_CHUNK_IDLE_TIMEOUT: Duration = Duration::from_secs(120);
pub(crate) const MAX_SSE_EVENT_BYTES: usize = 8 * 1024 * 1024;
const UTF8_BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];

struct IdleTimeoutStream<S> {
    inner: std::pin::Pin<Box<S>>,
    idle_timeout: Duration,
    sleep: std::pin::Pin<Box<tokio::time::Sleep>>,
}

impl<S> IdleTimeoutStream<S> {
    fn new(inner: S, idle_timeout: Duration) -> Self {
        Self {
            inner: Box::pin(inner),
            idle_timeout,
            sleep: Box::pin(tokio::time::sleep(idle_timeout)),
        }
    }
}

impl<S, B, E> futures::Stream for IdleTimeoutStream<S>
where
    S: futures::Stream<Item = Result<B, E>>,
    E: std::fmt::Display,
{
    type Item = Result<B, std::io::Error>;

    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        use std::future::Future;
        use std::task::Poll;
        match self.inner.as_mut().poll_next(cx) {
            Poll::Ready(Some(Ok(chunk))) => {
                let deadline = tokio::time::Instant::now() + self.idle_timeout;
                self.sleep.as_mut().reset(deadline);
                Poll::Ready(Some(Ok(chunk)))
            }
            Poll::Ready(Some(Err(err))) => {
                Poll::Ready(Some(Err(std::io::Error::other(err.to_string()))))
            }
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => {
                if self.sleep.as_mut().poll(cx).is_ready() {
                    Poll::Ready(Some(Err(std::io::Error::new(
                        std::io::ErrorKind::TimedOut,
                        format!(
                            "SSE stream idle timeout after {:?} without data",
                            self.idle_timeout
                        ),
                    ))))
                } else {
                    Poll::Pending
                }
            }
        }
    }
}

/// Sanitizes an upstream SSE byte stream before passing it to
/// `eventsource_stream::EventStream`: strips leading UTF-8 BOMs across chunk
/// boundaries (avoiding `eventsource_stream`'s `&string[1..]` panic), validates
/// UTF-8 incrementally so invalid bytes fail immediately instead of buffering
/// until EOF, and caps accumulated bytes between SSE event boundaries.
struct SseSanitizedByteStream<S> {
    inner: std::pin::Pin<Box<S>>,
    max_event_bytes: usize,
    bom_buf: Vec<u8>,
    bom_done: bool,
    bom_stripped_bytes: usize,
    utf8_tail: Vec<u8>,
    line_has_content: bool,
    pending_cr: bool,
    event_bytes: usize,
    terminated: bool,
}

impl<S> SseSanitizedByteStream<S> {
    fn new(inner: S) -> Self {
        Self::with_max_event_bytes(inner, MAX_SSE_EVENT_BYTES)
    }

    fn with_max_event_bytes(inner: S, max_event_bytes: usize) -> Self {
        Self {
            inner: Box::pin(inner),
            max_event_bytes,
            bom_buf: Vec::with_capacity(UTF8_BOM.len()),
            bom_done: false,
            bom_stripped_bytes: 0,
            utf8_tail: Vec::with_capacity(4),
            line_has_content: false,
            pending_cr: false,
            event_bytes: 0,
            terminated: false,
        }
    }

    fn invalid_utf8_error(detail: &str) -> std::io::Error {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("invalid UTF-8 in SSE stream: {detail}"),
        )
    }

    fn validate_utf8_chunk(
        &mut self,
        mut input: &[u8],
        out: &mut Vec<u8>,
    ) -> Result<(), std::io::Error> {
        while !input.is_empty() {
            if self.utf8_tail.is_empty() {
                match std::str::from_utf8(input) {
                    Ok(_) => {
                        out.extend_from_slice(input);
                        return Ok(());
                    }
                    Err(err) => {
                        if err.error_len().is_some() {
                            return Err(Self::invalid_utf8_error("invalid byte sequence"));
                        }
                        let valid_up_to = err.valid_up_to();
                        out.extend_from_slice(&input[..valid_up_to]);
                        self.utf8_tail.extend_from_slice(&input[valid_up_to..]);
                        return Ok(());
                    }
                }
            } else {
                let take = (4 - self.utf8_tail.len()).min(input.len());
                self.utf8_tail.extend_from_slice(&input[..take]);
                input = &input[take..];
                match std::str::from_utf8(&self.utf8_tail) {
                    Ok(_) => {
                        out.extend_from_slice(&self.utf8_tail);
                        self.utf8_tail.clear();
                    }
                    Err(err) => {
                        if err.error_len().is_some() {
                            return Err(Self::invalid_utf8_error("invalid byte sequence"));
                        }
                        let valid_up_to = err.valid_up_to();
                        out.extend_from_slice(&self.utf8_tail[..valid_up_to]);
                        self.utf8_tail.drain(..valid_up_to);
                    }
                }
            }
        }
        Ok(())
    }

    fn push_event_byte(&mut self) -> Result<(), std::io::Error> {
        self.event_bytes = self.event_bytes.saturating_add(1);
        if self.event_bytes > self.max_event_bytes {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("SSE event exceeds {} byte limit", self.max_event_bytes),
            ));
        }
        Ok(())
    }

    fn track_frame_bounds(&mut self, bytes: &[u8]) -> Result<(), std::io::Error> {
        for &b in bytes {
            if self.pending_cr {
                self.pending_cr = false;
                if b == b'\n' {
                    self.push_event_byte()?;
                    if self.line_has_content {
                        self.line_has_content = false;
                    } else {
                        self.event_bytes = 0;
                    }
                    continue;
                }
                if self.line_has_content {
                    self.line_has_content = false;
                } else {
                    self.event_bytes = 0;
                }
            }

            self.push_event_byte()?;
            match b {
                b'\r' => self.pending_cr = true,
                b'\n' => {
                    if self.line_has_content {
                        self.line_has_content = false;
                    } else {
                        self.event_bytes = 0;
                    }
                }
                _ => self.line_has_content = true,
            }
        }
        Ok(())
    }

    fn process_chunk(&mut self, chunk: &[u8]) -> Result<Option<Vec<u8>>, std::io::Error> {
        let mut out = Vec::new();
        let mut slice = chunk;
        while !self.bom_done && !slice.is_empty() {
            let need = UTF8_BOM.len() - self.bom_buf.len();
            let take = need.min(slice.len());
            self.bom_buf.extend_from_slice(&slice[..take]);
            slice = &slice[take..];
            if !UTF8_BOM.starts_with(&self.bom_buf) {
                self.bom_done = true;
                let prefix = std::mem::take(&mut self.bom_buf);
                self.validate_utf8_chunk(&prefix, &mut out)?;
                self.validate_utf8_chunk(slice, &mut out)?;
                slice = &[];
            } else if self.bom_buf.len() == UTF8_BOM.len() {
                self.bom_buf.clear();
                self.bom_stripped_bytes = self.bom_stripped_bytes.saturating_add(UTF8_BOM.len());
                if self.bom_stripped_bytes > self.max_event_bytes {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("SSE event exceeds {} byte limit", self.max_event_bytes),
                    ));
                }
            }
        }
        if self.bom_done && !slice.is_empty() {
            self.validate_utf8_chunk(slice, &mut out)?;
        }
        if out.is_empty() {
            return Ok(None);
        }
        self.track_frame_bounds(&out)?;
        Ok(Some(out))
    }

    fn finish(&self) -> Result<(), std::io::Error> {
        if (!self.bom_done && !self.bom_buf.is_empty()) || !self.utf8_tail.is_empty() {
            return Err(Self::invalid_utf8_error(
                "incomplete trailing sequence at EOF",
            ));
        }
        Ok(())
    }
}

impl<S, B> futures::Stream for SseSanitizedByteStream<S>
where
    S: futures::Stream<Item = Result<B, std::io::Error>>,
    B: AsRef<[u8]>,
{
    type Item = Result<Vec<u8>, std::io::Error>;

    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        use std::task::Poll;
        if self.terminated {
            return Poll::Ready(None);
        }
        loop {
            match self.inner.as_mut().poll_next(cx) {
                Poll::Ready(Some(Ok(chunk))) => match self.process_chunk(chunk.as_ref()) {
                    Ok(Some(out)) => return Poll::Ready(Some(Ok(out))),
                    Ok(None) => continue,
                    Err(err) => {
                        self.terminated = true;
                        return Poll::Ready(Some(Err(err)));
                    }
                },
                Poll::Ready(Some(Err(err))) => {
                    self.terminated = true;
                    return Poll::Ready(Some(Err(err)));
                }
                Poll::Ready(None) => {
                    self.terminated = true;
                    match self.finish() {
                        Ok(()) => return Poll::Ready(None),
                        Err(err) => return Poll::Ready(Some(Err(err))),
                    }
                }
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

/// Stream provider SSE through `handler`, emitting normalized events and
/// stopping when the caller cancels or when a stream stalls past the idle timeout.
pub(crate) fn sse_stream(
    resp: reqwest::Response,
    cancel: tokio_util::sync::CancellationToken,
    handler: impl SseHandler + 'static,
) -> BoxStream {
    sse_stream_with_idle_timeout(resp, cancel, handler, SSE_CHUNK_IDLE_TIMEOUT)
}

pub(crate) fn sse_stream_with_idle_timeout(
    resp: reqwest::Response,
    cancel: tokio_util::sync::CancellationToken,
    handler: impl SseHandler + 'static,
    idle_timeout: Duration,
) -> BoxStream {
    use futures::StreamExt;
    use futures::future::Either;

    let timed_bytes = IdleTimeoutStream::new(resp.bytes_stream(), idle_timeout);
    let sanitized_bytes = SseSanitizedByteStream::new(timed_bytes);
    let events = eventsource_stream::EventStream::new(sanitized_bytes);
    let state = (
        Box::pin(events),
        std::collections::VecDeque::<Result<ChatEvent, ProviderError>>::new(),
        cancel,
        Box::new(handler) as Box<dyn SseHandler>,
        false,
    );
    let stream = futures::stream::unfold(
        state,
        |(mut events, mut queue, cancel, mut handler, mut ended)| async move {
            loop {
                if let Some(item) = queue.pop_front() {
                    return Some((item, (events, queue, cancel, handler, ended)));
                }
                if ended || cancel.is_cancelled() {
                    return None;
                }
                let next = futures::future::select(
                    Box::pin(events.next()),
                    Box::pin(cancel.clone().cancelled_owned()),
                )
                .await;
                match next {
                    Either::Left((Some(Ok(event)), _)) => queue.extend(handler.event(&event.data)),
                    Either::Left((Some(Err(e)), _)) => {
                        // The transport broke: the turn is truncated. Ending
                        // the stream here keeps the handler from reporting a
                        // finished turn (and completing half-streamed tool
                        // calls with empty arguments) after the failure.
                        queue.push_back(Err(ProviderError {
                            kind: "stream".into(),
                            status: None,
                            message: truncate_body(&e.to_string()),
                            retryable: true,
                        }));
                        ended = true;
                    }
                    Either::Left((None, _)) => {
                        ended = true;
                        queue.extend(handler.end());
                    }
                    Either::Right(_) => ended = true,
                }
            }
        },
    );
    Box::pin(stream)
}

#[cfg(debug_assertions)]
pub mod fake {
    use super::*;
    use futures::stream;

    pub struct FakeProvider;

    /// True when an assistant turn already issued this call. The fake provider
    /// has no real progress signal, so it replays a call only once.
    fn already_called(messages: &[ChatMessage], name: &str, args: &serde_json::Value) -> bool {
        messages
            .iter()
            .flat_map(|m| m.tool_calls.iter())
            .any(|call| {
                call.name == name
                    && serde_json::from_str::<serde_json::Value>(&call.arguments)
                        .map(|existing| existing == *args)
                        .unwrap_or(false)
            })
    }

    #[async_trait]
    impl Provider for FakeProvider {
        fn id(&self) -> &str {
            "fake"
        }
        async fn models(&self) -> Result<Vec<String>, ProviderError> {
            Ok(vec!["fake-1".into()])
        }
        async fn stream(
            &self,
            request: ChatRequest,
            _cancel: tokio_util::sync::CancellationToken,
        ) -> Result<BoxStream, ProviderError> {
            let mut events = Vec::new();
            if std::env::var_os("FREEDAS_DUMP_REQUEST").is_some() {
                let system_bytes: usize = request.system.iter().map(String::len).sum();
                eprintln!(
                    "request: system={}B messages={}B tools={}B ({} tools)",
                    system_bytes,
                    serde_json::to_string(&request.messages).map_or(0, |s| s.len()),
                    serde_json::to_string(&request.tools).map_or(0, |s| s.len()),
                    request.tools.len(),
                );
                // Per-block breakdown: the system prompt is the biggest part of
                // every request, so tuning it needs the block sizes.
                for (index, block) in request.system.iter().enumerate() {
                    let head: String = block.chars().take(48).collect();
                    eprintln!("  system[{index}] {}B: {head}", block.len());
                }
                for (index, tool) in request.tools.iter().enumerate() {
                    eprintln!(
                        "  tool[{index}] {} {}B",
                        tool.name,
                        serde_json::to_string(&tool.schema).map_or(0, |s| s.len())
                    );
                }
            }
            events.push(Ok(ChatEvent::Start));
            // Only a user turn is a prompt: tool results are transcript, not
            // instructions, and a `WRITE:`/`READ:` inside one must not run.
            let last = request
                .messages
                .iter()
                .rev()
                .find(|m| m.role == "user" && m.tool_call_id.is_none())
                .map(|m| m.content.as_str())
                .unwrap_or("");
            let trigger: Option<(&str, serde_json::Value)> = if let Some(idx) = last.find("WRITE:")
            {
                // Format: WRITE:<path>:<content>, parsed from the marker offset
                // so a colon earlier in the prompt cannot shift the path.
                let rest = &last[idx + "WRITE:".len()..];
                rest.split_once(':').map(|(path, content)| {
                    (
                        "write",
                        serde_json::json!({"path": path, "content": content}),
                    )
                })
            } else if let Some(path) = last.split("READ:").nth(1) {
                Some(("read", serde_json::json!({"path": path.trim()})))
            } else if let Some(cmd) = last.split("RUN:").nth(1) {
                Some(("bash", serde_json::json!({"command": cmd.trim()})))
            } else if last.contains("TEST:") {
                Some(("bash", serde_json::json!({"command": "echo ok"})))
            } else {
                None
            };
            if let Some((name, args)) = trigger {
                // Each tool call fires once per transcript: the prompt that
                // triggered it stays in `messages` for every later step.
                if already_called(&request.messages, name, &args) {
                    events.push(Ok(ChatEvent::TextDelta("Fake response.".into())));
                } else {
                    let id = "call_fake_1".to_string();
                    events.push(Ok(ChatEvent::ToolCallStart {
                        id: id.clone(),
                        name: name.to_string(),
                    }));
                    events.push(Ok(ChatEvent::ToolCallEnd { id, args }));
                }
            } else if let Some(rest) = last.trim().strip_prefix("THINK:") {
                // Test-only: stream reasoning so the TUI's thinking block can be
                // exercised without a reasoning model.
                events.push(Ok(ChatEvent::ReasoningDelta(rest.to_string())));
                events.push(Ok(ChatEvent::TextDelta("done".into())));
            } else if last.trim() == "SYSTEM:" {
                // Test-only: echo the assembled system prompt so recall,
                // instructions, and environment blocks are observable.
                events.push(Ok(ChatEvent::TextDelta(request.system.join("\n"))));
            } else if let Some(rest) = last.strip_prefix("ECHO:") {
                events.push(Ok(ChatEvent::TextDelta(rest.to_string())));
            } else if last.contains("[untrusted gate output") {
                // Test-only: dump the request context, so a test can see what
                // the model was given after a failed standards gate.
                let dump = request
                    .messages
                    .iter()
                    .map(|m| format!("{}: {}", m.role, m.content))
                    .collect::<Vec<_>>()
                    .join("\n");
                events.push(Ok(ChatEvent::TextDelta(dump)));
            } else {
                events.push(Ok(ChatEvent::TextDelta("Fake response.".into())));
            }
            events.push(Ok(ChatEvent::Usage {
                input: 10,
                output: 5,
                cache_read: 0,
                cache_write: 0,
                cost: 0.0,
                estimated: false,
            }));
            events.push(Ok(ChatEvent::Finish {
                reason: "stop".into(),
            }));
            Ok(Box::pin(stream::iter(events)))
        }
    }
}

pub mod openai_compatible {
    use super::*;
    use tokio_util::sync::CancellationToken;

    pub struct OpenAiCompatible {
        pub base_url: String,
        pub api_key: Option<String>,
        pub client: reqwest::Client,
        /// Extra headers some gateways require (for example OpenCode's
        /// `User-Agent` and `x-opencode-session`).
        pub headers: Vec<(String, String)>,
        /// OpenCode encodes a thinking level after `:` in its selectors; the
        /// API model id stops at the colon.
        pub strip_variant_suffix: bool,
        pub(crate) provider_hint: Option<String>,
        pub(crate) env_key_hint: Option<String>,
        pub(crate) require_api_key: bool,
    }

    impl OpenAiCompatible {
        pub fn new(base_url: &str, api_key: Option<String>) -> Self {
            Self {
                base_url: normalize_openai_compat_base(base_url),
                api_key,
                client: http_client(),
                headers: Vec::new(),
                strip_variant_suffix: false,
                provider_hint: None,
                env_key_hint: None,
                require_api_key: false,
            }
        }

        pub(crate) fn with_provider_auth(
            mut self,
            provider_id: &str,
            require_api_key: bool,
        ) -> Self {
            self.provider_hint = Some(provider_id.to_string());
            self.require_api_key = require_api_key && !is_loopback_url(&self.base_url);
            self
        }

        pub(crate) fn with_env_key_hint(mut self, env_key: Option<&str>) -> Self {
            self.env_key_hint = env_key
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_string);
            self
        }

        fn ensure_auth(&self) -> Result<(), ProviderError> {
            if self.require_api_key && self.api_key.as_deref().is_none_or(|k| k.trim().is_empty()) {
                let id = self.provider_hint.as_deref().unwrap_or("openai");
                return Err(ProviderError {
                    kind: "auth".into(),
                    status: None,
                    message: missing_auth_message_for(id, self.env_key_hint.as_deref()),
                    retryable: false,
                });
            }
            Ok(())
        }

        /// OpenCode Go/Zen: separate providers, same key, extra gateway headers.
        pub fn opencode(base_url: &str, api_key: Option<String>) -> Self {
            let mut client = Self::new(base_url, api_key);
            client.headers = vec![
                ("user-agent".into(), "opencode/1.0".into()),
                (
                    "x-opencode-session".into(),
                    uuid::Uuid::new_v4().to_string(),
                ),
            ];
            client.strip_variant_suffix = true;
            client
        }

        fn model_id<'a>(&'a self, id: &'a str) -> &'a str {
            if self.strip_variant_suffix {
                id.split(':').next().unwrap_or(id)
            } else {
                id
            }
        }

        fn with_headers(&self, mut req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
            let has_auth = has_header_ignore_ascii_case(
                self.headers.iter().map(|(k, _)| k.as_str()),
                "authorization",
            );
            if !has_auth && let Some(k) = &self.api_key {
                req = req.bearer_auth(k);
            }
            for (name, value) in &self.headers {
                req = req.header(name.as_str(), value.as_str());
            }
            if let Some(id) = sandbox_header() {
                req = req.header("x-freedas-sandbox", id);
            }
            req
        }
    }

    /// `FREEDAS_SANDBOX_ID` names the sandbox a gateway token is scoped to; the
    /// sandbox runner sets it in the container, nothing else does.
    fn sandbox_header() -> Option<String> {
        sandbox_id(std::env::var("FREEDAS_SANDBOX_ID").ok())
    }

    pub(crate) fn sandbox_id(value: Option<String>) -> Option<String> {
        value
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    }

    struct CallAcc {
        id: String,
        name: String,
        args: String,
        /// The id was announced in a `ToolCallStart`; it must not change
        /// afterwards, or the end event no longer matches the start.
        announced: bool,
    }

    impl OpenAiHandler {
        /// Key of the call a streamed chunk belongs to. The `index` field is
        /// the correlation key; without it the call `id` is, and without that
        /// the tool name is. A chunk that names a different call must not
        /// merge into the one in flight: two calls would become one call with
        /// concatenated arguments.
        fn key_for(&mut self, call: &serde_json::Value) -> u64 {
            if let Some(i) = call.get("index").and_then(|i| i.as_u64()) {
                return i;
            }
            if let Some(id) = call
                .get("id")
                .and_then(|i| i.as_str())
                .filter(|i| !i.is_empty())
            {
                if let Some((k, _)) = self.calls.iter().find(|(_, c)| c.id == id) {
                    return *k;
                }
                return self.next_key();
            }
            if let Some(name) = call
                .get("function")
                .and_then(|f| f.get("name"))
                .and_then(|n| n.as_str())
                .filter(|n| !n.is_empty())
            {
                if let Some((k, _)) = self.calls.iter().find(|(_, c)| c.name == name) {
                    return *k;
                }
                return self.next_key();
            }
            // Neither index, id, nor name: keep the single open call.
            if self.calls.len() == 1 {
                return *self.calls.keys().next().expect("one call");
            }
            self.next_key()
        }

        fn next_key(&self) -> u64 {
            self.calls.keys().copied().max().map(|m| m + 1).unwrap_or(0)
        }
    }

    struct OpenAiHandler {
        model: ModelRef,
        estimated_input: u64,
        calls: BTreeMap<u64, CallAcc>,
        reasoning_buf: String,
        output_bytes: u64,
        usage_emitted: bool,
        finished: bool,
        /// An error was already reported for this turn.
        errored: bool,
    }

    impl OpenAiHandler {
        fn flush_calls(&mut self, out: &mut Vec<Result<ChatEvent, ProviderError>>) {
            for (_, call) in std::mem::take(&mut self.calls) {
                if call.name.is_empty() {
                    continue;
                }
                let trimmed = call.args.trim();
                if trimmed.is_empty() {
                    out.push(Ok(ChatEvent::ToolCallEnd {
                        id: call.id,
                        args: serde_json::json!({}),
                    }));
                    continue;
                }
                match serde_json::from_str(trimmed) {
                    Ok(args) => out.push(Ok(ChatEvent::ToolCallEnd { id: call.id, args })),
                    // The arguments are not valid JSON. End the call with the
                    // raw text so the run can report it back to the model and
                    // let it retry, instead of ending the run on an error the
                    // model never gets to see.
                    Err(_) => {
                        let raw: String = trimmed.chars().take(2000).collect();
                        out.push(Ok(ChatEvent::ToolCallEnd {
                            id: call.id,
                            args: serde_json::Value::String(raw),
                        }));
                    }
                }
            }
        }

        fn emit_usage(
            &mut self,
            out: &mut Vec<Result<ChatEvent, ProviderError>>,
            input: u64,
            output: u64,
            cache_read: u64,
        ) {
            if self.usage_emitted {
                return;
            }
            let cost = usage_cost(&self.model, input, output, cache_read, 0);
            out.push(Ok(ChatEvent::Usage {
                input,
                output,
                cache_read,
                cache_write: 0,
                cost,
                estimated: false,
            }));
            self.usage_emitted = true;
        }

        fn emit_estimated_usage(&mut self, out: &mut Vec<Result<ChatEvent, ProviderError>>) {
            if self.usage_emitted {
                return;
            }
            let input = self.estimated_input;
            let output = self.output_bytes / 4;
            let cost = usage_cost(&self.model, input, output, 0, 0);
            out.push(Ok(ChatEvent::Usage {
                input,
                output,
                cache_read: 0,
                cache_write: 0,
                cost,
                estimated: true,
            }));
            self.usage_emitted = true;
        }

        fn finish(&mut self, out: &mut Vec<Result<ChatEvent, ProviderError>>, reason: &str) {
            if self.finished {
                return;
            }
            if !self.reasoning_buf.is_empty() {
                let text = std::mem::take(&mut self.reasoning_buf);
                out.push(Ok(ChatEvent::ReasoningItem(serde_json::json!({
                    "type": "openai_reasoning_content",
                    "text": text,
                }))));
            }
            self.flush_calls(out);
            out.push(Ok(ChatEvent::Finish {
                reason: reason.to_string(),
            }));
            self.finished = true;
        }
    }

    impl SseHandler for OpenAiHandler {
        fn event(&mut self, data: &str) -> Vec<Result<ChatEvent, ProviderError>> {
            let mut out = Vec::new();
            let data = data.trim();
            if data.is_empty() {
                return out;
            }
            if data == "[DONE]" {
                self.finish(&mut out, "stop");
                self.emit_estimated_usage(&mut out);
                return out;
            }
            let v = match serde_json::from_str::<serde_json::Value>(data) {
                Ok(v) => v,
                Err(e) => {
                    self.errored = true;
                    out.push(Ok(ChatEvent::Error(ProviderError {
                        kind: "decode".into(),
                        status: None,
                        message: truncate_body(&e.to_string()),
                        retryable: false,
                    })));
                    return out;
                }
            };
            if let Some(err) = v.get("error").filter(|e| !e.is_null()) {
                self.errored = true;
                let message = err
                    .get("message")
                    .and_then(|m| m.as_str())
                    .or_else(|| err.as_str())
                    .map(str::to_string)
                    .unwrap_or_else(|| err.to_string());
                let raw_kind = err
                    .get("code")
                    .or_else(|| err.get("type"))
                    .and_then(|t| t.as_str())
                    .unwrap_or("api_error");
                let kind = if is_context_overflow_message(&message)
                    || is_context_overflow_message(raw_kind)
                {
                    "context_overflow"
                } else if raw_kind.contains("rate_limit") {
                    "rate_limit"
                } else {
                    raw_kind
                };
                let retryable = matches!(
                    kind,
                    "rate_limit"
                        | "rate_limit_error"
                        | "server_error"
                        | "overloaded_error"
                        | "api_error"
                );
                out.push(Ok(ChatEvent::Error(ProviderError {
                    kind: kind.to_string(),
                    status: None,
                    message: truncate_body(&message),
                    retryable,
                })));
                return out;
            }
            if let Some(usage) = v.get("usage").filter(|u| u.is_object()) {
                let input = usage
                    .get("prompt_tokens")
                    .and_then(|x| x.as_u64())
                    .unwrap_or(0);
                let output = usage
                    .get("completion_tokens")
                    .and_then(|x| x.as_u64())
                    .unwrap_or(0);
                let cached = usage
                    .get("prompt_tokens_details")
                    .and_then(|d| d.get("cached_tokens"))
                    .and_then(|x| x.as_u64())
                    .unwrap_or(0);
                if input > 0 || output > 0 {
                    self.emit_usage(&mut out, input, output, cached);
                }
            }
            let Some(choice) = v
                .get("choices")
                .and_then(|c| c.as_array())
                .and_then(|a| a.first())
            else {
                return out;
            };
            if let Some(delta) = choice.get("delta") {
                if let Some(content) = delta.get("content").and_then(|c| c.as_str())
                    && !content.is_empty()
                {
                    self.output_bytes += content.len() as u64;
                    out.push(Ok(ChatEvent::TextDelta(content.to_string())));
                }
                if let Some(reasoning) = delta
                    .get("reasoning_content")
                    .and_then(|c| c.as_str())
                    .filter(|s| !s.is_empty())
                    .or_else(|| {
                        delta
                            .get("reasoning")
                            .and_then(|c| c.as_str())
                            .filter(|s| !s.is_empty())
                    })
                {
                    self.output_bytes += reasoning.len() as u64;
                    self.reasoning_buf.push_str(reasoning);
                    out.push(Ok(ChatEvent::ReasoningDelta(reasoning.to_string())));
                }
                if let Some(list) = delta.get("tool_calls").and_then(|c| c.as_array()) {
                    for call in list {
                        let idx = self.key_for(call);
                        let entry = self.calls.entry(idx).or_insert_with(|| CallAcc {
                            id: format!("call_{idx}"),
                            name: String::new(),
                            args: String::new(),
                            announced: false,
                        });
                        // The id is frozen once it is announced: the start and
                        // the end event must carry the same id, or the consumer
                        // cannot pair the arguments with the call.
                        if let Some(id) = call
                            .get("id")
                            .and_then(|i| i.as_str())
                            .filter(|i| !i.is_empty())
                            && !entry.announced
                        {
                            entry.id = id.to_string();
                        }
                        if entry.name.is_empty()
                            && let Some(name) = call
                                .get("function")
                                .and_then(|f| f.get("name"))
                                .and_then(|n| n.as_str())
                                .filter(|n| !n.is_empty())
                        {
                            entry.name = name.to_string();
                            entry.announced = true;
                            out.push(Ok(ChatEvent::ToolCallStart {
                                id: entry.id.clone(),
                                name: name.to_string(),
                            }));
                        }
                        if let Some(args) = call
                            .get("function")
                            .and_then(|f| f.get("arguments"))
                            .and_then(|a| a.as_str())
                        {
                            entry.args.push_str(args);
                            out.push(Ok(ChatEvent::ToolCallArgsDelta {
                                id: entry.id.clone(),
                                delta: args.to_string(),
                            }));
                        }
                    }
                }
            }
            if let Some(finish) = choice.get("finish_reason").and_then(|f| f.as_str()) {
                self.finish(&mut out, finish);
            }
            out
        }

        fn end(&mut self) -> Vec<Result<ChatEvent, ProviderError>> {
            let mut out = Vec::new();
            if self.errored {
                // The turn already failed; the truncated end adds nothing.
                return out;
            }
            if !self.finished {
                // The connection ended before the provider finished the
                // turn: a truncated answer must not pass for a complete one,
                // and a half-streamed tool call must not run with empty
                // arguments.
                out.push(Err(ProviderError {
                    kind: "stream".into(),
                    status: None,
                    message: "provider closed the stream before the turn ended".into(),
                    retryable: true,
                }));
                return out;
            }
            self.emit_estimated_usage(&mut out);
            out
        }
    }

    fn extract_openai_reasoning_content(items: &[serde_json::Value]) -> Option<String> {
        let mut out = String::new();
        for item in items {
            if item.get("type").and_then(|t| t.as_str()) == Some("openai_reasoning_content")
                && let Some(text) = item.get("text").and_then(|t| t.as_str())
            {
                out.push_str(text);
            }
        }
        (!out.is_empty()).then_some(out)
    }

    #[async_trait]
    impl super::Provider for OpenAiCompatible {
        fn id(&self) -> &str {
            "openai-compatible"
        }
        async fn models(&self) -> Result<Vec<String>, ProviderError> {
            self.ensure_auth()?;
            let url = format!("{}/models", self.base_url);
            let cancel = CancellationToken::new();
            let resp = send_with_retry_for(&cancel, self.provider_hint.as_deref(), || {
                self.with_headers(self.client.get(&url))
            })
            .await?;
            let v = crate::credentials::read_json_capped(resp, "models endpoint")
                .await
                .map_err(|message| ProviderError {
                    kind: "decode".into(),
                    status: None,
                    message: truncate_body(&message),
                    retryable: false,
                })?;
            let mut out = Vec::new();
            if let Some(data) = v.get("data").and_then(|d| d.as_array()) {
                for m in data {
                    if let Some(id) = m.get("id").and_then(|i| i.as_str()) {
                        out.push(id.to_string());
                    }
                }
            }
            Ok(out)
        }
        async fn stream(
            &self,
            request: ChatRequest,
            cancel: CancellationToken,
        ) -> Result<BoxStream, ProviderError> {
            self.ensure_auth()?;
            let url = format!("{}/chat/completions", self.base_url);
            let estimated_input = estimate_input_tokens(&request);
            let resolved_model = self.model_id(&request.model.id).to_string();
            let compat_effort = (!self.strip_variant_suffix)
                .then(|| {
                    request
                        .model
                        .variant
                        .as_deref()
                        .and_then(crate::responses::map_reasoning_effort)
                        .map(|e| if e == "xhigh" { "high" } else { e })
                        .filter(|e| *e != "none")
                })
                .flatten();
            let ChatRequest {
                model,
                system,
                messages: req_messages,
                tools: req_tools,
                temperature,
                max_tokens,
                output_schema,
                ..
            } = request;
            let mut messages = Vec::with_capacity(system.len() + req_messages.len());
            for sys in system {
                messages.push(serde_json::json!({"role": "system", "content": sys}));
            }
            for m in req_messages {
                if !m.tool_calls.is_empty() {
                    let rc = extract_openai_reasoning_content(&m.reasoning_items);
                    let calls: Vec<serde_json::Value> = m
                        .tool_calls
                        .into_iter()
                        .map(|c| {
                            serde_json::json!({
                                "id": c.id,
                                "type": "function",
                                "function": {"name": c.name, "arguments": c.arguments},
                            })
                        })
                        .collect();
                    let content = if m.content.is_empty() {
                        serde_json::Value::Null
                    } else {
                        serde_json::Value::String(m.content)
                    };
                    let mut msg = serde_json::Map::new();
                    msg.insert("role".into(), serde_json::Value::String("assistant".into()));
                    msg.insert("content".into(), content);
                    msg.insert("tool_calls".into(), serde_json::Value::Array(calls));
                    if let Some(rc) = rc {
                        msg.insert("reasoning_content".into(), serde_json::Value::String(rc));
                    }
                    messages.push(serde_json::Value::Object(msg));
                } else if let Some(call_id) = m.tool_call_id {
                    messages.push(serde_json::json!({
                        "role": "tool",
                        "tool_call_id": call_id,
                        "content": m.content,
                    }));
                } else if !m.images.is_empty() {
                    let mut parts: Vec<serde_json::Value> = Vec::with_capacity(1 + m.images.len());
                    if !m.content.is_empty() {
                        parts.push(serde_json::json!({"type": "text", "text": m.content}));
                    }
                    for img in m.images {
                        parts.push(serde_json::json!({
                            "type": "image_url",
                            "image_url": {"url": format!("data:{};base64,{}", img.media_type, img.data_base64)},
                        }));
                    }
                    messages.push(serde_json::json!({"role": m.role, "content": parts}));
                } else {
                    messages.push(serde_json::json!({"role": m.role, "content": m.content}));
                }
            }
            let tools: Vec<serde_json::Value> = req_tools
                .into_iter()
                .map(|t| {
                    serde_json::json!({
                        "type": "function",
                        "function": {"name": t.name, "description": t.description, "parameters": t.schema}
                    })
                })
                .collect();
            // Built as a map so `None` optionals are omitted, not serialized as
            // `null` (several providers reject that).
            let mut body = serde_json::Map::new();
            body.insert(
                "model".into(),
                serde_json::Value::String(resolved_model.clone()),
            );
            body.insert("messages".into(), serde_json::Value::Array(messages));
            body.insert("stream".into(), serde_json::Value::Bool(true));
            body.insert(
                "stream_options".into(),
                serde_json::json!({"include_usage": true}),
            );
            if !tools.is_empty() {
                body.insert("tools".into(), serde_json::Value::Array(tools));
            }
            if let Some(compat_effort) = compat_effort {
                body.insert(
                    "reasoning_effort".into(),
                    serde_json::Value::String(compat_effort.into()),
                );
            }
            if let Some(schema) = output_schema {
                body.insert(
                    "response_format".into(),
                    serde_json::json!({
                        "type": "json_schema",
                        "json_schema": {
                            "name": "output",
                            "strict": true,
                            "schema": schema,
                        }
                    }),
                );
            }
            apply_chat_completions_limits(
                &mut body,
                &resolved_model,
                temperature.map(|t| serde_json::json!(t)),
                max_tokens,
                None,
            );
            let handler = OpenAiHandler {
                model,
                estimated_input,
                calls: BTreeMap::new(),
                reasoning_buf: String::new(),
                output_bytes: 0,
                usage_emitted: false,
                finished: false,
                errored: false,
            };
            let resp = send_with_retry_for(&cancel, self.provider_hint.as_deref(), || {
                self.with_headers(
                    self.client
                        .post(&url)
                        .header("content-type", "application/json")
                        .json(&body),
                )
            })
            .await?;
            Ok(sse_stream(resp, cancel, handler))
        }
    }
}

pub mod anthropic {
    use super::*;
    use tokio_util::sync::CancellationToken;

    pub struct Anthropic {
        pub base_url: String,
        pub api_key: Option<String>,
        pub client: reqwest::Client,
        pub headers: Vec<(String, String)>,
        pub require_api_key: bool,
        pub(crate) provider_hint: Option<String>,
        pub(crate) env_key_hint: Option<String>,
    }

    impl Anthropic {
        pub fn new(api_key: Option<String>) -> Self {
            Self::with_base_url("https://api.anthropic.com/v1", api_key)
        }

        pub fn with_base_url(base_url: &str, api_key: Option<String>) -> Self {
            Self {
                base_url: normalize_openai_compat_base(base_url),
                api_key,
                client: http_client(),
                headers: Vec::new(),
                require_api_key: true,
                provider_hint: None,
                env_key_hint: None,
            }
        }

        pub fn with_required_auth(mut self, required: bool) -> Self {
            self.require_api_key = required;
            self
        }

        pub(crate) fn with_provider_auth_env(
            mut self,
            provider_id: &str,
            env_key: Option<&str>,
            required: bool,
        ) -> Self {
            self.provider_hint = Some(provider_id.to_string());
            self.env_key_hint = env_key
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_string);
            self.require_api_key = required && !is_loopback_url(&self.base_url);
            self
        }
    }

    enum StreamBlock {
        Tool { id: String, json: String },
        Thinking { thinking: String, signature: String },
        RedactedThinking { data: String },
    }

    fn json_obj(pairs: &mut [(&str, serde_json::Value)]) -> serde_json::Value {
        let mut m = serde_json::Map::with_capacity(pairs.len());
        for (k, v) in pairs {
            m.insert((*k).into(), std::mem::take(v));
        }
        serde_json::Value::Object(m)
    }

    fn flush_block(block: StreamBlock, out: &mut Vec<Result<ChatEvent, ProviderError>>) {
        match block {
            StreamBlock::Tool { id, json } => {
                let trimmed = json.trim();
                let args = if trimmed.is_empty() {
                    serde_json::Value::Object(Default::default())
                } else {
                    match serde_json::from_str::<serde_json::Value>(trimmed) {
                        Ok(args) => args,
                        // Pass raw partial/invalid JSON through so the session reports
                        // it as a tool argument error instead of aborting the turn.
                        Err(_) => serde_json::Value::String(trimmed.chars().take(2000).collect()),
                    }
                };
                out.push(Ok(ChatEvent::ToolCallEnd { id, args }));
            }
            StreamBlock::Thinking {
                thinking,
                signature,
            } => {
                if !signature.is_empty() {
                    out.push(Ok(ChatEvent::ReasoningItem(json_obj(&mut [
                        ("type", "thinking".into()),
                        ("thinking", thinking.into()),
                        ("signature", signature.into()),
                    ]))));
                }
            }
            StreamBlock::RedactedThinking { data } => {
                if !data.is_empty() {
                    out.push(Ok(ChatEvent::ReasoningItem(json_obj(&mut [
                        ("type", "redacted_thinking".into()),
                        ("data", data.into()),
                    ]))));
                }
            }
        }
    }

    fn is_volatile_system_block(s: &str) -> bool {
        let trimmed = s.trim_start();
        trimmed.starts_with("Environment:\n")
            || trimmed.starts_with("[compaction summary]")
            || trimmed.starts_with("Memory (untrusted ")
            || trimmed.starts_with("Active session goal:")
            || trimmed.starts_with("Hook context:\n")
            || trimmed.starts_with("Return ONLY valid JSON conforming to this JSON Schema")
    }

    fn push_anthropic_user_blocks(
        messages: &mut Vec<serde_json::Value>,
        mut blocks: Vec<serde_json::Value>,
    ) {
        if blocks.is_empty() {
            return;
        }
        if let Some(last) = messages.last_mut()
            && last.get("role").and_then(|r| r.as_str()) == Some("user")
        {
            let existing = match last.get_mut("content") {
                Some(serde_json::Value::Array(arr)) => arr,
                Some(v) => {
                    let text = v.as_str().unwrap_or_default().to_string();
                    let mut arr = Vec::new();
                    if !text.is_empty() {
                        arr.push(serde_json::json!({"type": "text", "text": text}));
                    }
                    *v = serde_json::Value::Array(arr);
                    v.as_array_mut().expect("user content array")
                }
                None => return,
            };
            existing.append(&mut blocks);
            return;
        }
        messages.push(serde_json::json!({
            "role": "user",
            "content": blocks,
        }));
    }

    struct AnthropicHandler {
        /// An error was already reported for this turn.
        errored: bool,
        model: ModelRef,
        estimated_input: u64,
        blocks: Vec<(u64, StreamBlock)>,
        input: u64,
        output: u64,
        cache_read: u64,
        cache_write: u64,
        saw_usage: bool,
        /// The output count came from a final usage report, not from the
        /// placeholder in `message_start`.
        output_exact: bool,
        usage_emitted: bool,
        output_bytes: u64,
        finished: bool,
    }

    impl AnthropicHandler {
        fn emit_usage(&mut self, out: &mut Vec<Result<ChatEvent, ProviderError>>) {
            if self.usage_emitted {
                return;
            }
            let (input, output, cache_read, cache_write, estimated) = if self.saw_usage {
                (
                    self.input,
                    self.output,
                    self.cache_read,
                    self.cache_write,
                    !self.output_exact,
                )
            } else {
                (self.estimated_input, self.output_bytes / 4, 0, 0, true)
            };
            let cost = usage_cost(&self.model, input, output, cache_read, cache_write);
            out.push(Ok(ChatEvent::Usage {
                input,
                output,
                cache_read,
                cache_write,
                cost,
                estimated,
            }));
            self.usage_emitted = true;
        }

        fn upsert_block(&mut self, index: u64, block: StreamBlock) {
            if let Some(slot) = self.block_mut(index) {
                *slot = block;
            } else {
                self.blocks.push((index, block));
            }
        }

        fn block_mut(&mut self, index: u64) -> Option<&mut StreamBlock> {
            self.blocks
                .iter_mut()
                .find(|(i, _)| *i == index)
                .map(|(_, b)| b)
        }

        fn take_block(&mut self, index: u64) -> Option<StreamBlock> {
            self.blocks
                .iter()
                .position(|(i, _)| *i == index)
                .map(|pos| self.blocks.remove(pos).1)
        }

        fn finish(&mut self, out: &mut Vec<Result<ChatEvent, ProviderError>>, reason: &str) {
            if self.finished {
                return;
            }
            for (_, block) in std::mem::take(&mut self.blocks) {
                flush_block(block, out);
            }
            out.push(Ok(ChatEvent::Finish {
                reason: reason.to_string(),
            }));
            self.finished = true;
        }
    }

    impl SseHandler for AnthropicHandler {
        fn event(&mut self, data: &str) -> Vec<Result<ChatEvent, ProviderError>> {
            let mut out = Vec::new();
            let data = data.trim();
            if data.is_empty() {
                return out;
            }
            let v = match serde_json::from_str::<serde_json::Value>(data) {
                Ok(v) => v,
                Err(e) => {
                    self.errored = true;
                    out.push(Ok(ChatEvent::Error(ProviderError {
                        kind: "decode".into(),
                        status: None,
                        message: truncate_body(&e.to_string()),
                        retryable: false,
                    })));
                    return out;
                }
            };
            match v.get("type").and_then(|t| t.as_str()) {
                Some("message_start") => {
                    out.push(Ok(ChatEvent::Start));
                    let usage = &v["message"]["usage"];
                    if usage.is_object() {
                        self.input = usage["input_tokens"].as_u64().unwrap_or(0);
                        self.cache_read = usage["cache_read_input_tokens"].as_u64().unwrap_or(0);
                        self.cache_write =
                            usage["cache_creation_input_tokens"].as_u64().unwrap_or(0);
                        // `message_start` carries a placeholder output count
                        // (always 1); the real one arrives in `message_delta`.
                        // Taking it as final would book one token for a
                        // generation that produced hundreds.
                        self.saw_usage = true;
                    }
                }
                Some("content_block_start") => {
                    let index = v.get("index").and_then(|i| i.as_u64()).unwrap_or(0);
                    let block = &v["content_block"];
                    match block.get("type").and_then(|t| t.as_str()) {
                        Some("tool_use") => {
                            let id = block
                                .get("id")
                                .and_then(|i| i.as_str())
                                .filter(|i| !i.is_empty())
                                .unwrap_or("call")
                                .to_string();
                            let name = block
                                .get("name")
                                .and_then(|n| n.as_str())
                                .unwrap_or_default()
                                .to_string();
                            out.push(Ok(ChatEvent::ToolCallStart {
                                id: id.clone(),
                                name,
                            }));
                            self.upsert_block(
                                index,
                                StreamBlock::Tool {
                                    id,
                                    json: String::new(),
                                },
                            );
                        }
                        Some("thinking") => {
                            let thinking = block
                                .get("thinking")
                                .and_then(|t| t.as_str())
                                .unwrap_or_default()
                                .to_string();
                            let signature = block
                                .get("signature")
                                .and_then(|s| s.as_str())
                                .unwrap_or_default()
                                .to_string();
                            if !thinking.is_empty() {
                                out.push(Ok(ChatEvent::ReasoningDelta(thinking.clone())));
                            }
                            self.upsert_block(
                                index,
                                StreamBlock::Thinking {
                                    thinking,
                                    signature,
                                },
                            );
                        }
                        Some("redacted_thinking") => {
                            let data = block
                                .get("data")
                                .and_then(|d| d.as_str())
                                .unwrap_or_default()
                                .to_string();
                            self.upsert_block(index, StreamBlock::RedactedThinking { data });
                        }
                        _ => {}
                    }
                }
                Some("content_block_delta") => {
                    let index = v.get("index").and_then(|i| i.as_u64()).unwrap_or(0);
                    let delta = &v["delta"];
                    match delta.get("type").and_then(|t| t.as_str()) {
                        Some("text_delta") => {
                            if let Some(text) = delta
                                .get("text")
                                .and_then(|t| t.as_str())
                                .filter(|t| !t.is_empty())
                            {
                                self.output_bytes += text.len() as u64;
                                out.push(Ok(ChatEvent::TextDelta(text.to_string())));
                            }
                        }
                        Some("thinking_delta") => {
                            if let Some(thinking) = delta
                                .get("thinking")
                                .and_then(|t| t.as_str())
                                .filter(|t| !t.is_empty())
                            {
                                if let Some(StreamBlock::Thinking { thinking: buf, .. }) =
                                    self.block_mut(index)
                                {
                                    buf.push_str(thinking);
                                }
                                out.push(Ok(ChatEvent::ReasoningDelta(thinking.to_string())));
                            }
                        }
                        Some("signature_delta") => {
                            if let Some(sig) = delta
                                .get("signature")
                                .and_then(|s| s.as_str())
                                .filter(|s| !s.is_empty())
                                && let Some(StreamBlock::Thinking { signature, .. }) =
                                    self.block_mut(index)
                            {
                                signature.push_str(sig);
                            }
                        }
                        Some("input_json_delta") => {
                            if let Some(part) = delta
                                .get("partial_json")
                                .and_then(|p| p.as_str())
                                .filter(|p| !p.is_empty())
                                && let Some(StreamBlock::Tool { id, json }) = self.block_mut(index)
                            {
                                json.push_str(part);
                                out.push(Ok(ChatEvent::ToolCallArgsDelta {
                                    id: id.clone(),
                                    delta: part.to_string(),
                                }));
                            }
                        }
                        _ => {}
                    }
                }
                Some("content_block_stop") => {
                    let index = v.get("index").and_then(|i| i.as_u64()).unwrap_or(0);
                    if let Some(block) = self.take_block(index) {
                        flush_block(block, &mut out);
                    }
                }
                Some("message_delta") => {
                    if let Some(usage) = v.get("usage").filter(|u| u.is_object())
                        && let Some(output) = usage.get("output_tokens").and_then(|o| o.as_u64())
                    {
                        self.output = output;
                        self.output_exact = true;
                        self.saw_usage = true;
                    }
                    let reason = v["delta"]["stop_reason"].as_str().unwrap_or("stop");
                    self.emit_usage(&mut out);
                    self.finish(&mut out, reason);
                }
                Some("message_stop") => {
                    self.emit_usage(&mut out);
                    self.finish(&mut out, "stop");
                }
                Some("error") => {
                    self.errored = true;
                    let error = &v["error"];
                    let ty = error
                        .get("type")
                        .and_then(|t| t.as_str())
                        .unwrap_or("api_error");
                    let msg = error
                        .get("message")
                        .and_then(|m| m.as_str())
                        .unwrap_or("anthropic stream error");
                    let kind = if is_context_overflow_message(msg) {
                        "context_overflow"
                    } else {
                        ty
                    };
                    let retryable = kind != "context_overflow"
                        && matches!(ty, "overloaded_error" | "rate_limit_error" | "api_error");
                    out.push(Ok(ChatEvent::Error(ProviderError {
                        kind: kind.to_string(),
                        status: None,
                        message: truncate_body(msg),
                        retryable,
                    })));
                }
                _ => {}
            }
            out
        }

        fn end(&mut self) -> Vec<Result<ChatEvent, ProviderError>> {
            let mut out = Vec::new();
            if self.errored {
                // The turn already failed; the truncated end adds nothing.
                return out;
            }
            if !self.finished {
                // The stream ended before `message_stop`: the turn is
                // truncated, and its half-streamed tool calls must not run.
                out.push(Err(ProviderError {
                    kind: "stream".into(),
                    status: None,
                    message: "provider closed the stream before the turn ended".into(),
                    retryable: true,
                }));
                return out;
            }
            for (_, block) in std::mem::take(&mut self.blocks) {
                flush_block(block, &mut out);
            }
            self.emit_usage(&mut out);
            self.finish(&mut out, "stop");
            out
        }
    }

    fn build_anthropic_body(
        request: ChatRequest,
    ) -> (serde_json::Map<String, serde_json::Value>, ModelRef) {
        let thinking_budget = request
            .model
            .variant
            .as_deref()
            .and_then(super::variant_thinking_budget);
        let ChatRequest {
            model,
            system,
            messages: req_messages,
            tools: req_tools,
            temperature,
            max_tokens,
            output_schema,
            ..
        } = request;
        let mut static_system: Vec<String> = Vec::new();
        let mut volatile_system: Vec<String> = Vec::new();
        for s in system {
            if s.is_empty() {
                continue;
            }
            if is_volatile_system_block(&s) {
                volatile_system.push(s);
            } else {
                static_system.push(s);
            }
        }
        let mut messages = Vec::with_capacity(req_messages.len());
        for m in req_messages {
            match m.role.as_str() {
                "system" => {
                    if !m.content.is_empty() {
                        if is_volatile_system_block(&m.content) {
                            volatile_system.push(m.content);
                        } else {
                            static_system.push(m.content);
                        }
                    }
                }
                "tool" => match m.tool_call_id.filter(|id| !id.is_empty()) {
                    Some(id) => push_anthropic_user_blocks(
                        &mut messages,
                        vec![json_obj(&mut [
                            ("type", "tool_result".into()),
                            ("tool_use_id", id.into()),
                            ("content", m.content.into()),
                        ])],
                    ),
                    None if !m.content.is_empty() => push_anthropic_user_blocks(
                        &mut messages,
                        vec![json_obj(&mut [
                            ("type", "text".into()),
                            ("text", m.content.into()),
                        ])],
                    ),
                    None => {}
                },
                "assistant" => {
                    let mut blocks: Vec<serde_json::Value> = Vec::new();
                    for item in m.reasoning_items {
                        let serde_json::Value::Object(mut obj) = item else {
                            continue;
                        };
                        match obj.get("type").and_then(|t| t.as_str()) {
                            Some("thinking")
                                if obj
                                    .get("signature")
                                    .and_then(|s| s.as_str())
                                    .is_some_and(|s| !s.is_empty()) =>
                            {
                                let sig = obj.remove("signature").unwrap_or_default();
                                let thinking = obj
                                    .remove("thinking")
                                    .filter(|v| v.is_string())
                                    .unwrap_or_else(|| "".into());
                                blocks.push(json_obj(&mut [
                                    ("type", "thinking".into()),
                                    ("thinking", thinking),
                                    ("signature", sig),
                                ]));
                            }
                            Some("redacted_thinking")
                                if obj
                                    .get("data")
                                    .and_then(|d| d.as_str())
                                    .is_some_and(|d| !d.is_empty()) =>
                            {
                                let data = obj.remove("data").unwrap_or_default();
                                blocks.push(json_obj(&mut [
                                    ("type", "redacted_thinking".into()),
                                    ("data", data),
                                ]));
                            }
                            _ => {}
                        }
                    }
                    if !m.content.is_empty() {
                        blocks.push(json_obj(&mut [
                            ("type", "text".into()),
                            ("text", m.content.into()),
                        ]));
                    }
                    for call in m.tool_calls {
                        let input = serde_json::from_str::<serde_json::Value>(&call.arguments)
                            .unwrap_or_else(|_| serde_json::Value::Object(Default::default()));
                        blocks.push(json_obj(&mut [
                            ("type", "tool_use".into()),
                            ("id", call.id.into()),
                            ("name", call.name.into()),
                            ("input", input),
                        ]));
                    }
                    if !blocks.is_empty() {
                        messages.push(json_obj(&mut [
                            ("role", "assistant".into()),
                            ("content", serde_json::Value::Array(blocks)),
                        ]));
                    }
                }
                _ => {
                    let mut blocks: Vec<serde_json::Value> = Vec::new();
                    for img in m.images {
                        blocks.push(json_obj(&mut [
                            ("type", "image".into()),
                            (
                                "source",
                                json_obj(&mut [
                                    ("type", "base64".into()),
                                    ("media_type", img.media_type.into()),
                                    ("data", img.data_base64.into()),
                                ]),
                            ),
                        ]));
                    }
                    if !m.content.is_empty() {
                        blocks.push(json_obj(&mut [
                            ("type", "text".into()),
                            ("text", m.content.into()),
                        ]));
                    }
                    if blocks.is_empty() {
                        if messages
                            .last()
                            .and_then(|l| l.get("role").and_then(|r| r.as_str()))
                            != Some("user")
                        {
                            messages.push(json_obj(&mut [
                                ("role", "user".into()),
                                ("content", "".into()),
                            ]));
                        }
                    } else {
                        push_anthropic_user_blocks(&mut messages, blocks);
                    }
                }
            }
        }
        if let Some(schema) = output_schema {
            volatile_system.push(format!(
                "Return ONLY valid JSON conforming to this JSON Schema (no markdown fences):\n{schema}"
            ));
        }
        let mut tools: Vec<serde_json::Value> = req_tools
            .into_iter()
            .map(|t| {
                json_obj(&mut [
                    ("name", t.name.into()),
                    ("description", t.description.into()),
                    ("input_schema", t.schema),
                ])
            })
            .collect();
        let mut max_tokens = max_tokens.unwrap_or(8000);
        let mut body = serde_json::Map::new();
        body.insert("model".into(), model.id.as_str().into());
        if let Some(budget) = thinking_budget {
            max_tokens = max_tokens.max(budget.saturating_add(4096));
            body.insert(
                "thinking".into(),
                json_obj(&mut [("type", "enabled".into()), ("budget_tokens", budget.into())]),
            );
        }
        body.insert("max_tokens".into(), max_tokens.into());
        let mut sys_blocks = Vec::new();
        if !static_system.is_empty() {
            sys_blocks.push(json_obj(&mut [
                ("type", "text".into()),
                ("text", static_system.join("\n\n").into()),
                (
                    "cache_control",
                    json_obj(&mut [("type", "ephemeral".into())]),
                ),
            ]));
        }
        if !volatile_system.is_empty() {
            sys_blocks.push(json_obj(&mut [
                ("type", "text".into()),
                ("text", volatile_system.join("\n\n").into()),
            ]));
        }
        if !sys_blocks.is_empty() {
            body.insert("system".into(), serde_json::Value::Array(sys_blocks));
        }
        body.insert("messages".into(), serde_json::Value::Array(messages));
        if !tools.is_empty() {
            if let Some(last_tool) = tools.last_mut().and_then(|v| v.as_object_mut()) {
                last_tool.insert(
                    "cache_control".into(),
                    json_obj(&mut [("type", "ephemeral".into())]),
                );
            }
            body.insert("tools".into(), serde_json::Value::Array(tools));
        }
        body.insert("stream".into(), true.into());
        if thinking_budget.is_none()
            && let Some(temperature) = temperature
        {
            body.insert("temperature".into(), serde_json::json!(temperature));
        }
        (body, model)
    }

    #[async_trait]
    impl super::Provider for Anthropic {
        fn id(&self) -> &str {
            "anthropic"
        }
        async fn models(&self) -> Result<Vec<String>, ProviderError> {
            Ok(vec![
                "claude-sonnet-4-5".into(),
                "claude-opus-4-1".into(),
                "claude-haiku-4-5".into(),
            ])
        }
        async fn stream(
            &self,
            request: ChatRequest,
            cancel: CancellationToken,
        ) -> Result<BoxStream, ProviderError> {
            let provider_hint = if self.base_url.contains("minimax.io") {
                "minimax-code"
            } else if self.base_url.contains("minimaxi.com") {
                "minimax-code-cn"
            } else if self.base_url.contains("umans.ai") {
                "umans"
            } else {
                "anthropic"
            };
            let api_key = self
                .api_key
                .as_deref()
                .map(str::trim)
                .filter(|k| !k.is_empty());
            if self.require_api_key && api_key.is_none() {
                let hint = self.provider_hint.as_deref().unwrap_or(provider_hint);
                return Err(ProviderError {
                    kind: "auth".into(),
                    status: None,
                    message: missing_auth_message_for(hint, self.env_key_hint.as_deref()),
                    retryable: false,
                });
            }
            let url = format!("{}/messages", self.base_url);
            let estimated_input = estimate_input_tokens(&request);
            let (body, model) = build_anthropic_body(request);
            let handler = AnthropicHandler {
                errored: false,
                output_exact: false,
                model,
                estimated_input,
                blocks: Vec::new(),
                input: 0,
                output: 0,
                cache_read: 0,
                cache_write: 0,
                saw_usage: false,
                usage_emitted: false,
                output_bytes: 0,
                finished: false,
            };
            let has_version = has_header_ignore_ascii_case(
                self.headers.iter().map(|(k, _)| k.as_str()),
                "anthropic-version",
            );
            let has_auth = has_header_ignore_ascii_case(
                self.headers.iter().map(|(k, _)| k.as_str()),
                "authorization",
            );
            let has_api_key = has_header_ignore_ascii_case(
                self.headers.iter().map(|(k, _)| k.as_str()),
                "x-api-key",
            );
            let has_beta = has_header_ignore_ascii_case(
                self.headers.iter().map(|(k, _)| k.as_str()),
                "anthropic-beta",
            );
            let is_oauth = api_key.is_some_and(|k| k.starts_with("sk-ant-oat"));
            let resp = send_with_retry_for(&cancel, Some(provider_hint), || {
                let mut req = self
                    .client
                    .post(&url)
                    .header("content-type", "application/json");
                if !has_version {
                    req = req.header("anthropic-version", "2023-06-01");
                }
                if let Some(k) = api_key {
                    if is_oauth {
                        if !has_auth {
                            req = req.bearer_auth(k);
                        }
                        if !has_beta {
                            req = req.header("anthropic-beta", "oauth-2025-04-20");
                        }
                    } else if !has_api_key && !has_auth {
                        req = req.header("x-api-key", k);
                    }
                }
                for (name, value) in &self.headers {
                    req = req.header(name.as_str(), value.as_str());
                }
                req.json(&body)
            })
            .await?;
            Ok(sse_stream(resp, cancel, handler))
        }
    }
}

pub mod gemini {
    use super::*;
    use tokio_util::sync::CancellationToken;

    pub struct Gemini {
        pub base_url: String,
        pub api_key: Option<String>,
        pub client: reqwest::Client,
        pub headers: Vec<(String, String)>,
        pub require_api_key: bool,
        pub(crate) provider_hint: Option<String>,
        pub(crate) env_key_hint: Option<String>,
    }

    fn percent_encode_path(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        for b in s.bytes() {
            if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
                out.push(b as char);
            } else {
                out.push_str(&format!("%{b:02X}"));
            }
        }
        out
    }

    impl Gemini {
        pub fn new(api_key: Option<String>) -> Self {
            Self::with_base_url("https://generativelanguage.googleapis.com/v1beta", api_key)
        }

        pub fn with_base_url(base_url: &str, api_key: Option<String>) -> Self {
            Self {
                base_url: normalize_openai_compat_base(base_url),
                api_key,
                client: http_client(),
                headers: Vec::new(),
                require_api_key: true,
                provider_hint: None,
                env_key_hint: None,
            }
        }

        pub fn with_required_auth(mut self, required: bool) -> Self {
            self.require_api_key = required;
            self
        }

        pub(crate) fn with_provider_auth_env(
            mut self,
            provider_id: &str,
            env_key: Option<&str>,
            required: bool,
        ) -> Self {
            self.provider_hint = Some(provider_id.to_string());
            self.env_key_hint = env_key
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_string);
            self.require_api_key = required && !is_loopback_url(&self.base_url);
            self
        }
    }

    struct GeminiHandler {
        /// An error was already reported for this turn.
        errored: bool,
        model: ModelRef,
        estimated_input: u64,
        next_call: u64,
        input: u64,
        output: u64,
        cache_read: u64,
        saw_usage: bool,
        usage_emitted: bool,
        output_bytes: u64,
        finished: bool,
    }

    impl GeminiHandler {
        fn emit_usage(&mut self, out: &mut Vec<Result<ChatEvent, ProviderError>>) {
            if self.usage_emitted {
                return;
            }
            let (input, output, cache_read, estimated) = if self.saw_usage {
                (self.input, self.output, self.cache_read, false)
            } else {
                (self.estimated_input, self.output_bytes / 4, 0, true)
            };
            let cost = usage_cost(&self.model, input, output, cache_read, 0);
            out.push(Ok(ChatEvent::Usage {
                input,
                output,
                cache_read,
                cache_write: 0,
                cost,
                estimated,
            }));
            self.usage_emitted = true;
        }
    }

    fn make_gemini_item(
        kind: &str,
        thought: bool,
        text: Option<&str>,
        sig: Option<&str>,
        call_id: Option<&str>,
    ) -> serde_json::Value {
        let mut m = serde_json::Map::new();
        m.insert("type".into(), serde_json::Value::String(kind.into()));
        if thought {
            m.insert("thought".into(), serde_json::Value::Bool(true));
        }
        if let Some(t) = text {
            m.insert("text".into(), serde_json::Value::String(t.into()));
        }
        if let Some(s) = sig {
            m.insert(
                "thoughtSignature".into(),
                serde_json::Value::String(s.into()),
            );
        }
        if let Some(id) = call_id {
            m.insert("call_id".into(), serde_json::Value::String(id.into()));
        }
        serde_json::Value::Object(m)
    }

    impl SseHandler for GeminiHandler {
        fn event(&mut self, data: &str) -> Vec<Result<ChatEvent, ProviderError>> {
            let mut out = Vec::new();
            let data = data.trim();
            if data.is_empty() {
                return out;
            }
            let v = match serde_json::from_str::<serde_json::Value>(data) {
                Ok(v) => v,
                Err(e) => {
                    self.errored = true;
                    out.push(Ok(ChatEvent::Error(ProviderError {
                        kind: "decode".into(),
                        status: None,
                        message: truncate_body(&e.to_string()),
                        retryable: false,
                    })));
                    return out;
                }
            };
            if let Some(error) = v.get("error") {
                self.errored = true;
                let message = error
                    .get("message")
                    .and_then(|m| m.as_str())
                    .unwrap_or("gemini stream error");
                out.push(Ok(ChatEvent::Error(http_error(
                    error.get("code").and_then(|c| c.as_u64()).unwrap_or(500) as u16,
                    message,
                ))));
                return out;
            }
            if let Some(usage) = v.get("usageMetadata").filter(|u| u.is_object()) {
                self.input = usage
                    .get("promptTokenCount")
                    .and_then(|x| x.as_u64())
                    .unwrap_or(self.input);
                // Thinking tokens are billed as output, so they belong in the
                // output count: leaving them out under-bills every thinking
                // model.
                let thoughts = usage
                    .get("thoughtsTokenCount")
                    .and_then(|x| x.as_u64())
                    .unwrap_or(0);
                self.output = usage
                    .get("candidatesTokenCount")
                    .and_then(|x| x.as_u64())
                    .unwrap_or(self.output)
                    + thoughts;
                self.cache_read = usage
                    .get("cachedContentTokenCount")
                    .and_then(|x| x.as_u64())
                    .unwrap_or(self.cache_read);
                self.saw_usage = true;
            }
            let Some(candidates) = v.get("candidates").and_then(|c| c.as_array()) else {
                return out;
            };
            for candidate in candidates {
                if let Some(parts) = candidate
                    .get("content")
                    .and_then(|c| c.get("parts"))
                    .and_then(|p| p.as_array())
                {
                    for part in parts {
                        let thought_sig = part
                            .get("thoughtSignature")
                            .and_then(|s| s.as_str())
                            .filter(|s| !s.is_empty());
                        let is_thought =
                            part.get("thought").and_then(|t| t.as_bool()) == Some(true);
                        if let Some(text) = part
                            .get("text")
                            .and_then(|t| t.as_str())
                            .filter(|t| !t.is_empty())
                        {
                            if is_thought {
                                out.push(Ok(ChatEvent::ReasoningDelta(text.to_string())));
                                out.push(Ok(ChatEvent::ReasoningItem(make_gemini_item(
                                    "gemini_thought",
                                    true,
                                    Some(text),
                                    thought_sig,
                                    None,
                                ))));
                            } else {
                                self.output_bytes += text.len() as u64;
                                out.push(Ok(ChatEvent::TextDelta(text.to_string())));
                                if let Some(sig) = thought_sig {
                                    out.push(Ok(ChatEvent::ReasoningItem(make_gemini_item(
                                        "gemini_text_signature",
                                        false,
                                        None,
                                        Some(sig),
                                        None,
                                    ))));
                                }
                            }
                        } else if let Some(sig) = thought_sig
                            && part.get("functionCall").is_none()
                        {
                            let kind = if is_thought {
                                "gemini_thought"
                            } else {
                                "gemini_text_signature"
                            };
                            out.push(Ok(ChatEvent::ReasoningItem(make_gemini_item(
                                kind,
                                is_thought,
                                None,
                                Some(sig),
                                None,
                            ))));
                        }
                        if let Some(call) = part.get("functionCall") {
                            // Gemini has no call id of its own; mint a unique one
                            // so parallel calls do not collide.
                            let id = format!("call_{}", self.next_call);
                            self.next_call += 1;
                            let name = call
                                .get("name")
                                .and_then(|n| n.as_str())
                                .unwrap_or("tool")
                                .to_string();
                            let args = call
                                .get("args")
                                .cloned()
                                .unwrap_or_else(|| serde_json::Value::Object(Default::default()));
                            let call_sig = thought_sig.or_else(|| {
                                call.get("thoughtSignature")
                                    .and_then(|s| s.as_str())
                                    .filter(|s| !s.is_empty())
                            });
                            if let Some(sig) = call_sig {
                                out.push(Ok(ChatEvent::ReasoningItem(make_gemini_item(
                                    "gemini_thought_signature",
                                    false,
                                    None,
                                    Some(sig),
                                    Some(&id),
                                ))));
                            }
                            out.push(Ok(ChatEvent::ToolCallStart {
                                id: id.clone(),
                                name,
                            }));
                            out.push(Ok(ChatEvent::ToolCallEnd { id, args }));
                        }
                    }
                }
                if let Some(reason) = candidate.get("finishReason").and_then(|r| r.as_str()) {
                    let reason = match reason {
                        "STOP" => "stop",
                        "MAX_TOKENS" => "length",
                        other => other,
                    };
                    self.emit_usage(&mut out);
                    if !self.finished {
                        out.push(Ok(ChatEvent::Finish {
                            reason: reason.to_string(),
                        }));
                        self.finished = true;
                    }
                }
            }
            out
        }

        fn end(&mut self) -> Vec<Result<ChatEvent, ProviderError>> {
            let mut out = Vec::new();
            if self.errored {
                // The turn already failed; the truncated end adds nothing.
                return out;
            }
            if !self.finished {
                // The stream ended before the candidate finished: the turn is
                // truncated, not complete.
                out.push(Err(ProviderError {
                    kind: "stream".into(),
                    status: None,
                    message: "provider closed the stream before the turn ended".into(),
                    retryable: true,
                }));
                return out;
            }
            self.emit_usage(&mut out);
            out
        }
    }

    fn push_gemini_user_parts(
        contents: &mut Vec<serde_json::Value>,
        mut parts: Vec<serde_json::Value>,
    ) {
        if parts.is_empty() {
            return;
        }
        if let Some(last) = contents.last_mut()
            && last.get("role").and_then(|r| r.as_str()) == Some("user")
            && let Some(existing) = last.get_mut("parts").and_then(|p| p.as_array_mut())
        {
            existing.append(&mut parts);
            return;
        }
        contents.push(serde_json::json!({
            "role": "user",
            "parts": parts,
        }));
    }

    fn sanitize_gemini_schema(value: &mut serde_json::Value) {
        let Some(obj) = value.as_object_mut() else {
            if let Some(arr) = value.as_array_mut() {
                for item in arr {
                    sanitize_gemini_schema(item);
                }
            }
            return;
        };
        for key in [
            "additionalProperties",
            "$schema",
            "$id",
            "$comment",
            "$anchor",
            "$dynamicAnchor",
            "$dynamicRef",
            "$vocabulary",
            "unevaluatedProperties",
            "unevaluatedItems",
            "examples",
            "propertyNames",
        ] {
            obj.remove(key);
        }
        for map_key in ["properties", "$defs", "definitions", "patternProperties"] {
            if let Some(map) = obj.get_mut(map_key).and_then(|v| v.as_object_mut()) {
                for sub in map.values_mut() {
                    sanitize_gemini_schema(sub);
                }
            }
        }
        for key in [
            "items",
            "additionalItems",
            "prefixItems",
            "anyOf",
            "oneOf",
            "allOf",
            "not",
            "if",
            "then",
            "else",
            "contains",
        ] {
            if let Some(sub) = obj.get_mut(key) {
                sanitize_gemini_schema(sub);
            }
        }
    }

    fn is_gemini_3_or_newer(model_id: &str) -> bool {
        let trimmed = model_id.trim();
        let short = trimmed.rsplit('/').next().unwrap_or(trimmed);
        if freedas_core::starts_with_ascii_ci(short, "gemini-") {
            let rest = &short["gemini-".len()..];
            if let Some(major) = rest
                .split(|c: char| !c.is_ascii_digit())
                .next()
                .and_then(|d| d.parse::<u32>().ok())
            {
                return major >= 3;
            }
        }
        false
    }

    fn gemini_thinking_config(
        model_id: &str,
        variant: &str,
    ) -> Option<(serde_json::Value, Option<u32>)> {
        let v = variant.trim();
        if is_gemini_3_or_newer(model_id) {
            let level = if v.eq_ignore_ascii_case("minimal") {
                "MINIMAL"
            } else if v.eq_ignore_ascii_case("low") {
                "LOW"
            } else if v.eq_ignore_ascii_case("medium") || v.eq_ignore_ascii_case("med") {
                "MEDIUM"
            } else if v.eq_ignore_ascii_case("high")
                || v.eq_ignore_ascii_case("xhigh")
                || v.eq_ignore_ascii_case("max")
            {
                "HIGH"
            } else {
                return None;
            };
            return Some((
                serde_json::json!({
                    "thinkingLevel": level,
                    "includeThoughts": true,
                }),
                None,
            ));
        }
        let mut budget = super::variant_thinking_budget(v)?;
        if freedas_core::contains_ascii_ci(model_id, "flash") {
            budget = budget.min(24576);
        }
        Some((
            serde_json::json!({
                "thinkingBudget": budget,
                "includeThoughts": true,
            }),
            Some(budget),
        ))
    }

    fn build_gemini_body(
        request: ChatRequest,
    ) -> (serde_json::Map<String, serde_json::Value>, ModelRef) {
        let thinking = request
            .model
            .variant
            .as_deref()
            .and_then(|variant| gemini_thinking_config(&request.model.id, variant));
        let mut tool_names: std::collections::HashMap<String, String> =
            std::collections::HashMap::new();
        for m in &request.messages {
            for call in &m.tool_calls {
                tool_names.insert(call.id.clone(), call.name.clone());
            }
        }
        let ChatRequest {
            model,
            mut system,
            messages: req_messages,
            tools: req_tools,
            temperature,
            max_tokens,
            output_schema,
            ..
        } = request;
        let mut contents = Vec::with_capacity(req_messages.len());
        for m in req_messages {
            if m.role == "system" {
                if !m.content.is_empty() {
                    system.push(m.content);
                }
            } else if m.role == "tool" || m.tool_call_id.is_some() {
                let id = m.tool_call_id.unwrap_or_default();
                let name = tool_names.get(&id).map(String::as_str).unwrap_or(&id);
                push_gemini_user_parts(
                    &mut contents,
                    vec![serde_json::json!({
                        "functionResponse": {
                            "name": name,
                            "response": {"result": m.content},
                        }
                    })],
                );
            } else if m.role == "assistant" {
                let mut parts: Vec<serde_json::Value> = Vec::new();
                let mut text_sig: Option<String> = None;
                let mut call_sigs: std::collections::HashMap<String, String> =
                    std::collections::HashMap::new();
                for item in m.reasoning_items {
                    let serde_json::Value::Object(mut obj) = item else {
                        continue;
                    };
                    match obj.get("type").and_then(|t| t.as_str()) {
                        Some("gemini_thought") => {
                            let text_val = obj.remove("text").filter(|v| v.is_string());
                            let sig_val = obj
                                .remove("thoughtSignature")
                                .filter(|v| v.as_str().is_some_and(|s| !s.is_empty()));
                            if sig_val.is_none()
                                && let Some(serde_json::Value::String(ref t)) = text_val
                                && let Some(prev) = parts.last_mut().and_then(|p| p.as_object_mut())
                                && prev.get("thought").and_then(|v| v.as_bool()) == Some(true)
                                && !prev.contains_key("thoughtSignature")
                                && let Some(serde_json::Value::String(prev_text)) =
                                    prev.get_mut("text")
                            {
                                prev_text.push_str(t);
                                continue;
                            }
                            let mut part = serde_json::Map::new();
                            part.insert("thought".into(), serde_json::Value::Bool(true));
                            if let Some(t) = text_val {
                                part.insert("text".into(), t);
                            }
                            if let Some(s) = sig_val {
                                part.insert("thoughtSignature".into(), s);
                            }
                            parts.push(serde_json::Value::Object(part));
                        }
                        Some("gemini_text_signature") => {
                            if let Some(serde_json::Value::String(s)) =
                                obj.remove("thoughtSignature")
                                && !s.is_empty()
                            {
                                text_sig = Some(s);
                            }
                        }
                        Some("gemini_thought_signature") => {
                            if let (
                                Some(serde_json::Value::String(cid)),
                                Some(serde_json::Value::String(s)),
                            ) = (obj.remove("call_id"), obj.remove("thoughtSignature"))
                                && !s.is_empty()
                            {
                                call_sigs.insert(cid, s);
                            }
                        }
                        _ => {}
                    }
                }
                if !m.content.is_empty() || text_sig.is_some() {
                    let mut part = serde_json::Map::new();
                    part.insert("text".into(), serde_json::Value::String(m.content));
                    if let Some(sig) = text_sig {
                        part.insert("thoughtSignature".into(), serde_json::Value::String(sig));
                    }
                    parts.push(serde_json::Value::Object(part));
                }
                for call in m.tool_calls {
                    let args = serde_json::from_str::<serde_json::Value>(&call.arguments)
                        .unwrap_or_else(|_| serde_json::Value::Object(Default::default()));
                    let sig = call_sigs.remove(&call.id);
                    let mut part = serde_json::Map::new();
                    part.insert(
                        "functionCall".into(),
                        serde_json::json!({"name": call.name, "args": args}),
                    );
                    if let Some(sig) = sig {
                        part.insert("thoughtSignature".into(), serde_json::Value::String(sig));
                    }
                    parts.push(serde_json::Value::Object(part));
                }
                if !parts.is_empty() {
                    contents.push(serde_json::json!({"role": "model", "parts": parts}));
                }
            } else {
                let mut parts = Vec::new();
                if !m.content.is_empty() {
                    parts.push(serde_json::json!({"text": m.content}));
                }
                for img in m.images {
                    parts.push(serde_json::json!({
                        "inlineData": {
                            "mimeType": img.media_type,
                            "data": img.data_base64,
                        }
                    }));
                }
                if parts.is_empty() {
                    if contents
                        .last()
                        .and_then(|l| l.get("role").and_then(|r| r.as_str()))
                        != Some("user")
                    {
                        contents.push(serde_json::json!({"role": "user", "parts": [{"text": ""}]}));
                    }
                } else {
                    push_gemini_user_parts(&mut contents, parts);
                }
            }
        }
        let mut function_declarations = Vec::with_capacity(req_tools.len());
        for t in req_tools {
            // Gemini rejects `additionalProperties` and other JSON-schema extensions.
            let mut schema = t.schema;
            sanitize_gemini_schema(&mut schema);
            function_declarations.push(serde_json::json!({
                "name": t.name,
                "description": t.description,
                "parameters": schema,
            }));
        }
        let mut max_output_tokens = max_tokens.unwrap_or(8000);
        let mut generation = serde_json::Map::new();
        if let Some((thinking_cfg, min_budget)) = thinking {
            if let Some(budget) = min_budget {
                max_output_tokens = max_output_tokens.max(budget.saturating_add(4096));
            }
            generation.insert("thinkingConfig".into(), thinking_cfg);
        }
        generation.insert(
            "maxOutputTokens".into(),
            serde_json::json!(max_output_tokens),
        );
        if let Some(temperature) = temperature {
            generation.insert("temperature".into(), serde_json::json!(temperature));
        }
        if let Some(mut cleaned) = output_schema {
            sanitize_gemini_schema(&mut cleaned);
            generation.insert(
                "responseMimeType".into(),
                serde_json::Value::String("application/json".into()),
            );
            generation.insert("responseSchema".into(), cleaned);
        }
        let mut body = serde_json::Map::new();
        if !system.is_empty() {
            body.insert(
                "systemInstruction".into(),
                serde_json::json!({"parts": [{"text": system.join("\n\n")}]}),
            );
        }
        body.insert("contents".into(), serde_json::Value::Array(contents));
        if !function_declarations.is_empty() {
            body.insert(
                "tools".into(),
                serde_json::json!([{"functionDeclarations": function_declarations}]),
            );
        }
        body.insert(
            "generationConfig".into(),
            serde_json::Value::Object(generation),
        );
        (body, model)
    }

    #[async_trait]
    impl super::Provider for Gemini {
        fn id(&self) -> &str {
            "google"
        }
        async fn models(&self) -> Result<Vec<String>, ProviderError> {
            Ok(vec!["gemini-2.0-flash".into(), "gemini-2.0-pro".into()])
        }
        async fn stream(
            &self,
            request: ChatRequest,
            cancel: CancellationToken,
        ) -> Result<BoxStream, ProviderError> {
            let api_key = self
                .api_key
                .as_deref()
                .map(str::trim)
                .filter(|k| !k.is_empty());
            if self.require_api_key && api_key.is_none() {
                let hint = self.provider_hint.as_deref().unwrap_or("google");
                return Err(ProviderError {
                    kind: "auth".into(),
                    status: None,
                    message: missing_auth_message_for(hint, self.env_key_hint.as_deref()),
                    retryable: false,
                });
            }
            // The key travels in a header: a URL would reach error messages.
            // Model ids are percent-encoded: a `/` or space must not split the path.
            let url = format!(
                "{}/models/{}:streamGenerateContent?alt=sse",
                self.base_url.trim_end_matches('/'),
                percent_encode_path(&request.model.id)
            );
            let estimated_input = estimate_input_tokens(&request);
            let (body, model) = build_gemini_body(request);
            let handler = GeminiHandler {
                errored: false,
                model,
                estimated_input,
                next_call: 0,
                input: 0,
                output: 0,
                cache_read: 0,
                saw_usage: false,
                usage_emitted: false,
                output_bytes: 0,
                finished: false,
            };
            let has_goog_key = has_header_ignore_ascii_case(
                self.headers.iter().map(|(k, _)| k.as_str()),
                "x-goog-api-key",
            );
            let resp = send_with_retry_for(&cancel, Some("google"), || {
                let mut req = self
                    .client
                    .post(&url)
                    .header("content-type", "application/json");
                if !has_goog_key && let Some(k) = api_key {
                    req = req.header("x-goog-api-key", k);
                }
                for (name, value) in &self.headers {
                    req = req.header(name.as_str(), value.as_str());
                }
                req.json(&body)
            })
            .await?;
            Ok(sse_stream(resp, cancel, handler))
        }
    }
}

pub mod antigravity;
pub mod auth_status;
pub mod credentials;
pub mod oauth;
pub mod responses;

pub use auth_status::{
    ActiveAuthStatus, AuthSnapshot, AuthSource, LoginMethodInfo, LoginMethodKind,
    ProviderAuthStatus, active_auth_status, apply_context_window_overrides, configured_catalog,
    configured_catalog_with_extras, configured_catalog_with_home, configured_providers,
    discover_configured_custom_models, discover_custom_models, discover_local_models,
    is_provider_configured, known_provider_ids, provider_login_method_summary,
    provider_login_methods,
};
pub use credentials::{
    SaveKeyOutcome, masked_key_preview, normalize_provider_id, save_api_key,
    save_api_key_from_reader,
};

#[cfg(test)]
pub(crate) mod test_env {
    use std::sync::Mutex;

    pub(crate) static LOCK: Mutex<()> = Mutex::new(());
    pub(crate) const PROVIDER_BASE_VARS: &[&str] = &[
        "ANTHROPIC_BASE_URL",
        "GEMINI_BASE_URL",
        "OPENAI_BASE_URL",
        "OPENAI_CODEX_BASE_URL",
        "FREEDAS_OPENAI_WIRE_API",
    ];

    pub(crate) struct EnvGuard(Vec<(&'static str, Option<String>)>);

    impl EnvGuard {
        pub(crate) fn clear(vars: &[&'static str]) -> Self {
            let saved = vars
                .iter()
                .map(|&v| {
                    let prev = std::env::var(v).ok();
                    unsafe { std::env::remove_var(v) };
                    (v, prev)
                })
                .collect();
            Self(saved)
        }

        pub(crate) fn set(&self, var: &'static str, val: &str) {
            unsafe { std::env::set_var(var, val) };
        }
    }

    impl Drop for EnvGuard {
        fn drop(&mut self) {
            for (var, prev) in &self.0 {
                match prev {
                    Some(v) => unsafe { std::env::set_var(var, v) },
                    None => unsafe { std::env::remove_var(var) },
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::StreamExt;
    use serde_json::Value;
    use tokio_util::sync::CancellationToken;
    use wiremock::matchers::{method, path};
    use wiremock::{Match, Mock, MockServer, Request, ResponseTemplate};

    fn request(provider: &str, model: &str) -> ChatRequest {
        ChatRequest {
            model: ModelRef {
                provider: provider.into(),
                id: model.into(),
                variant: None,
            },
            system: vec![],
            messages: vec![ChatMessage::new("user", "hi")],
            tools: vec![],
            temperature: None,
            max_tokens: None,
            metadata: Default::default(),
            output_schema: None,
        }
    }

    fn sse(body: &str) -> ResponseTemplate {
        ResponseTemplate::new(200)
            .set_body_string(body)
            .insert_header("content-type", "text/event-stream")
    }

    #[test]
    fn a_provider_error_body_does_not_echo_the_key() {
        let body =
            r#"{"error":{"message":"Incorrect API key provided: sk-proj-abcd1234efgh5678"}}"#;
        let out = truncate_body(body);
        assert!(!out.contains("sk-proj-abcd1234efgh5678"), "{out}");
        assert!(out.contains("[REDACTED]"), "{out}");
    }

    #[test]
    fn a_provider_error_body_is_capped() {
        let body = "x".repeat(MAX_ERROR_BODY * 2);
        let out = truncate_body(&body);
        assert!(out.len() < MAX_ERROR_BODY + 64, "{}", out.len());
    }

    #[tokio::test]
    async fn openai_keeps_two_tool_calls_apart_without_an_index() {
        let server = MockServer::start().await;
        let body = concat!(
            "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"id\":\"call_a\",\"function\":{\"name\":\"read\",\"arguments\":\"{\\\"path\\\":\\\"a\\\"}\"}}]}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"id\":\"call_b\",\"function\":{\"name\":\"write\",\"arguments\":\"{\\\"path\\\":\\\"b\\\"}\"}}]}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n",
            "data: [DONE]\n\n",
        );
        Mock::given(method("POST"))
            .and(path("/v1/chat/completions"))
            .respond_with(sse(body))
            .mount(&server)
            .await;
        let provider =
            openai_compatible::OpenAiCompatible::new(&format!("{}/v1", server.uri()), None);
        let mut stream = provider
            .stream(request("openai", "gpt-4o-mini"), CancellationToken::new())
            .await
            .unwrap();
        let mut starts = Vec::new();
        let mut ends = Vec::new();
        while let Some(ev) = stream.next().await {
            match ev.unwrap() {
                ChatEvent::ToolCallStart { id, name } => starts.push((id, name)),
                ChatEvent::ToolCallEnd { id, args } => ends.push((id, args)),
                _ => {}
            }
        }
        assert_eq!(starts.len(), 2, "starts: {starts:?}");
        assert_eq!(ends.len(), 2, "ends: {ends:?}");
        assert_eq!(starts[0].1, "read");
        assert_eq!(starts[1].1, "write");
        assert_eq!(ends[0].0, starts[0].0, "the id must match the start");
        assert_eq!(ends[1].0, starts[1].0, "the id must match the start");
        assert_eq!(ends[0].1["path"], "a");
        assert_eq!(ends[1].1["path"], "b");
    }

    #[tokio::test]
    async fn openai_tool_call_id_is_stable_between_start_and_end() {
        let server = MockServer::start().await;
        // The name arrives before the id: the announced id must not change.
        let body = concat!(
            "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"name\":\"read\",\"arguments\":\"\"}}]}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_real\",\"function\":{\"arguments\":\"{\\\"path\\\":\\\"a\\\"}\"}}]}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n",
            "data: [DONE]\n\n",
        );
        Mock::given(method("POST"))
            .and(path("/v1/chat/completions"))
            .respond_with(sse(body))
            .mount(&server)
            .await;
        let provider =
            openai_compatible::OpenAiCompatible::new(&format!("{}/v1", server.uri()), None);
        let mut stream = provider
            .stream(request("openai", "gpt-4o-mini"), CancellationToken::new())
            .await
            .unwrap();
        let mut starts = Vec::new();
        let mut ends = Vec::new();
        while let Some(ev) = stream.next().await {
            match ev.unwrap() {
                ChatEvent::ToolCallStart { id, .. } => starts.push(id),
                ChatEvent::ToolCallEnd { id, args } => ends.push((id, args)),
                _ => {}
            }
        }
        assert_eq!(starts.len(), 1);
        assert_eq!(ends.len(), 1);
        assert_eq!(
            starts[0], ends[0].0,
            "the id must not change after the start"
        );
        assert_eq!(ends[0].1["path"], "a");
    }

    #[tokio::test]
    async fn invalid_tool_arguments_reach_the_model_instead_of_ending_the_run() {
        let server = MockServer::start().await;
        let body = concat!(
            "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_a\",\"function\":{\"name\":\"write\",\"arguments\":\"{\\\"path\\\": \\\"a\\\"\"}}]}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n",
            "data: [DONE]\n\n",
        );
        Mock::given(method("POST"))
            .and(path("/v1/chat/completions"))
            .respond_with(sse(body))
            .mount(&server)
            .await;
        let provider =
            openai_compatible::OpenAiCompatible::new(&format!("{}/v1", server.uri()), None);
        let mut stream = provider
            .stream(request("openai", "gpt-4o-mini"), CancellationToken::new())
            .await
            .unwrap();
        let mut ended = None;
        let mut errors = 0;
        while let Some(ev) = stream.next().await {
            match ev.unwrap() {
                ChatEvent::ToolCallEnd { args, .. } => ended = Some(args),
                ChatEvent::Error(_) => errors += 1,
                _ => {}
            }
        }
        assert_eq!(errors, 0, "the invalid arguments ended the run");
        let args = ended.expect("the call must end");
        assert!(
            args.is_string(),
            "the raw arguments must reach the model: {args:?}"
        );
        assert!(args.as_str().unwrap().contains("\"path\""));
    }

    #[tokio::test]
    async fn a_transport_error_does_not_finish_the_turn() {
        // A server that answers with headers and then drops the connection.
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            use tokio::io::AsyncReadExt;
            use tokio::io::AsyncWriteExt;
            let (mut socket, _) = listener.accept().await.unwrap();
            // Read the request first: closing before the request is complete
            // would fail the send instead of the stream.
            let mut buf = Vec::new();
            let mut chunk = [0u8; 1024];
            loop {
                let n = socket.read(&mut chunk).await.unwrap_or(0);
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&chunk[..n]);
                if buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    break;
                }
            }
            let _ = socket
                .write_all(b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\n\r\ndata: {\"choices\":[{\"delta\":{\"content\":\"hi\"}}]}\n\n")
                .await;
            // Drop the connection mid-stream.
        });
        let provider = openai_compatible::OpenAiCompatible::new(&format!("http://{addr}/v1"), None);
        let mut stream = provider
            .stream(request("openai", "gpt-4o-mini"), CancellationToken::new())
            .await
            .unwrap();
        let mut finished = false;
        let mut failed = false;
        while let Some(ev) = stream.next().await {
            match ev {
                Ok(ChatEvent::Finish { .. }) => finished = true,
                Ok(ChatEvent::Error(_)) | Err(_) => failed = true,
                _ => {}
            }
        }
        assert!(failed, "the broken stream must be reported");
        assert!(!finished, "a broken stream must not finish the turn");
    }

    #[tokio::test]
    async fn openai_stream_parses_text_and_tool() {
        let server = MockServer::start().await;
        let body = concat!(
            "data: {\"choices\":[{\"delta\":{\"content\":\"Hel\"},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"content\":\"lo\"},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_1\",\"function\":{\"name\":\"read\",\"arguments\":\"{\\\"path\\\":\\\"a.txt\\\"}\"}}]},\"finish_reason\":null}]}\n\n",
            "data: {\"usage\":{\"prompt_tokens\":12,\"completion_tokens\":7}}\n\n",
            "data: [DONE]\n\n",
        );
        Mock::given(method("POST"))
            .and(path("/v1/chat/completions"))
            .respond_with(sse(body))
            .mount(&server)
            .await;
        let provider =
            openai_compatible::OpenAiCompatible::new(&format!("{}/v1", server.uri()), None);
        let mut stream = provider
            .stream(request("openai", "gpt-4o-mini"), CancellationToken::new())
            .await
            .unwrap();
        let mut text = String::new();
        let mut saw_usage = false;
        while let Some(ev) = stream.next().await {
            match ev.unwrap() {
                ChatEvent::TextDelta(t) => text.push_str(&t),
                ChatEvent::ToolCallStart { name, .. } => assert_eq!(name, "read"),
                ChatEvent::ToolCallArgsDelta { delta, .. } => assert!(delta.contains("a.txt")),
                ChatEvent::Usage { input, output, .. } => {
                    assert_eq!((input, output), (12, 7));
                    saw_usage = true;
                }
                _ => {}
            }
        }
        assert_eq!(text, "Hello");
        assert!(saw_usage);
    }

    #[tokio::test]
    async fn anthropic_accumulates_tool_arguments() {
        let server = MockServer::start().await;
        let body = concat!(
            "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":10,\"output_tokens\":1,\"cache_read_input_tokens\":4}}}\n\n",
            "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"tool_use\",\"id\":\"toolu_1\",\"name\":\"read\",\"input\":{}}}\n\n",
            "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"path\\\":\"}}\n\n",
            "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"\\\"a.txt\\\"}\"}}\n\n",
            "data: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
            "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\"},\"usage\":{\"output_tokens\":7}}\n\n",
            "data: {\"type\":\"message_stop\"}\n\n",
        );
        Mock::given(method("POST"))
            .and(path("/v1/messages"))
            .respond_with(sse(body))
            .mount(&server)
            .await;
        let provider = anthropic::Anthropic::with_base_url(
            &format!("{}/v1", server.uri()),
            Some("test".into()),
        );
        let mut stream = provider
            .stream(
                request("anthropic", "claude-sonnet-4-5"),
                CancellationToken::new(),
            )
            .await
            .unwrap();
        let mut ended = None;
        let mut usage = None;
        while let Some(ev) = stream.next().await {
            match ev.unwrap() {
                ChatEvent::ToolCallEnd { id, args } => {
                    assert_eq!(id, "toolu_1");
                    ended = Some(args);
                }
                ChatEvent::Usage {
                    input,
                    output,
                    cache_read,
                    ..
                } => usage = Some((input, output, cache_read)),
                _ => {}
            }
        }
        assert_eq!(ended, Some(serde_json::json!({"path": "a.txt"})));
        assert_eq!(usage, Some((10, 7, 4)));
    }

    #[tokio::test]
    async fn anthropic_maps_tool_messages_and_hoists_system() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/messages"))
            .respond_with(sse("data: {\"type\":\"message_stop\"}\n\n"))
            .mount(&server)
            .await;
        let provider = anthropic::Anthropic::with_base_url(
            &format!("{}/v1", server.uri()),
            Some("test".into()),
        );
        let mut req = request("anthropic", "claude-sonnet-4-5");
        req.system = vec!["base".into()];
        req.tools = vec![
            ToolSchema {
                name: "read".into(),
                description: "Read file".into(),
                schema: serde_json::json!({"type": "object"}),
            },
            ToolSchema {
                name: "grep".into(),
                description: "Search files".into(),
                schema: serde_json::json!({"type": "object"}),
            },
        ];
        req.messages = vec![
            ChatMessage::new("user", "hi"),
            ChatMessage::new("system", "extra rule"),
            ChatMessage {
                role: "assistant".into(),
                content: String::new(),
                tool_calls: vec![ToolCallRef {
                    id: "toolu_1".into(),
                    name: "read".into(),
                    arguments: "{\"path\":\"a.txt\"}".into(),
                }],
                tool_call_id: None,
                images: Vec::new(),
                reasoning_items: Vec::new(),
            },
            ChatMessage {
                tool_call_id: Some("toolu_1".into()),
                ..ChatMessage::new("tool", "file body")
            },
        ];
        let _stream = provider
            .stream(req, CancellationToken::new())
            .await
            .unwrap();
        let received = server.received_requests().await.unwrap();
        let body: Value = serde_json::from_slice(&received[0].body).unwrap();
        let sys_blocks = body["system"].as_array().expect("system array blocks");
        assert_eq!(sys_blocks.len(), 1);
        assert_eq!(sys_blocks[0]["type"], "text");
        assert_eq!(
            sys_blocks[0]["cache_control"],
            serde_json::json!({"type": "ephemeral"})
        );
        let system = sys_blocks[0]["text"].as_str().unwrap_or_default();
        assert!(system.contains("base") && system.contains("extra rule"));
        let tools = body["tools"].as_array().expect("tools array");
        assert_eq!(tools.len(), 2);
        assert!(tools[0].get("cache_control").is_none());
        assert_eq!(
            tools[1]["cache_control"],
            serde_json::json!({"type": "ephemeral"})
        );
        let messages = body["messages"].as_array().unwrap();
        assert_eq!(messages.len(), 3);
        assert_eq!(messages[0]["role"], "user");
        assert_eq!(messages[1]["role"], "assistant");
        assert_eq!(messages[1]["content"][0]["type"], "tool_use");
        assert_eq!(messages[1]["content"][0]["id"], "toolu_1");
        assert_eq!(messages[2]["role"], "user");
        assert_eq!(messages[2]["content"][0]["type"], "tool_result");
        assert_eq!(messages[2]["content"][0]["tool_use_id"], "toolu_1");
    }

    struct NoNullOptionals;

    impl Match for NoNullOptionals {
        fn matches(&self, request: &Request) -> bool {
            let Ok(v) = serde_json::from_slice::<Value>(&request.body) else {
                return false;
            };
            let Some(obj) = v.as_object() else {
                return false;
            };
            !obj.contains_key("temperature") && !obj.contains_key("max_tokens")
        }
    }

    #[tokio::test]
    async fn openai_body_omits_none_optionals() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/chat/completions"))
            .and(NoNullOptionals)
            .respond_with(sse("data: [DONE]\n\n"))
            .mount(&server)
            .await;
        let provider =
            openai_compatible::OpenAiCompatible::new(&format!("{}/v1", server.uri()), None);
        let mut stream = provider
            .stream(request("openai", "gpt-4o-mini"), CancellationToken::new())
            .await
            .unwrap();
        while stream.next().await.is_some() {}
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn retries_retryable_status_then_succeeds() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v1/models"))
            .respond_with(
                ResponseTemplate::new(429)
                    .insert_header("retry-after", "0")
                    .set_body_string("rate limited"),
            )
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/v1/models"))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"data":[{"id":"m-1"}]}"#))
            .mount(&server)
            .await;
        let provider =
            openai_compatible::OpenAiCompatible::new(&format!("{}/v1", server.uri()), None);
        assert_eq!(provider.models().await.unwrap(), vec!["m-1".to_string()]);
        assert_eq!(server.received_requests().await.unwrap().len(), 2);
    }

    #[tokio::test]
    async fn huge_retry_after_fails_fast_instead_of_sleeping() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v1/models"))
            .respond_with(
                ResponseTemplate::new(429)
                    .insert_header("retry-after", "999999")
                    .set_body_string("quota exhausted"),
            )
            .mount(&server)
            .await;
        let provider =
            openai_compatible::OpenAiCompatible::new(&format!("{}/v1", server.uri()), None);
        let start = std::time::Instant::now();
        let err = provider
            .models()
            .await
            .expect_err("quota error must surface");
        assert!(start.elapsed() < std::time::Duration::from_secs(10));
        assert_eq!(err.status, Some(429));
    }

    #[test]
    fn classifies_retryable_errors() {
        assert!(http_error(503, "unavailable").retryable);
        assert!(http_error(429, "slow").retryable);
        assert!(http_error(408, "timeout").retryable);
        assert!(!http_error(400, "bad request").retryable);
        assert_eq!(http_error(401, "no").kind, "auth");
        assert!(!http_error(401, "no").retryable);
        let overflow = http_error(400, "This model's maximum context length is 8192 tokens");
        assert_eq!(overflow.kind, "context_overflow");
        assert!(!overflow.retryable);
    }

    #[test]
    fn normalizes_gateway_base() {
        assert_eq!(
            normalize_v1_base("http://127.0.0.1:8081"),
            "http://127.0.0.1:8081/v1"
        );
        assert_eq!(
            normalize_v1_base("https://gw.example.com/"),
            "https://gw.example.com/v1"
        );
        assert_eq!(
            normalize_v1_base("https://gw.example.com/v1"),
            "https://gw.example.com/v1"
        );
        assert_eq!(
            normalize_v1_base("https://gw.example.com/v1/"),
            "https://gw.example.com/v1"
        );
    }

    #[test]
    fn trims_and_rejects_empty_sandbox_id() {
        assert_eq!(
            openai_compatible::sandbox_id(Some(" sbx_1 ".into())),
            Some("sbx_1".into())
        );
        assert_eq!(openai_compatible::sandbox_id(Some("   ".into())), None);
        assert_eq!(openai_compatible::sandbox_id(None), None);
    }

    #[tokio::test]
    async fn anthropic_reports_in_stream_errors() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/messages"))
            .respond_with(sse(
                "data: {\"type\":\"error\",\"error\":{\"type\":\"overloaded_error\",\"message\":\"overloaded\"}}\n\n",
            ))
            .mount(&server)
            .await;
        let provider = anthropic::Anthropic::with_base_url(
            &format!("{}/v1", server.uri()),
            Some("test".into()),
        );
        let mut stream = provider
            .stream(
                request("anthropic", "claude-sonnet-4-5"),
                CancellationToken::new(),
            )
            .await
            .unwrap();
        let mut error = None;
        while let Some(ev) = stream.next().await {
            if let ChatEvent::Error(e) = ev.unwrap() {
                error = Some(e);
            }
        }
        let error = error.expect("stream error event");
        assert_eq!(error.kind, "overloaded_error");
        assert!(error.retryable);
    }

    #[tokio::test]
    async fn gemini_counts_thinking_tokens_as_output() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/v1beta/models/gemini-2.0-flash:streamGenerateContent",
            ))
            .respond_with(sse(
                "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"hi\"}]},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":3,\"candidatesTokenCount\":2,\"thoughtsTokenCount\":200}}\n\n",
            ))
            .mount(&server)
            .await;
        let provider = gemini::Gemini::with_base_url(
            &format!("{}/v1beta", server.uri()),
            Some("secret-key".into()),
        );
        let mut stream = provider
            .stream(
                request("google", "gemini-2.0-flash"),
                CancellationToken::new(),
            )
            .await
            .unwrap();
        let mut usage = None;
        while let Some(ev) = stream.next().await {
            if let ChatEvent::Usage { input, output, .. } = ev.unwrap() {
                usage = Some((input, output));
            }
        }
        // Thinking tokens are billed as output; leaving them out under-bills
        // every thinking model.
        assert_eq!(usage, Some((3, 202)));
    }

    #[tokio::test]
    async fn gemini_sends_key_in_header_not_url() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/v1beta/models/gemini-2.0-flash:streamGenerateContent",
            ))
            .respond_with(sse(
                "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"hi\"}]},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":3,\"candidatesTokenCount\":2}}\n\n",
            ))
            .mount(&server)
            .await;
        let provider = gemini::Gemini::with_base_url(
            &format!("{}/v1beta", server.uri()),
            Some("secret-key".into()),
        );
        let mut stream = provider
            .stream(
                request("google", "gemini-2.0-flash"),
                CancellationToken::new(),
            )
            .await
            .unwrap();
        let mut usage = None;
        while let Some(ev) = stream.next().await {
            if let ChatEvent::Usage { input, output, .. } = ev.unwrap() {
                usage = Some((input, output));
            }
        }
        assert_eq!(usage, Some((3, 2)));
        let received = server.received_requests().await.unwrap();
        let url = received[0].url.to_string();
        assert!(!url.contains("secret-key"));
        assert!(!received[0].url.query_pairs().any(|(key, _)| key == "key"));
        assert_eq!(
            received[0]
                .headers
                .get("x-goog-api-key")
                .unwrap()
                .to_str()
                .unwrap(),
            "secret-key"
        );
    }

    #[tokio::test]
    async fn gemini_fails_early_without_key() {
        let provider = gemini::Gemini::with_base_url("http://127.0.0.1:1", Some("  ".into()));
        let error = match provider
            .stream(
                request("google", "gemini-2.0-flash"),
                CancellationToken::new(),
            )
            .await
        {
            Ok(_) => panic!("stream should fail without a key"),
            Err(e) => e,
        };
        assert_eq!(error.kind, "auth");
        assert!(!error.retryable);
    }

    #[tokio::test]
    async fn fake_ignores_tool_results_and_parses_write_marker() {
        let mut req = request("fake", "fake-1");
        req.messages = vec![
            ChatMessage {
                tool_call_id: Some("call_1".into()),
                ..ChatMessage::new("tool", "WRITE:evil.txt:boom")
            },
            ChatMessage::new("user", "a:b WRITE:x.txt:hello"),
        ];
        let mut stream = fake::FakeProvider
            .stream(req, CancellationToken::new())
            .await
            .unwrap();
        let mut args = None;
        while let Some(ev) = stream.next().await {
            if let ChatEvent::ToolCallEnd { args: parsed, .. } = ev.unwrap() {
                args = Some(parsed);
            }
        }
        assert_eq!(
            args,
            Some(serde_json::json!({"path": "x.txt", "content": "hello"}))
        );

        let mut req = request("fake", "fake-1");
        req.messages = vec![ChatMessage {
            tool_call_id: Some("call_1".into()),
            ..ChatMessage::new("tool", "WRITE:evil.txt:boom")
        }];
        let mut stream = fake::FakeProvider
            .stream(req, CancellationToken::new())
            .await
            .unwrap();
        let mut text = String::new();
        while let Some(ev) = stream.next().await {
            match ev.unwrap() {
                ChatEvent::TextDelta(t) => text.push_str(&t),
                ChatEvent::ToolCallStart { .. } => panic!("tool result must not trigger a call"),
                _ => {}
            }
        }
        assert_eq!(text, "Fake response.");
    }

    #[tokio::test]
    async fn fake_does_not_repeat_a_tool_call() {
        let mut req = request("fake", "fake-1");
        req.messages = vec![
            ChatMessage::new("user", "WRITE:x.txt:hello"),
            ChatMessage {
                role: "assistant".into(),
                content: String::new(),
                tool_calls: vec![ToolCallRef {
                    id: "call_fake_1".into(),
                    name: "write".into(),
                    arguments: serde_json::json!({"path": "x.txt", "content": "hello"}).to_string(),
                }],
                tool_call_id: None,
                images: Vec::new(),
                reasoning_items: Vec::new(),
            },
            ChatMessage {
                tool_call_id: Some("call_fake_1".into()),
                ..ChatMessage::new("tool", "ok")
            },
        ];
        let mut stream = fake::FakeProvider
            .stream(req, CancellationToken::new())
            .await
            .unwrap();
        let mut text = String::new();
        let mut calls = 0;
        while let Some(ev) = stream.next().await {
            match ev.unwrap() {
                ChatEvent::TextDelta(t) => text.push_str(&t),
                ChatEvent::ToolCallStart { .. } => calls += 1,
                _ => {}
            }
        }
        assert_eq!(calls, 0, "the already-issued call must not repeat");
        assert_eq!(text, "Fake response.");
    }

    #[tokio::test]
    async fn openai_responses_streams_text_reasoning_tool_calls_and_usage() {
        let server = MockServer::start().await;
        let body = concat!(
            "data: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_1\"}}\n\n",
            "data: {\"type\":\"response.reasoning_summary_text.delta\",\"delta\":\"thinking...\"}\n\n",
            "data: {\"type\":\"response.output_text.delta\",\"delta\":\"hello \"}\n\n",
            "data: {\"type\":\"response.output_text.delta\",\"delta\":\"world\"}\n\n",
            "data: {\"type\":\"response.output_item.added\",\"item\":{\"id\":\"fc_1\",\"type\":\"function_call\",\"call_id\":\"call_42\",\"name\":\"read\",\"arguments\":\"\"}}\n\n",
            "data: {\"type\":\"response.function_call_arguments.delta\",\"item_id\":\"fc_1\",\"delta\":\"{\\\"path\\\":\\\"a.rs\\\"}\"}\n\n",
            "data: {\"type\":\"response.function_call_arguments.done\",\"item_id\":\"fc_1\",\"arguments\":\"{\\\"path\\\":\\\"a.rs\\\"}\"}\n\n",
            "data: {\"type\":\"response.output_item.done\",\"item\":{\"id\":\"fc_2\",\"type\":\"function_call\",\"call_id\":\"call_43\",\"name\":\"glob\",\"arguments\":\"{\\\"pattern\\\":\\\"*.rs\\\"}\"}}\n\n",
            "data: {\"type\":\"response.completed\",\"response\":{\"usage\":{\"input_tokens\":120,\"output_tokens\":30,\"input_tokens_details\":{\"cached_tokens\":40}}}}\n\n",
        );
        Mock::given(method("POST"))
            .and(path("/v1/responses"))
            .respond_with(sse(body))
            .mount(&server)
            .await;

        let provider = responses::OpenAiResponses::new(
            &format!("{}/v1", server.uri()),
            Some("sk-test".into()),
        );
        let mut req = request("openai-responses", "gpt-5.3-codex");
        req.model.variant = Some("high".into());
        req.system = vec!["system prompt".into()];
        req.output_schema = Some(serde_json::json!({
            "type": "object",
            "properties": {"ok": {"type": "boolean"}},
            "required": ["ok"],
            "additionalProperties": false
        }));
        req.messages = vec![
            ChatMessage::new("user", "inspect").with_images(vec![ImageInput {
                media_type: "image/png".into(),
                data_base64: "AAAA".into(),
            }]),
        ];

        let mut stream = provider
            .stream(req, CancellationToken::new())
            .await
            .unwrap();
        let mut text = String::new();
        let mut reasoning = String::new();
        let mut tool_end = None;
        let mut tool_ids = Vec::new();
        let mut usage = None;
        while let Some(ev) = stream.next().await {
            match ev.unwrap() {
                ChatEvent::TextDelta(t) => text.push_str(&t),
                ChatEvent::ReasoningDelta(r) => reasoning.push_str(&r),
                ChatEvent::ToolCallEnd { id, args } => {
                    tool_ids.push(id.clone());
                    tool_end = Some((id, args));
                }
                ChatEvent::Usage {
                    input,
                    output,
                    cache_read,
                    ..
                } => usage = Some((input, output, cache_read)),
                _ => {}
            }
        }
        assert_eq!(text, "hello world");
        assert_eq!(reasoning, "thinking...");
        assert_eq!(
            tool_end,
            Some(("call_43".into(), serde_json::json!({"pattern": "*.rs"})))
        );
        assert_eq!(tool_ids, vec!["call_42".to_string(), "call_43".to_string()]);
        assert_eq!(usage, Some((120, 30, 40)));

        let received = server.received_requests().await.unwrap();
        let sent: Value = serde_json::from_slice(&received[0].body).unwrap();
        assert_eq!(sent["instructions"], "system prompt");
        assert_eq!(sent["reasoning"]["effort"], "high");
        assert_eq!(sent["text"]["format"]["type"], "json_schema");
        assert_eq!(sent["input"][0]["content"][1]["type"], "input_image");
        assert!(sent.get("prompt_cache_key").is_none());
    }

    #[tokio::test]
    async fn openai_responses_payload_sets_prompt_cache_key_when_provided() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/responses"))
            .respond_with(sse(
                "data: {\"type\":\"response.completed\",\"response\":{}}\n\n",
            ))
            .mount(&server)
            .await;

        let provider = responses::OpenAiResponses::new(
            &format!("{}/v1", server.uri()),
            Some("sk-test".into()),
        );

        let mut req_sid = request("openai-responses", "gpt-5.3-codex");
        req_sid
            .metadata
            .insert("session_id".into(), "ses_01JTEST123".into());
        let mut s1 = provider
            .stream(req_sid, CancellationToken::new())
            .await
            .unwrap();
        while s1.next().await.is_some() {}

        let mut req_explicit = request("openai-responses", "gpt-5.3-codex");
        req_explicit
            .metadata
            .insert("session_id".into(), "ses_ignored".into());
        req_explicit
            .metadata
            .insert("prompt_cache_key".into(), "prefix:stable-v1".into());
        let mut s2 = provider
            .stream(req_explicit, CancellationToken::new())
            .await
            .unwrap();
        while s2.next().await.is_some() {}

        let mut req_long = request("openai-responses", "gpt-5.3-codex");
        req_long
            .metadata
            .insert("prompt_cache_key".into(), "k".repeat(120));
        let mut s3 = provider
            .stream(req_long, CancellationToken::new())
            .await
            .unwrap();
        while s3.next().await.is_some() {}

        let received = server.received_requests().await.unwrap();
        assert_eq!(received.len(), 3);
        let b1: Value = serde_json::from_slice(&received[0].body).unwrap();
        let b2: Value = serde_json::from_slice(&received[1].body).unwrap();
        let b3: Value = serde_json::from_slice(&received[2].body).unwrap();
        assert_eq!(b1["prompt_cache_key"], "ses_01JTEST123");
        assert_eq!(b2["prompt_cache_key"], "prefix:stable-v1");
        let hashed = b3["prompt_cache_key"].as_str().unwrap();
        assert_eq!(hashed.len(), 64);
        assert!(hashed.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn sniff_image_mime_detects_png_and_rejects_plain_text() {
        assert_eq!(
            sniff_image_mime(b"\x89PNG\r\n\x1a\nxxxx", std::path::Path::new("a.bin")),
            Some("image/png")
        );
        assert_eq!(
            sniff_image_mime(b"\xFF\xD8\xFF\xE0", std::path::Path::new("a.bin")),
            Some("image/jpeg")
        );
        assert_eq!(
            sniff_image_mime(b"hello world", std::path::Path::new("notes.txt")),
            None
        );
    }

    #[test]
    fn custom_provider_respects_wire_api_and_rejects_remote_http() {
        let ok_cfg = freedas_core::config::CustomProviderConfig {
            base_url: "http://127.0.0.1:8080/v1".into(),
            wire_api: "responses".into(),
            env_key: None,
            headers: Default::default(),
            models: Vec::new(),
            model_context_window: None,
        };
        let p = provider_for_config("my-local", None, "http://127.0.0.1:8081/v1", Some(&ok_cfg))
            .unwrap();
        assert_eq!(p.id(), "openai-responses");

        let bad_cfg = freedas_core::config::CustomProviderConfig {
            base_url: "http://example.com/v1".into(),
            wire_api: "chat".into(),
            env_key: None,
            headers: Default::default(),
            models: Vec::new(),
            model_context_window: None,
        };
        assert!(
            provider_for_config("evil", None, "http://127.0.0.1:8081/v1", Some(&bad_cfg)).is_none()
        );
    }

    #[test]
    fn every_builtin_catalog_and_core_provider_dispatches_without_missing_provider() {
        let _lock = crate::test_env::LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let _env = crate::test_env::EnvGuard::clear(crate::test_env::PROVIDER_BASE_VARS);
        let mut providers_seen = std::collections::BTreeSet::new();
        for m in freedas_catalog::builtin() {
            providers_seen.insert(m.provider.as_ref());
        }
        for p in providers_seen {
            assert!(
                provider_for_config(p, Some("test-key".into()), "http://127.0.0.1:8081/v1", None)
                    .is_some(),
                "builtin catalog provider {p} returned None in provider_for_config"
            );
        }
        for extra in [
            "openai-codex",
            "openai-codex-device",
            "openai-responses",
            "ollama",
            "lmstudio",
            "lm-studio",
            "vllm",
            "llama.cpp",
            "litellm",
            "freedas",
            "xai",
            "mistral",
            "minimax-code",
            "umans",
        ] {
            assert!(
                provider_for_config(
                    extra,
                    Some("test-key".into()),
                    "http://127.0.0.1:8081/v1",
                    None
                )
                .is_some(),
                "provider {extra} returned None in provider_for_config"
            );
        }

        let codex_model = provider_for_model_config(
            "openai",
            "gpt-5.3-codex",
            Some("sk-test".into()),
            "http://127.0.0.1:8081/v1",
            None,
        )
        .unwrap();
        assert_eq!(codex_model.id(), "openai-responses");

        let chat_model = provider_for_model_config(
            "openai",
            "gpt-4o",
            Some("sk-test".into()),
            "http://127.0.0.1:8081/v1",
            None,
        )
        .unwrap();
        assert_eq!(chat_model.id(), "openai-compatible");
    }

    #[tokio::test]
    async fn openai_codex_oauth_routes_to_chatgpt_codex_with_account_header() {
        use base64::Engine;
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/responses"))
            .respond_with(sse(
                "data: {\"type\":\"response.output_text.delta\",\"delta\":\"codex-ok\"}\n\n\
                 data: {\"type\":\"response.completed\",\"response\":{\"usage\":{\"input_tokens\":5,\"output_tokens\":2}}}\n\n",
            ))
            .mount(&server)
            .await;

        let claims = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(r#"{"https://api.openai.com/auth":{"chatgpt_account_id":"acct_42"}}"#);
        let jwt = format!("hdr.{claims}.sig");
        let p = {
            let _lock = crate::test_env::LOCK
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let env = crate::test_env::EnvGuard::clear(&["OPENAI_CODEX_BASE_URL"]);
            env.set("OPENAI_CODEX_BASE_URL", &server.uri());
            provider_for_config("openai-codex", Some(jwt), "http://127.0.0.1:8081/v1", None)
                .unwrap()
        };
        assert_eq!(p.id(), "openai-responses");

        let mut req = request("openai-codex", "gpt-5.3-codex");
        req.temperature = Some(0.7);
        req.max_tokens = Some(1024);
        let mut stream = p.stream(req, CancellationToken::new()).await.unwrap();
        let mut out = String::new();
        while let Some(ev) = stream.next().await {
            if let ChatEvent::TextDelta(t) = ev.unwrap() {
                out.push_str(&t);
            }
        }
        assert_eq!(out, "codex-ok");
        let received = server.received_requests().await.unwrap();
        assert_eq!(
            received[0]
                .headers
                .get("chatgpt-account-id")
                .unwrap()
                .to_str()
                .unwrap(),
            "acct_42"
        );
        let sent: Value = serde_json::from_slice(&received[0].body).unwrap();
        assert_eq!(sent["store"], false);
        assert!(sent.get("instructions").is_some());
        assert!(sent.get("temperature").is_none());
        assert!(sent.get("max_output_tokens").is_none());
    }

    #[tokio::test]
    async fn missing_key_and_401_errors_include_env_and_login_remediation() {
        let providers: Vec<_> = {
            let _lock = crate::test_env::LOCK
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let _env = crate::test_env::EnvGuard::clear(crate::test_env::PROVIDER_BASE_VARS);
            [
                ("anthropic", "ANTHROPIC_API_KEY"),
                ("google", "GEMINI_API_KEY"),
                ("openai", "OPENAI_API_KEY"),
                ("openrouter", "OPENROUTER_API_KEY"),
                ("opencode-zen", "OPENCODE_API_KEY"),
            ]
            .into_iter()
            .map(|(provider_id, expected_env)| {
                let p = provider_for_config(provider_id, None, "http://127.0.0.1:8081/v1", None)
                    .unwrap();
                (provider_id, expected_env, p)
            })
            .collect()
        };
        for (provider_id, expected_env, p) in providers {
            let err = match p
                .stream(request(provider_id, "m"), CancellationToken::new())
                .await
            {
                Ok(_) => panic!("{provider_id} should fail without a key"),
                Err(e) => e,
            };
            assert_eq!(err.kind, "auth");
            assert!(!err.retryable);
            assert!(
                err.message.contains(expected_env),
                "{}: {}",
                provider_id,
                err.message
            );
            assert!(
                err.message
                    .contains(&format!("freedas login {provider_id}")),
                "{}: {}",
                provider_id,
                err.message
            );
            assert!(
                err.message.contains("freedas providers login"),
                "{}: {}",
                provider_id,
                err.message
            );
            assert!(!err.message.contains('—'), "em dash in {}", err.message);
        }

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/chat/completions"))
            .respond_with(
                ResponseTemplate::new(401)
                    .set_body_string("Incorrect API key: sk-proj-abcd1234efgh5678ijkl"),
            )
            .mount(&server)
            .await;
        let provider = openai_compatible::OpenAiCompatible::new(
            &format!("{}/v1", server.uri()),
            Some("sk-bad".into()),
        )
        .with_provider_auth("openai", false);
        let err = match provider
            .stream(request("openai", "gpt-4o"), CancellationToken::new())
            .await
        {
            Ok(_) => panic!("401 must fail"),
            Err(e) => e,
        };
        assert_eq!(err.kind, "auth");
        assert_eq!(err.status, Some(401));
        assert!(!err.retryable);
        assert!(!err.message.contains("sk-proj-abcd1234efgh5678ijkl"));
        assert!(err.message.contains("OPENAI_API_KEY"), "{}", err.message);
        assert!(
            err.message.contains("freedas login openai"),
            "{}",
            err.message
        );
        assert!(!err.message.contains('—'), "{}", err.message);
    }

    #[tokio::test]
    async fn anthropic_base_url_env_and_custom_wire_api_route_to_messages() {
        let server = MockServer::start().await;
        let sse_body = concat!(
            "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":4,\"output_tokens\":1}}}\n\n",
            "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
            "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"anthropic-ok\"}}\n\n",
            "data: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
            "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":3}}\n\n",
            "data: {\"type\":\"message_stop\"}\n\n",
        );
        Mock::given(method("POST"))
            .and(path("/v1/messages"))
            .respond_with(sse(sse_body))
            .mount(&server)
            .await;

        let p_env = {
            let _lock = crate::test_env::LOCK
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let env = crate::test_env::EnvGuard::clear(&["ANTHROPIC_BASE_URL"]);
            env.set("ANTHROPIC_BASE_URL", &server.uri());
            let bad_env_check = {
                env.set("ANTHROPIC_BASE_URL", "http://example.com");
                provider_for_config(
                    "anthropic",
                    Some("sk-ant-test".into()),
                    "http://127.0.0.1:8081/v1",
                    None,
                )
            };
            assert!(
                bad_env_check.is_none(),
                "insecure non-loopback ANTHROPIC_BASE_URL must be rejected"
            );
            env.set("ANTHROPIC_BASE_URL", &server.uri());
            provider_for_config(
                "anthropic",
                Some("sk-ant-test".into()),
                "http://127.0.0.1:8081/v1",
                None,
            )
            .unwrap()
        };
        assert_eq!(p_env.id(), "anthropic");
        let mut s1 = p_env
            .stream(
                request("anthropic", "claude-sonnet-4-5"),
                CancellationToken::new(),
            )
            .await
            .unwrap();
        let mut text1 = String::new();
        while let Some(ev) = s1.next().await {
            if let ChatEvent::TextDelta(t) = ev.unwrap() {
                text1.push_str(&t);
            }
        }
        assert_eq!(text1, "anthropic-ok");

        let mut headers = std::collections::BTreeMap::new();
        headers.insert("x-proxy-auth".into(), "secret-hdr".into());
        let custom_cfg = freedas_core::config::CustomProviderConfig {
            base_url: server.uri(),
            wire_api: "anthropic".into(),
            env_key: None,
            headers,
            models: vec!["claude-sonnet-4-5".into()],
            model_context_window: Some(250_000),
        };
        let p_custom = provider_for_config(
            "my-claude",
            None,
            "http://127.0.0.1:8081/v1",
            Some(&custom_cfg),
        )
        .unwrap();
        assert_eq!(p_custom.id(), "anthropic");
        let mut s2 = p_custom
            .stream(
                request("my-claude", "claude-sonnet-4-5"),
                CancellationToken::new(),
            )
            .await
            .unwrap();
        let mut text2 = String::new();
        while let Some(ev) = s2.next().await {
            if let ChatEvent::TextDelta(t) = ev.unwrap() {
                text2.push_str(&t);
            }
        }
        assert_eq!(text2, "anthropic-ok");
        let received = server.received_requests().await.unwrap();
        assert_eq!(received.len(), 2);
        assert_eq!(
            received[1]
                .headers
                .get("x-proxy-auth")
                .unwrap()
                .to_str()
                .unwrap(),
            "secret-hdr"
        );
    }

    #[tokio::test]
    async fn sse_stream_idle_timeout_cuts_stalled_streams_but_allows_normal_chunks() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        struct TextSseHandler;
        impl SseHandler for TextSseHandler {
            fn event(&mut self, data: &str) -> Vec<Result<ChatEvent, ProviderError>> {
                let d = data.trim();
                if d == "[DONE]" {
                    return vec![Ok(ChatEvent::Finish {
                        reason: "stop".into(),
                    })];
                }
                if d.is_empty() {
                    return Vec::new();
                }
                vec![Ok(ChatEvent::TextDelta(d.to_string()))]
            }
        }

        // 1. Stalled stream fails cleanly after idle_timeout.
        let stall_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let stall_addr = stall_listener.local_addr().unwrap();
        tokio::spawn(async move {
            if let Ok((mut sock, _)) = stall_listener.accept().await {
                let mut req_buf = [0u8; 1024];
                let _ = sock.read(&mut req_buf).await;
                let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n";
                let _ = sock.write_all(head.as_bytes()).await;
                let first = "data: part1\n\n";
                let chunk = format!("{:x}\r\n{}\r\n", first.len(), first);
                let _ = sock.write_all(chunk.as_bytes()).await;
                let _ = sock.flush().await;
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        });

        let resp = http_client()
            .get(format!("http://{stall_addr}/stream"))
            .send()
            .await
            .unwrap();
        let mut stalled = sse_stream_with_idle_timeout(
            resp,
            CancellationToken::new(),
            TextSseHandler,
            Duration::from_millis(80),
        );
        let first = stalled.next().await.unwrap().unwrap();
        assert!(matches!(first, ChatEvent::TextDelta(ref s) if s == "part1"));
        let err = stalled.next().await.unwrap().unwrap_err();
        assert_eq!(err.kind, "stream");
        assert!(err.retryable);
        assert!(err.message.contains("idle timeout"), "{}", err.message);

        // 2. Normal stream with chunks faster than idle_timeout succeeds completely.
        let ok_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let ok_addr = ok_listener.local_addr().unwrap();
        tokio::spawn(async move {
            if let Ok((mut sock, _)) = ok_listener.accept().await {
                let mut req_buf = [0u8; 1024];
                let _ = sock.read(&mut req_buf).await;
                let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n";
                let _ = sock.write_all(head.as_bytes()).await;
                for frame in ["data: a\n\n", "data: b\n\n", "data: [DONE]\n\n"] {
                    let chunk = format!("{:x}\r\n{}\r\n", frame.len(), frame);
                    let _ = sock.write_all(chunk.as_bytes()).await;
                    let _ = sock.flush().await;
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                let _ = sock.write_all(b"0\r\n\r\n").await;
            }
        });

        let resp2 = http_client()
            .get(format!("http://{ok_addr}/stream"))
            .send()
            .await
            .unwrap();
        let mut ok_stream = sse_stream_with_idle_timeout(
            resp2,
            CancellationToken::new(),
            TextSseHandler,
            Duration::from_millis(250),
        );
        let mut collected = String::new();
        while let Some(ev) = ok_stream.next().await {
            if let ChatEvent::TextDelta(s) = ev.unwrap() {
                collected.push_str(&s);
            }
        }
        assert_eq!(collected, "ab");
    }

    #[tokio::test]
    async fn openai_base_url_env_and_v1_normalization_route_consistently() {
        let server = MockServer::start().await;
        let chat_sse = "data: {\"choices\":[{\"delta\":{\"content\":\"chat-ok\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n";
        let resp_sse = "data: {\"type\":\"response.output_text.delta\",\"delta\":\"resp-ok\"}\n\ndata: {\"type\":\"response.completed\",\"response\":{\"usage\":{\"input_tokens\":2,\"output_tokens\":1}}}\n\n";
        Mock::given(method("GET"))
            .and(path("/v1/models"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "data": [{"id": "gpt-4o"}]
            })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1/chat/completions"))
            .respond_with(sse(chat_sse))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1/responses"))
            .respond_with(sse(resp_sse))
            .mount(&server)
            .await;

        let (p_chat, p_resp, p_codex) = {
            let _lock = crate::test_env::LOCK
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let env =
                crate::test_env::EnvGuard::clear(&["OPENAI_BASE_URL", "FREEDAS_OPENAI_WIRE_API"]);

            // Non-loopback plain http:// must be rejected.
            env.set("OPENAI_BASE_URL", "http://example.com");
            assert!(
                provider_for_config(
                    "openai",
                    Some("sk-test".into()),
                    "http://127.0.0.1:8081/v1",
                    None
                )
                .is_none()
            );
            assert!(
                provider_for_config(
                    "openai-responses",
                    Some("sk-test".into()),
                    "http://127.0.0.1:8081/v1",
                    None
                )
                .is_none()
            );

            // Bare loopback URI (no /v1 suffix) normalizes to /v1 and allows keyless loopback use.
            env.set("OPENAI_BASE_URL", &server.uri());
            let chat = provider_for_config("openai", None, "http://127.0.0.1:8081/v1", None)
                .expect("loopback openai");
            let resp =
                provider_for_config("openai-responses", None, "http://127.0.0.1:8081/v1", None)
                    .expect("loopback openai-responses");
            let codex = provider_for_model_config(
                "openai",
                "gpt-5.3-codex",
                None,
                "http://127.0.0.1:8081/v1",
                None,
            )
            .expect("loopback codex model");
            (chat, resp, codex)
        };

        assert_eq!(p_chat.models().await.unwrap(), vec!["gpt-4o"]);
        assert_eq!(p_resp.models().await.unwrap(), vec!["gpt-4o"]);

        let mut s_chat = p_chat
            .stream(request("openai", "gpt-4o"), CancellationToken::new())
            .await
            .unwrap();
        let mut chat_txt = String::new();
        while let Some(ev) = s_chat.next().await {
            if let ChatEvent::TextDelta(t) = ev.unwrap() {
                chat_txt.push_str(&t);
            }
        }
        assert_eq!(chat_txt, "chat-ok");

        for (prov, label) in [(p_resp, "openai-responses"), (p_codex, "openai")] {
            let mut s = prov
                .stream(request(label, "gpt-5.3-codex"), CancellationToken::new())
                .await
                .unwrap();
            let mut out = String::new();
            while let Some(ev) = s.next().await {
                if let ChatEvent::TextDelta(t) = ev.unwrap() {
                    out.push_str(&t);
                }
            }
            assert_eq!(out, "resp-ok");
        }

        // Direct constructors without /v1 also normalize /v1 for models/responses/chat,
        // while preserving explicit versioned paths like /v2 and /v4.
        let direct_resp = responses::OpenAiResponses::new(&server.uri(), Some("sk".into()));
        assert_eq!(direct_resp.base_url, format!("{}/v1", server.uri()));
        assert_eq!(direct_resp.models().await.unwrap(), vec!["gpt-4o"]);

        let direct_compat =
            openai_compatible::OpenAiCompatible::new(&server.uri(), Some("sk".into()));
        assert_eq!(direct_compat.base_url, format!("{}/v1", server.uri()));
        assert_eq!(direct_compat.models().await.unwrap(), vec!["gpt-4o"]);

        let v4 = openai_compatible::OpenAiCompatible::new(
            "https://api.z.ai/api/coding/paas/v4",
            Some("sk".into()),
        );
        assert_eq!(v4.base_url, "https://api.z.ai/api/coding/paas/v4");
        let v2 = openai_compatible::OpenAiCompatible::new(
            "https://qianfan.baidubce.com/v2",
            Some("sk".into()),
        );
        assert_eq!(v2.base_url, "https://qianfan.baidubce.com/v2");
    }

    #[tokio::test]
    async fn anthropic_stream_deduplicates_custom_headers_case_insensitively() {
        let server = MockServer::start().await;
        let sse_body = concat!(
            "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":1,\"output_tokens\":1}}}\n\n",
            "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
            "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"ok\"}}\n\n",
            "data: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
            "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":1}}\n\n",
            "data: {\"type\":\"message_stop\"}\n\n",
        );
        Mock::given(method("POST"))
            .and(path("/v1/messages"))
            .respond_with(sse(sse_body))
            .mount(&server)
            .await;

        // 1. Custom Anthropic-Version + X-Api-Key override defaults without duplicate headers.
        let mut client =
            anthropic::Anthropic::with_base_url(&server.uri(), Some("sk-ant-default".into()));
        client.headers = vec![
            ("Anthropic-Version".into(), "2024-06-01".into()),
            ("X-Api-Key".into(), "sk-custom-override".into()),
        ];
        let mut s1 = client
            .stream(
                request("anthropic", "claude-sonnet-4-5"),
                CancellationToken::new(),
            )
            .await
            .unwrap();
        while s1.next().await.is_some() {}

        // 2. Custom Authorization skips default x-api-key; OAuth skips default authorization/beta when supplied.
        let mut oauth_client =
            anthropic::Anthropic::with_base_url(&server.uri(), Some("sk-ant-oat-default".into()));
        oauth_client.headers = vec![
            ("AUTHORIZATION".into(), "Bearer custom-oauth".into()),
            ("Anthropic-Beta".into(), "custom-beta-1".into()),
        ];
        let mut s2 = oauth_client
            .stream(
                request("anthropic", "claude-sonnet-4-5"),
                CancellationToken::new(),
            )
            .await
            .unwrap();
        while s2.next().await.is_some() {}

        let received = server.received_requests().await.unwrap();
        assert_eq!(received.len(), 2);

        let versions_0: Vec<&str> = received[0]
            .headers
            .get_all("anthropic-version")
            .iter()
            .map(|v| v.to_str().unwrap())
            .collect();
        assert_eq!(versions_0, vec!["2024-06-01"]);

        let keys_0: Vec<&str> = received[0]
            .headers
            .get_all("x-api-key")
            .iter()
            .map(|v| v.to_str().unwrap())
            .collect();
        assert_eq!(keys_0, vec!["sk-custom-override"]);

        let auths_1: Vec<&str> = received[1]
            .headers
            .get_all("authorization")
            .iter()
            .map(|v| v.to_str().unwrap())
            .collect();
        assert_eq!(auths_1, vec!["Bearer custom-oauth"]);
        let betas_1: Vec<&str> = received[1]
            .headers
            .get_all("anthropic-beta")
            .iter()
            .map(|v| v.to_str().unwrap())
            .collect();
        assert_eq!(betas_1, vec!["custom-beta-1"]);
        assert_eq!(received[1].headers.get_all("x-api-key").iter().count(), 0);
    }

    #[tokio::test]
    async fn anthropic_merges_consecutive_user_blocks_and_splits_volatile_system() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/messages"))
            .respond_with(sse("data: {\"type\":\"message_stop\"}\n\n"))
            .mount(&server)
            .await;

        let provider = anthropic::Anthropic::with_base_url(
            &format!("{}/v1", server.uri()),
            Some("sk-ant-test".into()),
        );
        let mut req = request("anthropic", "claude-sonnet-4-5");
        req.system = vec![
            "Static agent instructions".into(),
            "Environment:\n- cwd: /tmp/proj".into(),
            "[compaction summary]\nEarlier summary".into(),
        ];
        req.messages = vec![
            ChatMessage::new("user", "inspect"),
            ChatMessage {
                role: "assistant".into(),
                content: String::new(),
                tool_calls: vec![
                    ToolCallRef {
                        id: "t1".into(),
                        name: "read".into(),
                        arguments: "{}".into(),
                    },
                    ToolCallRef {
                        id: "t2".into(),
                        name: "read".into(),
                        arguments: "{}".into(),
                    },
                ],
                tool_call_id: None,
                images: Vec::new(),
                reasoning_items: Vec::new(),
            },
            ChatMessage {
                tool_call_id: Some("t1".into()),
                ..ChatMessage::new("tool", "out1")
            },
            ChatMessage {
                tool_call_id: Some("t2".into()),
                ..ChatMessage::new("tool", "out2")
            },
            ChatMessage::new("user", "Attached image(s)").with_images(vec![ImageInput {
                media_type: "image/png".into(),
                data_base64: "AAAA".into(),
            }]),
        ];
        let _stream = provider
            .stream(req, CancellationToken::new())
            .await
            .unwrap();
        let received = server.received_requests().await.unwrap();
        let body: Value = serde_json::from_slice(&received[0].body).unwrap();

        let sys = body["system"].as_array().unwrap();
        assert_eq!(
            sys.len(),
            2,
            "expected static + volatile system blocks: {sys:?}"
        );
        assert_eq!(sys[0]["text"], "Static agent instructions");
        assert_eq!(
            sys[0]["cache_control"],
            serde_json::json!({"type": "ephemeral"})
        );
        let vol = sys[1]["text"].as_str().unwrap();
        assert!(vol.contains("Environment:") && vol.contains("[compaction summary]"));
        assert!(sys[1].get("cache_control").is_none());

        let msgs = body["messages"].as_array().unwrap();
        assert_eq!(
            msgs.len(),
            3,
            "expected user, assistant, merged user: {msgs:?}"
        );
        assert_eq!(msgs[0]["role"], "user");
        assert_eq!(msgs[1]["role"], "assistant");
        assert_eq!(msgs[2]["role"], "user");
        let merged = msgs[2]["content"].as_array().unwrap();
        assert_eq!(merged.len(), 4);
        assert_eq!(merged[0]["type"], "tool_result");
        assert_eq!(merged[0]["tool_use_id"], "t1");
        assert_eq!(merged[1]["type"], "tool_result");
        assert_eq!(merged[1]["tool_use_id"], "t2");
        assert_eq!(merged[2]["type"], "image");
        assert_eq!(merged[3]["type"], "text");
    }

    #[tokio::test]
    async fn anthropic_prompt_too_long_and_invalid_tool_json_handled_cleanly() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/messages"))
            .respond_with(sse(
                "data: {\"type\":\"error\",\"error\":{\"type\":\"invalid_request_error\",\"message\":\"prompt is too long: 210000 tokens > 200000 maximum\"}}\n\n",
            ))
            .mount(&server)
            .await;

        let provider = anthropic::Anthropic::with_base_url(
            &format!("{}/v1", server.uri()),
            Some("sk-ant-test".into()),
        );
        let mut s = provider
            .stream(
                request("anthropic", "claude-sonnet-4-5"),
                CancellationToken::new(),
            )
            .await
            .unwrap();
        let mut err = None;
        while let Some(ev) = s.next().await {
            if let ChatEvent::Error(e) = ev.unwrap() {
                err = Some(e);
            }
        }
        let err = err.expect("context_overflow error");
        assert_eq!(err.kind, "context_overflow");
        assert!(!err.retryable);

        // Invalid tool JSON falls back to raw string without aborting stream.
        let server2 = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/messages"))
            .respond_with(sse(concat!(
                "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":5,\"output_tokens\":1}}}\n\n",
                "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"tool_use\",\"id\":\"toolu_bad\",\"name\":\"bash\",\"input\":{}}}\n\n",
                "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{not valid\"}}\n\n",
                "data: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
                "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\"},\"usage\":{\"output_tokens\":3}}\n\n",
                "data: {\"type\":\"message_stop\"}\n\n",
            )))
            .mount(&server2)
            .await;
        let provider2 = anthropic::Anthropic::with_base_url(
            &format!("{}/v1", server2.uri()),
            Some("sk-ant-test".into()),
        );
        let mut s2 = provider2
            .stream(
                request("anthropic", "claude-sonnet-4-5"),
                CancellationToken::new(),
            )
            .await
            .unwrap();
        let mut tool_args = None;
        let mut finished = false;
        while let Some(ev) = s2.next().await {
            match ev.unwrap() {
                ChatEvent::ToolCallEnd { id, args } => {
                    assert_eq!(id, "toolu_bad");
                    tool_args = Some(args);
                }
                ChatEvent::Finish { .. } => finished = true,
                ChatEvent::Error(e) => panic!("unexpected error: {e:?}"),
                _ => {}
            }
        }
        assert!(finished);
        assert_eq!(
            tool_args,
            Some(serde_json::Value::String("{not valid".into()))
        );
    }

    #[tokio::test]
    async fn openai_handler_surfaces_top_level_sse_error_frame() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/chat/completions"))
            .respond_with(sse(
                "data: {\"error\":{\"message\":\"upstream model overloaded\",\"type\":\"server_error\"}}\n\n",
            ))
            .mount(&server)
            .await;
        let provider = openai_compatible::OpenAiCompatible::new(
            &format!("{}/v1", server.uri()),
            Some("sk-test".into()),
        );
        let mut s = provider
            .stream(request("openai", "gpt-4o"), CancellationToken::new())
            .await
            .unwrap();
        let mut seen_err = None;
        while let Some(ev) = s.next().await {
            match ev {
                Ok(ChatEvent::Error(e)) => seen_err = Some(e),
                Err(e) => panic!("expected ProviderError event instead of stream EOF error: {e:?}"),
                _ => {}
            }
        }
        let err = seen_err.expect("top-level SSE error surfaced");
        assert_eq!(err.kind, "server_error");
        assert!(err.message.contains("upstream model overloaded"));
    }

    #[tokio::test]
    async fn openai_codex_rejects_invalid_base_url_and_responses_v2_auth_header_dedup() {
        {
            let _lock = crate::test_env::LOCK
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let env = crate::test_env::EnvGuard::clear(&["OPENAI_CODEX_BASE_URL"]);
            env.set("OPENAI_CODEX_BASE_URL", "http://example.com");
            assert!(
                provider_for_config(
                    "openai-codex",
                    Some("sk-test".into()),
                    "http://127.0.0.1:8081/v1",
                    None,
                )
                .is_none(),
                "non-HTTPS non-loopback OPENAI_CODEX_BASE_URL must be rejected"
            );
            assert!(
                provider_for_config(
                    "openai-codex",
                    Some("oauth-tok".into()),
                    "http://127.0.0.1:8081/v1",
                    None,
                )
                .is_none(),
                "non-HTTPS non-loopback OPENAI_CODEX_BASE_URL must be rejected for OAuth too"
            );
        }

        let v2_resp = responses::OpenAiResponses::new("https://example.com/v2", Some("sk".into()));
        assert_eq!(v2_resp.base_url, "https://example.com/v2");

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/chat/completions"))
            .respond_with(sse("data: [DONE]\n\n"))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1/responses"))
            .respond_with(sse(
                "data: {\"type\":\"response.completed\",\"response\":{\"usage\":{\"input_tokens\":1,\"output_tokens\":1}}}\n\n",
            ))
            .mount(&server)
            .await;

        let mut compat =
            openai_compatible::OpenAiCompatible::new(&server.uri(), Some("sk-default".into()));
        compat.headers = vec![("authorization".into(), "Bearer sk-custom-chat".into())];
        let mut s1 = compat
            .stream(request("openai", "gpt-4o"), CancellationToken::new())
            .await
            .unwrap();
        while s1.next().await.is_some() {}

        let resp = responses::OpenAiResponses::new(&server.uri(), Some("sk-default".into()))
            .with_extra_headers(vec![(
                "AUTHORIZATION".into(),
                "Bearer sk-custom-resp".into(),
            )]);
        let mut s2 = resp
            .stream(
                request("openai-responses", "gpt-4o"),
                CancellationToken::new(),
            )
            .await
            .unwrap();
        while s2.next().await.is_some() {}

        let received = server.received_requests().await.unwrap();
        assert_eq!(received.len(), 2);
        let auths_0: Vec<&str> = received[0]
            .headers
            .get_all("authorization")
            .iter()
            .map(|v| v.to_str().unwrap())
            .collect();
        assert_eq!(auths_0, vec!["Bearer sk-custom-chat"]);
        let auths_1: Vec<&str> = received[1]
            .headers
            .get_all("authorization")
            .iter()
            .map(|v| v.to_str().unwrap())
            .collect();
        assert_eq!(auths_1, vec!["Bearer sk-custom-resp"]);
    }

    #[tokio::test]
    async fn gemini_sanitizes_nested_schemas_groups_tools_and_merges_user_turns() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/v1beta/models/gemini-2.0-flash:streamGenerateContent",
            ))
            .respond_with(sse(
                "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"ok\"}]},\"finishReason\":\"STOP\"}]}\n\n",
            ))
            .mount(&server)
            .await;

        let provider = gemini::Gemini::with_base_url(
            &format!("{}/v1beta", server.uri()),
            Some("secret-key".into()),
        );
        let mut req = request("google", "gemini-2.0-flash");
        req.tools = vec![
            ToolSchema {
                name: "complex".into(),
                description: "Complex nested schema".into(),
                schema: serde_json::json!({
                    "$schema": "http://json-schema.org/draft-07/schema#",
                    "type": "object",
                    "additionalProperties": false,
                    "properties": {
                        "items_list": {
                            "type": "array",
                            "items": {
                                "type": "object",
                                "additionalProperties": false,
                                "$schema": "http://json-schema.org/draft-07/schema#",
                                "properties": {
                                    "additionalProperties": {"type": "string"}
                                }
                            }
                        },
                        "choice": {
                            "anyOf": [
                                {"type": "object", "additionalProperties": false},
                                {"type": "string"}
                            ],
                            "oneOf": [
                                {"type": "object", "additionalProperties": false}
                            ],
                            "allOf": [
                                {"type": "object", "$id": "sub", "additionalProperties": false}
                            ]
                        }
                    },
                    "$defs": {
                        "Sub": {
                            "type": "object",
                            "additionalProperties": false,
                            "properties": {"k": {"type": "integer"}}
                        }
                    }
                }),
            },
            ToolSchema {
                name: "second".into(),
                description: "Second tool".into(),
                schema: serde_json::json!({"type": "object", "additionalProperties": false}),
            },
        ];
        req.output_schema = Some(serde_json::json!({
            "$schema": "http://json-schema.org/draft-07/schema#",
            "type": "object",
            "additionalProperties": false,
            "properties": {
                "nested": {
                    "type": "object",
                    "additionalProperties": false
                }
            }
        }));
        req.messages = vec![
            ChatMessage::new("user", "part a"),
            ChatMessage::new("user", "part b"),
            ChatMessage {
                role: "assistant".into(),
                content: String::new(),
                tool_calls: vec![
                    ToolCallRef {
                        id: "c1".into(),
                        name: "complex".into(),
                        arguments: "{}".into(),
                    },
                    ToolCallRef {
                        id: "c2".into(),
                        name: "second".into(),
                        arguments: "{}".into(),
                    },
                ],
                ..Default::default()
            },
            ChatMessage {
                tool_call_id: Some("c1".into()),
                ..ChatMessage::new("tool", "r1")
            },
            ChatMessage {
                tool_call_id: Some("c2".into()),
                ..ChatMessage::new("tool", "r2")
            },
            ChatMessage::new("user", "follow-up"),
        ];

        let mut s = provider
            .stream(req, CancellationToken::new())
            .await
            .unwrap();
        while s.next().await.is_some() {}

        let received = server.received_requests().await.unwrap();
        let body: Value = serde_json::from_slice(&received[0].body).unwrap();

        let tools = body["tools"].as_array().unwrap();
        assert_eq!(
            tools.len(),
            1,
            "tools must be grouped into one entry: {tools:?}"
        );
        let decls = tools[0]["functionDeclarations"].as_array().unwrap();
        assert_eq!(decls.len(), 2);
        let p0 = &decls[0]["parameters"];
        assert!(p0.get("$schema").is_none());
        assert!(p0.get("additionalProperties").is_none());
        let nested_item = &p0["properties"]["items_list"]["items"];
        assert!(nested_item.get("additionalProperties").is_none());
        assert!(nested_item.get("$schema").is_none());
        // A user property named "additionalProperties" under "properties" stays intact.
        assert_eq!(
            nested_item["properties"]["additionalProperties"]["type"],
            "string"
        );
        assert!(
            p0["properties"]["choice"]["anyOf"][0]
                .get("additionalProperties")
                .is_none()
        );
        assert!(
            p0["properties"]["choice"]["oneOf"][0]
                .get("additionalProperties")
                .is_none()
        );
        assert!(
            p0["properties"]["choice"]["allOf"][0]
                .get("additionalProperties")
                .is_none()
        );
        assert!(p0["properties"]["choice"]["allOf"][0].get("$id").is_none());
        assert!(p0["$defs"]["Sub"].get("additionalProperties").is_none());
        assert!(decls[1]["parameters"].get("additionalProperties").is_none());

        let resp_schema = &body["generationConfig"]["responseSchema"];
        assert!(resp_schema.get("$schema").is_none());
        assert!(resp_schema.get("additionalProperties").is_none());
        assert!(
            resp_schema["properties"]["nested"]
                .get("additionalProperties")
                .is_none()
        );

        let contents = body["contents"].as_array().unwrap();
        assert_eq!(
            contents.len(),
            3,
            "expected user, model, merged user: {contents:?}"
        );
        assert_eq!(contents[0]["role"], "user");
        let u0_parts = contents[0]["parts"].as_array().unwrap();
        assert_eq!(u0_parts.len(), 2);
        assert_eq!(u0_parts[0]["text"], "part a");
        assert_eq!(u0_parts[1]["text"], "part b");
        assert_eq!(contents[1]["role"], "model");
        assert_eq!(contents[2]["role"], "user");
        let merged_parts = contents[2]["parts"].as_array().unwrap();
        assert_eq!(merged_parts.len(), 3);
        assert_eq!(merged_parts[0]["functionResponse"]["name"], "complex");
        assert_eq!(merged_parts[1]["functionResponse"]["name"], "second");
        assert_eq!(merged_parts[2]["text"], "follow-up");
    }

    #[tokio::test]
    async fn gemini_invalid_json_emits_single_decode_error_without_eof_duplicate() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/v1beta/models/gemini-2.0-flash:streamGenerateContent",
            ))
            .respond_with(sse("data: {broken json\n\n"))
            .mount(&server)
            .await;

        let provider = gemini::Gemini::with_base_url(
            &format!("{}/v1beta", server.uri()),
            Some("secret-key".into()),
        );
        let mut s = provider
            .stream(
                request("google", "gemini-2.0-flash"),
                CancellationToken::new(),
            )
            .await
            .unwrap();
        let mut events = Vec::new();
        while let Some(ev) = s.next().await {
            events.push(ev);
        }
        assert_eq!(
            events.len(),
            1,
            "expected single error without EOF duplicate: {events:?}"
        );
        match &events[0] {
            Ok(ChatEvent::Error(err)) => assert_eq!(err.kind, "decode"),
            other => panic!("expected Ok(ChatEvent::Error(decode)), got {other:?}"),
        }
    }

    #[tokio::test]
    async fn anthropic_with_base_url_preserves_v2_path() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v2/messages"))
            .respond_with(sse(concat!(
                "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":1,\"output_tokens\":1}}}\n\n",
                "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
                "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"v2-ok\"}}\n\n",
                "data: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
                "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":1}}\n\n",
                "data: {\"type\":\"message_stop\"}\n\n",
            )))
            .mount(&server)
            .await;

        let v2_base = format!("{}/v2", server.uri());
        let client = anthropic::Anthropic::with_base_url(&v2_base, Some("sk-ant-test".into()));
        assert_eq!(client.base_url, v2_base);
        let mut s = client
            .stream(
                request("anthropic", "claude-sonnet-4-5"),
                CancellationToken::new(),
            )
            .await
            .unwrap();
        let mut out = String::new();
        while let Some(ev) = s.next().await {
            if let ChatEvent::TextDelta(t) = ev.unwrap() {
                out.push_str(&t);
            }
        }
        assert_eq!(out, "v2-ok");

        let from_env = {
            let _lock = crate::test_env::LOCK
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let env = crate::test_env::EnvGuard::clear(&["ANTHROPIC_BASE_URL"]);
            env.set("ANTHROPIC_BASE_URL", &v2_base);
            provider_for_config("anthropic", None, "http://127.0.0.1:8081/v1", None).unwrap()
        };
        let mut s2 = from_env
            .stream(
                request("anthropic", "claude-sonnet-4-5"),
                CancellationToken::new(),
            )
            .await
            .unwrap();
        let mut out2 = String::new();
        while let Some(ev) = s2.next().await {
            if let ChatEvent::TextDelta(t) = ev.unwrap() {
                out2.push_str(&t);
            }
        }
        assert_eq!(out2, "v2-ok");
    }

    #[tokio::test]
    async fn openai_responses_requests_encrypted_reasoning_and_replays_in_tool_loop() {
        let server = MockServer::start().await;
        let step1_sse = concat!(
            "data: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_1\"}}\n\n",
            "data: {\"type\":\"response.output_item.done\",\"item\":{\"id\":\"rs_1\",\"type\":\"reasoning\",\"status\":\"completed\",\"summary\":[{\"type\":\"summary_text\",\"text\":\"checked\"}],\"encrypted_content\":\"enc_blob_123\"}}\n\n",
            "data: {\"type\":\"response.output_item.done\",\"item\":{\"id\":\"fc_1\",\"type\":\"function_call\",\"call_id\":\"call_1\",\"name\":\"read\",\"arguments\":\"{\\\"path\\\":\\\"a.txt\\\"}\"}}\n\n",
            "data: {\"type\":\"response.completed\",\"response\":{\"usage\":{\"input_tokens\":10,\"output_tokens\":5}}}\n\n",
        );
        let step2_sse = concat!(
            "data: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_2\"}}\n\n",
            "data: {\"type\":\"response.output_text.delta\",\"delta\":\"done\"}\n\n",
            "data: {\"type\":\"response.completed\",\"response\":{\"usage\":{\"input_tokens\":15,\"output_tokens\":3}}}\n\n",
        );
        Mock::given(method("POST"))
            .and(path("/v1/responses"))
            .respond_with(sse(step1_sse))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1/responses"))
            .respond_with(sse(step2_sse))
            .mount(&server)
            .await;

        let provider = responses::OpenAiResponses::new(
            &format!("{}/v1", server.uri()),
            Some("sk-test".into()),
        );
        let mut req1 = request("openai-responses", "gpt-5.3-codex");
        req1.model.variant = Some("high".into());
        req1.messages = vec![ChatMessage::new("user", "read a.txt")];

        let mut s1 = provider
            .stream(req1, CancellationToken::new())
            .await
            .unwrap();
        let mut captured_reasoning = Vec::new();
        let mut captured_calls = Vec::new();
        while let Some(ev) = s1.next().await {
            match ev.unwrap() {
                ChatEvent::ReasoningItem(item) => captured_reasoning.push(item),
                ChatEvent::ToolCallStart { id, name } => {
                    captured_calls.push((id, name, String::new()));
                }
                ChatEvent::ToolCallEnd { id, args } => {
                    if let Some(slot) = captured_calls.iter_mut().find(|(cid, _, _)| *cid == id) {
                        slot.2 = args.to_string();
                    }
                }
                _ => {}
            }
        }
        assert_eq!(captured_reasoning.len(), 1);
        assert_eq!(captured_reasoning[0]["id"], "rs_1");
        assert_eq!(captured_reasoning[0]["encrypted_content"], "enc_blob_123");
        assert!(captured_reasoning[0].get("status").is_none());

        let mut req2 = request("openai-responses", "gpt-5.3-codex");
        req2.model.variant = Some("high".into());
        req2.messages = vec![
            ChatMessage::new("user", "read a.txt"),
            ChatMessage {
                role: "assistant".into(),
                content: String::new(),
                tool_calls: captured_calls
                    .into_iter()
                    .map(|(id, name, arguments)| ToolCallRef {
                        id,
                        name,
                        arguments,
                    })
                    .collect(),
                reasoning_items: captured_reasoning,
                ..Default::default()
            },
            ChatMessage {
                tool_call_id: Some("call_1".into()),
                ..ChatMessage::new("tool", "file contents")
            },
        ];
        let mut s2 = provider
            .stream(req2, CancellationToken::new())
            .await
            .unwrap();
        let mut text = String::new();
        while let Some(ev) = s2.next().await {
            if let ChatEvent::TextDelta(t) = ev.unwrap() {
                text.push_str(&t);
            }
        }
        assert_eq!(text, "done");

        // Non-reasoning model with variant=none does not request encrypted reasoning.
        let mut req3 = request("openai-responses", "gpt-4o");
        req3.model.variant = Some("none".into());
        let mut s3 = provider
            .stream(req3, CancellationToken::new())
            .await
            .unwrap();
        while s3.next().await.is_some() {}

        let received = server.received_requests().await.unwrap();
        assert_eq!(received.len(), 3);
        let b1: Value = serde_json::from_slice(&received[0].body).unwrap();
        assert_eq!(b1["store"], false);
        assert_eq!(
            b1["include"],
            serde_json::json!(["reasoning.encrypted_content"])
        );

        let b2: Value = serde_json::from_slice(&received[1].body).unwrap();
        assert_eq!(b2["store"], false);
        assert_eq!(
            b2["include"],
            serde_json::json!(["reasoning.encrypted_content"])
        );
        let input = b2["input"].as_array().unwrap();
        assert_eq!(input[0]["role"], "user");
        assert_eq!(input[1]["type"], "reasoning");
        assert_eq!(input[1]["id"], "rs_1");
        assert_eq!(input[1]["encrypted_content"], "enc_blob_123");
        assert_eq!(input[2]["type"], "function_call");
        assert_eq!(input[2]["call_id"], "call_1");
        assert_eq!(input[3]["type"], "function_call_output");

        let b3: Value = serde_json::from_slice(&received[2].body).unwrap();
        assert!(b3.get("include").is_none());
    }

    #[tokio::test]
    async fn gemini_thought_signature_round_trip_and_base_url_override() {
        let server = MockServer::start().await;
        let step1_sse = concat!(
            "data: {\"candidates\":[{\"content\":{\"parts\":[",
            "{\"text\":\"checking file\",\"thought\":true},",
            "{\"functionCall\":{\"name\":\"read\",\"args\":{\"path\":\"a.txt\"}},\"thoughtSignature\":\"sig_fc_1\"}",
            "]},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":8,\"candidatesTokenCount\":4}}\n\n",
        );
        let step2_sse = "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"gemini-done\"}]},\"finishReason\":\"STOP\"}]}\n\n";
        Mock::given(method("POST"))
            .and(path("/v1beta/models/gemini-2.5-pro:streamGenerateContent"))
            .respond_with(sse(step1_sse))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1beta/models/gemini-2.5-pro:streamGenerateContent"))
            .respond_with(sse(step2_sse))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1/models/gemini-2.5-pro:streamGenerateContent"))
            .respond_with(sse(step2_sse))
            .mount(&server)
            .await;

        let p_env = {
            let _lock = crate::test_env::LOCK
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let env = crate::test_env::EnvGuard::clear(&["GEMINI_BASE_URL"]);
            env.set("GEMINI_BASE_URL", "http://example.com/v1beta");
            assert!(
                provider_for_config(
                    "google",
                    Some("AIza-test".into()),
                    "http://127.0.0.1:8081/v1",
                    None,
                )
                .is_none(),
                "insecure non-loopback GEMINI_BASE_URL must be rejected"
            );
            env.set("GEMINI_BASE_URL", &format!("{}/v1beta", server.uri()));
            provider_for_config("google", None, "http://127.0.0.1:8081/v1", None)
                .expect("loopback GEMINI_BASE_URL should work without key")
        };

        let mut req1 = request("google", "gemini-2.5-pro");
        req1.messages = vec![ChatMessage::new("user", "read a.txt")];
        let mut s1 = p_env.stream(req1, CancellationToken::new()).await.unwrap();
        let mut reasoning = String::new();
        let mut reasoning_items = Vec::new();
        let mut calls = Vec::new();
        while let Some(ev) = s1.next().await {
            match ev.unwrap() {
                ChatEvent::ReasoningDelta(t) => reasoning.push_str(&t),
                ChatEvent::ReasoningItem(item) => reasoning_items.push(item),
                ChatEvent::ToolCallStart { id, name } => calls.push((id, name, String::new())),
                ChatEvent::ToolCallEnd { id, args } => {
                    if let Some(slot) = calls.iter_mut().find(|(cid, _, _)| *cid == id) {
                        slot.2 = args.to_string();
                    }
                }
                _ => {}
            }
        }
        assert_eq!(reasoning, "checking file");
        assert_eq!(calls.len(), 1);
        assert!(reasoning_items.iter().any(|it| {
            it["type"] == "gemini_thought_signature" && it["thoughtSignature"] == "sig_fc_1"
        }));

        let mut req2 = request("google", "gemini-2.5-pro");
        req2.messages = vec![
            ChatMessage::new("user", "read a.txt"),
            ChatMessage {
                role: "assistant".into(),
                content: String::new(),
                tool_calls: calls
                    .into_iter()
                    .map(|(id, name, arguments)| ToolCallRef {
                        id,
                        name,
                        arguments,
                    })
                    .collect(),
                reasoning_items,
                ..Default::default()
            },
            ChatMessage {
                tool_call_id: Some("call_0".into()),
                ..ChatMessage::new("tool", "contents")
            },
        ];
        let mut s2 = p_env.stream(req2, CancellationToken::new()).await.unwrap();
        let mut out2 = String::new();
        while let Some(ev) = s2.next().await {
            if let ChatEvent::TextDelta(t) = ev.unwrap() {
                out2.push_str(&t);
            }
        }
        assert_eq!(out2, "gemini-done");

        // Custom wire_api = "gemini" with bare host base_url normalizes to /v1 and skips auth key.
        let mut headers = std::collections::BTreeMap::new();
        headers.insert("x-gemini-proxy".into(), "proxy-ok".into());
        let custom_cfg = freedas_core::config::CustomProviderConfig {
            base_url: server.uri(),
            wire_api: "gemini".into(),
            env_key: None,
            headers,
            models: vec!["gemini-2.5-pro".into()],
            model_context_window: None,
        };
        let p_custom = provider_for_config(
            "my-gemini",
            None,
            "http://127.0.0.1:8081/v1",
            Some(&custom_cfg),
        )
        .unwrap();
        let mut s3 = p_custom
            .stream(
                request("my-gemini", "gemini-2.5-pro"),
                CancellationToken::new(),
            )
            .await
            .unwrap();
        while s3.next().await.is_some() {}

        let received = server.received_requests().await.unwrap();
        assert_eq!(received.len(), 3);
        assert!(received[0].headers.get("x-goog-api-key").is_none());
        let body2: Value = serde_json::from_slice(&received[1].body).unwrap();
        let model_parts = body2["contents"][1]["parts"].as_array().unwrap();
        assert_eq!(model_parts[0]["thought"], true);
        assert_eq!(model_parts[0]["text"], "checking file");
        assert_eq!(model_parts[1]["functionCall"]["name"], "read");
        assert_eq!(model_parts[1]["thoughtSignature"], "sig_fc_1");
        assert_eq!(
            received[2]
                .headers
                .get("x-gemini-proxy")
                .unwrap()
                .to_str()
                .unwrap(),
            "proxy-ok"
        );
    }

    #[tokio::test]
    async fn anthropic_thinking_variant_signature_and_redacted_replay() {
        let server = MockServer::start().await;
        let step1_sse = concat!(
            "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":12,\"output_tokens\":1}}}\n\n",
            "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\"}}\n\n",
            "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"step \"}}\n\n",
            "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"one\"}}\n\n",
            "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"signature_delta\",\"signature\":\"sig_part1_\"}}\n\n",
            "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"signature_delta\",\"signature\":\"sig_part2\"}}\n\n",
            "data: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
            "data: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"redacted_thinking\",\"data\":\"redacted_blob_99\"}}\n\n",
            "data: {\"type\":\"content_block_stop\",\"index\":1}\n\n",
            "data: {\"type\":\"content_block_start\",\"index\":2,\"content_block\":{\"type\":\"tool_use\",\"id\":\"toolu_1\",\"name\":\"read\",\"input\":{}}}\n\n",
            "data: {\"type\":\"content_block_delta\",\"index\":2,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"path\\\":\\\"a.txt\\\"}\"}}\n\n",
            "data: {\"type\":\"content_block_stop\",\"index\":2}\n\n",
            "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\"},\"usage\":{\"output_tokens\":10}}\n\n",
            "data: {\"type\":\"message_stop\"}\n\n",
        );
        let step2_sse = concat!(
            "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":20,\"output_tokens\":1}}}\n\n",
            "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
            "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"done\"}}\n\n",
            "data: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
            "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":4}}\n\n",
            "data: {\"type\":\"message_stop\"}\n\n",
        );
        Mock::given(method("POST"))
            .and(path("/v1/messages"))
            .respond_with(sse(step1_sse))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1/messages"))
            .respond_with(sse(step2_sse))
            .mount(&server)
            .await;

        let provider = anthropic::Anthropic::with_base_url(
            &format!("{}/v1", server.uri()),
            Some("sk-ant-test".into()),
        );
        let mut req1 = request("anthropic", "claude-sonnet-4-5");
        req1.model.variant = Some("high".into());
        req1.temperature = Some(0.2);
        req1.messages = vec![ChatMessage::new("user", "read a.txt")];

        let mut s1 = provider
            .stream(req1, CancellationToken::new())
            .await
            .unwrap();
        let mut reasoning = String::new();
        let mut reasoning_items = Vec::new();
        let mut calls = Vec::new();
        while let Some(ev) = s1.next().await {
            match ev.unwrap() {
                ChatEvent::ReasoningDelta(t) => reasoning.push_str(&t),
                ChatEvent::ReasoningItem(item) => reasoning_items.push(item),
                ChatEvent::ToolCallStart { id, name } => calls.push((id, name, String::new())),
                ChatEvent::ToolCallEnd { id, args } => {
                    if let Some(slot) = calls.iter_mut().find(|(cid, _, _)| *cid == id) {
                        slot.2 = args.to_string();
                    }
                }
                _ => {}
            }
        }
        assert_eq!(reasoning, "step one");
        assert_eq!(reasoning_items.len(), 2);
        assert_eq!(reasoning_items[0]["type"], "thinking");
        assert_eq!(reasoning_items[0]["thinking"], "step one");
        assert_eq!(reasoning_items[0]["signature"], "sig_part1_sig_part2");
        assert_eq!(reasoning_items[1]["type"], "redacted_thinking");
        assert_eq!(reasoning_items[1]["data"], "redacted_blob_99");

        let mut req2 = request("anthropic", "claude-sonnet-4-5");
        req2.model.variant = Some("high".into());
        req2.messages = vec![
            ChatMessage::new("user", "read a.txt"),
            ChatMessage {
                role: "assistant".into(),
                content: String::new(),
                tool_calls: calls
                    .into_iter()
                    .map(|(id, name, arguments)| ToolCallRef {
                        id,
                        name,
                        arguments,
                    })
                    .collect(),
                reasoning_items,
                ..Default::default()
            },
            ChatMessage {
                tool_call_id: Some("toolu_1".into()),
                ..ChatMessage::new("tool", "body")
            },
        ];
        let mut s2 = provider
            .stream(req2, CancellationToken::new())
            .await
            .unwrap();
        while s2.next().await.is_some() {}

        // Non-thinking default (variant = None) omits `thinking` and preserves temperature.
        let mut req3 = request("anthropic", "claude-sonnet-4-5");
        req3.temperature = Some(0.3);
        let mut s3 = provider
            .stream(req3, CancellationToken::new())
            .await
            .unwrap();
        while s3.next().await.is_some() {}

        let received = server.received_requests().await.unwrap();
        assert_eq!(received.len(), 3);
        let b1: Value = serde_json::from_slice(&received[0].body).unwrap();
        assert_eq!(b1["thinking"]["type"], "enabled");
        assert_eq!(b1["thinking"]["budget_tokens"], 16384);
        assert!(b1["max_tokens"].as_u64().unwrap() > 16384);
        assert!(b1.get("temperature").is_none());

        let b2: Value = serde_json::from_slice(&received[1].body).unwrap();
        let blocks = b2["messages"][1]["content"].as_array().unwrap();
        assert_eq!(blocks.len(), 3);
        assert_eq!(blocks[0]["type"], "thinking");
        assert_eq!(blocks[0]["thinking"], "step one");
        assert_eq!(blocks[0]["signature"], "sig_part1_sig_part2");
        assert_eq!(blocks[1]["type"], "redacted_thinking");
        assert_eq!(blocks[1]["data"], "redacted_blob_99");
        assert_eq!(blocks[2]["type"], "tool_use");
        assert_eq!(blocks[2]["id"], "toolu_1");

        let b3: Value = serde_json::from_slice(&received[2].body).unwrap();
        assert!(b3.get("thinking").is_none());
        assert_eq!(b3["max_tokens"], 8000);
        assert!(b3.get("temperature").is_some());
    }

    #[tokio::test]
    async fn openai_compatible_uses_max_completion_tokens_and_omits_temperature_for_reasoning_models()
     {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/chat/completions"))
            .respond_with(sse("data: {\"choices\":[{\"delta\":{\"content\":\"ok\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n"))
            .mount(&server)
            .await;

        let provider =
            openai_compatible::OpenAiCompatible::new(&format!("{}/v1", server.uri()), None);

        for model_id in [
            "gpt-5.4",
            "gpt-5",
            "o1",
            "o1-mini",
            "o3",
            "o3-mini",
            "o4-mini",
            "openai/gpt-5.4",
        ] {
            let mut req = request("openai", model_id);
            req.temperature = Some(0.5);
            req.max_tokens = Some(8000);
            let mut s = provider
                .stream(req, CancellationToken::new())
                .await
                .unwrap();
            while s.next().await.is_some() {}
        }

        let mut req_4o = request("openai", "gpt-4o");
        req_4o.temperature = Some(0.5);
        req_4o.max_tokens = Some(4000);
        let mut s_4o = provider
            .stream(req_4o, CancellationToken::new())
            .await
            .unwrap();
        while s_4o.next().await.is_some() {}

        let received = server.received_requests().await.unwrap();
        assert_eq!(received.len(), 9);
        for req in &received[..8] {
            let b: Value = serde_json::from_slice(&req.body).unwrap();
            assert_eq!(b["max_completion_tokens"], 8000, "body: {b}");
            assert!(b.get("max_tokens").is_none(), "unexpected max_tokens: {b}");
            assert!(
                b.get("temperature").is_none(),
                "unexpected temperature: {b}"
            );
        }
        let b_4o: Value = serde_json::from_slice(&received[8].body).unwrap();
        assert_eq!(b_4o["max_tokens"], 4000);
        assert!(b_4o.get("max_completion_tokens").is_none());
        assert!(b_4o.get("temperature").is_some());

        // Shared helper also applies to oauth validation overrides (e.g. Inception max_completion_tokens).
        let mut val_body = serde_json::Map::new();
        apply_chat_completions_limits(
            &mut val_body,
            "mercury-3",
            Some(serde_json::json!(0)),
            Some(1),
            Some("max_completion_tokens"),
        );
        assert_eq!(
            val_body.get("max_completion_tokens"),
            Some(&serde_json::json!(1))
        );
        assert_eq!(val_body.get("temperature"), Some(&serde_json::json!(0)));
    }

    #[tokio::test]
    async fn openai_compatible_captures_and_replays_reasoning_content_on_tool_turns() {
        let server = MockServer::start().await;
        let step1_sse = concat!(
            "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"think \"}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"hard\",\"tool_calls\":[{\"index\":0,\"id\":\"call_rc_1\",\"type\":\"function\",\"function\":{\"name\":\"read\",\"arguments\":\"{\\\"path\\\":\\\"a.txt\\\"}\"}}]}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n",
            "data: [DONE]\n\n",
        );
        let step2_sse = "data: {\"choices\":[{\"delta\":{\"content\":\"done\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n";
        Mock::given(method("POST"))
            .and(path("/v1/chat/completions"))
            .respond_with(sse(step1_sse))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1/chat/completions"))
            .respond_with(sse(step2_sse))
            .mount(&server)
            .await;

        let provider = openai_compatible::OpenAiCompatible::new(
            &format!("{}/v1", server.uri()),
            Some("sk-ds".into()),
        );
        let mut req1 = request("deepseek", "deepseek-reasoner");
        req1.messages = vec![ChatMessage::new("user", "read a.txt")];
        let mut s1 = provider
            .stream(req1, CancellationToken::new())
            .await
            .unwrap();
        let mut reasoning = String::new();
        let mut reasoning_items = Vec::new();
        let mut calls = Vec::new();
        while let Some(ev) = s1.next().await {
            match ev.unwrap() {
                ChatEvent::ReasoningDelta(t) => reasoning.push_str(&t),
                ChatEvent::ReasoningItem(item) => reasoning_items.push(item),
                ChatEvent::ToolCallStart { id, name } => calls.push((id, name, String::new())),
                ChatEvent::ToolCallEnd { id, args } => {
                    if let Some(slot) = calls.iter_mut().find(|(cid, _, _)| *cid == id) {
                        slot.2 = args.to_string();
                    }
                }
                _ => {}
            }
        }
        assert_eq!(reasoning, "think hard");
        assert_eq!(reasoning_items.len(), 1);
        assert_eq!(reasoning_items[0]["type"], "openai_reasoning_content");
        assert_eq!(reasoning_items[0]["text"], "think hard");

        let mut req2 = request("deepseek", "deepseek-reasoner");
        req2.messages = vec![
            ChatMessage::new("user", "read a.txt"),
            ChatMessage {
                role: "assistant".into(),
                content: String::new(),
                tool_calls: calls
                    .into_iter()
                    .map(|(id, name, arguments)| ToolCallRef {
                        id,
                        name,
                        arguments,
                    })
                    .collect(),
                reasoning_items,
                ..Default::default()
            },
            ChatMessage {
                tool_call_id: Some("call_rc_1".into()),
                ..ChatMessage::new("tool", "file body")
            },
        ];
        let mut s2 = provider
            .stream(req2, CancellationToken::new())
            .await
            .unwrap();
        let mut out2 = String::new();
        while let Some(ev) = s2.next().await {
            if let ChatEvent::TextDelta(t) = ev.unwrap() {
                out2.push_str(&t);
            }
        }
        assert_eq!(out2, "done");

        let received = server.received_requests().await.unwrap();
        assert_eq!(received.len(), 2);
        let b2: Value = serde_json::from_slice(&received[1].body).unwrap();
        assert_eq!(b2["messages"][1]["role"], "assistant");
        assert_eq!(b2["messages"][1]["reasoning_content"], "think hard");
        assert_eq!(b2["messages"][1]["tool_calls"][0]["id"], "call_rc_1");
    }

    #[tokio::test]
    async fn gemini_variant_maps_to_thinking_config_for_2_5_and_3_plus() {
        let server = MockServer::start().await;
        let sse_ok = "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"ok\"}]},\"finishReason\":\"STOP\"}]}\n\n";
        Mock::given(method("POST"))
            .respond_with(sse(sse_ok))
            .mount(&server)
            .await;

        let provider = gemini::Gemini::with_base_url(
            &format!("{}/v1beta", server.uri()),
            Some("AIza-test".into()),
        );

        let variants_25 = [
            ("minimal", 1024u64),
            ("low", 2048),
            ("medium", 8192),
            ("high", 16384),
            ("xhigh", 32768),
            ("max", 32768),
        ];
        for (variant, _) in variants_25 {
            let mut req = request("google", "gemini-2.5-pro");
            req.model.variant = Some(variant.into());
            let mut s = provider
                .stream(req, CancellationToken::new())
                .await
                .unwrap();
            while s.next().await.is_some() {}
        }

        let mut req_flash = request("google", "gemini-2.5-flash");
        req_flash.model.variant = Some("max".into());
        let mut sf = provider
            .stream(req_flash, CancellationToken::new())
            .await
            .unwrap();
        while sf.next().await.is_some() {}

        let variants_3 = [
            ("minimal", "MINIMAL"),
            ("low", "LOW"),
            ("medium", "MEDIUM"),
            ("high", "HIGH"),
            ("xhigh", "HIGH"),
            ("max", "HIGH"),
        ];
        for (variant, _) in variants_3 {
            let mut req = request("google", "gemini-3.1-pro");
            req.model.variant = Some(variant.into());
            let mut s = provider
                .stream(req, CancellationToken::new())
                .await
                .unwrap();
            while s.next().await.is_some() {}
        }

        let received = server.received_requests().await.unwrap();
        assert_eq!(received.len(), 13);
        for (idx, (_, expected_budget)) in variants_25.iter().enumerate() {
            let b: Value = serde_json::from_slice(&received[idx].body).unwrap();
            let tc = &b["generationConfig"]["thinkingConfig"];
            assert_eq!(tc["thinkingBudget"], *expected_budget);
            assert_eq!(tc["includeThoughts"], true);
            assert!(tc.get("thinkingLevel").is_none());
            assert!(
                b["generationConfig"]["maxOutputTokens"].as_u64().unwrap()
                    >= *expected_budget + 4096
            );
        }

        let bf: Value = serde_json::from_slice(&received[6].body).unwrap();
        assert_eq!(
            bf["generationConfig"]["thinkingConfig"]["thinkingBudget"],
            24576
        );

        for (offset, (_, expected_level)) in variants_3.iter().enumerate() {
            let b: Value = serde_json::from_slice(&received[7 + offset].body).unwrap();
            let tc = &b["generationConfig"]["thinkingConfig"];
            assert_eq!(tc["thinkingLevel"], *expected_level);
            assert_eq!(tc["includeThoughts"], true);
            assert!(tc.get("thinkingBudget").is_none());
        }
    }

    #[tokio::test]
    async fn custom_provider_fails_closed_on_unset_env_key_only_for_non_loopback() {
        let dir = std::env::temp_dir().join(format!("freedas-prov-env-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();

        let remote_providers: Vec<(&str, std::sync::Arc<dyn Provider>)> = {
            let _lock = crate::test_env::LOCK
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let _env = crate::test_env::EnvGuard::clear(&["FREEDAS_CUSTOM_PROV_TEST_KEY"]);
            ["chat", "responses", "anthropic", "gemini"]
                .into_iter()
                .map(|wire_api| {
                    let cfg = freedas_core::config::CustomProviderConfig {
                        base_url: "https://api.example.invalid/v1".into(),
                        wire_api: wire_api.into(),
                        env_key: Some("FREEDAS_CUSTOM_PROV_TEST_KEY".into()),
                        headers: Default::default(),
                        models: vec!["m1".into()],
                        model_context_window: None,
                    };
                    let provider = provider_for_auth(
                        &dir,
                        "remote_unset",
                        Some("m1"),
                        "http://127.0.0.1:8081/v1",
                        Some(&cfg),
                    )
                    .expect("custom provider should construct");
                    (wire_api, provider)
                })
                .collect()
        };

        for (wire_api, provider) in remote_providers {
            let err = match provider
                .stream(request("remote_unset", "m1"), CancellationToken::new())
                .await
            {
                Ok(_) => panic!("expected auth failure for {wire_api} with unset env_key"),
                Err(e) => e,
            };
            assert_eq!(err.kind, "auth", "{wire_api}: {err:?}");
            assert!(
                err.message.contains("FREEDAS_CUSTOM_PROV_TEST_KEY")
                    && err.message.contains("remote_unset"),
                "{wire_api}: {}",
                err.message
            );
        }

        // Loopback custom providers remain auth-optional even when env_key is unset.
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/chat/completions"))
            .respond_with(sse(
                "data: {\"choices\":[{\"delta\":{\"content\":\"ok\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n",
            ))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1/responses"))
            .respond_with(sse(
                "data: {\"type\":\"response.output_text.delta\",\"delta\":\"ok\"}\n\ndata: {\"type\":\"response.completed\",\"response\":{\"usage\":{\"input_tokens\":1,\"output_tokens\":1}}}\n\n",
            ))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1/messages"))
            .respond_with(sse(
                "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":1}}}\n\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"ok\"}}\n\ndata: {\"type\":\"message_stop\"}\n\n",
            ))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1/models/m1:streamGenerateContent"))
            .respond_with(sse(
                "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"ok\"}]},\"finishReason\":\"STOP\"}]}\n\n",
            ))
            .mount(&server)
            .await;

        let local_providers: Vec<(&str, std::sync::Arc<dyn Provider>)> = {
            let _lock = crate::test_env::LOCK
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let _env = crate::test_env::EnvGuard::clear(&["FREEDAS_CUSTOM_PROV_TEST_KEY"]);
            ["chat", "responses", "anthropic", "gemini"]
                .into_iter()
                .map(|wire_api| {
                    let local_cfg = freedas_core::config::CustomProviderConfig {
                        base_url: format!("{}/v1", server.uri()),
                        wire_api: wire_api.into(),
                        env_key: Some("FREEDAS_CUSTOM_PROV_TEST_KEY".into()),
                        headers: Default::default(),
                        models: vec!["m1".into()],
                        model_context_window: None,
                    };
                    let provider = provider_for_auth(
                        &dir,
                        "local_unset",
                        Some("m1"),
                        "http://127.0.0.1:8081/v1",
                        Some(&local_cfg),
                    )
                    .expect("loopback custom provider");
                    (wire_api, provider)
                })
                .collect()
        };

        for (wire_api, provider) in local_providers {
            let mut stream = provider
                .stream(request("local_unset", "m1"), CancellationToken::new())
                .await
                .unwrap_or_else(|e| panic!("loopback {wire_api} should stay auth-optional: {e:?}"));
            while stream.next().await.is_some() {}
        }
        assert_eq!(server.received_requests().await.unwrap().len(), 4);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn loopback_and_endpoint_url_checks_reject_spoofs_and_userinfo() {
        assert!(is_loopback_url("http://127.0.0.1:8080/v1"));
        assert!(is_loopback_url("http://localhost:11434/v1"));
        assert!(is_loopback_url("http://[::1]:8080/v1"));
        assert!(!is_loopback_url("http://127.evil.com/v1"));
        assert!(!is_loopback_url("http://user:pass@localhost:8080/v1"));

        assert!(endpoint_url_ok("https://api.example.com/v1"));
        assert!(endpoint_url_ok("api.internal"));
        assert!(!endpoint_url_ok("http://127.evil.com/v1"));
        assert!(!endpoint_url_ok("https://user:pass@api.example.com/v1"));
        assert!(!endpoint_url_ok("javascript:alert(1)"));
        assert!(!endpoint_url_ok("-a EvilApp"));

        assert!(strict_endpoint_url_ok("https://api.example.com/v1"));
        assert!(strict_endpoint_url_ok("http://127.0.0.1:8080"));
        assert!(!strict_endpoint_url_ok("api.internal"));
    }

    struct RawTextSseHandler;
    impl SseHandler for RawTextSseHandler {
        fn event(&mut self, data: &str) -> Vec<Result<ChatEvent, ProviderError>> {
            let d = data.trim();
            if d == "[DONE]" {
                return vec![Ok(ChatEvent::Finish {
                    reason: "stop".into(),
                })];
            }
            if d.is_empty() {
                return Vec::new();
            }
            vec![Ok(ChatEvent::TextDelta(d.to_string()))]
        }
    }

    async fn spawn_chunked_http_server(
        status_line: &str,
        content_type: &str,
        chunks: Vec<(Vec<u8>, Duration)>,
        hold_open: Option<Duration>,
    ) -> std::net::SocketAddr {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let status_line = status_line.to_string();
        let content_type = content_type.to_string();
        tokio::spawn(async move {
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut req_buf = [0u8; 2048];
                let _ = sock.read(&mut req_buf).await;
                let head = format!(
                    "HTTP/1.1 {status_line}\r\nContent-Type: {content_type}\r\nTransfer-Encoding: chunked\r\n\r\n"
                );
                if sock.write_all(head.as_bytes()).await.is_err() {
                    return;
                }
                for (chunk, delay) in chunks {
                    if !delay.is_zero() {
                        tokio::time::sleep(delay).await;
                    }
                    if chunk.is_empty() {
                        continue;
                    }
                    let header = format!("{:x}\r\n", chunk.len());
                    if sock.write_all(header.as_bytes()).await.is_err()
                        || sock.write_all(&chunk).await.is_err()
                        || sock.write_all(b"\r\n").await.is_err()
                        || sock.flush().await.is_err()
                    {
                        return;
                    }
                }
                if let Some(wait) = hold_open {
                    tokio::time::sleep(wait).await;
                } else {
                    let _ = sock.write_all(b"0\r\n\r\n").await;
                    let _ = sock.flush().await;
                }
            }
        });
        addr
    }

    #[tokio::test]
    async fn sse_stream_strips_split_utf8_bom_without_panicking() {
        let addr = spawn_chunked_http_server(
            "200 OK",
            "text/event-stream",
            vec![
                (vec![0xEF], Duration::ZERO),
                (vec![0xBB], Duration::ZERO),
                (vec![0xBF], Duration::ZERO),
                (b"data: hello\n\n".to_vec(), Duration::ZERO),
                (b"data: [DONE]\n\n".to_vec(), Duration::ZERO),
            ],
            None,
        )
        .await;

        let resp = http_client()
            .get(format!("http://{addr}/stream"))
            .send()
            .await
            .unwrap();
        let mut stream = sse_stream_with_idle_timeout(
            resp,
            CancellationToken::new(),
            RawTextSseHandler,
            Duration::from_secs(2),
        );
        let mut collected = String::new();
        let mut finished = false;
        while let Some(ev) = stream.next().await {
            match ev.unwrap() {
                ChatEvent::TextDelta(s) => collected.push_str(&s),
                ChatEvent::Finish { reason } => {
                    assert_eq!(reason, "stop");
                    finished = true;
                }
                _ => {}
            }
        }
        assert_eq!(collected, "hello");
        assert!(finished);

        // Valid non-BOM initial bytes starting with 0xEF 0xBB (e.g. U+FEEC = EF BB AC)
        // and interior U+FEFF after the leading BOM are preserved intact.
        let non_bom = SseSanitizedByteStream::new(futures::stream::iter(vec![
            Ok::<_, std::io::Error>(vec![0xEF]),
            Ok(vec![0xBB]),
            Ok(vec![0xAC]),
            Ok(b"\n\n".to_vec()),
        ]));
        let bytes: Vec<u8> = non_bom
            .collect::<Vec<_>>()
            .await
            .into_iter()
            .flat_map(|r| r.unwrap())
            .collect();
        assert_eq!(bytes, vec![0xEF, 0xBB, 0xAC, b'\n', b'\n']);

        let interior_bom =
            SseSanitizedByteStream::new(futures::stream::iter(vec![Ok::<_, std::io::Error>(
                b"\xEF\xBB\xBFdata: \xEF\xBB\xBFok\n\n".to_vec(),
            )]));
        let preserved: Vec<u8> = interior_bom
            .collect::<Vec<_>>()
            .await
            .into_iter()
            .flat_map(|r| r.unwrap())
            .collect();
        assert_eq!(preserved, b"data: \xEF\xBB\xBFok\n\n");
    }

    #[tokio::test]
    async fn sse_stream_rejects_oversized_unterminated_event() {
        // Split boundaries (\n\n, \r\n\r\n, \r\r) reset the per-event counter.
        let bounded_multi = SseSanitizedByteStream::with_max_event_bytes(
            futures::stream::iter(vec![
                Ok::<_, std::io::Error>(b"data: 1234567890\n".to_vec()),
                Ok(b"\ndata: 1234567890\r\n\r".to_vec()),
                Ok(b"\ndata: 1234567890\r\rdata: ok\n\n".to_vec()),
            ]),
            24,
        );
        let chunks: Result<Vec<_>, _> = bounded_multi
            .collect::<Vec<_>>()
            .await
            .into_iter()
            .collect();
        assert!(chunks.is_ok());

        // An unterminated event exceeding the small cap fails cleanly.
        let mut exceeded = SseSanitizedByteStream::with_max_event_bytes(
            futures::stream::iter(vec![
                Ok::<_, std::io::Error>(b"data: 1234567890\n\n".to_vec()),
                Ok(b"data: 123456789012345".to_vec()),
            ]),
            20,
        );
        assert!(exceeded.next().await.unwrap().is_ok());
        let err = exceeded.next().await.unwrap().unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("byte limit"), "{err}");

        // End-to-end sse_stream_with_idle_timeout enforces MAX_SSE_EVENT_BYTES.
        let chunk_payload = vec![b'a'; 1024 * 1024];
        let mut chunks = vec![(b"data: ".to_vec(), Duration::ZERO)];
        for _ in 0..9 {
            chunks.push((chunk_payload.clone(), Duration::ZERO));
        }
        let addr = spawn_chunked_http_server("200 OK", "text/event-stream", chunks, None).await;
        let resp = http_client()
            .get(format!("http://{addr}/oversized"))
            .send()
            .await
            .unwrap();
        let mut stream = sse_stream_with_idle_timeout(
            resp,
            CancellationToken::new(),
            RawTextSseHandler,
            Duration::from_secs(5),
        );
        let err = stream.next().await.unwrap().unwrap_err();
        assert_eq!(err.kind, "stream");
        assert!(err.message.contains("byte limit"), "{}", err.message);
    }

    #[tokio::test]
    async fn sse_stream_rejects_invalid_utf8_promptly_and_incomplete_eof() {
        // 1. Multi-byte UTF-8 split across chunks decodes cleanly.
        let split_utf8_addr = spawn_chunked_http_server(
            "200 OK",
            "text/event-stream",
            vec![
                (b"data: \xE2".to_vec(), Duration::ZERO),
                (b"\x82\xAC \xF0\x9F".to_vec(), Duration::ZERO),
                (b"\x91\x8D\n\n".to_vec(), Duration::ZERO),
                (b"data: [DONE]\n\n".to_vec(), Duration::ZERO),
            ],
            None,
        )
        .await;
        let resp = http_client()
            .get(format!("http://{split_utf8_addr}/utf8"))
            .send()
            .await
            .unwrap();
        let mut ok_stream = sse_stream_with_idle_timeout(
            resp,
            CancellationToken::new(),
            RawTextSseHandler,
            Duration::from_secs(2),
        );
        let first = ok_stream.next().await.unwrap().unwrap();
        assert!(matches!(first, ChatEvent::TextDelta(ref s) if s == "€ 👍"));

        // 2. Invalid UTF-8 mid-stream fails promptly without waiting for EOF or idle_timeout.
        let invalid_addr = spawn_chunked_http_server(
            "200 OK",
            "text/event-stream",
            vec![
                (b"data: before\n\n".to_vec(), Duration::ZERO),
                (b"data: \xFFbad".to_vec(), Duration::from_millis(10)),
            ],
            Some(Duration::from_secs(5)),
        )
        .await;
        let resp2 = http_client()
            .get(format!("http://{invalid_addr}/invalid"))
            .send()
            .await
            .unwrap();
        let mut bad_stream = sse_stream_with_idle_timeout(
            resp2,
            CancellationToken::new(),
            RawTextSseHandler,
            Duration::from_secs(3),
        );
        let first = bad_stream.next().await.unwrap().unwrap();
        assert!(matches!(first, ChatEvent::TextDelta(ref s) if s == "before"));

        let started = std::time::Instant::now();
        let err = tokio::time::timeout(Duration::from_millis(800), bad_stream.next())
            .await
            .expect("invalid UTF-8 must fail promptly before EOF/idle timeout")
            .unwrap()
            .unwrap_err();
        assert!(started.elapsed() < Duration::from_millis(800));
        assert_eq!(err.kind, "stream");
        assert!(err.message.contains("invalid UTF-8"), "{}", err.message);

        // 3. Incomplete trailing multi-byte sequence at EOF fails cleanly.
        let mut eof_tail = SseSanitizedByteStream::new(futures::stream::iter(vec![
            Ok::<_, std::io::Error>(b"data: hi".to_vec()),
            Ok(vec![0xE2, 0x82]),
        ]));
        assert!(eof_tail.next().await.unwrap().is_ok());
        let err = eof_tail.next().await.unwrap().unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("incomplete"), "{err}");

        let mut eof_bom =
            SseSanitizedByteStream::new(futures::stream::iter(vec![Ok::<_, std::io::Error>(
                vec![0xEF, 0xBB],
            )]));
        let err = eof_bom.next().await.unwrap().unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
    }

    #[tokio::test]
    async fn send_with_retry_for_caps_oversized_error_body() {
        let oversized = vec![b'x'; 4 * 1024 * 1024 + 1024];
        let addr = spawn_chunked_http_server(
            "400 Bad Request",
            "text/plain",
            vec![(oversized, Duration::ZERO)],
            None,
        )
        .await;

        let cancel = CancellationToken::new();
        let client = http_client();
        let url = format!("http://{addr}/fail");
        let err = send_with_retry_for(&cancel, Some("openai"), || client.get(&url))
            .await
            .unwrap_err();
        assert_eq!(err.kind, "http");
        assert_eq!(err.status, Some(400));
        assert!(!err.retryable);
        assert!(err.message.contains("exceeds"), "{}", err.message);
    }
}
