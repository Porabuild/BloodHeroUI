#!/usr/bin/env python3
"""Render native scenes, validate their contents, and compare real Rune and Blood pixels."""

import argparse
import json
import statistics
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from compare_captures import compare
from PIL import Image, ImageChops, ImageStat
from scenes import CATALOG, SCENES

SIZES = {
    "shell": (1200, 800),
    "tile": (624, 361),
    "state": (624, 361),
    "focused": (726, 420),
}


def group(name):
    return name.split(":")[0] if ":" in name else "shell"


# A still taken on the first frame would catch a chart before its marks grow in.
CHARTS = {entry["slug"] for entry in CATALOG if entry["group"] == "charts"}


def is_chart(scene):
    slug = scene.rpartition(":")[2]
    return scene == "charts" or slug.partition("-")[0] in CHARTS


def filename(scene, theme):
    return f"{scene.replace(':', '-')}-{theme}.png"


def render(binary, directory, scene, theme, scale=1, rune=False, accent="default-blue"):
    png = directory / filename(scene, theme)
    width, height = SIZES[group(scene)]
    cmd = [
        str(binary),
        "--scene",
        scene,
        "--theme",
        theme,
        "--size",
        f"{width}x{height}",
        "--scale",
        str(scale),
    ]
    if rune:
        cmd += ["--settle"]
    else:
        cmd += ["--accent", accent, "--trace", str(png.with_suffix(".json"))]
        if is_chart(scene):
            cmd += ["--motion", "instant"]
    run = subprocess.run(
        cmd + ["--snap", str(png)], capture_output=True, check=False, timeout=60
    )
    if run.returncode:
        raise RuntimeError(
            f"{scene} {theme} exit {run.returncode}: {run.stderr.decode(errors='replace')[-1400:]}"
        )
    return png


def rgb(png):
    with Image.open(png) as im:
        im.load()
        if im.mode == "RGBA" and im.getchannel("A").getextrema()[0] < 255:
            raise ValueError(f"Unexpected transparency in opaque stage {png}")
        return im.convert("RGB")


def mask(im):
    delta = ImageChops.difference(im, Image.new("RGB", im.size, im.getpixel((0, 0))))
    r, g, b = delta.split()
    return ImageChops.lighter(r, ImageChops.lighter(g, b)).point(
        lambda p: 255 if p > 5 else 0
    )


def metrics(frame, reference=None):
    im = rgb(frame)
    fg = mask(im)
    bounds = fg.getbbox()
    if not bounds:
        raise ValueError(f"No visible content in {frame.name}")
    row = {"file": frame.name, "bounds": bounds, "foreground": fg.histogram()[255]}
    if reference is not None:
        baseline = rgb(reference)
        if im.size != baseline.size:
            raise ValueError(
                f"Incompatible sizes {frame.name}: {im.size} vs {baseline.size}"
            )
        delta = ImageChops.difference(im, baseline)
        ref_fg = mask(baseline)
        union = ImageChops.lighter(fg, ref_fg)
        overlap = ImageChops.darker(fg, ref_fg)
        row.update(
            reference_bounds=ref_fg.getbbox(),
            mae=round(statistics.mean(ImageStat.Stat(delta).mean), 4),
            foreground_mae=round(statistics.mean(ImageStat.Stat(delta, union).mean), 4),
            mask_iou=round(
                overlap.histogram()[255] / max(1, union.histogram()[255]), 4
            ),
            identical=not delta.getbbox(),
        )
    trace = frame.with_suffix(".json")
    if trace.exists():
        samples = json.loads(trace.read_text())
        if isinstance(samples, list):
            last = samples[-1]
            row.update(
                nodes=last["nodes"],
                semantics=last["semantics"],
                moving=last["wants_frame"],
            )
            if last["nodes"] < 2:
                raise ValueError(f"No rendered tree in {frame.name}")
    return row


