//! Relay client: outbound WebSocket connection to a self-hosted relay.
//!
//! Non-loopback URLs must use `wss://`; plain `ws://` is only allowed for
//! loopback hosts (`localhost`, `127.0.0.1`, `::1`) so tokens and transcripts
//! never travel in cleartext. TLS terminates at the reverse proxy.

pub mod daemon;

pub use daemon::{DaemonOptions, start, stop};

use futures::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use std::path::Path;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;

const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(15);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_MACHINE_ID_BYTES: usize = 256;

/// Frames larger than this are replaced by a marker event on the wire.
pub const MAX_FRAME: usize = 1024 * 1024;

/// Wire protocol frame, tagged with `type` on the wire.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RelayFrame {
    Hello {
        machine_id: String,
        version: String,
        scope: String,
        token: String,
    },
    Heartbeat {
        ts: i64,
    },
    Event {
        session_id: String,
        seq: u64,
        event: serde_json::Value,
    },
    Prompt {
        session_id: String,
        text: String,
    },
    Abort {
        session_id: String,
    },
    /// Client → server: expose (or stop exposing) a session to the dashboard.
    Share {
        session_id: String,
    },
    Unshare {
        session_id: String,
    },
    /// Client → server: a permission prompt surfaced by the local server.
    /// `session_id` binds the prompt to the session that raised it.
    Permission {
        #[serde(default)]
        session_id: String,
        permission_id: String,
        action: String,
        resource: String,
    },
    /// Server → client: the dashboard's answer to a permission prompt.
    /// `session_id` must match the session that raised the prompt.
    PermissionReply {
        #[serde(default)]
        session_id: String,
        permission_id: String,
        response: String,
    },
    Error {
        message: String,
    },
}

impl RelayFrame {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("relay frame is always serializable")
    }

    pub fn from_json(text: &str) -> Option<Self> {
        serde_json::from_str(text).ok()
    }
}

/// Persistent machine identity, generated once and reused across restarts.
pub fn machine_id() -> String {
    let paths = freedas_core::Paths::resolve(std::env::current_dir().unwrap_or_default());
    machine_id_in(&paths.config_dir)
}

/// Read or create `machine-id` in `dir`; the file is written mode 0600.
fn is_valid_machine_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

pub fn machine_id_in(dir: &Path) -> String {
    let path = dir.join("machine-id");
    if let Ok(text) = freedas_core::read_capped_utf8(&path, MAX_MACHINE_ID_BYTES, true) {
        let id = text.trim();
        if is_valid_machine_id(id) {
            return id.to_owned();
        }
    }
    let id = ulid::Ulid::generate().to_string();
    let _ = freedas_core::write_atomic_0600(&path, id.as_bytes());
    id
}

/// Live relay connection. The socket is driven by two background tasks:
/// one writes queued frames and heartbeats, one pumps decoded frames into
/// the receiving channel. Dropping the connection aborts both tasks.
pub struct RelayConnection {
    outgoing: mpsc::Sender<RelayFrame>,
    incoming: mpsc::Receiver<RelayFrame>,
    writer: tokio::task::JoinHandle<()>,
    reader: tokio::task::JoinHandle<()>,
}

impl Drop for RelayConnection {
    fn drop(&mut self) {
        self.writer.abort();
        self.reader.abort();
    }
}

impl RelayConnection {
    pub async fn send(&self, frame: RelayFrame) -> Result<(), String> {
        self.outgoing
            .send(frame)
            .await
            .map_err(|_| "connection closed".to_string())
    }

    /// Cloneable handle for tasks that emit frames while the caller reads.
    pub fn sender(&self) -> mpsc::Sender<RelayFrame> {
        self.outgoing.clone()
    }

    pub async fn next(&mut self) -> Option<RelayFrame> {
        self.incoming.recv().await
    }
}

/// Replace an over-cap event with a marker so the frame stays under the limit.
fn fit_frame(frame: RelayFrame) -> RelayFrame {
    let text = frame.to_json();
    if text.len() <= MAX_FRAME {
        return frame;
    }
    match frame {
        RelayFrame::Event {
            session_id, seq, ..
        } => RelayFrame::Event {
            session_id,
            seq,
            event: serde_json::json!({ "type": "event.truncated", "bytes": text.len() }),
        },
        other => other,
    }
}

pub async fn connect(url: &str, token: &str, machine_id: &str) -> Result<RelayConnection, String> {
    connect_scoped(url, token, machine_id, "machine").await
}

