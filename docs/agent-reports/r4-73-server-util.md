# R4-73 — server util/router hardening

## Scope (только разрешённые файлы)
- `corepair-server/src/routes/util.rs`
- `corepair-server/src/routes/mod.rs`

Коммиты не создавались.

## Что сделано

### 1) `routes/util.rs` — bearer token hardening
- Добавлен быстрый лимит длины заголовка авторизации: `MAX_AUTH_HEADER_LEN = MAX_BEARER_TOKEN_LEN + 32` (защита от мусорных/слишком длинных строк до дорогостоящего разбора).
- Сохранён лимит длины токена: `MAX_BEARER_TOKEN_LEN = 4096` (поведение совместимо с существующими тестами, длинный токен отклоняется).
- Валидация токена унифицирована через общий `extract_bearer_token(...)`, используемый и `bearer_token`, и `optional_bearer_token` (чтобы правила не расходились).
- Токен отклоняется как мусор, если:
  - отсутствует/неверная схема `Bearer` (case-insensitive для схемы),
  - пустой токен,
  - токен слишком длинный,
  - токен содержит пробелы/управляющие/не ASCII-graphic символы (`is_ascii_graphic()`).
- Ошибки `bearer_token` остаются единообразными:
  - нет заголовка -> `401 invalid_authorization/missing_authorization` (`Missing Authorization header`),
  - невалидный заголовок/токен/схема -> `401 invalid_authorization` с безопасным сообщением `Authorization header must be a valid Bearer token`.
- `optional_bearer_token` возвращает `None` для невалидных значений (без паник/утечек), используя те же правила валидации.

### 2) `routes/mod.rs` — единообразные 404/405 (+ дефолтные ошибки)
- Сохранён JSON 404 fallback: `{ "error": "not_found", "message": "Route not found" }`.
- Добавлена нормализация дефолтных ответов роутера/слоёв в JSON-форму:
  - `405 Method Not Allowed` -> `{ "error": "method_not_allowed", "message": "Method not allowed" }` (с сохранением заголовка `Allow`, если он есть).
  - `413 Payload Too Large` (от body limit слоя) -> `{ "error": "payload_too_large", "message": "Request body is too large" }`.
- Это делает 404/405 единообразными (JSON) и не ломает существующий тест на oversized body (он допускает 413/400 и JSON-shape).

### 3) Маршруты `/ws` и `/mcp`
- Подтверждено в роутере:
  - `GET /ws` -> `ws::ws_handler` (WebSocket upgrade endpoint)
  - `POST /mcp` -> `mcp::handle_mcp`
- Соответствует документированным endpoint'ам в логах сервера (`ws://.../ws`, `http://.../mcp`).

## Проверки
Запуск из `corepair-server/`:

```powershell
cargo test
```

Результат: **зелёный** (все тесты прошли, 0 failed)
- unit tests: `0 passed`
- `tests/api_integration.rs`: `12 passed`
- `tests/api_more_integration.rs`: `9 passed`
- `tests/api_wave45_limits.rs`: `8 passed`
- `tests/api_ws_mcp_integration.rs`: `11 passed`

Итого: **40 passed, 0 failed**.

## Риски / заметки
- Сообщение для невалидной bearer-авторизации стало более единым (всегда `Authorization header must be a valid Bearer token` для invalid cases), без изменения кодов ошибок; существующие тесты на коды/формат проходят.
- Нормализация 413 добавлена как безопасное улучшение единообразия; существующие тесты это допускают.
- Другие файлы не менялись.
