For Blood 0.0.23. This release includes 74 typed components, 245 Lucide icons, four standalone and Wasm-embedded app examples (`app:hello`, `app:form`, `app:theme-switch`, `app:workspace`), 192 core gallery scenes (384 native renders), 287 curated HeroUI-matched interactive example scenes (`example:<slug>:<id>`), and a zero-import WebAssembly build.

Version 0.1.5 delivers live Wasm app examples, smooth hover and layout geometry across calendars/lists/tabs/toolbars, rounded CommandPalette search chrome, crisp centered multiline Wasm text wrapping, and resize-safe persistent browser embeds:

- **Live Wasm app examples (`app:hello`, `app:form`, `app:theme-switch`, `app:workspace`) & resize-safe embeds:** Embeds all four standalone applications directly into the gallery Wasm bundle (`gallery/examples/apps.blood`), orders viewport `size()` before `host.configure()` in `gallery/browser/bridge.js`, adds `bloodheroui:resize` synchronization and optional `scale` (`1..2`) in `bloodheroui:capture-batch` so website pages render 100% live/Wasm views with zero PNG-to-Wasm swap and zero initial shrink on navigation.
- **Smooth hover, selection, and layout parity:**
  - `hero.range_calendar`: Moves vertical week-row padding (`2pt` top + `2pt` bottom) inside each day cell hit target so moving vertically between week rows has **0.0pt dead hover gap** (eliminating range preview flicker).
  - `hero.list_box`: Adds HeroUI's `4pt` vertical gap (`2pt` top + `2pt` bottom) between adjacent non-table list rows while preserving constant-height virtualization, zero-alloc redraws, and `0pt` `hero.table` alignment.
  - `hero.tabs`: Keeps horizontal pill and underline tab strips at the exact same outer height (`40pt` for `Md`, `36pt` for `Sm`, `44pt` for `Lg`) so switching variants never shifts surrounding layout.
  - `hero.progress_circle`: Keeps centered percentage readouts steady while the progress arc springs (removing vertical text slide bounce).
  - `hero.command_palette`: Styles the `"search"` row as a concentric rounded input bar (`t.capped(t.radius * 2.0)` inside the `t.capped(t.radius * 3.0)` panel) with surface fill, hairline border, and concentric `Esc` keycap while keeping `hero.command_query_id` unchanged.
  - `hero.accordion` & `hero.disclosure_group`: Removes outer container padding and enables `clip_children: true` on surface cards so row hover fills span edge-to-edge into the outer card corners (`tl/tr` on first, `bl/br` on collapsed last), matches HeroUI's muted leading icons and `12pt` inset separators, and drops the dark outer hairline border.
  - `hero.pagination`: Removes layout-sliding `transition` on dynamically keyed page buttons and gives the `"…"` ellipsis a dedicated `24pt` slot so page numbers never overlap or slide across `"…"` during page changes.
  - `hero.color_area`: Stops the bright horizontal saturation layer strictly above the bottom rounded corners (`y_split`) and renders the bottom strip with pre-darkened vertical gradients to pure black, eliminating dual-pass SDF corner white/hue rim bleed.
  - `hero.toast`: Enters cleanly with `fade_enter` / `SWIFT.enter` and drops `fade_exit` ghosts so stacked dismissals never overlap text or leave hollow iconless ghosts in vacated slots.
  - Gallery `Overlays` pickers (`gallery/layers.blood`): Removes the unintended modal blur scrim and misaligned `tray/frame` rectangle behind `Dropdown`/`Select`/`ComboBox`/`Autocomplete`.
  - Toolbar demos (`focused:toolbar`, `example:toolbar:basic`, `example:toolbar:disabled`): Use HeroUI 3.2.9's `.Tertiary` filled pill groups instead of transparent `.Ghost` so attached group edges stay visually consistent from rest to hover.
  - Wasm `paintLines` (`gallery/browser/atlas.js`): Wraps centered and RTL multiline text runs instead of horizontally squishing them onto a single line (fixing `EmptyState` descriptions).
- Known upstream Blood 0.0.23 engine limits (`U1–U6`) remain documented in [docs/agents/components.md](agents/components.md#upstream-blood-0023-engine-limits-u1u6).

- [Documentation and live gallery](https://porabuild.com/bloodheroui)
- [Setup and runtime dependencies](https://github.com/Porabuild/BloodHeroUI/blob/v0.1.5/docs/platforms.md)
- [Performance and frame timing methodology](https://github.com/Porabuild/BloodHeroUI/blob/v0.1.5/docs/performance.md)
- [Agent reference](https://porabuild.com/bloodheroui/llms.txt)

Verify downloaded assets against `SHA256SUMS.txt`. The binaries are unsigned developer tools. Linux requires wgpu-native 29 and a Vulkan ICD. On macOS and Linux, make the verified file executable before launching it. Run the gallery with `--list-scenes` for the full registry or `--scene focused:button --theme dark --snap button.png` for a headless capture.

The website and browser gallery open in Blood Red. Desktop apps retain the HeroUI blue by default. Launch with `--accent blood-red` or choose `hero.theme.Theme.skin(.Light, .BloodRed)` to match the website.

The Windows release supports editing through UI Automation. Linux includes an AT-SPI bridge for desktop sessions, Wayland text-input bindings and handling for X11 windows destroyed during resize. Use the release builder in the platform guide to reproduce these host features.

The published timing study uses offscreen replays on the named devices. The primary Windows results now come from a Ryzen 7 9800X3D and GeForce RTX 5080. The Windows VM results remain archived. The Linux guest uses software Vulkan. Replay timings measure frame budget headroom, not display refresh.
