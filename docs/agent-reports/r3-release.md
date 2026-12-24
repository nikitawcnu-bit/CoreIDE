# CoreIDE — план доведения до рабочего релиза (Windows / Linux / Android)

Дата: 2026-04-04  
Автор: r3-release (subagent, отчёт)  
Статус: рекомендация на основе фактического состояния репозитория (без изменений кода/git)

Связанные документы:
- `docs/agent-reports/release.md` — подробный QA/smoke чеклист (ручная проверка).
- `docs/TEAM_NOTES.md` — координация и известные ограничения.
- `.github/workflows/release.yml`, `android.yml`, `pages.yml` — текущий CI.

---

## 1. Что считать «рабочим релизом» для этого репо

Репозиторий содержит несколько поставляемых компонентов с разной зрелостью. «Рабочий релиз» стоит определить явно, чтобы не обещать лишнего.

| Компонент | Целевой артефакт релиза | Текущий реалистичный уровень | Критерий «работает» |
|---|---|---|---|
| CoreIDE Desktop (Windows) | `CoreIDE-windows-x64.exe` + SHA256 | Прототип/MVP | Запускается на чистой Windows, открывает/редактирует/сохраняет файл, не падает на базовых сценариях |
| CoreIDE Desktop (Linux) | `CoreIDE-linux-x64` + SHA256 | Прототип/MVP | Запускается на поддерживаемом дистрибутиве, базовые сценарии редактора работают |
| CorePair Server | исходники + инструкция запуска (`cargo run --release` / бинарник опционально) | MVP/stub (in-memory) | `/health`, `/version`, auth/pairing/MCP smoke проходят; ограничения задокументированы |
| Mobile Web (`/mobile`) | поставляется внутри CorePair server | MVP | Открывается с сервера, проходит connect/auth/pairing/MCP ping |
| Android companion | `CoreIDE-android-debug.apk` (debug) / подписанный release APK/AAB (цель) | Skeleton/MVP | Устанавливается, подключается к CorePair, login/pairing/agents работают |
| Docs site | GitHub Pages (`docs/`) | Рабочий статический сайт | `docs/index.html` деплоится, ссылки/ассеты валидны |

**Рекомендация по формулировке релиза:** `v0.x.y` как pre-release/early preview, пока CorePair in-memory, auth/pairing без полной безопасности, desktop не интегрирован с CorePair end-to-end, Android без подписанного release.

---

## 2. Текущее состояние (факты)

### Уже есть
- `release.yml`: сборка desktop под Windows (`x86_64-pc-windows-msvc`) и Linux (`x86_64-unknown-linux-gnu`), отдельная job для Android debug APK, публикация GitHub Release по тегу `v*`.
- `android.yml`: сборка debug APK при изменениях в `android/` и вручную.
- `pages.yml`: деплой `docs/` на GitHub Pages при push в `main`.
- Во всех workflow есть `concurrency`, `timeout-minutes`, `actions/checkout@v4`, `setup-java`/Gradle cache для Android, `rust-cache` для desktop release.
- В release публикуются SHA256 для артефактов и общий `SHA256SUMS.txt`.
- В релизе Android помечен как optional (не блокирует публикацию desktop, если APK не собрался) — это отражено в `continue-on-error` и мягком сборе артефактов.

