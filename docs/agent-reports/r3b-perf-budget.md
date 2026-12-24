# Performance budget / метрики (R3B)

Дата: 2026-04-04  
Статус: draft budget (целевые значения для MVP → beta)  
Область: CoreIDE desktop (Rust + eframe/egui), web landing (`docs/index.html`), mobile web (`corepair-server/static/mobile.html`), Android companion (`android/`, Kotlin + Compose).

> Документ задаёт **бюджеты** (пороги «зелёный/жёлтый/красный») и способ измерения. Текущие узкие места см. в `docs/agent-reports/perf.md` (аудит). Бюджеты не заменяют профилирование: если бюджет нарушен, сначала подтвердить измерением на целевой машине/устройстве.

## 1. Принципы бюджета

- **Local-first UX:** интерфейс должен реагировать мгновенно даже без сети; сеть влияет только на CorePair/MCP/ auth операции.
- **Бюджет по худшему реалистичному случаю:** измеряем не только «пустой проект», а типовой рабочий сценарий (средний файл, реальный LAN, mid-range телефон).
- **Стабильность важнее пиков:** p95/p99 и «долгохвостые» фризы важнее единичного лучшего результата.
- **Деградация с сохранением работы:** при превышении лимита (большой файл, слабое устройство) отключаем тяжёлые эффекты/подсветку, но не ломаем ввод и сохранение.

## 2. Профили целей (эталонные машины)

| Профиль | Назначение | Эталон |
|---|---|---|
| Desktop-min | Минимально поддерживаемый ноутбук | 4 ядра, 8 GB RAM, SSD, встроенная GPU, Windows 10/11 или Linux X11/Wayland |
| Desktop-rec | Рекомендуемый dev-ноутбук | 8 ядер, 16+ GB RAM, SSD |
| Web-mid | Обычный мобильный браузер | Android mid-range 2022+, Chrome, 4G/LTE или стабильный Wi‑Fi |
| Android-min | Минимально поддерживаемый телефон | Android 8+ (minSdk 26), 4 GB RAM, 60 Hz экран |
| Android-mid | Целевой телефон | Android 12+, 6 GB RAM, 60–120 Hz |

Сетевой профиль для CorePair: LAN RTT < 20 ms (цель), < 60 ms (допуск); мобильный интернет RTT 80–200 ms для web/mobile сценариев.

## 3. Desktop (CoreIDE, eframe/egui)

### 3.1 Бюджеты

| Метрика | Сценарий | Цель (green) | Допуск (yellow) | Red |
|---|---|---:|---:|---:|
| Cold start → окно видно | запуск `coreide` на Desktop-min | ≤ 1.5 s | ≤ 2.5 s | > 2.5 s |
| Cold start → редактор интерактивен | открыть последнее workspace/файл | ≤ 2.0 s | ≤ 3.5 s | > 3.5 s |
| Input-to-photon (клавиша → символ) | обычный файл < 200 KB | ≤ 16 ms p95 | ≤ 33 ms p95 | > 50 ms p95 |
| Frame time в простое | курсор мигает, без ввода | ≤ 8 ms p95 | ≤ 16 ms p95 | > 16 ms p95 |
| Frame time при печати | непрерывный ввод 30 с | ≤ 16 ms p95 | ≤ 25 ms p95 | > 33 ms p95 |
| Открытие файла | 100 KB / 1 MB / 5 MB | ≤ 100 ms / ≤ 350 ms / ≤ 1.5 s | ≤ 200 ms / ≤ 700 ms / ≤ 3 s | выше |
| Сохранение файла | 100 KB / 1 MB | ≤ 80 ms / ≤ 300 ms | ≤ 150 ms / ≤ 600 ms | выше |
| Переключение вкладки | между открытыми файлами < 200 KB | ≤ 50 ms p95 | ≤ 100 ms p95 | > 150 ms p95 |
| Поиск по файлу (Ctrl+F, обычный запрос) | файл 200 KB | ≤ 80 ms первый результат | ≤ 150 ms | > 250 ms |
| Подсветка синтаксиса (первый расчёт) | < 200 KB, < 4000 строк | ≤ 120 ms | ≤ 250 ms | > 400 ms |
| Подсветка синтаксиса | > лимита (`MAX_HIGHLIGHT_BYTES/LINES`) | plain-text fallback без фриза | fallback с заметной паузой < 200 ms | фриз UI |
| Память RSS после старта | пустая сессия | ≤ 120 MB | ≤ 200 MB | > 300 MB |
| Память RSS при 10 вкладках | суммарно ~2 MB текста | ≤ 250 MB | ≤ 400 MB | > 600 MB |
| Рост памяти при 10 мин печати | без утечек | < +20 MB | < +50 MB | монотонный рост > 50 MB |
| Длительная задача UI thread | любое действие | 0 блокировок > 100 ms | 1 короткая < 200 ms | повторяемые > 200 ms |

