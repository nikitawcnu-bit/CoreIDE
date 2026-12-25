# CorePair

CorePair — серверная часть экосистемы CoreIDE для pairing устройств/агентов, auth, MCP-инструментов и ручной проверки через мобильную веб-панель.

> **Статус:** MVP (in-memory, dev/local-first).  
> **Дата сверки с кодом:** 2026-12-25  
> **Источник фактов:** `corepair-server/src/*`, `corepair-server/static/mobile.html`, `android/app/src/main/java/com/coreide/corepair/data/CorePairApi.kt`

Этот документ описывает текущее поведение кода, а не целевую production-архитектуру.

---

## 1. Роль CorePair в экосистеме

- **CoreIDE (desktop)** — local-first IDE-приложение (отдельный Rust/crate в корне репозитория).
- **CorePair server** — HTTP API + MCP endpoint + WebSocket stub + статическая mobile web-панель.
- **Mobile web (`/mobile`)** — ручная тестовая панель, отдаётся самим сервером.
- **Android companion** — мобильный клиент (Kotlin/Compose), работающий через HTTP API CorePair.
- **MCP/agents** — внешние клиенты/агенты могут вызывать базовые инструменты CorePair через JSON-RPC (`/mcp`).

CorePair не заменяет desktop IDE и не является cloud-first средой исполнения. Его задача в MVP — связать клиенты и агенты через простой API.

---

## 2. Что реализовано сейчас (по коду)

### Реализовано

- HTTP сервер на `axum` + `tokio`, bind `0.0.0.0:<COREPAIR_PORT>` (default `8787`).
- Graceful shutdown по `Ctrl+C` (и SIGTERM на unix).
- CORS:
  - по умолчанию permissive (`*`);
  - опционально `COREPAIR_CORS_ORIGINS` (CSV allowlist);
  - невалидные entries пропускаются с warning; если валидных origins нет — permissive fallback с warning.
- Endpoints: `/health`, `/version`, `/info` (+ алиасы `/api/v1/info`, `/api/info`), `/`, `/mobile`, `/ws`, `/mcp`, auth/pairing/agents routes.
- Auth API (local или Supabase proxy):
  - `GET /api/v1/auth/config`
  - `POST /api/v1/auth/register`
  - `POST /api/v1/auth/login`
  - `GET /api/v1/auth/me` (Bearer)
  - `POST /api/v1/auth/logout` (Bearer обязателен в supabase mode; в local mode опционален)
  - `POST /api/v1/auth/refresh` (только supabase mode)
- Pairing/agents API:
  - `POST /api/v1/pair/device-code`
  - `POST /api/v1/pair/confirm` (**owner Bearer token обязателен**)
  - `POST /api/v1/pair/poll`
  - `GET /api/v1/agents` (**owner Bearer token обязателен**)
  - `GET /api/v1/agents/:id` (**owner Bearer token обязателен**)
  - `DELETE /api/v1/agents/:id` (**owner Bearer token обязателен**)
  - `POST /api/v1/agents/heartbeat` (**Bearer agent token обязателен**)
- MCP JSON-RPC (`POST /mcp`): `initialize`, `ping`, `tools/list`, `tools/call`, `notifications/initialized`.
- MCP tools: `ping`, `get_server_info`, `server_status`, `list_agents`, `get_agent`, `create_pair_code`, `get_pair_status`, `revoke_agent`.
- Mobile web panel (`corepair-server/static/mobile.html`) для ручных проверок health/auth/pairing/agents/MCP.
- WebSocket `/ws` (server `hello`, `ping -> pong`, `hello -> hello_ack`, ошибки/лимиты), без auth и без event-bus логики.

### Ограничения текущей реализации

- **In-memory storage**: пользователи, сессии, pending codes, агенты и токены агентов теряются при перезапуске.
- **Local auth — MVP stub**: пароль хранится в памяти в plaintext; нет hashing/salt, lockout и полноценной anti-bruteforce политики, восстановления (есть базовый rate limit на часть auth-операций).
- **Нет полноценной модели владения**: owner-check проверяет, что Bearer token принадлежит валидному пользователю, но агенты/коды не привязаны к конкретному owner в состоянии.
- **Rate limiting базовый, не полный**: есть фиксированные окна/429 для части чувствительных операций (pairing/auth/heartbeat) и лимиты WS; нет единой anti-abuse политики, audit log, RBAC, tenant isolation.
- **CORS permissive по умолчанию**.
- **`verification_uri` в pairing — placeholder** (`https://pair.coreide.local/device`).
- **WS — stub**, не production realtime-канал.

