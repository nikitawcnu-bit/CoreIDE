# R3D — Логирование для диагностики без утечек секретов

**Дата:** 2026-12-24  
**Статус:** отчёт (без изменений кода)  
**Контекст:** CoreIDE (desktop, Rust/eframe), CorePair server (`corepair-server`, Axum/tracing), mobile web (`/mobile`), Android companion (Kotlin/OkHttp/DataStore).

Цель: дать практический стандарт, **что логировать** для диагностики инцидентов и регрессий, и **что нельзя логировать**, чтобы не утекли токены, ключи, пароли и персональные данные.

---

## 1) Принципы

1. **Логировать события, а не секреты.** Факт аутентификации/ошибки важен; значение пароля/токена — нет.
2. **Структурированные логи.** Предпочитать key-value/JSON (`tracing` fields) вместо склейки строк — проще маскировать и фильтровать.
3. **Минимально достаточный контекст.** Достаточно, чтобы восстановить цепочку: кто (идентификатор), что (операция), где (компонент/endpoint), когда, результат, latency, correlation ID.
4. **Безопасность по умолчанию.** Если поле может содержать секрет — не логировать его вовсе или логировать только безопасное представление (длина, префикс типа, хэш/отпечаток, маска).
5. **Разделение уровней.** `ERROR` — сбой, требующий внимания; `WARN` — аномалия/невалидный ввод/деградация; `INFO` — жизненный цикл и бизнес-события; `DEBUG/TRACE` — детали только для dev/diagnostic режима.
6. **Единая корреляция.** Один `request_id`/`correlation_id` проходит через HTTP/MCP/WS/клиентский UI-лог.

---

## 2) Что логировать (по слоям)

### 2.1 CorePair server (HTTP / auth / pairing / MCP / WS)

| Категория | Логировать (безопасно) | Уровень | Примечание |
|---|---|---|---|
| Старт/остановка | версия сервиса, build/profile, `auth_mode` (local/supabase), порт/bind, включён ли CORS allowlist и **количество** origins (не перечислять приватные внутренние URL без нужды), флаги конфигурации (`supabase_configured=true/false`) | INFO | Уже частично есть в `main.rs`. Не логировать значения `SUPABASE_ANON_KEY`, любых секретов env. |
| Входящий HTTP запрос | `request_id`, method, route template (`/api/v1/pair/confirm`, а не сырой URL с query секретами), status code, latency_ms, размер ответа/запроса (bytes), remote IP/forwarded-for **только по политике** | INFO/WARN | Использовать нормализованный путь/route; query string не логировать целиком, если там могут быть коды/токены. |
| Ошибки API | `request_id`, код ошибки (`invalid_user_code`, `unauthorized`), HTTP status, класс причины (validation/auth/upstream/storage), upstream status code (Supabase) | WARN/ERROR | Текст upstream логировать после санитизации; не прокидывать сырой body с токенами/PII. |
| Auth | событие (`register/login/logout/refresh/me`), результат, `user_id` (внутренний UUID) при успехе, причина отказа (`invalid_credentials`, `expired_session`, `invalid_token`), `auth_mode` | INFO/WARN | **Никогда** не логировать пароль, refresh/access token, Authorization header, cookie, тело запроса auth целиком. |
| Pairing | создание/confirm/poll/revoke: `device_id`/agent id, `pairing_status` (`pending/confirmed/expired`), platform (`android/ios/web/desktop`), `device_name` только в нормализованном/усечённом виде и при необходимости (лучше хэш/ID), TTL/expiry timestamp, interval | INFO | Не логировать `user_code`, `device_code`, `access_token` агента. Для корреляции — логировать `pairing_id`/внутренний ID записи. |
| Agents | list/get/heartbeat/revoke: `agent_id`, `user_id` (если есть привязка), статус online/offline, `client_version`, `capabilities_count`/безопасный перечень имён capability, время последнего heartbeat, причина revoke | INFO | Не логировать agent token. `client_version`/capabilities валидировать и ограничивать длину (защита от лог-спама). |
| MCP | `request_id`, JSON-RPC method (`tools/list`, `tools/call`), tool name, `jsonrpc_id` (если не чувствительный), длительность, результат (ok/error code), размер args/result | INFO/WARN | Не логировать сырой `arguments`/`result`, если они могут содержать файлы, токены, промпты с секретами. Логировать только whitelist безопасных полей (например, `tool`, `count`, `agent_id`). |
| WebSocket | connect/disconnect, `request_id`/conn_id, причина закрытия, код close, число сообщений/bytes, rate-limit события, ошибки парсинга | INFO/WARN | Не логировать payload сообщений целиком; максимум — тип сообщения (`ping/hello/ack`) и размер. |
| Фоновые задачи/cleanup | число удалённых просроченных device codes/sessions, длительность cleanup, ошибки | DEBUG/INFO | Полезно для диагностики утечек памяти/in-memory роста. |

