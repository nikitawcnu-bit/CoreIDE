# r4-22 — Android: owner Bearer auth для защищённых CorePair API

## Контекст / проблема (P1 из r4-18)

Сервер (`corepair-server`) требует owner Bearer-токен для защищённых endpoint-ов:
- `POST /api/v1/pair/confirm` — owner Bearer (подтверждение pairing).
- `GET /api/v1/agents`, `GET /api/v1/agents/:id`, `DELETE /api/v1/agents/:id` — owner Bearer.
- MCP tools `list_agents/get_agent/revoke_agent` — owner Bearer (серверная сторона).

Android-клиент (`CorePairApi`) вызывал `GET /api/v1/agents` **без** `Authorization` header → 401.

Источник контракта (проверено по коду, не по догадке):
- `corepair-server/src/routes/pairing.rs` (`require_owner_user` -> `bearer_token`).
- `corepair-server/src/routes/util.rs` (формат `Authorization: Bearer <token>`).
- `corepair-server/src/routes/auth.rs` + `corepair-server/src/models.rs` (контракт auth ответов).

## Затронутые файлы (только разрешённые)

- `android/app/src/main/java/com/coreide/corepair/data/CorePairApi.kt`
- `android/app/src/main/java/com/coreide/corepair/data/Models.kt`
- `android/app/src/main/java/com/coreide/corepair/data/SessionStore.kt`

`ui/AppViewModel.kt` и `ui/Screens.kt` **не менялись** (ограничение задачи).

## Что сделано

### 1) `CorePairApi.kt` — Bearer на защищённые запросы

- `listAgents(serverUrl: String, token: String = SessionStore.lastKnownToken()): Result<AgentsResponse>`
  - добавлен owner Bearer-токен (`Authorization: Bearer <token>`);
  - **сигнатура обратно совместима**: существующий вызов `listAgents(serverUrl)` из `AppViewModel` компилируется без изменений (default-параметр).
  - default берёт токен из `SessionStore.lastKnownToken()` (in-memory cache), поэтому runtime фикс работает даже без правки ViewModel.
- Для `me(...)` и `logout(...)` добавлена явная проверка пустого токена через `requireToken(...)` с понятной 401-ошибкой (ранний fail-fast вместо некорректного запроса без токена).
- Публичные сигнатуры, используемые UI, сохранены: `getHealth`, `getConfig`, `register`, `login`, `me`, `logout`, `listAgents(serverUrl)`, `createPairCode`, `pollPairStatus`, `friendlyMessage`.
- Добавлен аддитивный сигнал `CorePairApi.requiresReauth(t: Throwable): Boolean` (для UI/VM при будущей доработке).

### 2) `Models.kt` — контракт/ошибки

- `CorePairApiException` расширен полем `requiresReauth: Boolean = false` (default) — **сигнал переавторизации**; обратно совместимо.
- `ApiErrorKind.UNAUTHORIZED` используется для 401/пустого токена.
- Сообщение 401 нормализовано: `"Нужна авторизация. Войдите в аккаунт снова."` (понятная русская ошибка).
- `AgentDevice` дополнен полем `last_heartbeat_at: String? = null` (есть в серверном контракте).
- `HealthResponse` дополнен полем `time: String = ""` (есть в серверном контракте), чтобы не ломать парсинг при строгом поведении Moshi-reflection на неизвестных полях.

Проверка контракта auth-моделей (по `corepair-server/src/models.rs` + `routes/auth.rs`):
- `AuthResponse { token, refresh_token?, expires_in?, user, mode }` — совпадает.
- `UserPublic { id, email, display_name }` — совпадает (`id` UUID сериализуется строкой JSON).
- Пустой `token` при Supabase signup с email-confirm поддерживается (UI уже обрабатывает `auth.token.isBlank()`).

### 3) `SessionStore.kt` — хранение/доступ к токену

- Токен по-прежнему сохраняется в DataStore (`saveSession`) и очищается (`clearSession`). Секреты не логируются.
- Добавлен process-local кэш `SessionStore.lastKnownToken()` + обновление кэша в `saveSession/clearSession` и при эмиссии `token` Flow.
- Это обеспечивает обратную совместимость для `listAgents(serverUrl)` без изменения ViewModel и без утечки токена в логи.

## Обработка 401 (требование)

- HTTP 401 маппится в `ApiErrorKind.UNAUTHORIZED`, `requiresReauth=true`, сообщение: "Нужна авторизация. Войдите в аккаунт снова.".
- Отсутствие локального токена перед защищённым запросом (`me/logout/listAgents`) даёт ту же понятную ошибку + `requiresReauth=true` (сигнал переавторизоваться).
- `CorePairApi.friendlyMessage(...)` возвращает user-safe сообщение; секреты/токены не включаются.

## Совместимость с UI

Проверено по grep (`ui/AppViewModel.kt`, `ui/Screens.kt`):
- `api.listAgents(s.serverUrl)` — компилируется (default token).
- Остальные вызовы и `CorePairApi.friendlyMessage` — без изменений сигнатур.
- `Screens.kt` API не вызывает.

## Что не требовалось / не делалось

- `POST /api/v1/pair/confirm` Android не вызывает (confirm делает owner на стороне сервера) — клиентский вызов не добавлялся, чтобы не менять UI/VM.
- MCP tools (`list_agents/get_agent/revoke_agent`) — серверная сторона; Android их не вызывает.
- ViewModel не менялся (вне scope). Для полной явной передачи токена можно позже заменить на `api.listAgents(s.serverUrl, s.token)` — сигнатура уже поддерживает.

## Ручная проверка (gradle отсутствует)

- Проверен баланс скобок/скобочных символов и наличие package для всех 3 файлов (Python script): OK.
- Проверены сигнатуры против фактических вызовов в `AppViewModel.kt` / `Screens.kt` (grep): OK.
- Проверен серверный контракт auth/pairing/agents по `corepair-server/src/routes/*` и `models.rs`: OK.
- `git commit` не выполнялся.
- Секреты/ключи в код не добавлялись.

## Остаточные риски / заметки

- `SessionStore.lastKnownToken()` — process-local fallback для совместимости; источник истины по-прежнему DataStore.
- Moshi reflection по умолчанию чувствителен к неизвестным JSON-полям; добавлены недостающие поля (`last_heartbeat_at`, `health.time`), но будущие серверные поля лучше покрывать так же или настроить tolerant adapter при отдельной задаче.
- Автотесты/сборка Android в этой среде не запускались (ограничение задачи: gradle нет).