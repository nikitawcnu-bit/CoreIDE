# CoreIDE ? ??????-???????

**??????:** ???????? (???? ???????)  
**??????????? ?:** ?????????? IDE CoreIDE (???????? ?? Rust)  
**Sources:** `README.md`, `docs/BRAND.md`, `assets/icon.svg`

???? ???????? ?????????? ?????????? ???? ? ??????? ? ?????????? ??????-?????? CoreIDE. ?? ????????? ?????-??????? ? ??????????? ????????????? ??????? ??? **?????? (?? ?????????)** ? **???????** ???.

---

## 1. ???????? ??????? (??????? ? UI)

??? ?????-????????, ???????????? ? ?????????? ??????? UI.

| ??????? | ???????????? ??????? | ?????? | ?? ?????? |
|---|---|---|---|
| ??????? ?????? ?????? | ?????? ??????? ?????? ??????????? ???? | ???????????? ??????? ? ??????????????? ???????? ??? ?????????? ??? | ????????? ???????????? ?????, ??????? ????????? ??? ?????? ??????? |
| Speed as a feature | Interactions feel instant | 80–160ms micro-transitions, immediate feedback on press | Blocking animations, springy overshoot, >200ms UI fades |
| ????????? ???????? | ????????, ???????????? ?????? UI | ???????????? ???????????? ??????????? ? ?????????? ?????? | ???????? ???????, ????? ??????/????? ??????? ??????? |
| ???????????????? ????????? | ????????????? ???? | ????? ???????? 8px (??????? 4px), ??????? ?????? 6px | ????????? ???????, ???????????? ??????? |
| ??????? ?????????? | ???? ??????????? | ??????? focus ring, command palette ??? ???? ???????? | Affordance ?????? ?? hover, ??????? keyboard traps |

---

## 2. ??????-??????

?????????? ??????? ?????????? ??? ????:
- **Core tokens**: raw values (`color.blue.400`, `space.4`).
- **Semantic tokens**: role-based aliases (`color.bg.base`, `color.text.muted`). Components must use semantic tokens.

CSS variable convention: `--hx-<category>-<role>-<variant>` (e.g. `--hx-color-bg-base`).

### 2.1 Color – Core Palette

??????? ??????? ????????? ????????? ????? ????????? ??? ?????????. ???????? ? hex (sRGB).

#### ??????????? (???????? slate ? ????? ????????)
| ????? | Hex | ?????????? |
|---|---|---|
| `neutral.950` | `#0E1016` | Deepest background (dark) |
| `neutral.900` | `#12141A` | Brand `coreide-bg` |
| `neutral.850` | `#161922` | Sunken/inputs (dark) |
| `neutral.800` | `#1A1D26` | Brand `coreide-surface` |
| `neutral.750` | `#1F2330` | Hover surface (dark) |
| `neutral.700` | `#232733` | Brand `coreide-surface-2` |
| `neutral.650` | `#2A2F3D` | Active/selected surface (dark) |
| `neutral.600` | `#2E3445` | Brand `coreide-border` |
| `neutral.500` | `#3B4257` | Strong border / divider (dark) |
| `neutral.400` | `#5C657A` | Disabled text / icons (dark) |
| `neutral.300` | `#9AA3B2` | Brand `coreide-muted` |
| `neutral.200` | `#C4CAD6` | Secondary text (light mode) |
| `neutral.150` | `#D7DBE5` | Borders (light) |
| `neutral.100` | `#E6E8EF` | Brand `coreide-text` / light surface-2 |
| `neutral.75` | `#ECEEF4` | Light surface |
| `neutral.50` | `#F5F6F9` | Light base background |
| `neutral.0` | `#FFFFFF` | Pure white (limited use) |

#### ?????? ? ???????
| ????? | Hex | ?????????? |
|---|---|---|
| `blue.300` | `#9AB8FF` | Accent hover (dark) |
| `blue.400` | `#7AA2F7` | Brand `coreide-accent` (primary) |
| `blue.500` | `#5C8AE6` | Accent pressed |
| `blue.600` | `#3D6FD6` | Accent pressed (light) |
| `blue.100` | `#E8F0FE` | Accent subtle bg (light) |
| `blue.900` | `#1C2740` | Accent subtle bg (dark) |
| `green.400` | `#8BD5A0` | Brand `coreide-accent-2` / success |
| `green.500` | `#6FC489` | Success pressed |
| `green.100` | `#EAF7EE` | Success subtle bg (light) |
| `green.900` | `#1A2E22` | Success subtle bg (dark) |
| `yellow.400` | `#E0AF68` | Brand `coreide-warn` |
| `yellow.500` | `#D29A4D` | Warning pressed |
| `yellow.100` | `#FBF3E3` | Warning subtle bg (light) |
| `yellow.900` | `#2E2618` | Warning subtle bg (dark) |
| `red.400` | `#F7768E` | Brand `coreide-danger` |
| `red.500` | `#E05F78` | Danger pressed |
| `red.100` | `#FDEBEC` | Danger subtle bg (light) |
| `red.900` | `#2E1A1F` | Danger subtle bg (dark) |
| `purple.400` | `#BB9AF7` | Brand `coreide-purple` |
| `purple.100` | `#F2ECFE` | Purple subtle bg (light) |
| `purple.900` | `#261E36` | Purple subtle bg (dark) |
| `cyan.400` | `#7DCFFF` | Info / syntax accent |
| `orange.400` | `#FF9E64` | Syntax accent |

> **Contrast note:** Primary text on base backgrounds meets WCAG AA (≥ 4.5:1) in both themes. Accent blue (`blue.400`) on dark base is used for interactive text/icons at ≥ 3:1; for small body text on dark, prefer `blue.300`.

### 2.2 Color – Semantic Tokens

Semantic tokens are the ones components reference. See §3 for per-theme values.

| ????? | ???? |
|---|---|
| `color.bg.base` | App background |
| `color.bg.sunken` | Inset areas (editor gutter, input bg) |
| `color.bg.surface` | Panels, sidebars, status bar |
| `color.bg.elevated` | Popovers, command palette, dropdowns, tooltips |
| `color.bg.overlay` | Modal scrim |
| `color.bg.hover` | Hovered list/tab/item background |
| `color.bg.active` | Pressed/active background |
| `color.bg.selected` | Selected item background |
| `color.bg.selectedMuted` | Selected-but-unfocused item |
| `color.text.primary` | Primary text |
| `color.text.secondary` | Secondary text / labels |
| `color.text.muted` | Placeholders, metadata |
| `color.text.disabled` | Disabled text |
| `color.text.inverse` | Text on accent/solid buttons |
| `color.text.link` | Links / interactive text |
| `color.border.subtle` | Default borders, dividers |
| `color.border.strong` | Emphasized borders, input borders |
| `color.border.focus` | Focus ring |
| `color.accent.primary` | Primary accent (actions, focus, active tab) |
| `color.accent.primaryHover` | Accent hover |
| `color.accent.primaryActive` | Accent pressed |
| `color.accent.subtle` | Accent tinted background |
| `color.status.success` | Success |
| `color.status.warning` | Warning |
| `color.status.danger` | Danger/error |
| `color.status.info` | Info |
| `color.status.successSubtle` | Success tinted bg |
| `color.status.warningSubtle` | Warning tinted bg |
| `color.status.dangerSubtle` | Danger tinted bg |
| `color.status.infoSubtle` | Info tinted bg |
| `color.editor.bg` | Editor background |
| `color.editor.gutterBg` | Gutter background |
| `color.editor.lineNumber` | Line numbers |
| `color.editor.lineNumberActive` | Active line number |
| `color.editor.lineHighlight` | Current line highlight |
| `color.editor.selection` | Selection background |
| `color.editor.caret` | Cursor/caret |
| `color.editor.bracketMatch` | Bracket match highlight |
| `color.scrollbar.thumb` | Scrollbar thumb |
| `color.scrollbar.thumbHover` | Scrollbar thumb hover |
| `color.scrollbar.track` | Scrollbar track |

