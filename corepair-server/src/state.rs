use chrono::{DateTime, Duration, Utc};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::models::{AgentDevice, DeviceCodeResponse, User};
use crate::supabase::{SupabaseClient, SupabaseConfig};

const DEVICE_CODE_TTL_MINUTES: i64 = 10;
const DEVICE_CODE_INTERVAL_SECONDS: u64 = 5;
const ONLINE_WINDOW_SECONDS: i64 = 90;

#[derive(Debug, Clone)]
pub struct Session {
    pub user_id: Uuid,
    #[allow(dead_code)]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct PendingDeviceCode {
    pub device_code: String,
    #[allow(dead_code)]
    pub user_code: String,
    pub device_name: String,
    pub platform: String,
    pub client_version: Option<String>,
    pub capabilities: Option<Vec<String>>,
    #[allow(dead_code)]
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub confirmed: bool,
    pub confirmed_agent_id: Option<Uuid>,
    pub confirmed_access_token: Option<String>,
}

#[derive(Debug, Clone)]
pub struct AgentRecord {
    pub device: AgentDevice,
    pub access_token: String,
}

#[derive(Debug)]
pub struct InnerState {
    pub users: HashMap<Uuid, User>,
    pub users_by_email: HashMap<String, Uuid>,
    pub passwords: HashMap<Uuid, String>, // stub only: plaintext in-memory
    pub sessions: HashMap<String, Session>,
    pub pending_device_codes: HashMap<String, PendingDeviceCode>, // key: normalized user_code
    pub device_code_index: HashMap<String, String>,              // device_code -> user_code key
    pub agents: HashMap<Uuid, AgentRecord>,
    pub agent_tokens: HashMap<String, Uuid>, // agent access token -> agent id
}

impl Default for InnerState {
    fn default() -> Self {
        Self {
            users: HashMap::new(),
            users_by_email: HashMap::new(),
            passwords: HashMap::new(),
            sessions: HashMap::new(),
            pending_device_codes: HashMap::new(),
            device_code_index: HashMap::new(),
            agents: HashMap::new(),
            agent_tokens: HashMap::new(),
        }
    }
}

#[derive(Clone)]
pub struct AppState {
    pub inner: Arc<RwLock<InnerState>>,
    pub supabase: Option<SupabaseClient>,
    pub started_at: Instant,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct PairPollResult {
    pub status: String,
    pub agent: Option<AgentDevice>,
    pub access_token: Option<String>,
    pub retry_in_seconds: Option<u64>,
}

impl AppState {
    pub fn new() -> Self {
        let supabase = SupabaseConfig::from_env().map(SupabaseClient::new);
        Self {
            inner: Arc::new(RwLock::new(InnerState::default())),
            supabase,
            started_at: Instant::now(),
        }
    }

    pub fn auth_mode(&self) -> &'static str {
        if self.supabase.is_some() {
            "supabase"
        } else {
            "local"
        }
    }

    pub fn supabase_configured(&self) -> bool {
        self.supabase.is_some()
    }

    pub fn uptime_seconds(&self) -> u64 {
        self.started_at.elapsed().as_secs()
    }

    pub async fn register_user(
        &self,
        email: String,
        password: String,
        display_name: String,
    ) -> Result<(User, String), String> {
        let mut state = self.inner.write().await;
        let email_key = normalize_email(&email);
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
        state.sessions.insert(
            token.clone(),
            Session {
                user_id: user.id,
                created_at: Utc::now(),
            },
        );
        state.users.insert(user.id, user.clone());

        Ok((user, token))
    }

    pub async fn login_user(&self, email: &str, password: &str) -> Result<(User, String), String> {
        let mut state = self.inner.write().await;
        let email_key = normalize_email(email);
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
        state.sessions.insert(
            token.clone(),
            Session {
                user_id,
                created_at: Utc::now(),
            },
        );

        Ok((user, token))
    }

    pub async fn user_by_token(&self, token: &str) -> Option<User> {
        let state = self.inner.read().await;
        let session = state.sessions.get(token)?;
        state.users.get(&session.user_id).cloned()
    }

