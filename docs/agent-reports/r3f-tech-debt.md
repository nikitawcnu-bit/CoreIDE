# R3F Tech Debt — CoreIDE

Дата: 2026-12-24  
Область: `src/` (desktop), `corepair-server/`, `android/`, `.github/workflows/`, корень репозитория  
Формат: статический аудит кода/конфигов/доков (без изменений кода, без запуска git-команд)

## Краткий итог

Текущий главный техдолг — **нестабильный baseline сборки и монолитная структура**. В корне есть `build_err.txt` с ошибкой компиляции `coreide` (E0599 в `src/main.rs`), а CI не защищает `main` проверками Rust на PR/push. Продуктовая экосистема (desktop + CorePair + mobile web + Android) уже описана в docs, но сквозная интеграция и контрактные границы ещё MVP-уровня: in-memory состояние, слабая связка auth/pairing/agents, дублирование логики, мало автотестов.

Приоритет: **P0 восстановить сборку/quality gates**, затем P1 разрезать монолит и стабилизировать API/состояние, затем P2 hardening/наблюдаемость/релизная зрелость.

---

## P0 — Блокеры и высокий риск

### TD-CODE-001 (P0) — Сборка desktop сейчас сломана
**Evidence:** `build_err.txt`
- Ошибка: `error[E0599]: no method named \`take\` found for struct std::vec::Vec<DirEntry> in the current scope` (`src/main.rs:297` по логу).
- Там же 13 warnings: `float_literal_f32_fallback` (`Stroke::new(1.0, ...)` в `src/main.rs`) и `unused variable: l` в `src/theme.rs:26`.

**Почему это долг/риск:** нельзя доверять локальному/релизному baseline; отчёты о "cargo check passes" быстро устаревают.  
**Что делать:** починить compile error, закрыть warnings под `-D warnings` в CI (минимум future-incompat), добавить smoke build в PR.

### TD-CI-001 (P0) — Нет CI gate для Rust на PR/push
**Evidence:** `.github/workflows/` содержит только `release.yml`, `android.yml`, `pages.yml`; отдельного workflow для `cargo fmt/clippy/check/test` нет.

