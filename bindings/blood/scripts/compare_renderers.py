#!/usr/bin/env python3
"""Alternate two release renderers and retain the distribution of every replay."""

import json
import subprocess as sp
from argparse import ArgumentParser
from pathlib import Path
from statistics import median

from frame_bench import CASES, ROOT, describe


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--before", type=Path, required=True)
    parser.add_argument("--after", type=Path, required=True)
    parser.add_argument("--case", choices=CASES, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--runs", type=int, default=11)
    args = parser.parse_args()
    if args.runs < 11:
        parser.error("Use at least 11 independent runs")
    scene, script, size = CASES[args.case]
    args.out.mkdir(exist_ok=True, parents=True)
    for fps in [60, 120]:
        runs = {"before": [], "after": []}
        reference = None
        for n in range(args.runs):
            order = list(runs) if n % 2 == 0 else list(reversed(runs))
            for variant in order:
                app = args.before if variant == "before" else args.after
                trace = args.out / f"{variant}-{args.case}-{fps}-{n}.json"
                sp.run(
                    [
                        app.resolve(),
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
                        ROOT / "scripts/workloads" / (script + ".json"),
                        "--trace",
                        trace.resolve(),
                    ],
                    check=True,
                )
                samples = json.loads(trace.read_text())
                signature = [
                    (
                        s["frame"],
                        s["active"],
                        s["nodes"],
                        s["semantics"],
                        s["wants_frame"],
                    )
                    for s in samples
                ]
                if reference is None:
                    reference = signature
                if len(samples) != fps * 3 or signature != reference:
                    raise RuntimeError(f"Replay drift in {trace.name}")
                runs[variant].append(describe(samples, fps))
            print(
                args.case,
                fps,
                n + 1,
                "p95",
                *[runs[v][-1]["cpu_submit_ms"]["p95"] for v in runs],
                flush=True,
            )
        for variant, rows in runs.items():
            timings = [r["cpu_submit_ms"]["p95"] for r in rows]
            print(
                variant,
                fps,
                "median of p95",
                median(timings),
                "min",
                min(timings),
                "max",
                max(timings),
                "over budget",
                sum(r["over_budget_cpu_submit"] for r in rows),
                flush=True,
            )
        (args.out / f"{args.case}-{fps}-summary.json").write_text(
            json.dumps(runs, indent=2) + "\n"
        )


if __name__ == "__main__":
    main()
