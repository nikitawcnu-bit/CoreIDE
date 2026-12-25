use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, Request};
use axum::http::HeaderMap;
use serde::de::DeserializeOwned;

use crate::error::ApiError;

const MAX_BEARER_TOKEN_LEN: usize = 4096;

/// JSON extractor that maps parse/validation rejections into ApiError responses.
pub struct AppJson<T>(pub T);

#[axum::async_trait]
impl<S, T> FromRequest<S> for AppJson<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        match axum::Json::<T>::from_request(req, state).await {
            Ok(value) => Ok(Self(value.0)),
            Err(rejection) => Err(map_json_rejection(rejection)),
        }
    }
}

fn map_json_rejection(rejection: JsonRejection) -> ApiError {
    // Keep messages stable/safe; avoid echoing parser internals to clients.
    let message = match &rejection {
        JsonRejection::JsonDataError(_) => "Invalid JSON payload".to_string(),
        JsonRejection::JsonSyntaxError(_) => "Malformed JSON body".to_string(),
        JsonRejection::MissingJsonContentType(_) => {
            "Content-Type must be application/json".to_string()
        }
        JsonRejection::BytesRejection(_) => "Failed to read request body".to_string(),
        _ => "Invalid JSON request".to_string(),
    };
    let code = match &rejection {
        JsonRejection::MissingJsonContentType(_) => "unsupported_media_type",
        _ => "invalid_json",
    };
    let status = match &rejection {
        JsonRejection::MissingJsonContentType(_) => axum::http::StatusCode::UNSUPPORTED_MEDIA_TYPE,
        JsonRejection::BytesRejection(_) => axum::http::StatusCode::BAD_REQUEST,
        _ => axum::http::StatusCode::BAD_REQUEST,
    };
    ApiError::new(status, code, message)
}

pub fn bearer_token(headers: &HeaderMap) -> Result<String, ApiError> {
    let Some(value) = headers.get(axum::http::header::AUTHORIZATION) else {
        return Err(ApiError::unauthorized(
            "missing_authorization",
            "Missing Authorization header",
        ));
    };
    let Ok(value) = value.to_str() else {
        return Err(ApiError::unauthorized(
            "invalid_authorization",
            "Authorization header must be a valid Bearer token",
        ));
    };
    let value = value.trim();
    let Some((scheme, token)) = value.split_once(' ') else {
        return Err(ApiError::unauthorized(
            "invalid_authorization",
            "Authorization header must use Bearer scheme",
        ));
    };
    if !scheme.eq_ignore_ascii_case("bearer") {
        return Err(ApiError::unauthorized(
            "invalid_authorization",
            "Authorization header must use Bearer scheme",
        ));
    }
    let token = token.trim();
    if token.is_empty() || token.chars().count() > MAX_BEARER_TOKEN_LEN {
        return Err(ApiError::unauthorized(
            "invalid_authorization",
            "Authorization header must be a valid Bearer token",
        ));
    }
    if token.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(ApiError::unauthorized(
            "invalid_authorization",
            "Authorization header must be a valid Bearer token",
        ));
    }
    Ok(token.to_string())
}

pub fn optional_bearer_token(headers: &HeaderMap) -> Option<String> {
    let value = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())?
        .trim();

    // Accept "Bearer <token>" case-insensitively for the scheme.
    let (scheme, token) = value.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let token = token.trim();
    if token.is_empty() || token.chars().count() > MAX_BEARER_TOKEN_LEN {
        return None;
    }
    if token.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return None;
    }
    Some(token.to_string())
}

pub fn clean_opt_string(value: Option<String>, max_chars: usize) -> Option<String> {
    let cleaned = value?.trim().to_string();
    if cleaned.is_empty() {
        return None;
    }
    Some(truncate_chars(&cleaned, max_chars))
}

pub fn clean_string_list(
    value: Option<Vec<String>>,
    max_items: usize,
    max_chars: usize,
) -> Option<Vec<String>> {
    let items = value?;
    let mut out: Vec<String> = Vec::new();
    for item in items {
        let cleaned = item.trim();
        if cleaned.is_empty() {
            continue;
        }
        out.push(truncate_chars(cleaned, max_chars));
        if out.len() >= max_items {
            break;
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

pub fn truncate_chars(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_string();
    }
    value.chars().take(max_chars).collect()
}