### 2.3 ???????

??????? ????? 8px ? ????????? 4px. ???????????? spacing tokens (??????? ?? ad-hoc ???????).

| ????? | ???????? | ???????? ????????????? |
|---|---:|---|
| `space.0` | 0px | — |
| `space.1` | 2px | Tight icon gap, hairline adjustments |
| `space.2` | 4px | Inline icon-text gap, compact padding |
| `space.3` | 6px | Small control vertical padding |
| `space.4` | 8px | Default gap, list item padding-x |
| `space.5` | 12px | Panel padding (compact), input padding-x |
| `space.6` | 16px | Panel padding (default), section gap |
| `space.8` | 24px | Section spacing, dialog padding |
| `space.10` | 32px | Large section spacing |
| `space.12` | 40px | Page-level spacing |
| `space.16` | 64px | Empty-state spacing |

**????????? layout:**

| ????? | ???????? | ?????????? |
|---|---:|---|
| `layout.sidebar.width` | 280px | Default file explorer width (resizable 200–480) |
| `layout.sidebar.minWidth` | 200px | Min sidebar |
| `layout.panel.minHeight` | 120px | Bottom panel min |
| `layout.statusbar.height` | 28px | Status bar |
| `layout.titlebar.height` | 40px | Custom title bar (desktop) |
| `layout.tab.height` | 36px | Editor tabs |
| `layout.activitybar.width` | 48px | Activity/icon rail |

### 2.4 ???????

??????? ?????? ??????: **6px**. ????????? ???????????????? ? ?????? ?????????? (??? ????????? pill-????).

| ????? | ???????? | ?????????? |
|---|---:|---|
| `radius.none` | 0px | Square edges (editor, terminal) |
| `radius.sm` | 4px | Small controls, badges, tooltips |
| `radius.md` | 6px | Default: buttons, inputs, tabs, list items |
| `radius.lg` | 8px | Panels, dropdowns, notifications |
| `radius.xl` | 12px | Dialogs, command palette, large cards |
| `radius.full` | 999px | Pills, round icon buttons, status dots |

### 2.5 ??????? ? ?????

| ????? | ???????? | ?????????? |
|---|---:|---|
| `border.width.default` | 1px | Standard borders |
| `border.width.strong` | 2px | Emphasis (rare) |
| `focus.ring.width` | 2px | Focus ring |
| `focus.ring.offset` | 1px | Offset from control edge (dark) / 0px (light, optional) |
| `focus.ring.color` | `color.border.focus` | Always use semantic token |

**Focus rule:** All keyboard-focusable controls show a 2px focus ring using `color.border.focus` on `:focus-visible` only (never on mouse click). The ring must not shift layout (use outline or box-shadow).

### 2.6 ???? ? elevation

?????? ???? ?????????? ????? ?????? ? ??????? ????; ??????? ? ????? ?????? ? ???????. Elevation ? ?????? ??????? ?????????? ?????? ??????????? + ????????; ???? ????????.

| Token | Dark theme | Light theme | Use |
|---|---|---|---|
| `shadow.none` | `none` | `none` | Flat / embedded |
| `shadow.sm` | `0 1px 2px rgba(0,0,0,0.32)` | `0 1px 2px rgba(18,20,26,0.06), 0 1px 3px rgba(18,20,26,0.04)` | Subtle lift (buttons) |
| `shadow.md` | `0 4px 12px rgba(0,0,0,0.36), 0 1px 2px rgba(0,0,0,0.24)` | `0 4px 12px rgba(18,20,26,0.10), 0 1px 2px rgba(18,20,26,0.06)` | Dropdowns, popovers |
| `shadow.lg` | `0 12px 32px rgba(0,0,0,0.45), 0 2px 6px rgba(0,0,0,0.24)` | `0 12px 32px rgba(18,20,26,0.14), 0 2px 6px rgba(18,20,26,0.08)` | Command palette, dialogs |
| `shadow.overlay` | `0 24px 48px rgba(0,0,0,0.55)` | `0 24px 48px rgba(18,20,26,0.18)` | Modal |

### 2.7 ???????????

**?????????:**
- UI: `Inter, "Segoe UI", system-ui, -apple-system, sans-serif`
- Code/mono: `"JetBrains Mono", "Cascadia Mono", Consolas, ui-monospace, monospace"`

**????? (?????????? ???????):** 12 / 13 / 14 / 16 / 20 / 24 px. Line heights ??????? ??? ????????? IDE UI.

| ????? | ?????? | Line height | ??? | Tracking | ?????????? |
|---|---:|---:|---:|---:|---|
| `type.micro` | 11px | 16px (1.45) | 400/500 | +0.01em | Tiny labels (use sparingly) |
| `type.caption` | 12px | 16px (1.33) | 400/500 | +0.01em | Badges, metadata, tab labels compact |
| `type.bodySm` | 13px | 18px (1.38) | 400/500 | 0 | Default UI body, tree items, status bar |
| `type.body` | 14px | 20px (1.43) | 400/500 | 0 | Panel body, dialogs, settings |
| `type.bodyLg` | 16px | 24px (1.5) | 400/500 | 0 | Section headings (small), empty states |
| `type.heading` | 20px | 28px (1.4) | 600 | -0.01em | Dialog titles, panel titles |
| `type.title` | 24px | 32px (1.33) | 600 | -0.01em | Welcome page, major headings |
| `type.code` | 13px | 20px (1.54) | 400 | 0 | Editor default (user-configurable) |
| `type.codeSm` | 12px | 18px (1.5) | 400 | 0 | Terminal/inline code compact |

**???????????? ??????:**
| ????? | ???????? | ?????????? |
|---|---:|---|
| `font.weight.regular` | 400 | Body, code |
| `font.weight.medium` | 500 | Labels, active tab, buttons |
| `font.weight.semibold` | 600 | Headings, emphasis |

**???????:**
- Default UI size is **13px** (`type.bodySm`) for density appropriate to an IDE.
- Editor font size is user-configurable; default 13px JetBrains Mono.
- Never use font weight < 400. Avoid bold (700) in UI; reserve 600 for headings.
- Use tabular numerals (`font-variant-numeric: tabular-nums`) for line numbers, counters, and status metrics.

