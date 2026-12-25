# r4-39 — QA-аудит (round 2, read-only)

Дата: 2026-12-25  
Роль: QA / факт-чек (код + команды). Код/доки не менялись; только этот отчёт.

## Область проверки

- Регрессии волн 1–3: `cargo check` (root), `cargo check` + `cargo test` (corepair-server), `cargo clippy --all-targets` (оба crate).
- P1 из `r4-18`: mobile web отправляет Authorization на защищённые маршруты; Android CorePairApi отправляет owner Bearer; покрытие тестами.
- «Стекло» реально видно: `src/main.rs` (glass helpers в topbar/sidebar/tabs) и `docs/index.html` (backdrop-filter/blur в hero/nav).
- Кодировка: U+FFFD = 0 по репо (кроме `target/`), mojibake-маркеры в UTF-8.
- Секреты в tracked files: `sb_secret_` / `sb_publishable_` / `ghp_` / пароли.
- Консистентность доков: `CHANGELOG.md`, `README.md`, `PRODUCT_SPEC.md`.
- Новые/изменённые файлы волн (тесты, workflows) — валидность.

## Фактические наблюдения (команды)

- `cargo check` (root, `D:\Users\wcnu8\Desktop\CoreIDE`): **PASS** (`Finished dev profile`, exit 0 по факту сборки; PowerShell обернул stderr cargo как NativeCommandError, но сборка завершилась успешно).
- `cargo check` (`corepair-server`): **PASS** (`Finished dev profile`).
- `cargo test` (`corepair-server`): **11 passed / 1 failed / 0 ignored** при первом прогоне (`api_integration`, 12 тестов). Падение: `not_found_returns_unified_json_error` — panic на строке `tests/api_integration.rs:60` (`server did not become ready at http://127.0.0.1:61188/health`), т.е. тестовый сервер не поднялся за 10s (флейк старта/порта), не assertion продукта.
- Повтор точечно: `cargo test --test api_integration not_found_returns_unified_json_error` → **PASS** (1 passed, 0 failed).
- `cargo clippy --all-targets` (root): **PASS, 2 warnings** (не ошибки):
  - `src/main.rs:1032` `clippy::collapsible_if` (можно схлопнуть вложенный `if`).
  - `src/main.rs:1829` `clippy::unnecessary_cast` (`spec.offset_y as i8`).
- `cargo clippy --all-targets` (`corepair-server`): **PASS, warnings не выведены** (`Finished dev profile`).
- YAML-парсинг workflows (`.github/workflows/*.yml`): **OK** для `android.yml`, `ci.yml`, `pages.yml`, `release.yml`.
- Git status (на момент аудита, чужие незакоммиченные изменения): `M .github/workflows/android.yml`, `M .github/workflows/release.yml`, `M README.md`, `M android/.../CorePairApp.kt`, `M android/.../Theme.kt`, `M corepair-server/src/routes/mcp.rs`, `M corepair-server/src/routes/ws.rs`, `M src/main.rs`, `?? docs/CHANGELOG.md`, `?? docs/agent-reports/r4-38-changelog.md`.

## P1 из r4-18 — статус по коду

Контекст P1 (`docs/agent-reports/r4-18-corepair-docs.md`): mobile web не слал owner token на confirm/list/revoke agents; Android `CorePairApi.listAgents()` вызывал `GET /api/v1/agents` без `Authorization`.

### Server-side защита (факт)

- `corepair-server/src/routes/pairing.rs:46` `confirm_pairing` → `require_owner_user(...)`.
- `corepair-server/src/routes/pairing.rs:98` `list_agents` → `require_owner_user(...)`.
- `corepair-server/src/routes/pairing.rs:108` `get_agent` → `require_owner_user(...)`.
- `corepair-server/src/routes/pairing.rs:121` `revoke_agent` → `require_owner_user(...)`.
- `corepair-server/src/routes/pairing.rs:138/155-167` `heartbeat_agent` требует Bearer token агента (`bearer_token` + `state.heartbeat_agent`).
- `corepair-server/src/routes/util.rs:52-113` `bearer_token` / `optional_bearer_token` валидируют `Authorization: Bearer <token>`.

### Mobile web (`corepair-server/static/mobile.html`) — факт

- Auth headers формируются централизованно: `authHeaders()` (стр. ~968-973) возвращает `Authorization: Bearer <token>` при наличии сессии; `hasSessionToken()` (975-977).
- Confirm: перед запросом проверка сессии (1510-1516), запрос `POST /api/v1/pair/confirm` включает `Authorization` через `Object.assign({ 'Content-Type': 'application/json' }, authHeaders())` (1521-1525).
- List agents: gate по токену (1642-1656), запрос `GET /api/v1/agents` с `headers: Object.assign({}, authHeaders())` (1658-1660).
- Revoke: gate по токену (1605-1609), запрос `DELETE /api/v1/agents/{id}` с `headers: Object.assign({}, authHeaders())` (1615-1618).
- Обработка auth-ошибок на клиенте есть (`isAuthError`, 979-984; сообщения 990-993).

