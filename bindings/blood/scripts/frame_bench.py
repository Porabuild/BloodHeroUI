#!/usr/bin/env python3
"""Replay 3-second workloads at both clock rates with the real native GPU host."""

import json
import math
import os
import re
import subprocess
from argparse import ArgumentParser
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
# A separate scene per gesture makes idle gaps visible instead of combining unrelated loops.
CASES = {
    "buttons": ("buttons", "actions", "1200x800"),
    "switch": ("focused:switch", "switch", "726x420"),
    "tabs": ("focused:tabs", "tabs", "726x420"),
    "overlays": ("overlays", "layers", "1200x800"),
    "accordion": ("focused:accordion", "accordion", "726x420"),
    "listbox": ("listbox", "scroll", "726x600"),
    "table": ("table", "scroll", "726x600"),
    "theme": ("overview", "theme", "1200x800"),
}


def distribution(series):
    if not series:
        return None
    samples = sorted(series)
    return {
        f"p{q}": round(samples[math.ceil(q * len(samples) / 100) - 1] / 1e6, 5)
        for q in (50, 95, 99, 100)
    }


def describe(records, fps):
    if len(records) != fps * 3 or any(s["frame"] != i for i, s in enumerate(records)):
        raise ValueError(f"Expected a contiguous three-second replay at {fps} Hz")
    active = [sample for sample in records if sample["active"]]
    if not active:
        raise ValueError("Workload submitted no frames")
    duration = 1e9 / fps
    cpu = [f["cpu_ns"] for f in active]
    submit = [f["submit_ns"] for f in active]
    pipeline = [f["cpu_ns"] + f["submit_ns"] for f in active]
    return {
        "samples": len(records),
        "rendered": len(active),
        "idle": len(records) - len(active),
        "cpu_ms": distribution(cpu),
        "submit_ms": distribution(submit),
        "cpu_submit_ms": distribution(pipeline),
        "host_reported_ms": distribution([s["host_gpu_us"] * 1000 for s in active]),
        "fence_ms": distribution(
            [s["fence_ns"] for s in active if s["fence_ns"] is not None]
        ),
        "fence_samples": sum(s["fence_ns"] is not None for s in active),
        "readback_ms": distribution([s["read_ns"] for s in active]),
        "over_budget_cpu": sum(t > duration for t in cpu),
        "over_budget_cpu_submit": sum(t > duration for t in pipeline),
        "overruns": [
            {
                "frame": f["frame"],
                "cpu_ns": f["cpu_ns"],
                "submit_ns": f["submit_ns"],
                "total_ns": f["cpu_ns"] + f["submit_ns"],
            }
            for f in active
            if (f["cpu_ns"] + f["submit_ns"]) * fps > 1_000_000_000
        ],
        "frames_with_allocations": sum(s["allocations"] > 0 for s in active),
        "heap_allocations": sum(s["allocations"] for s in active),
        "peak_nodes": max(s["nodes"] for s in active),
    }


def host_samples(log, rendered):
    """Read completion waits inside native present_offscreen. Exclude both warm passes."""
    groups = []
    if "ui metal trace:" in log:
        source = "Metal command-buffer completion"
        for line in log.splitlines():
            if "ui metal trace:" not in line:
                continue
            fields = dict(re.findall(r"(\w+)=([0-9/]+)", line))
            n = int(fields["n"])
            if n == 0:
                continue
            if (
                int(fields["drops"]) != 0
                or n not in (1, 2)
                or fields.get("offscreen") != "1"
            ):
                raise ValueError(f"Unexpected Metal interval: {line}")
            # The nearest-rank p50 and maximum of a pair are its exact two
            # observations. We need the distribution, not their order.
            pairs = []
            for key in ("encode_commit_us", "offscreen_us"):
                quantiles = list(map(int, fields[key].split("/")))
                pairs.append([quantiles[0], quantiles[3]][:n])
            groups.extend(zip(*pairs))
    else:
        hits = re.findall(
            r"hero gpu: backend=(\w+) submit_us=(\d+) fence_us=(\d+)", log
        )
        if not hits:
            raise ValueError(
                "Missing native wait telemetry. Build with the native release scripts."
            )
        if any(backend != hits[0][0] for backend, _, _ in hits):
            raise ValueError("Mixed renderers in native wait telemetry")
        source = {
            "warp": "D3D12 WARP fence",
            "d3d12": "D3D12 hardware fence",
            "vulkan": "wgpu-native blocking device poll",
        }[hits[0][0]]
        groups = [(int(submit), int(wait)) for _, submit, wait in hits]
    if len(groups) != rendered + 2:
        raise ValueError(
            f"Native trace covers {len(groups)} submissions. Expected {rendered + 2} including warmup"
        )
    return source, groups[2:]


