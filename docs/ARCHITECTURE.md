# CoreIDE — техническая архитектура

> Статус: **дизайн-предложение (v0.1)**  
> Область: нативная Rust-архитектура IDE для greenfield-проекта CoreIDE.

Этот документ описывает техническую архитектуру CoreIDE: быстрой, сфокусированной, Rust-нативной IDE. Он намеренно opinionated там, где это важно (производительность, ощущение UX, простота), и прагматичен там, где риски высоки (зрелость GUI-экосистемы, сложность LSP).

---

## 1. Цели и non-goals

### Цели

- **Нативная производительность в приоритете**: мгновенный запуск, низкая задержка ввода, предсказуемое потребление памяти.
- **Нативное desktop-ощущение**: настоящее desktop-приложение (не webview) с чётким рендерингом текста, плавным скроллом и интеграцией с ОС.
- **Сфокусированный, связный UX**: небольшой набор хорошо спроектированных поверхностей (editor, explorer, search, diagnostics, terminal/panel) вместо разрастания фич.
- **Keyboard-first workflow**: командная палитра, последовательные keybindings, минимальная зависимость от мыши.
- **Расширяемость без хаоса**: стабильная поверхность расширений, которая не компрометирует отзывчивость и безопасность ядра.
- **Поддерживаемая кодовая база на Rust**: чёткие границы crates, явная ответственность, тестируемая core-логика.
- **Языковая поддержка через LSP**: использовать Language Server Protocol вместо bespoke-движков под каждый язык.
- **Кроссплатформенность**: Windows, macOS, Linux (Windows в приоритете на ранней разработке, но без платформенно-враждебных решений).

### Non-goals (на старте)

- **Не клон VS Code**: нет цели в parity фич или совместимости с VS Code extension API.
- **Не web app / Electron / webview shell**: HTML UI в стиле Tauri вне scope core-продукта.
- **Не remote-first IDE**: remote dev/SSH/containers возможны позже, но ядро — local-first.
- **Не полноценная build system / debugger в первый день**: интеграция через терминалы, задачи и LSP/DAP позже; MVP сфокусирован на редактировании.
- **Не маркетплейс плагинов на запуске**: загрузка расширений — цель; дистрибуция/маркетплейс — позже.
- **Не поддержка всех GUI backend'ов**: выбрать один основной UI-стек и придерживаться его, сохраняя core-логику UI-agnostic.

### Принципы дизайна (архитектура)

1. **Держать editor core чистым.** Логика текста, синтаксиса и редактирования не должна зависеть от GUI-фреймворка.
2. **UI — это view поверх состояния.** Shell рендерит состояние; он не владеет бизнес-логикой.
3. **Async на границах.** LSP, file IO, индексация и git работают вне UI-потока; UI-поток только рендерит и применяет обновления состояния.
4. **Платить только за используемое.** Фичи вроде индексации, расширений и tree-sitter parsing модульны и могут быть отключены.
5. **Измерять.** Performance budgets enforced бенчмарками/трейсингом с M0.

---

## 2. Оценка GUI-фреймворков и рекомендация

### Рассмотренные варианты

| Вариант | Что это | Плюсы для IDE | Минусы / риски для CoreIDE |
|---|---|---|---|
| **GPUI** (Zed) | GPU-ускоренный UI-фреймворк от Zed, Rust-native | Доказан на world-class редакторе (Zed); GPU-производительность текста/layout; создан для сложного high-frequency UI; соответствует бренду "native & fast"; современный Rust API | Публичный crate/API ещё созревает; экосистема/доки меньше, чем у старых тулкитов; риск churn; поддержка Windows исторически отставала от macOS/Linux (нужно валидировать) |
| **iced** | Elm-архитектура, retained widget tree с reactive updates | Зрелый, идиоматичный Rust; кроссплатформенный; активное сообщество; понятная архитектура (message/update/view) | Производительность text editing/виджетов для больших буферов требует аккуратности; кастомный high-perf editor view — значительная работа; styling/custom widgets менее "IDE-proven", чем GPUI |
| **egui / eframe** | Immediate-mode GUI | Очень легко прототипировать; отлично для tools/panels; быстрая итерация | Immediate-mode эргономика конфликтует со сложным editor UI; контроль рендеринга/лейаута текста для code editor ограничен; ощущение "tool", а не polished IDE; accessibility слабее |
| **Tauri** | Webview shell + Rust backend | Быстро собрать UI на web tech; маленькие бинарники против Electron | Противоречит core identity (не нативный Rust UI); несогласованность webview; риск latency/jank ввода; конфликт с брендом "Rust-first/native" |
| **Floem** | Reactive Rust UI (вдохновлён Xilem/Leptos-style signals) | Перспективная модель производительности; fine-grained reactivity; нативный | Молодой; маленькая экосистема; мало production-доказательств для IDE-масштаба; высокий риск поставки |
| **Slint** | Declarative UI toolkit (markup + Rust) | Полированный, стабильный, хороший tooling; сильная embedded/desktop история | Кастомная editor-grade текстовая поверхность — не его сильная сторона; менее гибок для очень bespoke IDE-взаимодействий; declarative split может замедлить сложную работу с виджетами |

