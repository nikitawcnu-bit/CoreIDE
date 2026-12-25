# R4-54 — Tests: rate limits / health+info fields / confirm errors (Wave 4-5)

## Scope (только tests)
- Изменённые/добавленные файлы:
  - `corepair-server/tests/api_wave45_limits.rs` (новый файл, 8 интеграционных тестов)
- `src/**` не трогался.
- Git commit не делался.

## Что покрыто новыми тестами

### 1) Health / info содержат поля wave 4-5
- `health_contains_uptime_auth_mode_and_stats`
  - Проверяет `/health`: `status`, `service`, `version`, `time`, `uptime_seconds` (число), `auth_mode == "local"`, `supabase_configured == false`.
  - Проверяет `stats` объект и числовые поля: `agents_total`, `agents_online`, `sessions`, `pending_device_codes` (на свежем сервере = 0).
- `info_contains_uptime_auth_mode_stats_and_endpoints`
  - Проверяет `/info`: `name`, `version`, `time`, `uptime_seconds`, `auth_mode`, `supabase_configured`.
  - Проверяет `stats` числовые поля: `users`, `sessions`, `pending_device_codes`, `agents_total`, `agents_online`.
  - Проверяет наличие ключевых endpoint/mcp полей (`endpoints.health/info`, `mcp.endpoint`).

Сверка с кодом: `src/routes/health.rs` (`health` отдаёт uptime/auth_mode/supabase_configured/stats{agents_total,agents_online,sessions,pending_device_codes}`; `info` дополнительно отдаёт `stats.users` и метаданные endpoints/mcp).

### 2) Rate limit при превышении порога (пороги подобраны по коду)
Пороги сверены с `src/state.rs` и `src/routes/pairing.rs`:

- `register_rate_limit_returns_429_after_threshold`
  - Порог (state): `REGISTER_LIMIT = 10`, окно `REGISTER_WINDOW_SECS = 3600` (10/час) на ключ `register:{normalized_email}`.
  - Поведение: первые 10 попыток проходят через лимитер (1-я = 200, остальные = 409 duplicate, но каждая считается, т.к. `rate_limit_or_error` вызывается до проверки существования пользователя). 11-я -> `429`, `error="rate_limited"`, единый shape `{error,message}`.
- `login_rate_limit_is_enforced_after_threshold`
  - Порог (state): `LOGIN_LIMIT = 20`, окно `LOGIN_WINDOW_SECS = 600` (20/10 мин) на ключ `login:{normalized_email}`.
  - Поведение по коду: лимит в state срабатывает на 21-й попытке (`Err("rate_limited")`), НО route `auth::login` маппит любую ошибку в `401 invalid_credentials` (`.map_err(|_| ApiError::unauthorized("invalid_credentials", ...))`), поэтому HTTP статус не 429, а 401.
  - Тест фиксирует фактическое enforced-поведение (21-я попытка отклонена, 401 + unified error). Это расхождение с формулировкой "login даёт 429" задокументировано (см. "Нюансы").
- `confirm_rate_limit_returns_429_after_threshold`
  - Порог (route): `routes/pairing.rs` `check_rate_limit` 10 запросов / 60с на ключ `confirm:{user_code}`. (State-лимит мягче: 30/10 мин.)
  - 10 подтверждений одного и того же кода проходят (идемпотентный confirm возвращает 200), 11-е -> `429`, `error="rate_limited"`.
- `poll_rate_limit_returns_429_after_threshold`
  - Порог (route): `routes/pairing.rs` `check_rate_limit` 120 запросов / 60с на ключ `poll:{device_code}`. (State-лимит тоже 120/10 мин.)
  - 120 poll-запросов -> `200 pending`, 121-й -> `429`, `error="rate_limited"`.

### 3) Confirm несуществующего/просроченного кода — понятная ошибка
- `confirm_nonexistent_code_returns_clear_not_found_error`
  - Несуществующий (но валидный по формату) `user_code` -> `404`, `error="device_code_not_found"`, message человекочитаемый ("not found").
- `confirm_expired_code_contract_is_clear_and_distinct`
  - Проверяет, что свежий код не "просрочен" (`expires_in_seconds > 0`), что несуществующий код даёт именно `404 not_found` (а не `410 expired`), и что реальный валидный код подтверждается.
  - Контракт expiry подтверждён по коду (`state.confirm_device_code` -> `Err("device_code_expired")`, route маппит в `410 Gone`, `error="device_code_expired"`, message "Pairing code has expired"), но детерминированно воспроизвести реальный TTL-expiry в интеграционном тесте без контроля времени нельзя (TTL = 10 минут, `DEVICE_CODE_TTL_MINUTES` в `state.rs`; хук fast-forward отсутствует). Ограничение зафиксировано в тесте/отчёте.

## Нюансы / наблюдения (без изменений src)
1. **Login rate-limit HTTP status**: state лимит есть (`LOGIN_LIMIT=20/10min`), но `routes/auth.rs` маскирует любую ошибку login в `401 invalid_credentials`, поэтому 429 не отдаётся. Register/confirm/poll отдают 429 как ожидается.
2. **Expiry integration**: реальный просроченный device code нельзя детерминированно получить в process-level integration test (только tests/** в scope). Контракт ошибки в коде однозначный (410 + `device_code_expired`).
3. Существующие тесты не менялись.

## Результат прогона
Команда (в `corepair-server/`):

```powershell
cargo test --quiet
```

Итог: **все зелёные**.
- `src/main.rs` unit tests: 0 passed
- `tests/api_integration.rs`: 12 passed, 0 failed
- `tests/api_more_integration.rs`: 9 passed, 0 failed
- `tests/api_wave45_limits.rs`: 8 passed, 0 failed
- Итого: **29 passed, 0 failed** (существующие 21 + 8 новых).

## Статус
- [x] Тесты добавлены (только `tests/**`)
- [x] Пороги сверены с `state.rs`/`routes`
- [x] `cargo test` зелёный
- [x] Отчёт создан
