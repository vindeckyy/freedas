//! OpenAI Responses API (`/v1/responses`) streaming provider adapter.

use async_trait::async_trait;
use std::collections::{BTreeMap, BTreeSet};
use tokio_util::sync::CancellationToken;

use crate::{
    BoxStream, ChatEvent, ChatRequest, ModelRef, Provider, ProviderError, SseHandler,
    estimate_input_tokens, has_header_ignore_ascii_case, http_client, is_context_overflow_message,
    is_loopback_url, missing_auth_message_for, normalize_openai_compat_base, send_with_retry_for,
    sse_stream, truncate_body, usage_cost,
};

pub struct OpenAiResponses {
    pub base_url: String,
    pub api_key: Option<String>,
    pub client: reqwest::Client,
    pub headers: Vec<(String, String)>,
    chatgpt_codex: bool,
    auth_provider: Option<String>,
    env_key_hint: Option<String>,
}

impl OpenAiResponses {
    pub fn new(base_url: &str, api_key: Option<String>) -> Self {
        Self {
            base_url: normalize_openai_compat_base(base_url),
            api_key,
            client: http_client(),
            headers: Vec::new(),
            chatgpt_codex: false,
            auth_provider: None,
            env_key_hint: None,
        }
    }

    /// Build a Responses client targeting the ChatGPT Codex backend (`store: false`,
    /// `originator: freedas`, and `ChatGPT-Account-ID` header extracted from either
    /// `account_id` or the OAuth JWT payload).
    pub fn chatgpt_codex(
        base_url: &str,
        api_key: Option<String>,
        account_id: Option<String>,
    ) -> Self {
        let extracted_account = account_id.or_else(|| {
            api_key.as_deref().and_then(|token| {
                let claims = crate::oauth::decode_jwt_payload(token)?;
                claims["https://api.openai.com/auth"]["chatgpt_account_id"]
                    .as_str()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
            })
        });
        let mut headers = vec![("originator".to_string(), "freedas".to_string())];
        if let Some(acct) = extracted_account {
            headers.push(("ChatGPT-Account-ID".to_string(), acct));
        }
        let auth_provider = if is_loopback_url(base_url) {
            None
        } else {
            Some("openai-codex".to_string())
        };
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            api_key,
            client: http_client(),
            headers,
            chatgpt_codex: true,
            auth_provider,
            env_key_hint: None,
        }
    }

    /// Require a non-empty key/token and attach provider-specific 401 guidance.
    pub fn with_required_auth(mut self, provider: impl Into<String>) -> Self {
        self.auth_provider = Some(provider.into());
        self
    }

    pub(crate) fn with_required_auth_env(
        mut self,
        provider: impl Into<String>,
        env_key: Option<&str>,
    ) -> Self {
        self.auth_provider = Some(provider.into());
        self.env_key_hint = env_key
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_string);
        self
    }

    pub fn with_extra_headers(mut self, headers: Vec<(String, String)>) -> Self {
        self.headers = headers;
        self
    }

    fn require_auth(&self) -> Result<(), ProviderError> {
        let Some(provider) = self.auth_provider.as_deref() else {
            return Ok(());
        };
        let has_key = self
            .api_key
            .as_deref()
            .is_some_and(|k| !k.trim().is_empty());
        if !has_key {
            return Err(ProviderError {
                kind: "auth".into(),
                status: None,
                message: missing_auth_message_for(provider, self.env_key_hint.as_deref()),
                retryable: false,
            });
        }
        Ok(())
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
        if let Some(id) =
            crate::openai_compatible::sandbox_id(std::env::var("FREEDAS_SANDBOX_ID").ok())
        {
            req = req.header("x-freedas-sandbox", id);
        }
        req
    }
}

struct PendingCall {
    call_id: String,
    name: String,
    args: String,
    emitted_end: bool,
}

struct ResponsesHandler {
    model: ModelRef,
    estimated_input: u64,
    calls: BTreeMap<String, PendingCall>,
    output_bytes: u64,
    usage_emitted: bool,
    finished: bool,
    errored: bool,
    saw_reasoning_item_done: bool,
    seen_reasoning_ids: BTreeSet<String>,
}