Вывод по mobile web: **P1 закрыт** для confirm/list/revoke (owner token реально прикладывается; без сессии UI блокирует действие).

### Android (`android/app/src/main/java/com/coreide/corepair/data/CorePairApi.kt`) — факт

- `listAgents(serverUrl, token = SessionStore.lastKnownToken())` (стр. 110-131) берёт bearer через `requireToken(token)` и отправляет `.header("Authorization", "Bearer $bearer")` на `GET /api/v1/agents`.
- `me(...)` (73-87) и `logout(...)` (89-102) также отправляют Bearer.
- `requireToken` (172-183) даёт fail-fast `UNAUTHORIZED` с `requiresReauth=true` при пустом токене.
- `createPairCode` / `pollPairStatus` не шлют owner Bearer (device bootstrap/poll) — соответствует текущему контракту сервера (эти endpoints не требуют owner auth в `pairing.rs`).

Вывод по Android: **P1 закрыт** для `listAgents` (и auth-защищённых me/logout). Confirm/revoke в Android клиенте не реализованы методами API (не регрессия P1, но функциональный gap).

### Тесты, фиксирующие защиту (server)

`corepair-server/tests/api_integration.rs`:
- `protected_endpoints_reject_missing_or_invalid_bearer` (302-421): проверяет 401 + unified error для `GET /api/v1/agents` (missing/invalid/malformed), `GET /api/v1/agents/{id}` missing, `DELETE /api/v1/agents/{id}` missing, `POST /api/v1/pair/confirm` missing/invalid, `POST /api/v1/agents/heartbeat` missing/invalid agent token, `GET /api/v1/auth/me` missing.
- Также есть happy-path auth flow `register_login_and_access_protected_flow_local_mode` (присутствует в наборе тестов; в прогоне passed).

Ограничение: автоматические тесты фиксируют **server-side контракт**; нет автотеста, который поднимает mobile.html в браузере или запускает Android instrumentation для проверки заголовка. Это проверено код-ревью.

## «Стекло» (glass) — где реально есть / где нет

### Desktop (`src/main.rs` + `src/theme.rs`)

Хелперы/примитивы реально определены и используются:
- `src/main.rs:2270` `shadow_from_spec`, `2279` `glass_shadow`, `2284` `glass_frame`, `2305` `paint_glass_sheen`.
- `src/theme.rs` содержит `GlassKind/ShadowKind/interactive_stroke/glass_fill/glass_gradient/shadow_spec` (напр. 913+ `glass_fill`, 943+ `shadow_spec`, 961+ `interactive_stroke`, 1015 `GlassKind`, 1041 `ShadowKind`).

Фактическое применение в UI:
- **Top bar / верхняя панель:** `glass_frame(...GlassKind::Panel...)` (1192), `paint_glass_sheen` (1238), стеклянные кнопки/настройки/аккаунт (1229-1230 открывают панели; кнопки используют material/glass стили).
- **Status bar:** `glass_frame` (1244), `paint_glass_sheen` (1281).
- **Sidebar / левая панель:** `SidePanel::left("sidebar")` (1408) с `glass_frame` (1412) и `paint_glass_sheen` (1432); frame в стиле панели (1289 в другом месте тоже panel glass).
- **Tabs:** `draw_tabs` (1735+) использует `glass_shadow` (1751), `paint_glass_sheen` (1772), активный glow/stroke; кнопка `+` новой вкладки использует `t.glass_fill(GlassKind::Panel)` + `interactive_stroke` (1807-1809).
- **Глобально:** `apply_visual_tuning` задаёт `window_fill = t.glass_fill(GlassKind::Panel)`, window/popup stroke/shadow через glass/interactive tokens (2381-2390+).

Где стекла нет/не подтверждено как «glass-эффект»:
- Контент редактора/текстовая область и терминальный вывод — функциональные области, не оформлены как отдельные glass surfaces (кроме рамок/панелей вокруг).
- Нет blur/backdrop на уровне нативного окна (egui/eframe ограничение); «стекло» реализовано визуальными токенами (fill/stroke/shadow/sheen), а не реальным blur фона ОС.

### Сайт (`docs/index.html`)

