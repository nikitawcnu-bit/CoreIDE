# R4-50 — theme final polish (theme.rs)

## Scope
- Touched only: `src/theme.rs`
- Did not touch: `src/main.rs` (read-only inspection only), no other files changed by this agent

## What was done

### 1) Light theme polish (no dark regressions)
- Reduced "milky" light glass effect by tinting glass from `surface_container_high + primary` (instead of near-white) and slightly lowering alpha:
  - `glass` (light): alpha `214 -> 206`, tint now tonal (`surface_container_high` mix)
  - `glass_panel` (light): alpha `226 -> 220`, slightly stronger tonal mix
  - `glass_card` (light): alpha `232 -> 228`
  - `glass_modal` (light): alpha `246 -> 242` (still dense)
  - `glass_fill_sidebar` (light): alpha `218 -> 214`
  - `glass_fill_popover` (light): alpha `236` (was `240`)
- Softened light sheen/highlight to avoid washed-out glare:
  - `glass_highlight` (light): `170 -> 140`
  - `glass_sheen_top` (light): `188 -> 150`
  - `glass_sheen_bottom` (light): `14 -> 12`
- Slightly improved light border definition:
  - `glass_border` (light): alpha `155 -> 160`, primary mix `0.12 -> 0.14`
- Dark theme values for these glass layers were preserved (no dark-path changes).

### 2) Semantic tokens for build/run UI (additive)
Added missing semantic tokens/roles (kept existing success/warn/error tokens intact):
- New fields on `MaterialTheme`: `info/on_info/info_container`, `running/on_running/running_container`, `neutral/on_neutral/neutral_container`
- New enum: `BadgeKind::{Ok, Warn, Error, Info, Running, Neutral}` (additive; `StatusKind` preserved)
- New methods: `badge_color`, `badge_container`, `on_badge`, `on_badge_container`
- This covers "running / info / neutral badge" use cases for build/run/status UI without breaking existing status APIs.

### 3) 8pt-grid spacing/radius unification (aliases only)
Added additive constants/aliases in `UiTokens` (no existing constants removed/renamed):
- Grid anchors: `GRID = 8.0`, `GRID_HALF = 4.0`
- Spacing aliases: `SPACE_2/4/8/12/16/24/32`
- Radius aliases (8pt-friendly set): `RADIUS_4/8/12/16/20/24/255` (`RADIUS_PILL` alias)
- Existing `SPACING` and `RADIUS` token structs/values remain unchanged for compatibility.

### 4) Tests (theme)
- Existing theme tests left in place and still pass.
- Added 2 tests:
  - `light_theme_contrast_and_glass_readability` — explicit light-theme contrast checks (surface/text/accent/glass) and sanity check that light glass is not near-opaque.
  - `semantic_badge_tokens_have_readable_contrast` — contrast checks for new badge tokens (`on_badge` / `on_badge_container`) in both dark and light modes.

## Public compatibility
- Preserved existing public API names/methods/types used by UI (`MaterialTheme` existing fields/methods, `StatusKind`, `GlassKind`, `UiTokens::SPACING/RADIUS`, etc.).
- Changes are additive (new fields/methods/enum/constants). No removals/renames.

## Verification (run in repo root)
Commands run:
- `cargo check`
- `cargo test`

Results:
- `cargo check`: **PASS** (`Finished dev profile ...`)
- `cargo test`: **PASS** (`9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`)
  - includes new tests: `light_theme_contrast_and_glass_readability`, `semantic_badge_tokens_have_readable_contrast`

## Notes / risks
- Workspace had unrelated in-progress dirty changes (including `src/main.rs`) before/around this task; I did not modify `main.rs`.
- An earlier `cargo check` attempt in the same session surfaced a transient `main.rs` compile error (`project_search_worker` not found), but subsequent `cargo check`/`cargo test` in the same root completed green; final required checks are green.
- New semantic fields were added to `MaterialTheme` (additive). This preserves field/method compatibility but would break external struct-literal construction if any existed (none inside this crate; theme is constructed via `from_seed`).