fn normalize_reasoning_item(item: &serde_json::Value) -> Option<serde_json::Value> {
    if item.get("type").and_then(|t| t.as_str()) != Some("reasoning") {
        return None;
    }
    let encrypted = item
        .get("encrypted_content")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty());
    let summary_arr = item.get("summary").and_then(|v| v.as_array());
    let content_arr = item.get("content").and_then(|v| v.as_array());
    let has_summary = summary_arr.is_some_and(|a| !a.is_empty());
    let has_content = content_arr.is_some_and(|a| !a.is_empty());
    if encrypted.is_none() && !has_summary && !has_content {
        return None;
    }
    let mut obj = serde_json::Map::new();
    obj.insert("type".into(), serde_json::json!("reasoning"));
    if let Some(id) = item
        .get("id")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
    {
        obj.insert("id".into(), serde_json::json!(id));
    }
    obj.insert(
        "summary".into(),
        serde_json::Value::Array(summary_arr.cloned().unwrap_or_default()),
    );
    if let Some(content) = content_arr {
        obj.insert("content".into(), serde_json::Value::Array(content.clone()));
    }
    if let Some(enc) = encrypted {
        obj.insert("encrypted_content".into(), serde_json::json!(enc));
    }
    Some(serde_json::Value::Object(obj))
}

fn is_responses_reasoning_model(model_id: &str) -> bool {
    let trimmed = model_id.trim();
    let short = trimmed.rsplit('/').next().unwrap_or(trimmed);
    crate::is_openai_reasoning_chat_model(model_id)
        || freedas_core::contains_ascii_ci(short, "codex")
}

impl ResponsesHandler {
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

    fn flush_call(call: &mut PendingCall, out: &mut Vec<Result<ChatEvent, ProviderError>>) {
        if call.emitted_end || call.name.is_empty() {
            return;
        }
        call.emitted_end = true;
        let trimmed = call.args.trim();
        let args = if trimmed.is_empty() {
            serde_json::json!({})
        } else {
            match serde_json::from_str(trimmed) {
                Ok(v) => v,
                Err(_) => serde_json::Value::String(trimmed.chars().take(2000).collect()),
            }
        };
        out.push(Ok(ChatEvent::ToolCallEnd {
            id: call.call_id.clone(),
            args,
        }));
    }

    fn finish(&mut self, out: &mut Vec<Result<ChatEvent, ProviderError>>, reason: &str) {
        if self.finished {
            return;
        }
        for call in self.calls.values_mut() {
            Self::flush_call(call, out);
        }
        out.push(Ok(ChatEvent::Finish {
            reason: reason.to_string(),
        }));
        self.finished = true;
    }
}

