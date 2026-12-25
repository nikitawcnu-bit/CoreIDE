# CoreIDE — Архитектура

> **Статус:** рабочий архитектурный документ (синхронизирован с текущим кодом)  
> **Последнее обновление:** 2026-12-25  
> **Область:** desktop CoreIDE, CorePair server, mobile web, Android companion, Supabase accounts, MCP/agents

Этот документ фиксирует реальную структуру системы и целевые границы модулей. Он описывает не только желаемое устройство, но и то, что уже есть в репозитории на момент обновления.

---

## 1. Цели и non-goals

### Цели

- **Local-first workflow:** редактирование, навигация, настройки и локальное состояние работают без обязательного облака.
- **Быстрый desktop-клиент:** нативное приложение на Rust с минимальными накладными расходами UI.
- **Понятные границы системы:** desktop-редактор, сервер связки (pairing/agents/auth), мобильные клиенты и MCP-контур разделены по ответственности.
- **Единый контур подключения устройств:** CorePair server связывает desktop, mobile web и Android companion.
- **Интеграция с агентами через MCP:** есть стабильная HTTP JSON-RPC точка входа (`/mcp`) для инструментов и автоматизации.
- **Эволюция без переписывания:** текущий монолитный desktop-код можно постепенно раскладывать по модулям, сохраняя поведение.

### Non-goals (на текущем этапе)

- **Не cloud-first IDE:** облако не является обязательной зависимостью для локальной разработки.
- **Не remote desktop:** mobile web/Android — компаньоны для статуса, pairing и агентных действий, а не потоковое управление рабочим столом.
- **Не полноценный backend вместо IDE:** CorePair не хранит проект и не заменяет локальный рабочий контур.
- **Не AI-first редактор:** агенты и MCP усиливают workflow, но не подменяют базовую детерминированную работу IDE.
- **Не финальная безопасность production-уровня:** local auth/pairing в MVP упрощены (in-memory), Supabase-режим проксирует auth, но полноценные policy/audit/RBAC ещё впереди.

---

## 2. Текущее состояние репозитория (снимок)

Проверка сборки (2026-12-25): `cargo check` проходит в корне (`coreide`) и в `corepair-server/` (есть предупреждения).

| Компонент | Путь | Факт в коде |
|---|---|---|
| **CoreIDE desktop** | `src/main.rs`, `src/theme.rs` | Rust-бинарник `coreide` на `eframe/egui`. Один основной файл приложения + модуль темы `MaterialTheme`. Есть вкладки, подсветка (`syntect`), проводник папки, поиск по файлу, command palette, нижняя панель (Terminal/Problems/Output), сохранение настроек, recent files, локальный account stub. |
| **UI-модули** | `src/ui/` | Директория присутствует, но сейчас пустая (резерв под декомпозицию UI из `main.rs`). |
| **Crates workspace** | `crates/` | Директория присутствует, но сейчас пустая; отдельных crate-модулей в workspace нет. |
| **CorePair server** | `corepair-server/` | Отдельный Rust-crate `corepair-server` (`axum`, `tokio`): HTTP API, auth (local/supabase proxy), pairing, agents registry, WebSocket stub, MCP JSON-RPC, отдача mobile web (`/mobile`). Состояние in-memory. |
| **Mobile web** | `corepair-server/static/mobile.html` | Статическая страница, отдаётся сервером (`/`, `/mobile`). Companion для входа, pairing code и базовых действий. |
| **Android companion** | `android/` | Отдельное Android-приложение (Kotlin + Jetpack Compose, Gradle). Слои `data` (`CorePairApi`, `Models`, `SessionStore`) и `ui` (`AppViewModel`, `CorePairApp`, `Screens`, `Theme`). |
| **Docs/сайт** | `docs/` | Product spec, архитектура, brand, UI/layout, mockup, статический сайт (`index.html`). |

---

## 3. Высокоуровневая схема

