# CorePair

CorePair — серверный сервисный слой экосистемы CoreIDE. Он отвечает за подключение клиентов, auth, pairing устройств/агентов, реестр агентов, MCP endpoint и мобильную web-страницу для ручной проверки.

> **Статус:** рабочий MVP-скелет (реальный HTTP API/MCP есть, хранение и часть безопасности пока упрощены)  
> **Последнее обновление:** 2026-12-24  
> **Владелец документа:** OWNER (этот документ)  
> **Связанные документы:** `docs/PRODUCT_SPEC.md`, `docs/ARCHITECTURE.md`, `corepair-server/README.md`

Документ описывает фактическое состояние `corepair-server/` и целевые границы CorePair. Если код и этот документ расходятся, приоритет у кода.

---

## 1. Роль CorePair в экосистеме

CoreIDE — это **local-first desktop** приложение. CorePair не заменяет IDE и не переносит редактор в облако. Его задача — дать безопасный (в целевой модели) и удобный контур связки клиентов и инструментов.

- **CoreIDE (desktop)** — основной инструмент разработки.
- **CorePair server** — HTTP API, auth (local/supabase proxy), pairing, реестр агентов, MCP JSON-RPC, WebSocket stub, mobile web.
- **Mobile web (`/mobile`)** — лёгкая страница для ручной проверки API/auth/pairing/MCP с телефона или браузера.
- **Android companion** — отдельный клиент, который использует тот же API CorePair.
- **Supabase** — опциональный внешний auth-провайдер (GoTrue) для режима `supabase`.
- **MCP/agents** — интерфейс для инструментов/агентов; опасные действия должны выполняться только через контролируемый слой.

### Принцип границ ответственности

- **CorePair** — доверие, сопряжение, маршрутизация, API-контур.
- **Агенты/инструменты** — исполнители действий.
- **Клиенты (desktop/web/android)** — интерфейсы управления и наблюдения.

CorePair не должен становиться «скрытым вторым бэкендом IDE» с неявными правами.

---

## 2. Фактическое состояние реализации (по коду на 2026-12-24)

Реализация находится в `corepair-server/` (Rust, `axum`, `tokio`).

### Что реально работает

- HTTP сервер на `axum` + `tokio`, bind `0.0.0.0:<COREPAIR_PORT>`.
- Graceful shutdown по `Ctrl+C` (и SIGTERM на unix).
- CORS-слой:
  - по умолчанию permissive (`*`);
  - если задан `COREPAIR_CORS_ORIGINS` (CSV), используется allowlist валидных origins; невалидные entries логируются и игнорируются; если валидных нет — fallback в permissive с warning.
- Разрешённые методы: `GET, POST, DELETE, OPTIONS, PUT, PATCH`.
- Разрешённые заголовки: `Authorization`, `Content-Type`, `Accept`.
- Системные endpoints: `GET /health`, `GET /version`, `GET /info`.
- Auth API:
  - `GET /api/v1/auth/config`
  - `POST /api/v1/auth/register`
  - `POST /api/v1/auth/login`
  - `GET /api/v1/auth/me` (Bearer)
  - `POST /api/v1/auth/logout` (Bearer опционален в local mode, обязателен в supabase mode)
  - `POST /api/v1/auth/refresh` (только supabase mode)
- Pairing / agents API:
  - `POST /api/v1/pair/device-code`
  - `POST /api/v1/pair/confirm`
  - `POST /api/v1/pair/poll`
  - `GET /api/v1/agents`
  - `GET /api/v1/agents/:id`
  - `DELETE /api/v1/agents/:id`
  - `POST /api/v1/agents/heartbeat` (Bearer agent token)
- MCP JSON-RPC endpoint: `POST /mcp`
  - методы: `initialize`, `ping`, `tools/list`, `tools/call`, `notifications/initialized`
  - инструменты: `ping`, `get_server_info`, `server_status`, `list_agents`, `get_agent`, `create_pair_code`, `get_pair_status`, `revoke_agent`
- Mobile web UI: `GET /` и `GET /mobile` (отдаёт `static/mobile.html`).
- WebSocket endpoint: `GET /ws` (hello/ack/ping/pong, без auth и без агентного протокола).
- Fallback `404` JSON: `{ "error": "not_found", "message": "Route not found" }`.

