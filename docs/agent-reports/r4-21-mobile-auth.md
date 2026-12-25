# R4-21 — Mobile web: auth (вход/сессия/401)

## Что было
`corepair-server/static/mobile.html` уже содержал UI для аккаунта (email/пароль/вход/регистрация/выход) и сохранение сессии в `localStorage` (`corepair_session`), но защищённые запросы к агентам и подтверждению привязки отправлялись без заголовка `Authorization`. Из-за этого сервер возвращал `401` (см. `docs/agent-reports/r4-18-corepair-docs.md`: owner Bearer token нужен для `/api/v1/agents*` и `/api/v1/pair/confirm`).

## Контракт сервера (проверено по коду)
Источник: `corepair-server/src/routes/auth.rs`, `corepair-server/src/routes/pairing.rs`, `corepair-server/src/routes/util.rs`, `corepair-server/src/models.rs`, `corepair-server/src/error.rs`.

- `POST /api/v1/auth/register` body: `{ "email": string, "password": string, "display_name"?: string }` → `AuthResponse { token, refresh_token?, expires_in?, user: {id,email,display_name}, mode }` (если токен не выдан — регистрация принята, нужен вход после подтверждения email).
- `POST /api/v1/auth/login` body: `{ "email": string, "password": string }` → `AuthResponse`.
- `GET /api/v1/auth/me` требует `Authorization: Bearer <token>` → `UserPublic`.
- `POST /api/v1/auth/logout` требует `Authorization: Bearer <token>` → `{ ok, mode }`.
- `GET /api/v1/auth/config` → `{ mode, supabase_configured, supabase_url? }`.
- Защищённые owner-endpoints (Bearer пользователя): `GET /api/v1/agents`, `GET /api/v1/agents/:id`, `DELETE /api/v1/agents/:id`, `POST /api/v1/pair/confirm`.
- Формат ошибки API: JSON `{ "error": "<code>", "message": "<safe message>" }`, коды 401: `missing_authorization` / `invalid_authorization` / `invalid_token`.

## Сделано (только `corepair-server/static/mobile.html`)
1. **Сессия в браузере:** сохранение/загрузка/очистка сессии только в `localStorage` (`corepair_session`), токен не логируется и никуда не отправляется кроме своего сервера (запросы идут на настроенный base URL).
2. **Auth-заголовок для защищённых разделов:** `Authorization: Bearer <token>` добавлен в запросы:
   - `GET /api/v1/agents` (загрузка списка устройств);
   - `DELETE /api/v1/agents/:id` (отключение устройства);
   - `POST /api/v1/pair/confirm` (ручное подтверждение кода привязки).
   - Дополнительно: токен прикладывается к `POST /mcp` (JSON-RPC), т.к. MCP owner-инструменты требуют owner token по серверному контракту; это не меняет публичные сценарии.
3. **Обработка 401/ошибок авторизации:** добавлены `isAuthError`/`friendlyApiMessage`/`applyAuthFailure`.
   - При `401`/`invalid_token` локальная сессия очищается, показывается понятное русское сообщение и предложение войти заново.
   - Для раздела «Агенты» при отсутствии входа/401 показывается понятное состояние «Войдите в аккаунт» + кнопка «Перейти к входу» (переход на вкладку «Аккаунт»), вместо «сырой» ошибки.
   - Для подтверждения кода привязки без входа показывается русское объяснение и выполняется переход к аккаунту; при 401 — сообщение о недействительной сессии с предложением войти снова.
4. **Вход/регистрация/выход:** сохранены и доведены обработчики. После успешного входа/регистрации (когда сервер выдал token) список агентов обновляется автоматически; после выхода/невалидной сессии UI возвращается в безопасное состояние (без утечки токена, с предложением войти).
5. **Существующие состояния сохранены:** проверка здоровья/версии, pairing flow (создание кода/опрос/копирование), MCP-панель, автообновление агентов, темы/навигация/офлайн-баннер — без удаления рабочих состояний.

## Проверки
- JS синтаксис: извлечён основной `<script>` из `mobile.html` и проверен `node --check` (exit code 0).
- Точечная проверка наличия ключевых обработчиков/ID и auth-вставок (Node-скрипт): все ожидаемые ID на месте, Bearer/localStorage/auth-helpers присутствуют.
- Контракт сверён с серверным кодом (`rg` + чтение auth/pairing/util/models/error).

## Ограничения / примечания
- Изменён только `corepair-server/static/mobile.html` (мой файл). Другие файлы не менялись.
- `git commit` не выполнялся.
- Серверный runtime/интеграционные тесты не запускались (задача на фронт в static HTML); корректность заголовков/ошибок проверена по фактическому контракту сервера.
