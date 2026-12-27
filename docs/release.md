# BloodHeroUI v0.1.5

Live Wasm app examples, smooth hover and layout geometry across calendars, lists, tabs, accordions, and toolbars, rounded CommandPalette search chrome, centered multiline Wasm text wrapping, and resize-safe browser embeds.

## Upgrade Summary

- **Version:** `v0.1.4` → `v0.1.5` ([compare](https://github.com/Porabuild/BloodHeroUI/compare/v0.1.4...v0.1.5))
- **Blood toolchain:** `0.0.23` (unchanged)
- **Package manifests (`package.blood`):** Update `tag: "v0.1.4"` → `tag: "v0.1.5"` for all `hero*` Git dependencies. Package capabilities, FFI flags, and grants are unchanged.
- **Public API delta:** `0` breaking, `0` added, `0` non-breaking changes.

## Breaking Changes

None.

## New

- **`gallery/examples/apps.blood`:** Embedded the four standalone applications (`app:hello`, `app:form`, `app:theme-switch`, `app:workspace`) directly into the gallery WebAssembly bundle.
- **`gallery/browser/bridge.js`:** Added `bloodheroui:resize` viewport synchronization and an optional `scale` (`1..2`) parameter to `bloodheroui:capture-batch`.

## Changed

- **`hero.list_box`:** Added a `4pt` vertical gap (`2pt` top + `2pt` bottom) between adjacent non-table rows while preserving constant-height virtualization, zero-allocation redraws, and `0pt` `hero.table` alignment.
- **`hero.tabs`:** Matched outer height across horizontal pill and underline tab strips (`36pt` `Sm`, `40pt` `Md`, `44pt` `Lg`) so switching variants does not shift surrounding layout.
- **`hero.command_palette`:** Styled the `"search"` row as a concentric rounded input bar (`t.capped(t.radius * 2.0)` inside the `t.capped(t.radius * 3.0)` panel) with surface fill, hairline border, and concentric `Esc` keycap while keeping `hero.command_query_id` unchanged.
- **`hero.accordion`:** Removed outer container padding and the dark outer hairline border on surface cards, enabled `clip_children: true` for edge-to-edge corner hover fills, and aligned muted leading icons and `12pt` inset separators across `hero.accordion` and `hero.disclosure_group`.
- **`hero.progress_circle`:** Kept centered percentage text steady while the progress arc springs instead of bouncing vertically.
- **`hero.toast`:** Switched notification entry to `fade_enter` / `SWIFT.enter` and dropped exit ghosts so stacked dismissals do not overlap text or leave hollow iconless slots.
- **Gallery toolbar demos:** Switched attached pill groups in `focused:toolbar`, `example:toolbar:basic`, and `example:toolbar:disabled` from `.Ghost` to `.Tertiary` so group edges stay visually consistent from rest to hover.

## Fixed

- **`hero.range_calendar`:** Moved `2pt` top and bottom week-row padding inside each day cell hit target, eliminating the dead hover gap and range preview flicker between week rows.
- **`hero.pagination`:** Removed layout-sliding `transition` on dynamically keyed page buttons and reserved a dedicated `24pt` slot for `"…"` so page numbers never overlap during page changes.
- **`hero.color_area`:** Stopped the bright horizontal saturation layer above the bottom rounded corners (`y_split`) and rendered the bottom strip with pre-darkened vertical gradients to pure black, eliminating dual-pass SDF corner rim bleed.
- **`gallery/layers.blood`:** Removed the unintended modal blur scrim and misaligned `tray/frame` rectangle behind `Dropdown`, `Select`, `ComboBox`, and `Autocomplete` in the gallery `Overlays` view.
- **`gallery/browser/bridge.js`:** Ordered viewport `size()` before `host.configure()` so persistent browser embeds keep their full viewport size without shrinking on navigation.
- **`gallery/browser/atlas.js`:** Wrapped centered and RTL multiline text runs in `paintLines` instead of squishing them onto one line, while keeping `trimCap` single-line button labels on a single line.

## Public API Diff (`v0.1.4` → `v0.1.5`)

No public API signature, struct, enum, or constant changes.
