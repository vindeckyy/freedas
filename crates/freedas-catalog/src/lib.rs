//! Model catalog with pricing, capabilities, and quality priors.

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

const REASONING_VARIANTS: &[Cow<'static, str>] = &[
    Cow::Borrowed("low"),
    Cow::Borrowed("medium"),
    Cow::Borrowed("high"),
    Cow::Borrowed("max"),
];
const LOCAL_REASONING_VARIANTS: &[Cow<'static, str>] = &[
    Cow::Borrowed("low"),
    Cow::Borrowed("medium"),
    Cow::Borrowed("high"),
];
pub const ANTIGRAVITY_FULL_VARIANTS: &[Cow<'static, str>] = &[
    Cow::Borrowed("low"),
    Cow::Borrowed("medium"),
    Cow::Borrowed("high"),
    Cow::Borrowed("xhigh"),
];
pub const ANTIGRAVITY_STD_VARIANTS: &[Cow<'static, str>] = &[
    Cow::Borrowed("low"),
    Cow::Borrowed("medium"),
    Cow::Borrowed("high"),
];
const NO_VARIANTS: &[Cow<'static, str>] = &[];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub provider: Cow<'static, str>,
    /// Bare model id; never contains '/' (provider/id joins happen in
    /// [`full_id`]), so `full_id` always splits unambiguously on the first '/'.
    pub id: Cow<'static, str>,
    pub name: Cow<'static, str>,
    pub context: u64,
    pub max_output: u64,
    pub cost_input: f64,  // per 1M tokens
    pub cost_output: f64, // per 1M tokens
    pub cost_cache_read: f64,
    #[serde(default)]
    pub cost_cache_write: f64,
    pub tools: bool,
    pub reasoning: bool,
    pub vision: bool,
    pub quality: f32,            // 0..1 prior
    pub tier: Cow<'static, str>, // free|cheap|mid|frontier
    pub variants: Cow<'static, [Cow<'static, str>]>,
}

impl ModelInfo {
    pub fn full_id(&self) -> String {
        format!("{}/{}", self.provider, self.id)
    }

    /// Allocation-free check against a `"provider/id"` string.
    pub fn matches_full_id(&self, full_id: &str) -> bool {
        let Some((p, id)) = full_id.split_once('/') else {
            return false;
        };
        self.provider == p && self.id == freedas_core::config::canonical_model_id(id)
    }

    /// Eligible for automatic routing: tool-capable, not a client-locked free
    /// tier, and never consumer Antigravity ACP (`antigravity/*` requires an
    /// explicit interactive pin so `freedas/auto` cannot drain personal quota).
    pub fn routable(&self) -> bool {
        self.tools && self.tier != "free" && self.provider != "antigravity"
    }

    /// The one cache-aware billed-cost function shared by gateway ledgers,
    /// provider usage events, and router reservations.
    pub fn usage_cost(&self, input: u64, cache_read: u64, cache_write: u64, output: u64) -> f64 {
        let cached = cache_read.min(input);
        let fresh = input.saturating_sub(cached);
        (fresh as f64 * self.cost_input
            + cached as f64 * self.cost_cache_read
            + cache_write as f64 * self.cost_cache_write
            + output as f64 * self.cost_output)
            / 1e6
    }

    /// Worst-case reservation for `input`/`output` with `cached`/`written`
    /// tokens already known, else 0: fresh input prices the whole prompt.
    pub fn estimate_cost(&self, input: u64, output: u64) -> f64 {
        self.usage_cost(input, 0, 0, output)
    }

    /// Consistency gate for the const catalog and any future override loader:
    /// ids stay pin-compatible, prices are finite and non-negative, quality is
    /// a 0..1 prior, and limits are non-zero.
    pub fn validate(&self) -> Result<(), String> {
        if self.provider.is_empty() || self.provider.contains('/') {
            return Err(format!("bad provider {:?}", self.provider));
        }
        if self.id.is_empty() || self.id.contains('/') {
            return Err(format!("bad id {:?}", self.id));
        }
        for (name, v) in [
            ("cost_input", self.cost_input),
            ("cost_output", self.cost_output),
            ("cost_cache_read", self.cost_cache_read),
            ("cost_cache_write", self.cost_cache_write),
        ] {
            if !v.is_finite() || v < 0.0 {
                return Err(format!("{name} must be finite and >= 0, got {v}"));
            }
        }
        if !(0.0..=1.0).contains(&self.quality) || !self.quality.is_finite() {
            return Err(format!("quality must be in 0..=1, got {}", self.quality));
        }
        if self.context == 0 || self.max_output == 0 {
            return Err("context and max_output must be non-zero".into());
        }
        if !["free", "cheap", "mid", "frontier"].contains(&self.tier.as_ref()) {
            return Err(format!("bad tier {:?}", self.tier));
        }
        Ok(())
    }
}

/// The bundled catalog, built once per process.
///
/// Every call to [`builtin_catalog`] rebuilds ~100 models and their strings.
/// Code that only reads the catalog (pricing, model lookup) should borrow
/// this instead: a provider response prices its usage on every call.
static BUILTIN: std::sync::LazyLock<Vec<ModelInfo>> = std::sync::LazyLock::new(build_builtin);

/// The bundled catalog, borrowed. Building it costs ~100 allocations, so
/// hot paths (per-response pricing) use this rather than cloning.
pub fn builtin() -> &'static [ModelInfo] {
    &BUILTIN
}

pub fn builtin_catalog() -> Vec<ModelInfo> {
    BUILTIN.to_vec()
}