### 3.2 Правила деградации (desktop)

- Файлы больше лимита подсветки (`MAX_HIGHLIGHT_BYTES = 200_000`, `MAX_HIGHLIGHT_LINES = 4_000`, см. `src/main.rs`) открываются как plain text.
- Тяжёлые операции (индексация/поиск по большому дереву/сохранение) не блокируют ввод в редактор; показывать статус.
- Автосохранение/проверки — debounce (не чаще 1 запуска на окно ввода; целевой debounce 300–500 ms после паузы).
- Explorer refresh — не чаще раза в 5 s (текущее значение) и только при видимости/изменениях.

### 3.3 Как измерять (desktop)

- **Frame/input:** встроенный счётчик egui/eframe frame time + ручной сценарий «непрерывная печать 30 с»; фиксировать p95.
- **Startup:** `Measure-Command { .\target\release\coreide.exe }` для процесса + ручная отметка «окно интерактивно»; 5 запусков, брать медиану.
- **Память:** Task Manager / Process Explorer (Windows), `Get-Process coreide` RSS; на Linux — `/proc/<pid>/smaps_rollup`.
- **Файловые операции:** логировать длительность open/save (dev instrumentation) или измерять внешним скриптом на тестовых файлах 100 KB / 1 MB / 5 MB.
- **Профилирование:** `cargo build --release`; при регрессии — `perf`/ETW/Windows Performance Recorder, sampling CPU; проверять отсутствие sync I/O в UI path.

## 4. Web landing (`docs/index.html`)

### 4.1 Бюджеты

| Метрика | Сценарий | Цель (green) | Допуск (yellow) | Red |
|---|---|---:|---:|---:|
| LCP | Mobile-mid, 4G | ≤ 2.5 s | ≤ 3.5 s | > 4.0 s |
| INP | Mobile-mid | ≤ 200 ms | ≤ 300 ms | > 500 ms |
| CLS | Mobile/Desktop | ≤ 0.10 | ≤ 0.20 | > 0.25 |
| FCP | Mobile-mid | ≤ 1.8 s | ≤ 2.5 s | > 3.0 s |
| TTFB (GitHub Pages/CDN) | кеш прогрет | ≤ 200 ms | ≤ 500 ms | > 800 ms |
| Total transfer (gzip/brotli) | первая загрузка | ≤ 250 KB | ≤ 400 KB | > 700 KB |
| HTML документ (`index.html`) | текущий 60.2 KB raw | ≤ 90 KB raw | ≤ 130 KB raw | > 180 KB raw |
| Внешние ресурсы | первая загрузка | 0 обязательных blocking-ресурсов кроме самой страницы | ≤ 1 шрифт/asset | несколько шрифтов/трекеров |
| JS | landing | 0 обязательного JS для чтения контента | ≤ 10 KB gzip | тяжёлый фреймворк/бандл |
| Main thread long task | загрузка/скролл | 0 задач > 200 ms | ≤ 1 задача 200–300 ms | > 300 ms |
| Scroll/анимации | mid-range телефон | 60 fps визуально, без заметных рывков | редкие просадки | постоянные рывки |

### 4.2 Правила деградации (web)

- Контент и CTA читаемы без JS (progressive enhancement; `reveal` не должен скрывать контент навсегда при ошибке JS).
- `prefers-reduced-motion` и `prefers-reduced-transparency`: отключать/упрощать blur, тяжёлые тени, анимации.
- Не добавлять внешние шрифты/иконк-шрифты/CDN по умолчанию; системные шрифты — базовый путь.
- Изображения/скриншоты (если появятся): фиксированные размеры, lazy-load вне первого экрана, современные форматы.

