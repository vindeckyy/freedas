//! Server client for `freedas attach`: list sessions and prompt over HTTP.

use reqwest::{Client, RequestBuilder};
use serde_json::Value;
use std::sync::LazyLock;
use std::time::Duration;

const MAX_RESPONSE_BYTES: usize = 4 * 1024 * 1024;
const MAX_SSE_BUFFER_BYTES: usize = 4 * 1024 * 1024;
// Server `sse_events` sends `KeepAlive::default()` every 15s, so 45s gives
// 3x headroom before treating a silent connection as stalled/half-open.
const SSE_CHUNK_IDLE_TIMEOUT: Duration = Duration::from_secs(45);

fn request_client() -> &'static Client {
    static CLIENT: LazyLock<Client> = LazyLock::new(|| {
        Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap_or_else(|_| Client::new())
    });
    &CLIENT
}

fn stream_client() -> &'static Client {
    static CLIENT: LazyLock<Client> = LazyLock::new(|| {
        Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .read_timeout(SSE_CHUNK_IDLE_TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap_or_else(|_| Client::new())
    });
    &CLIENT
}

fn validate_endpoint(url: &str) -> Result<reqwest::Url, String> {
    let trimmed = url.trim();
    if !freedas_provider::strict_endpoint_url_ok(trimmed) {
        return Err(format!(
            "refusing unsafe server URL (must be https:// or loopback http:// without credentials): {trimmed}"
        ));
    }
    reqwest::Url::parse(trimmed).map_err(|e| e.to_string())
}

async fn read_body_capped(mut resp: reqwest::Response) -> Result<Vec<u8>, String> {
    if resp
        .content_length()
        .is_some_and(|len| len > MAX_RESPONSE_BYTES as u64)
    {
        return Err(format!("response exceeds {MAX_RESPONSE_BYTES} bytes"));
    }
    let mut out = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|e| e.to_string())? {
        if out.len().saturating_add(chunk.len()) > MAX_RESPONSE_BYTES {
            return Err(format!("response exceeds {MAX_RESPONSE_BYTES} bytes"));
        }
        out.extend_from_slice(&chunk);
    }
    Ok(out)
}

/// Attach the configured server credential to a request. The server enforces
/// auth only when `FREEDAS_SERVER_TOKEN`/`FREEDAS_SERVER_PASSWORD` is set.
fn authorized(builder: RequestBuilder) -> RequestBuilder {
    if let Some(token) = std::env::var("FREEDAS_SERVER_TOKEN")
        .ok()
        .filter(|token| !token.is_empty())
    {
        return builder.bearer_auth(token);
    }
    if let Some(password) = std::env::var("FREEDAS_SERVER_PASSWORD")
        .ok()
        .filter(|password| !password.is_empty())
    {
        let user = std::env::var("FREEDAS_SERVER_USERNAME").unwrap_or_else(|_| "freedas".into());
        return builder.basic_auth(user, Some(password));
    }
    builder
}

/// How many times an idempotent request is tried before giving up.
const MAX_ATTEMPTS: u32 = 3;

/// Statuses that mean "try again": a rate limit or a proxy/backend hiccup.
fn transient_status(status: u16) -> bool {
    matches!(status, 408 | 425 | 429 | 502 | 503 | 504)
}

fn backoff(attempt: u32) -> std::time::Duration {
    std::time::Duration::from_millis(100 * u64::from(attempt))
}

fn format_http_error(status: reqwest::StatusCode, bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes).into_owned();
    let detail = serde_json::from_str::<Value>(&text)
        .ok()
        .and_then(|v| v.get("error").and_then(|e| e.as_str().map(String::from)))
        .unwrap_or(text);
    let detail: String = detail.chars().take(300).collect();
    format!("http {status}: {detail}")
}

fn push_sse_chunk_capped(
    buffer: &mut Vec<u8>,
    chunk: &[u8],
    max_bytes: usize,
) -> Result<(), String> {
    if buffer.len().saturating_add(chunk.len()) > max_bytes {
        return Err(format!("SSE event buffer exceeded {max_bytes} bytes"));
    }
    buffer.extend_from_slice(chunk);
    Ok(())
}

fn find_sse_frame_delimiter(buf: &[u8]) -> Option<(usize, usize)> {
    for (i, &b) in buf.iter().enumerate() {
        if b == b'\n' {
            if buf[i..].starts_with(b"\n\r\n") {
                return Some((i, 3));
            }
            if buf[i..].starts_with(b"\n\n") {
                return Some((i, 2));
            }
        } else if b == b'\r' {
            if buf[i..].starts_with(b"\r\n\r\n") {
                return Some((i, 4));
            }
            if buf[i..].starts_with(b"\r\n\n") {
                return Some((i, 3));
            }
        }
    }
    None
}

