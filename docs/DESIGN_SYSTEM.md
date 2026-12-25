# CoreIDE Design System

> **Статус:** рабочая дизайн-система (v2, синхронизировано с лендингом и mockup)  
> **Дата:** 2026-12-25  
> **Источники истины:** `src/theme.rs` (desktop, egui), `docs/index.html` (веб-лендинг), `docs/mockup.html` (визуальный макет), `assets/icon.svg`  
> **Связанные документы:** `docs/BRAND.md`, `docs/UI_LAYOUT.md`, `docs/agent-reports/r3d-visual-tokens.md`, `docs/agent-reports/r3d-tone-guide.md`, `docs/agent-reports/r3f-non-ai-design.md`

Этот документ описывает дизайн-язык CoreIDE: Material You-ориентированная цветовая роль-модель + "Liquid Glass" поверхности. Приоритет — практичность в реальном UI, а не декоративность. Если web и desktop расходятся, это фиксируется явно.

## 1. Принципы (не-декоративные)

1. **Понятность, а не шоу.** Интерфейс помогает читать, писать и понимать состояние. Текст важнее эффекта.
2. **Токен-first.** Любой цвет/отступ/радиус берётся из токенов; UI в светлой палитре.
3. **Спокойный контраст.** Достаточно выразительно. Запрещены: ядовитые неоны, glow-рамки и "AI-магия".
4. **Стекло = материал, а не фильтр-на-фильтре.** Глубина достигается слоями, тонами, бордерами и тенями, а не тяжёлыми эффектами.
5. **Предсказуемость состояний.** hover/pressed/focus/selected/disabled выглядят одинаково по смыслу, а не ad-hoc цветами.
6. **Честность статуса.** Маркеры `MVP`, `В разработке`, `Дальше` показывают реальное состояние, а не планы как факт (см. `docs/BRAND.md`).

Анти-паттерны (по r3f, обязательно): без hero-blob/aurora как главного смысла, без "AI-powered/умный/10x" в UI, без декоративного 3D, без glassmorphism-стекла на blur на каждый блок, без кислотных CTA.

## 2. Два слоя реализации (факт)

| Слой | Где | Технология | Тема |
|---|---|---|---|
| Desktop UI | `src/theme.rs` (+ использование в `src/ui/`, `src/main.rs`) | Rust + egui (`eframe`) | dark/light, seed-based Material roles |
| Web-лендинг | `docs/index.html` | Статический HTML/CSS | Светлая (собственные CSS-переменные) |
| Визуальный макет | `docs/mockup.html` | Статический HTML/CSS | Тёмная, ориентирована на desktop-токены |

Общее: спокойный blue/teal-акцент, нейтральные поверхности, мягкие радиусы, стеклянные панели в умеренном количестве. Разница: desktop получает роли из seed и не использует backdrop-blur (ограничение egui); web использует CSS `backdrop-filter` и собственную светлую палитру.

## 3. Desktop: Material You + Liquid Glass (`src/theme.rs`)

### 3.1 Seed и генерация

- Точка входа: `MaterialTheme::from_seed(seed: [u8;3], dark: bool)`.
- Дефолт бренда: `MaterialTheme::coreide_default(dark)` с seed `[122, 162, 247]` (спокойный синий, `#7AA2F7`).
- Палитра вычисляется из HSL seed: насыщенность нормализуется (`sat * 0.72`, clamp 0.18..0.72). Нейтрали берут тон seed (`neutral_chroma` 0.035 dark / 0.045 light, `nv_chroma` 0.050/0.060) — "нейтрально-тёплый/холодный" характер без цветного шума.
- Доп. роли: secondary = hue+24°, tertiary = hue+72° (умеренная насыщенность).

Это практическая "Material You"-реализация: роли (`primary/on_primary/*_container`, `secondary/*`, `tertiary/*`, surface/on_surface/outline/inverse) выводятся из seed, а не захардкожены по одному значению.

### 3.2 Ключевые роли (поля `MaterialTheme`)

