# Security Audit — CoreIDE / CorePair

**Дата:** 2026-12-22  
**Область:** `corepair-server/` (Rust/Axum), `corepair-server/static/mobile.html`, `android/` (Kotlin/Compose), конфигурация/документация.  
**Ограничение:** только аудит (код не менялся).  

## Область и метод

Проверены исходники и конфигурация по темам из запроса: Supabase keys, auth, pairing, CORS, WS, Android.

Ключевые файлы:
- `corepair-server/src/main.rs` (bind, CORS, tracing)
- `corepair-server/src/routes/mod.rs` (маршрутизация/защита эндпоинтов)
- `corepair-server/src/routes/auth.rs`, `corepair-server/src/supabase.rs`, `corepair-server/src/state.rs`
- `corepair-server/src/routes/pairing.rs`, `corepair-server/src/routes/ws.rs`, `corepair-server/src/routes/mcp.rs`
- `corepair-server/static/mobile.html` (хранение токена на клиенте)
- `android/app/src/main/AndroidManifest.xml`
- `android/app/src/main/java/com/coreide/corepair/data/CorePairApi.kt`
- `android/app/src/main/java/com/coreide/corepair/data/SessionStore.kt`
- `android/app/src/main/java/com/coreide/corepair/ui/AppViewModel.kt`
- `corepair-server/.env.example`, `README.md`, docs

Статическая проверка секретов по репозиторию (`service_role`, JWT/приватные ключи, облачные ключи) — хардкоженных секретов не найдено (есть только предупреждения в документации).

---

## Сводка

| Область | Статус | Риск | Коротко |
|---|---|---:|---|
| Supabase keys | В целом корректно | Средний | Используется только `anon` key из env; но URL проекта раскрывается через `/api/v1/auth/config`. |
| Auth | MVP/рискованно для сети | Высокий | Local mode хранит пароли в plaintext в памяти, нет rate limit/expiring sessions; Supabase режим лучше, но есть пробелы. |
| Pairing | Критические пробелы | Критический | Все pairing/agents endpoints без аутентификации; подтверждение кода даёт agent token любому клиенту. |
| CORS | По умолчанию открыт | Высокий | По умолчанию `*`; при невалидном списке origins молча откатывается к `*`. |
| WS | Без защиты | Высокий | `/ws` без auth/origin check/rate limit; сейчас echo, но поверхность уже открыта. |
| Android | Dev-настройки небезопасны для prod | Высокий | cleartext traffic, allowBackup, токены в обычном DataStore, нет pinning/таймаутов. |

---

## 1) Supabase keys

### Наблюдения (факты)

- Конфиг берётся только из env: `SUPABASE_URL`, `SUPABASE_ANON_KEY` (`corepair-server/src/supabase.rs`, `SupabaseConfig::from_env`).
- Ключ не захардкожен. `.env.example` содержит только плейсхолдеры.
- В Supabase-запросах передаётся `apikey: <anon_key>` и `Authorization: Bearer <access_token>` пользователя (`supabase.rs`). Используется `service_role` **не** используется.
- Документация явно предупреждает не использовать `service_role` (`README.md`, `docs/COREPAIR.md`, `docs/ARCHITECTURE.md`, `docs/PRODUCT_SPEC.md`).
- Эндпоинт `GET /api/v1/auth/config` возвращает `mode`, `supabase_configured`, `supabase_url` (`routes/auth.rs`, `models.rs`). Сам anon key не отдаётся.
- Сервер работает как прокси для GoTrue (signup/login/user/logout/refresh) — ключ остаётся на сервере, мобильный web/Android его не получают.

### Риски

- **Раскрытие `supabase_url` (низкий/средний):** упрощает перечисление проекта и таргетирование. Это не секрет, но утечка поверхности.
- **Ошибки конфигурации окружения:** при утечке anon key риск ограничен настройками Supabase (RLS/policies), но всё равно нежелательно. Следует контролировать, что в проде не попадёт `service_role`.
- **Логирование:** включён `TraceLayer` (`main.rs`). По умолчанию тела/заголовки не дампятся, но при будущем расширении трассировки есть риск случайного логирования чувствительных заголовков.

### Рекомендации

