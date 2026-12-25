# r4-42 — Repo meta (LICENSE / CONTRIBUTING / issue templates)

## Задача

Довести репозиторий до базового «серьёзного» состояния: корневой LICENSE (Apache-2.0), CONTRIBUTING.md, шаблоны issue.

## Что сделано

1. **`LICENSE` (корень)**
   - Файл уже существовал со стандартным текстом Apache License 2.0.
   - Заполнен placeholder в appendix: `Copyright [yyyy] [name of copyright owner]` → `Copyright 2026 CoreIDE Contributors`.
   - Остальной текст лицензии оставлен стандартным (без изменений).

2. **`CONTRIBUTING.md` (корень, новый файл)**
   - Краткая инструкция на русском: структура репо, требования (Rust stable; JDK 17/Android SDK для Android-части).
   - Команды сборки/запуска: desktop (`cargo run` / `cargo build --release`), `corepair-server` (`cd corepair-server && cargo run`).
   - Проверки перед PR (как в CI): `cargo fmt --all -- --check`, `cargo check --locked --all-targets`, `cargo clippy --locked --all-targets`, `cargo test` — отдельно для корня и для `corepair-server/`.
   - Правила PR: маленькие фокусные изменения, описание что/зачем, без лишних рефакторингов, обновлять docs при изменении поведения.
   - Явный блок про безопасность: не коммитить секреты/токены/ключи/реальные `.env`, не вставлять секреты в логи/скриншоты/issue/PR.

3. **`.github/ISSUE_TEMPLATE/bug_report.md` (новый файл)**
   - Шаблон баг-репорта (русский) с полями: описание, шаги воспроизведения, ожидание, факт, версия/коммит/компонент, окружение (ОС/версия/Rust toolchain/устройство), логи/скриншоты, доп. контекст.

4. **`.github/ISSUE_TEMPLATE/feature_request.md` (новый файл)**
   - Шаблон запроса улучшения (русский) с полями: проблема/зачем, предлагаемое решение, альтернативы, область (компонент/версия/ОС), критерии готовности, доп. контекст.

## Затронутые файлы

- `LICENSE` (изменён: заполнен copyright)
- `CONTRIBUTING.md` (создан)
- `.github/ISSUE_TEMPLATE/bug_report.md` (создан)
- `.github/ISSUE_TEMPLATE/feature_request.md` (создан)
- `docs/agent-reports/r4-42-repo-meta.md` (этот отчёт)

Другие файлы не изменялись. `git commit` не выполнялся.

## Проверка валидности

Проверено программно (PowerShell, UTF-8 strict decode):

| Файл | bytes | lines | BOM | U+FFFD |
|---|---:|---:|:---:|:---:|
| `LICENSE` | 11551 | 202 | no | no |
| `CONTRIBUTING.md` | 3377 | 90 | no | no |
| `.github/ISSUE_TEMPLATE/bug_report.md` | 1243 | 51 | no | no |
| `.github/ISSUE_TEMPLATE/feature_request.md` | 902 | 35 | no | no |

Дополнительно проверено наличие в `LICENSE`: стандартный заголовок Apache License 2.0, URL лицензии, строка `Copyright 2026 CoreIDE Contributors` (строка appendix).

## Ограничения / примечания

- Владелец в copyright указан как `CoreIDE Contributors` (по условию задачи, без выдумывания имён).
- CONTRIBUTING основан на фактических командах из `Cargo.toml` и `.github/workflows/ci.yml` (fmt/check/clippy для root и `corepair-server`).
- Шаблоны issue — простые Markdown-шаблоны с YAML frontmatter, совместимые с GitHub.
