# CorePair Server

`corepair-server` — минимальный сервер (MVP/stub) для проекта **CorePair**: подключение и сопряжение устройств/агентов CoreIDE.

## Что это

CorePair нужен как безопасный слой между клиентами CoreIDE (desktop/mobile), локальными агентами и будущим MCP/agent bridge.

Текущая версия — in-memory каркас без постоянной БД.

## Возможности

- HTTP API на `axum` + `tokio`.
- Health/version endpoints:
  - `GET /health`
  - `GET /version`
- Auth stub (in-memory):
  - `POST /api/v1/auth/register`
  - `POST /api/v1/auth/login`
  - `GET /api/v1/auth/me`
- Pairing stub (device-code flow):
  - `POST /api/v1/pair/device-code`
  - `POST /api/v1/pair/confirm`
  - `GET /api/v1/agents`
- MCP-style JSON-RPC endpoint:
  - `POST /mcp`
  - методы: `initialize`, `ping`, `tools/list`, `tools/call`
  - инструменты (`tools/call`): `ping`, `get_server_info`, `list_agents`, `create_pair_code`
- Мобильная web-страница (Liquid Glass UI, русский интерфейс):
  - `GET /` и `GET /mobile`
  - проверка здоровья сервера
  - создание кода сопряжения
  - просмотр списка агентов
  - быстрая проверка MCP (`tools/list`)
- WebSocket stub: `GET /ws` (hello/ack).

## Быстрый старт

Требования: установленный Rust toolchain (stable).

```bash
cd corepair-server
cargo run
```

По умолчанию сервер слушает `0.0.0.0:8787`.

Проверка:

```bash
curl http://127.0.0.1:8787/health
curl http://127.0.0.1:8787/version
```

Мобильная панель:

- локально: `http://127.0.0.1:8787/mobile`
- с телефона в той же сети: `http://<IP_ПК>:8787/mobile`

## Переменные окружения

- `COREPAIR_PORT` — порт HTTP-сервера (по умолчанию `8787`).
- `RUST_LOG` — уровень логов (`info`, `debug`, `corepair_server=debug` и т.д.).

Пример (PowerShell):

```powershell
$env:COREPAIR_PORT="8787"
$env:RUST_LOG="info"
cargo run
```


## Supabase Auth (optional)

By default the server uses local in-memory auth (stub). To enable Supabase Auth, set env vars before start:

- `SUPABASE_URL` - your Supabase project URL (example: `https://xxxx.supabase.co`)
- `SUPABASE_ANON_KEY` - public anon key (safe for client-side use with RLS)

Optional:
- `COREPAIR_PORT` - server port (default `8787`)
- `RUST_LOG` - log level

PowerShell example:

```powershell
$env:SUPABASE_URL="https://YOUR_PROJECT.supabase.co"
$env:SUPABASE_ANON_KEY="YOUR_ANON_KEY"
$env:COREPAIR_PORT="8787"
cargo run
```

When Supabase is configured, these endpoints proxy to Supabase GoTrue:
- `POST /api/v1/auth/register` -> `/auth/v1/signup`
- `POST /api/v1/auth/login` -> `/auth/v1/token?grant_type=password`
- `GET /api/v1/auth/me` -> `/auth/v1/user`
- `POST /api/v1/auth/logout` -> `/auth/v1/logout`
- `POST /api/v1/auth/refresh` -> `/auth/v1/token?grant_type=refresh_token`
- `GET /api/v1/auth/config` -> returns current auth mode (no secrets)

If `SUPABASE_URL` / `SUPABASE_ANON_KEY` are not set, the server falls back to local in-memory auth.

### Supabase setup checklist (what to do in Supabase)

1. Create a Supabase project.
2. In Project Settings -> API copy:
   - Project URL -> `SUPABASE_URL`
   - `anon` public key -> `SUPABASE_ANON_KEY`
3. In Authentication -> Providers enable Email provider.
4. (Recommended for quick local testing) In Authentication -> Providers -> Email disable "Confirm email", or be ready to confirm email before login.
5. Start `corepair-server` with env vars and open `/mobile`.
6. Register/login from the mobile page. Session is stored in browser localStorage.

Notes:
- Do NOT use `service_role` key in CorePair server/mobile client.
- This is a minimal auth shell/proxy for MVP; production needs RLS policies, proper session handling, and rate limiting.

## MCP endpoint (пример)

`POST /mcp` принимает JSON-RPC-подобный запрос.

Пример `tools/list`:

```bash
curl -X POST http://127.0.0.1:8787/mcp \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}'
```

Пример `tools/call` (`create_pair_code`):

```bash
curl -X POST http://127.0.0.1:8787/mcp \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"create_pair_code","arguments":{"device_name":"My Phone","platform":"android"}}}'
```

## Ограничения текущей версии

- Нет постоянной БД (всё в памяти).
- Нет реальной криптографии/безопасного хранения паролей и токенов.
- Нет полноценной аутентификации и авторизации для MCP/агентов.
- Pairing подтверждается упрощённо (stub).
- WebSocket — только базовый echo/ack.

## Следующие шаги

1. Добавить постоянное хранилище (SQLite/PostgreSQL).
2. Реализовать нормальный auth и lifecycle токенов.
3. Довести device-code flow до production-сценария.
4. Расширить MCP-инструменты (статус агентов, команды, bridge).
5. Добавить policy/audit/rate limiting.
