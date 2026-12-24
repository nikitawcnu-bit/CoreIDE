use axum::extract::State;
use axum::Json;
use chrono::Utc;

use crate::models::{HealthResponse, InfoEndpoints, InfoResponse, McpInfo, VersionResponse};
use crate::state::AppState;

pub async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
        service: "corepair-server".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        time: Utc::now(),
        uptime_seconds: state.uptime_seconds(),
        auth_mode: state.auth_mode().to_string(),
    })
}

pub async fn version() -> Json<VersionResponse> {
    Json(VersionResponse {
        name: "corepair-server".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

pub async fn info(State(state): State<AppState>) -> Json<InfoResponse> {
    let stats = state.stats().await;
    Json(InfoResponse {
        name: "corepair-server".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        time: Utc::now(),
        uptime_seconds: state.uptime_seconds(),
        auth_mode: state.auth_mode().to_string(),
        supabase_configured: state.supabase_configured(),
        endpoints: InfoEndpoints {
            health: "/health".to_string(),
            version: "/version".to_string(),
            info: "/info".to_string(),
            mcp: "/mcp".to_string(),
            ws: "/ws".to_string(),
            mobile: "/mobile".to_string(),
            auth_config: "/api/v1/auth/config".to_string(),
            auth_register: "/api/v1/auth/register".to_string(),
            auth_login: "/api/v1/auth/login".to_string(),
            auth_me: "/api/v1/auth/me".to_string(),
            auth_logout: "/api/v1/auth/logout".to_string(),
            auth_refresh: "/api/v1/auth/refresh".to_string(),
            pair_device_code: "/api/v1/pair/device-code".to_string(),
            pair_confirm: "/api/v1/pair/confirm".to_string(),
            pair_poll: "/api/v1/pair/poll".to_string(),
            agents: "/api/v1/agents".to_string(),
            agents_heartbeat: "/api/v1/agents/heartbeat".to_string(),
        },
        mcp: McpInfo {
            endpoint: "/mcp".to_string(),
            protocol_version: "2024-11-05".to_string(),
            methods: vec![
                "initialize".to_string(),
                "ping".to_string(),
                "tools/list".to_string(),
                "tools/call".to_string(),
                "notifications/initialized".to_string(),
            ],
            tools: vec![
                "ping".to_string(),
                "get_server_info".to_string(),
                "server_status".to_string(),
                "list_agents".to_string(),
                "get_agent".to_string(),
                "create_pair_code".to_string(),
                "get_pair_status".to_string(),
                "revoke_agent".to_string(),
            ],
        },
        stats,
    })
}