---

## 3. Архитектура (текущее состояние)

```text
+----------------------+        HTTP / WS          +---------------------------+
| CoreIDE Desktop      | <-----------------------> | CorePair Server (Rust)    |
| (local-first)        |      (интеграция MVP)     | - Auth (local/supabase)   |
+----------------------+                           | - Pairing / Agents        |
                                                   | - MCP JSON-RPC (/mcp)     |
+----------------------+        HTTP               | - Mobile Web (/ , /mobile)|
| Android Companion    | <-----------------------> | - WS stub (/ws)           |
| (Kotlin/Compose)     |                           +-------------+-------------+
+----------------------+        HTTP                             |
| Mobile Web (/mobile) | <---------------------------------------+
+----------------------+                                         |
                                                                 v
                                                    +---------------------------+
                                                    | MCP tools / agents        |
                                                    | (базовые инструменты MCP) |
                                                    +---------------------------+
```

Примечание: desktop-интеграция с CorePair в коде desktop сейчас минимальна/отсутствует; сервер и companion-клиенты уже имеют рабочие API-контракты MVP.

---

## 4. Компоненты и зоны ответственности

### 4.1 CorePair server (`corepair-server/`)
- Принимает HTTP/WS запросы.
- Валидирует входные данные (базовая валидация форматов/длин/символов).
- Реализует auth (local stub или Supabase GoTrue proxy).
- Управляет pairing flow и in-memory реестром агентов.
- Отдаёт MCP JSON-RPC endpoint.
- Отдаёт статическую mobile web-панель.

### 4.2 Mobile web (`corepair-server/static/mobile.html`)
- Статическая страница, отдаётся сервером на `/` и `/mobile`.
- Предназначена для ручной проверки API (health/auth/pairing/agents/MCP).
- Использует browser `fetch` к API того же сервера.

Факт по текущей реализации: панель отправляет Bearer token для `/api/v1/auth/me` и `/api/v1/auth/logout`, но не добавляет owner Bearer token к операциям подтверждения/списка/отзыва агентов. При текущих server-side owner-проверках эти операции могут завершаться `401`.

### 4.3 Android companion (`android/`)
- Нативный клиент (Kotlin + Compose + Retrofit/OkHttp/Moshi/DataStore).
- Работает через HTTP API CorePair.
- Текущий API-клиент вызывает: health, auth config/register/login/me/logout, agents list, pair device-code, pair poll.

Факт по текущей реализации: Android-клиент не передаёт Bearer token в `GET /api/v1/agents`, а сервер теперь требует owner Bearer token для этого endpoint.

### 4.4 Desktop (контекст)
Desktop упоминается в экосистеме, но в этом документе фиксируется только фактическая роль CorePair API; детали desktop UI/интеграции см. в `docs/ARCHITECTURE.md`.

---

## 5. Auth: режимы и конфигурация

Режим выбирается автоматически по env:
- `supabase` — если заданы `SUPABASE_URL` и `SUPABASE_ANON_KEY`;
- `local` — иначе.

### 5.1 Local mode (MVP)

- Пользователи/пароли/сессии хранятся в памяти.
- Пароль сохраняется как plaintext (только для локального MVP).
- Токен сессии формата `cp_sess_*`.
- `POST /api/v1/auth/refresh` возвращает `refresh_not_supported`.
- `POST /api/v1/auth/logout`:
  - если Bearer передан — локальная сессия отзывается (если найдена);
  - если Bearer не передан — всё равно возвращает `ok=true` (idempotent).

### 5.2 Supabase mode

- Запросы проксируются в Supabase GoTrue (`/auth/v1/*`).
- Используется `apikey` = `SUPABASE_ANON_KEY` (anon/publishable key).
- `register` передаёт `display_name` в `user_metadata`.
- `login` использует password grant.
- `me` читает пользователя через Supabase `/auth/v1/user`.
- `logout` вызывает Supabase logout (best-effort: 401/403 трактуются как уже разлогинено).
- `refresh` поддерживается через refresh_token grant.
- Если Supabase signup вернул пользователя без access token (например, включено подтверждение email), API возвращает `AuthResponse` с пустым `token` и данными пользователя.

### 5.3 Переменные окружения (имена)