| Группа | Роли | Назначение |
|---|---|---|
| Primary | `primary`, `on_primary`, `primary_container`, `on_primary_container` | Главное действие, акцент, активные элементы |
| Secondary | `secondary`, `on_secondary`, `secondary_container`, `on_secondary_container` | Вторичный акцент/контейнеры |
| Tertiary | `tertiary`, `on_tertiary`, `tertiary_container`, `on_tertiary_container` | Доп. акцент (редко) |
| Surface / neutral | `background`, `surface`, `surface_dim`, `surface_bright`, `surface_container_lowest/low/default/high/highest`, `on_surface`, `on_surface_variant`, `outline`, `outline_variant`, `surface_tint` | Фон интерфейса, слои, текст, бордеры |
| Inverse / overlay | `inverse_surface`, `inverse_on_surface`, `inverse_primary`, `scrim`, `shadow` | Инверсные элементы, затемнение, тень |
| Glass | `glass`, `glass_border`, `glass_highlight`, `glass_shadow`, `glass_panel`, `glass_panel_hover`, `glass_panel_active` | "Стеклянные" слои — полупрозрачные панели |
| Status | `ok/on_ok/ok_container`, `warn/on_warn/warn_container`, `error/on_error/error_container` | Успех / предупреждение / ошибка |
| State layers | `state_hover`, `state_pressed`, `state_focus`, `state_dragged`, `state_selected`, `disabled_container`, `disabled_content` | Состояния интерактива (overlay/alpha) |

Полезные методы (использовать вместо ручного выбора):
- `surface_level(SurfaceLevel::{App,Base,Sunken,ContainerLow,Container,ContainerHigh,ContainerHighest,Overlay})`
- `border_for(level)` — бордер для уровня поверхности
- `state(StateKind::{Hover,Pressed,Focus,Dragged,Selected,Disabled})`
- `on_color(bg)` / `contrasting_on` — читаемый foreground по фону
- `status_container(StatusKind)` / `on_status(StatusKind)`
- `glass_style(GlassKind::{Sidebar,Panel,Popover,Modal})` -> `GlassStyle { fill, stroke, highlight, shadow, radius }`
- `focus_ring()` — цвет/обводка фокуса
- `accent_palette()` — `[primary, secondary, tertiary, ok, warn, error]`

### 3.3 Liquid Glass: как это реализовано

Комментарий из `theme.rs`: "Egui has no backdrop blur, so we simulate depth with layered alpha + tint".

Принцип (факт в коде):
- `glass_tint` = смешение `surface_container_high` с `primary` (5% dark / 2.5% light) для едва заметного primary-оттенка.
- `glass` / `glass_panel` = `with_alpha(...)` (прозрачность ~188-246 в зависимости от роли/темы).
- `glass_border` = полупрозрачный `outline_variant`, чуть смешан с primary.
- `glass_highlight` = светлая полупрозрачная линия (сильнее в light) — имитация блика.
- `glass_shadow` = мягкая тень (black/alpha в dark, тёмно-синий/alpha в light).
- Состояния панелей: `glass_panel_hover/active` усиливают долю primary (+8/+14% dark, +5/+9% light).

Пресеты `glass_style`:
- `Sidebar` — легче (fill alpha 184/218), radius `lg` (16).
- `Panel` — базовая стеклянная панель.
- `Popover` — плотнее (alpha 228/240), ближе к `surface_container_highest`, radius `xl` (20).
- `Modal` — самая плотная/непрозрачная (240/246), radius `xl`.

Ограничение: настоящего blur в egui нет; не обещать "мокрый blur" в desktop. Эффект достигается тонами/альфой/бордером/тенью.

### 3.4 Состояния, контраст, доступность

- Hover/pressed/focus/dragged/selected — отдельные alpha-слои (`state_*`), применять поверх базы (`apply_state`).
- Focus: `focus_ring()` даёт заметный primary в alpha (190 dark / 170 light). Фокус всегда видим на клавиатурной навигации.
- Контраст: `contrast_ratio` (WCAG) + `contrasting_on`/`on_color` выбирают читаемый foreground. Статусные пары согласованы (`ok/on_ok`, `warn/on_warn`, `error/on_error` и контейнеры).
- Disabled: `disabled_container`/`disabled_content` — пониженный alpha on_surface, без "исчезающего" контента.
- Reduced motion: значения motion зафиксированы (см. 3.5), но анимаций в UI минимум; в web учитывать `@media (prefers-reduced-motion: reduce)`.

### 3.5 Токены UI (`UiTokens`)

Единый источник в `src/theme.rs`:

| Группа | Токены | Значение |
|---|---|---|
| Spacing (`SPACING`) | `xxs,xs,sm,md,lg,xl,xxl` | 2, 4, 8, 12, 16, 24, 32 px |
| Radius (`RADIUS`) | `xs,sm,md,lg,xl,pill` | 6, 10, 12, 16, 20, 255 |
| Typography (`TYPE`) | `micro,caption,body_sm,body,title_sm,title,headline,code` | 11, 12, 13, 14, 16, 20, 24, 13 px |
| Elevation (`ELEVATION`) | `level0..level4` | 0, 1, 2, 4, 8 |
| Motion (`MOTION_MS`) | `fast,base,slow` | 90, 140, 220 ms |

