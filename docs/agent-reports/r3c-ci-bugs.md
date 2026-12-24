# R3C — Проблемы CI / Workflows и как сделать релизы рабочими

Дата: 2026-12-24  
Область: `.github/workflows/*.yml`, release-процесс desktop/server/android, GitHub Pages.  
Ограничение: только анализ и отчёт (код/воркфлоу не менялись).

## Что проверено (факты)

- В репозитории есть 3 workflow: `.github/workflows/release.yml`, `.github/workflows/android.yml`, `.github/workflows/pages.yml`.
- Desktop-сборка в CI: `cargo build --release --target ... --locked` (root crate `coreide`, `Cargo.toml` версия `0.1.0`).
- `corepair-server/` — отдельный crate (свой `Cargo.toml`/`Cargo.lock`), в release workflow не собирается и не тестируется.
- Android: проект есть (`android/app/build.gradle.kts`, AGP `8.5.2`, Kotlin `1.9.24`, compileSdk/targetSdk 34, minSdk 26), есть `gradle/wrapper/gradle-wrapper.properties` (Gradle 8.7), но **нет** `gradlew` / `gradlew.bat` / `gradle-wrapper.jar`.
- Pages workflow публикует папку `docs/` и проверяет наличие `docs/index.html` (файл существует локально).
- Тестовых/линт-workflow (`cargo test`, `clippy`, `fmt`, server tests, Android unit tests) в `.github/workflows` нет.
- README заявляет: release workflow запускается по тегу `v*` или вручную; desktop Win/Linux + Android debug APK (best-effort). Это частично совпадает с фактическим workflow, но есть нюансы (см. ниже).

## Проблемы CI / релизов (по приоритету)

### P0 — Релиз публикуется только при теге, но проверка версии и содержимого релиза не enforced

**Симптом/риск:** можно создать тег `vX.Y.Z`, который не совпадает с версиями в коде, и получить релиз с бинарниками `0.1.0` внутри.

**Факты:**
- `release.yml` публикует GitHub Release только при `startsWith(github.ref, 'refs/tags/v')` (`release` job, `if: ...`).
- Версии в коде жёстко заданы: `Cargo.toml` (`coreide` = `0.1.0`), `corepair-server/Cargo.toml` (`0.1.0`), `android/app/build.gradle.kts` (`versionName = "0.1.0"`, `versionCode = 1`).
- В workflow нет шага проверки соответствия `github.ref_name` ↔ версиям в манифестах.

**Последствие:** «рабочий» релиз по механике GitHub Actions может оказаться некорректным по содержимому/версии (путаница для пользователей и воспроизводимости).

### P0 — Релиз не включает CorePair server (только desktop exe/bin)

**Симптом/риск:** релиз называется CoreIDE, но серверная часть (CorePair), которая нужна для mobile/pairing сценариев, не поставляется как артефакт.

**Факты:**
- `release.yml` собирает только root package (`cargo build --release --target ...`) и пакует `CoreIDE-windows-x64.exe` / `CoreIDE-linux-x64`.
- `corepair-server` — отдельный каталог/crate и нигде не собирается в release workflow.

**Последствие:** пользователь скачивает «релиз», но не получает server-компонент, необходимый для заявленного сценария Desktop ↔ Mobile/CorePair (его надо собирать вручную).

### P0 — Android release-артефакт в релизе = debug APK (не production-ready)

**Симптом/риск:** workflow релиза публикует `CoreIDE-android-debug.apk` (debug), что не эквивалентно рабочему release-каналу.

**Факты:**
- `release.yml` и `android.yml` собирают `gradle assembleDebug`.
- Имена артефактов/файлов: `CoreIDE-android-debug.apk`.
- Signing release (keystore, secrets, `assembleRelease`/AAB) отсутствует.

**Последствие:** debug APK годится для внутренней проверки, но не для нормальной публикации (debug-подпись, ограничения установки/обновления, ожидания пользователей).

### P1 — Gradle wrapper неполный, CI использует системный Gradle (хрупко/невоспроизводимо)

**Симптом/риск:** локальная сборка по wrapper невозможна; CI зависит от ручной установки Gradle версии.

**Факты:**
- В `android/` есть `gradle/wrapper/gradle-wrapper.properties`, но отсутствуют `gradlew`, `gradlew.bat`, `gradle/wrapper/gradle-wrapper.jar`.
- `android/README.md` прямо говорит: wrapper можно использовать только если добавить файлы wrapper.
- Оба workflow (`android.yml`, `release.yml`) ставят Gradle 8.7 через `gradle/actions/setup-gradle` и запускают `gradle assembleDebug`.

**Последствие:** расхождение локальной/CI сборки; риск слома при обновлении AGP/Gradle; сложнее воспроизводить release-сборку.

### P1 — Нет CI на PR/push для проверки сборки и базового качества (регрессии попадут в main)

**Симптом/риск:** сломанный код можно смержить, а проблема обнаружится только на теге релиза.

