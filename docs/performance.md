# Release performance

[Recorded samples](evidence/measurements.json.gz) · [Verification script](../scripts/verify_measurements.py) · [Interactive charts](https://porabuild.com/bloodheroui/docs/getting-started/performance)

Blood 0.0.23. All times are measured. Values apply to the named host, fixture and build. A virtual display does not establish a physical refresh rate.

## Frame budgets

Each summary pools the active frames across all eight workloads. Values are in milliseconds. The final column counts every frame whose CPU plus presentation time exceeded 1000 / Hz. The JSON lists the index and duration of each overrun.

| Host | Hz | Active | CPU p50 | p95 | p99 | Max | Combined p50 | p95 | p99 | Max | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| macOS | 60 | 1281 | 0.0433 | 0.1348 | 0.1986 | 0.5289 | 0.3874 | 0.8535 | 1.1876 | 3.9710 | 0 |
| macOS | 120 | 2444 | 0.0335 | 0.1342 | 0.1898 | 0.5833 | 0.3475 | 0.7104 | 0.8762 | 3.2030 | 0 |
| Windows x64 | 60 | 1281 | 0.1052 | 0.3620 | 0.6075 | 2.4392 | 2.0420 | 5.7813 | 6.4068 | 8.0530 | 0 |
| Windows x64 | 120 | 2444 | 0.0854 | 0.3382 | 0.4683 | 0.9601 | 1.7677 | 5.7452 | 6.0610 | 8.0656 | 0 |
| Ubuntu ARM64 | 60 | 1281 | 0.0475 | 0.1680 | 0.2361 | 0.4585 | 1.1919 | 3.7063 | 3.8288 | 5.3391 | 0 |
| Ubuntu ARM64 | 120 | 2444 | 0.0372 | 0.1571 | 0.2169 | 0.6058 | 1.1784 | 3.6544 | 3.7507 | 5.2887 | 0 |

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
| ListBox | 50 | 14.094 | 13.945–14.307 | 0 | 3.79 | 10.61 | 0 |
| ListBox | 200 | 14.071 | 13.880–14.325 | 0 | 3.84 | 10.70 | 0 |
| ListBox | 1000 | 14.045 | 13.819–14.132 | 0 | 4.09 | 11.02 | 0 |
| Table | 50 | 18.840 | 18.292–19.042 | 0 | 3.77 | 10.45 | 0 |
| Table | 200 | 19.085 | 18.370–19.416 | 0 | 3.82 | 10.53 | 0 |
| Table | 1000 | 18.778 | 18.536–19.094 | 0 | 4.07 | 10.84 | 0 |
| Select | 50 | 19.927 | 19.554–20.274 | 0 | 3.80 | 10.69 | 0 |
| Select | 200 | 19.748 | 19.567–20.190 | 0 | 3.85 | 10.80 | 0 |
| Select | 1000 | 19.763 | 19.708–20.388 | 0 | 4.10 | 11.11 | 0 |
| Autocomplete | 50 | 19.794 | 19.169–20.285 | 0 | 3.80 | 10.78 | 0 |
| Autocomplete | 200 | 22.287 | 20.503–23.068 | 0 | 3.85 | 10.89 | 0 |
| Autocomplete | 1000 | 19.787 | 19.625–20.285 | 0 | 4.11 | 11.16 | 0 |
| ComboBox | 50 | 20.104 | 19.768–20.341 | 0 | 3.80 | 10.77 | 0 |
| ComboBox | 200 | 20.061 | 19.163–20.389 | 0 | 3.85 | 10.89 | 0 |
| ComboBox | 1000 | 19.980 | 19.097–20.375 | 0 | 4.10 | 11.17 | 0 |
| CommandPalette | 50 | 17.936 | 17.590–18.112 | 0 | 3.80 | 10.70 | 0 |
| CommandPalette | 200 | 17.972 | 17.631–18.261 | 0 | 3.85 | 10.80 | 0 |
| CommandPalette | 1000 | 17.832 | 17.506–18.052 | 0 | 4.10 | 11.11 | 0 |

### 60 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 174 | 0.1275 | 0.2041 | 0.2480 | 0.2531 | 0.8923 | 1.0345 | 0.0310 | 1.0340 | 0.5934 | 0 | 0 |
| Switch | 172 | 0.0088 | 0.0183 | 0.0264 | 0.0296 | 0.3041 | 0.3153 | 0.0130 | 0.3020 | 0.1832 | 0 | 0 |
| Tabs | 172 | 0.0087 | 0.0223 | 0.0296 | 0.0744 | 0.3255 | 0.3435 | 0.0120 | 0.3180 | 0.1892 | 0 | 0 |
| Overlays | 175 | 0.0917 | 0.1590 | 0.2239 | 0.5289 | 0.7870 | 0.8867 | 0.0440 | 0.5830 | 1.0341 | 0 | 0 |
| Accordion | 180 | 0.0094 | 0.0243 | 0.1084 | 0.1254 | 0.3901 | 0.4072 | 0.0120 | 0.4020 | 0.2176 | 0 | 0 |
| ListBox · 1k | 117 | 0.0486 | 0.0738 | 0.0879 | 0.0973 | 0.9038 | 0.9641 | 0.0180 | 0.4210 | 0.3177 | 0 | 0 |
| Table · 1k | 117 | 0.0440 | 0.0670 | 0.0730 | 0.0835 | 0.4742 | 0.5360 | 0.0170 | 0.4310 | 0.3222 | 0 | 0 |
| Theme swap | 174 | 0.0494 | 0.1452 | 0.1640 | 0.1809 | 0.5774 | 0.6757 | 0.0200 | 0.6620 | 0.6477 | 0 | 0 |

CPU plus presentation exceeded the 16.667 ms budget on **0 of 1281 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 0.5439 | 1.0345 | 1.3328 | 1.8556 | 0 | 0 |
| Switch | 0.1921 | 0.3153 | 0.6047 | 0.7261 | 0 | 0 |
| Tabs | 0.1968 | 0.3435 | 0.7349 | 0.7653 | 1 | 2 |
| Overlays | 0.7039 | 0.8867 | 2.3638 | 3.1343 | 4 | 23 |
| Accordion | 0.2173 | 0.4072 | 0.7812 | 0.9738 | 1 | 1 |
| ListBox · 1k | 0.4998 | 0.9641 | 3.1740 | 3.9710 | 2 | 41 |
| Table · 1k | 0.3708 | 0.5360 | 0.5768 | 0.6139 | 2 | 41 |
| Theme swap | 0.3999 | 0.6757 | 0.9033 | 1.0481 | 0 | 0 |

### 120 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 348 | 0.1304 | 0.1997 | 0.2195 | 0.2587 | 0.4437 | 0.6549 | 0.0220 | 0.3310 | 0.6078 | 0 | 0 |
| Switch | 344 | 0.0091 | 0.0165 | 0.0221 | 0.0279 | 0.2771 | 0.2879 | 0.0110 | 0.2620 | 0.1884 | 0 | 0 |
| Tabs | 344 | 0.0087 | 0.0213 | 0.0318 | 0.0923 | 0.2805 | 0.2941 | 0.0110 | 0.3070 | 0.1823 | 0 | 0 |
| Overlays | 350 | 0.0892 | 0.1245 | 0.1669 | 0.5833 | 0.6631 | 0.7996 | 0.0420 | 0.5740 | 0.9938 | 0 | 0 |
| Accordion | 360 | 0.0078 | 0.0119 | 0.0328 | 0.1561 | 0.4118 | 0.4190 | 0.0110 | 0.2040 | 0.1976 | 0 | 0 |
| ListBox · 1k | 175 | 0.0332 | 0.0524 | 0.0736 | 0.0818 | 0.4698 | 0.5190 | 0.0140 | 0.4250 | 0.2737 | 0 | 0 |
| Table · 1k | 175 | 0.0336 | 0.0526 | 0.0630 | 0.0642 | 0.5156 | 0.5515 | 0.0150 | 0.4200 | 0.3020 | 0 | 0 |
| Theme swap | 348 | 0.0493 | 0.1370 | 0.1650 | 0.1721 | 0.3875 | 0.5299 | 0.0180 | 0.3510 | 0.6435 | 0 | 0 |

CPU plus presentation exceeded the 8.333 ms budget on **0 of 2444 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 0.4934 | 0.6549 | 0.9973 | 2.0434 | 0 | 0 |
| Switch | 0.1608 | 0.2879 | 0.3682 | 0.8408 | 0 | 0 |
| Tabs | 0.1850 | 0.2941 | 0.3443 | 0.9155 | 1 | 2 |
| Overlays | 0.6585 | 0.7996 | 2.0506 | 3.2030 | 4 | 23 |
| Accordion | 0.2127 | 0.4190 | 0.4525 | 1.0692 | 1 | 1 |
| ListBox · 1k | 0.3382 | 0.5190 | 1.3800 | 1.7922 | 1 | 1 |
| Table · 1k | 0.3425 | 0.5515 | 0.5989 | 0.6340 | 1 | 1 |
| Theme swap | 0.3985 | 0.5299 | 0.8784 | 2.1870 | 0 | 0 |

## Windows x64 · D3D12 · WARP · x64 on ARM64 · SwiftVM

### Picker redraws

| Control | Rows | Median µs | Min–max µs | Allocs/iter | Peak heap MiB | Peak RSS MiB | Exit live B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ListBox | 50 | 30.581 | 30.006–32.657 | 0 | 3.79 | 19.64 | 152 |
| ListBox | 200 | 30.594 | 30.432–30.873 | 0 | 3.84 | 19.08 | 153 |
| ListBox | 1000 | 30.108 | 29.986–31.016 | 0 | 4.09 | 19.63 | 154 |
| Table | 50 | 41.182 | 41.050–42.267 | 0 | 3.77 | 19.23 | 150 |
| Table | 200 | 40.602 | 40.273–42.506 | 0 | 3.82 | 19.02 | 151 |
| Table | 1000 | 40.203 | 40.037–40.678 | 0 | 4.07 | 19.54 | 152 |
| Select | 50 | 42.999 | 41.664–45.071 | 0 | 3.80 | 19.93 | 151 |
| Select | 200 | 42.175 | 41.643–45.408 | 0 | 3.85 | 19.24 | 152 |
| Select | 1000 | 42.056 | 41.310–43.976 | 0 | 4.10 | 19.84 | 153 |
| Autocomplete | 50 | 43.722 | 43.152–45.984 | 0 | 3.80 | 19.78 | 157 |
| Autocomplete | 200 | 44.790 | 44.140–47.737 | 0 | 3.85 | 19.32 | 158 |
| Autocomplete | 1000 | 43.342 | 42.696–46.618 | 0 | 4.11 | 19.93 | 159 |
| ComboBox | 50 | 43.268 | 42.481–45.917 | 0 | 3.80 | 20.10 | 153 |
| ComboBox | 200 | 42.556 | 42.065–45.686 | 0 | 3.85 | 19.27 | 154 |
| ComboBox | 1000 | 44.575 | 43.656–45.718 | 0 | 4.11 | 19.94 | 155 |
| CommandPalette | 50 | 38.981 | 37.775–40.822 | 0 | 3.79 | 19.81 | 159 |
| CommandPalette | 200 | 39.127 | 38.357–40.166 | 0 | 3.85 | 19.30 | 160 |
| CommandPalette | 1000 | 40.757 | 38.902–41.795 | 0 | 4.10 | 19.93 | 161 |

### 60 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 174 | 0.3348 | 0.5690 | 0.8064 | 2.4392 | 3.2887 | 3.9331 | 0.1720 | 3.0160 | 1.2002 | 0 | 0 |
| Switch | 172 | 0.0590 | 0.1263 | 0.1897 | 0.2355 | 0.6817 | 0.7687 | 0.0490 | 0.3460 | 0.9257 | 0 | 0 |
| Tabs | 172 | 0.0394 | 0.0808 | 0.3850 | 1.2113 | 0.7125 | 0.7950 | 0.0500 | 0.6450 | 0.4417 | 0 | 0 |
| Overlays | 175 | 0.2436 | 0.3995 | 0.9180 | 0.9727 | 5.5648 | 5.8207 | 0.1640 | 5.2860 | 1.2143 | 0 | 0 |
| Accordion | 180 | 0.0244 | 0.0652 | 0.2621 | 0.5224 | 1.4365 | 1.4599 | 0.0600 | 1.3910 | 0.4215 | 0 | 0 |
| ListBox · 1k | 117 | 0.1191 | 0.2342 | 0.5975 | 2.0228 | 3.9615 | 4.1649 | 0.0940 | 4.1450 | 0.6058 | 0 | 0 |
| Table · 1k | 117 | 0.1224 | 0.1803 | 0.2040 | 0.2519 | 3.9213 | 4.0286 | 0.0690 | 3.7960 | 0.5967 | 0 | 0 |
| Theme swap | 174 | 0.1104 | 0.3866 | 0.4539 | 0.5010 | 6.1837 | 6.5703 | 0.2320 | 5.8400 | 1.2010 | 0 | 0 |

CPU plus presentation exceeded the 16.667 ms budget on **0 of 1281 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 2.0314 | 3.9331 | 4.0675 | 4.1388 | 0 | 0 |
| Switch | 0.5523 | 0.7687 | 0.8329 | 0.9276 | 0 | 0 |
| Tabs | 0.6265 | 0.7950 | 1.1938 | 1.6105 | 1 | 2 |
| Overlays | 4.3411 | 5.8207 | 6.2258 | 7.6398 | 4 | 23 |
| Accordion | 1.0973 | 1.4599 | 1.5522 | 1.5589 | 1 | 1 |
| ListBox · 1k | 3.7818 | 4.1649 | 4.7960 | 6.4316 | 2 | 41 |
| Table · 1k | 3.6750 | 4.0286 | 4.6167 | 4.7515 | 2 | 41 |
| Theme swap | 5.1326 | 6.5703 | 7.9200 | 8.0530 | 0 | 0 |

### 120 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 348 | 0.3275 | 0.4720 | 0.5385 | 0.7155 | 1.9215 | 2.2658 | 0.1730 | 1.7270 | 1.1963 | 0 | 0 |
| Switch | 344 | 0.0254 | 0.0399 | 0.0561 | 0.1461 | 0.4115 | 0.4378 | 0.0450 | 0.3530 | 0.4493 | 0 | 0 |
| Tabs | 344 | 0.0243 | 0.0550 | 0.0883 | 0.9601 | 0.6496 | 0.6968 | 0.0430 | 0.5750 | 0.4328 | 0 | 0 |
| Overlays | 350 | 0.2230 | 0.2991 | 0.4525 | 0.6378 | 5.2147 | 5.4750 | 0.1640 | 5.1420 | 1.1985 | 0 | 0 |
| Accordion | 360 | 0.0244 | 0.0375 | 0.1319 | 0.3064 | 1.4387 | 1.4647 | 0.0560 | 1.3540 | 0.4395 | 0 | 0 |
| ListBox · 1k | 175 | 0.0790 | 0.1225 | 0.1778 | 0.2066 | 3.7808 | 3.8770 | 0.0720 | 3.7650 | 0.5653 | 0 | 0 |
| Table · 1k | 175 | 0.0995 | 0.1491 | 0.1818 | 0.1927 | 3.9905 | 4.1170 | 0.0740 | 3.8190 | 0.5903 | 0 | 0 |
| Theme swap | 348 | 0.1080 | 0.3553 | 0.4234 | 0.5260 | 5.8862 | 6.0840 | 0.2320 | 5.6010 | 1.1985 | 0 | 0 |

CPU plus presentation exceeded the 8.333 ms budget on **0 of 2444 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 2.0155 | 2.2658 | 4.0228 | 4.0334 | 0 | 0 |
| Switch | 0.3904 | 0.4378 | 0.4612 | 0.5014 | 0 | 0 |
| Tabs | 0.5899 | 0.6968 | 0.8241 | 1.3796 | 1 | 2 |
| Overlays | 4.2930 | 5.4750 | 5.5957 | 6.9507 | 4 | 23 |
| Accordion | 1.0889 | 1.4647 | 1.5342 | 1.5571 | 1 | 1 |
| ListBox · 1k | 3.6824 | 3.8770 | 3.9616 | 4.2265 | 1 | 1 |
| Table · 1k | 3.6630 | 4.1170 | 4.6031 | 4.7296 | 1 | 1 |
| Theme swap | 5.0812 | 6.0840 | 8.0123 | 8.0656 | 0 | 0 |

### Renderer comparison at 120 Hz

CPU plus presentation time in ms at unchanged logical size and scale.

| Workload | Stock p95 | Release p95 | Stock misses | Release misses |
| --- | ---: | ---: | ---: | ---: |
| Buttons | 30.4144 | 2.2658 | 348 | 0 |
| Switch | 4.3204 | 0.4378 | 0 | 0 |
| Tabs | 4.5885 | 0.6968 | 0 | 0 |
| Overlays | 47.7270 | 5.4750 | 350 | 0 |
| Accordion | 7.3339 | 1.4647 | 2 | 0 |
| ListBox · 1k | 21.6823 | 3.8770 | 175 | 0 |
| Table · 1k | 22.9715 | 4.1170 | 175 | 0 |
| Theme swap | 28.6791 | 6.0840 | 348 | 0 |

## Ubuntu ARM64 · Vulkan · llvmpipe · SwiftVM

### Picker redraws

| Control | Rows | Median µs | Min–max µs | Allocs/iter | Peak heap MiB | Peak RSS MiB | Exit live B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ListBox | 50 | 14.346 | 13.623–14.481 | 0 | 3.78 | 7.62 | 0 |
| ListBox | 200 | 14.294 | 13.737–14.532 | 0 | 3.83 | 7.75 | 0 |
| ListBox | 1000 | 14.332 | 13.791–14.423 | 0 | 4.09 | 8.00 | 0 |
| Table | 50 | 19.108 | 18.583–19.648 | 0 | 3.76 | 7.62 | 0 |
| Table | 200 | 19.222 | 18.713–19.401 | 0 | 3.81 | 7.62 | 0 |
| Table | 1000 | 19.007 | 17.763–19.468 | 0 | 4.07 | 7.88 | 0 |
| Select | 50 | 19.761 | 19.119–20.291 | 0 | 3.80 | 7.62 | 0 |
| Select | 200 | 19.202 | 19.168–19.588 | 0 | 3.85 | 7.75 | 0 |
| Select | 1000 | 19.146 | 18.966–19.485 | 0 | 4.10 | 8.00 | 0 |
| Autocomplete | 50 | 20.788 | 20.644–21.142 | 0 | 3.80 | 7.62 | 0 |
| Autocomplete | 200 | 21.046 | 20.690–21.533 | 0 | 3.85 | 7.75 | 0 |
| Autocomplete | 1000 | 20.165 | 19.966–20.633 | 0 | 4.10 | 8.00 | 0 |
| ComboBox | 50 | 20.595 | 20.429–20.857 | 0 | 3.80 | 7.62 | 0 |
| ComboBox | 200 | 20.390 | 20.231–20.609 | 0 | 3.85 | 7.75 | 0 |
| ComboBox | 1000 | 20.355 | 20.204–20.620 | 0 | 4.10 | 8.00 | 0 |
| CommandPalette | 50 | 18.709 | 18.622–18.806 | 0 | 3.79 | 7.62 | 0 |
| CommandPalette | 200 | 18.777 | 18.501–19.067 | 0 | 3.84 | 7.75 | 0 |
| CommandPalette | 1000 | 18.311 | 17.700–18.763 | 0 | 4.10 | 8.00 | 0 |

### 60 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 174 | 0.1555 | 0.2371 | 0.2621 | 0.2697 | 2.1736 | 2.3746 | 0.0340 | 1.9840 | 0.5078 | 0 | 0 |
| Switch | 172 | 0.0109 | 0.0182 | 0.0300 | 0.0363 | 0.2823 | 0.2950 | 0.0180 | 0.2640 | 0.2008 | 0 | 0 |
| Tabs | 172 | 0.0108 | 0.0230 | 0.0283 | 0.0493 | 0.3348 | 0.3449 | 0.0180 | 0.3040 | 0.2055 | 0 | 0 |
| Overlays | 175 | 0.1140 | 0.1778 | 0.2353 | 0.4585 | 3.7459 | 3.8859 | 0.0340 | 3.7400 | 0.4997 | 0 | 0 |
| Accordion | 180 | 0.0105 | 0.0210 | 0.0570 | 0.0910 | 0.5347 | 0.5486 | 0.0220 | 0.5190 | 0.2096 | 0 | 0 |
| ListBox · 1k | 117 | 0.0498 | 0.0693 | 0.0821 | 0.0904 | 1.1906 | 1.2337 | 0.0250 | 1.1680 | 0.2690 | 0 | 0 |
| Table · 1k | 117 | 0.0472 | 0.0625 | 0.0778 | 0.0982 | 1.2418 | 1.2842 | 0.0280 | 1.1940 | 0.2804 | 0 | 0 |
| Theme swap | 174 | 0.0582 | 0.1667 | 0.2233 | 0.2403 | 2.1134 | 2.2414 | 0.0370 | 2.0720 | 0.5004 | 0 | 0 |

CPU plus presentation exceeded the 16.667 ms budget on **0 of 1281 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 2.1648 | 2.3746 | 2.4297 | 2.6495 | 0 | 0 |
| Switch | 0.2623 | 0.2950 | 0.3245 | 0.3312 | 0 | 0 |
| Tabs | 0.3035 | 0.3449 | 0.3998 | 0.4230 | 1 | 2 |
| Overlays | 3.3801 | 3.8859 | 5.1856 | 5.3391 | 3 | 16 |
| Accordion | 0.5125 | 0.5486 | 0.6049 | 0.6105 | 0 | 0 |
| ListBox · 1k | 1.1825 | 1.2337 | 1.2980 | 1.3212 | 1 | 40 |
| Table · 1k | 1.2129 | 1.2842 | 1.3256 | 1.3436 | 1 | 40 |
| Theme swap | 2.0137 | 2.2414 | 2.3863 | 2.4599 | 0 | 0 |

### 120 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 348 | 0.1495 | 0.2197 | 0.2886 | 0.6058 | 2.0495 | 2.2479 | 0.0320 | 1.9790 | 0.4941 | 0 | 0 |
| Switch | 344 | 0.0109 | 0.0177 | 0.0232 | 0.0280 | 0.2870 | 0.2989 | 0.0180 | 0.2700 | 0.1988 | 0 | 0 |
| Tabs | 344 | 0.0111 | 0.0213 | 0.0301 | 0.0756 | 0.3204 | 0.3344 | 0.0170 | 0.3120 | 0.2073 | 0 | 0 |
| Overlays | 350 | 0.1067 | 0.1479 | 0.2116 | 0.5031 | 3.6370 | 3.7758 | 0.0340 | 3.6190 | 0.4973 | 0 | 0 |
| Accordion | 360 | 0.0112 | 0.0145 | 0.0485 | 0.0960 | 0.5411 | 0.5578 | 0.0170 | 0.5080 | 0.2106 | 0 | 0 |
| ListBox · 1k | 175 | 0.0367 | 0.0517 | 0.0665 | 0.0729 | 1.1797 | 1.2264 | 0.0240 | 1.1580 | 0.2764 | 0 | 0 |
| Table · 1k | 175 | 0.0371 | 0.0557 | 0.0668 | 0.0676 | 1.2290 | 1.2704 | 0.0230 | 1.1970 | 0.2723 | 0 | 0 |
| Theme swap | 348 | 0.0569 | 0.1607 | 0.1996 | 0.2546 | 2.0932 | 2.2131 | 0.0330 | 2.0300 | 0.5006 | 0 | 0 |

CPU plus presentation exceeded the 8.333 ms budget on **0 of 2444 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 2.1306 | 2.2479 | 2.4635 | 3.4276 | 0 | 0 |
| Switch | 0.2704 | 0.2989 | 0.3123 | 0.3262 | 0 | 0 |
| Tabs | 0.3054 | 0.3344 | 0.3668 | 0.5210 | 1 | 2 |
| Overlays | 3.3518 | 3.7758 | 4.8347 | 5.2887 | 3 | 16 |
| Accordion | 0.5098 | 0.5578 | 0.5973 | 0.6341 | 0 | 0 |
| ListBox · 1k | 1.1683 | 1.2264 | 1.2933 | 1.3008 | 0 | 0 |
| Table · 1k | 1.1966 | 1.2704 | 1.3265 | 1.3953 | 0 | 0 |
| Theme swap | 1.9873 | 2.2131 | 2.3674 | 2.4949 | 0 | 0 |

### Renderer comparison at 120 Hz

CPU plus presentation time in ms at unchanged logical size and scale.

| Workload | Stock p95 | Release p95 | Stock misses | Release misses |
| --- | ---: | ---: | ---: | ---: |
| Buttons | 6.5865 | 2.2479 | 0 | 0 |
| Switch | 1.0185 | 0.2989 | 0 | 0 |
| Tabs | 1.0651 | 0.3344 | 0 | 0 |
| Overlays | 10.0761 | 3.7758 | 232 | 0 |
| Accordion | 1.6106 | 0.5578 | 0 | 0 |
| ListBox · 1k | 4.7457 | 1.2264 | 0 | 0 |
| Table · 1k | 4.8812 | 1.2704 | 0 | 0 |
| Theme swap | 6.3693 | 2.2131 | 0 | 0 |
