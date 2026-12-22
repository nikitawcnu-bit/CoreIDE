use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::Json;
use uuid::Uuid;

use crate::error::ApiError;
use crate::models::{
    AgentHeartbeatRequest, AgentHeartbeatResponse, AgentResponse, AgentsResponse, DeleteAgentResponse,
    DeviceCodeRequest, DeviceCodeResponse, PairConfirmRequest, PairConfirmResponse, PairPollRequest,
    PairPollResponse,
};
use crate::state::AppState;

pub async fn create_device_code(
    State(state): State<AppState>,
    Json(payload): Json<DeviceCodeRequest>,
) -> Result<Json<DeviceCodeResponse>, ApiError> {
    let device_name = normalize_name(&payload.device_name, "device_name")?;
    let platform = normalize_platform(&payload.platform)?;
    let client_version = clean_opt(payload.client_version);
    let capabilities = clean_caps(payload.capabilities);

    let response = state
        .create_device_code(device_name, platform, client_version, capabilities)
        .await;

    Ok(Json(response))
}

pub async fn confirm_pairing(
    State(state): State<AppState>,
    Json(payload): Json<PairConfirmRequest>,
) -> Result<Json<PairConfirmResponse>, ApiError> {
    if payload.user_code.trim().is_empty() {
        return Err(ApiError::bad_request(
            "invalid_user_code",
            "user_code is required",
        ));
    }

    let device_name = payload
        .device_name
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty());
    let platform = match payload.platform {
        Some(p) => Some(normalize_platform(&p)?),
        None => None,
    };

    let (agent, access_token) = state
        .confirm_device_code(&payload.user_code, device_name, platform)
        .await
        .map_err(|code| ApiError::from_code(&code))?;

    Ok(Json(PairConfirmResponse {
        paired: true,
        agent,
        access_token,
    }))
}

pub async fn poll_pairing(
    State(state): State<AppState>,
    Json(payload): Json<PairPollRequest>,
) -> Result<Json<PairPollResponse>, ApiError> {
    if payload.device_code.trim().is_empty() {
        return Err(ApiError::bad_request(
            "invalid_device_code",
            "device_code is required",
        ));
    }

    let result = state
        .poll_device_code(&payload.device_code)
        .await
        .map_err(|code| match code.as_str() {
            "invalid_device_code" => ApiError::bad_request(code, "device_code is required"),
            "device_code_not_found" => ApiError::not_found(code, "Device code was not found"),
            "device_code_expired" => ApiError::gone(code, "Device code has expired"),
            _ => ApiError::internal("Failed to poll pairing status"),
        })?;

    Ok(Json(PairPollResponse {
        status: result.status,
        agent: result.agent,
        access_token: result.access_token,
        retry_in_seconds: result.retry_in_seconds,
    }))
}

pub async fn list_agents(State(state): State<AppState>) -> Result<Json<AgentsResponse>, ApiError> {
    let agents = state.list_agents().await;
    Ok(Json(AgentsResponse { agents }))
}

pub async fn get_agent(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<AgentResponse>, ApiError> {
    let agent = state
        .get_agent(id)
        .await
        .ok_or_else(|| ApiError::not_found("agent_not_found", "Agent was not found"))?;
    Ok(Json(AgentResponse { agent }))
}

pub async fn revoke_agent(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<DeleteAgentResponse>, ApiError> {
    let deleted_id = state
        .revoke_agent(id)
        .await
        .map_err(|code| ApiError::from_code(&code))?;
    Ok(Json(DeleteAgentResponse {
        ok: true,
        deleted_id,
    }))
}

pub async fn heartbeat_agent(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<AgentHeartbeatRequest>,
) -> Result<Json<AgentHeartbeatResponse>, ApiError> {
    let token = bearer_token(&headers)?;
    let agent = state
        .heartbeat_agent(&token, payload.status, payload.client_version, payload.capabilities)
        .await
        .map_err(|code| match code.as_str() {
            "invalid_agent_token" => {
                ApiError::unauthorized("invalid_agent_token", "Invalid agent token")
            }
            "agent_not_found" => ApiError::not_found("agent_not_found", "Agent was not found"),
            _ => ApiError::internal("Failed to record heartbeat"),
        })?;

    Ok(Json(AgentHeartbeatResponse {
        ok: true,
        agent,
        server_time: chrono::Utc::now(),
    }))
}

fn bearer_token(headers: &HeaderMap) -> Result<String, ApiError> {
    let value = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| {
            ApiError::unauthorized("missing_authorization", "Missing Authorization header")
        })?;

    let prefix = "Bearer ";
    if !value.starts_with(prefix) {
        return Err(ApiError::unauthorized(
            "invalid_authorization",
            "Authorization header must use Bearer scheme",
        ));
    }

    let token = value.trim_start_matches(prefix).trim().to_string();
    if token.is_empty() {
        return Err(ApiError::unauthorized("invalid_token", "Token is empty"));
    }
    Ok(token)
}

fn normalize_name(value: &str, field: &str) -> Result<String, ApiError> {
    let name = value.trim();
    if name.is_empty() {
        return Err(ApiError::bad_request(
            format!("invalid_{}", field),
            format!("{} is required", field),
        ));
    }
    if name.chars().count() > 80 {
        return Err(ApiError::bad_request(
            format!("invalid_{}", field),
            format!("{} is too long (max 80 chars)", field),
        ));
    }
    Ok(name.to_string())
}

fn normalize_platform(value: &str) -> Result<String, ApiError> {
    let platform = value.trim().to_lowercase();
    if platform.is_empty() {
        return Err(ApiError::bad_request(
            "invalid_platform",
            "platform is required",
        ));
    }
    if platform.chars().count() > 40 {
        return Err(ApiError::bad_request(
            "invalid_platform",
            "platform is too long (max 40 chars)",
        ));
    }
    Ok(platform)
}

fn clean_opt(value: Option<String>) -> Option<String> {
    value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn clean_caps(value: Option<Vec<String>>) -> Option<Vec<String>> {
    let caps = value?;
    let cleaned: Vec<String> = caps
        .into_iter()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .take(32)
        .collect();
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}
