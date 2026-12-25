# R4-02 — Liquid Glass tokens (theme.rs)

## Scope
- Owned/edited file: `src/theme.rs` only.
- `src/main.rs` was read for compatibility audit but **not modified**.
- No git commit.

## Compatibility audit (before changes)
Grep across repo (`src/main.rs`, `docs/`) confirmed current public API usage:
- `MaterialTheme` fields/methods used by `main.rs`: `dark`, `primary`, `primary_container`, `on_primary_container`, `surface_container`, `surface_container_high`, `surface_container_low`, `glass_panel`, `glass_panel_active`, `glass_border`, `glass_highlight`, `glass_shadow`, `state_selected`, `focus_ring()`, `glass_style(GlassKind::Popover)`.
- Free functions used by `main.rs`: `theme::with_alpha(...)`, `theme::mix(...)`.
- `GlassKind` variants used: `Popover` (directly). Other variants exist in API and remain.
- Public types/methods present before: `MaterialTheme`, `SurfaceLevel`, `StateKind`, `GlassKind`, `StatusKind`, `GlassStyle`, `UiTokens` (+ token structs), color helpers (`with_alpha/mix/lighten/darken/luminance/contrast_ratio/contrasting_on/apply_state`).

**Compatibility result:** all existing public fields, enum variants, struct fields, method signatures, and helper functions were preserved (no renames/removals).

## What was done

### 1) Multi-layer Liquid Glass transparency stack
Added explicit glass-layer tokens to `MaterialTheme` (additive fields, initialized in `from_seed`):
- `glass_card` — card-level layer (between panel and modal).
- `glass_modal` — modal/dialog layer (most elevated/opaque glass).
- `glass_sheen_top` / `glass_sheen_bottom` — gradient stop tints for top highlight / lower depth.
- `glass_inner_glow` — subtle inner glow for active/focused elements.
- `shadow_soft` / `shadow_strong` — outer shadow color tokens.
- `accent_gradient_top` / `accent_gradient_bottom` — accent button/surface gradient stops.

`glass_style(...)` now uses `glass_modal` for `GlassKind::Modal` (same visual intent, slightly refined alpha mix for cleaner layering). Existing Sidebar/Panel/Popover behavior kept compatible.

### 2) Glass gradient / sheen tokens (helpers)
Added new public types:
- `GlassGradient { top, bottom, edge }`
- `AccentGradient { top, bottom, sheen, border }`
- `ShadowSpec { color, blur, spread, offset_y }`
- `ShadowKind` enum (`Panel`, `Popover`, `Modal`)
- `InteractiveState` enum (`Rest`, `Hover`, `Active`, `Focused`, `Disabled`)

Added `MaterialTheme` helpers:
- `glass_fill(kind)` — explicit layer fill token by glass kind.
- `glass_gradient(kind)` — top/bottom/edge stops for manual glass painting.
- `accent_gradient()` / `accent_gradient_subtle()` — specular accent gradients for primary/secondary actions.
- `shadow_spec(kind)` — panel/popover/modal shadow recipes.
- `inner_glow(emphasized)` — inner glow token for active/selected controls.
- `interactive_stroke(state)` — border/stroke color for rest/hover/active/focused/disabled.

### 3) State / focus ergonomics
Added convenience methods (non-breaking):
- `focus_ring_subtle()` (denser controls).
- `hovered(base)`, `pressed(base)`, `selected(base)` (apply state overlays over a base color via existing `apply_state`).

Existing `focus_ring()` and `state_*` fields kept unchanged.

### 4) Typography hierarchy & tabular-number tokens
Extended typography tokens (additive, existing `UiTokens::TYPE` preserved):
- `TypeRoleSpec { size, line_height, tabular }`
- `TypographyRoleTokens` with role-based scale (`micro/caption/body/body_sm/title_sm/title/headline/code/code_sm/metric/line_number`)
- `UiTokens::TYPE_ROLE` constant.
- `metric` and `line_number` roles are marked `tabular: true` to guide tabular-figure usage for counters/line numbers/status metrics where runtime/font supports it.

Existing spacing/radius/elevation/motion tokens unchanged.

### 5) Palette / visual tuning (safe refinements)
- Kept calm Material You tonal palette and existing seed logic.
- Refined glass modal layer values for clearer window→panel→card→modal separation while preserving readability and existing look direction.
- Added accent gradient stops tuned for both dark/light themes (soft specular highlight, not neon).

## Files changed
- `src/theme.rs`

## Verification
- Ran `cargo check` in `D:\Users\wcnu8\Desktop\CoreIDE`.
- Result: **PASS** (`Finished dev profile [unoptimized + debuginfo] target(s)`, exit code 0).

## Remaining / follow-up (other agents / next pass)
- `main.rs` still paints some glass gradients manually (it already has helpers like `paint_glass_sheen`); it can be gradually migrated to `glass_gradient()` / `accent_gradient()` / `shadow_spec()` tokens for less duplicated tuning (separate agent owns `main.rs`).
- Actual tabular-figure rendering depends on font configuration in UI code (`main.rs` / font setup); tokens now expose where tabular numerals are intended.
- If a card-specific glass style is needed in code, use `glass_fill(GlassKind::Panel/Modal)` + `glass_card`/`glass_gradient(...)` for now (enum variants were not expanded to avoid breaking exhaustive matches).

## Notes / constraints respected
- No secrets added.
- No git commit made.
- Only `src/theme.rs` modified.