# R4-19 — Второй проход по лендингу (site pass 2)

Дата: 2025-12-25  
Агент: r4-19 (subagent)  
Файл-владелец: `docs/index.html` (единственный).  
Контекст: после волны 1 (`docs/agent-reports/r4-03-site-glass.md`) — доводка до полировки без смены визуального направления.

## Что проверено

- Структура и якоря: `#top`, `#main`, `#features`, `#corepair`, `#preview`, `#status`, `#mobile`, `#download`, `#docs` — все цели существуют; skip-link ведёт на `#main`.
- Навигация/футер: aria-label на nav/footer/группах ссылок; внешние ссылки с `target="_blank" rel="noopener noreferrer"`; GitHub-ссылки ведут на `https://github.com/nikitawcnu-bit/CoreIDE` (15 вхождений в документе).
- Текст/кодировка: `lang="ru"`, `<title>` и `<meta name="description">` — валидный UTF-8 русский (проверено по байтам/Unicode-escape; отображение «кракозябр» в PowerShell — артефакт консольной кодировки, не файла). Текст не переписывался.
- Доступность: skip-link, focus-visible, семантика (header/nav/main/section/article/footer/table), alt/aria-hidden для декоративных изображений и SVG, подписи к mockup через `role="img"` + `aria-label`.
- Reduced motion: `prefers-reduced-motion: reduce` отключает анимации/переходы и включает `scroll-behavior:auto`.
- Баланс скобок/тегов: html/head/body/main/footer/section/div/table сбалансированы (проверено скриптом).

## Изменения (точечные)

### Мобильная адаптивность / переполнение
- Добавлен брейкпоинт `@media (max-width: 480px)` для малых телефонов: уменьшены отступы/радиусы/размеры шрифтов (hero, карточки, mockup, code-block, status-line, meta-row, nav), чтобы стеклянные карточки и код не вылезали.
- Уточнён `@media (max-width: 720px)`: компактнее hero/section/nav, `doc-list` складывается в колонку (название + подпись), футер уходит в колонку, выровнены отступы.
- На `<=980px` дополнительно скрыты декоративные `shard-3/4` (на `<=480px` скрыты `shard-1/2/ring`) для снижения визуального шума и нагрузки на маленьких экранах.
- Таблица статуса обёрнута в `.table-wrap` (`overflow-x:auto`, `tabindex="0"`, `role="region"`, aria-label) + `min-width` у таблицы — на узких экранах таблица прокручивается внутри карточки, а не ломает layout.
- Добавлены `min-width:0` для `.hero-copy` и `.split > *,.grid > *` (защита grid-детей от переполнения).
- Добавлен `overflow-wrap:break-word` на `body`.

### Навигация, якоря, скролл
- Добавлен `scroll-padding-top:84px` на `html` и `scroll-margin-top:84px` на `.hero`/`.section`, чтобы sticky-header не перекрывал заголовок при переходе по якорю.
- Ссылка бренда ведёт на `#top`, skip-link — на `#main` (без изменений, проверено).

### Фокус/hover/микрополировка интерактива
- `.nav-links a`: добавлен `transform` в `transition` (hover-подъём больше не «скачет»).
- `.brand`: добавлен `border-radius` для аккуратного focus-ring.
- `.footer-links a`: добавлен padding/transition и явный `:focus-visible` (в дополнение к глобальному правилу).
- `.doc-list a`: добавлен `:focus-visible` (видимое кольцо внутри списка документов).
- `.btn`: добавлен `-webkit-tap-highlight-color:transparent`.
- `.skip-link`: поддержка `:focus-visible` с тем же видимым состоянием.
- Добавлен `::selection` в тон accent (мелкая консистентность).

### Производительность CSS (аккуратно)
- На `<=480px` снижены blur для декоративных blob (`36px`) и для крупных стеклянных поверхностей (`hero-copy/card/mockup` до `16px`) — меньше стоимость композиции на мобильных при сохранении glass-эффекта.
- `.bg-decor` получил `contain: layout style paint` (изолирование декоративного слоя).
- Анимируемым декоративным элементам (`.blob` уже был, плюс `.shard/.shard-ring/.shard-card`) добавлен `will-change: transform` (умеренно; элементы фиксированы и постоянно анимируются).
- Добавлен fallback `@supports not (backdrop-filter: blur(1px))` для основных glass-поверхностей (фон становится непрозрачным, blur отключается) — не только для header.
- Дублирующих правил не обнаружено; существующие переходы/анимации не раздувались.

### Визуальная/токен-консистентность
- `meta theme-color` приведён к фактическому фону страницы (`#e8eff1`, было `#f6f6f3`).
- Добавлен `text-wrap: balance` для `h1/h2/h3` (progressive enhancement).
- Стиль стекла/радиусы/teal-accent сохранены в духе текущего лендинга и `docs/DESIGN_SYSTEM.md` (web-layer = glassmorphism tokens в CSS vars).

## Что намеренно не трогал

- Русский текст/контент секций не переписывался (кроме отсутствия необходимости); title/description оставлены корректными UTF-8.
- Не менял визуальную концепцию Liquid Glass, структуру секций, ссылки/URL, состав блоков.
- Не трогал другие файлы (`README.md` тоже содержит mojibake в консольном выводе, но он вне scope и владелец другой).
- Не делал git commit.

## Ограничения / примечания

- Полная визуальная проверка «глазами» в браузере из этого окружения не выполнялась (нет headless-browser прогона здесь); проверка сделана статическим анализом CSS/HTML и скриптовой валидацией структуры/якорей/атрибутов.
- `backdrop-filter` остаётся тяжёлым по природе; на десктопе сохранён исходный вид, на мобильных смягчён.
