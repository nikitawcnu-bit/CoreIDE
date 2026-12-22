# CorePair Server

`corepair-server` is the MVP backend for CorePair (device/agent pairing for CoreIDE).
It provides:

- Auth (Supabase GoTrue proxy) with local in-memory fallback
- Device-code pairing flow (create / confirm / poll)
- Agent registry (list / get / heartbeat / revoke)
- MCP-style JSON-RPC endpoint for tool discovery and calls
- Mobile web page (`/mobile`) for quick manual testing
- WebSocket endpoint for lightweight realtime experiments

Current storage is in-memory (no database yet). This is intentional for MVP iteration.

## Run

Requirements: Rust toolchain (stable).

```bash
cd corepair-server
cargo run
```

Default listen address: `0.0.0.0:8787`.

Quick check:

```bash
curl http://127.0.0.1:8787/health
curl http://127.0.0.1:8787/info
```

Mobile test page:

- Local: `http://127.0.0.1:8787/mobile`
- From phone on same LAN: `http://<PC_IP>:8787/mobile`

## Configuration

Environment variables:

- `COREPAIR_PORT` - HTTP port (default: `8787`)
- `RUST_LOG` - tracing filter (default: `info,tower_http=info,axum::rejection=trace,corepair_server=debug`)
- `COREPAIR_CORS_ORIGINS` - optional comma-separated allowed origins (default: permissive `*`)
- `SUPABASE_URL` - Supabase project URL (enables Supabase auth mode)
- `SUPABASE_ANON_KEY` - Supabase anon/publishable key

If both `SUPABASE_URL` and `SUPABASE_ANON_KEY` are set, auth endpoints proxy to Supabase.
Otherwise the server uses local in-memory auth (stub).

## HTTP API

### System
- `GET /health` - health/status + uptime + auth mode
- `GET /version` - service name/version
- `GET /info` - server info, endpoints, MCP metadata, runtime stats
- `GET /mobile` (and `/`) - mobile web test page
- `GET /ws` - WebSocket endpoint (hello/ack/ping JSON messages)

### Auth
- `GET /api/v1/auth/config` - auth mode/config (no secrets)
- `POST /api/v1/auth/register` - register (Supabase or local fallback)
- `POST /api/v1/auth/login` - login (Supabase or local fallback)
- `GET /api/v1/auth/me` - current user (Bearer token)
- `POST /api/v1/auth/logout` - logout (Supabase revoke / local session revoke)
- `POST /api/v1/auth/refresh` - refresh token (Supabase mode only)

### Pairing / Agents
- `POST /api/v1/pair/device-code` - create device code for a client
- `POST /api/v1/pair/confirm` - confirm user code and pair an agent
- `POST /api/v1/pair/poll` - poll pairing status by `device_code`
- `GET /api/v1/agents` - list paired agents
- `GET /api/v1/agents/:id` - get one agent
- `DELETE /api/v1/agents/:id` - revoke/delete agent
- `POST /api/v1/agents/heartbeat` - agent heartbeat (Bearer agent token)

## MCP (JSON-RPC over HTTP)

`POST /mcp` accepts JSON-RPC requests.

Supported methods:
- `initialize`
- `ping`
- `tools/list`
- `tools/call`
- `notifications/initialized` (tolerated)

Supported tools (`tools/call`):
- `ping`
- `get_server_info`
- `server_status`
- `list_agents`
- `get_agent`
- `create_pair_code`
- `get_pair_status`
- `revoke_agent`

Example: list tools

```bash
curl -X POST http://127.0.0.1:8787/mcp \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}'
```

Example: create pair code

```bash
curl -X POST http://127.0.0.1:8787/mcp \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"create_pair_code","arguments":{"device_name":"My Phone","platform":"android"}}}'
```

Example: poll pair status

```bash
curl -X POST http://127.0.0.1:8787/mcp \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_pair_status","arguments":{"device_code":"dc_xxx"}}}'
```

## Mobile pairing flow (MVP)

1. Client calls `POST /api/v1/pair/device-code` with `device_name` and `platform`.
2. Server returns `device_code`, `user_code`, and polling interval.
3. User confirms code via `POST /api/v1/pair/confirm` (or via UI flow later).
4. Client polls `POST /api/v1/pair/poll` with `device_code` until status is `confirmed`.
5. Client receives `access_token` (agent token) and uses it for heartbeat.

## Notes / Limitations

- In-memory storage only (restart clears users/sessions/agents/pair codes)
- Local auth is a stub (no password hashing, no real account recovery)
- No RBAC / multi-tenant separation yet
- No persistent audit log yet
- WebSocket is a minimal echo/ack transport, not a full agent protocol

## Next steps

1. Add persistent storage (SQLite/Postgres)
2. Move local auth to secure password hashing + real session lifecycle
3. Add user-bound agent ownership and authorization checks
4. Expand MCP tool surface for real CoreIDE actions
5. Add rate limiting, audit events, and production CORS/TLS deployment profile
