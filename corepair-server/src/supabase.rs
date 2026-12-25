use reqwest::Client;
use serde::Deserialize;
use serde_json::json;
use std::time::Duration;
use tracing::warn;

const HTTP_TIMEOUT_SECS: u64 = 15;
const CONNECT_TIMEOUT_SECS: u64 = 5;
const MAX_KEY_LEN: usize = 8192;

#[derive(Clone, Debug)]
pub struct SupabaseConfig {
    pub url: String,
    pub anon_key: String,
}

impl SupabaseConfig {
    pub fn from_env() -> Option<Self> {
        let url_raw = std::env::var("SUPABASE_URL").ok();
        let key_raw = std::env::var("SUPABASE_ANON_KEY").ok();

        let url = url_raw.as_deref().unwrap_or("").trim();
        let anon_key = key_raw.as_deref().unwrap_or("").trim();

        // Not configured at all: quiet fallback to local mode.
        if url.is_empty() && anon_key.is_empty() {
            return None;
        }

        // Partially configured: misconfiguration, but do not crash the server.
        if url.is_empty() || anon_key.is_empty() {
            warn!(
                "supabase config incomplete: SUPABASE_URL and SUPABASE_ANON_KEY must both be set; falling back to local mode"
            );
            return None;
        }

        if !is_valid_supabase_url(url) {
            warn!(
                "supabase config invalid: SUPABASE_URL must be an http/https URL without credentials; falling back to local mode"
            );
            return None;
        }

        if !is_valid_supabase_key(anon_key) {
            warn!(
                "supabase config invalid: SUPABASE_ANON_KEY format is not acceptable; falling back to local mode"
            );
            return None;
        }

        Some(Self {
            url: url.trim_end_matches('/').to_string(),
            anon_key: anon_key.to_string(),
        })
    }
}

fn is_valid_supabase_url(url: &str) -> bool {
    if url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return false;
    }

    let lower = url.to_ascii_lowercase();
    let after_scheme = if lower.starts_with("https://") {
        &url[8..]
    } else if lower.starts_with("http://") {
        &url[7..]
    } else {
        return false;
    };

    if after_scheme.is_empty() {
        return false;
    }

    // Disallow userinfo (user:pass@) to avoid secrets in URLs.
    let authority = after_scheme.split('/').next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return false;
    }

    // Basic host sanity: allow localhost, domains, IPv4; optional numeric port.
    let host = authority
        .rsplit_once(':')
        .map(|(h, port)| {
            if port.is_empty() || !port.chars().all(|c| c.is_ascii_digit()) {
                ""
            } else {
                h
            }
        })
        .unwrap_or(authority);

    !host.trim().is_empty()
}

fn is_valid_supabase_key(key: &str) -> bool {
    if key.is_empty() || key.len() > MAX_KEY_LEN {
        return false;
    }
    if key.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return false;
    }
    true
}

#[derive(Clone)]
pub struct SupabaseClient {
    pub config: SupabaseConfig,
    http: Client,
}

#[derive(Debug, Deserialize)]
pub struct SupabaseUser {
    pub id: String,
    pub email: Option<String>,
    #[serde(default)]
    pub user_metadata: serde_json::Value,
}

#[derive(Debug, Deserialize)]
pub struct SupabaseSession {
    #[serde(default)]
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
    pub expires_in: Option<i64>,
    pub user: Option<SupabaseUser>,
    // When email confirmation is enabled, GoTrue may return user at top-level without session fields.
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub user_metadata: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct SupabaseAuthError {
    #[allow(dead_code)]
    pub error: Option<String>,
    #[allow(dead_code)]
    pub error_description: Option<String>,
    #[allow(dead_code)]
    pub msg: Option<String>,
    #[allow(dead_code)]
    pub message: Option<String>,
}

impl SupabaseAuthError {
    #[allow(dead_code)]
    pub fn message(&self) -> String {
        self.error_description
            .clone()
            .or(self.msg.clone())
            .or(self.message.clone())
            .or(self.error.clone())
            .unwrap_or_else(|| "Supabase auth error".to_string())
    }