```text
+--------------------------------------------------------------------------------------+
|                                   CoreIDE Desktop                                    |
|  eframe/egui app shell (src/main.rs)                                                |
|  tabs/editor | file explorer | find/palette | bottom panel | settings/account stub   |
|  theme.rs (MaterialTheme)                                                            |
+-------------------------------------------+------------------------------------------+
                                            |
                                            | (план) локальные команды / IPC / MCP client
                                            v
+--------------------------------------------------------------------------------------+
|                                   CorePair Server                                     |
|  axum router + tokio                                                               |
|  /health /version /info /mcp /ws /mobile                                           |
|  auth (local in-memory | Supabase GoTrue proxy)                                    |
|  pairing (device code -> confirm/poll) + agents registry + heartbeat               |
+--------------------------+------------------------------+-----------------------------+
                           |                              |
                           | HTTPS/WSS                    | HTTPS
                           v                              v
                 +---------------------+        +---------------------------+
                 |   Android Companion |        |        Mobile Web         |
                 | Kotlin + Compose    |        | static /mobile (server)   |
                 | auth/pair/agents    |        | auth/pair/status/MCP ping |
                 +---------------------+        +---------------------------+

                           ^
                           | MCP / agent bridge (расширяется)
                           v
                 +---------------------+
                 | Agents / Tools      |
                 | OpenCode, Codex,    |
                 | Claude Code, etc.   |
                 +---------------------+
```

### Ключевые потоки данных

- **Desktop (локально):** пользователь открывает папку/файл → `CoreIdeApp` читает/пишет файловую систему → состояние UI/настроек сохраняется локально в `settings.json`.
- **Pairing (компаньон → CorePair):** клиент вызывает `POST /api/v1/pair/device-code` → получает `device_code`/`user_code` → подтверждение через `POST /api/v1/pair/confirm` (по текущему API) → клиент опрашивает `POST /api/v1/pair/poll` → сервер регистрирует агента и выдаёт agent token/запись.
- **MCP (агент/клиент → CorePair):** клиент отправляет JSON-RPC в `POST /mcp` (`initialize` / `tools/list` / `tools/call`) → сервер маршрутизирует вызов в handler инструмента → возвращает JSON-RPC `result`/`error`.
- **Auth (клиент → CorePair):** в режиме `local` сервер работает с in-memory пользователями/сессиями; в режиме `supabase` проксирует запросы в Supabase GoTrue.

---

## 4. Границы ответственности

### CoreIDE desktop
- Редактирование текста (буфер, вкладки, dirty state, курсор, базовые операции виджета).
- Работа с файлами/папками: открыть файл/папку, дерево проводника, сохранение.
- Поиск по проекту (Ctrl+Shift+F, панель Search в сайдбаре) и поиск по текущему файлу (Ctrl+F).
- Запуск задач из UI для открытой папки проекта: `cargo build` / `cargo run`, остановка задачи и вывод в панели Output.
- UX рабочего цикла: command palette, статус-бар (путь/позиция/файл, текущая git-ветка при наличии репозитория), нижняя панель (Problems/Output/Logs), настройки.
- Локальные настройки и сессия UI (persist в config dir).
- Локальный account-state как UI/stub (без реального сетевого auth в desktop-коде).

### CorePair server
- HTTP API и маршрутирование (`axum`).
- Auth: local (in-memory) или Supabase proxy (GoTrue) — выбирается конфигурацией env.
- Pairing устройств по device code (`create` / `confirm` / `poll`) и учёт агентов.
- Heartbeat/online-статус агентов и базовая валидация.
- Базовый rate limiting (фиксированные окна, ответ 429) для чувствительных операций (auth/pairing/heartbeat и др.) + лимиты WS-соединения.
- MCP JSON-RPC endpoint (`/mcp`) и каталог инструментов.
- Раздача mobile web и WebSocket endpoint `/ws` (диагностический: server `hello`, `ping -> pong`, `hello -> hello_ack`, лимиты; без event-bus).

### Mobile web
- Быстрый доступ без установки.
- Работа через те же HTTP endpoint'ы CorePair.
- Минимальные сценарии: health/config, auth, pairing, список агентов, MCP ping.

### Android companion
- Нативный мобильный клиент для того же CorePair API.
- Хранение локальной сессии на устройстве (DataStore через `SessionStore`).
- Pairing/agents/status UX; push/глубокая интеграция с ОС — следующий этап.

### MCP/agents
- Единый контракт вызова инструментов (`tools/list`, `tools/call`).
- Нормализация ошибок и предсказуемые ответы.
- Расширение возможностей без жёсткой связки с UI desktop.