def run(args):
    out = args.out_dir.resolve()
    out.mkdir(parents=True, exist_ok=True)
    if args.reuse:
        prior = out / "report.json"
        if (
            not prior.is_file()
            or json.loads(prior.read_text()).get("accent") != args.accent
        ):
            raise ValueError("Reuse requires captures verified with the same accent")
    reference = args.reference_dir.resolve() if args.reference_dir else None
    if args.reference_bin:
        reference = reference or out / "reference"
        reference.mkdir(parents=True, exist_ok=True)
    if reference == out:
        raise ValueError("Blood and reference output directories must differ")
    actual = subprocess.check_output(
        [str(args.bin.resolve()), "--list-scenes"], text=True, timeout=30
    ).splitlines()
    if actual != SCENES:
        raise ValueError(
            f"Scene order or membership mismatch: {set(actual) ^ set(SCENES)}"
        )
    # Components added after the RuneHeroUI port have nothing to compare against.
    paired = set(SCENES)
    if args.reference_bin:
        paired = set(
            subprocess.check_output(
                [str(args.reference_bin.resolve()), "--list-scenes"], text=True, timeout=60
            ).splitlines()
        )
    chosen = args.scene or [
        s for s in SCENES if args.mode == "all" or group(s) == args.mode.rstrip("s")
    ]
    if not chosen or set(chosen) - set(SCENES):
        raise ValueError(f"Unknown scene in {chosen}")

    def capture(pair):
        name, theme = pair
        p = out / filename(name, theme)
        if not args.reuse or not p.exists():
            render(args.bin.resolve(), out, name, theme, args.scale, accent=args.accent)
        with Image.open(p) as im:
            expected = tuple(args.scale * d for d in SIZES[group(name)])
            if im.size != expected:
                raise ValueError(f"{p} has size {im.size}, expected {expected}")
        ref = reference / p.name if reference and name in paired else None
        if args.reference_bin and ref and not ref.exists():
            render(
                args.reference_bin.resolve(), reference, name, theme, args.scale, True
            )
        row = dict(scene=name, theme=theme, **metrics(p, ref))
        if args.compare and ref:
            compare(
                [("RuneHeroUI · " + theme, ref), ("BloodHeroUI · " + theme, p)],
                out / "comparison" / p.name,
            )
        return row

    pairs = [(s, theme) for s in chosen for theme in ["light", "dark"]]
    rows, failures = [], []
    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        futures = [pool.submit(capture, pair) for pair in pairs]
        for pair, f in zip(pairs, futures):
            try:
                rows.append(f.result())
            except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as e:
                failures.append([pair, str(e)])
                print(pair, e, flush=True)
    report = {
        "scale": args.scale,
        "accent": args.accent,
        "rows": rows,
        "failures": failures,
        "groups": {},
    }
    for kind in SIZES:
        group_rows = [r for r in rows if group(r["scene"]) == kind]
        if not group_rows:
            continue
        stats = {"captures": len(group_rows)}
        compared = [r for r in group_rows if "mae" in r]
        if compared:
            for field in ("mae", "foreground_mae", "mask_iou"):
                stats["median_" + field] = round(
                    statistics.median(r[field] for r in compared), 4
                )
            stats["identical"] = sum(r["identical"] for r in compared)
            stats["paired"] = len(compared)
        report["groups"][kind] = stats
        print(kind, stats)
    (out / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    if failures or len(rows) != len(pairs):
        raise SystemExit(f"{len(failures)} of {len(pairs)} captures failed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin", type=Path, required=True)
    parser.add_argument("--out-dir", type=Path, default=Path("artifacts/parity"))
    parser.add_argument("--reference-dir", type=Path)
    parser.add_argument("--reference-bin", type=Path)
    parser.add_argument("--compare", action="store_true")
    parser.add_argument(
        "--accent",
        default="default-blue",
        help="Native preset ID. Use blood-red for the website.",
    )
    parser.add_argument("--scale", type=int, choices=(1, 2), default=1)
    parser.add_argument(
        "--mode", choices=("all", "shell", "tiles", "states", "focused"), default="all"
    )
    parser.add_argument("--scene", action="append")
    parser.add_argument(
        "--reuse", action="store_true", help="Recompute metrics on existing captures"
    )
    parser.add_argument(
        "--jobs",
        type=int,
        choices=range(1, 7),
        default=1,
        help="Parallel renders. CI stays at 1 or 2; use up to 6 on a local workstation",
    )
    run(parser.parse_args())
