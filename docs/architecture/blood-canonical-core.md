# Blood-Canonical Architecture (`blood-bridge` + `blood-bindgen`)

## Single Source of Truth

**Blood** (`bindings/blood/packages/components` — 82/82 components and the single live gallery) is the sole implementation of Pora.UI's component layout, rendering, keyboard/pointer interaction, focus/overlay stacking, calendars, color pickers, charts, and tables.

**Rune** (`bindings/rune`) and **GPUI** (`bindings/gpui`) are thin generated facades powered by the extract-ready, zero-PoraUI-dependency **`blood-bridge`** + **`blood-bindgen`** stack:

| Directory | Purpose | Extraction Firewall |
| --- | --- | --- |
| `bindings/blood/packages/bridge/` | Generic Blood C-ABI host (`blood.bridge`, 20 `blood_bridge_*` exports), `HostVTable`, dual-tier GPU/POD projection, `BWT1` binary codec | Zero `poraui` refs |
| `tools/blood-bindgen/` | Zero-dep Python generator reading `blood --json map --sig --docs` + schema manifest -> matched Blood decoders & Rust builders + `pub mod facade` | Zero `poraui` refs |
| `crates/blood-bridge/` | Zero-dep Rust FFI dynamic loader, `BridgeSession`, `BinReader`/`BinWriter`, `WidgetTree` (`BWT1`), `HostVTable` | Zero `poraui` refs |
| `crates/blood-bridge-rune/` | Generic Rune adapter (Tier 1 O(1) `El::pixels` + Tier 2 POD vector painter, anchored `El::portal`, `WakeKey`) | Zero `poraui` refs |
| `crates/blood-bridge-gpui/` | Generic GPUI `0.3.0` adapter (Tier 1 `RenderImage` + Tier 2 POD vector painter, `gpui::deferred`, `EntityInputHandler` UTF-16 IME, `request_keyed_measured_layout`) | Zero `poraui` refs |

Enforced in CI on every PR by `scripts/check_bridge_firewall.py`.

## Two First-Class Execution Modes

1. **Mode A — Whole-Module Embed (`bindings/blood/packages/studio_demo` -> `poraui_studio_demo`):**
   - Host mounts any Blood `ui.App<Msg>` cdylib directly over typed binary RPCs (`core/poraui-protocol/src/studio_demo.rs`), semantic events, and named `NativeSlot` portals with zero per-frame widget marshalling.
2. **Mode B — Schema-Generated Binary Widget Protocol (`bindings/blood/packages/poraui_bridge` -> `poraui_bridge`):**
   - `tools/blood-bindgen` generates matched Blood decoders (`bindings/blood/packages/poraui_bridge/protocol_gen.blood`) and typed Rust builders + `pub mod facade` (`core/poraui-protocol/src/widgets.rs`) for all **82/82** catalog components (plus `Text`, `Heading`, `Code`).
   - Both `poraui-rune` (`PoraSurface` + `poraui_rune::*`) and `poraui-gpui` (`PoraGpuiView` + `poraui_gpui::*`) re-export `poraui_protocol::widgets::facade::*`, using window-root overlay portals (`rune::OverlayTarget` / `gpui::deferred`) and intrinsic base-layer measurement (`measure()`) so embedded widgets never clip dropdowns, popovers, or modals.

## Dual-Tier Rendering & `HostVTable`

- **Tier 1 (`RenderTier::GpuPixels`):** Blood offscreen native GPU pixel buffer (`SurfaceMode.Headless` BGRA8) piped into Rune `El::pixels` and GPUI `Window::paint_image` + `Window::drop_image` (with overlay escape via anchored `El::portal` / `gpui::deferred`).
- **Tier 2 (`RenderTier::VectorPod`):** Flat POD display-list planes (`Quad`, `Tri`, `Stroke`, `TextRun` with `RUN_CLIP_INDEX`, `ClipRect`, `A11yNode`, `NativeSlot`) painted directly in native Rune/GPUI scenes.
- **`HostVTable` parity:** Push-based `Wakeup` (`Idle` = 0% idle CPU, `At(deadline_ns)`, `Now`), OS cursor sync, UTF-16-safe OS IME preedit/commit, bidirectional clipboard, intrinsic measurement, and `A11yNode` sync.

## Pure-Core Token Parity (`core/poraui-blood-compat`)

`core/poraui-blood-compat` verifies `poraui-rune` and `poraui-gpui-theme` default OKLCH/sRGB theme tokens and civil-date/navigation invariants against golden vectors exported from `bindings/blood/packages/core_ffi`.
