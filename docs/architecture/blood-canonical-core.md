# Blood-Canonical Core Architecture (Wave 2 Prototype)

## Goal

Keep **Blood** (`bindings/blood/packages/core` and `bindings/blood/packages/theme`) as the single canonical implementation of Pora.UI's tokens, component geometry, keyboard navigation, and date/selection logic, while **Rune** (`bindings/rune`) and **GPUI** (`bindings/gpui`) stay thin Rust compatibility layers that produce identical pixels and behavior.

## Empirical Toolchain Findings (Blood 0.0.25)

Tested directly on Windows (`x86_64-pc-windows-msvc`) using `bindings/blood/packages/core_ffi`:

| Artifact / Target | Command | Result | Measured Size / Performance |
| --- | --- | --- | --- |
| Guarded Blood tests | `blood test 'poraui.core_ffi.' --guard` | PASS (0 lint findings) | 1/1 guarded test passed |
| Windows native C-ABI DLL + import lib + C header | `blood build poraui.core_ffi --emit cdylib --release --emit-header` | **PASS** | `poraui_core_ffi.dll` = **99,328 bytes**; `.lib` = **5,096 bytes**; `.h` = **2,476 bytes** |
| Windows native staticlib | `blood build poraui.core_ffi --emit staticlib` | Not supported on MSVC in 0.0.25 | Compiler reports: `arm64 Apple and Linux ELF targets only` |
| Live Rust -> Blood FFI execution (`--features blood-ffi`) | `cargo test --features blood-ffi` | **PASS** | `blood_last_trap_code() == 0`; 100% agreement across Theme, Button, Select, DatePicker |
| Live Python `ctypes` -> Blood DLL call latency | 10,000 calls to `poraui_core_select_step` | **PASS** | `0.488 µs/call` (including ctypes marshaling) |

## Two-Mode Compatibility Bridge (`core/poraui-blood-compat`)

1. **Live Blood C-ABI mode (`--features blood-ffi`):**
   - Links directly against Blood's compiled `poraui_core_ffi` (`cdylib` on Windows, `staticlib` on macOS/Linux) using Blood's auto-generated C header (`include/poraui_core_ffi.h`) and a re-entrant, thread-affine (`!Send + !Sync`) `BloodThreadGuard` (`blood_thread_enter()` / `blood_thread_leave()` + per-call `blood_last_trap_code()` assertion).
2. **Zero-toolchain Rust compatibility mode (default):**
   - Works out-of-the-box for any Rust consumer (`cargo test` without requiring the Blood compiler installed), verified bit-for-bit against canonical golden vectors (`vectors/blood_core_vectors.json`) exported directly by executing Blood's `poraui_core_ffi`.

## Prototype Coverage (Theme + Button + Select + DatePicker)

- **Theme:** Light (Gallery White `#f7f6f5` / `#ffffff` + Pora Crimson `#be1835`), Dark (Obsidian + `#d91e3e`), and Poracode Indigo (`#5f6cd9` / `#8892ef`).
- **Button:** Canonical height (`32 / 36 / 40 px`), horizontal padding (`12 / 16 / 20 px`), and fill/foreground tokens across all 7 variants (matching `bindings/blood/packages/components/paint.blood` and `buttons/button.blood`).
- **Select:** Keyboard navigation (`Next`, `Prev`, `Home`, `End`, disabled-item skipping, wrapping).
- **DatePicker:** Checked civil date arithmetic (`add_days`, `add_months` with end-of-month clamping, leap years, and epoch ordinals).

## Phase 1: Single Blood Source of Truth Rendering Across All 3 Engines (`poraui.surface_ffi` + `core/poraui-surface-rs`)

Beyond scalar token/logic exports (`poraui.core_ffi`), Blood's headless `ui.web.Surface` already projects **all 82 components** into flat POD display-list planes (`Quad`, `Tri`, `Stroke`, `ClipRect`, `TextRun`, `A11yNode`, UTF-8 text & names). Phase 1 exposes this projection over a scalar C-ABI (`bindings/blood/packages/surface_ffi/surface.blood`) and paints Blood-computed frames directly on both Rust GPU engines:

