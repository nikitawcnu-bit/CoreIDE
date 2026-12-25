# CorePair Server

`corepair-server` — MVP-бэкенд CorePair (pairing устройств/агентов для CoreIDE) на Rust (`axum` + `tokio`).

Что умеет сейчас:
- HTTP API для health/info/auth/pairing/agents.
- Auth в двух режимах: local in-memory (по умолчанию) или Supabase GoTrue proxy (если заданы env).
- Pairing по device code (`create` / `confirm` / `poll`) и in-memory реестр агентов.
- MCP JSON-RPC endpoint (`POST /mcp`) для базовых инструментов CorePair.
- Мобильная веб-панель (`/`, `/mobile`) для ручной проверки.
- WebSocket stub (`/ws`) для простых realtime-проверок.

Хранилище сейчас in-memory: пользователи, сессии, pairing codes и агенты теряются при перезапуске.

## Запуск

Требования: установленный Rust toolchain (stable).

```bash
cd corepair-server
cargo run
```

По умолчанию сервер слушает `0.0.0.0:8787` (порт меняется через `COREPAIR_PORT`).

Быстрая проверка:

```bash
curl http://127.0.0.1:8787/health
curl http://127.0.0.1:8787/info
```

Мобильная веб-панель:
- локально: `http://127.0.0.1:8787/mobile`
- с телефона в той же LAN: `http://<PC_IP>:8787/mobile`

## Конфигурация (env)

Используются только имена переменных (значения/секреты не храните в репозитории):

- `COREPAIR_PORT` — порт HTTP (по умолчанию `8787`).
- `RUST_LOG` — фильтр логов tracing (по умолчанию `info,tower_http=info,axum::rejection=trace,corepair_server=debug`).
- `COREPAIR_CORS_ORIGINS` — опциональный CSV allowlist origins для CORS.
  - если не задано или содержит `*` — permissive CORS;
  - если задан список, используются только валидные origins; при пустом/невалидном списке сервер уходит в permissive fallback с warning.
- `SUPABASE_URL` — URL проекта Supabase (включает Supabase auth mode при наличии пары).
- `SUPABASE_ANON_KEY` — anon/publishable key Supabase.

Режим auth:
- `supabase` — если заданы и `SUPABASE_URL`, и `SUPABASE_ANON_KEY`;
- `local` — если чего-то из пары нет (in-memory stub).

Пример запуска с env (PowerShell):

```powershell
$env:COREPAIR_PORT="8787"
$env:RUST_LOG="info"
$env:SUPABASE_URL="https://<project>.supabase.co"
$env:SUPABASE_ANON_KEY="<anon-or-publishable-key>"
cargo run
```

## HTTP API (фактические маршруты)

### System
- `GET /health` — статус, версия, время, uptime, `auth_mode`.
- `GET /version` — имя/версия.
- `GET /info` (также `/api/v1/info`, `/api/info`) — runtime info, endpoints, MCP metadata, stats.
- `GET /` и `GET /mobile` — мобильная веб-панель.
- `GET /ws` — WebSocket endpoint (stub).

### Auth
- `GET /api/v1/auth/config` — режим auth (`mode`, `supabase_configured`, `supabase_url` при наличии).
- `POST /api/v1/auth/register` — регистрация.
- `POST /api/v1/auth/login` — логин.
- `GET /api/v1/auth/me` — текущий пользователь (требует `Authorization: Bearer <token>`).
- `POST /api/v1/auth/logout` — logout.
  - Supabase mode: Bearer обязателен.
  - Local mode: Bearer опционален; если передан валидный локальный токен сессии — он отзывается.
- `POST /api/v1/auth/refresh` — refresh (только Supabase mode).

### Pairing / Agents
- `POST /api/v1/pair/device-code` — создать device code (без auth).
- `POST /api/v1/pair/confirm` — подтвердить user code и создать/вернуть агента (**требует owner Bearer token пользователя**).
- `POST /api/v1/pair/poll` — опрос статуса по `device_code` (без auth).
- `GET /api/v1/agents` — список агентов (**требует owner Bearer token пользователя**).
- `GET /api/v1/agents/:id` — получить агента (**требует owner Bearer token пользователя**).
- `DELETE /api/v1/agents/:id` — отозвать/удалить агента (**требует owner Bearer token пользователя**).
- `POST /api/v1/agents/heartbeat` — heartbeat агента (**требует `Authorization: Bearer <agent_access_token>`**).

## Форматы и валидация (кратко)

### Auth
- `POST /api/v1/auth/register` тело: `{ "email": string, "password": string, "display_name"?: string }`
- `POST /api/v1/auth/login` тело: `{ "email": string, "password": string }`
- `POST /api/v1/auth/refresh` тело: `{ "refresh_token": string }`
- Валидация:
  - `email`: trim, непустой, содержит `@`, домен с `.`, длина до 254, без пробелов/control chars.
  - `password`: 6..=256 символов.
  - `display_name`: trim; если пусто — берётся часть email до `@` (fallback `CorePair User`), обрезается до 64 символов.

Ответ auth (`AuthResponse`): `token`, `refresh_token?`, `expires_in?`, `user { id, email, display_name }`, `mode`.
- В local mode `refresh_token/expires_in` обычно отсутствуют.
- В supabase mode при включённом email confirmation signup может вернуть пустой `token` (сессия ещё не выдана).

