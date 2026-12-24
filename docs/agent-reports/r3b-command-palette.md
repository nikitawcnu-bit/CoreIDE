# R3B: Command Palette / Actions — дизайн под реальный рабочий процесс CoreIDE

**Статус:** proposal (без изменений кода)  
**Дата:** 2026-12-24  
**Основание:** текущее состояние `src/main.rs` + продуктовые документы (`PRODUCT_SPEC.md`, `EDITOR_UX.md`, `UI_LAYOUT.md`, `COREPAIR.md`)

## 1. Зачем это нужно

CoreIDE позиционируется как keyboard-first, быстрый desktop-инструмент. Для такого продукта палитра команд — не «фича для галочки», а основной способ добраться до действия без мыши и без блуждания по меню.

Сейчас в `src/main.rs` уже есть зачаток:
- `Ctrl+P` открывает палитру;
- есть статический список `command_actions()` (18 действий);
- есть строка команд (`execute_command`) с текстовыми командами (`help/open/theme/font/...`);
- действия выполняются через `run_action(id)`.

Этого достаточно для демо, но недостаточно для реальной работы: команды не покрывают рабочие сценарии, нет контекстной доступности, нет режимов (файл/строка/символ), нет истории/ранжирования, нет единой модели «действие = команда = пункт меню = хоткей».

## 2. Наблюдения по текущей реализации (факт)

Из `src/main.rs`:

- Палитра: `command_palette_open`, `command_palette_query`, `command_palette_selected`, фильтр по `label/detail/id` через `to_lowercase().contains(...)`.
- Действия жёстко перечислены в `command_actions()` (`open`, `save`, `find`, `toggle_*`, `settings`, `account`, `sync` и т.д.).
- Выполнение раздвоено: часть через `run_action`, часть через текстовый парсер `execute_command`.
- Лог действий есть (`action_log`), но это технический лог, не пользовательская обратная связь.
- `sync` — placeholder (локальный), CorePair/MCP действия в палитре отсутствуют.
- Нет различия между «команда» и «перейти к файлу». `Ctrl+P` сейчас = command palette, хотя в UX-доке также заложен Quick Open (`Ctrl+P`) и Command Palette (`Ctrl+Shift+P`).

Риск текущего направления: если наращивать список строками, палитра быстро станет шумной и непредсказуемой.

## 3. Цели дизайна

1. **Один реестр действий** для UI, хоткеев, палитры и командной строки.
2. **Быстрый доступ к реальным задачам**: открыть проект/файл, сохранить, найти, переключить вкладку, настроить редактор, проверить CorePair.
3. **Предсказуемость**: одинаковые названия, одинаковый результат, видимый хоткей.
4. **Контекстность**: показывать только применимые действия (или показывать серыми с причиной).
5. **Без магии**: обычный фильтр/ранжирование, прозрачные источники команд.
6. **Расширяемость**: новые команды добавляются данными, а не копипастом в 4 места.

Не-цели (пока): AI-генерация команд, «умный» агент внутри палитры, облачная синхронизация истории команд.

## 4. Реальные workflow CoreIDE, которые должна покрывать палитра

### WF-1. Быстрый старт/контекст проекта
- Открыть папку проекта.
- Открыть недавний файл/папку.
- Создать новый файл/вкладку.
- Понять, где я: путь, язык, сохранено/нет.

### WF-2. Ежедневное редактирование
- Сохранить / Save As / Save All (позже).
- Закрыть вкладку, переоткрыть закрытую (позже).
- Переключение вкладок, next/prev, перейти к вкладке по имени.
- Find in file, Go to line.
- Переключить wrap, язык файла, табы/пробелы (когда появится).

### WF-3. Навигация по проекту
- Quick Open файла по имени (`Ctrl+P`).
- Переключиться на explorer/search/settings.
- Reveal active file in explorer (позже).

### WF-4. Запуск/проверка (локальный цикл)
- Показать/скрыть нижнюю панель (Problems/Output/Terminal).
- Команды-заглушки под будущие task runner: `Run`, `Run Last Task`, `Open Terminal` (пока — явный статус «не настроено», без притворства).

