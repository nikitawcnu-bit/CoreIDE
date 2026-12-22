# CoreIDE — техническая архитектура

> **Статус:** дизайн-предложение (v0.3, синхронизировано с текущим прототипом)  
> **Последнее обновление:** 2026-12-22  
> **Область:** desktop CoreIDE, CorePair server, mobile web, Android companion, Supabase accounts, MCP/agents.

Этот документ описывает архитектуру экосистемы CoreIDE: local-first desktop-ядро на Rust, отдельный сервис CorePair, лёгкие companion-поверхности (mobile web и Android) и слой интеграции с агентами через MCP.

---

## 1. Цели и non-goals

### Цели

- **Нативная производительность:** быстрый старт, низкая задержка ввода, предсказуемое потребление ресурсов.
- **Local-first ядро:** редактор, поиск, задачи и настройки работают локально без обязательного аккаунта.
- **Понятные границы модулей:** editor core, workspace, UI, tasks, LSP, network/agents разделены.
- **Безопасная экосистема:** аккаунты, устройства, агенты и удалённые действия подключаются через явные разрешения.
- **Единый контур связки:** CorePair server обслуживает desktop, mobile web и Android companion.
- **Расширяемость через MCP:** инструменты и агенты подключаются через стандартный интерфейс вызова.

### Non-goals (на текущем этапе)

- **Не cloud-first IDE:** облако не является обязательной частью редактора.
- **Не remote desktop:** цель — управляемые действия и статус, а не стриминг экрана.
- **Не монолитный backend:** CorePair не должен выполнять всю бизнес-логику IDE.
- **Не AI-first редактор:** агенты усиливают workflow, но не заменяют базовый цикл редактирования.
- **Не полноценная мобильная IDE:** mobile web и Android companion — компаньоны.

---

## 2. Текущее состояние репозитория (снимок)

| Компонент | Путь | Текущее состояние |
|---|---|---|
| **CoreIDE desktop** | `src/`, `crates/coreide-gui/` | Rust-прототип на `eframe/egui`: редактор, панели, настройки, файловые операции, тема. |
| **CorePair server** | `corepair-server/` | Rust-сервис на `axum`: `/health`, `/version`, auth (local/supabase proxy), pairing stub, agents list, WebSocket stub, MCP JSON-RPC (`/mcp`), mobile web (`/mobile`). |
| **Mobile web** | `corepair-server/static/mobile.html` (раздаётся сервером) | Лёгкий web-компаньон: статус сервера, auth, pairing code, список агентов, проверка MCP. |
| **Android companion** | `android/` | Нативное приложение (Kotlin + Jetpack Compose): настройка server URL, auth, список агентов, создание pairing code, локальное хранение сессии. |
| **Документация/сайт** | `docs/` | Спецификация, архитектура, бренд, UI/UX, мокапы, статический сайт. |

Это позволяет развивать продукт итеративно: desktop-ядро и связочный слой уже существуют как отдельные контуры.

---

## 3. Высокоуровневая архитектура

```text
+--------------------------------------------------------------------------------------+
|                                   CoreIDE Desktop                                    |
|  eframe/egui shell | editor UI | explorer | terminal/tasks | settings | command UX   |
+-------------------------------------------+------------------------------------------+
                                            |
                                            | local APIs / future IPC / MCP client
                                            v
+--------------------------------------------------------------------------------------+
|                                   CorePair Server                                     |
|  axum HTTP API | auth (local/supabase) | pairing | agents registry | MCP JSON-RPC    |
|  WebSocket channel (stub) | static mobile web (/mobile) | policy/audit (planned)      |
+--------------------------+------------------------------+-----------------------------+
                           |                              |
                           | HTTPS/WSS                    | HTTPS
                           v                              v
                 +---------------------+        +---------------------------+
                 |   Android Companion |        |        Mobile Web         |
                 | Kotlin + Compose    |        | Browser UI from /mobile   |
                 | auth/pair/agents    |        | auth/pair/agents/MCP ping |
                 +---------------------+        +---------------------------+

                           ^
                           | MCP / agent bridge (planned/expanding)
                           v
                 +---------------------+
                 | Agents / Tools      |
                 | OpenCode, Codex,    |
                 | Claude Code, etc.   |
                 +---------------------+
```

### Ключевая идея

- **CoreIDE desktop** отвечает за локальный опыт разработки.
- **CorePair server** отвечает за связку, аккаунты, trust boundary и маршрутизацию.
- **Mobile web / Android** — клиентские поверхности для быстрого доступа.
- **MCP/agents** — внешний слой инструментов и автоматизации, подключаемый контролируемо.