#[allow(clippy::too_many_arguments)]
fn mk_cached(
    provider: &'static str,
    id: &'static str,
    name: &'static str,
    context: u64,
    max_output: u64,
    cost_input: f64,
    cost_output: f64,
    cost_cache_read: f64,
    quality: f32,
) -> ModelInfo {
    let mut m = mk(
        provider,
        id,
        name,
        context,
        max_output,
        cost_input,
        cost_output,
        quality,
        true,
    );
    m.cost_cache_read = cost_cache_read;
    m.cost_cache_write = 0.0;
    m
}

fn build_builtin() -> Vec<ModelInfo> {
    let mut out = Vec::with_capacity(19 + OPENCODE_MODELS.len() * 2);
    out.extend([
        // Cheap tier
        mk(
            "deepseek",
            "deepseek-chat",
            "DeepSeek Chat",
            128_000,
            8_000,
            0.27,
            1.1,
            0.85,
            false,
        ),
        mk(
            "openrouter",
            // Bare id: upstream name is `deepseek/deepseek-chat`, flattened so
            // `full_id()` keeps the one-slash provider/id contract.
            "deepseek-chat",
            "DeepSeek via OpenRouter",
            128_000,
            8_000,
            0.27,
            1.1,
            0.85,
            false,
        ),
        mk(
            "openai",
            "gpt-4o-mini",
            "GPT-4o Mini",
            128_000,
            16_000,
            0.15,
            0.6,
            0.80,
            false,
        ),
        mk(
            "google",
            "gemini-2.0-flash",
            "Gemini 2.0 Flash",
            1_000_000,
            8_000,
            0.10,
            0.40,
            0.82,
            false,
        ),
        // Mid tier
        mk(
            "anthropic",
            "claude-sonnet-4-5",
            "Claude Sonnet 4.5",
            200_000,
            64_000,
            3.0,
            15.0,
            0.90,
            true,
        ),
        mk(
            "openai", "gpt-4o", "GPT-4o", 128_000, 16_000, 2.5, 10.0, 0.88, false,
        ),
        mk_cached(
            "openai",
            "gpt-5.4-mini",
            "GPT 5.4 Mini",
            272_000,
            64_000,
            0.75,
            4.5,
            0.075,
            0.86,
        ),
        mk_cached(
            "openai",
            "gpt-5.3-codex",
            "GPT 5.3 Codex",
            272_000,
            64_000,
            1.75,
            14.0,
            0.175,
            0.92,
        ),
        mk_cached(
            "openai", "gpt-5.4", "GPT 5.4", 272_000, 64_000, 2.5, 15.0, 0.25, 0.93,
        ),
        // ChatGPT Plus/Pro (Codex subscription) models
        mk_cached(
            "openai-codex",
            "gpt-5.1-codex-mini",
            "GPT 5.1 Codex Mini (Codex)",
            272_000,
            64_000,
            0.25,
            2.0,
            0.025,
            0.80,
        ),
        mk_cached(
            "openai-codex",
            "gpt-5.1-codex-max",
            "GPT 5.1 Codex Max (Codex)",
            272_000,
            64_000,
            1.25,
            10.0,
            0.125,
            0.91,
        ),
        mk_cached(
            "openai-codex",
            "gpt-5.2-codex",
            "GPT 5.2 Codex (Codex)",
            272_000,
            64_000,
            1.75,
            14.0,
            0.175,
            0.90,
        ),
        mk_cached(
            "openai-codex",
            "gpt-5.3-codex",
            "GPT 5.3 Codex (Codex)",
            272_000,
            64_000,
            1.75,
            14.0,
            0.175,
            0.92,
        ),
        mk_cached(
            "openai-codex",
            "gpt-5.4-mini",
            "GPT 5.4 Mini (Codex)",
            272_000,
            64_000,
            0.75,
            4.5,
            0.075,
            0.86,
        ),
        mk_cached(
            "openai-codex",
            "gpt-5.4",
            "GPT 5.4 (Codex)",
            272_000,
            64_000,
            2.5,
            15.0,
            0.25,
            0.93,
        ),
        mk(
            "google",
            "gemini-2.0-pro",
            "Gemini 2.0 Pro",
            1_000_000,
            64_000,
            1.25,
            5.0,
            0.89,
            false,
        ),
        // Frontier tier
        mk(
            "anthropic",
            "claude-opus-4-1",
            "Claude Opus 4.1",
            200_000,
            32_000,
            15.0,
            75.0,
            0.95,
            true,
        ),
        mk(
            "openai",
            "o1",
            "OpenAI o1",
            200_000,
            100_000,
            15.0,
            60.0,
            0.94,
            true,
        ),
        // Meta Model API (api.meta.ai/v1). Costs from models.dev; quality is
        // a placeholder prior (no public benchmark data yet).
        ModelInfo {
            provider: Cow::Borrowed("meta"),
            id: Cow::Borrowed("muse-spark-1.3"),
            name: Cow::Borrowed("Muse Spark 1.3"),
            context: 1_048_576,
            max_output: 131_072,
            cost_input: 1.25,
            cost_output: 4.25,
            cost_cache_read: 0.15,
            cost_cache_write: 0.0,
            tools: true,
            reasoning: true,
            vision: true,
            quality: 0.85,
            tier: Cow::Borrowed("mid"),
            variants: Cow::Borrowed(REASONING_VARIANTS),
        },
    ]);
    out.extend(opencode_catalog_for("opencode-go"));
    out.extend(opencode_catalog_for("opencode-zen"));
    out.extend(antigravity_catalog());
    for m in &out {
        debug_assert!(m.validate().is_ok(), "{}", m.full_id());
    }
    out
}

