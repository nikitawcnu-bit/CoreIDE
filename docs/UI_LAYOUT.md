# CoreIDE — UI Layout (фактическая схема)

> Документ описывает **текущую** раскладку интерфейса по коду (`src/main.rs`, `src/theme.rs`).
> Это не целевой макет «IDE мечты», а фактическая карта того, что есть сейчас.

## 1. Общие параметры окна

| Параметр | Значение (код) |
|---|---:|
| Заголовок окна ОС | `CoreIDE` |
| Начальный размер viewport | `1400 x 900` px |
| Минимальный размер viewport | `980 x 640` px |
| Фреймворк UI | `eframe/egui` (native) |
| Тема по умолчанию | Тёмная, seed `#7AA2F7` (`[122, 162, 247]`) |
| Стиль | Material-подобные роли + glass-поверхности (sheen/highlight/border/shadow) |

Источник: `main()` + `Settings::default()` + `theme::MaterialTheme::from_seed`.

## 2. Структура экрана (ASCII)

```text
+--------------------------------------------------------------------------------------+
| TOP BAR (egui TopBottomPanel::top, glass)                                            |
| CoreIDE  local text editor   [New][Open][Save][Save As] | Command [........]  [Dark][Palette][Settings][Account] |
| Tip: Ctrl+P command palette, Ctrl+F find, Ctrl+S save                                |
+-----------+--------------------------------------------------------------------------+
| SIDEBAR   | CENTRAL EDITOR AREA (CentralPanel)                                       |
| (left,    | [tab *main.rs x] [tab app.rs x] [+]                                      |
| resizable | ------------------------------------------------------------------------ |
| default   | [path] [Copy path] [Language ▼] [Auto]                 [Spaces:4][Bytes] |
| 300px)    | [Find: ______________________] [Prev][Next][Close]  N/M matches (opt.)    |
|           | ------------------------------------------------------------------------ |
| Explorer/ | |  1 | fn main() {                                                       | |
| Settings/ | |  2 |     ...                                                           | |
| Account   | |  3 | }                                                                 | |
| tabs      | |    | (multiline code editor, scroll both, optional line numbers)       | |
|           | ------------------------------------------------------------------------ |
+-----------+--------------------------------------------------------------------------+
| BOTTOM PANEL (TopBottomPanel::bottom, resizable, default 190px)                     |
| [Terminal][Problems][Output]                                                    [Hide]|
| panel content...                                                                     |
+--------------------------------------------------------------------------------------+
| STATUS BAR (TopBottomPanel::bottom, glass)                                           |
| <status message>                         <file> <lang> <Saved/Unsaved> Ln/Col ...    |
+--------------------------------------------------------------------------------------+
```

Примечание: боковая и нижняя панели могут быть скрыты настройками.

## 3. Верхняя панель (Top Bar)

- Тип: `TopBottomPanel::top("top_bar")`.
- Фон/рамка: `glass_frame(..., glass_panel, radius 0, strong_shadow=true)` + `stroke glass_border`.
- Внутренние отступы: `14 x 10`.
- Содержимое (слева направо):
  - Бренд: `CoreIDE` (размер 22, semibold, цвет `primary`) + подпись `local text editor` (small, muted).
  - Кнопки действий: `New`, `Open`, `Save`, `Save As` (`material_button`, primary только для `New`).
  - Разделитель.
  - Метка `Command` + однострочное поле (ширина ~260 px, hint: `help / open / theme dark / font +`).
  - Правая группа: `Dark/Light` (toggle темы), `Palette`, `Settings`, `Account`.
- Вторая строка: подсказка `command_hint` (small, muted).
- Поведение командной строки: команда выполняется по `Enter` (когда поле теряет фокус с нажатием Enter).

## 4. Центральная область редактора

Тип: `CentralPanel` с фоном `theme.background` и отступом `12`.

### 4.1 Строка вкладок (`draw_tabs`)
- Горизонтальный `wrapped`-layout.
- Для каждой вкладки:
  - Текст: `* <name>` для dirty, иначе `<name>`.
  - Кнопка закрытия `x`.
  - Hover tooltip: `<title> | <language>`.
  - Активная вкладка: более плотный glass-fill с примесью `primary_container`, акцентная обводка (`focus_ring`), внутренний glow, нижняя акцентная линия.
  - Неактивная вкладка: более прозрачная glass-поверхность.
- В конце — кнопка `+` (создать вкладку).

### 4.2 Заголовок редактора (над текстом)
- Отдельная glass-карточка (радиус 12, border + shadow).
- Слева: полный путь файла (или `(unsaved)`), кнопка `Copy path` (если путь есть).
- Далее: `Language` + `ComboBox` выбора языка + кнопка `Auto`.
- Справа: `Spaces: N`, `Bytes: N`.

### 4.3 Панель поиска (опционально)
- Показывается только при `find_open == true` (Ctrl+F / команда / действие).
- Glass-карточка (радиус 10).
- Содержимое: метка `Find`, поле ввода (ширина ~240 px, hint), кнопки `Prev`/`Next`/`Close`, счётчик (`N/M matches`, `No matches`, или `Type to search`).
- Поведение: ввод обновляет совпадения; Enter — next, Shift+Enter — prev.