| Artifact / Engine Check | Result | Measured Output / Latency |
| --- | --- | --- |
| `blood build poraui.surface_ffi --emit cdylib --release --emit-header` | **PASS** | `poraui_surface_ffi.dll` = **1.83 MB**, `.lib` = **6.1 KB**, `.h` = **3.0 KB** |
| Live Blood `BarChart` frame step (200 frames via `ctypes`) | **PASS** | **`2.25 µs/frame`** (17 quads, 15 shaped text runs, 3 a11y nodes) |
| Live Blood interactive click (`EV_MOVE`/`EV_DOWN`/`EV_UP` -> `Model.on`) | **PASS** | Primary button label updates `"Save changes"` -> `"Saved (1)"` in Blood UTF-8 runs |
| Rune native painter (`bindings/rune/src/blood_surface.rs`) | **PASS** | Paints Blood `Button`, `Select`, `BarChart`, `Composite` into `rune::El` & `rune::Runtime` (default + `--features blood-surface-ffi`) |
| GPUI native painter (`bindings/gpui/crates/poraui-gpui-components/src/blood_surface.rs`) | **PASS** | Paints Blood `Quad`, `Tri`, `Stroke`, `TextRun` via `paint_quad`, `paint_path`, `shape_line`, `with_content_mask` in `gpui::TestAppContext` (default + `--features blood-surface-ffi`) |

## Phase 2: Retained Widget-Tree Builder ABI, Interactive Event Forwarding, Action Draining & `NativeSlot` (`ABI_VERSION = 2`)

Phase 2 replaces static scene IDs with a retained dynamic widget-tree protocol so Rune and GPUI apps compose arbitrary Blood Pora.UI trees (`Col`, `Row`, `Stack`, `Button`, `Select`, `BarChart`, `Switch`, `Text`, and `NativeSlot`), forward real host pointer/wheel/keyboard input into Blood, drain typed semantic `ActionEvent`s, and mount native host child views into Blood-computed `NativeSlot` clip rects (`ui.View.surface` -> `ui.web.SurfaceWire`):

- **Retained tree C-ABI (`bindings/blood/packages/surface_ffi/{package.blood,tree.blood,surface.blood}`):**
  - `poraui_tree_begin(handle)` / `poraui_tree_push_node(handle, kind, parent_id, flags, aux_a, aux_b, f0..f3, text)` / `poraui_tree_commit(handle)` with persistent per-`action_id` `PickerState`, `ChartState`, and `Switch` reconciliation across re-commits.
  - `poraui_surface_drain_actions(handle, out_u32, out_payload)` draining `ButtonPress`, `SelectChange`, `ChartInspect`, `ChartToggle`, and `SwitchToggle`.
  - `poraui_surface_read_slots(handle, out_f32, out_u32)` exporting Blood's native `SurfaceWire` bounds, corner radii, visibility flags, and ancestor clip rectangles.
- **Safe Rust bridge (`core/poraui-surface-rs/src/{tree.rs,lib.rs}`):**
  - Typed `WidgetTree` builder, shared `keys::KEY_*` / `MOD_*` wire constants, `NativeSlotRect`, `ActionEvent`, and `BloodSurface::{commit_tree, pointer_move/down/up, scroll, key_down, drain_actions}`.
- **Interactive Rune & GPUI hosts (`bindings/rune/src/blood_surface.rs`, `bindings/gpui/crates/poraui-gpui-components/src/blood_surface.rs`):**
  - Rune `render_interactive_frame` + `LiveBloodSurface` forwards `on_pointer_move_local`, `on_drag` (`Down`/`Move`/`Up` + focus), and `on_key` (`rune_key_to_blood`), and mounts native `rune::El` children at Blood's `NativeSlotRect` bounds.
  - GPUI `BloodSurfaceView` (`.focus_handle`, `.on_input`, `.slot`) + `LiveBloodSurface` forwards `on_mouse_move`, `on_mouse_down`, `on_mouse_up`, `on_scroll`, and `on_key_down` (`gpui_key_to_blood`), and mounts native GPUI children at Blood's `NativeSlotRect` bounds.
  - End-to-end live DLL tests in both Rune `Runtime` and GPUI `VisualTestContext` prove dynamic `Button` click + keyboard `Enter`, `Switch` toggle, `BarChart` legend toggle, `Select` pointer+keyboard selection, tree re-commit state persistence, and native child clicks inside `NativeSlot 77`.

