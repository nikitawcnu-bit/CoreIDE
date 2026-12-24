# CorePair Server / MCP — Smoke Checklist (R3F)

Дата: 2026-12-24  
Область: `corepair-server/` (Axum, in-memory MVP) — HTTP API + MCP (`/mcp`)  
Режим: **только smoke-проверка, без правок кода**

## 1. Цель

Быстро подтвердить, что CorePair server поднимается, базовые REST endpoint'ы отвечают, MCP JSON-RPC работает, а сквозной pairing-flow (create code -> confirm -> poll -> agent visible/heartbeat/revoke) проходит на чистом окружении.

## 2. Что проверяем (по коду)

- Запуск: `corepair-server` слушает `0.0.0.0:${COREPAIR_PORT:-8787}`.
- Системные endpoint'ы: `GET /health`, `GET /version`, `GET /info`, `GET /mobile`, `GET /ws`.
- MCP: `POST /mcp` (JSON-RPC 2.0), методы `initialize`, `ping`, `tools/list`, `tools/call`, `notifications/initialized`.
- MCP tools: `ping`, `get_server_info`, `server_status`, `list_agents`, `get_agent`, `create_pair_code`, `get_pair_status`, `revoke_agent`.
- Pairing/agents REST: `POST /api/v1/pair/device-code`, `POST /api/v1/pair/confirm`, `POST /api/v1/pair/poll`, `GET /api/v1/agents`, `GET /api/v1/agents/:id`, `DELETE /api/v1/agents/:id`, `POST /api/v1/agents/heartbeat`.
- Auth: `/api/v1/auth/*` (local in-memory по умолчанию; Supabase proxy при заданных `SUPABASE_URL` + `SUPABASE_ANON_KEY`).
- Ограничение MVP: хранилище in-memory (перезапуск очищает users/sessions/agents/pair codes).

## 3. Предусловия

- ОС: Windows (проверено под PowerShell) / Linux/macOS тоже ок.
- Rust toolchain установлен (`cargo`, `rustc`) — для запуска из исходников.
- Порт `8787` свободен (или задать `COREPAIR_PORT`).
- Для HTTP smoke: `curl.exe` (в PowerShell **не** использовать алиас `curl` -> `Invoke-WebRequest` без явных флагов).
- Опционально: браузер для `/mobile`, WebSocket-клиент для `/ws`.

Сборка/бинарник (факт по репо на момент проверки): в `corepair-server/target/debug/corepair-server.exe` уже есть собранный debug-бинарник; свежесть не гарантирована — для достоверного smoke предпочтительно `cargo run`.

## 4. Запуск сервера

### 4.1 Чистый local-режим (рекомендуется для smoke)

```powershell
cd D:\Users\wcnu8\Desktop\CoreIDE\corepair-server
$env:COREPAIR_PORT="8787"
# Убедиться, что Supabase не включён случайно:
Remove-Item Env:SUPABASE_URL -ErrorAction SilentlyContinue
Remove-Item Env:SUPABASE_ANON_KEY -ErrorAction SilentlyContinue
cargo run
```

Ожидаемо в логах:
- `corepair-server listening on http://0.0.0.0:8787`
- `auth mode: local`
- endpoints: `/health`, `/info`, `/mcp`, `/ws`, `/mobile`

Альтернатива (если доверяем существующему бинарнику):
```powershell
cd D:\Users\wcnu8\Desktop\CoreIDE\corepair-server
.\target\debug\corepair-server.exe
```

### 4.2 (Опционально) Supabase-режим

```powershell
$env:SUPABASE_URL="https://<project>.supabase.co"
$env:SUPABASE_ANON_KEY="<anon-key>"
cargo run
```

Ожидаемо: `auth mode: supabase`, `/api/v1/auth/config` показывает `mode=supabase`.

## 5. Smoke-чеклист

Статусы: `PASS` / `FAIL` / `BLOCKED` / `N/A`.  
Базовый URL для примеров: `http://127.0.0.1:8787` (`$base` ниже).

```powershell
$base = "http://127.0.0.1:8787"
```

### S-SRV-01 Запуск и health

**Шаги**
1. Запустить сервер (раздел 4.1).
2. `curl.exe -s $base/health`
3. `curl.exe -s $base/version`
4. `curl.exe -s $base/info`

**Ожидаемо**
- `/health` -> `200`, JSON: `status:"ok"`, `service:"corepair-server"`, `version:"0.1.0"`, есть `time`, `uptime_seconds`, `auth_mode`.
- `/version` -> `200`, `name` + `version`.
- `/info` -> `200`, есть `endpoints`, `mcp.methods/tools`, `stats` (`users/sessions/pending_device_codes/agents_total/agents_online`), `supabase_configured` соответствует режиму.
- В local-режиме: `auth_mode:"local"`, `supabase_configured:false`.