### 2.8 Z-index ? ????

| ????? | ???????? | ?????????? |
|---|---:|---|
| `z.base` | 0 | Default content |
| `z.sticky` | 10 | Sticky headers |
| `z.dropdown` | 100 | Dropdowns, context menus |
| `z.tooltip` | 200 | Tooltips |
| `z.modal` | 300 | Command palette, dialogs |
| `z.toast` | 400 | Notifications/toasts |
| `z.overlay` | 500 | Drag overlays, global scrim |

---

## 3. ??????? ??????? ??? ?????? ? ??????? ???

?????? ???? ? ?? ?????????. ??????? ? ??????????? ???? ? ??? ?? ????????????? ??????????.

| ????????????? ????? | ?????? (default) | ??????? | ?????????? |
|---|---|---|---|
| `color.bg.base` | `#12141A` (`neutral.900`) | `#F5F6F9` (`neutral.50`) | App canvas |
| `color.bg.sunken` | `#0E1016` (`neutral.950`) | `#ECEEF4` (`neutral.75`) | Inputs, editor gutter inset |
| `color.bg.surface` | `#1A1D26` (`neutral.800`) | `#FFFFFF` (`neutral.0`) | Panels, sidebars |
| `color.bg.elevated` | `#232733` (`neutral.700`) | `#FFFFFF` (`neutral.0`) | Popovers, palette |
| `color.bg.overlay` | `rgba(14,16,22,0.60)` | `rgba(18,20,26,0.32)` | Modal scrim |
| `color.bg.hover` | `#1F2330` (`neutral.750`) | `#ECEEF4` (`neutral.75`) | List/tab hover |
| `color.bg.active` | `#2A2F3D` (`neutral.650`) | `#E2E6EE` | Pressed |
| `color.bg.selected` | `#1C2740` (`blue.900`) | `#E8F0FE` (`blue.100`) | Selected item |
| `color.bg.selectedMuted` | `#232938` | `#EEF1F6` | Selected, unfocused |
| `color.text.primary` | `#E6E8EF` (`neutral.100`) | `#1A1D26` (`neutral.800`) | Primary text |
| `color.text.secondary` | `#9AA3B2` (`neutral.300`) | `#5C657A` (`neutral.400`) | Secondary |
| `color.text.muted` | `#7A8496` | `#6B758A` | Placeholders/metadata |
| `color.text.disabled` | `#5C657A` (`neutral.400`) | `#9AA3B2` (`neutral.300`) | Disabled |
| `color.text.inverse` | `#12141A` (`neutral.900`) | `#FFFFFF` (`neutral.0`) | On solid accent |
| `color.text.link` | `#9AB8FF` (`blue.300`) | `#3D6FD6` (`blue.600`) | Links |
| `color.border.subtle` | `#2E3445` (`neutral.600`) | `#D7DBE5` (`neutral.150`) | Default borders |
| `color.border.strong` | `#3B4257` (`neutral.500`) | `#B8C0D0` | Input/strong border |
| `color.border.focus` | `#7AA2F7` (`blue.400`) | `#5C8AE6` (`blue.500`) | Focus ring |
| `color.accent.primary` | `#7AA2F7` (`blue.400`) | `#4D7FE0` | Primary action |
| `color.accent.primaryHover` | `#9AB8FF` (`blue.300`) | `#3D6FD6` (`blue.600`) | Hover |
| `color.accent.primaryActive` | `#5C8AE6` (`blue.500`) | `#2F5FC4` | Pressed |
| `color.accent.subtle` | `#1C2740` (`blue.900`) | `#E8F0FE` (`blue.100`) | Tinted bg |
| `color.status.success` | `#8BD5A0` (`green.400`) | `#3F9E5F` | Success |
| `color.status.warning` | `#E0AF68` (`yellow.400`) | `#B87A1E` | Warning |
| `color.status.danger` | `#F7768E` (`red.400`) | `#D9546C` | Danger |
| `color.status.info` | `#7DCFFF` (`cyan.400`) | `#2B8FB8` | Info |
| `color.status.successSubtle` | `#1A2E22` (`green.900`) | `#EAF7EE` (`green.100`) | — |
| `color.status.warningSubtle` | `#2E2618` (`yellow.900`) | `#FBF3E3` (`yellow.100`) | — |
| `color.status.dangerSubtle` | `#2E1A1F` (`red.900`) | `#FDEBEC` (`red.100`) | — |
| `color.status.infoSubtle` | `#162733` | `#E8F6FB` | — |
| `color.editor.bg` | `#12141A` (`neutral.900`) | `#FFFFFF` (`neutral.0`) | Editor canvas |
| `color.editor.gutterBg` | `#12141A` (`neutral.900`) | `#F7F8FA` | Gutter |
| `color.editor.lineNumber` | `#5C657A` (`neutral.400`) | `#9AA3B2` (`neutral.300`) | Line numbers |
| `color.editor.lineNumberActive` | `#C4CAD6` | `#5C657A` | Active line no. |
| `color.editor.lineHighlight` | `#1A1F2B` | `#F2F4F8` | Current line |
| `color.editor.selection` | `#2A3A5C` | `#D6E4FB` | Selection |
| `color.editor.caret` | `#7AA2F7` (`blue.400`) | `#3D6FD6` (`blue.600`) | Caret |
| `color.editor.bracketMatch` | `#3B4257` | `#D7DBE5` | Bracket match |
| `color.scrollbar.thumb` | `rgba(154,163,178,0.28)` | `rgba(92,101,122,0.28)` | Thumb |
| `color.scrollbar.thumbHover` | `rgba(154,163,178,0.48)` | `rgba(92,101,122,0.45)` | Thumb hover |
| `color.scrollbar.track` | `transparent` | `transparent` | Track |

### 3.1 ????????? ?????????? (??????? ???????)

?????? syntax-???? ? ????????? ????????; ????? ??????? ????????????? ?????, ????????????? ? ?????-????????.

| ???? ?????????? | ?????? | ??????? |
|---|---|---|
| `syntax.keyword` | `#BB9AF7` (purple) | `#7C5CC4` |
| `syntax.function` | `#7AA2F7` (blue) | `#3D6FD6` |
| `syntax.string` | `#8BD5A0` (green) | `#3F9E5F` |
| `syntax.number` | `#FF9E64` (orange) | `#D9773A` |
| `syntax.type` | `#7DCFFF` (cyan) | `#2B8FB8` |
| `syntax.constant` | `#E0AF68` (yellow) | `#B87A1E` |
| `syntax.comment` | `#6B758A` | `#8A93A3` |
| `syntax.operator` | `#C4CAD6` | `#5C657A` |
| `syntax.punctuation` | `#9AA3B2` | `#6B758A` |
| `syntax.tag` | `#F7768E` (red) | `#D9546C` |
| `syntax.attribute` | `#E0AF68` (yellow) | `#B87A1E` |
| `syntax.variable` | `#E6E8EF` | `#2A2F3D` |
| `syntax.invalid` | `#F7768E` | `#D9546C` |