## Phases 3 & 4: Full Blood Map Codegen, All 7 Component Families + Table (`ABI_VERSION = 4`), and Live CI FFI

Phases 3 and 4 eliminate hand-written Rust prop-builder drift by extracting Blood's entire public component catalog directly from `blood --json map --sig --docs` (`packages/components/*`), expanding `bindings/blood/packages/surface_ffi/tree.blood` across all 7 component families plus `Table`, and linking live Blood FFI tests in CI:

- **Code generator (`scripts/gen_surface_builders.py`):**
  - Reads `blood --json map --sig --docs` (and persists the filtered manifest at `core/poraui-surface-rs/schema/blood_components_map.json` for zero-Blood-SDK CI `--check` verification).
  - Generates `core/poraui-surface-rs/src/generated.rs` containing `BLOOD_COMPONENTS` (all 106 public Blood `ui.View` entry points with source path, doc string, and Blood signature) and **43 typed fluent Rust builders** covering **44 lowered Blood components** (`TextBuilder` covers both `poraui.text` and `poraui.heading`) targeting `WidgetTree`.
- **7-family + Table Blood lowering (`bindings/blood/packages/surface_ffi/tree.blood`, 51 node kinds, 14 action kinds):**
  - **Buttons:** `Button`, `Chip`, `Kbd`, `Link`, `ToggleButton`, `Tabs` (`ActionKind::TabChange`), `Disclosure` (`ActionKind::DisclosureToggle`).
  - **Forms:** `Switch`, `Checkbox`, `Input` (`ActionKind::TextChange`), `Slider` (`ActionKind::SliderChange`), `ProgressBar`, `Meter`.
  - **Display & Table:** `Text`/`Heading`, `Card`, `Alert` (`ActionKind::OverlayDismiss`), `Avatar`, `Separator`, `Spinner`, `Skeleton`, `Code`, `Table` (`SelectChange` + `ActionKind::TableSort`).
  - **Overlays:** `Select`, `Dropdown`, `Modal` (`QUAD_OVERLAY` + `OverlayDismiss`), `Toast` (`OverlayDismiss`).
  - **Charts:** `BarChart`, `LineChart`, `AreaChart`, `DonutChart`, `Sparkline`.
  - **Colors:** `ColorSwatch`, `ColorSwatchPicker`, `ColorArea`, `ColorSlider`, `ColorField`, `ColorPicker` (`ActionKind::ColorChange`).
  - **Dates:** `Calendar`, `RangeCalendar`, `DateField`, `DatePicker`, `DateRangePicker` (`ActionKind::DateChange`), `TimeField` (`ActionKind::TimeChange`).
- **CI drift & live FFI guards (`.github/workflows/ci.yml`):**
  - `guard` runs `python scripts/gen_surface_builders.py --check`.
  - `blood` runs `python ../../scripts/gen_surface_builders.py --blood blood --check` and `blood test --guard` (including Phase 1–4 `poraui.surface_ffi` tests).
  - `surface-live-ffi` compiles `poraui.surface_ffi` (`--emit cdylib --release`) and runs live `--features blood-ffi` / `--features blood-surface-ffi` end-to-end suites for `poraui-surface-rs`, Rune, and GPUI on every PR.

## Next Migration Steps

1. Retire duplicated Rust component implementations in `bindings/rune` and `bindings/gpui` family by family onto the generated `poraui_surface_rs::generated::*Builder` APIs, guarded by `baselines/` pixel parity.
2. Add remaining specialized convenience wrappers (`Accordion`, `AlertDialog`, `ComboBox`, `CommandPalette`, `Drawer`, `Popover`, `Tooltip`, `Pagination`, `RadioGroup`, `CheckboxGroup`, `NumberField`, `TextArea`) on demand via the same `gen_surface_builders.py` pipeline.