### Что важно понимать про текущую реализацию

- **Хранилище in-memory:** пользователи, локальные сессии, pending device codes, агенты и agent tokens теряются при перезапуске.
- **Local auth — заглушка для MVP:** email/password проверяются в памяти, пароль хранится в plaintext в памяти процесса (без хеширования), нет recovery/верификации email/ролей.
- **Supabase mode — proxy к GoTrue:** сервер использует `SUPABASE_URL` + `SUPABASE_ANON_KEY`; `service_role` не используется и не должен передаваться в сервер/клиенты.
- **Pairing/agents — MVP без полноценной модели доверия:** нет привязки агентов к пользователю, нет RBAC, нет подтверждения владельцем через защищённый канал.
- **MCP/HTTP API pairing endpoints сейчас не требуют auth:** это удобно для локальной отладки, но небезопасно для публичного/недоверенного окружения.
- **WebSocket — не production-канал событий:** только простой echo/ack.

---

## 3. Архитектура (актуальный срез)

```text
+----------------------+        HTTP / WS          +---------------------------+
| CoreIDE Desktop      | <-----------------------> | CorePair Server (Rust)    |
| (local-first)        |                           | - Auth (local/supabase)   |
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
                                                    | (будущий/внешний контур)  |
                                                    +---------------------------+
```

### Ключевые принципы

- **Единый API-контур:** web/mobile/desktop используют общие HTTP endpoints.
- **Два режима auth:** local (dev/MVP) и supabase (proxy на GoTrue).
- **Прозрачный MVP:** поведение проще, чем целевая модель безопасности; ограничения должны быть явно задокументированы.
- **Наблюдаемость через простые endpoints:** `/health` и `/info` дают базовый runtime-срез.

---

## 4. Компоненты

### 4.1 CorePair server (`corepair-server/`)
Фактический backend MVP:
- принимает HTTP/WS запросы;
- хранит состояние в памяти;
- валидирует базовые входные данные (email/password/имена/платформа/UUID/длины строк);
- проксирует auth в Supabase или обслуживает local stub;
- выдаёт/подтверждает pairing codes и регистрирует агентов;
- отдаёт MCP JSON-RPC инструменты;
- отдаёт mobile web страницу.

### 4.2 CoreIDE desktop
Отдельный локальный клиент. В текущем срезе репозитория CorePair server уже готов как API-каркас, но desktop-интеграция с CorePair (логин, pairing, агенты, MCP-клиент) может быть частичной/в процессе. Desktop не должен терять базовую локальную ценность без CorePair.

### 4.3 Mobile web (`/mobile`)
Статическая страница, отдаваемая самим сервером (`corepair-server/static/mobile.html`).
Назначение: ручная проверка health/auth/pairing/agents/MCP без отдельного frontend-сборочного контура.

### 4.4 Android companion (`android/`)
Отдельный нативный клиент (Kotlin/Compose), использующий HTTP API CorePair. Детали UI/хранения токенов см. в коде Android-проекта; этот документ фиксирует серверный контракт.

---

## 5. Режимы auth и конфигурация

Режим выбирается автоматически при старте:

- **`supabase`** — если заданы оба env: `SUPABASE_URL` и `SUPABASE_ANON_KEY`.
- **`local`** — иначе.

### 5.1 Local mode (MVP stub)

- In-memory пользователи и сессии (`cp_sess_*`).
- Пароли сравниваются как plaintext (только для локальной разработки/MVP).
- `POST /api/v1/auth/refresh` возвращает ошибку `refresh_not_supported`.
- `logout` в local mode отзывает локальную сессию, если Bearer передан; без Bearer тоже возвращает `ok=true` (idempotent).

### 5.2 Supabase mode

- Auth endpoints проксируются в Supabase GoTrue (`/auth/v1/*`).
- Используется только `anon`/publishable key.
- `register` передаёт `display_name` в `user_metadata`.
- `login` использует password grant.
- `me` читает пользователя через Supabase `/auth/v1/user` по access token.
- `logout` вызывает Supabase logout (best-effort: 401/403 трактуются как уже разлогинено).
- `refresh` поддерживается (`refresh_token` grant).
- Если Supabase вернул signup без access token (например, включено подтверждение email), API возвращает `AuthResponse` с пустым `token` и данными пользователя (частичный/ожидающий подтверждения сценарий).

