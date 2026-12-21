# CoreIDE — техническая архитектура

> **Статус:** дизайн-предложение (v0.2)  
> **Последнее обновление:** 2026-12-21  
> **Область:** нативная Rust-архитектура CoreIDE и связующего слоя CorePair.

Этот документ описывает техническую архитектуру CoreIDE: быстрой, сфокусированной, Rust-нативной IDE с local-first ядром. Документ также фиксирует направление для экосистемы CorePair (аккаунты, удалённый доступ, MCP, агенты, mobile companion), не превращая эти функции в обязательную часть базового редактора.

---

## 1. Цели и non-goals

### Цели

- **Нативная производительность:** быстрый старт, низкая задержка ввода, предсказуемое потребление ресурсов.
- **Local-first ядро:** редактирование, поиск, задачи и настройки работают локально без обязательного аккаунта.
- **Понятные границы модулей:** editor core, workspace, UI, LSP, плагины и сетевые сервисы разделены.
- **Keyboard-first UX:** command palette, предсказуемые keybindings, минимум лишних действий.
- **Расширяемость без потери стабильности:** плагины и агенты подключаются через явные API и разрешения.
- **Безопасный remote-доступ:** подключение к своей машине и агентам только через доверенные устройства и сессии.
- **Кроссплатформенность:** Windows и Linux как основные desktop-таргеты; Android — отдельный companion-клиент.

### Non-goals (на старте)

- **Не cloud-first IDE:** аккаунт и сеть не обязательны для базовой работы.
- **Не монолит "всё в одном процессе любой ценой":** сетевые/агентные компоненты должны быть изолируемыми.
- **Не клон VS Code:** нет цели в parity API/расширений.
- **Не remote desktop:** удалённый доступ даёт управляемые действия и состояние, а не стриминг всего экрана.
- **Не AI-first редактор:** агенты полезны, но вторичны по отношению к базовому циклу редактирования.
- **Не замена desktop-IDE на телефоне:** Android-клиент — компаньон.

### Принципы архитектуры

1. **Editor core не зависит от UI.** Текстовая модель и операции редактирования отделены от фреймворка интерфейса.
2. **UI — проекция состояния.** Слой интерфейса рендерит состояние и отправляет команды.
3. **Async на границах.** IO, LSP, индексация, git, сеть и агенты не блокируют UI-поток.
4. **Опциональные возможности изолированы.** CorePair, remote access, агенты и плагины можно выключить.
5. **Безопасность по умолчанию.** Явные разрешения, доверенные устройства, аудит важных действий.

---

## 2. Текущее состояние и целевое направление

### Текущий прототип

Сейчас прототип CoreIDE использует:
- **Rust** + `eframe/egui` для быстрого desktop UI;
- `syntect` для подсветки синтаксиса;
- `rfd` для файловых диалогов.

Это позволяет быстро проверять UX и базовые сценарии редактирования.

### Целевое направление

Целевая архитектура должна сохранить **UI-agnostic core**. Это позволит:
- развивать текущий прототип на `egui`;
- при необходимости перенести shell на другой нативный UI-слой без переписывания ядра;
- переиспользовать доменную логику в desktop, tray-service и Android-companion.

**Правило:** бизнес-логика редактора, workspace, задач, LSP и policy не должна зависеть от конкретного GUI-фреймворка.

---

## 3. Высокоуровневая архитектура