---

## 5. Архитектура CoreIDE desktop (как есть и как развивать)

### 5.1 Текущее устройство

- **Точка входа:** `src/main.rs` (`eframe::run_native`, `CoreIdeApp`).
- **Тема/визуальные токены:** `src/theme.rs` (`MaterialTheme::from_seed`, роли поверхностей/стеклянных стилей/состояний).
- **Зависимости:** `eframe/egui`, `rfd`, `serde/serde_json`, `syntect`.

Фактически desktop сейчас собран как монолитное приложение с внутренними структурами:
- `Settings` / `AccountState` (persist через `serde_json`).
- `EditorTab` + кэши (`HighlightCache`, `LineNumberCache`) для снижения стоимости перерисовки.
- `CoreIdeApp` — состояние UI, команды, работа с FS, layout, обработка хоткеев.

### 5.2 Реализованные возможности (по коду)

- Открытие/сохранение файлов, «Save as», вкладки, dirty-индикатор.
- Проводник папки (ленивое чтение/обновление), открытие файла из дерева.
- Подсветка синтаксиса через `syntect` с лимитами по размеру/строкам (`MAX_HIGHLIGHT_BYTES`, `MAX_HIGHLIGHT_LINES`).
- Автоопределение языка + ручной выбор языка.
- Command palette (`Ctrl+P`), поиск по файлу (`Ctrl+F`), поиск по проекту (`Ctrl+Shift+F`), переключение/закрытие вкладок, quick actions.
- Запуск задач из UI для открытой папки: `cargo build` / `cargo run`, остановка текущей задачи, очистка вывода (панель Output).
- Нижняя панель: Terminal (placeholder-подсказка), Problems (dirty/large/missing path), Output (лог действий/вывод задач).
- Статус-бар с позицией курсора, путём файла и текущей git-веткой (best-effort, периодическое обновление).
- Настройки темы/шрифта/редактора и список recent files.
- Локальный account stub (sign in/out/sync placeholder) в настройках.

### 5.3 Ограничения текущей реализации

- Нет встроенного терминала/PTY и нет запуска пользовательских задач из UI.
- Нет поиска по проекту (есть только поиск по текущему файлу).
- Нет LSP, диагностики, автодополнения, go-to-definition, refactor.
- Нет сетевого клиента CorePair/MCP и реального auth-потока в desktop.
- `src/ui/` и `crates/` пока пустые (декомпозиция не начата).

### 5.4 Хранение настроек

- Путь настроек выбирается функцией `config_path()`:
  - Windows: `%APPDATA%\CoreIDE\settings.json` (если `APPDATA` задан).
  - иначе `$HOME/.coreide/settings.json` (если `HOME` задан).
  - fallback: `coreide_settings.json` в текущем контексте.
- Сохранение выполняется с debounce (`SETTINGS_SAVE_DEBOUNCE_MS`).

### 5.5 Целевая декомпозиция (эволюционно)

Текущий код можно раскладывать без смены стека:

```text
UI (egui) -> commands/app state -> domain services -> OS/FS/process integrations
```

Рекомендуемые границы (когда начнётся декомпозиция):
- **app shell:** lifecycle, окно, настройки, маршрутизация команд.
- **editor core:** буфер, курсор/selection, undo/redo, модель вкладок.
- **workspace/fs:** дерево, watcher, чтение/запись, recent files.
- **tasks/terminal:** запуск процессов и вывод.
- **integrations:** CorePair/MCP client, account sync.

`src/ui/` и `crates/` уже зарезервированы в дереве проекта; до фактического переноса важно не ломать поведение.

---

## 6. Архитектура CorePair server

### 6.1 Стек и запуск

- Rust, `axum`, `tokio`, `tower-http` (CORS, trace), `serde/serde_json`.
- In-memory состояние (`AppState` + `RwLock<InnerState>`).
- Опциональный Supabase auth proxy (`reqwest` к GoTrue).
- Порт по умолчанию: `8787` (переменная окружения `COREPAIR_PORT`).
- CORS: permissive по умолчанию; можно ограничить `COREPAIR_CORS_ORIGINS` (comma-separated).

### 6.2 Модули