/// Reject embedded userinfo, malformed authorities, and cleartext `ws://` to
/// non-loopback hosts. `ws://` is only allowed for literal loopback hosts or
/// `localhost` used by local tests and dev; remote relays must use `wss://`.
fn check_url(url: &str) -> Result<(), String> {
    let (is_tls, after) = if freedas_core::starts_with_ascii_ci(url, "wss://") {
        (true, &url["wss://".len()..])
    } else if freedas_core::starts_with_ascii_ci(url, "ws://") {
        (false, &url["ws://".len()..])
    } else {
        return Err("relay url must start with wss:// or ws://".to_string());
    };
    let authority = after.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.is_empty()
        || authority.contains('@')
        || authority.contains('\\')
        || authority
            .chars()
            .any(|c| c.is_control() || c.is_whitespace())
    {
        return Err("invalid relay url".to_string());
    }
    let (host, port) = if let Some(inner) = authority.strip_prefix('[') {
        let Some((ipv6, rest)) = inner.split_once(']') else {
            return Err("invalid relay url".to_string());
        };
        let port = match rest {
            "" => "",
            _ => rest
                .strip_prefix(':')
                .ok_or_else(|| "invalid relay url".to_string())?,
        };
        let parsed = ipv6
            .parse::<std::net::Ipv6Addr>()
            .map_err(|_| "invalid relay url".to_string())?;
        if !is_tls && !parsed.is_loopback() {
            return Err("relay requires wss:// for non-loopback hosts".to_string());
        }
        (ipv6, port)
    } else {
        if authority.contains(']') {
            return Err("invalid relay url".to_string());
        }
        authority.split_once(':').unwrap_or((authority, ""))
    };
    if host.is_empty() {
        return Err("invalid relay url".to_string());
    }
    if !port.is_empty() && port.parse::<u16>().is_err() {
        return Err("invalid relay url".to_string());
    }
    if is_tls {
        return Ok(());
    }
    let is_loopback = host.eq_ignore_ascii_case("localhost")
        || host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback());
    if is_loopback {
        Ok(())
    } else {
        Err("relay requires wss:// for non-loopback hosts".to_string())
    }
}

/// Connect and announce the exposure `scope` (`machine` or `session`).
pub async fn connect_scoped(
    url: &str,
    token: &str,
    machine_id: &str,
    scope: &str,
) -> Result<RelayConnection, String> {
    connect_scoped_with_timeout(url, token, machine_id, scope, CONNECT_TIMEOUT).await
}

