# Аудит производительности CoreIDE

Дата: 2026-12-22 (локальный аудит по исходникам репозитория)  
Область: `IDE (eframe/egui)`, `corepair-server`, `web/docs + mobile web`, `Android companion`, `CI`.

> Ограничение: код не менялся, анализ выполнен статически по текущим файлам. Точки ниже привязаны к конкретным местам в коде.

## Краткий итог

- **IDE:** базовая оптимизация уже есть (кэш подсветки/номеров строк, debounce сохранения настроек, упрощённый режим для больших файлов). Главные риски — полная пересборка подсветки при каждом редактировании, синхронный файловый I/O в UI-потоке и несколько O(n) операций на пользовательских действиях.
- **CorePair server:** простой in-memory MVP на `tokio + axum`, но состояние защищено одним `RwLock<InnerState>`; часть read-операций берёт write-lock из-за «ленивой» очистки/обновления статусов. Для MVP ок, для роста — узкое место.
- **Web:** landing (`docs/index.html`) статический и лёгкий, но есть внешние шрифты и тяжёлые blur/градиенты. Mobile web (`corepair-server/static/mobile.html`) делает несколько запросов на старте и имеет автообновление агентов каждые 5 сек без паузы при скрытой вкладке.
- **Android:** архитектура простая (один `OkHttpClient`, `StateFlow`), но release-сборка не минифицируется, нет явных timeout/кэша/пагинации, сетевые ошибки не имеют backoff.
- **CI:** кэширование Rust/Gradle уже настроено, есть таймауты и concurrency. Основные потери — повторная установка Android SDK packages, дублирование Android-сборки в двух workflow, отсутствие отдельного быстрого quality-gate.

---

## 1) IDE (eframe/egui) — `src/main.rs`, `Cargo.toml`

### Наблюдения (факты)

- Рендер/обновление идёт в `eframe::App::update` (каждый кадр UI): обработка горячих клавиш, отрисовка панелей, редактора, палитры, затем `persist_settings(false)` (`src/main.rs`, ~607-1065).
- Стиль применяется только при изменении ключа `(font_size, dark_mode, seed_color)` — это хорошо, нет пересборки стиля каждый кадр (`~613-619`).
- Подсветка синтаксиса кэшируется по `revision/language/dark_mode/font_size/text_len/plain` (`~940-969`). Но кэш инвалидируется на любое изменение текста (`tab.bump_revision()` при edit/tab insert), после чего вызывается полная пересборка `build_highlight_job(...)` для всего файла (`~970-1015`, `~1368-1418`).
- Для больших файлов есть предохранитель: `MAX_HIGHLIGHT_BYTES = 200_000`, `MAX_HIGHLIGHT_LINES = 4_000`; при превышении используется упрощённый plain-text layout (`~924-939`, `~970-976`).
- Номера строк кэшируются, но при изменении числа строк строка номеров собирается заново целиком (`~939-959`).
- Поиск совпадений (`recompute_find_matches`) проходит по всему тексту в нижнем регистре и собирает все индексы в `Vec`; при открытом Find и редактировании файла < 120k пересчёт запускается на каждое изменение (`~534-556`, `~1038-1048`).
- Переход к совпадению/вставка таба используют преобразования char/byte индексов через линейные проходы (`cursor_line_col`, `byte_to_char_index`, `char_to_byte_index`, `~1441-1471`).
- Файловые операции выполняются синхронно в UI-потоке: чтение файла при открытии (`EditorTab::from_path` -> `fs::read_to_string`), запись при сохранении, чтение директории в проводнике (`~137-169`, `~342-420`, `~1114-1138`).
- При старте приложение синхронно читает настройки и пробует открыть `README.md` и до 3 recent-файлов (`~229-296`).
- Explorer обновляется не каждый кадр, а по таймеру `EXPLORER_REFRESH_SECS = 5` или вручную; список ограничен 250 элементами (`~1106-1143`). Это разумный компромисс.
- Логи действий ограничены `MAX_LOG_LINES = 200`, но очистка делает `drain(0..drop_n)` (сдвиг вектора) (`~309-318`).
- Зависимости подсветки (`syntect` с `default-fancy`) тянут дополнительный стек; профиль release только `opt-level = 2` без LTO/codegen-units настроек (`Cargo.toml`).

