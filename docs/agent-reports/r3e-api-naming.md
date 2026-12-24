# R3E — рекомендации по именованию API / полей / ошибок CorePair

Дата: 2026-12-24  
Статус: draft (отчёт, без изменений кода)  
Основание: фактический контракт из `corepair-server/src/*` (`routes/*`, `models.rs`, `error.rs`, `state.rs`) + `docs/COREPAIR.md` + `docs/agent-reports/protocol.md`.

## Цель

Сделать контракт CorePair предсказуемым для desktop/mobile/MCP-клиентов: одинаковые имена ресурсов, полей, статусов и ошибок; минимум двусмысленностей; безопасная эволюция без ломания клиентов.

## Принципы (коротко)

1. **Один концепт — одно имя.** Если это токен доступа агента, он везде называется одинаково; если это пользовательская сессия — тоже.
2. **snake_case для JSON, kebab-case для URL path segments, lower_snake_case для error code / enum values.** Не смешивать стили в одном слое.
3. **Имена отражают домен, а не реализацию.** `session_token` лучше, чем `token`; `pairing` лучше, чем случайный набор `device-code/confirm/poll`.
4. **Явные состояния вместо булевых флагов там, где возможны расширения.** `status` масштабируется лучше, чем `paired: true`.
5. **Аддитивная совместимость по умолчанию.** Новые поля добавлять можно; переименование/удаление — только через версию или период совместимости.
6. **Ошибки машинно-читаемые.** Стабильный `code`, человекочитаемый `message`, опциональный `details`; HTTP status не подменяет код.
7. **Не раскрывать внутренности.** Имена/сообщения не должны утекать стек-трейсы, SQL/Supabase внутренности, секреты.

## Текущее состояние (инвентаризация)

### REST маршруты (факт)

- Служебные: `GET /health`, `GET /version`, `GET /info`, `GET /mobile`, `GET /ws`, `POST /mcp`.
- Auth: `GET /api/v1/auth/config`, `POST /api/v1/auth/register`, `POST /api/v1/auth/login`, `GET /api/v1/auth/me`, `POST /api/v1/auth/logout`, `POST /api/v1/auth/refresh`.
- Pairing: `POST /api/v1/pair/device-code`, `POST /api/v1/pair/confirm`, `POST /api/v1/pair/poll`.
- Agents: `GET /api/v1/agents`, `GET /api/v1/agents/:id`, `DELETE /api/v1/agents/:id`, `POST /api/v1/agents/heartbeat`.

### Наблюдаемые несостыковки

| Область | Сейчас | Проблема | Рекомендация |
|---|---|---|---|
| Auth token naming | `AuthResponse.token` (+ `refresh_token`) | `token` слишком общий; в pairing используется `access_token` | Единый контракт: `access_token` (+ `token_type`, `expires_in`, `refresh_token`) или явно `session_token` для local-mode |
| Pairing result | `PairConfirmResponse { paired: bool, agent, access_token }` | `paired` всегда true; дублирует смысл | Убрать `paired`, использовать `status: "confirmed"` / HTTP semantics |
| Pairing lifecycle | confirm = 200 + agent/token; poll = `{status: pending|confirmed,...}`; expired/not found = error | Смешаны два стиля: статус в payload и статус через ошибку | Зафиксировать единый state machine (см. ниже), решить где terminal states |
| Agent identity in MCP | tool arg `agent_id`, но REST path `:id` | Небольшой дрейф терминов | В REST принять `agent_id` в docs/SDK; в JSON везде `agent_id` |
| Heartbeat route | `POST /api/v1/agents/heartbeat` (agent by token) | Не REST-ресурсный стиль, но практичный | Оставить как alias, канонический: `POST /api/v1/agent/heartbeat` (singular, "current agent") или `/api/v1/agents/me/heartbeat` |
| Agent status | `paired/online/offline/busy/idle` (+ internal revoked) | Смешаны presence и lifecycle | Разделить `status` (lifecycle) и `presence` (online/offline) или зафиксировать словарь |
| Error envelope | `{ "error": "code", "message": "..." }` | Нет `details/request_id`; `error` = код, не объект | Переименовать поле в `code` (или оставить alias), добавить `request_id` |
| Error codes | `invalid_*`, `user_already_exists`, `device_code_not_found`, но Supabase может вернуть свой `code` | Нестабильная поверхность при proxy | Нормализовать внешние коды CorePair + сохранять upstream в `details.upstream_code` |
| MCP errors | JSON-RPC error + tool-level `isError` + `structuredContent.error` | Два канала ошибок | Зафиксировать правило: transport/protocol -> JSON-RPC error; business/tool -> tool result `isError` |
| `/info.endpoints` keys | `pair_device_code` (snake) vs path `/pair/device-code` (kebab) | Косметический дрейф | В `endpoints` хранить канонические path strings; ключи либо убрать, либо синхронизировать |
| Version/time fields | `version`, `client_version`, `time`, `server_time`, `uptime_seconds` | В целом ок, но нет единого правила для "now" | `*_at` для событий, `server_time`/`time` только в служебных ответах |
| Token prefixes | `cp_sess_`, `cp_agent_` | Полезно для диагностики, но это implementation detail | Можно оставить, но не обещать как контракт; документировать как opaque |
| `verification_uri` | fake `https://pair.coreide.local/device` | Выглядит как реальный OAuth URI | Либо реальный URI, либо `verification_url` + явный `verification_mode: "local_code"` |

