# R3F — Минимальные quality gates перед merge/release (CoreIDE)

**Дата:** 2026-12-24  
**Статус:** draft (рабочий минимум для Round 3)  
**Область:** desktop IDE (`Cargo.toml`, `src/`), CorePair server (`corepair-server/`), Android companion (`android/`), web/mobile surface (`docs/`, `corepair-server/static/mobile.html`), CI (`.github/workflows/*.yml`).

## 1. Цель

Зафиксировать минимальный, но обязательный набор проверок перед merge и перед release, чтобы не пропускать регрессии в сборке, запуске и критических пользовательских сценариях.

Документ намеренно минимальный: это не полный QA-план (см. `r3-qa-smoke.md`, `release.md`), а порог «можно/нельзя».

## 2. Принципы

- **Сначала воспроизводимость:** проверка считается пройденной только если есть команда/шаг и результат (`PASS/FAIL/BLOCKED`).
- **Минимум, который ловит максимум:** сборка + запуск + 1 критический smoke на затронутый компонент.
- **Не ломать соседей:** если изменение затрагивает общий контракт (API/формат/порт/путь), smoke делается и на потребителе.
- **No green build — no merge:** красная сборка затронутого компонента блокирует merge.
- **No critical smoke — no release:** release не делается при падении P0-сценариев.

## 3. Классификация изменений (что проверять)

| Тип изменения | Примеры путей | Минимальный gate |
|---|---|---|
| Desktop IDE | `src/**`, корневой `Cargo.toml`, `Cargo.lock` | G-M1 + G-M2 (desktop) |
| CorePair server | `corepair-server/**` | G-M1 + G-M2 (server) + G-M3 при изменении API |
| Android companion | `android/**` | G-M1 (android) + G-M2 (android) при изменении UI/сети |
| Docs/site | `docs/**` | G-M4 (статика/рендер/ссылки) |
| CI/release | `.github/workflows/**` | G-M5 (валидация workflow-логики) + профильный gate по затронутому артефакту |
| Кросс-компонентный контракт | API routes, auth, pairing, `/mcp`, URL/ports | G-M3 обязательно |

Если изменение смешанное — выполняются gates всех затронутых строк.

## 4. Merge gates (обязательный минимум)

### G-M0. Гигиена изменения (до запуска проверок)
- [ ] Понятен объём изменения: перечислены затронутые компоненты.
- [ ] Нет случайных артефактов/секретов в diff (`.env`, ключи, локальные базы, мусорные бинарники).
- [ ] Версии/имена не менялись случайно (`coreide` 0.1.0, `corepair-server` 0.1.0, Android `versionName` 0.1.0 / `versionCode` 1) — либо изменение версии осознанно и отражено в заметках.
- [ ] Если менялся пользовательский/сетевой контракт — обновлён соответствующий doc (`docs/agent-reports/*`, README/инфо-страницы по необходимости).

**Блокер merge:** секреты в diff, непонятный объём изменения, сломанный контракт без обновления doc.

### G-M1. Сборка (обязательно для затронутого компонента)

Запускать из корня репо `D:\Users\wcnu8\Desktop\CoreIDE` (если не указано иное).

| Компонент | Команда | PASS | FAIL (блокер) |
|---|---|---|---|
| Desktop | `cargo check` | exit code 0 | ошибка компиляции/линковки |
| Desktop (перед release/крупным merge) | `cargo build --release` | exit code 0, бинарник собран | не собирается release |
| Server | `cargo check` (в `corepair-server/`) | exit code 0 | ошибка компиляции |
| Server (перед release/крупным merge) | `cargo build --release` (в `corepair-server/`) | exit code 0 | не собирается release |
| Android | `gradle assembleDebug` (в `android/`, при наличии локального SDK/JDK) | APK собран | сборка падает |

Примечания:
- Если окружение для Android недоступно, статус gate = `BLOCKED` (не `PASS`); merge допустим только при зелёном `android.yml`/CI-доказательстве или явном waiver.
- `cargo test` включать как обязательный, когда в компоненте появятся тесты; пока минимальный обязательный уровень — `check/build`.

