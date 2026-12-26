# Release performance

[Recorded samples](evidence/measurements.json.gz) · [Verification script](../scripts/verify_measurements.py) · [Interactive charts](https://porabuild.com/bloodheroui/docs/getting-started/performance)

Blood 0.0.23. All times are measured. Values apply to the named host, fixture and build. A virtual display does not establish a physical refresh rate.

## Frame budgets

Each summary pools the active frames across all eight workloads. Values are in milliseconds. The final column counts every frame whose CPU plus presentation time exceeded 1000 / Hz. The JSON lists the index and duration of each overrun.

| Host | Hz | Active | CPU p50 | p95 | p99 | Max | Combined p50 | p95 | p99 | Max | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| macOS | 60 | 1281 | 0.0454 | 0.1608 | 0.2445 | 0.6187 | 0.4003 | 0.8160 | 1.4209 | 6.8977 | 0 |
| macOS | 120 | 2444 | 0.0350 | 0.1395 | 0.2039 | 0.6480 | 0.3437 | 0.7275 | 1.1040 | 5.7133 | 0 |
| Windows x64 | 60 | 1281 | 0.0910 | 0.3145 | 0.4763 | 2.1595 | 1.8637 | 5.4964 | 6.0468 | 7.7845 | 0 |
| Windows x64 | 120 | 2444 | 0.0742 | 0.2903 | 0.3971 | 0.8625 | 1.6185 | 5.3470 | 5.5748 | 7.6363 | 0 |
| Ubuntu ARM64 | 60 | 1281 | 0.0520 | 0.1866 | 0.2537 | 0.5532 | 1.2677 | 3.8999 | 4.1157 | 5.8647 | 0 |
| Ubuntu ARM64 | 120 | 2444 | 0.0395 | 0.1733 | 0.2407 | 0.5450 | 1.2312 | 3.9130 | 4.1931 | 6.0841 | 0 |

## Method

Each list has 50, 200 or 1,000 selected model rows and a 10-row viewport. The editable controls match a precompiled café query against accented labels. Each sample forces invalidation after two warm passes. The hostless frames use deterministic outline text. Blood bench reports per-iteration time and allocation counts from 11 samples. The separate 11-run heap profile includes loading the rows, building the model, warming, redrawing and cleanup. RSS is in MiB. Peak heap is the profiler high-water mark.

On Windows, Blood 0.0.23 reports no live-heap table. An independent build counts the requested sizes of every malloc and aligned malloc from the emitted Blood IR and their matching frees. Peak heap includes slab backing allocations. At exit, exactly one process-lifetime argument cache remains. The diagnostic checks its size using the UTF-8 argument lengths, 16 bytes per span, 16 header bytes and eight guard bytes. RSS comes from the uninstrumented process. The Windows counter has a different boundary from the POSIX live-buffer profiler.

Each motion run replays timestamped inputs for three seconds on a native GPU surface after two warm presentations. CPU includes event routing, scene layout, animation and encoding. Present is the entire present_offscreen call, including any synchronous completion wait. Only active samples enter the distributions. Readback includes blocking pixel transfer and conversion from BGRA to RGBA. PNG encoding and frame digests are outside the measured interval.

A separate instrumented pass measures native submission and completion. Metal reports encode and commit followed by a command-buffer completion wait. The D3D12 wait ends when the signaled fence completes. Linux measures the blocking wgpu-native device poll after queue submission. The replay must have the same active frames as its uninstrumented counterpart. These waits are already included in the elapsed presentation time.

Each budget is 1000 / Hz ms. Misses are counts over that threshold. Percentiles use the nearest-rank convention. The companion [JSON](performance.json) contains all percentiles, idle counts, per-process setup allocations and the 11-process direct versus memoized comparisons. [Reproduction steps](../.claude/skills/performance/SKILL.md) and [input scripts](../scripts/workloads) are included.

## macOS · Metal · Apple Silicon

### Picker redraws

| Control | Rows | Median µs | Min–max µs | Allocs/iter | Peak heap MiB | Peak RSS MiB | Exit live B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ListBox | 50 | 15.590 | 15.181–16.773 | 0 | 3.79 | 10.59 | 0 |
| ListBox | 200 | 14.051 | 13.649–15.611 | 0 | 3.84 | 10.72 | 0 |
| ListBox | 1000 | 14.290 | 13.945–14.494 | 0 | 4.09 | 11.02 | 0 |
| Table | 50 | 21.557 | 20.798–24.837 | 0 | 3.77 | 10.47 | 0 |
| Table | 200 | 21.621 | 19.369–24.855 | 0 | 3.82 | 10.55 | 0 |
| Table | 1000 | 21.002 | 20.267–23.243 | 0 | 4.07 | 10.83 | 0 |
| Select | 50 | 22.950 | 20.748–25.554 | 0 | 3.80 | 10.70 | 0 |
| Select | 200 | 22.721 | 21.443–25.314 | 0 | 3.85 | 10.80 | 0 |
| Select | 1000 | 21.893 | 21.199–24.346 | 0 | 4.11 | 11.11 | 0 |
| Autocomplete | 50 | 20.292 | 19.561–32.501 | 0 | 3.80 | 10.78 | 0 |
| Autocomplete | 200 | 19.940 | 19.594–27.294 | 0 | 3.85 | 10.91 | 0 |
| Autocomplete | 1000 | 19.985 | 19.581–25.126 | 0 | 4.11 | 11.17 | 0 |
| ComboBox | 50 | 20.045 | 19.439–20.668 | 0 | 3.80 | 10.78 | 0 |
| ComboBox | 200 | 19.737 | 19.441–26.479 | 0 | 3.85 | 10.89 | 0 |
| ComboBox | 1000 | 20.788 | 19.402–23.822 | 0 | 4.10 | 11.16 | 0 |
| CommandPalette | 50 | 17.857 | 17.721–19.126 | 0 | 3.79 | 10.72 | 0 |
| CommandPalette | 200 | 17.950 | 17.790–19.325 | 0 | 3.85 | 10.83 | 0 |
| CommandPalette | 1000 | 18.378 | 17.813–19.930 | 0 | 4.10 | 11.11 | 0 |

### 60 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 174 | 0.1480 | 0.2470 | 0.2915 | 0.2924 | 1.1478 | 1.3208 | 0.0360 | 0.4820 | 0.6421 | 0 | 0 |
| Switch | 172 | 0.0097 | 0.0190 | 0.0398 | 0.0426 | 0.2503 | 0.2682 | 0.0170 | 0.2380 | 0.1982 | 0 | 0 |
| Tabs | 172 | 0.0094 | 0.0225 | 0.0496 | 0.0992 | 0.3379 | 0.3520 | 0.0150 | 0.2320 | 0.1802 | 0 | 0 |
| Overlays | 175 | 0.0986 | 0.1500 | 0.2704 | 0.6187 | 0.9700 | 1.0940 | 0.0470 | 0.5870 | 1.0634 | 0 | 0 |
| Accordion | 180 | 0.0105 | 0.0225 | 0.1268 | 0.1640 | 0.4486 | 0.4624 | 0.0200 | 0.4280 | 0.2164 | 0 | 0 |
| ListBox · 1k | 117 | 0.0512 | 0.0835 | 0.1040 | 0.1207 | 1.0005 | 1.0739 | 0.0200 | 0.3460 | 0.3191 | 0 | 0 |
| Table · 1k | 117 | 0.0460 | 0.0736 | 0.0907 | 0.1053 | 0.4278 | 0.5121 | 0.0210 | 0.3970 | 0.3262 | 0 | 0 |
| Theme swap | 174 | 0.0505 | 0.1531 | 0.1980 | 0.2445 | 0.5044 | 0.6449 | 0.0240 | 0.5360 | 0.6868 | 0 | 0 |

CPU plus presentation exceeded the 16.667 ms budget on **0 of 1281 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 0.6576 | 1.3208 | 3.4165 | 6.8977 | 0 | 0 |
| Switch | 0.1914 | 0.2682 | 0.2974 | 0.3125 | 0 | 0 |
| Tabs | 0.1891 | 0.3520 | 0.6286 | 0.7185 | 1 | 2 |
| Overlays | 0.7106 | 1.0940 | 2.1785 | 2.9832 | 4 | 23 |
| Accordion | 0.2842 | 0.4624 | 0.8541 | 0.8645 | 1 | 1 |
| ListBox · 1k | 0.4979 | 1.0739 | 3.1466 | 4.3529 | 2 | 41 |
| Table · 1k | 0.3702 | 0.5121 | 0.5302 | 0.5534 | 2 | 41 |
| Theme swap | 0.4009 | 0.6449 | 1.0728 | 1.6770 | 0 | 0 |

### 120 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 348 | 0.1322 | 0.2101 | 0.2570 | 0.4580 | 0.7772 | 0.9092 | 0.0240 | 0.4240 | 0.6747 | 0 | 0 |
| Switch | 344 | 0.0088 | 0.0225 | 0.0517 | 0.1223 | 0.3078 | 0.3307 | 0.0110 | 0.2000 | 0.2042 | 0 | 0 |
| Tabs | 344 | 0.0087 | 0.0187 | 0.0266 | 0.0894 | 0.2374 | 0.2520 | 0.0110 | 0.2480 | 0.1842 | 0 | 0 |
| Overlays | 350 | 0.0906 | 0.1268 | 0.1861 | 0.6480 | 0.6653 | 0.8141 | 0.0440 | 0.6300 | 1.0499 | 0 | 0 |
| Accordion | 360 | 0.0082 | 0.0140 | 0.0443 | 0.1745 | 0.2858 | 0.2980 | 0.0110 | 0.2600 | 0.2121 | 0 | 0 |
| ListBox · 1k | 175 | 0.0355 | 0.0558 | 0.0788 | 0.0800 | 0.5306 | 0.5859 | 0.0170 | 0.5720 | 0.3120 | 0 | 0 |
| Table · 1k | 175 | 0.0348 | 0.0597 | 0.0708 | 0.0765 | 0.6458 | 0.6917 | 0.0170 | 0.6040 | 0.3225 | 0 | 0 |
| Theme swap | 348 | 0.0515 | 0.1420 | 0.1843 | 0.2548 | 0.3937 | 0.5300 | 0.0170 | 0.3980 | 0.7027 | 0 | 0 |

CPU plus presentation exceeded the 8.333 ms budget on **0 of 2444 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 0.5018 | 0.9092 | 1.3059 | 2.0670 | 0 | 0 |
| Switch | 0.1858 | 0.3307 | 0.4694 | 3.9620 | 0 | 0 |
| Tabs | 0.1863 | 0.2520 | 0.5175 | 0.7955 | 1 | 2 |
| Overlays | 0.6777 | 0.8141 | 1.2845 | 2.9022 | 4 | 23 |
| Accordion | 0.2115 | 0.2980 | 0.5022 | 0.8385 | 1 | 1 |
| ListBox · 1k | 0.3383 | 0.5859 | 0.7130 | 0.9947 | 1 | 1 |
| Table · 1k | 0.3458 | 0.6917 | 0.7895 | 0.8174 | 1 | 1 |
| Theme swap | 0.4039 | 0.5300 | 1.5735 | 5.7133 | 0 | 0 |

## Windows x64 · D3D12 · WARP · x64 on ARM64 · SwiftVM

### Picker redraws

| Control | Rows | Median µs | Min–max µs | Allocs/iter | Peak heap MiB | Peak RSS MiB | Exit live B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ListBox | 50 | 30.394 | 30.044–31.226 | 0 | 3.79 | 19.72 | 148 |
| ListBox | 200 | 30.401 | 30.119–30.905 | 0 | 3.84 | 19.05 | 149 |
| ListBox | 1000 | 30.990 | 30.527–32.356 | 0 | 4.09 | 19.59 | 150 |
| Table | 50 | 43.852 | 42.828–44.573 | 0 | 3.77 | 19.33 | 146 |
| Table | 200 | 42.110 | 41.101–42.816 | 0 | 3.82 | 19.02 | 147 |
| Table | 1000 | 41.897 | 41.490–42.430 | 0 | 4.07 | 19.54 | 148 |
| Select | 50 | 42.364 | 42.052–43.049 | 0 | 3.80 | 20.00 | 147 |
| Select | 200 | 42.874 | 42.386–45.178 | 0 | 3.85 | 19.15 | 148 |
| Select | 1000 | 42.815 | 42.302–43.492 | 0 | 4.10 | 19.85 | 149 |
| Autocomplete | 50 | 45.659 | 45.042–46.723 | 0 | 3.80 | 20.01 | 153 |
| Autocomplete | 200 | 45.829 | 45.021–46.725 | 0 | 3.85 | 19.29 | 154 |
| Autocomplete | 1000 | 44.445 | 43.339–45.667 | 0 | 4.11 | 19.96 | 155 |
| ComboBox | 50 | 46.467 | 44.769–49.521 | 0 | 3.80 | 19.40 | 149 |
| ComboBox | 200 | 44.785 | 43.874–45.981 | 0 | 3.85 | 19.22 | 150 |
| ComboBox | 1000 | 45.365 | 44.889–47.028 | 0 | 4.11 | 19.93 | 151 |
| CommandPalette | 50 | 38.952 | 38.162–40.163 | 0 | 3.79 | 19.80 | 155 |
| CommandPalette | 200 | 41.274 | 40.153–42.839 | 0 | 3.85 | 19.27 | 156 |
| CommandPalette | 1000 | 43.292 | 41.569–45.356 | 0 | 4.10 | 19.92 | 157 |

### 60 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 174 | 0.2867 | 0.4516 | 0.7386 | 2.1595 | 3.1229 | 3.5727 | 0.1530 | 2.9460 | 1.0937 | 0 | 0 |
| Switch | 172 | 0.0220 | 0.0365 | 0.0700 | 0.1187 | 0.3718 | 0.4037 | 0.0430 | 0.3330 | 0.4004 | 0 | 0 |
| Tabs | 172 | 0.0221 | 0.0484 | 0.3596 | 1.1177 | 0.7025 | 0.7407 | 0.0400 | 0.6150 | 0.4057 | 0 | 0 |
| Overlays | 175 | 0.2037 | 0.3431 | 0.8417 | 0.9019 | 5.4734 | 5.6880 | 0.1450 | 5.1660 | 1.1166 | 0 | 0 |
| Accordion | 180 | 0.0215 | 0.0593 | 0.2213 | 0.4691 | 1.4127 | 1.4374 | 0.0590 | 1.3460 | 0.4070 | 0 | 0 |
| ListBox · 1k | 117 | 0.1006 | 0.1858 | 0.5341 | 1.8567 | 3.8554 | 4.0769 | 0.0730 | 3.6950 | 0.5583 | 0 | 0 |
| Table · 1k | 117 | 0.1118 | 0.1519 | 0.1726 | 0.2215 | 3.9126 | 4.0039 | 0.0720 | 3.6890 | 0.5473 | 0 | 0 |
| Theme swap | 174 | 0.0977 | 0.3612 | 0.4160 | 0.4389 | 5.7431 | 6.0545 | 0.2180 | 5.4810 | 1.1219 | 0 | 0 |

CPU plus presentation exceeded the 16.667 ms budget on **0 of 1281 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 1.8595 | 3.5727 | 3.8615 | 3.9323 | 0 | 0 |
| Switch | 0.3575 | 0.4037 | 0.4387 | 0.4477 | 0 | 0 |
| Tabs | 0.5866 | 0.7407 | 1.1282 | 1.5017 | 1 | 2 |
| Overlays | 4.1950 | 5.6880 | 6.0635 | 7.3485 | 4 | 23 |
| Accordion | 1.0728 | 1.4374 | 1.5027 | 1.5316 | 1 | 1 |
| ListBox · 1k | 3.6689 | 4.0769 | 4.6155 | 6.1225 | 2 | 41 |
| Table · 1k | 3.5502 | 4.0039 | 4.1939 | 4.6186 | 2 | 41 |
| Theme swap | 4.8063 | 6.0545 | 7.6847 | 7.7845 | 0 | 0 |

### 120 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 348 | 0.2771 | 0.4010 | 0.4615 | 0.6356 | 1.7917 | 2.1071 | 0.1460 | 1.6270 | 1.0830 | 0 | 0 |
| Switch | 344 | 0.0203 | 0.0300 | 0.0445 | 0.1273 | 0.3785 | 0.4040 | 0.0400 | 0.3280 | 0.4016 | 0 | 0 |
| Tabs | 344 | 0.0205 | 0.0428 | 0.0848 | 0.8625 | 0.6087 | 0.6666 | 0.0400 | 0.5950 | 0.4055 | 0 | 0 |
| Overlays | 350 | 0.1869 | 0.2664 | 0.3847 | 0.5720 | 5.0631 | 5.2803 | 0.1350 | 5.0220 | 1.1109 | 0 | 0 |
| Accordion | 360 | 0.0208 | 0.0300 | 0.0986 | 0.2623 | 1.3989 | 1.4183 | 0.0540 | 1.3270 | 0.4072 | 0 | 0 |
| ListBox · 1k | 175 | 0.0742 | 0.1202 | 0.1520 | 0.1782 | 3.7345 | 3.8001 | 0.0610 | 3.6140 | 0.5581 | 0 | 0 |
| Table · 1k | 175 | 0.0841 | 0.1246 | 0.1685 | 0.1868 | 3.7665 | 3.8605 | 0.0580 | 3.7860 | 0.5529 | 0 | 0 |
| Theme swap | 348 | 0.0948 | 0.2832 | 0.3885 | 0.4351 | 5.4791 | 5.6339 | 0.2030 | 5.3370 | 1.1212 | 0 | 0 |

CPU plus presentation exceeded the 8.333 ms budget on **0 of 2444 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 1.8467 | 2.1071 | 3.7570 | 3.8321 | 0 | 0 |
| Switch | 0.3586 | 0.4040 | 0.4191 | 0.4359 | 0 | 0 |
| Tabs | 0.5780 | 0.6666 | 0.7710 | 1.2425 | 1 | 2 |
| Overlays | 4.1532 | 5.2803 | 5.4979 | 6.5625 | 4 | 23 |
| Accordion | 1.0380 | 1.4183 | 1.4929 | 1.6067 | 1 | 1 |
| ListBox · 1k | 3.6052 | 3.8001 | 4.0870 | 4.1631 | 1 | 1 |
| Table · 1k | 3.5122 | 3.8605 | 4.3757 | 4.5170 | 1 | 1 |
| Theme swap | 4.7081 | 5.6339 | 7.5201 | 7.6363 | 0 | 0 |

### Renderer comparison at 120 Hz

CPU plus presentation time in ms at unchanged logical size and scale.

| Workload | Stock p95 | Release p95 | Stock misses | Release misses |
| --- | ---: | ---: | ---: | ---: |
| Buttons | 30.8099 | 2.1071 | 348 | 0 |
| Switch | 4.2362 | 0.4040 | 0 | 0 |
| Tabs | 4.4588 | 0.6666 | 0 | 0 |
| Overlays | 46.9346 | 5.2803 | 350 | 0 |
| Accordion | 6.7639 | 1.4183 | 0 | 0 |
| ListBox · 1k | 20.7251 | 3.8001 | 175 | 0 |
| Table · 1k | 21.5107 | 3.8605 | 175 | 0 |
| Theme swap | 28.1993 | 5.6339 | 348 | 0 |

## Ubuntu ARM64 · Vulkan · llvmpipe · SwiftVM

### Picker redraws

| Control | Rows | Median µs | Min–max µs | Allocs/iter | Peak heap MiB | Peak RSS MiB | Exit live B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ListBox | 50 | 14.377 | 14.156–14.676 | 0 | 3.78 | 7.62 | 0 |
| ListBox | 200 | 14.344 | 13.834–14.498 | 0 | 3.83 | 7.75 | 0 |
| ListBox | 1000 | 14.357 | 13.895–14.466 | 0 | 4.09 | 8.00 | 0 |
| Table | 50 | 19.349 | 18.920–19.544 | 0 | 3.76 | 7.62 | 0 |
| Table | 200 | 19.273 | 19.166–19.745 | 0 | 3.81 | 7.62 | 0 |
| Table | 1000 | 19.096 | 18.604–19.463 | 0 | 4.07 | 7.88 | 0 |
| Select | 50 | 20.860 | 20.715–21.084 | 0 | 3.80 | 7.62 | 0 |
| Select | 200 | 20.903 | 19.914–21.180 | 0 | 3.85 | 7.75 | 0 |
| Select | 1000 | 20.888 | 20.440–21.228 | 0 | 4.10 | 8.00 | 0 |
| Autocomplete | 50 | 20.427 | 20.202–20.599 | 0 | 3.80 | 7.62 | 0 |
| Autocomplete | 200 | 20.647 | 20.329–21.015 | 0 | 3.85 | 7.75 | 0 |
| Autocomplete | 1000 | 20.187 | 19.827–20.473 | 0 | 4.10 | 8.00 | 0 |
| ComboBox | 50 | 21.265 | 20.415–21.601 | 0 | 3.80 | 7.62 | 0 |
| ComboBox | 200 | 20.186 | 19.972–20.802 | 0 | 3.85 | 7.75 | 0 |
| ComboBox | 1000 | 20.422 | 20.328–20.791 | 0 | 4.10 | 8.00 | 0 |
| CommandPalette | 50 | 18.846 | 18.535–19.050 | 0 | 3.79 | 7.62 | 0 |
| CommandPalette | 200 | 18.836 | 18.462–19.002 | 0 | 3.84 | 7.75 | 0 |
| CommandPalette | 1000 | 19.230 | 18.765–19.331 | 0 | 4.10 | 8.00 | 0 |

### 60 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 174 | 0.1659 | 0.2635 | 0.2871 | 0.3204 | 2.2268 | 2.4230 | 0.0420 | 2.1520 | 0.5321 | 0 | 0 |
| Switch | 172 | 0.0122 | 0.0214 | 0.0296 | 0.0351 | 0.3108 | 0.3215 | 0.0220 | 0.2820 | 0.2144 | 0 | 0 |
| Tabs | 172 | 0.0114 | 0.0240 | 0.0352 | 0.0580 | 0.3445 | 0.3611 | 0.0220 | 0.3480 | 0.2101 | 0 | 0 |
| Overlays | 175 | 0.1205 | 0.1782 | 0.2673 | 0.5532 | 4.1325 | 4.2695 | 0.0360 | 4.1510 | 0.5262 | 0 | 0 |
| Accordion | 180 | 0.0110 | 0.0299 | 0.0963 | 0.1168 | 0.5750 | 0.5922 | 0.0250 | 0.5420 | 0.2124 | 0 | 0 |
| ListBox · 1k | 117 | 0.0545 | 0.0744 | 0.0929 | 0.0930 | 1.2743 | 1.3407 | 0.0290 | 1.2280 | 0.2681 | 0 | 0 |
| Table · 1k | 117 | 0.0520 | 0.0707 | 0.0992 | 0.0994 | 1.3089 | 1.3617 | 0.0290 | 1.2840 | 0.2715 | 0 | 0 |
| Theme swap | 174 | 0.0643 | 0.1940 | 0.2259 | 0.2420 | 2.2263 | 2.3405 | 0.0360 | 2.1450 | 0.5302 | 0 | 0 |

CPU plus presentation exceeded the 16.667 ms budget on **0 of 1281 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 2.2723 | 2.4230 | 2.5349 | 2.5353 | 0 | 0 |
| Switch | 0.2841 | 0.3215 | 0.3496 | 0.3520 | 0 | 0 |
| Tabs | 0.3181 | 0.3611 | 0.4395 | 0.5448 | 1 | 2 |
| Overlays | 3.5522 | 4.2695 | 5.5757 | 5.8647 | 3 | 16 |
| Accordion | 0.5460 | 0.5922 | 0.6733 | 0.6762 | 0 | 0 |
| ListBox · 1k | 1.2660 | 1.3407 | 1.3882 | 1.4060 | 1 | 40 |
| Table · 1k | 1.2696 | 1.3617 | 1.3956 | 1.4019 | 1 | 40 |
| Theme swap | 2.1331 | 2.3405 | 2.5120 | 2.5157 | 0 | 0 |

### 120 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 348 | 0.1649 | 0.2422 | 0.2713 | 0.3127 | 2.2055 | 2.4082 | 0.0370 | 2.1580 | 0.5307 | 0 | 0 |
| Switch | 344 | 0.0115 | 0.0190 | 0.0238 | 0.0391 | 0.2950 | 0.3093 | 0.0170 | 0.2810 | 0.2043 | 0 | 0 |
| Tabs | 344 | 0.0111 | 0.0226 | 0.0306 | 0.0618 | 0.3436 | 0.3550 | 0.0190 | 0.3260 | 0.2130 | 0 | 0 |
| Overlays | 350 | 0.1223 | 0.1706 | 0.2437 | 0.5450 | 4.1379 | 4.2673 | 0.0420 | 4.0960 | 0.5621 | 0 | 0 |
| Accordion | 360 | 0.0102 | 0.0167 | 0.0533 | 0.1206 | 0.5626 | 0.5791 | 0.0240 | 0.5400 | 0.2071 | 0 | 0 |
| ListBox · 1k | 175 | 0.0390 | 0.0558 | 0.0685 | 0.0717 | 1.2441 | 1.2955 | 0.0240 | 1.2110 | 0.2666 | 0 | 0 |
| Table · 1k | 175 | 0.0394 | 0.0562 | 0.0750 | 0.0754 | 1.2744 | 1.3208 | 0.0220 | 1.2400 | 0.2581 | 0 | 0 |
| Theme swap | 348 | 0.0645 | 0.1680 | 0.2137 | 0.2341 | 2.2146 | 2.3400 | 0.0380 | 2.1710 | 0.5313 | 0 | 0 |

CPU plus presentation exceeded the 8.333 ms budget on **0 of 2444 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 2.2716 | 2.4082 | 2.5121 | 2.5434 | 0 | 0 |
| Switch | 0.2733 | 0.3093 | 0.3409 | 0.3487 | 0 | 0 |
| Tabs | 0.3204 | 0.3550 | 0.3999 | 0.5463 | 1 | 2 |
| Overlays | 3.5736 | 4.2673 | 5.4236 | 6.0841 | 3 | 16 |
| Accordion | 0.5354 | 0.5791 | 0.6456 | 0.6638 | 0 | 0 |
| ListBox · 1k | 1.2225 | 1.2955 | 1.3324 | 1.3582 | 0 | 0 |
| Table · 1k | 1.2465 | 1.3208 | 1.3554 | 1.3554 | 0 | 0 |
| Theme swap | 2.0998 | 2.3400 | 2.4113 | 2.4711 | 0 | 0 |

### Renderer comparison at 120 Hz

CPU plus presentation time in ms at unchanged logical size and scale.

| Workload | Stock p95 | Release p95 | Stock misses | Release misses |
| --- | ---: | ---: | ---: | ---: |
| Buttons | 6.4922 | 2.4082 | 0 | 0 |
| Switch | 1.0069 | 0.3093 | 0 | 0 |
| Tabs | 1.0678 | 0.3550 | 0 | 0 |
| Overlays | 9.9833 | 4.2673 | 235 | 0 |
| Accordion | 1.5855 | 0.5791 | 0 | 0 |
| ListBox · 1k | 4.6797 | 1.2955 | 0 | 0 |
| Table · 1k | 4.6942 | 1.3208 | 0 | 0 |
| Theme swap | 6.2532 | 2.3400 | 0 | 0 |
