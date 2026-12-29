# `blood-bridge` + `blood-bindgen` Standalone Extraction Readiness Checklist

This document records the exact boundary, verification gates, and mechanical steps to extract `blood-bridge` and `blood-bindgen` from `Porabuild/PoraUI` into a standalone open-source repository (e.g., `Porabuild/blood-bridge`) so any Blood application or UI library can drive Blood native, Rune, and GPUI from a single Blood source of truth.

## 1. Firewall-Clean Module Boundary (5 Generic Directories)

Every file inside the five directories below is strictly Pora.UI-free, verified automatically on every PR by `scripts/check_bridge_firewall.py`:

| Directory | Artifact | Language / Runtime | External Dependencies |
| --- | --- | --- | --- |
| `bindings/blood/packages/bridge/` | `blood.bridge` | Blood `0.0.25` | `std`, `ui`, `ui.web`, `ui.engine`, `ui.app` |
| `tools/blood-bindgen/` | `blood-bindgen` CLI | Python 3.11+ | **Zero** (stdlib only) |
| `crates/blood-bridge/` | `blood-bridge` crate | Rust 2024 (`1.101`) | **Zero** (raw `LoadLibraryW` / `dlopen`) |
| `crates/blood-bridge-rune/` | `blood-bridge-rune` crate | Rust 2024 (`1.101`) | `blood-bridge`, `rune` |
| `crates/blood-bridge-gpui/` | `blood-bridge-gpui` crate | Rust 2024 (`1.101`) | `blood-bridge`, `gpui = "=0.3.0"`, `image`, `smallvec`, `web-time` |

## 2. Stable C-ABI & Wire Contracts

- **C-ABI (`BRIDGE_ABI_VERSION = 1`, `--rt-prefix blood_bridge`):** 20 versioned `blood_bridge_*` C exports covering lifecycle (`abi_version`, `create`, `destroy`, `configure`, `resize`), input & IME (`step`, `edit`, `set_preedit`, `clear_preedit`), clipboard (`set_clipboard`, `take_clipboard`), binary RPC (`dispatch_rpc`), POD frame planes (`read_quads`, `read_tris`, `read_strokes`, `read_clips`, `read_runs`, `read_text`, `read_names`, `read_a11y`, `read_slots`), semantic events (`drain_events`), and Tier 1 GPU pixels (`copy_pixels`).
- **48-word `BridgeHeader`:** Carries primitive counts, `Wakeup` flags & deadline (`Idle` / `At(deadline_ns)` / `Now`), `CursorKind`, focus & IME cursor rect, intrinsic base-layer `(content_w, content_h)`, and monotonic `frame_seq` / `pixel_seq`.
- **Binary Widget-Tree Envelope (`BWT1`, `OP_COMMIT_TREE = 0x4257_0001`):** Little-endian length-prefixed arena with `TREE_FLAG_FORCE_PROPS`, built-in containers (`KIND_STACK`, `KIND_ROW`, `KIND_NATIVE_SLOT`, `KIND_SCROLL`), and schema-generated widget payloads (`tools/blood-bindgen`).
- **Generated `pub mod facade`:** Automatically re-exports every schema widget under its canonical component name (`ButtonBuilder as Button`) with compile-time collision checking.

## 3. Readiness Gates (All Verified Green)

- [x] Zero `poraui` references inside all 5 generic directories (`python scripts/check_bridge_firewall.py`).
- [x] Zero Blood compiler lint findings across `packages/bridge` (`blood --json lint packages/bridge`).
- [x] Zero external runtime deps in `crates/blood-bridge` and `tools/blood-bindgen`.
- [x] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` clean on `blood-bridge`, `blood-bridge-rune`, and `blood-bridge-gpui`.
- [x] `blood-bindgen` unit tests + 250-tree randomized binary fuzz & byte-truncation suite + live `blood --json map` `--check` drift enforcement passing.
- [x] Mode A (whole Blood module + fast native backend + `NativeSlot`) proven live in Blood native, Rune, and GPUI (`poraui.studio_demo`).
- [x] Mode B (82/82 Pora.UI components) proven live in Blood native, Rune, and GPUI (`poraui.bridge`) with anchored overlay portals, intrinsic sizing, and dual-tier rendering.
- [x] Full interaction matrix verified: pointer, keyboard/Tab/Enter, scroll wheel, modal blocking + Escape, IME preedit + commit, clipboard paste/copy, OS cursor sync, resize, `NativeSlot` clip rects, and `Wakeup::Idle` (0% idle CPU).

## 4. Exact Extraction Steps (When Approved)

1. Create `Porabuild/blood-bridge` repository with Apache-2.0 license.
2. Export the 5 directories preserving commit history:
   ```sh
   git filter-repo \
     --path bindings/blood/packages/bridge \
     --path tools/blood-bindgen \
     --path crates/blood-bridge \
     --path crates/blood-bridge-rune \
     --path crates/blood-bridge-gpui \
     --path-rename bindings/blood/packages/bridge/:blood/bridge/
   ```
3. Add a top-level Cargo workspace (`crates/blood-bridge`, `crates/blood-bridge-rune`, `crates/blood-bridge-gpui`), a standalone Blood `workspace.blood` for `blood/bridge`, and a minimal counter/filter example module.
4. Publish `blood-bridge`, `blood-bridge-rune`, and `blood-bridge-gpui` (or reference via git tag `v0.1.0`), then switch `Porabuild/PoraUI` from local `path = "../../crates/blood-bridge*"` to the tagged `Porabuild/blood-bridge` dependency.
