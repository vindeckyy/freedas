//! Lightweight Chrome DevTools Protocol client over `tokio-tungstenite`.

use freedas_core::FreedasError;
use futures::stream::FuturesUnordered;
use futures::{SinkExt, StreamExt};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex as StdMutex};
use tokio::sync::{Mutex, broadcast, mpsc, oneshot};
use tokio_tungstenite::tungstenite::Message;

const ELEMENT_LOCATE_FN: &str = "function(selector) {\
    const el = this.querySelector(selector);\
    if (!el) return { found: false };\
    el.scrollIntoView({ block: 'center', inline: 'center' });\
    if (typeof el.focus === 'function') el.focus();\
    const r = el.getBoundingClientRect();\
    return {\
        found: true,\
        x: r.left + r.width / 2,\
        y: r.top + r.height / 2,\
        width: r.width,\
        height: r.height\
    };\
}";

const ELEMENT_CLICK_FALLBACK_FN: &str = "function(selector) {\
    const el = this.querySelector(selector);\
    if (!el) return false;\
    if (typeof el.click === 'function') el.click();\
    return true;\
}";

const ELEMENT_FOCUS_IF_NEEDED_FN: &str = "function(selector) {\
    const el = this.querySelector(selector);\
    if (!el) return false;\
    if (this.activeElement !== el && typeof el.focus === 'function') el.focus();\
    return true;\
}";

#[derive(Debug, Clone)]
struct CdpEvent {
    session_id: Option<String>,
    method: String,
    params: Value,
}

type PendingMap = Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Value, String>>>>>;
type BlockedNav = Arc<StdMutex<Option<(Option<String>, FreedasError)>>>;
type PendingCheckFut = std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>;

struct CdpClient {
    next_id: AtomicU64,
    outgoing: mpsc::UnboundedSender<String>,
    pending: PendingMap,
    events: broadcast::Sender<CdpEvent>,
    driver: tokio::task::JoinHandle<()>,
}

impl Drop for CdpClient {
    fn drop(&mut self) {
        self.driver.abort();
    }
}

impl CdpClient {
    async fn connect(ws_url: &str) -> Result<Arc<Self>, String> {
        let (ws, _) = tokio_tungstenite::connect_async(ws_url)
            .await
            .map_err(|e| format!("browser connect: {e}"))?;
        let (outgoing, mut outgoing_rx) = mpsc::unbounded_channel::<String>();
        let pending: PendingMap = Arc::default();
        let (events, _) = broadcast::channel::<CdpEvent>(256);

        let pending_task = pending.clone();
        let events_task = events.clone();
        let driver = tokio::spawn(async move {
            let mut ws = ws;
            loop {
                tokio::select! {
                    cmd = outgoing_rx.recv() => {
                        match cmd {
                            Some(text) => {
                                if ws.send(Message::Text(text.into())).await.is_err() {
                                    break;
                                }
                            }
                            None => break,
                        }
                    }
                    incoming = ws.next() => {
                        match incoming {
                            Some(Ok(Message::Text(text))) => {
                                handle_incoming_text(&text, &pending_task, &events_task).await;
                            }
                            Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                            Some(Ok(_)) => {}
                        }
                    }
                }
            }
            let mut map = pending_task.lock().await;
            for (_, tx) in map.drain() {
                let _ = tx.send(Err("cdp connection closed".to_string()));
            }
        });

        Ok(Arc::new(Self {
            next_id: AtomicU64::new(1),
            outgoing,
            pending,
            events,
            driver,
        }))
    }

    async fn call(
        &self,
        session_id: Option<&str>,
        method: &str,
        params: Value,
    ) -> Result<Value, String> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let mut payload = json!({
            "id": id,
            "method": method,
            "params": params,
        });
        if let Some(sid) = session_id {
            payload["sessionId"] = Value::String(sid.to_string());
        }
        let text = serde_json::to_string(&payload).map_err(|e| format!("cdp encode: {e}"))?;
        let (tx, rx) = oneshot::channel();
        self.pending.lock().await.insert(id, tx);
        let mut guard = PendingCallGuard {
            pending: self.pending.clone(),
            id,
            active: true,
        };
        if self.outgoing.send(text).is_err() {
            guard.active = false;
            self.pending.lock().await.remove(&id);
            return Err("cdp connection closed".to_string());
        }
        let res = rx
            .await
            .unwrap_or_else(|_| Err("cdp connection closed".to_string()));
        guard.active = false;
        res
    }
}