```text
+-----------------------------------------------------------------------------------+
|                               CoreIDE Desktop App                                 |
|  bootstrap | window lifecycle | tray mode | CLI args | logging/crash              |
+-----------------------------------------------------------------------------------+
|                                     UI Shell                                      |
|  Explorer | Editor Tabs | Search | Command Palette | Terminal | Settings | Status |
+-----------------------------------------------------------------------------------+
          |                 |                 |                 |                 |
          v                 v                 v                 v                 v
+----------------+ +----------------+ +----------------+ +----------------+ +------------------+
| Editor Core    | | Workspace      | | LSP Service    | | Task/Run       | | Extension Host   |
| buffer/cursor  | | files/watch    | | JSON-RPC       | | terminal/jobs  | | plugins/themes   |
| undo/selection | | search/index   | | diagnostics    | | run/preview    | | commands/tools   |
+----------------+ +----------------+ +----------------+ +----------------+ +------------------+
          \                 \                 |                 /                 /
           \                 \                |                /                 /
            +----------------------------- Core Services ---------------------------+
            | config | keymap | commands | theme | auth state | permissions | audit  |
            +-------------------------------------------------------------------------+
                                          |
                                          v
+-----------------------------------------------------------------------------------+
|                              CorePair (optional)                                  |
|  Account/Device Registry | Session Broker | Remote Gateway | MCP Bridge | Agents   |
+-----------------------------------------------------------------------------------+
          |                                   |                         |
          v                                   v                         v
+---------------------+            +-------------------------+   +-------------------+
| Android Companion   |            | Trusted Remote Client   |   | Agent Providers   |
| status/actions/chat |            | desktop/mobile/web*     |   | OpenCode/Codex/...|
+---------------------+            +-------------------------+   +-------------------+

*web-клиент не является целью MVP; архитектура не должна его исключать.
```

### Ключевые границы

- **UI thread:** ввод, рендеринг, применение уже подготовленных обновлений состояния.
- **Background services:** file IO, watcher, indexing, LSP, git, task runner, сеть, агенты.
- **Event bus:** типизированные события (`BufferChanged`, `DiagnosticsUpdated`, `TaskOutput`, `AgentStateChanged`) от сервисов к UI.
- **Policy boundary:** любые remote/agent/plugin действия проходят через проверку разрешений.

---

## 4. Предлагаемая структура workspace / crates

```text
coreide/
  Cargo.toml
  README.md
  docs/
  assets/
  src/                      # текущий прототип (может быть перенесён в crates/coreide-app)
  crates/
    coreide-app/            # bootstrap desktop-приложения, CLI, tray
    coreide-ui/             # UI shell (текущий egui или будущий UI backend)
    coreide-editor/         # text buffer, cursor/selection, undo/redo
    coreide-workspace/      # workspace model, fs, watcher, search/index
    coreide-lsp/            # LSP client, server lifecycle
    coreide-tasks/          # task runner, run/preview workflows
    coreide-terminal/       # PTY/terminal sessions
    coreide-config/         # config load/merge/validate
    coreide-core/           # shared types, commands, events, IDs
    coreide-plugin-api/     # plugin manifest/API/permissions
    coreide-agent/          # agent adapters, MCP client-side integration
    coreide-pair/           # CorePair service: auth, devices, sessions, remote gateway
    coreide-protocol/       # shared protocol types for desktop/mobile/service
  mobile/
    android/                # Android companion (отдельный клиент)
```

> Структура эволюционная. На ранних этапах допустим монолит в `src/`, но границы модулей должны готовить перенос в crates.

### Ответственность ключевых модулей

| Модуль | Ответственность |
|---|---|
| `coreide-app` | Запуск приложения, CLI, окно, tray mode, lifecycle. |
| `coreide-ui` | Рендеринг UI, панели, tabs, command palette, settings view. |
| `coreide-editor` | Буфер текста, курсоры, выделения, undo/redo, edit transactions. |
| `coreide-workspace` | Открытые папки, дерево файлов, file watching, ignore rules, поиск. |
| `coreide-lsp` | Запуск/остановка language servers, JSON-RPC, diagnostics/completions. |
| `coreide-tasks` | Запуск задач, сценарии run/preview, статусы процессов, вывод. |
| `coreide-terminal` | Интерактивные терминальные сессии. |
| `coreide-config` | Слои настроек (defaults/global/workspace/runtime), валидация. |
| `coreide-plugin-api` | Manifest, permissions, регистрация команд/тем/инструментов. |
| `coreide-agent` | Интеграция с ИИ-агентами, контекст проекта, разрешённые действия. |
| `coreide-pair` | Аккаунты, доверенные устройства, сессии, remote access, MCP bridge. |
| `coreide-protocol` | Общие DTO/события для desktop, companion и service. |

---

## 5. Стратегия Editor Core

### Рекомендация

Строить **собственный editor core на проверенных примитивах**, сохраняя его независимым от UI.

