# Pora.UI

[Website & docs](https://porabuild.com/poraui) · [Blood showcase](https://porabuild.com/poraui/blood) · [Rune API](https://porabuild.com/poraui/rune) · [GPUI API](https://porabuild.com/poraui/gpui)

**Pora.UI** is an independent, open-source native UI component system built by Porabuild. Its **single canonical source of truth** lives in **Blood** (`bindings/blood/packages/components` — 82/82 components and the single live gallery), while **Rune** (`bindings/rune`) and **GPUI** (`bindings/gpui`) ship thin generated facades backed by Blood through the extract-ready `blood-bridge` + `blood-bindgen` runtime:

| Layer / Binding | Path | Role / Runtime | Packages / Crates |
| --- | --- | --- | --- |
| **Blood (Canonical Core)** | [`bindings/blood`](bindings/blood) | Single 82/82 component source & canonical gallery · Blood 0.0.25 (`ui`, `ui.app`, `ui.web`) | `poraui.core`, `poraui.theme`, `poraui`, `poraui.bridge`, `poraui.studio_demo`, `poraui.scene`, `poraui.capture`, `poraui.terminal` |
| **`blood-bridge` + `blood-bindgen`** | [`crates/blood-bridge`](crates/blood-bridge), [`tools/blood-bindgen`](tools/blood-bindgen) | Extract-ready generic Blood-to-native FFI runtime, `HostVTable`, dual-tier GPU/POD renderer & schema codegen (zero Pora.UI references) | `blood.bridge`, `blood-bridge`, `blood-bridge-rune`, `blood-bridge-gpui`, `blood-bindgen` |
| **Rune** | [`bindings/rune`](bindings/rune) | Thin generated 82/82 Blood-backed facade · Rust 1.101 (`anomalyco/rune`) | `poraui-rune` |
| **GPUI** | [`bindings/gpui`](bindings/gpui) | Thin generated 82/82 Blood-backed facade · Rust 1.101 (`gpui = "=0.3.0"`) | `poraui-gpui-core`, `poraui-gpui-theme`, `poraui-gpui-components`, `poraui-gpui` |

## Two Execution Modes (Mode A + Mode B)

- **Mode A (Whole-Module Embed)**: Mount any Blood `ui.App<Msg>` cdylib inside Rune or GPUI as a fast compiled backend + canonical UI driver over typed binary RPCs, semantic events, and native `NativeSlot` portals (`bindings/blood/packages/studio_demo`).
- **Mode B (Individual 82/82 Pora.UI Widgets)**: Compose any of Pora.UI's 82 catalog components (plus `Text`, `Heading`, `Code`) via typed `blood-bindgen` builders over the `BWT1` binary widget-tree protocol (`bindings/blood/packages/poraui_bridge` + `core/poraui-protocol`), with window-root overlay portals (`rune::OverlayTarget` / `gpui::deferred`) and intrinsic base-layer layout measurement.

## Default theme

Pora.UI defaults to **Gallery White with Pora Crimson** (matching the 8-pointed red star-flower brand), with a matching dark obsidian mode and **Poracode** indigo built in as a first-class preset:

- **Light (default):** `#f7f6f5` canvas, `#ffffff` surface, `#18181b` foreground, `#be1835` Pora Crimson accent (`#ffffff` on-accent).
- **Dark:** obsidian canvas & surface, `#fafafa` foreground, `#d91e3e` Pora Crimson accent (`#ffffff` on-accent).
- **Poracode preset:** `#5f6cd9` (light) / `#8892ef` (dark).

## Quick checks

For first-time Blood host prerequisites (Xcode Command Line Tools on macOS, Visual Studio Build Tools + LLVM on Windows, or distro packages + `wgpu-native 29.0.1.1` via `python3 bindings/blood/scripts/linux/setup.py` on Linux), see [`bindings/blood/docs/platforms.md`](bindings/blood/docs/platforms.md).

```sh
# Reference, extraction firewall, baseline, and bindgen drift guards
python3 scripts/check_brand_guard.py
python3 scripts/check_bridge_firewall.py
python3 scripts/check_baselines.py
python3 -m unittest discover -s tools/blood-bindgen/tests -v

# Blood canonical core & gallery (Blood 0.0.25)
(cd bindings/blood && blood pkg fetch && blood load . && blood check && blood lint && blood test --guard)

# Rune binding (Rust 1.101)
(cd bindings/rune && cargo fmt --all -- --check && cargo clippy --all-targets --all-features -- -D warnings && cargo test --all-targets --all-features -- --test-threads=1)

# GPUI binding (Rust 1.101)
(cd bindings/gpui && cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace -- --test-threads=1)
```

## Screenshot baselines

Approved Pora.UI visual baselines live under [`baselines/`](baselines) and are verified by `scripts/check_baselines.py`.

## License

[Apache-2.0](LICENSE). See [NOTICE](NOTICE) for full third-party attribution and license notices.
