#!/usr/bin/env python3
"""Archive portable, content-free counters and independently recompute the release tables."""

import argparse
import gzip
import json
from pathlib import Path
from statistics import median

from frame_bench import CASES, describe, distribution, host_samples
from measure import summarize
from performance_report import (
    CONTROLS,
    LABELS,
    ROOT,
    markdown,
    pooled,
    windows_backend,
    windows_hardware,
)

DATA = ROOT / "docs/evidence/measurements.json.gz"
COLUMNS = [
    "active",
    "cpu_ns",
    "submit_ns",
    "read_ns",
    "host_gpu_us",
    "fence_ns",
    "allocations",
    "nodes",
]
REPEATS = [
    "name",
    "rows",
    "memo",
    "iterations",
    "elapsed_ns",
    "peak_rss_bytes",
    "nodes",
    "semantics",
    "digest",
    "allocations",
    "allocated_bytes",
]


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def unpack(path):
    with gzip.open(path, "rb") as source:
        return json.loads(source.read(16 * 1024 * 1024))


def pack(root, update_windows=False):
    # Include only explicit fields. Full GUI traces can carry paths, text and identifiers.
    contents = {"frame_columns": COLUMNS, "redraw_columns": REPEATS, "hosts": {}}
    if update_windows:
        contents = unpack(DATA)
    for name in ("windows",) if update_windows else LABELS:
        folder = root / name
        redraws = folder / "measure"
        frames = {}
        for workload in CASES:
            for fps in (60, 120):
                key = f"{workload}-{fps}"
                source = folder / "motion"
                rows = read(source / (key + ".json"))
                backend, samples = host_samples(
                    (source / (key + ".gpu.log")).read_text(),
                    sum(r["active"] for r in rows),
                )
                entry = {
                    "frames": [[r[col] for col in COLUMNS] for r in rows],
                    "backend": backend,
                    "encode_us": [n for n, _ in samples],
                    "wait_us": [n for _, n in samples],
                }
                if name != "macos":
                    stock = read(folder / "stock" / (key + ".json"))
                    entry["stock"] = [[r[col] for col in COLUMNS] for r in stock]
                frames[key] = entry
        cases = {}
        for r in read(redraws / "blood-bench.json")["benchmarks"]:
            stats = r["stats"]
            cases[r["name"].removeprefix("benchmarks.bench_")] = {
                "iterations": stats["iters_per_sample"],
                "batch_ns": r["batch_ns"],
                "allocations": stats["allocs_per_iter"],
            }
        for r in read(redraws / "pickers.json"):
            profile = r["profile"]
            case = cases[r["name"] + "_" + str(r["rows"])]
            case["profile"] = {
                k: profile[k]
                for k in (
                    "runs",
                    "peak_bytes",
                    "rss_bytes",
                    "heap_allocs",
                    "live_bytes",
                    "dropped",
                    "incomplete",
                )
            }
            case["profile"]["argv_bytes"] = profile.get("argument_cache_bytes", 0)
        contents["hosts"][name] = {
            "motion": frames,
            "bench": cases,
            "redraws": [
                [r[col] for col in REPEATS] for r in read(redraws / "samples.json")
            ],
        }
        if name == "windows":
            contents["hosts"][name]["hardware"] = windows_hardware(folder)
    return contents


def expand(rows):
    return [
        dict(frame=i, **dict(zip(COLUMNS, row, strict=True)))
        for i, row in enumerate(rows)
    ]


