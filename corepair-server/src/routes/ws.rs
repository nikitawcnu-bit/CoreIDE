use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::IntoResponse;
use chrono::Utc;
use serde_json::{json, Value};
use std::borrow::Cow;
use std::time::Duration;
use tokio::time::timeout;
use tracing::{debug, info, warn};

use crate::state::AppState;

const WS_IDLE_TIMEOUT: Duration = Duration::from_secs(120);
const WS_MAX_TEXT_BYTES: usize = 16 * 1024;
const WS_MAX_MESSAGES_PER_CONNECTION: usize = 256;

pub async fn ws_handler(ws: WebSocketUpgrade, State(_state): State<AppState>) -> impl IntoResponse {
    ws.max_message_size(WS_MAX_TEXT_BYTES)
        .max_frame_size(WS_MAX_TEXT_BYTES)
        .on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    info!("ws.client.connected");

    let hello = json!({
        "type": "hello",
        "service": "corepair-server",
        "version": env!("CARGO_PKG_VERSION"),
        "time": Utc::now(),
        "message": "CorePair WebSocket connected"
    });

    if socket.send(Message::Text(hello.to_string())).await.is_err() {
        return;
    }

    let mut message_count: usize = 0;

    loop {
        let next = timeout(WS_IDLE_TIMEOUT, socket.recv()).await;
        let msg = match next {
            Ok(Some(Ok(msg))) => msg,
            Ok(Some(Err(err))) => {
                warn!("ws.receive_error: {}", err);
                break;
            }
            Ok(None) => break,
            Err(_) => {
                let _ = send_json(
                    &mut socket,
                    json!({
                        "type": "error",
                        "error": "idle_timeout",
                        "message": "Connection closed due to inactivity",
                        "time": Utc::now()
                    }),
                )
                .await;
                let _ = socket
                    .send(Message::Close(Some(CloseFrame {
                        code: 1001u16,
                        reason: Cow::Borrowed("idle timeout"),
                    })))
                    .await;
                info!("ws.client.disconnected reason=idle_timeout");
                return;
            }
        };

        message_count += 1;
        if message_count > WS_MAX_MESSAGES_PER_CONNECTION {
            let _ = send_json(
                &mut socket,
                json!({
                    "type": "error",
                    "error": "rate_limited",
                    "message": "Too many messages in a single connection",
                    "time": Utc::now()
                }),
            )
            .await;
            let _ = socket
                .send(Message::Close(Some(CloseFrame {
                    code: 1008u16,
                    reason: Cow::Borrowed("message limit exceeded"),
                })))
                .await;
            info!("ws.client.disconnected reason=message_limit");
            return;
        }

        match msg {
            Message::Text(text) => {
                if text.len() > WS_MAX_TEXT_BYTES {
                    let _ = send_json(
                        &mut socket,
                        json!({
                            "type": "error",
                            "error": "message_too_large",
                            "message": "Text message exceeds size limit",
                            "time": Utc::now()
                        }),
                    )
                    .await;
                    continue;
                }
                let reply = handle_text_message(&text);
                if send_json(&mut socket, reply.message).await.is_err() {
                    break;
                }
                if let Some((code, reason)) = reply.close {
                    let _ = socket
                        .send(Message::Close(Some(CloseFrame {
                            code,
                            reason: Cow::Borrowed(reason),
                        })))
                        .await;
                    info!("ws.client.disconnected reason={}", reason);
                    return;
                }
            }
            Message::Binary(_) => {
                let ack = json!({
                    "type": "error",
                    "error": "unsupported_binary",
                    "message": "Binary frames are not supported; send a JSON text message",
                    "time": Utc::now()
                });
                if send_json(&mut socket, ack).await.is_err() {
                    break;
                }
            }
            Message::Ping(payload) => {
                if socket.send(Message::Pong(payload)).await.is_err() {
                    break;
                }
            }
            Message::Pong(_) => {}
            Message::Close(_) => break,
        }
    }

    info!("ws.client.disconnected");
}

