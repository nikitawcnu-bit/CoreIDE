# Глоссарий терминов CoreIDE / CorePair / agent / pairing

> **Статус:** рабочий глоссарий (R3d, naming)  
> **Дата:** 2026-12-24  
> **Область:** `CoreIDE` desktop, `corepair-server`, mobile web, Android companion  
> **Источник истины:** текущий код и docs репозитория (`README.md`, `docs/PRODUCT_SPEC.md`, `docs/ARCHITECTURE.md`, `docs/COREPAIR.md`, `corepair-server/src/*`)

Документ фиксирует термины, которые уже используются в проекте, и снимает неоднозначность между похожими понятиями (особенно `agent`, `device`, `pairing`, `session`).

---

## 1. Как читать этот глоссарий

- **Каноническое имя** — термин, который предпочтительно использовать в UI/docs/API.
- **Синонимы/встречается как** — варианты, которые уже есть в коде/доках, но их лучше не размножать.
- **Не путать с** — частые источники путаницы.
- Если термин относится к API, в скобках указаны реальные поля/эндпоинты из `corepair-server`.

## 2. Базовые термины продукта

| Термин | Определение | Где используется | Не путать с |
|---|---|---|---|
| **CoreIDE** | Основной local-first desktop-продукт: редактор кода/файловый UX/рабочее пространство разработчика. Нативное приложение на Rust (`eframe/egui`). | `README.md`, `docs/PRODUCT_SPEC.md`, desktop crate `coreide` | CorePair (серверный/связующий контур), web/mobile клиентами |
| **CorePair** | Связующий контур CoreIDE для аккаунтов, pairing, реестра агентов/устройств и MCP-интерфейса. Это не отдельная "IDE в облаке", а сервис/протокольный слой рядом с CoreIDE. | `docs/COREPAIR.md`, `corepair-server/` | CoreIDE (сам редактор), Supabase (внешний auth-провайдер) |
| **CorePair Server** | HTTP-сервер (Rust, `axum`) внутри репозитория (`corepair-server`), реализующий API auth/pairing/agents, MCP JSON-RPC, `/mobile`, `/ws`. В MVP хранит состояние in-memory. | `corepair-server/README.md`, `/health`, `/info` | Будущий production-backend с БД/политиками (пока не реализован) |
| **Mobile Web / Mobile Panel** | Статическая web-страница `/mobile`, отдаваемая CorePair Server для быстрого ручного доступа с телефона/браузера (health/auth/pairing/agents/MCP ping). | `corepair-server/static/mobile.html`, endpoint `/mobile` | Нативное Android-приложение; полноценный удалённый рабочий стол |
| **Android companion** | Нативное Android-приложение (`android/`, Kotlin + Compose), клиент CorePair API для подключения, аккаунта, pairing и просмотра агентов. | `android/`, `docs/ARCHITECTURE.md` | Mobile web; CoreIDE desktop |
| **Workspace** | Локальный рабочий контекст пользователя в desktop IDE (открытая папка/файлы/состояние редактора). В текущем desktop-коде это локальное понятие UI/FS, не сущность CorePair API. | `src/main.rs`, docs по desktop | Session (auth), Agent (paired device) |
| **Local-first** | Принцип: основная работа с кодом и файлами выполняется локально; сеть/сервер используются для связки устройств, аккаунтов и инструментов, но не как обязательная среда выполнения редактора. | `README.md`, `docs/PRODUCT_SPEC.md` | Cloud-first IDE |

## 3. Термины pairing и устройств