### Риски/узкие места

1. **P1 — Полный rehighlight на каждый keystroke** (основной CPU-риск в редакторе).
   - Симптом: рост задержки ввода на средних/больших файлах (до порога 200KB/4000 строк).
   - Причина: инвалидация кэша по `revision` и полный проход `syntect` по всему тексту.
2. **P1 — Синхронный disk I/O в UI-потоке**.
   - Симптом: микрофризы при open/save/refresh explorer/старте (особенно на HDD/сетевых путях/больших файлах).
3. **P2 — Поиск пересчитывается по всему файлу при вводе** (когда Find открыт).
   - Симптом: лаги при наборе в больших документах.
4. **P2 — Линейные конвертации индексов/скан курсора**.
   - Обычно незаметно, но на очень больших файлах операции `char<->byte` и подсчёт line/col становятся заметными.
5. **P3 — Лишние аллокации в UI**.
   - Клонирование `LayoutJob` при отрисовке, пересборка строки номеров, `drain` логов.

### Рекомендации (без изменения кода сейчас)

- **Быстрый эффект:** incremental/ленивая подсветка (по видимому диапазону или по изменённым строкам), debounce rehighlight при наборе.
- **Быстрый эффект:** вынести файловый I/O и скан директорий в фоновые задачи/поток, в UI показывать состояние загрузки.
- **Поиск:** пересчитывать матч в фоне / по таймеру; для больших файлов — ограничить количество матчей или искать инкрементально.
- **Индексы:** хранить line-index (offsets строк) для быстрого `line/col <-> char/byte`.
- **Сборка:** проверить профиль `release` (LTO thin, `codegen-units=1`, `panic=abort` где допустимо) и измерить размер/старт.

---

## 2) CorePair Server — `corepair-server/src/*`

### Наблюдения (факты)

- Стек: `axum + tokio`, один процесс, состояние в памяти (`Arc<RwLock<InnerState>>`) (`state.rs`).
- HTTP/WS роуты собраны в одном роутере; CORS настраивается через env `COREPAIR_CORS_ORIGINS`, по умолчанию permissive (`main.rs`, `routes/mod.rs`).
- Очистка протухших device-code и обновление online/offline статусов агентов выполняются лениво внутри операций (`cleanup_expired_codes`, `refresh_agent_online_flags`) (`state.rs`).
- `list_agents()` / `get_agent()` / `stats()` берут **write lock**, потому что внутри вызывают refresh/cleanup (мутация состояния) (`state.rs` ~370-430).
- `stats()` вызывается из `/info` (`routes/health.rs`), то есть информационный endpoint конкурирует за write-lock с другими запросами.
- Очистка кодов — линейный проход по `HashMap` pending codes; генерация user_code — до 20 попыток с UUID (`state.rs`).
- MCP: `tools/list` собирает JSON-структуру заново на каждый запрос; `tools/call` работает через `match` и обращается к state (`routes/mcp.rs`).
- Ограничений на размер тела/ratelimit/timeout на уровне приложения не видно (только дефолты axum/tower/hyper).
- Логирование через `tracing` с фильтром `info` по умолчанию (`main.rs`).

### Риски/узкие места

1. **P1 — Глобальный lock + write-lock на read-пути**.
   - Симптом: рост latency при параллельных запросах (`/api/v1/agents`, `/info`, heartbeat/poll).
   - Причина: один `RwLock` на всё состояние и мутации во время «чтений».
2. **P2 — Отсутствие фонового housekeeping**.
   - Симптом: периодические «пики» latency на запросе, который первым сделал cleanup.
3. **P2 — Нет лимитов входа (body size/rate limit/timeouts)**.
   - Симптом: уязвимость к нагрузочным всплескам и лишнему расходу CPU/памяти (даже в MVP LAN-сценарии).
4. **P3 — Лишние аллокации в MCP/JSON**.
   - Небольшой эффект, но на частых вызовах `tools/list`/`server_status` это постоянная работа GC/allocator'у.

### Рекомендации (без изменения кода сейчас)

