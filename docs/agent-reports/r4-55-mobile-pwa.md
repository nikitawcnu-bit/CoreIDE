# R4-55 — Mobile web: PWA/установимость и UX-полировка

**Агент:** r4-55 (subagent 55, round 4)  
**Владелец файла:** `corepair-server/static/mobile.html` (единственный изменённый кодовый файл)  
**Статус:** выполнено

## Цель

Довести mobile web до «приятного устанавливаемого»: корректные meta, manifest без отдельного endpoint, favicon в стиле Liquid Glass, мелкая UX-полировка без поломки функциональности (auth, pairing, agents, MCP).

## Что сделано

### 1) Meta и PWA-признаки (`<head>`)

- `title` приведён к консистентному виду: `CorePair` (совпадает с шапкой `<h1>CorePair</h1>`).
- Добавлен `meta name="description"` с понятным описанием панели.
- Добавлен `meta name="color-scheme" content="dark light"` (страница реально поддерживает обе темы).
- `meta name="theme-color"` сохранён (по умолчанию `#091224` для тёмной темы).
- Добавлен `meta name="mobile-web-app-capable" content="yes"` (в дополнение к уже существующему Apple-варианту).
- Сохранён `meta name="apple-mobile-web-app-capable" content="yes"`.
- Добавлен `meta name="apple-mobile-web-app-title" content="CorePair"`.
- Сохранён `meta name="apple-mobile-web-app-status-bar-style" content="black-translucent"` (совместим с safe-area insets, уже используемыми в layout).
- Сохранён `meta name="format-detection" content="telephone=no"`.

### 2) Theme-color для light/dark (корректность первого экрана)

- В раннем inline-скрипте (до первой отрисовки) после определения темы теперь выставляется `meta[name="theme-color"]`:
  - dark: `#091224`
  - light: `#dbe7ff`
- Существующая функция `applyTheme()` уже обновляла theme-color при переключении темы — оставлена без изменения логики (только проверена совместимость).
- Итог: цвет системной панели/адресной строки соответствует реальной теме и при первом рендере, и при переключении.

### 3) Manifest (inline, без нового endpoint)

- Добавлен `<link rel="manifest" href="data:application/manifest+json;base64,...">`.
- Отдельный endpoint не создавался (ограничение владения файлом).
- Manifest содержит: `name/short_name=CorePair`, описание, `start_url=./mobile.html`, `scope=./`, `display=standalone`, `background_color=#091224`, `theme_color=#091224`, `lang=ru`.
- Иконки в manifest: SVG data URI (any + maskable), чтобы не зависеть от отдельных файлов.

### 4) Favicon (inline SVG, Liquid Glass, буква "C")

- Добавлен `<link rel="icon" type="image/svg+xml" href="data:image/svg+xml;base64,...">`.
- SVG: скруглённый квадрат с градиентом (blue/violet/teal), стеклянная верхняя блик-подложка, тонкая светлая обводка, буква `C` (контурный path) в тёмном контрастном цвете + лёгкий светлый внутренний контур.
- Внешние файлы/ассеты не добавлялись.

### 5) Мелкая UX-полировка (стабильность)

- Заголовок страницы и шапка консистентны: `CorePair` / `CorePair`.
- Уменьшен визуальный «прыжок» статуса подключения:
  - для `.status-badge` добавлен `min-width` и центрирование (desktop);
  - для `#serverPillText` добавлен `min-width` и `text-align: center`.
- На мобильном брейкпоинте (`max-width: 420px`) существующее поведение сохранено (`status-badge` растягивается на ширину строки, `min-width: 0` переопределяет desktop-значение).
- Уже существующая стабилизация `#metaVersion/#metaMode` (min-width) не ломалась.

## Что намеренно не трогал

- Логику auth/pairing/agents/MCP, API-вызовы, обработчики кнопок, маршруты, серверный код.
- Не добавлял service worker/offline cache (это отдельный риск и не входило в задачу; требовался устанавливаемый/приятный web-полиш в рамках одного файла).
- Не менял тексты функциональных блоков, кроме консистентности заголовка страницы.

## Проверки

Выполнены локальные проверки файла `corepair-server/static/mobile.html`:

- UTF-8 читается, `U+FFFD` отсутствует, `????` отсутствует.
- Базовая структура на месте: `<!doctype html>`, `<head>...</head>`, `<body>...</body>`, закрывающий `</html>`.
- Ключевые meta/линки присутствуют: description, color-scheme, theme-color, mobile-web-app-capable, apple-mobile-web-app-capable/title/status-bar-style, icon, manifest, title.
- `theme-color` задан для обоих режимов в JS (`#091224` / `#dbe7ff`).
- Баланс тегов (грубая проверка по основным тегам) — без рассинхрона.
- Manifest data URI декодируется (base64 JSON): `name/short_name=CorePair`, `display=standalone`, `start_url=./mobile.html`, 2 иконки.
- Favicon data URI декодируется (base64 SVG), содержит путь буквы `C`.

## Ограничения / примечания

- Manifest и иконки встроены как data URI (требование задачи / ограничение владения одним файлом). Это рабочий вариант для installability/polish, но для «идеального» PWA в проде обычно используют отдельные статические файлы манифеста и PNG-иконок.
- Визуальная проверка в реальном браузере (A2HS prompt / иконка на домашнем экране / цвет статус-бара на устройстве) в этом запуске не выполнялась; проверена корректность разметки и данных.

## Git

- `git commit` не выполнялся (по правилу).
- Изменения ограничены: `corepair-server/static/mobile.html` и этот отчёт.
