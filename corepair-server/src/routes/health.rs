use axum::extract::State;
use axum::Json;
use chrono::Utc;
use serde_json::{json, Value};

use crate::models::VersionResponse;
use crate::state::AppState;

pub async fn health(State(state): State<AppState>) -> Json<Value> {
    let stats = state.stats().await;
    Json(json!({
        "status": "ok",
        "service": "corepair-server",
        "version": env!("CARGO_PKG_VERSION"),
        "time": Utc::now(),
        "uptime_seconds": state.uptime_seconds(),
        "auth_mode": state.auth_mode(),
        "supabase_configured": state.supabase_configured(),
        "stats": {
            "agents_total": stats.agents_total,
            "agents_online": stats.agents_online,
            "sessions": stats.sessions,
            "pending_device_codes": stats.pending_device_codes
        }
    }))
}

pub async fn version() -> Json<VersionResponse> {
    Json(VersionResponse {
        name: "corepair-server".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

pub async fn info(State(state): State<AppState>) -> Json<Value> {
    let stats = state.stats().await;
    Json(json!({
        "name": "corepair-server",
        "version": env!("CARGO_PKG_VERSION"),
        "time": Utc::now(),
        "uptime_seconds": state.uptime_seconds(),
        "auth_mode": state.auth_mode(),
        "supabase_configured": state.supabase_configured(),
        "endpoints": {
            "health": "/health",
            "version": "/version",
            "info": "/info",
            "mcp": "/mcp",
            "ws": "/ws",
            "mobile": "/mobile",
            "auth_config": "/api/v1/auth/config",
            "auth_register": "/api/v1/auth/register",
            "auth_login": "/api/v1/auth/login",
            "auth_me": "/api/v1/auth/me",
            "auth_logout": "/api/v1/auth/logout",
            "auth_refresh": "/api/v1/auth/refresh",
            "pair_device_code": "/api/v1/pair/device-code",
            "pair_confirm": "/api/v1/pair/confirm",
            "pair_poll": "/api/v1/pair/poll",
            "agents": "/api/v1/agents",
            "agents_heartbeat": "/api/v1/agents/heartbeat"
        },
        "mcp": {
            "endpoint": "/mcp",
            "protocol_version": "2024-11-05",
            "methods": [
                "initialize",
                "ping",
                "tools/list",
                "tools/call",
                "notifications/initialized"
            ],
            "tools": [
                "ping",
                "get_server_info",
                "server_status",
                "list_agents",
                "get_agent",
                "create_pair_code",
                "get_pair_status",
                "revoke_agent"
            ]
        },
        "stats": {
            "users": stats.users,
            "sessions": stats.sessions,
            "pending_device_codes": stats.pending_device_codes,
            "agents_total": stats.agents_total,
            "agents_online": stats.agents_online
        }
    }))
}
