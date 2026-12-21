use axum::extract::State;
use axum::Json;

use crate::error::ApiError;
use crate::models::{
    AgentsResponse, DeviceCodeRequest, DeviceCodeResponse, PairConfirmRequest, PairConfirmResponse,
};
use crate::state::AppState;

pub async fn create_device_code(
    State(state): State<AppState>,
    Json(payload): Json<DeviceCodeRequest>,
) -> Result<Json<DeviceCodeResponse>, ApiError> {
    if payload.device_name.trim().is_empty() {
        return Err(ApiError::bad_request(
            "invalid_device_name",
            "device_name is required",
        ));
    }
    if payload.platform.trim().is_empty() {
        return Err(ApiError::bad_request(
            "invalid_platform",
            "platform is required",
        ));
    }

    let response = state
        .create_device_code(payload.device_name, payload.platform)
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

    let (agent, access_token) = state
        .confirm_device_code(&payload.user_code, payload.device_name, payload.platform)
        .await
        .map_err(|code| match code.as_str() {
            "device_code_not_found" => {
                ApiError::not_found("device_code_not_found", "Device code was not found")
            }
            "device_code_expired" => {
                ApiError::bad_request("device_code_expired", "Device code has expired")
            }
            _ => ApiError::internal("Failed to confirm pairing"),
        })?;

    Ok(Json(PairConfirmResponse {
        paired: true,
        agent,
        access_token,
    }))
}

pub async fn list_agents(State(state): State<AppState>) -> Result<Json<AgentsResponse>, ApiError> {
    let agents = state.list_agents().await;
    Ok(Json(AgentsResponse { agents }))
}