    pub async fn revoke_local_session(&self, token: &str) -> bool {
        let mut state = self.inner.write().await;
        state.sessions.remove(token).is_some()
    }

    pub async fn create_device_code(
        &self,
        device_name: String,
        platform: String,
        client_version: Option<String>,
        capabilities: Option<Vec<String>>,
    ) -> DeviceCodeResponse {
        let mut state = self.inner.write().await;
        cleanup_expired_codes(&mut state);

        let device_name = normalize_device_name(&device_name);
        let platform = normalize_platform(&platform);
        let client_version = clean_opt(client_version, 64);
        let capabilities = clean_caps(capabilities, 32, 64);

        let device_code = format!("dc_{}", Uuid::new_v4().simple());
        let user_code = generate_user_code(&state);
        let user_code_key = normalize_user_code(&user_code);
        let now = Utc::now();
        let expires_at = now + Duration::minutes(DEVICE_CODE_TTL_MINUTES);

        state.pending_device_codes.insert(
            user_code_key.clone(),
            PendingDeviceCode {
                device_code: device_code.clone(),
                user_code: user_code.clone(),
                device_name,
                platform,
                client_version,
                capabilities,
                created_at: now,
                expires_at,
                confirmed: false,
                confirmed_agent_id: None,
                confirmed_access_token: None,
            },
        );
        state
            .device_code_index
            .insert(device_code.clone(), user_code_key);

        DeviceCodeResponse {
            device_code,
            user_code,
            verification_uri: "https://pair.coreide.local/device".to_string(),
            expires_in_seconds: (DEVICE_CODE_TTL_MINUTES * 60) as u64,
            interval_seconds: DEVICE_CODE_INTERVAL_SECONDS,
        }
    }

    pub async fn confirm_device_code(
        &self,
        user_code: &str,
        device_name_override: Option<String>,
        platform_override: Option<String>,
    ) -> Result<(AgentDevice, String), String> {
        let mut state = self.inner.write().await;
        cleanup_expired_codes(&mut state);

        let key = normalize_user_code(user_code);
        let pending = state
            .pending_device_codes
            .get(&key)
            .cloned()
            .ok_or_else(|| "device_code_not_found".to_string())?;

        if pending.expires_at < Utc::now() {
            let dc = pending.device_code.clone();
            state.pending_device_codes.remove(&key);
            state.device_code_index.remove(&dc);
            return Err("device_code_expired".to_string());
        }

        if pending.confirmed {
            if let (Some(agent_id), Some(token)) = (
                pending.confirmed_agent_id,
                pending.confirmed_access_token.clone(),
            ) {
                if let Some(record) = state.agents.get(&agent_id) {
                    return Ok((record.device.clone(), token));
                }
            }
        }

        let now = Utc::now();
        let name = device_name_override
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or(pending.device_name.clone());
        let platform = platform_override
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or(pending.platform.clone());

        let agent = AgentDevice {
            id: Uuid::new_v4(),
            name,
            platform,
            paired_at: now,
            last_seen_at: now,
            status: "paired".to_string(),
            last_heartbeat_at: Some(now),
            client_version: pending.client_version.clone(),
            capabilities: pending.capabilities.clone(),
        };

        let access_token = format!("cp_agent_{}", Uuid::new_v4().simple());
        let record = AgentRecord {
            device: agent.clone(),
            access_token: access_token.clone(),
        };

        state.agent_tokens.insert(access_token.clone(), agent.id);
        state.agents.insert(agent.id, record);

        if let Some(entry) = state.pending_device_codes.get_mut(&key) {
            entry.confirmed = true;
            entry.confirmed_agent_id = Some(agent.id);
            entry.confirmed_access_token = Some(access_token.clone());
            entry.device_name = agent.name.clone();
            entry.platform = agent.platform.clone();
        }

        Ok((agent, access_token))
    }