| Термин | Каноническое определение | Поля/эндпоинты (текущее MVP) | Примечания |
|---|---|---|---|
| **Pairing (спаривание)** | Процесс привязки клиентского устройства/клиента к CorePair с выдачей кода и последующим подтверждением. В MVP подтверждение упрощённое (через API/UI), без полной модели доверия/владельца. | `POST /api/v1/pair/device-code`, `POST /api/v1/pair/confirm`, `POST /api/v1/pair/poll`, MCP `create_pair_code`, `get_pair_status` | Не называть "логином устройства"; логин пользователя — отдельный auth-поток |
| **Device code flow (MVP)** | Практический поток pairing в текущем коде: клиент создаёт `device_code`+`user_code` → код подтверждается → клиент поллит статус по `device_code` → получает `agent` и `access_token`. | `DeviceCodeResponse`, `PairConfirmResponse`, `PairPollResponse` | Это MVP-реализация; в docs есть целевой более строгий вариант |
| **Device code** | Секретный/машинный идентификатор попытки pairing, по которому клиент опрашивает статус (`poll`). | `device_code` (`dc_...`) | Не показывать как код, который человек вводит вручную; для человека предназначен `user_code` |
| **User code** | Короткий человекочитаемый код подтверждения pairing. Вводится/передаётся при confirm. | `user_code`, `POST /api/v1/pair/confirm` | Не путать с `device_code` и не путать с auth password/token |
| **Pair code / pairing code** | Разговорный обобщённый термин из UI/docs. В точных технических текстах предпочитать `user_code` (для ввода) или `device_code` (для poll). | UI `/mobile`, README | Источник двусмысленности; в API лучше избегать |
| **Verification URI** | URL/адрес страницы подтверждения pairing, возвращаемый сервером в ответе создания device code. | `verification_uri` (сейчас `https://pair.coreide.local/device` в MVP) | В текущем MVP может быть placeholder; не считать гарантированно рабочим прод-URL |
| **Pending device code** | Временная in-memory запись о незавершённом pairing (TTL, platform/device_name, статус подтверждения, связанный agent/token после confirm). | `state.pending_device_codes`, TTL 10 мин | Исчезает при перезапуске сервера (in-memory) |
| **Pairing status** | Состояние попытки pairing, которое видит клиент при poll. | `status` в poll response (`pending` / `confirmed` / `expired` и т.п. по реализации) | Набор статусов — часть протокола; при изменении нужно синхронно обновлять docs/клиенты |

## 4. Термины Agent / Device / Session

| Термин | Каноническое определение | Поля/эндпоинты (текущее MVP) | Важная оговорка |
|---|---|---|---|
| **Agent (CorePair agent)** | Зарегистрированная в CorePair сущность подключённого клиента/устройства после успешного pairing. Хранит имя, платформу, статус, last_seen/heartbeat и capabilities. | `AgentDevice` (`id`, `name`, `platform`, `paired_at`, `last_seen_at`, `status`, ...), `/api/v1/agents*`, MCP `list_agents/get_agent/revoke_agent` | **В этом проекте "agent" в CorePair API = paired device/client record**, а не LLM-агент |
| **Agent ID** | UUID агента/устройства в реестре CorePair. Используется для get/revoke и связки событий. | `agent.id`, `/api/v1/agents/:id` | Не путать с user id и не путать с device_code |
| **Agent token / access token (agent)** | Токен, который получает агент после подтверждения pairing и использует для heartbeat/agent-authenticated действий. Передаётся как Bearer token. | `PairConfirmResponse.access_token`, `PairPollResponse.access_token`, `POST /api/v1/agents/heartbeat` | Не путать с user auth token (`cp_sess_*` / Supabase access token) |
| **Heartbeat** | Периодический сигнал от агента, что он жив/онлайн; обновляет `last_seen_at`/`last_heartbeat_at` и опционально статус/версию/capabilities. | `POST /api/v1/agents/heartbeat` | Отсутствие heartbeat не удаляет агента автоматически (в текущем MVP) |
| **Online / offline** | Вычисляемый/хранимый статус присутствия агента. В MVP онлайн определяется по окну свежести heartbeat (`ONLINE_WINDOW_SECONDS = 90`). | `agent.status`, `agents_online` в `/info` | Это статус доступности, не статус логина пользователя |
| **Device (устройство)** | Физический/логический клиент (телефон, браузер, desktop companion и т.п.), который проходит pairing. В коде часто представлен как `device_name`/`platform` и затем как `AgentDevice`. | `device_name`, `platform` | В UI можно говорить "устройство", но в API-модели сейчас доминирует термин `agent` |
| **Capabilities** | Список возможностей клиента/агента (строки), который может быть передан при создании pairing или heartbeat. | `capabilities?: string[]` | Формат/семантика пока не стандартизованы жёстко; не перегружать произвольными данными |
| **Client version** | Версия клиентского приложения/агента, передаваемая при pairing/heartbeat. | `client_version` | Нужна для диагностики совместимости, не для auth |

## 5. Термины Auth / Session