### Рекомендация: **GPUI (основной), с UI-agnostic core**

**Выбрать GPUI как основной UI-фреймворк приложения.**

**Обоснование:**
- Идентичность CoreIDE — *native performance + beautiful by default + focused editing*. GPUI — единственный Rust GUI-стек с доказанным, shipping, высокопроизводительным code editor (Zed), построенным на нём. Это снижает риск самой сложной части продукта: быстрой editor surface.
- GPU-ускоренный рендеринг GPUI, пайплайн text shaping и модель action/element естественно ложатся на IDE (command palette, panels, splits, virtualized lists).
- Продукт greenfield и design-led; мы можем осознанно принять модель GPUI, а не ретрофитить.

**Управление рисками (прагматично):**
- **Абстрагировать core.** `coreide-editor`, `coreide-lsp`, `coreide-workspace` и `coreide-core` должны иметь **нулевую зависимость от GPUI**. GPUI живёт только в `coreide-ui`/`coreide-app`.
- **Pin и wrap.** Зафиксировать версию GPUI; обернуть ключевые точки интеграции (text layout, icons, platform services) тонкими внутренними trait'ами там, где это дёшево.
- **План B.** Если GPUI блокирует Windows/кроссплатформенную поставку, fallback — **iced** для shell + кастомный GPU text view (больше усилий, но core crates выживают). Это contingency, а не план.
- **Валидировать рано (M0).** Spike должен подтвердить: сборку на Windows, input latency, font shaping, базовый IME и жизнеспособность multi-window.

**Почему не другие (кратко):** Tauri противоречит бренду. egui хорош для tools, но не даёт нужного ощущения для flagship editor. iced — самый безопасный general-purpose выбор, но дороже по пути к "Zed-class" плавности редактора. Floem/Slint перспективны, но слишком рискованны как фундамент для core surface IDE.

---

## 3. Высокоуровневая архитектура системы

```
+-----------------------------------------------------------------------------------+
|                                   CoreIDE App (coreide-app)                        |
|  - bootstrap процесса  - lifecycle окна  - CLI args  - crash/log init            |
+-----------------------------------------------------------------------------------+
|                                   UI Shell (coreide-ui, GPUI)                      |
|  +-------------------+  +-----------------------------------+  +----------------+ |
|  | Activity / Sidebar|  |            Editor Area            |  |  Secondary     | |
|  |  - Explorer       |  |  +---------+ +---------+         |  |  Panel         | |
|  |  - Search         |  |  | Tab Bar | | Tab Bar |         |  |  - Problems    | |
|  |  - Source Control |  |  +---------+ +---------+         |  |  - Output      | |
|  |  - Extensions     |  |  | Editor  | | Editor  |         |  |  - Terminal*   | |
|  |                   |  |  |  View   | |  View   |         |  |  (*later)      | |
|  +-------------------+  |  +---------+ +---------+         |  +----------------+ |
|                         |  [ splits / panes / breadcrumbs ]  |                    |
|                         +-----------------------------------+                    |
|  +------------------- Command Palette / Status Bar / Notifications --------------+ |
+-----------------------------------------------------------------------------------+
          |                    |                    |                    |
          v                    v                    v                    v
+------------------+  +------------------+  +------------------+  +----------------+
| Editor Core      |  | Workspace/Project|  | LSP Service      |  | Extension Host |
| (coreide-editor) |  | (coreide-workspace)| | (coreide-lsp)   |  | (coreide-ext)  |
| - rope buffer    |  | - file tree      |  | - server manager |  | - manifests    |
| - cursors/sel    |  | - open folders   |  | - JSON-RPC/stdio |  | - wasm sandbox |
| - undo/redo      |  | - file watching  |  | - capabilities   |  | - commands     |
| - edits/txns     |  | - project config |  | - diagnostics    |  | - themes/langs |
| - syntax (TS)    |  | - search/index   |  | - completion     |  | (later)        |
+------------------+  +------------------+  +------------------+  +----------------+
          |                    |                    |                    |
          +--------------------+--------------------+--------------------+
                                       |
                                       v
+-----------------------------------------------------------------------------------+
|                              Core Services (coreide-core)                          |
|  config | keymap | commands | theme tokens | settings | logging | telemetry(off)   |
+-----------------------------------------------------------------------------------+
                                       |
                                       v
+-----------------------------------------------------------------------------------+
|                                Platform / OS Layer                                 |
|  filesystem | process spawning | clipboard | fonts | paths | file watcher | shell   |
+-----------------------------------------------------------------------------------+

Поток данных (упрощённо):

  Input (key/mouse) -> UI action/command -> мутация Editor/Service
      -> обновление состояния/событие -> UI re-render (GPUI)
  LSP server <==JSON-RPC==> lsp client task <==events==> diagnostics/completions -> UI
  File watcher/indexer <==events==> workspace state -> UI
```

