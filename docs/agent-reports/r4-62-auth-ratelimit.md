# r4-62 — auth.rs: нейтральные ошибки и единая нормализация полей

## Scope
- `corepair-server/src/routes/auth.rs` only (no other source files changed).
- No git commit.
- No secrets added.

## Контекст / ограничение из задачи
- Прочитан (read-only) `corepair-server/tests/api_wave45_limits.rs`, чтобы понять ожидания тестов по login/register.
- `login_rate_limit_is_enforced_after_threshold` фиксирует текущее поведение: после превышения лимита login (20/600s на email) 21-я попытка возвращает `401` с `error="invalid_credentials"` (а не `429 rate_limited`), т.к. маршрут login маппит все ошибки аутентификации в нейтральный `invalid_credentials`. Это поведение **не менялось**, чтобы не сломать существующие тесты.
- `register_rate_limit_returns_429_after_threshold` подтверждает, что register при превышении лимита возвращает `429 rate_limited` (через `ApiError::from_code` для не-duplicate кодов) — тоже не тронуто.

## Что проверено (сообщения об ошибках)
- Register (local, duplicate): `409 user_already_exists` + нейтральное сообщение `"Registration could not be completed"` (не раскрывает существование аккаунта). Без изменений.
- Login (local, неверные креды/неизвестный пользователь/лимит на уровне state): `401 invalid_credentials` + `"Invalid email or password"`. Без изменений.
- Supabase-маппинг (`map_supabase_err`): auth-ошибки нормализуются в нейтральные сообщения (`Invalid email or password` / `Registration could not be completed` / generic), коды санитизируются (`sanitize_supabase_code`). Утечек upstream-деталей нет. Без изменений.

Итого: сообщения уже были единообразными/нейтральными; логика ответов не менялась.

## Безопасная улучшалка (сделано)
Устранена мелкая несогласованность нормализации входных полей между `register` и `login`:

- Введены `normalize_email` и `normalize_password` (вместо раздельных `validate_*` с частично разной семантикой).
- Оба обработчика (`register`, `login`) теперь одинаково:
  - `trim + lowercase` для email через `normalize_email`;
  - `trim` для password через `normalize_password` перед валидацией/использованием.
- Валидация пароля теперь выполняется над уже обрезанным значением (раньше проверка пустоты использовала `trim().is_empty()`, а длина считалась по исходной строке — мелкая несогласованность). Поведение для валидных паролей без пробелов по краям (как в тестах) идентично.
- Сообщения/коды ошибок валидации сохранены (`invalid_email`, `weak_password` с прежними текстами).

Затронутые места: только `corepair-server/src/routes/auth.rs`.

## Валидация
- `cargo check` (в `corepair-server/`): PASS.
- `cargo test` (в `corepair-server/`): PASS, все тесты зелёные.
  - `tests/api_integration.rs`: 12 passed
  - `tests/api_more_integration.rs`: 9 passed
  - `tests/api_wave45_limits.rs`: 8 passed (включая `login_rate_limit_is_enforced_after_threshold` и `register_rate_limit_returns_429_after_threshold`)
  - unit tests: 0 (в этом крейте)

## Риск / примечания
- Тримминг пароля теперь реальный (а не только проверка на пустоту после trim). Для существующих валидных паролей без краевых пробелов поведение не меняется; пароли, состоящие/начинающиеся/заканчивающиеся пробелами, теперь нормализуются одинаково в register/login. Это соответствует требованию задачи и не затрагивает текущие тесты.
- Логику rate-limit/маппинга кодов ошибок не менял.
