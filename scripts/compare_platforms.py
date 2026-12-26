#!/usr/bin/env python3
"""Compare already captured native PNGs without rendering any missing input locally."""

import argparse
import json
from itertools import combinations
from pathlib import Path
from statistics import median

from compare_captures import compare
from PIL import Image
from pixel_parity import SIZES, filename, group, metrics
from scenes import SCENES

HOSTS = {
    "macos": "macOS · Metal",
    "windows": "Windows x64 · D3D12",
    "linux": "Linux ARM64 · Vulkan",
}


def differences(paths, scale, output):
    images = [
        (scene, name, filename(scene, name))
        for scene in SCENES
        for name in ("light", "dark")
    ]
    if len({v.resolve() for v in paths.values()}) != len(HOSTS):
        raise ValueError("Supply separate native capture directories")
    for host, folder in paths.items():
        missing = {file for _, _, file in images} - {
            p.name for p in folder.glob("*.png")
        }
        if missing:
            raise ValueError(
                f"{host} missing {len(missing)} renders, including {min(missing)}"
            )
        for scene, _, file in images:
            with Image.open(folder / file) as im:
                if im.size != tuple(x * scale for x in SIZES[group(scene)]):
                    raise ValueError(f"Unexpected backing scale for {host}/{file}")
    rows = []
    summary = []
    review = set()
    for left, right in combinations(HOSTS, 2):
        pairs = []
        for scene, appearance, file in images:
            diff = metrics(paths[right] / file, paths[left] / file)
            row = {
                "pair": left + "-" + right,
                "scene": scene,
                "appearance": appearance,
                "mae": diff["mae"],
                "foreground_mae": diff["foreground_mae"],
                "mask_iou": diff["mask_iou"],
                "identical": diff["identical"],
            }
            pairs.append(row)
        rows.extend(pairs)
        for family in SIZES:
            items = [entry for entry in pairs if group(entry["scene"]) == family]
            worst = max(items, key=lambda item: item["mae"])
            review.add(filename(worst["scene"], worst["appearance"]))
            summary.append(
                {
                    "pair": worst["pair"],
                    "family": family,
                    "samples": len(items),
                    "median_mae": round(median(entry["mae"] for entry in items), 4),
                    "median_mask_iou": round(
                        median(entry["mask_iou"] for entry in items), 4
                    ),
                    "identical": sum(entry["identical"] for entry in items),
                    "maximum_mae": worst["mae"],
                    "maximum_file": filename(worst["scene"], worst["appearance"]),
                }
            )
        print(left, right, scale, "×", len(pairs), "paired images", flush=True)
    output.mkdir(exist_ok=True, parents=True)
    for name in sorted(review | {"overview-light.png", "overview-dark.png"}):
        compare(
            [(HOSTS[k], folder / name) for k, folder in paths.items()], output / name
        )
    body = {"scale": scale, "summary": summary, "pairs": rows}
    (output / "differences.json").write_text(
        json.dumps(body, ensure_ascii=False, indent=2) + "\n"
    )
    print(f"{len(rows)} comparisons, {len(review)} worst-case proof sheets")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in HOSTS:
        parser.add_argument("--" + name, required=True, type=Path)
    parser.add_argument("--scale", choices=[1, 2], type=int, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    differences({k: getattr(args, k) for k in HOSTS}, args.scale, args.out)
