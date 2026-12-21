use chrono::{Duration, Utc};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::models::{AgentDevice, DeviceCodeResponse, User};
use crate::supabase::{SupabaseClient, SupabaseConfig};

#[derive(Debug, Clone)]
pub struct Session {
    pub user_id: Uuid,
}

#[derive(Debug, Clone)]
#[allow(dead_code)] // Fields are part of the target pairing flow; stub does not use all of them yet.
pub struct PendingDeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub device_name: String,
    pub platform: String,
    pub expires_at: chrono::DateTime<Utc>,
}

#[derive(Debug, Default)]
pub struct InnerState {
    pub users: HashMap<Uuid, User>,
    pub users_by_email: HashMap<String, Uuid>,
    pub passwords: HashMap<Uuid, String>, // stub only: plaintext in-memory
    pub sessions: HashMap<String, Session>,
    pub pending_device_codes: HashMap<String, PendingDeviceCode>, // key: user_code
    pub agents: HashMap<Uuid, AgentDevice>,
}

#[derive(Clone, Default)]
pub struct AppState {
    pub inner: Arc<RwLock<InnerState>>,
    pub supabase: Option<SupabaseClient>,
}

impl AppState {
    pub fn new() -> Self {
        let supabase = SupabaseConfig::from_env().map(SupabaseClient::new);
        Self {
            inner: Arc::new(RwLock::new(InnerState::default())),
            supabase,
        }
    }

    pub fn auth_mode(&self) -> &'static str {
        if self.supabase.is_some() { "supabase" } else { "local" }
    }

    pub fn supabase_configured(&self) -> bool {
        self.supabase.is_some()
    }

    pub async fn register_user(
        &self,
        email: String,
        password: String,
        display_name: String,
    ) -> Result<(User, String), String> {
        let mut state = self.inner.write().await;
        let email_key = email.to_lowercase();
        if state.users_by_email.contains_key(&email_key) {
            return Err("user_already_exists".to_string());
        }

        let user = User {
            id: Uuid::new_v4(),
            email,
            display_name,
            created_at: Utc::now(),
        };
        let token = format!("cp_sess_{}", Uuid::new_v4().simple());

        state.users_by_email.insert(email_key, user.id);
        state.passwords.insert(user.id, password);
        state.sessions.insert(token.clone(), Session { user_id: user.id });
        state.users.insert(user.id, user.clone());

        Ok((user, token))
    }

    pub async fn login_user(&self, email: &str, password: &str) -> Result<(User, String), String> {
        let mut state = self.inner.write().await;
        let email_key = email.to_lowercase();
        let user_id = state
            .users_by_email
            .get(&email_key)
            .copied()
            .ok_or_else(|| "invalid_credentials".to_string())?;

        let stored = state
            .passwords
            .get(&user_id)
            .cloned()
            .ok_or_else(|| "invalid_credentials".to_string())?;
        if stored != password {
            return Err("invalid_credentials".to_string());
        }

        let user = state
            .users
            .get(&user_id)
            .cloned()
            .ok_or_else(|| "user_not_found".to_string())?;

        let token = format!("cp_sess_{}", Uuid::new_v4().simple());
        state.sessions.insert(token.clone(), Session { user_id });

        Ok((user, token))
    }

    pub async fn user_by_token(&self, token: &str) -> Option<User> {
        let state = self.inner.read().await;
        let session = state.sessions.get(token)?;
        state.users.get(&session.user_id).cloned()
    }

    pub async fn create_device_code(&self, device_name: String, platform: String) -> DeviceCodeResponse {
        let mut state = self.inner.write().await;
        let device_code = format!("dc_{}", Uuid::new_v4().simple());
        let user_code = generate_user_code();
        let expires_at = Utc::now() + Duration::minutes(10);

        state.pending_device_codes.insert(
            user_code.clone(),
            PendingDeviceCode {
                device_code: device_code.clone(),
                user_code: user_code.clone(),
                device_name,
                platform,
                expires_at,
            },
        );

        DeviceCodeResponse {
            device_code,
            user_code,
            verification_uri: "https://pair.coreide.local/device".to_string(),
            expires_in_seconds: 600,
            interval_seconds: 5,
        }
    }

    pub async fn confirm_device_code(
        &self,
        user_code: &str,
        device_name_override: Option<String>,
        platform_override: Option<String>,
    ) -> Result<(AgentDevice, String), String> {
        let mut state = self.inner.write().await;
        let key = user_code.trim().to_uppercase();
        let pending = state
            .pending_device_codes
            .get(&key)
            .cloned()
            .ok_or_else(|| "device_code_not_found".to_string())?;

        if pending.expires_at < Utc::now() {
            state.pending_device_codes.remove(&key);
            return Err("device_code_expired".to_string());
        }

        let now = Utc::now();
        let agent = AgentDevice {
            id: Uuid::new_v4(),
            name: device_name_override.unwrap_or(pending.device_name),
            platform: platform_override.unwrap_or(pending.platform),
            paired_at: now,
            last_seen_at: now,
            status: "paired".to_string(),
        };

        let access_token = format!("cp_agent_{}", Uuid::new_v4().simple());
        state.agents.insert(agent.id, agent.clone());
        state.pending_device_codes.remove(&key);

        Ok((agent, access_token))
    }

    pub async fn list_agents(&self) -> Vec<AgentDevice> {
        let state = self.inner.read().await;
        let mut agents: Vec<AgentDevice> = state.agents.values().cloned().collect();
        agents.sort_by(|a, b| b.paired_at.cmp(&a.paired_at));
        agents
    }
}

fn generate_user_code() -> String {
    // Stub: readable code format XXXX-XXXX using UUID bytes.
    let raw = Uuid::new_v4().simple().to_string().to_uppercase();
    format!("{}-{}", &raw[0..4], &raw[4..8])
}