### G-M2. Минимальный runtime smoke (затронутый компонент)

| Компонент | Минимальный smoke | Ожидаемый результат |
|---|---|---|
| Desktop | `cargo run` → открыть папку/файл → отредактировать → сохранить → переоткрыть | Нет panic/crash, изменения сохраняются и перечитываются |
| Server | `cargo run` в `corepair-server/` → `GET /health` → `GET /version` | Сервер стартует, endpoints отвечают 200 с валидным JSON |
| Android | Установить/запустить debug APK → экран Connect открывается → ввод URL | Нет краша на старте, UI реагирует на ввод/ошибку сети |
| Docs/site | Открыть `docs/index.html` (или затронутую страницу) в браузере | Страница рендерится, нет битых якорей/очевидного mojibake, ключевые CTA ведут туда, куда должны |

Для desktop/server рекомендуется брать 2–3 шага из `r3-qa-smoke.md` по затронутой области, а не придумывать новый сценарий.

### G-M3. Контрактный smoke (если затронут API/сеть/auth/pairing/MCP)

Обязательный минимум при изменениях в `corepair-server/src/**`, auth, pairing, MCP, мобильном/web клиенте:

- [ ] `GET /health` — 200.
- [ ] `GET /info` — 200, JSON отражает реальные endpoints/возможности.
- [ ] Базовый MCP вызов работает: `POST /mcp` `tools/list` (или эквивалентный smoke из `r3-qa-smoke.md`) — валидный JSON-RPC ответ.
- [ ] Если трогали pairing: `POST /api/v1/pair/device-code` + `POST /api/v1/pair/poll` дают ожидаемый статус без 500/паники.
- [ ] Если трогали auth: `/api/v1/auth/config` и сценарий login/register (в актуальном режиме) не ломают happy-path.

**Блокер merge:** любой 500/panic на базовом контракте, несовпадение `/info` с фактическим поведением, сломанный pairing/MCP happy-path.

### G-M4. Docs/site gate (если затронут `docs/**`)

- [ ] Страница открывается локально без ошибок в консоли, блокирующих рендер.
- [ ] Навигация/якоря/внешние ссылки из изменённого блока кликабельны.
- [ ] Нет очевидной кодировочной проблемы (mojibake), битой вёрстки на desktop и mobile viewport.
- [ ] Для изменений GitHub Pages учитывать workflow `.github/workflows/pages.yml` (не ломать publish path).

### G-M5. CI/release-config gate (если затронут `.github/workflows/**` или метаданные релиза)

- [ ] YAML синтаксически валиден (локальная проверка/линт по возможности).
- [ ] Имена артефактов и пути сборки совпадают с реальными (`target/release/coreide(.exe)`, `android/app/build/outputs/apk/debug/app-debug.apk`).
- [ ] Триггеры/условия не отключают обязательную сборку незаметно.
- [ ] Для release-изменений проверено соответствие версии тега/пакета (см. `release.yml`: проверка tag vs `Cargo.toml`).

## 5. Release gates (минимум перед публикацией/выкладкой)

Release допускается только после merge-gates плюс следующие проверки.

### G-R1. Чистый кандидат

- [ ] Есть идентификатор кандидата (commit SHA/tag).
- [ ] Версия согласована: `Cargo.toml`, `corepair-server/Cargo.toml`, `android/app/build.gradle.kts` (если Android входит в релиз).
- [ ] Release notes содержат: что вошло, известные ограничения, способ проверки/rollback.

### G-R2. Сборка артефактов

- [ ] Desktop Windows: release build успешен (локально или CI `release.yml`).
- [ ] Desktop Linux: release build успешен.
- [ ] Server: release build успешен.
- [ ] Android: debug/release APK собирается (по принятому для релиза режиму); минимум — debug APK из `android.yml`/локальной сборки.
- [ ] Артефакты запускаются/устанавливаются (smoke запуск, не только «собралось»).

### G-R3. Критический end-to-end smoke (P0)

Минимум перед релизом (по `r3-qa-smoke.md`):