- **Текстовый буфер:** rope-структура (например, `ropey`) для больших файлов и быстрых правок.
- **История правок:** transaction-based undo/redo с coalescing ввода.
- **Синтаксис:** `tree-sitter` как целевой инкрементальный движок; `syntect` допустим как MVP-мост в текущем прототипе.
- **View model:** viewport, scroll, selections, decorations (diagnostics, search matches).

### MVP-набор

- UTF-8, номера строк, selection/cursor, undo/redo.
- Табы/буферы, dirty state, save/reload.
- Поиск в файле, базовая подсветка синтаксиса.
- Безопасная деградация для больших файлов (отключать дорогие функции по порогу).

### Будущее

- Multi-cursor.
- Folding/outline.
- Semantic tokens от LSP.
- Совместное редактирование не входит в ближайшие фазы.

---

## 6. LSP и языковая поддержка

### Дизайн

- LSP-клиент работает в фоне (async runtime), UI получает типизированные события.
- Один сервер на `(workspace, language)` по умолчанию.
- JSON-RPC over stdio.
- Конвертация offset'ов UTF-8/UTF-16 выделена в отдельный слой.
- Таймауты, cancellation и restart backoff обязательны.

### Фазы

- **MVP:** без обязательного LSP (фокус на быстром локальном редактировании).
- **v1.x:** diagnostics, hover, go-to definition.
- **v2.x:** completion, references, rename, code actions, formatting.

---

## 7. Workspace, задачи и запуск без полной компиляции

### Workspace

- Открытые папки, recent workspaces, restore session.
- File tree с ignore rules (`.git`, `target`, `node_modules` и т.д.).
- File watcher для внешних изменений.
- Индексация поиска в фоне.

### Task/Run слой

`coreide-tasks` отвечает за единый запуск действий:

- именованные задачи из конфигурации (`build`, `test`, `lint`, `run`);
- быстрые сценарии **Run/Preview** без полного CI/Release-пайплайна;
- повтор последней команды;
- отображение статуса (running/success/failed) и exit code.

### "Без полной компиляции"

Это не обещание магически запускать всё без компиляции, а набор практичных режимов:

- запуск интерпретируемых скриптов (например, Python/Node) напрямую;
- запуск конкретного test/target вместо полной сборки;
- использование incremental/toolchain watch режимов, где доступно;
- preview/workflow сценарии для маленьких изменений.

Тяжёлые сборки остаются обычными tasks, но не являются единственным способом проверить код.

---

## 8. Плагины и расширения

### Фаза A — декларативные расширения (ранняя)

Безопасный формат без произвольного кода:
- темы;
- keymaps;
- snippets;
- команды/шаблоны задач;
- конфигурации языков и LSP-серверов.

### Фаза B — изолированные расширения (позже)

- WASM или out-of-process runtime.
- Manifest с permissions/capabilities.
- Ограниченный API: команды, панели, tool integration, доступ к workspace по разрешению.
- Сбой расширения не должен ронять IDE.

### Ограничения безопасности

- Нет in-process native plugins по умолчанию.
- Доступ к shell/сети/файлам вне workspace — только по явному разрешению.
- Все опасные действия логируются.

---

## 9. CorePair: аккаунты, устройства, удалённый доступ, MCP

CorePair — опциональный сервисный слой. Его можно не включать в локальном режиме.

### Компоненты

```text
Android/Desktop Client
        |
        v
   CorePair API / Session Broker
        |
        +--> Auth & Account Service
        +--> Device Registry (trusted devices)
        +--> Permission & Policy Service
        +--> Remote Gateway (commands/state relay)
        +--> MCP Bridge / Agent Broker
        +--> Audit Log
```

### Аккаунты и устройства

- Вход в аккаунт CorePair.
- Регистрация устройства с понятным именем и fingerprint.
- Список активных сессий и отзыв доступа.
- Подтверждение доверия устройства (pairing flow).

### Удалённый доступ

- Режимы: `off` / `local network` / `remote via CorePair`.
- Desktop-хост публикует только разрешённые возможности (status, tasks, agent actions, terminal sessions по policy).
- Поддержка tray mode: IDE может быть свернута, но доступный сервис активен.
- Канал связи шифруется; токены сессий короткоживущие и отзывные.