### Ограничения/риски (влияют на «рабочий релиз»)
- **Версии не синхронизированы как релизный процесс:** `coreide` = `0.1.0`, `corepair-server` = `0.1.0`, Android `versionName` = `0.1.0`, `versionCode` = `1`. Нет правила bump перед тегом.
- **Desktop:** есть только локальная сборка/CI build; нет smoke-теста запуска бинарника, нет подписи (Windows Authenticode / macOS notarization не применимо, но Windows подписи нет), нет упаковщика (MSI/MSIX/portable zip — сейчас raw exe).
- **Linux:** собирается на `ubuntu-latest`; бинарник может зависеть от системных библиотек (GTK/XCB/xkbcommon/OpenSSL runtime). Нет проверки на чистой машине/контейнере и нет пакета (`.deb`/`.AppImage`/tarball).
- **Android:** нет Gradle wrapper в репозитории (`gradlew`/wrapper jar отсутствуют) — CI использует `gradle/actions/setup-gradle` с Gradle 8.7 (рабочий обход), но локальная воспроизводимость хуже. Релизный workflow собирает только **debug APK** (`assembleDebug`), не подписанный release AAB/APK.
- **Android release не production:** `isMinifyEnabled = false`, нет signing config для release, `versionCode` фиксирован (1), нет политики обновления.
- **CorePair:** in-memory хранение (пользователи/сессии/агенты/коды теряются при рестарте), local auth — заглушка, CORS по умолчанию permissive, WS — stub. Для публичного релиза это должно быть явно указано.
- **Нет автоматических тестов/линтов в CI:** нет `cargo test`, `cargo fmt --check`, `cargo clippy` (для desktop/server), нет Android lint/unit tests.
- **Репозиторий имеет локальные артефакты сборки в дереве (`target/`, `build_err.txt`)** — не блокирует CI, но ухудшает гигиену; в релиз не должны попадать.
- **Кодировка/артефакты текста в документах исторически были проблемой** (видно по TEAM_NOTES) — release notes/README должны быть проверены на читаемость.

---

## 3. Как довести до рабочего релиза: Windows

### Цель
Пользователь скачивает `CoreIDE-windows-x64.exe` со страницы GitHub Release, запускает и выполняет базовый сценарий IDE.

### Шаги
1. **Зафиксировать версию**
   - Поднять `version` в `Cargo.toml` (и при наличии — синхронизировать отображение версии в UI/README/release notes).
   - Решение: тег `vX.Y.Z` = версия crate (или явно описать расхождение).

2. **Локальная предрелизная проверка (на Windows)**
   - `cargo fmt --check` (если форматирование принято в проекте).
   - `cargo clippy --all-targets -- -D warnings` (желательно; минимум — без новых ошибок).
   - `cargo test` (если тесты появятся/есть).
   - `cargo build --release --locked`.
   - Ручной smoke по `docs/agent-reports/release.md` (раздел Windows): запуск exe, открыть/создать/сохранить файл, кириллица/UTF-8, поиск, табы, settings, отсутствие crash.

3. **Проверить runtime-зависимости**
   - Запустить на «чистой» Windows (VM/другой пользователь без Rust toolchain).
   - Убедиться, что не требуется установка VC++ runtime вручную (обычно для MSVC-бинарника может потребоваться; если потребуется — задокументировать).

4. **Упаковка (минимум для рабочего релиза)**
   - Текущий вариант: raw `.exe` + `.sha256` (уже делает CI) — допустимо для preview.
   - Лучше: zip с `CoreIDE-windows-x64.exe`, `README`/краткой инструкцией, `LICENSE`, `SHA256SUMS`.
   - Следующий уровень (не обязателен для preview): MSI/MSIX, подпись Authenticode.

5. **Публикация**
   - Создать тег `vX.Y.Z` на проверенном коммите.
   - Убедиться, что `release.yml` собрал Windows артефакт и приложил его к релизу.
   - В release notes указать: supported OS, known limitations, SHA256, SmartScreen/unsigned warning.

### Критерии готовности (Windows)
- CI green для `build-desktop (windows)`.
- Артефакт скачивается, hash совпадает.
- Smoke на чистой машине пройден.
- Release notes содержат известные ограничения.

---

## 4. Как довести до рабочего релиза: Linux

### Цель
Пользователь на x86_64 Linux скачивает бинарник, запускает (или распаковывает tarball) и выполняет базовый сценарий.

### Шаги
1. **Определить поддерживаемую базу**
   - Сейчас сборка на `ubuntu-latest` (GitHub runner). Это означает совместимость, близкую к актуальному Ubuntu; на старых distro возможны проблемы с glibc/зависимостями.
   - Зафиксировать в release notes: «проверено на Ubuntu XX.04 x86_64».

2. **Локальная предрелизная проверка (Linux)**
   - `cargo build --release --locked`.
   - `./target/release/coreide` на чистом окружении.
   - Smoke: open/save/search/tabs/command palette/settings, пути с пробелами/кириллицей.

