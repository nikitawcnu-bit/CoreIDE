use axum::http::HeaderMap;

use crate::error::ApiError;

pub fn bearer_token(headers: &HeaderMap) -> Result<String, ApiError> {
    optional_bearer_token(headers).ok_or_else(|| {
        ApiError::unauthorized("missing_authorization", "Missing Authorization header")
    })
}

pub fn optional_bearer_token(headers: &HeaderMap) -> Option<String> {
    let value = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())?
        .trim();

    let token = value.strip_prefix("Bearer ")?.trim();
    if token.is_empty() {
        None
    } else {
        Some(token.to_string())
    }
}

pub fn clean_opt_string(value: Option<String>, max_chars: usize) -> Option<String> {
    let cleaned = value?.trim().to_string();
    if cleaned.is_empty() {
        return None;
    }
    Some(truncate_chars(&cleaned, max_chars))
}

pub fn clean_string_list(value: Option<Vec<String>>, max_items: usize, max_chars: usize) -> Option<Vec<String>> {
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
    if out.is_empty() { None } else { Some(out) }
}

pub fn truncate_chars(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_string();
    }
    value.chars().take(max_chars).collect()
}
