use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub version: String,
    pub time: DateTime<Utc>,
    pub uptime_seconds: u64,
    pub auth_mode: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct VersionResponse {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct InfoResponse {
    pub name: String,
    pub version: String,
    pub time: DateTime<Utc>,
    pub uptime_seconds: u64,
    pub auth_mode: String,
    pub supabase_configured: bool,
    pub endpoints: InfoEndpoints,
    pub mcp: McpInfo,
    pub stats: ServerStats,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct InfoEndpoints {
    pub health: String,
    pub version: String,
    pub info: String,
    pub mcp: String,
    pub ws: String,
    pub mobile: String,
    pub auth_config: String,
    pub auth_register: String,
    pub auth_login: String,
    pub auth_me: String,
    pub auth_logout: String,
    pub auth_refresh: String,
    pub pair_device_code: String,
    pub pair_confirm: String,
    pub pair_poll: String,
    pub agents: String,
    pub agents_heartbeat: String,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct McpInfo {
    pub endpoint: String,
    pub protocol_version: String,
    pub methods: Vec<String>,
    pub tools: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ServerStats {
    pub users: usize,
    pub sessions: usize,
    pub pending_device_codes: usize,
    pub agents_total: usize,
    pub agents_online: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AuthResponse {
    pub token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_in: Option<i64>,
    pub user: UserPublic,
    pub mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPublic {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
}

impl From<User> for UserPublic {
    fn from(value: User) -> Self {
        Self {
            id: value.id,
            email: value.email,
            display_name: value.display_name,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    #[serde(default)]
    pub display_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

#[derive(Debug, Serialize)]
pub struct AuthConfigResponse {
    pub mode: String,
    pub supabase_configured: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supabase_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LogoutResponse {
    pub ok: bool,
    pub mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentDevice {
    pub id: Uuid,
    pub name: String,
    pub platform: String,
    pub paired_at: DateTime<Utc>,
    pub last_seen_at: DateTime<Utc>,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_heartbeat_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct DeviceCodeRequest {
    pub device_name: String,
    pub platform: String,
    #[serde(default)]
    pub client_version: Option<String>,
    #[serde(default)]
    pub capabilities: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceCodeResponse {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in_seconds: u64,
    pub interval_seconds: u64,
}

#[derive(Debug, Deserialize)]
pub struct PairConfirmRequest {
    pub user_code: String,
    #[serde(default)]
    pub device_name: Option<String>,
    #[serde(default)]
    pub platform: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PairConfirmResponse {
    pub paired: bool,
    pub agent: AgentDevice,
    pub access_token: String,
}

#[derive(Debug, Deserialize)]
pub struct PairPollRequest {
    pub device_code: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PairPollResponse {
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<AgentDevice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_in_seconds: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct AgentHeartbeatRequest {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub client_version: Option<String>,
    #[serde(default)]
    pub capabilities: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentHeartbeatResponse {
    pub ok: bool,
    pub agent: AgentDevice,
    pub server_time: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct AgentsResponse {
    pub agents: Vec<AgentDevice>,
}

#[derive(Debug, Serialize)]
pub struct AgentResponse {
    pub agent: AgentDevice,
}

#[derive(Debug, Serialize)]
pub struct DeleteAgentResponse {
    pub ok: bool,
    pub deleted_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
}
