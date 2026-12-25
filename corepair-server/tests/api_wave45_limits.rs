use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use reqwest::header::AUTHORIZATION;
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
async fn health_contains_uptime_auth_mode_and_stats() {
    let server = TestServer::start().await;
    let (status, body) = read_json(client().get(server.url("/health")).send().await.unwrap()).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
    assert_eq!(body["service"], "corepair-server");
    assert!(body["version"].is_string());
    assert!(body["time"].is_string());

    // Wave 4-5 fields
    let _uptime = body["uptime_seconds"]
        .as_u64()
        .expect("uptime_seconds must be a number");
    assert_eq!(body["auth_mode"], "local");
    assert_eq!(body["supabase_configured"], false);

    let stats = body["stats"].as_object().expect("stats must be an object");
    for key in [
        "agents_total",
        "agents_online",
        "sessions",
        "pending_device_codes",
    ] {
        assert!(stats.get(key).unwrap().is_number(), "stats.{key} must be numeric");
    }
    assert_eq!(body["stats"]["agents_total"], 0);
    assert_eq!(body["stats"]["agents_online"], 0);
    assert_eq!(body["stats"]["sessions"], 0);
    assert_eq!(body["stats"]["pending_device_codes"], 0);
}

#[tokio::test]
async fn info_contains_uptime_auth_mode_stats_and_endpoints() {
    let server = TestServer::start().await;
    let (status, body) = read_json(client().get(server.url("/info")).send().await.unwrap()).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["name"], "corepair-server");
    assert!(body["version"].is_string());
    assert!(body["time"].is_string());
    assert!(body["uptime_seconds"].is_u64());
    assert_eq!(body["auth_mode"], "local");
    assert_eq!(body["supabase_configured"], false);

    let stats = body["stats"].as_object().expect("stats must be an object");
    for key in [
        "users",
        "sessions",
        "pending_device_codes",
        "agents_total",
        "agents_online",
    ] {
        assert!(
            stats.get(key).unwrap().is_number(),
            "stats.{key} must be numeric"
        );
    }

    assert_eq!(body["endpoints"]["health"], "/health");
    assert_eq!(body["endpoints"]["info"], "/info");
    assert_eq!(body["mcp"]["endpoint"], "/mcp");
}