- [ ] S-IDE-01/02/03: запуск IDE, open/edit/save/reopen, поиск/command palette.
- [ ] S-SRV-01/04: server start, `/health`/`/info`/`/version`, MCP `tools/list`/`ping`.
- [ ] S-SITE-01/02 (если релизится сайт): главная страница грузится, ключевые CTA корректны.
- [ ] S-MOB-01 (если релизится mobile/web surface): `/mobile` открывается, health/connect работает.
- [ ] S-AND-01/02 (если релизится Android): APK стартует, connect к серверу работает.

**Release blocker:** crash на старте, потеря сохранения файла, server не стартует/health не отвечает, MCP базово не работает, Android не устанавливается/не стартует (если входит в релиз).

### G-R4. Риск/известные ограничения зафиксированы

- [ ] Известные `N/A`/`BLOCKED` перечислены (например, нет Android SDK локально, нет Supabase env).
- [ ] Для каждого BLOCKED есть либо CI-подтверждение, либо явный риск-приёмка владельцем релиза.
- [ ] Нет незакрытых P0; P1 допускаются только с workaround и записью.

## 6. Правила блокировки (Go/No-Go)

**Merge: NO-GO**, если:
- не проходит `G-M1` для затронутого компонента;
- есть регрессия критического smoke из `G-M2/G-M3`;
- есть утечка секрета/временного мусора в diff.

**Merge: CONDITIONAL**, если:
- Android gate `BLOCKED` только из-за отсутствия локального окружения, но есть зелёный CI/нет изменений в `android/**`;
- docs-only изменение, а runtime gates неприменимы (зафиксировать `N/A`).

**Release: NO-GO**, если:
- любой P0 из `G-R3` = FAIL;
- артефакт не собирается или не запускается;
- версия/артефакт/notes не согласованы.

**Release: CONDITIONAL GO**, только если:
- проблема не P0, есть workaround, она записана в release notes, и владелец релиза принял риск.

## 7. Минимальный шаблон evidence (в PR/заметке релиза)

```text
Change scope: desktop / server / android / docs / ci
Candidate: <sha/tag>
Env: <OS, rustc/cargo, JDK/SDK если нужно>

Gates:
- G-M1 Build: PASS/FAIL/BLOCKED (command + short result)
- G-M2 Smoke: PASS/FAIL/BLOCKED (steps)
- G-M3 Contract: PASS/FAIL/N/A
- G-M4 Docs: PASS/FAIL/N/A
- G-M5 CI/Release config: PASS/FAIL/N/A
- G-R* (for release): PASS/FAIL/BLOCKED

Blockers / known issues:
- [P0/P1] ...

Decision: GO / NO-GO / CONDITIONAL GO (reason + owner)
```

## 8. Что сознательно не входит в минимальный gate

- Полный regression suite по всем платформам (делать по `r3-qa-smoke.md`/`release.md` перед значимым релизом).
- Нагрузочное тестирование, fuzzing, security audit.
- Формальная проверка UX/pixel-perfect.
- Автоматизация, которой нет в репозитории сейчас (не блокировать merge ради несуществующего инструмента; фиксировать как `N/A`/техдолг).

## TEAM_NOTES

- Минимальный gate намеренно завязан на команды, которые уже существуют в репо (`cargo check/build`, `gradle assembleDebug`, smoke из `r3-qa-smoke.md`) и на текущие CI workflow (`android.yml`, `pages.yml`, `release.yml`).
- Для CoreIDE сейчас нет выделенного `cargo test`/lint baseline в документации проекта; когда появится стабильный набор тестов/`fmt`/`clippy` — повысить G-M1 с `check` до `check + test + fmt/clippy`.
- Отдельный риск: локальная среда может не иметь Android SDK/JDK или Supabase env. Такие случаи помечать `BLOCKED` с доказательством из CI, а не silently `PASS`.
- При изменениях server API обязательно синхронно проверять `/mobile` и Android-клиент: в этом репо они завязаны на один и тот же контракт.
- Рекомендуемый порядок для быстрого merge: G-M0 → G-M1 → G-M2 по затронутому компоненту → G-M3 только если трогали контракт.