3. **Проверить динамические зависимости**
   - Выполнить `ldd ./CoreIDE-linux-x64` (или target binary) в CI/локально и сохранить результат в логах релизной проверки.
   - Убедиться, что runtime-зависимости документированы (GTK3, xcb/xkbcommon и т.д. — для eframe/winit стек обычно нужны системные библиотеки).

4. **Упаковка**
   - Минимум: `tar.gz` с бинарником, LICENSE, README/quickstart, SHA256.
   - Предпочтительно для удобства: AppImage (или хотя бы tarball). `.deb` — опционально позже.
   - Текущий raw binary допустим для preview, но должен сопровождаться инструкцией `chmod +x`.

5. **Проверка на чистой системе**
   - Docker/VM с Ubuntu без Rust toolchain: скачать артефакт релиза, установить runtime deps (если нужны), запустить.
   - Это главный ручной gate для Linux.

### Критерии готовности (Linux)
- CI green для `build-desktop (linux)`.
- Бинарник запускается на заявленной Ubuntu-версии.
- Зависимости и команда запуска задокументированы.
- Hash совпадает.

---

## 5. Как довести до рабочего релиза: Android

Android в репозитории — companion для CorePair (не сама IDE). Релиз нужно разделять на debug (внутренний тест) и production (публикуемый).

### 5.1 Debug-релиз (быстрый рабочий вариант)

Цель: команда/тестеры могут установить APK и проверить связку с CorePair.

Шаги:
1. **Проверить сборку локально**
   - В `android/`: `gradle assembleDebug` (или через Android Studio). Для воспроизводимости лучше добавить Gradle wrapper в репозиторий (это изменение в репо, не делал здесь).
2. **Проверить на устройстве/эмуляторе (API 26+)**
   - Установка APK, запуск, экран подключения.
   - Сценарий: указать URL CorePair (`http://10.0.2.2:8787` для эмулятора или LAN IP), проверить `/health`.
   - Регистрация/логин (local/supabase режимы), pair code, список агентов.
3. **Явно пометить как debug**
   - В release notes: debug APK, без подписи release, `usesCleartextTraffic=true` для локальной разработки, не для production.

Готово, если: APK собирается в CI (`android.yml` и/или `release.yml`), устанавливается, базовый flow с CorePair проходит.

### 5.2 Release-сборка (для настоящей публикации)

Нужно выполнить до публичного Android-релиза (требует изменений в проекте/CI, здесь только план):

1. **Версионирование**
   - Ввести правило: `versionCode` монотонно увеличивается на каждый релиз; `versionName` синхронен с тегом.
   - В CI брать номер из тега/gradle property.

2. **Подпись**
   - Создать release keystore (хранить вне репо).
   - Добавить signing config через secrets (`ANDROID_KEYSTORE_*`, пароли, alias).
   - В CI собирать `assembleRelease` или `bundleRelease` (AAB предпочтителен для Play Store).

3. **Тип артефакта**
   - Для GitHub Releases: подписанный `release.apk` (+ SHA256).
   - Для Google Play: `AAB`.

4. **Hardening перед production**
   - Отключить/ограничить cleartext traffic (оставить только для debug build type или локального профиля).
   - Проверить backup rules / хранение токенов (сейчас есть security-риски — см. `docs/agent-reports/security.md`).
   - Включить minify/proguard для release после проверки.

5. **CI gates для Android release**
   - Отдельная job `build-android-release` по тегу `v*` (с secrets).
   - Не делать signing на pull_request.
   - Загружать подписанный APK/AAB как artifact и в GitHub Release.

### Критерии готовности (Android release)
- Подписанный APK/AAB собирается в CI по тегу.
- `versionCode` увеличен.
- Установка поверх предыдущей версии проходит (upgrade path).
- CorePair URL конфигурируется, базовые сценарии работают.
- Security-ограничения отражены в notes.

---

## 6. CorePair server и Mobile Web (обязательная часть проверки релиза)

