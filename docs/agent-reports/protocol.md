# CorePair / MCP Protocol Plan (Draft v0.1)

Дата: 2026-12-22  
Статус: proposal (согласование перед реализацией)  
Область: `corepair-server`, CoreIDE desktop, mobile web, Android companion, внешние агенты (OpenCode/Codex/Claude Code и др.)

## 1. Цель

Определить единый протокол взаимодействия CorePair для:
- сопряжения устройств/агентов (pairing),
- управления агентами и их присутствием,
- вызова инструментов через MCP,
- доставки событий в реальном времени,
- безопасного доступа (authN/authZ, аудит, лимиты).

Протокол должен покрывать текущий MVP и задавать совместимый путь развития без ломки клиентов.

## 2. Текущее состояние (baseline из кода)

Фактически реализовано в `corepair-server`:

- **Транспорт/интерфейсы:** HTTP (axum), WebSocket `/ws` (stub), MCP JSON-RPC `POST /mcp`.
- **Auth:** local in-memory stub или Supabase GoTrue proxy (`/api/v1/auth/*`), bearer session token.
- **Pairing:** device-code flow (`/api/v1/pair/device-code`, `/confirm`, `/poll`), in-memory.
- **Agents:** реестр агентов (`/api/v1/agents`, `GET/DELETE /api/v1/agents/:id`, heartbeat по bearer agent token).
- **MCP methods:** `initialize`, `ping`, `tools/list`, `tools/call`, `notifications/initialized` (tolerated).
- **MCP tools (сейчас):** `ping`, `get_server_info`, `server_status`, `list_agents`, `get_agent`, `create_pair_code`, `get_pair_status`, `revoke_agent`.
- **Хранилище:** in-memory (рестарт очищает состояние).
- **Ограничения:** нет RBAC/ownership, нет постоянного аудита, нет подписи событий, WS не является полноценным агентным каналом, CORS по умолчанию permissive.

Этот документ фиксирует **целевой контракт** и помечает, что уже есть в MVP.

## 3. Принципы протокола

1. **Local-first / server-mediated:** CoreIDE остаётся локальным; CorePair — контрольная плоскость (auth, pairing, registry, policy, routing).
2. **Явные границы доверия:** пользовательский токен != агентный токен != MCP session.
3. **Идемпотентность и наблюдаемость:** все мутирующие операции имеют `request_id`; события и действия аудируются.
4. **Capability-based:** агент объявляет capabilities; сервер/клиент фильтруют инструменты и права по ним.
5. **Версионирование:** версия протокола и версии схем инструментов фиксируются явно.
6. **Совместимость MVP:** текущие REST/MCP endpoints сохраняются; новые поля добавляются обратно-совместимо.

## 4. Термины и идентификаторы

- **User** — учётная запись (Supabase/local stub).
- **Device** — клиентское устройство (desktop/mobile/android/web).
- **Agent** — исполнитель инструментов/действий, зарегистрированный в CorePair.
- **Pairing session** — процесс связывания устройства/агента с пользователем.
- **Session token** — bearer токен пользователя (`cp_sess_*` local / Supabase access token).
- **Agent token** — bearer токен агента (`cp_agent_*`), используется для heartbeat и агентского канала.
- **Request ID** — уникальный ID запроса (`req_*` / UUID), для идемпотентности и трассировки.
- **Event ID** — уникальный ID события (`evt_*` / UUID), монотонный в рамках потока.

Рекомендуемый формат ID в API: строки с префиксом + UUID/ULID (человекочитаемо в логах).

## 5. Транспортные каналы (целевой стек)

| Канал | Назначение | Статус MVP | Целевой статус |
|---|---|---|---|
| `POST /mcp` (JSON-RPC 2.0 over HTTP) | discovery и вызов инструментов | Есть | Оставить как базовый канал |
| `GET /ws` (WebSocket) | realtime события, presence, уведомления | Stub (hello/ack/ping) | Основной event channel |
| REST `/api/v1/*` | auth, pairing, agents, health/info | Есть (частично) | Оставить для управления/совместимости |
| SSE (опционально) `/api/v1/events` | read-only поток событий для web/mobile fallback | Нет | Опционально, если WS недоступен |

### 5.1. MCP over HTTP (базовый)

