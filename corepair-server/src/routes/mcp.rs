use axum::extract::State;
use axum::Json;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tracing::debug;
use uuid::Uuid;

use crate::routes::util::AppJson;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct RpcRequest {
    #[serde(default)]
    #[allow(dead_code)]
    pub jsonrpc: Option<String>,
    #[serde(default)]
    pub id: Option<Value>,
    pub method: String,
    #[serde(default)]
    pub params: Option<Value>,
}

#[derive(Debug, Serialize)]
pub struct RpcError {
    pub code: i64,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

#[derive(Debug, Serialize)]
pub struct RpcResponse {
    pub jsonrpc: String,
    pub id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<RpcError>,
}

impl RpcResponse {
    fn success(id: Value, result: Value) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(result),
            error: None,
        }
    }

    fn failure(id: Value, code: i64, message: impl Into<String>, data: Option<Value>) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result: None,
            error: Some(RpcError {
                code,
                message: message.into(),
                data,
            }),
        }
    }
}

pub async fn handle_mcp(
    State(state): State<AppState>,
    AppJson(req): AppJson<RpcRequest>,
) -> Json<RpcResponse> {
    let id = req.id.clone().unwrap_or(Value::Null);
    let method = req.method.as_str();

    // JSON-RPC notifications (no id) are acknowledged with a null-id success payload.
    // This keeps the endpoint simple for curl/mobile clients while remaining tolerant.
    let is_notification = req.id.is_none();
    debug!("mcp.request method={} notification={}", method, is_notification);

    let response = match method {
        "initialize" => RpcResponse::success(
            id,
            json!({
                "protocolVersion": "2024-11-05",
                "serverInfo": {
                    "name": "corepair-server",
                    "version": env!("CARGO_PKG_VERSION")
                },
                "capabilities": {
                    "tools": { "listChanged": false }
                }
            }),
        ),
        "notifications/initialized" => RpcResponse::success(id, json!({ "ok": true })),
        "ping" => RpcResponse::success(
            id,
            json!({ "ok": true, "pong": true, "time": Utc::now() }),
        ),
        "tools/list" => RpcResponse::success(id, tools_list()),
        "tools/call" => handle_tools_call(id.clone(), req.params.clone(), &state).await,
        _ => {
            if is_notification {
                RpcResponse::success(Value::Null, json!({ "ok": true, "ignored": method }))
            } else {
                RpcResponse::failure(id, -32601, format!("Method not found: {}", method), None)
            }
        }
    };

    Json(response)
}

fn tools_list() -> Value {
    json!({
        "tools": [
            {
                "name": "ping",
                "description": "Health-check tool. Returns pong and server time.",
                "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
            },
            {
                "name": "get_server_info",
                "description": "Returns CorePair server information (name, version, time, endpoints).",
                "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
            },
            {
                "name": "server_status",
                "description": "Returns server health, auth mode, uptime and in-memory stats.",
                "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
            },
            {
                "name": "list_agents",
                "description": "Returns the list of paired agents/devices from in-memory state.",
                "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
            },
            {
                "name": "get_agent",
                "description": "Returns a single paired agent by id.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "agent_id": { "type": "string", "description": "Agent UUID" }
                    },
                    "required": ["agent_id"],
                    "additionalProperties": false
                }
            },
            {
                "name": "create_pair_code",
                "description": "Creates a device pairing code for a client device.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "device_name": { "type": "string", "description": "Human-readable device name" },
                        "platform": { "type": "string", "description": "Platform name (windows/linux/android/ios/web)" },
                        "client_version": { "type": "string", "description": "Optional client version" },
                        "capabilities": {
                            "type": "array",
                            "items": { "type": "string" },
                            "description": "Optional client capabilities"
                        }
                    },
                    "required": ["device_name", "platform"],
                    "additionalProperties": false
                }
            },
            {
                "name": "get_pair_status",
                "description": "Polls pairing status by device_code.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "device_code": { "type": "string", "description": "Device code returned by create_pair_code" }
                    },
                    "required": ["device_code"],
                    "additionalProperties": false
                }
            },
            {
                "name": "revoke_agent",
                "description": "Revokes/deletes a paired agent by id.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "agent_id": { "type": "string", "description": "Agent UUID" }
                    },
                    "required": ["agent_id"],
                    "additionalProperties": false
                }
            }
        ]
    })
}

