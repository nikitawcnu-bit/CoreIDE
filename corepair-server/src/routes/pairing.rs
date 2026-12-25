use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::Json;
use tracing::{info, warn};
use uuid::Uuid;

use crate::error::ApiError;
use crate::models::{
    AgentHeartbeatRequest, AgentHeartbeatResponse, AgentResponse, AgentsResponse,
    DeleteAgentResponse, DeviceCodeRequest, DeviceCodeResponse, PairConfirmRequest,
    PairConfirmResponse, PairPollRequest, PairPollResponse,
};
use crate::routes::util::{bearer_token, clean_opt_string, clean_string_list, AppJson};
use crate::state::AppState;

pub async fn create_device_code(
    State(state): State<AppState>,
    AppJson(payload): AppJson<DeviceCodeRequest>,
) -> Result<Json<DeviceCodeResponse>, ApiError> {
    let device_name = normalize_name(&payload.device_name, "device_name")?;
    let platform = normalize_platform(&payload.platform)?;
    let client_version = clean_opt_string(payload.client_version, 64);
    let capabilities = clean_string_list(payload.capabilities, 32, 64);

    let response = state
        .create_device_code(
            device_name.clone(),
            platform.clone(),
            client_version,
            capabilities,
        )
        .await;
    info!(
        "pair.device_code.created platform={} expires_in={}s",
        platform, response.expires_in_seconds
    );

    Ok(Json(response))
}

pub async fn confirm_pairing(
    State(state): State<AppState>,
    headers: HeaderMap,
    AppJson(payload): AppJson<PairConfirmRequest>,
) -> Result<Json<PairConfirmResponse>, ApiError> {
    require_owner_user(&state, &headers).await?;

    let user_code = normalize_user_code(&payload.user_code)?;
    let device_name = payload
        .device_name
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .map(|v| truncate_chars(&v, 80));
    let platform = match payload.platform {
        Some(p) => Some(normalize_platform(&p)?),
        None => None,
    };

    let (agent, access_token) = state
        .confirm_device_code(&user_code, device_name, platform)
        .await
        .map_err(|code| {
            warn!("pair.confirm.failed code={}", code);
            ApiError::from_code(&code)
        })?;

    info!("pair.confirm.success agent_id={}", agent.id);
    Ok(Json(PairConfirmResponse {
        paired: true,
        agent,
        access_token,
    }))
}

pub async fn poll_pairing(
    State(state): State<AppState>,
    AppJson(payload): AppJson<PairPollRequest>,
) -> Result<Json<PairPollResponse>, ApiError> {
    let device_code = normalize_device_code(&payload.device_code)?;

    let result = state
        .poll_device_code(&device_code)
        .await
        .map_err(|code| ApiError::from_code(&code))?;

    Ok(Json(PairPollResponse {
        status: result.status,
        agent: result.agent,
        access_token: result.access_token,
        retry_in_seconds: result.retry_in_seconds,
    }))
}

pub async fn list_agents(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<AgentsResponse>, ApiError> {
    require_owner_user(&state, &headers).await?;
    let agents = state.list_agents().await;
    Ok(Json(AgentsResponse { agents }))
}

pub async fn get_agent(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<AgentResponse>, ApiError> {
    require_owner_user(&state, &headers).await?;
    let agent = state
        .get_agent(id)
        .await
        .ok_or_else(|| ApiError::not_found("agent_not_found", "Agent was not found"))?;
    Ok(Json(AgentResponse { agent }))
}

pub async fn revoke_agent(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<DeleteAgentResponse>, ApiError> {
    require_owner_user(&state, &headers).await?;
    let deleted_id = state
        .revoke_agent(id)
        .await
        .map_err(|code| ApiError::from_code(&code))?;
    info!("agent.revoked agent_id={}", deleted_id);
    Ok(Json(DeleteAgentResponse {
        ok: true,
        deleted_id,
    }))
}

pub async fn heartbeat_agent(
    State(state): State<AppState>,
    headers: HeaderMap,
    AppJson(payload): AppJson<AgentHeartbeatRequest>,
) -> Result<Json<AgentHeartbeatResponse>, ApiError> {
    let token = bearer_token(&headers)?;
    let status = clean_opt_string(payload.status, 32);
    let client_version = clean_opt_string(payload.client_version, 64);
    let capabilities = clean_string_list(payload.capabilities, 32, 64);

    let agent = state
        .heartbeat_agent(&token, status, client_version, capabilities)
        .await
        .map_err(|code| ApiError::from_code(&code))?;

    Ok(Json(AgentHeartbeatResponse {
        ok: true,
        agent,
        server_time: chrono::Utc::now(),
    }))
}

async fn require_owner_user(state: &AppState, headers: &HeaderMap) -> Result<(), ApiError> {
    let token = bearer_token(headers)?;

    if let Some(sb) = &state.supabase {
        sb.get_user(&token).await.map_err(map_supabase_err)?;
        return Ok(());
    }

    state
        .user_by_token(&token)
        .await
        .ok_or_else(|| ApiError::unauthorized("invalid_token", "Invalid or expired token"))?;
    Ok(())
}

fn map_supabase_err((status, err): (u16, crate::supabase::SupabaseAuthError)) -> ApiError {
    let code = err.code();
    let message = err.message();
    let status_code =
        axum::http::StatusCode::from_u16(status).unwrap_or(axum::http::StatusCode::BAD_GATEWAY);
    ApiError::new(status_code, code, message)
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
    // Allow common simple identifiers (letters/digits/_/-/.)
    if !platform
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
    {
        return Err(ApiError::bad_request(
            "invalid_platform",
            "platform contains invalid characters",
        ));
    }
    Ok(platform)
}

fn normalize_user_code(value: &str) -> Result<String, ApiError> {
    let code = value.trim().to_uppercase();
    if code.is_empty() {
        return Err(ApiError::bad_request(
            "invalid_user_code",
            "user_code is required",
        ));
    }
    if code.chars().count() > 32 {
        return Err(ApiError::bad_request(
            "invalid_user_code",
            "user_code is too long",
        ));
    }
    if !code
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(ApiError::bad_request(
            "invalid_user_code",
            "user_code has invalid format",
        ));
    }
    Ok(code)
}

fn normalize_device_code(value: &str) -> Result<String, ApiError> {
    let code = value.trim().to_string();
    if code.is_empty() {
        return Err(ApiError::bad_request(
            "invalid_device_code",
            "device_code is required",
        ));
    }
    if code.chars().count() > 128 {
        return Err(ApiError::bad_request(
            "invalid_device_code",
            "device_code is too long",
        ));
    }
    if !code
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
    {
        return Err(ApiError::bad_request(
            "invalid_device_code",
            "device_code has invalid format",
        ));
    }
    Ok(code)
}

fn truncate_chars(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_string();
    }
    value.chars().take(max_chars).collect()
}
