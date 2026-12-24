# R3F — Чеклист запуска / публикации (CoreIDE)

**Дата:** 2026-12-24  
**Статус:** рабочий чеклист (pre-release / release)  
**Область:** CoreIDE desktop (Rust/eframe), CorePair server (Rust/axum), mobile web (`/mobile`), Android companion (`android/`), docs/site (`docs/`, `README.md`), CI (`.github/workflows/`)

## Как пользоваться

- Этот чеклист фиксирует минимальный и рекомендуемый объём проверок перед публикацией релиза/превью.
- Отмечайте пункты как `[x]` только после фактической проверки (не «должно работать»).
- Если пункт не применим к конкретному релизу, помечайте как `N/A` и указывайте причину в заметке.
- Не публиковать релиз при незакрытых P0 (crash, потеря данных, утечка секретов, неработающий базовый сценарий установки/запуска).

## 0) Область релиза (сначала определить)

- [ ] Зафиксирован тип публикации: `internal preview` / `pre-release` / `stable`.
- [ ] Зафиксирован скоуп: desktop / CorePair / mobile web / Android / docs-site (что входит в релиз).
- [ ] Назначен ответственный за go/no-go и окно публикации.
- [ ] Для каждого компонента указано состояние: `ready` / `beta` / `stub` / `not included`.
- [ ] В релизных материалах нет обещаний функций, которых нет в коде (LSP/debugger/plugin marketplace/production-hardening и т.п.).

## 1) Репозиторий и артефакты подготовки

- [ ] Рабочее дерево проверено: нет случайных файлов, временных дампов, локальных секретов, лишних бинарников.
- [ ] `README.md`, `docs/index.html`, `docs/PRODUCT_SPEC.md`, `docs/ARCHITECTURE.md`, `docs/COREPAIR.md` не противоречат фактическому состоянию.
- [ ] Актуальные ограничения MVP явно указаны (in-memory состояние CorePair, local-auth только для dev, WS stub, Android companion = companion, а не полная IDE).
- [ ] Лицензия и атрибуции на месте (`LICENSE`, сторонние ассеты/шрифты при наличии).
- [ ] Скриншоты/превью (если публикуются) соответствуют текущему UI и не содержат чувствительных данных.

## 2) Версии, changelog, release notes

- [ ] Версия определена для релиза (тег `vX.Y.Z` / `vX.Y.Z-rc.N` согласован с планом).
- [ ] Проверена версия в `Cargo.toml` (workspace/package) и принято решение: обновлять/не обновлять в этом релизе (зафиксировано).
- [ ] Проверена версия `corepair-server/Cargo.toml` (если публикуется/маркируется отдельно) — решение зафиксировано.
- [ ] Проверена версия Android (`android/app/build.gradle.kts`: `versionName` / `versionCode`) при включении Android в релиз.
- [ ] Подготовлен changelog/release notes по факту изменений (Added/Changed/Fixed/Known limitations/Security).
- [ ] В release notes указаны: supported platforms, known limitations, шаги быстрой проверки, ссылка на docs.
- [ ] Для pre-release явно помечен статус preview/beta и границы поддержки.

## 3) Конфигурация и безопасность (перед сборкой/публикацией)

- [ ] В репозитории нет секретов: Supabase keys/service role, токены, пароли, приватные URL с кредами.
- [ ] `.env` / локальные конфиги не попадают в артефакты релиза и в документацию как реальные значения.
- [ ] `corepair-server/.env.example` соответствует реальным env vars (включая auth/CORS/pairing настройки).
- [ ] Режимы auth описаны корректно: `local` (dev/in-memory) и `supabase` (JWT через GoTrue/JWKS).
- [ ] Для публичного демо/инстанса принято решение по CORS (`COREPAIR_CORS_ORIGINS` не `*` без необходимости).
- [ ] Если включён local auth на публичном окружении — это осознанно задокументировано как риск (лучше: отключить).
- [ ] Логи/скриншоты/демо-данные не содержат персональных данных и access/refresh токенов.