Даже если релиз «про IDE», CorePair поставляется в том же репозитории и заявлен в README.

### Перед релизом проверить
- `cd corepair-server && cargo check` (CI gate).
- `cargo build --release --locked` (опционально как артефакт/проверка).
- Smoke: `/health`, `/version`, `/info`, `/mobile`, `/mcp` (`initialize`, `tools/list`, `tools/call ping`).
- Auth local mode: register/login/me/logout/refresh.
- Pairing: create/poll/confirm + agent visible.
- Если заявляется Supabase: login/register с реальными env (`SUPABASE_URL`, `SUPABASE_ANON_KEY`).

### Обязательно задокументировать в release notes
- Состояние in-memory.
- Local auth = dev stub.
- CORS permissive by default.
- WS stub (не realtime-продуктовая готовность).
- Ограничения безопасности (ссылка на `docs/agent-reports/security.md`).

---

## 7. Что проверить в CI

Ниже — целевая матрица. Отмечено, что уже есть и что стоит добавить.

### 7.1 Уже покрыто (текущее состояние)

| Проверка | Workflow / Job | Статус |
|---|---|---|
| Desktop release build Windows | `release.yml` / `build-desktop (windows)` | Есть |
| Desktop release build Linux | `release.yml` / `build-desktop (linux)` | Есть |
| Кэш Rust (`Swatinem/rust-cache`) | `release.yml` | Есть |
| Linux system deps install | `release.yml` | Есть |
| Проверка наличия бинарника + SHA256 | `release.yml` | Есть |
| Upload desktop artifacts | `release.yml` | Есть |
| Android debug APK build | `release.yml` / `build-android`, `android.yml` | Есть (debug only) |
| JDK/Gradle cache | `release.yml`, `android.yml` | Есть |
| APK existence + SHA256 | `release.yml`, `android.yml` | Есть |
| GitHub Release publish on tag | `release.yml` / `release` | Есть |
| Pages content sanity + deploy | `pages.yml` | Есть |
| Concurrency/timeouts/permissions | все workflows | В основном есть |

### 7.2 Нужно добавить/усилить (минимум для уверенного релиза)

| Приоритет | Проверка | Где | Зачем |
|---|---|---|---|
| P0 | `cargo fmt --check` (workspace + corepair-server) | новый `ci.yml` или в существующие | Единый стиль, ловит случайный мусор |
| P0 | `cargo clippy --all-targets --locked` (минимум без `-D warnings` сначала) | CI | Ловит реальные ошибки/регрессии |
| P0 | `cargo test --locked` для `coreide` и `corepair-server` | CI | Базовая регрессия (даже smoke/unit tests) |
| P0 | `cargo check --locked` для `corepair-server` в общем CI (не только release) | CI on PR/push | Сервер ломается незаметно (уже было по TEAM_NOTES) |
| P0 | Отдельный workflow на `pull_request`/`push` (не только tag) | `ci.yml` | Релизный workflow не должен быть первым местом, где видна поломка |
| P1 | Smoke-запуск бинарника (`--version`/headless check невозможен для GUI, но можно проверить `file`, `ldd`, запуск с таймаутом на Linux runner) | `release.yml` | Артефакт не только собрался, но и стартует |
| P1 | `ldd` (Linux) и список DLL/imports (Windows, опционально) в логах | `release.yml` | Диагностика runtime-зависимостей |
| P1 | Сборка CorePair server release binary (Linux/Windows) | `release.yml` (опционально) | Если сервер входит в релиз |
| P1 | Android lint (`lintDebug`) и unit tests (`testDebugUnitTest`) | `android.yml` | Ловит поломки companion до ручного теста |
| P1 | Проверка version/tag consistency | `release.yml` | Тег `v0.2.0` не должен выпускать бинарь с `0.1.0` внутри без осознанного решения |
| P1 | Проверка UTF-8/битых символов в ключевых docs (простая grep/encoding check) | `ci.yml` | README/HTML/docs уже ловили mojibake |
| P2 | `cargo deny`/`cargo audit` (или эквивалент) | CI | Зависимости/уязвимости |
| P2 | SBOM / provenance / attestations | release | Для зрелого релиза |
| P2 | Подписанный Android release (`bundleRelease`) по tag + secrets | `release.yml`/отдельный workflow | Production Android |

