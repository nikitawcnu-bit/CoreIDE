pub mod auth;
pub mod health;
pub mod mcp;
pub mod mobile;
pub mod pairing;
pub mod ws;

use axum::routing::{get, post};
use axum::Router;

use crate::state::AppState;

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(mobile::mobile_page))
        .route("/mobile", get(mobile::mobile_page))
        .route("/health", get(health::health))
        .route("/version", get(health::version))
        .route("/mcp", post(mcp::handle_mcp))
        .route("/api/v1/auth/config", get(auth::config))
        .route("/api/v1/auth/register", post(auth::register))
        .route("/api/v1/auth/login", post(auth::login))
        .route("/api/v1/auth/me", get(auth::me))
        .route("/api/v1/auth/logout", post(auth::logout))
        .route("/api/v1/auth/refresh", post(auth::refresh))
        .route("/api/v1/pair/device-code", post(pairing::create_device_code))
        .route("/api/v1/pair/confirm", post(pairing::confirm_pairing))
        .route("/api/v1/agents", get(pairing::list_agents))
        .route("/ws", get(ws::ws_handler))
        .with_state(state)
}