### 4.3 Как измерять (web)

- Lighthouse (mobile/desktop) в Chrome DevTools, 3 прогона.
- WebPageTest (mobile profile) для LCP/TTFB/transfer.
- Chrome Performance panel: long tasks при загрузке и скролле.
- Ручная проверка: `Disable JavaScript` → контент видим; `prefers-reduced-motion: reduce` → анимации отключены.

## 5. Mobile web (`/mobile`, CorePair static)

### 5.1 Бюджеты

| Метрика | Сценарий | Цель (green) | Допуск (yellow) | Red |
|---|---|---:|---:|---:|
| First load (HTML) | same-origin LAN | ≤ 500 ms | ≤ 1.0 s | > 2.0 s |
| First load (HTML) | мобильный интернет до сервера | ≤ 1.5 s | ≤ 2.5 s | > 4.0 s |
| HTML размер (`mobile.html`) | текущий 77.2 KB raw | ≤ 100 KB raw | ≤ 150 KB raw | > 200 KB raw |
| Time to usable | экран загружен, можно нажать «Проверить» | ≤ 1.0 s LAN | ≤ 2.0 s | > 3.0 s |
| /health ping UI feedback | нажатие → видимый статус | ≤ 100 ms локально до запроса | ≤ 200 ms | > 300 ms |
| API action feedback | login/pair/list agents | спиннер/disabled сразу; результат ≤ 1.5 s LAN | ≤ 3 s | > 5 s без feedback |
| Polling/pair status | интервал | не чаще 1 req / 3–5 s; backoff при ошибке | 1 req / 2 s | < 2 s постоянно / без backoff |
| Агентов список refresh | auto/manual | ручной по умолчанию; авто ≤ 5 s с остановкой при скрытой вкладке | 5 s без остановки | агрессивный постоянный poll |
| DOM/память вкладки | 10 мин открытой панели | без роста > 20 MB | < 40 MB | непрерывный рост |
| Длинные задачи JS | клик/рендер списка | ≤ 50 ms p95 | ≤ 100 ms | > 200 ms |

### 5.2 Правила деградации (mobile web)

- Никаких внешних зависимостей (шрифты, иконки, CDN) — single-file static.
- При потере сети: явный статус, кнопка повтора, без бесконечного спиннера.
- Polling останавливать при `document.hidden` и возобновлять при возврате.
- Большие списки агентов/инструментов рендерить порциями (или простым лимитом) при > 100 элементов.

### 5.3 Как измерять (mobile web)

- Chrome DevTools device emulation + реальный Android Chrome.
- Network throttling (Fast 4G / Slow 4G) для first load.
- Performance panel: scripting/layout/long tasks при refresh/poll.
- Проверка `visibilitychange`: нет запросов в скрытой вкладке.

## 6. Android companion

### 6.1 Бюджеты

| Метрика | Сценарий | Цель (green) | Допуск (yellow) | Red |
|---|---|---:|---:|---:|
| Cold start (debug/release) | Android-min | ≤ 2.0 s / ≤ 1.5 s | ≤ 3.0 s / ≤ 2.5 s | > 4.0 s |
| Warm start | возврат из recents | ≤ 800 ms | ≤ 1.5 s | > 2.0 s |
| Первый интерактивный экран | Connect/Status | ≤ 2.5 s cold | ≤ 3.5 s | > 5.0 s |
| UI frame time | Compose экраны, список агентов | ≤ 16 ms p95 (60 Hz) | ≤ 20 ms p95 | дропы/джанк заметны |
| Scroll jank | список 50+ агентов (тестовый) | < 2% janky frames | < 5% | > 10% |
| Память (Java heap/total PSS) | обычная сессия | ≤ 180 MB PSS | ≤ 260 MB | > 350 MB |
| APK size (debug) | текущая сборка | информативно | — | резкий рост без причины |
| APK size (release, minify on) | перед публикацией | ≤ 15 MB | ≤ 25 MB | > 35 MB |
| Сетевой таймаут (API) | connect/read/write | 5–10 s (явно настроен) | ≤ 15 s | бесконечный дефолт |
| Ошибка сети → UI feedback | недоступный CorePair | ≤ 1 s после таймаута/ошибки | ≤ 2 s | подвисший экран |
| Crash-free sessions | beta | ≥ 99.5% | ≥ 99.0% | < 99.0% |

