use axum::extract::State;
use axum::http::HeaderMap;
use axum::Json;
use serde_json::json;
use tracing::{info, warn};

use crate::error::ApiError;
use crate::models::{
    AuthConfigResponse, AuthResponse, LoginRequest, LogoutResponse, RefreshRequest, RegisterRequest,
    UserPublic,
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
    let display_name = normalize_display_name(payload.display_name, &email);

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
            warn!("auth.register failed mode=local email={} code={}", email, code);
            ApiError::from_code(&code)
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
                warn!("auth.logout supabase error status={} code={}", status, err.code());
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
    Ok(())
}

fn normalize_display_name(display_name: Option<String>, email: &str) -> String {
    let name = display_name
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| default_display_name(email));
    let mut out = name;
    if out.chars().count() > 64 {
        out = out.chars().take(64).collect();
    }
    out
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
            "Supabase signup did not return a session. Check email confirmation settings.",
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
    let code = err.code();
    let message = err.message();
    let status_code =
        axum::http::StatusCode::from_u16(status).unwrap_or(axum::http::StatusCode::BAD_GATEWAY);
    ApiError::new(status_code, code, message)
}
