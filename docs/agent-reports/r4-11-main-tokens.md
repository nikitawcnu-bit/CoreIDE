# R4-11 — main.rs: перенос ручной покраски на токены/хелперы theme.rs

## Scope
- Изменён только `src/main.rs`.
- `src/theme.rs` не изменялся (публичный API темы не трогал).
- Git commit не делал.

## Что сделано

### 1) Унификация helper-ов стеклянной покраски в `main.rs`
- `glass_shadow(...)` переведён на `t.shadow_spec(ShadowKind::Panel|Popover)` через локальный адаптер `shadow_from_spec(...)` (вместо ручного сборщика тени).
- `glass_frame(...)` теперь использует `t.interactive_stroke(InteractiveState::Rest)` для обводки (единый источник границы).
- `paint_glass_sheen(...)` переведён на токены градиента/блика: `t.glass_gradient(GlassKind::Panel)`, `t.glass_sheen_top`, мягкий нижний тон из `gradient.bottom` (убран ручной mix/alpha для верхнего слоя; сохранён читаемый specular-слой).
- `paint_panel_glow(...)` использует `t.inner_glow(false)` вместо ручного primary-mix.

### 2) Применение стиля (`apply_material_style`)
- Окно/попап: `window_fill = t.glass_fill(GlassKind::Panel)`, `window_stroke` через `interactive_stroke(Rest)`.
- Тени окна/попапа: `shadow_spec(Modal)` и `shadow_spec(Popover)` (через адаптер).
- Состояния виджетов: границы переведены на `interactive_stroke(...)` (`Rest/Hover/Active/Focused`) для единообразия hover/focus/active.
- Сохранены семантические заливки `glass/glass_panel/glass_panel_hover/glass_panel_active` и текстовые цвета для предсказуемой читаемости.

### 3) Кнопки (`material_button`)
- Primary: заливка сохранена `primary_container` (контраст с `on_primary_container`), но обводка/блик берутся из `t.accent_gradient()` (`border/sheen`) — меньше ручной настройки.
- Secondary: заливка `t.glass_fill(GlassKind::Panel)`, обводка `interactive_stroke(Rest)`.
- Hover/focus кольцо: `interactive_stroke(Focused)` / `focus_ring()` (для primary) вместо локальных магических значений.

### 4) Панели/карточки/табы (ручная покраска)
- Top/Status/Bottom/Sidebar рамки: убрано дублирование stroke, заполнение через `glass_fill(GlassKind::Panel)`.
- Карточки редактора/поиска/настроек/аккаунта: ручные `mix+with_alpha` заменены на `t.glass_card` + `interactive_stroke(Rest)` + общий `glass_shadow(...)`.
- Вкладки: активная/неактивная заливка и границы переведены на токены (`glass_panel_active`+`primary_container` mix сохранён для активного состояния, но без ручной альфы; неактивная — `glass_fill(Panel)`; границы — `interactive_stroke`).
- Активная вкладка: внутреннее свечение через `t.inner_glow(true)`, нижний акцент через `t.accent_gradient().border`.
- Кнопка `+` (новая вкладка): `glass_fill` + `interactive_stroke` (в т.ч. hover ring).

### 5) Command Palette
- Тень окна палитры переведена на `shadow_spec(Popover)`.
- Верхняя акцентная линия использует `accent_gradient().sheen` (вместо ручного mix+alpha).

### 6) Фоновый ambient-слой
- Мягкий фон центральной области переведён на токен `glass_sheen_top` (низкая альфа сохранена, чтобы не ухудшать контраст текста).

## Контраст/тени (светлая и тёмная тема)
- Для тёмной/светлой темы сохранены раздельные альфы только там, где это реально нужно для читаемости бликов (sheen/strip/refraction line) — значения согласованы с тональностью темы (`t.dark`).
- Для текстовых поверхностей приоритетно использованы токены с высокой непрозрачностью/предсказуемым контрастом (`glass_card`, `glass_fill`, `primary_container` + `on_primary_container`, `on_surface`/`on_surface_variant`).
- Сильные тени унифицированы через `shadow_spec` (Panel/Popover/Modal-мэппинг в helper), что уменьшает расхождения между панелями.

## Использованные новые токены/хелперы theme.rs
Использованы: `glass_fill`, `glass_gradient`, `accent_gradient`, `shadow_spec`, `inner_glow`, `interactive_stroke`, `glass_card`, `glass_sheen_top`.
Проверены/учтены в совместимости (без лишней ломки визуала): `focus_ring_subtle`, `accent_gradient_subtle`, `hovered/pressed/selected`, `glass_modal`, `glass_sheen_bottom`, `glass_inner_glow`, `shadow_soft/strong` (доступны в theme.rs; прямое применение не потребовалось в текущих местах main.rs, чтобы не менять поведение/контраст без необходимости).

## Проверка
- `cargo check` (в корне проекта): **PASS** (`Finished dev profile ...`, exit code 0).

## Ограничения / примечания
- Не менял layout и логику взаимодействий.
- Не менял публичный API `src/theme.rs`.
- Визуальные изменения ограничены унификацией стеклянной покраски и согласованием теней/альф; при необходимости можно следующим проходом точечно подтюнить `glass_card`/`glass_modal` только в `theme.rs` (владелец файла).
