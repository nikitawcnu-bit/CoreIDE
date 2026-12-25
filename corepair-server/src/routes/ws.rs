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

    if socket
        .send(Message::Text(hello.to_string()))
        .await
        .is_err()
    {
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
                        code: 1001u16.into(),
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
                    code: 1008u16.into(),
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
                let response = handle_text_message(&text);
                if send_json(&mut socket, response).await.is_err() {
                    break;
                }
            }
            Message::Binary(_) => {
                let ack = json!({
                    "type": "error",
                    "error": "unsupported_binary",
                    "message": "Binary frames are not supported",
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

fn handle_text_message(text: &str) -> Value {
    // Accept plain text or JSON. For JSON, respond with a typed ack.
    match serde_json::from_str::<Value>(text) {
        Ok(value) => {
            if !value.is_object() {
                return json!({
                    "type": "error",
                    "error": "invalid_message",
                    "message": "JSON message must be an object",
                    "time": Utc::now()
                });
            }

            let msg_type = value
                .get("type")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .unwrap_or("message");

            if msg_type.chars().count() > 64 {
                return json!({
                    "type": "error",
                    "error": "invalid_message_type",
                    "message": "Message type is too long",
                    "time": Utc::now()
                });
            }

            match msg_type {
                "ping" => json!({
                    "type": "pong",
                    "time": Utc::now(),
                    "ok": true
                }),
                "hello" => json!({
                    "type": "hello_ack",
                    "time": Utc::now(),
                    "ok": true
                }),
                "close" => json!({
                    "type": "bye",
                    "time": Utc::now(),
                    "ok": true
                }),
                _ => {
                    debug!("ws.message.unknown_type type={}", msg_type);
                    json!({
                        "type": "error",
                        "error": "unknown_message_type",
                        "message": "Unsupported message type",
                        "received_type": truncate_chars(msg_type, 64),
                        "time": Utc::now()
                    })
                }
            }
        }
        Err(_) => {
            let preview = truncate_chars(text.trim(), 256);
            if preview.is_empty() {
                return json!({
                    "type": "error",
                    "error": "invalid_message",
                    "message": "Empty message",
                    "time": Utc::now()
                });
            }
            json!({
                "type": "ack",
                "received_text": preview,
                "time": Utc::now()
            })
        }
    }
}

fn truncate_chars(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_string();
    }
    value.chars().take(max_chars).collect()
}