- Разделить состояние на домены (sessions/codes/agents) или перейти на `DashMap`/sharded locks; read-path не должен требовать write-lock.
- Вынести cleanup в фоновой `tokio::task` с интервалом.
- Добавить лимиты (`tower_http::limit`, timeout layer, rate limit) и ограничение размера JSON body.
- Для `/info` и MCP `server_status` кэшировать агрегированную статистику на короткий TTL (например 1-2 сек).
- Зафиксировать SLO для MVP (p95 latency на `/health`, `/api/v1/agents`, `/mcp ping`) и замерить под нагрузкой.

---

## 3) Web / Mobile Web

### 3.1 Landing (`docs/index.html`)

### Наблюдения

- Статическая страница, контент преимущественно в HTML/CSS; JS небольшой (reveal-анимация в конце файла, ~`docs/index.html:615-634`).
- Подключаются внешние шрифты Google Fonts (Inter, JetBrains Mono) (`~29-41`) — сетевой запрос и потенциальная задержка first render на медленной сети.
- Много визуальных эффектов: большие blur/backdrop-filter, градиенты, тени, fixed background (`.bg::before`, `.glass`, `.feature`, `.phone`, etc.). Это GPU/композитинг-нагрузка, особенно на мобильных.
- Изображения/иконки в основном локальные SVG/inline — плюс для загрузки.

### Риски

- **P2:** LCP/рендер задерживаются из-за web fonts и тяжёлых эффектов на слабых устройствах.
- **P3:** повышенный расход батареи/GPU на мобильных из-за постоянных blur-слоёв.

### Рекомендации

- Добавить `preconnect` к fonts.gstatic.com, использовать `font-display: swap` (или self-host WOFF2).
- Для `prefers-reduced-motion`/mobile уменьшать blur/shadow.
- Прогнать Lighthouse (Mobile/Desktop) и WebPageTest; зафиксировать LCP/CLS/INP baseline.

### 3.2 Mobile web панель (`corepair-server/static/mobile.html`)

### Наблюдения

- При инициализации выполняются проверки/загрузки (`checkHealth`, `checkVersion`, `loadAuthConfig`, `loadAgents`) (`~1848-1860`) — несколько сетевых запросов подряд/параллельно при открытии страницы.
- Автообновление агентов: `setInterval` каждые 5000 мс (`~1642`) без проверки видимости вкладки и без остановки при ошибках/уходе со страницы.
- Обновление списка агентов рендерится через полную перерисовку `innerHTML` (`renderAgents`) — для небольших списков нормально, но это полный rebuild DOM.
- Состояние/настройки пишутся в `localStorage` (URL, session, active tab).
- Таймаутов/AbortController у fetch-запросов нет (ожидание зависит от браузера/сети).

### Риски

- **P2:** лишний сетевой/CPU трафик при открытой фоновой вкладке (polling каждые 5 сек).
- **P2:** на плохой сети запросы могут «висеть» без явного timeout/retry policy.
- **P3:** при росте числа агентов полный HTML-rebuild будет дороже, чем точечное обновление.

### Рекомендации

- Останавливать/замедлять polling при `document.hidden`, возобновлять на `visibilitychange`.
- Добавить timeout/abort и backoff при ошибках.
- Кэшировать неизменяемые ответы (например `/version`, частично `/api/v1/auth/config`) на сессию.
- Для списков — дифф-обновление или минимальный DOM patch (если список вырастет).

---

## 4) Android companion — `android/*`

### Наблюдения

- Сеть: один `CorePairApi` с одним `OkHttpClient` и одним `Moshi` (хорошо, переиспользование соединений возможно) (`data/CorePairApi.kt`).
- Вызовы выполняются на `Dispatchers.IO` через `runCatching`; ошибки парсятся из тела ответа.
- Явные таймауты OkHttp не заданы; retry/backoff/caching не настроены.
- ViewModel хранит состояние в `StateFlow`, инициализирует combine 5 DataStore flow (`ui/AppViewModel.kt`).
- Экраны Compose читают `collectAsState()` на верхнем уровне (`ui/CorePairApp.kt`) — нормально для текущего размера, но при росте экрана лучше дробить state.
- Build config: `release` имеет `isMinifyEnabled = false`, `shrinkResources` не включён, ProGuard rules минимальные (`app/build.gradle.kts`).
- Manifest разрешает cleartext traffic (`android:usesCleartextTraffic="true"`) — нужно для локального HTTP, но не для production-профиля.

