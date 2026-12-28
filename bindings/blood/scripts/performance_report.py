#!/usr/bin/env python3
"""Publish measured samples, keeping backend and observation boundaries explicit."""

import argparse
import json
from pathlib import Path

from frame_bench import describe, distribution

ROOT = Path(__file__).resolve().parents[1]
LABELS = {
    "macos": ("macOS", "Metal · Apple Silicon"),
    "windows": ("Windows x64", "D3D12"),
    "linux": ("Ubuntu ARM64", "Vulkan · llvmpipe · SwiftVM"),
}
CONTROLS = {
    "listbox": "ListBox",
    "table": "Table",
    "select": "Select",
    "autocomplete": "Autocomplete",
    "combobox": "ComboBox",
    "commandpalette": "CommandPalette",
}
WORKLOADS = {
    "buttons": "Buttons",
    "switch": "Switch",
    "tabs": "Tabs",
    "overlays": "Overlays",
    "accordion": "Accordion",
    "listbox": "ListBox · 1k",
    "table": "Table · 1k",
    "theme": "Theme swap",
}


def pooled(active, fps):
    sums = [s["cpu_ns"] + s["submit_ns"] for s in active]
    return {
        "fps": fps,
        "rendered": len(active),
        "idle": fps * 3 * len(WORKLOADS) - len(active),
        "cpu_ms": distribution([s["cpu_ns"] for s in active]),
        "submit_ms": distribution([s["submit_ns"] for s in active]),
        "cpu_submit_ms": distribution(sums),
        "over_budget_cpu": sum(s["cpu_ns"] * fps > 1_000_000_000 for s in active),
        "over_budget_cpu_submit": sum(ns * fps > 1_000_000_000 for ns in sums),
    }


def replay_totals(folder, timings, fps):
    """Pool active frames, never percentiles. Cross-check every row against the raw trace."""
    active = []
    for rec in timings:
        if rec["fps"] != fps:
            continue
        path = folder / "motion" / f"{rec['workload']}-{fps}.json"
        records = json.loads(path.read_text())
        summary = describe(records, fps)
        if any(rec.get(key) != value for key, value in summary.items()):
            raise ValueError(f"Stale frame summary for {path.name}")
        active.extend(s for s in records if s["active"])
    return pooled(active, fps)


def windows_hardware(folder):
    platform = json.loads(
        (folder / "measure/platform.json").read_text(encoding="utf-8")
    )
    return {
        key: platform[key]
        for key in (
            "os",
            "architecture",
            "cpu",
            "gpu",
            "driver",
            "ram_bytes",
            "windows",
        )
    }


def windows_backend(hardware, timings):
    if hardware["os"] != "Windows" or hardware["architecture"] != "AMD64":
        raise ValueError("Expected a Windows x86-64 capture")
    if any(r.get("native_source") != "D3D12 hardware fence" for r in timings):
        raise ValueError("Physical Windows requires hardware D3D12 for every replay")
    return f"D3D12 · {hardware['gpu']} · {hardware['cpu'].removesuffix(' Processor')}"


def render(root, update_windows=False):
    reports = []
    if update_windows:
        previous = json.loads(
            (ROOT / "docs/performance.json").read_text(encoding="utf-8")
        )
        preserved = {r["id"]: r for r in previous}
    for id, (name, backend) in LABELS.items():
        if update_windows and id != "windows":
            reports.append(preserved[id])
            continue
        folder = root / id
        if not (folder / "motion/pacing.json").is_file():
            continue
        timings = json.loads((folder / "motion/pacing.json").read_text())
        metadata = {}
        if id == "windows":
            hardware = windows_hardware(folder)
            backend = windows_backend(hardware, timings)
            metadata["hardware"] = hardware
        data = json.loads((folder / "measure/pickers.json").read_text())
        expected = {(kind, size) for kind in CONTROLS for size in (50, 200, 1000)}
        if {(r["name"], r["rows"]) for r in data} != expected or len(data) != 18:
            raise ValueError(f"Incomplete picker measurements for {id}")
        if len(timings) != 16 or {(r["workload"], r["fps"]) for r in timings} != {
            (w, f) for w in WORKLOADS for f in (60, 120)
        }:
            raise ValueError(f"Incomplete frame measurements for {id}")
        pickers = []
        for r in data:
            metrics = r["bench_stats"]
            source = r["profile"]
            assert (
                metrics["samples"] >= 11
                and source["runs"] >= 11
                and r["direct"]["runs"] >= 11
            )
            cache = source.get("argument_cache_bytes", 0)
            if (
                metrics["allocs_per_iter"] != 0
                or source["live_bytes"] != cache
                or source["incomplete"]
                or source["dropped"]
            ):
                raise ValueError(f"Heap regression in {r['name']} on {id}")
            if cache and id != "windows":
                raise ValueError("Unexpected argument cache outside Windows")
            pickers.append(
                {
                    "name": CONTROLS[r["name"]],
                    "rows": r["rows"],
                    "min": round(metrics["min_ns_per_iter"] / 1000, 3),
                    "median": round(metrics["median_ns_per_iter"] / 1000, 3),
                    "max": round(metrics["max_ns_per_iter"] / 1000, 3),
                    "allocations": metrics["allocs_per_iter"],
                    "heap": source["peak_bytes"],
                    "rss": source["rss_bytes"],
                    "process_allocations": source["heap_allocs"],
                    "live": source["live_bytes"],
                    "argument_cache": cache,
                    "heap_source": source.get("source", "Blood live heap"),
                    "direct": r["direct"],
                    "memo": r["memo"],
                }
            )
        for rec in timings:
            rec["name"] = WORKLOADS[rec["workload"]]
            if rec["samples"] != rec["fps"] * 3 or not rec["rendered"]:
                raise ValueError(f"Empty or truncated workload {rec}")
            if "native_samples" in rec and rec["native_samples"] != rec["rendered"]:
                raise ValueError("Native telemetry mismatch")
        comparison = None
        stock = folder / "stock/pacing.json"
        if id == "windows" and not stock.is_file():
            raise ValueError("Missing stock Windows replay")
        if stock.is_file():
            original = json.loads(stock.read_text())
            comparison = []
            for rec in timings:
                before = next(
                    r
                    for r in original
                    if (r["fps"], r["workload"]) == (rec["fps"], rec["workload"])
                )
                if rec["rendered"] != before["rendered"]:
                    raise ValueError(
                        f"Presentation count changed for {rec['workload']}"
                    )
                comparison.append(
                    {
                        "workload": rec["name"],
                        "fps": rec["fps"],
                        "stock": before["cpu_submit_ms"],
                        "release": rec["cpu_submit_ms"],
                        "before_misses": before["over_budget_cpu_submit"],
                        "after_misses": rec["over_budget_cpu_submit"],
                    }
                )
        reports.append(
            {
                "id": id,
                "name": name,
                "backend": backend,
                **metadata,
                "pickers": pickers,
                "frames": timings,
                "totals": [replay_totals(folder, timings, fps) for fps in (60, 120)],
                "comparison": comparison,
            }
        )
    return reports


