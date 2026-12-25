# R4-23 — Интеграционные тесты corepair-server

## Что сделано

Добавлен интеграционный тестовый набор `corepair-server/tests/api_integration.rs` (12 тестов).  
Тесты запускают реальный бинарник `corepair-server` как подпроцесс на ephemeral-порту `127.0.0.1:0` (localhost, без внешней сети), с очищенными `SUPABASE_URL`/`SUPABASE_ANON_KEY` (принудительный local auth mode). Внешние HTTP/API вызовы в интернет не выполняются, секреты не используются.

Изменения в коде сервера (`src/**`) не вносились. `Cargo.toml` не менялся (dev-dependencies не потребовались: использованы уже имеющиеся `reqwest`, `tokio`, `serde_json`).

## Команда проверки

```powershell
cd D:\Users\wcnu8\Desktop\CoreIDE\corepair-server
cargo test --test api_integration
```

Результат: **12 passed; 0 failed** (зелёный прогон подтверждён).

## Что покрыто

### Health / info
- `GET /health` — 200, JSON-форма: `status=ok`, `service=corepair-server`, `version`, `time`, `uptime_seconds`, `auth_mode=local`.
- `GET /info`, `GET /api/v1/info`, `GET /api/info` — 200, ожидаемая форма (`name`, `auth_mode=local`, `supabase_configured=false`, `endpoints.*`, `mcp.*`, `stats.*`).

### 404 в едином JSON-формате
- `GET /no/such/route` — 404, тело `{"error":"not_found","message":"Route not found"}` (проверяется форма `{error,message}` как строки, непустые).

### Валидация тела / формат ошибок
- Битый JSON (`POST /api/v1/auth/register` с не-JSON телом + `Content-Type: application/json`) — 400, `{"error":"invalid_json", ...}`.
- Отсутствующий `Content-Type: application/json` при JSON-теле — 415, `{"error":"unsupported_media_type", ...}`.
- Пустые/невалидные поля (400 + единый формат + стабильный код ошибки):
  - `register`: пустой `email` -> `invalid_email`; пустой `password` -> `weak_password`.
  - `login`: пустой `email` -> `invalid_email`.
  - `pair/device-code`: пустой `device_name` -> `invalid_device_name`; пустой `platform` -> `invalid_platform`.
  - `pair/poll`: пустой `device_code` -> `invalid_device_code`.

### Лимит тела запроса
- `POST /api/v1/auth/register` с телом > 64KB (`DefaultBodyLimit::max(64*1024)`) — запрос отклоняется (ожидается 413/400, не 2xx). Если ответ JSON — проверяется единый формат `{error,message}`. (Тест устойчив к варианту ответа axum layer/extractor.)

### Auth / защищённые эндпоинты (401 без токена / с невалидным Bearer)
- `GET /api/v1/agents` — без токена -> 401 `missing_authorization`; с невалидным Bearer -> 401 `invalid_token`; с неверной схемой (`Basic`) -> 401 `invalid_authorization`.
- `GET /api/v1/agents/:id` без токена -> 401 `missing_authorization`.
- `DELETE /api/v1/agents/:id` без токена -> 401 `missing_authorization`.
- `POST /api/v1/pair/confirm` — без токена -> 401 `missing_authorization`; с невалидным Bearer -> 401 `invalid_token` (эндпоинт защищён).
- `POST /api/v1/agents/heartbeat` — без токена -> 401 `missing_authorization`; с неизвестным bearer agent token -> 401 `invalid_agent_token`.
- `GET /api/v1/auth/me` — без токена -> 401 `missing_authorization`; с пустым Bearer -> 401 `invalid_authorization`.

### Локальный auth/pairing happy-path (local mode, без Supabase)
- `POST /api/v1/auth/register` (local) -> 200, выдаёт session token.
- `GET /api/v1/auth/me` с валидным session token -> 200.
- `POST /api/v1/pair/device-code` -> 200, выдаёт `device_code`/`user_code`.
- `POST /api/v1/pair/poll` до подтверждения -> `status=pending`.
- `POST /api/v1/pair/confirm` с валидным owner Bearer token -> 200, агент создан, выдан agent access token.
- `GET /api/v1/agents` с owner token -> список содержит созданного агента.
- `POST /api/v1/agents/heartbeat` с agent token -> 200, `ok=true`.

### Refresh без Supabase
- `POST /api/v1/auth/refresh` в local mode -> 400, `{"error":"refresh_not_supported", ...}` (единый формат).

### CORS
- Default (permissive): preflight `OPTIONS /api/v1/auth/login` с `Origin` возвращает успешный ответ и `Access-Control-Allow-Origin: *`; `Access-Control-Allow-Methods` содержит `GET`/`POST`. Обычный `GET /health` с `Origin` также возвращает `Access-Control-Allow-Origin: *`.
- Allowlist (`COREPAIR_CORS_ORIGINS=https://allowed.example`): разрешённый origin эхо-отражается в `Access-Control-Allow-Origin`; disallowed origin не отражается как разрешённый.

## Что не покрыто / почему

- **Реальные Supabase auth flows** (signup/login/refresh/logout/get_user против Supabase) — не тестировались, т.к. требуют внешней сети и секретов (запрещено). Покрыт local mode, который является штатным режимом без Supabase-конфига.
- **Семантика ошибок Supabase-маппинга** (`map_supabase_err`) — только косвенно не затрагивается; без реального/мок-Supabase недостижимо в рамках ограничений (нельзя менять `src/`).
- **WebSocket `/ws`** и **MCP `/mcp`** — не покрыты (не входили в обязательный список задания; для WS нужен отдельный WS-клиент/протокол, для MCP — JSON-RPC сценарии). Роуты существуют, но их контракт не проверялся тестами этого набора.
- **Logout поведение** (local/supabase) — не покрыто отдельным тестом (косвенно безопасно, но не проверено).
- **Граничные случаи валидации** (слишком длинные строки, control chars, лимиты capabilities/client_version, формат email/domain edge cases) — покрыта только репрезентативная часть (пустые поля/битый JSON).
- **Состояние/TTL device code** (истечение 10 минут, cleanup) — требует управления временем/ожидания; не тестировалось.
- **Конкурентность/гонки** и нагрузочные сценарии — вне scope.
- **Точный HTTP status при превышении body limit** — тест фиксирует отказ (400/413) и единый JSON-формат при JSON-ответе; конкретный код зависит от того, где срабатывает лимит (axum layer vs extractor) в текущей связке.

## Ограничения / примечания

- Тесты используют `CARGO_BIN_EXE_corepair_server` (путь к собранному бинарнику, предоставляется Cargo для integration tests). Поэтому они рассчитаны на запуск через `cargo test` в пакете `corepair-server`.
- Тесты поднимают отдельный процесс сервера на случайном свободном порту; это локальный loopback, не внешний сетевой вызов.