fn take_next_sse_frame(buffer: &mut Vec<u8>) -> Result<Option<String>, String> {
    let Some((idx, delim_len)) = find_sse_frame_delimiter(buffer) else {
        return Ok(None);
    };
    let frame = std::str::from_utf8(&buffer[..idx])
        .map(str::to_owned)
        .map_err(|e| format!("SSE frame contains invalid UTF-8: {e}"))?;
    buffer.drain(..idx + delim_len);
    Ok(Some(frame))
}

/// Send one request. A GET is idempotent, so a transient failure is worth
/// another try; a POST is not - a retried prompt could start a second run.
pub async fn request(
    client: &Client,
    url: &str,
    method: &str,
    json: Option<&Value>,
) -> Result<Value, String> {
    let parsed_url = validate_endpoint(url)?;
    let idempotent = method.eq_ignore_ascii_case("GET");
    let mut attempt = 0;
    loop {
        attempt += 1;
        let mut req = authorized(client.request(
            method.parse().map_err(|e| format!("{e}"))?,
            parsed_url.clone(),
        ));
        if let Some(body) = json {
            req = req.json(body);
        }
        let resp = match req.send().await {
            Ok(resp) => resp,
            Err(error) => {
                if idempotent && attempt < MAX_ATTEMPTS {
                    tokio::time::sleep(backoff(attempt)).await;
                    continue;
                }
                return Err(error.to_string());
            }
        };
        if resp.status().is_redirection() {
            return Err(format!(
                "refusing HTTP redirect from server endpoint ({})",
                resp.status()
            ));
        }
        if resp.status().is_success() {
            let bytes = read_body_capped(resp).await?;
            return serde_json::from_slice(&bytes).map_err(|e| e.to_string());
        }
        let status = resp.status();
        let retryable = idempotent && attempt < MAX_ATTEMPTS && transient_status(status.as_u16());
        // The server answers {"error": "..."}; keep it because a bare code tells
        // the user nothing.
        let bytes = read_body_capped(resp).await.unwrap_or_default();
        if retryable {
            tokio::time::sleep(backoff(attempt)).await;
            continue;
        }
        return Err(format_http_error(status, &bytes));
    }
}

pub async fn list_sessions(base: &str) -> Result<Vec<Value>, String> {
    let mut url = validate_endpoint(base)?;
    url.path_segments_mut()
        .map_err(|_| "invalid server base URL".to_string())?
        .pop_if_empty()
        .push("session");
    url.set_query(Some("limit=50"));
    let value = request(request_client(), url.as_str(), "GET", None).await?;
    Ok(value.as_array().cloned().unwrap_or_default())
}

pub async fn prompt_session(base: &str, session_id: &str, text: &str) -> Result<Value, String> {
    if session_id.is_empty()
        || session_id == "."
        || session_id == ".."
        || session_id.contains(['/', '\\', '?', '#'])
    {
        return Err("invalid session id".to_string());
    }
    let mut url = validate_endpoint(base)?;
    url.path_segments_mut()
        .map_err(|_| "invalid server base URL".to_string())?
        .pop_if_empty()
        .extend(["session", session_id, "message"]);
    request(
        request_client(),
        url.as_str(),
        "POST",
        Some(&serde_json::json!({"text": text})),
    )
    .await
}

pub async fn stream_events(base: &str, on_event: impl AsyncFn(Value)) -> Result<(), String> {
    stream_events_with_idle_timeout(base, SSE_CHUNK_IDLE_TIMEOUT, on_event).await
}