**Факты:**
- Нет workflow на `pull_request`.
- `android.yml` триггерится только на `push` с path-фильтром (`android/**`, сам workflow).
- `release.yml` триггерится только на тег `v*` и ручной запуск.
- Нет шагов `cargo fmt --check`, `cargo clippy`, `cargo test` (ни root, ни `corepair-server`), нет smoke `cargo check` для server.

**Последствие:** высокий шанс «релиз не собирается» в последний момент (особенно после изменений в Rust-коде, которые не затрагивали `android/**`).

### P1 — Кэш Rust в release workflow фактически не сохраняется в типичном сценарии

**Симптом/риск:** медленные/нестабильные по времени релизные сборки.

**Факты:**
- `release.yml` использует `Swatinem/rust-cache@v2` с `save-if: ${{ github.ref == 'refs/heads/main' || startsWith(github.ref, 'refs/tags/v') }}`.
- Но сам workflow запускается только на теги `v*` и `workflow_dispatch` (не на push в `main`). Сохранение будет только на tag-запусках (и то зависит от успеха/политики), а ручные запуски с ветки обычно не сохранят кэш.

**Последствие:** лишнее время сборки; выше шанс таймаутов/флаков на холодном кэше.

### P1 — Дублирование Android-сборки в двух workflow (drift)

**Симптом/риск:** один workflow починят, второй забудут.

**Факты:**
- `android.yml` и `release.yml` содержат почти одинаковые шаги: JDK 17, sdkmanager packages, Gradle 8.7, `gradle assembleDebug`, sha256, upload artifact.
- Отличаются пути/имена и момент копирования артефакта (в `android/` vs в корень workspace).

**Последствие:** рассинхрон поведения CI (особенно вокруг версий Gradle/SDK/команд), ложные "в CI работает / в релизе нет".

### P2 — Стратегия релиза неполная для ручного запуска (workflow_dispatch не публикует релиз)

**Симптом/риск:** ручной запуск создаёт артефакты сборки, но не создаёт GitHub Release.

**Факты:**
- `release.yml` имеет `workflow_dispatch`, но job `release` guarded условием `startsWith(github.ref, 'refs/tags/v')`.
- Артефакты Actions живут 14 дней (`retention-days: 14`).

**Последствие:** ожидание "нажал Run workflow -> получу релиз" не совпадает с реальностью. Для настоящего релиза всё равно нужен тег.

### P2 — Pages workflow завязан на ветку `main` и на включённый GitHub Pages

**Симптом/риск:** сайт не задеплоится, хотя workflow "есть".

**Факты:**
- `pages.yml` триггерится на push в `main` и `workflow_dispatch`.
- Используется `actions/configure-pages@v5` + deploy-pages; для успешного деплоя в настройках репозитория должен быть включён GitHub Pages (source = GitHub Actions).

**Последствие:** если default branch не `main` или Pages не включён, деплой не работает (или не запускается).

### P2 — Отсутствуют проверки целостности релизного набора и метаданных

**Симптом/риск:** релиз может быть опубликован частично/с неожиданным содержимым.

**Факты:**
- `softprops/action-gh-release` запускается с `fail_on_unmatched_files: false`.
- Список файлов фиксированный (Win/Linux exe/bin + android debug apk + SHA256SUMS + *.sha256), но нет проверки, что desktop оба присутствуют, что имена соответствуют ожидаемым, что SHA256SUMS содержит все обязательные артефакты.
- Нет генерации changelog из файла/шаблона (используется `generate_release_notes: true`), нет release checklist gate.

**Последствие:** "зелёный" workflow может опубликовать не тот набор артефактов (особенно при ручных правках workflow).

### P3 — Supply-chain / воспроизводимость не зафиксированы жёстко

**Симптом/риск:** внезапные поломки из-за плавающих версий actions/tooling.

**Факты:**
- Actions закреплены по major-тегам (`@v4`, `@v5`, `@v2`), не по SHA.
- `dtolnay/rust-toolchain@stable` плавающий.
- Gradle версия задаётся числом (`8.7`) в workflow, но wrapper в репо неполный.

**Последствие:** сборка "вчера работала, сегодня нет" без изменений в коде.

## Что уже сделано хорошо (не ломать)

- Есть отдельный Android workflow с path-filter и concurrency (быстрая обратная связь по Android-части).
- В release workflow есть `--locked`, `fail-fast: false` для desktop matrix, timeout-ы, sha256 для артефактов.
- Android release job помечен как best-effort (`continue-on-error: true`), а публикация релиза зависит от успеха desktop-сборки.
- Pages workflow проверяет наличие и непустоту `docs/index.html` перед публикацией.

## Как сделать релизы рабочими (практический план)

### A. Минимальный почин (чтобы релизы перестали быть лотереей)

