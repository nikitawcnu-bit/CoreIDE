use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use reqwest::header::{AUTHORIZATION, CACHE_CONTROL};
use reqwest::{Client, StatusCode};
use serde_json::{json, Value};

struct TestServer {
    child: Child,
    base_url: String,
}

impl TestServer {
    async fn start() -> Self {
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
    assert!(!err.as_str().unwrap().is_empty());
    assert!(!msg.as_str().unwrap().is_empty());
}

async fn register_user(server: &TestServer, email: &str, password: &str) -> Value {
    let (s, body) = read_json(
        client()
            .post(server.url("/api/v1/auth/register"))
            .json(&json!({"email": email, "password": password, "display_name": "Tester"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "register failed: {body}");
    body
}

async fn create_device_code(server: &TestServer, name: &str) -> Value {
    let (s, body) = read_json(
        client()
            .post(server.url("/api/v1/pair/device-code"))
            .json(&json!({"device_name": name, "platform": "windows"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "create device code failed: {body}");
    body
}

#[tokio::test]
async fn register_duplicate_email_returns_conflict() {
    let server = TestServer::start().await;
    let c = client();

    let _ = register_user(&server, "dupe@example.com", "secret123").await;

    // Same email again -> conflict (local mode: user_already_exists).
    let (s, b) = read_json(
        c.post(server.url("/api/v1/auth/register"))
            .json(&json!({"email":"dupe@example.com","password":"secret123","display_name":"Tester2"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert_error_shape(&b);
    assert_eq!(b["error"], "user_already_exists");

    // Case-insensitive email is treated as the same user.
    let (s2, b2) = read_json(
        c.post(server.url("/api/v1/auth/register"))
            .json(&json!({"email":"DUPE@Example.COM","password":"secret123","display_name":"Tester3"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s2, StatusCode::CONFLICT);
    assert_error_shape(&b2);
    assert_eq!(b2["error"], "user_already_exists");
}

#[tokio::test]
async fn login_wrong_password_or_unknown_user_returns_unauthorized() {
    let server = TestServer::start().await;
    let c = client();
    let _ = register_user(&server, "known@example.com", "secret123").await;

    // Wrong password.
    let (s, b) = read_json(
        c.post(server.url("/api/v1/auth/login"))
            .json(&json!({"email":"known@example.com","password":"wrongpass"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_error_shape(&b);
    assert_eq!(b["error"], "invalid_credentials");

    // Unknown email.
    let (s, b) = read_json(
        c.post(server.url("/api/v1/auth/login"))
            .json(&json!({"email":"nobody@example.com","password":"secret123"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_error_shape(&b);
    assert_eq!(b["error"], "invalid_credentials");
}

#[tokio::test]
async fn repeated_login_succeeds_and_issues_new_token() {
    let server = TestServer::start().await;
    let c = client();
    let reg = register_user(&server, "repeat@example.com", "secret123").await;
    let token1 = reg["token"].as_str().unwrap().to_string();

    let (s, login1) = read_json(
        c.post(server.url("/api/v1/auth/login"))
            .json(&json!({"email":"repeat@example.com","password":"secret123"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(login1["mode"], "local");
    let token2 = login1["token"].as_str().unwrap().to_string();
    assert!(!token2.is_empty());
    assert_ne!(
        token1, token2,
        "re-login should issue a fresh session token"
    );

    // Both tokens remain valid for /auth/me in local mode.
    for token in [&token1, &token2] {
        let (s, me) = read_json(
            c.get(server.url("/api/v1/auth/me"))
                .header(AUTHORIZATION, format!("Bearer {token}"))
                .send()
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(me["email"], "repeat@example.com");
    }
}

#[tokio::test]
async fn bearer_token_format_edge_cases() {
    let server = TestServer::start().await;
    let c = client();
    let reg = register_user(&server, "bearer@example.com", "secret123").await;
    let valid_token = reg["token"].as_str().unwrap();

    // Scheme is case-insensitive; invalid token value => invalid_token (not invalid_authorization).
    let (s, b) = read_json(
        c.get(server.url("/api/v1/auth/me"))
            .header(AUTHORIZATION, "bearer not-a-real-token")
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_error_shape(&b);
    assert_eq!(b["error"], "invalid_token");

    // "Bearer" with no token part.
    let (s, b) = read_json(
        c.get(server.url("/api/v1/auth/me"))
            .header(AUTHORIZATION, "Bearer")
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_error_shape(&b);
    assert_eq!(b["error"], "invalid_authorization");

    // Token with internal whitespace is rejected by the parser.
    let (s, b) = read_json(
        c.get(server.url("/api/v1/auth/me"))
            .header(AUTHORIZATION, "Bearer tok en")
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_error_shape(&b);
    assert_eq!(b["error"], "invalid_authorization");

    // Excessively long token is rejected.
    let long_token = "a".repeat(5000);
    let (s, b) = read_json(
        c.get(server.url("/api/v1/auth/me"))
            .header(AUTHORIZATION, format!("Bearer {long_token}"))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_error_shape(&b);
    assert_eq!(b["error"], "invalid_authorization");

    // Extra spaces before token are tolerated by trimming; a real token should work.
    let (s, me) = read_json(
        c.get(server.url("/api/v1/auth/me"))
            .header(AUTHORIZATION, format!("Bearer   {valid_token}"))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(me["email"], "bearer@example.com");
}

#[tokio::test]
async fn device_code_flow_double_confirm_and_wrong_code() {
    let server = TestServer::start().await;
    let c = client();
    let reg = register_user(&server, "pair@example.com", "secret123").await;
    let owner_token = reg["token"].as_str().unwrap();

    let dc = create_device_code(&server, "Agent A").await;
    let device_code = dc["device_code"].as_str().unwrap().to_string();
    let user_code = dc["user_code"].as_str().unwrap().to_string();

    // Wrong/unknown user_code on confirm -> not_found.
    let (s, b) = read_json(
        c.post(server.url("/api/v1/pair/confirm"))
            .header(AUTHORIZATION, format!("Bearer {owner_token}"))
            .json(&json!({"user_code":"ZZZZ-ZZZZ"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_error_shape(&b);
    assert_eq!(b["error"], "device_code_not_found");

    // First confirm succeeds.
    let (s, first) = read_json(
        c.post(server.url("/api/v1/pair/confirm"))
            .header(AUTHORIZATION, format!("Bearer {owner_token}"))
            .json(&json!({"user_code": user_code}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(first["paired"], true);
    let agent_id = first["agent"]["id"].as_str().unwrap().to_string();
    let agent_token = first["access_token"].as_str().unwrap().to_string();

    // Double confirm returns the same agent/token (idempotent per current implementation).
    let (s, second) = read_json(
        c.post(server.url("/api/v1/pair/confirm"))
            .header(AUTHORIZATION, format!("Bearer {owner_token}"))
            .json(&json!({"user_code": user_code}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(second["paired"], true);
    assert_eq!(second["agent"]["id"], agent_id);
    assert_eq!(second["access_token"], agent_token);

    // Poll after confirm returns confirmed with the same agent/token.
    let (s, poll) = read_json(
        c.post(server.url("/api/v1/pair/poll"))
            .json(&json!({"device_code": device_code}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(poll["status"], "confirmed");
    assert_eq!(poll["agent"]["id"], agent_id);
    assert_eq!(poll["access_token"], agent_token);
}

#[tokio::test]
async fn device_code_invalid_format_and_unknown_poll_code() {
    let server = TestServer::start().await;
    let c = client();
    let reg = register_user(&server, "pair2@example.com", "secret123").await;
    let owner_token = reg["token"].as_str().unwrap();

    // Confirm with invalid user_code format (bad chars).
    let (s, b) = read_json(
        c.post(server.url("/api/v1/pair/confirm"))
            .header(AUTHORIZATION, format!("Bearer {owner_token}"))
            .json(&json!({"user_code":"BAD CODE!"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_error_shape(&b);
    assert_eq!(b["error"], "invalid_user_code");

    // Poll with unknown but well-formatted device_code -> not found.
    let (s, b) = read_json(
        c.post(server.url("/api/v1/pair/poll"))
            .json(&json!({"device_code":"dc_does_not_exist_123"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_error_shape(&b);
    assert_eq!(b["error"], "device_code_not_found");

    // Poll with invalid format (spaces / bad chars).
    let (s, b) = read_json(
        c.post(server.url("/api/v1/pair/poll"))
            .json(&json!({"device_code":"bad code with spaces"}))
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
async fn heartbeat_duplicate_and_after_revoke() {
    let server = TestServer::start().await;
    let c = client();
    let reg = register_user(&server, "hb@example.com", "secret123").await;
    let owner_token = reg["token"].as_str().unwrap();

    let dc = create_device_code(&server, "HB Agent").await;
    let user_code = dc["user_code"].as_str().unwrap();

    let (s, confirmed) = read_json(
        c.post(server.url("/api/v1/pair/confirm"))
            .header(AUTHORIZATION, format!("Bearer {owner_token}"))
            .json(&json!({"user_code": user_code}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let agent_id = confirmed["agent"]["id"].as_str().unwrap().to_string();
    let agent_token = confirmed["access_token"].as_str().unwrap().to_string();

    // First heartbeat.
    let (s, hb1) = read_json(
        c.post(server.url("/api/v1/agents/heartbeat"))
            .header(AUTHORIZATION, format!("Bearer {agent_token}"))
            .json(&json!({"status":"online","client_version":"1.0.0"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(hb1["ok"], true);
    assert_eq!(hb1["agent"]["id"], agent_id);
    assert_eq!(hb1["agent"]["status"], "online");

    // Duplicate heartbeat is accepted (idempotent update).
    let (s, hb2) = read_json(
        c.post(server.url("/api/v1/agents/heartbeat"))
            .header(AUTHORIZATION, format!("Bearer {agent_token}"))
            .json(&json!({"status":"busy","client_version":"1.0.1"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(hb2["ok"], true);
    assert_eq!(hb2["agent"]["id"], agent_id);
    assert_eq!(hb2["agent"]["status"], "busy");
    assert_eq!(hb2["agent"]["client_version"], "1.0.1");

    // Revoke agent, then heartbeat with its token should fail.
    let (s, del) = read_json(
        c.delete(server.url(&format!("/api/v1/agents/{agent_id}")))
            .header(AUTHORIZATION, format!("Bearer {owner_token}"))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(del["ok"], true);

    let (s, b) = read_json(
        c.post(server.url("/api/v1/agents/heartbeat"))
            .header(AUTHORIZATION, format!("Bearer {agent_token}"))
            .json(&json!({"status":"online"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_error_shape(&b);
    assert_eq!(b["error"], "invalid_agent_token");
}

#[tokio::test]
async fn mobile_page_served_with_security_headers() {
    let server = TestServer::start().await;
    let c = client();

    for path in ["/mobile", "/"] {
        let resp = c.get(server.url(path)).send().await.unwrap();
        let status = resp.status();
        let headers = resp.headers().clone();
        let body = resp.text().await.unwrap();

        assert_eq!(status, StatusCode::OK, "GET {path} should return 200");
        assert!(
            body.to_lowercase().contains("<html") || body.to_lowercase().contains("<!doctype"),
            "GET {path} should return HTML"
        );

        let cc = headers
            .get(CACHE_CONTROL)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        assert!(
            cc.contains("no-store"),
            "GET {path} Cache-Control should include no-store, got: {cc}"
        );
        assert!(
            cc.contains("no-cache"),
            "GET {path} Cache-Control should include no-cache, got: {cc}"
        );

        let xcto = headers
            .get("x-content-type-options")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        assert_eq!(
            xcto, "nosniff",
            "GET {path} should set X-Content-Type-Options: nosniff"
        );
    }
}

#[tokio::test]
async fn ws_without_upgrade_returns_rejection() {
    let server = TestServer::start().await;
    let c = client();

    // Plain GET /ws without WebSocket upgrade headers should not be 101/200.
    let resp = c.get(server.url("/ws")).send().await.unwrap();
    let status = resp.status();
    assert!(
        status == StatusCode::BAD_REQUEST
            || status == StatusCode::UPGRADE_REQUIRED
            || status == StatusCode::METHOD_NOT_ALLOWED
            || status == StatusCode::NOT_FOUND,
        "plain GET /ws without upgrade should be rejected, got {status}"
    );
}