- Формат: JSON-RPC 2.0 (`jsonrpc`, `id`, `method`, `params`).
- Ошибки транспорта/метода: JSON-RPC `error` (`-32601`, `-32602`, ...).
- Ошибки инструмента: успешный RPC-ответ с `result.isError=true` и структурой `structuredContent.error/message` (как в текущей реализации).
- Поддержка уведомлений (без `id`) сохраняется.
- Цель: добавить поддержку `Mcp-Session-Id`/сессий MCP при переходе к stateful tool execution.

### 5.2. WebSocket Event Channel (целевой)

Назначение: сервер пушит события клиентам; клиенты подтверждают доставку.

Фазы:
- **v0 (сейчас):** hello/ack/ping.
- **v1:** аутентификация канала, подписки, серверные события pairing/agent/presence.
- **v2:** двунаправленные запросы на выполнение действий агентом (tool dispatch) + ack/result.

## 6. Конверт событий (Event Envelope)

Все WS/SSE события используют единый конверт:

```json
{
  "type": "event",
  "event": "agent.status.changed",
  "event_id": "evt_01J...",
  "timestamp": "2026-12-22T12:00:00Z",
  "request_id": "req_01J...", 
  "session_id": "sess_01J...",
  "actor": { "kind": "agent|user|server", "id": "..." },
  "subject": { "kind": "agent|pairing|tool_call|session", "id": "..." },
  "data": { }
}
```

Правила:
- `event_id` уникален; потребитель обязан дедуплицировать.
- `request_id` проставляется, если событие вызвано запросом.
- `data` валидируется по схеме конкретного события.
- Порядок гарантируется **в пределах одного subject** (best effort на MVP, strict в v2 с sequence).

### 6.1. Команды/ACK по WS (v1+)

Клиент -> сервер:
```json
{ "type": "subscribe", "id": "req_1", "channels": ["agents", "pairing", "user:me"] }
{ "type": "ack", "event_id": "evt_..." }
{ "type": "ping", "id": "req_2" }
```

Сервер -> клиент:
```json
{ "type": "subscribed", "id": "req_1", "channels": ["agents"] }
{ "type": "pong", "id": "req_2", "time": "..." }
{ "type": "error", "request_id": "req_1", "error": "unauthorized", "message": "..." }
```

## 7. Каталог событий (целевой)

### 7.1. Pairing events

| Event | Когда | Ключевые поля `data` |
|---|---|---|
| `pairing.code.created` | создан device code | `device_code`, `user_code_masked`, `platform`, `device_name`, `expires_at`, `interval_seconds` |
| `pairing.code.confirmed` | user подтвердил код | `device_code`, `agent_id`, `platform`, `device_name` |
| `pairing.code.expired` | код истёк | `device_code`, `expired_at` |
| `pairing.code.cancelled` | код отменён пользователем/системой | `device_code`, `reason` |
| `pairing.poll.status` (опц., debug/audit) | зафиксирован poll | `device_code`, `status` |

Примечание: `user_code` в событиях не передавать в открытом виде (только masked, например `AB**-**34`).

### 7.2. Agent / presence events

| Event | Когда | Ключевые поля `data` |
|---|---|---|
| `agent.registered` | агент создан после confirm | `agent` (public view) |
| `agent.heartbeat` | получен heartbeat | `agent_id`, `status`, `last_seen_at`, `client_version` |
| `agent.status.changed` | online/offline/busy/idle/paired | `agent_id`, `old_status`, `new_status`, `reason` |
| `agent.capabilities.updated` | изменились capabilities/version | `agent_id`, `capabilities`, `client_version` |
| `agent.revoked` | агент отозван/удалён | `agent_id`, `revoked_by`, `reason` |
| `agent.token.rotated` (v2) | перевыпущен токен | `agent_id`, `rotated_at` |

### 7.3. Session / auth events (минимум для аудита)

| Event | Когда | Ключевые поля `data` |
|---|---|---|
| `auth.session.created` | login/register success | `user_id`, `mode`, `session_hint` |
| `auth.session.revoked` | logout/revoke | `user_id`, `session_hint`, `reason` |
| `auth.refresh.issued` (supabase) | refresh | `user_id` |

### 7.4. Tool / MCP events (v2)

| Event | Когда | Ключевые поля `data` |
|---|---|---|
| `tool.call.requested` | получен запрос на tool call | `tool`, `agent_id?`, `caller` |
| `tool.call.started` | выполнение началось | `tool_call_id`, `tool` |
| `tool.call.completed` | успешно завершено | `tool_call_id`, `duration_ms` |
| `tool.call.failed` | ошибка выполнения | `tool_call_id`, `error_code`, `duration_ms` |