---

## 4. ???????????? ???????????

### 4.1 ?????????? ??????? ???????????

- **Sizing:** Default control height 28px (compact/IDE density). Large 32px. Small 24px.
- **Padding:** Horizontal padding >= 8px for text controls.
- **Icon alignment:** Icons are vertically centered; icon-only controls are square.
- **Hit target:** Minimum interactive target 24x24px (prefer 28x28px) even if visual is smaller.
- **Truncation:** File names and paths truncate in the middle (`dir/…/file.rs`) when possible; labels truncate at end with ellipsis.
- **Focus:** `:focus-visible` shows `2px` outline in `color.border.focus` with `1px` offset (outside). No focus ring on mouse click.

### 4.2 ??????

#### ????????
| ??????? | ?????????? | ?? ????????? (dark) |
|---|---|---|
| `primary` | Main action (one per view) | bg `color.accent.primary`, text `color.text.inverse` |
| `secondary` | Standard actions | bg `color.bg.elevated`, text `color.text.primary`, border `color.border.subtle` |
| `ghost` | Low-emphasis actions, toolbars | bg transparent, text `color.text.secondary` |
| `danger` | Destructive action | bg `color.status.danger`, text `#12141A` |

#### ???????
| ?????? | ?????? | Padding X | ????? | ?????? | ?????? ?????? |
|---|---:|---:|---|---:|---:|
| `sm` | 24px | 8px | `type.caption` (12) | 6px | 16px |
| `md` (default) | 28px | 12px | `type.bodySm` (13) | 6px | 16px |
| `lg` | 32px | 16px | `type.body` (14) | 6px | 16px |

#### ????????? (??? ????????)
| ????????? | ?????????? |
|---|---|
| Default | As per variant |
| Hover | `primary`: `color.accent.primaryHover`; `secondary`: bg `color.bg.hover`, border `color.border.strong`; `ghost`: bg `color.bg.hover`, text `color.text.primary`; `danger`: lighten/tint +5% or `#FF8A9E` (dark) |
| Active/Pressed | `primary`: `color.accent.primaryActive`; others: bg `color.bg.active`; scale not used (no motion jump) |
| Focus-visible | 2px focus ring `color.border.focus`, offset 1px |
| Disabled | 40% opacity equivalent: bg/border muted, text `color.text.disabled`, cursor `not-allowed`, no hover |
| Loading | Keep width stable, show 16px spinner in place of leading icon, text remains, `aria-busy` |

**Content:** 8px gap between icon and label. Label is sentence case. No ALL CAPS.

### 4.3 Icon-??????

Used in toolbars, tab close, panel actions.

| Size | Box | Icon | Radius |
|---|---:|---:|---:|
| `sm` | 24x24px | 16px | 6px |
| `md` (default) | 28x28px | 16px | 6px |
| `lg` | 32x32px | 20px | 6px |

| ????????? | ?????????? |
|---|---|
| Default | bg transparent, icon `color.text.secondary` |
| Hover | bg `color.bg.hover`, icon `color.text.primary` |
| Active | bg `color.bg.active` |
| Focus-visible | 2px focus ring |
| Disabled | icon `color.text.disabled`, no hover bg |
| Selected/Toggle-on | bg `color.accent.subtle`, icon `color.accent.primary` |

**Rule:** Icon-only buttons must have a tooltip and accessible name.

### 4.4 ??????? (??????? ?????????)

Horizontal tabs above the editor. Height 36px.

| ???????? | ???????? |
|---|---|
| Height | 36px (`layout.tab.height`) |
| Padding | 0 12px (left/right); 8px gap between label and close icon |
| Font | `type.bodySm` 13px, medium (500) when active, regular when inactive |
| Radius | 0 (tab strip is flush); active indicator is a 2px top or bottom accent line |
| Max width | 220px; min width 100px; truncate middle |
| Icon | 16px file-type icon before label (optional) |
| Close button | 16px icon in 20x20 hit area, visible on hover/active tab; hidden on inactive (show on hover) |
| Modified indicator | 8px dot in `color.text.secondary` (or accent) replaces/overlays close when unsaved |

| State | Background | Text | Indicator/border |
|---|---|---|---|
| Default (inactive) | `color.bg.surface` | `color.text.secondary` | bottom border `color.border.subtle` |
| Hover | `color.bg.hover` | `color.text.primary` | bottom border `color.border.subtle` |
| Active | `color.bg.base` (merges with editor) | `color.text.primary` | 2px top line `color.accent.primary`; no bottom border (connects to editor) |
| Focus-visible | as current + focus ring inset | — | ring inside tab bounds |
| Disabled | n/a (tabs not disabled) | — | — |
| Dragging | `color.bg.elevated`, `shadow.md`, 0.96 opacity | — | — |

**Tab bar:** background `color.bg.surface`, bottom border 1px `color.border.subtle`. Overflow shows scroll/chevrons; no wrapping.

### 4.5 Tree View / ???????? ??????????

Used for file tree, outline, search results tree.

| ???????? | ???????? |
|---|---|
| Row height | 28px (compact, default) / 24px (dense option) |
| Indent per level | 16px |
| Padding | 4px 8px (right side) |
| Font | `type.bodySm` 13px |
| Icon | 16px, before label, 6px gap to label |
| Chevron | 16px, rotates 90° (collapsed → expanded), 120ms ease-out |
| Radius | 6px (row highlight), inset 4px from container edge |

| State | Background | Text/icon | Details |
|---|---|---|---|
| Default | transparent | text `color.text.primary`, icon `color.text.secondary` (or file-type color) |
| Hover | `color.bg.hover` | text `color.text.primary` | show inline actions (optional) on right |
| Active/Pressed | `color.bg.active` | — | — |
| Selected (focused) | `color.bg.selected` | text `color.text.primary` | 1px left accent bar (2px wide) `color.accent.primary` optional |
| Selected (unfocused) | `color.bg.selectedMuted` | text `color.text.primary` | no accent bar |
| Focus-visible | focus ring inset | — | keyboard navigation ring |
| Disabled | transparent | `color.text.disabled` | rare |
| Cut/drag source | 50% opacity | — | — |
| Drop target | `color.accent.subtle` bg + 1px `color.accent.primary` outline | — | — |

**Guides:** Optional indent guides 1px `color.border.subtle` (low opacity). Git status colors appear as small badge/text tint on the right (added=`success`, modified=`warning`, deleted=`danger`, untracked=`muted`).

### 4.6 ???????? ?????? (????? / ????????? / ?????????? ??????)

| ???????? | ???????? |
|---|---|
| Row height | 28px (compact) / 32px (default) / 40px (with description) |
| Padding | 8px 12px |
| Radius | 6px |
| Label | `type.bodySm` 13px, `color.text.primary` |
| Description | `type.caption` 12px, `color.text.secondary` (second line) |
| Meta/shortcut | `type.caption` 12px, `color.text.muted`, right-aligned |

