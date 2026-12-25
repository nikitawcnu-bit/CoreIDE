# CoreIDE Design System

> **Статус:** рабочая спецификация (v2, синхронизирована с кодом)  
> **Дата:** 2026-12-25  
> **Источники истины:** `src/theme.rs` (десктоп, egui), `docs/index.html` (веб-лендинг), `assets/icon.svg`  
> **Связанные документы:** `docs/BRAND.md`, `docs/agent-reports/r3d-visual-tokens.md`, `docs/agent-reports/r3d-tone-guide.md`, `docs/agent-reports/r3f-non-ai-design.md`

Этот документ описывает фактическую дизайн-систему CoreIDE: Material You-подобные цветовые роли + «Liquid Glass» поверхности. Ничего здесь не является выдумкой — значения и правила берутся из кода. Там, где web и desktop расходятся, это отмечено явно.

## 1. Принципы (не-декоративные)

1. **Инструмент, а не витрина.** Интерфейс помогает читать код, видеть состояние и действовать. Визуал вторичен.
2. **Сдержанный акцент.** Один акцентный seed-цвет управляет primary/containers; UI в остальном нейтральный.
3. **Спокойный контраст.** Читаемость важнее «эффекта». Никаких неоновых градиентов, glow-рамок и «AI-ауры».
4. **Стекло = материал, не фильтр-ради-фильтра.** Глубина строится слоями тона, прозрачности и границы, а не размытой подложкой.
5. **Предсказуемость состояний.** hover/pressed/focus/selected/disabled задаются токенами, а не ad-hoc цветами.
6. **Честность.** Маркировки `MVP`, `в разработке`, `локально` показываются там, где это факт (см. `docs/BRAND.md`).

Анти-паттерны (из r3f, обязательны): без hero-blob/aurora как смысла продукта, без «AI-powered/революционный/10x» в UI, без декоративного 3D, без glassmorphism-стены из blur на каждом блоке, без пульсирующих CTA.

## 2. Два слоя реализации (факт)

| Слой | Где | Технология | Тема |
|---|---|---|---|
| Desktop UI | `src/theme.rs` (+ использование в `src/ui/`, `src/main.rs`) | Rust + egui (`eframe`) | dark/light, seed-based Material roles |
| Web-лендинг | `docs/index.html` | Статический HTML/CSS | светлая (фиксированные CSS-переменные) |

Общее: спокойный blue/teal-акцент, нейтральные поверхности, мягкие радиусы, стеклянные панели с подсветкой верхней кромки. Разное: desktop генерирует роли из seed и не использует backdrop-blur (ограничение egui); web использует CSS `backdrop-filter` и собственную палитру.

## 3. Desktop: Material You + Liquid Glass (`src/theme.rs`)

### 3.1 Seed и генерация

- Точка входа: `MaterialTheme::from_seed(seed: [u8;3], dark: bool)`.
- Дефолт бренда: `MaterialTheme::coreide_default(dark)` с seed `[122, 162, 247]` (спокойный синий, `#7AA2F7`).
- Палитра выводится из HSL seed: насыщенность приглушается (`sat * 0.72`, clamp 0.18..0.72). Нейтрали имеют низкую хрому (`neutral_chroma` 0.035 dark / 0.045 light, `nv_chroma` 0.050/0.060) — «инструментальная», без неонового оттенка.
- Доп. гармонии: secondary = hue+24°, tertiary = hue+72° (низкая насыщенность).

Это и есть «Material You» часть: роли (`primary/on_primary/*_container`, `secondary/*`, `tertiary/*`, surface/on_surface/outline/inverse) вычисляются из seed, а не захардкожены по одному значению.

### 3.2 Цветовые роли (токены `MaterialTheme`)

| Группа | Поля | Назначение |
|---|---|---|
| Primary | `primary`, `on_primary`, `primary_container`, `on_primary_container` | Главное действие, акцент, активные элементы |
| Secondary | `secondary`, `on_secondary`, `secondary_container`, `on_secondary_container` | Вторичные акценты/контейнеры |
| Tertiary | `tertiary`, `on_tertiary`, `tertiary_container`, `on_tertiary_container` | Доп. акцент (редко) |
| Surface / neutral | `background`, `surface`, `surface_dim`, `surface_bright`, `surface_container_lowest/low/default/high/highest`, `on_surface`, `on_surface_variant`, `outline`, `outline_variant`, `surface_tint` | Основа интерфейса, слои, текст, границы |
| Inverse / overlay | `inverse_surface`, `inverse_on_surface`, `inverse_primary`, `scrim`, `shadow` | Инверсные элементы, затемнение, тень |
| Glass | `glass`, `glass_border`, `glass_highlight`, `glass_shadow`, `glass_panel`, `glass_panel_hover`, `glass_panel_active` | «Жидкое стекло» — полупрозрачные слои |
| Status | `ok/on_ok/ok_container`, `warn/on_warn/warn_container`, `error/on_error/error_container` | Успех / предупреждение / ошибка |
| State layers | `state_hover`, `state_pressed`, `state_focus`, `state_dragged`, `state_selected`, `disabled_container`, `disabled_content` | Состояния интерактивов (оверлеи/заливки) |

