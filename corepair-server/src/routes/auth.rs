use axum::extract::State;
use axum::http::HeaderMap;
use axum::Json;

use crate::error::ApiError;
use crate::models::{AuthResponse, LoginRequest, RegisterRequest, UserPublic};
use crate::state::AppState;

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, ApiError> {
    validate_email(&payload.email)?;
    validate_password(&payload.password)?;

    let display_name = payload
        .display_name
        .unwrap_or_else(|| default_display_name(&payload.email));

    let (user, token) = state
        .register_user(payload.email, payload.password, display_name)
        .await
        .map_err(|code| match code.as_str() {
            "user_already_exists" => {
                ApiError::conflict("user_already_exists", "User with this email already exists")
            }
            _ => ApiError::internal("Failed to register user"),
        })?;

    Ok(Json(AuthResponse {
        token,
        user: UserPublic::from(user),
    }))
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, ApiError> {
    validate_email(&payload.email)?;
    validate_password(&payload.password)?;

    let (user, token) = state
        .login_user(&payload.email, &payload.password)
        .await
        .map_err(|_| ApiError::unauthorized("invalid_credentials", "Invalid email or password"))?;

    Ok(Json(AuthResponse {
        token,
        user: UserPublic::from(user),
    }))
}

pub async fn me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<UserPublic>, ApiError> {
    let token = bearer_token(&headers)?;
    let user = state
        .user_by_token(&token)
        .await
        .ok_or_else(|| ApiError::unauthorized("invalid_token", "Invalid or expired token"))?;

    Ok(Json(UserPublic::from(user)))
}

fn bearer_token(headers: &HeaderMap) -> Result<String, ApiError> {
    let value = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| ApiError::unauthorized("missing_authorization", "Missing Authorization header"))?;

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

fn validate_email(email: &str) -> Result<(), ApiError> {
    if email.trim().is_empty() || !email.contains('@') {
        return Err(ApiError::bad_request(
            "invalid_email",
            "Email must be a valid email address",
        ));
    }
    Ok(())
}

fn validate_password(password: &str) -> Result<(), ApiError> {
    if password.len() < 6 {
        return Err(ApiError::bad_request(
            "weak_password",
            "Password must be at least 6 characters",
        ));
    }
    Ok(())
}

fn default_display_name(email: &str) -> String {
    email
        .split('@')
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or("CorePair User")
        .to_string()
}