States mirror tree view: hover `color.bg.hover`, active `color.bg.active`, selected `color.bg.selected`, focus-visible ring.

### 4.7 ???? ?????

Applies to text input, search box, settings inputs.

| ???????? | ???????? |
|---|---|
| Height | 28px (sm) / 32px (md, default) |
| Padding | 0 10px (text); 8px when with icon |
| Font | `type.bodySm` 13px |
| Radius | 6px |
| Background | `color.bg.sunken` |
| Border | 1px `color.border.subtle` |
| Text | `color.text.primary` |
| Placeholder | `color.text.muted` |
| Icon (leading) | 16px, `color.text.muted`, 8px gap |

| State | Border | Background | Other |
|---|---|---|---|
| Default | `color.border.subtle` | `color.bg.sunken` | — |
| Hover | `color.border.strong` | `color.bg.sunken` | — |
| Focused | `color.border.focus` | `color.bg.sunken` | 2px focus ring (or border swaps to focus + outer glow none; prefer ring) |
| Disabled | `color.border.subtle` | `color.bg.surface` | text `color.text.disabled`, 50% opacity |
| Error | `color.status.danger` | `color.bg.sunken` | error message below in `type.caption`, `color.status.danger` |
| Read-only | `color.border.subtle` | `color.bg.surface` | text `color.text.secondary` |

**Selection inside input:** uses `color.editor.selection`. Caret uses `color.accent.primary`.

### 4.8 Command Palette

A centered overlay palette (keyboard-first). Inspired by modern command palettes; visually calm.

| ???????? | ???????? |
|---|---|
| Width | 640px (max 90vw) |
| Max height | 420px (results list scrolls) |
| Position | Top-centered, 12vh from top |
| Background | `color.bg.elevated` |
| Border | 1px `color.border.subtle` |
| Radius | 12px (`radius.xl`) |
| Shadow | `shadow.lg` |
| Scrim | `color.bg.overlay` (optional, subtle) |

**Structure:**
1. **Input row** (48px): leading search icon (20px), input text `type.body` 14px, placeholder "Type a command or search...", trailing hint (e.g. `Esc`). Bottom border 1px `color.border.subtle`.
2. **Results list**: padding 6px. Group headers: `type.caption` 12px, `color.text.muted`, uppercase tracking +0.04em, padding 8px 10px 4px.
3. **Result item** (32px): icon 16px, label 13px, description/ path `color.text.secondary` truncated, shortcut right-aligned in `type.caption` with kbd styling.
4. **Footer** (optional, 28px): hint text `type.caption` `color.text.muted`.

**Result item states:** default transparent; hover/active-selection `color.bg.selected` (or `color.bg.hover` for hover, `color.bg.selected` for keyboard-selected); selected shows `color.text.primary`. No heavy borders.

**Keyboard hints (kbd):** inline keycaps: bg `color.bg.surface`, border `color.border.subtle`, radius 4px, font `type.caption` mono, padding 1px 5px.

**Motion:** open 120ms fade+scale (0.98→1), close 80ms fade. No bounce.

### 4.9 Tooltips

| ???????? | ???????? |
|---|---|
| Max width | 280px |
| Padding | 6px 8px |
| Radius | 4px (`radius.sm`) |
| Background | `#232733` (dark) / `#1A1D26` (light inverted) |
| Text | `#E6E8EF` (13px/12px) |
| Border | 1px `rgba(255,255,255,0.08)` (dark) / none (light) |
| Shadow | `shadow.md` |
| Arrow | optional, 6px |

**Behavior:** appear after 500ms delay, hide immediately on pointer leave/blur/scroll. No animation longer than 100ms (fade only). Shortcut hints inside tooltip use muted kbd style.

### 4.10 ???????? Status Bar

Status bar: height 28px, background `color.bg.surface` (or `color.accent.primary` for "remote" mode — future), top border 1px `color.border.subtle`. Font `type.caption`/`type.bodySm` 12–13px.

| ???????? | ???????? |
|---|---|
| Item height | 28px (full bar) |
| Item padding | 0 8px |
| Gap icon-label | 6px |
| Icon size | 14px (compact) or 16px |
| Text | `color.text.secondary` default |
| Separator | 1px `color.border.subtle` (optional) or just spacing |

| ????????? | ?????????? |
|---|---|
| Default | transparent bg, text `color.text.secondary` |
| Hover (interactive) | bg `color.bg.hover`, text `color.text.primary` |
| Active | bg `color.bg.active` |
| Focus-visible | focus ring inset |
| Status colors | Use semantic status colors for errors/warnings counts (e.g. danger icon + count) |

**Regions:** left (git branch, errors/warnings), right (line/col, encoding, language, EOL, notifications). Items are clickable buttons when interactive.

### 4.11 ??????

| Variant | Use | Style |
|---|---|---|
| `neutral` | Counts, metadata | bg `color.bg.active`, text `color.text.secondary` |
| `accent` | New, primary count | bg `color.accent.subtle`, text `color.accent.primary` |
| `success` | Passed/synced | bg `color.status.successSubtle`, text `color.status.success` |
| `warning` | Attention | bg `color.status.warningSubtle`, text `color.status.warning` |
| `danger` | Errors | bg `color.status.dangerSubtle`, text `color.status.danger` |

| ???????? | ???????? |
|---|---|
| Height | 18px (sm) / 20px (md) |
| Padding | 0 6px |
| Radius | 4px (default) or `radius.full` (pill/count) |
| Font | `type.caption` 11–12px, weight 500 |
| Min width (count) | 18px, center-aligned |

### 4.12 ??????????? / Toasts

Non-blocking toasts for background task status; richer notifications in a notification center.

| ???????? | ???????? |
|---|---|
| Width | 360px (min 320, max 420) |
| Padding | 12px 14px |
| Radius | 8px (`radius.lg`) |
| Background | `color.bg.elevated` |
| Border | 1px `color.border.subtle` |
| Shadow | `shadow.lg` |
| Icon | 18px left, status-colored |
| Title | `type.bodySm` 13px, weight 500, `color.text.primary` |
| Body | `type.caption` 12px, `color.text.secondary` |
| Actions | ghost/small buttons at bottom, 8px gap |
| Close | icon button top-right |

| Variant | Icon/accent color | Left accent (optional) |
|---|---|---|
| `info` | `color.status.info` | 3px left bar info |
| `success` | `color.status.success` | success |
| `warning` | `color.status.warning` | warning |
| `error` | `color.status.danger` | danger |

**Behavior:** stack bottom-right, 8px gap. Auto-dismiss after 5s (info/success); persist until dismissed (warning/error) unless configured. Max 3 visible; rest queued. Hover pauses auto-dismiss.

**Motion:** enter 160ms slide-in from right (8px) + fade; exit 120ms fade-out. No bounce.

### 4.13 Scrollbars

Minimal, low-chrome scrollbars that don't compete with content.