1. **Добавить CI workflow на `push` + `pull_request`** (минимум):
   - `cargo fmt --check` (если форматирование принято в проекте)
   - `cargo clippy --all-targets -- -D warnings` (или мягче на старте)
   - `cargo test` (root)
   - `cargo check` и/или `cargo test` в `corepair-server/`
   - опционально `cargo build --release` на одном runner для smoke
2. **Сделать релизный процесс предсказуемым:**
   - оставить публикацию только по тегам `v*` (это уже так) и явно описать это в README
   - добавить шаг в release workflow: проверка, что тег совпадает с версиями (`Cargo.toml`, при необходимости server/android) либо автоматом проставлять версию из тега
3. **Починить кэш Rust в release.yml:**
   - разрешить save на tag/workflow_dispatch (или убрать жёсткий `save-if`, оставить дефолт Swatinem/rust-cache)
4. **Зафиксировать состав релиза (gate):**
   - проверять наличие обязательных файлов перед publish (оба desktop + checksums)
   - если Android обязателен для релиза — убрать `continue-on-error`; если нет — не маркировать как обязательный артефакт в описании

### B. Сделать релиз реально полезным для пользователей

5. **Добавить сборку `corepair-server` в release workflow** (Win/Linux, те же target'ы) и публиковать артефакты:
   - `CorePairServer-windows-x64.exe`, `CorePairServer-linux-x64` (+ sha256)
   - это критично для сценария pairing/mobile
6. **Определить стратегию Android-артефакта:**
   - для MVP: честно оставлять debug APK, но называть артефакт как debug и не выдавать за production
   - для рабочего релиза: настроить signing secrets и собирать `assembleRelease` (APK/AAB), версионировать `versionCode/versionName` от тега
7. **Синхронизировать версии от тега:**
   - источник истины = git tag `vX.Y.Z`
   - скрипт/step обновляет (или проверяет) версии desktop/server/android перед сборкой

### C. Стабильность и воспроизводимость CI

8. **Починить Gradle wrapper в репозитории** (добавить `gradlew`, `gradlew.bat`, `gradle-wrapper.jar`) и перейти в CI на `./gradlew`:
   - убрать зависимость от глобально установленного `gradle`
   - оставить одну версию Gradle в wrapper
9. **Убрать дублирование Android-сборки**:
   - либо вызывать reusable workflow, либо оставить один источник правды (например, `android.yml` для CI, release workflow только reuses/downloads)
10. **Добавить smoke-проверки артефактов в CI/release**:
   - `--version`/запуск с `-h` (если есть), проверка размера/наличия, sha256, распаковка APK метаданных (aapt) опционально
11. **Зафиксировать toolchain'и**:
   - `rust-toolchain.toml` (или явная версия toolchain в workflow)
   - pin actions по SHA (минимум для release/deploy шагов)
12. **Документировать релизный процесс** (короткий runbook):
   - какие secrets нужны (Android signing, Pages settings)
   - как резать тег, как проверять артефакты, как откатывать релиз

## Конкретные признаки "почему релиз не работает" (быстрая диагностика)

- **Release не создался после ручного запуска**: запуск был `workflow_dispatch`, но publish job требует тег `v*`.
- **Release создался, но без Android APK**: Android job упал (он best-effort), а release всё равно опубликован (desktop-only) — это текущая модель.
- **Release есть, но pairing/mobile не работает "из коробки"**: в релизе нет `corepair-server` бинарника.
- **Android CI локально не воспроизводится**: нет `gradlew/gradlew.bat`, только wrapper properties.
- **Сборка релиза внезапно сломалась без изменений кода**: плавающие `@stable`/major action tags / отсутствующий rust toolchain pin.
- **Pages не деплоится**: default branch не `main` или GitHub Pages не включён на GitHub Actions source.

## Рекомендуемый минимальный DoD для "релиз рабочий"

- Тег `vX.Y.Z` совпадает с версиями артефактов.
- CI на PR зелёный (fmt/clippy/test/check минимум для desktop + corepair-server).
- Release workflow собирает и прикладывает: desktop Win/Linux + corepair-server Win/Linux + checksums.
- Android артефакт либо явно debug (и помечен), либо подписанный release.
- Артефакты скачаны с GitHub Release и прошли smoke по чеклисту `docs/agent-reports/release.md`.
- README содержит точную инструкцию "как зарелизить" (тег -> workflow -> проверка -> publish).

## TEAM_NOTES

- `docs/agent-reports/r3c-ci-bugs.md`: зафиксированы фактические проблемы CI/release (нет PR CI, релиз только по тегу без проверки версий, corepair-server не пакуется, Android debug-only и wrapper неполный, кэш Rust в release почти не сохраняется, дублирование android workflow).
- Для быстрого эффекта: добавить PR CI (check/test для root + corepair-server), починить gradle wrapper и перейти на `./gradlew`, добавить в release сборку corepair-server, сделать проверку tag==version.
- Наблюдение по текущему состоянию репо: workflow'ы присутствуют, но не покрывают основной регрессионный контур desktop/server; поэтому релизы ломаются "поздно" (на теге).