def host_timings(log, rendered):
    source, samples = host_samples(log, rendered)
    return {
        "native_source": source,
        "native_samples": rendered,
        "native_encode_ms": distribution([1000 * x for x, _ in samples]),
        "native_wait_ms": distribution([1000 * x for _, x in samples]),
    }


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--gallery", required=True, type=Path)
    parser.add_argument("--bench", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--case", choices=CASES, action="append")
    parser.add_argument("--summarize", action="store_true")
    parser.add_argument(
        "--gate",
        action="store_true",
        help="Save every observation and fail on any CPU plus presentation budget miss",
    )
    parser.add_argument(
        "--gpu-trace",
        action="store_true",
        help="Collect a separate native completion-wait replay",
    )
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    results = []
    for fps in (60, 120):
        for name in args.case or CASES:
            scene, script, size = CASES[name]
            exe = args.bench if name in ("table", "listbox") else args.gallery
            trace = args.out / f"{name}-{fps}.json"
            command = [
                str(exe.resolve()),
                "--scene",
                scene,
                "--theme",
                "light",
                "--fps",
                str(fps),
                "--frames",
                str(fps * 3),
                "--size",
                size,
                "--scale",
                "1",
                "--script",
                str(ROOT / "scripts/workloads" / (script + ".json")),
                "--trace",
                str(trace.resolve()),
            ]
            if not args.summarize:
                subprocess.run(command, check=True)
            data = json.loads(trace.read_text())
            if len(data) != fps * 3:
                raise RuntimeError(f"{trace} missing frames")
            record = dict(
                workload=name, scene=scene, size=size, fps=fps, **describe(data, fps)
            )
            if args.gpu_trace:
                native = trace.with_suffix(".gpu.json")
                log = trace.with_suffix(".gpu.log")
                if not args.summarize:
                    env = dict(
                        os.environ, BLOOD_UI_METAL_TRACE="2", BLOODHERO_TRACE_GPU="1"
                    )
                    with log.open("wb") as output:
                        sp = subprocess.run(
                            command[:-1] + [str(native.resolve())],
                            env=env,
                            stderr=output,
                            check=False,
                        )
                    if sp.returncode:
                        raise RuntimeError(
                            f"Native timing replay failed: {log.read_text()[-800:]}"
                        )
                repeats = json.loads(native.read_text())
                if [row["active"] for row in repeats] != [
                    row["active"] for row in data
                ]:
                    raise RuntimeError(f"Inconsistent replay activity for {name} {fps}")
                record.update(host_timings(log.read_text(), record["rendered"]))
            print(
                name,
                fps,
                record["rendered"],
                "active frames",
                record["cpu_ms"],
                "CPU ms,",
                record["over_budget_cpu"],
                "over budget",
                flush=True,
            )
            results.append(record)
    (args.out / "pacing.json").write_text(json.dumps(results, indent=2) + "\n")
    if args.gate:
        failures = [
            f"{r['workload']} {r['fps']} Hz, {len(r['overruns'])}/{r['rendered']} over budget"
            for r in results
            if r["overruns"]
        ]
        if failures:
            raise SystemExit("\n".join(failures))
        print("All submitted frames met the requested CPU plus presentation budgets.")


if __name__ == "__main__":
    main()
