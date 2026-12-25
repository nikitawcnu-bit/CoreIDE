# R4-60 — Theme: build/search status link (theme.rs)

## Scope
- Touched only: `src/theme.rs`
- No git commit. No secrets.

## What was done

### 1) Build-status semantic helpers (theme-side link)
- Added `BuildStatusKind` enum: `Idle | Running | Success | Failed | Cancelled`.
- Added helpers on `MaterialTheme` (additive, no API break, reuses existing `BadgeKind` palette):
  - `build_status_badge_kind(kind) -> BadgeKind` mapping (`Idle->Neutral`, `Running->Running`, `Success->Ok`, `Failed->Error`, `Cancelled->Warn`).
  - `build_status_color(&self, kind) -> Color32` for readable status text on neutral surfaces (matches build output/status text use case).
  - `build_status_container(&self, kind) -> Color32`.
  - `build_status_on_container(&self, kind) -> Color32`.
- This provides the semantic theme API for build/run output statuses (success/error/running/idle) without duplicating palette logic.

### 2) Contrast check/fix for build output success/error colors (dark + light)
- Verified build-status text colors against common output surfaces (`surface`, `surface_container`, `surface_container_low`, `surface_container_high`, effective panel glass bg).
- Found a borderline case in light theme: success/ok text on `surface_container` was ~4.49:1.
- Adjusted light `ok` token slightly (`rgb(46,125,82)` -> `rgb(40,116,74)`) to keep AA text contrast for success output in light mode while preserving existing semantic meaning and badge contrast.
- `error`/`running`/`cancelled` status text colors pass AA on the same surfaces in both dark and light themes (covered by test).

### 3) Search field focus/selection visibility
- Confirmed existing app wiring already uses theme focus/selection tokens (`focus_ring()`, `interactive_stroke(Focused)`, `state_selected`) for TextEdit visuals.
- Increased `state_selected` alpha slightly for better visibility in text/search selections:
  - dark: `40 -> 56`
  - light: `30 -> 46`
- Kept focus ring tokens unchanged (already visible and tested); added explicit visibility test on search-field background (`surface_container_low`).

### 4) Tests added
- `running_badge_and_build_status_contrast`:
  - explicit running badge solid/container contrast check;
  - build-status -> `BadgeKind` mapping assertions;
  - build-status text contrast checks (success/error/running/cancelled/idle) on common output surfaces in dark+light;
  - build-status container foreground contrast checks.
- `selection_and_focus_visible_for_search_fields`:
  - asserts selection overlay produces visible delta on search-field background;
  - asserts focus ring / focused stroke are visible on search-field background.

Existing badge contrast tests already covered all `BadgeKind` including `Running`; new test makes the running/build-status case explicit.

## Compatibility
- No public API removed/renamed.
- Existing color tokens and helper methods preserved.
- Changes are additive (new enum/helpers/tests) plus small safe tuning of `ok` (light) and `state_selected` alpha.

## Validation
Run in `D:\Users\wcnu8\Desktop\CoreIDE`:
- `cargo check` ✅
- `cargo test -q` ✅ (11 passed, 0 failed)

## Notes / limits
- I could only modify `src/theme.rs` per assignment, so main.rs was not rewired. The new helpers are ready for build/search UI to consume (`BuildStatusKind` + build status color/container helpers).
