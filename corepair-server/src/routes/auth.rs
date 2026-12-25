use axum::extract::State;
use axum::http::HeaderMap;
use axum::Json;
use serde_json::json;
use tracing::{info, warn};

use crate::error::ApiError;
use crate::models::{
    AuthConfigResponse, AuthResponse, LoginRequest, LogoutResponse, RefreshRequest,
    RegisterRequest, UserPublic,
};
use crate::routes::util::{bearer_token, optional_bearer_token, AppJson};
use crate::state::AppState;
use crate::supabase::{SupabaseSession, SupabaseUser};

pub async fn register(
    State(state): State<AppState>,
    AppJson(payload): AppJson<RegisterRequest>,
) -> Result<Json<AuthResponse>, ApiError> {
    validate_email(&payload.email)?;
    validate_password(&payload.password)?;
    let email = payload.email.trim().to_lowercase();
    let display_name = normalize_display_name(payload.display_name, &email)?;

    if let Some(sb) = &state.supabase {
        let session = sb
            .sign_up(&email, &payload.password, &display_name)
            .await
            .map_err(map_supabase_err)?;
        info!("auth.register success mode=supabase email={}", email);
        return Ok(Json(session_to_auth_response(
            session,
            "supabase",
            Some(display_name),
        )?));
    }

    let (user, token) = state
        .register_user(email.clone(), payload.password, display_name)
        .await
        .map_err(|code| {
            warn!(
                "auth.register failed mode=local email={} code={}",
                email, code
            );
            match code.as_str() {
                // Keep code stable, but avoid echoing account-existence details beyond necessity.
                "user_already_exists" => ApiError::conflict(
                    "user_already_exists",
                    "Registration could not be completed",
                ),
                _ => ApiError::from_code(&code),
            }
        })?;

    info!("auth.register success mode=local user_id={}", user.id);
    Ok(Json(AuthResponse {
        token,
        refresh_token: None,
        expires_in: None,
        user: UserPublic::from(user),
        mode: "local".to_string(),
    }))
}

pub async fn login(
    State(state): State<AppState>,
    AppJson(payload): AppJson<LoginRequest>,
) -> Result<Json<AuthResponse>, ApiError> {
    validate_email(&payload.email)?;
    validate_password(&payload.password)?;
    let email = payload.email.trim().to_lowercase();

    if let Some(sb) = &state.supabase {
        let session = sb
            .password_login(&email, &payload.password)
            .await
            .map_err(map_supabase_err)?;
        info!("auth.login success mode=supabase email={}", email);
        return Ok(Json(session_to_auth_response(session, "supabase", None)?));
    }

    let (user, token) = state
        .login_user(&email, &payload.password)
        .await
        .map_err(|_| {
            warn!("auth.login failed mode=local email={}", email);
            ApiError::unauthorized("invalid_credentials", "Invalid email or password")
        })?;

    info!("auth.login success mode=local user_id={}", user.id);
    Ok(Json(AuthResponse {
        token,
        refresh_token: None,
        expires_in: None,
        user: UserPublic::from(user),
        mode: "local".to_string(),
    }))
}

pub async fn me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<UserPublic>, ApiError> {
    let token = bearer_token(&headers)?;

    if let Some(sb) = &state.supabase {
        let user = sb.get_user(&token).await.map_err(map_supabase_err)?;
        return Ok(Json(supabase_user_to_public(&user)));
    }

    let user = state
        .user_by_token(&token)
        .await
        .ok_or_else(|| ApiError::unauthorized("invalid_token", "Invalid or expired token"))?;
    Ok(Json(UserPublic::from(user)))
}

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<LogoutResponse>, ApiError> {
    let token = optional_bearer_token(&headers);

    if let Some(sb) = &state.supabase {
        let token = token.ok_or_else(|| {
            ApiError::unauthorized("missing_authorization", "Missing Authorization header")
        })?;
        // Best-effort: if Supabase says token is already invalid, treat as logged out.
        if let Err((status, err)) = sb.logout(&token).await {
            if status != 401 && status != 403 {
                warn!(
                    "auth.logout supabase error status={} code={}",
                    status,
                    err.code()
                );
                return Err(map_supabase_err((status, err)));
            }
        }
        info!("auth.logout success mode=supabase");
        return Ok(Json(LogoutResponse {
            ok: true,
            mode: "supabase".to_string(),
        }));
    }

    // Local mode: revoke in-memory session token when provided.
    if let Some(token) = token {
        let _ = state.revoke_local_session(&token).await;
    }

    info!("auth.logout success mode=local");
    Ok(Json(LogoutResponse {
        ok: true,
        mode: "local".to_string(),
    }))
}

