# R3 — Аудит и план API CorePair (рабочий MVP)

**Дата:** 2026-12-24  
**Автор:** subagent (r3-backend-api)  
**Область:** `corepair-server/` (Axum + Tokio, in-memory state)  
**Ограничение:** только аудит/план, код не менялся.

## 1. Контекст и цель

CorePair — backend-компаньон для CoreIDE: аккаунт, pairing устройств/агентов, список агентов, MCP-интерфейс для инструментов, мобильная web-панель. Цель MVP: безопасный и предсказуемый локальный/командный контур "войти -> привязать устройство -> увидеть агент -> вызвать MCP tool" без ложных обещаний production-ready.

Источник фактов: `corepair-server/src/{main,routes/*,models,state,error,supabase}.rs`, `corepair-server/README.md`.

## 2. Текущее состояние API (as-is)

### 2.1 Транспорт и инфраструктура
- HTTP JSON API + MCP JSON-RPC (`POST /mcp`) + WS stub (`/ws`) + статика `/mobile`.
- Состояние полностью in-memory (`AppState.inner: RwLock<InnerState>`), теряется при рестарте.
- Auth режимы:
  - `local` (по умолчанию): пользователи/пароли/сессии в памяти.
  - `supabase`: прокси в GoTrue (`/auth/v1/*`) при наличии `SUPABASE_URL` + `SUPABASE_ANON_KEY`.
- CORS: по умолчанию permissive (`Any`); allowlist через `COREPAIR_CORS_ORIGINS` (CSV). Некорректные origin логируются, при пустом валидном списке fallback в permissive.
- Graceful shutdown по Ctrl+C / SIGTERM. Трассировка через `tracing`.

### 2.2 Инвентарь endpoint'ов

| Группа | Метод/путь | Auth | Назначение | Статус для MVP |
|---|---|---|---|---|
| Health | `GET /health` | нет | liveness/версия/uptime/auth_mode | OK |
| Health | `GET /version` | нет | имя+версия | OK |
| Health | `GET /info` | нет | сводка endpoints/MCP/stats | OK (не для публичного интернета) |
| Mobile | `GET /`, `/mobile` | нет | HTML панель | OK |
| Auth | `GET /api/v1/auth/config` | нет | режим auth + supabase_url | OK |
| Auth | `POST /api/v1/auth/register` | нет | регистрация | Нужна защита/лимиты |
| Auth | `POST /api/v1/auth/login` | нет | логин | Нужна защита/лимиты |
| Auth | `GET /api/v1/auth/me` | Bearer user token | профиль | OK |
| Auth | `POST /api/v1/auth/logout` | Bearer optional/required* | logout | Уточнить контракт |
| Auth | `POST /api/v1/auth/refresh` | нет (body refresh_token) | refresh (только Supabase) | OK |
| Pairing | `POST /api/v1/pair/device-code` | нет | создать device/user code | Нужна auth/привязка к user |
| Pairing | `POST /api/v1/pair/confirm` | нет | подтвердить user_code | Критично: нет auth |
| Pairing | `POST /api/v1/pair/poll` | нет | опрос статуса по device_code | OK по паттерну, но нужен rate limit |
| Agents | `GET /api/v1/agents` | нет | список агентов | Критично: нет auth/фильтра владельца |
| Agents | `GET /api/v1/agents/:id` | нет | карточка агента | Критично: нет auth |
| Agents | `DELETE /api/v1/agents/:id` | нет | revoke/delete | Критично: нет auth |
| Agents | `POST /api/v1/agents/heartbeat` | Bearer agent token | heartbeat/статус | OK (базово) |
| MCP | `POST /mcp` | нет | JSON-RPC tools | Критично: нет auth |
| WS | `GET /ws` | нет | echo/ack stub | Не для MVP-функций |

\* В local logout токен опционален (best-effort revoke), в Supabase обязателен.

### 2.3 Auth (факт)

- **Local:** email нормализуется (trim+lowercase), пароль min 6 / max 256, пароль хранится plaintext в памяти (`passwords: HashMap<Uuid,String>`). Сессия `cp_sess_*` в памяти. `logout` удаляет локальную сессию только если передан bearer.
- **Supabase:** signup/login/get_user/logout/refresh проксируются. При signup с email-confirmation может вернуться ответ без `access_token` — API отдаёт `token=""` и пользователя (корректно для UX, но нужно явно документировать).
- **Общее:** нет rate limit, нет lockout, нет audit, нет ролей/скоупов, нет CSRF (не нужно для bearer API), нет единого middleware авторизации.
- **Валидация:** базовая (email содержит `@`, длина пароля). Нет проверки сложности/утечек/доставляемости (и не надо в MVP).

### 2.4 Pairing (факт)