---

## 4. Границы ответственности

### CoreIDE desktop
- Текстовый буфер, вкладки, undo/redo, выделения.
- Workspace: файлы, дерево, watcher (по мере развития), поиск.
- Терминал и запуск задач.
- Настройки, темы, keybindings.
- UI-состояние и command-driven взаимодействия.

### CorePair server
- HTTP API и конфигурация режима auth.
- Прокси аутентификации в Supabase (или local stub).
- Device pairing и список агентов/устройств.
- MCP JSON-RPC endpoint для инструментов.
- Раздача mobile web.
- WebSocket канал для realtime-событий (эволюционно).

### Mobile web
- Быстрый доступ без установки.
- Диагностика соединения и auth.
- Pairing и просмотр агентов.
- Ручная проверка MCP.

### Android companion
- Нативный мобильный доступ к тем же базовым функциям.
- Удобное хранение сессии на устройстве.
- Точка для push/уведомлений и более глубоких mobile-сценариев в будущем.

### MCP/agents
- Выполнение инструментальных действий (tools/call).
- Получение контекста через согласованный интерфейс.
- Работа в рамках разрешений, выданных пользователем/системой.

---

## 5. Архитектура CoreIDE desktop

### 5.1 Текущее направление

Прототип строится на `eframe/egui`, что даёт быстрый цикл разработки UI и кроссплатформенный desktop shell. При этом бизнес-логика должна постепенно отделяться от конкретного UI-слоя.

### 5.2 Логические модули

- **App shell:** запуск, окно, lifecycle, глобальное состояние.
- **Editor core:** операции с текстом, курсор/selection, undo/redo, dirty state.
- **Workspace:** открытая папка, дерево файлов, операции FS, поиск.
- **Tasks/terminal:** запуск команд, вывод, статусы выполнения.
- **Config:** defaults/global/workspace/runtime слои.
- **Command layer:** единая точка для действий UI/горячих клавиш/палитры.

### 5.3 Правило зависимостей

```text
UI -> commands/state -> domain services -> OS/FS/process integrations
```

UI не должен напрямую содержать сетевую или файловую бизнес-логику; он вызывает команды и отображает состояние.

---

## 6. Архитектура CorePair server

### 6.1 Технологический стек

- Rust, `axum`, `tokio`
- `tower-http` (CORS, trace)
- `serde` / JSON
- in-memory state (текущий MVP-каркас)
- опциональный Supabase GoTrue proxy (через HTTP)

### 6.2 Модули

- `main.rs` — bootstrap, конфигурация порта, режим auth, запуск сервера.
- `routes/` — HTTP/WS маршруты.
- `state.rs` — состояние приложения (in-memory) и выбор auth-mode.
- `supabase.rs` — прокси-вызовы к Supabase Auth.
- `models.rs` — DTO/контракты API.
- `static/mobile.html` — mobile web UI.

### 6.3 HTTP поверхность (фактическая)

- `GET /health` — здоровье сервиса.
- `GET /version` — версия.
- `GET /mobile`, `GET /` — mobile web.
- `GET /api/v1/auth/config` — текущий auth mode.
- `POST /api/v1/auth/register` — регистрация.
- `POST /api/v1/auth/login` — вход.
- `POST /api/v1/auth/logout` — выход.
- `POST /api/v1/auth/refresh` — обновление сессии.
- `GET /api/v1/auth/me` — текущий пользователь.
- `POST /api/v1/pair/device-code` — создание pairing code (stub).
- `POST /api/v1/pair/confirm` — подтверждение pairing (stub).
- `GET /api/v1/agents` — список агентов.
- `POST /mcp` — MCP JSON-RPC (`initialize`, `ping`, `tools/list`, `tools/call`).
- `GET /ws` — WebSocket stub.

### 6.4 Auth modes

#### Local (по умолчанию)
- In-memory пользователи/токены.
- Быстрый режим для разработки и демонстрации.
- Нет персистентности.

#### Supabase
- Активируется при наличии `SUPABASE_URL` и `SUPABASE_ANON_KEY`.
- CorePair проксирует auth-запросы в Supabase GoTrue.
- Клиенты (mobile web/Android) работают с единым API CorePair.

**Правило безопасности:** используется только `anon` key. `service_role` в клиентских/серверных публичных сценариях не применяется.

---

## 7. Модель MCP/agents

### 7.1 Роль MCP в архитектуре

MCP используется как унифицированный интерфейс инструментов (tools). Это позволяет подключать агентов и внешние клиенты без жёсткой привязки к внутренней реализации CorePair.