### Ключевые архитектурные границы

- **UI thread**: рендеринг, обработка ввода, лёгкое применение состояния. Никакого blocking IO.
- **Async runtime**: фоновый executor (Tokio или smol; решение ниже) для LSP, file watching, индексации, git, extension host tasks.
- **Message/event bus**: типизированные события (например `BufferChanged`, `DiagnosticsUpdated`, `FileTreeChanged`) идут от сервисов к UI. Команды идут внутрь.
- **Document model**: buffer — источник истины для текста; view — проекция (viewport, scroll, decorations).

---

## 4. Предлагаемая структура Cargo workspace / crates

Workspace — один Cargo workspace в корне репозитория. Crates маленькие, с одной чёткой ответственностью.

```
coreide/
  Cargo.toml                 # корень workspace
  README.md
  docs/
    BRAND.md
    ARCHITECTURE.md
  assets/
    icon.svg
  crates/
    coreide-app/              # binary: bootstrap приложения, CLI, запуск окна
    coreide-ui/               # GPUI shell: окна, panes, виджеты, views
    coreide-editor/           # editor core: buffer, cursor, edits, viewport model
    coreide-lsp/              # LSP client, lifecycle серверов, routing протокола
    coreide-workspace/        # workspace/project model, fs, watcher, search
    coreide-syntax/           # tree-sitter интеграция, highlights, folds
    coreide-core/             # общие типы: commands, settings, theme, events
    coreide-config/           # загрузка/слияние config (user/workspace/defaults)
    coreide-plugin-api/       # типы extension API / host boundary (позже, scaffold)
    coreide-terminal/         # интеграция терминала (позже, stub)
  xtask/                      # dev tasks (опционально): lint, bundle, icon gen
```

### Ответственность crates

| Crate | Зависит от | Ответственность |
|---|---|---|
| `coreide-app` | all | Точка входа binary. Парсит CLI args (`coreide .`, `coreide file.rs`), инициализирует logging/tracing, загружает config, создаёт GPUI app, открывает окна. Владеет настройкой crash/panic reporting. |
| `coreide-ui` | `core`, `editor`, `workspace`, `lsp`, `config`, `syntax` | GPUI-специфичный UI. Окна, tabs/splits, editor view, file explorer, command palette, status bar, settings UI, применение темы. **Единственный crate, которому разрешено зависеть от GPUI.** |
| `coreide-editor` | `core`, `syntax` | UI-agnostic движок редактора. Rope buffer, selections/cursors, edit transactions, undo/redo, soft wrap model, расчёты viewport, decorations (diagnostic underlines, selections). Без рендеринга. |
| `coreide-lsp` | `core` | LSP client. Запускает language servers, говорит JSON-RPC по stdio, отслеживает capabilities сервера, роутит requests/notifications (completion, hover, diagnostics, formatting, go-to-definition). |
| `coreide-workspace` | `core` | Модель workspace. Открытые папки, file tree, file IO, file watching, ignore rules, file search (ripgrep-style), project detection. |
| `coreide-syntax` | `core` | Подсветка синтаксиса и структура через tree-sitter. Реестр языков, загрузка грамматик, инкрементальный парсинг, highlight queries, indent/fold hints. |
| `coreide-core` | (минимум) | Общие фундаментальные типы: command IDs, keybinding model, типы settings schema, определения theme tokens, app events, error types, общие IDs (`BufferId`, `ProjectId`). Маленький и стабильный. |
| `coreide-config` | `core` | Загружает/сливает default + user + workspace settings (TOML). Следит за config на reload. Выдаёт валидированные config snapshots. |
| `coreide-plugin-api` | `core` | Схема extension manifest и host-facing API traits. Scaffold рано; реализация позже (WASM-first). |
| `coreide-terminal` | `core` | PTY/terminal интеграция. Stub до post-MVP. |

