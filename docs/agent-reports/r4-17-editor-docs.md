# R4-17 — Документация редактора и раскладки (факт по коду)

## Область
- `docs/EDITOR_UX.md`
- `docs/UI_LAYOUT.md`
- `docs/mockup.html`

Код-источники (только чтение): `src/main.rs`, `src/theme.rs`, `docs/index.html` (для сверки визуального стиля).

## Что было не так до правки
- `docs/EDITOR_UX.md` и `docs/UI_LAYOUT.md` описывали целевой/aspirational UX (minimap, breadcrumbs, multi-cursor, LSP, split-view, terminal emulator, git UX и т.п.) как будто это часть текущего поведения.
- `docs/mockup.html` был повреждён (кракозябры/битая кодировка текста) и показывал несуществующий UI (activity bar VS Code-стиля, minimap, breadcrumbs, terminal output, статус rust-analyzer и т.д.), не совпадающий с реальной раскладкой.

## Что сделано
1. **`docs/EDITOR_UX.md` переписан по факту реализации.**
   - Зафиксированы реальные возможности: вкладки (открыть/сохранить/закрыть/грязное состояние/повторное закрытие для dirty), редактор на `egui::TextEdit` с monospace, номера строк, word wrap, tab-to-spaces, подсветка syntect с кэшем и упрощением для больших файлов (>200KB или >4000 строк), выбор/автоопределение языка.
   - Описаны реальные поиск (`Ctrl+F`, Prev/Next, Enter/Shift+Enter, счётчик совпадений, переход курсора), командная строка и command palette (`Ctrl+P`, фильтр, стрелки/Enter, recent files, выполнение текстовой команды).
   - Описаны реальные панели: Explorer/Settings/Account, Terminal/Problems/Output (Terminal — заглушка, Problems — локальные проверки, Output — activity log).
   - Добавлен явный раздел «Вне текущей реализации» (LSP, встроенный терминал, git, minimap, breadcrumbs, split, drag tabs, multi-cursor и т.д.).

2. **`docs/UI_LAYOUT.md` переписан как фактическая схема раскладки.**
   - Привязано к реальным контейнерам egui: top bar, left side panel, central panel, bottom panel, status bar.
   - Указаны реальные размеры/параметры из кода: окно 1400x900 (min 980x640), sidebar default 300px (resizable), bottom panel default 190px (resizable), inner margins, editor desired_rows=34, command palette anchor CENTER_TOP [0,80], min width 560px.
   - Описаны реальные зоны: бренд/кнопки/командная строка/быстрые переключатели сверху; вкладки + header редактора + find bar + code editor в центре; Explorer/Settings/Account слева; Terminal/Problems/Output снизу; статус-бар с путём/языком/Ln,Col/bytes/lines/UTF-8.
   - Отдельно перечислено, чего в текущем layout нет.

3. **`docs/mockup.html` пересобран заново.**
   - Убраны кракозябры; файл сохранён в UTF-8 (проверка: без U+FFFD).
   - Макет приведён к реальной компоновке текущего приложения (те же зоны/элементы, без вымышленных панелей).
   - Визуальный стиль сделан в духе Material You + Liquid Glass: тёмная тема по умолчанию (seed `#7AA2F7`, как в `Settings::default()`/`theme.rs`), стеклянные панели, мягкие тени, световые границы/блики, скругления, акцентный primary.
   - Без внешних зависимостей и битых ссылок (только локальный HTML/CSS).

## Проверки
- Проверено отсутствие символов замены UTF-8 (U+FFFD) в трёх изменённых файлах.
- Проверено наличие ключевых русских секций/фраз в `EDITOR_UX.md` и `UI_LAYOUT.md` через UTF-8 чтение.
- Визуальная/структурная сверка выполнена по коду (`src/main.rs`, `src/theme.rs`) и по стилю `docs/index.html`.

## Ограничения / примечания
- В консоли PowerShell русские строки могут отображаться некорректно из-за codepage, но содержимое файлов сохранено в UTF-8.
- Документы намеренно фиксируют только текущее состояние MVP; roadmap/идеи не заявлены как реализованные.
- `git commit` не выполнялся. Другие файлы не изменялись.
