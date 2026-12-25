use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use reqwest::{Client, StatusCode};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

struct TestServer {
    child: Child,
    base_url: String,
    port: u16,
}

impl TestServer {
    async fn start() -> Self {
        for attempt in 0..3 {
            let port = pick_free_port();
            let base_url = format!("http://127.0.0.1:{port}");
            let bin = option_env!("CARGO_BIN_EXE_corepair_server")
                .or(option_env!("CARGO_BIN_EXE_corepair-server"))
                .expect("CARGO_BIN_EXE for corepair-server not set; run as integration test");

            let mut cmd = Command::new(bin);
            cmd.env("COREPAIR_PORT", port.to_string())
                // Force local auth mode (no Supabase) regardless of developer machine env.
                .env_remove("SUPABASE_URL")
                .env_remove("SUPABASE_ANON_KEY")
                .env("RUST_LOG", "warn")
                .stdout(Stdio::null())
                .stderr(Stdio::null());

            let child = cmd.spawn().expect("failed to spawn corepair-server binary");
            let mut server = Self {
                child,
                base_url,
                port,
            };
            if server.wait_ready().await {
                return server;
            }
            // Best-effort cleanup before retry (port collision / slow startup).
            let _ = server.child.kill();
            let _ = server.child.wait();
            if attempt < 2 {
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }
        panic!("server did not become ready after retries");
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    async fn wait_ready(&mut self) -> bool {
        let client = Client::builder()
            .timeout(Duration::from_millis(500))
            .build()
            .expect("client");
        let health = self.url("/health");
        let deadline = std::time::Instant::now() + Duration::from_secs(20);
        loop {
            if let Some(status) = self.child.try_wait().expect("try_wait") {
                // Process exited early (e.g. port bind race) - signal retry.
                eprintln!("corepair-server exited early with {status}");
                return false;
            }
            if std::time::Instant::now() > deadline {
                eprintln!("server did not become ready at {health}");
                return false;
            }
            match client.get(&health).send().await {
                Ok(resp) if resp.status().is_success() => return true,
                _ => tokio::time::sleep(Duration::from_millis(100)).await,
            }
        }
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn pick_free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    let port = listener.local_addr().expect("local addr").port();
    drop(listener);
    port
}

fn client() -> Client {
    Client::builder()
        .timeout(Duration::from_secs(5))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .expect("reqwest client")
}

async fn read_json(resp: reqwest::Response) -> (StatusCode, Value) {
    let status = resp.status();
    let body = resp.text().await.expect("read body");
    let json: Value = serde_json::from_str(&body)
        .unwrap_or_else(|e| panic!("response was not valid JSON: {e}; body={body}"));
    (status, json)
}

fn assert_jsonrpc_ok(body: &Value, expected_id: &Value) {
    assert_eq!(body["jsonrpc"], "2.0");
    assert_eq!(&body["id"], expected_id);
    assert!(body.get("result").is_some(), "expected result, got: {body}");
    assert!(
        body.get("error").is_none() || body["error"].is_null(),
        "unexpected error: {body}"
    );
}

fn assert_tool_result_ok(body: &Value, expected_id: &Value) -> Value {
    assert_jsonrpc_ok(body, expected_id);
    let result = body["result"].clone();
    assert_eq!(result["isError"], false, "tool call returned error: {body}");
    let structured = result["structuredContent"].clone();
    assert!(
        structured.is_object(),
        "structuredContent must be object: {body}"
    );
    structured
}

// ----------------------------- WS helpers (no external ws client dep) -----------------------------

struct WsConn {
    stream: TcpStream,
    buf: Vec<u8>,
}

impl WsConn {
    async fn read_exact(&mut self, out: &mut [u8]) {
        let mut filled = 0usize;
        while filled < out.len() {
            if !self.buf.is_empty() {
                let take = std::cmp::min(self.buf.len(), out.len() - filled);
                out[filled..filled + take].copy_from_slice(&self.buf[..take]);
                self.buf.drain(..take);
                filled += take;
                continue;
            }
            let n =
                tokio::time::timeout(Duration::from_secs(5), self.stream.read(&mut out[filled..]))
                    .await
                    .expect("read timeout")
                    .expect("read");
            assert!(n > 0, "unexpected EOF while reading websocket frame");
            filled += n;
        }
    }

    async fn write_all(&mut self, bytes: &[u8]) {
        self.stream.write_all(bytes).await.expect("write ws");
    }
}

async fn ws_handshake(port: u16) -> WsConn {
    let mut stream = TcpStream::connect(("127.0.0.1", port))
        .await
        .expect("connect tcp");
    let key = "dGhlIHNhbXBsZSBub25jZQ=="; // fixed test key is fine
    let req = format!(
        "GET /ws HTTP/1.1\r\n\
Host: 127.0.0.1:{port}\r\n\
Upgrade: websocket\r\n\
Connection: Upgrade\r\n\
Sec-WebSocket-Key: {key}\r\n\
Sec-WebSocket-Version: 13\r\n\
Origin: http://127.0.0.1:{port}\r\n\
\r\n"
    );
    stream
        .write_all(req.as_bytes())
        .await
        .expect("write handshake");

    let mut buf = Vec::new();
    let mut tmp = [0u8; 1024];
    let header_end;
    loop {
        let n = tokio::time::timeout(Duration::from_secs(5), stream.read(&mut tmp))
            .await
            .expect("handshake read timeout")
            .expect("read handshake");
        assert!(n > 0, "connection closed during handshake");
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = find_header_end(&buf) {
            header_end = pos;
            break;
        }
        assert!(buf.len() < 16 * 1024, "handshake response too large");
    }

    let headers = String::from_utf8_lossy(&buf[..header_end]).to_string();
    assert!(
        headers.starts_with("HTTP/1.1 101"),
        "expected 101 Switching Protocols, got: {headers}"
    );
    assert!(
        headers.to_ascii_lowercase().contains("upgrade: websocket"),
        "missing upgrade header: {headers}"
    );

    let leftover = buf[header_end..].to_vec();
    WsConn {
        stream,
        buf: leftover,
    }
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n").map(|p| p + 4)
}

async fn ws_read_text_frame(conn: &mut WsConn) -> String {
    // Reads a single unmasked text frame from server. Handles basic lengths.
    let mut head = [0u8; 2];
    conn.read_exact(&mut head).await;
    let b0 = head[0];
    let b1 = head[1];
    let fin = (b0 & 0x80) != 0;
    let opcode = b0 & 0x0F;
    let masked = (b1 & 0x80) != 0;
    assert!(fin, "fragmented frames not expected in test");
    assert!(!masked, "server frames must not be masked");
    assert_eq!(opcode, 0x1, "expected text frame opcode, got {opcode}");

    let mut len: usize = (b1 & 0x7F) as usize;
    if len == 126 {
        let mut ext = [0u8; 2];
        conn.read_exact(&mut ext).await;
        len = u16::from_be_bytes(ext) as usize;
    } else if len == 127 {
        let mut ext = [0u8; 8];
        conn.read_exact(&mut ext).await;
        let v = u64::from_be_bytes(ext);
        len = usize::try_from(v).expect("frame too large");
    }

    let mut payload = vec![0u8; len];
    conn.read_exact(&mut payload).await;
    String::from_utf8(payload).expect("text frame payload must be utf-8")
}

async fn ws_read_text_frame_json(conn: &mut WsConn) -> Value {
    let text = ws_read_text_frame(conn).await;
    serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("ws frame was not valid JSON: {e}; text={text}"))
}

async fn ws_write_text_frame_masked(conn: &mut WsConn, text: &str) {
    let payload = text.as_bytes();
    let mut frame: Vec<u8> = Vec::with_capacity(6 + payload.len());
    frame.push(0x81); // FIN + text
    let len = payload.len();
    if len < 126 {
        frame.push(0x80 | (len as u8)); // masked
    } else if len <= u16::MAX as usize {
        frame.push(0x80 | 126);
        frame.extend_from_slice(&(len as u16).to_be_bytes());
    } else {
        frame.push(0x80 | 127);
        frame.extend_from_slice(&(len as u64).to_be_bytes());
    }
    let mask: [u8; 4] = [0x11, 0x22, 0x33, 0x44];
    frame.extend_from_slice(&mask);
    for (i, b) in payload.iter().enumerate() {
        frame.push(b ^ mask[i % 4]);
    }
    conn.write_all(&frame).await;
}

// ----------------------------- Tests: WS (HTTP-level + real handshake) -----------------------------

#[tokio::test]
async fn ws_route_exists_and_rejects_plain_get_without_upgrade() {
    let server = TestServer::start().await;
    let resp = client().get(server.url("/ws")).send().await.unwrap();
    let status = resp.status();
    // Route exists (not 404). Without upgrade headers axum's WS extractor rejects the request.
    assert_ne!(status, StatusCode::NOT_FOUND, "/ws route must exist");
    assert!(
        status == StatusCode::BAD_REQUEST || status == StatusCode::UPGRADE_REQUIRED,
        "plain GET /ws without upgrade should be rejected with 400/426, got {status}"
    );
}

#[tokio::test]
async fn ws_route_rejects_post_method() {
    let server = TestServer::start().await;
    let resp = client().post(server.url("/ws")).send().await.unwrap();
    let status = resp.status();
    // Router registers GET /ws only; POST should be method-not-allowed (route exists).
    assert_eq!(
        status,
        StatusCode::METHOD_NOT_ALLOWED,
        "POST /ws should be 405 Method Not Allowed, got {status}"
    );
}

#[tokio::test]
async fn ws_handshake_hello_ping_and_close() {
    let server = TestServer::start().await;
    let mut stream = ws_handshake(server.port).await;

    // Server sends hello immediately after connect.
    let hello = ws_read_text_frame_json(&mut stream).await;
    assert_eq!(hello["type"], "hello");
    assert_eq!(hello["service"], "corepair-server");
    assert!(hello["version"].is_string(), "hello.version must be string");
    assert!(hello["time"].is_string(), "hello.time must be string");

    // ping -> pong
    ws_write_text_frame_masked(&mut stream, r#"{"type":"ping"}"#).await;
    let pong = ws_read_text_frame_json(&mut stream).await;
    assert_eq!(pong["type"], "pong");
    assert_eq!(pong["ok"], true);
    assert_eq!(pong["service"], "corepair-server");
    assert!(pong["time"].is_string(), "pong.time must be string");

    // hello message with optional client info -> hello_ack
    ws_write_text_frame_masked(
        &mut stream,
        r#"{"type":"hello","client":"integration-test","version":"1.2.3"}"#,
    )
    .await;
    let ack = ws_read_text_frame_json(&mut stream).await;
    assert_eq!(ack["type"], "hello_ack");
    assert_eq!(ack["ok"], true);
    assert_eq!(ack["service"], "corepair-server");
    assert_eq!(ack["client"], "integration-test");
    assert_eq!(ack["client_version"], "1.2.3");

    // close -> bye (server also closes)
    ws_write_text_frame_masked(&mut stream, r#"{"type":"close"}"#).await;
    let bye = ws_read_text_frame_json(&mut stream).await;
    assert_eq!(bye["type"], "bye");
    assert_eq!(bye["ok"], true);
}

#[tokio::test]
async fn ws_unknown_message_type_returns_error() {
    let server = TestServer::start().await;
    let mut stream = ws_handshake(server.port).await;

    let _hello = ws_read_text_frame_json(&mut stream).await;

    ws_write_text_frame_masked(&mut stream, r#"{"type":"wat"}"#).await;
    let err = ws_read_text_frame_json(&mut stream).await;
    assert_eq!(err["type"], "error");
    assert_eq!(err["error"], "unknown_message_type");
    assert_eq!(err["received_type"], "wat");
    assert!(err["supported_types"].is_array());
}

// ----------------------------- Tests: MCP JSON-RPC (/mcp) -----------------------------

#[tokio::test]
async fn mcp_ping_returns_pong() {
    let server = TestServer::start().await;
    let (status, body) = read_json(
        client()
            .post(server.url("/mcp"))
            .json(&json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "ping"
            }))
            .send()
            .await
            .unwrap(),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_jsonrpc_ok(&body, &json!(1));
    let result = &body["result"];
    assert_eq!(result["ok"], true);
    assert_eq!(result["pong"], true);
    assert_eq!(result["service"], "corepair-server");
    assert!(result["time"].is_string(), "ping result must include time");
}

#[tokio::test]
async fn mcp_initialize_returns_server_info_and_capabilities() {
    let server = TestServer::start().await;
    let (status, body) = read_json(
        client()
            .post(server.url("/mcp"))
            .json(&json!({
                "jsonrpc": "2.0",
                "id": "init-1",
                "method": "initialize",
                "params": {
                    "protocolVersion": "2024-11-05",
                    "clientInfo": { "name": "test-client", "version": "0.0.1" },
                    "capabilities": {}
                }
            }))
            .send()
            .await
            .unwrap(),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_jsonrpc_ok(&body, &json!("init-1"));
    let result = &body["result"];
    assert_eq!(result["protocolVersion"], "2024-11-05");
    assert_eq!(result["serverInfo"]["name"], "corepair-server");
    assert!(
        result["serverInfo"]["version"].is_string(),
        "serverInfo.version must be a string"
    );
    assert_eq!(result["capabilities"]["tools"]["listChanged"], false);
}

#[tokio::test]
async fn mcp_notifications_initialized_is_acknowledged() {
    let server = TestServer::start().await;
    let (status, body) = read_json(
        client()
            .post(server.url("/mcp"))
            .json(&json!({
                "jsonrpc": "2.0",
                "id": 7,
                "method": "notifications/initialized"
            }))
            .send()
            .await
            .unwrap(),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_jsonrpc_ok(&body, &json!(7));
    assert_eq!(body["result"]["ok"], true);
}

#[tokio::test]
async fn mcp_tools_list_exposes_ping_and_server_tools() {
    let server = TestServer::start().await;
    let (status, body) = read_json(
        client()
            .post(server.url("/mcp"))
            .json(&json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/list"
            }))
            .send()
            .await
            .unwrap(),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_jsonrpc_ok(&body, &json!(2));
    let tools = body["result"]["tools"]
        .as_array()
        .expect("tools must be array");
    let names: Vec<String> = tools
        .iter()
        .filter_map(|t| t["name"].as_str().map(|s| s.to_string()))
        .collect();
    assert!(names.contains(&"ping".to_string()), "missing ping tool: {names:?}");
    assert!(
        names.contains(&"get_server_info".to_string()),
        "missing get_server_info tool: {names:?}"
    );
}

#[tokio::test]
async fn mcp_tools_call_ping_returns_pong_payload() {
    let server = TestServer::start().await;
    let (status, body) = read_json(
        client()
            .post(server.url("/mcp"))
            .json(&json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": { "name": "ping", "arguments": {} }
            }))
            .send()
            .await
            .unwrap(),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    let structured = assert_tool_result_ok(&body, &json!(3));
    assert_eq!(structured["pong"], true);
    assert_eq!(structured["service"], "corepair-server");
    assert!(structured["time"].is_string());
}

#[tokio::test]
async fn mcp_unknown_method_returns_method_not_found() {
    let server = TestServer::start().await;
    let (status, body) = read_json(
        client()
            .post(server.url("/mcp"))
            .json(&json!({
                "jsonrpc": "2.0",
                "id": 99,
                "method": "no/such/method"
            }))
            .send()
            .await
            .unwrap(),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["jsonrpc"], "2.0");
    assert_eq!(body["id"], 99);
    assert!(body.get("result").is_none() || body["result"].is_null());
    let err = &body["error"];
    assert_eq!(err["code"], -32601);
    assert!(
        err["message"]
            .as_str()
            .unwrap_or_default()
            .contains("Method not found"),
        "unexpected error message: {body}"
    );
}

#[tokio::test]
async fn mcp_notification_without_id_is_tolerated() {
    let server = TestServer::start().await;
    let (status, body) = read_json(
        client()
            .post(server.url("/mcp"))
            .json(&json!({
                "jsonrpc": "2.0",
                "method": "ping"
            }))
            .send()
            .await
            .unwrap(),
    )
    .await;

    // Server tolerates notifications (no id) and returns a null-id success payload.
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["jsonrpc"], "2.0");
    assert!(body["id"].is_null(), "notification response id should be null: {body}");
    assert!(body.get("result").is_some(), "expected result: {body}");
}