- Не возвращать `supabase_url` публично без необходимости (или ограничить по окружению).
- Добавить явный запрет на запуск с `service_role`-подобным ключом (эвристика/проверка префикса/длины не как безопасность, а как guardrail).
- Ввести секрет-скан в CI (gitleaks/trufflehog) и pre-commit.
- Зафиксировать в docs: anon key допустим только при корректных Supabase Auth/RLS настройках; сервисные операции — отдельный backend с server-side secret.

## 2) Auth

### Наблюдения (факты)

- Режимы: `supabase` при наличии env, иначе `local` (`state.rs`).
- **Local mode** (`state.rs`):
  - Пароли сохраняются в памяти в plaintext: `passwords: HashMap<Uuid, String>`.
  - Сессии в памяти (`cp_sess_<uuid>`), без TTL/expiry, без персистентности.
  - `logout` удаляет локальную сессию (`revoke_local_session`) — это плюс.
  - Email нормализуется к lower-case; проверка email минимальная (`contains('@')`).
  - Пароль: только длина 6..=256.
- **Supabase mode** (`routes/auth.rs`, `supabase.rs`):
  - register/login проксируются в GoTrue.
  - `/me` валидирует access token через Supabase `GET /auth/v1/user`.
  - refresh поддерживается только для Supabase.
  - logout best-effort: при 401/403 считается успешным.
- `/api/v1/auth/config` публичный. `/api/v1/auth/logout` в Supabase-режиме требует Bearer token.
- Ошибки Supabase пробрасываются клиенту с кодом/сообщением upstream (`map_supabase_err`).

### Риски

- **Local mode небезопасен вне localhost/dev (высокий):** plaintext пароли, отсутствие rate limiting, отсутствие блокировок, отсутствие срока жизни сессий.
- **Нет защиты от brute-force/credential stuffing (высокий):** login/register не лимитируются.
- **Сессии не истекают (средний):** украденный local token живёт до рестарта/logout.
- **Утечка деталей upstream (низкий):** тексты ошибок Supabase могут раскрывать внутренние состояния.
- **Отсутствие аудит-событий безопасности (средний):** нет логов login fail/success с корреляцией (при этом важно не логировать секреты).

### Рекомендации

- Явно пометить local mode как `dev-only` и блокировать его при bind не на loopback / в production профиле.
- Для local mode: хранить пароль как `argon2id/bcrypt` hash + salt; добавить TTL/ротацию сессий; ограничить число активных сессий.
- Добавить rate limit на `/auth/*`, `/pair/*`, `/mcp`, `/ws` (IP + user/device fingerprint).
- Унифицировать ответы auth (не раскрывать, существует ли пользователь) и ограничить детали upstream.
- Для Supabase режима: проверять JWT локально по JWKS (опционально) для снижения latency/зависимости, но с корректной ротацией ключей.

## 3) Pairing

### Наблюдения (факты)

- Эндпоинты pairing/agents в роутере подключены без middleware аутентификации (`routes/mod.rs`):
  - `POST /api/v1/pair/device-code`
  - `POST /api/v1/pair/confirm`
  - `POST /api/v1/pair/poll`
  - `GET /api/v1/agents`
  - `GET /api/v1/agents/:id`
  - `DELETE /api/v1/agents/:id`
  - `POST /api/v1/agents/heartbeat` (требует agent Bearer token)
- `confirm` возвращает `access_token` агента; `poll` после подтверждения тоже возвращает `access_token` (`models.rs`, `state.rs`).
- Device code model (`state.rs`):
  - `device_code`: `dc_<uuid_simple>` (высокая энтропия).
  - `user_code`: формат `XXXX-XXXX`, берётся из 8 hex символов UUID (`generate_user_code`) — ограниченное пространство (32 бита до коллизий/формата, практически угадываемо при отсутствии лимитов).
  - TTL 10 минут, интервал 5 сек, cleanup просроченных неподтверждённых кодов есть.
  - При подтверждении можно переопределить `device_name/platform`.
- Agent tokens (`cp_agent_<uuid>`) хранятся в памяти, бессрочные, отзыв только через `revoke_agent`.
- Привязки к пользователю/владельцу устройства нет (pairing не требует user auth).

### Риски

