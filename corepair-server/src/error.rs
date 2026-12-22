use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;

use crate::models::ErrorResponse;

#[derive(Debug, Clone)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: String,
    pub message: String,
}

impl ApiError {
    pub fn new(status: StatusCode, code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            status,
            code: code.into(),
            message: message.into(),
        }
    }

    pub fn bad_request(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, code, message)
    }

    pub fn unauthorized(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::UNAUTHORIZED, code, message)
    }

    #[allow(dead_code)]
    pub fn forbidden(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::FORBIDDEN, code, message)
    }

    pub fn not_found(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, code, message)
    }

    pub fn conflict(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::CONFLICT, code, message)
    }

    pub fn gone(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::GONE, code, message)
    }

    #[allow(dead_code)]
    pub fn unprocessable(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::UNPROCESSABLE_ENTITY, code, message)
    }

    #[allow(dead_code)]
    pub fn too_many_requests(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::TOO_MANY_REQUESTS, code, message)
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal_error",
            message,
        )
    }

    #[allow(dead_code)]
    pub fn bad_gateway(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_GATEWAY, code, message)
    }

    #[allow(dead_code)]
    pub fn service_unavailable(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::SERVICE_UNAVAILABLE, code, message)
    }

    pub fn from_code(code: &str) -> Self {
        match code {
            "invalid_credentials" => Self::unauthorized(code, "Invalid email or password"),
            "invalid_token" => Self::unauthorized(code, "Invalid or expired token"),
            "invalid_agent_token" => Self::unauthorized(code, "Invalid agent token"),
            "invalid_authorization" => {
                Self::unauthorized(code, "Authorization header must use Bearer scheme")
            }
            "missing_authorization" => Self::unauthorized(code, "Missing Authorization header"),
            "user_already_exists" => Self::conflict(code, "User with this email already exists"),
            "device_code_not_found" => Self::not_found(code, "Device code was not found"),
            "device_code_expired" => Self::gone(code, "Device code has expired"),
            "agent_not_found" => Self::not_found(code, "Agent was not found"),
            "invalid_device_code" => Self::bad_request(code, "device_code is required"),
            "invalid_user_code" => Self::bad_request(code, "user_code is required"),
            "invalid_refresh_token" => Self::bad_request(code, "refresh_token is required"),
            "refresh_not_supported" => Self::bad_request(
                code,
                "Refresh is only available when Supabase auth is configured",
            ),
            _ => Self::internal(format!("Unhandled error code: {code}")),
        }
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({}): {}", self.status, self.code, self.message)
    }
}

impl std::error::Error for ApiError {}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = ErrorResponse {
            error: self.code,
            message: self.message,
        };
        (self.status, Json(body)).into_response()
    }
}
