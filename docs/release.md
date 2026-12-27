For Blood 0.0.23. This release includes 74 typed components, 245 Lucide icons, four standalone examples, 192 gallery scenes (384 native renders) and a zero-import WebAssembly build.

Version 0.1.3 brings complete HeroUI 3.2.9 parity and production-grade visual, input, contrast and WebAssembly hardening:

- Adds five new controls: `ToggleButtonGroup`, `DisclosureGroup`, `SwitchGroup`, `EmptyState`, and `CalendarYearPicker` (plus `calendar_with_year_picker` and `range_calendar_with_year_picker`), along with `input_otp_grouped` (`000 - 000` default for 6 digits) and `disabled` states on `progress_bar`, `meter`, and `progress_circle`.
- Adds zero-allocation clockwise vector icon rotation (`hero.paint_icon_rotated`, `hero.hero_icon_rotated`), working around Blood 0.0.23's unimplemented `ui.Style { rotation }`, so expanded accordion/disclosure chevrons animate and point upward (`-180°`).
- Hardens color, border, radius and control rendering: single-pass opaque `ColorArea` plane (zero bottom-corner AA bleed), 12 overlapping HSB bands and concentric `thumb_r = 10.0` travel on `ColorSlider`, alpha-0 RGB inheritance for `ScrollShadow` gradients on Canvas 2D, clickable `ComboBox` chevron button, non-overlapping `SearchField` clear `×` row, softer dark hairlines (`overlay_hairline` `0.10`, `surface_ring` `0.07`), WCAG AA `>= 4.5:1` dark `soft_foreground` binary search across all 7 presets × vibrant modes, dynamic `Alert` `radius: Option<f32> = .None`, `Card` `clip: bool = false`, `accordion_with_focus`, uniform vertical `ButtonGroup` widths with single outer outline border, continuous `RangeCalendar` outside-month bands with zero-alloc hover preview, and `Base radius` propagation across the Theme Studio preview and gallery chrome.
- Aligns standalone `disclosure` with HeroUI 3.2.9's capsule pill trigger (`plain: true` opts out), `alert`, `chip`, `togglebutton`, `toolbar`, `taggroup`, `colorswatch`, `colorswatchpicker` (7×1), `radiogroup`, `checkboxgroup`, `typography`, `kbd`, `separator`, `disclosuregroup` and `link` gallery examples, anchors `popover`/`hovercard`/`tooltip` overlays to their real triggers, adds Backdrop framing on open pickers, full 13-row `CommandPalette`, `Modal` field label, and `Toast` clearance in `726×420`.
- Hardens browser/Wasm delivery: `font-display: block` + `document.fonts.load` + `TextLayout.invalidate()` on `loadingdone`, native CSS pixel sizing without compositor `transform: scale`, `devicePixelRatio` listener, DPR-scaled frosted blur, RTL `dir` sync, pointer `:focus-visible` suppression, and modal `Tab` trap / `Escape`-from-body handling.
- Documents six proved upstream Blood 0.0.23 engine limits (`U1–U6`, including `ui.kit.switch` rendering a dark thumb on crimson in light mode) in [docs/agents/components.md](agents/components.md#upstream-blood-0023-engine-limits-u1u6).
- Updates `scripts/coverage.py`, `docs/evidence/visual-parity.json`, and `docs/parity.md` with a truthful `364 + 20` split (all 364 RuneHeroUI-paired rows preserved verbatim plus 20 genuine BloodHeroUI-only renders for the five new HeroUI 3.2.9 controls).

- [Documentation and live gallery](https://porabuild.com/bloodheroui)
- [Setup and runtime dependencies](https://github.com/Porabuild/BloodHeroUI/blob/v0.1.3/docs/platforms.md)
- [Performance and frame timing methodology](https://github.com/Porabuild/BloodHeroUI/blob/v0.1.3/docs/performance.md)
- [Agent reference](https://porabuild.com/bloodheroui/llms.txt)

Verify downloaded assets against `SHA256SUMS.txt`. The binaries are unsigned developer tools. Linux requires wgpu-native 29 and a Vulkan ICD. On macOS and Linux, make the verified file executable before launching it. Run the gallery with `--list-scenes` for the full registry or `--scene focused:button --theme dark --snap button.png` for a headless capture.

The website and browser gallery open in Blood Red. Desktop apps retain the HeroUI blue by default. Launch with `--accent blood-red` or choose `hero.theme.Theme.skin(.Light, .BloodRed)` to match the website.

The Windows release supports editing through UI Automation. Linux includes an AT-SPI bridge for desktop sessions, Wayland text-input bindings and handling for X11 windows destroyed during resize. Use the release builder in the platform guide to reproduce these host features.

The published timing study uses offscreen replays on the named devices. The primary Windows results now come from a Ryzen 7 9800X3D and GeForce RTX 5080. The Windows VM results remain archived. The Linux guest uses software Vulkan. Replay timings measure frame budget headroom, not display refresh.