/// Official Antigravity ACP models (`agy acp --stdio`). Marked non-auto-routable
/// via `ModelInfo::routable()` so `freedas/auto` never silently picks them.
fn antigravity_catalog() -> Vec<ModelInfo> {
    let mk_agy = |id: &'static str,
                  name: &'static str,
                  variants: &'static [Cow<'static, str>],
                  tier: &'static str,
                  quality: f32| ModelInfo {
        provider: Cow::Borrowed("antigravity"),
        id: Cow::Borrowed(id),
        name: Cow::Borrowed(name),
        context: 1_048_576,
        max_output: 65_536,
        cost_input: 0.0,
        cost_output: 0.0,
        cost_cache_read: 0.0,
        cost_cache_write: 0.0,
        tools: true,
        reasoning: true,
        vision: true,
        quality,
        tier: Cow::Borrowed(tier),
        variants: Cow::Borrowed(variants),
    };
    vec![
        mk_agy(
            "gemini-4-neon",
            "Gemini 4 Neon (Antigravity ACP)",
            ANTIGRAVITY_FULL_VARIANTS,
            "frontier",
            0.94,
        ),
        mk_agy(
            "gemini-4-hydrogen",
            "Gemini 4 Hydrogen (Antigravity ACP)",
            ANTIGRAVITY_FULL_VARIANTS,
            "mid",
            0.90,
        ),
        mk_agy(
            "gemini-4-carbon",
            "Gemini 4 Carbon (Antigravity ACP)",
            ANTIGRAVITY_STD_VARIANTS,
            "cheap",
            0.84,
        ),
        mk_agy(
            "claude-opus-5-5",
            "Claude Opus 5.5 (Antigravity ACP)",
            ANTIGRAVITY_STD_VARIANTS,
            "frontier",
            0.95,
        ),
        mk_agy(
            "claude-sonnet-5-5",
            "Claude Sonnet 5.5 (Antigravity ACP)",
            ANTIGRAVITY_STD_VARIANTS,
            "mid",
            0.91,
        ),
        mk_agy(
            "gemini-pro-orchestrator-neon",
            "Orchestrator Neon (Antigravity ACP)",
            NO_VARIANTS,
            "frontier",
            0.93,
        ),
        mk_agy(
            "gemini-pro-orchestrator",
            "Orchestrator Carbon (Antigravity ACP)",
            NO_VARIANTS,
            "mid",
            0.88,
        ),
        mk_agy(
            "gemini-pro-orchestrator-argon",
            "Orchestrator Argon (Antigravity ACP)",
            NO_VARIANTS,
            "cheap",
            0.85,
        ),
    ]
}

#[allow(clippy::too_many_arguments)]
fn mk(
    provider: &'static str,
    id: &'static str,
    name: &'static str,
    context: u64,
    max_output: u64,
    cost_input: f64,
    cost_output: f64,
    quality: f32,
    reasoning: bool,
) -> ModelInfo {
    let tier = if cost_output <= 1.0 {
        "cheap"
    } else if cost_output <= 20.0 {
        "mid"
    } else {
        "frontier"
    };
    ModelInfo {
        provider: Cow::Borrowed(provider),
        id: Cow::Borrowed(id),
        name: Cow::Borrowed(name),
        context,
        max_output,
        cost_input,
        cost_output,
        cost_cache_read: cost_input * 0.1,
        // No published write price for the hand-listed models; billing a cache
        // write at the fresh-input rate is the documented provider floor.
        cost_cache_write: cost_input,
        tools: true,
        reasoning,
        vision: true,
        quality,
        tier: Cow::Borrowed(tier),
        variants: Cow::Borrowed(if reasoning {
            REASONING_VARIANTS
        } else {
            NO_VARIANTS
        }),
    }
}