- `create_device_code`: принимает `device_name/platform/client_version/capabilities`, генерирует `device_code` (`dc_*`) и `user_code` (`XXXX-XXXX`, TTL 10 мин, interval 5 сек). Возвращает `verification_uri=https://pair.coreide.local/device` (захардкожено).
- `confirm_pairing`: по `user_code` создаёт `AgentDevice` + `access_token` (`cp_agent_*`), помечает pending как confirmed, идемпотентно возвращает уже подтверждённого агента. Можно передать override `device_name/platform`.
- `poll_pairing`: по `device_code` возвращает `pending|confirmed` (+ agent/access_token при confirmed). Ошибки: not_found/expired/invalid.
- Очистка просроченных кодов выполняется лениво при операциях (`cleanup_expired_codes`).
- **Критический пробел:** confirm/create/poll не требуют аутентификации и не связывают агента с пользователем. Любой, кто узнал/перебрал `user_code`, может подтвердить pairing.

### 2.5 Agents (факт)

- Модель: `id, name, platform, paired_at, last_seen_at, status, last_heartbeat_at?, client_version?, capabilities?`.
- `list_agents`/`get_agent`/`revoke_agent` — без auth. `revoke_agent` удаляет агента и токен, а также сбрасывает связанные pending записи.
- `heartbeat_agent` — требует Bearer agent token; обновляет `last_seen_at/heartbeat/status/client_version/capabilities`.
- Онлайн-статус вычисляется по `last_seen_at` (окно 90 сек) при чтении (`refresh_agent_online_flags`).
- Нет ownership (`user_id`), нет пагинации, нет фильтров, нет метаданных устройства (hostname/model/ip) кроме name/platform.

### 2.6 MCP (факт)

- JSON-RPC 2.0-подобный обработчик на `POST /mcp`.
- Методы: `initialize`, `notifications/initialized`, `ping`, `tools/list`, `tools/call`.
- Tools: `ping`, `get_server_info`, `server_status`, `list_agents`, `get_agent`, `create_pair_code`, `get_pair_status`, `revoke_agent`.
- Ошибки инструментов возвращаются как успешный RPC result с `isError: true` и `structuredContent.error` (кроме неизвестного метода/unknown tool/missing name — RPC error).
- Нет auth, нет rate limit, нет audit, нет scope на опасные tools (`revoke_agent`, `create_pair_code`).

### 2.7 WebSocket (факт)

- `/ws` принимает соединение, шлёт `hello`, отвечает `pong/ack/error` на текстовые JSON/текст. Бинарные фреймы отклоняются.
- Нет auth, нет подписок на события, нет привязки к агенту/пользователю, нет heartbeat-протокола. Для MVP это диагностический stub, не канал управления.

### 2.8 Модель ошибок (факт)

- HTTP ошибки: единый JSON `{ "error": "<code>", "message": "<human message>" }`.
- `ApiError::from_code` покрывает базовые кейсы (`invalid_credentials`, `device_code_not_found`, `agent_not_found` и т.д.); неизвестный код -> 500 `internal_error` с текстом `Unhandled error code: ...` (плохо для клиента/безопасности).
- Supabase ошибки маппятся через `status + err.code()/message()` (прозрачно, но коды/статусы могут быть нестабильны).
- MCP: смешанный стиль (RPC error vs tool isError). Это нужно зафиксировать в контракте.

## 3. Ключевые риски/разрывы (приоритет)

### P0 — блокеры рабочего MVP
1. **Нет авторизации на управлении pairing/agents/MCP.** Любой сетевой клиент может listar/revoke агентов и создавать/подтверждать pairing.
2. **Нет привязки агента к пользователю.** Даже после добавления auth нужно `owner_user_id` и проверки доступа.
3. **Pairing confirm без identity.** Подтверждение должно выполняться только аутентифицированным пользователем (владельцем сессии).
4. **CORS permissive по умолчанию.** Для локального MVP допустимо, но должен быть явный safe-default для non-local и предупреждение в `/info`/логах.
5. **Local auth небезопасен для чего-то кроме dev:** plaintext пароли в памяти, нет rate limit/lockout, нет персистентности.

### P1 — важно для стабильного MVP
6. **In-memory only.** Рестарт = потеря пользователей/сессий/агентов/кодов. Нужен минимальный persistence (SQLite/файл) или честная маркировка "ephemeral".
7. **MCP = полный control plane без ограничений.** Нужны те же auth/ownership правила, что и в REST.
8. **WS не аутентифицирован и не функционален.** Либо выключить из MVP-контракта, либо сделать read-only статус с токеном.
9. **Нестабильный контракт ошибок.** `Unhandled error code` как 500, разные источники кодов (local/supabase/internal), нет `request_id`.
10. **`verification_uri` захардкожен** (`pair.coreide.local`) — ломает реальный UX.