### 2.2 Desktop (CoreIDE)

Текущее состояние: есть пользовательский `action_log` в UI (`Vec<String>`, последние строки). Это **не** системный диагностический лог.

Что стоит логировать (в файл/системный лог, отдельным механизмом; без изменения поведения в этом отчёте):

- Старт приложения: версия, ОС, режим сборки, путь к settings-файлу (не содержимое), результат загрузки настроек.
- Файловые операции: действие (open/save/save-as/open-folder/new/close tab), результат, тип ошибки (permission/not found/invalid path), **без содержимого файла**.
- Путь файла — с осторожностью: в локальном диагностическом логе допустим, но лучше дать опцию редактирования/хэширования путей при шаринге; в телеметрию/удалённый лог — не отправлять.
- Автосохранение/восстановление: факт, количество вкладок, размер/лимиты, ошибка сериализации.
- Интеграции (будущий CorePair/MCP): endpoint host (без query/credentials), статус подключения, код ошибки, latency, `agent_id`.
- Производительность UI (агрегировано): время открытия большого файла, время rehighlight, число строк/байт (без текста).

Не логировать: содержимое редактора, выделенный текст, clipboard, содержимое диалогов ввода секретов, токены аккаунта.

### 2.3 Mobile web (`/mobile`)

- В консоль браузера (dev) — только короткие технические статусы без секретов.
- Для диагностики пользователем: показывать `request_id`/код ошибки/HTTP статус, но не токены.
- Не писать в `localStorage`/логи значения `Authorization`, access/refresh token в открытом виде сверх необходимого; предпочтительно не логировать само наличие полного токена.

### 2.4 Android companion

- Использовать `Log`/структурированный логгер с redaction; в release отключать `DEBUG/VERBOSE`.
- Логировать: этап (config load, health check, register/login, pair create/poll/confirm, agents refresh, heartbeat), HTTP method + route, статус, latency, код ошибки, `request_id` от сервера.
- Не логировать: access/refresh/agent tokens, пароли, email в plaintext (допустим маскированный `a***@d***` только при явной диагностической необходимости), содержимое заголовка `Authorization`.
- Ошибки OkHttp/Retrofit: логировать класс исключения и код ответа, но не тело запроса/ответа с credentials.

---

## 3) Что НИКОГДА не логировать

### Секреты и учётные данные
- `SUPABASE_ANON_KEY`, `service_role` (если когда-либо появится), любые API keys.
- Пароли (`password`), OTP/2FA коды, recovery codes.
- Access/refresh tokens (Supabase), локальные session tokens (`cp_sess_*`), agent tokens (`cp_agent_*`), JWT целиком.
- `Authorization` header, cookies, `Set-Cookie`.
- `device_code`, `user_code` (можно логировать только факт/статус; для расследования — случайный внутренний `pairing_request_id`).
- Приватные ключи, сертификаты, SSH keys, содержимое `.env`.

### Чувствительные данные
- Полное содержимое исходных файлов/буферов редактора.
- Произвольные MCP `arguments`/`result` без фильтрации (могут содержать код, секреты, пути, токены).
- Полные email/имена/телефоны в production-логах без маскировки и политики хранения.
- Полные IP-адреса и точная геолокация — только если есть правовое основание и срок хранения.

### Опасные технические дампы
- Полные env dumps (`std::env::vars()`), конфиг с секретами.
- SQL/HTTP запросы с подставленными секретами.
- Stack trace с локальными переменными, если рантайм/форматтер их включает (проверить конфигурацию).

---

## 4) Правила маскировки и безопасного представления