def markdown(reports):
    lines = [
        "# Release performance",
        "",
        "[Recorded samples](evidence/measurements.json.gz) · [Verification script](../scripts/verify_measurements.py) · [Interactive charts](https://porabuild.com/poraui/blood/docs/getting-started/performance)",
        "",
        "Blood 0.0.23. All times are measured. Values apply to the named host, fixture and build. A virtual display does not establish a physical refresh rate.",
        "",
        "## Frame budgets",
        "",
        "Each summary pools the active frames across all eight workloads. Values are in milliseconds. The final column counts every frame whose CPU plus presentation time exceeded 1000 / Hz. The JSON lists the index and duration of each overrun.",
        "",
        "| Host | Hz | Active | CPU p50 | p95 | p99 | Max | Combined p50 | p95 | p99 | Max | Misses |",
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for host in reports:
        for summary in host["totals"]:
            cpu = summary["cpu_ms"]
            both = summary["cpu_submit_ms"]
            lines.append(
                f"| {host['name']} | {summary['fps']} | {summary['rendered']} | {cpu['p50']:.4f} | {cpu['p95']:.4f} | {cpu['p99']:.4f} | {cpu['p100']:.4f} | {both['p50']:.4f} | {both['p95']:.4f} | {both['p99']:.4f} | {both['p100']:.4f} | {summary['over_budget_cpu_submit']} |"
            )
    lines += [
        "",
        "## Method",
        "",
        "Each list has 50, 200 or 1,000 selected model rows and a 10-row viewport. The editable controls match a precompiled café query against accented labels. Each sample forces invalidation after two warm passes. The hostless frames use deterministic outline text. Blood bench reports per-iteration time and allocation counts from 11 samples. The separate 11-run heap profile includes loading the rows, building the model, warming, redrawing and cleanup. RSS is in MiB. Peak heap is the profiler high-water mark.",
        "",
        "On Windows, Blood 0.0.23 reports no live-heap table. An independent build counts the requested sizes of every malloc and aligned malloc from the emitted Blood IR and their matching frees. Peak heap includes slab backing allocations. At exit, exactly one process-lifetime argument cache remains. The diagnostic checks its size using the UTF-8 argument lengths, 16 bytes per span, 16 header bytes and eight guard bytes. RSS comes from the uninstrumented process. The Windows counter has a different boundary from the POSIX live-buffer profiler.",
        "",
        "Each motion run replays timestamped inputs for three seconds on a native GPU surface after two warm presentations. CPU includes event routing, scene layout, animation and encoding. Present is the entire present_offscreen call, including any synchronous completion wait. Only active samples enter the distributions. Readback includes blocking pixel transfer and conversion from BGRA to RGBA. PNG encoding and frame digests are outside the measured interval.",
        "",
        "A separate instrumented pass measures native submission and completion. Metal reports encode and commit followed by a command-buffer completion wait. The D3D12 wait ends when the signaled fence completes. Linux measures the blocking wgpu-native device poll after queue submission. The replay must have the same active frames as its uninstrumented counterpart. These waits are already included in the elapsed presentation time.",
        "",
        "Each budget is 1000 / Hz ms. Misses are counts over that threshold. Percentiles use the nearest-rank convention. The companion [JSON](performance.json) contains all percentiles, idle counts, per-process setup allocations and the 11-process direct versus memoized comparisons. [Reproduction steps](../.claude/skills/performance/SKILL.md) and [input scripts](../scripts/workloads) are included.",
        "",
    ]
    for report in reports:
        lines += ["## " + report["name"] + " · " + report["backend"], ""]
        if "hardware" in report:
            hw = report["hardware"]
            lines += [
                f"Physical Windows {hw['windows']} · {hw['ram_bytes'] / 2**30:g} GiB RAM · driver {hw['driver']}.",
                "",
            ]
        lines += [
            "### Picker redraws",
            "",
            "| Control | Rows | Median µs | Min–max µs | Allocs/iter | Peak heap MiB | Peak RSS MiB | Exit live B |",
            "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
        ]
        for r in report["pickers"]:
            lines.append(
                f"| {r['name']} | {r['rows']} | {r['median']:.3f} | {r['min']:.3f}–{r['max']:.3f} | {r['allocations']:.0f} | {r['heap'] / 1048576:.2f} | {r['rss'] / 1048576:.2f} | {r['live']} |"
            )
        for hz in [60, 120]:
            lines += [
                "",
                f"### {hz} Hz replay · milliseconds",
                "",
                "| Workload | Active | CPU p50 | p95 | p99 | Max | Present p95 | CPU + present p95 | Submit p95 | Wait p95 | Readback p95 | CPU misses | CPU + present misses |",
                "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
            ]
            for r in report["frames"]:
                if r["fps"] != hz:
                    continue
                cpu = r["cpu_ms"]
                wait = r.get("native_wait_ms") or r["fence_ms"]
                encode = r.get("native_encode_ms") or r["host_reported_ms"]
                fence = "—" if not wait else f"{wait['p95']:.4f}"
                lines.append(
                    f"| {r['name']} | {r['rendered']} | {cpu['p50']:.4f} | {cpu['p95']:.4f} | {cpu['p99']:.4f} | {cpu['p100']:.4f} | {r['submit_ms']['p95']:.4f} | {r['cpu_submit_ms']['p95']:.4f} | {encode['p95']:.4f} | {fence} | {r['readback_ms']['p95']:.4f} | {r['over_budget_cpu']} | {r['over_budget_cpu_submit']} |"
                )
            samples = [f for f in report["frames"] if f["fps"] == hz]
            misses = sum(f["over_budget_cpu_submit"] for f in samples)
            rendered = sum(f["rendered"] for f in samples)
            lines += [
                "",
                f"CPU plus presentation exceeded the {1000 / hz:.3f} ms budget on **{misses} of {rendered} active frames**. Allocation totals include input, mount and resize events as well as steady redraws.",
                "",
                "| Workload | Combined p50 | p95 | p99 | Max | Frames with allocations | Allocations |",
                "| --- | ---: | ---: | ---: | ---: | ---: | ---: |",
            ]
            for r in samples:
                total = r["cpu_submit_ms"]
                lines.append(
                    f"| {r['name']} | {total['p50']:.4f} | {total['p95']:.4f} | {total['p99']:.4f} | {total['p100']:.4f} | {r['frames_with_allocations']} | {r['heap_allocations']} |"
                )
        if report["comparison"]:
            lines += [
                "",
                "### Renderer comparison at 120 Hz",
                "",
                "CPU plus presentation time in ms at unchanged logical size and scale.",
                "",
                "| Workload | Stock p95 | Release p95 | Stock misses | Release misses |",
                "| --- | ---: | ---: | ---: | ---: |",
            ]
            for row in report["comparison"]:
                if row["fps"] == 120:
                    lines.append(
                        f"| {row['workload']} | {row['stock']['p95']:.4f} | {row['release']['p95']:.4f} | {row['before_misses']} | {row['after_misses']} |"
                    )
        lines += [""]
    return "\n".join(lines)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("--site", type=Path)
    parser.add_argument(
        "--update-windows",
        action="store_true",
        help="Keep the published Mac and Linux results",
    )
    parser.add_argument(
        "--complete",
        action="store_true",
        help="Require all platforms and internal waits",
    )
    args = parser.parse_args()
    reports = render(args.source, args.update_windows)
    if (args.complete or args.update_windows) and (
        len(reports) != 3
        or any(not r.get("native_wait_ms") for host in reports for r in host["frames"])
    ):
        raise SystemExit("Missing platform results or exact GPU completion timings")
    if not reports:
        raise SystemExit("No measured hosts")
    body = json.dumps(reports, indent=2, ensure_ascii=False) + "\n"
    (ROOT / "docs/performance.md").write_text(
        markdown(reports), encoding="utf-8", newline="\n"
    )
    (ROOT / "docs/performance.json").write_text(body, encoding="utf-8", newline="\n")
    if args.site:
        (args.site / "app/poraui-blood/performance.json").write_text(
            body, encoding="utf-8", newline="\n"
        )
    print("Measured hosts", ", ".join(r["name"] for r in reports))
