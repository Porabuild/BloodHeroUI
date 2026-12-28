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

## Next Migration Steps

1. Expand `poraui.core_ffi` to cover ColorPicker HSV/OKLCH conversions, NumberField formatting, and Form validation rules.
2. Add a CI matrix job on macOS/Linux verifying `--emit staticlib` and on Windows verifying `--emit cdylib` + `cargo test --features blood-ffi`.
3. Gradually replace duplicated Rust core helpers in `bindings/rune` and `bindings/gpui` with `poraui-blood-compat` calls backed by Blood's canonical core.
