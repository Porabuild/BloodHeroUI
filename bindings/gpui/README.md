# Pora.UI for GPUI (`poraui-gpui`)

Thin Rust binding for [GPUI](https://gpui.rs) (`gpui = "=0.3.0"`) backed by Pora.UI's single canonical Blood component library (`bindings/blood/packages/components`) via `blood-bridge`, `blood-bridge-gpui`, and `tools/blood-bindgen`.

The single interactive showcase gallery and full component docs live in Blood (`bindings/blood/gallery` and [porabuild.com/poraui](https://porabuild.com/poraui)). `poraui-gpui` exposes all **82/82 catalog components** (plus `Text`, `Heading`, `Code`) and whole-module embedding without duplicating component rendering or state logic in Rust.

## Two Execution Modes

### Mode A — Whole-Module Embed (Blood as Fast Backend + UI Driver)

Mount any Blood `ui.App<Msg>` cdylib inside GPUI using `PoraGpuiView` / `BloodBridgeView`, typed binary RPCs, semantic events, and native GPUI `NativeSlot` portals:

```sh
# 1. Build the Blood studio module cdylib
cd bindings/blood
blood build poraui.studio_demo --emit cdylib --release --rt-prefix blood_bridge -o poraui_studio_demo.dll

# 2. Launch the GPUI Mode A example
cd ../gpui
BLOOD_BRIDGE_STUDIO_LIB=../blood/poraui_studio_demo.dll cargo run -p example-mode-a-studio
```

### Mode B — Individual Pora.UI Components (82/82 Catalog Widgets)

Compose individual Blood-driven Pora.UI widgets (`Button`, `Select`, `Switch`, `BarChart`, `Calendar`, `Modal`, `Table`, `ColorPicker`, ...) with `Window::request_keyed_measured_layout` intrinsic sizing and window-root `gpui::deferred` overlay portals:

```sh
# 1. Build the 82/82 Blood bridge cdylib
cd bindings/blood
blood build poraui.bridge --emit cdylib --release --rt-prefix blood_bridge -o poraui_bridge.dll

# 2. Launch the GPUI Mode B example
cd ../gpui
BLOOD_BRIDGE_PORAUI_LIB=../blood/poraui_bridge.dll cargo run -p example-mode-b-widgets
```

## Dual-Tier Rendering & HostVTable

- **Tier 1 (`RenderTier::GpuPixels`)**: Offscreen Blood native GPU pixel buffer piped into cross-platform `BGRA8` `gpui::RenderImage` via `window.paint_image` + explicit `window.drop_image` / `cx.on_release` cleanup and `gpui::deferred` overlay sub-rect painting.
- **Tier 2 (`RenderTier::VectorPod`)**: Flat POD vector display list (`Quad`, `Tri`, `Stroke`, `TextRun`, `ClipRect`, `A11yNode`, `NativeSlot`) painted directly into GPUI's scene with `gpui::deferred` overlay portals.
- **Full `HostVTable`**: Push-based `Wakeup` (`Idle` = 0% idle CPU, `At(deadline_ns)`, `Now`), OS `CursorStyle`, UTF-16-safe `EntityInputHandler` OS IME, clipboard sync, and `NativeSlot` portals.

## Verification

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace -- --test-threads=1
cargo doc --workspace --no-deps
```
