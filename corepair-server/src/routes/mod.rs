pub mod auth;
pub mod health;
pub mod mcp;
pub mod mobile;
pub mod pairing;
pub mod util;
pub mod ws;

use axum::extract::DefaultBodyLimit;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::json;

use crate::state::AppState;

const MAX_REQUEST_BODY_BYTES: usize = 64 * 1024;

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(mobile::mobile_page))
        .route("/mobile", get(mobile::mobile_page))
        .route("/health", get(health::health))
        .route("/version", get(health::version))
        .route("/info", get(health::info))
        .route("/api/v1/info", get(health::info))
        .route("/api/info", get(health::info))
        .route("/mcp", post(mcp::handle_mcp))
        .route("/api/v1/auth/config", get(auth::config))
        .route("/api/v1/auth/register", post(auth::register))
        .route("/api/v1/auth/login", post(auth::login))
        .route("/api/v1/auth/me", get(auth::me))
        .route("/api/v1/auth/logout", post(auth::logout))
        .route("/api/v1/auth/refresh", post(auth::refresh))
        .route(
            "/api/v1/pair/device-code",
            post(pairing::create_device_code),
        )
        .route("/api/v1/pair/confirm", post(pairing::confirm_pairing))
        .route("/api/v1/pair/poll", post(pairing::poll_pairing))
        .route("/api/v1/agents", get(pairing::list_agents))
        .route(
            "/api/v1/agents/:id",
            get(pairing::get_agent).delete(pairing::revoke_agent),
        )
        .route("/api/v1/agents/heartbeat", post(pairing::heartbeat_agent))
        .route("/ws", get(ws::ws_handler))
        .fallback(not_found)
        .layer(DefaultBodyLimit::max(MAX_REQUEST_BODY_BYTES))
        .with_state(state)
}

async fn not_found() -> (StatusCode, Json<serde_json::Value>) {
    (
        StatusCode::NOT_FOUND,
        Json(json!({
            "error": "not_found",
            "message": "Route not found"
        })),
    )
}