/// OpenCode Console / Go models, priced from https://opencode.ai/docs/console/models
/// (pay-as-you-go, per 1M tokens; snapshot `PRICING_AS_OF` — refresh the table
/// against the docs page when bumping). Jev is a separate SystemOne protocol
/// and is not reachable through a chat-completions client, so it is not listed.
///
/// Tuple fields: (id, name, cost_input, cost_output, cost_cache_read,
/// cost_cache_write).
pub const PRICING_AS_OF: &str = "2026-11-11";
const OPENCODE_MODELS: &[(&str, &str, f64, f64, f64, f64)] = &[
    ("gpt-6-astra", "GPT 6 Astra", 10.0, 50.0, 1.0, 12.5),
    ("gpt-6-sol", "GPT 6 Sol", 2.0, 10.0, 0.2, 2.5),
    ("gpt-6.1-sol", "GPT 6.1 Sol", 2.0, 10.0, 0.1, 2.5),
    ("gpt-6-luna", "GPT 6 Luna", 0.1, 0.5, 0.01, 0.125),
    ("gpt-5.6-sol", "GPT 5.6 Sol", 4.0, 20.0, 0.4, 5.0),
    ("gpt-5.6-terra", "GPT 5.6 Terra", 2.0, 12.0, 0.2, 2.5),
    ("gpt-5.6-luna", "GPT 5.6 Luna", 0.2, 1.2, 0.02, 0.25),
    ("gpt-5.5", "GPT 5.5", 5.0, 30.0, 0.5, 0.0),
    ("gpt-5.5-pro", "GPT 5.5 Pro", 30.0, 180.0, 30.0, 0.0),
    ("gpt-5.4", "GPT 5.4", 2.5, 15.0, 0.25, 0.0),
    ("gpt-5.4-pro", "GPT 5.4 Pro", 30.0, 180.0, 30.0, 0.0),
    ("gpt-5.4-mini", "GPT 5.4 Mini", 0.75, 4.5, 0.075, 0.0),
    ("gpt-5.4-nano", "GPT 5.4 Nano", 0.2, 1.25, 0.02, 0.0),
    ("gpt-5.3-codex", "GPT 5.3 Codex", 1.75, 14.0, 0.175, 0.0),
    (
        "gpt-5.3-codex-spark",
        "GPT 5.3 Codex Spark",
        1.75,
        14.0,
        0.175,
        0.0,
    ),
    ("gpt-5.2", "GPT 5.2", 1.75, 14.0, 0.175, 0.0),
    ("gpt-5.2-codex", "GPT 5.2 Codex", 1.75, 14.0, 0.175, 0.0),
    ("gpt-5.1", "GPT 5.1", 1.07, 8.5, 0.107, 0.0),
    ("gpt-5.1-codex", "GPT 5.1 Codex", 1.07, 8.5, 0.107, 0.0),
    (
        "gpt-5.1-codex-max",
        "GPT 5.1 Codex Max",
        1.25,
        10.0,
        0.125,
        0.0,
    ),
    (
        "gpt-5.1-codex-mini",
        "GPT 5.1 Codex Mini",
        0.25,
        2.0,
        0.025,
        0.0,
    ),
    ("gpt-5", "GPT 5", 1.07, 8.5, 0.107, 0.0),
    ("gpt-5-codex", "GPT 5 Codex", 1.07, 8.5, 0.107, 0.0),
    ("gpt-5-nano", "GPT 5 Nano", 0.05, 0.4, 0.005, 0.0),
    ("claude-fable-5-2", "Claude Fable 5.2", 8.0, 40.0, 0.2, 10.0),
    (
        "claude-fable-5-1",
        "Claude Fable 5.1",
        10.0,
        50.0,
        0.25,
        12.5,
    ),
    ("claude-fable-5", "Claude Fable 5", 10.0, 50.0, 1.0, 12.5),
    ("claude-opus-5-5", "Claude Opus 5.5", 4.0, 20.0, 0.2, 5.0),
    ("claude-opus-5", "Claude Opus 5", 5.0, 25.0, 0.5, 6.25),
    ("claude-opus-4-8", "Claude Opus 4.8", 5.0, 25.0, 0.5, 6.25),
    ("claude-opus-4-7", "Claude Opus 4.7", 5.0, 25.0, 0.5, 6.25),
    ("claude-opus-4-6", "Claude Opus 4.6", 5.0, 25.0, 0.5, 6.25),
    ("claude-opus-4-5", "Claude Opus 4.5", 5.0, 25.0, 0.5, 6.25),
    (
        "claude-sonnet-5-5",
        "Claude Sonnet 5.5",
        2.0,
        10.0,
        0.1,
        2.5,
    ),
    ("claude-sonnet-5", "Claude Sonnet 5", 2.0, 10.0, 0.2, 2.5),
    (
        "claude-sonnet-4-6",
        "Claude Sonnet 4.6",
        3.0,
        15.0,
        0.3,
        3.75,
    ),
    (
        "claude-sonnet-4-5",
        "Claude Sonnet 4.5",
        3.0,
        15.0,
        0.3,
        3.75,
    ),
    (
        "claude-haiku-5-5",
        "Claude Haiku 5.5",
        0.1,
        0.5,
        0.01,
        0.125,
    ),
    ("claude-haiku-4-5", "Claude Haiku 4.5", 1.0, 5.0, 0.1, 1.25),
    ("gemini-4-argon", "Gemini 4 Argon", 4.0, 20.0, 0.2, 0.0),
    ("gemini-3.8-flash", "Gemini 3.8 Flash", 1.5, 7.5, 0.15, 0.0),
    ("gemini-3.7-flash", "Gemini 3.7 Flash", 1.5, 7.5, 0.15, 0.0),
    ("gemini-3.6-flash", "Gemini 3.6 Flash", 1.5, 7.5, 0.15, 0.0),
    ("gemini-3.5-flash", "Gemini 3.5 Flash", 1.5, 9.0, 0.15, 0.0),
    (
        "gemini-3.5-flash-lite",
        "Gemini 3.5 Flash Lite",
        0.3,
        2.5,
        0.03,
        0.0,
    ),
    ("gemini-3.1-pro", "Gemini 3.1 Pro", 2.0, 12.0, 0.2, 0.0),
    ("gemini-3-flash", "Gemini 3 Flash", 0.5, 3.0, 0.05, 0.0),
    ("grok-4.7", "Grok 4.7", 2.0, 6.0, 0.5, 0.0),
    ("grok-4.6", "Grok 4.6", 2.0, 6.0, 0.5, 0.0),
    ("grok-4.5", "Grok 4.5", 2.0, 6.0, 0.3, 0.0),
    ("grok-build-0.1", "Grok Build 0.1", 1.0, 2.0, 0.2, 0.0),
    ("muse-ember-1.0", "Muse Ember 1.0", 0.1, 0.5, 0.004, 0.0),
    ("muse-wonder-1.0", "Muse Wonder 1.0", 4.0, 20.0, 0.2, 0.0),
    ("muse-spark-1.3", "Muse Spark 1.3", 1.25, 4.25, 0.15, 0.0),
    ("muse-spark-1.2", "Muse Spark 1.2", 1.25, 4.25, 0.15, 0.0),
    ("qwen3.8-max", "Qwen3.8 Max", 2.0, 6.0, 0.25, 2.5),
    ("qwen3.8-flash", "Qwen3.8 Flash", 0.15, 0.47, 0.016, 0.2),
    ("qwen3.6-plus", "Qwen3.6 Plus", 0.5, 3.0, 0.05, 0.625),
    ("qwen3.5-plus", "Qwen3.5 Plus", 0.2, 1.2, 0.02, 0.25),
    (
        "deepseek-v4.1-flash",
        "DeepSeek V4.1 Flash",
        0.3,
        1.2,
        0.006,
        0.0,
    ),
    ("deepseek-v4-pro", "DeepSeek V4 Pro", 1.74, 3.48, 0.145, 0.0),
    ("minimax-m3", "MiniMax M3", 0.3, 1.2, 0.06, 0.0),
    ("minimax-m2.7", "MiniMax M2.7", 0.3, 1.2, 0.06, 0.0),
    ("minimax-m2.5", "MiniMax M2.5", 0.3, 1.2, 0.06, 0.0),
    ("glm-5.3-flash", "GLM 5.3 Flash", 0.15, 0.5, 0.03, 0.0),
    ("glm-5.3", "GLM 5.3", 1.4, 4.4, 0.26, 0.0),
    ("glm-5.2", "GLM 5.2", 1.4, 4.4, 0.26, 0.0),
    ("glm-5.1", "GLM 5.1", 1.4, 4.4, 0.26, 0.0),
    ("glm-5", "GLM 5", 1.0, 3.2, 0.2, 0.0),
    ("kimi-k2.5", "Kimi K2.5", 0.6, 3.0, 0.1, 0.0),
    ("kimi-k2.6", "Kimi K2.6", 0.95, 4.0, 0.16, 0.0),
    ("kimi-k2.7-code", "Kimi K2.7 Code", 0.95, 4.0, 0.19, 0.0),
    ("kimi-k3", "Kimi K3", 3.0, 15.0, 0.3, 3.0),
    ("mistral-large-4", "Mistral Large 4", 1.36, 4.18, 0.14, 0.0),
    ("big-pickle", "Big Pickle", 0.0, 0.0, 0.0, 0.0),
    ("iceman-free", "Iceman Free", 0.0, 0.0, 0.0, 0.0),
    (
        "inkling-2-small-free",
        "Inkling 2 Small Free",
        0.0,
        0.0,
        0.0,
        0.0,
    ),
    (
        "glm-5.3-flash-free",
        "GLM-5.3-Flash Free",
        0.0,
        0.0,
        0.0,
        0.0,
    ),
    (
        "deepseek-v4.1-flash-free",
        "DeepSeek V4.1 Flash Free",
        0.0,
        0.0,
        0.0,
        0.0,
    ),
    (
        "minimax-m3.1-flash-free",
        "MiniMax M3.1 Flash Free",
        0.0,
        0.0,
        0.0,
        0.0,
    ),
    ("beam-free", "Beam Free", 0.0, 0.0, 0.0, 0.0),
    ("flint-40b-free", "Flint 40B Free", 0.0, 0.0, 0.0, 0.0),
    ("longcat-2.5-free", "LongCat 2.5 Free", 0.0, 0.0, 0.0, 0.0),
    (
        "mimo-v2.6-flash-free",
        "MiMo-V2.6-Flash Free",
        0.0,
        0.0,
        0.0,
        0.0,
    ),
    (
        "nemotron-3-ultra-free",
        "Nemotron 3 Ultra Free",
        0.0,
        0.0,
        0.0,
        0.0,
    ),
    (
        "nemotron-3.5-lightning-free",
        "Nemotron 3.5 Lightning Free",
        0.0,
        0.0,
        0.0,
        0.0,
    ),
    (
        "nemotron-3.5-super-vl-free",
        "Nemotron 3.5 Super VL Free",
        0.0,
        0.0,
        0.0,
        0.0,
    ),
];

