# R4-27 CI Gates

**Дата:** 2026-12-25
**Агент:** r4-27 (subagent, CI/gates)
**Область:** .github/workflows/ci.yml (+ отчёт). Другие workflow/исходники не менялись.
**Git commit:** не делался.

## Контекст

Задача — расширить CI после QA-аудита (docs/agent-reports/r4-20-qa-audit.md, P1-2/P1-3/P2 и общие замечания про секреты/кодировку/HTML) лёгкими проверками, без секректов и сторонних actions с широкими правами.

## Что добавлено в .github/workflows/ci.yml

### 1) Clippy (root + corepair-server) — отдельный job clippy

- Добавлен job Rust clippy на ubuntu-latest, timeout 30 min.
- Те же setup/cache/deps, что и у существующего check (dtolnay/rust-toolchain stable + clippy, Swatinem/rust-cache с теми же workspaces, те же Linux GTK/xcb/ssl deps).
- Шаги:
  - cargo clippy --locked --all-targets (workspace root)
  - cargo clippy --locked --all-targets (corepair-server)

### 2) Repo sanity gates — отдельный job epo-sanity

Лёгкий job без Rust toolchain (ubuntu-latest, timeout 10 min), 3 шага:

- **Secret pattern scan** (bash, git grep -nI -F, без сторонних actions).
  - Паттерны: sb_secret_, sb_publishable_, ghp_, sk- (в workflow записаны разрывом строк, чтобы не матчить сам файл).
  - Сканирует tracked files (git grep -- ...), исключая docs/agent-reports/*, 	arget, 
ode_modules.
  - Исключение docs/agent-reports/* — осознанное: отчёты уже содержат имена этих паттернов как текст (в т.ч. r4-20-qa-audit.md), что давало бы ложное срабатывание; основной риск (исходники/конфиги/workflows/скрипты/android/static) покрыт.
- **UTF-8 / U+FFFD check (key files)** (python3 one-liner, stdlib).
  - Проверяет, что ключевые файлы читаются как UTF-8 и не содержат U+FFFD.
  - Область: src/**/*.rs, corepair-server/src/**/*.rs, corepair-server/static/*, Cargo.toml/Cargo.lock (root + corepair-server), .github/workflows/*.yml|yaml, docs/index.html, docs/mockup.html, README.md, ndroid/** (*.kt/kts/xml/gradle/properties/yml/yaml/json/pro).
  - Агент-репорты/docs markdown намеренно не включены в этот gate: в QA-аудите зафиксирован mojibake в docs (P1-1), а docs/TEAM_NOTES.md и часть отчётов уже содержат U+FFFD; чинить их вне моей области нельзя, а ломать CI на известном долге — не цель gate.
- **HTML smoke parse** (python3 html.parser, stdlib, без tidy/vnu).
  - Файлы: docs/index.html, docs/mockup.html, corepair-server/static/mobile.html.
  - Проверка: UTF-8 decode + html.parser feed/close без исключений + наличие маркеров <!doctype html, <html, <head, <body.
  - Это smoke-проверка, не полноценная HTML-валидация (см. обоснование ниже).

## Что сохранено

- Существующие jobs/шаги mt и check не менялись по смыслу (те же команды, кэш, Linux deps, env, permissions, concurrency, timeouts).
- permissions: contents: read оставлен минимальным.
- Секреты в workflow не добавлялись (только существующий GITHUB_TOKEN контекст GitHub по умолчанию; явных secrets/vars нет).

## Локальный прогон (выполнено)

Среда: Windows, cargo 1.98.1, ustc 1.98.1, python 3.12.2.

| Проверка | Команда/метод | Результат |
|---|---|---|
| clippy root | cargo clippy --all-targets в D:\Users\wcnu8\Desktop\CoreIDE | PASS (exit 0), 2 warnings |
| clippy corepair-server | cargo clippy --all-targets в D:\Users\wcnu8\Desktop\CoreIDE\corepair-server | PASS (exit 0), 5 warnings |
| secret scan | git grep -nI -F по 4 паттернам, исключая docs/agent-reports/*, 	arget, 
ode_modules | PASS, совпадений нет |
| UTF-8/U+FFFD | Python-скрипт (как в workflow) по key files | PASS, checked 44 files |
| HTML smoke parse | Python html.parser + structural markers | PASS, checked 3 files |
| YAML validation | yaml.safe_load(...) (PyYAML) для .github/workflows/ci.yml | PASS, jobs=mt, check, clippy, repo-sanity |

### Детали clippy warnings (обоснование решения)

Root (2 warnings, не ошибки):
- src/main.rs:917 — clippy::collapsible_if (style).
- src/main.rs:1646 — clippy::unnecessary_cast (i8 as i8) (style).

corepair-server (5 warnings, не ошибки):
- src/routes/mcp.rs:283 — clippy::collapsible_match (style).
- src/routes/ws.rs:66,89 — clippy::useless_conversion (1001u16.into() / 1008u16.into()) (style).
- src/state.rs:57 — clippy::derivable_impls (style).
- src/state.rs:378 — clippy::unnecessary_sort_by (style).

Итого 7 warnings, 0 errors. Это не "сотни ворнингов".

## Решение по clippy (обоснование)

- **Clippy добавлен как блокирующий job** (без continue-on-error), потому что оба crate компилируются под clippy cleanly (exit 0) и предупреждений мало (7).
- **-D warnings намеренно НЕ включён** на этом шаге: 7 существующих style-warning'ов находятся в исходниках (src/main.rs, corepair-server/src/*), которые мне менять нельзя; включение -D warnings сломало бы CI на существующем долге, не добавив защиты от реальных ошибок компиляции.
- **Рекомендация следующему агенту/владельцу кода:** почистить 7 warnings и затем усилить gate до cargo clippy --locked --all-targets -- -D warnings (или добавить RUSTFLAGS=-Dwarnings/отдельный шаг). Это будет безопасно после cleanup.

## Решение по HTML validation (обоснование)

- 	idy в локальной среде не установлен (where.exe tidy не найден). В ubuntu-latest 	idy тоже не гарантирован по умолчанию; ставить его через apt можно, но это дополнительная зависимость/вариативность.
- python html.parser доступен (stdlib) и надёжен как **smoke**-парсер: ловит ошибки декодирования/грубые parse exceptions и позволяет проверить обязательные структурные маркеры. Он **не** является полноценным HTML validator (lenient, не проверяет spec-семантику).
- Поэтому добавлен smoke-gate (stdlib-only, без внешних actions). Полноценную валидацию (tidy/vnu) можно добавить отдельным шагом позже, если в образе/окружении она будет гарантирована.

## Ограничения / риски

- Secret scan не сканирует docs/agent-reports/* (во избежание ложных срабатываний на текстовые упоминания паттернов). Если секрет случайно попадёт в отчёт — этот gate его не поймает.
- Secret scan проверяет tracked files в текущем checkout, а не только diff; это строже для текущего состояния, но не эквивалентно "только diff".
- UTF-8/U+FFFD gate сознательно ограничен ключевыми файлами; mojibake-долг в docs/agent-reports и некоторых docs markdown остаётся (см. P1-1 в r4-20 QA audit) и требует отдельного исправления кодировки владельцами контента.
- P1-2 из QA-аудита (ошибки cargo check) в текущем состоянии локально не воспроизводится: и root, и corepair-server компилируются/clippy проходят. Это наблюдение, не фикс.

## Файлы, затронутые этим агентом

- .github/workflows/ci.yml — добавлены jobs clippy и epo-sanity.
- docs/agent-reports/r4-27-ci-gates.md — этот отчёт.