async fn send_json(socket: &mut WebSocket, value: Value) -> Result<(), axum::Error> {
    socket.send(Message::Text(value.to_string())).await
}

struct WsReply {
    message: Value,
    close: Option<(u16, &'static str)>,
}

impl WsReply {
    fn ok(message: Value) -> Self {
        Self {
            message,
            close: None,
        }
    }

    fn close_with(message: Value, code: u16, reason: &'static str) -> Self {
        Self {
            message,
            close: Some((code, reason)),
        }
    }
}

fn handle_text_message(text: &str) -> WsReply {
    // Protocol: JSON object messages with a string "type" field.
    let parsed = match serde_json::from_str::<Value>(text) {
        Ok(value) => value,
        Err(_) => {
            return WsReply::close_with(
                json!({
                    "type": "error",
                    "error": "invalid_format",
                    "message": "Message must be a valid JSON object",
                    "time": Utc::now()
                }),
                1003u16,
                "invalid message format",
            );
        }
    };

    let Some(obj) = parsed.as_object() else {
        return WsReply::close_with(
            json!({
                "type": "error",
                "error": "invalid_format",
                "message": "JSON message must be an object",
                "time": Utc::now()
            }),
            1003u16,
            "invalid message format",
        );
    };

    let msg_type = obj
        .get("type")
        .and_then(|v| v.as_str())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty());

    let Some(msg_type) = msg_type else {
        return WsReply::close_with(
            json!({
                "type": "error",
                "error": "invalid_message",
                "message": "JSON message must contain a non-empty string field \"type\"",
                "time": Utc::now()
            }),
            1003u16,
            "invalid message format",
        );
    };

    if msg_type.chars().count() > 64 {
        return WsReply::close_with(
            json!({
                "type": "error",
                "error": "invalid_message_type",
                "message": "Message type is too long",
                "time": Utc::now()
            }),
            1008u16,
            "invalid message type",
        );
    }

    match msg_type {
        "ping" => WsReply::ok(json!({
            "type": "pong",
            "ok": true,
            "service": "corepair-server",
            "version": env!("CARGO_PKG_VERSION"),
            "time": Utc::now()
        })),
        "hello" => {
            // Accept an optional client version/name for diagnostics (not trusted, just echoed length-limited).
            let client_version = obj
                .get("version")
                .and_then(|v| v.as_str())
                .map(|s| truncate_chars(s.trim(), 64))
                .filter(|s| !s.is_empty());
            let client_name = obj
                .get("client")
                .and_then(|v| v.as_str())
                .map(|s| truncate_chars(s.trim(), 64))
                .filter(|s| !s.is_empty());

            let mut reply = json!({
                "type": "hello_ack",
                "ok": true,
                "service": "corepair-server",
                "version": env!("CARGO_PKG_VERSION"),
                "time": Utc::now(),
                "message": "CorePair WebSocket ready"
            });
            if let Some(v) = client_version {
                reply["client_version"] = Value::String(v);
            }
            if let Some(name) = client_name {
                reply["client"] = Value::String(name);
            }
            WsReply::ok(reply)
        }
        "close" => WsReply::close_with(
            json!({
                "type": "bye",
                "ok": true,
                "time": Utc::now(),
                "message": "Closing connection"
            }),
            1000u16,
            "client requested close",
        ),
        _ => {
            debug!("ws.message.unknown_type type={}", msg_type);
            WsReply::close_with(
                json!({
                    "type": "error",
                    "error": "unknown_message_type",
                    "message": "Unsupported message type. Supported types: hello, ping, close",
                    "received_type": truncate_chars(msg_type, 64),
                    "supported_types": ["hello", "ping", "close"],
                    "time": Utc::now()
                }),
                1008u16,
                "unknown message type",
            )
        }
    }
}

fn truncate_chars(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_string();
    }
    value.chars().take(max_chars).collect()
}
