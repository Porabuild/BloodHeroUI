# Pora.UI for Rune (`poraui-rune`)

Thin Rust binding for [Rune](https://github.com/anomalyco/rune) backed by Pora.UI's single canonical Blood component library (`bindings/blood/packages/components`) via `blood-bridge`, `blood-bridge-rune`, and `blood-bindgen`.

The single interactive showcase gallery and component documentation live in Blood (`bindings/blood/gallery` and [porabuild.com/poraui](https://porabuild.com/poraui)). `poraui-rune` exposes all **82/82 catalog components** (plus `Text`, `Heading`, `Code`) and whole-module embedding without duplicating component rendering or state logic in Rust.

## Two Execution Modes

### Mode A — Whole-Module Embed (Blood as Fast Backend + UI Driver)

Mount any Blood `ui.App<Msg>` cdylib directly inside Rune over typed binary RPCs, semantic events, and native Rune `NativeSlot` portals — with zero per-frame widget marshalling:

```sh
# 1. Build the Blood studio module cdylib
cd bindings/blood
blood build poraui.studio_demo --emit cdylib --release --rt-prefix blood_bridge -o poraui_studio_demo.dll

# 2. Run the Rune Mode A example
cd ../rune
BLOOD_BRIDGE_STUDIO_LIB=../blood/poraui_studio_demo.dll cargo run --example mode_a_studio
```

### Mode B — Individual Pora.UI Components (82/82 Catalog Widgets)

Compose individual Blood-driven Pora.UI widgets using generated Rust builders (`Button`, `Select`, `Switch`, `BarChart`, `Calendar`, `Modal`, `Table`, `ColorPicker`, ...) with window-root `OverlayTarget` portal escape and base-layer intrinsic measurement:

```sh
# 1. Build the 82/82 Blood bridge cdylib
cd bindings/blood
blood build poraui.bridge --emit cdylib --release --rt-prefix blood_bridge -o poraui_bridge.dll

# 2. Run the Rune Mode B example
cd ../rune
BLOOD_BRIDGE_PORAUI_LIB=../blood/poraui_bridge.dll cargo run --example mode_b_widgets
```

## Dual-Tier Rendering & HostVTable

- **Tier 1 (`RenderTier::GpuPixels`)**: Offscreen Blood native GPU pixel buffer piped into Rune's O(1) `El::pixels(&rune::Pixels)` with anchored `El::portal` overlay escape.
- **Tier 2 (`RenderTier::VectorPod`)**: Flat POD vector display list (`Quad`, `Tri`, `Stroke`, `TextRun`, `ClipRect`, `A11yNode`, `NativeSlot`) painted directly into `rune::El`.
- **Full `HostVTable`**: Push-based `Wakeup` (`Idle` = 0% idle CPU, `At(deadline_ns)`, `Now`), OS cursor sync, IME preedit/commit, clipboard read/write, and `A11yNode` sync.

## Verification

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
cargo test --doc --all-features
cargo doc --no-deps --all-features
cargo check --target wasm32-unknown-unknown --lib
```
