# R4-66 — server error/model cleanup

## Scope
- `corepair-server/src/error.rs`
- `corepair-server/src/models.rs`

No other files were modified. No git commit was created.

## What was done

### 1) `error.rs` — unified `ApiError` messages (safe/neutral/short)
- Normalized `ApiError::from_code(...)` messages to a single neutral style (short, no internal details).
- Removed internal config detail from `refresh_not_supported` message:
  - before: exposed Supabase configuration detail
  - after: `Refresh is not available`
- Kept machine-readable error `code` values unchanged (contract-preserving).
- Kept status mapping unchanged.
- Confirmed `429 rate_limited` exists and is clear:
  - `ApiError::too_many_requests(...)` maps to `429 Too Many Requests`
  - `from_code("rate_limited")` returns `429` with message `Too many requests. Please try again later`

Examples of normalized messages (from `from_code`):
- `invalid_authorization` -> `Invalid authorization header`
- `missing_authorization` -> `Authorization required`
- `device_code_not_found` / `device_code_expired` -> `Pairing code not found` / `Pairing code expired`
- `*_limit_reached` -> neutral `<X> limit reached. Please try again later`

### 2) `models.rs` — dead_code allows review
- Reviewed `#[allow(dead_code)]` usage in `models.rs`.
- Current allows remain only on genuinely unused response-shape structs: `HealthResponse`, `InfoResponse`, `InfoEndpoints`, `McpInfo`.
- Did **not** remove these allows because:
  - `corepair-server/src/routes/health.rs` is outside this subagent scope and currently builds JSON manually (does not use these types).
  - Removing allows without wiring the types would fail/worsen lint cleanliness; removing the types would be a larger contract/shape change than needed.
- No dead_code allows in `error.rs`.

## Contract/safety notes
- No secrets added.
- No API error codes changed.
- No HTTP status mappings changed.
- Only human-readable messages in `error.rs` canonical mapping were adjusted for consistency/safety.
- Some routes still construct inline `ApiError` messages outside this scope (e.g. `auth.rs`, `pairing.rs`, `mcp.rs`, `util.rs`), so full message-text uniformity across the whole server is not complete within allowed file scope. `from_code(...)` is now consistent.

## Verification
Ran in `corepair-server/`:

- `cargo check` ✅ (passes; finished dev profile)
- `cargo test` ✅
  - unit tests: `0 passed`
  - `tests/api_integration.rs`: `12 passed`
  - `tests/api_more_integration.rs`: `9 passed`
  - `tests/api_wave45_limits.rs`: `8 passed`
  - total: **29 passed, 0 failed**

## Result
Small, safe cleanup completed within scope: `ApiError` canonical messages are unified and free of internal details, `429 rate_limited` remains explicit, and dead_code allows in `models.rs` were limited/reviewed with no contract-breaking refactor outside owned files.