### S-SRV-02 CORS / базовая доступность

**Шаги**
1. `curl.exe -i -X OPTIONS $base/mcp -H "Origin: http://example.com" -H "Access-Control-Request-Method: POST"`
2. (Опц.) запустить с `COREPAIR_CORS_ORIGINS=https://allowed.example` и повторить с `Origin: https://denied.example`.

**Ожидаемо**
- По умолчанию CORS permissive (`*`) — preflight отвечает успешно (200/204) с CORS-заголовками.
- При allowlist разрешённый origin проходит, неразрешённый — не получает allow-origin для него (проверить заголовки).

### S-MCP-01 MCP initialize / ping / notifications

**Шаги**
1. Initialize:
```powershell
curl.exe -s -X POST "$base/mcp" -H "Content-Type: application/json" -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}'
```
2. Ping:
```powershell
curl.exe -s -X POST "$base/mcp" -H "Content-Type: application/json" -d '{"jsonrpc":"2.0","id":2,"method":"ping","params":{}}'
```
3. Notification (без `id`):
```powershell
curl.exe -s -X POST "$base/mcp" -H "Content-Type: application/json" -d '{"jsonrpc":"2.0","method":"notifications/initialized","params":{}}'
```

**Ожидаемо**
- `initialize` -> `result.protocolVersion:"2024-11-05"`, `serverInfo.name:"corepair-server"`, `capabilities.tools.listChanged:false`.
- `ping` -> `result.ok:true`, `result.pong:true`, есть `time`.
- `notifications/initialized` -> JSON-RPC ответ с `id:null`, `result.ok:true` (сервер толерантен к notification).
- Во всех ответах `jsonrpc:"2.0"`.

### S-MCP-02 tools/list

**Шаги**
```powershell
curl.exe -s -X POST "$base/mcp" -H "Content-Type: application/json" -d '{"jsonrpc":"2.0","id":10,"method":"tools/list","params":{}}'
```

**Ожидаемо**
- `result.tools` содержит 8 инструментов: `ping`, `get_server_info`, `server_status`, `list_agents`, `get_agent`, `create_pair_code`, `get_pair_status`, `revoke_agent`.
- У каждого есть `name`, `description`, `inputSchema`.
- `create_pair_code` требует `device_name`, `platform`; `get_agent`/`revoke_agent` требуют `agent_id`; `get_pair_status` требует `device_code`.

### S-MCP-03 tools/call: ping / get_server_info / server_status

**Шаги**
```powershell
curl.exe -s -X POST "$base/mcp" -H "Content-Type: application/json" -d '{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"ping","arguments":{}}}'
curl.exe -s -X POST "$base/mcp" -H "Content-Type: application/json" -d '{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"get_server_info","arguments":{}}}'
curl.exe -s -X POST "$base/mcp" -H "Content-Type: application/json" -d '{"jsonrpc":"2.0","id":13,"method":"tools/call","params":{"name":"server_status","arguments":{}}}'
```

**Ожидаемо**
- Все -> JSON-RPC success (`result`, без `error`).
- `result.isError:false`, есть `content[0].type:"text"` и `structuredContent`.
- `ping` structuredContent: `pong:true`, `service:"corepair-server"`.
- `get_server_info`: имя/версия/auth_mode/endpoints/mcp.
- `server_status`: `status:"ok"`, `uptime_seconds`, `stats`.

### S-MCP-04 Сквозной pairing-flow (MCP + REST)

**Шаги**
1. Создать pair code через MCP:
```powershell
curl.exe -s -X POST "$base/mcp" -H "Content-Type: application/json" -d '{"jsonrpc":"2.0","id":20,"method":"tools/call","params":{"name":"create_pair_code","arguments":{"device_name":"Smoke Phone","platform":"android","client_version":"0.0.1","capabilities":["mcp","pairing"]}}}'
```
Сохранить `structuredContent.device_code` и `structuredContent.user_code`.

2. Проверить pending status через MCP:
```powershell
curl.exe -s -X POST "$base/mcp" -H "Content-Type: application/json" -d '{"jsonrpc":"2.0","id":21,"method":"tools/call","params":{"name":"get_pair_status","arguments":{"device_code":"<DEVICE_CODE>"}}}'
```

3. Подтвердить код через REST (MCP tool для confirm нет):
```powershell
curl.exe -s -X POST "$base/api/v1/pair/confirm" -H "Content-Type: application/json" -d '{"user_code":"<USER_CODE>"}'
```
Сохранить `agent.id` и `access_token`.

