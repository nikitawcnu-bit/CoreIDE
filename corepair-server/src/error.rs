use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use tracing::warn;

use crate::models::ErrorResponse;

/// Unified API error type.
///
/// Invariants:
/// - `code` is a stable machine-readable identifier.
/// - `message` is safe to show to clients and must not contain secrets or internal details.
/// - Internal/unexpected errors are logged server-side and mapped to a generic public message.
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

    pub fn too_many_requests(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::TOO_MANY_REQUESTS, code, message)
    }

    /// Map a known internal error code to a safe API error.
    ///
    /// Unknown codes are treated as internal errors (logged, not leaked to clients).
    pub fn from_code(code: &str) -> Self {
        match code {
            "invalid_credentials" => Self::unauthorized(code, "Invalid email or password"),
            "invalid_token" => Self::unauthorized(code, "Invalid or expired token"),
            "invalid_agent_token" => Self::unauthorized(code, "Invalid agent token"),
            "invalid_authorization" => {
                Self::unauthorized(code, "Invalid authorization header")
            }
            "missing_authorization" => Self::unauthorized(code, "Authorization required"),
            "user_already_exists" => Self::conflict(code, "User already exists"),
            "device_code_not_found" => Self::not_found(code, "Pairing code not found"),
            "device_code_expired" => Self::gone(code, "Pairing code expired"),
            "agent_not_found" => Self::not_found(code, "Agent not found"),
            "invalid_device_code" => Self::bad_request(code, "Device code is required"),
            "invalid_user_code" => Self::bad_request(code, "User code is required"),
            "invalid_refresh_token" => Self::bad_request(code, "Refresh token is required"),
            "refresh_not_supported" => Self::bad_request(code, "Refresh is not available"),
            "rate_limited" => {
                Self::too_many_requests(code, "Too many requests. Please try again later")
            }
            "user_limit_reached" => {
                Self::too_many_requests(code, "User limit reached. Please try again later")
            }
            "session_limit_reached" => {
                Self::too_many_requests(code, "Session limit reached. Please try again later")
            }
            "agent_limit_reached" => {
                Self::too_many_requests(code, "Agent limit reached. Please try again later")
            }
            _ => {
                warn!("api.error.unhandled_code code={}", code);
                Self::new(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal_error",
                    "Internal server error",
                )
            }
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