Правила применения:
- Сетка отступов: 4/8px, 2px только для микро-правок (как в токене). Не плодить 5/7/9px.
- Радиусы: 6 (xs) для мелких контролов, 10-12 для кнопок/инпутов/чипов, 16-20 для панелей/поповеров/модалок, pill для бейджей.
- Текст desktop по умолчанию: 13-14px (`body_sm/body`), код 13px (`code`). Заголовки — 16/20/24, без тяжёлых "маркетинговых" размеров внутри UI.
- Motion: 90-220ms, только для обратной связи состояния; без bounce/elastic. Уважать reduced-motion.

## 4. Web-лендинг: токены (`docs/index.html`)

Лендинг — светлая (static) поверхность с собственной палитрой. Значения — из `:root` в `docs/index.html` (сверено по коду).

### 4.1 Цвет и материал (CSS-переменные)

| Токен | Значение | Роль |
|---|---|---|
| `--bg` / `--bg-alt` | `#e8eff1` / `#dde7ea` | Фон страницы |
| `--paper` / `--paper-solid` | `rgba(255,255,255,.72)` / `#ffffff` | Поверхность |
| `--ink` | `#1d232b` | Основной текст |
| `--muted` / `--muted-2` | `#5a6470` / `#6b7683` | Вторичный текст |
| `--line` / `--line-strong` | `rgba(70,90,100,.14/.24)` | Границы |
| `--accent` / `--accent-soft` / `--accent-ink` | `#2f6a62` / `rgba(47,106,98,.10)` / `#214d47` | Акцент (teal, спокойный) |
| `--code-bg` / `--code-ink` | `#1a1f24` / `#e7ecef` | Тёмный блок кода/примера |
| `--glass` / `--glass-strong` / `--glass-border` | `rgba(255,255,255,.46/.72)` / `rgba(255,255,255,.88)` | Стеклянная поверхность |
| `--glass-inner` | inset highlight + нижняя линия | Внутренний объём стекла |
| `--refract` | линейный акцент-блик сверху | "Преломление" на кромке (умеренно, точечно) |
| `--shadow` / `--shadow-lift` | мягкая тень | Покой / hover-подъём |
| `--glow` / `--glow-soft` | teal glow, приглушённый | Акцент подсветки (только hover кнопки) |
| `--radius` / `--max` | `16px` / `1120px` | Радиус по умолчанию, макс. ширина контента |

Фон страницы: мягкий радиальный цвет + нейтральный градиент; декоративный слой `.bg-decor` с blob/shard — приглушённый, не мешает чтению. Это допускается для лендинга, но не переносится как требование для рабочего UI.

### 4.2 Типографика и сетка (web)

- Шрифт UI: `"Segoe UI", "Noto Sans", system-ui, -apple-system, Roboto, Helvetica, Arial, sans-serif` (body).
- Моно: `"Cascadia Mono", "JetBrains Mono", Consolas, "Liberation Mono", ui-monospace, monospace`.
- Текст: 16px/1.6; заголовки h1 clamp(34..56px), h2 clamp(26..38px), h3 20px.
- Сетка: `.wrap` max 1120px, padding 24px; секции с нижней границей/разделителем.

## 5. Компоненты (правила + фактические классы)

### 5.1 Кнопки

**Desktop (egui, по токенам):** высота ~28-32px (UiTokens spacing/type), radius `sm/md` (10-12). Варианты по роли:
- Primary: fill `primary`, text `on_primary` (контраст через `on_color`), hover/pressed — overlay состояния (`state_hover/pressed` или mix/tint primary).
- Secondary/outlined: fill `surface_container`/transparent, border `outline_variant`, text `on_surface`.
- Ghost: transparent, hover `state_hover`.
- Опасное действие: `error`/`error_container` + `on_error`.
- Focus-visible: кольцо `focus_ring()` (2px), без сдвига layout. Disabled: `disabled_container` + `disabled_content`.