### Переменные окружения

| Переменная | Назначение | По умолчанию / пример |
|---|---|---|
| `COREPAIR_PORT` | Порт HTTP сервера | `8787` |
| `RUST_LOG` | Фильтр логов tracing | `info,tower_http=info,axum::rejection=trace,corepair_server=debug` |
| `COREPAIR_CORS_ORIGINS` | CSV allowlist CORS origins | не задан = permissive `*` |
| `SUPABASE_URL` | URL проекта Supabase | `https://YOUR_PROJECT.supabase.co` |
| `SUPABASE_ANON_KEY` | anon/publishable key | `YOUR_SUPABASE_ANON_OR_PUBLISHABLE_KEY` |

### Пример запуска (PowerShell)

```powershell
$env:SUPABASE_URL="https://YOUR_PROJECT.supabase.co"
$env:SUPABASE_ANON_KEY="YOUR_ANON_KEY"
$env:COREPAIR_PORT="8787"
$env:RUST_LOG="info"
cargo run
```

### Минимальная настройка Supabase

1. Создать проект в Supabase.
2. В Project Settings -> API взять Project URL и `anon` key.
3. В Authentication -> Providers включить Email provider.
4. Для быстрого локального теста можно отключить обязательное подтверждение email (или учитывать сценарий пустого access token).
5. Запустить `corepair-server` с env.
6. Проверить через `/api/v1/auth/config` и `/mobile`.

---

## 6. Контракты API (фактические)

### 6.1 Системные endpoints

- `GET /health` -> `{ status, service, version, time, uptime_seconds, auth_mode }`
- `GET /version` -> `{ name, version }`
- `GET /info` -> `{ name, version, time, uptime_seconds, auth_mode, supabase_configured, endpoints, mcp, stats }`
- `GET /mobile`, `GET /` -> HTML mobile web panel
- `GET /ws` -> WebSocket (upgrade)

`/info.stats` (in-memory срез): `users`, `sessions`, `pending_device_codes`, `agents_total`, `agents_online`.

### 6.2 Auth

#### `GET /api/v1/auth/config`
Возвращает режим и признак конфигурации Supabase (без секретов).

#### `POST /api/v1/auth/register`
Request:
```json
{ "email": "user@example.com", "password": "secret123", "display_name": "Optional" }
```
Правила (фактические):
- email: trim, не пустой, содержит `@`, длина <= 254
- password: длина 6..=256
- display_name: trim, fallback = часть email до `@` или `CorePair User`, обрезается до 64 символов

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
Примечания:
- в local mode `refresh_token`/`expires_in` отсутствуют;
- в supabase mode возможен пустой `token`, если сессия не выдана (email confirmation flow).

#### `POST /api/v1/auth/login`
Request: `{ "email": "...", "password": "..." }`
Response: `AuthResponse`.

#### `GET /api/v1/auth/me`
Требует `Authorization: Bearer <token>`.
Response: `UserPublic`.

#### `POST /api/v1/auth/logout`
- supabase mode: Bearer обязателен, выполняется logout в Supabase.
- local mode: Bearer опционален; если передан валидный локальный токен — сессия отзывается.

Response: `{ "ok": true, "mode": "..." }`.

#### `POST /api/v1/auth/refresh`
Request: `{ "refresh_token": "..." }`
Работает только в `supabase` mode. В local mode: `refresh_not_supported`.

### 6.3 Pairing / agents

#### `POST /api/v1/pair/device-code`
Request:
```json
{
  "device_name": "My Phone",
  "platform": "android",
  "client_version": "1.0.0",
  "capabilities": ["notify", "pairing"]
}
```
Правила (фактические):
- `device_name`: обязателен, trim, max 80 chars
- `platform`: обязателен, trim+lowercase, max 40 chars, разрешены `[a-z0-9_.-]`
- `client_version`: optional, trim, max 64 chars
- `capabilities`: optional array, пустые значения отбрасываются, max 32 элементов, каждый max 64 chars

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

