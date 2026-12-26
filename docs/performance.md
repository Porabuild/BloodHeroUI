# Release performance

[Recorded samples](evidence/measurements.json.gz) · [Verification script](../scripts/verify_measurements.py) · [Interactive charts](https://porabuild.com/bloodheroui/docs/getting-started/performance)

Blood 0.0.23. All times are measured. Values apply to the named host, fixture and build. A virtual display does not establish a physical refresh rate.

## Frame budgets

Each summary pools the active frames across all eight workloads. Values are in milliseconds. The final column counts every frame whose CPU plus presentation time exceeded 1000 / Hz. The JSON lists the index and duration of each overrun.

| Host | Hz | Active | CPU p50 | p95 | p99 | Max | Combined p50 | p95 | p99 | Max | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| macOS | 60 | 1281 | 0.0444 | 0.1619 | 0.2152 | 0.6699 | 0.4076 | 0.9025 | 1.6446 | 5.2767 | 0 |
| macOS | 120 | 2444 | 0.0357 | 0.1350 | 0.1963 | 0.6885 | 0.3419 | 0.7303 | 1.2045 | 5.0977 | 0 |
| Windows x64 | 60 | 1281 | 0.0923 | 0.3259 | 0.4930 | 2.2562 | 1.9102 | 5.6314 | 6.1552 | 8.0520 | 0 |
| Windows x64 | 120 | 2444 | 0.0758 | 0.2920 | 0.4006 | 0.8390 | 1.6228 | 5.5949 | 5.7881 | 7.9337 | 0 |
| Ubuntu ARM64 | 60 | 1281 | 0.0512 | 0.1920 | 0.2511 | 0.5231 | 1.9348 | 4.8591 | 5.2842 | 6.5249 | 0 |
| Ubuntu ARM64 | 120 | 2444 | 0.0433 | 0.1752 | 0.2365 | 0.6208 | 1.9899 | 5.1820 | 5.4830 | 6.7853 | 0 |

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
| ListBox | 50 | 14.199 | 13.888–14.471 | 0 | 3.79 | 10.53 | 0 |
| ListBox | 200 | 14.034 | 13.935–14.156 | 0 | 3.84 | 10.64 | 0 |
| ListBox | 1000 | 14.021 | 13.877–14.200 | 0 | 4.10 | 10.94 | 0 |
| Table | 50 | 19.262 | 18.928–19.811 | 0 | 3.77 | 10.39 | 0 |
| Table | 200 | 19.339 | 19.083–19.638 | 0 | 3.82 | 10.48 | 0 |
| Table | 1000 | 19.302 | 19.026–19.819 | 0 | 4.07 | 10.80 | 0 |
| Select | 50 | 20.029 | 19.609–20.587 | 0 | 3.80 | 10.64 | 0 |
| Select | 200 | 20.060 | 19.813–20.555 | 0 | 3.85 | 10.73 | 0 |
| Select | 1000 | 19.980 | 19.600–20.973 | 0 | 4.11 | 11.03 | 0 |
| Autocomplete | 50 | 20.064 | 19.740–20.772 | 0 | 3.80 | 10.73 | 0 |
| Autocomplete | 200 | 20.862 | 20.292–22.666 | 0 | 3.85 | 10.86 | 0 |
| Autocomplete | 1000 | 20.446 | 19.672–20.814 | 0 | 4.11 | 11.11 | 0 |
| ComboBox | 50 | 19.897 | 19.764–20.221 | 0 | 3.80 | 10.72 | 0 |
| ComboBox | 200 | 19.876 | 19.744–20.099 | 0 | 3.85 | 10.86 | 0 |
| ComboBox | 1000 | 19.780 | 19.588–20.037 | 0 | 4.11 | 11.11 | 0 |
| CommandPalette | 50 | 17.556 | 17.449–17.754 | 0 | 3.80 | 10.69 | 0 |
| CommandPalette | 200 | 17.463 | 17.308–17.643 | 0 | 3.85 | 10.78 | 0 |
| CommandPalette | 1000 | 17.748 | 17.607–17.929 | 0 | 4.10 | 11.06 | 0 |

### 60 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 174 | 0.1351 | 0.2255 | 0.2935 | 0.3067 | 1.1007 | 1.2864 | 0.0280 | 0.3820 | 0.7028 | 0 | 0 |
| Switch | 172 | 0.0100 | 0.0190 | 0.0297 | 0.0327 | 0.3318 | 0.3466 | 0.0130 | 0.3160 | 0.1897 | 0 | 0 |
| Tabs | 172 | 0.0104 | 0.0255 | 0.0560 | 0.0839 | 0.3461 | 0.3643 | 0.0130 | 0.3280 | 0.1924 | 0 | 0 |
| Overlays | 175 | 0.0950 | 0.1669 | 0.2297 | 0.6699 | 0.9897 | 1.1547 | 0.0480 | 0.7340 | 1.1209 | 0 | 0 |
| Accordion | 180 | 0.0088 | 0.0244 | 0.1140 | 0.1590 | 0.4444 | 0.4637 | 0.0120 | 0.3230 | 0.2160 | 0 | 0 |
| ListBox · 1k | 117 | 0.0518 | 0.0801 | 0.0949 | 0.1016 | 0.9032 | 0.9798 | 0.0200 | 0.3450 | 0.3177 | 0 | 0 |
| Table · 1k | 117 | 0.0450 | 0.0734 | 0.0960 | 0.1078 | 0.4214 | 0.4945 | 0.0160 | 0.3860 | 0.3266 | 0 | 0 |
| Theme swap | 174 | 0.0505 | 0.1566 | 0.1840 | 0.2152 | 0.5068 | 0.6744 | 0.0230 | 0.5170 | 0.7190 | 0 | 0 |

CPU plus presentation exceeded the 16.667 ms budget on **0 of 1281 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 0.5151 | 1.2864 | 1.8190 | 2.9142 | 0 | 0 |
| Switch | 0.1893 | 0.3466 | 0.3703 | 0.3711 | 0 | 0 |
| Tabs | 0.1925 | 0.3643 | 0.6300 | 0.9703 | 1 | 2 |
| Overlays | 0.7027 | 1.1547 | 2.4484 | 5.2767 | 4 | 23 |
| Accordion | 0.2163 | 0.4637 | 0.7275 | 1.0975 | 1 | 1 |
| ListBox · 1k | 0.8782 | 0.9798 | 1.0580 | 5.0598 | 2 | 41 |
| Table · 1k | 0.3759 | 0.4945 | 0.5690 | 1.8678 | 2 | 41 |
| Theme swap | 0.4134 | 0.6744 | 1.5294 | 2.4832 | 0 | 0 |

### 120 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 348 | 0.1301 | 0.2037 | 0.2250 | 0.2901 | 0.6749 | 0.8857 | 0.0230 | 0.4110 | 0.6625 | 0 | 0 |
| Switch | 344 | 0.0086 | 0.0151 | 0.0222 | 0.0378 | 0.3102 | 0.3227 | 0.0100 | 0.2810 | 0.1829 | 0 | 0 |
| Tabs | 344 | 0.0083 | 0.0199 | 0.0307 | 0.0890 | 0.2273 | 0.2385 | 0.0110 | 0.2130 | 0.1914 | 0 | 0 |
| Overlays | 350 | 0.0893 | 0.1267 | 0.1844 | 0.6885 | 0.7460 | 0.8849 | 0.0440 | 0.7090 | 1.0170 | 0 | 0 |
| Accordion | 360 | 0.0081 | 0.0137 | 0.0470 | 0.1711 | 0.2985 | 0.3186 | 0.0110 | 0.3090 | 0.2137 | 0 | 0 |
| ListBox · 1k | 175 | 0.0358 | 0.0560 | 0.0686 | 0.0783 | 0.6443 | 0.6995 | 0.0170 | 0.5820 | 0.3159 | 0 | 0 |
| Table · 1k | 175 | 0.0366 | 0.0575 | 0.0738 | 0.0754 | 0.8784 | 0.9305 | 0.0180 | 0.6830 | 0.3259 | 0 | 0 |
| Theme swap | 348 | 0.0500 | 0.1452 | 0.1809 | 0.2347 | 0.3905 | 0.5179 | 0.0180 | 0.3980 | 0.6713 | 0 | 0 |

CPU plus presentation exceeded the 8.333 ms budget on **0 of 2444 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 0.4967 | 0.8857 | 1.2519 | 2.0274 | 0 | 0 |
| Switch | 0.1830 | 0.3227 | 0.6120 | 1.2406 | 0 | 0 |
| Tabs | 0.1851 | 0.2385 | 0.6831 | 5.0977 | 1 | 2 |
| Overlays | 0.6686 | 0.8849 | 2.7805 | 4.1256 | 4 | 23 |
| Accordion | 0.2109 | 0.3186 | 0.7492 | 1.1129 | 1 | 1 |
| ListBox · 1k | 0.3348 | 0.6995 | 0.8912 | 0.9022 | 1 | 1 |
| Table · 1k | 0.3438 | 0.9305 | 0.9450 | 1.2572 | 1 | 1 |
| Theme swap | 0.4027 | 0.5179 | 1.1192 | 2.0067 | 0 | 0 |

## Windows x64 · D3D12 · WARP · x64 on ARM64 · SwiftVM

### Picker redraws

| Control | Rows | Median µs | Min–max µs | Allocs/iter | Peak heap MiB | Peak RSS MiB | Exit live B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ListBox | 50 | 30.642 | 30.507–33.558 | 0 | 3.79 | 19.72 | 162 |
| ListBox | 200 | 30.953 | 29.803–36.124 | 0 | 3.84 | 19.08 | 163 |
| ListBox | 1000 | 48.857 | 30.850–93.081 | 0 | 4.09 | 19.62 | 164 |
| Table | 50 | 40.957 | 40.686–41.623 | 0 | 3.77 | 19.25 | 160 |
| Table | 200 | 41.067 | 40.883–41.907 | 0 | 3.82 | 19.06 | 161 |
| Table | 1000 | 40.938 | 40.751–41.565 | 0 | 4.07 | 19.57 | 162 |
| Select | 50 | 42.407 | 42.081–44.159 | 0 | 3.80 | 20.02 | 161 |
| Select | 200 | 42.266 | 42.027–56.298 | 0 | 3.85 | 19.23 | 162 |
| Select | 1000 | 42.957 | 42.912–45.435 | 0 | 4.10 | 19.87 | 163 |
| Autocomplete | 50 | 42.635 | 42.111–44.608 | 0 | 3.80 | 20.05 | 167 |
| Autocomplete | 200 | 42.277 | 41.797–43.696 | 0 | 3.85 | 19.30 | 168 |
| Autocomplete | 1000 | 43.293 | 42.256–45.753 | 0 | 4.11 | 19.93 | 169 |
| ComboBox | 50 | 45.324 | 44.026–50.054 | 0 | 3.80 | 19.45 | 163 |
| ComboBox | 200 | 41.170 | 40.145–42.543 | 0 | 3.85 | 19.26 | 164 |
| ComboBox | 1000 | 42.857 | 41.787–45.507 | 0 | 4.11 | 19.94 | 165 |
| CommandPalette | 50 | 38.267 | 38.108–39.949 | 0 | 3.79 | 19.87 | 169 |
| CommandPalette | 200 | 41.077 | 38.400–49.995 | 0 | 3.85 | 19.28 | 170 |
| CommandPalette | 1000 | 38.221 | 37.971–68.699 | 0 | 4.10 | 19.93 | 171 |

### 60 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 174 | 0.2913 | 0.4448 | 0.7236 | 2.2562 | 3.1843 | 3.6504 | 0.1620 | 2.9660 | 1.1126 | 0 | 0 |
| Switch | 172 | 0.0215 | 0.0379 | 0.0742 | 0.1713 | 0.3838 | 0.4088 | 0.0400 | 0.3320 | 0.4070 | 0 | 0 |
| Tabs | 172 | 0.0234 | 0.0518 | 0.4159 | 1.1878 | 0.6677 | 0.7282 | 0.0460 | 0.6150 | 0.4087 | 0 | 0 |
| Overlays | 175 | 0.2105 | 0.3879 | 1.5251 | 2.0626 | 5.3454 | 5.5833 | 0.1420 | 5.2610 | 1.1347 | 0 | 0 |
| Accordion | 180 | 0.0253 | 0.0603 | 0.2391 | 0.4668 | 1.4299 | 1.4590 | 0.0590 | 1.3460 | 0.4145 | 0 | 0 |
| ListBox · 1k | 117 | 0.0995 | 0.1828 | 0.5247 | 1.6729 | 3.7450 | 3.8977 | 0.0670 | 3.6630 | 0.5575 | 0 | 0 |
| Table · 1k | 117 | 0.1089 | 0.1648 | 0.1930 | 0.2101 | 3.6608 | 3.7957 | 0.0610 | 3.7060 | 0.5620 | 0 | 0 |
| Theme swap | 174 | 0.1010 | 0.3652 | 0.3895 | 0.4733 | 5.9182 | 6.2687 | 0.2120 | 5.7320 | 1.1371 | 0 | 0 |

CPU plus presentation exceeded the 16.667 ms budget on **0 of 1281 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 1.9042 | 3.6504 | 3.9078 | 3.9517 | 0 | 0 |
| Switch | 0.3581 | 0.4088 | 0.4572 | 0.4616 | 0 | 0 |
| Tabs | 0.5835 | 0.7282 | 1.2546 | 1.5802 | 1 | 2 |
| Overlays | 4.1963 | 5.5833 | 6.1552 | 7.6286 | 4 | 23 |
| Accordion | 1.0833 | 1.4590 | 1.5382 | 1.5546 | 1 | 1 |
| ListBox · 1k | 3.6630 | 3.8977 | 4.1231 | 5.8294 | 2 | 41 |
| Table · 1k | 3.5490 | 3.7957 | 4.0150 | 4.0839 | 2 | 41 |
| Theme swap | 4.9485 | 6.2687 | 7.9085 | 8.0520 | 0 | 0 |

### 120 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 348 | 0.2789 | 0.4035 | 0.4816 | 0.6517 | 1.8055 | 2.1330 | 0.1590 | 1.6550 | 1.0944 | 0 | 0 |
| Switch | 344 | 0.0201 | 0.0302 | 0.0428 | 0.1310 | 0.3808 | 0.4031 | 0.0420 | 0.3380 | 0.4041 | 0 | 0 |
| Tabs | 344 | 0.0211 | 0.0452 | 0.1132 | 0.8390 | 0.6168 | 0.6603 | 0.0400 | 0.5830 | 0.4062 | 0 | 0 |
| Overlays | 350 | 0.1910 | 0.2720 | 0.4187 | 0.6465 | 5.0416 | 5.2486 | 0.1370 | 5.0310 | 1.1093 | 0 | 0 |
| Accordion | 360 | 0.0207 | 0.0318 | 0.0998 | 0.2681 | 1.3892 | 1.4115 | 0.0550 | 1.3260 | 0.4131 | 0 | 0 |
| ListBox · 1k | 175 | 0.0740 | 0.1230 | 0.1360 | 0.1513 | 3.7340 | 3.8005 | 0.0660 | 3.6380 | 0.5537 | 0 | 0 |
| Table · 1k | 175 | 0.0862 | 0.1234 | 0.1788 | 0.1855 | 3.7454 | 3.8373 | 0.0610 | 3.6660 | 0.5567 | 0 | 0 |
| Theme swap | 348 | 0.0958 | 0.2899 | 0.3904 | 0.4522 | 5.6626 | 5.8270 | 0.2290 | 5.4210 | 1.1365 | 0 | 0 |

CPU plus presentation exceeded the 8.333 ms budget on **0 of 2444 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 1.8667 | 2.1330 | 3.8003 | 3.9355 | 0 | 0 |
| Switch | 0.3732 | 0.4031 | 0.4180 | 0.4367 | 0 | 0 |
| Tabs | 0.5798 | 0.6603 | 0.8450 | 1.2223 | 1 | 2 |
| Overlays | 4.1528 | 5.2486 | 5.4307 | 6.8947 | 4 | 23 |
| Accordion | 1.0373 | 1.4115 | 1.4719 | 1.5286 | 1 | 1 |
| ListBox · 1k | 3.6249 | 3.8005 | 3.9310 | 4.6178 | 1 | 1 |
| Table · 1k | 3.5702 | 3.8373 | 4.0269 | 4.0313 | 1 | 1 |
| Theme swap | 4.8573 | 5.8270 | 7.8669 | 7.9337 | 0 | 0 |

### Renderer comparison at 120 Hz

CPU plus presentation time in ms at unchanged logical size and scale.

| Workload | Stock p95 | Release p95 | Stock misses | Release misses |
| --- | ---: | ---: | ---: | ---: |
| Buttons | 29.4653 | 2.1330 | 348 | 0 |
| Switch | 4.4497 | 0.4031 | 0 | 0 |
| Tabs | 4.5931 | 0.6603 | 0 | 0 |
| Overlays | 65.1399 | 5.2486 | 350 | 0 |
| Accordion | 6.9236 | 1.4115 | 0 | 0 |
| ListBox · 1k | 20.9415 | 3.8005 | 175 | 0 |
| Table · 1k | 21.7312 | 3.8373 | 175 | 0 |
| Theme swap | 27.3978 | 5.8270 | 348 | 0 |

## Ubuntu ARM64 · Vulkan · llvmpipe · SwiftVM

### Picker redraws

| Control | Rows | Median µs | Min–max µs | Allocs/iter | Peak heap MiB | Peak RSS MiB | Exit live B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ListBox | 50 | 14.681 | 14.406–14.764 | 0 | 3.78 | 7.62 | 0 |
| ListBox | 200 | 14.479 | 14.095–14.615 | 0 | 3.83 | 7.75 | 0 |
| ListBox | 1000 | 14.456 | 13.953–14.845 | 0 | 4.09 | 7.88 | 0 |
| Table | 50 | 19.247 | 19.001–19.558 | 0 | 3.76 | 7.62 | 0 |
| Table | 200 | 19.200 | 18.560–19.470 | 0 | 3.81 | 7.62 | 0 |
| Table | 1000 | 19.308 | 18.810–19.498 | 0 | 4.07 | 7.88 | 0 |
| Select | 50 | 21.554 | 21.076–22.146 | 0 | 3.80 | 7.62 | 0 |
| Select | 200 | 21.059 | 20.583–21.279 | 0 | 3.85 | 7.75 | 0 |
| Select | 1000 | 20.773 | 20.479–21.168 | 0 | 4.10 | 8.00 | 0 |
| Autocomplete | 50 | 20.614 | 20.479–20.884 | 0 | 3.80 | 7.62 | 0 |
| Autocomplete | 200 | 20.752 | 20.381–21.508 | 0 | 3.85 | 7.75 | 0 |
| Autocomplete | 1000 | 20.801 | 20.231–21.663 | 0 | 4.10 | 8.00 | 0 |
| ComboBox | 50 | 20.673 | 20.315–21.573 | 0 | 3.80 | 7.62 | 0 |
| ComboBox | 200 | 20.409 | 20.160–20.689 | 0 | 3.85 | 7.62 | 0 |
| ComboBox | 1000 | 20.532 | 20.292–20.800 | 0 | 4.10 | 8.00 | 0 |
| CommandPalette | 50 | 18.946 | 18.762–18.975 | 0 | 3.79 | 7.50 | 0 |
| CommandPalette | 200 | 18.584 | 18.397–18.837 | 0 | 3.84 | 7.62 | 0 |
| CommandPalette | 1000 | 18.651 | 18.287–18.968 | 0 | 4.10 | 8.00 | 0 |

### 60 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 174 | 0.1712 | 0.2535 | 0.3002 | 0.3059 | 3.1522 | 3.3942 | 0.0400 | 3.0110 | 0.5370 | 0 | 0 |
| Switch | 172 | 0.0120 | 0.0214 | 0.0347 | 0.0372 | 0.5743 | 0.5941 | 0.0190 | 0.5390 | 0.2039 | 0 | 0 |
| Tabs | 172 | 0.0122 | 0.0260 | 0.0429 | 0.0474 | 0.5997 | 0.6168 | 0.0210 | 0.5810 | 0.2040 | 0 | 0 |
| Overlays | 175 | 0.1258 | 0.1845 | 0.2691 | 0.5231 | 5.1521 | 5.3156 | 0.0400 | 5.2020 | 0.5384 | 0 | 0 |
| Accordion | 180 | 0.0105 | 0.0233 | 0.0796 | 0.1106 | 0.8047 | 0.8241 | 0.0240 | 0.7920 | 0.2055 | 0 | 0 |
| ListBox · 1k | 117 | 0.0521 | 0.0698 | 0.0964 | 0.0975 | 1.9989 | 2.0388 | 0.0260 | 1.9710 | 0.3073 | 0 | 0 |
| Table · 1k | 117 | 0.0518 | 0.0645 | 0.0831 | 0.1073 | 2.0025 | 2.0600 | 0.0260 | 2.0000 | 0.3105 | 0 | 0 |
| Theme swap | 174 | 0.0680 | 0.1970 | 0.2363 | 0.2505 | 3.2162 | 3.2991 | 0.0490 | 3.1810 | 0.5433 | 0 | 0 |

CPU plus presentation exceeded the 16.667 ms budget on **0 of 1281 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 3.1380 | 3.3942 | 3.4824 | 3.4953 | 0 | 0 |
| Switch | 0.5410 | 0.5941 | 0.6206 | 0.6484 | 0 | 0 |
| Tabs | 0.5731 | 0.6168 | 0.6785 | 0.7197 | 1 | 2 |
| Overlays | 4.6653 | 5.3156 | 6.2326 | 6.5249 | 3 | 16 |
| Accordion | 0.7672 | 0.8241 | 0.8938 | 0.9153 | 0 | 0 |
| ListBox · 1k | 1.9271 | 2.0388 | 2.0654 | 2.0669 | 1 | 40 |
| Table · 1k | 1.9415 | 2.0600 | 2.0954 | 2.1216 | 1 | 40 |
| Theme swap | 3.0123 | 3.2991 | 3.4299 | 3.5719 | 0 | 0 |

### 120 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 348 | 0.1659 | 0.2415 | 0.2839 | 0.3511 | 3.1176 | 3.3179 | 0.0380 | 3.1110 | 0.5638 | 0 | 0 |
| Switch | 344 | 0.0125 | 0.0211 | 0.0279 | 0.0364 | 0.5840 | 0.6028 | 0.0240 | 0.5660 | 0.2082 | 0 | 0 |
| Tabs | 344 | 0.0120 | 0.0255 | 0.0302 | 0.0624 | 0.6215 | 0.6397 | 0.0220 | 0.6080 | 0.2010 | 0 | 0 |
| Overlays | 350 | 0.1309 | 0.1807 | 0.2576 | 0.6208 | 5.4396 | 5.5401 | 0.0370 | 5.3210 | 0.5816 | 0 | 0 |
| Accordion | 360 | 0.0107 | 0.0183 | 0.0608 | 0.1287 | 0.8588 | 0.8739 | 0.0220 | 0.8000 | 0.2005 | 0 | 0 |
| ListBox · 1k | 175 | 0.0431 | 0.0658 | 0.0790 | 0.0793 | 2.0995 | 2.1411 | 0.0280 | 2.0030 | 0.2864 | 0 | 0 |
| Table · 1k | 175 | 0.0426 | 0.0635 | 0.0805 | 0.0838 | 2.0610 | 2.1020 | 0.0260 | 2.0500 | 0.2955 | 0 | 0 |
| Theme swap | 348 | 0.0666 | 0.1639 | 0.2219 | 0.2311 | 3.2267 | 3.3053 | 0.0360 | 3.1710 | 0.5826 | 0 | 0 |

CPU plus presentation exceeded the 8.333 ms budget on **0 of 2444 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 3.1461 | 3.3179 | 3.4626 | 3.5478 | 0 | 0 |
| Switch | 0.5606 | 0.6028 | 0.6311 | 0.6842 | 0 | 0 |
| Tabs | 0.5983 | 0.6397 | 0.6648 | 0.8252 | 1 | 2 |
| Overlays | 4.8529 | 5.5401 | 6.2420 | 6.7853 | 3 | 16 |
| Accordion | 0.7893 | 0.8739 | 0.9405 | 0.9981 | 0 | 0 |
| ListBox · 1k | 1.9974 | 2.1411 | 2.2329 | 2.3499 | 0 | 0 |
| Table · 1k | 1.9821 | 2.1020 | 2.1867 | 2.1992 | 0 | 0 |
| Theme swap | 2.9886 | 3.3053 | 3.4237 | 3.5420 | 0 | 0 |

### Renderer comparison at 120 Hz

CPU plus presentation time in ms at unchanged logical size and scale.

| Workload | Stock p95 | Release p95 | Stock misses | Release misses |
| --- | ---: | ---: | ---: | ---: |
| Buttons | 6.6953 | 3.3179 | 0 | 0 |
| Switch | 1.0261 | 0.6028 | 0 | 0 |
| Tabs | 1.0976 | 0.6397 | 0 | 0 |
| Overlays | 10.5017 | 5.5401 | 259 | 0 |
| Accordion | 1.6641 | 0.8739 | 0 | 0 |
| ListBox · 1k | 4.8581 | 2.1411 | 0 | 0 |
| Table · 1k | 4.9080 | 2.1020 | 0 | 0 |
| Theme swap | 6.4080 | 3.3053 | 0 | 0 |