### WF-5. Настройка под себя
- Theme dark/light, font size +/-/reset.
- Toggle sidebar/panel/minimap (когда появится).
- Открыть settings.

### WF-6. Аккаунт / CorePair / mobile companion
- Открыть Account.
- Проверить статус CorePair (локально): URL/health.
- Скопировать/открыть адрес mobile web (`/mobile`) (когда есть интеграция).
- Создать pairing code / показать статус pairing (когда desktop подключён к CorePair).
- Показать список устройств/агентов (read-only сначала).

Важно: действия WF-6 не должны ломать local-first режим. Если CorePair не настроен, команда честно сообщает, что нужно настроить URL/сервер.

## 5. Единая модель действия

Один канонический объект (концептуально):

```text
Action {
  id: "file.save"                    // стабильный, namespaced
  title: "File: Save"                 // человекочитаемо, с префиксом категории
  category: File|Edit|View|Go|Run|Settings|Account|CorePair|Help
  keywords: ["save", "write", "disk", "сохранить"]
  kind: command | toggle | prompt | navigation
  keybinding: Ctrl+S (optional)
  when: fn(AppState) -> Availability    // Enabled | Disabled(reason) | Hidden
  run: fn(&mut App) -> ActionResult
  source: builtin | corepair | workspace | extension (позже)
  payload_schema: none | string | number | choice (позже)
}
```

Правила:
- `id` стабилен (для истории, ремапа хоткеев, телеметрии позже).
- `title` — каноническое имя везде (палитра, меню, статус).
- `run_action` и `execute_command` используют один реестр; текстовая команда — лишь альтернативный ввод.
- Команда возвращает `ActionResult`: `Ok(message?) | Error(user_message)`.

## 6. Таксономия команд (MVP + следующий шаг)

Ниже — практический набор. [MVP] = можно сделать на текущей архитектуре без LSP/git/терминала.

### 6.1 File
- [MVP] `file.new` — File: New File
- [MVP] `file.open` — File: Open File...
- [MVP] `file.openFolder` — File: Open Folder...
- [MVP] `file.save` — File: Save
- [MVP] `file.saveAs` — File: Save As...
- [MVP] `file.closeTab` — File: Close Active Tab
- [MVP] `file.reopenClosed` — File: Reopen Closed Tab (след.)
- [MVP] `file.copyPath` — File: Copy Active File Path
- [MVP] `file.revealInExplorer` — File: Reveal in Explorer (след.)

### 6.2 Edit / Find
- [MVP] `edit.find` — Edit: Find in File
- [MVP] `edit.findNext` — Edit: Find Next
- [MVP] `edit.findPrevious` — Edit: Find Previous
- [MVP] `edit.goToLine` — Go: Go to Line...
- [след.] `edit.replace` — Edit: Replace in File
- [след.] `edit.formatDocument` — Edit: Format Document (когда появится форматтер/языковой backend)

### 6.3 Tabs / Navigation
- [MVP] `tabs.next` — View: Next Tab
- [MVP] `tabs.previous` — View: Previous Tab
- [MVP] `tabs.switchTo` — Go: Switch to Tab... (prompt-список открытых вкладок)
- [MVP] `go.quickOpen` — Go: Go to File... (Quick Open, отдельный режим)

### 6.4 View / Layout
- [MVP] `view.toggleSidebar` — View: Toggle Sidebar
- [MVP] `view.toggleBottomPanel` — View: Toggle Bottom Panel
- [MVP] `view.toggleWordWrap` — View: Toggle Word Wrap
- [MVP] `view.toggleTheme` — View: Toggle Theme
- [MVP] `view.zoomIn` / `view.zoomOut` / `view.resetZoom` — View: Font Size ...
- [MVP] `view.focusExplorer` / `view.focusEditor` / `view.focusSearch` (фокус-переходы)
- [след.] `view.resetLayout` — View: Reset Layout

### 6.5 Search / Project
- [MVP] `search.open` — Search: Open Search Panel
- [след.] `search.findInFiles` — Search: Find in Files (после индекса/поиска по проекту)
- [след.] `search.replaceInFiles` — Search: Replace in Files (осторожно, с preview)