Примечания:
- `verification_uri` сейчас статический placeholder (отдельной web-страницы подтверждения в сервере нет).
- коды хранятся в памяти; TTL pending code = 10 минут.

#### `POST /api/v1/pair/confirm`
Request:
```json
{ "user_code": "ABCD-EF12", "device_name": "Optional", "platform": "android" }
```
Поведение:
- ищет pending code по нормализованному `user_code` (trim + uppercase);
- если code истёк — ошибка `device_code_expired`;
- если уже подтверждён и агент существует — возвращает тот же agent + access token (idempotent для текущего in-memory состояния);
- создаёт `AgentDevice`, генерирует `access_token` (`cp_agent_*`), помечает code подтверждённым.

Response:
```json
{
  "paired": true,
  "agent": { "...": "..." },
  "access_token": "cp_agent_..."
}
```

#### `POST /api/v1/pair/poll`
Request: `{ "device_code": "dc_..." }`

Возможные ответы:
- pending: `{ "status": "pending", "retry_in_seconds": 5 }`
- confirmed: `{ "status": "confirmed", "agent": { ... }, "access_token": "cp_agent_..." }`

Ошибки: `invalid_device_code`, `device_code_not_found`, `device_code_expired`.

#### `GET /api/v1/agents`
Возвращает `{ "agents": [ ... ] }`, отсортировано по `paired_at` desc. Перед выдачей обновляются online/offline флаги по `last_seen_at`.

#### `GET /api/v1/agents/:id`
Возвращает `{ "agent": { ... } }` или `agent_not_found`.

#### `DELETE /api/v1/agents/:id`
Отзывает/удаляет агента из in-memory реестра, удаляет его token, сбрасывает подтверждение связанного pending code (если было).
Response: `{ "ok": true, "deleted_id": "uuid" }`.

#### `POST /api/v1/agents/heartbeat`
Требует `Authorization: Bearer <agent_access_token>`.

Request (все поля optional):
```json
{ "status": "online", "client_version": "1.2.3", "capabilities": ["ping"] }
```

Поведение:
- токен агента должен существовать в in-memory реестре;
- обновляет `last_seen_at`, `last_heartbeat_at`;
- статус нормализуется (`online/offline/paired/busy/idle`, иначе fallback в `online`; если поле не передано — `online`);
- обновляет `client_version`/`capabilities`, если переданы валидные значения.

Response: `{ "ok": true, "agent": { ... }, "server_time": "..." }`.

### 6.4 Ошибки (общий формат)

HTTP ошибки возвращаются как JSON:
```json
{ "error": "code", "message": "Human readable message" }
```

Частые коды: `invalid_credentials`, `invalid_token`, `missing_authorization`, `invalid_authorization`, `invalid_agent_token`, `user_already_exists`, `device_code_not_found`, `device_code_expired`, `agent_not_found`, `invalid_device_code`, `invalid_user_code`, `refresh_not_supported`, `supabase_*`.

---

## 7. MCP контракт (фактический)

`POST /mcp` принимает JSON-RPC payload (упрощённый handling для MVP).

Поддерживаемые методы:
- `initialize`
- `ping`
- `tools/list`
- `tools/call`
- `notifications/initialized` (возвращает `ok=true`)

Особенности реализации:
- `jsonrpc` в запросе не валидируется строго.
- Если `id` отсутствует (notification), сервер всё равно возвращает JSON-RPC success payload с `id: null` (MVP-упрощение для клиентов/curl).
- Неизвестный notification -> `ok=true, ignored=<method>`.
- Неизвестный метод с id -> JSON-RPC error `-32601`.
- Ошибки инструментов обычно возвращаются как `tools/call` success с `isError: true` и `structuredContent.error/message` (а не JSON-RPC error), кроме некоторых случаев валидации протокола (`-32602` для неизвестного tool / отсутствующего имени tool).

### Инструменты `tools/call`

