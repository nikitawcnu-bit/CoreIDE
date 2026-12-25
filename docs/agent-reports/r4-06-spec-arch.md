# Отчёт r4-06 — PRODUCT_SPEC / ARCHITECTURE

**Дата:** 2026-12-25  
**Агент:** r4-06 (subagent)  
**Зона ответственности:** `docs/PRODUCT_SPEC.md`, `docs/ARCHITECTURE.md` (только эти файлы изменялись; git commit не выполнялся)

## Цель

Привести продуктовую спецификацию и архитектурный документ в соответствие с реальным кодом репозитория, убрать устаревшие утверждения, явно зафиксировать ограничения/границы и сделать документы полезными как источник правды.

## Что проверено (факты из кода/сборки)

### Desktop (`src/main.rs`, `src/theme.rs`, `Cargo.toml`)
- Приложение: Rust-бинарник `coreide` на `eframe/egui` (`src/main.rs`, `src/theme.rs`).
- Реально реализовано (по коду): вкладки, открытие/сохранение/Save as, dirty-индикатор, проводник папки (ленивое чтение), поиск по текущему файлу (`Ctrl+F`), command palette (`Ctrl+P`), настройки темы/шрифта/редактора, recent files, подсветка синтаксиса через `syntect` с лимитами (`MAX_HIGHLIGHT_BYTES`, `MAX_HIGHLIGHT_LINES`), нижняя панель (Terminal/Problems/Output), локальный account stub в настройках.
- Ограничения, подтверждённые кодом: вкладка Terminal — placeholder (подсказка использовать системный терминал), нет запуска задач/захвата stdout/stderr; нет поиска по проекту; нет сетевого auth/CorePair/MCP клиента в desktop; account-state локальный.
- `src/ui/` и `crates/` существуют, но пустые.
- Сборка: `cargo check` в корне **проходит** (exit code 0; есть warnings).

### CorePair (`corepair-server/src/*`, `corepair-server/Cargo.toml`)
- Отдельный crate `corepair-server` (`axum`, `tokio`, `tower-http`, `reqwest`, `serde`, `uuid`, `chrono`).
- Фактические маршруты (из `routes/mod.rs`): `/`, `/mobile`, `/health`, `/version`, `/info`, `/api/v1/info`, `/api/info`, `/mcp`, `/api/v1/auth/*`, `/api/v1/pair/*`, `/api/v1/agents*`, `/ws`.
- Auth: local in-memory режим по умолчанию; Supabase режим включается при наличии env `SUPABASE_URL` и `SUPABASE_ANON_KEY` (только имена, значения не проверялись/не записывались). Supabase — proxy к GoTrue (`supabase.rs`).
- Состояние: in-memory (`state.rs`), включая users/sessions/pending device codes/agents/tokens; пароли local-режима хранятся в памяти (MVP-упрощение).
- MCP (`routes/mcp.rs`): JSON-RPC методы `initialize`, `notifications/initialized`, `ping`, `tools/list`, `tools/call`; protocol `2024-11-05`; инструменты: `ping`, `get_server_info`, `server_status`, `list_agents`, `get_agent`, `create_pair_code`, `get_pair_status`, `revoke_agent`.
- WS (`routes/ws.rs`): stub (hello/ack/ping/pong/ограничения размера и числа сообщений/idle timeout), не полноценная event-модель.
- Сборка: `cargo check` в `corepair-server/` **проходит** (exit code 0).

### Android (`android/`)
- Отдельный Gradle/Kotlin + Jetpack Compose проект (Material 3, Navigation Compose, DataStore, Retrofit/OkHttp).
- Структура по README/дереву: `MainActivity`, `data/CorePairApi`, `data/Models`, `data/SessionStore`, `ui/*`.
- Функции: настройка URL сервера, health/auth config, register/login/me/logout, список агентов, создание pairing code и polling статуса, локальное хранение сессии.
- Для dev включён cleartext HTTP; дефолтный URL для эмулятора `http://10.0.2.2:8787`.

## Внесённые изменения

### `docs/PRODUCT_SPEC.md`
- Обновлена дата и формулировка статуса (синхронизировано с кодом).
- Исправлен устаревший статус desktop: убрано утверждение «сейчас не собирается / ошибка в `src/theme.rs`»; зафиксировано, что `cargo check` в корне проходит (2026-12-25, есть warnings).
- Уточнены реальные возможности desktop (что именно есть) и ограничения (Terminal — placeholder, нет запуска задач, нет project-search, нет LSP, account stub локальный).
- Убрано дублирование раздела `6.2 Ecosystem MVP`.
- Уточнены критерии MVP/метрики под фактический функционал (фокус на локальном цикле редактирования; поиск по файлу вместо обещанного поиска по проекту/терминального выполнения).
- Сохранён русский язык и структура документа.

### `docs/ARCHITECTURE.md`
- Обновлена дата и добавлен факт проверки сборки (root + corepair-server).
- Уточнена desktop-архитектура: фактические возможности, ограничения, путь хранения настроек (`config_path()`), роль `theme.rs`/монолита `main.rs`.
- Уточнена CorePair-архитектура: реальные маршруты (включая алиасы info), CORS/env, in-memory модель, auth local/supabase proxy.
- Зафиксированы фактические MCP методы/инструменты и протокол (`2024-11-05`).
- Уточнён WS как stub с ограничениями (не event-модель).
- Добавлены ключевые потоки данных (desktop local flow, pairing, MCP, auth mode selection).
- Добавлен явный список env-переменных только по именам (`COREPAIR_PORT`, `COREPAIR_CORS_ORIGINS`, `SUPABASE_URL`, `SUPABASE_ANON_KEY`) без значений.

## Ограничения / примечания

- Android-сборка не запускалась (требует Android/Gradle окружения); статус Android описан по коду/README.
- Внешние сетевые проверки Supabase не выполнялись; описан только режим конфигурации по именам env.
- Предупреждения `cargo check` (dead_code/unused variable) не исправлялись, так как это вне зоны файлов этого задания.

## Результат

`docs/PRODUCT_SPEC.md` и `docs/ARCHITECTURE.md` приведены к фактическому состоянию кода на 2026-12-25, устаревшие/двусмысленные заявления удалены или помечены как ограничения/план. Отчёт создан.