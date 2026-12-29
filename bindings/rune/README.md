# Pora.UI for Rune (`poraui-rune`)

Thin Rust binding for [Rune](https://github.com/anomalyco/rune) backed by Pora.UI's single canonical Blood component library (`bindings/blood/packages/components`) via [`Porabuild/blood-bridge`](https://github.com/Porabuild/blood-bridge) (`v0.1.2`).

The single interactive showcase gallery and component documentation live in Blood (`bindings/blood/gallery` and [porabuild.com/poraui](https://porabuild.com/poraui)). `poraui-rune` exposes all **82/82 catalog components** (plus `Text`, `Heading`, `Code`) and whole-module embedding without duplicating component rendering or state logic in Rust.

## Installation (`v0.3.0`)

Add the unified release tag to `Cargo.toml` (Rune itself is consumed from Git, so `poraui-rune` ships via Git tag):

```toml
[dependencies]
poraui-rune = { git = "https://github.com/Porabuild/PoraUI.git", tag = "v0.3.0" }
```

### Prebuilt Mode B runtime (no Blood compiler required)

Download the SHA-256-verified `poraui_bridge` cdylib matching `v0.3.0` into your version-pinned local cache (`%LOCALAPPDATA%\poraui\v0.3.0`, `~/Library/Caches/poraui/v0.3.0`, or `~/.cache/poraui/v0.3.0`):

```sh
python3 scripts/fetch_runtime.py --version 0.3.0
```

`PoraSurface::open_default(...)` searches `PORAUI_BRIDGE_LIB`, `BLOOD_BRIDGE_PORAUI_LIB`, `<exe_dir>`, and the version-pinned cache, then verifies the `OP_PROTOCOL_INFO` schema and version handshake.

For pure-Rust design tokens/core without any cdylib:

```toml
poraui-rune = { git = "https://github.com/Porabuild/PoraUI.git", tag = "v0.3.0", default-features = false, features = ["theme"] }
```

## Two Execution Modes

### Mode B — Individual Pora.UI Components (82/82 Catalog Widgets)

Compose individual Blood-driven Pora.UI widgets using generated Rust builders (`Button`, `Select`, `Switch`, `BarChart`, `Calendar`, `Modal`, `Table`, `ColorPicker`, ...) with window-root `OverlayTarget` portal escape and base-layer intrinsic measurement:

```sh
cargo run --example mode_b_widgets
```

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

## Dual-Tier Rendering & HostVTable

- **Tier 1 (`RenderTier::GpuPixels`)**: Offscreen Blood native GPU pixel buffer piped into Rune's O(1) `El::pixels(&rune::Pixels)` with anchored `El::portal` overlay escape.
- **Tier 2 (`RenderTier::VectorPod`)**: Flat POD vector display list (`Quad`, `Tri`, `Stroke`, `TextRun`, `ClipRect`, `A11yNode`, `NativeSlot`) painted directly into `rune::El`.
- **Full `HostVTable`**: Push-based `Wakeup` (`Idle` = 0% idle CPU, `At(deadline_ns)`, `Now`), OS cursor sync, IME preedit/commit, clipboard read/write, and `A11yNode` sync.

## Verification

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features -- --test-threads=1
cargo test --doc --all-features
cargo doc --no-deps --all-features
cargo check --target wasm32-unknown-unknown --lib
```