### 4.4 Область текста
- Внешняя рамка редактора: glass (`surface_container_low` mix), radius 14, inner margin 10x10.
- Для больших файлов показывается предупреждение о упрощённой подсветке.
- Внутри: `ScrollArea::both` (без авто-сжатия), горизонтальный layout:
  1. **Gutter номеров строк** (опционально, `line_numbers`):
     - отдельный read-only multiline `TextEdit`;
     - ширина рассчитывается по числу цифр (примерно 44–90 px);
     - monospace, цвет muted.
  2. Вертикальный разделитель.
  3. **Основной редактор**:
     - `TextEdit::multiline`, `code_editor()`, `desired_rows(34)`, ширина `f32::INFINITY`;
     - monospace-шрифт (`font_size` из настроек);
     - перенос контролируется `word_wrap`;
     - подсветка через syntect layouter (или plain text для больших файлов).

## 5. Левая боковая панель (Sidebar)

- Тип: `SidePanel::left("sidebar")`, resizable, default width `300.0`.
- Frame: glass panel, radius 0, inner margin `12`.
- Вкладки: `Explorer`, `Settings`, `Account`.

### 5.1 Explorer
- Заголовок `Explorer` + кнопка `Refresh`.
- Текущий путь (`explorer_dir`).
- Кнопки: `Up`, `Open folder...`, `Open file...`, `Locate active`.
- Список файлов/папок (scroll, max height ~300):
  - `[D]` для папок, `[F]` для файлов;
  - активный открытый файл подсвечивается как selected;
  - клик по папке открывает папку, по файлу — открывает файл.
- Блок `Recent files` (до 10 записей в списке) + `Clear`.

### 5.2 Settings
- Карточка `Appearance`: seed color, dark mode, line numbers, word wrap, show sidebar, show bottom panel, auto-detect language.
- Карточка `Editor`: `Font size` (10–28), `Tab size` (2–8).
- Кнопки `Save settings`, `Reset`.
- Отображение пути к файлу настроек и подсказка по горячим клавишам.

### 5.3 Account
- Карточка локального аккаунта (заглушка): статус, email, display name, Sign in/out, Sync.
- Блок `Status` / `Last sync`.
- Примечание в UI: «local UI stub. A real backend can be connected later».

## 6. Нижняя панель (Bottom Panel)

- Тип: `TopBottomPanel::bottom("bottom_panel")`, resizable, default height `190.0`.
- Frame: glass panel, radius 0, inner margin `10`.
- Вкладки: `Terminal`, `Problems`, `Output` + кнопка `Hide`.

### 6.1 Terminal
- Встроенного терминала нет.
- Показывается текст-заглушка: «Terminal is not embedded yet.» и подсказка `cargo check`.

### 6.2 Problems
- Простая диагностика состояния редактора (не LSP):
  - количество несохранённых файлов + список;
  - предупреждение о большом активном файле (упрощённая подсветка);
  - предупреждение, если путь активного файла отсутствует на диске.
- Если проблем нет: «No problems detected.»

### 6.3 Output
- Заголовок `Activity log`.
- Краткая строка текущих параметров (theme/font/auto language).
- Scroll-область с последними сообщениями журнала (до 60 отображается, хранится до 200).

## 7. Строка состояния (Status Bar)

- Тип: `TopBottomPanel::bottom("status_bar")`.
- Frame: glass panel, inner margin `14 x 6`.
- Слева: текущее сообщение статуса (`self.status`), цвет warning при dirty.
- Справа (в порядке справа налево в коде): `CoreIDE 0.1.0`, `UTF-8`, `Spaces: N`, `Lines: N`, `Ln X, Col Y`, `Saved/Unsaved`, язык, имя вкладки.

## 8. Палитра команд (overlay)

- Открывается по `Ctrl+P` или кнопке `Palette`.
- `egui::Window` «Command Palette», не collapsible, не resizable.
- Якорь: `CENTER_TOP`, смещение `[0, 80]`.
- Минимальная ширина: `560 px`.
- Стиль: glass/popover (скругление/тень/обводка из theme glass style), дополнительная линия-блик сверху.
- Содержимое: строка поиска, список действий (до 10), блок Recent files.
- Управление: ввод фильтрует, стрелки выбирают, Enter запускает действие/команду, Esc закрывает.

## 9. Визуальный стиль (соответствие theme/index)

- **Material-подобная палитра ролей** генерируется из seed-цвета (`MaterialTheme::from_seed`).
- **Liquid glass** в UI: полупрозрачные панели (`glass/glass_panel/...`), мягкие тени, верхние блики (`paint_glass_sheen`), тонкий внешний glow (`paint_panel_glow`), акцентные линии на активных элементах.
- **Скругления:** панели/карточки 10–14 px, кнопки pill-like (radius 18).
- **Акцент по умолчанию:** синий seed `#7AA2F7` (dark theme default), подбираемые роли/контейнеры вычисляются темой.

## 10. Что не входит в текущий layout

В текущей раскладке отсутствуют: activity bar в стиле VS Code, меню-бар File/Edit/View, встроенный терминал-эмулятор, minimap, split editor groups, breadcrumbs, git-панель, панель расширений, правая auxiliary panel.