def verify(contents, reports, *, archived_vm=False):
    if set(contents["hosts"]) != {report["id"] for report in reports}:
        raise ValueError("Host inventory differs")
    if contents["frame_columns"] != COLUMNS or contents["redraw_columns"] != REPEATS:
        raise ValueError("Unexpected counter schema")
    for report in reports:
        data = contents["hosts"][report["id"]]
        if report["id"] == "windows":
            if archived_vm:
                assert all(
                    f["native_source"] == "D3D12 WARP fence" for f in report["frames"]
                )
            else:
                assert report["hardware"] == data["hardware"]
                assert report["backend"] == windows_backend(
                    data["hardware"], report["frames"]
                )
        samples = [dict(zip(REPEATS, row, strict=True)) for row in data["redraws"]]
        assert len(samples) % 36 == 0 and len(samples) // 36 >= 11
        redraws = summarize(samples, len(samples) // 36)
        assert len(report["pickers"]) == len(data["bench"]) == len(redraws) == 18
        for redraw in redraws:
            case = data["bench"][redraw["name"] + "_" + str(redraw["rows"])]
            item = next(
                p
                for p in report["pickers"]
                if p["name"] == CONTROLS[redraw["name"]] and p["rows"] == redraw["rows"]
            )
            assert len(case["batch_ns"]) >= 11 and case["iterations"] > 0
            values = [t / case["iterations"] for t in case["batch_ns"]]
            assert min(values) > 0
            for key, stat in [("min", min), ("median", median), ("max", max)]:
                assert round(stat(values) / 1000, 3) == item[key], (
                    item["name"],
                    item["rows"],
                    key,
                )
            assert item["allocations"] == case["allocations"] == 0
            for mode in ("memo", "direct"):
                assert item[mode] == redraw[mode]
                assert item[mode]["allocations"] == item[mode]["allocated_bytes"] == 0
            profile = case["profile"]
            assert profile["runs"] >= 11 and not (
                profile["incomplete"] or profile["dropped"]
            )
            assert (
                item["heap"] == profile["peak_bytes"]
                and item["rss"] == profile["rss_bytes"]
            )
            assert (
                item["live"]
                == profile["live_bytes"]
                == profile["argv_bytes"]
                == item["argument_cache"]
            )
            assert item["process_allocations"] == profile["heap_allocs"]
        totals = {60: [], 120: []}
        assert len(data["motion"]) == len(report["frames"]) == len(CASES) * 2
        for f in report["frames"]:
            fps = f["fps"]
            name = f["workload"]
            raw = data["motion"][f"{name}-{fps}"]
            records = expand(raw["frames"])
            assert all(
                f[key] == value for key, value in describe(records, fps).items()
            ), (name, fps)
            assert f["native_source"] == raw["backend"]
            for field, published in [
                ("encode_us", "native_encode_ms"),
                ("wait_us", "native_wait_ms"),
            ]:
                assert len(raw[field]) == f["native_samples"] == f["rendered"]
                assert distribution([1000 * x for x in raw[field]]) == f[published]
            if report["id"] != "macos":
                stock = describe(expand(raw["stock"]), fps)
                assert stock["rendered"] == f["rendered"]
                baseline = next(
                    p
                    for p in report["comparison"]
                    if p["fps"] == fps and p["workload"] == f["name"]
                )
                assert (
                    baseline["stock"] == stock["cpu_submit_ms"]
                    and baseline["release"] == f["cpu_submit_ms"]
                )
                assert baseline["before_misses"] == stock["over_budget_cpu_submit"]
                assert baseline["after_misses"] == f["over_budget_cpu_submit"]
            totals[fps].extend(r for r in records if r["active"])
        assert [pooled(rows, hz) for hz, rows in totals.items()] == report["totals"]
        print(
            report["name"],
            len(samples),
            "redraw samples and",
            sum(map(len, totals.values())),
            "active frames verified",
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--update-windows",
        action="store_true",
        help="Replace only Windows counters in the archive",
    )
    parser.add_argument(
        "--archive",
        type=Path,
        help="Pack fresh per-host counters after generating the report",
    )
    args = parser.parse_args()
    if args.update_windows and not args.archive:
        parser.error("--update-windows requires --archive")
    reports = read(ROOT / "docs/performance.json")
    if __debug__ is False or [r["id"] for r in reports] != list(LABELS):
        raise SystemExit("Require ordinary Python assertions and all three platforms")
    if markdown(reports) != (ROOT / "docs/performance.md").read_text(encoding="utf-8"):
        raise SystemExit("Regenerate the published tables from the release counters")
    vm = unpack(DATA.with_name("windows-vm.json.gz"))
    print("Archived Windows VM")
    verify(vm, [vm["report"]], archived_vm=True)
    if args.archive:
        data = pack(args.archive, args.update_windows)
        verify(data, reports)
        payload = json.dumps(data, separators=(",", ":")).encode()
        DATA.write_bytes(gzip.compress(payload, mtime=0))
    else:
        verify(unpack(DATA), reports)
