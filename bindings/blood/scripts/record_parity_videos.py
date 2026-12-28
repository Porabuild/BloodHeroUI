#!/usr/bin/env python3
"""Render deterministic 3 second, 60 fps native clips and full-resolution four-stop strips."""

import argparse
import hashlib
import itertools
import json
import subprocess
from pathlib import Path

from PIL import Image, ImageChops, ImageStat

ROOT = Path(__file__).resolve().parents[1]
SCENES = (
    "buttons",
    "surfaces",
    "forms",
    "forms-inputs",
    "navigation",
    "navigation-extras",
    "overlays",
    "states",
)


def inspect(video, strip, w, h):
    meta = json.loads(
        subprocess.check_output(
            [
                "ffprobe",
                "-v",
                "error",
                "-select_streams",
                "v:0",
                "-show_entries",
                "stream=codec_name,width,height,avg_frame_rate,nb_frames",
                "-of",
                "json",
                str(video),
            ]
        )
    )["streams"][0]
    if meta["codec_name"] != "h264" or (
        meta["width"],
        meta["height"],
        meta["avg_frame_rate"],
        meta["nb_frames"],
    ) != (
        w,
        h,
        "60/1",
        "180",
    ):
        raise ValueError(f"Unexpected recording metadata {meta}")
    with Image.open(strip) as image:
        if image.size != (w * 4, h):
            raise ValueError(f"Invalid strip {image.size}")
        frames = [
            image.crop((w * i, 0, w * (i + 1), h)).convert("RGB") for i in range(4)
        ]
        changes = [
            ImageChops.difference(a, b).getbbox() for a, b in itertools.pairwise(frames)
        ]
        if not any(changes):
            raise ValueError(f"Replay rendered no changes in {video.name}")
    # Decode the actual stream. A valid container and frame count alone cannot
    # catch a strip picked from the wrong clip or a failed color conversion.
    frames_at = [0, 44, 89, 179]
    decoded = subprocess.check_output(
        [
            "ffmpeg",
            "-nostdin",
            "-v",
            "error",
            "-threads",
            "2",
            "-i",
            video,
            "-vf",
            "select=" + "+".join(f"eq(n\\,{n})" for n in frames_at),
            "-fps_mode",
            "passthrough",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
            "-threads",
            "1",
            "-",
        ]
    )
    n = w * h * 3
    if len(decoded) != 4 * n:
        raise ValueError(f"Missing encoded inspection frames in {video.name}")
    errors = []
    for i, original in enumerate(frames):
        compressed = Image.frombytes("RGB", (w, h), decoded[i * n : (i + 1) * n])
        diff = ImageChops.difference(original, compressed)
        errors.append(round(sum(ImageStat.Stat(diff).mean) / 3, 4))
    if max(errors) > 5:
        raise ValueError(
            f"Unexpected compression or color difference in {video.name}: {errors}"
        )
    return dict(
        **meta,
        inspected_frames=frames_at,
        decoded_mae=errors,
        sha256=hashlib.sha256(video.read_bytes()).hexdigest(),
        strip_sha256=hashlib.sha256(strip.read_bytes()).hexdigest(),
        changed_bounds=changes,
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--theme", choices=["dark", "light"], default="dark")
    parser.add_argument(
        "--scale",
        type=int,
        choices=(1, 2),
        default=1,
        help="Native backing scale of the 1200×800 point gallery. Use 2 for 2400×1600.",
    )
    parser.add_argument(
        "--accent",
        default="default-blue",
        help="Native preset ID. Use blood-red for the website.",
    )
    parser.add_argument("--only", type=int, choices=range(1, 9), action="append")
    parser.add_argument(
        "--verify-only",
        action="store_true",
        help="Recheck saved MP4s and contact strips",
    )
    args = parser.parse_args()
    args.out.mkdir(exist_ok=True, parents=True)
    scripts = sorted((ROOT / "scripts/video_scripts").glob("*.json"))
    if len(scripts) != len(SCENES):
        raise SystemExit("Missing video script")
    records = []
    for index, (script, scene) in enumerate(zip(scripts, SCENES), 1):
        if args.only and index not in args.only:
            continue
        print(f"{script.name} · {scene}", flush=True)
        clip = args.out / (script.stem + ".mp4")
        strip = args.out / (script.stem + ".png")
        if not args.verify_only:
            subprocess.run(
                [
                    str(args.bin.resolve()),
                    "--scene",
                    scene,
                    "--theme",
                    args.theme,
                    "--accent",
                    args.accent,
                    "--size",
                    "1200x800",
                    "--scale",
                    str(args.scale),
                    "--fps",
                    "60",
                    "--frames",
                    "180",
                    "--script",
                    str(script),
                    "--video",
                    str(clip.resolve()),
                    "--strip",
                    str(strip.resolve()),
                ],
                check=True,
            )
        records.append(
            dict(
                name=script.stem,
                scene=scene,
                theme=args.theme,
                accent=args.accent,
                **inspect(clip, strip, 1200 * args.scale, 800 * args.scale),
            )
        )
    if not args.only:
        (args.out / "clips.json").write_text(json.dumps(records, indent=2) + "\n")


if __name__ == "__main__":
    main()