## 4) Сборка и quality gates

### 4.1 Desktop / Rust workspace
- [ ] `cargo fmt --check` (workspace) проходит.
- [ ] `cargo check --workspace` проходит.
- [ ] `cargo test --workspace` проходит (или зафиксированы известные исключения/отсутствие тестов).
- [ ] `cargo build --release -p coreide` проходит локально или в CI.
- [ ] `cargo build --release -p corepair-server` проходит локально или в CI.

### 4.2 Android (если входит в релиз)
- [ ] JDK/Android SDK доступны в среде сборки (локально или CI).
- [ ] Debug APK собирается (`:app:assembleDebug`) или CI workflow `Android CI` зелёный.
- [ ] APK артефакт присутствует и открывается/устанавливается на тестовом устройстве/эмуляторе.

### 4.3 CI / Workflows
- [ ] Workflow `release.yml` зелёный для целевого коммита/тега (или dry-run запуск проверен).
- [ ] Workflow `android.yml` зелёный (если Android включён).
- [ ] Workflow `pages.yml` зелёный (если публикуется docs/site).
- [ ] Артефакты CI имеют ожидаемые имена: `CoreIDE-windows-x64.exe`, `CoreIDE-linux-x64`, `CoreIDE-android-debug.apk` (если применимо).
- [ ] `if-no-files-found`/проверки наличия бинарников не маскируют проблему сборки.

## 5) Smoke-тесты (минимум перед публикацией)

### 5.1 Desktop (Windows)
- [ ] Приложение запускается без crash на чистом запуске.
- [ ] Открывается папка/файл, дерево файлов отображается, файл читается.
- [ ] Редактирование, сохранение (`Ctrl+S`), dirty-state и переоткрытие работают.
- [ ] Базовые hotkeys работают (по крайней мере `Ctrl+P`, `Ctrl+S`, `Ctrl+F`, `Ctrl+,`).
- [ ] Поиск/замена и command palette открываются и выполняют базовые действия.
- [ ] Переключение темы/настроек не ломает UI и не вызывает panic.

### 5.2 Desktop (Linux, минимум CI-артефакт)
- [ ] Release бинарник запускается на целевой системе/контейнере (или проверен smoke в CI-среде).
- [ ] Базовый сценарий open/edit/save подтверждён (хотя бы на одной машине).

### 5.3 CorePair server
- [ ] Сервер стартует с дефолтными настройками (`cargo run` в `corepair-server/`).
- [ ] `GET /health` возвращает `ok: true`.
- [ ] `GET /version` и `GET /info` возвращают ожидаемые поля.
- [ ] `GET /mobile` отдаёт mobile web страницу.
- [ ] CORS/headers не блокируют штатный same-origin mobile web сценарий.

### 5.4 CorePair auth + pairing + agents (local mode)
- [ ] `POST /api/v1/auth/register` и `POST /api/v1/auth/login` работают (local mode).
- [ ] `GET /api/v1/auth/me` работает с валидным токеном и отклоняет невалидный.
- [ ] Device-code flow работает end-to-end: `POST /api/v1/pair/device-code` -> `POST /api/v1/pair/confirm` -> `GET /api/v1/pair/poll`.
- [ ] `GET /api/v1/agents` возвращает подтверждённого агента после pairing.
- [ ] Повторное использование/истечение кода обрабатывается корректно (ошибка, а не silent-success).

### 5.5 MCP
- [ ] `initialize` по `POST /mcp` отвечает корректно.
- [ ] `tools/list` возвращает ожидаемый набор инструментов.
- [ ] Минимум один tool call выполнен успешно (например `server_status` / `get_agent` при наличии данных).
- [ ] Ошибки MCP возвращаются в ожидаемом формате (без утечки внутренних деталей/секретов).

