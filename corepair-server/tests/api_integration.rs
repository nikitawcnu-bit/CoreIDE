use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, ORIGIN};
use reqwest::{Client, Method, StatusCode};
use serde_json::{json, Value};

struct TestServer {
    child: Child,
    base_url: String,
}

impl TestServer {
    async fn start() -> Self {
        Self::start_with_env(&[]).await
    }

    async fn start_with_env(extra_env: &[(&str, &str)]) -> Self {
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
            // Keep logs quiet in test output.
            .env("RUST_LOG", "warn")
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        for (k, v) in extra_env {
            cmd.env(k, v);
        }

        let child = cmd.spawn().expect("failed to spawn corepair-server binary");

        let server = Self { child, base_url };
        server.wait_ready().await;
        server
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    async fn wait_ready(&self) {
        let client = Client::builder()
            .timeout(Duration::from_millis(500))
            .build()
            .expect("client");
        let health = self.url("/health");
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        loop {
            if std::time::Instant::now() > deadline {
                panic!("server did not become ready at {health}");
            }
            match client.get(&health).send().await {
                Ok(resp) if resp.status().is_success() => return,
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

fn assert_error_shape(json: &Value) {
    let obj = json.as_object().expect("error body must be a JSON object");
    let err = obj.get("error").expect("missing 'error' field");
    let msg = obj.get("message").expect("missing 'message' field");
    assert!(err.is_string(), "'error' must be a string");
    assert!(msg.is_string(), "'message' must be a string");
    // No internal leakage / stable minimal contract.
    assert!(
        !err.as_str().unwrap().is_empty(),
        "'error' must not be empty"
    );
    assert!(
        !msg.as_str().unwrap().is_empty(),
        "'message' must not be empty"
    );
}

#[tokio::test]
async fn health_returns_ok_and_metadata() {
    let server = TestServer::start().await;
    let (status, body) = read_json(client().get(server.url("/health")).send().await.unwrap()).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
    assert_eq!(body["service"], "corepair-server");
    assert!(body["version"].is_string());
    assert!(body["time"].is_string());
    assert!(body["uptime_seconds"].is_number());
    // In tests we force local mode by removing supabase env.
    assert_eq!(body["auth_mode"], "local");
}

#[tokio::test]
async fn info_returns_expected_shape_and_local_auth_mode() {
    let server = TestServer::start().await;
    let (status, body) = read_json(client().get(server.url("/info")).send().await.unwrap()).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["name"], "corepair-server");
    assert_eq!(body["auth_mode"], "local");
    assert_eq!(body["supabase_configured"], false);
    assert!(body["endpoints"]["health"].is_string());
    assert!(body["endpoints"]["pair_confirm"].is_string());
    assert!(body["endpoints"]["agents"].is_string());
    assert!(body["mcp"]["endpoint"].is_string());
    assert!(body["stats"]["users"].is_number());
    assert!(body["stats"]["agents_total"].is_number());

    // Also exposed under /api/v1/info and /api/info per router.
    let (s2, b2) = read_json(
        client()
            .get(server.url("/api/v1/info"))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s2, StatusCode::OK);
    assert_eq!(b2["name"], "corepair-server");

    let (s3, b3) = read_json(client().get(server.url("/api/info")).send().await.unwrap()).await;
    assert_eq!(s3, StatusCode::OK);
    assert_eq!(b3["name"], "corepair-server");
}

#[tokio::test]
async fn not_found_returns_unified_json_error() {
    let server = TestServer::start().await;
    let (status, body) = read_json(
        client()
            .get(server.url("/no/such/route"))
            .send()
            .await
            .unwrap(),
    )
    .await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_error_shape(&body);
    assert_eq!(body["error"], "not_found");
    assert_eq!(body["message"], "Route not found");
}

#[tokio::test]
async fn invalid_json_body_returns_400_unified_error() {
    let server = TestServer::start().await;
    let resp = client()
        .post(server.url("/api/v1/auth/register"))
        .header(CONTENT_TYPE, "application/json")
        .body("{ this is not json")
        .send()
        .await
        .unwrap();
    let (status, body) = read_json(resp).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_error_shape(&body);
    assert_eq!(body["error"], "invalid_json");
}

#[tokio::test]
async fn missing_content_type_returns_unsupported_media_type_unified_error() {
    let server = TestServer::start().await;
    // Send a body without Content-Type: application/json.
    let resp = client()
        .post(server.url("/api/v1/auth/register"))
        .body(r#"{"email":"a@b.com","password":"secret123"}"#)
        .send()
        .await
        .unwrap();
    let (status, body) = read_json(resp).await;

    assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_error_shape(&body);
    assert_eq!(body["error"], "unsupported_media_type");
}

#[tokio::test]
async fn validation_empty_fields_return_400() {
    let server = TestServer::start().await;
    let c = client();

    // register: empty email
    let (s, b) = read_json(
        c.post(server.url("/api/v1/auth/register"))
            .json(&json!({"email":"", "password":"secret123"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_error_shape(&b);
    assert_eq!(b["error"], "invalid_email");

    // register: weak/empty password
    let (s, b) = read_json(
        c.post(server.url("/api/v1/auth/register"))
            .json(&json!({"email":"a@example.com", "password":""}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_error_shape(&b);
    assert_eq!(b["error"], "weak_password");

    // login: empty fields
    let (s, b) = read_json(
        c.post(server.url("/api/v1/auth/login"))
            .json(&json!({"email":"", "password":"secret123"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_error_shape(&b);
    assert_eq!(b["error"], "invalid_email");

    // device-code: empty device_name
    let (s, b) = read_json(
        c.post(server.url("/api/v1/pair/device-code"))
            .json(&json!({"device_name":"", "platform":"android"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_error_shape(&b);
    assert_eq!(b["error"], "invalid_device_name");

    // device-code: invalid platform (empty)
    let (s, b) = read_json(
        c.post(server.url("/api/v1/pair/device-code"))
            .json(&json!({"device_name":"My PC", "platform":""}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_error_shape(&b);
    assert_eq!(b["error"], "invalid_platform");

    // pair poll: empty device_code
    let (s, b) = read_json(
        c.post(server.url("/api/v1/pair/poll"))
            .json(&json!({"device_code":"   "}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_error_shape(&b);
    assert_eq!(b["error"], "invalid_device_code");
}

#[tokio::test]
async fn protected_endpoints_reject_missing_or_invalid_bearer() {
    let server = TestServer::start().await;
    let c = client();

    // List agents - missing auth
    let (s, b) = read_json(c.get(server.url("/api/v1/agents")).send().await.unwrap()).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_error_shape(&b);
    assert_eq!(b["error"], "missing_authorization");

    // List agents - invalid bearer token (not a real session)
    let (s, b) = read_json(
        c.get(server.url("/api/v1/agents"))
            .header(AUTHORIZATION, "Bearer not-a-real-token")
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_error_shape(&b);
    assert_eq!(b["error"], "invalid_token");

    // List agents - malformed Authorization scheme
    let (s, b) = read_json(
        c.get(server.url("/api/v1/agents"))
            .header(AUTHORIZATION, "Basic abc123")
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_error_shape(&b);
    assert_eq!(b["error"], "invalid_authorization");

    // Get agent by id - missing auth
    let (s, b) = read_json(
        c.get(server.url("/api/v1/agents/00000000-0000-0000-0000-000000000000"))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_error_shape(&b);
    assert_eq!(b["error"], "missing_authorization");

    // Delete agent - missing auth
    let (s, b) = read_json(
        c.delete(server.url("/api/v1/agents/00000000-0000-0000-0000-000000000000"))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_error_shape(&b);
    assert_eq!(b["error"], "missing_authorization");

    // pair/confirm - missing auth (protected endpoint)
    let (s, b) = read_json(
        c.post(server.url("/api/v1/pair/confirm"))
            .json(&json!({"user_code":"ABCD-EFGH"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_error_shape(&b);
    assert_eq!(b["error"], "missing_authorization");

    // pair/confirm - invalid bearer token
    let (s, b) = read_json(
        c.post(server.url("/api/v1/pair/confirm"))
            .header(AUTHORIZATION, "Bearer totally-invalid")
            .json(&json!({"user_code":"ABCD-EFGH"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_error_shape(&b);
    assert_eq!(b["error"], "invalid_token");

    // agents/heartbeat - missing auth
    let (s, b) = read_json(
        c.post(server.url("/api/v1/agents/heartbeat"))
            .json(&json!({"status":"online"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_error_shape(&b);
    assert_eq!(b["error"], "missing_authorization");

    // agents/heartbeat - invalid agent token (bearer present but unknown)
    let (s, b) = read_json(
        c.post(server.url("/api/v1/agents/heartbeat"))
            .header(AUTHORIZATION, "Bearer not-an-agent-token")
            .json(&json!({"status":"online"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_error_shape(&b);
    assert_eq!(b["error"], "invalid_agent_token");

    // auth/me - missing auth
    let (s, b) = read_json(c.get(server.url("/api/v1/auth/me")).send().await.unwrap()).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_error_shape(&b);
    assert_eq!(b["error"], "missing_authorization");

    // auth/me - malformed bearer (empty token)
    let (s, b) = read_json(
        c.get(server.url("/api/v1/auth/me"))
            .header(AUTHORIZATION, "Bearer    ")
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_error_shape(&b);
    assert_eq!(b["error"], "invalid_authorization");
}

#[tokio::test]
async fn register_login_and_access_protected_flow_local_mode() {
    let server = TestServer::start().await;
    let c = client();

    // Register a user (local mode, no Supabase).
    let (s, reg) = read_json(
        c.post(server.url("/api/v1/auth/register"))
            .json(&json!({
                "email": "test@example.com",
                "password": "secret123",
                "display_name": "Tester"
            }))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(reg["mode"], "local");
    assert!(reg["token"].is_string());
    let token = reg["token"].as_str().unwrap().to_string();
    assert!(!token.is_empty());
    assert_eq!(reg["user"]["email"], "test@example.com");
    assert_eq!(reg["user"]["display_name"], "Tester");

    // /auth/me with valid token
    let (s, me) = read_json(
        c.get(server.url("/api/v1/auth/me"))
            .header(AUTHORIZATION, format!("Bearer {token}"))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(me["email"], "test@example.com");

    // Create device code (public endpoint per current API)
    let (s, dc) = read_json(
        c.post(server.url("/api/v1/pair/device-code"))
            .json(
                &json!({"device_name":"My Agent", "platform":"windows", "client_version":"1.0.0"}),
            )
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let device_code = dc["device_code"].as_str().unwrap().to_string();
    let user_code = dc["user_code"].as_str().unwrap().to_string();
    assert!(device_code.starts_with("dc_"));
    assert!(!user_code.is_empty());

    // Poll before confirm -> pending
    let (s, poll) = read_json(
        c.post(server.url("/api/v1/pair/poll"))
            .json(&json!({"device_code": device_code}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(poll["status"], "pending");

    // Confirm pairing (protected) with valid owner token
    let (s, confirmed) = read_json(
        c.post(server.url("/api/v1/pair/confirm"))
            .header(AUTHORIZATION, format!("Bearer {token}"))
            .json(&json!({"user_code": user_code}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(confirmed["paired"], true);
    let agent_id = confirmed["agent"]["id"].as_str().unwrap().to_string();
    let agent_token = confirmed["access_token"].as_str().unwrap().to_string();
    assert!(!agent_token.is_empty());

    // List agents (protected) now shows the agent
    let (s, list) = read_json(
        c.get(server.url("/api/v1/agents"))
            .header(AUTHORIZATION, format!("Bearer {token}"))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let agents = list["agents"].as_array().unwrap();
    assert!(agents.iter().any(|a| a["id"] == agent_id));

    // Agent heartbeat with agent token works
    let (s, hb) = read_json(
        c.post(server.url("/api/v1/agents/heartbeat"))
            .header(AUTHORIZATION, format!("Bearer {agent_token}"))
            .json(&json!({"status":"online", "client_version":"1.0.1"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(hb["ok"], true);
    assert_eq!(hb["agent"]["id"], agent_id);
}

#[tokio::test]
async fn refresh_without_supabase_returns_unified_400() {
    let server = TestServer::start().await;
    let (s, b) = read_json(
        client()
            .post(server.url("/api/v1/auth/refresh"))
            .json(&json!({"refresh_token":"some-refresh-token"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_error_shape(&b);
    assert_eq!(b["error"], "refresh_not_supported");
}

#[tokio::test]
async fn request_body_over_limit_is_rejected() {
    let server = TestServer::start().await;
    // DefaultBodyLimit is 64 * 1024 bytes. Send a larger JSON payload.
    let big = "a".repeat(70 * 1024);
    let payload = json!({
        "email": "big@example.com",
        "password": "secret123",
        "display_name": big
    });
    let resp = client()
        .post(server.url("/api/v1/auth/register"))
        .json(&payload)
        .send()
        .await
        .unwrap();

    let status = resp.status();
    let body_text = resp.text().await.unwrap();

    // The server must reject the oversized body (not 2xx).
    assert!(
        status == StatusCode::PAYLOAD_TOO_LARGE || status == StatusCode::BAD_REQUEST,
        "expected 413/400 for oversized body, got {status}; body={body_text}"
    );

    // If the server returned JSON, it should follow the unified {error,message} shape.
    // (Axum/tower layer may return a plain-text 413 in some configurations; we accept either
    // but document the actual behavior in the report.)
    if let Ok(json) = serde_json::from_str::<Value>(&body_text) {
        assert_error_shape(&json);
    }
}

#[tokio::test]
async fn cors_default_permissive_allows_origin() {
    let server = TestServer::start().await;
    let c = client();

    // Preflight OPTIONS request.
    let resp = c
        .request(Method::OPTIONS, server.url("/api/v1/auth/login"))
        .header(ORIGIN, "https://example.com")
        .header("Access-Control-Request-Method", "POST")
        .header(
            "Access-Control-Request-Headers",
            "content-type,authorization",
        )
        .send()
        .await
        .unwrap();

    let status = resp.status();
    // tower-http CORS preflight typically returns 200 OK.
    assert!(
        status.is_success() || status == StatusCode::NO_CONTENT,
        "preflight should succeed, got {status}"
    );
    let allow_origin = resp
        .headers()
        .get("access-control-allow-origin")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert_eq!(allow_origin, "*", "default CORS should be permissive (*)");

    let allow_methods = resp
        .headers()
        .get("access-control-allow-methods")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_uppercase();
    assert!(
        allow_methods.contains("POST"),
        "allowed methods should include POST"
    );
    assert!(
        allow_methods.contains("GET"),
        "allowed methods should include GET"
    );

    // Actual request should also carry CORS header.
    let resp = c
        .get(server.url("/health"))
        .header(ORIGIN, "https://example.com")
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let allow_origin = resp
        .headers()
        .get("access-control-allow-origin")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert_eq!(allow_origin, "*");
}

#[tokio::test]
async fn cors_allowlist_restricts_to_configured_origin() {
    let server =
        TestServer::start_with_env(&[("COREPAIR_CORS_ORIGINS", "https://allowed.example")]).await;
    let c = client();

    // Allowed origin gets echoed back.
    let resp = c
        .get(server.url("/health"))
        .header(ORIGIN, "https://allowed.example")
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let allow_origin = resp
        .headers()
        .get("access-control-allow-origin")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert_eq!(allow_origin, "https://allowed.example");

    // Disallowed origin should not be echoed as allowed.
    let resp = c
        .get(server.url("/health"))
        .header(ORIGIN, "https://evil.example")
        .send()
        .await
        .unwrap();
    // The request itself may still succeed (CORS is browser-enforced), but the
    // Access-Control-Allow-Origin header must not allow the evil origin.
    let allow_origin = resp
        .headers()
        .get("access-control-allow-origin")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert_ne!(
        allow_origin, "https://evil.example",
        "disallowed origin must not be reflected"
    );
}