pub async fn refresh(
    State(state): State<AppState>,
    AppJson(payload): AppJson<RefreshRequest>,
) -> Result<Json<AuthResponse>, ApiError> {
    let refresh_token = payload.refresh_token.trim();
    if refresh_token.is_empty() {
        return Err(ApiError::bad_request(
            "invalid_refresh_token",
            "refresh_token is required",
        ));
    }
    if refresh_token.chars().count() > 4096 {
        return Err(ApiError::bad_request(
            "invalid_refresh_token",
            "refresh_token is invalid",
        ));
    }
    if refresh_token
        .chars()
        .any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(ApiError::bad_request(
            "invalid_refresh_token",
            "refresh_token is invalid",
        ));
    }

    if let Some(sb) = &state.supabase {
        let session = sb.refresh(refresh_token).await.map_err(map_supabase_err)?;
        info!("auth.refresh success mode=supabase");
        return Ok(Json(session_to_auth_response(session, "supabase", None)?));
    }

    Err(ApiError::bad_request(
        "refresh_not_supported",
        "Refresh is only available when Supabase auth is configured",
    ))
}

pub async fn config(State(state): State<AppState>) -> Json<AuthConfigResponse> {
    let supabase_url = state.supabase.as_ref().map(|s| s.config.url.clone());
    Json(AuthConfigResponse {
        mode: state.auth_mode().to_string(),
        supabase_configured: state.supabase_configured(),
        supabase_url,
    })
}

fn validate_email(email: &str) -> Result<(), ApiError> {
    let email = email.trim();
    if email.is_empty() || email.len() > 254 {
        return Err(ApiError::bad_request(
            "invalid_email",
            "Email must be a valid email address",
        ));
    }
    // Minimal sanity check for MVP (avoid obvious garbage/control chars).
    if email.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(ApiError::bad_request(
            "invalid_email",
            "Email must be a valid email address",
        ));
    }
    let Some((local, domain)) = email.split_once('@') else {
        return Err(ApiError::bad_request(
            "invalid_email",
            "Email must be a valid email address",
        ));
    };
    if local.is_empty() || domain.is_empty() || !domain.contains('.') {
        return Err(ApiError::bad_request(
            "invalid_email",
            "Email must be a valid email address",
        ));
    }
    Ok(())
}

fn validate_password(password: &str) -> Result<(), ApiError> {
    if password.trim().is_empty() {
        return Err(ApiError::bad_request(
            "weak_password",
            "Password must be at least 6 characters",
        ));
    }
    if password.chars().count() < 6 {
        return Err(ApiError::bad_request(
            "weak_password",
            "Password must be at least 6 characters",
        ));
    }
    if password.chars().count() > 256 {
        return Err(ApiError::bad_request(
            "weak_password",
            "Password is too long",
        ));
    }
    if password.chars().any(|c| c.is_control()) {
        return Err(ApiError::bad_request(
            "weak_password",
            "Password contains invalid characters",
        ));
    }
    Ok(())
}

fn normalize_display_name(display_name: Option<String>, email: &str) -> Result<String, ApiError> {
    let name = display_name
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty());
    let name = match name {
        Some(v) => {
            if v.chars().count() > 64 {
                return Err(ApiError::bad_request(
                    "invalid_display_name",
                    "display_name is too long (max 64 chars)",
                ));
            }
            if v.chars().any(|c| c.is_control()) {
                return Err(ApiError::bad_request(
                    "invalid_display_name",
                    "display_name contains invalid characters",
                ));
            }
            v
        }
        None => default_display_name(email),
    };
    Ok(name)
}

fn default_display_name(email: &str) -> String {
    email
        .split('@')
        .next()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or("CorePair User")
        .to_string()
}

fn supabase_user_to_public(user: &SupabaseUser) -> UserPublic {
    let display_name = user
        .user_metadata
        .get("display_name")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .or_else(|| user.email.as_deref().map(default_display_name))
        .unwrap_or_else(|| "CorePair User".to_string());
    let id = uuid::Uuid::parse_str(&user.id).unwrap_or_else(|_| uuid::Uuid::new_v4());
    UserPublic {
        id,
        email: user.email.clone().unwrap_or_default(),
        display_name,
    }
}

