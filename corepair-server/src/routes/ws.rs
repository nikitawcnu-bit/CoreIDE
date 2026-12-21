use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::IntoResponse;
use serde_json::json;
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
        "message": "CorePair WebSocket stub connected"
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
                // Stub behavior: echo back a structured acknowledgement.
                let ack = json!({
                    "type": "ack",
                    "received": text,
                });
                if socket.send(Message::Text(ack.to_string())).await.is_err() {
                    break;
                }
            }
            Ok(Message::Binary(_)) => {
                let ack = json!({
                    "type": "error",
                    "message": "binary frames are not supported in stub"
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