    pub fn code(&self) -> String {
        self.error
            .clone()
            .unwrap_or_else(|| "supabase_auth_error".to_string())
    }
}

impl SupabaseClient {
    pub fn new(config: SupabaseConfig) -> Self {
        let http = Client::builder()
            .timeout(Duration::from_secs(HTTP_TIMEOUT_SECS))
            .connect_timeout(Duration::from_secs(CONNECT_TIMEOUT_SECS))
            .build()
            .or_else(|_| {
                // Keep a total timeout even if connect_timeout builder option is unavailable.
                Client::builder()
                    .timeout(Duration::from_secs(HTTP_TIMEOUT_SECS))
                    .build()
            })
            .unwrap_or_else(|e| {
                // Last resort: keep service running; this should not happen in normal builds.
                warn!("supabase http client build failed: {}", e);
                Client::new()
            });
        Self { config, http }
    }

    fn auth_url(&self, path: &str) -> String {
        format!("{}{}", self.config.url, path)
    }

    fn request_failed(&self, err: &reqwest::Error) -> (u16, SupabaseAuthError) {
        // Never expose internal error details (may include URLs or transport details).
        let kind = if err.is_timeout() {
            "supabase_timeout"
        } else if err.is_connect() {
            "supabase_connect_error"
        } else {
            "supabase_request_failed"
        };
        warn!("supabase request failed kind={}", kind);
        (
            502,
            SupabaseAuthError {
                error: Some(kind.to_string()),
                error_description: None,
                msg: None,
                message: None,
            },
        )
    }

    fn parse_failed(&self) -> (u16, SupabaseAuthError) {
        warn!("supabase response parse failed");
        (
            502,
            SupabaseAuthError {
                error: Some("supabase_bad_response".to_string()),
                error_description: None,
                msg: None,
                message: None,
            },
        )
    }

    fn parse_error_response(&self, text: &str) -> SupabaseAuthError {
        // Parse structured GoTrue error fields; never retain raw body.
        serde_json::from_str::<SupabaseAuthError>(text).unwrap_or(SupabaseAuthError {
            error: Some("upstream_error".to_string()),
            error_description: None,
            msg: None,
            message: None,
        })
    }

    async fn send_json<T: for<'de> Deserialize<'de>>(
        &self,
        build: impl Fn() -> reqwest::RequestBuilder,
        idempotent: bool,
    ) -> Result<T, (u16, SupabaseAuthError)> {
        let max_attempts = if idempotent { 2 } else { 1 };
        let mut attempt = 0usize;

        loop {
            attempt += 1;
            let result = build().send().await;
            match result {
                Ok(resp) => {
                    let status = resp.status().as_u16();
                    let is_success = (200..300).contains(&status);
                    let is_retryable_5xx = idempotent && (500..600).contains(&status);

                    if is_retryable_5xx && attempt < max_attempts {
                        // Drain body before retry (best effort) to allow connection reuse.
                        let _ = resp.bytes().await;
                        warn!("supabase upstream 5xx, retrying once status={}", status);
                        continue;
                    }

                    let text = resp.text().await.unwrap_or_default();
                    if is_success {
                        let parsed: T =
                            serde_json::from_str(&text).map_err(|_| self.parse_failed())?;
                        return Ok(parsed);
                    }

                    let err = self.parse_error_response(&text);
                    return Err((status, err));
                }
                Err(err) => {
                    let retryable = idempotent
                        && attempt < max_attempts
                        && (err.is_timeout() || err.is_connect());
                    if retryable {
                        warn!("supabase transient transport error, retrying once");
                        continue;
                    }
                    return Err(self.request_failed(&err));
                }
            }
        }
    }