**Риск:** регрессии компиляции/форматирования попадают в `main` и обнаруживаются только на релизном tag build.  
**Что делать:** добавить `ci.yml` (push/PR): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo check --locked`.

### TD-ARCH-001 (P0) — Desktop монолит (высокая стоимость изменений)
**Evidence:** `src/main.rs` ~1740 строк, содержит UI layout, state, command palette, find, file I/O, settings, explorer, syntax highlight, logging.

**Риск:** высокий конфликтный радиус (в TEAM_NOTES уже фиксировались desync/компиляционные поломки после параллельных правок), сложно тестировать и безопасно рефакторить.  
**Что делать:** выделить модули (`app_state`, `editor`, `explorer`, `commands`, `search`, `settings`, `ui/*`) при сохранении поведения; начать с чистых функций и I/O границ.

---

## P1 — Код и архитектура (desktop)

### TD-CODE-002 (P1) — Заявленная модульность не реализована
**Evidence:** `src/ui/` пустая директория, `crates/` пустая; фактически логика в `src/main.rs` и `src/theme.rs`.

**Риск:** структура вводит в заблуждение; новые контрибьюторы не понимают реальную точку входа.  
**Что делать:** либо убрать пустые каркасы до реального использования, либо постепенно заполнить (предпочтительно второй путь с планом миграции).

### TD-CODE-003 (P1) — Синхронный file I/O в UI-потоке
**Evidence:** `EditorTab::from_path` (`fs::read_to_string`), `open_path`/save flow (`fs::read_to_string`/`fs::write`), `refresh_explorer` (`fs::read_dir`, `metadata`), `load_settings/save_settings` (`fs::read_to_string`/`fs::write`).

**Риск:** фризы UI на больших файлах, сетевых/медленных дисках, больших директориях.  
**Что делать:** вынести тяжёлый I/O в фоновые задачи/каналы, показывать состояние загрузки, ограничить размер/таймауты для preview/open.

### TD-CODE-004 (P1) — Explorer упрощён и хрупок
**Evidence:** `refresh_explorer` читает только один уровень (`read_dir`), сортирует, логирует ошибки в статус; кеш обновляется по таймеру/force. В UI/логике нет lazy tree, watcher, скрытия системных тяжёлых папок, контекстных FS-операций.

**Риск:** неудобно на реальных проектах; лишние refresh/allocations; поведение плохо масштабируется.  
**Что делать:** ввести модель дерева с ленивой загрузкой, явный workspace root state, file watcher (опционально), отмену/дедуп refresh.

### TD-CODE-005 (P1) — Поиск/команды без единой модели действий
**Evidence:** `command_actions()` — статический список строковых id; `execute_command()` — большой `match` по строкам; find хранит `find_matches: Vec<usize>` байтовых индексов и отдельные флаги состояния.

**Риск:** рассинхронизация UI/палитры/shortcut/command bar, сложно добавлять команды и контекстную доступность (`when`).  
**Что делать:** единый action registry (id, title, category, enabled/when, handler), единый источник для palette/shortcuts/menu.

### TD-CODE-006 (P1) — Настройки сохраняются неатомарно
**Evidence:** `save_settings()` пишет JSON напрямую через `fs::write` в `%APPDATA%/CoreIDE/settings.json` (или fallback).

**Риск:** повреждение файла настроек при сбое/прерывании записи.  
**Что делать:** запись через temp file + rename, backup `.bak` (опционально), версионирование schema (`settings_version`).

### TD-CODE-007 (P1) — Нет автотестов для критичной editor-логики
**Evidence:** в `src/` только `main.rs` и `theme.rs`; тестов/`#[cfg(test)]` не видно, CI тесты не запускает.

**Риск:** регрессии в cursor/line mapping, command dispatch, settings persistence, syntax cache.  
**Что делать:** начать с unit tests для pure функций (`count_lines`, byte/char mapping, command parsing, settings serde/migration).

### TD-CODE-008 (P2) — Качество кода/предупреждения не зафиксированы как gate
**Evidence:** `build_err.txt` содержит warnings (future-incompat) помимо ошибки; в `main.rs` видны `unwrap_or`/fallback-паттерны местами, но нет общей политики ошибок/логирования.

**Риск:** накопление warning debt и скрытых поведенческих расхождений.  
**Что делать:** включить `clippy`/`fmt`/`deny(warnings)` в CI, завести правило "no new warnings".

---

## P1 — Архитектура backend (CorePair)

### TD-ARCH-002 (P1) — In-memory state без персистентности
**Evidence:** `corepair-server/src/state.rs` (`HashMap` для users/sessions/pending codes/agents/tokens, `Arc<RwLock<InnerState>>`).

**Риск:** потеря сессий/пейрингов/агентов при рестарте; невозможна горизонтальная масштабируемость; сложнее отлаживать.  
**Что делать:** выделить storage trait и persistence (SQLite/Postgres) для сессий/агентов/pairing/audit.

### TD-ARCH-003 (P1) — Контур auth/pairing/agents не сквозной по безопасности (MVP debt)
**Evidence:** `routes/mod.rs` подключает pairing/agents/MCP без auth middleware; pairing endpoints (`create/confirm/poll/list/get/revoke/heartbeat`) принимают `State` без проверки пользователя. `routes/auth.rs` в local mode выдаёт локальные токены; `state.rs` хранит `passwords: HashMap<Uuid, String>` (plaintext in-memory).

**Риск:** в сетевом/публичном сценарии возможны несанкционированные операции с агентами/пейрингом; local mode опасно воспринимать как production auth.  
**Что делать:** ввести auth middleware + ownership model (`owner_user_id`), разделить dev/local и prod режимы, убрать plaintext password storage из долговременного плана.

### TD-ARCH-004 (P1) — WS/MCP контуры минимальны и не готовы к реальной синхронизации
**Evidence:** `routes/ws.rs` — echo/ack stub без auth и протокола событий; `routes/mcp.rs` — JSON-RPC endpoint без auth/rate limit; методы MCP возвращают in-memory данные.

**Риск:** сложно безопасно подключить desktop/mobile/agent runtime; нет контрактной модели событий и авторизации канала.  
**Что делать:** определить версионированный протокол WS событий (hello/auth/subscribe/ack), authN/authZ, лимиты, audit, backpressure.

### TD-ARCH-005 (P1) — Дублирование бизнес-правил и валидации
**Evidence:** нормализация/валидация device/platform/capabilities присутствует и в `state.rs`, и в `routes/pairing.rs`, и в `routes/mcp.rs` (`validate_*`, `clean_*`, `truncate_chars`).

**Риск:** расхождения поведения между HTTP и MCP (уже был типовой drift по сигнатурам/полям).  
**Что делать:** единый application/service слой для pairing/agents/auth use-cases; thin routes/adapters.

### TD-ARCH-006 (P2) — Наблюдаемость и эксплуатационные контуры минимальны
**Evidence:** tracing есть (`main.rs` server init), но нет request-id middleware, метрик, health/readiness разделения, rate limiting, audit log.

**Риск:** сложно расследовать инциденты и защищать публичный контур.  
**Что делать:** добавить request IDs, structured error codes, metrics endpoint, лимиты и audit events (особенно pairing/agent revoke).

---

## P1 — Android / Mobile / Client контуры

### TD-AND-001 (P1) — Android проект не воспроизводим "из коробки"
**Evidence:** `android/gradle/wrapper/gradle-wrapper.properties` есть, но `gradlew`, `gradlew.bat`, `gradle/wrapper/gradle-wrapper.jar` отсутствуют (видно по содержимому `android/`). CI использует `gradle/actions/setup-gradle` + системный `gradle`.

**Риск:** локальная сборка зависит от окружения; сложнее воспроизводить баги и фиксировать toolchain.  
**Что делать:** закоммитить wrapper scripts + jar (или осознанно перейти на другой воспроизводимый механизм и обновить docs/CI).

### TD-AND-002 (P1) — Release-hardening Android не завершён
**Evidence:** `AndroidManifest.xml`: `allowBackup="true"`, `usesCleartextTraffic="true"`; `app/build.gradle.kts`: release `isMinifyEnabled = false`, нет signing config.

**Риск:** dev-настройки утекут в release; увеличенный размер APK; неготовность к production распространению.  
**Что делать:** разделить debug/release network policy, выключить backup или настроить rules, включить minify/shrink для release, добавить signing/provenance.

### TD-AND-003 (P2) — Нет тестов и нет version catalog/стандартизации зависимостей
**Evidence:** в `android/app/build.gradle.kts` зависимости захардкожены; test deps отсутствуют; workflow собирает только debug APK.

**Риск:** регрессии API/UX незаметны, обновления зависимостей ручные и шумные.  
**Что делать:** добавить unit/UI smoke tests, version catalog, базовый lint (`ktlint`/Android Lint) в CI.

---

## P1 — CI / Release / DX

### TD-CI-002 (P1) — Release workflow смешивает сборку и публикацию с неочевидными режимами
**Evidence:** `release.yml`
- `workflow_dispatch` запускает сборку, но job `release` публикует только при `startsWith(github.ref, 'refs/tags/v')`.
- `softprops/action-gh-release` использует `fail_on_unmatched_files: false` и собирает bundle с optional/missing логикой.

**Риск:** ручной запуск создаёт ложное ожидание "релиз опубликован"; можно незаметно выпустить неполный набор артефактов.  
**Что делать:** явно разделить режимы (build-only vs publish), сделать обязательные desktop assets жёсткими, документировать поведение.

### TD-CI-003 (P1) — Дублирование Android build logic в workflows
**Evidence:** `android.yml` и `release.yml` оба ставят JDK/SDK/Gradle, собирают debug APK, считают SHA256, но с отличиями (имена артефактов, формат checksum строки, `JAVA_TOOL_OPTIONS`, cache setup).

**Риск:** drift и разные результаты в "проверочном" и "релизном" контуре.  
**Что делать:** вынести общий reusable workflow/composite action или единый скрипт сборки/упаковки.

### TD-CI-004 (P2) — Pages deploy проверяет только наличие index.html
**Evidence:** `pages.yml` проверяет `docs/index.html` exists/non-empty и загружает весь `docs/`.

**Риск:** битые ссылки/ассеты/кодировка могут уехать в production pages незаметно.  
**Что делать:** добавить link check / HTML lint / минимальный smoke (например, проверка ключевых файлов и относительных ссылок).

### TD-CI-005 (P2) — Воспроизводимость и hygiene
**Evidence:** корень содержит `build_err.txt` (след локальной сборки); `target/` присутствует локально (хотя игнорируется `.gitignore`); Android SDK пути захардкожены в workflows.

**Риск:** шум в рабочем дереве, ложные сигналы о состоянии, хрупкость CI.  
**Что делать:** не хранить build logs в корне, добавить cleanup conventions, периодически ревизить workflow assumptions (runner images / SDK layout).

---

## P2 — Документация и процесс

### TD-PROC-001 (P2) — Документация опережает реализацию и может дрейфовать
**Evidence:** README/docs описывают широкую экосистему; фактически `src/ui`/`crates` пустые, desktop не интегрирован с CorePair, многие backend возможности in-memory/MVP.

**Риск:** неверные ожидания пользователей/контрибьюторов, ошибки при ручном тестировании.  
**Что делать:** поддерживать "current vs planned" блоки в ключевых docs, генерировать API reference из схем/контрактов, привязать docs smoke к CI.

### TD-PROC-002 (P2) — Нет явного статуса актуальности для большого числа отчётов
**Evidence:** `docs/agent-reports/` содержит десятки отчётов (в т.ч. несколько wave/r3* документов) без индекса статуса.

**Риск:** команда ориентируется на устаревшие рекомендации/старые выводы.  
**Что делать:** добавить индекс `docs/agent-reports/INDEX.md` с датой, областью, статусом (`актуален/частично устарел/архив`).

### TD-PROC-003 (P2) — Нет формализованного definition of done для изменений
**Evidence:** в TEAM_NOTES фиксируются ручные проверки и частые параллельные правки; compile baseline периодически ломается.

**Риск:** повторяющиеся регрессии и ручные "пожарные" фиксы.  
**Что делать:** короткий DoD: build/check/test/lint, обновление docs при API/UX изменениях, smoke checklist для затронутого контура.

---

## Предлагаемый порядок работ (коротко)

1. **P0 (стабилизация):** починить сборку desktop, добавить Rust CI (fmt/clippy/check/test), убрать warning debt.
2. **P1 (структура):** разрезать `main.rs` на модули, выделить service/storage слои в CorePair, закрыть auth/ownership контур для pairing/agents/MCP.
3. **P1 (delivery):** починить Android wrapper/reproducibility, унифицировать release/android workflows, сделать release publish поведение явным.
4. **P2 (зрелость):** тесты, наблюдаемость, API contracts/OpenAPI, docs freshness process.

## Ограничения этого отчёта

- Код не менялся; выводы основаны на чтении текущих файлов и `build_err.txt`.
- Runtime smoke не запускался (кроме чтения уже существующих артефактов/логов в репозитории).
- Без git-истории сложно оценить частоту регрессий по файлам, но TEAM_NOTES уже подтверждает повторяющиеся compile/desync инциденты.