async fn stream_events_with_idle_timeout(
    base: &str,
    idle_timeout: Duration,
    on_event: impl AsyncFn(Value),
) -> Result<(), String> {
    use futures::StreamExt;
    let mut url = validate_endpoint(base)?;
    url.path_segments_mut()
        .map_err(|_| "invalid server base URL".to_string())?
        .pop_if_empty()
        .push("event");
    let resp = authorized(stream_client().get(url))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if resp.status().is_redirection() {
        return Err(format!(
            "refusing HTTP redirect from server stream ({})",
            resp.status()
        ));
    }
    if !resp.status().is_success() {
        let status = resp.status();
        let bytes = read_body_capped(resp).await.unwrap_or_default();
        return Err(format_http_error(status, &bytes));
    }
    let mut stream = resp.bytes_stream();
    let mut buffer: Vec<u8> = Vec::new();
    while let Some(chunk) = tokio::time::timeout(idle_timeout, stream.next())
        .await
        .map_err(|_| format!("SSE event stream idle timeout after {idle_timeout:?} without data"))?
    {
        let bytes = chunk.map_err(|e| e.to_string())?;
        push_sse_chunk_capped(&mut buffer, &bytes, MAX_SSE_BUFFER_BYTES)?;
        while let Some(frame) = take_next_sse_frame(&mut buffer)? {
            for line in frame.lines() {
                if let Some(data) = line.strip_prefix("data:")
                    && let Ok(value) = serde_json::from_str::<Value>(data.trim())
                {
                    on_event(value).await;
                }
            }
        }
    }
    // The server closes the stream when it goes away. That is a dropped
    // connection, not a finished run: the caller must not report success
    // for a transcript that stops mid-way.
    Err("event stream closed".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::StatusCode;
    use axum::response::IntoResponse;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A local server that fails the first `failures` requests with 503.
    async fn flaky(failures: usize) -> (String, Arc<AtomicUsize>) {
        let hits = Arc::new(AtomicUsize::new(0));
        let counter = hits.clone();
        let app = axum::Router::new().route(
            "/x",
            axum::routing::any(move || {
                let counter = counter.clone();
                async move {
                    if counter.fetch_add(1, Ordering::SeqCst) < failures {
                        (StatusCode::SERVICE_UNAVAILABLE, "busy").into_response()
                    } else {
                        (StatusCode::OK, "{\"ok\":true}").into_response()
                    }
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr = listener.local_addr().expect("addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        (format!("http://{addr}/x"), hits)
    }

    #[tokio::test]
    async fn a_get_is_retried_after_a_transient_status() {
        let (url, hits) = flaky(1).await;
        let value = request(&Client::new(), &url, "GET", None)
            .await
            .expect("retried");
        assert_eq!(value["ok"], serde_json::json!(true));
        assert_eq!(hits.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn a_get_gives_up_after_the_attempt_budget() {
        let (url, hits) = flaky(99).await;
        let error = request(&Client::new(), &url, "GET", None)
            .await
            .expect_err("must fail");
        assert!(error.contains("503"), "got {error}");
        assert_eq!(hits.load(Ordering::SeqCst), MAX_ATTEMPTS as usize);
    }

    #[tokio::test]
    async fn a_post_is_never_retried() {
        let (url, hits) = flaky(1).await;
        let error = request(
            &Client::new(),
            &url,
            "POST",
            Some(&serde_json::json!({"text": "hi"})),
        )
        .await
        .expect_err("must fail");
        assert!(error.contains("503"), "got {error}");
        assert_eq!(hits.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn a_client_error_is_not_retried() {
        let (url, hits) = flaky(0).await;
        let missing = url.replace("/x", "/missing");
        let error = request(&Client::new(), &missing, "GET", None)
            .await
            .expect_err("must fail");
        assert!(error.contains("404"), "got {error}");
        assert_eq!(hits.load(Ordering::SeqCst), 0, "the handler never ran");
    }

    #[tokio::test]
    async fn client_refuses_remote_http_redirects_and_traversal_session_ids() {
        let remote_err = list_sessions("http://example.com:4096").await.unwrap_err();
        assert!(remote_err.contains("unsafe server URL"), "{remote_err}");

        let userinfo_err = list_sessions("https://user:pass@example.com")
            .await
            .unwrap_err();
        assert!(userinfo_err.contains("unsafe server URL"), "{userinfo_err}");

        let traversal_err = prompt_session("http://127.0.0.1:4096", "../admin", "hi")
            .await
            .unwrap_err();
        assert!(
            traversal_err.contains("invalid session id"),
            "{traversal_err}"
        );

        // Server issuing 302 redirect must fail instead of forwarding credentials cross-host.
        let app = axum::Router::new().route(
            "/session",
            axum::routing::get(|| async {
                (
                    StatusCode::FOUND,
                    [("location", "http://169.254.169.254/latest")],
                )
                    .into_response()
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr = listener.local_addr().expect("addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        let redir_err = list_sessions(&format!("http://{addr}")).await.unwrap_err();
        assert!(redir_err.contains("redirect"), "{redir_err}");
    }

    async fn spawn_sse_server(
        rx: tokio::sync::mpsc::UnboundedReceiver<Result<axum::body::Bytes, std::io::Error>>,
    ) -> String {
        let rx = Arc::new(tokio::sync::Mutex::new(Some(rx)));
        let app = axum::Router::new().route(
            "/event",
            axum::routing::get(move || {
                let rx = rx.clone();
                async move {
                    let rx = rx.lock().await.take().expect("single stream connection");
                    let stream = futures::stream::unfold(rx, |mut rx| async move {
                        rx.recv().await.map(|item| (item, rx))
                    });
                    axum::response::Response::builder()
                        .status(StatusCode::OK)
                        .header("content-type", "text/event-stream")
                        .body(axum::body::Body::from_stream(stream))
                        .expect("sse response")
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr = listener.local_addr().expect("addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        format!("http://{addr}")
    }

    #[tokio::test]
    async fn sse_buffer_cap_rejects_before_append() {
        let mut empty_buf = Vec::new();
        let oversized = vec![b'a'; MAX_SSE_BUFFER_BYTES + 1];
        let err = push_sse_chunk_capped(&mut empty_buf, &oversized, MAX_SSE_BUFFER_BYTES)
            .expect_err("oversized first chunk must fail");
        assert!(err.contains("exceeded"), "{err}");
        assert_eq!(empty_buf.len(), 0);
        assert_eq!(empty_buf.capacity(), 0);

        let mut near_cap = vec![b'a'; 10];
        let err = push_sse_chunk_capped(&mut near_cap, b"bc", 11)
            .expect_err("overflowing chunk must fail");
        assert!(err.contains("exceeded"), "{err}");
        assert_eq!(near_cap, b"aaaaaaaaaa");

        push_sse_chunk_capped(&mut near_cap, b"b", 11).expect("exact cap must succeed");
        assert_eq!(near_cap.len(), 11);

        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let base = spawn_sse_server(rx).await;
        tx.send(Ok(axum::body::Bytes::from(oversized)))
            .expect("send oversized");
        drop(tx);
        let err = stream_events(&base, |_event| async {})
            .await
            .expect_err("stream must fail on oversized frame");
        assert!(err.contains("exceeded"), "{err}");
    }

    #[tokio::test]
    async fn sse_frames_preserve_split_multibyte_utf8_and_mixed_delimiters() {
        // 1. Unit checks: split 4-byte, 3-byte, and 2-byte UTF-8 across chunks and mixed delimiters.
        let mut buf = Vec::new();
        push_sse_chunk_capped(&mut buf, b"data: {\"t\":\"\xF0\x9F", MAX_SSE_BUFFER_BYTES).unwrap();
        assert!(take_next_sse_frame(&mut buf).unwrap().is_none());
        push_sse_chunk_capped(&mut buf, b"\x9A\x80 \xE4\xB8", MAX_SSE_BUFFER_BYTES).unwrap();
        assert!(take_next_sse_frame(&mut buf).unwrap().is_none());
        push_sse_chunk_capped(&mut buf, b"\xAD \xC3", MAX_SSE_BUFFER_BYTES).unwrap();
        assert!(take_next_sse_frame(&mut buf).unwrap().is_none());
        push_sse_chunk_capped(&mut buf, b"\xA9\"}\r\n\r", MAX_SSE_BUFFER_BYTES).unwrap();
        assert!(take_next_sse_frame(&mut buf).unwrap().is_none());
        push_sse_chunk_capped(
            &mut buf,
            b"\nid: 2\r\ndata: {\"n\":2}\r\n\n",
            MAX_SSE_BUFFER_BYTES,
        )
        .unwrap();
        let f1 = take_next_sse_frame(&mut buf).unwrap().unwrap();
        assert_eq!(f1, "data: {\"t\":\"🚀 中 é\"}");
        assert!(!f1.contains('\u{FFFD}'));
        let f2 = take_next_sse_frame(&mut buf).unwrap().unwrap();
        assert_eq!(f2, "id: 2\r\ndata: {\"n\":2}");

        push_sse_chunk_capped(&mut buf, b"data: {\"m\":3}\n\r", MAX_SSE_BUFFER_BYTES).unwrap();
        assert!(take_next_sse_frame(&mut buf).unwrap().is_none());
        push_sse_chunk_capped(&mut buf, b"\ndata: {\"k\":4}\n\n", MAX_SSE_BUFFER_BYTES).unwrap();
        assert_eq!(
            take_next_sse_frame(&mut buf).unwrap().unwrap(),
            "data: {\"m\":3}"
        );
        assert_eq!(
            take_next_sse_frame(&mut buf).unwrap().unwrap(),
            "data: {\"k\":4}"
        );
        assert!(take_next_sse_frame(&mut buf).unwrap().is_none());

        let mut bad_buf = Vec::new();
        push_sse_chunk_capped(&mut bad_buf, b"data: \xFF\xFE\n\n", MAX_SSE_BUFFER_BYTES).unwrap();
        let bad_err = take_next_sse_frame(&mut bad_buf).unwrap_err();
        assert!(bad_err.contains("invalid UTF-8"), "{bad_err}");

        // 2. End-to-end HTTP stream_events with chunked multi-byte UTF-8 and mixed delimiters.
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let base = spawn_sse_server(rx).await;
        tokio::spawn(async move {
            let chunks: &[&[u8]] = &[
                b"data: {\"text\":\"\xF0\x9F",
                b"\x9A\x80 \xC3",
                b"\xA9\"}\r\n",
                b"\r\n:\r\n\n",
                b"id: 9\ndata: {\"n\":9}\n\r",
                b"\ndata: {\"last\":true}\r\n\n",
            ];
            for chunk in chunks {
                tx.send(Ok(axum::body::Bytes::from_static(chunk))).unwrap();
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        });
        let seen = Arc::new(tokio::sync::Mutex::new(Vec::new()));
        let seen_cb = seen.clone();
        let err = stream_events(&base, move |event| {
            let seen_cb = seen_cb.clone();
            async move {
                seen_cb.lock().await.push(event);
            }
        })
        .await
        .expect_err("clean EOF returns event stream closed");
        assert_eq!(err, "event stream closed");
        let events = seen.lock().await;
        assert_eq!(
            *events,
            vec![
                serde_json::json!({"text": "🚀 é"}),
                serde_json::json!({"n": 9}),
                serde_json::json!({"last": true}),
            ]
        );

        // 3. End-to-end invalid UTF-8 frame over HTTP fails cleanly instead of U+FFFD replacement.
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let base = spawn_sse_server(rx).await;
        tx.send(Ok(axum::body::Bytes::from_static(
            b"data: {\"bad\":\"\xF0\x9F\"}\n\n",
        )))
        .unwrap();
        drop(tx);
        let err = stream_events(&base, |_event| async {}).await.unwrap_err();
        assert!(err.contains("invalid UTF-8"), "{err}");
    }

    #[tokio::test]
    async fn stream_events_idle_timeout_aborts_stalled_stream_and_allows_keepalives() {
        // Must exceed axum::response::sse::KeepAlive::default() interval (15s).
        assert!(SSE_CHUNK_IDLE_TIMEOUT > Duration::from_secs(15));

        // 1. Stalled / half-open stream times out after idle_timeout.
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let base = spawn_sse_server(rx).await;
        tx.send(Ok(axum::body::Bytes::from_static(
            b"data: {\"type\":\"server.connected\"}\n\n",
        )))
        .unwrap();
        let seen = Arc::new(tokio::sync::Mutex::new(Vec::new()));
        let seen_cb = seen.clone();
        let result = tokio::time::timeout(
            Duration::from_secs(2),
            stream_events_with_idle_timeout(&base, Duration::from_millis(80), move |event| {
                let seen_cb = seen_cb.clone();
                async move {
                    seen_cb.lock().await.push(event);
                }
            }),
        )
        .await
        .expect("idle timeout must fire well before 2s");
        drop(tx);
        let err = result.expect_err("stalled stream must error");
        assert!(err.contains("idle timeout"), "{err}");
        assert_eq!(
            *seen.lock().await,
            vec![serde_json::json!({"type": "server.connected"})]
        );

        // 2. Periodic keep-alive comments reset the idle timer across > 2x idle_timeout.
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let base = spawn_sse_server(rx).await;
        tokio::spawn(async move {
            for _ in 0..6 {
                tokio::time::sleep(Duration::from_millis(25)).await;
                if tx
                    .send(Ok(axum::body::Bytes::from_static(b":\n\n")))
                    .is_err()
                {
                    return;
                }
            }
            let _ = tx.send(Ok(axum::body::Bytes::from_static(
                b"data: {\"type\":\"done\"}\n\n",
            )));
        });
        let seen = Arc::new(tokio::sync::Mutex::new(Vec::new()));
        let seen_cb = seen.clone();
        let err = stream_events_with_idle_timeout(&base, Duration::from_millis(80), move |event| {
            let seen_cb = seen_cb.clone();
            async move {
                seen_cb.lock().await.push(event);
            }
        })
        .await
        .expect_err("clean EOF after keep-alives");
        assert_eq!(err, "event stream closed");
        assert_eq!(
            *seen.lock().await,
            vec![serde_json::json!({"type": "done"})]
        );
    }
}
