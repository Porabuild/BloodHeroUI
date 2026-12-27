# BloodHeroUI v0.1.6

Global cursor and smooth-scroll policies, multi-canvas shared WebGPU Wasm host with empty-space move fast path, HeroUI v3 concentric radii, flush accordion dividers, 4-side color borders, smooth Toast FLIP motion, and an exhaustive 74-component hover/press/60-FPS audit.

## Upgrade Summary

- **Version:** `v0.1.5` → `v0.1.6` ([compare](https://github.com/Porabuild/BloodHeroUI/compare/v0.1.5...v0.1.6))
- **Blood toolchain:** `0.0.23` (unchanged)
- **Package manifests (`package.blood`):** Update `tag: "v0.1.5"` → `tag: "v0.1.6"` for all `hero*` Git dependencies. Package capabilities, FFI flags, and grants are unchanged.
- **Public API delta:** `2` breaking, `7` added, `4` non-breaking changes.

## Breaking Changes

- **`hero.theme.Theme`:** `hero.theme.Theme`: added required field `cursor_policy: CursorPolicy` (no default). **Migration:** Callers using `Theme.skin(...)`, `Theme.dark()`, `Theme.light()`, or `ThemeDocument.resolve()` require no changes. Struct literals constructing `hero.theme.Theme` directly must add `cursor_policy: .Auto` (or spread `..Theme.skin(...)`).
- **`hero.theme.Theme`:** `hero.theme.Theme`: added required field `scroll_behavior: ScrollBehavior` (no default). **Migration:** Callers using `Theme.skin(...)`, `Theme.dark()`, `Theme.light()`, or `ThemeDocument.resolve()` require no changes. Struct literals constructing `hero.theme.Theme` directly must add `scroll_behavior: .Smooth` (or spread `..Theme.skin(...)`).

## New

- **`hero.theme.CursorPolicy`:** Added global `CursorPolicy` (`.Auto`, `.Default`, `.Pointer`) on `Theme` / `ThemeDocument` / `ThemeBuilder` and zero-allocation `hero.resolve_cursor` for native hosts, defaulting to native arrow on desktop and pointer hand on interactive web controls.
- **`hero.theme.ScrollBehavior`:** Added global `ScrollBehavior` (`.Smooth`, `.Instant`) on `Theme` / `ThemeDocument` / `ThemeBuilder` driving smooth discrete-wheel scrolling across virtualized lists, menus, tables, and the Wasm host while preserving 1:1 trackpad scrolling.
- **`scripts/build_wasm.py`:** Added direct in-DOM multi-canvas mounting (`opts.container`), shared `WebAssembly.Module` compilation (`compileSurfaceModule`), shared `GPUDevice` with lazy overlay swapchains, `paintTile` direct canvas rendering, `setPaused`/`visibilitychange` `rAF` suspension, and `bloodhero_interaction` export.
- **`scripts/audit_states_motion.mjs`:** Added an exhaustive 74-component × dark/light + opened child-item (menus, pickers, dialogs, drawers) hover, pressed, disabled, mouse focus-ring, and 60 FPS animation duration/frame audit integrated into `scripts/audit_parity.py --wasm`.

## Changed

- **`hero.ColorArea`:** Added optional `radius: Option<f32> = .None` to `hero.ColorArea`, inset clipped color planes by `0.5pt` under a top opaque sRGB `1pt` rim border across `color_area`, `color_slider` (with RTL mirroring), and semi-transparent `color_swatch` to eliminate edge/corner leaks and seams, and added hover/press opacity feedback on `color_swatch_picker`.
- **`hero.ListEvent`:** Added optional `smooth: bool = false` to `ListEvent.Scroll`, aligned HeroUI v3 concentric container/item radii (`24pt`/`8pt`/`16pt` overlay menus and command palette, `20pt`/`6pt`/`14pt` list boxes, `16pt`/`4pt`/`12pt` tables, `24pt`/`12pt`/`12pt` color picker), and improved `list_box` danger label contrast.
- **`hero.theme.ThemeDocument`:** Added optional sparse JSON fields `cursor_policy: CursorPolicy = .Auto` and `scroll_behavior: ScrollBehavior = .Smooth` on `ThemeDocument`.
- **`hero.accordion`:** Aligned dividers flush (`sep_pad = 0.0`) with edge-to-edge hover fills and removed expansion trigger height/padding jumps in `disclosure_group`.
- **`hero.toast_region`:** Kept `toast_region` permanently mounted at full height with `animate: true` on each toast so surviving toasts FLIP-glide smoothly on push and dismiss without list jumps.
- **`gallery/web.blood`:** Short-circuited `FrameKind.Idle` steps via a monotonic frame sequence in `bloodhero_interaction` so empty-space pointer moves skip Wasm projections, JS plane pulls, `TextDecoder`, WebGPU repaints, and DOM sync (`~0.008 ms/ev`), paired with leading/rAF `pointermove` coalescing and cached `DOMRect`.

## Fixed

- **`gallery/web.blood`:** Preserved `pointer_focus` across programmatic `cmds.focus` on mouse-opened and mouse-closed overlays (and pointer-picked menu items in `PickerState.apply`), eliminating keyboard focus-ring leaks and restoring hover styling on focused dialog close/cancel buttons.
- **`hero.calendar_with_year_picker`:** Kept arrow-key focus inside `body/days` and hid `<`/`>` header chevrons cleanly when the year grid is open.
- **`hero.input_group`:** Fixed interior hover fills on `input_group` and clearable `search_field`, disabled hover silence on `color_picker`, closed `hover_card_controlled` overlay unmounting, light-mode outline `button_group` collapse with disabled buttons, `number_field` double-dimming and `caret_ink`, `card` `bordered: true` on all surfaces, `avatar` photo ring overlay, `drawer` bottom grabber padding, `slider` min focus ring, and RTL form/display alignment.

## Public API Diff (`v0.1.5` → `v0.1.6`)

### Breaking (2)

- `hero.theme.Theme`: added required field `cursor_policy: CursorPolicy` (no default)
- `hero.theme.Theme`: added required field `scroll_behavior: ScrollBehavior` (no default)

### Added (7)

- `hero.resolve_cursor` — `pub fn resolve_cursor<Msg>(scene: ui.Scene<Msg>, t: hero.theme.Theme) -> ui.PointerCursor`
- `hero.theme.CursorPolicy` — `pub enum CursorPolicy`
- `hero.theme.CursorPolicy.parse` — `pub fn CursorPolicy.parse(value: str) -> Option<CursorPolicy>`
- `hero.theme.ScrollBehavior` — `pub enum ScrollBehavior`
- `hero.theme.ScrollBehavior.parse` — `pub fn ScrollBehavior.parse(value: str) -> Option<ScrollBehavior>`
- `hero.theme.ThemeBuilder.cursor_policy` — `pub fn ThemeBuilder.cursor_policy(mut b: ThemeBuilder, policy: CursorPolicy)`
- `hero.theme.ThemeBuilder.scroll_behavior` — `pub fn ThemeBuilder.scroll_behavior(mut b: ThemeBuilder, behavior: ScrollBehavior)`

### Changed (Non-Breaking) (4)

- `hero.ColorArea`: added optional field `radius: Option<f32> = .None`
- `hero.ListEvent`: variant `Scroll` added optional field `smooth: bool = false`
- `hero.theme.ThemeDocument`: added optional field `cursor_policy: CursorPolicy = .Auto`
- `hero.theme.ThemeDocument`: added optional field `scroll_behavior: ScrollBehavior = .Smooth`