### Правила зависимостей (принудительно по convention/review)

- `coreide-core` не имеет внутренних зависимостей (только внешние utility crates).
- `coreide-editor`, `coreide-syntax`, `coreide-lsp`, `coreide-workspace` никогда не зависят от `coreide-ui` или GPUI.
- `coreide-ui` — composition layer; может зависеть от service crates.
- `coreide-app` связывает всё вместе.

---

## 5. Стратегия Editor Core

### Рекомендация: **кастомный editor core на проверенных примитивах** (не встраиваемый сторонний editor widget)

**Построить purpose-fit editor core** на базе:
- **`ropey`** (или эквивалентный rope) для текстового буфера.
- **`tree-sitter`** для инкрементального парсинга/синтаксической структуры.
- **GPUI text system / cosmic-text-compatible shaping** для font shaping и glyph layout (в UI-слое).
- **Кастомной view-логики** для viewport, line layout, selections и decorations.

### Почему этот подход

- Редактор — это продукт. Владение моделью buffer/edit даёт контроль над latency, multi-cursor поведением, семантикой и будущими фичами.
- Существующие "drop-in Rust editor widgets" либо незрелы для IDE-масштаба, либо слишком привязаны к конкретному UI-фреймворку.
- Сложные примитивы (rope, инкрементальный парсинг, font shaping) уже решены; интеграция — место, где CoreIDE создаёт ценность.

### Основные компоненты

```
Buffer (ropey)
  - хранение текста, индексация строк/символов, UTF-8/UTF-16 offsets
  - применение правок (insert/delete/replace)
  - snapshot/versioning (revision counter для LSP sync)

EditorState (на view буфера)
  - selections/cursors (multi-cursor)
  - scroll/viewport
  - soft-wrap mode
  - fold regions
  - decorations (diagnostics, search matches, git hunks)

History
  - undo/redo transaction stack
  - группировка правок (typing coalescing)
  - восстановление selection при undo

Document
  - buffer + language id + syntax tree + LSP binding + history
```

### Tradeoffs

| Выбор | Плюс | Минус |
|---|---|---|
| Кастомный core на ropey + tree-sitter | Полный контроль, нет lock-in на framework, лучший tuning производительности, чистое владение | Больше upfront-работы (cursor/selection/IME/wrap edge cases сложны) |
| Встроить существующий editor component | Быстрее MVP | Ограничивает UX/perf; dependency risk; может конфликтовать с моделью GPUI |
| Использовать xi-rope | Очень сильный дизайн (наследие xi-editor) | Менее распространён сегодня; ropey проще и хорошо проверен; можно пересмотреть при необходимости |

### Набор editor-фич для MVP

- Single/multi-cursor, selection, мышь + клавиатура
- Undo/redo с группировкой транзакций
- Номера строк, подсветка текущей строки
- Подсветка синтаксиса (tree-sitter)
- Soft wrap (toggle)
- Find in buffer (базовый)
- Автозакрытие скобок/кавычек (базовое)
- Clipboard, indent/dedent, comment toggle
- Safe path для больших файлов (отключать дорогие фичи выше порога)

---

## 6. Подход к интеграции LSP

### Цели

- First-class LSP поддержка для completion, diagnostics, hover, go-to-definition, formatting, rename, code actions.
- Отзывчивый UI: никогда не блокировать рендеринг на language server.
- Надёжное управление процессами: серверы падают; CoreIDE выживает.

