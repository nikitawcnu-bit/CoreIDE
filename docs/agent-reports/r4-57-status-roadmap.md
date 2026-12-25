# R4-57 — Статус проекта и roadmap (по факту)

**Дата:** 2026-12-25  
**Агент:** r4-57-status-roadmap (subagent)  
**Зона ответственности:** только `docs/PROJECT_STATUS.md`, `docs/ROADMAP.md`, этот отчёт.

## Что сделано

1. Собрал факты по репозиторию (код, конфиги, CI, тесты, docs):
   - Desktop: `src/main.rs`, `src/theme.rs`, `Cargo.toml`, `README.md`.
   - CorePair server: `corepair-server/src/*`, `corepair-server/tests/*`, `corepair-server/Cargo.toml`, `corepair-server/README.md`, `.env.example`.
   - Mobile web: `corepair-server/static/mobile.html`, `corepair-server/src/routes/mobile.rs`.
   - Android: `android/` (Gradle config, Kotlin sources, `android/README.md`), проверено отсутствие `android/gradlew`/`gradlew.bat`.
   - Сайт: `docs/index.html`, `docs/mockup.html`, `docs/screenshots/`.
   - CI: `.github/workflows/ci.yml`, `android.yml`, `release.yml`, `pages.yml`.

2. Сверился с отчётами раунда 4 (включая `r4-07-ci`, `r4-09-server-core`, `r4-31-build-run`, `r4-39-qa-round2` и соседние по списку `docs/agent-reports/`). Примечание: часть r4-отчётов отображалась с повреждённой кириллицей в терминальном выводе PowerShell; факты для статуса подтверждал по исходным файлам/CI и по читаемым фрагментам QA-отчёта.

3. Создал документы:
   - `docs/PROJECT_STATUS.md` — таблица компонентов (Desktop IDE, CorePair server, mobile web, Android, сайт, CI) со статусами (`работает MVP` / `MVP (debug-сборка)` / `работает`), фактами и ссылками на доказательства (файлы, тесты, CI workflow). Отдельно зафиксированы ограничения.
   - `docs/ROADMAP.md` — ближайшие шаги (LSP, PTY-терминал, более глубокая git-интеграция, persistence CorePair, реальные device push) + блок «Не обещаем сейчас».

## Факты, на которых основан статус (кратко)

- Desktop: есть реальный локальный MVP на `eframe/egui` (редактор/файлы/поиск/палитра/подсветка/build-run панель), но нет LSP/PTY/глубокого git.
- CorePair server: есть рабочий MVP-каркас API/auth/pairing/agents/MCP + WS stub; хранение in-memory; есть integration tests (`corepair-server/tests/api_integration.rs`, `api_more_integration.rs`).
- Mobile web: статическая панель `corepair-server/static/mobile.html`, отдаётся маршрутом `/mobile`.
- Android: Compose-клиент есть, debug APK собирается workflow; wrapper-скриптов `gradlew` в репозитории нет.
- Сайт: `docs/index.html` + `docs/mockup.html`, деплой через Pages workflow.
- CI: есть `ci.yml` (fmt/check/clippy/repo-sanity), `android.yml`, `pages.yml`, `release.yml`.

## Ограничения / честные оговорки

- Локальные команды сборки/тестов в этой сессии не запускались (не требовалось для редактирования docs; опирался на существующий QA-отчёт `r4-39-qa-round2.md` и факты кода/CI).
- В рабочем дереве уже были сторонние изменения/неотслеживаемые файлы (видно по `git status` до моей работы); их не трогал и не откатывал.
- Секреты не добавлялись; git commit не выполнялся.

## Изменённые/созданные файлы

- `docs/PROJECT_STATUS.md` (новый)
- `docs/ROADMAP.md` (новый)
- `docs/agent-reports/r4-57-status-roadmap.md` (этот отчёт)