- `ping` — pong + time
- `get_server_info` — имя/версия/время/auth_mode/endpoints/mcp metadata
- `server_status` — статус, uptime, auth_mode, supabase_configured, stats
- `list_agents` — список агентов
- `get_agent` — агент по `agent_id` (UUID)
- `create_pair_code` — создать pairing code (`device_name`, `platform`, optional `client_version`, `capabilities`)
- `get_pair_status` — статус pairing по `device_code`
- `revoke_agent` — удалить/отозвать агента по `agent_id`

### Примеры

Список инструментов:
```bash
curl -X POST http://127.0.0.1:8787/mcp \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}'
```

Создать pairing code:
```bash
curl -X POST http://127.0.0.1:8787/mcp \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"create_pair_code","arguments":{"device_name":"My Phone","platform":"android"}}}'
```

Проверить статус pairing:
```bash
curl -X POST http://127.0.0.1:8787/mcp \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_pair_status","arguments":{"device_code":"dc_xxx"}}}'
```

---

## 8. Pairing flow (текущий MVP) и целевой поток

### 8.1 Текущий фактический поток

1. Клиент вызывает `POST /api/v1/pair/device-code` (`device_name`, `platform`, опционально metadata).
2. Сервер возвращает `device_code`, `user_code`, `verification_uri` (placeholder), интервалы.
3. Подтверждение выполняется через `POST /api/v1/pair/confirm` с `user_code` (сейчас без auth).
4. Клиент периодически вызывает `POST /api/v1/pair/poll` с `device_code`.
5. После подтверждения poll возвращает `status=confirmed`, `agent`, `access_token`.
6. Клиент использует `access_token` как Bearer для `POST /api/v1/agents/heartbeat`.
7. Агент можно посмотреть/отозвать через `GET/DELETE /api/v1/agents/:id`.

### 8.2 Целевой поток (для production-эволюции)

1. Клиент запрашивает pairing code.
2. Пользователь подтверждает код в доверенном аутентифицированном контуре (desktop/mobile web с аккаунтом).
3. Сервер привязывает устройство/агента к identity пользователя и выдаёт ограниченный токен/сессию устройства.
4. Канал статусов/событий переводится на защищённый WS/SSE с auth и подписками.
5. Отзыв устройства инвалидирует токены и закрывает доступ к инструментам.

### 8.3 Ограничения текущего MVP-потока

- Подтверждение pairing не требует пользовательской auth-сессии.
- `user_code` короткий и без rate limiting уязвим к brute-force в недоверенной сети.
- `access_token` агента можно получить через poll после подтверждения (и повторно, пока pending запись доступна в памяти).
- Нет владельца устройства (owner), нет списка устройств пользователя, нет audit trail.

---

## 9. WebSocket `/ws` (фактический статус)

`GET /ws` — минимальный stub для проверки соединения.

Поддерживается:
- при подключении сервер отправляет `hello`;
- текстовые JSON сообщения: `{"type":"ping"}` -> `pong`, `{"type":"hello"}` -> `hello_ack`, остальные -> `ack`;
- plain text -> `ack`;
- binary -> ошибка `unsupported_binary`;
- ping/pong frames обрабатываются на уровне ws.

Не поддерживается:
- auth;
- подписки на события;
- доставка статусов агентов/pairing в реальном времени;
- протокол команд для агентов.

---

## 10. Безопасность: что уже есть и что обязательно усилить

### Уже есть (MVP-уровень)

- Разделение режимов auth `local` / `supabase`.
- Использование `anon` key (не `service_role`) в Supabase режиме.
- Bearer auth для `/api/v1/auth/me`, `/api/v1/auth/refresh` (по смыслу), heartbeat агента; logout в supabase mode.
- Базовая валидация входных данных (длины, формат platform, email/password checks, UUID parsing для MCP/route params).
- CORS настраивается через env (`COREPAIR_CORS_ORIGINS`).
- Единый JSON формат ошибок и 404 fallback.
- Graceful shutdown.

### Риски / технический долг безопасности (важно)