| ???????? | ???????? |
|---|---|
| Track width | 10px (container), thin visual |
| Thumb width | 6px default, expands to 8px on hover/drag |
| Thumb radius | `radius.full` |
| Thumb color | `color.scrollbar.thumb` |
| Thumb hover/active | `color.scrollbar.thumbHover` |
| Track color | `color.scrollbar.track` |
| Min thumb length | 24px |
| Margin | 2px from edge |

**Behavior:** overlay scrollbars (do not consume layout width) where platform allows. Fade in on scroll/hover, fade out after 1s idle. Always visible in code editor minimap gutter if needed for accessibility setting.

### 4.14 ??????????? ???? / Dropdown (????????)

Included for completeness as it's used by many components.

| ???????? | ???????? |
|---|---|
| Min width | 180px, max 320px |
| Padding | 4px (vertical container padding) |
| Radius | 8px |
| Background | `color.bg.elevated` |
| Border | 1px `color.border.subtle` |
| Shadow | `shadow.md` |
| Item height | 28px |
| Item padding | 0 12px |
| Item radius | 4px (inset) |
| Separator | 1px `color.border.subtle`, margin 4px 8px |
| Shortcut | right-aligned, `color.text.muted`, 12px |

Item states same as list items. Danger item uses `color.status.danger` text on hover bg `color.status.dangerSubtle`.

---

## 5. ???????????

### 5.1 ?????

- **Style:** Outline/stroke icons, geometric, consistent with the core/precise brand.
- **Stroke caps/joins:** Round caps and round joins for a calm, friendly-technical feel.
- **Corners:** Slightly rounded to match 6px UI radius language.
- **Optical alignment:** Icons should be optically centered (play/triangles, arrows may need 1px optical nudge).
- **Color:** Icons inherit currentColor. Use semantic text/icon colors; do not hardcode fills except file-type brand icons (optional, future).

### 5.2 ????? ???????? ? ???????

| Size | Canvas | Live area | Stroke | Use |
|---:|---:|---:|---:|---|
| 16px | 16x16 | 14x14 (1px padding) | 1.5px | Default UI (tree, tabs, inputs, menus) |
| 20px | 20x20 | 18x18 | 1.5px | Toolbars, command palette leading icons, empty states (small) |
| 24px | 24x24 | 22x22 | 1.75px | Feature icons, welcome/empty states, notifications |

**???????:**
- Default icon size in IDE density is **16px**.
- Use 1.5px stroke at 16/20px for crisp rendering; avoid 1px hairlines on dark backgrounds.
- Align icon shapes to the pixel grid where possible; for 1.5px strokes, center-align strokes on half-pixels as needed for crispness.
- Maintain consistent visual weight across icons (a circle and a square should feel equally heavy).
- Filled icons are reserved for active/toggle-on states of select icons (e.g. breakpoint, debug pause) and status indicators.

### 5.3 ?????????? ? ??????????? ??????

- Naming: icon-<name> (e.g. icon-file, icon-folder-open, icon-git-branch).
- Variants: -outline (default), -filled (active/stateful). Only create filled variants when needed.
- Group by domain: ile, git, editor, debug, 
avigation, status, ction.

### 5.4 ??????? ????? ?????? IDE

??????????? ????? ??????, ??????????? ??? ?????? ???????? ????????.

| Domain | Icons | Notes |
|---|---|---|
| File / Explorer | ile, ile-code, ile-text, older, older-open, older-root, 
ew-file, 
ew-folder, 
efresh, collapse-all | File-type icons can be deferred; start with generic + code |
| Navigation | chevron-right, chevron-down, chevron-up, chevron-left, rrow-left, rrow-right, go-to-file, readcrumb-separator | Chevron-right rotates to down for expand |
| Editor actions | close, close-all, save, save-all, edit, undo, 
edo, copy, paste, cut, search, 
eplace, ormat | Close used in tabs/palette/toasts |
| Search / Palette | search, command, ilter, case-sensitive, whole-word, 
egex, match-case | Toggle icons for search options |
| Git / SCM | git-branch, git-commit, git-merge, git-pull, git-push, git-stash, diff, dded, modified, deleted, untracked, conflict | Status dots/badges may supplement |
| Panels / Layout | sidebar, panel-bottom, panel-right, 	erminal, explorer, extensions, settings, settings-gear, layout | Activity bar icons |
| Debug / Run | 
un, debug, pause, stop, step-over, step-into, step-out, 
estart, reakpoint, reakpoint-active | Filled for active breakpoint |
| Status / Feedback | info, warning, error, success, ell, ell-dot, loading/spinner, check, question | Semantic colors applied via token |
| Window / App | menu, minimize, maximize, 
estore, window-close, external-link, link, more-horizontal, more-vertical | Title bar controls |
| Misc | ellipsis, kebab, pin, pinned, lock, unlock, eye, eye-off, 	rash, download, upload, split-horizontal, split-vertical | As needed |

**?????? ???????? (?????????? ?? ??????????):** SVG sprites or individual SVGs, 16/20/24 sizes sharing the same 24-unit design grid scaled. Prefer a single 16px-base set that also renders cleanly at 20/24 with stroke adjustment.

---

## 6. ????????? motion

Motion ????????? ???????? ? ???????. ?? ????????? ? **?????? motion**.

### 6.1 ????????

1. **Instant by default.** Most state changes (selection, focus, tab switch, panel toggle) are immediate with no animation.
2. **Motion explains change.** Animate only when motion helps the user understand spatial or state change (open/close overlay, expand/collapse, toast enter/exit).
3. **Short and linear-ish.** Keep durations under 200ms. Prefer ease-out for entrances, ease-in for exits.
4. **No blocking.** Animations must never block input or delay content availability.
5. **Respect reduced motion.** When prefers-reduced-motion: reduce (or OS equivalent), disable non-essential motion; use instant state changes or opacity-only fades <= 80ms.

### 6.2 ????? ?????????????

| Token | Duration | Use |
|---|---:|---|
| motion.duration.instant | 0ms | Default state changes, selection, focus |
| motion.duration.fast | 80ms | Hover color fades, tooltip fade, small feedback |
| motion.duration.base | 120ms | Overlay open/close, dropdown, command palette |
| motion.duration.moderate | 160ms | Toast enter, panel slide (small distance) |
| motion.duration.slow | 200ms | Max for UI; large panel collapse/expand (rare) |

**Never exceed 200ms** for UI transitions. Progress indicators/spinners are loops, not transitions.

### 6.3 Easing

| ????? | ???????? | ?????????? |
|---|---|---|
| motion.ease.standard | cubic-bezier(0.2, 0.0, 0.2, 1.0) | General UI transitions |
| motion.ease.enter | cubic-bezier(0.0, 0.0, 0.2, 1.0) | Elements entering (decelerate) |
| motion.ease.exit | cubic-bezier(0.4, 0.0, 1.0, 1.0) | Elements leaving (accelerate) |
| motion.ease.linear | linear | Opacity-only fades, spinners |

**Avoid:** bounce/elastic easing, overshoot, spring physics for standard UI.

### 6.4 ??? ??????????? (? ??? ???)

