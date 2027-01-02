# PoraUI v0.5.0

Upgrades PoraUI to Blood 0.0.30 and Porabuild/blood-bridge v0.3.0, exposes the dual-thumb Range Slider through the Rune/GPUI bridge protocol, and wires Theme CursorPolicy into Blood's declarative View.cursor and Scene.cursor so native, Rune, and GPUI hosts receive the theme's pointing hand.

## Upgrade Summary

- **Version:** `v0.4.0` → `v0.5.0` ([compare](https://github.com/Porabuild/PoraUI/compare/v0.4.0...v0.5.0))
- **Blood toolchain:** `0.0.28` → `0.0.30` (update `workspace.blood` toolchain)
- **Package manifests (`package.blood`):** Update `tag: "v0.4.0"` → `tag: "v0.5.0"` for all `poraui*` Git dependencies. Manifest changes: `poraui.bridge` (added deps: `Dep { name: "blood_bridge", source: .Git { url: "https://github.com/Porabuild/blood-bridge.git", tag: "v0.3.0", path: "blood/bridge" }, allow_ffi: true }`, `Dep { name: "poraui", allow_ffi: true }`, `Dep { name: "poraui.scene", allow_ffi: true }`, `Dep { name: "ui.web", source: .Blood, allow_ffi: true }`; removed deps: `Dep { name: "blood_bridge", source: .Git { url: "https://github.com/Porabuild/blood-bridge.git", tag: "v0.2.1", path: "blood/bridge" }, allow_ffi: true }`, `Dep { name: "poraui" }`, `Dep { name: "poraui.scene" }`, `Dep { name: "ui.web", source: .Blood }`); `poraui.capture` (added deps: `Dep { name: "poraui.scene", allow_ffi: true }`; removed deps: `Dep { name: "poraui.scene" }`); `poraui.studio_demo` (added deps: `Dep { name: "blood_bridge", source: .Git { url: "https://github.com/Porabuild/blood-bridge.git", tag: "v0.3.0", path: "blood/bridge" }, allow_ffi: true }`, `Dep { name: "poraui", allow_ffi: true }`, `Dep { name: "poraui.scene", allow_ffi: true }`, `Dep { name: "ui.web", source: .Blood, allow_ffi: true }`; removed deps: `Dep { name: "blood_bridge", source: .Git { url: "https://github.com/Porabuild/blood-bridge.git", tag: "v0.2.1", path: "blood/bridge" }, allow_ffi: true }`, `Dep { name: "poraui" }`, `Dep { name: "poraui.scene" }`, `Dep { name: "ui.web", source: .Blood }`).
- **Public API delta:** `0` breaking, `0` added, `0` non-breaking changes.

## Breaking Changes

- **Blood 0.0.30 toolchain & allow_ffi:** Upgraded the pinned Blood toolchain from `0.0.28` to `0.0.30` (via `0.0.29`), which requires `allow_ffi: true` on every dependency that reaches `ui` or `ui.web`, including `poraui`, `poraui.scene`, `poraui.capture`, and `poraui.terminal` in an application's own manifest, and no longer auto-dispatches toolchain pins below `0.0.30` without `BLOOD_TOOLCHAIN=local`. Updated `workspace.blood`, `bindings/blood/workspace.blood`, `package.lock`, the verified CI setup digests, and the installation, platform, architecture, contributor, and skill documentation to Blood `0.0.30`. **Migration:** Install Blood `0.0.30`, update `workspace.blood` to `toolchain: "0.0.30"`, add `allow_ffi: true` to your `poraui`, `poraui.scene`, `poraui.capture`, `poraui.terminal`, and direct `ui.web` dependencies (an install without it fails at `blood pkg lock` with `FfiEscalation`), and run `blood pkg update`, `blood load .`, `blood check`, and `blood lint`. Blood 0.0.29/0.0.30 also require Clang 18+ (Apple Clang 17+) on non-Windows AArch64 and reject rebinding a lent local while an inline slot borrow is live.
- **poraui.bridge / poraui.studio_demo / Porabuild/blood-bridge v0.3.0:** Upgraded `poraui.bridge` and `poraui.studio_demo` from `Porabuild/blood-bridge` `v0.2.1` to `v0.3.0` and added `allow_ffi: true` to their `ui.web`, `poraui`, and `poraui.scene` dependencies. `blood-bridge` v0.3.0 targets Blood `0.0.30`, forwards `ui.View.cursor` through `BridgeHeader::cursor_kind` (including during pointer capture), and fixes Tier 1 GPU frames above 3.2x scale; the C-ABI remains version 2. **Migration:** Pin `Porabuild/blood-bridge` at `tag: "v0.3.0"` in Blood manifests and Cargo manifests, add `allow_ffi: true` to direct `ui.web` deps, refresh Cargo lockfiles, and fetch the matching `poraui_bridge` cdylib with `python3 scripts/fetch_runtime.py --version 0.5.0`.

## New

- **Range Slider bridge widget:** Added the `poraui.range_slider` widget (tag `113`) and `RangeChange` event (`RangeChangeEvent { start, end }`) to the Mode B widget protocol, with `poraui.bridge` lowering (`RangeValue`, `RangeSlot`, `sync_range`, `find_range`), generated `RangeSliderBuilder` and `RangeSlider` facade bindings in `poraui-protocol`, and catalog specimens and QA pages covering 86 widgets.
- **Declarative cursor forwarding:** Wired `Theme.cursor_policy` into Blood's declarative `ui.View.cursor` across buttons, choices, sliders, range sliders, list and table rows, pickers, calendars, links, tags, pagination, toasts, chart legends, and chart plots, so `ui.Scene.cursor` and `BridgeHeader::cursor_kind` show the pointing hand for `CursorPolicy.Pointer` (including while dragging outside the control) while editable fields keep Blood's automatic `.Text`. `poraui.resolve_cursor` now consults `ui.Scene.cursor` before its theme-policy fallback.

## Changed

- **Bridge protocol & widget catalog:** Regenerated `core/poraui-protocol/schema/poraui_widgets_map.json`, `core/poraui-protocol/src/widgets.rs`, `protocol_gen.blood`, and `exports_gen.blood` with `blood-bindgen` v0.3.0 for 86 widgets and 16 events; updated Rune and GPUI facade documentation, catalog comments, and E2E coverage.
- **Linux & Windows release adapters:** Repinned the Linux release accelerator hashes (`shell_linux.c`, `shell_linux.h`, `x11_linux.c`, `wgpu_linux.c`, `shaders.wgsl.inc`, `protocols_linux.c`) and the Windows `shell_win.c` automation digest for Blood `0.0.30` (fractional-scale/viewporter, color-glyph atlas, 62 host exports, and `psos[6]`), after verifying every PoraUI release patch applies cleanly to the new sources.

## Fixed

- **Git installs on Blood 0.0.30:** Declared `allow_ffi: true` on the `poraui` and `poraui.scene` edges inside `poraui.capture`, `poraui.bridge`, and `poraui.studio_demo`, and in every documented install manifest, so Git installs resolve on Blood `0.0.30`. CI now installs the packages from Git on every pull request.
- **Merged range slider bridge exposure:** Fixed the merged v0.4.0 protocol so the dual-thumb range slider added alongside the Poracode patches is exposed through `poraui.bridge` (widget tag `113`, `RangeChange` event) instead of being omitted from the generated map, Rust facade, and Rune/GPUI E2E coverage.
- **Docs & engine limits:** Updated contributor guides, skill, and API documentation for Blood `0.0.30` and `blood-bridge` `v0.3.0`, and recorded that upstream U6 (`ui.kit.switch` light-mode thumb) is fixed while U1–U5, U7, and U8 still apply.

## Public API Diff (`v0.4.0` → `v0.5.0`)

No public API signature, struct, enum, or constant changes.