### Дизайн

```
+---------------------+        JSON-RPC/stdio         +----------------------+
|  coreide-lsp         | <---------------------------> |  Language Server     |
|                     |                               |  (rust-analyzer,     |
|  ServerManager      |   spawn / restart / shutdown  |   gopls, tsserver,   |
|   + LanguageServer  | ----------------------------> |   etc.)              |
|   + Capabilities    |                               +----------------------+
|   + Request Router  |
+----------+----------+
           | typed events (Diagnostics, Completion, Hover...)
           v
   App state / UI (via channel)
```

### Детали реализации

- **Transport**: stdio JSON-RPC (стандарт LSP). Использовать `lsp-types` для типов протокола.
- **Async runtime**: Tokio (широкая поддержка, хорошая экосистема process/io) для LSP tasks и управления процессами. UI-поток получает обновления через cross-thread channel, мост в update loop GPUI.
- **Client library**: оценить `async-lsp` / `tower-lsp` client side или собрать тонкий client поверх `lsp-types` + serde_json + tokio process stdio. Предпочесть небольшой контролируемый client, чтобы избежать mismatch абстракций.
- **Управление процессами**:
  - один экземпляр сервера на `(workspace, language)` по умолчанию
  - запуск по требованию при открытии подходящего файла
  - graceful shutdown при закрытии workspace / выходе из приложения
  - детект краша + bounded restart backoff
  - stderr в канал Output panel
- **Document sync**: incremental sync (`textDocument/didChange`) с revision/version буфера; аккуратно маппить UTF-8 rope offsets в LSP UTF-16 позиции (явный слой конвертации).
- **Capability negotiation**: уважать capabilities сервера; feature-gate UI actions, когда не поддерживается.
- **Routing**:
  - inbound notifications (diagnostics, progress) -> event bus
  - requests (completion/hover/definition) -> async request с timeout + cancellation
  - UI показывает loading/progress через `$/progress`

### LSP-фичи по фазам

- **M1**: отображение diagnostics, go-to-definition, hover (базовый), lifecycle сервера.
- **M2**: completion, formatting, rename, references, code actions, signature help.
- **M3**: semantic tokens (опциональный overlay), inlay hints, workspace symbols.

---

## 7. Стратегия подсветки синтаксиса

### Рекомендация: **Tree-sitter как основной syntax engine**

- **Tree-sitter** даёт инкрементальный парсинг, устойчивое восстановление после ошибок и структурные queries (highlights, folds, indents, injections).
- Подсветка строится на tree-sitter highlight queries; результаты маппятся на theme tokens CoreIDE.

### Архитектура

```
Source text (rope) --edits--> tree-sitter Parser (per buffer)
                                 |
                                 v
                          Syntax Tree (incremental)
                                 |
                    +------------+------------+
                    |                         |
              Highlight queries          Structural queries
              (syntax spans)             (folds, indents, outline)
                    |                         |
                    v                         v
            Theme token spans          Editor structure features
                    |
                    v
             Editor view renderer
```

### Детали

- **Дистрибуция грамматик**: bundling курированного набора грамматик для MVP-языков (Rust, TOML, Markdown, JSON, Python, JS/TS). Компилировать как Rust dependencies или грузить prebuilt grammar libs.
- **Language registry**: маппит file extension / shebang / language id -> grammar + queries.
- **Инкрементальные обновления**: на каждую правку обновлять tree-sitter tree по byte/point ranges (без полного reparse).
- **Injection support**: планировать injections (например Markdown code fences, HTML+JS), но поставить после MVP.
- **Fallback**: plain-text mode, когда грамматики нет; опциональный простой regex fallback **не** планируется (держим просто).
- **Semantic tokens**: LSP semantic tokens могут дополнять/переопределять tree-sitter highlights в поздней фазе (M3), за настройкой.

### Маппинг theme tokens

Определить стабильный набор semantic highlight names (например `keyword`, `function`, `type`, `string`, `comment`, `variable`, `constant`, `operator`, `punctuation`, `diagnostic.error`), привязанных к палитре CoreIDE. Темы кастомизируют токены, а не сырые имена grammar node.

---

## 8. Конфигурация, темы и модель плагинов/расширений

### Конфигурация (`coreide-config`)