- `main.rs` — bootstrap, tracing, CORS, graceful shutdown, запуск `axum::serve`.
- `routes/mod.rs` — сборка router и fallback 404.
- `routes/auth.rs` — register/login/logout/refresh/me/config.
- `routes/pairing.rs` — device code, confirm, poll, список/статус/heartbeat/revoke агентов.
- `routes/mcp.rs` — JSON-RPC обработка MCP.
- `routes/health.rs` — `/health`, `/version`, `/info`.
- `routes/mobile.rs` — отдача встроенной mobile web страницы.
- `routes/ws.rs` — WebSocket `/ws` (diagnostic): server `hello`, `ping -> pong`, `hello -> hello_ack`, лимиты/таймаут.
- `state.rs` — in-memory пользователи/сессии/pairing/agents + выбор auth-mode.
- `supabase.rs` — клиент Supabase GoTrue.
- `models.rs` — DTO запросов/ответов.
- `error.rs` — ошибки API.

### 6.3 HTTP поверхность (фактическая)

- `GET /`, `GET /mobile` — mobile web.
- `GET /health` — здоровье сервиса.
- `GET /version` — версия.
- `GET /info`, `GET /api/v1/info`, `GET /api/info` — сводка о режиме, endpoints, MCP и статистике.
- `GET /api/v1/auth/config`
- `POST /api/v1/auth/register`
- `POST /api/v1/auth/login`
- `POST /api/v1/auth/logout`
- `POST /api/v1/auth/refresh`
- `GET /api/v1/auth/me`
- `POST /api/v1/pair/device-code`
- `POST /api/v1/pair/confirm`
- `POST /api/v1/pair/poll`
- `GET /api/v1/agents`
- `GET /api/v1/agents/:id`
- `DELETE /api/v1/agents/:id`
- `POST /api/v1/agents/heartbeat`
- `POST /mcp` — MCP JSON-RPC.
- `GET /ws` — WebSocket (stub).

### 6.4 Модель состояния

In-memory (текущее):
- пользователи, пароли (local mode), сессии;
- pending device codes (TTL/interval);
- зарегистрированные агенты и agent tokens;
- heartbeat/online-окно для статуса агентов.

Это осознанный MVP-компромисс: быстро для локальной разработки и проверки UX, но без долговременной персистентности.

### 6.5 Auth modes

#### Local (по умолчанию)
- Включается, если Supabase env не заданы.
- Пользователи/сессии/токены живут в памяти процесса.
- Пароли в local-режиме хранятся в памяти (MVP/dev-упрощение, не production).
- Подходит для локальной разработки и демонстрации.

#### Supabase
- Включается при наличии `SUPABASE_URL` и `SUPABASE_ANON_KEY`.
- CorePair проксирует auth-запросы в Supabase GoTrue.
- Клиенты (mobile web/Android) работают через тот же API CorePair, не зная детали провайдера.

**Безопасность:** использовать только `anon` key. `service_role` запрещён для клиентского/компаньонного контура.

---

## 7. MCP/agents

### 7.1 Роль MCP

MCP — единый интерфейс инструментов для внешних агентов/клиентов. Сервер даёт детерминированный каталог инструментов и нормализованные ответы, чтобы не плодить ad-hoc API под каждого агента.

### 7.2 Текущее состояние

Реализовано в `corepair-server/src/routes/mcp.rs`:
- JSON-RPC методы: `initialize`, `notifications/initialized`, `ping`, `tools/list`, `tools/call`.
- `protocolVersion`: `2024-11-05`.
- Инструменты (`tools/list` / `tools/call`):
  - `ping`
  - `get_server_info`
  - `server_status`
  - `list_agents`
  - `get_agent`
  - `create_pair_code`
  - `get_pair_status`
  - `revoke_agent`

Это покрывает базовый сценарий «проверить сервер → создать pairing code → опросить статус → увидеть/отозвать агента».

### 7.3 Планируемое расширение

- Инструменты, работающие с контекстом проекта/задач (через согласованный слой, без прямого unsafe-доступа).
- Политики доступа (какой агент какие tools может вызывать).
- Аудит вызовов инструментов и корреляция с user/session/device.
- Связка MCP-вызовов с desktop-командами (когда появится IPC/bridge со стороны CoreIDE).

---

## 8. Mobile web и Android companion

