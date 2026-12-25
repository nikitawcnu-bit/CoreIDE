# R4-34 — Расширение интеграционных тестов (corepair-server/tests)

## Область работы
- Тронут только каталог `corepair-server/tests/**`.
- Добавлен новый файл: `corepair-server/tests/api_more_integration.rs`.
- Существующий `corepair-server/tests/api_integration.rs` **не изменялся** (12 старых тестов сохранены как есть).
- `src/**` не трогал. Git commit не делал.

## Что добавлено (9 новых тестов)

### 1) Повторная регистрация / повторный вход (auth)
- `register_duplicate_email_returns_conflict`
  - Повторная регистрация того же email → `409 Conflict`, `error=user_already_exists`, форма `{error,message}`.
  - Проверена case-insensitive коллизия (`DUPE@Example.COM` тоже конфликт) — соответствует нормализации email в `state.register_user`.
- `login_wrong_password_or_unknown_user_returns_unauthorized`
  - Неверный пароль и неизвестный email → `401`, `error=invalid_credentials` (без утечки деталей).
- `repeated_login_succeeds_and_issues_new_token`
  - Повторный логин с теми же данными успешен (`200`, `mode=local`), выдаётся **новый** session token.
  - Оба токена (из регистрации и из повторного логина) валидны для `GET /api/v1/auth/me` (текущее in-memory поведение: сессии не инвалидируются логином).

### 2) Формат токена / заголовка Authorization
- `bearer_token_format_edge_cases`
  - `bearer` (lowercase scheme) + несуществующий токен → `401 invalid_token` (scheme принят case-insensitively, токен отклонён как неизвестный).
  - `Bearer` без токена (нет пробела/значения) → `401 invalid_authorization`.
  - Токен с внутренним пробелом (`Bearer tok en`) → `401 invalid_authorization` (парсер отклоняет whitespace внутри токена).
  - Слишком длинный токен (5000 символов) → `401 invalid_authorization`.
  - Лишние пробелы перед реальным токеном (`Bearer   <valid>`) допускаются trim-логикой → `200 /auth/me`.

### 3) Device-code flow
- `device_code_flow_double_confirm_and_wrong_code`
  - Подтверждение неизвестного `user_code` → `404`, `error=device_code_not_found`.
  - Первое подтверждение валидного кода → `200`, `paired=true`, возвращаются `agent.id` и `access_token`.
  - **Двойное подтверждение того же `user_code`** → `200`, идемпотентно возвращает тот же `agent.id` и тот же `access_token` (сверено с `state.confirm_device_code`: ветка `pending.confirmed`).
  - Poll после подтверждения → `status=confirmed`, тот же agent/token.
- `device_code_invalid_format_and_unknown_poll_code`
  - Confirm с невалидным форматом `user_code` (недопустимые символы) → `400 invalid_user_code`.
  - Poll с неизвестным, но синтаксически валидным `device_code` → `404 device_code_not_found`.
  - Poll с невалидным форматом `device_code` (пробелы) → `400 invalid_device_code`.

### 4) Heartbeat
- `heartbeat_duplicate_and_after_revoke`
  - Первый heartbeat валидным agent token → `200`, `ok=true`, статус/версия применены.
  - Повторный (дубликат) heartbeat тем же токеном с другими полями → `200`, обновление принято (идемпотентный update), поля обновились (`busy`, `1.0.1`).
  - После revoke агента heartbeat тем же agent token → `401 invalid_agent_token`.

(Базовый кейс "неверный agent token" уже был в старом `api_integration.rs` — не дублировал.)

### 5) Мобильная страница
- `mobile_page_served_with_security_headers`
  - `GET /mobile` и `GET /` → `200`, тело содержит HTML (`<html`/`<!doctype`).
  - Заголовок `Cache-Control` содержит `no-store` и `no-cache`.
  - Заголовок `X-Content-Type-Options: nosniff`.

### 6) WS (опционально, простой кейс)
- `ws_without_upgrade_returns_rejection`
  - Обычный `GET /ws` без WebSocket upgrade-заголовков не возвращает `101/200`; ожидается reject-статус (`400/426/405/404` в зависимости от extractor/слоя). Фактически проверено, что upgrade не принимается.

## Результат прогона

Команда (в `corepair-server/`):
```powershell
cargo test
```

Итог:
- `tests/api_integration.rs` (старые): **12 passed; 0 failed**
- `tests/api_more_integration.rs` (новые): **9 passed; 0 failed**
- unit tests (`src/main.rs`): **0 passed; 0 failed**
- Итого: **21 passed, 0 failed**.

Примечание: при запуске через PowerShell `cargo` пишет предупреждения/`Blocking waiting for file lock` в stderr, из-за чего оболочка может вернуть exit code 1; сами test result summary — все `ok, 0 failed`.

## Что не покрыто и почему
- **Истёкший/TTL device-code** (логика есть: `DEVICE_CODE_TTL_MINUTES=10`, `cleanup_expired_codes` удаляет по `expires_at < now`): нет детерминированного способа проверить через интеграционные HTTP-тесты без инъекции времени/clock и без ожидания 10 минут. Состояние in-memory внутри бинарника, тесты чёрного ящика. Для честного TTL-теста нужен hook в `src` (например, конфигурируемый TTL/clock) — это выходит за рамки "только tests/**".
- **Полный WS handshake/accept** (101 Switching Protocols) не тестировался: потребовал бы WS-клиента и протокольного обмена; добавлен только безопасный reject-кейс без upgrade.
- **Supabase-mode ветки** auth/pairing не покрыты (тесты принудительно запускают локальный режим через env, как и существующие; внешняя сеть/секреты запрещены).
- **Конкурентные гонки** (одновременный confirm/poll) не покрыты — требует отдельного стресс-харнесса.
- Не проверялся реальный формат содержимого mobile HTML beyond "это HTML" (чтобы не привязывать тест к верстке).

## Ограничения / риски
- Тесты поднимают реальный бинарник на ephemeral-порту (как существующие), без внешней сети и секретов.
- Новый файл самодостаточен (дублирует test harness/helpers), чтобы не ломать существующий `api_integration.rs`.
- Поведение "double confirm возвращает тот же agent/token" зафиксировано как текущее контрактное поведение по коду; если продукт решит менять на ошибку — тест нужно будет обновить осознанно.