## 8. Каталог MCP tools (контракт)

### 8.1. Уже реализовано (MVP)

| Tool | Назначение | Вход | Примечание |
|---|---|---|---|
| `ping` | Проверка доступности | `{}` | Есть |
| `get_server_info` | Информация о сервере/endpoint'ах | `{}` | Есть |
| `server_status` | Health/uptime/stats/auth mode | `{}` | Есть |
| `list_agents` | Список агентов | `{}` | Есть (без owner-фильтра) |
| `get_agent` | Агент по UUID | `{ agent_id }` | Есть |
| `create_pair_code` | Создать pairing code | `{ device_name, platform, client_version?, capabilities? }` | Есть |
| `get_pair_status` | Poll статуса pairing | `{ device_code }` | Есть |
| `revoke_agent` | Отозвать агента | `{ agent_id }` | Есть |

### 8.2. Планируемые tools (v1)

| Tool | Назначение | Вход (минимум) | Требования безопасности |
|---|---|---|---|
| `whoami` | Текущий пользователь/контекст токена | `{}` | user token обязателен |
| `list_my_agents` | Агенты текущего пользователя | `{ include_offline? }` | user token + owner filter |
| `rename_agent` | Переименовать агента | `{ agent_id, name }` | owner/admin |
| `rotate_agent_token` | Перевыпуск agent token | `{ agent_id }` | owner/admin + audit |
| `set_agent_policy` | Ограничения tool-вызовов | `{ agent_id, policy }` | owner/admin |
| `list_audit_events` | Чтение аудита | `{ subject_id?, limit? }` | owner/admin, пагинация |

### 8.3. Планируемые tools для реальных действий CoreIDE (v2, через агент)

Ниже — целевой namespace (пример), фактический набор зависит от возможностей CoreIDE:

- `workspace.list_files` / `workspace.read_file` / `workspace.apply_patch`
- `terminal.run` (ограниченный, policy-gated)
- `git.status` / `git.diff` (read-only по умолчанию)
- `diagnostics.get`
- `agent.echo` / `agent.capabilities`

Правило: опасные операции (`write`, `run`, `network`, `git push`) — только через policy + явное подтверждение/доверенный режим.

### 8.4. Контракт ошибок tool-вызова

`structuredContent` для ошибок инструмента:
```json
{
  "error": "agent_not_found",
  "message": "Agent was not found",
  "retryable": false,
  "details": { }
}
```

Рекомендуемые коды: `invalid_argument`, `unauthorized`, `forbidden`, `not_found`, `conflict`, `expired`, `rate_limited`, `internal_error`, `upstream_unavailable`.

## 9. Pairing Protocol (детализация)

### 9.1. Цель pairing

Безопасно связать клиентское устройство/агент с аккаунтом пользователя и выдать агенту ограниченный credential.

### 9.2. Состояния pairing session

`pending -> confirmed`  
`pending -> expired`  
`pending -> cancelled`  
`confirmed -> consumed` (опционально, если токен выдаётся отдельным шагом)

Текущее MVP: `pending/confirmed/expired` в in-memory записи (по сути без отдельного consumed).

### 9.3. Последовательность (MVP, реализовано)

1. Клиент вызывает `POST /api/v1/pair/device-code` (или MCP `create_pair_code`) с `device_name`, `platform`, опц. `client_version/capabilities`.
2. Сервер возвращает `device_code`, `user_code`, `verification_uri`, `expires_in_seconds`, `interval_seconds`.
3. Пользователь подтверждает код через `POST /api/v1/pair/confirm` (`user_code`).
4. Сервер создаёт `AgentDevice`, выдаёт `access_token` (agent token), помечает код подтверждённым.
5. Клиент poll'ит `POST /api/v1/pair/poll` (или MCP `get_pair_status`) до `confirmed`.
6. Агент использует `access_token` для `POST /api/v1/agents/heartbeat`.

### 9.4. Целевая последовательность (v1, безопаснее)