Backdrop-filter/blur присутствуют (факты по строкам):
- Sticky nav/header: `backdrop-filter:saturate(190%) blur(30px)` (стр. 88) + `-webkit-...`.
- Fallback: `@supports not ((backdrop-filter: blur(1px)))` отключает blur (90-92).
- `.btn-secondary`: blur (130). `.status-line`: blur (142). `.mockup-top`: blur (153). `.doc-list`: blur (218).
- Hero visual/background: декоративные `blur(...)` blobs/shards (61, 136, 140) и glass-подложка `.hero-copy` (134, glass gradient/border/shadow; blur в media <=760px: 285).
- Карточки/панели (`.card`, `.mockup`, `.doc-list`, `.note`, `.meta-row li`, `.eyebrow`) оформлены glass-градиентами/границами/тенями.

Где стекла нет/слабо выражено:
- Основной body-фон — градиент/aurora, не glass-сurface.
- На малых экранах blur уменьшается (285: blur(16px)), на очень малых декоративные эффекты упрощаются (media rules).

## Кодировка / mojibake

Скан Python (UTF-8 decode, `errors='replace'`, исключая `target/` и `.git`):
- **U+FFFD:** `FFFD_COUNT_FILES=1` → `docs/agent-reports/r4-29-android-screens-pass2.md` (1 символ). Контекст: строка вида `Проверка на mojibake-маркеры (`[U+FFFD]/Ð/Ñ`): 0 совпадений.` (внутри backticks стоит U+FFFD).
- **Mojibake-маркеры (типичные `Рџ/Р°/С...` и др. последовательности):** найдены в 4 файлах: `Cargo.toml`, `docs/mockup.html`, `corepair-server/static/mobile.html`, `docs/agent-reports/r4-20-qa-audit.md`. Примеры контекста: `Cargo.toml` description = `CoreIDE ? ??????? ?????????? ...` (битый текст); `docs/mockup.html`/`mobile.html` содержат `??????`/битые кириллические строки; `r4-20` содержит `?? _tmp_footer.html` и т.п.
- Визуально битая кириллица также присутствует в `README.md`, `docs/CHANGELOG.md`, `docs/PRODUCT_SPEC.md`, Android строках/комментариях (`CorePairApi.kt`, `CorePairViewModel` и др.) — это согласуется с уже известной проблемой кодировки, но мой быстрый маркерный скан не покрывает все формы (он поймал 4 файла по выбранным последовательностям; фактически повреждений больше).

Итог по критерию: **U+FFFD = 0 не выполнено** (1 файл). **Mojibake/битая кодировка присутствует**.

## Секреты (tracked)

`git grep` по tracked files:
- `sb_secret_` / `sb_publishable_` / `ghp_` / `AKIA`: совпадения только в документации/отчётах как **имена паттернов** (`docs/agent-reports/r4-20-qa-audit.md:92`, `docs/agent-reports/r4-27-ci-gates.md:27`). Реальных значений не найдено.
- `password`: только поля/параметры/валидация/тексты ошибок в коде и README (нормально для auth-флоу). Секретных значений/паролей не обнаружено.

## Консистентность доков

- `docs/CHANGELOG.md`: **есть** (новый, untracked). Но содержимое сильно повреждено кодировкой (mojibake), читать/проверять смысл невозможно надежно.
- `README.md`: изменён (git status), но также повреждён кодировкой (видны `Рџ/С...` последовательности, битый русский текст). По структуре упоминает Desktop/CorePair/Android/docs/workflows — это не противоречит фактическому составу репо.
- `docs/PRODUCT_SPEC.md`: существует, но также повреждён кодировкой (моё чтение показало mojibake). Проверка смысловой консистентности статусов функций с README/CHANGELOG **невозможна достоверно** из-за повреждённого текста.
- Противоречие факту: `CHANGELOG` заявляет "Unreleased/0.1.0" и детальный статус, но из-за mojibake документ не пригоден как пользовательский источник истины.

## Новые/изменённые артефакты волн (валидность)

- `corepair-server/tests/api_integration.rs` — присутствует, компилируется, 11/12 тестов прошли в полном прогоне, 1 флейк старта сервера подтверждён повторным PASS.
- `.github/workflows/ci.yml` — существует; YAML валиден.
- `.github/workflows/release.yml`, `.github/workflows/android.yml` — изменены (чужие изменения), YAML валиден.
- `docs/CHANGELOG.md` — новый, но encoding битый (P1 для документации).
- `docs/agent-reports/r4-38-changelog.md` — новый отчёт (не аудировался по содержанию глубоко, но файл присутствует).

## Находки (P1/P2/P3)

### P1
1. **Кодировка user-facing/репо docs повреждена (mojibake), критерий U+FFFD=0 не выполнен.**  
   Evidence: `docs/agent-reports/r4-29-android-screens-pass2.md` содержит 1 U+FFFD; mojibake-маркеры обнаружены минимум в `Cargo.toml`, `docs/mockup.html`, `corepair-server/static/mobile.html`, `docs/agent-reports/r4-20-qa-audit.md`; `README.md`, `docs/CHANGELOG.md`, `docs/PRODUCT_SPEC.md` визуально нечитаемы (битая кириллица). Это блокирует достоверную проверку консистентности доков.

