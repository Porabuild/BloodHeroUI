# PoraUI for GPUI (`poraui-gpui`)

Thin Rust binding for [GPUI](https://gpui.rs) (`gpui = "=0.3.0"`) backed by PoraUI's single canonical Blood component library (`bindings/blood/packages/components`) via `blood-bridge`, `blood-bridge-gpui`, and `tools/blood-bindgen`.

The single interactive showcase gallery and full component docs live in Blood (`bindings/blood/gallery` and [porabuild.com/poraui](https://porabuild.com/poraui)). `poraui-gpui` exposes all **82/82 catalog components** (plus `Text`, `Heading`, `Code`) and whole-module embedding without duplicating component rendering or state logic in Rust.

## Install

Use Rust 1.101. The crate re-exports `gpui` 0.3 and opens the platform window for you.

```toml
[dependencies]
poraui-gpui = { git = "https://github.com/Porabuild/PoraUI", rev = "58240250062f8a5f31ebe5f288370c58e74ce4f4" }
```

Save this as `src/main.rs`:

```rust
use poraui_gpui::{
    App, Button, ButtonVariant, ContainerProps, Context, Entity, IntoElement, NodeId,
    PoraGpuiView, PoraUiGpuiAssets, Render, RenderTier, Switch, WidgetTree, Window,
    WindowOptions, app_focus_root, application, prelude::*,
};

struct Settings {
    widgets: Entity<PoraGpuiView>,
}

impl Settings {
    fn new(library: String, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        let mut tree = WidgetTree::new();
        let root = tree.stack(NodeId::ROOT, ContainerProps::default());
        let _ = Switch::new(1, "Notifications").checked(true).push(&mut tree, root);
        let _ = Button::new(2, "Save changes")
            .variant(ButtonVariant::Primary)
            .push(&mut tree, root);

        let widgets = cx.new(|cx| {
            let mut view =
                PoraGpuiView::open(&library, 480.0, 320.0, 1.0, RenderTier::VectorPod, cx)
                    .expect("load poraui_bridge");
            view.set_intrinsic_measure(true, cx);
            let _ = view.commit(&tree, window, cx).expect("send the widget tree");
            view
        });
        Self { widgets }
    }
}

impl Render for Settings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        app_focus_root(self.widgets.clone(), window, cx)
    }
}

fn main() {
    let library = std::env::var("BLOOD_BRIDGE_PORAUI_LIB").expect("path to poraui_bridge");
    application().with_assets(PoraUiGpuiAssets).run(move |cx: &mut App| {
        poraui_gpui::init(cx);
        cx.open_window(WindowOptions::default(), |window, cx| {
            cx.new(|cx| Settings::new(library, window, cx))
        })
        .detach_and_log_err(cx);
    });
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

Mount any Blood `ui.App<Msg>` cdylib inside GPUI using `PoraGpuiView` / `BloodBridgeView`, typed binary RPCs, semantic events, and native GPUI `NativeSlot` portals:

```sh
# 1. Build the Blood studio module cdylib
cd bindings/blood
blood build poraui.studio_demo --emit cdylib --release --rt-prefix blood_bridge -o poraui_studio_demo.dll

# 2. Launch the GPUI Mode A example
cd ../gpui
BLOOD_BRIDGE_STUDIO_LIB=../blood/poraui_studio_demo.dll cargo run -p example-mode-a-studio
```

### Mode B — Individual PoraUI Components (82/82 Catalog Widgets)

Compose individual Blood-driven PoraUI widgets (`Button`, `Select`, `Switch`, `BarChart`, `Calendar`, `Modal`, `Table`, `ColorPicker`, ...) with `Window::request_keyed_measured_layout` intrinsic sizing and window-root `gpui::deferred` overlay portals:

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