async fn connect_scoped_with_timeout(
    url: &str,
    token: &str,
    machine_id: &str,
    scope: &str,
    timeout: Duration,
) -> Result<RelayConnection, String> {
    if scope != "machine" && scope != "session" {
        return Err("unknown relay scope".to_string());
    }
    check_url(url)?;
    let ws_config = WebSocketConfig::default()
        .max_message_size(Some(MAX_FRAME))
        .max_frame_size(Some(MAX_FRAME));
    let (ws, _) = tokio::time::timeout(
        timeout,
        tokio_tungstenite::connect_async_with_config(url, Some(ws_config), false),
    )
    .await
    .map_err(|_| "relay connect timed out".to_string())?
    .map_err(|err| match err {
        tokio_tungstenite::tungstenite::Error::Http(response)
            if matches!(response.status().as_u16(), 401 | 403) =>
        {
            "forbidden".to_string()
        }
        other => other.to_string(),
    })?;
    let (mut sink, mut stream) = ws.split();

    let hello = RelayFrame::Hello {
        machine_id: machine_id.to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        scope: scope.to_owned(),
        token: token.to_owned(),
    };
    tokio::time::timeout(timeout, sink.send(Message::Text(hello.to_json().into())))
        .await
        .map_err(|_| "relay handshake timed out".to_string())?
        .map_err(|err| err.to_string())?;

    let (outgoing, mut outgoing_rx) = mpsc::channel::<RelayFrame>(256);
    let (incoming_tx, incoming) = mpsc::channel::<RelayFrame>(256);

    let writer = tokio::spawn(async move {
        let mut heartbeat = tokio::time::interval(HEARTBEAT_INTERVAL);
        heartbeat.tick().await; // the first tick is immediate
        loop {
            let frame = tokio::select! {
                _ = heartbeat.tick() => RelayFrame::Heartbeat {
                    ts: freedas_core::paths::now_ms(),
                },
                frame = outgoing_rx.recv() => match frame {
                    Some(frame) => frame,
                    None => break,
                },
            };
            let frame = fit_frame(frame);
            let text = frame.to_json();
            if text.len() > MAX_FRAME {
                continue;
            }
            if sink.send(Message::Text(text.into())).await.is_err() {
                break;
            }
        }
    });

    let reader = tokio::spawn(async move {
        while let Some(message) = stream.next().await {
            let text = match message {
                Ok(Message::Text(text)) if text.len() <= MAX_FRAME => text.as_str().to_owned(),
                Ok(Message::Binary(bytes)) if bytes.len() <= MAX_FRAME => {
                    match String::from_utf8(bytes.to_vec()) {
                        Ok(text) => text,
                        Err(_) => continue,
                    }
                }
                Ok(Message::Close(_)) | Err(_) => break,
                _ => continue,
            };
            if let Some(frame) = RelayFrame::from_json(&text)
                && incoming_tx.send(frame).await.is_err()
            {
                break;
            }
        }
    });

    Ok(RelayConnection {
        outgoing,
        incoming,
        writer,
        reader,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_round_trip_json() {
        let frames = [
            RelayFrame::Hello {
                machine_id: "01AN4Z07BY79KA1307SR9X4MV3".into(),
                version: "0.1.0".into(),
                scope: "machine".into(),
                token: "secret".into(),
            },
            RelayFrame::Heartbeat {
                ts: 1_760_000_000_000,
            },
            RelayFrame::Event {
                session_id: "ses_1".into(),
                seq: 7,
                event: serde_json::json!({ "type": "message.part.updated" }),
            },
            RelayFrame::Prompt {
                session_id: "ses_1".into(),
                text: "run the tests".into(),
            },
            RelayFrame::Abort {
                session_id: "ses_1".into(),
            },
            RelayFrame::Share {
                session_id: "ses_1".into(),
            },
            RelayFrame::Unshare {
                session_id: "ses_1".into(),
            },
            RelayFrame::Permission {
                session_id: "ses_1".into(),
                permission_id: "perm_1".into(),
                action: "bash".into(),
                resource: "git push".into(),
            },
            RelayFrame::PermissionReply {
                session_id: "ses_1".into(),
                permission_id: "perm_1".into(),
                response: "once".into(),
            },
            RelayFrame::Error {
                message: "boom".into(),
            },
        ];
        for frame in frames {
            assert_eq!(RelayFrame::from_json(&frame.to_json()), Some(frame));
        }
    }

    #[test]
    fn frames_are_tagged_by_type() {
        let json = RelayFrame::Heartbeat { ts: 1 }.to_json();
        assert!(json.contains(r#""type":"heartbeat""#), "got {json}");
        assert!(RelayFrame::from_json("{").is_none());
        assert!(RelayFrame::from_json(r#"{"type":"nope"}"#).is_none());
    }

    #[test]
    fn machine_id_is_stable() {
        let dir = tempfile::tempdir().unwrap();
        let first = machine_id_in(dir.path());
        let second = machine_id_in(dir.path());
        assert_eq!(first, second);
        assert_eq!(first.len(), 26, "expected a ULID, got {first}");
    }

    #[cfg(unix)]
    #[test]
    fn machine_id_file_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        machine_id_in(dir.path());
        let mode = std::fs::metadata(dir.path().join("machine-id"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[cfg(unix)]
    #[test]
    fn machine_id_ignores_symlink_and_oversized_file() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target.txt");
        std::fs::write(&target, "01AN4Z07BY79KA1307SR9X4MV3").unwrap();
        let id_path = dir.path().join("machine-id");
        std::os::unix::fs::symlink(&target, &id_path).unwrap();

        let id = machine_id_in(dir.path());
        assert_ne!(id, "01AN4Z07BY79KA1307SR9X4MV3");
        assert!(
            !std::fs::symlink_metadata(&id_path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }

    #[test]
    fn check_url_allows_only_true_loopback_ws_and_any_wss() {
        assert!(check_url("wss://relay.example.com/ws").is_ok());
        assert!(check_url("WSS://relay.example.com:8443/ws").is_ok());
        assert!(check_url("ws://localhost:4098/ws").is_ok());
        assert!(check_url("ws://LOCALHOST/ws").is_ok());
        assert!(check_url("ws://127.0.0.1:4098/ws").is_ok());
        assert!(check_url("ws://127.0.1.1:4098").is_ok());
        assert!(check_url("ws://[::1]:4098/ws").is_ok());
        assert!(check_url("ws://[0:0:0:0:0:0:0:1]/ws").is_ok());

        for bad in [
            "http://localhost:4098/ws",
            "ws://127.evil.com/ws",
            "ws://127.0.0.1.attacker.test/ws",
            "ws://localhost.evil.com/ws",
            "ws://example.com/ws",
            "ws://[::1/ws",
            "ws://localhost\\@evil.com/ws",
            "ws://127.0.0.1:abc/ws",
            "ws://user:pass@127.0.0.1:4098/ws",
            "ws://[::1]:99999/ws",
            "wss:///ws",
            "wss://user:pass@relay.example.com/ws",
            "wss://relay.example.com\\@evil.com/ws",
            "wss://relay.example.com\n/ws",
            "wss://[::1/ws",
            "wss://:8443/ws",
        ] {
            assert!(check_url(bad).is_err(), "expected {bad} to be rejected");
        }
    }

    #[tokio::test]
    async fn connect_scoped_times_out_on_stalled_peer() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let _server = tokio::spawn(async move {
            let (_stream, _) = listener.accept().await.unwrap();
            tokio::time::sleep(Duration::from_secs(5)).await;
        });
        let err = match connect_scoped_with_timeout(
            &format!("ws://{addr}/ws"),
            "tok",
            "01AN4Z07BY79KA1307SR9X4MV3",
            "machine",
            Duration::from_millis(100),
        )
        .await
        {
            Ok(_) => panic!("expected stalled handshake to time out"),
            Err(err) => err,
        };
        assert!(err.contains("timed out"), "unexpected error: {err}");
    }
}