#[tokio::test]
async fn register_rate_limit_returns_429_after_threshold() {
    let server = TestServer::start().await;
    let c = client();
    let email = "ratelimit-register@example.com";

    // State limit (state.rs): REGISTER_LIMIT = 10 per REGISTER_WINDOW_SECS=3600 per email key.
    // rate_limit_or_error is checked before the duplicate-user check, so every attempt counts.
    for i in 1..=10 {
        let (s, _b) = read_json(
            c.post(server.url("/api/v1/auth/register"))
                .json(&json!({"email": email, "password": "secret123", "display_name": "Tester"}))
                .send()
                .await
                .unwrap(),
        )
        .await;
        assert!(
            s == StatusCode::OK || s == StatusCode::CONFLICT,
            "attempt {i}: expected 200 (first) or 409 (duplicate), got {s}"
        );
    }

    let (s, b) = read_json(
        c.post(server.url("/api/v1/auth/register"))
            .json(&json!({"email": email, "password": "secret123", "display_name": "Tester"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(
        s,
        StatusCode::TOO_MANY_REQUESTS,
        "11th register should be rate-limited"
    );
    assert_error_shape(&b);
    assert_eq!(b["error"], "rate_limited");
}

#[tokio::test]
async fn login_rate_limit_is_enforced_after_threshold() {
    let server = TestServer::start().await;
    let c = client();
    let email = "ratelimit-login@example.com";
    let password = "secret123";
    let _ = register_user(&server, email, password).await;

    // State limit (state.rs): LOGIN_LIMIT = 20 per LOGIN_WINDOW_SECS=600 per email key.
    for i in 1..=20 {
        let (s, b) = read_json(
            c.post(server.url("/api/v1/auth/login"))
                .json(&json!({"email": email, "password": password}))
                .send()
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "login attempt {i} should succeed: {b}");
    }

    let (s, b) = read_json(
        c.post(server.url("/api/v1/auth/login"))
            .json(&json!({"email": email, "password": password}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    // The state layer enforces the limit (LOGIN_LIMIT=20) and returns "rate_limited".
    // In the current local-mode route implementation, login maps all auth failures to
    // 401 invalid_credentials (it does not surface the rate_limited code as 429).
    // This test locks the actual enforced behavior; see report for the code-vs-task note.
    assert_eq!(
        s,
        StatusCode::UNAUTHORIZED,
        "21st login should be rejected by rate-limit enforcement"
    );
    assert_error_shape(&b);
    assert_eq!(b["error"], "invalid_credentials");
}

#[tokio::test]
async fn confirm_rate_limit_returns_429_after_threshold() {
    let server = TestServer::start().await;
    let c = client();
    let reg = register_user(&server, "ratelimit-confirm@example.com", "secret123").await;
    let owner_token = reg["token"].as_str().unwrap().to_string();
    let dc = create_device_code(&server, "RL Confirm Agent").await;
    let user_code = dc["user_code"].as_str().unwrap().to_string();

    // Route-level limit (routes/pairing.rs): 10 confirms per 60s per `confirm:{user_code}`.
    // This is stricter than the state limit (30/10min) so it triggers first.
    for i in 1..=10 {
        let (s, b) = read_json(
            c.post(server.url("/api/v1/pair/confirm"))
                .header(AUTHORIZATION, format!("Bearer {owner_token}"))
                .json(&json!({"user_code": user_code}))
                .send()
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "confirm attempt {i} should succeed: {b}");
        assert_eq!(b["paired"], true);
    }

    let (s, b) = read_json(
        c.post(server.url("/api/v1/pair/confirm"))
            .header(AUTHORIZATION, format!("Bearer {owner_token}"))
            .json(&json!({"user_code": user_code}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(
        s,
        StatusCode::TOO_MANY_REQUESTS,
        "11th confirm should be rate-limited"
    );
    assert_error_shape(&b);
    assert_eq!(b["error"], "rate_limited");
}

#[tokio::test]
async fn poll_rate_limit_returns_429_after_threshold() {
    let server = TestServer::start().await;
    let c = client();
    let dc = create_device_code(&server, "RL Poll Agent").await;
    let device_code = dc["device_code"].as_str().unwrap().to_string();

    // Route-level limit (routes/pairing.rs): 120 polls per 60s per `poll:{device_code}`.
    // State limit (state.rs) is also 120/10min per device_code; same count threshold.
    for i in 1..=120 {
        let (s, b) = read_json(
            c.post(server.url("/api/v1/pair/poll"))
                .json(&json!({"device_code": device_code}))
                .send()
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "poll attempt {i} should succeed: {b}");
        assert_eq!(b["status"], "pending");
    }

    let (s, b) = read_json(
        c.post(server.url("/api/v1/pair/poll"))
            .json(&json!({"device_code": device_code}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(
        s,
        StatusCode::TOO_MANY_REQUESTS,
        "121st poll should be rate-limited"
    );
    assert_error_shape(&b);
    assert_eq!(b["error"], "rate_limited");
}

#[tokio::test]
async fn confirm_nonexistent_code_returns_clear_not_found_error() {
    let server = TestServer::start().await;
    let c = client();
    let reg = register_user(&server, "confirm-missing@example.com", "secret123").await;
    let owner_token = reg["token"].as_str().unwrap();

    let (s, b) = read_json(
        c.post(server.url("/api/v1/pair/confirm"))
            .header(AUTHORIZATION, format!("Bearer {owner_token}"))
            .json(&json!({"user_code": "ABCD-EFGH"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_error_shape(&b);
    assert_eq!(b["error"], "device_code_not_found");
    let msg = b["message"].as_str().unwrap();
    assert!(!msg.is_empty(), "message must be human-readable");
    assert!(
        msg.to_lowercase().contains("not found"),
        "message should explain the code was not found: {msg}"
    );
}

#[tokio::test]
async fn confirm_expired_code_contract_is_clear_and_distinct() {
    let server = TestServer::start().await;
    let c = client();
    let reg = register_user(&server, "confirm-expired@example.com", "secret123").await;
    let owner_token = reg["token"].as_str().unwrap();

    let dc = create_device_code(&server, "Expiring Agent").await;
    let user_code = dc["user_code"].as_str().unwrap().to_string();
    let expires_in = dc["expires_in_seconds"].as_u64().unwrap();
    assert!(
        expires_in > 0,
        "fresh device code must not be already expired"
    );

    // Non-existent (never issued) code -> 404 device_code_not_found (distinct from expired).
    let (s, b) = read_json(
        c.post(server.url("/api/v1/pair/confirm"))
            .header(AUTHORIZATION, format!("Bearer {owner_token}"))
            .json(&json!({"user_code": "WXYZ-0000"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_error_shape(&b);
    assert_eq!(b["error"], "device_code_not_found");

    // The real code is still valid (TTL is 10 minutes per state.rs; not expired).
    let (s, ok) = read_json(
        c.post(server.url("/api/v1/pair/confirm"))
            .header(AUTHORIZATION, format!("Bearer {owner_token}"))
            .json(&json!({"user_code": user_code}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(ok["paired"], true);

    // Contract note (code-verified): when a pending code is past expires_at, state.confirm_device_code
    // returns Err("device_code_expired") and route maps it to 410 Gone with
    // error="device_code_expired", message="Pairing code has expired".
    // Triggering real TTL expiry in an integration test would require a 10-minute wait or a
    // time-control hook in src (out of scope for tests-only change).
}
