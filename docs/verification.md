# Verification record for BloodHeroUI 0.1.0

[Gallery](https://porabuild.com/bloodheroui) · [Component matrix](parity.md) · [All measured distributions](performance.md) · [Builds](https://github.com/Porabuild/BloodHeroUI/actions/workflows/ci.yml) · [Release](https://github.com/Porabuild/BloodHeroUI/releases/tag/v0.1.0)

This report covers Blood 0.0.23, HeroUI 3.2.7 and the pinned dependency graph in [package.lock](../package.lock). The desktop study uses one physical Mac and two SwiftVM guests. Both guests render through software GPU adapters. Timing is measured offscreen. The live checks exercise a separate path with the system window host. These observations cannot establish physical scanout rates on other hardware.

## What was exercised

| Capability | Result | Evidence |
| --- | --- | --- |
| Components | 66 HeroUI tiles and 3 additions across 6 families | [All 69 source locations, individual previews and errors](parity.md) |
| Gallery | 25 shell scenes across 10 categories, 69 tiles, 18 named states and 70 focused stages | [182 ordered IDs](../gallery/scenes.blood) |
| Appearance coverage | 50 shell, 138 tile, 36 state and 140 focused renders | [364 paired measurements](evidence/visual-parity.json) |
| Lucide | 245 names, vector paths and original 1.31.0 SVGs, validated at both scales in both appearances | [Mask comparison](evidence/icon-masks.json) |
| Examples | Four standalone apps, 18 scene names and 36 light/dark images | [Interactive example guide](https://porabuild.com/bloodheroui/docs/examples) |
| Semantics | Meaningful names in both appearances, unique node IDs, 1,220 Tab targets reached in the light gallery | [Input, control and focus assertions](../gallery/inspection_tests.blood) |
| Motion | Full, reduced and instant policies, 60 and 120 Hz replays, 8 silent 60 fps MP4s | [Motion assertions](../gallery/motion_tests.blood) and [32 decoded keyframes](evidence/clips.json) |
| WebAssembly | All 364 configurations, 85 state changes and reversals, 14 icon pages, 12 preset combinations and stale-edit rejection | [Host checks](../scripts/check_wasm.mjs) |
| Agent files | 374 documented public API declarations, 69 standalone programs and 12 source files in the website allowlist | [Offline API](../llms-full.txt) and [agent skill](../skills/blood-heroui/SKILL.md) |
| Website | Landing page, 69 component pages, 13 guides and indexes, docs redirect, social card, sitemap and raw file routes | [Getting started](https://porabuild.com/bloodheroui/docs/getting-started), [Theme Studio](https://porabuild.com/bloodheroui/docs/getting-started/theming) and [timing explorer](https://porabuild.com/bloodheroui/docs/getting-started/performance) |

The visual baseline is [RuneHeroUI f2dd6fb](https://github.com/Porabuild/RuneHeroUI/tree/f2dd6fbb04daffd95c651795b37bae60c92f09c0). Both binaries rendered the same scene names and dimensions. The gallery names, product copy, native type rasterizers, component layouts, shadows and backdrop treatments differ. The measurements quantify those differences. No byte identity with RuneHeroUI is claimed. The complete [matrix](parity.md) also includes foreground-only errors and mask overlap so sparse backgrounds cannot conceal a difference.

The [1×](evidence/platforms-1x.json) and [2×](evidence/platforms-2x.json) data contain 2,184 cross-platform comparisons. Paired tile medians range from 0.655 to 0.789 per channel. Larger differences come from [native text rasterization and metrics](images/platforms-fonts.png) and the [backdrop in open dialogs](images/platforms-material.png). The Metal host supports frosted blur. The other native renderers use a dimmed background. The independent Lucide check found a mean mask overlap of at least 0.99995 per set and a maximum channel difference of 3 out of 255.

## Native builds and frame budgets

| Platform and graphics path | Blood build | Output bytes | Peak build RSS | Optimized gallery build | Optimized bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Apple M5 Pro · Metal | 7.7714 s | 2,915,937 | 1,308,803,072 B | stock | 2,915,937 |
| Windows x64 · WARP | 21.7950 s | 2,836,480 | 1,003,057,152 B | 25.985 s | 2,657,792 |
| Ubuntu ARM64 · Vulkan | 11.3507 s | 2,954,816 | 1,053,925,376 B | 32.035 s | 11,277,408 |
| WebAssembly · ui.web | 2.08 s including host staging | 1,921,025 | 878,575,616 B | same module | 1,921,025 |

Each timed build runs sequentially after dependency fetch, load and source checks. The first three numeric columns are the direct `blood build` invocation measured by [time_build.py](../scripts/time_build.py). RSS is the operating system high-water mark for the compiler process or a child on POSIX. It excludes unrelated processes and concurrent system activity. The final columns cover the optional optimized compilation path on Windows and Linux. macOS uses the native Blood build unchanged. GitHub-hosted binaries may differ in size because the runners use different SDKs.

- **Mac** — Apple Silicon, macOS 27.2 and Apple Clang 21.0.0. The native window responded to the platform accessibility action on a checkbox. Opening the modal, pressing Escape and returning focus to the trigger worked. The gallery exited cleanly. The hosted Apple Silicon runner passed all 80 guarded tests and produced 364 captures. The largest mean absolute channel difference from the local Mac was 0.124 on the light date-range state.
- **Windows** — Windows 11 Pro ARM64 build 26300.10251, four virtual CPUs and 8 GB RAM. The executable is an x86-64 PE running under emulation with D3D12 WARP and DirectWrite. Clang and LLD 23.1.7, MSVC 14.44.35207 and Windows SDK 10.0.26100.0. The visible live window took mouse input, switched light → dark → light, resized from 1200×800 to 1000×630 and closed.
- **Linux** — Ubuntu 24.04.5 ARM64, eight virtual CPUs and 10 GB RAM. Clang 19.1.1, wgpu-native 29.0.1.1 and Mesa 25.2.8 llvmpipe with `LP_NUM_THREADS=6`. The live X11 test on Xvfb exercised clicks, both themes, resize to 1100×720, WM_DELETE_WINDOW, direct destruction and immediate resize followed by destruction. The stock host aborted on the last two paths. The release host passed all three. Its timed build started with an empty Cargo target directory and fetched source dependencies already in the registry cache. Peak child RSS was 1,016,668 KiB. With compiled dependencies present, a preceding build took 12.601 s.
- **Browser** — The Mac used wasm-ld 23.1.8. The first Ubuntu CI build measured 1,734,847 bytes. Across four consecutive frames per scene and appearance, the two modules emitted identical geometry, colors, input state, semantic records and text in 1,456 comparisons. The zero-import wasm32 module used 8,585,216 bytes of linear memory for the Node check. It emitted 2,495 controls and 6,698 text runs. Interactive browser checks covered Tab, Space, arrows, overlay isolation, Escape, theme changes, preview edits, the PNG fallback and a return to WebGPU. The site fit widths of 320, 375, 428, 760 and 1,262 CSS pixels.

At 60 Hz each host submitted 1,281 active frames. At 120 Hz each submitted 2,444. Across the 11,175 active frames in this release study, zero exceeded their respective CPU-plus-presentation budgets. The slowest 120 Hz frame took 5.098 ms on Metal, 8.202 ms on WARP and 6.785 ms on Vulkan. The remaining 1,785 scheduled samples were idle. The [compressed samples](evidence/measurements.json.gz) also contain all 1,188 independent direct and retained picker results.

The [full report](performance.md) gives p50, p95, p99, maximum, over-budget counts and submission, native completion wait and readback timings for every workload. [Machine-readable results](performance.json) include each CPU-plus-presentation overrun. Submission and fence timings come from a second instrumented pass. They do not measure display refresh or shader execution in isolation.

The [macOS](evidence/macos-focus.json), [Windows](evidence/windows-focus.json) and [Linux](evidence/linux-focus.json) keyboard checks measured the contrast of all four ring edges in 36 cases per platform.

- The Windows [UI Automation check](../scripts/windows/accessibility_smoke.ps1) queried live bounds, roles, mixed and disabled states, invoked a checkbox action, replaced and cleared Unicode text and checked that a neighboring field kept its value. It verified that an oversized request failed atomically, read the pending and invalid states and confirmed that dismissing a dialog retired its providers. A stale action could not reopen the modal.
- In a private desktop session, the Linux [AT-SPI test](../scripts/linux/accessibility_smoke.py) queried live roles, mixed and disabled states, invoked a checkbox action, checked modal isolation and focus return, edited an input from the keyboard, replaced its value with Unicode text and verified that its neighbor stayed unchanged. It also checked late activation, opt-out, stale IDs, clean detachment and headless exclusion. All six adapter unit tests passed, including the regression for user text mistaken for control state.

### What changed after measurement

- **Retained vectors.** Replacing per-frame icon canvas generation with immutable `canvas_static` declarations reduced the 1,000-row selected ListBox's median from 28.248 to 14.475 µs in an [earlier paired experiment](evidence/icon-retention.json). The Table and CommandPalette cases showed little change. Current results use fresh builds and include direct and revision-cached draws.
- **Window-local spring capacity.** Blood reserves 64 tracks initially, independently of scene capacity. A warmed Drawer could grow from 128 to 256 during reflow. Reserving 256 at creation removed two allocations totaling 20,496 bytes in the [same six-frame interval](evidence/motion-reservation.json). Larger scenes can grow on first use.
- **Software graphics.** The renderer adapters operate only on verified private copies of the compiler's portable IR. The Windows WARP base layer is local to each window. The [architecture](architecture.md) covers invalidation, resource lifetime and fallback. At 120 Hz the preceding stock renderers missed the combined budget 1,396 times on Windows and 259 times on Linux. For each of these platforms, the release builds matched stock for all 6,488 checked readbacks and replay records at the two scales.
- **Repeated Windows measurements.** In an earlier 11-run alternating panel-shader experiment, the median overlay p95 changed from 8.478 to 5.465 ms at [60 Hz](evidence/windows-overlays-60.json) and from 8.074 to 5.217 ms at [120 Hz](evidence/windows-overlays-120.json). The earlier 120 Hz build missed 110 of 3,839 active frames. The new shader missed 44 of 3,839, spread over two runs. Its run-level p95 ranged from 5.165 to 9.925 ms. A later interim full replay had a [single 8.351 ms theme frame](evidence/windows-interim-overrun.json). These are separate experiments. A successful gate on a later build does not guarantee every future frame.

### DirectWrite startup and pixel equality

The [first Windows Server run](https://github.com/Porabuild/BloodHeroUI/actions/runs/51930263511) found different RGBA digests in all 180 frames of the light overview and scrolling table. The other six replays agreed. We changed launch order, renderer settings and DirectWrite factories in [three controlled experiments](evidence/directwrite.json). The first launch after a cold start differed even with the original shaders. Launching the optimized build first reversed which executable got the different image.

We recorded the alpha bytes returned by `CreateAlphaTexture` before upload. For each raster the diagnostic accumulated `h = 31 * h + byte` modulo 2³² starting from 1. Only glyph 36, the capital A in the test font, changed. The other 478 and 61 glyph records matched respectively. The [overview enlargement](images/directwrite-overview.png) differs at two pixels and the [table enlargement](images/directwrite-table.png) at one pixel per affected row. In the alternate-order test, all 11 subsequent launches per scene agreed. [Factory isolation](https://learn.microsoft.com/en-us/windows/win32/api/dwrite/ne-dwrite-dwrite_factory_type) still allowed the glyph to change after another process used the shared cache.

Static launches alone did not prime the scrolling table reliably. The [next Windows run](https://github.com/Porabuild/BloodHeroUI/actions/runs/51933964967) showed matching initial images while glyph 36 changed during the first stock replay. The comparison now records both startup images and a full initial stock trace, then checks two more initial renders. The cold trace must have the same focus, node counts, frame activity and semantic history as the subsequent stock trace. Its pixel changes are recorded separately. Every stock versus release replay still compares all frames, including frame zero, at zero tolerance. No glyphs, channels or animation frames are masked. The startup images, SHA-256 values and trace digests travel with the CI evidence. A cold capture on another host can still show small differences at letter edges.

### Allocation and idle measurements

All 54 platform, control and row-count cases used at least 11 samples. The guarded tests warm the scene twice, invalidate and enforce `@budget(max_heap_allocs: 0)` together with an unchanged `std.perf.heap_allocs()` counter. The measured redraws allocate zero. This applies to stable frames, including ongoing motion. Input dispatch, first-time mounts, editor changes and storage growth can allocate. Those events remain visible in the full replay tables.

The largest peak heap values among the picker profiles were 4,307,940 bytes on macOS, 4,305,421 on Windows and 4,302,260 on Linux. The corresponding highest release process RSS observations were 11,649,024, 21,028,864 and 8,388,608 bytes. The two peaks need not occur in the same case.

Windows Blood 0.0.23 exposes no POSIX allocation dump. The Windows diagnostic build counts allocation and free requests in the emitted Blood IR, checks for missed entries and reconciles the one process-lifetime argument buffer. Speed and RSS come from the normal release executable. See the [profiling procedure](../.claude/skills/performance/SKILL.md).

The live settled window used 0.05 CPU seconds over [24.019 seconds on macOS](evidence/macos-idle.json), or 0.208% of one core. [Windows](evidence/windows-idle.json) and [Linux](evidence/linux-idle.json) each recorded 0.00 CPU seconds over 20 seconds at the OS counter resolution. The [Mac trace sample](evidence/mac-idle.txt) shows the pair count holding at 25 across 42 seconds of rest. A [second sample](evidence/mac-idle-buttons.txt) used Buttons.

Idle scenes returned `.Idle` with no frame requested. Spinners and skeletons request animation only while mounted and full motion is enabled. The native hosts can still poll, so the CPU samples complement the frame checks. They do not prove zero operating-system wakeups.

## Visual evidence

[Light and dark gallery](images/gallery-appearances.png) · [Light across three platforms](images/platforms-light.png) · [Dark across three platforms](images/platforms-dark.png) · [Live windows](images/active-windows.png)

[Mac theme change](images/live-macos.png) · [Windows before and after resize](images/live-windows.png) · [Linux before and after resize](images/live-linux.png) · [Hello on all three platforms](images/hello-platforms.png)

[Reference against Blood](images/overview-reference.png) · [Command palette before and after](images/command-palette.png) · [Color picker](images/colorpicker-reference.png) · [Titlebar fix](images/window-titlebar.png) · [Escape restores focus](images/escape-macos.png)

[Light keyboard ring](images/focus-listbox-light.png) · [Dark keyboard ring](images/focus-listbox-dark.png) · [Light icons](images/icons-light.png) · [Dark icons](images/icons-dark.png)

[Home before and after](images/site-home.png) · [Product card](images/site-product.png) · [Website](images/site-landing.png) · [Documentation](images/site-docs.png) · [Component preview](images/site-component.png) · [Theme Studio](images/site-studio.png) · [Contrast control](images/site-contrast.png) · [Benchmarks](images/site-performance.png) · [Raw reference](images/site-reference.png)

The six preset palettes preserve the reference colors. The default blue with the preset near-white foreground measures 3.59∶1, below the 4.5∶1 body-text target. For small text use **Use readable text** in Theme Studio, or choose `hero.core.readable_color` for the foreground. The studio kept the accent at `#0485F7` and raised the ratio to 5.70∶1 in the browser.

The [recovery test](images/site-retry.png) withheld the local Wasm module, changed the ColorPicker to its light open state using the native PNG and restored the file. Retry restored interactivity in place and kept the selected appearance and panel. The page hid the redundant image description after the live frame appeared. The production-build checker verified 83 distinct [social preview cards](images/site-share.png) at 1200×630 and 477 section links.

### Motion inspection

Each three-second clip contains 180 H.264 frames at 1200×800. The strips use frames 0, 44, 89 and 179. Visual review of the 32 keyframes found no unexpected clipping, flashes or stacking changes at those samples. The largest mean absolute channel error between a decoded sample and its source PNG was 0.7874 on a 0–255 scale. Checksums, stream dimensions and per-frame differences are in the [recording index](evidence/clips.json).

| 60 fps MP4 | Contact strip | Timestamped script |
| --- | --- | --- |
| [Buttons](https://porabuild.com/bloodheroui/motion/01-buttons.mp4) | [Four frames](images/01-buttons.png) | [01-buttons.json](../scripts/video_scripts/01-buttons.json) |
| [Surfaces](https://porabuild.com/bloodheroui/motion/02-surfaces.mp4) | [Four frames](images/02-surfaces.png) | [02-surfaces.json](../scripts/video_scripts/02-surfaces.json) |
| [Form controls](https://porabuild.com/bloodheroui/motion/03-forms-controls.mp4) | [Four frames](images/03-forms-controls.png) | [03-forms-controls.json](../scripts/video_scripts/03-forms-controls.json) |
| [Text inputs](https://porabuild.com/bloodheroui/motion/04-forms-inputs.mp4) | [Four frames](images/04-forms-inputs.png) | [04-forms-inputs.json](../scripts/video_scripts/04-forms-inputs.json) |
| [Navigation](https://porabuild.com/bloodheroui/motion/05-navigation.mp4) | [Four frames](images/05-navigation.png) | [05-navigation.json](../scripts/video_scripts/05-navigation.json) |
| [More navigation](https://porabuild.com/bloodheroui/motion/06-navigation-extras.mp4) | [Four frames](images/06-navigation-extras.png) | [06-navigation-extras.json](../scripts/video_scripts/06-navigation-extras.json) |
| [Overlays](https://porabuild.com/bloodheroui/motion/07-overlays.mp4) | [Four frames](images/07-overlays.png) | [07-overlays.json](../scripts/video_scripts/07-overlays.json) |
| [States and theme](https://porabuild.com/bloodheroui/motion/08-states-theme.mp4) | [Four frames](images/08-states-theme.png) | [08-states-theme.json](../scripts/video_scripts/08-states-theme.json) |

## Reproduction

Use [the platform instructions](platforms.md) to prepare the SDK, host session, package cache and external compiler store. Run the common checks from the workspace root.

```sh
blood pkg fetch
blood load .
blood check
blood lint
blood test --guard
blood test packages/core packages/theme --guard --seeds 256
python3 scripts/fuzz.py --cases 512
python3 scripts/sync_lucide.py --check
python3 scripts/theme_tokens.py --check
python3 scripts/scenes.py --check
python3 scripts/test_hot_paths.py
python3 scripts/coverage.py --check
python3 scripts/docs.py --check --link
python3 scripts/check_consumer.py
```

The physical Mac passed 79 guarded tests, then all three CLI tests including the new output-safety case. The Windows and Linux guests and the hosted Mac, Windows, Linux x64 and Linux ARM64 jobs ran 80 of 80 together with zero failures or skips. All three native platforms passed `blood check` and reported zero lint findings. The Mac ran 11 seeded cases at 256 seeds each and nine VM properties at 512 tapes each. The 69 offline examples passed type checking and lint and linked individually in 280.57 s with a peak RSS of 1,302,872,064 bytes. The clean application check resolved the three public Git dependencies outside the workspace.

The native compiler refuses tape parameters in guarded tests. [The fuzz runner](../scripts/fuzz.py) copies the pure workspace to a disposable directory and supplies VM tapes to the same property bodies. The guarded suite retains the native seeded entry points.

```sh
python3 scripts/time_build.py gallery.main -o ../stock-gallery --report ../build.json
python3 scripts/build_release.py gallery.main -o ../gallery-app
python3 scripts/build_release.py benchmarks.main -o ../bench-app --stock ../stock-bench
python3 scripts/build_release.py checks.main -o ../icons --stock ../stock-icons
python3 scripts/verify_icons.py --bin ../icons --stock ../stock-icons --out ../icons-proof
python3 scripts/check_focus.py --bin ../gallery-app --out ../keyboard
python3 scripts/check_capture.py --bin ../gallery-app --video
python3 scripts/pixel_parity.py --bin ../gallery-app --out-dir ../proof --reference-dir ../rune --reference-bin ../rune-gallery --compare --jobs 2
python3 scripts/record_parity_videos.py --bin ../gallery-app --out ../clips
python3 scripts/frame_bench.py --gallery ../gallery-app --bench ../bench-app --gpu-trace --out ../motion --gate
python3 scripts/measure.py --bin ../stock-bench --out ../measure --runs 11
python3 scripts/build_wasm.py --out ../wasm32-web
node scripts/check_wasm.mjs ../wasm32-web
```

To compare two independently compiled web archives, unpack them into separate directories and run `node scripts/compare_wasm.mjs ../wasm32-web ../other-host-web`. This reads the frame planes before browser rasterization.

Append `.exe` to Windows binaries. Use the Windows counter described in the [performance skill](../.claude/skills/performance/SKILL.md). The measured guest smoke commands were `python scripts/windows/window_smoke.py ..\uia-gallery.exe ..\publish\uia-window --idle-seconds 20` and `xvfb-run -a -s '-screen 0 1600x1000x24' python3 scripts/linux/window_smoke.py ../new-gallery ../publish/window-release --idle-seconds 20 --close wm-delete`. Repeat with `--close destroy` and `--close resize-destroy`, then run `/usr/bin/python3 scripts/linux/accessibility_smoke.py ../new-gallery`.

The [Windows 1×](evidence/windows-replays-1x.json), [Windows 2×](evidence/windows-replays-2x.json), [Linux 1×](evidence/linux-replays-1x.json) and [Linux 2×](evidence/linux-replays-2x.json) checks compare the complete RGBA readback and replay metadata with stock Blood. Each uses `scripts/compare_replays.py` with both galleries and both benchmark executables. Use `--stills` for the 1× pass and `--stills --scale 2 --theme dark --fps 60` for the second pass.

The [website](https://porabuild.com/bloodheroui) ships a checksum-verified browser archive and reads complete GitHub Releases. Its PR job runs `npm ci`, `npm run check`, `npm run check:runeheroui-snippets`, `npm run check:bloodheroui -- --require-release`, `npm run build` and an HTTP smoke test against the production server. The same checker accepts `--origin https://porabuild.com`. The [short reference](https://porabuild.com/bloodheroui/llms.txt), [full API](https://porabuild.com/bloodheroui/llms-full.txt), [agent guide](https://porabuild.com/bloodheroui/agent-files/AGENTS.md) and [skill](https://porabuild.com/bloodheroui/agent-files/SKILL.md) have stable plain-text URLs.