- `COREPAIR_PORT`
- `RUST_LOG`
- `COREPAIR_CORS_ORIGINS`
- `SUPABASE_URL`
- `SUPABASE_ANON_KEY`

Секреты (ключи/токены/пароли) в репозиторий не коммитить; использовать локальные env/secret manager.

### 5.4 Пример запуска (PowerShell, без секретов в файлах)

```powershell
$env:COREPAIR_PORT="8787"
$env:RUST_LOG="info"
$env:SUPABASE_URL="https://<project>.supabase.co"
$env:SUPABASE_ANON_KEY="<anon-or-publishable-key>"
cd corepair-server
cargo run
```

---

## 6. HTTP API (фактические маршруты и форматы)

### 6.1 System

- `GET /health` -> `{ status, service, version, time, uptime_seconds, auth_mode }`
- `GET /version` -> `{ name, version }`
- `GET /info` (и алиасы `/api/v1/info`, `/api/info`) -> `{ name, version, time, uptime_seconds, auth_mode, supabase_configured, endpoints, mcp, stats }`
- `GET /`, `GET /mobile` -> HTML mobile web panel
- `GET /ws` -> WebSocket upgrade

`stats` (in-memory): `users`, `sessions`, `pending_device_codes`, `agents_total`, `agents_online`.

### 6.2 Auth

#### `GET /api/v1/auth/config`
Ответ: `{ "mode": "local|supabase", "supabase_configured": bool, "supabase_url"?: string }`

#### `POST /api/v1/auth/register`
Request:
```json
{ "email": "user@example.com", "password": "secret123", "display_name": "Optional" }
```
Валидация:
- `email`: trim, не пустой, длина <= 254, без whitespace/control chars, формат `local@domain.tld` (минимальная проверка).
- `password`: длина 6..=256.
- `display_name`: trim, пустое значение игнорируется; fallback = часть email до `@` или `CorePair User`; обрезается до 64 символов.

Response (`AuthResponse`):
```json
{
  "token": "...",
  "refresh_token": "...",
  "expires_in": 3600,
  "user": { "id": "uuid", "email": "...", "display_name": "..." },
  "mode": "supabase|local"
}
```

#### `POST /api/v1/auth/login`
Request: `{ "email": "...", "password": "..." }`
Response: `AuthResponse`.

#### `GET /api/v1/auth/me`
Требует `Authorization: Bearer <token>`.
Response: `UserPublic` (`id`, `email`, `display_name`).

#### `POST /api/v1/auth/logout`
- `supabase`: Bearer обязателен.
- `local`: Bearer опционален.

Response: `{ "ok": true, "mode": "..." }`.

#### `POST /api/v1/auth/refresh` (только Supabase)
Request: `{ "refresh_token": "..." }`
В local mode: ошибка `refresh_not_supported`.

### 6.3 Pairing / Agents

#### `POST /api/v1/pair/device-code` (без auth)
Request:
```json
{
  "device_name": "My Phone",
  "platform": "android",
  "client_version": "1.0.0",
  "capabilities": ["notify", "pairing"]
}
```
Валидация:
- `device_name`: обязателен, trim, 1..=80 символов.
- `platform`: обязателен, trim+lowercase, 1..=40, только `[a-z0-9_.-]`.
- `client_version`: опционально, trim, max 64.
- `capabilities`: опционально, max 32 элемента, каждый trim и max 64.

Response:
```json
{
  "device_code": "dc_...",
  "user_code": "ABCD-EF12",
  "verification_uri": "https://pair.coreide.local/device",
  "expires_in_seconds": 600,
  "interval_seconds": 5
}
```

#### `POST /api/v1/pair/confirm` (owner Bearer token обязателен)
Request:
```json
{ "user_code": "ABCD-EF12", "device_name": "Optional", "platform": "android" }
```
Валидация/поведение:
- Требуется валидный пользовательский Bearer token (local session или Supabase user token).
- `user_code`: trim + uppercase, max 32, `[A-Z0-9_-]`.
- `device_name`/`platform` (если переданы) валидируются теми же правилами.
- Если код уже подтверждён и агент ещё в памяти — возвращается существующий агент + access token (idempotent для текущего in-memory состояния).

Response:
```json
{
  "paired": true,
  "agent": { "...": "..." },
  "access_token": "cp_agent_..."
}
```