- **Критический: отсутствие авторизации на confirm/list/get/revoke.** Любой сетевой клиент может:
  - подтвердить код и получить agent token;
  - перечислить агентов;
  - отозвать чужих агентов (DoS/вредительство).
- **Подбор `user_code` (высокий):** нет rate limit/lockout/attempt counter на confirm.
- **Утечка agent token через незащищённый poll/confirm поток (высокий):** токен выдаётся любому, кто успешно участвует в flow; без user-binding нельзя проверить легитимность подтверждающего.
- **Отсутствие срока действия agent token (средний):** компрометация = долгоживущий доступ.
- **Нет привязки device_code к клиентскому fingerprint/one-time use после poll (средний):** после подтверждения токен можно повторно получить через poll до очистки состояния.

### Рекомендации

- Требовать аутентификацию пользователя для `pair/confirm`, `agents list/get/revoke` (минимум). `device-code` и `poll` оставить device-side, но с защитами.
- Связать pending code и agent с `owner_user_id`.
- Для confirm: rate limit, ограничение попыток, временная блокировка кода после N ошибок.
- Сделать `user_code` более устойчивым к перебору или увеличить TTL+ограничения (лучше: rate limit + attempts + короткий TTL).
- Выдавать agent token только один раз (one-time retrieval) и/или только device-code стороне; не возвращать повторно на poll.
- Добавить срок действия/ротацию agent tokens, refresh/rotation схему, аудит revoke/heartbeat.
- Для heartbeat принимать только известный token (есть) + ограничить частоту и размер payload.

## 4) CORS

### Наблюдения (факты)

- CORS настраивается в `main.rs` (`build_cors_layer`).
- По умолчанию (если `COREPAIR_CORS_ORIGINS` не задан) — permissive: `allow_origin(Any)`.
- Если переменная задана, список парсится по запятой; невалидные origins отбрасываются. Если после фильтра список пустой — снова fallback в `Any`.
- Разрешены методы `GET,POST,DELETE,OPTIONS,PUT,PATCH`; заголовки `Authorization, Content-Type, Accept`.
- `allow_credentials` не включается.

### Риски

- **Открытый CORS по умолчанию (высокий для не-local окружений):** упрощает вызовы API из произвольных web-origin.
- **Тихий fallback к `*` при ошибке конфигурации (средний/высокий):** админ может думать, что CORS ограничен, но фактически открыт.
- **CORS не заменяет auth:** при текущем отсутствии auth на pairing/MCP/WS это усугубляет экспозицию.

### Рекомендации

- В production по умолчанию **deny-by-default** или явный whitelist.
- При невалидной конфигурации — fail-fast на старте, а не silent fallback в `*`.
- Разделить профили dev/prod (local dev может быть permissive).
- Добавить ограничения для `allow_headers/methods` по минимуму и явный `max_age`.

## 5) WebSocket (`/ws`)

### Наблюдения (факты)

- `GET /ws` апгрейдится без аутентификации (`routes/ws.rs`, `routes/mod.rs`).
- Обработчик отправляет `hello`, затем echo/ack для JSON/text, отвечает на `ping`, отклоняет binary.
- Нет проверки Origin, нет токена, нет rate limiting, нет лимитов на размер/частоту сообщений на уровне приложения.
- Состояние приложения (`AppState`) в WS не используется (пока stub).

### Риски

- **Неаутентифицированный канал (высокий):** любой клиент может подключиться.
- **Риск DoS/ресурсного exhaustion (средний):** массовые подключения/сообщения без лимитов.
- **Будущая эскалация риска:** когда WS начнёт проксировать команды/агентов, отсутствие auth станет критическим.

### Рекомендации

- Требовать auth (Bearer/JWT/одноразовый ticket) на handshake.
- Проверять Origin для browser-клиентов.
- Ввести лимиты: max connections/IP, message size, messages/sec, idle timeout, backpressure.
- Версионировать протокол и отклонять неизвестные/неавторизованные типы сообщений.

## 6) Android

### Наблюдения (факты)

- `AndroidManifest.xml`:
  - `android:usesCleartextTraffic="true"`
  - `android:allowBackup="true"`
  - INTERNET permission только.