1. **Create**: устройство запрашивает pairing code (device-bound metadata + nonce).
2. **Display**: устройство показывает `user_code` и/или QR/deep-link.
3. **Approve**: авторизованный пользователь подтверждает код в доверенном UI (desktop/mobile web) и видит fingerprint устройства.
4. **Bind**: сервер привязывает агента к `user_id` (owner) и создаёт агентную запись.
5. **Token issue**: сервер выдаёт агентный токен (короткоживущий) + refresh/rotation схему (v2) или one-time exchange.
6. **Poll/Notify**: клиент получает подтверждение через poll или WS event `pairing.code.confirmed`.
7. **Activate**: агент делает первый heartbeat и публикует capabilities.

### 9.5. Правила pairing

- `user_code` короткий, человекочитаемый, одноразовый, с TTL (сейчас 10 мин).
- `device_code` — машинный секрет для polling, не показывать пользователю.
- Лимит попыток confirm/poll по IP/device_code/user_code.
- При confirm логировать кто подтвердил (user_id) и откуда (client metadata).
- Подтверждение уже подтверждённого кода может возвращать тот же результат только в ограниченном окне (idempotent retry), затем `conflict/expired`.

## 10. Agent Model и жизненный цикл

### 10.1. Модель агента (текущее + целевое)

Текущее (`AgentDevice`): `id`, `name`, `platform`, `paired_at`, `last_seen_at`, `status`, `last_heartbeat_at?`, `client_version?`, `capabilities?`.

Целевые поля (v1+):
- `owner_user_id` (обязательно)
- `device_id` / стабильный fingerprint устройства
- `agent_kind` (coreide-desktop, android-companion, opencode-bridge, custom)
- `scopes` / `policy_id`
- `created_by_pairing_id`
- `revoked_at`, `revoke_reason`
- `last_ip` / `last_user_agent` (только в audit/private view)

### 10.2. Статусы агента

- `paired` — зарегистрирован, но ещё не подтвердил активное присутствие.
- `online` — heartbeat в пределах окна (сейчас 90s).
- `idle` / `busy` — опциональные статусы, сообщаемые агентом.
- `offline` — heartbeat просрочен.
- `revoked` — доступ отозван (терминальный).

### 10.3. Heartbeat контракт

Запрос (`POST /api/v1/agents/heartbeat`, Bearer agent token):
```json
{ "status": "online|idle|busy", "client_version": "0.1.0", "capabilities": ["mcp", "fs.read"] }
```

Ответ: публичная запись агента + `server_time`.

Правила:
- heartbeat не должен создавать агента (только обновлять существующего).
- неизвестный/отозванный token -> `401/404`.
- слишком частые heartbeat rate-limit'ятся (но с мягким порогом).
- переходы статуса генерируют `agent.status.changed` только при реальном изменении.

### 10.4. Управление агентами

REST (MVP уже есть): list/get/delete(revoke) + heartbeat.  
Целевые дополнения: rename, rotate token, policy update, owner-scoped list.

## 11. Security Plan

### 11.1. Угрозы (минимальный перечень)

- Перехват/утечка user/agent token.
- Подбор `user_code` (bruteforce pairing).
- Несанкционированный вызов MCP tools / чтение чужих агентов.
- CSRF/неправильная CORS-конфигурация при веб-доступе.
- SSRF/опасные tool-вызовы при появлении сетевых/exec инструментов.
- Отсутствие аудита (невозможно расследовать инцидент).

### 11.2. AuthN (аутентификация)

- **User auth:** Supabase GoTrue в production, local stub только для dev/MVP.
- **Agent auth:** отдельный bearer token агента (не user token).
- **Transport:** TLS обязателен вне localhost.
- **Token storage:** токены не логировать; в логах только хэши/хвост (last 4 chars).
- **Срок жизни:** user session по политике Supabase; agent token с ротацией/отзывом (v1+).

### 11.3. AuthZ (авторизация)

MVP gap: owner-binding отсутствует. Целевые правила:

- Пользователь видит/управляет только своими агентами (`owner_user_id`).
- Подтверждение pairing требует валидный user session.
- MCP tools, раскрывающие приватные данные, требуют auth-контекст.
- Агент может вызывать только heartbeat/собственные agent endpoints, но не user-management.
- Админ-операции (debug/global list) — отдельная роль.

Матрица (v1):

| Операция | User session | Agent token | Anonymous |
|---|---:|---:|---:|
| `/health`, `/version` | yes | yes | yes |
| `/api/v1/auth/*` (login/register/config) | partial | no | yes (config/login/register) |
| pairing create | yes (целевое) | no | временно в MVP |
| pairing confirm | yes | no | no (целевое) |
| list/get own agents | yes | no | no |
| heartbeat | no | yes | no |
| MCP read-only public (`ping`) | yes | yes | optional (dev) |
| MCP mutating / sensitive | yes (scoped) | limited | no |

