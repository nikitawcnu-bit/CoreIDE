# R4-28 — Supabase слой (надёжность/безопасность)

## Scope

Изменён только `corepair-server/src/supabase.rs` (единственный владелец по задаче). Другие файлы не трогались.

## Что проверено перед изменениями

- `rg "supabase" corepair-server/src --glob "*.rs"` — использования в `state.rs`, `routes/auth.rs`, `routes/pairing.rs`, `routes/mcp.rs`, `routes/health.rs`, `main.rs`, `models.rs`.
- Сверка публичного API с `state.rs` и `routes/auth.rs`:
  - `SupabaseConfig::from_env() -> Option<Self>` используется в `state.rs` при старте.
  - `SupabaseClient::new(config)` используется в `state.rs`.
  - Методы `sign_up/password_login/get_user/logout/refresh` и типы `SupabaseSession/SupabaseUser/SupabaseAuthError` используются в `routes/auth.rs` (и частично в `routes/pairing.rs`).
- Публичные сигнатуры и публичные поля сохранены.

## Сделано в `supabase.rs`

### 1) Валидация env-конфига при старте (presence/format, без значений в логах)
- `from_env()` читает только имена env: `SUPABASE_URL`, `SUPABASE_ANON_KEY`.
- Если оба отсутствуют/пустые — возвращает `None` (тихий fallback в local/in-memory режим).
- Если задан только один — `warn!` с именами env и fallback в local режим (сервер не падает).
- Валидация URL (format-only): только `http://` или `https://`, без whitespace/control chars, непустой authority, запрет userinfo (`@`) в authority, базовая проверка host/optional numeric port.
- Валидация ключа (format-only): непустой, без whitespace/control chars, ограничение длины.
- При невалидном формате — `warn!` без значений секрета/URL, возврат `None` (безопасный fallback).

### 2) Таймауты HTTP-клиента
- `reqwest::Client` собирается с `timeout` и `connect_timeout`.
- Если сборка с `connect_timeout` не удалась, есть попытка собрать клиент хотя бы с общим `timeout`.
- Последний fallback на `Client::new()` оставлен только как аварийный (логируется), чтобы не ломать запуск в необычной среде; штатный путь использует таймауты.

### 3) Безопасная обработка сетевых/HTTP ошибок
- Сетевые/транспортные ошибки не пробрасывают внутренние детали (`e.to_string()` / URL / body) в `SupabaseAuthError`.
- Возвращаются обобщённые коды ошибок (`supabase_timeout`, `supabase_connect_error`, `supabase_request_failed`) с пустыми description/msg.
- Ошибки парсинга ответа маппятся в `supabase_bad_response` без включения тела ответа.
- Для HTTP error-ответов Supabase парсятся только структурированные поля GoTrue (`error/error_description/msg/message`) через serde; сырой body не сохраняется.
- Логи содержат только безопасные факты (`kind`, `status` для retry), без токенов, без тел ответов, без PII.

### 4) Ретраи (1 попытка) только безопасные
- Ретрай ровно 1 раз и только для идемпотентного запроса `get_user` (GET).
- Условия ретрая: HTTP 5xx или transient transport error (`is_timeout` / `is_connect`).
- `sign_up`, `password_login`, `logout`, `refresh` не ретраятся (неидемпотентные/чувствительные к повтору; refresh может быть one-time/rotating).
- Перед ретраем тело ответа 5xx дренируется best-effort.

### 5) Совместимость / поведение без Supabase
- При не сконфигурированном Supabase `state.rs` продолжает работать в local/in-memory режиме (`supabase` = `None`).
- Публичные сигнатуры методов Supabase не менялись; изменения в `routes/*` не потребовались.

## Ограничения / примечания для других агентов (не реализовывал, т.к. не мои файлы)

- В `routes/auth.rs` и `routes/pairing.rs` есть дублированный `map_supabase_err`; можно унифицировать позже, но это вне scope этого файла.
- `map_supabase_err` в routes использует только `status` и `err.code()` и уже не отдаёт наружу детали upstream — это совместимо с новой sanitization в `supabase.rs`.
- Если захотите логировать причины auth-ошибок в routes, логировать только `status`/sanitized `code`, без `error_description` и без токенов/тел.

## Проверка

Запуск из `corepair-server/`:

- `cargo check` — **успешно** (`Finished dev profile [unoptimized + debuginfo]`).