Семантические геттеры (использовать вместо ручного выбора):
- `surface_level(SurfaceLevel::{App,Base,Sunken,ContainerLow,Container,ContainerHigh,ContainerHighest,Overlay})`
- `border_for(level)` — граница под уровень поверхности
- `state(StateKind::{Hover,Pressed,Focus,Dragged,Selected,Disabled})`
- `on_color(bg)` / `contrasting_on` — читаемый foreground по контрасту
- `status_container(StatusKind)` / `on_status(StatusKind)`
- `glass_style(GlassKind::{Sidebar,Panel,Popover,Modal})` → `GlassStyle { fill, stroke, highlight, shadow, radius }`
- `focus_ring()` — цвет кольца фокуса
- `accent_palette()` — `[primary, secondary, tertiary, ok, warn, error]`

### 3.3 Liquid Glass: как это реально сделано

Из `theme.rs`: «Egui has no backdrop blur, so we simulate depth with layered alpha + tint».

Рецепт (факт кода):
- `glass_tint` = смешение `surface_container_high` с `primary` (5% dark / 2.5% light) или белым+primary.
- `glass` / `glass_panel` = `with_alpha(...)` (прозрачность ~188-246 в зависимости от темы/слоя).
- `glass_border` = полупрозрачный `outline_variant`, слегка подмешан primary.
- `glass_highlight` = белая полупрозрачная кромка (сильнее в light) — имитация блика.
- `glass_shadow` = мягкая тень (black/alpha в dark, тёмно-синий/alpha в light).
- Состояния панели: `glass_panel_hover/active` подмешивают primary (+8/+14% dark, +5/+9% light).

Пресеты `glass_style`:
- `Sidebar` — легче (fill alpha 184/218), radius `lg` (16).
- `Panel` — базовая стеклянная панель.
- `Popover` — плотнее (alpha 228/240), смесь с `surface_container_highest`, radius `xl` (20).
- `Modal` — самая плотная/непрозрачная (240/246), radius `xl`.

Ограничение: настоящий blur недоступен в egui; не обещать «размытие фона» в desktop. Эффект достигается тонами/альфой/границей/световой кромкой.

### 3.4 Состояния, контраст, доступность

- Hover/pressed/focus/dragged/selected — отдельные alpha-слои (`state_*`), наносятся поверх базы (`apply_state`).
- Focus: `focus_ring()` возвращает primary с alpha (190 dark / 170 light). Фокус всегда видим на клавиатурной навигации.
- Контраст: `contrast_ratio` (WCAG) + `contrasting_on`/`on_color` выбирают читаемый foreground. Статусные пары заданы явно (`ok/on_ok`, `warn/on_warn`, `error/on_error` и контейнеры).
- Disabled: `disabled_container`/`disabled_content` — приглушение через alpha on_surface, без «исчезновения» контрола.
- Reduced motion: токены motion заданы (см. 3.5), но анимации должны отключаться/сокращаться при системном reduced-motion (правило для UI-кода; в web уже есть `@media (prefers-reduced-motion: reduce)`).

### 3.5 Токены UI (`UiTokens`)

Фактические константы из `src/theme.rs`:

| Группа | Токены | Значения |
|---|---|---|
| Spacing (`SPACING`) | `xxs,xs,sm,md,lg,xl,xxl` | 2, 4, 8, 12, 16, 24, 32 px |
| Radius (`RADIUS`) | `xs,sm,md,lg,xl,pill` | 6, 10, 12, 16, 20, 255 |
| Typography (`TYPE`) | `micro,caption,body_sm,body,title_sm,title,headline,code` | 11, 12, 13, 14, 16, 20, 24, 13 px |
| Elevation (`ELEVATION`) | `level0..level4` | 0, 1, 2, 4, 8 |
| Motion (`MOTION_MS`) | `fast,base,slow` | 90, 140, 220 ms |

