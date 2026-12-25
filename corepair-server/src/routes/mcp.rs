use axum::extract::State;
use axum::http::HeaderMap;
use axum::Json;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tracing::debug;
use uuid::Uuid;

use crate::routes::util::{optional_bearer_token, AppJson};
use crate::state::AppState;

const MAX_METHOD_LEN: usize = 64;
const MAX_TOOL_NAME_LEN: usize = 64;
const MAX_STRING_ARG_LEN: usize = 256;

#[derive(Debug, Deserialize)]
pub struct RpcRequest {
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
    headers: HeaderMap,
    AppJson(raw): AppJson<Value>,
) -> Json<RpcResponse> {
    let req = match parse_rpc_request(raw) {
        Ok(req) => req,
        Err((id, msg)) => return Json(RpcResponse::failure(id, -32600, msg, None)),
    };

    let id = normalize_id(req.id.clone());
    let method = req.method.trim().to_string();

    // JSON-RPC notifications (no id) are acknowledged with a null-id success payload.
    // This keeps the endpoint simple for curl/mobile clients while remaining tolerant.
    let is_notification = req.id.is_none();
    debug!(
        "mcp.request method={} notification={}",
        method, is_notification
    );

    if let Err(msg) = validate_method(&method) {
        let resp = if is_notification {
            RpcResponse::success(
                Value::Null,
                json!({ "ok": true, "ignored": "invalid_method" }),
            )
        } else {
            RpcResponse::failure(id, -32600, msg, None)
        };
        return Json(resp);
    }

    // If a bearer token is provided, it must be valid (prevents accidental bad credentials).
    let caller = match resolve_caller(&state, &headers).await {
        Ok(caller) => caller,
        Err((code, msg)) => {
            let resp = if is_notification {
                RpcResponse::success(Value::Null, json!({ "ok": false, "error": code }))
            } else {
                RpcResponse::failure(id, -32001, msg, Some(json!({ "code": code })))
            };
            return Json(resp);
        }
    };

    let response = match method.as_str() {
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
            json!({ "ok": true, "pong": true, "time": Utc::now(), "service": "corepair-server" }),
        ),
        "tools/list" => RpcResponse::success(id, tools_list()),
        "tools/call" => handle_tools_call(id.clone(), req.params.clone(), &state, caller).await,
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

fn parse_rpc_request(raw: Value) -> Result<RpcRequest, (Value, String)> {
    let Some(obj) = raw.as_object() else {
        return Err((Value::Null, "JSON-RPC request must be an object".to_string()));
    };

    let id = obj.get("id").cloned();
    let normalized_id = normalize_id(id.clone());

    if let Some(jsonrpc) = obj.get("jsonrpc") {
        let Some(ver) = jsonrpc.as_str() else {
            return Err((normalized_id, "jsonrpc must be a string".to_string()));
        };
        if ver != "2.0" {
            return Err((normalized_id, "jsonrpc version must be \"2.0\"".to_string()));
        }
    }

    let Some(method_value) = obj.get("method") else {
        return Err((normalized_id, "Missing method".to_string()));
    };
    let Some(method) = method_value.as_str() else {
        return Err((normalized_id, "Method must be a string".to_string()));
    };

    let params = obj.get("params").cloned();
    if let Some(ref p) = params {
        if !(p.is_object() || p.is_array() || p.is_null()) {
            return Err((normalized_id, "params must be an object, array, or null".to_string()));
        }
    }

    Ok(RpcRequest { id, method: method.to_string(), params })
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
                "description": "Returns the list of paired agents/devices from in-memory state. Requires owner Authorization token.",
                "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
            },
            {
                "name": "get_agent",
                "description": "Returns a single paired agent by id. Requires owner Authorization token.",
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
                "description": "Revokes/deletes a paired agent by id. Requires owner Authorization token.",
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Caller {
    Anonymous,
    User,
    Agent,
}

async fn resolve_caller(state: &AppState, headers: &HeaderMap) -> Result<Caller, (String, String)> {
    let Some(token) = optional_bearer_token(headers) else {
        return Ok(Caller::Anonymous);
    };

    // Accept either a local/supabase user session or a paired agent token.
    if let Some(sb) = &state.supabase {
        if sb.get_user(&token).await.is_ok() {
            return Ok(Caller::User);
        }
    } else if state.user_by_token(&token).await.is_some() {
        return Ok(Caller::User);
    }

    if state.get_agent_by_token(&token).await.is_some() {
        return Ok(Caller::Agent);
    }

    Err((
        "invalid_token".to_string(),
        "Invalid or expired Authorization token".to_string(),
    ))
}

async fn handle_tools_call(
    id: Value,
    params: Option<Value>,
    state: &AppState,
    caller: Caller,
) -> RpcResponse {
    let params = match params {
        Some(Value::Object(map)) => Value::Object(map),
        Some(Value::Null) | None => json!({}),
        Some(_) => {
            return RpcResponse::failure(id, -32602, "params must be an object", None);
        }
    };
    let tool_name = params
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    if tool_name.is_empty() {
        return RpcResponse::failure(id, -32602, "Missing tool name (params.name)", None);
    }
    if tool_name.chars().count() > MAX_TOOL_NAME_LEN {
        return RpcResponse::failure(id, -32602, "Tool name is too long", None);
    }

    let empty_args = json!({});
    let arguments = params.get("arguments").unwrap_or(&empty_args);
    if !arguments.is_object() && !arguments.is_null() {
        return RpcResponse::failure(id, -32602, "params.arguments must be an object", None);
    }
    let arguments = if arguments.is_null() {
        &empty_args
    } else {
        arguments
    };

    // Owner-only tools.
    match tool_name.as_str() {
        "list_agents" | "get_agent" | "revoke_agent" if caller != Caller::User => {
            return tool_error(
                id,
                "unauthorized",
                "Owner Authorization token is required for this tool",
            );
        }
        _ => {}
    }

    match tool_name.as_str() {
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
            let client_version =
                optional_string_arg(arguments, "client_version").map(|v| truncate_chars(&v, 64));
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
            if let Err(msg) = validate_device_code(&device_code) {
                return tool_error(id, "invalid_argument", &msg);
            }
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

fn normalize_id(id: Option<Value>) -> Value {
    match id {
        Some(Value::String(s)) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                Value::Null
            } else {
                Value::String(truncate_chars(trimmed, 128))
            }
        }
        Some(Value::Number(n)) => Value::Number(n),
        Some(Value::Null) | None => Value::Null,
        // JSON-RPC ids should be string/number/null; keep a safe fallback.
        Some(_) => Value::Null,
    }
}

fn validate_method(method: &str) -> Result<(), String> {
    if method.is_empty() {
        return Err("Method is required".to_string());
    }
    if method.chars().count() > MAX_METHOD_LEN {
        return Err("Method name is too long".to_string());
    }
    let ok = method
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '/' | '-'));
    if !ok {
        return Err("Method name contains invalid characters".to_string());
    }
    Ok(())
}

fn required_string_arg(args: &Value, key: &str) -> Option<String> {
    args.get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(|s| truncate_chars(&s, MAX_STRING_ARG_LEN))
}

fn optional_string_arg(args: &Value, key: &str) -> Option<String> {
    args.get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(|s| truncate_chars(&s, MAX_STRING_ARG_LEN))
}

fn optional_string_array_arg(
    args: &Value,
    key: &str,
    max_items: usize,
    max_chars: usize,
) -> Option<Vec<String>> {
    let arr = args.get(key)?.as_array()?;
    let mut out: Vec<String> = Vec::new();
    for item in arr {
        let Some(s) = item.as_str() else {
            continue;
        };
        let trimmed = s.trim();
        if trimmed.is_empty() {
            continue;
        }
        out.push(truncate_chars(trimmed, max_chars));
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
    if !p
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
    {
        return Err("platform contains invalid characters".to_string());
    }
    Ok(())
}

fn validate_device_code(value: &str) -> Result<(), String> {
    let code = value.trim();
    if code.is_empty() {
        return Err("device_code is required".to_string());
    }
    if code.chars().count() > 128 {
        return Err("device_code is too long".to_string());
    }
    if !code
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
    {
        return Err("device_code has invalid format".to_string());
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