async fn handle_tools_call(id: Value, params: Option<Value>, state: &AppState) -> RpcResponse {
    let params = params.unwrap_or_else(|| json!({}));
    let tool_name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let empty_args = json!({});
    let arguments = params.get("arguments").unwrap_or(&empty_args);

    match tool_name {
        "ping" => RpcResponse::success(
            id,
            tool_result(json!({
                "pong": true,
                "time": Utc::now(),
                "service": "corepair-server"
            })),
        ),
        "get_server_info" => RpcResponse::success(
            id,
            tool_result(json!({
                "name": "corepair-server",
                "version": env!("CARGO_PKG_VERSION"),
                "time": Utc::now(),
                "auth_mode": state.auth_mode(),
                "mcp": {
                    "endpoint": "/mcp",
                    "protocolVersion": "2024-11-05",
                    "methods": ["initialize", "ping", "tools/list", "tools/call", "notifications/initialized"]
                },
                "endpoints": {
                    "health": "/health",
                    "version": "/version",
                    "info": "/info",
                    "ws": "/ws",
                    "mobile": "/mobile",
                    "pair_device_code": "/api/v1/pair/device-code",
                    "pair_confirm": "/api/v1/pair/confirm",
                    "pair_poll": "/api/v1/pair/poll",
                    "agents": "/api/v1/agents"
                }
            })),
        ),
        "server_status" => {
            let stats = state.stats().await;
            RpcResponse::success(
                id,
                tool_result(json!({
                    "status": "ok",
                    "time": Utc::now(),
                    "uptime_seconds": state.uptime_seconds(),
                    "auth_mode": state.auth_mode(),
                    "supabase_configured": state.supabase_configured(),
                    "stats": stats
                })),
            )
        }
        "list_agents" => {
            let agents = state.list_agents().await;
            RpcResponse::success(
                id,
                tool_result(json!({
                    "count": agents.len(),
                    "agents": agents
                })),
            )
        }
        "get_agent" => {
            let Some(agent_id) = parse_uuid_arg(arguments, "agent_id") else {
                return tool_error(id, "invalid_argument", "agent_id must be a valid UUID");
            };
            match state.get_agent(agent_id).await {
                Some(agent) => RpcResponse::success(id, tool_result(json!({ "agent": agent }))),
                None => tool_error(id, "agent_not_found", "Agent was not found"),
            }
        }
        "create_pair_code" => {
            let Some(device_name) = required_string_arg(arguments, "device_name") else {
                return tool_error(id, "invalid_argument", "device_name is required");
            };
            let Some(platform) = required_string_arg(arguments, "platform") else {
                return tool_error(id, "invalid_argument", "platform is required");
            };
            if let Err(msg) = validate_name(&device_name, "device_name", 80) {
                return tool_error(id, "invalid_argument", &msg);
            }
            if let Err(msg) = validate_platform(&platform) {
                return tool_error(id, "invalid_argument", &msg);
            }
            let platform = platform.trim().to_lowercase();
            let client_version = optional_string_arg(arguments, "client_version").map(|v| truncate_chars(&v, 64));
            let capabilities = optional_string_array_arg(arguments, "capabilities", 32, 64);
            let pair = state
                .create_device_code(device_name, platform, client_version, capabilities)
                .await;
            RpcResponse::success(id, tool_result(json!(pair)))
        }
        "get_pair_status" => {
            let Some(device_code) = required_string_arg(arguments, "device_code") else {
                return tool_error(id, "invalid_argument", "device_code is required");
            };
            match state.poll_device_code(&device_code).await {
                Ok(result) => RpcResponse::success(
                    id,
                    tool_result(json!({
                        "status": result.status,
                        "agent": result.agent,
                        "access_token": result.access_token,
                        "retry_in_seconds": result.retry_in_seconds
                    })),
                ),
                Err(code) => tool_error(id, &code, pair_status_error_message(&code)),
            }
        }
        "revoke_agent" => {
            let Some(agent_id) = parse_uuid_arg(arguments, "agent_id") else {
                return tool_error(id, "invalid_argument", "agent_id must be a valid UUID");
            };
            match state.revoke_agent(agent_id).await {
                Ok(deleted_id) => RpcResponse::success(
                    id,
                    tool_result(json!({ "ok": true, "deleted_id": deleted_id })),
                ),
                Err(code) => tool_error(id, &code, "Failed to revoke agent"),
            }
        }
        "" => RpcResponse::failure(id, -32602, "Missing tool name (params.name)", None),
        _ => RpcResponse::failure(
            id,
            -32602,
            format!("Unknown tool: {}", tool_name),
            Some(json!({ "available": [
                "ping",
                "get_server_info",
                "server_status",
                "list_agents",
                "get_agent",
                "create_pair_code",
                "get_pair_status",
                "revoke_agent"
            ] })),
        ),
    }
}

fn required_string_arg(args: &Value, key: &str) -> Option<String> {
    args.get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn optional_string_arg(args: &Value, key: &str) -> Option<String> {
    args.get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn optional_string_array_arg(args: &Value, key: &str, max_items: usize, max_chars: usize) -> Option<Vec<String>> {
    let arr = args.get(key)?.as_array()?;
    let mut out: Vec<String> = Vec::new();
    for item in arr {
        let Some(s) = item.as_str() else { continue; };
        let trimmed = s.trim();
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

fn parse_uuid_arg(args: &Value, key: &str) -> Option<Uuid> {
    let raw = required_string_arg(args, key)?;
    Uuid::parse_str(&raw).ok()
}

fn validate_name(value: &str, field: &str, max_chars: usize) -> Result<(), String> {
    if value.trim().is_empty() {
        return Err(format!("{} is required", field));
    }
    if value.chars().count() > max_chars {
        return Err(format!("{} is too long (max {} chars)", field, max_chars));
    }
    Ok(())
}

fn validate_platform(value: &str) -> Result<(), String> {
    let p = value.trim();
    if p.is_empty() {
        return Err("platform is required".to_string());
    }
    if p.chars().count() > 40 {
        return Err("platform is too long (max 40 chars)".to_string());
    }
    if !p.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')) {
        return Err("platform contains invalid characters".to_string());
    }
    Ok(())
}

fn truncate_chars(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_string();
    }
    value.chars().take(max_chars).collect()
}

fn pair_status_error_message(code: &str) -> &'static str {
    match code {
        "device_code_not_found" => "Device code was not found",
        "device_code_expired" => "Device code has expired",
        "invalid_device_code" => "device_code is required",
        _ => "Failed to get pair status",
    }
}

fn tool_result(payload: Value) -> Value {
    let text = serde_json::to_string_pretty(&payload).unwrap_or_else(|_| payload.to_string());
    json!({
        "content": [
            {
                "type": "text",
                "text": text
            }
        ],
        "structuredContent": payload,
        "isError": false
    })
}

fn tool_error(id: Value, code: &str, message: &str) -> RpcResponse {
    RpcResponse::success(
        id,
        json!({
            "content": [
                {
                    "type": "text",
                    "text": format!("{}: {}", code, message)
                }
            ],
            "structuredContent": {
                "error": code,
                "message": message
            },
            "isError": true
        }),
    )
}
