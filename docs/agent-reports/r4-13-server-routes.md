# R4-13 — Server Routes Hardening (auth/util/health/mobile/mod)

## Scope (только разрешённые файлы)
- `corepair-server/src/routes/auth.rs`
- `corepair-server/src/routes/util.rs`
- `corepair-server/src/routes/health.rs`
- `corepair-server/src/routes/mobile.rs`
- `corepair-server/src/routes/mod.rs`

Другие файлы не изменялись. `main.rs` (CORS) и `supabase.rs`/`state.rs` не трогались (вне scope).

## Цель
Довести оставшиеся маршруты до уровня hardened-стиля из `r4-09` (pairing/mcp/ws): единый стиль ошибок `ApiError`/`AppJson`, валидация входа, безопасные ответы health/info, аккуратные auth-ошибки 401/403 без утечки деталей, проверка mobile-маршрута. Публичный формат ответов сохранён (`{error,message}` для ошибок; существующие JSON-поля ответов сохранены).

## Изменения

### 1) `routes/util.rs` (общая валидация/ошибки)
- `bearer_token(...)` усилен:
  - отклоняет пустой токен (как и раньше),
  - отклоняет слишком длинный токен (> 4096 символов),
  - отклоняет control/whitespace символы в токене,
  - возвращает аккуратные `401 ApiError` (`missing_authorization` / `invalid_authorization`) без деталей.
- `optional_bearer_token(...)` теперь также игнорирует некорректные/слишком длинные/небезопасные токены (возвращает `None`) вместо пропуска мусора.
- `AppJson<T>` оставлен как единая точка маппинга ошибок парсинга JSON в `ApiError` (без утечки внутренних деталей парсера).

### 2) `routes/auth.rs` (валидация + безопасные ошибки)
- Валидация входа усилена:
  - `email`: trim/lowercase, проверка длины, контроль недопустимых символов, базовая проверка формата.
  - `password`: проверка min/max длины (6..256), запрет control-символов.
  - `display_name`: проверка длины (<= 64) и запрет control-символов; пустое значение -> безопасный fallback из email.
  - `refresh_token`: trim, обязательность, лимит длины (<= 4096), запрет control/whitespace.
- `Authorization` для защищённых путей используется через общий `bearer_token(...)` (`/api/v1/auth/me`), что даёт единый формат 401.
- Logout:
  - Supabase mode: отсутствие/некорректный Bearer -> `401 missing_authorization` (аккуратно).
  - Best-effort revoke в Supabase: 401/403 от upstream трактуются как уже завершённая сессия (без утечки деталей наружу).
  - Local mode: best-effort revoke токена при наличии.
- Ошибки Supabase санитизируются в `map_supabase_err(...)`:
  - **401/403 не раскрывают upstream-детали** (возвращаются generic сообщения/коды).
  - 429/4xx/5xx маппятся в безопасные ответы (`rate_limited` / `invalid_request` / `upstream_auth_error` и т.п.).
  - Upstream code проходит через whitelist-санитайзер (`sanitize_supabase_code`), raw message наружу не отдаётся.
- Логирование оставлено без секретов (email/mode/code/status только как операционный контекст; токены/пароли не логируются).

### 3) `routes/health.rs` (без утечки чувствительного)
- Проверено: `health`/`version`/`info` не раскрывают секреты, токены, ключи, URL-ы с кредами.
- Публичные поля сохранены (включая `version`, `auth_mode`, `supabase_configured`, `stats`, `endpoints`, `mcp`).
- Формат ответов не менялся.

### 4) `routes/mobile.rs` (mobile маршрут)
- Маршрут остаётся статическим (без пользовательского ввода/параметров для обработки).
- Добавлены безопасные заголовки ответа:
  - `Cache-Control: no-store, no-cache, must-revalidate`
  - `X-Content-Type-Options: nosniff`
- Формат тела ответа (HTML) сохранён.

### 5) `routes/mod.rs` (единый роутинг/защита запросов)
- Добавлен глобальный лимит тела запроса: `DefaultBodyLimit::max(64 * 1024)` (64 KiB) для JSON/API запросов.
- Сохранён единый fallback 404 в формате `{ "error": "not_found", "message": "Route not found" }`.
- Роутинг и публичные пути не менялись.

## CORS (ограничение scope)
- Требование "CORS — строгие правила" относится к настройке CORS в `corepair-server/src/main.rs` (слой `build_cors_layer()`), но этот файл вне разрешённого списка для данного субагента.
- В рамках доступных файлов CORS не менялся. Рекомендация для отдельного патча в `main.rs`: по умолчанию не использовать permissive `*` вне локального dev, требовать явный allowlist `COREPAIR_CORS_ORIGINS`, ограничить methods/headers минимально необходимыми.

## Совместимость / формат ответов
- Публичные JSON-форматы ответов сохранены.
- Коды/сообщения некоторых auth-ошибок стали более безопасными/обобщёнными (особенно 401/403 и upstream supabase ошибки), без утечки внутренних деталей.

## Проверка
Выполнено в `corepair-server/`:

```powershell
cmd /c "cargo check 2>&1 && echo CARGO_OK"
```

Результат:
- `Finished 'dev' profile [unoptimized + debuginfo] target(s) ...`
- `CARGO_OK`
- ошибок компиляции нет

## Ограничения / примечания
- Валидация тела опирается на `AppJson` + лимит размера тела на уровне router; более тонкие лимиты по конкретным endpoint'ам можно добавить централизованно при необходимости.
- Никаких секретов/Supabase ключей в код/отчёт не добавлялось.
- `git commit` не выполнялся.