- `CorePairApi.kt`:
  - OkHttp без явных таймаутов/interceptors.
  - Базовый URL берётся из пользовательского ввода (`serverUrl`), нормализуется `trimEnd('/')`.
  - Токен передаётся как `Authorization: Bearer ...`.
  - Ошибки парсятся и показываются в UI.
- `SessionStore.kt`:
  - Хранит `server_url`, `token`, `refresh_token`, `email`, `display_name`, `user_id`, `mode` в DataStore Preferences (без шифрования).
  - Дефолтный URL: `http://10.0.2.2:8787`.
- `AppViewModel.kt`:
  - Сохраняет сессию локально; logout чистит локальные поля и пытается вызвать API logout.
  - Нет refresh-flow для истёкшего токена.
- `build.gradle.kts`: release `isMinifyEnabled = false`, нет network security config, нет зависимостей для encrypted storage.

### Риски

- **Cleartext traffic включён глобально (высокий):** токены/коды могут уйти по HTTP при ошибочной конфигурации URL или MITM в LAN.
- **Токены в незашифрованном DataStore (средний/высокий):** компрометация устройства/backup/локального доступа повышает риск.
- **`allowBackup=true` (средний):** потенциальное попадание сессионных данных в backup (зависит от конфигурации устройства/политик).
- **Пользовательский server URL без ограничений (средний):** можно направить приложение на вредоносный сервер (фишинг/сбор токенов/неожиданное поведение).
- **Нет pinning / trust hardening (средний):** для прод-сценария уязвимо к MITM при компрометации CA на устройстве.
- **Нет timeout/ограничений сети (низкий/средний):** подвисшие запросы, ухудшение UX/ресурсов.

### Рекомендации

- Для production отключить cleartext (`usesCleartextTraffic=false`) и добавить `network_security_config.xml` (разрешить HTTP только для debug/localhost при необходимости).
- Перенести токены/refresh token в Encrypted DataStore/Keystore-backed storage; рассмотреть `android:allowBackup="false"` или правила backup исключающие сессию.
- Ограничить допустимые URL (HTTPS only в prod, whitelist доменов/профили окружений).
- Добавить OkHttp timeouts, retry policy с осторожностью, обработку 401 + refresh flow.
- Включить minify/obfuscation для release и baseline security checks (lint, dependency check).

## 7) Сквозные наблюдения (сервер/архитектура)

- Сервер слушает `0.0.0.0` (`main.rs`) — по умолчанию доступен по сети, не только localhost.
- Нет TLS (ожидаемо для локального MVP, но критично за пределами доверенной сети).
- Нет rate limiting / anti-abuse / audit trail.
- `/info` и `/mcp` доступны без auth и раскрывают метаданные/статистику/инструменты.
- Внутренние ошибки (`from_code` fallback -> `internal_error`) могут маскировать, но также иногда скрывать причины; лучше структурированное логирование на сервере без утечки секретов.
- Local mode подходит только для офлайн/локальной разработки; текущая комбинация (0.0.0.0 + открытый CORS + отсутствие auth на pairing) опасна в LAN.

## Приоритизированный план исправлений (рекомендуемый)

### P0 (сразу)
1. Закрыть auth на `pair/confirm`, `agents list/get/revoke` (и/или ввести owner-bound модель).
2. Добавить rate limit + attempt limit для pairing confirm/poll и auth login/register.
3. Убрать silent fallback CORS к `*`; в prod требовать явный whitelist.
4. Ограничить bind/profile: dev=`127.0.0.1`, prod=за reverse proxy с TLS и auth.

### P1
5. One-time выдача agent token + TTL/rotation + аудит.
6. Auth для `/ws` и `/mcp` (или убрать из публичной поверхности).
7. Android: запрет cleartext в release, encrypted storage для токенов, backup rules.

### P2
8. Улучшить local auth (hashing, session TTL), унифицировать ошибки.
9. Добавить security CI (SAST, dependency audit, secret scan) и threat model в docs.

## Проверка ограничений задания

- Git не использовался.
- Кодовые файлы не редактировались.
- Отчёт создан в `docs/agent-reports/security.md`.
- Запись в `docs/TEAM_NOTES.md` добавлена (см. запись координатора/сабагента в журнале команды).