4. Повторить `get_pair_status` по тому же `device_code`.

5. Получить агента:
```powershell
curl.exe -s -X POST "$base/mcp" -H "Content-Type: application/json" -d '{"jsonrpc":"2.0","id":22,"method":"tools/call","params":{"name":"get_agent","arguments":{"agent_id":"<AGENT_ID>"}}}'
```

6. Список агентов:
```powershell
curl.exe -s -X POST "$base/mcp" -H "Content-Type: application/json" -d '{"jsonrpc":"2.0","id":23,"method":"tools/call","params":{"name":"list_agents","arguments":{}}}'
```

**Ожидаемо**
- Шаг 1: `isError:false`, есть `device_code` (префикс `dc_`), `user_code` (формат `XXXX-XXXX`), `verification_uri`, `expires_in_seconds:600`, `interval_seconds:5`.
- Шаг 2: `status:"pending"`, `retry_in_seconds:5`, `agent/access_token` отсутствуют (null).
- Шаг 3: HTTP `200`, `paired:true`, `agent` с тем же `name/platform`, выдан `access_token` (префикс `cp_agent_`).
- Шаг 4: `status:"confirmed"`, есть `agent` и `access_token`.
- Шаг 5: `agent.id` совпадает.
- Шаг 6: `count >= 1`, агент присутствует в списке.

### S-SRV-03 Agents REST + heartbeat + revoke

**Шаги**
1. `curl.exe -s "$base/api/v1/agents"`
2. `curl.exe -s "$base/api/v1/agents/<AGENT_ID>"`
3. Heartbeat:
```powershell
curl.exe -s -X POST "$base/api/v1/agents/heartbeat" -H "Content-Type: application/json" -H "Authorization: Bearer <ACCESS_TOKEN>" -d '{"status":"online","client_version":"0.0.1","capabilities":["mcp"]}'
```
4. Revoke через MCP:
```powershell
curl.exe -s -X POST "$base/mcp" -H "Content-Type: application/json" -d '{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"revoke_agent","arguments":{"agent_id":"<AGENT_ID>"}}}'
```
5. Повторить `GET /api/v1/agents/<AGENT_ID>`.

**Ожидаемо**
- Список/деталь возвращают агента.
- Heartbeat без/с неверным токеном -> `401` (`missing_authorization` / `invalid_agent_token`).
- Heartbeat с валидным токеном -> `200`, `ok:true`, `agent.status:"online"`, обновлены `last_seen_at/last_heartbeat_at`.
- Revoke -> `isError:false`, `structuredContent.ok:true`, `deleted_id`.
- После revoke `GET /api/v1/agents/<id>` -> `404` (`agent_not_found`).

### S-SRV-04 Auth (local mode)

**Шаги** (выполнять только при `auth_mode: local`)
1. `curl.exe -s "$base/api/v1/auth/config"`
2. Register:
```powershell
curl.exe -s -X POST "$base/api/v1/auth/register" -H "Content-Type: application/json" -d '{"email":"smoke@example.com","password":"secret123","display_name":"Smoke"}'
```
3. Login:
```powershell
curl.exe -s -X POST "$base/api/v1/auth/login" -H "Content-Type: application/json" -d '{"email":"smoke@example.com","password":"secret123"}'
```
4. Me: `curl.exe -s "$base/api/v1/auth/me" -H "Authorization: Bearer <TOKEN>"`
5. Refresh (local): `curl.exe -s -X POST "$base/api/v1/auth/refresh" -H "Content-Type: application/json" -d '{"refresh_token":"x"}'`
6. Logout: `curl.exe -s -X POST "$base/api/v1/auth/logout" -H "Authorization: Bearer <TOKEN>"`

**Ожидаемо**
- Config: `mode:"local"`, `supabase_configured:false`.
- Register/login -> `200`, `token` непустой (префикс `cp_sess_`), `user.email` нормализован, `mode:"local"`.
- Me -> `200`, тот же пользователь.
- Refresh в local-режиме -> `400` `refresh_not_supported` (это ожидаемое поведение).
- Logout -> `200` `{ok:true, mode:"local"}`; повторный `/me` со старым токеном -> `401`.

### S-MCP-05 Негативные кейсы (MCP)

**Шаги**
1. Неизвестный метод: `{"jsonrpc":"2.0","id":90,"method":"nope","params":{}}`
2. Неизвестный tool: `tools/call` с `name:"nope"`.
3. `get_agent` с не-UUID: `agent_id:"abc"`.
4. `get_pair_status` с пустым/несуществующим `device_code`.
5. `create_pair_code` без обязательного поля (`platform` отсутствует).
6. Ломанный JSON / не-JSON body на `/mcp`.

