# R4-14 - Server Core Infra (CorePair)

## Scope
- `corepair-server/src/main.rs`
- `corepair-server/src/state.rs`
- `corepair-server/src/models.rs`
- `corepair-server/src/error.rs`
- `corepair-server/Cargo.toml`

Other files were not modified.

## Changes

### 1) Config (env) with safe defaults and validation (`main.rs`)
- Added explicit `ServerConfig::from_env()` for runtime config parsing.
- `COREPAIR_PORT`:
  - default: `8787`;
  - empty/invalid value -> warning + safe default;
  - `0` is rejected -> warning + safe default.
- `COREPAIR_CORS_ORIGINS`:
  - empty/missing -> permissive CORS (default for local/mobile MVP);
  - comma-separated allowlist supported;
  - `*` explicitly enables permissive mode;
  - invalid entries are ignored with warning (no value echo beyond safe handling path; invalid entry content is not logged);
  - if all entries are invalid/empty -> fallback to permissive CORS with warning.
- `SUPABASE_URL` / `SUPABASE_ANON_KEY` are read by existing `supabase.rs` config loader (outside this subagent scope). This change does not log or expose their values.

### 2) Graceful shutdown (`main.rs`)
- Kept `axum::serve(...).with_graceful_shutdown(...)`.
- Shutdown signal handling hardened:
  - handles Ctrl+C;
  - handles SIGTERM on Unix;
  - logs shutdown reason (signal type only, no secrets).
- Server startup/shutdown errors are logged and exit cleanly.
- WebSocket connections are handled by `routes/ws.rs` (idle timeout/close frames/rate limits already implemented there); graceful server shutdown stops accepting new connections and allows in-flight work to drain.

### 3) State initialization and safety (`state.rs`)
- Reviewed state initialization (`AppState::new()` / `Default`) for safe startup: no panics, no secret logging.
- Removed an actually-unused dead method attempt was reverted after compile check showed cross-file usage (`routes/mcp.rs` uses `get_agent_by_token`), so no cross-module breakage was introduced.
- State keeps token/code values in memory only as needed for auth/pairing flow; no logging of tokens/codes/secrets was added.

### 4) Models / serde hardening (`models.rs`)
- Added `#[serde(default)]` for optional request fields where omission should deserialize as `None` (prevents unexpected parse failures for empty/minimal payloads):
  - `RegisterRequest.display_name`
  - `PairConfirmRequest.device_name`, `PairConfirmRequest.platform`
  - `AgentHeartbeatRequest.status`, `AgentHeartbeatRequest.client_version`, `AgentHeartbeatRequest.capabilities`
- Existing request validation remains in routes/state (length/charset/normalization). No panics introduced in model deserialization paths.

### 5) Unified error format and no internal leak (`error.rs`)
- Preserved unified JSON error shape via `ErrorResponse { error, message }`.
- Hardened unknown/internal error mapping:
  - unknown code in `ApiError::from_code(...)` is logged server-side (`code` only) and returns generic `internal_error` / `Internal server error` to client;
  - `ApiError::internal(...)` now returns a generic client-safe message (no internal details leakage).
- No secrets/tokens/codes are included in client-facing error messages.

### 6) Cargo metadata (`Cargo.toml`)
- Verified metadata is honest and clean (no mojibake):
  - `license = "Apache-2.0"`
  - description is plain ASCII and descriptive.

## Logging / secrets review (scope files)
- No logging of secrets, access tokens, refresh tokens, device codes, or user codes added.
- Startup logs include only bind address/endpoints/auth mode/supabase configured flag.
- CORS invalid-entry warnings do not print the invalid origin value.

## Validation
Run in `corepair-server/`:

```powershell
cargo check
```

Result:
- `Finished \`dev\` profile [unoptimized + debuginfo] target(s)` (success)
- No compilation errors

## Notes / residual risks (outside this scope)
- `routes/auth.rs` logs user email on some auth events (pre-existing, outside my files).
- `supabase.rs` includes raw response text in parse error construction (pre-existing, outside my files); not logged by my changes, but worth hardening in a dedicated pass.
- WS shutdown behavior on server stop is currently based on connection/task termination; explicit server-wide WS close broadcast would require changes in `routes/ws.rs`.
