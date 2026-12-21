use axum::extract::State;
use axum::Json;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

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
    Json(req): Json<RpcRequest>,
) -> Json<RpcResponse> {
    let id = req.id.clone().unwrap_or(Value::Null);
    let method = req.method.as_str();

    let response = match method {
        "tools/list" => RpcResponse::success(id, tools_list()),
        "tools/call" => handle_tools_call(id.clone(), req.params.clone(), &state).await,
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
        "ping" => RpcResponse::success(id, json!({ "ok": true, "pong": true, "time": Utc::now() })),
        _ => RpcResponse::failure(id, -32601, format!("Method not found: {}", method), None),
    };

    Json(response)
}

fn tools_list() -> Value {
    json!({
        "tools": [
            {
                "name": "ping",
                "description": "Health-check tool. Returns pong and server time.",
                "inputSchema": {
                    "type": "object",
                    "properties": {},
                    "additionalProperties": false
                }
            },
            {
                "name": "get_server_info",
                "description": "Returns CorePair server information (name, version, time).",
                "inputSchema": {
                    "type": "object",
                    "properties": {},
                    "additionalProperties": false
                }
            },
            {
                "name": "list_agents",
                "description": "Returns the list of paired agents/devices from in-memory state.",
                "inputSchema": {
                    "type": "object",
                    "properties": {},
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
                        "platform": { "type": "string", "description": "Platform name (windows/linux/android/ios/web)" }
                    },
                    "required": [],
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
                "mcp": {
                    "endpoint": "/mcp",
                    "methods": ["initialize", "ping", "tools/list", "tools/call"]
                }
            })),
        ),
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
        "create_pair_code" => {
            let device_name = arguments
                .get("device_name")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Mobile Web Client".to_string());
            let platform = arguments
                .get("platform")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "web".to_string());

            let pair = state.create_device_code(device_name, platform).await;
            RpcResponse::success(id, tool_result(json!(pair)))
        }
        "" => RpcResponse::failure(id, -32602, "Missing tool name (params.name)", None),
        _ => RpcResponse::failure(
            id,
            -32602,
            format!("Unknown tool: {}", tool_name),
            Some(json!({ "available": ["ping", "get_server_info", "list_agents", "create_pair_code"] })),
        ),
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