### 11.4. Защита протокола и API

- **Rate limiting:** login, pairing confirm/poll, MCP tools/call, heartbeat.
- **Bruteforce защита pairing:** лимит попыток на `user_code`, экспоненциальная задержка/блокировка.
- **CORS:** в production whitelist (`COREPAIR_CORS_ORIGINS`), без `*` для приватных endpoint'ов.
- **Input validation:** строгие лимиты длины/формата (`device_name`, `platform`, capabilities, UUID).
- **Idempotency:** `request_id` для confirm/create/tool dispatch; защита от повторной выдачи.
- **Audit log:** append-only события безопасности и управления (кто, что, когда, результат, IP/UA).
- **Secrets:** запрет `service_role` в клиенте; только anon key в mobile/web.

### 11.5. Безопасность MCP/tools

- Явный allowlist инструментов на сервере (уже есть по сути через match).
- Схемы input валидируются до выполнения.
- Tool execution policy: `read` / `write` / `exec` / `network` уровни риска.
- Подтверждение пользователя для опасных действий (v2 UI flow).
- Таймауты, лимиты размера ответа, redaction секретов в результатах/логах.
- Для удалённых агентов — подпись/идентификация канала и защита от replay (`nonce`, `timestamp`, `event_id`).

### 11.6. Безопасность WS

- Аутентификация на подключении (token в заголовке/первом сообщении по выбранной схеме; не в query string по возможности).
- Подписки только на разрешённые каналы (свой user/свои агенты).
- Ограничение размера сообщений и частоты ping/pong.
- Закрытие соединения при невалидном auth/протоколе.

## 12. Наблюдаемость и аудит

Минимальные поля audit/event log:
- `timestamp`, `event_id`, `request_id`
- `actor_type`, `actor_id`
- `action` / `event_name`
- `subject_type`, `subject_id`
- `result` (`ok/error`), `error_code`
- `source_ip`, `user_agent` (если применимо)
- `metadata` (без секретов)

Метрики (v1):
- количество активных WS соединений
- pairing success/expired/failure rate
- online agents / heartbeat latency
- MCP tool calls, error rate, p95 latency

## 13. План внедрения (по этапам)

### Phase 0 (зафиксировать контракт, без ломающего рефактора)
- Синхронизировать документ с фактическими endpoints/tools.
- Добавить `request_id` в логи и (опционально) в ответы.
- Единый error envelope в MCP tool errors (уже частично есть).

### Phase 1 (безопасный pairing + ownership)
- Привязать агента к пользователю (`owner_user_id`).
- Требовать auth для confirm/list/get/revoke (по роли/владельцу).
- Rate limit на pairing/auth.
- WS события `pairing.*`, `agent.*` (read-only push).

### Phase 2 (надёжный агентный канал)
- WS auth + подписки + ack.
- Heartbeat/presence state machine + события статусов.
- Persistent storage (SQLite/Postgres) для users/sessions/agents/pairings/audit.

### Phase 3 (реальные MCP действия)
- Tool registry с policy/рисками.
- Выполнение инструментов на агенте через защищённый канал (dispatch/result).
- Подтверждение опасных действий, аудит tool calls, трассировка.

## 14. Открытые вопросы (нужно решить перед v1)

1. Канонический MCP transport для продакшена: только HTTP JSON-RPC или добавить streamable transport/SSE?
2. Какой идентификатор пользователя является source of truth при Supabase mode (UUID из Supabase) и как маппить local mode?
3. Нужен ли one-time exchange вместо возврата `access_token` напрямую в poll/confirm?
4. Формат QR/deep-link для мобильного подтверждения pairing (`corepair://pair?code=...`).
5. Модель scopes/policy (простые роли vs capability ACL на инструмент).
6. Нужна ли multi-tenant организация/workspace уже в v1 или достаточно user-level ownership?

## 15. Критерии готовности протокола v1

- Документированный и стабильный контракт для pairing/agents/events/tools.
- Owner-bound доступ к агентам.
- Аудит и rate limits на критичных endpoint'ах.
- WS события для pairing/presence работают и задокументированы.
- MCP tool errors/inputs валидируются единообразно.
- Mobile web и Android companion используют одинаковый поток pairing/agents.