#### `POST /api/v1/pair/poll` (без auth)
Request: `{ "device_code": "dc_..." }`
Валидация:
- `device_code`: trim, 1..=128, `[A-Za-z0-9_-]`.

Ответы:
- pending: `{ "status": "pending", "retry_in_seconds": 5 }`
- confirmed: `{ "status": "confirmed", "agent": { ... }, "access_token": "cp_agent_..." }`

#### `GET /api/v1/agents` (owner Bearer token обязателен)
Response: `{ "agents": [ ... ] }` (сортировка по `paired_at` desc).

#### `GET /api/v1/agents/:id` (owner Bearer token обязателен)
Response: `{ "agent": { ... } }` или `agent_not_found`.

#### `DELETE /api/v1/agents/:id` (owner Bearer token обязателен)
Удаляет агент из in-memory state, отзывает agent token, сбрасывает подтверждённую привязку pending code (если была).
Response: `{ "ok": true, "deleted_id": "uuid" }`.

#### `POST /api/v1/agents/heartbeat` (Bearer agent token обязателен)
Request (все поля опциональны):
```json
{ "status": "online", "client_version": "1.2.3", "capabilities": ["ping"] }
```
Поведение:
- токен агента должен существовать в in-memory state;
- обновляются `last_seen_at`, `last_heartbeat_at`;
- `status` нормализуется (`online/offline/paired/busy/idle`, неизвестное -> `online`);
- `client_version`/`capabilities` очищаются/обрезаются.

Response: `{ "ok": true, "agent": { ... }, "server_time": "..." }`.

### 6.4 Ошибки

Общий формат:
```json
{ "error": "code", "message": "Human readable message" }
```

Примеры кодов: `invalid_email`, `weak_password`, `invalid_platform`, `invalid_device_name`, `invalid_user_code`, `invalid_device_code`, `invalid_credentials`, `invalid_token`, `missing_authorization`, `invalid_authorization`, `invalid_agent_token`, `user_already_exists`, `device_code_not_found`, `device_code_expired`, `agent_not_found`, `invalid_json`, `unsupported_media_type`, `refresh_not_supported`, `supabase_*`.

---

## 7. MCP (`/mcp`)

`POST /mcp` принимает JSON-RPC запросы (MVP-обработка).

Поддерживаемые методы:
- `initialize`
- `ping`
- `tools/list`
- `tools/call`
- `notifications/initialized`

Поведение:
- `jsonrpc` в запросе не валидируется строго, но ответ всегда `jsonrpc: "2.0"`.
- Для notification (нет `id`) сервер возвращает JSON-RPC success с `id: null` (упрощённое поведение для curl/клиентов).
- Если передан Bearer token, он должен быть валидным (user или agent token), иначе ошибка `-32001`.
- Owner-only tools требуют валидный **пользовательский** token: `list_agents`, `get_agent`, `revoke_agent`.

Инструменты (`tools/call`):
- `ping`
- `get_server_info`
- `server_status`
- `list_agents` (owner only)
- `get_agent` (owner only, `agent_id` UUID)
- `create_pair_code` (`device_name`, `platform`, optional `client_version`, `capabilities`)
- `get_pair_status` (`device_code`)
- `revoke_agent` (owner only, `agent_id` UUID)

Ошибки инструментов обычно возвращаются как успешный JSON-RPC response с `result.isError=true` и `structuredContent.error/message`.
JSON-RPC level errors используются для структурных проблем (`-32600`, `-32601`, `-32602`, `-32001`).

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

---

## 8. Pairing flow (фактический) и ограничения

### 8.1 Текущий flow

1. Клиент вызывает `POST /api/v1/pair/device-code` (`device_name`, `platform`, optional metadata).
2. Сервер возвращает `device_code`, `user_code`, `verification_uri` (placeholder), интервалы.
3. Подтверждение выполняет пользователь через `POST /api/v1/pair/confirm` с `user_code` **и owner Bearer token**.
4. Клиент поллит `POST /api/v1/pair/poll` по `device_code`.
5. После подтверждения poll возвращает `status=confirmed`, `agent`, `access_token`.
6. Клиент использует `access_token` (`cp_agent_*`) в `Authorization: Bearer ...` для `POST /api/v1/agents/heartbeat`.
7. Управление агентами (list/get/delete) выполняется через owner-authenticated endpoints.

### 8.2 Что важно для клиентов

