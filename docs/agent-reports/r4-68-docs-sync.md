# R4-68 — Docs sync (ARCHITECTURE / COREPAIR)

## Scope
- `docs/ARCHITECTURE.md`
- `docs/COREPAIR.md`

Другие файлы не менялись (кроме этого отчёта).

## Что проверено по коду

### Desktop (CoreIDE)
- **Поиск по проекту**: есть команда/действие `search_project`, хоткей `Ctrl+Shift+F`, панель `SidebarTab::Search`, worker `project_search_worker(...)` (`src/main.rs`: поиск по строкам `search project`, `open_project_search`, `start_project_search`, `draw_project_search`).
- **Сборка/запуск задач из UI**: есть команды `build`/`run`/`stop_task`/`clear_output`, запуск `cargo build` и `cargo run` через `run_build()` / `run_project()` / `start_run_task(...)`, вывод в нижнюю панель Output (`src/main.rs`: `Собрать проект` / `Запустить проект`, `cargo build`, `cargo run`).
- **Git-ветка в статус-баре**: `schedule_git_branch_refresh()` / `poll_git_branch()` (через `git rev-parse --abbrev-ref HEAD`), отображение в статус-баре (`src/main.rs`: `git_branch`, статус-бар).

### CorePair server
- **WS `/ws` (фактическое поведение)**: при подключении отправляется server `hello`; входящие JSON: `ping -> pong`, `hello -> hello_ack`, `close -> bye`; неизвестный тип -> ошибка `unknown_message_type`; plain text -> `ack`; binary -> ошибка; есть лимиты (idle timeout 120s, max 256 сообщений на соединение, max 16KB text), при превышении лимита сообщений — JSON ошибка `rate_limited` и close `1008` (`corepair-server/src/routes/ws.rs`).
- **Rate limit / 429**: базовый fixed-window rate limiting есть.
  - Pairing routes: `check_rate_limit(...)` для `create_device_code`, `confirm_device_code`, `poll_device_code`; при превышении возвращается `ApiError::too_many_requests("rate_limited", ...)` / HTTP 429 (`corepair-server/src/routes/pairing.rs`).
  - State: `rate_limit_or_error(...)` используется для чувствительных операций (register/login/confirm/poll/heartbeat и др.) + cleanup лимитов (`corepair-server/src/state.rs`).
  - Error mapping: `"rate_limited" -> 429` (`corepair-server/src/error.rs`), Supabase 429 маппится в `rate_limited` (`corepair-server/src/routes/auth.rs`).
- **Тесты**: `#[tokio::test]` в `corepair-server/tests` = 29 (интеграционные тесты: `api_integration.rs`, `api_more_integration.rs`, `api_wave45_limits.rs`). Дополнительно в `src/theme.rs` есть 11 unit-тестов (`#[test]`), но в доке упомянуты только интеграционные (29), как подтверждённый факт.

## Изменения в документации

### `docs/ARCHITECTURE.md`
- В разделе возможностей desktop добавлены подтверждённые факты: поиск по проекту (`Ctrl+Shift+F`), запуск задач из UI (`cargo build` / `cargo run`, stop/clear output), git-ветка в статус-баре.
- В разделе CorePair server уточнён WS: diagnostic `/ws` с server `hello`, `ping -> pong`, `hello -> hello_ack`, лимитами (без event-bus).
- Уточнён rate limiting: базовый (фиксированные окна, 429 на чувствительных endpoint'ах) + лимиты WS; убрано некорректное утверждение об отсутствии подтверждённого rate limiting.
- В разделе наблюдаемости/проверок добавлен факт о `cargo check` и 29 интеграционных тестах в `corepair-server/tests`.
- В плане эволюции формулировка по rate limits смягчена до "усилить rate limits/anti-abuse".

### `docs/COREPAIR.md`
- В блоке фактов/ограничений WS уточнён до `server hello`, `ping -> pong`, `hello -> hello_ack`.
- Уточнены ограничения по rate limiting: вместо "нет rate limiting" зафиксировано, что есть базовый fixed-window rate limit/429 на части чувствительных операций (pairing/auth/heartbeat) и лимиты WS; полной anti-abuse политики/audit/RBAC нет.
- Исправлено устаревшее ограничение про отсутствие rate limit на `create/confirm/poll` (фактически rate limit есть).
- В разделе WS явно отмечено поведение при превышении лимита сообщений: JSON ошибка `rate_limited` + close `1008`.
- Раздел "что улучшить дальше" обновлён: не "добавить rate limiting", а "усилить ...".

## Ограничения / оговорки
- Не утверждалось, что rate limiting покрывает все endpoint'ы единообразно; зафиксирован только подтверждённый базовый механизм (fixed-window/429/WS limits).
- Не утверждалось, что WS — полноценный realtime/event-bus; он остаётся диагностическим.
- `cargo check`/тесты не запускались в этом проходе (проверка выполнена статически по коду/структуре тестов).

## Команды/наблюдения (факты)
- `rg` по `src/main.rs` подтвердил search/build/run/git-branch/WS-status признаки в desktop.
- `rg` по `corepair-server/src` подтвердил `hello`, `ping/pong`, `hello_ack`, `rate_limited`, 429 mapping.
- Подсчёт `#[tokio::test]` в `corepair-server/tests` = 29.