### MCP и агенты

- MCP используется как стандартный интерфейс инструментов/контекста.
- CorePair выступает брокером: какой агент, к какому проекту, с какими правами подключён.
- Поддерживаемые сценарии: OpenCode, Codex, Claude Code и другие MCP/agent-compatible инструменты.
- Агент не получает "весь компьютер" по умолчанию — только выбранный workspace/контекст/команды.

### Модель разрешений

Разрешения выдаются по уровням:
- read workspace;
- write workspace;
- run tasks;
- terminal access;
- network access;
- device management.

Опасные действия требуют подтверждения пользователя (особенно с mobile companion).

---

## 10. Android companion

Android-клиент — отдельное приложение, использующее `coreide-protocol`.

### Основные функции

- вход в аккаунт CorePair;
- список доверенных устройств и их статус (online/offline, открыт проект, активные задачи);
- просмотр статуса агентов и последних событий;
- быстрые действия (запустить задачу, остановить, отправить запрос агенту);
- уведомления о завершении задач/ошибках/запросах подтверждения.

### Ограничения

- Не полноценный редактор кода в первой версии.
- Редактирование/терминал — только как ограниченные companion-сценарии позже.
- Любое действие проходит через policy и audit.

---

## 11. Конфигурация и безопасность

### Конфигурация

- Формат: TOML (человекочитаемый).
- Слои: built-in defaults → user global → workspace → runtime overrides.
- Неизвестные ключи: warning, не crash.
- Горячая перезагрузка безопасных параметров.

### Безопасность

- Remote access выключен по умолчанию.
- Секреты хранятся в системном secure storage, а не в plain-text settings.
- Токены сессий отзывные и ограниченные по сроку.
- Логи аудита для подключений, запуска задач и действий агентов.
- Плагины/агенты работают по принципу least privilege.

---

## 12. Performance budget

| Метрика | Цель (MVP) | Примечание |
|---|---:|---|
| Cold start до окна | < 1.5 с | Современная dev-машина |
| Открытие малого файла | < 100 мс | До готовности к редактированию |
| Input latency | < 16 мс p95 | Типовой исходник |
| Поиск по проекту (5k файлов) | первые результаты < 500 мс | Без блокировки UI |
| Открытие большого файла | без freeze UI > 100 мс | С деградацией дорогих функций |

Практики: виртуализация списков/строк, инкрементальный парсинг, фоновые задачи, tracing/профилирование.

---

## 13. План по milestone'ам

### M0 — Foundation
- Стабилизировать структуру проекта и границы модулей.
- Базовый app shell, logging, config, command registry.
- Smoke tests для Windows/Linux.

### M1 — Local Editor MVP
- Проводник, вкладки, редактирование, сохранение.
- Поиск в файле и по проекту.
- Терминал и базовые задачи.
- Настройки и темы.

### M2 — Language Smarts & Extensions
- LSP (diagnostics/hover/definition/completion).
- Problems panel.
- Декларативные расширения.
- Run/Preview сценарии.

### M3 — CorePair & Agents
- Аккаунты, trusted devices, session management.
- MCP bridge и agent adapters.
- Remote gateway + tray mode.
- Audit log и permissions UI.

### M4 — Android Companion
- Android app с входом, статусом устройств и агентов.
- Быстрые действия и уведомления.
- Подтверждение опасных действий.

---

## 14. Открытые вопросы

- Выбор UI-стратегии на следующем этапе: развивать `egui` shell или мигрировать на другой нативный стек при сохранении core.
- Формат конфигурации для tasks/run scenarios (TOML-секции vs отдельные файлы).
- Модель поставки CorePair: встроенный локальный сервис + опциональный hosted broker.
- Протокол remote-доступа: WebSocket/gRPC/QUIC (выбор после прототипа).
- Политика sandbox для плагинов и агентов (WASM, process isolation, filesystem scopes).
- Минимальный набор функций Android-компаньона для первого релиза.

---

*Этот документ — живой дизайн-артефакт. Его нужно обновлять по мере проверки прототипов и технических решений.*