- **Формат**: TOML (человекочитаемый, нативный для Rust-экосистемы).
- **Слои (выигрывает более высокий приоритет)**:
  1. Built-in defaults
  2. User settings (`~/.config/coreide/settings.toml` / эквивалент платформы)
  3. Workspace settings (`.coreide/settings.toml`)
  4. Runtime overrides (CLI flags / command palette)
- **Схема**: типизированные Rust structs с `serde` + defaults; неизвестные ключи дают warning, не fatal.
- **Hot reload**: file watcher триггерит reload config; UI обновляется live, где это безопасно.
- **Примеры**: font family/size, theme, tab size, format-on-save, keymap overrides, LSP server settings.

### Темы

- **Файлы тем**: TOML/JSON-определения тем, маппящие имена токенов CoreIDE на цвета/стили.
- **Встроенные**: `CoreIDE Dark` (дефолт, из палитры BRAND.md) и `CoreIDE Light`.
- **Токены**: UI tokens (bg/surface/border/text/accent) + syntax tokens + diagnostic tokens.
- **Без произвольного CSS**: темы — это данные, а не код (безопасно, предсказуемо).

### Модель плагинов / расширений (high-level, по фазам)

**Принцип:** расширения расширяют CoreIDE; они не переопределяют его.

- **Фаза A (M2/M3) - Декларативные расширения**:
  - manifests (`extension.toml`), объявляющие themes, language grammars, snippets, keymaps и LSP server configs.
  - без произвольного выполнения кода; безопасно и просто.
- **Фаза B (post-MVP) - WASM extensions**:
  - sandboxed WASM плагины с определённым host API (`coreide-plugin-api`).
  - permissions на основе capabilities (workspace read, commands, UI panels и т.д.).
  - выполнение out-of-process / в изолированном runtime; краши не роняют редактор.
- **Не планируется**: in-process native dylib plugins (unsafe, дестабилизирующе) или совместимость с VS Code API.

**Ответственность extension host (позже):** загрузка manifests, проверки capabilities, activation events, регистрация команд, contribution language/grammar, contribution theme.

---

## 9. Performance budget / целевые показатели

Цели даны для средней dev-машины (8-core CPU, 16 GB RAM, SSD, современный GPU) на тёплом OS cache, если не указано иначе.

| Метрика | Цель (MVP) | Stretch | Примечания |
|---|---:|---:|---|
| Cold startup до видимого окна | < 500 ms | < 250 ms | Измерять на Windows; исключить first-run font/cache build |
| Открытие малого файла (<1 MB) до готовности редактирования | < 100 ms | < 50 ms | От выбора файла до caret-ready |
| Keystroke-to-screen (input latency) | < 16 ms (p95) | < 8 ms | Задержка ввода в редакторе; измерять end-to-end |
| Плавность скролла | 60 fps (p95) | 120 fps capable | Без jank на файле 10k строк с подсветкой |
| Память (idle, один малый проект) | < 200 MB | < 120 MB | App + UI + один buffer; без памяти LSP server |
| Память (10 средних файлов открыто) | < 400 MB | < 250 MB | Без LSP servers |
| Открытие большого файла (10 MB) | открывается, без freeze > 100 ms | progressive | Отключать тяжёлые фичи (tree-sitter/LSP) выше порога |
| LSP completion popup | < 100 ms после ответа сервера | < 50 ms | Бюджет рендера UI; время сервера внешнее |
| Поиск файлов (workspace 10k файлов) | первые результаты < 200 ms | < 100 ms | Потоковая выдача результатов |

### Практики производительности

- **No blocking on UI thread**: IO/LSP/indexing в фоновых tasks.
- **Виртуализированный рендеринг**: рендерить только видимые строки/вкладки/строки дерева.
- **Инкрементальность везде**: инкрементальный parse tree-sitter, инкрементальная подсветка, минимальный redraw.
- **Frame/latency tracing**: `tracing` spans + опциональные profiling builds (puffin/tracy) с M0.
- **Бенчмарки**: micro/scene benchmarks для buffer edit, open, scroll, highlight в CI (где практично).
- **Бюджеты как регрессии**: perf tests падают при регрессии сверх допуска.

---

## 10. План по milestone'ам

### M0 — Foundation & Spike (scaffold)

**Цель:** запускаемое нативное окно и валидированные технические выборы.

