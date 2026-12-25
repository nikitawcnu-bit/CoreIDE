# r4-77 — Обновление CHANGELOG после волн 4–7

**Агент:** r4-77  
**Дата:** 2026-12-25  
**Файлы в области задачи:** `docs/CHANGELOG.md` (изменён).  
**Отчёт:** `docs/agent-reports/r4-77-changelog-update.md`.

## Что сделано

Обновлён `docs/CHANGELOG.md` (Keep a Changelog, UTF-8) под фактическое состояние репозитория после волн 4–7. Добавлен блок в `[Unreleased]` с пометкой «Актуализация после волн 4–7 (факты подтверждены кодом/тестами/документацией репозитория)».

### Добавлено в changelog (Unreleased / Добавлено)
- Desktop: поиск по проекту/workspace в UI (`Ctrl+Shift+F`, команда project search) — подтверждено `src/main.rs` (команды `search project` / `project search` / `grep` / `global search`, `Ctrl+Shift+F`) и README.
- Desktop: запуск сборки/запуска проекта из UI (`cargo build` / `cargo run`) с выводом в панель Output, остановкой и очисткой вывода — подтверждено `src/main.rs` (`run_task`, `push_run_output`, `poll_run_task`, `Output`, команды build/run) и README.
- Desktop: отображение текущей git-ветки в статус-баре (кешированное, неблокирующее обновление) — подтверждено `src/main.rs` (`git_branch*`, `schedule_git_branch_refresh`, `poll_git_branch`).
- SVG-превью скриншота интерфейса `docs/screenshots/coreide-preview.svg` (используется в README/доках) — подтверждено наличием файла и ссылкой из `README.md`.
- CorePair WebSocket `/ws`: минимальный протокол `hello`, `hello_ack`, `ping`, `close` — подтверждено `corepair-server/src/routes/ws.rs`.
- CorePair: in-memory rate limiting для auth/pairing endpoint'ов и лимиты роста in-memory состояния — подтверждено `corepair-server/src/state.rs` (`rate_limit_or_error`, лимиты register/login/device code create/confirm/poll, лимиты пользователей/сессий/агентов/pending codes).
- Тесты: 29 integration-тестов CorePair server (`corepair-server/tests/`) и 11 unit-тестов темы desktop (`src/theme.rs`) — подтверждено подсчётом `#[test]`/`#[tokio::test]` в `corepair-server/tests/*.rs` (29) и `src/theme.rs` (11).
- Mobile web (`/mobile`): PWA/mobile meta (`viewport-fit=cover`, `theme-color`, Apple mobile web app meta, web app manifest) — подтверждено `corepair-server/static/mobile.html`.
- Репозиторные документы: `LICENSE`, `CONTRIBUTING.md`, `SECURITY.md`, `docs/PRIVACY.md` — подтверждено наличием файлов.

### Уточнения в changelog
- В `Unreleased` добавлен подраздел «Изменено»: Terminal-вкладка остаётся заглушкой, но запуск `cargo build`/`cargo run` из UI с выводом в Output уже реализован (чтобы не противоречить фактическому состоянию).
- Из «Запланировано» убран пункт про поиск по проекту (уже реализован); формулировка про WebSocket/терминал уточнена.
- В секции `0.1.0` (исторический снимок 2026-12-25) добавлены точечные оговорки «на момент снимка / см. Unreleased», чтобы snapshot не противоречил актуальному состоянию.

## Проверка / ограничения

- Факты проверялись чтением кода/файлов и точечным поиском (`rg`/`Select-String`) по репозиторию; выдуманных функций не добавлял.
- Сборка/тесты не запускались в этом шаге (задача — обновление changelog/документации).
- Git commit не создавался.
- Изменены только `docs/CHANGELOG.md` и этот отчёт.

## Результат

`docs/CHANGELOG.md` отражает подтверждённое состояние после волн 4–7 по перечисленным пунктам (поиск по проекту, build/run из UI, git-ветка в статус-баре, SVG-превью, WS hello/hello_ack/ping/close, rate-limit, 29 integration + 11 unit theme тестов, PWA/mobile meta, LICENSE/CONTRIBUTING/SECURITY/PRIVACY).