### 6.6 Run / Terminal (честные заглушки только там, где полезно)
- [MVP] `panel.problems.focus` — Problems: Focus
- [MVP] `panel.output.focus` — Output: Focus
- [след.] `terminal.toggle` — Terminal: Toggle (когда будет реальный терминал)
- [след.] `task.run` — Run: Run Task... (интеграция с runner/cargo)

Принцип: не добавлять «Run Build» если он ничего реального не делает. Лучше «Open Output» и «Copy Last Error».

### 6.7 Settings / Account / CorePair
- [MVP] `settings.open` — Settings: Open
- [MVP] `account.open` — Account: Open
- [MVP] `account.syncLocal` — Account: Sync Local Profile (текущее поведение, назвать честно)
- [след.] `corepair.configureUrl` — CorePair: Set Server URL
- [след.] `corepair.checkHealth` — CorePair: Check Server Health
- [след.] `corepair.openMobilePanel` — CorePair: Open Mobile Panel
- [след.] `corepair.createPairCode` — CorePair: Create Pairing Code
- [след.] `corepair.copyPairCode` — CorePair: Copy Pairing Code
- [след.] `corepair.refreshAgents` — CorePair: Refresh Agents

### 6.8 Help / Diagnostics
- [MVP] `help.showShortcuts` — Help: Show Keyboard Shortcuts
- [MVP] `help.openDocs` — Help: Open Documentation
- [MVP] `help.about` — Help: About CoreIDE
- [MVP] `dev.reloadTheme` (dev) / `dev.showLogs` — Diagnostics: Show Output

## 7. UX палитры

### 7.1 Режимы ввода

Одна строка ввода, режим определяется префиксом:

| Ввод | Режим | Поведение |
|---|---|---|
| `Ctrl+Shift+P` или `>` | Commands | Действия/команды |
| `Ctrl+P` (без префикса) | Quick Open | Файлы проекта/недавние/открытые вкладки |
| `:` | Go to line | `:42`, `:42:10` |
| `@` | Symbols in file | позже (когда появится индекс символов) |
| `#` | Symbols in workspace | позже |
| `?` | Help | подсказка по режимам и хоткеям |

Поведение по умолчанию:
- `Ctrl+P` открывает **Quick Open** (файлы). Это соответствует ожиданиям и текущему тексту в `EDITOR_UX.md`.
- `Ctrl+Shift+P` открывает **Command Palette** (команды). 
- Если пользователь в Quick Open введёт `>`, режим переключается на Commands без закрытия окна.

### 7.2 Внешний вид и взаимодействие

- Overlay по центру верхней части editor area (не весь экран).
- Поле ввода всегда в фокусе.
- Список результатов: 8–12 видимых строк, скролл.
- Строка результата: `Title` + тусклая `Category/Detail` справа + хоткей справа (если есть).
- Подсветка совпавших символов в title (умеренно, без кислотных цветов).
- Пустой запрос: показывать recent (MRU) + релевантные контекстные команды.

Клавиши:
- `Up/Down` — выбор.
- `Enter` — выполнить.
- `Tab` — автодополнить/переключить режим (не вставлять таб в редактор, пока палитра открыта).
- `Esc` — закрыть палитру; если был режим не по умолчанию, первый Esc возвращает в default режим (опционально, но удобно).
- `Ctrl+Enter` — выполнить в альтернативном режиме (позже: открыть файл в split).

### 7.3 Состояния

- **Empty**: «Введите запрос или выберите действие».
- **No results**: «Ничего не найдено» + подсказка сменить режим (`Backspace` убирает префикс).
- **Disabled action**: видна, но серым; в detail причина (`Нет открытой папки`, `CorePair не настроен`).
- **Error**: палитра закрывается или остаётся открытой в зависимости от типа ошибки; ошибка показывается в status bar / output, не модальным окном.
- **Long-running** (будущее): статус внизу палитры/в status bar (`Checking CorePair...`).

## 8. Поиск и ранжирование

### 8.1 Нормализация