| Component / Action | Animate? | Spec |
|---|---|---|
| Button hover/active | Yes (subtle) | background-color 80ms ease.standard |
| Focus ring appearance | No | Instant (must be visible immediately) |
| Tab switch (active tab) | No | Instant content switch; tab indicator color instant |
| Tab close | Optional | 120ms width collapse + fade (can be instant) |
| Tree expand/collapse | Yes (subtle) | Chevron rotate 120ms ease.standard; content reveal 120ms height or instant (prefer instant for large trees) |
| Dropdown/context menu open | Yes | 120ms fade + translateY(-4px>0) ease.enter |
| Dropdown close | Yes | 80ms fade ease.exit |
| Command palette open | Yes | 120ms fade + scale(0.98>1) ease.enter |
| Command palette close | Yes | 80ms fade ease.exit |
| Tooltip show | Yes | 100ms fade after 500ms delay |
| Tooltip hide | Yes | 80ms fade, no delay |
| Toast enter | Yes | 160ms slide-in(8px from edge) + fade ease.enter |
| Toast exit | Yes | 120ms fade-out ease.exit |
| Modal/dialog open | Yes | 120ms fade + scale(0.98>1); scrim 120ms fade |
| Scrollbar thumb fade | Yes | 120ms fade in, 200ms fade out after 1s idle |
| Panel resize | No | Real-time, follows pointer |
| Editor cursor blink | Yes (loop) | 530ms blink cycle; disable when typing; respect reduced motion |
| Loading spinner | Yes (loop) | 800ms linear rotation |
| Progress bar | Yes | Value changes 160ms linear; indeterminate 1.2s loop |
| Drag ghost | No | Follows pointer immediately |

### 6.5 ?????????? ?? ??????????

- Animate only opacity, 	ransform, and color/ackground-color where possible (cheap compositing).
- Avoid animating width/height/	op/left on hot paths; if height animation is needed (tree expand), keep it short (120ms) and consider max-height or virtualized reveal.
- For Rust/native UI frameworks, map these tokens to the framework's animation primitives; keep the same durations/easing values.

---

## 7. ??????????? ???? ??????? (CSS Variables)

????????? CSS-???????? ???? ? ??????????? ?????????? ???????. ??? ????? ???????????? ??? Rust UI theming-??????? (????????, ????????????? ? TOML/JSON ??? ??????? ?? ????? GPUI/iced).

