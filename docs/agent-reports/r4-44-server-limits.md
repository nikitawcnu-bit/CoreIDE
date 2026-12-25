# R4-44 — Server limits / anti-spam hardening (corepair-server)

## Scope (only these files touched)
- `corepair-server/src/state.rs`
- `corepair-server/src/error.rs`

No secrets added. No git commit.

## What was implemented

### 1) In-memory rate limit / anti-spam (fixed window, no external deps)
Added simple per-key fixed-window counters in `InnerState` (`rate_limits: HashMap<String, RateBucket>`) with lazy cleanup of stale buckets.

Sensitive operations protected:
- `register_user` — key `register:{normalized_email}`, limit 10 / 60 min.
- `login_user` — key `login:{normalized_email}`, limit 20 / 10 min.
- `confirm_device_code` — key `pair_confirm:{normalized_user_code}`, limit 30 / 10 min.
- `poll_device_code` — key `pair_poll:{device_code}`, limit 120 / 10 min.
- `create_device_code` — key `device_code_create:{platform}:{normalized_device_name}` with anti-spam throttling counter (30 / 10 min). Because this method's public signature is non-`Result` (kept for route compatibility), over-limit requests do **not** store a pending code and return a response with `expires_in_seconds=0` (no memory growth / no usable pairing session). Result-based ops return explicit 429 via `ApiError`.

### 2) Memory growth limits (caps)
Added conservative in-memory caps:
- `MAX_USERS = 5000`
- `MAX_SESSIONS = 10000`
- `MAX_PENDING_DEVICE_CODES = 2000`
- `MAX_AGENTS = 5000`
- `MAX_RATE_LIMIT_KEYS = 20000`

Enforced in state:
- Register rejects when user/session cap is reached.
- Login rejects when session cap is reached.
- Confirm rejects when agent cap is reached.
- Pending device codes are bounded by lazy cleanup + eviction of oldest unconfirmed/expired entries before insertion.

### 3) Lazy cleanup (on access)
- Expired pending device codes: existing cleanup retained and used (also removes index entries).
- Rate-limit buckets: stale buckets cleaned lazily; hard cap eviction if map grows too large.
- Local sessions: added `session_created_at` metadata + lazy TTL cleanup (`SESSION_TTL_HOURS = 7 days`), orphan metadata cleanup, and bounded eviction fallback. Cleanup runs on auth/session access paths and stats.
- `user_by_token` now performs lazy session cleanup/TTL check (signature preserved).

### 4) Clear 429 errors via `ApiError`
`ApiError::from_code` now maps rate/limit codes to `429 Too Many Requests`:
- `rate_limited` -> "Too many requests. Please try again later."
- `user_limit_reached` -> clear server limit message
- `session_limit_reached` -> clear server limit message
- `agent_limit_reached` -> clear server limit message

This keeps route handlers unchanged (`map_err(|code| ApiError::from_code(&code))` still works).

## Public signature compatibility (preserved)
Preserved existing public signatures used by routes, including:
- `AppState::register_user(email, password, display_name) -> Result<(User, String), String>`
- `AppState::login_user(email, password) -> Result<(User, String), String>`
- `AppState::create_device_code(...) -> DeviceCodeResponse`
- `AppState::confirm_device_code(...) -> Result<(AgentDevice, String), String>`
- `AppState::poll_device_code(...) -> Result<PairPollResult, String>`
- other existing state getters/stats/revoke methods.

## Verification (required)
Run in `corepair-server/`:

```powershell
cargo check
cargo test
```

Result (local run):
- `cargo check`: PASS (exit code 0; only pre-existing dead_code warnings in other modules)
- `cargo test`: PASS
  - `12 passed; 0 failed` (API integration tests)
  - `9 passed; 0 failed` (additional integration tests)

## Notes / risk
- Rate limiting is in-memory and per-process (resets on restart), which matches the current in-memory MVP state.
- `create_device_code` cannot emit 429 without changing its return signature (routes expect a plain response). It is hardened via bounded storage + anti-spam no-store fallback; all other targeted sensitive Result-based operations return explicit 429.
- Local session TTL cleanup is lazy (on access), as requested.