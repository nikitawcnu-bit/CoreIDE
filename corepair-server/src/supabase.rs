use reqwest::Client;
use serde::Deserialize;
use serde_json::json;

#[derive(Clone, Debug)]
pub struct SupabaseConfig {
    pub url: String,
    pub anon_key: String,
}

impl SupabaseConfig {
    pub fn from_env() -> Option<Self> {
        let url = std::env::var("SUPABASE_URL").ok()?.trim().to_string();
        let anon_key = std::env::var("SUPABASE_ANON_KEY").ok()?.trim().to_string();
        if url.is_empty() || anon_key.is_empty() {
            return None;
        }
        Some(Self {
            url: url.trim_end_matches('/').to_string(),
            anon_key,
        })
    }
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
    #[serde(default)]
    #[allow(dead_code)]
    pub token_type: Option<String>,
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
    pub error: Option<String>,
    pub error_description: Option<String>,
    pub msg: Option<String>,
    pub message: Option<String>,
}

impl SupabaseAuthError {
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
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .unwrap_or_else(|_| Client::new());
        Self { config, http }
    }

    fn auth_url(&self, path: &str) -> String {
        format!("{}{}", self.config.url, path)
    }

    pub async fn sign_up(
        &self,
        email: &str,
        password: &str,
        display_name: &str,
    ) -> Result<SupabaseSession, (u16, SupabaseAuthError)> {
        let url = self.auth_url("/auth/v1/signup");
        let res = self
            .http
            .post(url)
            .header("apikey", &self.config.anon_key)
            .header("Content-Type", "application/json")
            .json(&json!({
                "email": email,
                "password": password,
                "data": { "display_name": display_name }
            }))
            .send()
            .await
            .map_err(|e| (500, SupabaseAuthError {
                error: Some("supabase_request_failed".to_string()),
                error_description: Some(e.to_string()),
                msg: None,
                message: None,
            }))?;
        let status = res.status().as_u16();
        let text = res.text().await.unwrap_or_default();
        if (200..300).contains(&status) {
            let session: SupabaseSession = serde_json::from_str(&text).map_err(|e| (500, SupabaseAuthError {
                error: Some("supabase_parse_error".to_string()),
                error_description: Some(format!("{}: {}", e, text)),
                msg: None,
                message: None,
            }))?;
            Ok(session)
        } else {
            let err: SupabaseAuthError = serde_json::from_str(&text).unwrap_or(SupabaseAuthError {
                error: Some("supabase_error".to_string()),
                error_description: Some(text),
                msg: None,
                message: None,
            });
            Err((status, err))
        }
    }

    pub async fn password_login(
        &self,
        email: &str,
        password: &str,
    ) -> Result<SupabaseSession, (u16, SupabaseAuthError)> {
        let url = self.auth_url("/auth/v1/token?grant_type=password");
        let res = self
            .http
            .post(url)
            .header("apikey", &self.config.anon_key)
            .header("Content-Type", "application/json")
            .json(&json!({ "email": email, "password": password }))
            .send()
            .await
            .map_err(|e| (500, SupabaseAuthError {
                error: Some("supabase_request_failed".to_string()),
                error_description: Some(e.to_string()),
                msg: None,
                message: None,
            }))?;
        let status = res.status().as_u16();
        let text = res.text().await.unwrap_or_default();
        if (200..300).contains(&status) {
            let session: SupabaseSession = serde_json::from_str(&text).map_err(|e| (500, SupabaseAuthError {
                error: Some("supabase_parse_error".to_string()),
                error_description: Some(format!("{}: {}", e, text)),
                msg: None,
                message: None,
            }))?;
            Ok(session)
        } else {
            let err: SupabaseAuthError = serde_json::from_str(&text).unwrap_or(SupabaseAuthError {
                error: Some("supabase_error".to_string()),
                error_description: Some(text),
                msg: None,
                message: None,
            });
            Err((status, err))
        }
    }

    pub async fn get_user(&self, access_token: &str) -> Result<SupabaseUser, (u16, SupabaseAuthError)> {
        let url = self.auth_url("/auth/v1/user");
        let res = self
            .http
            .get(url)
            .header("apikey", &self.config.anon_key)
            .header("Authorization", format!("Bearer {}", access_token))
            .send()
            .await
            .map_err(|e| (500, SupabaseAuthError {
                error: Some("supabase_request_failed".to_string()),
                error_description: Some(e.to_string()),
                msg: None,
                message: None,
            }))?;
        let status = res.status().as_u16();
        let text = res.text().await.unwrap_or_default();
        if (200..300).contains(&status) {
            let user: SupabaseUser = serde_json::from_str(&text).map_err(|e| (500, SupabaseAuthError {
                error: Some("supabase_parse_error".to_string()),
                error_description: Some(format!("{}: {}", e, text)),
                msg: None,
                message: None,
            }))?;
            Ok(user)
        } else {
            let err: SupabaseAuthError = serde_json::from_str(&text).unwrap_or(SupabaseAuthError {
                error: Some("supabase_error".to_string()),
                error_description: Some(text),
                msg: None,
                message: None,
            });
            Err((status, err))
        }
    }

    pub async fn logout(&self, access_token: &str) -> Result<(), (u16, SupabaseAuthError)> {
        let url = self.auth_url("/auth/v1/logout");
        let res = self
            .http
            .post(url)
            .header("apikey", &self.config.anon_key)
            .header("Authorization", format!("Bearer {}", access_token))
            .header("Content-Type", "application/json")
            .send()
            .await
            .map_err(|e| (500, SupabaseAuthError {
                error: Some("supabase_request_failed".to_string()),
                error_description: Some(e.to_string()),
                msg: None,
                message: None,
            }))?;
        let status = res.status().as_u16();
        if (200..300).contains(&status) || status == 204 {
            return Ok(());
        }
        let text = res.text().await.unwrap_or_default();
        let err: SupabaseAuthError = serde_json::from_str(&text).unwrap_or(SupabaseAuthError {
            error: Some("supabase_error".to_string()),
            error_description: Some(text),
            msg: None,
            message: None,
        });
        Err((status, err))
    }

    pub async fn refresh(&self, refresh_token: &str) -> Result<SupabaseSession, (u16, SupabaseAuthError)> {
        let url = self.auth_url("/auth/v1/token?grant_type=refresh_token");
        let res = self
            .http
            .post(url)
            .header("apikey", &self.config.anon_key)
            .header("Content-Type", "application/json")
            .json(&json!({ "refresh_token": refresh_token }))
            .send()
            .await
            .map_err(|e| (500, SupabaseAuthError {
                error: Some("supabase_request_failed".to_string()),
                error_description: Some(e.to_string()),
                msg: None,
                message: None,
            }))?;
        let status = res.status().as_u16();
        let text = res.text().await.unwrap_or_default();
        if (200..300).contains(&status) {
            let session: SupabaseSession = serde_json::from_str(&text).map_err(|e| (500, SupabaseAuthError {
                error: Some("supabase_parse_error".to_string()),
                error_description: Some(format!("{}: {}", e, text)),
                msg: None,
                message: None,
            }))?;
            Ok(session)
        } else {
            let err: SupabaseAuthError = serde_json::from_str(&text).unwrap_or(SupabaseAuthError {
                error: Some("supabase_error".to_string()),
                error_description: Some(text),
                msg: None,
                message: None,
            });
            Err((status, err))
        }
    }
}
