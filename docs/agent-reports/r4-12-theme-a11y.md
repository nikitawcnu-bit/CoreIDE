# R4-12 — Theme accessibility / completeness (theme.rs)

**Date:** 2026-12-25
**Agent:** r4-12 (theme-a11y)
**Owned file:** `src/theme.rs` only (`src/main.rs` not touched)
**Status:** done
**Build:** `cargo check` PASS (exit code 0)

## Scope (from task)
- Contrast on glass layers (use `contrast_ratio` / `contrasting_on`).
- Light theme glass readability (no worse than dark).
- States: disabled / error / success.
- Focus rings visible in both themes.
- Type-role tokens with real line-height/size for headings/body/captions/code.
- Keep all existing public fields/types/signatures working (grep-audited).
- Do not silently change accent color (desktop/web divergence is a brand decision).

## Compatibility audit
Grep across `src/main.rs` confirmed existing consumers of: `MaterialTheme` (many fields), `MaterialTheme::from_seed`, `MaterialTheme::glass_style`, `MaterialTheme::focus_ring`, `GlassKind::Popover` (+ other variants in API), `theme::with_alpha`, `theme::mix`, `UiTokens` (indirect), `ShadowSpec`/`shadow_spec`/`glass_gradient`/`interactive_stroke` (used by current `main.rs`).
No public fields, enum variants, or existing method signatures were removed/renamed.

## Changes made (src/theme.rs)

### 1) Contrast helpers for glass layers (uses contrast_ratio/contrasting_on)
- Added `MaterialTheme::on_glass(kind)` — picks readable primary text for a glass layer by checking `contrast_ratio(on_surface, effective_glass_bg) >= 4.5`, falls back to `on_color(bg)` / `contrasting_on`.
- Added `MaterialTheme::on_glass_variant(kind)` — secondary text on glass, targets >= ~3.8:1; falls back to a stronger on_surface mix, then `on_color`.
- Added `MaterialTheme::effective_glass_bg(kind)` — approximates the effective opaque background for a glass layer via `composite_over(glass_fill(kind), typical_backdrop)` so contrast can be evaluated realistically for translucent tokens.
- Added public `composite_over(fg, bg)` (alpha-composite foreground over opaque background).
- Added public `ensure_contrast(preferred, bg, min_ratio, light_fallback, dark_fallback)` helper (uses `contrast_ratio` + `contrasting_on`).

### 2) Light theme glass readability (tuned, no accent change)
- Light `glass_border` alpha increased (132 -> 155) and mix nudged slightly toward primary (0.10 -> 0.12) for clearer edge definition on bright surfaces.
- Dark `glass_border` alpha slightly increased (118 -> 132) for parity.
- Light glass fills remain high-opacity (readability-first): panel 226, card 232, popover 240, modal 246; dark counterparts remain translucent but with solid effective contrast.
- State overlays slightly strengthened in both themes (hover/pressed/focus/selected/dragged) so interactive feedback is visible on light glass as well.

### 3) Disabled / error / success (semantic states)
- `disabled_content` made more discernible while still muted: dark alpha 145 -> 168, light 140 -> 158. `disabled_container` alpha 22/18 -> 24/20.
- Added `disabled_text_on(bg)` — returns disabled token when composited contrast is >= 2.8:1, otherwise a stronger fallback; keeps disabled legible on glass.
- Added `disabled_fill(base)`.
- Added `status_color(kind)` (base semantic color accessor).
- Added `on_status_container(kind)` — readable text/icon color for status containers, validated with `contrast_ratio` (>= 4.5 target) with `on_color` fallback.
- Existing `ok/warn/error`, `on_ok/on_warn/on_error`, `*_container`, `StatusKind::{Ok,Warn,Error}`, `status_container()`, `on_status()` preserved. (`Ok` is the success/safe status in current API; no rename to avoid breakage.)

### 4) Focus rings (visible in both themes)
- `focus_ring()` strengthened: dark alpha 190 -> 220, light 170 -> 200 (primary color; intended >= 3:1 non-text contrast against typical surface/glass backgrounds).
- `focus_ring_subtle()` strengthened: dark 140 -> 160, light 120 -> 145.
- Added `focus_ring_strong()` for keyboard/high-emphasis contexts.
- `interactive_stroke(Focused)` continues to resolve to `focus_ring()` (existing behavior preserved).

### 5) Type-role tokens (real line-height/size)
- Verified existing `UiTokens::TYPE_ROLE` real sizes/line-heights (px): micro 11/14, caption 12/16, body 14/20, body_sm 13/18, title_sm 16/22, title 20/28, headline 24/32, code 13/18, code_sm 12/16, metric 20/24 (tabular), line_number 12/16 (tabular).
- Added additive role constants (no struct-layout change): `UiTokens::TYPE_LABEL` (12/16), `UiTokens::TYPE_BUTTON` (13/16), `UiTokens::TYPE_OVERLINE` (11/14), `UiTokens::TYPE_STATUS` (12/16, tabular).
- Existing `UiTokens::TYPE` and `UiTokens::TYPE_ROLE` fields/values kept compatible.

## Compatibility note (important)
- `ShadowSpec` field types were adjusted from `f32` to `u8/u8/i8` (`blur`, `spread`, `offset_y`) to match egui 0.31 `epaint::Shadow` and the current `main.rs` consumer (`shadow_from_spec` passes them directly). This keeps the public type/fields/method name intact and fixes a build-blocking type mismatch present in the current workspace state; numeric meaning is unchanged.

## Accent color (not changed)
- Desktop seed/accent remains `MaterialTheme::coreide_default` -> seed `[122, 162, 247]` (`#7AA2F7`, calm blue). This was **not** changed.
- R4-10 documents a brand-level divergence: web landing uses teal accent `#2F6A62` while desktop uses `#7AA2F7`. This is treated as a brand decision to resolve explicitly (shared primary token or intentional platform split), not a silent theme edit.

## Files changed
- `src/theme.rs`
- `docs/agent-reports/r4-12-theme-a11y.md` (this report)

## Verification
- `cargo check` (workspace root `D:\Users\wcnu8\Desktop\CoreIDE`): **PASS**.

## Remaining / follow-up (other agents)
- `main.rs` still hardcodes some text colors (`on_surface_variant`) on glass surfaces; it can migrate to `theme.on_glass_variant(GlassKind::...)` for guaranteed contrast on translucent layers.
- Disabled visuals are tokenized, but `main.rs` currently has no disabled control paths using them; adopt `disabled_text_on` / `disabled_fill` / `interactive_stroke(Disabled)` when disabled UI is introduced.
- Brand decision needed: unify desktop/web primary accent or document intentional divergence in `docs/BRAND.md`/design tokens.