### Pairing
- `POST /api/v1/pair/device-code` тело:
  - `device_name` (обяз., trim, max 80)
  - `platform` (обяз., trim+lowercase, max 40, `[a-z0-9_.-]`)
  - `client_version` (опц., trim, max 64)
  - `capabilities` (опц. массив строк, max 32 элемента, каждый до 64 символов)
- Ответ: `device_code` (`dc_*`), `user_code` (`XXXX-XXXX`), `verification_uri` (placeholder), `expires_in_seconds` (600), `interval_seconds` (5).
- `POST /api/v1/pair/confirm` тело: `{ "user_code": string, "device_name"?: string, "platform"?: string }`
  - `user_code`: trim+uppercase, max 32, допустимы `[A-Z0-9_-]`.
  - при подтверждении можно переопределить `device_name/platform` (валидируются теми же правилами).
- `POST /api/v1/pair/poll` тело: `{ "device_code": string }`
  - `device_code`: trim, max 128, допустимы `[A-Za-z0-9_-]`.
  - ответ: `status: "pending" | "confirmed"` (+ `retry_in_seconds` или `agent` + `access_token`).

### Agents
- `AgentDevice`: `id`, `name`, `platform`, `paired_at`, `last_seen_at`, `status`, `last_heartbeat_at?`, `client_version?`, `capabilities?`.
- `POST /api/v1/agents/heartbeat` тело (все поля опциональны): `{ "status"?: string, "client_version"?: string, "capabilities"?: string[] }`
  - статус нормализуется (`online/offline/paired/busy/idle`, неизвестное -> `online`).
  - `client_version`/`capabilities` очищаются и обрезаются по тем же лимитам.

### Ошибки
Ошибки API возвращаются как JSON:

```json
{ "error": "code", "message": "Human readable message" }
```

Частые коды: `invalid_credentials`, `invalid_token`, `missing_authorization`, `invalid_authorization`, `invalid_agent_token`, `user_already_exists`, `device_code_not_found`, `device_code_expired`, `agent_not_found`, `invalid_json`, `unsupported_media_type`, `refresh_not_supported`, `supabase_*`.

## MCP (JSON-RPC over HTTP)

`POST /mcp` принимает JSON-RPC payload.

Поддерживаемые методы:
- `initialize`
- `ping`
- `tools/list`
- `tools/call`
- `notifications/initialized`

Инструменты (`tools/list` / `tools/call`):
- `ping`
- `get_server_info`
- `server_status`
- `list_agents` (требует owner Bearer token пользователя)
- `get_agent` (требует owner Bearer token пользователя)
- `create_pair_code`
- `get_pair_status`
- `revoke_agent` (требует owner Bearer token пользователя)

Особенности поведения MCP:
- Если передан `Authorization: Bearer ...`, токен должен быть валидным (пользователь или агент). Иначе ошибка.
- Owner-only tools (`list_agents`, `get_agent`, `revoke_agent`) требуют именно пользовательский токен.
- Ошибки выполнения инструментов обычно возвращаются как tool-result с `isError: true` и `structuredContent.error/message`.
- JSON-RPC ошибки (`-32600/-32601/-32602/-32001`) используются для невалидного запроса/метода/параметров/невалидного bearer.

Примеры:

```bash
curl -X POST http://127.0.0.1:8787/mcp \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}'
```

```bash
curl -X POST http://127.0.0.1:8787/mcp \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"create_pair_code","arguments":{"device_name":"My Phone","platform":"android"}}}'
```

## WebSocket (`/ws`)

Текущий WS — лёгкий stub для проверки соединения:
- при подключении отправляет `hello`;
- принимает текст/JSON;
- JSON `{ "type": "ping" }` -> `pong`;
- JSON `{ "type": "hello" }` -> `hello_ack`;
- JSON `{ "type": "close" }` -> `bye`;
- неизвестный JSON type -> ошибка;
- plain text -> `ack`;
- binary -> ошибка `unsupported_binary`.

Ограничения WS: idle timeout 120s, max 256 сообщений на соединение, лимит размера текстового сообщения 16KB.

## Ограничения (важно)

- In-memory storage (без БД, без персистентности).
- Local auth — MVP stub: пароли хранятся в памяти в plaintext, нет восстановления/хеширования/lockout.
- Нет RBAC/мультитенантности и нет привязки агентов к конкретному пользователю-владельцу в модели данных (owner-check сейчас проверяет валидность user token, а не ownership записи агента).
- Подтверждение pairing доступно любому валидному user token (не только "владельцу устройства" в product-смысле).
- Нет rate limiting / audit log / полноценной security-политики.
- CORS по умолчанию permissive (`*`), если не настроен allowlist.
- `verification_uri` в pairing — placeholder.
- WS не является production event-bus и не имеет auth/подписок.

## Следующие шаги

1. Персистентное хранилище (SQLite/Postgres) + миграции.
2. Нормальный auth lifecycle (hashing паролей, expiry/rotation/revocation, rate limits).
3. Owner-bound модель данных (agents/pairing привязаны к user/tenant) + строгая authZ.
4. Auth для MCP/WS и ограничение чувствительных операций.
5. Audit log, наблюдаемость, production CORS/TLS профиль.