/// Family-level context and capability metadata; the authoritative source is
/// `https://opencode.ai/inference/v1/models`. These are conservative defaults.
fn opencode_meta(id: &str) -> (u64, u64, bool, bool) {
    if id.starts_with("gpt-") {
        (272_000, 64_000, true, true)
    } else if id.starts_with("claude-") {
        (200_000, 64_000, true, true)
    } else if id.starts_with("gemini-") {
        (1_000_000, 65_536, true, true)
    } else if id.starts_with("grok-") {
        (256_000, 64_000, true, true)
    } else if id.starts_with("kimi-") {
        (256_000, 32_000, false, true)
    } else if id.starts_with("qwen") {
        (128_000, 32_000, true, true)
    } else if id.starts_with("deepseek-") || id.starts_with("glm-") {
        (128_000, 32_000, false, true)
    } else if id.starts_with("muse-") {
        (128_000, 32_000, true, true)
    } else if id.starts_with("mistral-") || id.contains("-vl") {
        (128_000, 32_000, true, false)
    } else {
        (128_000, 32_000, false, false)
    }
}

fn opencode_catalog_for(provider: &'static str) -> impl Iterator<Item = ModelInfo> {
    OPENCODE_MODELS.iter().map(
        move |(id, name, cost_input, cost_output, cost_cache_read, cost_cache_write)| {
            let (context, max_output, vision, reasoning) = opencode_meta(id);
            let quality = if *cost_output <= 1.0 {
                0.55
            } else if *cost_output <= 5.0 {
                0.70
            } else if *cost_output <= 15.0 {
                0.80
            } else {
                0.90
            };
            // Free-tier models only answer the OpenCode client, so the router
            // must not pick them for a third-party client; pinning still works.
            let tier = if *cost_input == 0.0 && *cost_output == 0.0 {
                "free"
            } else if *cost_output <= 1.0 {
                "cheap"
            } else if *cost_output <= 20.0 {
                "mid"
            } else {
                "frontier"
            };
            ModelInfo {
                provider: Cow::Borrowed(provider),
                id: Cow::Borrowed(*id),
                name: Cow::Borrowed(*name),
                context,
                max_output,
                cost_input: *cost_input,
                cost_output: *cost_output,
                cost_cache_read: *cost_cache_read,
                cost_cache_write: *cost_cache_write,
                tools: true,
                reasoning,
                vision,
                quality,
                tier: Cow::Borrowed(tier),
                variants: Cow::Borrowed(if reasoning {
                    REASONING_VARIANTS
                } else {
                    NO_VARIANTS
                }),
            }
        },
    )
}

pub fn get_model<'a>(catalog: &'a [ModelInfo], full_id: &str) -> Option<&'a ModelInfo> {
    catalog.iter().find(|m| m.matches_full_id(full_id))
}

