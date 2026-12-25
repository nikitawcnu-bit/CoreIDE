# r4-48 — Полировка routes (auth / pairing / health)

## Scope
Затронуты только разрешённые файлы:
- `corepair-server/src/routes/auth.rs`
- `corepair-server/src/routes/pairing.rs`
- `corepair-server/src/routes/health.rs`

`git commit` не выполнялся. Другие файлы не изменялись.

## Что сделано

### 1) `auth.rs` — валидация и единые безопасные ошибки
- **Валидация/нормализация (сохранена и уточнена):**
  - `email`: trim + проверка пустоты/длины (<=254), контрольных/пробельных символов, базовой формы `local@domain.tld`; для обработки используется `trim().to_lowercase()`.
  - `password`: проверка пустого/слишком короткого (<6) и слишком длинного (>256), запрет control chars; пароль не триммится (чтобы не менять семантику).
  - `display_name`: trim, пустое значение заменяется на безопасный default из email, лимит 64 символа, запрет control chars.
  - `refresh_token`: trim, обязательность, лимит длины (4096), запрет whitespace/control chars.
- **Единые/нейтральные сообщения (без утечки лишних деталей):**
  - Локальная регистрация при существующем пользователе больше не возвращает текст, подтверждающий существование аккаунта; код остаётся стабильным (`user_already_exists`), сообщение нейтральное: `"Registration could not be completed"`.
  - Supabase-маппинг ошибок в `auth.rs` унифицирован: нейтральные сообщения для конфликтов регистрации, ошибок подтверждения/OTP, слабого пароля и общего invalid request; upstream-детали не прокидываются.
  - Для `invalid_grant` публичный код нормализуется в `invalid_credentials` (стабильный внешний контракт для логина).
  - Сообщение для незавершённой Supabase-регистрации (без session/access_token) заменено на нейтральное (`"Registration requires additional confirmation before sign-in"`) без утечки внутренних настроек.
- **Коды статусов:** сохранены существующие семантики (`400/401/403/404/409/429/502` в маппинге Supabase; локальные ошибки через `ApiError`).

### 2) `pairing.rs` — идемпотентность, понятные ответы, защита от перебора
- **Идемпотентность/повторный confirm:** сохранено поведение state-слоя — повторный confirm подтверждённого кода возвращает тот же агент/токен (покрыто существующими тестами). Роут не ломает этот контракт.
- **Понятные ответы для просроченного/неизвестного кода:**
  - `confirm`: `device_code_not_found` -> `404 "Pairing code was not found"`, `device_code_expired` -> `410 "Pairing code has expired"`.
  - `poll`: `device_code_not_found` -> `404 "Pairing session was not found"`, `device_code_expired` -> `410 "Pairing session has expired"`, форматный `invalid_device_code` -> `400`.
- **Защита от перебора (локальная, в пределах разрешённого файла):**
  - Проверено: в `state.rs` готового rate-limit после волны 4 нет (по grep), поэтому добавлен минимальный in-process лимитер в `pairing.rs` (без изменения контракта/других файлов).
  - Лимиты: `confirm` — 10 попыток / 60с на `user_code` (нормализованный); `poll` — 120 / 60с на `device_code`; `create_device_code` — 60 / 60с (глобально). Ответ при превышении: `429 rate_limited`.
  - Это базовая защита от перебора/спама; полноценный distributed/per-IP лимит лучше делать на уровне state/middleware (вне scope этого задания).
- **Безопасность ошибок Supabase в pairing:** `map_supabase_err` больше не прокидывает upstream message; возвращает безопасные нейтральные сообщения/коды по статусу.

### 3) `health.rs` — безопасная диагностика и консистентность `/info`
- `GET /health` расширен безопасной диагностикой (без PII): `uptime_seconds`, `version`, `auth_mode`, `supabase_configured`, `stats.agents_total`, `stats.agents_online`, `stats.sessions`, `stats.pending_device_codes`.
- Существующие поля сохранены (`status`, `service`, `version`, `time` и др.), поэтому текущие проверки совместимости не ломаются.
- `GET /info` оставлен консистентным с `/health` (те же базовые поля + endpoint map + MCP metadata + stats). PII не добавлялось (только агрегированные счётчики).

## Примечания / ограничения
- Не менял `error.rs`/`state.rs`/`models.rs`/тесты, так как по заданию разрешены только 3 файла routes.
- Из-за перехода `health`/`info` на `serde_json::Value` (чтобы добавить поля без правки `models.rs`) компилятор показывает pre-existing/косвенные dead-code warnings для некоторых response-структур в `models.rs`; компиляция при этом успешная (`cargo check` зелёный).
- Машинные коды ошибок сохранены для совместимости; где требовалось "без утечки", нейтрализованы тексты сообщений.

## Проверки
Выполнено в `corepair-server/`:

1. `cargo check` — **успешно** (exit code 0; есть только предупреждения о dead_code в `models.rs`/`supabase.rs`, ошибок компиляции нет).
2. `cargo test` — **успешно, все тесты зелёные**:
   - unit tests: `0 passed; 0 failed`
   - `tests/api_integration.rs`: `12 passed; 0 failed`
   - `tests/api_more_integration.rs`: `9 passed; 0 failed`

Итого: 21 integration test passed, 0 failed.