**Web (факт `docs/index.html`):**
- `.btn`: min-height 46px, padding 11px 22px, radius 12px, font 15px/600, видимый focus-visible (2px `#2f8a7a`, offset 3px, без layout-shift).
- `.btn-primary`: teal-акцент (`#429186` -> `--accent`), светлый текст, умеренная подсветка, мягкая тень; hover — подъём + `translateY(-2px)`.
- `.btn-secondary`: стеклянная (blur 14px saturate 150%), светлая граница, hover — плотнее/подъём.
- Состояния: hover (подъём+тень), active (нажатие), focus-visible (кольцо), disabled — по правилу desktop (приглушить, не прятать).

### 5.2 Карточки / панели / стекло

- **Карточка (`.card`, web):** glass-градиент, border `rgba(255,255,255,.94)`, radius 16px, blur 24px, тень + inset highlight; верхняя кромка-блик `::before` (`--refract`); hover — подъём -4px и усиление тени (умеренно). Контент поверх (`z-index`).
- **Мокап/панель (`.mockup`):** плотное стекло, radius 24px, blur 26px, верхний блик; внутри тёмный "IDE"-блок (code-bg) — контрастный якорь.
- **Desktop панели:** через `glass_style(Sidebar|Panel|Popover|Modal)`; бордер `border_for(level)`; фон `surface_level`. Поповеры/модалки плотнее основного.
- Не вкладывать стекло в стекло больше 1-2 слоёв глубиной.

### 5.3 Поля ввода

- Высота ~28-32px, padding 0 10-12px, radius 10-12 (desktop `sm/md`).
- Default: fill `surface_container_lowest/sunken`, border `outline_variant` (1px), text `on_surface`, placeholder `on_surface_variant`.
- Hover: бордер/тон чуть заметнее (`outline`). Focus: border/ring `focus_ring()`/`primary`, без скачка ширины.
- Error: border/подпись `error`, fill не "кричащий" (можно `error_container` очень мягко). Disabled: `disabled_*`.
- Web: отдельный input-компонент на лендинге пока не используется; при добавлении следовать этим же токенам.

### 5.4 Табы / навигация / статус

- Табы/навигация: 28-32px высота, hover `state_hover`/`bg.hover`, selected `state_selected` или `secondary_container`/accent-subtle, text `on_surface`.
- Статус-строка (`.status-line`, web): стеклянная пилюля, точки статуса цветом по смыслу (приглушённо), текст явный.
- Бейдж (`.badge` web): нейтральный/ok/wip/plan — приглушённые тона, без кислотности.

### 5.5 Состояния (общее)

| Состояние | Правило |
|---|---|
| default | базовые токены поверхности/бордера |
| hover | +`state_hover` / лёгкий подъём тени (web: translateY -2..-4px для кнопки/карточки) |
| active/pressed | +`state_pressed`, без "прыжка" масштаба |
| focus-visible | кольцо `focus_ring()` / 2px outline; видно на клавиатуре, не на мыши |
| selected | `state_selected` / container accent; сохранять читаемость текста |
| disabled | `disabled_container/content`; курсор/поведение disabled |
| error | `error` + текст причины (не только цвет) |

### 5.6 Продуктовые секции лендинга / макета (синхронизация)

Эти компоненты используются в `docs/index.html` и отражены в `docs/mockup.html` (тёмная адаптация). Имена классов сохранять совместимыми.

**Секция (`.section`, `.section-head`)**
- `.section`: вертикальный блок с верхним разделителем; отступы крупные, но ровные (web: padding 52px 0; mockup: 28px top + border-top).
- `.section-head`: ограниченная ширина (max ~760-860px), содержит `.eyebrow` (метка), `h2`, `.sub` (пояснение).
- `.eyebrow`: маленькая капсула/метка раздела (uppercase, 11px, нейтральный/акцентный фон), без декоративной анимации.

**Карточки roadmap / FAQ (`.card`, `.grid`, `.card-label`, `.fact-list`)**
- `.grid`: 3 колонки (desktop), `.grid.two` — 2 колонки; на узких экранах — 1 колонка.
- `.card`: поверхность/paper (web светлая glass, mockup тёмная glass), radius 16px, padding 20-24px, бордер + мягкая тень. Внутри: заголовок, текст, опционально `.fact-list`.
- `.card-label`: бейдж над заголовком для состояния/категории (`.live`/нейтральный, `.wip`, `.plan`). Цвет только смысловой и приглушённый.
- `.fact-list`: список фактов с маркером-точкой; `strong` выделяет ключ. Использовать для коротких подтверждаемых пунктов.
- FAQ-карточка — тот же `.card` с `h3` (вопрос) + `p` (ответ). Без аккордеона по умолчанию; текст должен читаться сразу.

