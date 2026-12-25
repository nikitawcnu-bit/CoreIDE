# Журнал изменений

Все заметные изменения в этом проекте документируются в этом файле.

Формат основан на [Keep a Changelog](https://keepachangelog.com/ru/1.1.0/),
проект следует [Semantic Versioning](https://semver.org/lang/ru/).

> Статус: черновик. Этот changelog фиксирует подтверждённое текущее состояние репозитория (v0.1.0, незарелизовано), а не обещания. Факты сверены с `docs/PRODUCT_SPEC.md`, отчётами `docs/agent-reports/r4-*.md`, историей git и кодом.

## [Unreleased]

Актуализация после волн 4–7 (факты подтверждены кодом/тестами/документацией репозитория).

### Добавлено
- Desktop: поиск по проекту/workspace в UI (`Ctrl+Shift+F`, команда project search).
- Desktop: запуск сборки и запуска проекта из UI (`cargo build` / `cargo run`) с выводом в панель Output, остановкой и очисткой вывода.
- Desktop: отображение текущей git-ветки в статус-баре (кешированное, неблокирующее обновление).
- Документация/README: SVG-превью скриншота интерфейса `docs/screenshots/coreide-preview.svg` (используется в README/доках).
- CorePair WebSocket `/ws`: минимальный протокол с сообщениями `hello`, `hello_ack`, `ping` и `close`.
- CorePair: in-memory rate limiting для auth/pairing endpoint'ов (регистрация/логин/создание-подтверждение-опрос pairing code) и лимиты роста in-memory состояния (пользователи/сессии/агенты/pending pairing codes).
- Тесты: 29 integration-тестов CorePair server (`corepair-server/tests/`) и 11 unit-тестов темы desktop (`src/theme.rs`).
- Mobile web (`/mobile`): PWA/mobile meta (viewport-fit=cover, theme-color, Apple mobile web app meta, web app manifest).
- Репозиторные документы: `LICENSE`, `CONTRIBUTING.md`, `SECURITY.md`, `docs/PRIVACY.md`.

### Изменено
- Desktop: нижняя панель фактически включает вывод задач/сборки (Output) в дополнение к вкладкам Terminal/Problems; Terminal остаётся заглушкой, но запуск `cargo build`/`cargo run` из UI уже реализован.

### Запланировано
- Полноценная LSP-интеграция, отладчик, встроенный терминал (PTY) и задачи как зрелый рабочий поток (Desktop).
- Постоянное хранилище CorePair (сейчас in-memory), production-hardening (RBAC/policy/rate limits/audit/TLS-профиль).
- Реальный realtime-протокол поверх WebSocket (сейчас минимальный hello/hello_ack/ping/close).
- Глубокая интеграция Desktop ↔ CorePair в основном пользовательском сценарии.
- Автоматические тесты и полировка UX до уровня стабильного продукта.
- Сетевой auth/CorePair-клиент в Desktop (аккаунт в desktop сейчас — локальный stub).

## [0.1.0] - Незарелизовано (черновик)

Снимок состояния репозитория на 2026-12-25 (ветка `main`, раунды 1–4).

### Добавлено

#### Desktop CoreIDE (Rust, eframe/egui) — прототип/MVP
- Нативное desktop-приложение `coreide` (Rust, `eframe/egui`): окно, вкладки, проводник папки (ленивое чтение), открытие/сохранение/«Save as».
- Индикатор несохранённых изменений (dirty), номера строк, перенос строк (word wrap), недавние файлы (recent files).
- Поиск по текущему файлу (`Ctrl+F`), command palette (`Ctrl+P`), базовые настройки.
- Темы (dark/light, seed), подсветка синтаксиса (`syntect`) с лимитами.
- Нижняя панель (Terminal/Problems/Output); на момент снимка 0.1.0 запуск процессов/захват stdout/stderr в UI не был реализован (Terminal — подсказка использовать системный терминал). Актуальное состояние после волн 4–7: есть запуск `cargo build`/`cargo run` из UI с выводом в Output (см. Unreleased).
- Локальный account stub в настройках (без сетевого auth/CorePair-клиента в desktop).
- Визуальное направление Liquid Glass в desktop UI (glass-панели/sheen/тени, использование токенов темы) — по отчётам r4-01/r4-02/r4-11/r4-12.
- Иконка приложения и ресурсы (`assets/`).

#### CorePair server (Rust, axum) — рабочий MVP-каркас
- Отдельный crate `corepair-server` (`axum`, `tokio`).
- Endpoints: `/`, `/mobile`, `/health`, `/version`, `/info` (+ `/api/v1/info`, `/api/info`), `/ws` (минимальный hello/ack/ping stub), `/mcp` (JSON-RPC: `initialize`, `tools/list`, `tools/call`, `ping`, `notifications/initialized`).
- REST для auth/pairing/agents (`/api/v1/auth/*`, pairing device-code/confirm/poll, агенты/heartbeat/revoke-delete в рамках MVP).
- Режимы auth: `local` (in-memory) и `supabase` (proxy к GoTrue); включение Supabase при валидных env.
- Состояние in-memory, без персистентности (перезапуск очищает пользователей/сессии/агентов/коды сопряжения).
- Интеграционные тесты API сервера (`corepair-server/tests/api_integration.rs`) — по отчёту r4-23.

#### Mobile web (`/mobile`) — MVP
- Статическая страница `corepair-server/static/mobile.html`, отдаётся сервером (`/`, `/mobile`).
- Работает с реальным API: проверка состояния сервера/auth-конфига, регистрация/вход/выход/refresh (по режиму), создание pairing code и проверка статуса, просмотр агентов, базовая проверка MCP.

#### Android companion (`android/`) — skeleton/MVP-каркас
- Отдельный Gradle/Kotlin + Jetpack Compose проект.
- Экраны/функции: настройка URL сервера, проверка `/health` + auth config, регистрация/логин (через API CorePair), список агентов, создание pairing code и опрос статуса, базовая диагностика.
- API-клиент (`Retrofit/OkHttp`), локальное хранение сессии (`DataStore`).
- Отдельная сборка debug APK в CI (workflow Android Debug APK).

#### Сайт и документация (`docs/`)
- Статический сайт/лендинг и mockup (`docs/index.html`, `docs/mockup.html`) с Liquid Glass-направлением.
- Продуктовая и техническая документация: `PRODUCT_SPEC.md`, `ARCHITECTURE.md`, `COREPAIR.md`, `BRAND.md`, `DESIGN_SYSTEM.md`, `UI_LAYOUT.md`, `EDITOR_UX.md`, `TEAM_NOTES.md`, `SUPABASE.md` и др.
- README с быстрым стартом, структурой репозитория, описанием CorePair/Android и статусом проекта.

#### CI / релизы
- GitHub Actions: Release (`.github/workflows/release.yml`) — сборка desktop-бинарников для Windows и Linux по тегу `v*` или вручную (`workflow_dispatch`), сборка Android debug APK (best-effort) и публикация GitHub Release по тегу.
- Android Debug APK (`.github/workflows/android.yml`) — отдельная сборка debug APK при изменениях в `android/` или ручном запуске.
- Deploy Pages (`.github/workflows/pages.yml`) — публикация `docs/` в GitHub Pages из ветки `main`.
- PR/CI workflow (`.github/workflows/ci.yml`) для базовых Rust-проверок (`cargo fmt --check`, `cargo check`) по отчёту r4-07.

### Известные ограничения
- Desktop: нет LSP/IDE-интеллектуальности (go-to-definition, refactor, диагностики языка); полноценных встроенного PTY-терминала/отладчика нет (на момент снимка 0.1.0; см. Unreleased про поиск по проекту и запуск build/run из UI).
- CorePair: in-memory состояние; local-auth — режим разработки; нет подтверждённого production-hardening (персистентная БД, RBAC, аудит, TLS-профиль, полная модель угроз). Базовые in-memory rate limits добавлены после волн 4–7 (см. Unreleased).
- WebSocket — минимальный stub (на момент снимка 0.1.0; см. Unreleased для актуального списка сообщений hello/hello_ack/ping/close); MCP покрывает базовый набор инструментов.
- Android и mobile web — companion-поверхности, не эквивалент desktop.
- Качество подтверждается выборочно (ручные smoke/точечные проверки и отчёты), а не полной автоматической тестовой матрицей.

### Известные проблемы (по отчётам r4)
- QA-аудит r4-20 (2026-12-25) зафиксировал P1: проблемы кодировки/mojibake в ряде user-facing docs/README/landing/отчётов; регрессии сборки в снимке аудита (`cargo check` не проходил в root и `corepair-server` по указанным ошибкам); временные `_tmp_*`/`build_err.txt` в рабочем дереве. Часть пунктов могла закрываться в волне 3 (см. коммит `395daf9`), но требуется подтверждение актуальным пересчётом/сборкой.
- В ряде отчётов есть текст с повреждённой кодировкой (исторический артефакт); источник правды по статусу — код, PRODUCT_SPEC и воспроизводимая проверка.