### 7.2 Текущий MCP-контур

`POST /mcp` принимает JSON-RPC сообщения и обслуживает базовые методы:

- `initialize`
- `ping`
- `tools/list`
- `tools/call`

Текущие инструменты (MVP):
- `ping`
- `get_server_info`
- `list_agents`
- `create_pair_code`

### 7.3 Целевой контур агентов

```text
Client / Agent -> CorePair (/mcp or WS) -> policy check -> tool execution -> audit -> result
```

Планируемые направления:
- реестр агентов и их возможностей (capabilities);
- привязка агента к пользователю и устройству;
- scoped-доступ к workspace/задачам/терминалу;
- аудит вызовов инструментов и опасных действий.

---

## 8. Mobile web и Android companion

### 8.1 Mobile web (`/mobile`)

Назначение: самый быстрый способ проверить и использовать CorePair с телефона.

Функции MVP:
- проверка `/health`;
- чтение `/api/v1/auth/config`;
- register/login/logout/refresh/me;
- создание pairing code;
- просмотр агентов;
- проверка MCP `tools/list`.

Особенность: работает без установки, зависит от доступности сервера по сети.

### 8.2 Android companion

Назначение: нативный компаньон для повседневных быстрых действий.

Функции MVP:
- сохранение server URL;
- auth через API CorePair;
- отображение текущего пользователя;
- список агентов;
- создание pairing code.

Архитектурно Android не обращается к Supabase напрямую в обход CorePair; он использует серверный API, что упрощает единые правила auth и дальнейшую политику.

---

## 9. Данные и состояние

### Текущее состояние (MVP)
- In-memory хранение (пользователи/сессии/агенты/pairing коды в локальном режиме).
- Сессионные данные на mobile web — в `localStorage`.
- Сессионные данные на Android — в локальном хранилище приложения (DataStore).

### Целевое состояние
- Персистентная БД для устройств, агентов, сессий, audit log.
- Привязка сущностей к аккаунту Supabase user.
- Политики доступа (RLS/серверные проверки) и отзыв токенов/устройств.

---

## 10. Безопасность

### Уже заложено

- Разделение auth modes (`local` / `supabase`).
- Использование Bearer token для защищённых auth-операций.
- CORS и базовая трассировка запросов.
- Явная конфигурация через env vars.

### Обязательно для следующих этапов

- Персистентная модель устройств/сессий с отзывом.
- Rate limiting и защита от brute-force на auth/pairing.
- Ограничение и аудит MCP tool calls.
- Политика least privilege для агентов.
- Безопасное хранение секретов и исключение токенов из логов.
- TLS/WSS в не-локальной среде.

---

## 11. Наблюдаемость и эксплуатация

- Логи сервера через `tracing` (`RUST_LOG`).
- Health endpoint для быстрой диагностики.
- Конфигурация порта через `COREPAIR_PORT`.
- Mobile web как встроенная диагностическая поверхность.

Планируется: структурированный audit log, метрики, трассировка запросов агентов и MCP-вызовов.

---

## 12. Эволюция архитектуры (практический план)

### Этап A — Стабилизация текущего каркаса
- Привести контракты API к согласованному виду.
- Улучшить ошибки/валидацию/состояния UI.
- Документировать фактические endpoints и режимы.

### Этап B — Реальная связка устройств
- Персистентность устройств/агентов/сессий.
- Подтверждение pairing от авторизованного пользователя.
- Presence/heartbeat для агентов.

### Этап C — MCP и агенты
- Расширить набор MCP tools.
- Добавить policy enforcement и audit.
- Подключить реальные agent adapters.

### Этап D — Desktop интеграция
- Связать CoreIDE desktop с CorePair (аккаунт, устройства, агенты).
- Добавить UX для разрешений и удалённых действий.

### Этап E — Mobile maturity
- Довести Android companion до стабильного MVP.
- Синхронизировать сценарии mobile web и Android.
- Добавить уведомления и подтверждение опасных действий.

---

## 13. Открытые технические вопросы

- Единый формат идентификаторов и событий между desktop/mobile/server.
- Где хранить источник истины для agent presence (in-memory + heartbeat vs DB).
- Нужен ли отдельный gateway-процесс для remote access в tray mode.
- Какой минимальный набор MCP tools безопасно открыть по умолчанию.
- Как формализовать policy-модель для agent actions (capabilities + user confirmation).

---

*Документ следует обновлять при каждом изменении границ между CoreIDE desktop, CorePair server, mobile web, Android companion и MCP/agents.*