**Таблица статуса с бейджами (`.status-table`, `.badge`, `.table-wrap`)**
- `.table-wrap`: `overflow-x: auto; -webkit-overflow-scrolling: touch; padding-bottom: 4px;` + видимый `:focus-visible` outline (контейнер получает `tabindex="0"`, `role="region"`, `aria-label`). Это обязательный скролл-контейнер для широких таблиц.
- `.status-table`: `width:100%; border-collapse:collapse; min-width: 520-560px;` (чтобы на мобильном появлялся горизонтальный скролл, а не ломалась вёрстка).
- Ячейки: padding 12px 10px, нижняя граница `var(--line)`/glass-border, `vertical-align: top`, читаемый line-height.
- Заголовки `th`: 11-12px, uppercase, letter-spacing, вторичный цвет.
- Колонка примечаний: класс `.col-note` может скрываться на очень узких экранах (`@media (max-width: 700/720px)`), при этом статус и имя компонента остаются видимыми.

**Бейджи статуса (`.badge.ok|.badge.wip|.badge.plan`)**
- `.badge`: inline-flex, малый радиус (4-6px), 11px bold, nowrap, приглушённый фон + граница.
- `ok` — зелёный/приглушённый (реально работает / актуально).
- `wip` — тёплый жёлто-янтарный (в активной работе / каркас MVP).
- `plan` — нейтральный серо-синий (запланировано, не реализовано).
- Не использовать яркие/кислотные заливки; текст бейджа должен читаться без цвета (само слово несёт смысл).

**Правила честности статусов (обязательно)**
- `Рабочий MVP` / `ok` — функция реально есть в коде/документации и воспроизводима.
- `Каркас MVP` / `wip` — есть ограниченная реализация/скелет, но не полноценный продуктовый поток.
- `В разработке` / `plan` — **только для реально нереализованного** (или начатого, но не готового) функционала. Не ставить `plan` на то, что уже работает, и не ставить `ok` на планы.
- Формулировки в комментарии должны называть факт/ограничение ("пока заглушка", "не реализованы", "собирается отдельно"), без обещаний сроков.
- При добавлении новой фичи в лендинг/mockup сначала сверить статус с кодом и `docs/PROJECT_STATUS.md` / фактическим поведением.

## 6. Контент и motion

- Контраст текста: ориентир WCAG AA (обычный текст >= 4.5:1, крупный/UI >= 3:1). Проверять `contrast_ratio`/`contrasting_on` в desktop и вручную для web.
- Фокус: всегда видимый `:focus-visible` (desktop `focus_ring()`, web 2px outline + offset). Не убирать outline без замены.
- Не кодировать смысл только цветом: статус дублировать текстом/иконкой (например "В разработке", а не только жёлтый).
- Motion: 90-220ms (desktop токены) / ~250ms для простых hover-переходов web; easing `ease-out`; без bounce. При `prefers-reduced-motion: reduce` анимации отключать (web: декоративные/переходы обнуляются; mockup содержит media query).
- Blur на web — умеренный; контент должен читаться и без blur (фон/поверхность остаются понятными).

## 7. Иконка и бренд

- Источник: `assets/icon.svg` (монохромный, currentColor). Не искажать пропорции, соблюдать safe area 1/8.
- Не красить иконку в градиенты/неон в рабочем UI; использовать нейтральный контекст поверхности.
- Название продукта: **CoreIDE** (так и писать). CorePair — отдельный companion-сервер, не подменяет название IDE.

## 8. Текст в UI (применимо к UI)

Коротко (подробнее — `docs/BRAND.md` и `r3d-tone-guide.md`): по делу, конкретно, спокойно. Сообщение об ошибке = что случилось + где + что сделать. Не обещать "магии/AI-powered/10x". Честно маркировать `MVP/В разработке/Дальше`.

## 9. Чеклист перед UI-изменением

- [ ] Использованы токены (`MaterialTheme`, `UiTokens`, CSS vars), а не случайный hex.
- [ ] Акцент один, нейтрали доминируют; нет лишнего glow/aurora.
- [ ] Состояния hover/focus/pressed/disabled/error заданы.
- [ ] Контраст читается в dark и light.
- [ ] Фокус виден с клавиатуры.
- [ ] Reduced motion учтён.
- [ ] Текст понятный, без "AI-магии", статусы честные.
- [ ] Для широких таблиц есть `.table-wrap` со скроллом и доступным label.