fn session_to_auth_response(
    session: SupabaseSession,
    mode: &str,
    fallback_name: Option<String>,
) -> Result<AuthResponse, ApiError> {
    // Email confirmation enabled case: user exists but no access_token yet.
    if session.access_token.is_none() {
        let user = session.user.or_else(|| {
            session.id.clone().map(|id| SupabaseUser {
                id,
                email: session.email.clone(),
                user_metadata: session.user_metadata.clone().unwrap_or_else(|| json!({})),
            })
        });
        if let Some(user) = user {
            let mut public = supabase_user_to_public(&user);
            if let Some(name) = fallback_name {
                let name = name.trim();
                if !name.is_empty() {
                    public.display_name = name.to_string();
                }
            }
            return Ok(AuthResponse {
                token: String::new(),
                refresh_token: None,
                expires_in: None,
                user: public,
                mode: mode.to_string(),
            });
        }
        return Err(ApiError::bad_request(
            "supabase_signup_incomplete",
            "Registration requires additional confirmation before sign-in",
        ));
    }

    let token = session.access_token.unwrap_or_default();
    let user = session
        .user
        .as_ref()
        .map(supabase_user_to_public)
        .unwrap_or_else(|| UserPublic {
            id: uuid::Uuid::new_v4(),
            email: String::new(),
            display_name: fallback_name.unwrap_or_else(|| "CorePair User".to_string()),
        });

    Ok(AuthResponse {
        token,
        refresh_token: session.refresh_token,
        expires_in: session.expires_in,
        user,
        mode: mode.to_string(),
    })
}

fn map_supabase_err((status, err): (u16, crate::supabase::SupabaseAuthError)) -> ApiError {
    let status_code =
        axum::http::StatusCode::from_u16(status).unwrap_or(axum::http::StatusCode::BAD_GATEWAY);
    let upstream_code = err.code();

    // Never leak upstream details for auth failures.
    match status_code {
        axum::http::StatusCode::UNAUTHORIZED => {
            ApiError::unauthorized("invalid_credentials", "Invalid email or password")
        }
        axum::http::StatusCode::FORBIDDEN => ApiError::forbidden("forbidden", "Access denied"),
        axum::http::StatusCode::TOO_MANY_REQUESTS => ApiError::too_many_requests(
            "rate_limited",
            "Too many requests. Please try again later.",
        ),
        axum::http::StatusCode::BAD_REQUEST | axum::http::StatusCode::UNPROCESSABLE_ENTITY => {
            let code = sanitize_supabase_code(&upstream_code, "invalid_request");
            let message = match code.as_str() {
                "invalid_credentials" | "invalid_grant" => {
                    "Invalid email or password".to_string()
                }
                "user_already_exists" => "Registration could not be completed".to_string(),
                "weak_password" => "Password does not meet requirements".to_string(),
                "email_not_confirmed" => "Email confirmation is required".to_string(),
                "over_email_send_rate_limit" => {
                    "Too many requests. Please try again later.".to_string()
                }
                "otp_expired" | "otp_disabled" => "Confirmation code is invalid or expired".to_string(),
                _ => "Request could not be completed".to_string(),
            };
            let public_code = match code.as_str() {
                "invalid_grant" => "invalid_credentials".to_string(),
                other => other.to_string(),
            };
            ApiError::new(status_code, public_code, message)
        }
        axum::http::StatusCode::CONFLICT => {
            // Keep stable code for clients; message stays neutral.
            ApiError::conflict("user_already_exists", "Registration could not be completed")
        }
        axum::http::StatusCode::NOT_FOUND => {
            ApiError::not_found("not_found", "Resource not found")
        }
        _ => ApiError::new(
            axum::http::StatusCode::BAD_GATEWAY,
            "upstream_auth_error",
            "Authentication service is temporarily unavailable",
        ),
    }
}

fn sanitize_supabase_code(raw: &str, fallback: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 64 {
        return fallback.to_string();
    }
    let mut out = String::with_capacity(trimmed.len());
    for c in trimmed.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.') {
            out.push(c.to_ascii_lowercase());
        } else {
            return fallback.to_string();
        }
    }
    if out.is_empty() {
        fallback.to_string()
    } else {
        out
    }
}