| Данные | Как безопасно записать |
|---|---|
| Токен/ключ | не писать; либо `present=true`, `len=...`, `fingerprint=sha256[:8]` от значения **только в dev** и только если нельзя восстановить (лучше не надо) |
| `Authorization: Bearer xxx` | `Authorization: Bearer [REDACTED]` |
| Email | `a***@example.com` или домен + хэш |
| `device_code` / `user_code` | `[REDACTED]` / внутренний `pairing_id` |
| URL | scheme+host+route; query/fragment удалить или whitelist-параметры |
| Путь к файлу | basename или хэш пути; полный путь — только локальный opt-in debug |
| Тело запроса/ответа | не логировать по умолчанию; для allowlist-эндпоинтов логировать только безопасные поля |
| IP | усечение/хэш или хранение по политике |

Рекомендуемый allowlist-подход для логирования payload: **по умолчанию ничего**, явно разрешать конкретные поля.

---

## 5) Корреляция и контекст

Обязательные поля для server-side событий (где применимо):

- `ts` (ISO 8601 UTC)
- `level`
- `service` (`corepair-server`)
- `version`
- `request_id` / `conn_id`
- `route`, `method`, `status`, `latency_ms`
- `user_id` (UUID, если аутентифицирован)
- `agent_id` (если применимо)
- `error_code` / `error_kind`

`request_id`:
- принимать от клиента в заголовке (например, `X-Request-Id`) с валидацией формата/длины;
- генерировать на сервере, если нет;
- возвращать в ответе;
- включать в ошибки API и в UI (для поддержки).

---

## 6) Уровни и режимы

- **Prod default:** `INFO` для `corepair_server`, `INFO` для `tower_http` (или `WARN` для шумных путей), без тел логов.
- **Диагностика инцидента:** временно `corepair_server=debug,tower_http=info` через `RUST_LOG`, но с гарантией redaction.
- **Local dev:** допустим `DEBUG`, но не записывать секреты даже в dev.
- **Никогда:** `TRACE` с телами auth/MCP payload в постоянной конфигурации.

Для шумных health-check эндпоинтов — отдельный пониженный уровень/сэмплирование.

---

## 7) Хранение, доступ, инциденты

- Ротация логов (размер/время), ограничение retention.
- Доступ к логам по роли; логи считать потенциально чувствительными.
- При шаринге логов в issue/чат: удалять токены, email, пути, device codes, IP.
- Если секрет попал в лог: считать утечкой — ротация ключа/токена, инвалидация сессий, расследование источника.

---

## 8) Практический чеклист для CoreIDE/CorePair

- [ ] Единый `request_id` для HTTP/MCP/WS.
- [ ] Redaction middleware/formatter для `Authorization`, `password`, `token`, `secret`, `api_key`.
- [ ] Не логировать query/body для auth и pairing endpoints.
- [ ] Для pairing логировать `pairing_id`/status/agent_id, но не `user_code`/`device_code`/`access_token`.
- [ ] Для Supabase ошибок логировать status + sanitised error code, без raw ответа с чувствительными данными.
- [ ] Для MCP логировать tool name + метаданные, не сырой payload.
- [ ] Для desktop — разделить пользовательский activity log и диагностический log; не писать содержимое файлов.
- [ ] Для Android — без токенов в Logcat, отключить verbose в release.
- [ ] Документировать `RUST_LOG` и safe diagnostic bundle процедуру.

---

## 9) Связь с текущим состоянием репозитория

- `corepair-server/src/main.rs`: используется `tracing` + `EnvFilter` (`RUST_LOG`), `TraceLayer::new_for_http()`; логируются стартовые параметры (порт, endpoints, auth mode). Это хорошая база, но нужен явный redaction policy и `request_id`.
- `corepair-server`: есть чувствительные сущности (`passwords` в local mode, `access_token`/`refresh_token`, agent tokens, `device_code`/`user_code`) — их значения нельзя допускать в логи.
- `src/main.rs` (desktop): `action_log` — UI-история действий, не замена диагностическому логированию; важно не превращать его в место для секретов/содержимого файлов.
- Android: хранит токены в DataStore и использует Bearer header — в диагностике допустимы только метаданные запросов.

Этот отчёт задаёт критерии для будущих кодовых задач по observability/безопасности; реализация требует отдельного owner-прохода по кодовым файлам.