| Термин | Определение | Где используется | Не путать с |
|---|---|---|---|
| **Auth (аутентификация)** | Проверка личности пользователя и выдача пользовательской сессии/токенов. В CorePair есть два режима: `local` и `supabase`. | `/api/v1/auth/*`, `/api/v1/auth/config` | Pairing (привязка устройства/агента) |
| **Local auth mode** | Режим разработки по умолчанию: пользователи/сессии/пароли хранятся in-memory в процессе CorePair. Не production-модель безопасности. | `AppState.auth_mode() == "local"`, `cp_sess_*` | Supabase mode; постоянное хранилище |
| **Supabase auth mode** | Режим, когда CorePair проксирует auth-запросы в Supabase GoTrue (при наличии `SUPABASE_URL` и `SUPABASE_ANON_KEY`). | `/api/v1/auth/*` proxy, refresh token support | Локальная auth-сессия CorePair |
| **Session (user session)** | Пользовательская сессия аутентификации (токен доступа пользователя). В local режиме хранится в памяти сервера. | local: `sessions` map, Bearer token | Agent token; desktop UI session state |
| **User token / access token (user)** | Токен пользователя для auth endpoints (`/me`, `/logout` и т.д.). | `Authorization: Bearer <token>` | Agent access token |
| **Refresh token** | Токен обновления пользовательской сессии; актуален для Supabase-mode. | `POST /api/v1/auth/refresh` | Access token; agent token |
| **Anon key (Supabase)** | Публичный клиентский ключ Supabase, допустимый для клиентских приложений. Используется CorePair в Supabase-mode. | `SUPABASE_ANON_KEY` | `service_role` (секретный, запрещён в клиентах) |

## 6. Термины MCP / инструментов

| Термин | Определение | Где используется | Не путать с |
|---|---|---|---|
| **MCP** | Протокольный интерфейс для вызова инструментов/интеграций. В CorePair реализован как JSON-RPC endpoint `POST /mcp`. | `corepair-server/src/routes/mcp.rs`, `/info` | Обычный REST API `/api/v1/*` |
| **MCP tool** | Именованная операция, вызываемая через `tools/call` (например, `list_agents`, `create_pair_code`). | `tools/list`, `tools/call` | HTTP route (может быть аналог, но это другой интерфейс) |
| **MCP/agent executor (внешний агент)** | Внешний инструмент/исполнитель (OpenCode, Codex, Claude Code и т.п.), который может подключаться через MCP/bridge и выполнять задачи. | `docs/ARCHITECTURE.md`, `docs/COREPAIR.md` | CorePair agent (`AgentDevice`) |
| **Tool routing / policy** | Целевой контур правил: какой инструмент/агент может быть вызван, кем и с какими ограничениями. | product/architecture docs | Текущая MVP-реализация (ещё минимальная) |

## 7. Рекомендации по именованию (для docs/UI/кода)

1. **CoreIDE** — только desktop IDE продукт. Не использовать для названия сервера.
2. **CorePair** — сервер/контур связки (auth/pairing/agents/MCP). Не использовать как синоним CoreIDE.
3. **Agent (CorePair)** в API-контексте называть так, как в коде: *agent / paired agent / paired device*. В пользовательском тексте лучше уточнять: «агент (подключённое устройство)».
4. **AI-агент / coding agent** (OpenCode, Codex и т.п.) всегда писать с уточнением «AI/coding/MCP agent», чтобы не путать с `AgentDevice`.
5. Для pairing в технических текстах использовать точные имена полей: **`device_code`** и **`user_code`**. Слово «pair code» оставить для разговорного UI-текста, но не для спецификаций.
6. **User session/token** и **agent token** всегда разделять по субъекту (пользователь vs агент/устройство).
7. **Local mode** в CorePair означает in-memory stub/dev-режим, а не «локальная сеть» сама по себе. LAN-доступ — отдельное свойство развёртывания.

## 8. Быстрая шпаргалка (disambiguation)

- `CoreIDE` = редактор/desktop-приложение.
- `CorePair` = backend/связка для устройств, auth и MCP.
- `agent` в `corepair-server` = запись подключённого устройства (`AgentDevice`).
- `AI agent` в docs про MCP = внешний исполнитель инструментов.
- `device_code` = машинный код для poll.
- `user_code` = человекочитаемый код для confirm.
- `user token` = токен пользователя.
- `agent access_token` = токен подключённого устройства/агента.

## 9. Открытые вопросы по терминологии (зафиксировать позже)

- Унифицировать в UI: «устройство» vs «агент» (сейчас API = agent, пользовательский смысл = устройство).
- Зафиксировать канонический статусный словарь для pairing (`pending/confirmed/expired/...`) и agent presence (`online/offline/...`).
- Решить, будет ли `verification_uri` реальной страницей подтверждения или останется техническим полем MVP.
- В будущей модели владения добавить термины: `owner`, `workspace membership`, `device trust`, `revoked reason/audit`.

---

## TEAM_NOTES

- Назначение: единый naming-ориентир для docs/UI/API вокруг CoreIDE/CorePair.
- Важное правило: `agent` в CorePair API сейчас означает подключённое устройство (`AgentDevice`), а не AI-агента.
- Для pairing в спецификациях использовать `device_code` / `user_code`; «pair code» — только разговорный синоним.
- При добавлении новых endpoint/полей сначала обновлять этот глоссарий и `docs/COREPAIR.md`, чтобы не разъехались термины.