/// Allocation-free catalog lookup when `provider` and `id` are already split.
pub fn get_model_parts<'a>(
    catalog: &'a [ModelInfo],
    provider: &str,
    id: &str,
) -> Option<&'a ModelInfo> {
    catalog
        .iter()
        .find(|m| m.provider == provider && m.id == freedas_core::config::canonical_model_id(id))
}

/// Build a [`ModelInfo`] entry for a dynamically discovered local or custom model.
pub fn model_info_for_discovered(provider: &str, id: &str) -> ModelInfo {
    model_info_for_discovered_with_context(provider, id, None)
}

fn has_model_token(id: &str, token: &str) -> bool {
    let is_sep = |b: u8| matches!(b, b'-' | b'_' | b'/' | b'.' | b':');
    let bytes = id.as_bytes();
    let mut start = 0;
    while let Some(rel) = freedas_core::find_ascii_ci(&id[start..], token) {
        let idx = start + rel;
        let end = idx + token.len();
        let left_ok = idx == 0 || is_sep(bytes[idx - 1]);
        let right_ok = end == bytes.len() || is_sep(bytes[end]);
        if left_ok && right_ok {
            return true;
        }
        start = idx + 1;
    }
    false
}

fn discovered_model_supports_reasoning(id: &str) -> bool {
    const KEYWORDS: &[&str] = &[
        "r1",
        "think",
        "reasoner",
        "qwq",
        "qwen3",
        "gpt-5",
        "gpt-oss",
        "claude-3.7",
        "claude-3-7",
        "claude-sonnet-4",
        "claude-opus-4",
        "claude-haiku-4",
        "claude-sonnet-5",
        "claude-opus-5",
        "gemini-2.5",
        "gemini-3",
    ];
    KEYWORDS
        .iter()
        .any(|kw| freedas_core::contains_ascii_ci(id, kw))
        || ["o1", "o3", "o4"]
            .iter()
            .any(|tok| has_model_token(id, tok))
}

/// Build a [`ModelInfo`] entry for a dynamically discovered local or custom model,
/// honoring an optional positive context window override instead of `128_000`.
pub fn model_info_for_discovered_with_context(
    provider: &str,
    id: &str,
    context_override: Option<u64>,
) -> ModelInfo {
    let reasoning = discovered_model_supports_reasoning(id);
    let vision = ["vl", "vision", "llava", "pixtral"]
        .iter()
        .any(|kw| freedas_core::contains_ascii_ci(id, kw));
    let context = context_override.filter(|&c| c > 0).unwrap_or(128_000);
    ModelInfo {
        provider: Cow::Owned(provider.to_string()),
        id: Cow::Owned(id.to_string()),
        name: Cow::Owned(id.to_string()),
        context,
        max_output: 8_192.min(context),
        cost_input: 0.0,
        cost_output: 0.0,
        cost_cache_read: 0.0,
        cost_cache_write: 0.0,
        tools: true,
        reasoning,
        vision,
        quality: 0.72,
        tier: Cow::Borrowed("cheap"),
        variants: Cow::Borrowed(if reasoning {
            LOCAL_REASONING_VARIANTS
        } else {
            NO_VARIANTS
        }),
    }
}

/// Representative default models for configured local OpenAI-compatible servers.
/// Kept out of [`builtin`] so unconfigured environments fail loudly with auth
/// remediation instead of routing to an unrunning local port.
pub fn local_provider_defaults(provider: &str) -> Vec<ModelInfo> {
    let canonical = match provider {
        "lm-studio" | "lmstudio" => "lmstudio",
        "ollama" => "ollama",
        other => other,
    };
    match canonical {
        "ollama" => vec![
            model_info_for_discovered("ollama", "llama3.2"),
            model_info_for_discovered("ollama", "qwen2.5-coder"),
            model_info_for_discovered("ollama", "deepseek-r1"),
        ],
        "lmstudio" => vec![
            model_info_for_discovered("lmstudio", "qwen2.5-coder"),
            model_info_for_discovered("lmstudio", "llama-3.2"),
            model_info_for_discovered("lmstudio", "deepseek-r1"),
        ],
        _ => Vec::new(),
    }
}

/// Discover locally pulled Ollama models from `<home>/.ollama/models/manifests`
/// using only local filesystem reads (zero network calls).
pub fn installed_ollama_models_in(home: &std::path::Path) -> Vec<ModelInfo> {
    let manifests = home.join(".ollama").join("models").join("manifests");
    if !manifests.is_dir() {
        return Vec::new();
    }
    let mut ids = std::collections::BTreeSet::new();
    // Standard layout: manifests/<registry>/<namespace>/<model>/<tag>
    let Ok(registries) = std::fs::read_dir(&manifests) else {
        return Vec::new();
    };
    for reg in registries.flatten() {
        if !reg.path().is_dir() {
            continue;
        }
        let Ok(namespaces) = std::fs::read_dir(reg.path()) else {
            continue;
        };
        for ns in namespaces.flatten() {
            let ns_name = ns.file_name();
            let ns_str = ns_name.to_string_lossy();
            if ns_str.starts_with('.') || !ns.path().is_dir() {
                continue;
            }
            let Ok(models) = std::fs::read_dir(ns.path()) else {
                continue;
            };
            for model in models.flatten() {
                let model_name = model.file_name();
                let model_str = model_name.to_string_lossy();
                if model_str.starts_with('.') || !model.path().is_dir() {
                    continue;
                }
                let Ok(tags) = std::fs::read_dir(model.path()) else {
                    continue;
                };
                for tag in tags.flatten() {
                    let tag_name = tag.file_name();
                    let tag_str = tag_name.to_string_lossy();
                    if tag_str.starts_with('.') || !tag.path().is_file() {
                        continue;
                    }
                    let id = if tag_str == "latest" {
                        model_str.to_string()
                    } else {
                        format!("{model_str}:{tag_str}")
                    };
                    if !id.contains('/') && !id.is_empty() {
                        ids.insert(id);
                    }
                }
            }
        }
    }
    ids.into_iter()
        .map(|id| model_info_for_discovered("ollama", &id))
        .collect()
}

