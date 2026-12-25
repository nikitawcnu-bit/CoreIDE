# R4-10 — Дизайн-система и брендбук (Material You + Liquid Glass)

**Дата:** 2026-12-25  
**Сабагент:** r4-10 (design-system/brand)  
**Статус:** done (docs-only)  
**Затронутые файлы (только разрешённые):**
- `docs/DESIGN_SYSTEM.md` — переписан на основе реального кода
- `docs/BRAND.md` — переписан на основе реального кода/продукта
- `docs/agent-reports/r4-10-design-system.md` — этот отчёт

## Что сделано

1. **Сверил фактические токены и поведение** с кодом:
   - `src/theme.rs`: `MaterialTheme::from_seed` / `coreide_default([122,162,247], dark)`, роли Material (primary/secondary/tertiary + containers + on_*), нейтральные поверхности с низкой хромой, glass-токены (`glass`, `glass_border`, `glass_highlight`, `glass_shadow`, `glass_panel*`), статусные роли (ok/warn/error + containers), state-слои (hover/pressed/focus/dragged/selected/disabled), геттеры (`surface_level`, `border_for`, `state`, `on_color`, `glass_style` для Sidebar/Panel/Popover/Modal, `focus_ring`, `status_container`, `accent_palette`), хелперы контраста/смешения (`contrast_ratio`, `contrasting_on`, `apply_state`, `mix`, `with_alpha`), `UiTokens` (spacing 2-32, radius 6/10/12/16/20/pill, type 11-24 + code 13, elevation 0-8, motion 90/140/220ms).
   - `docs/index.html`: CSS-переменные светлой темы (`--bg/#e8eff1`, `--ink/#1d232b`, `--accent/#2f6a62`, `--glass*`, `--refract`, `--shadow/--shadow-lift`), компоненты `.btn-primary/.btn-secondary`, `.card`, `.mockup`, `.status-line`, `.badge`, `.doc-list`; факт blur на web (`backdrop-filter`) и наличие `@media (prefers-reduced-motion: reduce)`.
   - `assets/icon.svg`: монохромный currentColor-знак.

2. **Оформил `docs/DESIGN_SYSTEM.md`** как рабочую спецификацию под реальное состояние «Material You + Liquid Glass»:
   - явно разделены два слоя: desktop (egui, seed-based, без backdrop-blur) и web-лендинг (CSS vars, светлая тема);
   - задокументированы роли/токены, рецепт Liquid Glass (alpha+tint+граница+highlight, без blur в egui), состояния, правила компонентов (кнопки/карточки/панели/инпуты/списки/статусы), dark/light, контраст/фокус/reduced-motion, чеклист.

3. **Оформил `docs/BRAND.md`**:
   - позиционирование CoreIDE (локальная desktop IDE на Rust) и роль CorePair (отдельный companion) — без переименования;
   - голос/тон: по делу, конкретно, спокойно; формула ошибки; явные метки `MVP/в разработке/локально`; запрет AI-маркетинговых штампов;
   - визуальная идентичность привязана к реальным токенам/ассетам.

## Закрытые пункты бэклога (1–3)

| Источник | Пункт | Что закрыто |
|---|---|---|
| `r3d-visual-tokens.md` (раздел 8, чеклист) | «Заполнить `docs/BRAND.md` и `docs/DESIGN_SYSTEM.md`, синхронизировать с `src/theme.rs`» | Оба документа заполнены фактическими токенами/ролями из `src/theme.rs` и `docs/index.html`; расхождения web/desktop отмечены. |
| `r3d-tone-guide.md` (раздел 13, п.1) | «Синхронизировать с `docs/BRAND.md`» + перенос правил тона в бренд | В `docs/BRAND.md` добавлены характер бренда, tone-of-voice, формула ошибок, запретные формулировки, ссылка на полный гайд. |
| `r3f-non-ai-design.md` (разделы 3, 6, 13) | Анти-AI guardrails (без glow/aurora/AI-штампов, стекло умеренно, ограничения помечены) | Guardrails зафиксированы в `docs/DESIGN_SYSTEM.md` и `docs/BRAND.md` и привязаны к реальным токенам (нейтральная база, один акцент, glass через alpha, не blur-стена; статусные метки MVP/локально). |

## Наблюдения / риски (для следующих агентов)

- **Два визуальных слоя расходятся по акценту:** desktop seed = синий `#7AA2F7`, web accent = teal `#2F6A62`. Это не ошибка по коду, но брендово стоит сознательно выбрать один primary-акцент для маркетинговых поверхностей или задокументировать teal как web-вариант (решение не принимал, только зафиксировал).
- **Web использует `backdrop-filter` и декоративный glow/blur** (`.bg-decor`, `.card::before` refract) — умеренно, но при дальнейшей правке лендинга не усиливать; desktop blur не поддерживает (egui) и корректно моделирует стекло альфой.
- **Контраст web-палитры** стоит прицельно проверить линтером (особенно muted текст на стеклянных фонах); desktop уже имеет `contrast_ratio`/`contrasting_on` в API.
- `docs/BRAND.md` / `docs/DESIGN_SYSTEM.md` ранее были скелетами/черновиками — теперь содержат фактическую спецификацию; дальнейшие изменения темы должны сопровождаться обновлением этих файлов.

## Ограничения

- Код (`src/*`, `docs/index.html`) не менялся — только документы в `docs/`.
- Git commit не выполнялся.
- Секретов/ключей не добавлялось.

