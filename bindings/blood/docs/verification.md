# Verification record for BloodHeroUI 0.1.2

[Gallery](https://porabuild.com/bloodheroui) · [Component matrix](parity.md) · [All measured distributions](performance.md) · [Builds](https://github.com/Porabuild/BloodHeroUI/actions/workflows/ci.yml) · [Release](https://github.com/Porabuild/BloodHeroUI/releases/tag/v0.1.2)

This report covers Blood 0.0.23, HeroUI 3.2.7 and the pinned dependency graph in [package.lock](../package.lock). The primary charts cover a physical Mac, a physical Windows PC and an Ubuntu SwiftVM guest with software Vulkan. The [previous Windows VM report and counters](evidence/windows-vm.json.gz) remain available for comparison. Timing is measured offscreen. The live checks exercise a separate path with the system window host. These observations cannot establish physical scanout rates on other hardware.

The timing and image evidence below was captured on 0.1.1 with the Windows shader correction applied locally before the 0.1.2 version bump. The archived VM used the original release.

The [six hosted jobs](https://github.com/Porabuild/BloodHeroUI/actions/runs/51961988740) passed against the 0.1.1 sources. WebKit exercised the packaged Wasm build at both backing scales. Linux ran the public API link checks. Windows, Linux x64 and Linux ARM64 compared native render paths.

## What was exercised

| Capability | Result | Evidence |
| --- | --- | --- |
| Components | 66 HeroUI tiles and 3 additions across 6 families | [All 69 source locations, individual previews and errors](parity.md) |
| Gallery | 25 shell scenes across 10 categories, 69 tiles, 18 named states and 70 focused stages | [182 ordered IDs](../gallery/scenes.blood) |
| Appearance coverage | 50 shell, 138 tile, 36 state and 140 focused renders | [364 paired measurements](evidence/visual-parity.json) |
| Lucide | 245 names, vector paths and original 1.31.0 SVGs, validated at both scales in both appearances | [Mask comparison](evidence/icon-masks.json) |
| Examples | Four standalone apps, 18 scene names and 36 light/dark images | [Interactive example guide](https://porabuild.com/bloodheroui/docs/examples) |
| Semantics | Named focus rings on at least 1,220 Tab targets per appearance, with both the original and Blood Red presets | [Input, control and focus assertions](../gallery/inspection_tests.blood) |
| Motion | Full, reduced and instant policies, 60 and 120 Hz replays, 8 silent 60 fps replays at two native scales | [Motion assertions](../gallery/motion_tests.blood), [32 standard samples](evidence/clips.json) and [32 double-density samples](evidence/clips-2x.json) |
| WebAssembly | All 364 configurations, 85 state changes and reversals, 14 icon pages, 14 preset combinations and stale-edit rejection | [Host checks](../scripts/check_wasm.mjs) |
| Agent files | 375 documented public API declarations, 69 standalone programs and 13 published source files including eight additional install manifests | [Offline API](../llms-full.txt) and [agent skill](../skills/blood-heroui/SKILL.md) |
| Website | Landing page, 69 component pages, 13 guides and indexes, docs redirect, social card, sitemap and raw file routes | [Getting started](https://porabuild.com/bloodheroui/docs/getting-started), [Theme Studio](https://porabuild.com/bloodheroui/docs/getting-started/theming) and [timing explorer](https://porabuild.com/bloodheroui/docs/getting-started/performance) |

The visual baseline is [RuneHeroUI f2dd6fb](https://github.com/Porabuild/RuneHeroUI/tree/f2dd6fbb04daffd95c651795b37bae60c92f09c0). Both binaries rendered the same scene names and dimensions. The gallery names, product copy, native type rasterizers, component layouts, shadows and backdrop treatments differ. The measurements quantify those differences. No byte identity with RuneHeroUI is claimed. The complete [matrix](parity.md) also includes foreground-only errors and mask overlap so sparse backgrounds cannot conceal a difference.

The [1×](evidence/platforms-1x.json) and [2×](evidence/platforms-2x.json) data contain 2,184 cross-platform comparisons. Paired tile medians range from 0.6545 to 0.7603 per channel. Larger differences come from [native text rasterization and metrics](images/platforms-fonts.png) and the [backdrop in open dialogs](images/platforms-material.png). The Metal host supports frosted blur. The other native renderers use a dimmed background. The independent Lucide check found a mean mask overlap of at least 0.99995 per set and a maximum channel difference of 3 out of 255.

## Native builds and frame budgets

| Platform and graphics path | Blood build | Output bytes | Peak build RSS | Optimized gallery build | Optimized bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Apple M5 Pro · Metal | 2.3241 s | 2,932,465 | 1,063,256,064 B | stock | 2,932,465 |
| Windows x64 · RTX 5080 | 11.0340 s | 2,841,600 | 1,102,831,616 B | 15.485 s | 2,681,856 |
| Ubuntu ARM64 · Vulkan | 7.3442 s | 2,954,816 | 1,028,673,536 B | 13.955 s | 11,285,424 |
| WebAssembly · ui.web | 1.95 s including host staging | 1,922,269 | 909,344,768 B | same module | 1,922,269 |

Each [timed build](evidence/local-builds.json) runs sequentially after dependency fetch, load and source checks. The first three numeric columns are the direct `blood build` invocation measured by [time_build.py](../scripts/time_build.py). RSS is the operating system high-water mark for the compiler process or a child on POSIX. It excludes unrelated processes and concurrent system activity. The final columns cover the optional optimized compilation path on Windows and Linux. macOS uses the native Blood build unchanged. These are incremental builds after package verification. The physical Windows gallery includes the shader selection fix described below. The earlier VM build is preserved under `windows-vm` in the build record. The local Mac build reused a warm compiler store. An earlier gallery build took 8.2862 seconds and peaked at 1,454,211,072 bytes. GitHub-hosted binaries may differ in size because the runners use different SDKs.

- **Mac** — Apple Silicon, macOS 27.2 and Apple Clang 21.0.0. The native window responded to the platform accessibility action on a checkbox. Opening the modal, pressing Escape and returning focus to the trigger worked. The gallery exited cleanly. The hosted Apple Silicon runner passed all 85 guarded tests and produced 364 captures. The largest mean absolute channel difference from the local Mac was 0.124 on the light date-range state.
- **Physical Windows** — Windows 11 Home Insider Preview 26H2 build 26340.10280, Ryzen 7 9800X3D (8 cores, 16 threads), 64 GiB RAM and NVIDIA GeForce RTX 5080 with driver 621.47 (32.0.16.2147). Clang and LLD 23.1.7, MSVC 14.44.35207 and Windows SDK 10.0.26100.0. DXGI exposed one hardware adapter. The Windows 3D engine counters for both stock and release applications matched its device identifier. All 16 native traces reported D3D12 hardware fences.
- **Archived Windows VM** — Windows 11 Pro ARM64 build 26300.10251, four virtual CPUs and 8 GB RAM. The executable is an x86-64 PE running under emulation with D3D12 WARP and DirectWrite. Clang and LLD 23.1.7, MSVC 14.44.35207 and Windows SDK 10.0.26100.0. The visible live window took mouse input, switched light → dark → light, resized from 1200×800 to 1000×630 and closed.
- **Linux** — Ubuntu 24.04.5 ARM64, eight virtual CPUs and 10 GB RAM. Clang 19.1.1, wgpu-native 29.0.1.1 and Mesa 25.2.8 llvmpipe with `LP_NUM_THREADS=6`. The live X11 test on Xvfb exercised clicks, both themes, resize to 1100×720, WM_DELETE_WINDOW, direct destruction and immediate resize followed by destruction. The stock host aborted on the last two paths. The release host passed all three. The optimized 0.1.1 build reused a warm Cargo target directory and peaked at 1,026,164 KiB RSS. The earlier 0.1.0 build took 30.184 s with an empty Cargo target directory and cached registry sources.
- **Browser** — The Mac used wasm-ld 23.1.8. A separate [frame comparator](../scripts/compare_wasm.mjs) checks geometry, colors, input state, semantics and text across independent builds in 1,456 comparisons. The zero-import wasm32 module used 8,650,752 bytes of linear memory for the Node check. The Blood Red build emitted 2,534 controls and 6,700 text runs. Interactive browser checks covered Tab, Space, arrows, overlay isolation, Escape, theme changes, preview edits, the PNG fallback and a return to WebGPU. The site fit widths of 320, 375, 428, 760 and 1,262 CSS pixels.

At 60 Hz each host submitted 1,281 active frames. At 120 Hz each submitted 2,444. Across the 11,175 active frames in this release study, zero exceeded their respective CPU-plus-presentation budgets. At 60 Hz the slowest active frames took 6.89767 ms on Metal, 2.52590 ms on D3D12 and 5.86465 ms on Vulkan. At 120 Hz they took 5.71333 ms on Metal, 2.96270 ms on D3D12 and 6.08406 ms on Vulkan. The remaining 1,785 scheduled samples were idle. The [compressed samples](evidence/measurements.json.gz) also contain all 1,188 independent direct and retained picker results.

At 60 and 120 Hz respectively, CPU plus presentation p95 was 0.6064 and 0.5719 ms on the physical PC, 5.49642 and 5.34696 ms in the archived Windows VM, and 0.81604 and 0.72754 ms on the Mac. The PC’s stock p95 was 0.6119 and 0.5620 ms. The small differences changed direction between rates. The physical Windows results compare two builds using the same hardware shader path. The historical VM used WARP under x64 emulation, so the gap between machines cannot be attributed to the shader change.

The [full report](performance.md) gives p50, p95, p99, maximum, over-budget counts and submission, native completion wait and readback timings for every workload. [Machine-readable results](performance.json) include each CPU-plus-presentation overrun. Submission and fence timings come from a second instrumented pass. They do not measure display refresh or shader execution in isolation.

The [macOS](evidence/macos-focus.json), [Windows VM](evidence/windows-focus.json) and [Linux](evidence/linux-focus.json) keyboard checks measured the contrast of all four ring edges in 36 cases per platform.

- The Windows [UI Automation check](../scripts/windows/accessibility_smoke.ps1) queried live bounds, roles, mixed and disabled states, invoked a checkbox action, replaced and cleared Unicode text and checked that a neighboring field kept its value. It verified that an oversized request failed atomically, read the pending and invalid states and confirmed that dismissing a dialog retired its providers. A stale action could not reopen the modal.
- In a private desktop session, the Linux [AT-SPI test](../scripts/linux/accessibility_smoke.py) queried live roles, mixed and disabled states, invoked a checkbox action, checked modal isolation and focus return, edited an input from the keyboard, replaced its value with Unicode text and verified that its neighbor stayed unchanged. It also checked late activation, opt-out, stale IDs, clean detachment and headless exclusion. All six adapter unit tests passed, including the regression for user text mistaken for control state.

### What changed after measurement

- **Retained vectors.** Replacing per-frame icon canvas generation with immutable `canvas_static` declarations reduced the 1,000-row selected ListBox's median from 28.248 to 14.475 µs in an [earlier paired experiment](evidence/icon-retention.json). The Table and CommandPalette cases showed little change. Current results use fresh builds and include direct and revision-cached draws.
- **Window-local spring capacity.** Blood reserves 64 tracks initially, independently of scene capacity. A warmed Drawer could grow from 128 to 256 during reflow. Reserving 256 at creation removed two allocations totaling 20,496 bytes in the [same six-frame interval](evidence/motion-reservation.json). Larger scenes can grow on first use.
- **Software graphics.** The renderer adapters operate only on verified private copies of the compiler's portable IR. The Windows WARP base layer is local to each window. The [architecture](architecture.md) covers invalidation, resource lifetime and fallback. At 120 Hz the preceding stock renderers missed the combined budget 1,396 times on the Windows VM and 235 times on Linux. For each of these platforms, the release builds matched stock for all 6,488 checked readbacks and replay records at the two scales.
- **Repeated Windows VM measurements.** In an earlier 11-run alternating panel-shader experiment, the median overlay p95 changed from 8.478 to 5.465 ms at [60 Hz](evidence/windows-overlays-60.json) and from 8.074 to 5.217 ms at [120 Hz](evidence/windows-overlays-120.json). The earlier 120 Hz build missed 110 of 3,839 active frames. The new shader missed 44 of 3,839, spread over two runs. Its run-level p95 ranged from 5.165 to 9.925 ms. A later interim full replay had a [single 8.351 ms theme frame](evidence/windows-interim-overrun.json). These are separate experiments. A successful gate on a later build does not guarantee every future frame.

The Windows VM had one guest-wide x64 startup stall. The gallery, the original renderer, Python and Blood all blocked before their own libraries loaded. Restarting the guest restored all four. Two consecutive UI Automation runs then passed without changing the release executable or timeouts. Its rebuild had the same SHA-256 digest.

- **Repeated Linux measurements.** An [interim 120 Hz run](evidence/linux-interim-overrun.json) took 9.116 ms on the first modal frame. We moved full opaque backgrounds into the Vulkan clear on CPU adapters and added a pipeline for flat rectangles. Across 11 alternating runs per version, the median overlay p95 changed from 5.171 to 3.977 ms at [60 Hz](evidence/linux-overlays-60.json) and from 5.180 to 3.959 ms at [120 Hz](evidence/linux-overlays-120.json). Both versions met budget in the repeated experiment. The new 120 Hz p95 range was 3.940–4.065 ms. The slowest of its 3,850 active frames took 5.888 ms.

### Physical D3D12 pixel equality

On the RTX 5080 the optimized quad shaders changed 67 pixels in Buttons and 50 each in Overview and Overlays. The Buttons hashes stayed different through DirectWrite warmup. Substituting only the original shader bytecode in the same IR build eliminated all three differences. The release builder now selects the optimized shaders only for WARP. Physical D3D12 keeps Blood’s original quad and vibrancy bytecode, the release UI Automation adapter and the native timing instrumentation.

The [physical Windows checks](evidence/windows-physical.json) matched all 4,320 light 1× and 1,440 dark 2× motion frames and all 364 stills at each scale. Both color presets passed 36 focus-ring checks each. In the foreground window, clicking a category, switching light → dark → light and resizing from 1200×800 to 1000×630 passed. Space toggled a checkbox, Tab moved focus, Enter opened a modal and Escape returned focus to its trigger. The settled process used 0.015625 CPU seconds over 20.00051 seconds. The live checks ran after the motion and redraw timings, during separate collection profiling.

### DirectWrite startup and pixel equality

The [first Windows Server run](https://github.com/Porabuild/BloodHeroUI/actions/runs/51930263511) found different RGBA digests in all 180 frames of the light overview and scrolling table. The other six replays agreed. We changed launch order, renderer settings and DirectWrite factories in [three controlled experiments](evidence/directwrite.json). The first launch after a cold start differed even with the original shaders. Launching the optimized build first reversed which executable got the different image.

We recorded the alpha bytes returned by `CreateAlphaTexture` before upload. For each raster the diagnostic accumulated `h = 31 * h + byte` modulo 2³² starting from 1. Only glyph 36, the capital A in the test font, changed. The other 478 and 61 glyph records matched respectively. The [overview enlargement](images/directwrite-overview.png) differs at two pixels and the [table enlargement](images/directwrite-table.png) at one pixel per affected row. In the alternate-order test, all 11 subsequent launches per scene agreed. [Factory isolation](https://learn.microsoft.com/en-us/windows/win32/api/dwrite/ne-dwrite-dwrite_factory_type) still allowed the glyph to change after another process used the shared cache.

Static launches alone did not prime the scrolling table reliably. The [next Windows run](https://github.com/Porabuild/BloodHeroUI/actions/runs/51933964967) showed matching initial images while glyph 36 changed during the first stock replay. The comparison now records both startup images and a full initial stock trace, then checks two more initial renders. The cold trace must have the same focus, node counts, frame activity and semantic history as the subsequent stock trace. Its pixel changes are recorded separately. Every stock versus release replay still compares all frames, including frame zero, at zero tolerance. No glyphs, channels or animation frames are masked. The startup images, SHA-256 values and trace digests travel with the CI evidence. A cold capture on another host can still show small differences at letter edges.

The [paired Windows Server run](evidence/windows-paired-startup.json) recorded cold-versus-warm differences on all 180 table frames. The warmed stock and optimized gallery then agreed on every one of the 1,440 frames across all eight workloads, with identical semantic and focus state. Windows Server and Windows 11 used different native font environments.

One Windows accessibility run rejected an oversized edit with an unexpected error. The provider checks both the foreground window and the focused field before validating text. A diagnostic run confirmed the expected rejection while both conditions held. The smoke test now explicitly activates only its own window, checks both conditions and retains the exact invalid-argument and unchanged-value assertions. Two consecutive runs passed.

### Allocation and idle measurements

All 54 platform, control and row-count cases used at least 11 samples. The guarded tests warm the scene twice, invalidate and enforce `@budget(max_heap_allocs: 0)` together with an unchanged `std.perf.heap_allocs()` counter. The measured redraws allocate zero. This applies to stable frames, including ongoing motion. Input dispatch, first-time mounts, editor changes and storage growth can allocate. Those events remain visible in the full replay tables.

The largest peak heap values among the picker profiles were 4,306,444 bytes on macOS, 4,305,399 on Windows and 4,302,260 on Linux. The corresponding highest process RSS values in those profiles were 11,714,560, 11,862,016 and 8,388,608 bytes. The two peaks need not occur in the same case.

Windows Blood 0.0.23 exposes no POSIX allocation dump. The Windows diagnostic build counts allocation and free requests in the emitted Blood IR, checks for missed entries and reconciles the one process-lifetime argument buffer. Speed and RSS come from the normal release executable. See the [profiling procedure](../.claude/skills/performance/SKILL.md).

In the Mac idle sample, the settled window used 0.05 CPU seconds over [24.019 seconds on macOS](evidence/macos-idle.json), or 0.208% of one core. [Windows VM](evidence/windows-idle.json) and [Linux](evidence/linux-idle.json) recorded 0.00 and 0.01 CPU seconds respectively over 20 seconds at the OS counter resolution. The [Mac trace sample](evidence/mac-idle.txt) shows the pair count holding at 25 across 42 seconds of rest. A [second sample](evidence/mac-idle-buttons.txt) used Buttons.

Idle scenes returned `.Idle` with no frame requested. Spinners and skeletons request animation only while mounted and full motion is enabled. The native hosts can still poll, so the CPU samples complement the frame checks. They do not prove zero operating-system wakeups.

## Visual evidence

[Before and after the app prompt · light](images/site-start-light.png) · [Dark](images/site-start-dark.png) · [Header correction](images/site-header.png)

These PNGs are full-resolution captures. Each desktop or browser gallery image is 2400×1600. Each site view is 2880×1800. The comparison sheets preserve the original pixels.

| View | Light | Dark |
| --- | --- | --- |
| Windows · D3D12 | [Light](images/retina/windows-light.png) | [Dark](images/retina/windows-dark.png) |
| Linux · Vulkan | [Light](images/retina/linux-light.png) | [Dark](images/retina/linux-dark.png) |
| Frame timings | [Light](images/retina/performance-light.png) | [Dark](images/retina/performance-dark.png) |
| Native gallery · Metal | [Light](images/retina/native-light.png) | [Dark](images/retina/native-dark.png) |
| Interactive gallery · WebGPU | [Light](images/retina/webgpu-light.png) | [Dark](images/retina/webgpu-dark.png) |
| Landing and app prompt | [Light](images/retina/landing-light.png) | [Dark](images/retina/landing-dark.png) |
| Getting started | [Light](images/retina/docs-light.png) | [Dark](images/retina/docs-dark.png) |
| Component preview | [Light](images/retina/component-light.png) | [Dark](images/retina/component-dark.png) |
| Theme Studio | [Light](images/retina/studio-light.png) | [Dark](images/retina/studio-dark.png) |
| Agent reference | [Light](images/retina/llms-light.png) | [Dark](images/retina/llms-dark.png) |

[Blood Red in light and dark](images/gallery-appearances.png) · [Native light](images/gallery-light.png) · [Native dark](images/gallery-dark.png) · [Light across three platforms](images/platforms-light.png) · [Dark across three platforms](images/platforms-dark.png) · [Live windows](images/active-windows.png)

[Mac theme change](images/live-macos.png) · [Windows before and after resize](images/live-windows.png) · [Linux before and after resize](images/live-linux.png) · [Hello on all three platforms](images/hello-platforms.png)

[Reference against Blood](images/overview-reference.png) · [Command palette before and after](images/command-palette.png) · [Color picker](images/colorpicker-reference.png) · [Titlebar fix](images/window-titlebar.png) · [Escape restores focus](images/escape-macos.png)

[Light keyboard ring](images/focus-listbox-light.png) · [Dark keyboard ring](images/focus-listbox-dark.png) · [Light icons](images/icons-light.png) · [Dark icons](images/icons-dark.png)

[Home before and after](images/site-home.png) · [Product card](images/site-product.png) · [Website](images/site-landing.png) · [Documentation](images/site-docs.png) · [Component preview](images/site-component.png) · [Theme Studio](images/site-studio.png) · [Contrast control](images/site-contrast.png) · [Benchmarks](images/site-performance.png) · [Raw reference](images/site-reference.png)

The [light](images/site-blood-red-light.png) and [dark](images/site-blood-red-dark.png) comparisons use the same site build, first with Blue selected and then with the Blood Red default. Its white text measures 6.25∶1 on #BE1835 and 5.00∶1 on #D91E3E. The native palette tests check rest, hover and press. All 364 web configurations start with the correct focus RGB and preset. The website staging script also checks representative PNG pixels and records the [hashes of all 432 preview assets](evidence/preview-hashes.json).

We captured the same branded overview, Button stage, open ColorPicker, theme stage and HeroIcon on all three systems at both backing scales. See the [light](images/platforms-blood-red-light.png) and [dark](images/platforms-blood-red-dark.png) overviews and [60 paired measurements](evidence/platforms-blood-red.json). Each platform passed another 36 focus checks with this preset. Compare [macOS](evidence/macos-blood-red-focus.json), [Windows](evidence/windows-blood-red-focus.json) and [Linux](evidence/linux-blood-red-focus.json).

The other six preset palettes preserve the reference colors. The default blue with the preset near-white foreground measures 3.59∶1, below the 4.5∶1 body-text target. For small text use **Use readable text** in Theme Studio, or choose `hero.core.readable_color` for the foreground. The studio kept the accent at `#0485F7` and raised the ratio to 5.70∶1 in the browser.

The [recovery test](images/site-retry.png) withheld the local Wasm module, changed the ColorPicker to its light open state using the native PNG and restored the file. Retry restored interactivity in place and kept the selected appearance and panel. The page hid the redundant image description after the live frame appeared. The production-build checker verified 83 distinct [social preview cards](images/site-share.png) at 1200×630 and 478 section links. [Line wrapping](images/site-installation.png) fit a 1,155-pixel manifest into a 709-pixel code panel while keeping its source intact.

### WebKit rendering and recovery

The 0.1.0 WebGPU path copied the presentation canvas back into Canvas 2D for each drawing band. On WebKit, the central gallery could be blank even while the buttons were responding. Substituting just that renderer in the new bundle reproduced zero matching pixels in each of four regions on the light overview. The [updated renderer](architecture.md#webgpu-text-and-shape-order) draws glyphs in the same pass as the shapes.

The [WebKit 27.2 record](evidence/webgpu.json) counted 3,617 heading pixels, 4,803 red button pixels, 1,557 metric-label pixels and 976 muted navigation pixels at 1×. The [browser test](../scripts/browser/check_webgpu.mjs) checks both modes and scales, changes presets by pointer, and measures the open ColorPicker before and after a twofold resize. The [platform instructions](platforms.md#webkit-pixel-check) reproduce the test on the actual release archive.

The gallery and site load the same [Inter variable font](../assets/inter/SOURCE.md). Desktop applications use native system fonts. The [before and after](images/webkit-canvas.png) compares the same window and display scale. The [backdrop comparison](images/webkit-material.png) shows the dark sRGB overlay, linear WebGPU blend and native Metal reference. At 2×, average channel error for the light alert dialog dropped from 59.40 to 1.02 out of 255 across these revisions, including the final type changes.

WebKit and native Metal each rendered 182 scenes in two appearances. Across [364 pairs at 1×](evidence/webgpu-1x.json) and [364 pairs at 2×](evidence/webgpu-2x.json), the median absolute channel error was 0.596 and 0.636 on component tiles, 0.762 and 0.826 on focused views, 1.358 and 1.614 on forced states, and 4.719 and 4.690 on full pages. The comparison includes differences in font measurement and rasterization.

### Motion inspection

Each three-second clip contains 180 H.264 frames. Native Metal rendered the same 1200×800 point scenes at 1× and 2×. The player uses 1200×800 previews and offers separate 2400×1600 MP4s and 9600×1600 strips. Frames 0, 44, 89 and 179 were decoded and compared to their source PNGs. The largest mean absolute channel errors were [0.7512 at 1×](evidence/clips.json) and [0.5977 at 2×](evidence/clips-2x.json) on a 0–255 scale. Visual review of the original 32 keyframes found no unexpected clipping, flashes or stacking changes at those samples.

| 60 fps MP4 · 2400×1600 | Contact strip · 9600×1600 | Timestamped script |
| --- | --- | --- |
| [Buttons](https://porabuild.com/bloodheroui/motion/2x/01-buttons.mp4) | [Four frames](https://porabuild.com/bloodheroui/motion/2x/01-buttons.png) | [01-buttons.json](../scripts/video_scripts/01-buttons.json) |
| [Surfaces](https://porabuild.com/bloodheroui/motion/2x/02-surfaces.mp4) | [Four frames](https://porabuild.com/bloodheroui/motion/2x/02-surfaces.png) | [02-surfaces.json](../scripts/video_scripts/02-surfaces.json) |
| [Form controls](https://porabuild.com/bloodheroui/motion/2x/03-forms-controls.mp4) | [Four frames](https://porabuild.com/bloodheroui/motion/2x/03-forms-controls.png) | [03-forms-controls.json](../scripts/video_scripts/03-forms-controls.json) |
| [Text inputs](https://porabuild.com/bloodheroui/motion/2x/04-forms-inputs.mp4) | [Four frames](https://porabuild.com/bloodheroui/motion/2x/04-forms-inputs.png) | [04-forms-inputs.json](../scripts/video_scripts/04-forms-inputs.json) |
| [Navigation](https://porabuild.com/bloodheroui/motion/2x/05-navigation.mp4) | [Four frames](https://porabuild.com/bloodheroui/motion/2x/05-navigation.png) | [05-navigation.json](../scripts/video_scripts/05-navigation.json) |
| [More navigation](https://porabuild.com/bloodheroui/motion/2x/06-navigation-extras.mp4) | [Four frames](https://porabuild.com/bloodheroui/motion/2x/06-navigation-extras.png) | [06-navigation-extras.json](../scripts/video_scripts/06-navigation-extras.json) |
| [Overlays](https://porabuild.com/bloodheroui/motion/2x/07-overlays.mp4) | [Four frames](https://porabuild.com/bloodheroui/motion/2x/07-overlays.png) | [07-overlays.json](../scripts/video_scripts/07-overlays.json) |
| [States and theme](https://porabuild.com/bloodheroui/motion/2x/08-states-theme.mp4) | [Four frames](https://porabuild.com/bloodheroui/motion/2x/08-states-theme.png) | [08-states-theme.json](../scripts/video_scripts/08-states-theme.json) |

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

The physical Mac passed all 85 guarded tests in 18.30 s. The physical PC and both guests also passed 85 of 85 with zero failures or skips. All three native platforms passed `blood check` and reported zero lint findings. The Mac and PC each ran 11 seeded cases at 256 seeds each and nine VM properties at 512 tapes each. The 69 red-default examples passed type checking and lint and linked individually in 254.40 s with a peak RSS of 1,294,450,688 bytes. The clean application check resolved the three public Git dependencies outside the workspace. The [standalone install guide](agents/installation.md) adds eight independent projects. The Git fixture took 148.78 s for all nine. It built the README, ran civil-date, theme, scene and terminal probes and checked PNG dimensions and visible content from all four example applications. All four responded to the explicit Blood Red accent flag.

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
python3 scripts/pixel_parity.py --bin ../gallery-app --out-dir ../site --accent blood-red --jobs 2
python3 scripts/capture_examples.py --out ../examples --accent blood-red
python3 scripts/record_parity_videos.py --bin ../gallery-app --accent blood-red --out ../clips
python3 scripts/record_parity_videos.py --bin ../gallery-app --accent blood-red --out ../clips-2x --scale 2
python3 scripts/frame_bench.py --gallery ../gallery-app --bench ../bench-app --gpu-trace --out ../motion --gate
python3 scripts/measure.py --bin ../stock-bench --out ../measure --runs 11
python3 scripts/build_wasm.py --out ../wasm32-web
node scripts/check_wasm.mjs ../wasm32-web
```

To compare two independently compiled web archives, unpack them into separate directories and run `node scripts/compare_wasm.mjs ../wasm32-web ../other-host-web`. This reads the frame planes before browser rasterization.

Append `.exe` to Windows binaries. Use the Windows counter described in the [performance skill](../.claude/skills/performance/SKILL.md). The window smoke commands were `python scripts/windows/window_smoke.py ..\branded\release-gallery.exe ..\branded\window --idle-seconds 20` and `xvfb-run -a -s '-screen 0 1600x1000x24' python3 scripts/linux/window_smoke.py ../final/rectangles/release-gallery ../final/rectangles/window-release --idle-seconds 20 --close wm-delete`. Repeat with `--close destroy` and `--close resize-destroy`, then run `/usr/bin/python3 scripts/linux/accessibility_smoke.py ../final/rectangles/release-gallery`.

The [Windows VM 1×](evidence/windows-replays-1x.json), [Windows VM 2×](evidence/windows-replays-2x.json), [Linux 1×](evidence/linux-replays-1x.json) and [Linux 2×](evidence/linux-replays-2x.json) checks compare the complete RGBA readback and replay metadata with stock Blood. Each uses `scripts/compare_replays.py` with both galleries and both benchmark executables. Use `--stills` for the 1× pass and `--stills --scale 2 --theme dark --fps 60` for the second pass.

The [website](https://porabuild.com/bloodheroui) ships a checksum-verified browser archive and reads complete GitHub Releases. Its PR job runs `npm ci`, `npm run check`, `npm run check:runeheroui-snippets`, `npm run check:bloodheroui -- --require-release`, `npm run build` and an HTTP smoke test against the production server. The same checker accepts `--origin https://porabuild.com`. Before publishing release binaries, the Linux tag job runs `python3 scripts/check_consumer.py --published` against the real Git tag. The [standalone manifests](https://porabuild.com/bloodheroui/agent-files/installation.md), [short reference](https://porabuild.com/bloodheroui/llms.txt), [full API](https://porabuild.com/bloodheroui/llms-full.txt), [agent guide](https://porabuild.com/bloodheroui/agent-files/AGENTS.md) and [skill](https://porabuild.com/bloodheroui/agent-files/SKILL.md) have stable plain-text URLs.