Правила применения:
- Сетка отступов: 4/8px, 2px только для микро-коррекций (как в токенах). Не изобретать 5/7/9px.
- Радиусы: 6 (xs) для мелких контролов, 10-12 для кнопок/инпутов/меню, 16-20 для панелей/поповеров/модалок, pill для чипов.
- Текст desktop по умолчанию: 13-14px (`body_sm/body`), код 13px (`code`). Заголовки — 16/20/24, без тяжёлых дисплейных размеров внутри рабочей UI.
- Motion: 90-220ms, только для обратной связи/раскрытия; без bounce/elastic. Уважать reduced-motion.

## 4. Web-лендинг: токены (`docs/index.html`)

Лендинг — отдельный (светлый) слой с собственной палитрой. Значения — из `:root` в `docs/index.html`.

### 4.1 Цвет и материал (CSS-переменные)

| Токен | Значение | Роль |
|---|---|---|
| `--bg` / `--bg-alt` | `#e8eff1` / `#dde7ea` | Фон страницы |
| `--paper` / `--paper-solid` | `rgba(255,255,255,.72)` / `#ffffff` | Поверхности |
| `--ink` | `#1d232b` | Основной текст |
| `--muted` / `--muted-2` | `#5a6470` / `#6b7683` | Вторичный текст |
| `--line` / `--line-strong` | `rgba(70,90,100,.14/.24)` | Границы |
| `--accent` / `--accent-soft` / `--accent-ink` | `#2f6a62` / `rgba(47,106,98,.10)` / `#214d47` | Акцент (teal, спокойный) |
| `--code-bg` / `--code-ink` | `#1a1f24` / `#e7ecef` | Блоки кода/мокап редактора |
| `--glass` / `--glass-strong` / `--glass-border` | `rgba(255,255,255,.46/.72)` / `rgba(255,255,255,.88)` | Стеклянные поверхности |
| `--glass-inner` | inset highlight + нижний свет | Внутренний объём стекла |
| `--refract` | линейный градиент-световая кромка | «Преломление» верхней грани (декор, тонкий) |
| `--shadow` / `--shadow-lift` | мягкие тени | Покой / hover-подъём |
| `--glow` / `--glow-soft` | teal glow, приглушённый | Очень сдержанная подсветка (только hover карточки) |
| `--radius` / `--max` | `16px` / `1120px` | Радиус по умолчанию, ширина контента |

Фон страницы: мягкие радиальные пятна + градиент (декоративный слой `.bg-decor`), поверх — контент. Это оформление лендинга, не паттерн для рабочей UI.

### 4.2 Типографика и сетка (web)

- Шрифт UI: `"Segoe UI", "Noto Sans", system-ui, -apple-system, Roboto, Helvetica, Arial, sans-serif` (из `body`).
- Моно: `"Cascadia Mono", "JetBrains Mono", Consolas, "Liberation Mono", ui-monospace, monospace`.
- База: 16px/1.6; заголовки h1 clamp(34..56px), h2 clamp(26..38px), h3 20px.
- Сетка: `.wrap` max 1120px, padding 24px; секции с верхней границей/разделителем.

## 5. Компоненты (правила + фактические паттерны)

### 5.1 Кнопки

**Desktop (egui, по токенам):** высота ~28-32px (UiTokens spacing/type), radius `sm/md` (10-12). Варианты по ролям:
- Primary: fill `primary`, text `on_primary` (контраст через `on_color`), hover/pressed — смешение/overlay состояния (`state_hover/pressed` или светлее/темнее primary).
- Secondary/outlined: fill `surface_container`/transparent, border `outline_variant`, text `on_surface`.
- Ghost: transparent, hover `state_hover`.
- Опасное действие: `error`/`error_container` + `on_error`.
- Focus-visible: кольцо `focus_ring()` (2px), без сдвига layout. Disabled: `disabled_container` + `disabled_content`.

**Web (факт `docs/index.html`):**
- `.btn`: min-height 46px, padding 11px 22px, radius 12px, font 15px/600, видимый focus-visible (2px `#2f8a7a`, offset 3px, мягкое кольцо).
- `.btn-primary`: teal-градиент (`#429186` → `--accent`), светлый текст, внутренняя верхняя подсветка, мягкая тень; hover — темнее + подъём `translateY(-2px)`.
- `.btn-secondary`: стеклянная (blur 14px saturate 150%), светлая граница, hover — плотнее/подъём.
- Состояния: hover (подъём+тень), active (возврат), focus-visible (кольцо), disabled — по правилу desktop (приглушить, не убирать).

### 5.2 Карточки / панели / стекло

