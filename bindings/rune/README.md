# PoraUI for Rune (`poraui-rune`)

Thin Rust binding for [Rune](https://github.com/anomalyco/rune) backed by PoraUI's single canonical Blood component library (`bindings/blood/packages/components`) via `blood-bridge`, `blood-bridge-rune`, and `blood-bindgen`.

The single interactive showcase gallery and component documentation live in Blood (`bindings/blood/gallery` and [porabuild.com/poraui](https://porabuild.com/poraui)). `poraui-rune` exposes all **82/82 catalog components** (plus `Text`, `Heading`, `Code`) and whole-module embedding without duplicating component rendering or state logic in Rust.

## Install

Use Rust 1.101. The crate re-exports the matching `rune` version, so you do not add Rune separately.

```toml
[dependencies]
poraui-rune = { git = "https://github.com/Porabuild/PoraUI", rev = "58240250062f8a5f31ebe5f288370c58e74ce4f4" }
```

Save this as `src/main.rs`:

```rust
use poraui_rune::{
    Button, ButtonVariant, ContainerProps, NodeId, PoraSurface, RenderTier, Switch, WidgetTree,
};

fn main() {
    let mut tree = WidgetTree::new();
    let root = tree.stack(NodeId::ROOT, ContainerProps::default());
    let _ = Switch::new(1, "Notifications").checked(true).push(&mut tree, root);
    let _ = Button::new(2, "Save changes")
        .variant(ButtonVariant::Primary)
        .push(&mut tree, root);

    let library = std::env::var("BLOOD_BRIDGE_PORAUI_LIB").expect("path to poraui_bridge");
    let mut surface = PoraSurface::open(&library, 480.0, 320.0, 1.0, RenderTier::VectorPod, 2)
        .expect("load poraui_bridge")
        .with_intrinsic_measure(true);
    surface.commit(&tree).expect("send the widget tree");

    // Place this element anywhere in your Rune view.
    let _element = surface.view("settings", |_| None);
}
```

Build the [bridge library](../../README.md#bridge-library-for-rune-and-gpui) once, then start the app with its path:

```sh
# macOS and Linux
BLOOD_BRIDGE_PORAUI_LIB=/path/to/poraui_bridge cargo run
```

```powershell
# Windows PowerShell
$env:BLOOD_BRIDGE_PORAUI_LIB = "C:\path\to\poraui_bridge.dll"; cargo run
```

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

### Mode B — Individual PoraUI Components (82/82 Catalog Widgets)

Compose individual Blood-driven PoraUI widgets using generated Rust builders (`Button`, `Select`, `Switch`, `BarChart`, `Calendar`, `Modal`, `Table`, `ColorPicker`, ...) with window-root `OverlayTarget` portal escape and base-layer intrinsic measurement:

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