- Создание кода и polling не требуют auth.
- Confirm и операции чтения/отзыва агентов требуют валидный пользовательский token (owner-check).
- Heartbeat требует agent token.
- `verification_uri` пока не ведёт на реальный UI подтверждения; это placeholder.

### 8.3 Ограничения безопасности pairing (MVP)

- Нет привязки pairing/агента к конкретному owner в данных (только проверка валидности user token).
- Есть базовый rate limit (фиксированные окна, HTTP 429 `rate_limited`) на `create/confirm/poll`, но нет полноценной anti-abuse политики и распределённых лимитов.
- Нет одноразового короткоживущего подтверждения через отдельный доверенный UI-flow с binding к сессии владельца устройства.
- `access_token` агента выдаётся в ответе confirm/poll после подтверждения (удобно для MVP, но требует осторожного обращения на клиенте).

---

## 9. WebSocket `/ws` (фактическое состояние)

`/ws` — диагностический stub, не event-bus.

Сейчас:
- на подключение отправляет `hello`;
- принимает JSON text frames:
  - `{ "type": "ping" }` -> `pong`
  - `{ "type": "hello" }` -> `hello_ack`
  - `{ "type": "close" }` -> `bye`
  - неизвестный тип -> `error (unknown_message_type)`
- plain text -> `ack`;
- binary -> `error (unsupported_binary)`;
- лимиты: idle timeout 120s, max 256 сообщений на соединение, max размер text 16KB; при превышении лимита сообщений сервер возвращает JSON-ошибку `rate_limited` и закрывает соединение (code `1008`).

Нет auth, подписок, replay, синхронизации состояния агентов.

---

## 10. Mobile web и Android companion

### 10.1 Mobile web (`/mobile`)

- Статическая панель для ручной проверки сервера и API.
- Поддерживает сценарии: health, auth config/register/login/me/logout, create/poll/confirm pairing, список/отзыв агентов (UI), MCP ping.
- Полезна для локальной отладки и LAN-проверок.

Ограничение текущей версии: серверные owner-проверки для confirm/agents уже есть, а web-панель не прикладывает owner token к этим запросам (нужно учитывать при проверках).

### 10.2 Android companion (`android/`)

- Kotlin + Jetpack Compose (Material 3), DataStore, Retrofit/OkHttp/Moshi.
- Экраны: Connect, Account, Pairing, Agents, Status.
- Использует только HTTP API CorePair.
- Для эмулятора по умолчанию `http://10.0.2.2:8787`; для физического устройства — LAN IP хоста.

Ограничение текущей версии: метод `listAgents()` в `CorePairApi.kt` не отправляет `Authorization` header, тогда как сервер требует owner Bearer token для `GET /api/v1/agents`.

---

## 11. Сборка и запуск

### CorePair server

```bash
cd corepair-server
cargo run
```

Проверка:

```bash
curl http://127.0.0.1:8787/health
curl http://127.0.0.1:8787/info
```

### Android companion

Открыть `android/` в Android Studio и запустить `app`, либо собрать debug APK:

```bash
cd android
gradle assembleDebug
```

(если есть wrapper — использовать `./gradlew assembleDebug`).

---

## 12. Безопасность и эксплуатационные ограничения (MVP)

- In-memory состояние без персистентности.
- Local auth хранит пароли в plaintext (только dev/MVP).
- Rate limiting базовый (фиксированные окна, 429 на части endpoint'ов) и лимиты WS-соединений; нет полноценной anti-abuse политики и audit log.
- Нет RBAC/tenant isolation и нет owner-binding сущностей в данных.
- Owner-check на отдельных endpoints есть, но это не полноценная авторизационная модель владения ресурсами.
- CORS по умолчанию permissive.
- Нет TLS/mTLS на уровне приложения (ожидается внешний reverse proxy/infra при необходимости).
- WS без auth и без бизнес-событий.

---

## 13. Что улучшить дальше (приоритет)

1. Добавить persistent storage (SQLite/Postgres) и owner-binding для users/agents/pairing codes.
2. Перевести local auth на безопасное хранение паролей и нормальный session lifecycle (или оставить только Supabase режим вне dev).
3. Ввести полноценную authZ-модель (ownership/RBAC) и привести клиентов (mobile web/Android) к единым auth-требованиям API.
4. Усилить rate limiting (единая политика, лимиты на все чувствительные пути), добавить audit log и structured security events.
5. Доработать MCP/WS (auth, scopes, реальные события, подписки) и синхронизировать документацию/клиентов.
