# R4-59 — WS/MCP MVP hardening

**Agent:** r4 subagent #59 (WS/MCP)  
**Scope (only):** `corepair-server/src/routes/ws.rs`, `corepair-server/src/routes/mcp.rs`  
**No git commit. No secrets.**

## Task

1. WS: accept/respond to simple JSON messages (`ping`/`pong`, `hello` with version), close with a clear reason on unknown format, keep existing limits.
2. MCP: ensure responses are stable and client-friendly (`tools/list` and `tools/call` consistent), JSON-RPC errors are аккуратные.
3. Do not break existing tests; `cargo check` + `cargo test` in `corepair-server/` must stay green.

## Changes

### `corepair-server/src/routes/ws.rs`

- Kept all existing limits unchanged:
  - `WS_IDLE_TIMEOUT = 120s`
  - `WS_MAX_TEXT_BYTES = 16 * 1024`
  - `WS_MAX_MESSAGES_PER_CONNECTION = 256`
  - `max_message_size` / `max_frame_size` on upgrade
  - idle-timeout close (`1001`, reason `idle timeout`)
  - message-count close (`1008`, reason `message limit exceeded`)
  - oversized-text error response (`message_too_large`)
- Added structured WS reply handling (`WsReply`) so the handler can send a JSON response and then close with an explicit code/reason when required.
- **JSON protocol (text frames):** messages must be a JSON object with a non-empty string `type`.
- **Supported message types:**
  - `ping` → `{"type":"pong","ok":true,"service":"corepair-server","version":<pkg>,"time":...}`
  - `hello` → `{"type":"hello_ack","ok":true,"service":"corepair-server","version":<pkg>,"time":...,"message":"CorePair WebSocket ready"}`; optionally echoes `client_version` / `client` (trimmed, length-limited) for diagnostics.
  - `close` → sends `bye` then closes with `1000` / `client requested close`.
- **Unknown/invalid format now closes with a clear reason** (task requirement):
  - invalid JSON / non-object JSON / missing `type` → error `invalid_format`/`invalid_message`, close `1003` / `invalid message format`.
  - oversized/invalid type name → error `invalid_message_type`, close `1008` / `invalid message type`.
  - unknown message type → error `unknown_message_type` (includes `received_type` and `supported_types`), close `1008` / `unknown message type`.
- Connect-time hello message kept (includes `service`, `version`, `time`).
- Binary frames: still rejected with a clear JSON error (`unsupported_binary`); connection remains open (not a JSON text-format case).
- Ping/Pong control frames preserved.

### `corepair-server/src/routes/mcp.rs`

- Made request parsing JSON-RPC-friendlier: handler now accepts `AppJson<Value>` and parses manually via `parse_rpc_request(...)` so malformed JSON-RPC structures return JSON-RPC errors (instead of only generic HTTP extractor behavior for shape issues).
  - Validates request is an object.
  - Validates `jsonrpc == "2.0"` when present (tolerates absent field for MVP clients).
  - Validates `method` is present and a string.
  - Validates `params` is object/array/null when present.
  - Returns `-32600 Invalid Request` with normalized id on structural errors.
- Kept tolerant notification behavior (no-id requests get a null-id success/ack payload) to avoid breaking simple curl/mobile clients; this was existing behavior.
- Kept JSON-RPC method errors аккуратные:
  - invalid method name → `-32600`
  - unknown method → `-32601` (`Method not found: ...`)
  - bad tool params/name/args shape → `-32602`
  - invalid provided bearer token → `-32001` with `data.code`
- `tools/list` and `tools/call` remain consistent (same 8 tools): `ping`, `get_server_info`, `server_status`, `list_agents`, `get_agent`, `create_pair_code`, `get_pair_status`, `revoke_agent`.
- Tool execution/authorization/validation failures are returned as MCP tool results with `isError: true` + structured content (RPC success envelope), which is client-friendly and consistent with existing pattern.
- `ping` method result includes `service` and `time` (stable, diagnostic-friendly). `get_server_info` tool result remains aligned with existing endpoint/method metadata.
- Preserved existing argument validation/truncation/UUID checks and owner-token gating for agent-management tools.

## What was intentionally NOT changed

- No auth/state/pairing logic changes.
- No new routes, no secrets, no config changes.
- No git commit.
- No edits outside the two allowed files.

## Verification

Run in `corepair-server/`:

- `cargo check` — **PASS** (`EXIT:0`).
- `cargo test` — **PASS** (`CARGO_TEST_EXIT:0`).
  - unit tests: 0 passed
  - `tests/api_integration.rs`: 12 passed
  - `tests/api_more_integration.rs`: 9 passed
  - `tests/api_wave45_limits.rs`: 8 passed
  - total: **29 passed, 0 failed**

Note: the first `cargo test` invocation showed a stale compiled test name from a previous binary (`login_rate_limit_returns_429_after_threshold`); a clean rerun compiled the current on-disk test (`login_rate_limit_is_enforced_after_threshold`) and the full suite passed.

## Risks / follow-ups (not in scope)

- WS is now strict about JSON-object messages with `type`; plain-text clients that previously got an `ack` will receive an `invalid_format` error and close. This matches the requested "unknown format -> close with clear reason" MVP contract.
- MCP still returns a JSON-RPC-shaped body for notifications (tolerant behavior) instead of silence; preserved intentionally for compatibility with simple clients.
- No new WS/MCP integration tests were added (tests were not in scope / only the two files were allowed).
