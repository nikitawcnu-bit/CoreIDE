# R4-78 — Integration tests for WS `/ws` and MCP JSON-RPC `/mcp`

## Scope (owned files only)
- `corepair-server/tests/api_ws_mcp_integration.rs` (new)
- `docs/agent-reports/r4-78-tests-ws.md` (this report)

No changes to `src/**`, no changes to `Cargo.toml`, no git commits.

## What was added

New integration test file: `corepair-server/tests/api_ws_mcp_integration.rs` (11 tests).

### WS `/ws` (HTTP-level + real handshake without new deps)

`tokio-tungstenite` is not in the project dependencies and `Cargo.toml` was not modified. The task allowed HTTP-level WS tests and/or using what is already available. I added both:

- **HTTP-level (route existence / rejection contract):**
  - `ws_route_exists_and_rejects_plain_get_without_upgrade` — `GET /ws` without WebSocket upgrade headers is rejected with `400 Bad Request` / `426 Upgrade Required` and is **not** `404` (route exists). Complements the existing looser test `ws_without_upgrade_returns_rejection` in `api_more_integration.rs`.
  - `ws_route_rejects_post_method` — `POST /ws` returns `405 Method Not Allowed` (route is registered as GET only).

- **Real WS handshake over raw TCP (no new dependency; uses `tokio::net::TcpStream` already in deps):**
  - `ws_handshake_hello_ping_and_close` — performs an HTTP/101 upgrade, reads the server `hello` frame, sends `{"type":"ping"}` and verifies `pong`, sends `{"type":"hello","client":...,"version":...}` and verifies `hello_ack` with echoed client fields, sends `{"type":"close"}` and verifies `bye`.
  - `ws_unknown_message_type_returns_error` — sends `{"type":"wat"}` and verifies structured error (`type=error`, `error=unknown_message_type`, `received_type=wat`, `supported_types` present).

The raw WS helper implements minimal RFC6455 client-side framing (masked client text frames, unmasked server text frame parsing) and buffers any bytes read past the HTTP handshake boundary, so it does not depend on packet boundaries.

### MCP JSON-RPC `/mcp` (ping/hello behavior)

- `mcp_ping_returns_pong` — JSON-RPC `method="ping"` returns `result.pong=true`, `result.ok=true`, `service=corepair-server`, and a `time` field.
- `mcp_initialize_returns_server_info_and_capabilities` — JSON-RPC `method="initialize"` (MCP handshake/"hello") returns `protocolVersion=2024-11-05`, `serverInfo.name/version`, and `capabilities.tools.listChanged=false`.
- `mcp_notifications_initialized_is_acknowledged` — `notifications/initialized` returns `ok=true`.
- `mcp_tools_list_exposes_ping_and_server_tools` — `tools/list` exposes `ping` and `get_server_info`.
- `mcp_tools_call_ping_returns_pong_payload` — `tools/call` for `ping` returns a tool result with `structuredContent.pong=true`.
- `mcp_unknown_method_returns_method_not_found` — unknown method returns JSON-RPC error `-32601 Method not found`.
- `mcp_notification_without_id_is_tolerated` — request without `id` is tolerated (server returns null-id success payload), matching current server behavior.

## Test run (green)

Command (from `corepair-server/`):

```powershell
cargo test -- --test-threads=1
```

Result summary:

- `api_integration.rs`: **12 passed; 0 failed**
- `api_more_integration.rs`: **9 passed; 0 failed**
- `api_wave45_limits.rs`: **8 passed; 0 failed**
- `api_ws_mcp_integration.rs`: **11 passed; 0 failed** (new)
- unit/doctests: 0

**Total: 40 passed, 0 failed** (existing 29 + 11 new). `cargo test` green.

## Notes / risks

- **No new dependencies.** WS tests use raw `tokio::net::TcpStream` + manual HTTP upgrade/frame handling.
- **Flake hardening (owned test only).** While running the full suite in parallel, I observed transient "server did not become ready" / port-race symptoms (and one pre-existing test showed cross-talk symptoms consistent with ephemeral-port collision when run in parallel). I hardened only `api_ws_mcp_integration.rs` TestServer startup with a small retry on early-exit/timeout; I did not modify existing tests.
- **Pre-existing flake observation (not caused by this change).** `cors_allowlist_restricts_to_configured_origin` (existing, in `api_integration.rs`) failed once during a parallel full run with `allow_origin="*"` but passed immediately when run alone; this is consistent with the existing port-pick/drop race pattern in that test harness. No source/test files outside my owned scope were changed.
- **WS protocol covered at integration level:** handshake accept, server hello, `ping->pong`, `hello->hello_ack` (including echoed client name/version), `close->bye`, and unknown-type error. Deeper WS behaviors (idle timeout, message size/rate limits, binary rejection) are enforced in `src/routes/ws.rs` but were not forced here to keep tests fast/deterministic and within the "no new deps / don't touch src" constraint.
- **MCP covered at JSON-RPC level:** `ping`, `initialize` (hello/handshake), `notifications/initialized`, `tools/list`, `tools/call ping`, unknown-method error, and notification-without-id tolerance.

## How to run just the new tests

```powershell
cd corepair-server
cargo test --test api_ws_mcp_integration
```
