#!/usr/bin/env python3
"""Compare GPU output byte-for-byte, including intermediate and interrupted animation frames."""

import argparse
import json
import subprocess as sp
from pathlib import Path
from tempfile import TemporaryDirectory

from frame_bench import CASES, ROOT
from scenes import SCENES


def trace(binary, name, fps, path, scale, theme):
    scene, script, size = CASES[name]
    sp.run(
        [
            binary.resolve(),
            "--scene",
            scene,
            "--theme",
            theme,
            "--fps",
            str(fps),
            "--frames",
            str(fps * 3),
            "--size",
            size,
            "--scale",
            str(scale),
            "--script",
            ROOT / "scripts/workloads" / (script + ".json"),
            "--trace",
            path,
            "--trace-pixels",
        ],
        check=True,
    )
    data = json.loads(path.read_text())
    if len(data) != fps * 3 or not all(len(s["rgba_digest"]) == 64 for s in data):
        raise ValueError(f"Incomplete pixel trace {path}")
    if len({s["rgba_digest"] for s in data}) < 2:
        raise ValueError(f"Static animation in {name}, {fps} Hz")
    return data


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path, required=True)
    parser.add_argument("--candidate", type=Path, required=True)
    parser.add_argument("--reference-bench", type=Path, required=True)
    parser.add_argument("--candidate-bench", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--fps", type=int, choices=(60, 120), action="append")
    parser.add_argument("--scale", type=int, choices=(1, 2), default=1)
    parser.add_argument("--theme", choices=("dark", "light"), default="light")
    parser.add_argument("--case", choices=CASES, action="append")
    parser.add_argument(
        "--stills",
        action="store_true",
        help="Also compare every scene in both appearances",
    )
    parser.add_argument(
        "--keep-stills",
        action="store_true",
        help="Keep candidate PNGs for cross-platform comparison",
    )
    args = parser.parse_args()
    args.out.mkdir(exist_ok=True, parents=True)
    report = []
    for fps in args.fps or [60, 120]:
        for name in args.case or CASES:
            pair = (
                (args.reference_bench, args.candidate_bench)
                if name in ("table", "listbox")
                else (args.reference, args.candidate)
            )
            left, right = [
                trace(
                    binary,
                    name,
                    fps,
                    args.out / f"{name}-{fps}-{mode}.json",
                    args.scale,
                    args.theme,
                )
                for binary, mode in zip(pair, ["stock", "release"])
            ]
            fields = (
                "active",
                "nodes",
                "semantics",
                "keyboard_focus",
                "ring",
                "wants_frame",
                "rgba_digest",
            )
            bad = [
                i
                for i, (before, after) in enumerate(zip(left, right))
                if any(before[key] != after[key] for key in fields)
            ]
            print(
                name,
                fps,
                len(left),
                "frames, differences",
                len(bad),
                bad[:5],
                flush=True,
            )
            report.append(
                {"workload": name, "hz": fps, "frames": len(left), "different": bad}
            )
    if args.stills or args.keep_stills:
        bad = []
        captures = args.out / "gallery"
        if args.keep_stills:
            captures.mkdir(exist_ok=True)
        with TemporaryDirectory(prefix="hero-check-") as tmp:
            for scene in SCENES:
                for theme in ["light", "dark"]:
                    name = scene.replace(":", "-") + "-" + theme
                    a, b = [
                        Path(tmp) / (label + ".png") for label in ("stock", "release")
                    ]
                    for target, app in zip((a, b), (args.reference, args.candidate)):
                        sp.run(
                            [
                                app.resolve(),
                                "--scene",
                                scene,
                                "--theme",
                                theme,
                                "--scale",
                                str(args.scale),
                                "--snap",
                                target,
                            ],
                            check=True,
                        )
                    release = b.read_bytes()
                    if args.keep_stills:
                        (captures / (name + ".png")).write_bytes(release)
                    if a.read_bytes() != release:
                        bad.append(name)
                        for p in (a, b):
                            (args.out / (name + "-" + p.name)).write_bytes(
                                p.read_bytes()
                            )
        report.append(
            {"workload": "gallery", "frames": 2 * len(SCENES), "different": bad}
        )
        print(2 * len(SCENES), "stills, differences", len(bad), flush=True)
    (args.out / "comparisons.json").write_text(json.dumps(report, indent=2) + "\n")
    if any(entry["different"] for entry in report):
        raise SystemExit("GPU regression in one or more samples")


if __name__ == "__main__":
    main()