    pub async fn poll_device_code(&self, device_code: &str) -> Result<PairPollResult, String> {
        let mut state = self.inner.write().await;
        cleanup_expired_codes(&mut state);

        let device_code = device_code.trim().to_string();
        if device_code.is_empty() {
            return Err("invalid_device_code".to_string());
        }

        let Some(user_code_key) = state.device_code_index.get(&device_code).cloned() else {
            return Err("device_code_not_found".to_string());
        };

        let Some(pending) = state.pending_device_codes.get(&user_code_key).cloned() else {
            state.device_code_index.remove(&device_code);
            return Err("device_code_not_found".to_string());
        };

        if pending.expires_at < Utc::now() {
            state.pending_device_codes.remove(&user_code_key);
            state.device_code_index.remove(&device_code);
            return Err("device_code_expired".to_string());
        }

        if pending.confirmed {
            let agent = pending
                .confirmed_agent_id
                .and_then(|id| state.agents.get(&id).map(|r| r.device.clone()));
            return Ok(PairPollResult {
                status: "confirmed".to_string(),
                agent,
                access_token: pending.confirmed_access_token.clone(),
                retry_in_seconds: None,
            });
        }

        Ok(PairPollResult {
            status: "pending".to_string(),
            agent: None,
            access_token: None,
            retry_in_seconds: Some(DEVICE_CODE_INTERVAL_SECONDS),
        })
    }

    pub async fn list_agents(&self) -> Vec<AgentDevice> {
        let mut state = self.inner.write().await;
        refresh_agent_online_flags(&mut state);
        let mut agents: Vec<AgentDevice> = state
            .agents
            .values()
            .map(|r| r.device.clone())
            .collect();
        agents.sort_by(|a, b| b.paired_at.cmp(&a.paired_at));
        agents
    }

    pub async fn get_agent(&self, agent_id: Uuid) -> Option<AgentDevice> {
        let mut state = self.inner.write().await;
        refresh_agent_online_flags(&mut state);
        state.agents.get(&agent_id).map(|r| r.device.clone())
    }

    #[allow(dead_code)]
    pub async fn get_agent_by_token(&self, token: &str) -> Option<AgentDevice> {
        let mut state = self.inner.write().await;
        refresh_agent_online_flags(&mut state);
        let id = state.agent_tokens.get(token).copied()?;
        state.agents.get(&id).map(|r| r.device.clone())
    }

    pub async fn heartbeat_agent(
        &self,
        token: &str,
        status: Option<String>,
        client_version: Option<String>,
        capabilities: Option<Vec<String>>,
    ) -> Result<AgentDevice, String> {
        let mut state = self.inner.write().await;
        let agent_id = state
            .agent_tokens
            .get(token)
            .copied()
            .ok_or_else(|| "invalid_agent_token".to_string())?;

        let record = state
            .agents
            .get_mut(&agent_id)
            .ok_or_else(|| "agent_not_found".to_string())?;

        let now = Utc::now();
        record.device.last_seen_at = now;
        record.device.last_heartbeat_at = Some(now);
        record.device.status =
            sanitize_status(status.as_deref()).unwrap_or_else(|| "online".to_string());
        if let Some(version) = clean_opt(client_version, 64) {
            record.device.client_version = Some(version);
        }
        if let Some(caps) = clean_caps(capabilities, 32, 64) {
            record.device.capabilities = Some(caps);
        }

        Ok(record.device.clone())
    }

    pub async fn revoke_agent(&self, agent_id: Uuid) -> Result<Uuid, String> {
        let mut state = self.inner.write().await;
        let Some(record) = state.agents.remove(&agent_id) else {
            return Err("agent_not_found".to_string());
        };
        state.agent_tokens.remove(&record.access_token);

        // Remove pending mappings pointing to this agent.
        for pending in state.pending_device_codes.values_mut() {
            if pending.confirmed_agent_id == Some(agent_id) {
                pending.confirmed_agent_id = None;
                pending.confirmed_access_token = None;
                pending.confirmed = false;
            }
        }
        Ok(agent_id)
    }

