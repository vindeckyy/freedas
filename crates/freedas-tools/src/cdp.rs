//! Lightweight Chrome DevTools Protocol client over `tokio-tungstenite`.

use futures::{SinkExt, StreamExt};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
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
        if self.outgoing.send(text).is_err() {
            self.pending.lock().await.remove(&id);
            return Err("cdp connection closed".to_string());
        }
        rx.await
            .unwrap_or_else(|_| Err("cdp connection closed".to_string()))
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

#[derive(Clone)]
pub(crate) struct CdpPage {
    client: Arc<CdpClient>,
    target_id: String,
    session_id: String,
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
        client
            .call(Some(&session_id), "Page.enable", json!({}))
            .await
            .map_err(|e| format!("open page: {e}"))?;
        Ok(Self {
            client,
            target_id,
            session_id,
        })
    }

    async fn call(&self, method: &str, params: Value) -> Result<Value, String> {
        self.client
            .call(Some(&self.session_id), method, params)
            .await
    }

    pub async fn navigate(&self, url: &str) -> Result<(), String> {
        let mut events = self.client.events.subscribe();
        let res = self.call("Page.navigate", json!({"url": url})).await?;
        if let Some(err_text) = res["errorText"].as_str().filter(|s| !s.is_empty()) {
            return Err(err_text.to_string());
        }
        let frame_id = res["frameId"].as_str().map(str::to_string);
        let has_loader = res["loaderId"].as_str().is_some_and(|s| !s.is_empty());
        if !has_loader {
            return Ok(());
        }
        loop {
            match events.recv().await {
                Ok(ev) if ev.session_id.as_deref() == Some(self.session_id.as_str()) => {
                    if ev.method == "Page.loadEventFired" {
                        break;
                    }
                    if ev.method == "Page.frameStoppedLoading"
                        && frame_id
                            .as_deref()
                            .is_some_and(|fid| ev.params["frameId"].as_str() == Some(fid))
                    {
                        break;
                    }
                }
                Ok(_) => {}
                Err(broadcast::error::RecvError::Lagged(_)) => {
                    if matches!(
                        self.evaluate("document.readyState").await,
                        Ok(Value::String(ref s)) if s == "complete"
                    ) {
                        break;
                    }
                }
                Err(broadcast::error::RecvError::Closed) => {
                    return Err("cdp connection closed".to_string());
                }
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
            "Page.enable" | "Runtime.releaseObject" | "Input.dispatchMouseEvent"
            | "Input.insertText" | "Target.closeTarget" => Ok(json!({})),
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
}