## Рекомендации по REST именованию

### 1) Ресурсы и пути

Сохранить `/api/v1` как prefix. Канонические ресурсы:

- `/api/v1/auth/session` — login/logout текущей сессии (опционально будущая нормализация).
- `/api/v1/auth/token/refresh` — refresh.
- `/api/v1/auth/config` — оставить (read-only config).
- `/api/v1/auth/me` — оставить как pragmatic alias; канонически можно `/api/v1/users/me`.
- `/api/v1/pairings/device-codes` (создать) и `/api/v1/pairings/device-codes/confirm|status` **или** оставить текущие пути как canonical для device-flow MVP.
- `/api/v1/agents` — коллекция.
- `/api/v1/agents/{agent_id}` — ресурс агента.
- `/api/v1/agents/{agent_id}/heartbeat` — если heartbeat от имени конкретного агента; если от текущего токена агента — `/api/v1/agent/heartbeat`.

**Практичный компромисс для MVP (без ломающих изменений):**
- Текущие пути оставить каноническими.
- В docs/SDK использовать точные имена: `pair/device-code`, `pair/confirm`, `pair/poll`.
- Новые пути добавлять только как aliases, не как вторые "равноправные" имена в примерах.

### 2) Имена операций

- `create`/`confirm`/`poll`/`revoke`/`refresh` — ок, если отражают действие.
- Не смешивать `delete` и `revoke` в одном уровне. Для агентов сейчас фактически revoke+delete записи: выбрать один внешний термин.
  - Рекомендация: внешне `revoke` (доменное), HTTP `DELETE` оставить; ответ/событие — `revoked`.

## Рекомендации по JSON-полям

### Базовые правила

- JSON: `snake_case`.
- Время: RFC3339 UTC, суффикс `_at` (`created_at`, `paired_at`, `last_seen_at`, `expires_at`).
- Длительности: `*_seconds` (уже ок).
- Булевы: `is_*` / `has_*` / `can_*` только когда реально бинарно; иначе enum `status`.
- ID: суффикс `_id` (`agent_id`, `user_id`, `request_id`).
- Токены: opaque string, имя по назначению (`access_token`, `refresh_token`, `agent_access_token` — но лучше не отдавать лишний раз).

### Auth

Текущее:
```json
{"token":"...", "refresh_token":"...", "expires_in":123, "user":{...}, "mode":"local"}
```

Рекомендуемый канонический ответ (v1.x, аддитивно):
```json
{
  "access_token": "...",
  "token_type": "Bearer",
  "expires_in": 3600,
  "refresh_token": "...",
  "user": {"user_id": "uuid", "email": "...", "display_name": "..."},
  "auth_mode": "supabase"
}
```

Совместимость:
- Оставить `token` как alias на `access_token` на переходный период.
- Оставить `mode` как alias на `auth_mode` (или наоборот), но в docs выбрать один.
- Для "signup требует подтверждение email" не возвращать пустой `token`. Лучше:
  - `status: "confirmation_required"` + `user` + без токенов; или
  - отдельный код/ответ `202`/`200` с явным статусом.

### User

Текущее: `UserPublic { id, email, display_name }`.

Рекомендация:
- Внутри user-объекта `id` допустим, но лучше `user_id` в DTO ответов верхнего уровня.
- Единообразие: либо везде вложенный `user.id`, либо везде `user_id`. Для MVP проще оставить `id` внутри `user`, но не вводить одновременно `id` и `user_id` для того же объекта.

### Pairing

Текущее создание:
```json
{"device_code":"...","user_code":"...","verification_uri":"...","expires_in_seconds":600,"interval_seconds":5}
```

Рекомендация (совместимо): добавить
- `pairing_id` (opaque) — опционально.
- `verification_mode`: `"code"` | `"url"` | `"code_and_url"`.
- `verification_url` (если URL реальный). `verification_uri` оставить alias если уже ушёл в клиенты.
- `status`: `"pending"` для единообразия.