- case-insensitive;
- trim;
- поддержка кириллицы и латиницы в keywords (`сохранить` -> `file.save`);
- поиск по `title + keywords + category + id`.

### 8.2 Скоринг (простой, прозрачный)

Порядок кандидатов:
1. Exact match по id/title.
2. Prefix match по title.
3. Word-boundary match.
4. Fuzzy subsequence match.
5. Match только в keywords/detail.

Бусты:
- +recent (MRU по `action_id`, последние 20).
- +context (например, при открытом find/dirty file предлагать `Save`, `Find Next`).
- -disabled (disabled команды ниже enabled, но не скрыты, если запрос явно совпал).

Для MVP достаточно простого скоринга без сложного индекса: действий < 200, файлов в Quick Open < 10k (позже — индекс).

### 8.3 Примеры запросов

- `sav` -> File: Save, Save As...
- `theme` -> Toggle Theme, Theme: Dark (если появятся явные)
- `пап` / `fold` -> Open Folder
- `pair` -> CorePair actions
- `:120` -> переход на строку
- `main.rs` (в Quick Open) -> `src/main.rs`

## 9. Контекст и правила доступности (`when`)

| Действие | Условие |
|---|---|
| Save | активная вкладка есть; disabled если уже сохранено и путь известен (или просто enabled) |
| Save As | активная вкладка есть |
| Close Tab / Next / Prev | есть вкладки |
| Find / Go to line | есть активный текстовый редактор |
| Copy Path | у активной вкладки есть путь |
| Reveal in Explorer | есть путь и открыт workspace root |
| Open Folder actions | всегда доступны |
| CorePair actions | доступны; при отсутствии URL/сервера показывают понятную ошибку/настройку |
| Toggle Theme/Wrap/Sidebar | всегда доступны |

Disabled-команды не должны исчезать молча: пользователь учится продукту через палитру.

## 10. Интеграция в текущую архитектуру (без переписывания всего)

Текущее: `command_actions()` + `run_action()` + `execute_command()`.

Предлагаемый переход:

### Шаг A (минимальный)
- Ввести `ActionRegistry` (в `main.rs` или отдельный модуль позже).
- Перевести `command_actions()` в реестр с метаданными (`category`, `keywords`, `keybinding`, `enabled`).
- `run_action(id)` остаётся точкой выполнения, но вызывается через реестр.
- `execute_command()` парсит только алиасы/режимы и резолвит в `action_id`.

### Шаг B
- Разделить `Ctrl+P` (Quick Open) и `Ctrl+Shift+P` (Commands).
- Добавить список источников для Quick Open: открытые вкладки + recent files + файлы workspace.
- Добавить MRU для команд.

### Шаг C
- Вынести action system в модуль (`actions.rs`/`command_palette.rs`) когда `main.rs` станет слишком большим.
- Добавить контекстные провайдеры (workspace/CorePair).

Маппинг на текущие ID (совместимость):

| Текущий id | Новый id |
|---|---|
| `open` | `file.open` |
| `open_folder` | `file.openFolder` |
| `save` | `file.save` |
| `save_as` | `file.saveAs` |
| `new` | `file.new` |
| `close_tab` | `file.closeTab` |
| `next_tab` | `tabs.next` |
| `prev_tab` | `tabs.previous` |
| `find` | `edit.find` |
| `toggle_sidebar` | `view.toggleSidebar` |
| `toggle_panel` | `view.toggleBottomPanel` |
| `toggle_wrap` | `view.toggleWordWrap` |
| `toggle_theme` | `view.toggleTheme` |
| `settings` | `settings.open` |
| `account` | `account.open` |
| `explorer` | `view.focusExplorer` |
| `sync` | `account.syncLocal` |
| `clear_recent` | `file.clearRecent` |

## 11. Командная строка и палитра: не два разных мира

Сейчас есть верхнее поле `Command...` (`help / open / theme dark / font +`). Его стоит сохранить как быстрый ввод, но сделать его thin-wrapper над реестром:

- `help` -> открывает палитру в режиме Help или печатает список.
- `theme dark` / `font +` -> резолвятся в actions/параметризованные команды.
- неизвестная команда -> не просто лог, а предложение ближайших команд.

