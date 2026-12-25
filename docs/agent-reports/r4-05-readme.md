# R4-05 — README.md

## Что сделано

Переписан `README.md` (единственный файл владельца) для более «GitHub-ready» вида:

- Добавлен заголовок/описание проекта: CoreIDE как desktop IDE на Rust + `eframe/egui`, с отдельным слоем CorePair.
- Добавлены бейджи: Release workflow, Android workflow, Pages workflow, GitHub Release (tag), License (Apache-2.0). Ссылки ведут только на `https://github.com/nikitawcnu-bit/CoreIDE/...`.
- Добавлен блок под скриншот: markdown-placeholder с описанием, что должно быть на реальном скриншоте, и ссылкой на `docs/mockup.html` как временную визуальную референцию.
- Добавлен быстрый старт: требования, `git clone`, `cargo run`, `cargo build --release`.
- Добавлена структура репозитория по фактическим папкам/файлам.
- Добавлен раздел CorePair (server + mobile web + Android): возможности MVP, запуск сервера, проверка health/info, ссылки на `corepair-server/README.md` и `android/README.md`.
- Добавлен раздел документации со ссылками на `docs/*` (spec/architecture/corepair/brand/design/layout/editor UX/team notes/index/mockup).
- Добавлен раздел CI/релизы с описанием реальных workflows (`release.yml`, `android.yml`, `pages.yml`) и ссылками на Actions/Releases.
- Добавлен честный статус проекта: что уже есть и чего пока нет/не готово.

## Проверка фактов (по репозиторию)

- `Cargo.toml`: `coreide`, Rust 2021, `eframe/egui 0.31`, `syntect`, license Apache-2.0.
- Структура: `src/` (`main.rs`, `theme.rs`), `assets/icon.svg`, `corepair-server/`, `android/`, `docs/`, `.github/workflows/`.
- Workflows: `release.yml` (desktop Win/Linux + Android APK best-effort + GitHub Release по тегу `v*`), `android.yml` (debug APK), `pages.yml` (публикация `docs/` в GitHub Pages).
- CorePair: подтверждено по `corepair-server/Cargo.toml` и `corepair-server/README.md` (axum, auth local/supabase, pairing, agents, MCP `/mcp`, `/mobile`, `/ws`, in-memory).
- Android: подтверждено по `android/README.md` (Compose Material 3, подключение к CorePair, auth, pairing, список агентов).
- Desktop-возможности уточнены по `src/main.rs`: вкладки, открытие/сохранение, command palette, поиск по текущему файлу, настройки, локальное сохранение; без завышения до «поиска по проекту»/полноценного терминала/LSP.

## Ограничения / намеренно не делалось

- Не делал git commit.
- Не менял другие файлы проекта, кроме `README.md`.
- Не добавлял внешние ссылки (кроме badge-изображений shields.io; кликабельные ссылки ведут на GitHub-репозиторий CoreIDE).
- Не добавлял секреты/ключи.
- Не добавлял реальный скриншот (в репозитории есть только `assets/icon.svg`), поэтому оставлен явный placeholder.

## Результат

- Обновлённый файл: `README.md`
- Отчёт: `docs/agent-reports/r4-05-readme.md`
