---
name: performance
description: Measure BloodHeroUI component frame time, heap traffic, retained layout, motion and release regressions.
---

# Performance measurements

Build one release target at a time after checking available memory. Use the same compiler, package lock, fixture, platform and motion scale for each sample. Keep unrelated builds and tests off the measurement host. Keep compiler and package caches outside the checkout.

## Virtual collections

Use `blood build benchmarks.main -o bench-app` followed by `python3 scripts/measure.py --bin ./bench-app --out artifacts/measure`.

1. The model loads 50, 200 or 1,000 rows. All rows are selected. Editable pickers query `cafe` against accented labels. The ten-row viewport includes a bounded overscan.
2. Warm two forced frames on `ui.Window.headless`. Every timed call invalidates the scene and projects the retained tree using deterministic outline text. Keep the node count alive through a black box. The command-line comparison interleaves eleven independent processes per mode, each with 200 redraws.
3. `blood --json bench benchmarks/rows.blood --samples 11` runs the compiler's release benchmark harness. Report median and min–max per iteration, allocations and copied buffers separately from startup.
4. `blood --json profile benchmarks.main --release --alloc --heap-live --runs 11 -- --profile table 1000` measures the whole process including the source data. Keep peak live heap, live bytes at exit, binary bytes and peak RSS. Check dropped counters and incomplete reports before interpreting results.
5. For a change comparison, interleave both binaries. Compare semantic counts, focus, selection, filtered keys and pixels. A timing delta smaller than the spread is inconclusive.

A warm budget wraps the redraw after two passes. Measure the same thread with `std.perf.heap_allocs()` and `@budget(max_heap_allocs: 0)`. Hoist reusable per-row style IDs within the current frame. The selection is indexed and the filter compiles only on query changes. Emit timeless icon paths through `canvas_static` so the memo can be replayed.

## Motion and presentation

Run `python3 scripts/frame_bench.py --gallery ./gallery-app --bench ./bench-app --out artifacts/motion`. The clock uses absolute integer nanoseconds at 60 and 120 Hz. The trace separates input plus scene CPU time, native submission wall time, the host's reported time, observed fence wait and blocking pixel readback. Missing fence observations stay null. Scheduled idle samples never count as delivered frames. A replay measures budget headroom on the selected backend. A physical refresh-rate claim additionally requires display telemetry.

Use `python3 scripts/record_parity_videos.py --bin ./gallery-app --out artifacts/clips` and inspect all four strip columns. Check z-order, pointer capture, retained label clipping and terminal rest. Compare snapshots with `scripts/pixel_parity.py`. Run `python3 scripts/test_hot_paths.py` before publishing. Only main may save workflow caches.

## Release backends and completion waits

Build stock and release applications from one checkout. Use separate output paths outside the source tree. The optimized Linux and Windows builds verify the compiler’s IR manifest and use a temporary copy of the native code. Run the following commands with the platform environment in [platform setup](../../../docs/platforms.md).

On Linux, install Cargo with Rust 1.89+, `wayland-scanner` and `wayland-protocols` for the release host. Report whether `BLOODHERO_ACCESSKIT_TARGET` contained compiled dependencies before timing. A first build compiles a static AT-SPI bridge. The headless benchmark does not open D-Bus connections. Test the live host separately with `scripts/linux/accessibility_smoke.py`.

```sh
python3 scripts/build_release.py gallery.main --stock ../stock-gallery -o ../gallery-app
python3 scripts/build_release.py benchmarks.main --stock ../stock-bench -o ../bench-app
python3 scripts/frame_bench.py --gallery ../stock-gallery --bench ../stock-bench --out artifacts/stock
python3 scripts/frame_bench.py --gallery ../gallery-app --bench ../bench-app --out artifacts/motion --gpu-trace --gate
python3 scripts/compare_replays.py --reference ../stock-gallery --reference-bench ../stock-bench --candidate ../gallery-app --candidate-bench ../bench-app --out artifacts/equivalence --stills
```

Append `.exe` on Windows. Set `LP_NUM_THREADS` identically in both Linux runs when comparing the Mesa software device. Every timed program gets two warm presentations at the initial clock. Trace each frequency separately. Both versions use the same physical viewport, backing scale and input timestamps. Save the raw data. Reject a comparison if the active bit, image digest, number of nodes, accessibility count or next-frame request differs at any timestamp.

On Windows, compare separate application processes after priming the shared DirectWrite font service. `compare_replays.py` preserves both startup samples and a full initial stock replay. It verifies a second pair of starting images and compares the cold and warm stock lifecycle before comparing the two binaries. A cold glyph raster can differ by a few alpha values across otherwise identical process launches. See the [reversed launch-order measurements](../../../docs/verification.md#directwrite-startup-and-pixel-equality). Keep the exact RGBA check for every frame.

The uninstrumented pass times CPU and the complete presentation call. A second pass collects waits from inside the host because offscreen rendering synchronizes before the fence-ticket query. Metal’s trace interval is two. The pair’s p50 and maximum give its exact two observations. Ignore the first pair for warmup. Windows times the native D3D12 fence signal and wait in the same process, and Linux times the blocking wgpu-native device poll. These counters are buffered until exit. A host wait is not a GPU execution timestamp. Report CPU misses separately from combined misses, including the worst observed frame.

On Linux software Vulkan, `cleared` counts full-viewport quads replaced by the render pass clear. `flat` counts remaining pixel-aligned rectangles sent through the simple pipeline. Hardware adapters keep their normal batching. To compare a renderer change, use `python3 scripts/compare_renderers.py --case overlays --before ../before --after ../after --runs 11 --out artifacts/comparison`. Check the distributions, cold mounts and exact pixel replays separately.

The strict `--gate` checks every active CPU plus presentation sample against `1,000 / Hz` milliseconds before rounding. It preserves the timing files before returning a failure. Use `--summarize --gpu-trace --gate` on an existing capture to repeat validation without rerunning the benchmark. Report the exact misses, including outliers. Cold entry and message dispatch can grow renderer storage. Their costs remain in the full replay. The allocation tests separately force draws while the controls are already animating.

Collect each host's `motion` and `measure` directories under `macos`, `windows` and `linux`. For optimized builds also include `stock`. Run `python3 scripts/performance_report.py ROOT --complete` to verify all 48 workload traces and generate the reports. This pools individual active frames for each rate and preserves the per-workload distributions.

After measuring all three platforms, run `python3 scripts/verify_measurements.py --archive ROOT`. This records the frame times, native completion distributions, release benchmark batches and direct-versus-memoized redraws. It omits paths, typed text and semantic strings. Run `python3 scripts/verify_measurements.py` with no arguments to recompute the published summaries from the checked-in archive on any host.

## Windows live heap

On Blood 0.0.23, the native CLI explicitly reports that allocation-dump file descriptors are POSIX-only. Run the standard profile on Windows too. Supply an additional measurement binary for Windows using the same benchmark entry point.

```powershell
blood build benchmarks.main --release --emit ir -o ..\heap-ir
python scripts/windows/native.py --ir ..\heap-ir -o ..\heap-meter.exe
python scripts/measure.py --bin ..\stock-bench.exe --out ..\measure --windows-counter ..\heap-meter.exe
```

The counter sees the host requests from the emitted Blood IR, including slabs. It keeps a fixed-capacity pointer-to-size table and fails on an unknown allocation boundary, missed free, overflow or unexpected retained bytes. The UTF-8 argument cache lives until process exit. Its expected byte count follows `std/rt/args.blood`. Verify the node checksum against the regular binary before accepting any sample. Use the uninstrumented process for RSS and speed.