    async fn send_empty(
        &self,
        build: impl Fn() -> reqwest::RequestBuilder,
        idempotent: bool,
    ) -> Result<(), (u16, SupabaseAuthError)> {
        let max_attempts = if idempotent { 2 } else { 1 };
        let mut attempt = 0usize;

        loop {
            attempt += 1;
            let result = build().send().await;
            match result {
                Ok(resp) => {
                    let status = resp.status().as_u16();
                    let is_success = (200..300).contains(&status) || status == 204;
                    let is_retryable_5xx = idempotent && (500..600).contains(&status);

                    if is_retryable_5xx && attempt < max_attempts {
                        let _ = resp.bytes().await;
                        warn!("supabase upstream 5xx, retrying once status={}", status);
                        continue;
                    }

                    if is_success {
                        // Drain body for connection reuse; ignore content.
                        let _ = resp.bytes().await;
                        return Ok(());
                    }

                    let text = resp.text().await.unwrap_or_default();
                    let err = self.parse_error_response(&text);
                    return Err((status, err));
                }
                Err(err) => {
                    let retryable = idempotent
                        && attempt < max_attempts
                        && (err.is_timeout() || err.is_connect());
                    if retryable {
                        warn!("supabase transient transport error, retrying once");
                        continue;
                    }
                    return Err(self.request_failed(&err));
                }
            }
        }
    }

    pub async fn sign_up(
        &self,
        email: &str,
        password: &str,
        display_name: &str,
    ) -> Result<SupabaseSession, (u16, SupabaseAuthError)> {
        let url = self.auth_url("/auth/v1/signup");
        let payload = json!({
            "email": email,
            "password": password,
            "data": { "display_name": display_name }
        });

        self.send_json(
            || {
                self.http
                    .post(&url)
                    .header("apikey", &self.config.anon_key)
                    .header("Content-Type", "application/json")
                    .json(&payload)
            },
            false,
        )
        .await
    }

    pub async fn password_login(
        &self,
        email: &str,
        password: &str,
    ) -> Result<SupabaseSession, (u16, SupabaseAuthError)> {
        let url = self.auth_url("/auth/v1/token?grant_type=password");
        let payload = json!({ "email": email, "password": password });

        self.send_json(
            || {
                self.http
                    .post(&url)
                    .header("apikey", &self.config.anon_key)
                    .header("Content-Type", "application/json")
                    .json(&payload)
            },
            false,
        )
        .await
    }

    pub async fn get_user(
        &self,
        access_token: &str,
    ) -> Result<SupabaseUser, (u16, SupabaseAuthError)> {
        let url = self.auth_url("/auth/v1/user");

        // GET is idempotent: allow one retry on 5xx / transient transport errors.
        self.send_json(
            || {
                self.http
                    .get(&url)
                    .header("apikey", &self.config.anon_key)
                    .header("Authorization", format!("Bearer {}", access_token))
            },
            true,
        )
        .await
    }

    pub async fn logout(&self, access_token: &str) -> Result<(), (u16, SupabaseAuthError)> {
        let url = self.auth_url("/auth/v1/logout");

        // POST logout is not idempotent by contract; do not retry.
        self.send_empty(
            || {
                self.http
                    .post(&url)
                    .header("apikey", &self.config.anon_key)
                    .header("Authorization", format!("Bearer {}", access_token))
                    .header("Content-Type", "application/json")
            },
            false,
        )
        .await
    }

    pub async fn refresh(
        &self,
        refresh_token: &str,
    ) -> Result<SupabaseSession, (u16, SupabaseAuthError)> {
        let url = self.auth_url("/auth/v1/token?grant_type=refresh_token");
        let payload = json!({ "refresh_token": refresh_token });

        // Refresh tokens may be rotated/one-time; never retry.
        self.send_json(
            || {
                self.http
                    .post(&url)
                    .header("apikey", &self.config.anon_key)
                    .header("Content-Type", "application/json")
                    .json(&payload)
            },
            false,
        )
        .await
    }
}