Текущее подтверждение:
```json
{"paired":true,"agent":{...},"access_token":"..."}
```

Рекомендация:
```json
{"status":"confirmed","agent":{...},"agent_access_token":"..."}
```
Совместимость: оставить `paired` и `access_token` как deprecated aliases.

Текущий poll:
```json
{"status":"pending|confirmed","agent":null,"access_token":null,"retry_in_seconds":5}
```

Рекомендация:
- Зафиксировать статусы: `pending`, `confirmed`, `expired`, `canceled` (расширяемо).
- Для terminal states либо единый 200 со статусом, либо 4xx/410 — но выбрать одно правило. Для polling API обычно удобнее 200 + `status`.
- `retry_in_seconds` только для `pending`.

### Agent

Текущее:
```json
{"id","name","platform","paired_at","last_seen_at","status","last_heartbeat_at","client_version","capabilities"}
```

Рекомендация:
- `agent_id` в top-level ссылках; внутри объекта можно `id` (но задокументировать).
- `display_name` или `device_name`? Сейчас `name` слишком общее. Лучше `device_name` (совпадает с pairing request).
- `platform` — документированный словарь (`android`, `ios`, `windows`, `linux`, `macos`, `web`, `unknown`).
- Разделить:
  - `lifecycle_status`: `paired` | `revoked` (если сохраняем записи) 
  - `presence`: `online` | `offline` | `unknown`
  - или проще зафиксировать один enum `status` с точными правилами перехода (MVP-минимум).
- `capabilities` — массив стабильных строковых capability IDs (`filesystem.read`, `terminal.exec`), не произвольные UI-строки.

### Служебные ответы

- `HealthResponse.status` сейчас `"ok"` — ок, но добавить `ok: true` для единообразия с другими ответами.
- `version` endpoint может возвращать также `service`/`name` единообразно (сейчас `name` = `corepair-server` — ок).
- `InfoResponse.endpoints` лучше сделать объектом с каноническими URL path values; ключи не критичны, но не должны вводить в заблуждение.

## Рекомендации по ошибкам

### 1) Единый envelope

Текущее:
```json
{"error":"invalid_credentials","message":"Invalid email or password"}
```

Рекомендуемый (аддитивный, обратно совместимый):
```json
{
  "error": { 
    "code": "invalid_credentials",
    "message": "Invalid email or password",
    "details": {},
    "retryable": false
  },
  "request_id": "req_..."
}
```

MVP-компромисс без ломания клиентов:
- Оставить top-level `error` (string code) и `message`.
- Добавить `code` (alias), `request_id`, `details`, `retryable`.
- Документировать, что клиенты читают `code || error`.

### 2) Правила для кодов ошибок

- Формат: `lower_snake_case`, ASCII, стабильный.
- Код отражает причину, не HTTP статус (`unauthorized` плохо как code; `missing_authorization` хорошо).
- Не прокидывать сырые Supabase/внутренние коды как основной `code` без маппинга.

Рекомендуемый словарь (CorePair):

| Code | HTTP | Когда |
|---|---:|---|
| `invalid_json` | 400 | Невалидный JSON / тело |
| `unsupported_media_type` | 415 | Нет `application/json` |
| `validation_failed` | 400/422 | Общая ошибка валидации (с `details.field`) |
| `invalid_email` | 400 | Email пустой/невалидный |
| `weak_password` | 400 | Пароль не проходит политику |
| `invalid_device_name` | 400 | device_name пустой/слишком длинный |
| `invalid_platform` | 400 | platform пустой/невалидный |
| `invalid_user_code` | 400 | user_code пустой/формат неверный |
| `invalid_device_code` | 400 | device_code пустой/формат неверный |
| `invalid_agent_id` | 400 | UUID невалидный |
| `invalid_refresh_token` | 400 | refresh_token пустой |
| `missing_authorization` | 401 | Нет заголовка |
| `invalid_authorization` | 401 | Схема/формат Bearer неверный |
| `invalid_credentials` | 401 | Логин/пароль неверны |
| `invalid_token` | 401 | Сессия невалидна/истекла |
| `invalid_agent_token` | 401 | Токен агента невалиден |
| `forbidden` | 403 | Нет прав (когда появится authz) |
| `user_already_exists` | 409 | Email уже зарегистрирован |
| `agent_not_found` | 404 | Агент не найден |
| `device_code_not_found` | 404 | device_code/user_code не найден |
| `device_code_expired` | 410 | Код истёк |
| `refresh_not_supported` | 400/409 | Refresh недоступен в local mode (лучше 409/501 по политике) |
| `rate_limited` | 429 | Лимит запросов |
| `upstream_auth_error` | 502/401 | Ошибка Supabase auth proxy (с upstream details) |
| `internal_error` | 500 | Неожиданная ошибка |