### P2
2. **Флейковый интеграционный тест `not_found_returns_unified_json_error` (startup timeout).**  
   Evidence: полный прогон `cargo test` (corepair-server) — FAIL 11/12: panic `tests/api_integration.rs:60` "server did not become ready at http://127.0.0.1:61188/health"; повтор того же теста — PASS. Причина вероятно в тайминге/загрузке при параллельном запуске тестов, но для CI это нестабильность.
3. **Clippy warnings в desktop crate (2 warning).**  
   Evidence: `src/main.rs:1032` `clippy::collapsible_if`; `src/main.rs:1829` `clippy::unnecessary_cast`.
4. **Android auth-fix покрыт только server-side тестами; нет клиентского автотеста на заголовок Authorization.**  
   Evidence: серверные тесты проверяют 401-контракт (`api_integration.rs:302-421`); Android fix подтверждён код-ревью (`CorePairApi.kt:110-131`, `requireToken`), но instrumentation/unit теста на отправку Bearer нет.

### P3
5. **Mobile web содержит пользовательский текст с битой кодировкой.**  
   Evidence: `corepair-server/static/mobile.html` — mojibake-маркеры; UI-строки в интерфейсе потенциально отображаются некорректно.
6. **Cargo.toml description повреждён кодировкой.**  
   Evidence: `Cargo.toml` description содержит `CoreIDE ? ??????? ...` (mojibake).
7. **В Android коде есть битые русские строки/комментарии (encoding drift).**  
   Evidence: `CorePairApi.kt` содержит строки вида `[U+FFFD][U+FFFD][U+FFFD][U+FFFD][U+FFFD][U+FFFD] ...` в сообщениях/комментариях (видно при чтении файла); риск для UX-сообщений.

## Итоговая таблица — что осталось до идеала

| Область | Текущее состояние (факт) | Что осталось до идеала (следующая волна) | Приоритет |
|---|---|---|---|
| Кодировка/доки | U+FFFD=1 (`r4-29` отчёт), mojibake в нескольких docs/README/CHANGELOG/PRODUCT_SPEC/Cargo.toml/mobile.html | Нормализовать UTF-8 во всех user-facing и ключевых docs/метаданных; убрать U+FFFD; добавить проверку encoding в CI (fail on U+FFFD/mojibake markers) | P1 |
| CorePair P1 auth (r4-18) | Закрыт по коду: server требует owner/agent bearer; mobile.html шлёт Bearer на confirm/list/revoke; Android listAgents шлёт Bearer | Добавить клиентские тесты/контрактные проверки (Android unit/mockwebserver для Authorization header; smoke для mobile web) | P2 |
| Тесты corepair-server | 12 тестов есть; 11/12 стабильно зелёные, 1 флейк старта | Устранить флейк: увеличить/адаптировать readiness wait или диагностировать причину старта; прогонять в CI | P2 |
| Clippy desktop | 2 warnings (`collapsible_if`, `unnecessary_cast`) | Починить warnings, включить `-D warnings` gate (после очистки) | P2 |
| Glass UX (desktop) | Glass helpers применены в topbar/status/sidebar/tabs/dialogs; глобальные visual tokens настроены | Довести единообразие на все поверхности (editor/output/problem panels), проверить контраст/читаемость в light/dark и на малых DPI | P2 |
| Glass UX (site) | Blur/backdrop есть в nav/hero/cards/mockup/doc-list; есть fallback | Проверить визуально на реальных браузерах/мобильных; убедиться, что текст читаем поверх стекла и fallback не ломает layout | P3 |
| Android UX/контракт | Есть bearer для me/logout/listAgents; нет confirm/revoke API методов | При необходимости добавить owner-protected confirm/revoke в клиент + UI/VM, с явной передачей token | P3 |
| Док-консистентность | CHANGELOG/README/PRODUCT_SPEC существуют, но часть повреждена кодировкой | После фикса кодировки сверить статусы (что реально shipped/MVP/stub) и убрать противоречия | P1 |
| CI/gates | CI workflow есть, YAML валиден; release/android workflows менялись | Зафиксировать gates: fmt/check/clippy/test + encoding scan + (опц.) secret scan; убедиться, что флейки не ломают PR | P2 |

## Ограничения аудита

- Не запускал Android Gradle сборку (в задаче указано отсутствие gradle/не требуется тут) — Android проверен код-ревью.
- Не делал runtime UI smoke desktop/mobile в браузере/эмуляторе; стекло и mobile auth проверены по исходникам.
- Не менял код/доки (кроме этого отчёта), не делал git commit.