impl SseHandler for ResponsesHandler {
    fn event(&mut self, data: &str) -> Vec<Result<ChatEvent, ProviderError>> {
        let mut out = Vec::new();
        let data = data.trim();
        if data.is_empty() || data == "[DONE]" {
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
        let kind = v.get("type").and_then(|t| t.as_str()).unwrap_or("");
        match kind {
            "response.created" => {
                out.push(Ok(ChatEvent::Start));
            }
            "response.output_text.delta" => {
                if let Some(delta) = v.get("delta").and_then(|d| d.as_str())
                    && !delta.is_empty()
                {
                    self.output_bytes += delta.len() as u64;
                    out.push(Ok(ChatEvent::TextDelta(delta.to_string())));
                }
            }
            "response.reasoning_summary_text.delta" | "response.reasoning_text.delta" => {
                if let Some(delta) = v.get("delta").and_then(|d| d.as_str())
                    && !delta.is_empty()
                {
                    self.output_bytes += delta.len() as u64;
                    out.push(Ok(ChatEvent::ReasoningDelta(delta.to_string())));
                }
            }
            "response.output_item.added" => {
                let item = &v["item"];
                if item.get("type").and_then(|t| t.as_str()) == Some("function_call") {
                    let item_id = item
                        .get("id")
                        .and_then(|s| s.as_str())
                        .unwrap_or("fc")
                        .to_string();
                    let call_id = item
                        .get("call_id")
                        .and_then(|s| s.as_str())
                        .filter(|s| !s.is_empty())
                        .unwrap_or(&item_id)
                        .to_string();
                    let name = item
                        .get("name")
                        .and_then(|s| s.as_str())
                        .unwrap_or("")
                        .to_string();
                    let initial_args = item
                        .get("arguments")
                        .and_then(|s| s.as_str())
                        .unwrap_or("")
                        .to_string();
                    if !name.is_empty() {
                        out.push(Ok(ChatEvent::ToolCallStart {
                            id: call_id.clone(),
                            name: name.clone(),
                        }));
                    }
                    self.calls.insert(
                        item_id,
                        PendingCall {
                            call_id,
                            name,
                            args: initial_args,
                            emitted_end: false,
                        },
                    );
                }
            }
            "response.function_call_arguments.delta" => {
                let item_id = v.get("item_id").and_then(|s| s.as_str()).unwrap_or("");
                if let Some(delta) = v.get("delta").and_then(|d| d.as_str())
                    && let Some(call) = self.calls.get_mut(item_id)
                {
                    call.args.push_str(delta);
                    out.push(Ok(ChatEvent::ToolCallArgsDelta {
                        id: call.call_id.clone(),
                        delta: delta.to_string(),
                    }));
                }
            }
            "response.function_call_arguments.done" => {
                let item_id = v.get("item_id").and_then(|s| s.as_str()).unwrap_or("");
                if let Some(call) = self.calls.get_mut(item_id) {
                    if let Some(full) = v.get("arguments").and_then(|a| a.as_str())
                        && !full.is_empty()
                    {
                        call.args = full.to_string();
                    }
                    Self::flush_call(call, &mut out);
                }
            }
            "response.output_item.done" => {
                let item = &v["item"];
                match item.get("type").and_then(|t| t.as_str()) {
                    Some("reasoning") => {
                        if let Some(normalized) = normalize_reasoning_item(item) {
                            if let Some(id) = normalized.get("id").and_then(|s| s.as_str()) {
                                self.seen_reasoning_ids.insert(id.to_string());
                            }
                            self.saw_reasoning_item_done = true;
                            out.push(Ok(ChatEvent::ReasoningItem(normalized)));
                        }
                    }
                    Some("function_call") => {
                        let item_id = item.get("id").and_then(|s| s.as_str()).unwrap_or("");
                        if let Some(call) = self.calls.get_mut(item_id) {
                            if let Some(full) = item.get("arguments").and_then(|a| a.as_str())
                                && !full.is_empty()
                            {
                                call.args = full.to_string();
                            }
                            Self::flush_call(call, &mut out);
                        } else if let Some(name) = item.get("name").and_then(|s| s.as_str()) {
                            let call_id = item
                                .get("call_id")
                                .and_then(|s| s.as_str())
                                .unwrap_or(item_id)
                                .to_string();
                            let args_str =
                                item.get("arguments").and_then(|s| s.as_str()).unwrap_or("");
                            out.push(Ok(ChatEvent::ToolCallStart {
                                id: call_id.clone(),
                                name: name.to_string(),
                            }));
                            let mut call = PendingCall {
                                call_id,
                                name: name.to_string(),
                                args: args_str.to_string(),
                                emitted_end: false,
                            };
                            Self::flush_call(&mut call, &mut out);
                        }
                    }
                    _ => {}
                }
            }
            "response.completed" | "response.incomplete" => {
                let resp = &v["response"];
                if !self.saw_reasoning_item_done
                    && let Some(output) = resp.get("output").and_then(|o| o.as_array())
                {
                    for item in output {
                        if let Some(normalized) = normalize_reasoning_item(item) {
                            let is_dup = normalized
                                .get("id")
                                .and_then(|s| s.as_str())
                                .is_some_and(|id| !self.seen_reasoning_ids.insert(id.to_string()));
                            if !is_dup {
                                out.push(Ok(ChatEvent::ReasoningItem(normalized)));
                            }
                        }
                    }
                }
                if let Some(usage) = resp.get("usage").filter(|u| u.is_object()) {
                    let input = usage
                        .get("input_tokens")
                        .and_then(|x| x.as_u64())
                        .unwrap_or(0);
                    let output = usage
                        .get("output_tokens")
                        .and_then(|x| x.as_u64())
                        .unwrap_or(0);
                    let cached = usage
                        .get("input_tokens_details")
                        .and_then(|d| d.get("cached_tokens"))
                        .and_then(|x| x.as_u64())
                        .unwrap_or(0);
                    if input > 0 || output > 0 {
                        self.emit_usage(&mut out, input, output, cached);
                    }
                }
                let reason = if kind == "response.incomplete" {
                    resp.get("incomplete_details")
                        .and_then(|d| d.get("reason"))
                        .and_then(|r| r.as_str())
                        .unwrap_or("length")
                } else {
                    "stop"
                };
                self.finish(&mut out, reason);
            }
            "response.failed" | "error" => {
                self.errored = true;
                let err = v
                    .get("response")
                    .and_then(|r| r.get("error"))
                    .or_else(|| v.get("error"))
                    .unwrap_or(&v);
                let code = err
                    .get("code")
                    .or_else(|| err.get("type"))
                    .and_then(|s| s.as_str())
                    .unwrap_or("api_error");
                let msg = err
                    .get("message")
                    .and_then(|s| s.as_str())
                    .unwrap_or("responses stream failed");
                let kind_out =
                    if code.contains("context_length") || is_context_overflow_message(msg) {
                        "context_overflow"
                    } else if code.contains("rate_limit") {
                        "rate_limit"
                    } else {
                        code
                    };
                let retryable = matches!(kind_out, "rate_limit" | "server_error");
                out.push(Ok(ChatEvent::Error(ProviderError {
                    kind: kind_out.into(),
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
            return out;
        }
        if !self.finished {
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

pub(crate) fn map_reasoning_effort(variant: &str) -> Option<&'static str> {
    let v = variant.trim();
    if v.eq_ignore_ascii_case("none") || v.eq_ignore_ascii_case("off") {
        Some("none")
    } else if v.eq_ignore_ascii_case("minimal") {
        Some("minimal")
    } else if v.eq_ignore_ascii_case("low") {
        Some("low")
    } else if v.eq_ignore_ascii_case("medium") || v.eq_ignore_ascii_case("med") {
        Some("medium")
    } else if v.eq_ignore_ascii_case("high") {
        Some("high")
    } else if v.eq_ignore_ascii_case("xhigh") || v.eq_ignore_ascii_case("max") {
        Some("xhigh")
    } else {
        None
    }
}

fn derive_prompt_cache_key(request: &ChatRequest) -> Option<String> {
    let raw = request
        .metadata
        .get("prompt_cache_key")
        .or_else(|| request.metadata.get("session_id"))
        .map(String::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())?;
    if raw.len() <= 64 {
        Some(raw.to_string())
    } else {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(raw.as_bytes());
        Some(digest.iter().map(|b| format!("{b:02x}")).collect())
    }
}

#[async_trait]
impl Provider for OpenAiResponses {
    fn id(&self) -> &str {
        "openai-responses"
    }

    async fn models(&self) -> Result<Vec<String>, ProviderError> {
        self.require_auth()?;
        let url = format!("{}/models", self.base_url);
        let cancel = CancellationToken::new();
        let resp = send_with_retry_for(&cancel, self.auth_provider.as_deref(), || {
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
        self.require_auth()?;
        let url = format!("{}/responses", self.base_url);
        let estimated_input = estimate_input_tokens(&request);
        let cache_key = derive_prompt_cache_key(&request);
        let reasoning_effort = request
            .model
            .variant
            .as_deref()
            .and_then(map_reasoning_effort);
        let reasoning_disabled = reasoning_effort == Some("none");
        let is_reasoning_model = is_responses_reasoning_model(&request.model.id);
        let has_replayed_reasoning = request
            .messages
            .iter()
            .any(|m| !m.reasoning_items.is_empty());
        let ChatRequest {
            model,
            system,
            messages,
            tools,
            temperature,
            max_tokens,
            output_schema,
            ..
        } = request;

        let mut instructions = system;
        let mut input_items: Vec<serde_json::Value> = Vec::with_capacity(messages.len());
        for m in messages {
            match m.role.as_str() {
                "system" => {
                    if !m.content.is_empty() {
                        instructions.push(m.content);
                    }
                }
                "tool" => {
                    let call_id = m.tool_call_id.unwrap_or_default();
                    input_items.push(serde_json::json!({
                        "type": "function_call_output",
                        "call_id": call_id,
                        "output": m.content,
                    }));
                }
                "assistant" => {
                    for item in m.reasoning_items {
                        if item.get("type").and_then(|t| t.as_str()) == Some("reasoning") {
                            input_items.push(item);
                        }
                    }
                    if !m.content.is_empty() {
                        input_items.push(serde_json::json!({
                            "type": "message",
                            "role": "assistant",
                            "content": [{"type": "output_text", "text": m.content}],
                        }));
                    }
                    for c in m.tool_calls {
                        input_items.push(serde_json::json!({
                            "type": "function_call",
                            "call_id": c.id,
                            "name": c.name,
                            "arguments": c.arguments,
                        }));
                    }
                }
                _ => {
                    let mut content: Vec<serde_json::Value> = Vec::new();
                    if !m.content.is_empty() || m.images.is_empty() {
                        content.push(serde_json::json!({
                            "type": "input_text",
                            "text": m.content,
                        }));
                    }
                    for img in m.images {
                        content.push(serde_json::json!({
                            "type": "input_image",
                            "image_url": format!("data:{};base64,{}", img.media_type, img.data_base64),
                        }));
                    }
                    input_items.push(serde_json::json!({
                        "type": "message",
                        "role": "user",
                        "content": content,
                    }));
                }
            }
        }
        let reasoning_active = reasoning_effort.is_some_and(|e| e != "none")
            || (!reasoning_disabled
                && (self.chatgpt_codex || is_reasoning_model || has_replayed_reasoning));

        let mut body = serde_json::Map::new();
        body.insert("model".into(), serde_json::json!(model.id));
        if self.chatgpt_codex || reasoning_active {
            body.insert("store".into(), serde_json::json!(false));
        }
        if self.chatgpt_codex || !instructions.is_empty() {
            body.insert(
                "instructions".into(),
                serde_json::json!(instructions.join("\n\n")),
            );
        }
        body.insert("input".into(), serde_json::json!(input_items));
        body.insert("stream".into(), serde_json::json!(true));
        if let Some(cache_key) = cache_key {
            body.insert("prompt_cache_key".into(), serde_json::json!(cache_key));
        }
        if !tools.is_empty() {
            let tool_defs: Vec<serde_json::Value> = tools
                .into_iter()
                .map(|t| {
                    serde_json::json!({
                        "type": "function",
                        "name": t.name,
                        "description": t.description,
                        "parameters": t.schema,
                    })
                })
                .collect();
            body.insert("tools".into(), serde_json::json!(tool_defs));
        }
        if let Some(effort) = reasoning_effort {
            body.insert(
                "reasoning".into(),
                serde_json::json!({"effort": effort, "summary": "auto"}),
            );
        }
        if reasoning_active {
            body.insert(
                "include".into(),
                serde_json::json!(["reasoning.encrypted_content"]),
            );
        }
        if let Some(schema) = output_schema {
            body.insert(
                "text".into(),
                serde_json::json!({
                    "format": {
                        "type": "json_schema",
                        "name": "output",
                        "strict": true,
                        "schema": schema,
                    }
                }),
            );
        }
        if !self.chatgpt_codex {
            if !is_reasoning_model && let Some(temperature) = temperature {
                body.insert("temperature".into(), serde_json::json!(temperature));
            }
            if let Some(max_tokens) = max_tokens {
                body.insert("max_output_tokens".into(), serde_json::json!(max_tokens));
            }
        }

        let handler = ResponsesHandler {
            model,
            estimated_input,
            calls: BTreeMap::new(),
            output_bytes: 0,
            usage_emitted: false,
            finished: false,
            errored: false,
            saw_reasoning_item_done: false,
            seen_reasoning_ids: BTreeSet::new(),
        };
        let resp = send_with_retry_for(&cancel, self.auth_provider.as_deref(), || {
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