- **Карточка (`.card`, web):** glass-градиент, border `rgba(255,255,255,.94)`, radius 16px, blur 24px, тень + inset highlight; верхняя световая кромка `::before` (`--refract`); hover — подъём -4px и усиление тени (умеренно). Контент поверх (`z-index`).
- **Мокап/панель (`.mockup`):** плотное стекло, radius 24px, blur 26px, верхняя кромка; внутри тёмная «IDE»-область (code-bg) — контрастный вложенный блок.
- **Desktop панели:** через `glass_style(Sidebar|Panel|Popover|Modal)`; граница `border_for(level)`; фон `surface_level`. Поповер/модалка плотнее сайдбара.
- Не вкладывать стекло в стекло бесконечно: 1-2 слоя глубины достаточно.

### 5.3 Поля ввода

- Высота ~28-32px, padding 0 10-12px, radius 10-12 (desktop `sm/md`).
- Default: fill `surface_container_lowest/sunken`, border `outline_variant` (1px), text `on_surface`, placeholder `on_surface_variant`.
- Hover: граница/тон чуть сильнее (`outline`). Focus: border/ring `focus_ring()`/`primary`, без неонового свечения.
- Error: border/подпись `error`, fill не «кричащий» (можно `error_container` очень сдержанно). Disabled: `disabled_*`.
- Web: явных input-компонентов на лендинге нет; при добавлении следовать этим же токенам.

### 5.4 Списки / навигация / статус

- Строка списка/дерева: 28-32px высота, hover `state_hover`/`bg.hover`, selected `state_selected` или `secondary_container`/accent-subtle, text `on_surface`.
- Статусная строка (`.status-line`, web): стеклянная пилюля, точка статуса цвета успеха (приглушённая), текст факта.
- Бейджи (`.badge` web): нейтральный/ok/wip/plan — приглушённые фоны, без кислотных цветов.

### 5.5 Состояния (сводка)

| Состояние | Правило |
|---|---|
| default | базовые токены поверхности/границы |
| hover | +`state_hover` / лёгкое усиление тени (web: translateY -2..-4px для карточек/кнопок) |
| active/pressed | +`state_pressed`, без «прыжка» масштаба |
| focus-visible | кольцо `focus_ring()` / 2px outline; видно на клавиатуре, не мешает мыши |
| selected | `state_selected` / container accent; сохранять читаемость текста |
| disabled | `disabled_container/content`; курсор/поведение disabled |
| error | `error` + текст причины и действие (см. тон) |

## 6. Доступность и motion

- Контраст текста: ориентир WCAG AA (обычный текст ≥ 4.5:1, крупный/UI ≥ 3:1). Проверять через `contrast_ratio`/`contrasting_on` в desktop и вручную для web.
- Фокус: всегда заметный `:focus-visible` (desktop `focus_ring()`, web 2px outline + offset). Не убирать outline без замены.
- Клавиатура: все интерактивы достижимы табом; логичный порядок.
- Цвет не единственный носитель смысла: статус дублировать текстом/иконкой («Сборка упала», а не только красный).
- Motion: 90-220ms (desktop токены) / до ~250ms для простых переходов web; easing `ease-out`; без bounce. На `prefers-reduced-motion: reduce` анимации отключаются (web уже реализовано: `.bg-decor`/переходы обнуляются).
- Blur на web — декоративный; контент должен читаться и без него (фон/границы остаются сплошными).

## 7. Иконка и бренд-метки

- Источник: `assets/icon.svg` (монохромный, currentColor). Не искажать пропорции, safe area 1/8.
- Не класть градиенты/текст в знак; на цветных фонах использовать однотонную версию.
- Название продукта: **CoreIDE** (так в коде/доках). CorePair — отдельный companion-сервер, не переименовывать.

## 8. Текст и тон (применимо к UI)

Краткие правила (полные — `docs/BRAND.md` и `r3d-tone-guide.md`): по делу, конкретно, спокойно. Сообщение об ошибке = что случилось + причина (если известна) + что делать. Не обещать «скоро/революционно/AI-powered». Честно маркировать `MVP/в разработке/локально`.

## 9. Чеклист перед UI-изменением

- [ ] Использованы токены/геттеры (`MaterialTheme`, `UiTokens`, CSS vars), а не случайные hex.
- [ ] Один акцент, нейтральная база; нет неонового glow/aurora.
- [ ] Состояния hover/focus/pressed/disabled/error заданы.
- [ ] Контраст читается в dark и light.
- [ ] Фокус видим с клавиатуры.
- [ ] Reduced motion учтён.
- [ ] Текст конкретный, без «AI-воды», ограничения помечены.