### P2 — качество/масштабирование
11. `stats()/list_agents()` берут write-lock и чистят состояние (побочный эффект на read path).
12. Нет пагинации/фильтров агентов, нет audit событий, нет метрик.
13. Нет OpenAPI/контрактных тестов/интеграционных smoke-тестов.
14. Нет лимитов тела запроса/общего rate limiting/защиты от brute-force `user_code`.

## 4. Целевой контракт MVP (to-be)

### 4.1 Принципы
- **Один ресурс — один владелец.** Agent принадлежит user. Все agent/pairing операции требуют user auth (кроме poll по `device_code` и agent heartbeat по agent token).
- **Явные токены.** User Bearer token != Agent Bearer token. Разные prefix/namespace и разные проверки.
- **Ephemeral допустим, но прозрачен.** Если storage остаётся in-memory, API/README должны явно говорить "данные теряются при рестарте".
- **Единый формат ошибок.** Всегда `{error, message, request_id?, details?}`; `details` только безопасные.
- **Минимальная поверхность.** WS не обещать как управление, пока нет auth/events.

### 4.2 Матрица доступа (MVP)

| Endpoint / действие | Anonymous | User token | Agent token |
|---|---:|---:|---:|
| `/health`, `/version`, `/api/v1/auth/config` | ✅ | ✅ | ✅ |
| `/info` (детальный) | локально/dev | ✅ (admin/dev) | ❌ |
| register/login/refresh | ✅ (rate-limited) | ✅ | ❌ |
| `/auth/me`, `/auth/logout` | ❌ | ✅ | ❌ |
| `POST /pair/device-code` | ❌ | ✅ | ❌ |
| `POST /pair/confirm` | ❌ | ✅ | ❌ |
| `POST /pair/poll` | ✅ (по device_code, rate-limited) | ✅ | ❌ |
| `GET/DELETE /agents*` | ❌ | ✅ (только свои) | ❌ |
| `POST /agents/heartbeat` | ❌ | ❌ | ✅ |
| `/mcp` | ❌ (или только ping локально) | ✅ (scoped) | опционально (огр. tools) |
| `/ws` | dev-only | ✅ (будущее) | ✅ (будущее) |

### 4.3 Рекомендуемые изменения контракта (без ломки клиентов резко)

1. **Auth**
   - Добавить middleware `require_user_auth` (local session или Supabase access token).
   - Единый ответ auth-ошибок: `401 missing_authorization|invalid_authorization|invalid_token|token_expired`.
   - `logout`: принимать Bearer всегда; в local отсутствие токена -> `401` (сейчас тихий успех). Это чище для безопасности.
   - Добавить `GET /api/v1/auth/session` или расширить `/me` полем `mode/expires_at` (опционально).

2. **Pairing**
   - `POST /api/v1/pair/device-code`: требовать user auth; сохранять `owner_user_id`.
   - `POST /api/v1/pair/confirm`: требовать user auth; подтверждать только код, принадлежащий этому user (или одноразовый code с явной моделью подтверждения на странице `/mobile` от имени залогиненного user).
   - В `DeviceCodeResponse` заменить `verification_uri` на вычисляемый (`COREPAIR_PUBLIC_BASE_URL` + `/mobile?pair=...` или реальный путь).
   - Добавить `POST /api/v1/pair/cancel` (user) и/или TTL cleanup endpoint не нужен; достаточно ленивой очистки.
   - Ограничить poll: rate limit по IP + device_code, единый ответ `pending/confirmed/expired/not_found`.

3. **Agents**
   - Добавить `owner_user_id`, `agent_token_hash` (не хранить raw token) / или raw только в памяти для MVP с пометкой риска.
   - `GET /api/v1/agents`: фильтр только по владельцу.
   - `GET /api/v1/agents/:id`: 404 если не принадлежит user (не раскрывать чужое существование).
   - `DELETE /api/v1/agents/:id`: только владелец; ответ оставить `{ok, deleted_id}`.
   - Добавить `POST /api/v1/agents/:id/rename` (опционально для MVP UI).
   - Heartbeat: принимать только известный agent token; опционально обновлять `last_ip`/`user_agent` (только в audit, не в публичном API).

4. **MCP**
   - Требовать user auth для control-plane tools (`list_agents`, `get_agent`, `create_pair_code`, `get_pair_status`, `revoke_agent`, `server_status` с чувствительными stats опционально).
   - Разделить tools на `public`/`user`/`agent`.
   - Зафиксировать правило ошибок: protocol errors = JSON-RPC error; tool execution/business errors = tool result `isError:true`.
   - Добавить `initialize` поля `capabilities.experimental.corepair` и версию контракта сервера.

5. **Errors**
   - Ввести стабильные коды: `validation_error`, `unauthorized`, `forbidden`, `not_found`, `conflict`, `gone`, `rate_limited`, `internal_error`, `upstream_auth_error`.
   - Не возвращать raw internal messages/`Unhandled error code: ...` наружу; логировать детали на сервере.
   - Добавить `request_id` (из header `x-request-id` или генерировать).