Примечания:
- `invalid_*_field` коды допустимы для MVP, но лучше постепенно перейти к `validation_failed` + `details.field`.
- Для Supabase: маппить известные кейсы в CorePair codes; неизвестные — `upstream_auth_error` / `invalid_credentials` / `invalid_token` по смыслу, оригинал класть в `details.upstream_code`.

### 3) Сообщения (`message`)

- Короткие, безопасные, на английском (для стабильного UI/логирования) или с отдельным `message_key` для локализации.
- Не включать сырые значения токенов/паролей/секретов.
- Не обещать внутренние детали ("plaintext password mismatch" и т.п.).

## Рекомендации по MCP

### Имена методов

Текущие (`initialize`, `notifications/initialized`, `ping`, `tools/list`, `tools/call`) — соответствуют MCP/JSON-RPC и менять не нужно.

### Имена tools

Текущие snake_case — ок. Правила:
- `verb_object` (`get_server_info`, `list_agents`, `create_pair_code`).
- Не использовать синонимы (`fetch/get/read`) для одного типа действия без причины.
- Для destructive действий — явный глагол: `revoke_agent` (лучше, чем `delete_agent`, если домен "отзыв").

### Схемы аргументов/результатов

- Аргументы: snake_case, как в REST (`agent_id`, `device_code`, `device_name`).
- Результат tool: всегда `structuredContent` + текстовый fallback.
- Ошибка tool (бизнес): `isError: true`, `structuredContent.error.code`, `structuredContent.error.message`.
- Ошибка протокола (неизвестный tool, bad params): JSON-RPC `error`.
- Зафиксировать это в docs, чтобы клиенты не гадали.

## Рекомендации по WebSocket

Текущее: `{ "type": "hello|pong|ack|error", ... }`.

Рекомендация для будущих событий:
```json
{
  "type": "agent.presence_changed",
  "event_id": "evt_...",
  "request_id": "...",
  "ts": "2026-12-24T00:00:00Z",
  "data": { "agent_id": "...", "presence": "online" }
}
```

Правила:
- `type` — namespaced (`domain.event`), lower_snake_case segments.
- `ts` — время события.
- `data` — payload, без метаданных транспорта.
- Поддержать `ping/pong` как служебные.

## Политика совместимости / миграции

### Фаза 0 (документация, сейчас)
- Зафиксировать канонические имена в `docs/COREPAIR.md`.
- Пометить алиасы/неоднозначности (например `token` vs `access_token`, `name` vs `device_name`).

### Фаза 1 (аддитивно, без breaking)
- Добавить алиасы в ответах: `access_token` + `token`, `auth_mode` + `mode`, `code` + `error`.
- Добавить `request_id` в error envelope.
- Добавить `status` в pairing confirm response.
- Нормализовать внутренние ошибки Supabase в CorePair codes + `details.upstream_code`.

### Фаза 2 (контракт v1.1 / v2)
- Удалить deprecated aliases.
- Унифицировать agent status/presence.
- Выбрать единый стиль polling (200+status или terminal errors) и закрепить в SDK.

## Чеклист для новых endpoint'ов

- [ ] Путь в kebab-case, ресурс во множественном числе где уместно.
- [ ] JSON поля в snake_case.
- [ ] Ошибки через `ApiError` с machine-readable `code`.
- [ ] Есть валидация входа и понятный `invalid_*` / `validation_failed`.
- [ ] Ответ содержит только нужные поля (без секретов/внутренних токенов лишний раз).
- [ ] MCP tool (если есть) использует те же имена полей и коды ошибок.
- [ ] `docs/COREPAIR.md` и mobile/android клиенты обновлены.
- [ ] Добавлен smoke-тест/пример curl.

## Итог (приоритет)

**P0 (быстро, высокий эффект):** единый error envelope + `request_id`; нормализация Supabase кодов; документировать `token/access_token` и `paired/status`.  
**P1:** алиасы полей для совместимости; единый словарь agent status/presence; согласовать MCP/REST error semantics в docs.  
**P2:** версия контракта v2 с удалением алиасов и чистой схемой.

## TEAM_NOTES

- Отчёт только про именование/контракт; код не менялся.
- Главные риски дрейфа уже видны в текущем MVP: `token` vs `access_token`, `paired` vs `status`, смешение lifecycle/presence у агента, неодинаковые error-каналы REST/MCP.
- Для безопасного рефакторинга сначала добавить алиасы и документацию, потом мигрировать mobile/Android/desktop, и только затем убирать старые поля.