- **In-memory storage:** нет персистентности, нет восстановления, нет устойчивого аудита.
- **Local auth небезопасен для production:** plaintext пароли в памяти, нет hash/salt, нет lockout/rate limit.
- **Нет rate limiting** на auth/pairing/MCP/WS.
- **Pairing не защищён auth и ownership-моделью:** любой клиент, знающий `user_code`, может подтвердить pairing.
- **MCP без auth:** через MCP можно создавать коды, смотреть статус pairing (включая `access_token` после confirm), листать/ревокать агентов.
- **Нет RBAC/multi-tenant isolation:** агенты глобально видимы в рамках процесса.
- **CORS permissive по умолчанию** (`*`) — опасно вне локальной разработки.
- **Нет TLS-терминации в самом сервисе** (ожидается reverse proxy/infra), нет mTLS/device attestation.
- **Нет аудита событий безопасности** (кто подтвердил pairing, кто ревокнул агента, неуспешные попытки и т.д.).
- **Секреты/токены могут попадать в логи клиентов/инструментов** при небережной отладке (требуется дисциплина на клиентах).

### Минимальные требования перед production-использованием

1. Персистентное хранилище (SQLite/Postgres) + миграции.
2. Хеширование паролей (Argon2/bcrypt/scrypt) и нормальная локальная auth-модель (или отказ от local в production).
3. AuthZ/ownership: агент и pairing привязаны к пользователю/устройству.
4. Защищённый confirm flow (только аутентифицированный пользователь) + одноразовость/ограничение попыток.
5. Rate limiting и anti-bruteforce для auth/pairing.
6. Auth для MCP (минимум token/ACL) и политика инструментов.
7. Audit log для security-critical действий.
8. TLS/WSS, строгий CORS allowlist, секреты через secret manager/env.

---

## 11. Mobile web и Android companion (роль в CorePair)

### Mobile web (`/mobile`)
- Отдаётся сервером напрямую.
- Используется для ручной проверки и отладки контракта.
- Не является полнофункциональным production-клиентом.

### Android companion
- Нативный клиент для того же API.
- Должен рассматриваться как потребитель серверного контракта, а не источник истины по API.
- Любые изменения контракта CorePair нужно отражать в этом документе и в README сервера.

### Рекомендуемый режим разработки

- Запускать `corepair-server` локально.
- Для эмулятора Android использовать `http://10.0.2.2:8787` (если сервер на хост-машине).
- Для телефона в LAN использовать IP хоста и корректный CORS/доступность порта.

---

## 12. Ограничения текущего MVP

- Нет БД (in-memory state).
- Local auth — stub (plaintext passwords, no hashing).
- Нет привязки агентов к пользователям (нет owner/user_id в модели агента).
- Нет полноценного device trust lifecycle (revoke есть для agent record, но нет device sessions/rotation/attestation).
- WebSocket только заглушка.
- MCP без auth и без policy enforcement.
- Нет rate limiting, audit log, метрик/трассировки бизнес-событий.
- `verification_uri` в pairing — placeholder.
- Desktop интеграция с CorePair может отставать от серверного API (проверять по коду desktop-клиента отдельно).

---

## 13. Практический smoke-check (актуально)

1. `GET /health` — сервер жив, виден `auth_mode`.
2. `GET /info` — проверить endpoints, MCP tools, stats.
3. `GET /api/v1/auth/config` — проверить режим auth.
4. `POST /api/v1/auth/register` + `POST /api/v1/auth/login` + `GET /api/v1/auth/me`.
5. `POST /api/v1/pair/device-code` -> `POST /api/v1/pair/confirm` -> `POST /api/v1/pair/poll`.
6. `GET /api/v1/agents` и `POST /api/v1/agents/heartbeat` с agent token.
7. `POST /mcp` (`tools/list`, `create_pair_code`, `get_pair_status`).

---

## 14. Следующие шаги (приоритет)

1. Ввести персистентность и модель данных (users/devices/agents/pairing_codes/audit).
2. Добавить owner-bound authZ для pairing/agents/MCP.
3. Сделать подтверждение pairing только в аутентифицированном пользовательском контуре.
4. Убрать небезопасные MVP-допущения из публичного режима (CORS `*`, отсутствие rate limit, MCP без auth).
5. Реализовать безопасный local auth (hashing) или ограничить его только dev-режимом.
6. Расширить WS до событийного канала с auth и подписками.
7. Синхронизировать Android/mobile/desktop клиентов с фактическим контрактом и версионированием API.