## 5. План реализации (пошагово)

### Фаза A — MVP Security/Correctness (1-2 дня)
- [ ] Middleware auth для user endpoints + unit tests на матрицу доступа.
- [ ] Добавить `owner_user_id` в pending pair codes и agent records.
- [ ] Закрыть auth на `/pair/*` (кроме poll) и `/api/v1/agents*` (кроме heartbeat).
- [ ] Ограничить `/mcp`: минимум bearer user auth; revoke/list/get/create_pair/status только для своих ресурсов.
- [ ] Rate limit (in-memory) на login/register/confirm/poll/mcp.
- [ ] Нормализовать error mapping (убрать утечку internal code names).

**Критерий готовности:** чужой пользователь/аноним не может увидеть или отозвать агента; confirm требует логин.

### Фаза B — MVP Contract Polish (1 день)
- [ ] Единый формат ошибок + `request_id`.
- [ ] Версионировать MCP tool schema/ответы (добавить `contract_version` в `get_server_info`/`server_status`).
- [ ] Сделать `verification_uri` конфигурируемым (`COREPAIR_PUBLIC_BASE_URL`).
- [ ] Документировать поведение Supabase email confirmation (`token` может быть пустым).
- [ ] Обновить README/.env.example/mobile panel под новый контракт.

**Критерий готовности:** мобильная панель и MCP клиент работают по одной и той же auth модели.

### Фаза C — Persistence/Observability (после MVP, 1-2 дня)
- [ ] SQLite (или Postgres/Supabase table) для users-local/agents/pair_codes/sessions.
- [ ] Миграции и очистка expired codes по таймеру.
- [ ] Audit log (`who`, `action`, `target`, `ip`, `ts`).
- [ ] `/health` (liveness) + `/ready` (зависимости) раздельно.
- [ ] Метрики (counts/latency/error rate).

### Фаза D — Realtime/Agent Runtime (позже)
- [ ] WS auth + события (`agent.online`, `agent.offline`, `pair.confirmed`).
- [ ] Agent command channel / task protocol (отдельный ADR).
- [ ] Scopes для agent tokens и ротация токенов.

## 6. Предлагаемые схемы (MVP-минимум)

### 6.1 Agent (REST)
```json
{
  "id": "uuid",
  "owner_user_id": "uuid",
  "name": "My PC",
  "platform": "windows",
  "status": "online|offline|paired|busy|idle",
  "paired_at": "2026-12-24T00:00:00Z",
  "last_seen_at": "2026-12-24T00:00:00Z",
  "last_heartbeat_at": "2026-12-24T00:00:00Z",
  "client_version": "0.1.0",
  "capabilities": ["mcp", "terminal"]
}
```

### 6.2 Ошибка (REST)
```json
{
  "error": "forbidden",
  "message": "You do not have access to this agent",
  "request_id": "req_..."
}
```

### 6.3 Pairing state machine
`created -> pending -> confirmed`  
`created|pending -> expired`  
`pending -> cancelled` (будущее)

Правило: `confirm` идемпотентен для уже подтверждённого кода тем же владельцем; для чужого владельца — `404/forbidden` (без утечки факта существования).

## 7. Тест-план для MVP (минимум)

- **Auth:** register/login/me/logout/refresh; неверный пароль; просроченный/битый токен; rate limit.
- **Pairing:** create требует auth; confirm требует auth; чужой user не может confirm/poll-confirm чужой code; poll pending/confirmed/expired.
- **Agents:** list/get/delete только свои; heartbeat с валидным/невалидным agent token; revoke инвалидирует token.
- **MCP:** unauthorized -> отказ; `tools/list` стабилен; `get_pair_status`/`revoke_agent` уважают ownership.
- **Errors:** одинаковый формат на 400/401/403/404/409/410/429/500; нет `Unhandled error code` в ответе.
- **Smoke e2e:** register/login -> create pair code -> confirm -> poll confirmed -> agent appears in list -> heartbeat -> revoke -> heartbeat fails.

## 8. Рекомендация по приоритету (что делать прямо сейчас)

Для "рабочего MVP" без самообмана: сначала закрыть **P0 auth+ownership+MCP/agents protection**, затем привести контракт ошибок/verification URI, и только потом улучшать WS/persistence. Иначе текущий API выглядит функциональным, но фактически даёт незащищённый удалённый control plane.

## 9. Итог

Текущий `corepair-server` — хороший каркас (чистые модели, единый роутинг, MCP skeleton, Supabase proxy, mobile panel). Но до MVP-рабочего состояния ему не хватает не фич, а **границ доступа и владения ресурсами**. Это главный риск и главный следующий шаг.
