# Platform setup

Use the [Blood 0.0.23 release](https://github.com/anomalyco/blood/releases/tag/v0.0.23) for the host. Keep the executable, `std-store` and `share` directories together. The workspace pins the compiler and `package.lock` pins the package graph. Later toolchains require a compatibility run, especially for the native compilation adapters and the browser ABI.

## Shared steps

Use a regular checkout without symlinks. Set `BLOOD_DB` to a persistent directory outside the checkout for the shell session. Limit compilation to available memory. For a POSIX shell, one example is

```sh
export BLOOD_DB="$(mktemp -d)/store"
export BLOOD_JOBS=3 BLOOD_THREADS=3
blood --version
blood pkg fetch
blood load .
blood check
blood lint
blood test --guard
```

The stock command is `blood build gallery.main -o gallery-app`. Use an `.exe` suffix on Windows. The same binary opens a window without output flags and captures a native GPU surface when given `--snap`.

The Python verification tools use Python 3.13 and the versions in [requirements.txt](../scripts/ci/requirements.txt). Install those dependencies in a virtual environment outside the checkout. FFmpeg and ffprobe are needed for MP4s. The web build uses `wasm-ld` and Node.js 26.

## macOS on Apple Silicon

Use a recent Xcode Command Line Tools installation with Apple Clang and the macOS SDK. The native application uses AppKit, Metal and CoreText. A functional Metal device is required for offscreen surfaces. The hostless unit tests use an outline measurer. For a downloaded CLI binary, check its SHA-256 against the release before making it executable. Release binaries are unsigned developer tools.

```sh
python3 scripts/build_release.py gallery.main -o gallery-app
./gallery-app --scene overview --theme dark --snap overview.png
./gallery-app --scene focused:button --theme light --scale 2 --snap button.png
```

## Windows x86-64

Use a Visual Studio x64 Native Tools prompt with MSVC, a Windows SDK, Clang 16 or newer and lld-link. The optimized release additionally uses the SDK’s `dxc.exe` to compile shader model 6 programs offline. The SDK and compilers are build dependencies. Rendering uses D3D12 and DirectWrite. Blood falls back to WARP when no hardware adapter is available.

```powershell
$env:BLOOD_DB = Join-Path $env:TEMP "blood-heroui-store"
$env:BLOOD_JOBS = "3"
$env:BLOOD_THREADS = "3"
$env:PYTHONUTF8 = "1"
$env:BLOOD_CC = (Get-Command clang.exe).Source
blood pkg fetch
blood load .
blood check
blood lint
blood test --guard
python scripts/build_release.py gallery.main -o ..\gallery-app.exe --stock ..\stock-gallery.exe
..\gallery-app.exe --scene overview --theme dark --snap ..\overview.png
python scripts/windows/window_smoke.py ..\gallery-app.exe ..\window-proof
```

Run the window smoke on an interactive desktop large enough for a 1200×800 client area plus window borders. It verifies the PID and foreground window, reads only the visible client rectangle and closes its own process. Test native refresh rates on a GPU-backed machine. For physical results, verify the DXGI adapter and its driver before capture. The trace must report `backend=d3d12` on every submission. The [archived Windows guest](evidence/windows-vm.json.gz) used x86-64 emulation on ARM64 and WARP.

`measure.py` records the processor, installed RAM, Windows build, GPU and driver in `measure/platform.json`. On a host with multiple controllers, match the replay process’s 3D engine LUID to the DXGI adapter and pass its exact `Win32_VideoController` name to `measure.py --windows-gpu`. This labels the capture without changing device selection. Ambiguous names fail before sampling. To update Windows alone, place the [performance captures](../.claude/skills/performance/SKILL.md) under `ROOT/windows/{measure,stock,motion}` and run

```powershell
python scripts/performance_report.py ROOT --complete --update-windows --site ../website
python scripts/verify_measurements.py --archive ROOT --update-windows
python scripts/verify_measurements.py
```

This retains the published Mac and Linux data and verifies all three hosts against the counters. The Windows VM report and its original counters are checked separately.

The Windows release builder adds a focused UI Automation `ValuePattern` edit path. Stock Blood 0.0.23 reports text fields as read-only to UI Automation. Use `scripts\windows\accessibility_smoke.ps1 -Binary ..\gallery-app.exe` in a Windows PowerShell desktop session that permits local scripts. The test queries only its own windows. It checks bounds, focus, checked and mixed state, disabled and pending actions, whole-field editing, overflow rejection, invalid state, modal isolation and retirement of stale providers.

## Linux x86-64 and ARM64

Use Ubuntu 24.04 or a compatible environment with Clang 19+, lld, XCB, xkbcommon, Wayland headers, FreeType, HarfBuzz, Fontconfig and a working Vulkan ICD. Install [wgpu-native 29.0.1.1](https://github.com/gfx-rs/wgpu-native/releases/tag/v29.0.1.1) for the target architecture. The build looks for `/usr/local/include/webgpu/webgpu.h`, `/usr/local/include/webgpu/wgpu.h` and `/usr/local/lib/libwgpu_native.so`. A downloaded Linux binary also needs the shared library, Vulkan, desktop and font runtime libraries. The [CI setup](../scripts/ci/setup.py) lists the exact archive hashes. Use `vulkaninfo --summary` to confirm which adapter is active.

The Blood 0.0.23 native package policy rejects GNU inline assembly in downloaded C headers. The [Clang wrapper](../scripts/linux/blood-cc) uses the [compatibility header](../scripts/linux/blood_ui_dependencies.h) to produce the same ELF dependent-library declarations with Clang pragmas. Blood still validates the locked external package and its library allowlist. On an isolated build host, install the header with the SDK before building.

Use the release builder for the Linux gallery. Install Cargo with Rust 1.89+, `libwayland-bin` for `wayland-scanner` and `wayland-protocols`. The builder generates text-input-v3 bindings and links the locked AccessKit adapter. It also handles X11 windows destroyed during resize. The stock `blood build` path remains useful for rendering comparisons. It lacks these host fixes and cannot expose the tree to AT-SPI in Blood 0.0.23. The Blood component packages have no Rust dependency. Downloaded release binaries need no Rust tools.

Set `BLOODHERO_ACCESSKIT_TARGET` outside the checkout to choose the Cargo build directory. It defaults to `$XDG_CACHE_HOME/bloodheroui/accesskit` or `~/.cache/bloodheroui/accesskit`. For a nonstandard protocol installation set `WAYLAND_PROTOCOLS_DIR` to its share directory.

```sh
sudo install -Dm644 scripts/linux/blood_ui_dependencies.h /usr/local/include/blood_ui_dependencies.h
export BLOOD_CC="$PWD/scripts/linux/blood-cc"
export PATH="/usr/lib/llvm-19/bin:$PATH"
blood pkg fetch
blood load .
python3 scripts/build_release.py gallery.main -o ../gallery-app --stock ../stock-gallery
../gallery-app --scene overview --theme light --snap ../overview.png
xvfb-run -a -s '-screen 0 1600x1000x24' python3 scripts/linux/window_smoke.py ../gallery-app ../window-proof
/usr/bin/python3 scripts/linux/accessibility_smoke.py ../gallery-app
python3 scripts/linux/notices.py --check
```

The X11 smoke uses `xdotool`, `xauth` and Xvfb. A desktop session can open the same application directly. On a headless host, Mesa’s lavapipe Vulkan ICD provides a software renderer. Its timings depend heavily on the available vCPUs and `LP_NUM_THREADS`.

The accessibility smoke runs in a private D-Bus session and Xvfb display. Install `dbus-x11`, `at-spi2-core`, `python3-dbus` and `gsettings-desktop-schemas` for this test. It checks accessibility activation, action delivery, disabled and mixed controls, focus, editable Unicode text, modal isolation and detachment. At runtime the bridge needs the user's desktop session bus. Headless captures and sessions with `NO_AT_BRIDGE=1` do not register an accessibility tree.

## WebAssembly

For a web application, keep the `hero` component code in Blood and supply rendering and HTML editing through the `ui.web` host. To serve the gallery, deploy the [complete 16-file bundle](../scripts/stage_site.py) together, including `atlas.js`, `frost.js`, `inter-latin.woff2` and `NOTICE.txt`. The [font check](../scripts/sync_inter.py) verifies the pinned Inter v21 Latin variable font (100–900) and license. Desktop applications use native font families.

```sh
python3 scripts/sync_inter.py
python3 scripts/build_wasm.py --out dist/wasm32-web
node scripts/check_wasm.mjs dist/wasm32-web
python3 -m http.server 8000 --bind 127.0.0.1 --directory dist/wasm32-web
```

Open the HTTP origin with `?component=button&embed=1&theme=dark` or `?category=forms`. The module has no imports. It starts with Blood Red. Select `?accent=default-blue` for the reference blue, or pass `--accent blood-red` when capturing the desktop gallery to match the site. The website also stages all native fallback PNGs alongside the gallery. The direct message bridge validates both parent identity and origin. The website isolates each embedded document in a script-only sandbox and binds a private message port to its exact source window, a per-mount fragment and the parent origin.

The [Node check](../scripts/check_wasm.mjs) exercises the shipped Wasm and JavaScript adapter. It checks atlas bounds, band order and reuse at 1×, 2× and 3× and tests which backdrops qualify for blur. Use WebKit to verify the displayed pixels.

### WebKit pixel check

On a Mac with WebGPU, run the browser verification against the unpacked release folder. Keep npm and its links in an external directory. The test starts its own loopback server and closes the browser and server on exit.

```sh
web="$(pwd)/dist/wasm32-web"
catalog="$(pwd)/docs/api.json"
test_dir="$(mktemp -d)"
cp -R scripts/browser "$test_dir/browser"
(
  cd "$test_dir/browser"
  export PLAYWRIGHT_BROWSERS_PATH="$test_dir/drivers"
  npm ci --ignore-scripts --no-audit
  ./node_modules/.bin/playwright install webkit
  node check_webgpu.mjs "$web" "$test_dir/frames" "$catalog"
)
```

The [WebKit check](../scripts/browser/check_webgpu.mjs) requires WebGPU and checks that Inter loaded. With the catalog argument above, it captures 728 frames (182 scenes × light and dark × 1× and 2×) and checks each for the expected dimensions and nonblank content. Separate pixel checks cover the overview, switching to Blue, resizing the color picker and the frosted dialog backdrop. CI runs it against the release archive.

## Release verification

The window smokes click a category, switch the running application to dark and back to light, and resize the client. Pass `--idle-seconds 20` to sample CPU for the settled process. `scripts/idle_sample.py PID OUT.json` also accepts a running Mac gallery process.

For cross-platform proofs, pass `--keep-stills` to `scripts/compare_replays.py`. It writes the actual release captures to `gallery` inside the output folder. Do this for both scales and compare matching sets. Missing images fail verification before any comparison starts.

```sh
python3 scripts/check_focus.py --bin ../gallery-app --out ../keyboard
python3 scripts/check_capture.py --bin ../gallery-app --video
python3 scripts/compare_platforms.py --scale 1 --macos ../mac-gallery --windows ../win-gallery --linux ../linux-gallery --out ../comparisons
python3 scripts/verify_measurements.py
```

Use `python3 scripts/verify_icons.py --bin PATH_TO_CHECKS --out artifacts/icons` after building `checks.main`. For optimized builds, pass `--stock PATH_TO_STOCK_CHECKS`. The [performance procedure](../.claude/skills/performance/SKILL.md) describes the paired release builds, frame scripts, native waits, profiles and pixel-equivalence checks.