`css
/* CoreIDE Design Tokens - reference
   Default theme: dark. Light overrides via [data-theme="light"]. */

:root,
[data-theme="dark"] {
  /* ---- Color: core neutrals ---- */
  --hx-neutral-950: #0E1016;
  --hx-neutral-900: #12141A;
  --hx-neutral-850: #161922;
  --hx-neutral-800: #1A1D26;
  --hx-neutral-750: #1F2330;
  --hx-neutral-700: #232733;
  --hx-neutral-650: #2A2F3D;
  --hx-neutral-600: #2E3445;
  --hx-neutral-500: #3B4257;
  --hx-neutral-400: #5C657A;
  --hx-neutral-300: #9AA3B2;
  --hx-neutral-200: #C4CAD6;
  --hx-neutral-100: #E6E8EF;
  --hx-neutral-0:   #FFFFFF;

  /* ---- Color: accent/status ---- */
  --hx-blue-300:  #9AB8FF;
  --hx-blue-400:  #7AA2F7;
  --hx-blue-500:  #5C8AE6;
  --hx-blue-900:  #1C2740;
  --hx-green-400: #8BD5A0;
  --hx-green-900: #1A2E22;
  --hx-yellow-400:#E0AF68;
  --hx-yellow-900:#2E2618;
  --hx-red-400:   #F7768E;
  --hx-red-900:   #2E1A1F;
  --hx-purple-400:#BB9AF7;
  --hx-cyan-400:  #7DCFFF;
  --hx-orange-400:#FF9E64;

  /* ---- Semantic: background ---- */
  --hx-color-bg-base:          #12141A;
  --hx-color-bg-sunken:        #0E1016;
  --hx-color-bg-surface:       #1A1D26;
  --hx-color-bg-elevated:      #232733;
  --hx-color-bg-overlay:       rgba(14, 16, 22, 0.60);
  --hx-color-bg-hover:         #1F2330;
  --hx-color-bg-active:        #2A2F3D;
  --hx-color-bg-selected:      #1C2740;
  --hx-color-bg-selected-muted:#232938;

  /* ---- Semantic: text ---- */
  --hx-color-text-primary:   #E6E8EF;
  --hx-color-text-secondary: #9AA3B2;
  --hx-color-text-muted:     #7A8496;
  --hx-color-text-disabled:  #5C657A;
  --hx-color-text-inverse:   #12141A;
  --hx-color-text-link:      #9AB8FF;

  /* ---- Semantic: border ---- */
  --hx-color-border-subtle: #2E3445;
  --hx-color-border-strong: #3B4257;
  --hx-color-border-focus:  #7AA2F7;

  /* ---- Semantic: accent ---- */
  --hx-color-accent-primary:       #7AA2F7;
  --hx-color-accent-primary-hover: #9AB8FF;
  --hx-color-accent-primary-active:#5C8AE6;
  --hx-color-accent-subtle:        #1C2740;

  /* ---- Semantic: status ---- */
  --hx-color-status-success:        #8BD5A0;
  --hx-color-status-warning:        #E0AF68;
  --hx-color-status-danger:         #F7768E;
  --hx-color-status-info:           #7DCFFF;
  --hx-color-status-success-subtle: #1A2E22;
  --hx-color-status-warning-subtle: #2E2618;
  --hx-color-status-danger-subtle:  #2E1A1F;
  --hx-color-status-info-subtle:    #162733;

  /* ---- Semantic: editor ---- */
  --hx-color-editor-bg:              #12141A;
  --hx-color-editor-gutter-bg:       #12141A;
  --hx-color-editor-line-number:     #5C657A;
  --hx-color-editor-line-number-active:#C4CAD6;
  --hx-color-editor-line-highlight:  #1A1F2B;
  --hx-color-editor-selection:       #2A3A5C;
  --hx-color-editor-caret:           #7AA2F7;
  --hx-color-editor-bracket-match:   #3B4257;

  /* ---- Semantic: scrollbar ---- */
  --hx-color-scrollbar-thumb:       rgba(154, 163, 178, 0.28);
  --hx-color-scrollbar-thumb-hover: rgba(154, 163, 178, 0.48);
  --hx-color-scrollbar-track:       transparent;

  /* ---- Typography ---- */
  --hx-font-ui:   "Inter", "Segoe UI", system-ui, -apple-system, sans-serif;
  --hx-font-mono: "JetBrains Mono", "Cascadia Mono", Consolas, ui-monospace, monospace;

  --hx-font-size-micro:   11px;
  --hx-font-size-caption: 12px;
  --hx-font-size-body-sm: 13px;
  --hx-font-size-body:    14px;
  --hx-font-size-body-lg: 16px;
  --hx-font-size-heading: 20px;
  --hx-font-size-title:   24px;

  --hx-line-height-tight:   1.33;
  --hx-line-height-normal:  1.45;
  --hx-line-height-relaxed: 1.6;

  --hx-font-weight-regular:  400;
  --hx-font-weight-medium:   500;
  --hx-font-weight-semibold: 600;

  /* ---- Spacing ---- */
  --hx-space-0:  0px;
  --hx-space-1:  2px;
  --hx-space-2:  4px;
  --hx-space-3:  6px;
  --hx-space-4:  8px;
  --hx-space-5:  12px;
  --hx-space-6:  16px;
  --hx-space-8:  24px;
  --hx-space-10: 32px;
  --hx-space-12: 40px;
  --hx-space-16: 64px;

  /* ---- Radius ---- */
  --hx-radius-none: 0px;
  --hx-radius-sm:   4px;
  --hx-radius-md:   6px;
  --hx-radius-lg:   8px;
  --hx-radius-xl:   12px;
  --hx-radius-full: 999px;

  /* ---- Border / focus ---- */
  --hx-border-width:        1px;
  --hx-border-width-strong: 2px;
  --hx-focus-ring-width:    2px;
  --hx-focus-ring-offset:   1px;

  /* ---- Shadow ---- */
  --hx-shadow-none:    none;
  --hx-shadow-sm:      0 1px 2px rgba(0, 0, 0, 0.32);
  --hx-shadow-md:      0 4px 12px rgba(0, 0, 0, 0.36), 0 1px 2px rgba(0, 0, 0, 0.24);
  --hx-shadow-lg:      0 12px 32px rgba(0, 0, 0, 0.45), 0 2px 6px rgba(0, 0, 0, 0.24);
  --hx-shadow-overlay: 0 24px 48px rgba(0, 0, 0, 0.55);

  /* ---- Motion ---- */
  --hx-motion-duration-instant:  0ms;
  --hx-motion-duration-fast:     80ms;
  --hx-motion-duration-base:     120ms;
  --hx-motion-duration-moderate: 160ms;
  --hx-motion-duration-slow:     200ms;
  --hx-motion-ease-standard: cubic-bezier(0.2, 0.0, 0.2, 1.0);
  --hx-motion-ease-enter:    cubic-bezier(0.0, 0.0, 0.2, 1.0);
  --hx-motion-ease-exit:     cubic-bezier(0.4, 0.0, 1.0, 1.0);
  --hx-motion-ease-linear:   linear;

  /* ---- Layout ---- */
  --hx-layout-titlebar-height:    40px;
  --hx-layout-activitybar-width:  48px;
  --hx-layout-sidebar-width:      280px;
  --hx-layout-tab-height:         36px;
  --hx-layout-statusbar-height:   28px;
}

/* Light theme overrides */
[data-theme="light"] {
  --hx-color-bg-base:          #F5F6F9;
  --hx-color-bg-sunken:        #ECEEF4;
  --hx-color-bg-surface:       #FFFFFF;
  --hx-color-bg-elevated:      #FFFFFF;
  --hx-color-bg-overlay:       rgba(18, 20, 26, 0.32);
  --hx-color-bg-hover:         #ECEEF4;
  --hx-color-bg-active:        #E2E6EE;
  --hx-color-bg-selected:      #E8F0FE;
  --hx-color-bg-selected-muted:#EEF1F6;

  --hx-color-text-primary:   #1A1D26;
  --hx-color-text-secondary: #5C657A;
  --hx-color-text-muted:     #6B758A;
  --hx-color-text-disabled:  #9AA3B2;
  --hx-color-text-inverse:   #FFFFFF;
  --hx-color-text-link:      #3D6FD6;

  --hx-color-border-subtle: #D7DBE5;
  --hx-color-border-strong: #B8C0D0;
  --hx-color-border-focus:  #5C8AE6;

  --hx-color-accent-primary:       #4D7FE0;
  --hx-color-accent-primary-hover: #3D6FD6;
  --hx-color-accent-primary-active:#2F5FC4;
  --hx-color-accent-subtle:        #E8F0FE;

  --hx-color-status-success:        #3F9E5F;
  --hx-color-status-warning:        #B87A1E;
  --hx-color-status-danger:         #D9546C;
  --hx-color-status-info:           #2B8FB8;
  --hx-color-status-success-subtle: #EAF7EE;
  --hx-color-status-warning-subtle: #FBF3E3;
  --hx-color-status-danger-subtle:  #FDEBEC;
  --hx-color-status-info-subtle:    #E8F6FB;

  --hx-color-editor-bg:              #FFFFFF;
  --hx-color-editor-gutter-bg:       #F7F8FA;
  --hx-color-editor-line-number:     #9AA3B2;
  --hx-color-editor-line-number-active:#5C657A;
  --hx-color-editor-line-highlight:  #F2F4F8;
  --hx-color-editor-selection:       #D6E4FB;
  --hx-color-editor-caret:           #3D6FD6;
  --hx-color-editor-bracket-match:   #D7DBE5;

  --hx-color-scrollbar-thumb:       rgba(92, 101, 122, 0.28);
  --hx-color-scrollbar-thumb-hover: rgba(92, 101, 122, 0.45);
  --hx-color-scrollbar-track:       transparent;

  --hx-shadow-sm:      0 1px 2px rgba(18, 20, 26, 0.06), 0 1px 3px rgba(18, 20, 26, 0.04);
  --hx-shadow-md:      0 4px 12px rgba(18, 20, 26, 0.10), 0 1px 2px rgba(18, 20, 26, 0.06);
  --hx-shadow-lg:      0 12px 32px rgba(18, 20, 26, 0.14), 0 2px 6px rgba(18, 20, 26, 0.08);
  --hx-shadow-overlay: 0 24px 48px rgba(18, 20, 26, 0.18);
}

/* Reduced motion */
@media (prefers-reduced-motion: reduce) {
  :root {
    --hx-motion-duration-fast:     0ms;
    --hx-motion-duration-base:     0ms;
    --hx-motion-duration-moderate: 0ms;
    --hx-motion-duration-slow:     0ms;
  }
}
`

---

## 8. ?????????? ?? ?????????? (?? ?????)

- **Token delivery:** Export these tokens as a platform-agnostic source (JSON/TOML) and generate Rust constants + CSS variables from it. The CSS block above is the reference shape.
- **Theming API:** A theme should be a map of semantic tokens; components never reference core palette values directly.
- **Contrast checks:** Validate all text/background pairs during theme authoring (WCAG AA minimum for UI text). Pay special attention to muted text and accent-on-dark.
- **Density:** Default is compact (28px rows). Consider a comfortable density (32px rows) as a user setting; spacing tokens stay the same, only component height/padding tokens change.
- **Icon font vs SVG:** Prefer SVG icons (inline or sprite) for crisp multi-size rendering and easy color inheritance.

---

*???? ???????? ? ????? ??????-????. ????????? ??? ?????? ? ??????????? ??????????? ? accessibility-????????.*