- Создать Cargo workspace и skeletons crates по layout выше.
- GPUI spike: окно, базовый layout, рендеринг текста, key input, smoke test IME на Windows.
- Bootstrap приложения: CLI args, logging (`tracing`), skeleton загрузки config.
- Theme tokens из палитры BRAND.md.
- Core types: command registry, keymap model, event types.
- CI: fmt, clippy, test, сборка Windows/macOS/Linux.
- **Критерий выхода:** приложение открывает окно <500 ms; может отображать стилизованный текст; CI зелёный.

### M1 — Basic Editor (пригоден для простого редактирования)

**Цель:** убедительный single-file/local-folder редактор.

- Rope buffer + cursor/selection + undo/redo.
- Editor view: номера строк, скролл, текущая строка, рендеринг выделения.
- Открытие/сохранение файла, open folder, базовый file explorer.
- Подсветка синтаксиса через tree-sitter (Rust, TOML, Markdown, JSON).
- Command palette (core commands) и система keybindings.
- Базовый find in buffer.
- Status bar (файл, позиция курсора, язык, encoding).
- Settings: font, theme, tab size.
- **Критерий выхода:** можно комфортно редактировать Rust-файлы в CoreIDE; input latency в бюджете.

### M2 — Language-Aware IDE

**Цель:** LSP-powered редактирование.

- LSP client: spawn/lifecycle серверов, stdio JSON-RPC.
- Diagnostics (gutter + underline + Problems panel).
- Hover, go-to-definition.
- Completion (базовый popup).
- Format on save / format command.
- Project-wide file search.
- Workspace settings + per-language config.
- Больше grammars/language configs.
- **Критерий выхода:** редактирование Rust с rust-analyzer ощущается solid (diagnostics, completion, goto-def).

### M3 — Productivity & Polish

**Цель:** ощущение daily-driver.

- Полировка multi-cursor, code actions, rename, references.
- Tabs/splits, multiple panes.
- Git gutter (базовые diff markers).
- Полная система тем (dark/light + user themes).
- Декларативные расширения (themes, grammars, snippets).
- Search/replace по workspace.
- Performance hardening и поведение на больших файлах.
- **Критерий выхода:** стабильное ежедневное использование для Rust/TOML/Markdown проектов.

### M4+ — Extensibility & Ecosystem (позже)

- WASM extension host & plugin API.
- Встроенный терминал.
- Исследование debugger (DAP).
- Remote/workspace extensions.
- Дистрибуция расширений.

---

## Ключевые технические решения (сводка)

| Решение | Выбор | Обоснование |
|---|---|---|
| Язык | Rust (stable) | Бренд, производительность, безопасность |
| GUI | GPUI | Доказанная editor-grade производительность; нативный GPU rendering |
| Граница core/UI | Строгое разделение crates | Портируемость, тестируемость, контроль рисков |
| Text buffer | ropey | Простой, быстрый, проверен для text editing |
| Syntax | tree-sitter | Инкрементальный, структурный, экосистема |
| Language smarts | LSP (`lsp-types`) | Стандарт, language-agnostic |
| Async runtime | Tokio | Экосистема process/IO для LSP и fs tasks |
| Формат config | TOML | Читаемый, Rust-friendly |
| Extensions | Сначала декларативные, потом WASM | Safe-by-default, постепенная мощность |
| Приоритет платформ | Windows first, cross-platform design | Соответствует текущей dev-среде; без lock-in |

---

## Открытые вопросы (решить в ходе M0/M1)

- **GPUI на Windows**: подтвердить production viability, IME, font fallback и rendering path.
- **Выбор async runtime**: Tokio vs smol в зависимости от executor model GPUI (не конфликтовать с UI runtime).
- **Стек text shaping**: опираться на встроенный text system GPUI vs прямую интеграцию cosmic-text для editor-specific контроля.
- **Font fallback и лигатуры**: определить поведение для JetBrains Mono + fallback chains.
- **Политика CRLF/LF и encoding**: UTF-8 по умолчанию, сохранять line endings; определить правила нормализации.
- **Стратегия больших файлов**: точные пороги и какие фичи деградируют gracefully.
- **Базовая accessibility**: минимальные обязательства по screen-reader/keyboard/accessibility на milestone.

---

*Этот документ — живой дизайн-артефакт. Обновлять его по мере того, как M0 spikes дают конкретные решения.*