struct PendingCallGuard {
    pending: PendingMap,
    id: u64,
    active: bool,
}

impl Drop for PendingCallGuard {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        if let Ok(mut map) = self.pending.try_lock() {
            map.remove(&self.id);
        } else if let Ok(handle) = tokio::runtime::Handle::try_current() {
            let pending = self.pending.clone();
            let id = self.id;
            handle.spawn(async move {
                pending.lock().await.remove(&id);
            });
        }
    }
}

/// Best-effort async CDP cleanup dispatched on drop if not explicitly disarmed.
struct CdpCleanupCall {
    client: Arc<CdpClient>,
    session_id: Option<String>,
    method: &'static str,
    params: Option<Value>,
}

impl CdpCleanupCall {
    fn new(
        client: Arc<CdpClient>,
        session_id: Option<String>,
        method: &'static str,
        params: Value,
    ) -> Self {
        Self {
            client,
            session_id,
            method,
            params: Some(params),
        }
    }

    fn disarm(&mut self) -> Option<Value> {
        self.params.take()
    }
}

impl Drop for CdpCleanupCall {
    fn drop(&mut self) {
        let Some(params) = self.params.take() else {
            return;
        };
        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            let client = self.client.clone();
            let session_id = self.session_id.take();
            let method = self.method;
            handle.spawn(async move {
                let _ = client.call(session_id.as_deref(), method, params).await;
            });
        }
    }
}

async fn handle_incoming_text(
    text: &str,
    pending: &PendingMap,
    events: &broadcast::Sender<CdpEvent>,
) {
    let Ok(msg) = serde_json::from_str::<Value>(text) else {
        return;
    };
    if let Some(id) = msg.get("id").and_then(Value::as_u64) {
        if let Some(tx) = pending.lock().await.remove(&id) {
            if let Some(err) = msg.get("error") {
                let msg_str = err
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("cdp error");
                let formatted = match err.get("code").and_then(Value::as_i64) {
                    Some(code) => format!("{msg_str} ({code})"),
                    None => msg_str.to_string(),
                };
                let _ = tx.send(Err(formatted));
            } else {
                let _ = tx.send(Ok(msg.get("result").cloned().unwrap_or(Value::Null)));
            }
        }
    } else if let Some(method) = msg.get("method").and_then(Value::as_str) {
        let _ = events.send(CdpEvent {
            session_id: msg
                .get("sessionId")
                .and_then(Value::as_str)
                .map(str::to_string),
            method: method.to_string(),
            params: msg.get("params").cloned().unwrap_or(Value::Null),
        });
    }
}

fn format_exception(details: &Value) -> String {
    if let Some(desc) = details["exception"]["description"].as_str() {
        return desc.to_string();
    }
    if let Some(val) = details["exception"]["value"].as_str() {
        return val.to_string();
    }
    if let Some(text) = details["text"].as_str() {
        return text.to_string();
    }
    details.to_string()
}

struct ElementRect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

async fn check_fetch_request_ssrf(url: &str, is_doc: bool) -> crate::Result<()> {
    if url == "about:blank" {
        return Ok(());
    }
    let parsed = reqwest::Url::parse(url).map_err(|_| FreedasError::PermissionDenied {
        action: "browser".into(),
        resource: url.to_string(),
    })?;
    match parsed.scheme() {
        "http" | "https" => crate::check_ssrf_for("browser", url).await,
        "data" | "blob" if !is_doc => Ok(()),
        _ => Err(FreedasError::PermissionDenied {
            action: "browser".into(),
            resource: url.to_string(),
        }),
    }
}

fn clone_ssrf_error(err: &FreedasError) -> FreedasError {
    match err {
        FreedasError::PermissionDenied { action, resource } => FreedasError::PermissionDenied {
            action: action.clone(),
            resource: resource.clone(),
        },
        other => FreedasError::Tool(other.to_string()),
    }
}

struct AbortOnDrop(tokio::task::JoinHandle<()>);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

#[derive(Clone)]
pub(crate) struct CdpPage {
    client: Arc<CdpClient>,
    target_id: String,
    session_id: String,
    _dialog_guard: Arc<AbortOnDrop>,
}