/// Build an effective catalog restricted to `configured_providers` (excluding
/// `disabled_providers`), including local provider defaults for configured
/// `ollama`/`lmstudio` when no `extra_models` were supplied for them.
pub fn catalog_for_configured(
    configured_providers: &[&str],
    disabled_providers: &[String],
    extra_models: &[ModelInfo],
) -> Vec<ModelInfo> {
    let is_enabled = |p: &str| !disabled_providers.iter().any(|d| d == p);
    let is_configured = |p: &str| configured_providers.contains(&p);
    let mut out: Vec<ModelInfo> = builtin()
        .iter()
        .filter(|m| is_enabled(&m.provider) && is_configured(&m.provider))
        .cloned()
        .collect();
    for m in extra_models {
        if is_enabled(&m.provider)
            && is_configured(&m.provider)
            && get_model_parts(&out, &m.provider, &m.id).is_none()
        {
            out.push(m.clone());
        }
    }
    for local in ["ollama", "lmstudio"] {
        if is_enabled(local) && is_configured(local) && !out.iter().any(|m| m.provider == local) {
            out.extend(local_provider_defaults(local));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opencode_catalog_covers_the_console_list() {
        let c = builtin_catalog();
        let opencode: Vec<_> = c.iter().filter(|m| m.provider == "opencode-go").collect();
        assert_eq!(opencode.len(), 87);
        let flash = opencode
            .iter()
            .find(|m| m.id == "deepseek-v4.1-flash")
            .unwrap();
        assert_eq!(flash.cost_input, 0.30);
        assert_eq!(flash.cost_output, 1.20);
        assert_eq!(flash.cost_cache_read, 0.006);
        assert!(
            opencode
                .iter()
                .any(|m| m.id == "deepseek-v4.1-flash-free" && m.tier == "free")
        );
        assert!(
            opencode
                .iter()
                .any(|m| m.id == "claude-opus-5" && m.tier == "frontier")
        );
    }

    #[test]
    fn tiers_and_cost() {
        let c = builtin_catalog();
        assert!(c.iter().any(|m| m.tier == "cheap"));
        assert!(c.iter().any(|m| m.tier == "frontier"));
        let m = &c[0];
        assert!(m.estimate_cost(1_000_000, 1_000_000) > 0.0);
    }

    #[test]
    fn every_row_validates_and_ids_stay_pin_compatible() {
        for m in builtin_catalog() {
            m.validate()
                .unwrap_or_else(|e| panic!("{}: {e}", m.full_id()));
            assert_eq!(m.full_id().matches('/').count(), 1);
        }
        // Zero-priced rows are always free tier, including the non-*-free ids.
        let catalog = builtin_catalog();
        let pickle = get_model(&catalog, "opencode-go/big-pickle").unwrap();
        assert_eq!(pickle.tier, "free");
        assert!(!pickle.routable());

        // Consumer Antigravity ACP models require an explicit pin and are never auto-routed.
        let neon = get_model(&catalog, "antigravity/gemini-4-neon").unwrap();
        assert!(!neon.routable());
        assert_eq!(
            neon.variants.iter().map(|v| v.as_ref()).collect::<Vec<_>>(),
            vec!["low", "medium", "high", "xhigh"]
        );
        let orch = get_model(&catalog, "antigravity/gemini-pro-orchestrator").unwrap();
        assert!(!orch.routable());
        assert!(orch.variants.is_empty());
    }

    #[test]
    fn usage_cost_prices_cache_terms() {
        let catalog = builtin_catalog();
        let m = get_model(&catalog, "opencode-go/gpt-6-astra").unwrap();
        // 1M fresh + 1M cached-read + 1M cache-write + 1M output.
        let cost = m.usage_cost(2_000_000, 1_000_000, 1_000_000, 1_000_000);
        let expect = 10.0 + 1.0 + 12.5 + 50.0;
        assert!((cost - expect).abs() < 1e-9);
    }

    /// The catalog is built once per process: rebuilding ~100 models on every
    /// provider response is pure waste.
    #[test]
    fn the_bundled_catalog_is_built_once() {
        let first = builtin();
        let second = builtin();
        assert!(
            std::ptr::eq(first.as_ptr(), second.as_ptr()),
            "the catalog must be cached, not rebuilt per call"
        );
        assert_eq!(first.len(), builtin_catalog().len());
    }

    #[test]
    fn meta_muse_spark_uses_standard_pricing_and_retired_id_resolves() {
        let catalog = builtin();
        let spark = get_model(catalog, "meta/muse-spark-1.3").unwrap();
        assert_eq!(spark.name, "Muse Spark 1.3");
        assert_eq!(spark.context, 1_048_576);
        assert_eq!(spark.max_output, 131_072);
        assert_eq!(spark.cost_input, 1.25);
        assert_eq!(spark.cost_output, 4.25);
        assert_eq!(spark.cost_cache_read, 0.15);
        assert_eq!(spark.cost_cache_write, 0.0);
        assert_eq!(spark.tier, "mid");
        assert!(catalog.iter().all(|m| m.id != "muse-spark-1.3-contributor"));

        let aliased = get_model(catalog, "meta/muse-spark-1.3-contributor").unwrap();
        assert!(std::ptr::eq(spark, aliased));
        assert_eq!(
            get_model_parts(catalog, "meta", "muse-spark-1.3-contributor").map(|m| m.id.as_ref()),
            Some("muse-spark-1.3")
        );

        let opencode = get_model(catalog, "opencode-go/muse-spark-1.3").unwrap();
        assert_eq!(opencode.cost_input, spark.cost_input);
        assert_eq!(opencode.cost_output, spark.cost_output);
        assert_eq!(opencode.cost_cache_read, spark.cost_cache_read);
        assert_eq!(opencode.cost_cache_write, spark.cost_cache_write);
    }

    #[test]
    fn builtin_includes_openai_codex_and_opencode_zen() {
        let catalog = builtin();
        assert!(get_model(catalog, "openai-codex/gpt-5.3-codex").is_some());
        assert!(get_model(catalog, "openai-codex/gpt-5.4").is_some());
        assert!(get_model(catalog, "openai/gpt-5.3-codex").is_some());
        assert!(get_model(catalog, "opencode-zen/gpt-6-astra").is_some());
        assert!(get_model(catalog, "opencode-zen/big-pickle").is_some());
        assert_eq!(
            get_model_parts(catalog, "openai-codex", "gpt-5.3-codex").map(|m| m.full_id()),
            Some("openai-codex/gpt-5.3-codex".to_string())
        );
    }

    #[test]
    fn local_defaults_and_ollama_disk_discovery_work_without_network() {
        let ollama = local_provider_defaults("ollama");
        assert!(!ollama.is_empty());
        assert!(
            ollama
                .iter()
                .all(|m| m.provider == "ollama" && m.validate().is_ok())
        );

        let lms = local_provider_defaults("lm-studio");
        assert!(!lms.is_empty());
        assert!(
            lms.iter()
                .all(|m| m.provider == "lmstudio" && m.validate().is_ok())
        );

        let tmp = std::env::temp_dir().join(format!("freedas-cat-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let manifest_dir = tmp
            .join(".ollama")
            .join("models")
            .join("manifests")
            .join("registry.ollama.ai")
            .join("library");
        std::fs::create_dir_all(manifest_dir.join("llama3.2")).unwrap();
        std::fs::write(manifest_dir.join("llama3.2").join("latest"), "{}").unwrap();
        std::fs::create_dir_all(manifest_dir.join("qwen2.5-coder")).unwrap();
        std::fs::write(manifest_dir.join("qwen2.5-coder").join("7b"), "{}").unwrap();

        let discovered = installed_ollama_models_in(&tmp);
        let ids: Vec<_> = discovered.iter().map(|m| m.full_id()).collect();
        assert_eq!(
            ids,
            vec![
                "ollama/llama3.2".to_string(),
                "ollama/qwen2.5-coder:7b".to_string()
            ]
        );

        let configured = catalog_for_configured(&["ollama", "openai-codex"], &[], &discovered);
        assert!(get_model(&configured, "ollama/llama3.2").is_some());
        assert!(get_model(&configured, "ollama/qwen2.5-coder:7b").is_some());
        assert!(get_model(&configured, "openai-codex/gpt-5.3-codex").is_some());
        assert!(get_model(&configured, "anthropic/claude-sonnet-4-5").is_none());
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn non_reasoning_chat_models_do_not_expose_reasoning_variants() {
        let catalog = builtin();
        for id in [
            "openai/gpt-4o",
            "openai/gpt-4o-mini",
            "google/gemini-2.0-flash",
            "google/gemini-2.0-pro",
            "deepseek/deepseek-chat",
            "openrouter/deepseek-chat",
        ] {
            let m = get_model(catalog, id).unwrap_or_else(|| panic!("missing {id}"));
            assert!(!m.reasoning, "{id} should have reasoning = false");
            assert!(
                m.variants.is_empty(),
                "{id} should have empty variants, got {:?}",
                m.variants
            );
            assert!(matches!(m.provider, Cow::Borrowed(_)));
            assert!(matches!(m.id, Cow::Borrowed(_)));
            assert!(matches!(m.name, Cow::Borrowed(_)));
            assert!(matches!(m.tier, Cow::Borrowed(_)));
            assert!(matches!(m.variants, Cow::Borrowed(_)));
        }
        for id in [
            "openai/o1",
            "openai/gpt-5.4",
            "anthropic/claude-sonnet-4-5",
            "anthropic/claude-opus-4-1",
        ] {
            let m = get_model(catalog, id).unwrap_or_else(|| panic!("missing {id}"));
            assert!(m.reasoning, "{id} should have reasoning = true");
            assert!(
                !m.variants.is_empty(),
                "{id} should keep reasoning variants"
            );
        }
    }

    #[test]
    fn model_info_for_discovered_with_context_respects_override_instead_of_fixed_128k() {
        let default_custom = model_info_for_discovered("myprov", "custom-model");
        assert_eq!(default_custom.context, 128_000);

        let custom_200k =
            model_info_for_discovered_with_context("myprov", "custom-model", Some(200_000));
        assert_eq!(custom_200k.context, 200_000);

        let tiny = model_info_for_discovered_with_context("myprov", "tiny-model", Some(8_000));
        assert_eq!(tiny.context, 8_000);
        assert!(tiny.max_output <= tiny.context);

        let builtin_overridden =
            model_info_for_discovered_with_context("openai", "gpt-4o", Some(256_000));
        assert_eq!(builtin_overridden.context, 256_000);
    }

    #[test]
    fn discovered_reasoning_models_expose_variants_without_false_positives() {
        for id in [
            "o1",
            "o3-mini",
            "openai/o4-mini",
            "deepseek-reasoner",
            "anthropic/claude-sonnet-4-5",
            "google/gemini-2.5-pro",
        ] {
            let m = model_info_for_discovered("custom", id);
            assert!(m.reasoning, "{id} should enable reasoning");
            assert!(!m.variants.is_empty(), "{id} should expose variants");
        }
        for id in ["gpt-4o-mini", "llama3.2", "mistral-foo1", "co3-chat"] {
            let m = model_info_for_discovered("custom", id);
            assert!(!m.reasoning, "{id} should not enable reasoning");
            assert!(m.variants.is_empty(), "{id} should have empty variants");
        }
    }
}