### Риски

- **P2 — Release APK не оптимизирован** (размер/старт/DEX).
- **P2 — Нет сетевых timeout/backoff**.
  - Симптом: «подвисшие» загрузки на плохой сети, лишние повторные нажатия пользователем.
- **P3 — Потенциальные лишние recomposition при росте UI**.
  - Сейчас масштаб небольшой; риск проявится при усложнении экранов.
- **P3 — Нет baseline profile/startup метрик**.

### Рекомендации

- Для release: включить R8 minify/shrink (когда стабилизируется), проверить keep rules для Retrofit/Moshi.
- Настроить OkHttp timeouts, единый error-mapping, (опционально) простой exponential backoff.
- Добавить ручное/авто-обновление с ограничением частоты, кэш последнего успешного ответа.
- Измерить startup и jank (Macrobenchmark / Android Studio profiler) перед оптимизациями.

---

## 5) CI / Build pipelines — `.github/workflows/*`

### Наблюдения

- `release.yml`: матрица Windows/Linux, Rust cache (`Swatinem/rust-cache`), `--locked`, таймауты, упаковка артефактов, release только по тегу. Android собирается отдельным job в том же workflow (debug APK).
- `android.yml`: отдельный workflow на изменения `android/**`; JDK+Gradle cache, setup-gradle, сборка debug APK.
- `pages.yml`: простой deploy `docs/` на GitHub Pages с проверкой наличия `docs/index.html`.
- В Android job’ах есть ручная установка SDK packages через `sdkmanager` (`platform-tools`, `platforms;android-34`, `build-tools;34.0.0`) на каждом запуске.
- Android build дублируется (release workflow + android workflow).

### Риски/узкие места

1. **P2 — Дублирование Android-сборки/логики**.
   - Симптом: лишние минуты CI и риск расхождения настроек.
2. **P2 — Повторная установка SDK components**.
   - Симптом: дополнительное время до Gradle build.
3. **P3 — Нет быстрого smoke-gate для perf/regression сигналов**.
   - Есть сборка, но нет явных бюджетов (время сборки, размер артефакта, размер APK, Lighthouse).
4. **P3 — Release Rust без тонкой настройки профиля**.
   - Не ошибка, но потенциально упущена оптимизация размера/старта.

### Рекомендации

- Переиспользовать Android build через reusable workflow / единый источник правды.
- Опирается на preinstalled SDK на runner; `sdkmanager` оставить как fallback/проверку.
- Добавить лёгкие метрики в CI artifacts/logs: размер бинарников/APK, время шага build, hash/версия toolchain.
- Для сайта: периодический Lighthouse CI (хотя бы вручную по dispatch) для контроля LCP/CLS/INP.

---

## Приоритизированный план (практичный)

### Быстро (1-2 итерации)
- IDE: убрать полный rehighlight на каждый символ (debounce/инкрементально), убрать sync I/O из UI-потока.
- Mobile web: остановка автообновления при скрытой вкладке + timeout для fetch.
- Server: не брать write-lock в `list_agents/get_agent/stats` без необходимости.

### Средний срок
- Server: фоновой cleanup, лимиты запросов/тела, кэш stats.
- Android: release minify/shrink + OkHttp timeouts/backoff.
- CI: дедупликация Android workflow, базовые метрики артефактов.

### Измерения (перед/после)
- IDE: latency ввода (p95), время открытия файла, FPS при скролле большого файла.
- Server: RPS/latency для `/health`, `/api/v1/agents`, `/mcp` (локальный wrk/k6).
- Web: Lighthouse (Mobile) LCP/CLS/INP, размер transfer.
- Android: cold start, размер APK, частота recomposition/jank.
- CI: длительность workflow и время кэша/установки SDK.

## Примечания по риску изменений

- Оптимизации IDE с подсветкой легко ломают UX (подсветка "прыгает") — лучше внедрять с feature-flag/порогами.
- Изменения lock-модели в сервере нужно проверять на гонки и согласованность статусов.
- Включение R8 на Android может сломать reflection (Moshi/Retrofit) без корректных keep rules.