### 6.2 Правила деградации (Android)

- Release-сборка перед публикацией: включить minify/shrink (сейчас `isMinifyEnabled = false` в `android/app/build.gradle.kts` — допустимо для dev, не для релизного бюджета размера).
- Все сетевые вызовы с явным timeout/retry policy; backoff для повторов.
- Не блокировать main thread: IO/сеть только в корутинах/IO dispatcher.
- Списки — lazy (`LazyColumn`), стабильные ключи, минимум аллокаций в composition.

### 6.3 Как измерять (Android)

- **Startup/jank:** Android Studio Profiler, Macrobenchmark (перед релизом), `adb shell am start -W`.
- **Память:** `adb shell dumpsys meminfo com.coreide.corepair`, Android Profiler.
- **Сеть:** логирование latency/ошибок OkHttp interceptor (dev), эмуляция плохой сети.
- **Размер:** `./gradlew :app:assembleRelease` + анализ APK (Android Studio APK Analyzer).

## 7. Backend (CorePair) — поддерживающие бюджеты

Эти метрики влияют на web/mobile UX.

| Метрика | Цель | Допуск | Примечание |
|---|---:|---:|---|
| `GET /health` p95 | ≤ 30 ms LAN | ≤ 100 ms | без внешних зависимостей |
| `GET /api/v1/auth/config` p95 | ≤ 30 ms | ≤ 100 ms | локальная конфигурация |
| `POST /api/v1/auth/login` (local) p95 | ≤ 100 ms | ≤ 250 ms | local stub |
| `POST /mcp` (`ping`/`tools/list`) p95 | ≤ 50 ms | ≤ 150 ms | in-memory |
| `/api/v1/agents*` p95 | ≤ 80 ms | ≤ 200 ms | read path не должен брать write-lock |
| Память процесса (idle) | ≤ 80 MB | ≤ 150 MB | in-memory MVP |
| Память процесса (100 agents/codes) | ≤ 150 MB | ≤ 250 MB | контролировать рост карт/логов |
| Ошибки 5xx | 0 на штатных сценариях | < 0.1% | 4xx допустимы для валидации |

## 8. Чеклист приёмки (perf gate)

Перед релизом/крупным merge:

1. Desktop: cold start, open 100 KB/1 MB, 30 с печати, Ctrl+F в среднем файле — без видимых фризов > 200 ms.
2. Web: Lighthouse mobile LCP/CLS/INP в бюджете; страница читается без JS.
3. Mobile web: `/mobile` открывается по LAN, health/login/pairing дают feedback < 1 s после ответа сервера; нет poll в скрытой вкладке.
4. Android: cold start и список агентов без заметного джанка на Android-min; ошибки сети не вешают UI.
5. CorePair: `/health`, `/api/v1/agents`, `/mcp` ping отвечают в LAN в бюджете.

## 9. Риски и заметки

- Текущий desktop может нарушать бюджет ввода на больших файлах из-за sync I/O и перерасчёта подсветки на каждый keystroke (см. `perf.md`, P1).
- Текущий mobile web использует периодический refresh агентов (5 s) — принять как верхнюю границу и добавить остановку при скрытой вкладке.
- Android release сейчас не минифицируется (`isMinifyEnabled = false`) — размер APK не релизный; перед публикацией включить shrink + проверить R8 правила.
- Web landing содержит тяжёлые визуальные эффекты (blur/градиенты) — допустимо только при соблюдении LCP/INP на mid-range mobile.

## 10. Связанные документы

- `docs/agent-reports/perf.md` — аудит узких мест.
- `docs/ARCHITECTURE.md` — границы компонентов.
- `docs/PRODUCT_SPEC.md` — продуктовые сценарии и DoD.
- `docs/TEAM_NOTES.md` — координация.