impl CdpPage {
    pub async fn connect_new(ws_url: &str) -> Result<Self, String> {
        let client = CdpClient::connect(ws_url).await?;
        let created = client
            .call(None, "Target.createTarget", json!({"url": "about:blank"}))
            .await
            .map_err(|e| format!("open page: {e}"))?;
        let target_id = created["targetId"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "open page: missing targetId".to_string())?
            .to_string();
        let mut target_guard = CdpCleanupCall::new(
            client.clone(),
            None,
            "Target.closeTarget",
            json!({"targetId": &target_id}),
        );
        let attached = client
            .call(
                None,
                "Target.attachToTarget",
                json!({"targetId": &target_id, "flatten": true}),
            )
            .await
            .map_err(|e| format!("open page: {e}"))?;
        let session_id = attached["sessionId"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "open page: missing sessionId".to_string())?
            .to_string();
        let mut dlg_events = client.events.subscribe();
        client
            .call(Some(&session_id), "Page.enable", json!({}))
            .await
            .map_err(|e| format!("open page: {e}"))?;
        target_guard.disarm();
        let client_dlg = client.clone();
        let sid_dlg = session_id.clone();
        let dialog_task = tokio::spawn(async move {
            loop {
                match dlg_events.recv().await {
                    Ok(ev)
                        if ev.session_id.as_deref() == Some(sid_dlg.as_str())
                            && ev.method == "Page.javascriptDialogOpening" =>
                    {
                        let _ = client_dlg
                            .call(
                                Some(&sid_dlg),
                                "Page.handleJavaScriptDialog",
                                json!({"accept": false}),
                            )
                            .await;
                    }
                    Ok(_) => {}
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        });
        Ok(Self {
            client,
            target_id,
            session_id,
            _dialog_guard: Arc::new(AbortOnDrop(dialog_task)),
        })
    }

    async fn call(&self, method: &str, params: Value) -> Result<Value, String> {
        self.client
            .call(Some(&self.session_id), method, params)
            .await
    }

    pub async fn navigate(&self, url: &str) -> crate::Result<()> {
        let mut events = self.client.events.subscribe();
        self.call(
            "Fetch.enable",
            json!({
                "patterns": [{ "urlPattern": "*", "requestStage": "Request" }]
            }),
        )
        .await
        .map_err(FreedasError::Tool)?;
        let mut fetch_guard = CdpCleanupCall::new(
            self.client.clone(),
            Some(self.session_id.clone()),
            "Fetch.disable",
            json!({}),
        );
        let res = self.navigate_inner(url, &mut events).await;
        fetch_guard.disarm();
        let _ = self.call("Fetch.disable", json!({})).await;
        res
    }

    async fn navigate_inner(
        &self,
        url: &str,
        events: &mut broadcast::Receiver<CdpEvent>,
    ) -> crate::Result<()> {
        let nav_fut = self.call("Page.navigate", json!({"url": url}));
        tokio::pin!(nav_fut);

        let mut nav_done = false;
        let mut main_frame_id: Option<String> = None;
        let mut load_seen = false;
        let mut stopped_frames: HashSet<String> = HashSet::new();
        let blocked_nav: BlockedNav = Arc::default();
        let mut pending_checks: FuturesUnordered<PendingCheckFut> = FuturesUnordered::new();

        let take_blocked_main = |main_fid: Option<&str>| -> Option<FreedasError> {
            let guard = blocked_nav.lock().unwrap();
            let (bfid, err) = guard.as_ref()?;
            if bfid.is_none() || main_fid.is_none() || bfid.as_deref() == main_fid {
                Some(clone_ssrf_error(err))
            } else {
                None
            }
        };

        loop {
            tokio::select! {
                nav_res = &mut nav_fut, if !nav_done => {
                    nav_done = true;
                    match nav_res {
                        Err(e) => {
                            if let Some(err) = take_blocked_main(main_frame_id.as_deref()) {
                                return Err(err);
                            }
                            return Err(FreedasError::Tool(e));
                        }
                        Ok(res) => {
                            main_frame_id = res["frameId"].as_str().map(str::to_string);
                            if let Some(err_text) = res["errorText"].as_str().filter(|s| !s.is_empty()) {
                                if let Some(err) = take_blocked_main(main_frame_id.as_deref()) {
                                    return Err(err);
                                }
                                return Err(FreedasError::Tool(err_text.to_string()));
                            }
                            let has_loader = res["loaderId"].as_str().is_some_and(|s| !s.is_empty());
                            if !has_loader
                                || load_seen
                                || main_frame_id.as_ref().is_some_and(|fid| stopped_frames.contains(fid))
                            {
                                if let Some(err) = take_blocked_main(main_frame_id.as_deref()) {
                                    return Err(err);
                                }
                                break;
                            }
                        }
                    }
                }
                ev_res = events.recv() => {
                    match ev_res {
                        Ok(ev) if ev.session_id.as_deref() == Some(self.session_id.as_str()) => {
                            if ev.method == "Fetch.requestPaused" {
                                if let Some(request_id) = ev.params["requestId"].as_str().map(str::to_string) {
                                    let req_url = ev.params["request"]["url"]
                                        .as_str()
                                        .unwrap_or_default()
                                        .to_string();
                                    let resource_type = ev.params["resourceType"]
                                        .as_str()
                                        .unwrap_or_default()
                                        .to_string();
                                    let req_frame_id = ev.params["frameId"].as_str().map(str::to_string);
                                    let client = self.client.clone();
                                    let sid = self.session_id.clone();
                                    let blocked = blocked_nav.clone();
                                    pending_checks.push(Box::pin(async move {
                                        let is_doc = resource_type.is_empty() || resource_type == "Document";
                                        match check_fetch_request_ssrf(&req_url, is_doc).await {
                                            Ok(()) => {
                                                let _ = client
                                                    .call(
                                                        Some(&sid),
                                                        "Fetch.continueRequest",
                                                        json!({"requestId": request_id}),
                                                    )
                                                    .await;
                                            }
                                            Err(err) => {
                                                if is_doc {
                                                    let mut guard = blocked.lock().unwrap();
                                                    if guard.is_none() {
                                                        *guard = Some((req_frame_id, err));
                                                    }
                                                }
                                                let _ = client
                                                    .call(
                                                        Some(&sid),
                                                        "Fetch.failRequest",
                                                        json!({
                                                            "requestId": request_id,
                                                            "errorReason": "AccessDenied",
                                                        }),
                                                    )
                                                    .await;
                                            }
                                        }
                                    }));
                                }
                            } else if ev.method == "Page.loadEventFired" {
                                load_seen = true;
                                if nav_done {
                                    if let Some(err) = take_blocked_main(main_frame_id.as_deref()) {
                                        return Err(err);
                                    }
                                    break;
                                }
                            } else if ev.method == "Page.frameStoppedLoading"
                                && let Some(fid) = ev.params["frameId"].as_str().map(str::to_string)
                            {
                                if nav_done && main_frame_id.as_deref() == Some(fid.as_str()) {
                                    if let Some(err) = take_blocked_main(main_frame_id.as_deref()) {
                                        return Err(err);
                                    }
                                    break;
                                }
                                stopped_frames.insert(fid);
                            }
                        }
                        Ok(_) => {}
                        Err(broadcast::error::RecvError::Lagged(_)) => {
                            if let Some(err) = take_blocked_main(main_frame_id.as_deref()) {
                                return Err(err);
                            }
                            if nav_done
                                && matches!(
                                    self.evaluate("document.readyState").await,
                                    Ok(Value::String(ref s)) if s == "complete"
                                )
                            {
                                break;
                            }
                        }
                        Err(broadcast::error::RecvError::Closed) => {
                            if let Some(err) = take_blocked_main(main_frame_id.as_deref()) {
                                return Err(err);
                            }
                            return Err(FreedasError::Tool("cdp connection closed".to_string()));
                        }
                    }
                }
                Some(()) = pending_checks.next(), if !pending_checks.is_empty() => {}
            }
        }
        Ok(())
    }

    pub async fn evaluate(&self, expression: &str) -> Result<Value, String> {
        let res = self
            .call(
                "Runtime.evaluate",
                json!({
                    "expression": expression,
                    "returnByValue": true,
                    "awaitPromise": true,
                }),
            )
            .await?;
        if let Some(details) = res.get("exceptionDetails") {
            return Err(format_exception(details));
        }
        Ok(res
            .get("result")
            .and_then(|r| r.get("value"))
            .cloned()
            .unwrap_or(Value::Null))
    }

    pub async fn title_and_url(&self) -> (String, Option<String>) {
        match self
            .evaluate("({ title: document.title || '', url: location.href || '' })")
            .await
        {
            Ok(v) => {
                let title = v["title"].as_str().unwrap_or_default().to_string();
                let url = v["url"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .map(str::to_string);
                (title, url)
            }
            Err(_) => (String::new(), None),
        }
    }

    pub async fn url(&self) -> Option<String> {
        match self.evaluate("location.href || ''").await {
            Ok(Value::String(s)) if !s.is_empty() => Some(s),
            _ => None,
        }
    }

    async fn call_function_on_document(
        &self,
        function_declaration: &str,
        args: Vec<Value>,
    ) -> Result<Value, String> {
        let doc = self
            .call(
                "Runtime.evaluate",
                json!({
                    "expression": "document",
                    "returnByValue": false,
                }),
            )
            .await?;
        if let Some(details) = doc.get("exceptionDetails") {
            return Err(format_exception(details));
        }
        let object_id = doc["result"]["objectId"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "missing document objectId".to_string())?
            .to_string();
        let mut release_guard = CdpCleanupCall::new(
            self.client.clone(),
            Some(self.session_id.clone()),
            "Runtime.releaseObject",
            json!({"objectId": &object_id}),
        );
        let call_args: Vec<Value> = args.into_iter().map(|v| json!({"value": v})).collect();
        let res = self
            .call(
                "Runtime.callFunctionOn",
                json!({
                    "objectId": &object_id,
                    "functionDeclaration": function_declaration,
                    "arguments": call_args,
                    "returnByValue": true,
                    "awaitPromise": true,
                }),
            )
            .await;
        release_guard.disarm();
        let _ = self
            .call("Runtime.releaseObject", json!({"objectId": &object_id}))
            .await;
        let res = res?;
        if let Some(details) = res.get("exceptionDetails") {
            return Err(format_exception(details));
        }
        Ok(res
            .get("result")
            .and_then(|r| r.get("value"))
            .cloned()
            .unwrap_or(Value::Null))
    }

    async fn locate_element(&self, selector: &str) -> Result<ElementRect, String> {
        let val = self
            .call_function_on_document(ELEMENT_LOCATE_FN, vec![Value::String(selector.to_string())])
            .await?;
        if !val["found"].as_bool().unwrap_or(false) {
            return Err("not found".to_string());
        }
        Ok(ElementRect {
            x: val["x"].as_f64().unwrap_or(0.0),
            y: val["y"].as_f64().unwrap_or(0.0),
            width: val["width"].as_f64().unwrap_or(0.0),
            height: val["height"].as_f64().unwrap_or(0.0),
        })
    }

    async fn dispatch_mouse_click(&self, x: f64, y: f64) -> Result<(), String> {
        self.call(
            "Input.dispatchMouseEvent",
            json!({"type": "mouseMoved", "x": x, "y": y}),
        )
        .await?;
        self.call(
            "Input.dispatchMouseEvent",
            json!({"type": "mousePressed", "x": x, "y": y, "button": "left", "clickCount": 1}),
        )
        .await?;
        self.call(
            "Input.dispatchMouseEvent",
            json!({"type": "mouseReleased", "x": x, "y": y, "button": "left", "clickCount": 1}),
        )
        .await?;
        Ok(())
    }

    pub async fn click_selector(&self, selector: &str) -> Result<(), String> {
        let rect = self.locate_element(selector).await?;
        if rect.width > 0.0 && rect.height > 0.0 {
            self.dispatch_mouse_click(rect.x, rect.y).await
        } else {
            let ok = self
                .call_function_on_document(
                    ELEMENT_CLICK_FALLBACK_FN,
                    vec![Value::String(selector.to_string())],
                )
                .await?;
            if ok.as_bool().unwrap_or(false) {
                Ok(())
            } else {
                Err("not found".to_string())
            }
        }
    }

    pub async fn type_selector(&self, selector: &str, text: &str) -> Result<(), String> {
        let rect = self.locate_element(selector).await?;
        if rect.width > 0.0 && rect.height > 0.0 {
            self.dispatch_mouse_click(rect.x, rect.y).await?;
            let _ = self
                .call_function_on_document(
                    ELEMENT_FOCUS_IF_NEEDED_FN,
                    vec![Value::String(selector.to_string())],
                )
                .await;
        }
        if !text.is_empty() {
            self.call("Input.insertText", json!({"text": text})).await?;
        }
        Ok(())
    }

    pub async fn close(&self) -> Result<(), String> {
        self.client
            .call(
                None,
                "Target.closeTarget",
                json!({"targetId": &self.target_id}),
            )
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::sync::Mutex as StdMutex;
    use tokio::net::TcpListener;

    pub(crate) async fn start_mock_cdp<F>(handler: F) -> (String, Arc<StdMutex<Vec<Value>>>)
    where
        F: Fn(&str, &Value, &mut Vec<Value>) -> Result<Value, (i64, &'static str)>
            + Send
            + Sync
            + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let log: Arc<StdMutex<Vec<Value>>> = Arc::default();
        let log_clone = log.clone();
        let handler = Arc::new(handler);
        tokio::spawn(async move {
            let Ok((stream, _)) = listener.accept().await else {
                return;
            };
            let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
            while let Some(Ok(msg)) = ws.next().await {
                let Message::Text(text) = msg else {
                    continue;
                };
                let req: Value = serde_json::from_str(&text).unwrap();
                log_clone.lock().unwrap().push(req.clone());
                let id = req["id"].as_u64().unwrap();
                let method = req["method"].as_str().unwrap_or("");
                let session_id = req.get("sessionId").cloned();
                let mut extra_events = Vec::new();
                let mut resp = match handler(method, &req, &mut extra_events) {
                    Ok(result) => json!({"id": id, "result": result}),
                    Err((code, message)) => {
                        json!({"id": id, "error": {"code": code, "message": message}})
                    }
                };
                if let Some(sid) = session_id {
                    resp["sessionId"] = sid;
                }
                if ws
                    .send(Message::Text(resp.to_string().into()))
                    .await
                    .is_err()
                {
                    break;
                }
                for ev in extra_events {
                    if ws.send(Message::Text(ev.to_string().into())).await.is_err() {
                        break;
                    }
                }
            }
        });
        (format!("ws://{addr}/devtools/browser/test"), log)
    }

    #[tokio::test]
    async fn cdp_page_navigate_call_function_on_and_close_work_without_js_injection() {
        let (ws_url, log) = start_mock_cdp(|method, req, events| match method {
            "Target.createTarget" => Ok(json!({"targetId": "tgt_1"})),
            "Target.attachToTarget" => Ok(json!({"sessionId": "ses_1"})),
            "Page.enable" | "Fetch.enable" | "Fetch.disable" | "Runtime.releaseObject"
            | "Input.dispatchMouseEvent" | "Input.insertText" | "Target.closeTarget" => {
                Ok(json!({}))
            }
            "Page.navigate" => {
                events.push(json!({
                    "method": "Page.loadEventFired",
                    "sessionId": "ses_1",
                    "params": {"timestamp": 1.0}
                }));
                Ok(json!({"frameId": "frm_1", "loaderId": "ldr_1"}))
            }
            "Runtime.evaluate" => {
                let expr = req["params"]["expression"].as_str().unwrap_or("");
                if expr == "document" {
                    Ok(json!({"result": {"type": "object", "objectId": "obj_doc"}}))
                } else if expr.contains("document.title") {
                    Ok(json!({"result": {"type": "object", "value": {"title": "Mock Page", "url": "http://127.0.0.1:8080/final"}}}))
                } else {
                    Ok(json!({"result": {"type": "number", "value": 42}}))
                }
            }
            "Runtime.callFunctionOn" => {
                let fn_decl = req["params"]["functionDeclaration"].as_str().unwrap_or("");
                let arg0 = req["params"]["arguments"][0]["value"]
                    .as_str()
                    .unwrap_or("");
                assert!(
                    !fn_decl.contains(arg0),
                    "selector must be passed as JSON argument, never interpolated into JS: {fn_decl}"
                );
                if fn_decl.contains("getBoundingClientRect") {
                    Ok(json!({
                        "result": {
                            "type": "object",
                            "value": {"found": true, "x": 15.0, "y": 25.0, "width": 20.0, "height": 10.0}
                        }
                    }))
                } else {
                    Ok(json!({"result": {"type": "boolean", "value": true}}))
                }
            }
            other => Err((-32601, if other.is_empty() { "empty" } else { "unknown method" })),
        })
        .await;

        let page = CdpPage::connect_new(&ws_url).await.unwrap();
        page.navigate("https://example.com").await.unwrap();
        let (title, url) = page.title_and_url().await;
        assert_eq!(title, "Mock Page");
        assert_eq!(url.as_deref(), Some("http://127.0.0.1:8080/final"));

        let evil_selector = "input[name='q']); alert(1); //";
        page.click_selector(evil_selector).await.unwrap();
        page.type_selector(evil_selector, "hello world")
            .await
            .unwrap();
        assert_eq!(page.evaluate("21 + 21").await.unwrap(), json!(42));
        page.close().await.unwrap();

        let recorded = log.lock().unwrap();
        let methods: Vec<&str> = recorded
            .iter()
            .filter_map(|v| v["method"].as_str())
            .collect();
        assert!(methods.contains(&"Target.createTarget"));
        assert!(methods.contains(&"Target.attachToTarget"));
        assert!(methods.contains(&"Page.navigate"));
        assert!(methods.contains(&"Runtime.callFunctionOn"));
        assert!(methods.contains(&"Input.dispatchMouseEvent"));
        assert!(methods.contains(&"Input.insertText"));
        assert!(methods.contains(&"Target.closeTarget"));
    }

    #[tokio::test]
    async fn cdp_evaluate_surfaces_exception_details() {
        let (ws_url, _) = start_mock_cdp(|method, _req, _events| match method {
            "Target.createTarget" => Ok(json!({"targetId": "tgt_1"})),
            "Target.attachToTarget" => Ok(json!({"sessionId": "ses_1"})),
            "Page.enable" => Ok(json!({})),
            "Runtime.evaluate" => Ok(json!({
                "result": {"type": "object", "subtype": "error"},
                "exceptionDetails": {
                    "text": "Uncaught",
                    "exception": {"description": "ReferenceError: nope is not defined"}
                }
            })),
            _ => Ok(json!({})),
        })
        .await;

        let page = CdpPage::connect_new(&ws_url).await.unwrap();
        let err = page.evaluate("nope").await.unwrap_err();
        assert!(err.contains("ReferenceError: nope is not defined"), "{err}");
    }

    #[tokio::test]
    async fn cdp_fetch_blocks_redirect_ssrf_pre_connect_and_allows_public() {
        let (ws_url, log) = start_mock_cdp(|method, req, events| match method {
            "Target.createTarget" => Ok(json!({"targetId": "tgt_fetch"})),
            "Target.attachToTarget" => Ok(json!({"sessionId": "ses_fetch"})),
            "Page.enable" | "Fetch.enable" | "Fetch.disable" | "Target.closeTarget" => {
                Ok(json!({}))
            }
            "Page.navigate" => {
                events.push(json!({
                    "method": "Fetch.requestPaused",
                    "sessionId": "ses_fetch",
                    "params": {
                        "requestId": "req_1",
                        "frameId": "frm_1",
                        "resourceType": "Document",
                        "request": {"url": "https://8.8.8.8/start"}
                    }
                }));
                Ok(json!({"frameId": "frm_1", "loaderId": "ldr_1"}))
            }
            "Fetch.continueRequest" => {
                assert_eq!(req["params"]["requestId"].as_str(), Some("req_1"));
                events.push(json!({
                    "method": "Fetch.requestPaused",
                    "sessionId": "ses_fetch",
                    "params": {
                        "requestId": "req_2",
                        "frameId": "frm_1",
                        "redirectedRequestId": "req_1",
                        "resourceType": "Document",
                        "request": {"url": "http://127.0.0.1:9000/admin"}
                    }
                }));
                Ok(json!({}))
            }
            "Fetch.failRequest" => {
                assert_eq!(req["params"]["requestId"].as_str(), Some("req_2"));
                assert_eq!(req["params"]["errorReason"].as_str(), Some("AccessDenied"));
                events.push(json!({
                    "method": "Page.frameStoppedLoading",
                    "sessionId": "ses_fetch",
                    "params": {"frameId": "frm_1"}
                }));
                Ok(json!({}))
            }
            _ => Ok(json!({})),
        })
        .await;

        let page = CdpPage::connect_new(&ws_url).await.unwrap();
        let err = page.navigate("https://8.8.8.8/start").await.unwrap_err();
        assert!(
            matches!(
                err,
                FreedasError::PermissionDenied { ref action, ref resource }
                    if action == "browser" && resource.contains("127.0.0.1:9000")
            ),
            "expected pre-connect PermissionDenied(browser), got {err:?}"
        );
        let recorded = log.lock().unwrap();
        let methods: Vec<&str> = recorded
            .iter()
            .filter_map(|v| v["method"].as_str())
            .collect();
        assert!(methods.contains(&"Fetch.enable"), "{methods:?}");
        assert!(methods.contains(&"Fetch.continueRequest"), "{methods:?}");
        assert!(methods.contains(&"Fetch.failRequest"), "{methods:?}");
        assert!(methods.contains(&"Fetch.disable"), "{methods:?}");
    }

    #[tokio::test]
    async fn cdp_auto_dismisses_javascript_dialog_so_navigate_does_not_stall() {
        let (ws_url, log) = start_mock_cdp(|method, req, events| match method {
            "Target.createTarget" => Ok(json!({"targetId": "tgt_dlg"})),
            "Target.attachToTarget" => Ok(json!({"sessionId": "ses_dlg"})),
            "Page.enable" | "Fetch.enable" | "Fetch.disable" => Ok(json!({})),
            "Page.navigate" => {
                events.push(json!({
                    "method": "Page.javascriptDialogOpening",
                    "sessionId": "ses_dlg",
                    "params": {"message": "blocked?", "type": "alert"}
                }));
                Ok(json!({"frameId": "frm_dlg", "loaderId": "ldr_dlg"}))
            }
            "Page.handleJavaScriptDialog" => {
                assert_eq!(req["params"]["accept"].as_bool(), Some(false));
                events.push(json!({
                    "method": "Page.loadEventFired",
                    "sessionId": "ses_dlg",
                    "params": {"timestamp": 2.0}
                }));
                Ok(json!({}))
            }
            _ => Ok(json!({})),
        })
        .await;

        let page = CdpPage::connect_new(&ws_url).await.unwrap();
        tokio::time::timeout(
            std::time::Duration::from_secs(2),
            page.navigate("https://8.8.8.8/alert"),
        )
        .await
        .expect("dialog dismissal must prevent navigate stall")
        .unwrap();

        let recorded = log.lock().unwrap();
        assert!(
            recorded.iter().any(|v| {
                v["method"].as_str() == Some("Page.handleJavaScriptDialog")
                    && v["params"]["accept"].as_bool() == Some(false)
            }),
            "expected Page.handleJavaScriptDialog accept=false in {recorded:?}"
        );
    }

    #[tokio::test]
    async fn cdp_connect_error_closes_target_and_cancelled_call_clears_pending() {
        let (ws_url, log) = start_mock_cdp(|method, _req, _events| match method {
            "Target.createTarget" => Ok(json!({"targetId": "tgt_orphan"})),
            "Target.attachToTarget" => Err((-32000, "attach failed")),
            "Target.closeTarget" => Ok(json!({})),
            _ => Ok(json!({})),
        })
        .await;

        let err = match CdpPage::connect_new(&ws_url).await {
            Ok(_) => panic!("connect_new must fail when attachToTarget fails"),
            Err(e) => e,
        };
        assert!(err.contains("attach failed"), "{err}");
        for _ in 0..40 {
            if log
                .lock()
                .unwrap()
                .iter()
                .any(|v| v["method"].as_str() == Some("Target.closeTarget"))
            {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert!(
            log.lock().unwrap().iter().any(|v| {
                v["method"].as_str() == Some("Target.closeTarget")
                    && v["params"]["targetId"].as_str() == Some("tgt_orphan")
            }),
            "expected Target.closeTarget cleanup in {:?}",
            log.lock().unwrap()
        );

        let (hang_url, _hang_log) = start_mock_cdp(|method, _req, _events| match method {
            "Test.hang" => {
                std::thread::sleep(std::time::Duration::from_millis(200));
                Ok(json!({}))
            }
            _ => Ok(json!({})),
        })
        .await;
        let client = CdpClient::connect(&hang_url).await.unwrap();
        let timed = tokio::time::timeout(
            std::time::Duration::from_millis(15),
            client.call(None, "Test.hang", json!({})),
        )
        .await;
        assert!(timed.is_err());
        assert!(
            client.pending.lock().await.is_empty(),
            "cancelled CdpClient::call must clear pending entry"
        );
    }
}