### 7.3 Что проверять вручную при каждом релизном теге (CI не заменяет)

- Установка/запуск скачанного артефакта на **чистой** Windows.
- Установка/запуск скачанного артефакта на **чистой** Ubuntu (заявленной версии).
- Установка APK на реальном Android/эмуляторе + подключение к реальному CorePair.
- Сквозной сценарий: CorePair запущен -> mobile web открывается -> login -> pair code -> агент виден.
- Просмотр release notes на GitHub: ссылки, кодировка, SHA256, список артефактов.

### 7.4 Конкретные проверки по существующим workflow

**`release.yml` (перед использованием как релизного gate):**
- [ ] Триггер по тегу `v*` создаёт релиз только при успешном `build-desktop`.
- [ ] Android failure не ломает desktop release (сейчас так и задумано) — подтвердить, что это осознанное решение.
- [ ] `softprops/action-gh-release` прикладывает все ожидаемые файлы; `fail_on_unmatched_files: false` не скрывает потерю desktop-артефактов.
- [ ] Имена артефактов стабильны и совпадают в upload/download/publish шагах.
- [ ] `generate_release_notes: true` не подменяет ручные known limitations (добавить шаблон/ручной блок).

**`android.yml`:**
- [ ] Запускается на `android/**` и на workflow dispatch.
- [ ] Есть проверка, что APK реально создан.
- [ ] (Рекомендация) добавить lint/test и cache/SDK setup reuse через reusable workflow.

**`pages.yml`:**
- [ ] Проверяет наличие `docs/index.html`.
- [ ] (Рекомендация) добавить проверку ключевых ассетов/ссылок (хотя бы `index.html`, `app.js`, `styles.css`, mockup файлы, отсутствие пустых файлов).

---

## 8. Риски, которые нужно честно указать в релизных заметках

- CoreIDE desktop — ранний MVP: возможны баги редактирования/UX, не все IDE-функции реализованы.
- CorePair — dev/MVP: данные in-memory, перезапуск очищает состояние.
- Local auth/pairing — не production security модель.
- Android companion — debug/preview, cleartext разрешён для локальной разработки.
- Linux бинарник может требовать системные runtime-библиотеки.
- Windows бинарник неподписан (возможен SmartScreen warning).

---

## 9. Go / No-Go (короткий)

### Go (preview release)
- [ ] Тег соответствует версии/намерению релиза.
- [ ] `release.yml` зелёный на теге.
- [ ] Desktop Windows + Linux артефакты скачиваются и запускаются.
- [ ] SHA256 совпадают.
- [ ] Ручной smoke desktop пройден (Windows обязательно, Linux обязательно).
- [ ] CorePair `/health` + базовый auth/pairing/MCP smoke пройден.
- [ ] Android debug APK устанавливается и подключается к CorePair (или явно помечен как unavailable в этом релизе).
- [ ] Release notes содержат known limitations и инструкции запуска.

### No-Go
- Не собирается desktop под одну из целевых ОС.
- Бинарник запускается только на машине разработчика.
- Потерян/не совпадает hash.
- Критический crash на open/save.
- Release notes скрывают security/storage ограничения CorePair.
- Публикуется Android "release" без подписи/без увеличения versionCode (для production-канала).

---

## 10. Практический порядок действий (рекомендуемый)

1. Добавить базовый CI на PR/push: fmt + clippy + check/test (desktop + corepair-server).
2. Прогнать ручной smoke по `docs/agent-reports/release.md` на Windows и Linux.
3. Подготовить release notes (включая ограничения и SHA256).
4. Поднять версии и создать тег `v0.1.0-preview.N` (или согласованный номер).
5. Дождаться `release.yml`, скачать артефакты, проверить hash и запуск на чистых машинах.
6. Опубликовать/подтвердить GitHub Release как pre-release.
7. Отдельно запланировать production-track: Android signing + CorePair persistence/auth hardening + desktop packaging.