    pub async fn stats(&self) -> crate::models::ServerStats {
        let mut state = self.inner.write().await;
        cleanup_expired_codes(&mut state);
        refresh_agent_online_flags(&mut state);

        let agents_total = state.agents.len();
        let agents_online = state
            .agents
            .values()
            .filter(|r| r.device.status == "online" || r.device.status == "paired")
            .filter(|r| is_recent(r.device.last_seen_at))
            .count();

        crate::models::ServerStats {
            users: state.users.len(),
            sessions: state.sessions.len(),
            pending_device_codes: state.pending_device_codes.len(),
            agents_total,
            agents_online,
        }
    }
}

fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

fn normalize_user_code(code: &str) -> String {
    code.trim().to_uppercase()
}

fn normalize_device_name(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return "CorePair Device".to_string();
    }
    truncate_chars(trimmed, 80)
}

fn normalize_platform(platform: &str) -> String {
    let trimmed = platform.trim().to_lowercase();
    if trimmed.is_empty() {
        return "unknown".to_string();
    }
    let cleaned: String = trimmed
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        .collect();
    let cleaned = if cleaned.is_empty() {
        "unknown".to_string()
    } else {
        cleaned
    };
    truncate_chars(&cleaned, 40)
}

fn clean_opt(value: Option<String>, max_chars: usize) -> Option<String> {
    let cleaned = value?.trim().to_string();
    if cleaned.is_empty() {
        return None;
    }
    Some(truncate_chars(&cleaned, max_chars))
}

fn clean_caps(value: Option<Vec<String>>, max_items: usize, max_chars: usize) -> Option<Vec<String>> {
    let items = value?;
    let mut out: Vec<String> = Vec::new();
    for item in items {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            continue;
        }
        out.push(truncate_chars(trimmed, max_chars));
        if out.len() >= max_items {
            break;
        }
    }
    if out.is_empty() { None } else { Some(out) }
}

fn truncate_chars(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_string();
    }
    value.chars().take(max_chars).collect()
}

fn sanitize_status(status: Option<&str>) -> Option<String> {
    let raw = status?.trim().to_lowercase();
    if raw.is_empty() {
        return None;
    }
    let allowed = matches!(
        raw.as_str(),
        "online" | "offline" | "paired" | "busy" | "idle"
    );
    if allowed {
        Some(raw)
    } else {
        Some("online".to_string())
    }
}

fn is_recent(ts: DateTime<Utc>) -> bool {
    ts + Duration::seconds(ONLINE_WINDOW_SECONDS) >= Utc::now()
}

fn refresh_agent_online_flags(state: &mut InnerState) {
    let now = Utc::now();
    for record in state.agents.values_mut() {
        let recent = record.device.last_seen_at + Duration::seconds(ONLINE_WINDOW_SECONDS) >= now;
        if !recent && record.device.status != "revoked" {
            record.device.status = "offline".to_string();
        }
    }
}

fn cleanup_expired_codes(state: &mut InnerState) {
    let now = Utc::now();
    let expired_keys: Vec<String> = state
        .pending_device_codes
        .iter()
        .filter_map(|(k, v)| {
            // Remove expired codes (both confirmed and unconfirmed) to avoid memory growth.
            // Confirmed agent records are stored separately and are not affected.
            if v.expires_at < now {
                Some(k.clone())
            } else {
                None
            }
        })
        .collect();

    for key in expired_keys {
        if let Some(pending) = state.pending_device_codes.remove(&key) {
            state.device_code_index.remove(&pending.device_code);
        }
    }
}

fn generate_user_code(state: &InnerState) -> String {
    // Readable code format XXXX-XXXX, avoid collisions with active codes.
    for _ in 0..20 {
        let raw = Uuid::new_v4().simple().to_string().to_uppercase();
        let code = format!("{}-{}", &raw[0..4], &raw[4..8]);
        if !state.pending_device_codes.contains_key(&code) {
            return code;
        }
    }
    // Fallback (extremely unlikely)
    let raw = Uuid::new_v4().simple().to_string().to_uppercase();
    format!("{}-{}", &raw[0..4], &raw[4..8])
}
