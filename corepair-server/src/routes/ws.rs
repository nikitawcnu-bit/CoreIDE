use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::IntoResponse;
use chrono::Utc;
use serde_json::{json, Value};
use tracing::{info, warn};

use crate::state::AppState;

pub async fn ws_handler(ws: WebSocketUpgrade, State(_state): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    info!("ws client connected");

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

    while let Some(msg) = socket.recv().await {
        match msg {
            Ok(Message::Text(text)) => {
                let response = handle_text_message(&text);
                if socket
                    .send(Message::Text(response.to_string()))
                    .await
                    .is_err()
                {
                    break;
                }
            }
            Ok(Message::Binary(_)) => {
                let ack = json!({
                    "type": "error",
                    "error": "unsupported_binary",
                    "message": "binary frames are not supported",
                    "time": Utc::now()
                });
                if socket.send(Message::Text(ack.to_string())).await.is_err() {
                    break;
                }
            }
            Ok(Message::Ping(payload)) => {
                if socket.send(Message::Pong(payload)).await.is_err() {
                    break;
                }
            }
            Ok(Message::Pong(_)) => {}
            Ok(Message::Close(_)) => break,
            Err(err) => {
                warn!("ws receive error: {err}");
                break;
            }
        }
    }

    info!("ws client disconnected");
}

fn handle_text_message(text: &str) -> Value {
    // Accept plain text or JSON. For JSON, respond with a typed ack.
    if let Ok(value) = serde_json::from_str::<Value>(text) {
        let msg_type = value
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("message");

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
            _ => json!({
                "type": "ack",
                "received_type": msg_type,
                "received": value,
                "time": Utc::now()
            }),
        }
    } else {
        json!({
            "type": "ack",
            "received": text,
            "time": Utc::now()
        })
    }
}