В перспективе это поле можно убрать/спрятать, оставив только палитру + status bar, чтобы не дублировать UI.

## 12. Обратная связь пользователю

Каждое действие должно давать понятный результат:

- Успех: короткий статус (`Saved: src/main.rs`, `Theme: Light`, `Folder opened`).
- Нет эффекта: честно (`Nothing to save`, `No previous tab`).
- Ошибка: причина + следующее действие (`Cannot open file: permission denied`).

Канал обратной связи:
- status bar (основной);
- output/log panel (детали);
- не использовать `println!` для UX-ошибок.

## 13. Keybindings (предлагаемый минимум)

| Действие | Хоткей |
|---|---:|
| Quick Open (files) | `Ctrl+P` |
| Command Palette | `Ctrl+Shift+P` |
| Open File | `Ctrl+O` |
| Open Folder | `Ctrl+K Ctrl+O` (или позже) |
| Save | `Ctrl+S` |
| Save As | `Ctrl+Shift+S` |
| New File | `Ctrl+N` |
| Close Tab | `Ctrl+W` |
| Next/Prev Tab | `Ctrl+Tab` / `Ctrl+Shift+Tab` |
| Find | `Ctrl+F` |
| Go to Line | `Ctrl+G` |
| Settings | `Ctrl+,` |
| Toggle Sidebar | `Ctrl+B` |
| Toggle Bottom Panel | `Ctrl+J` |

Примечание: часть уже есть; важно синхронизировать хоткеи в подсказках, палитре и реальной обработке ввода.

## 14. План внедрения (по инкрементам)

### P0 — наведение порядка (1–2 прохода)
- Развести `Ctrl+P` (files) и `Ctrl+Shift+P` (commands).
- Добавить категории/хоткеи в отображение палитры.
- Добавить недостающие базовые команды: `Go to Line`, `Copy Path`, `Show Shortcuts`, `Open Docs`.
- Унифицировать `execute_command` и `run_action`.

Критерий готовности: любую базовую операцию из WF-1/WF-2 можно выполнить без мыши.

### P1 — реальный workflow
- Quick Open по recent + workspace files.
- MRU команд.
- Контекстная доступность (`when`) и причины disabled.
- Переключение вкладок через палитру.

Критерий: пользователь может открыть папку, найти файл, отредактировать, сохранить, переключиться — только клавиатурой.

### P2 — CorePair/runner интеграция
- Команды CorePair (health/pairing/mobile URL) с явными состояниями.
- Команды task runner/terminal (когда появится backend).
- История/журнал действий с фильтром.

Критерий: палитра становится точкой входа и для локальной работы, и для companion-флоу.

## 15. Критерии приёмки

- Палитра открывается за один кадр, без заметной задержки на типовом проекте.
- Фильтрация даёт стабильный порядок результатов (одинаковый запрос -> одинаковый список).
- Для каждой команды есть понятный title; для опасных/недоступных — понятная причина.
- Хоткеи в UI совпадают с фактическими обработчиками.
- Нет «мёртвых» команд: если функция не реализована, команда либо отсутствует, либо помечена честно и не ломает поток.
- Добавление новой команды требует правки в одном месте (реестр) + реализация обработчика.

## 16. Риски и как их избежать

- **Раздувание `main.rs`**: вынести palette/actions в модуль на P1.
- **Дублирование командных путей**: запретить прямые вызовы мимо реестра для новых действий.
- **Путаница Ctrl+P**: явно разделить Quick Open и Command Palette в коде и документации.
- **Фальшивые действия** (`Sync`, будущий `Run`): честные названия и состояния.
- **Шум в списке**: категории, MRU, контекстный буст, скрытие нерелевантных режимов.

## 17. Итоговое предложение

Для CoreIDE палитра команд должна быть «панелью реальной работы», а не списком случайных кнопок. Минимально достаточный следующий шаг: единый реестр действий + разделение Quick Open/Commands + контекстная доступность + честные CorePair/runner статусы. Это даст ощущение собранного инструмента уже на текущем MVP, без притворства в нереализованные функции.