### 5.6 Mobile web (`/mobile`)
- [ ] Страница открывается с запущенного CorePair server.
- [ ] Проверка здоровья/инфо работает.
- [ ] Auth (login/register) работает в выбранном режиме.
- [ ] Pairing и список агентов работают.
- [ ] MCP tools list/call выполняются из UI.

### 5.7 Android companion (если включён)
- [ ] Приложение собирается и запускается.
- [ ] Экран Connect: проверка `/health` проходит на эмуляторе (`10.0.2.2:8787`) или на LAN URL.
- [ ] Login/Register/Me/Logout проходят против выбранного backend.
- [ ] Pairing code создаётся и подтверждается (через UI/API flow).
- [ ] Agents screen получает список агентов без crash.

## 6) Docs / сайт / публикационные материалы

- [ ] `README.md` содержит актуальные команды запуска, ссылки на docs и честный статус компонентов.
- [ ] `docs/index.html` (сайт/лендинг) открывается локально и содержит корректные ссылки/CTA.
- [ ] Текст на сайте/README не противоречит release notes (особенно по платформам и ограничениям).
- [ ] Ссылки на GitHub/Issues/Releases/Docs проверены.
- [ ] Инструкции по Supabase auth проверены на соответствие env vars и фактическому коду.

## 7) Релизные артефакты и публикация

- [ ] Собраны артефакты для заявленных платформ (Windows/Linux/Android по скоупу).
- [ ] Имена файлов и структура релиза понятны пользователю.
- [ ] Контрольные суммы (SHA256) подготовлены (если публикация внешняя).
- [ ] Подписи/нотаризация выполнены (если применимо к платформе и процессу) или явно отмечено отсутствие.
- [ ] Release notes вставлены в GitHub Release / страницу публикации.
- [ ] Артефакты загружены, ссылки скачивания проверены вручную.
- [ ] Тег/версия в релизе совпадают с фактически опубликованными бинарниками.

## 8) Post-publish (сразу после публикации)

- [ ] Smoke-проверка скачанного артефакта (не из локальной сборочной папки).
- [ ] Проверены ссылки в README/сайте на релиз и документацию.
- [ ] Создан/обновлён список known issues для первого фидбэка.
- [ ] Определён канал сбора обратной связи (GitHub Issues/Discussions) и шаблон минимального репорта.
- [ ] Зафиксированы метрики/сигналы успеха релиза (установки, crash reports, первые issue).

## 9) Go / No-Go

**GO, если:**
- [ ] Все P0 smoke-сценарии пройдены для заявленного скоупа.
- [ ] Критичные ограничения честно задокументированы.
- [ ] Артефакты и инструкции воспроизводимы.

**NO-GO, если:**
- [ ] Есть crash/data loss/утечка секретов.
- [ ] Не работает установка/запуск на заявленной платформе.
- [ ] Release notes обещают то, что не подтверждено проверкой.

## Быстрый набор команд (локальная проверка)

```bash
# Desktop / workspace
cargo fmt --check
cargo check --workspace
cargo test --workspace
cargo build --release -p coreide

# CorePair
cd corepair-server
cargo check
cargo run
# в другом терминале:
# curl http://127.0.0.1:8787/health
# curl http://127.0.0.1:8787/info
```

```bash
# Android (если есть Gradle wrapper/локальный Gradle)
cd android
gradle :app:assembleDebug
```

## TEAM_NOTES

- Этот чеклист ориентирован на реальное состояние репозитория: desktop CoreIDE + CorePair MVP + mobile web + Android companion + docs/site.
- Перед публикацией обязательно разделять «готово» и «MVP/stub»: особенно CorePair in-memory state, local auth (dev), WS stub, отсутствие production-hardening.
- Если в релиз не входит Android или Supabase-mode, соответствующие пункты помечать `N/A` с причиной, а не удалять.
- Для публичного preview лучше публиковать ограниченный скоуп (desktop + docs + опционально CorePair demo) с прозрачными known limitations.