**Ожидаемо**
- Неизвестный метод -> JSON-RPC error `code:-32601`.
- Неизвестный tool / missing name -> JSON-RPC error `code:-32602` (для unknown tool в `data.available` есть список tools).
- Ошибки инструментов валидации/бизнес-логики (`get_agent` bad uuid, not found, invalid args, pair code not found) -> JSON-RPC **success** с `result.isError:true` и `structuredContent.error/message` (особенность текущей реализации).
- Ломанный JSON на уровне Axum extractor -> HTTP `400`/ошибка парсинга (не crash).

### S-MOB-01 Mobile page / WS (опционально, sanity)

**Шаги**
1. Открыть в браузере `$base/mobile` (или `$base/`).
2. (Опц.) подключиться WS к `ws://127.0.0.1:8787/ws`, отправить `{"type":"ping"}`.

**Ожидаемо**
- `/mobile` отдаёт HTML страницу (200), UI загружается.
- WS при подключении шлёт `hello`; на `{"type":"ping"}` отвечает `{"type":"pong", ...}`; бинарные фреймы -> JSON ошибка `unsupported_binary`.

## 6. Критерии PASS / FAIL

**PASS (smoke):**
- S-SRV-01, S-MCP-01, S-MCP-02, S-MCP-03, S-MCP-04 проходят полностью.
- S-MCP-05 даёт предсказуемые ошибки (без 5xx/crash).
- Сервер не падает, логи без паник.

**CONDITIONAL PASS:**
- Базовый MCP/pairing проходит, но есть проблемы в auth/supabase режиме, CORS allowlist, WS/mobile UI.

**FAIL (no-go):**
- Сервер не стартует.
- `/health` или `/mcp` недоступны.
- `tools/list`/`tools/call` не работают.
- Pairing-flow не доходит до `confirmed` или agent не появляется/не ревокается.
- Паника/краш процесса.

## 7. Наблюдения / риски (для отчёта)

- In-memory состояние: restart = потеря всех данных (ожидаемо для MVP).
- Local auth — stub (пароли plaintext в памяти, нет rate limit / recovery / RBAC).
- MCP tool-ошибки бизнес-логики возвращаются как `result.isError=true` (а не JSON-RPC `error`) — клиент должен проверять `isError`.
- Confirm pairing выполняется через REST (`/api/v1/pair/confirm`), не через MCP tool.
- `list_agents/get_agent` считают agent offline, если `last_seen_at` старше ~90 сек (heartbeat/status обновляют состояние).
- CORS по умолчанию permissive (`*`).

## 8. Шаблон отчёта о прогоне

```text
Дата/время:
Окружение: (OS, Rust version, cargo run / debug exe)
Конфиг: (COREPAIR_PORT, auth_mode, SUPABASE_URL задан? да/нет)
База URL:

Результаты:
- S-SRV-01: PASS/FAIL/BLOCKED — комментарий
- S-SRV-02: PASS/FAIL/BLOCKED — комментарий
- S-MCP-01: PASS/FAIL/BLOCKED — комментарий
- S-MCP-02: PASS/FAIL/BLOCKED — комментарий
- S-MCP-03: PASS/FAIL/BLOCKED — комментарий
- S-MCP-04: PASS/FAIL/BLOCKED — комментарий
- S-SRV-03: PASS/FAIL/BLOCKED — комментарий
- S-SRV-04: PASS/FAIL/BLOCKED/N/A — комментарий
- S-MCP-05: PASS/FAIL/BLOCKED — комментарий
- S-MOB-01: PASS/FAIL/BLOCKED/N/A — комментарий

Дефекты (P0/P1/P2):
1. [ID] симптом / шаги воспроизведения / фактический vs ожидаемый результат / логи

Итог: GO / CONDITIONAL GO / NO-GO
```

## TEAM_NOTES

- Чеклист составлен по фактическому коду `corepair-server` (routes/mcp/state/auth/pairing), без запуска runtime в этом проходе.
- Ключевая особенность для MCP-клиентов: ошибки инструментов часто приходят как `result.isError=true` (JSON-RPC success), а не как JSON-RPC `error`; JSON-RPC `error` используется для неизвестного метода/инструмента/невалидного вызова.
- Для сквозного smoke pairing нужен REST `POST /api/v1/pair/confirm` (в MCP есть create/poll, но нет confirm tool).
- Для local smoke обязательно очищать `SUPABASE_URL`/`SUPABASE_ANON_KEY`, иначе сервер уйдёт в supabase-режим.
