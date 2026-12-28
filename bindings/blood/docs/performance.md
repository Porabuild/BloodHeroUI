# Release performance

[Recorded samples](evidence/measurements.json.gz) · [Verification script](../scripts/verify_measurements.py) · [Interactive charts](https://porabuild.com/poraui/blood/docs/getting-started/performance)

Blood 0.0.23. All times are measured. Values apply to the named host, fixture and build. A virtual display does not establish a physical refresh rate.

## Frame budgets

Each summary pools the active frames across all eight workloads. Values are in milliseconds. The final column counts every frame whose CPU plus presentation time exceeded 1000 / Hz. The JSON lists the index and duration of each overrun.

| Host | Hz | Active | CPU p50 | p95 | p99 | Max | Combined p50 | p95 | p99 | Max | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| macOS | 60 | 1281 | 0.0454 | 0.1608 | 0.2445 | 0.6187 | 0.4003 | 0.8160 | 1.4209 | 6.8977 | 0 |
| macOS | 120 | 2444 | 0.0350 | 0.1395 | 0.2039 | 0.6480 | 0.3437 | 0.7275 | 1.1040 | 5.7133 | 0 |
| Windows x64 | 60 | 1281 | 0.0612 | 0.2351 | 0.3481 | 0.5683 | 0.2507 | 0.6064 | 0.7765 | 2.5259 | 0 |
| Windows x64 | 120 | 2444 | 0.0563 | 0.2226 | 0.3099 | 0.6438 | 0.2440 | 0.5719 | 0.7505 | 2.9627 | 0 |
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

## Windows x64 · D3D12 · NVIDIA GeForce RTX 5080 · AMD Ryzen 7 9800X3D 8-Core

Physical Windows 26H2 build 26340.10280 · 64 GiB RAM · driver 32.0.16.2147.

### Picker redraws

| Control | Rows | Median µs | Min–max µs | Allocs/iter | Peak heap MiB | Peak RSS MiB | Exit live B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ListBox | 50 | 15.284 | 15.079–15.351 | 0 | 3.79 | 10.75 | 140 |
| ListBox | 200 | 15.463 | 15.081–15.818 | 0 | 3.84 | 10.81 | 141 |
| ListBox | 1000 | 15.473 | 15.237–15.974 | 0 | 4.09 | 11.12 | 142 |
| Table | 50 | 20.502 | 19.945–23.523 | 0 | 3.77 | 10.77 | 138 |
| Table | 200 | 20.681 | 19.844–22.520 | 0 | 3.82 | 10.71 | 139 |
| Table | 1000 | 20.207 | 19.670–20.703 | 0 | 4.07 | 11.09 | 140 |
| Select | 50 | 20.700 | 20.129–21.312 | 0 | 3.80 | 10.84 | 139 |
| Select | 200 | 20.800 | 20.283–21.552 | 0 | 3.85 | 10.84 | 140 |
| Select | 1000 | 21.333 | 20.396–23.894 | 0 | 4.10 | 11.29 | 141 |
| Autocomplete | 50 | 21.566 | 20.804–23.429 | 0 | 3.80 | 10.79 | 145 |
| Autocomplete | 200 | 22.923 | 22.221–30.241 | 0 | 3.85 | 10.88 | 146 |
| Autocomplete | 1000 | 22.290 | 21.164–28.677 | 0 | 4.11 | 11.31 | 147 |
| ComboBox | 50 | 21.881 | 21.114–23.432 | 0 | 3.80 | 10.86 | 141 |
| ComboBox | 200 | 22.334 | 20.930–30.730 | 0 | 3.85 | 10.88 | 142 |
| ComboBox | 1000 | 21.452 | 20.698–24.998 | 0 | 4.11 | 11.31 | 143 |
| CommandPalette | 50 | 19.569 | 18.836–23.312 | 0 | 3.79 | 10.83 | 147 |
| CommandPalette | 200 | 18.661 | 18.363–20.691 | 0 | 3.85 | 10.86 | 148 |
| CommandPalette | 1000 | 19.052 | 18.536–19.446 | 0 | 4.10 | 11.26 | 149 |

### 60 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 174 | 0.2175 | 0.3733 | 0.5313 | 0.5683 | 0.4609 | 0.7587 | 0.0880 | 0.4340 | 0.8781 | 0 | 0 |
| Switch | 172 | 0.0307 | 0.0409 | 0.0588 | 0.0611 | 0.3899 | 0.4160 | 0.0600 | 0.3370 | 0.4833 | 0 | 0 |
| Tabs | 172 | 0.0322 | 0.0503 | 0.0781 | 0.0957 | 0.3467 | 0.3909 | 0.0650 | 0.2360 | 0.4443 | 0 | 0 |
| Overlays | 175 | 0.1451 | 0.2254 | 0.3407 | 0.3939 | 0.4792 | 0.6414 | 0.0830 | 0.3050 | 0.8082 | 0 | 0 |
| Accordion | 180 | 0.0261 | 0.0448 | 0.1450 | 0.1759 | 0.3344 | 0.3605 | 0.0570 | 0.3380 | 0.4750 | 0 | 0 |
| ListBox · 1k | 117 | 0.0643 | 0.1013 | 0.1199 | 0.1205 | 0.4163 | 0.4723 | 0.0980 | 0.4070 | 0.6203 | 0 | 0 |
| Table · 1k | 117 | 0.0620 | 0.1034 | 0.1274 | 0.1567 | 0.5176 | 0.5738 | 0.0650 | 0.4800 | 0.5842 | 0 | 0 |
| Theme swap | 174 | 0.0788 | 0.2086 | 0.2912 | 0.3891 | 0.5533 | 0.6580 | 0.0700 | 0.4050 | 0.8473 | 0 | 0 |

CPU plus presentation exceeded the 16.667 ms budget on **0 of 1281 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 0.4347 | 0.7587 | 1.0087 | 1.1617 | 0 | 0 |
| Switch | 0.1431 | 0.4160 | 0.5841 | 0.6007 | 0 | 0 |
| Tabs | 0.1467 | 0.3909 | 0.6182 | 0.6604 | 1 | 2 |
| Overlays | 0.3695 | 0.6414 | 0.8003 | 2.2717 | 4 | 23 |
| Accordion | 0.1440 | 0.3605 | 0.8180 | 2.0654 | 1 | 1 |
| ListBox · 1k | 0.2168 | 0.4723 | 0.7553 | 2.5259 | 2 | 41 |
| Table · 1k | 0.2056 | 0.5738 | 0.7012 | 0.7205 | 2 | 41 |
| Theme swap | 0.3093 | 0.6580 | 0.7765 | 1.0501 | 0 | 0 |

### 120 Hz replay · milliseconds

| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 348 | 0.1921 | 0.3033 | 0.3607 | 0.4302 | 0.4672 | 0.7145 | 0.0820 | 0.4090 | 0.8610 | 0 | 0 |
| Switch | 344 | 0.0303 | 0.0393 | 0.0603 | 0.0788 | 0.3513 | 0.3796 | 0.0630 | 0.3050 | 0.4606 | 0 | 0 |
| Tabs | 344 | 0.0315 | 0.0385 | 0.0603 | 0.0903 | 0.3781 | 0.4171 | 0.0610 | 0.2280 | 0.4865 | 0 | 0 |
| Overlays | 350 | 0.1329 | 0.1969 | 0.2948 | 0.3394 | 0.5152 | 0.6485 | 0.0680 | 0.3910 | 0.8234 | 0 | 0 |
| Accordion | 360 | 0.0245 | 0.0317 | 0.0562 | 0.2100 | 0.3517 | 0.3888 | 0.0590 | 0.2730 | 0.4980 | 0 | 0 |
| ListBox · 1k | 175 | 0.0545 | 0.0818 | 0.0962 | 0.1132 | 0.3882 | 0.4438 | 0.0650 | 0.3720 | 0.5253 | 0 | 0 |
| Table · 1k | 175 | 0.0599 | 0.0907 | 0.1096 | 0.1191 | 0.3573 | 0.4375 | 0.0700 | 0.3650 | 0.5179 | 0 | 0 |
| Theme swap | 348 | 0.0897 | 0.2627 | 0.3653 | 0.6438 | 0.4662 | 0.6518 | 0.0720 | 0.4120 | 0.8831 | 0 | 0 |

CPU plus presentation exceeded the 8.333 ms budget on **0 of 2444 active frames**. Allocation totals include input, mount and resize events as well as steady redraws.

| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Buttons | 0.3885 | 0.7145 | 0.8846 | 2.5729 | 0 | 0 |
| Switch | 0.1375 | 0.3796 | 0.4901 | 0.5819 | 0 | 0 |
| Tabs | 0.1308 | 0.4171 | 0.5721 | 0.6585 | 1 | 2 |
| Overlays | 0.3115 | 0.6485 | 0.8019 | 2.9627 | 4 | 23 |
| Accordion | 0.1315 | 0.3888 | 0.5436 | 0.5878 | 1 | 1 |
| ListBox · 1k | 0.1944 | 0.4438 | 0.5619 | 0.5838 | 1 | 1 |
| Table · 1k | 0.2024 | 0.4375 | 0.6193 | 0.6733 | 1 | 1 |
| Theme swap | 0.3192 | 0.6518 | 0.9236 | 1.0807 | 0 | 0 |

### Renderer comparison at 120 Hz

CPU plus presentation time in ms at unchanged logical size and scale.

| Workload | Stock p95 | Release p95 | Stock misses | Release misses |
| --- | ---: | ---: | ---: | ---: |
| Buttons | 0.7298 | 0.7145 | 0 | 0 |
| Switch | 0.4484 | 0.3796 | 0 | 0 |
| Tabs | 0.4323 | 0.4171 | 0 | 0 |
| Overlays | 0.6129 | 0.6485 | 0 | 0 |
| Accordion | 0.4122 | 0.3888 | 0 | 0 |
| ListBox · 1k | 0.5057 | 0.4438 | 0 | 0 |
| Table · 1k | 0.5341 | 0.4375 | 0 | 0 |
| Theme swap | 0.5736 | 0.6518 | 0 | 0 |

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