### 8.1 Общая роль

Оба клиента решают одну задачу: дать быстрый контроль и pairing без тяжёлого desktop-доступа.
- **Mobile web** — нулевой порог входа (URL в браузере).
- **Android** — нативная оболочка с локальным хранением сессии и удобным мобильным UX.

### 8.2 Mobile web (факт)

- Отдаётся самим CorePair server (`/mobile`).
- Использует HTTP API того же сервера (включая auth/pairing/MCP проверку).
- Подходит для LAN/tunnel сценария (например, телефон в той же сети).

### 8.3 Android (факт)

- Gradle-проект в `android/`, namespace/app id `com.coreide.corepair`.
- Стек: Kotlin, Jetpack Compose (Material 3), Navigation Compose, DataStore, Retrofit/OkHttp.
- Основные классы/слои: `MainActivity`, `data/CorePairApi`, `data/Models`, `data/SessionStore`, `ui/AppViewModel`, `ui/CorePairApp`/`Screens`/`Theme`.
- Функции: подключение к серверу, проверка health/auth config, register/login/me/logout, список агентов, создание pairing code и polling статуса.
- Для локальной разработки включён cleartext HTTP; дефолтный URL удобен для эмулятора (`http://10.0.2.2:8787`).

---

## 9. Конфигурация и безопасность (практика)

### Переменные окружения CorePair (только имена)

- `COREPAIR_PORT` — порт (по умолчанию `8787`).
- `COREPAIR_CORS_ORIGINS` — список разрешённых origin через запятую (опционально).
- `SUPABASE_URL` — включает Supabase auth mode при совместной настройке.
- `SUPABASE_ANON_KEY` — публичный anon key для Supabase auth mode.

Секреты/значения не должны попадать в репозиторий, логи и документацию.

### Границы доверия

- Desktop доверяет локальной FS и локальному пользовательскому окружению.
- CorePair — отдельный процесс/сервис: для него важны CORS, auth mode, валидация входа, срок жизни кодов/сессий.
- Мобильные клиенты должны использовать только публичный API и `anon`-ключ (в Supabase-сценарии через CorePair).

### Известные ограничения текущего MVP

- In-memory state теряется при перезапуске сервера.
- Local passwords/tokens — упрощённая реализация для разработки.
- WebSocket `/ws` — диагностический канал (server `hello`, `ping -> pong`, `hello -> hello_ack`, лимиты/таймаут), без auth и полноценной event-модели.
- Desktop пока не имеет сетевого клиента CorePair/MCP (account-state локальный).
- Rate limiting есть базовый (фиксированные окна, 429 на чувствительных endpoint'ах / лимиты WS), но нет полноценной anti-abuse политики, RBAC/audit и персистентной БД.

---

## 10. Наблюдаемость и эксплуатация

- Логи сервера: `tracing` + `tower-http` trace layer (`RUST_LOG` поддерживается).
- Health/info endpoints: `/health`, `/version`, `/info` (включая uptime, auth mode, stats).
- Graceful shutdown по Ctrl+C / SIGTERM.
- Desktop: локальный лог действий в UI (нижняя панель Output) + сохранение настроек.
- Проверки: `cargo check` проходит для desktop и `corepair-server`; в `corepair-server/tests` — 29 интеграционных тестов (HTTP/MCP/WS/pairing/auth и лимиты).

---

## 11. Эволюция архитектуры (практичный план)

1. **Декомпозиция desktop:** вынести из `src/main.rs` editor/workspace/settings/commands в модули (`src/ui/*`) без смены поведения.
2. **CorePair persistence:** заменить in-memory на SQLite/Postgres для users/sessions/agents/audit (или чётко разделить local-dev и persistent режимы).
3. **Реальный realtime:** заменить WS stub на события pairing/agent status/task updates.
4. **Desktop ↔ CorePair bridge:** добавить клиент в desktop (auth/pairing/agent status/MCP tools).
5. **Security hardening:** роли/разрешения агентов, audit log, усилить rate limits/anti-abuse, безопасное хранение секретов.
6. **CI/quality:** единый pipeline для Rust (desktop/server), Android lint/build, проверка docs/links.

Этот план намеренно инкрементальный: сначала стабилизация границ и контрактов, потом расширение возможностей.
