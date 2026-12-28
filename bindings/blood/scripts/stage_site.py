#!/usr/bin/env python3
"""Stage public, checked gallery outputs and source-backed reference files for Porabuild/website."""

import argparse
import gzip
import hashlib
import io
import json
import shutil
import subprocess
import sys
import tarfile
from pathlib import Path

from scenes import ROOT, SCENES

FILES = (
    "index.html",
    "gallery.css",
    "inter-latin.woff2",
    "bridge.js",
    "surface.wasm",
    "ui.wgsl",
    "host.js",
    "render.js",
    "editor.js",
    "window.js",
    "abi.js",
    "atlas.js",
    "frost.js",
    "triangles.js",
    "trap.js",
    "NOTICE.txt",
    "bundle.json",
)


def archive(source, target):
    # Deterministic metadata keeps release and website archives comparable.
    with (
        target.open("wb") as dest,
        gzip.GzipFile(filename="", fileobj=dest, mode="wb", mtime=0) as compressed,
        tarfile.open(fileobj=compressed, mode="w") as package,
    ):
        for name in FILES:
            data = (source / name).read_bytes()
            info = tarfile.TarInfo(name)
            info.size = len(data)
            info.mode = 0o644
            package.addfile(info, io.BytesIO(data))
    return hashlib.sha256(target.read_bytes()).hexdigest()


def copy(src, dest):
    dest.parent.mkdir(exist_ok=True, parents=True)
    shutil.copyfile(src, dest)


def check_brand(directory, scenes):
    # Inspect rendered pixels in addition to the declared capture flags.
    # Allow for quantization on different native backends.
    from PIL import Image

    for theme, accent in (("light", (190, 24, 53)), ("dark", (217, 30, 62))):
        for scene in scenes:
            path = directory / f"{scene}-{theme}.png"
            with Image.open(path) as image:
                colors = image.convert("RGB").getcolors(image.width * image.height)
                count = sum(
                    n
                    for n, rgb in colors
                    if all(abs(a - b) <= 2 for a, b in zip(rgb, accent, strict=True))
                )
            if count < 500:
                raise ValueError(f"Missing Blood Red in {path.name}")


def directory_digest(folder, count):
    files = sorted(folder.glob("*.png")) + sorted(folder.glob("*.mp4"))
    if len(files) != count:
        raise ValueError(f"Expected {count} preview assets in {folder.name}")
    digest = hashlib.sha256()
    for file in sorted(files):
        digest.update(file.name.encode() + b"\0")
        digest.update(hashlib.sha256(file.read_bytes()).digest())
    return digest.hexdigest()


def stage_clips(source, destination, scale):
    from record_parity_videos import SCENES as REPLAYS
    from record_parity_videos import inspect

    scripts = sorted((ROOT / "scripts/video_scripts").glob("*.json"))
    expected = [(p.stem, scene) for p, scene in zip(scripts, REPLAYS, strict=True)]
    clips = json.loads((source / "clips.json").read_text())
    if [(c["name"], c["scene"]) for c in clips] != expected:
        raise ValueError("Expected the eight gallery recordings in script order")
    files = []
    for clip in clips:
        if clip.get("accent") != "blood-red":
            raise ValueError("Use record_parity_videos.py --accent blood-red")
        movie = source / (clip["name"] + ".mp4")
        strip = movie.with_suffix(".png")
        # Verify the MP4 against its four actual keyframes at the declared
        # physical size before replacing any of this set's public files.
        checked = inspect(movie, strip, 1200 * scale, 800 * scale)
        if (
            clip.get("sha256") != checked["sha256"]
            or clip.get("strip_sha256") != checked["strip_sha256"]
        ):
            raise ValueError(f"Recording changed after verification: {clip['name']}")
        files.extend([movie, strip])
    for file in files:
        copy(file, destination / file.name)
    print(f"{len(clips)} recordings and contact strips at {scale}×")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--site", type=Path, required=True)
    parser.add_argument("--gallery", type=Path)
    parser.add_argument("--wasm", type=Path)
    parser.add_argument("--clips", type=Path)
    parser.add_argument("--clips-2x", type=Path)
    parser.add_argument("--examples", type=Path)
    parser.add_argument("--docs", action="store_true")
    args = parser.parse_args()
    base = args.site.resolve()
    if not (base / "app/poraui-rune").is_dir():
        parser.error("Expected a Porabuild/website checkout")
    app = base / "app/poraui-blood"
    public = base / "public/poraui-blood"
    for folder in (app, public):
        folder.mkdir(parents=True, exist_ok=True)
    if args.wasm:
        subprocess.run(
            ["node", str(ROOT / "scripts/check_wasm.mjs"), str(args.wasm)], check=True
        )
        digest = archive(args.wasm, public / "wasm32-web.tar.gz")
        (public / "wasm32-web.sha256").write_text(digest + "\n")
        print("Pinned wasm32-web.tar.gz", digest)
    if args.gallery:
        report = json.loads((args.gallery / "report.json").read_text())
        if report.get("accent") != "blood-red":
            raise ValueError(
                "Use pixel_parity.py --accent blood-red for website snapshots"
            )
        if report["failures"] or {r["scene"] for r in report["rows"]} != set(SCENES):
            raise ValueError("Gallery captures are incomplete")
        check_brand(
            args.gallery,
            [
                "overview",
                "focused-button",
                "tile-button",
                "state-button-variants",
                "focused-theme-preview",
            ],
        )
        for scene in SCENES:
            for theme in ["light", "dark"]:
                name = f"{scene.replace(':', '-')}-{theme}.png"
                copy(args.gallery / name, public / "snapshots" / name)
        print(f"{len(SCENES) * 2} native snapshots")
    if args.clips:
        stage_clips(args.clips, public / "motion", 1)
    if args.clips_2x:
        stage_clips(args.clips_2x, public / "motion/2x", 2)
    if args.examples:
        report = json.loads((args.examples / "report.json").read_text())
        if report.get("accent") != "blood-red" or len(report.get("files", [])) != 36:
            raise ValueError("Use capture_examples.py --accent blood-red")
        check_brand(
            args.examples,
            ["hello-off", "form-empty", "workspace-projects", "theme_switch-default"],
        )
    if args.examples or args.docs:
        for example in ("hello", "form", "theme_switch", "workspace"):
            copy(
                ROOT / f"examples/{example}/main.blood",
                app / f"agent-files/{example}.blood",
            )
            if not args.examples:
                continue
            for path in args.examples.glob(example + "-*.png"):
                copy(path, public / "examples" / path.name)
    if args.gallery or args.examples or args.clips or args.clips_2x:
        manifest = app / "preview-hashes.json"
        hashes = json.loads(manifest.read_text()) if manifest.is_file() else {}
        hashes["accent"] = "blood-red"
        for source, folder, count in [
            (args.gallery, "snapshots", len(SCENES) * 2),
            (args.examples, "examples", 36),
            (args.clips, "motion", 16),
            (args.clips_2x, "motion/2x", 16),
        ]:
            if source:
                hashes[folder] = directory_digest(public / folder, count)
        manifest.write_text(json.dumps(hashes, indent=2) + "\n")
    if args.docs:
        subprocess.run(
            [sys.executable, str(ROOT / "scripts/docs.py"), "--site", str(base)],
            cwd=ROOT,
            check=True,
        )
        oxfmt = base / "node_modules/.bin/oxfmt"
        if oxfmt.is_file():
            subprocess.run(
                [str(oxfmt), "--write", "app/poraui-blood/catalog.json"],
                cwd=base,
                check=True,
            )
        manifest = (
            (ROOT / "README.md").read_text().split("```blood\n")[1].split("\n```")[0]
        )
        (app / "agent-files/package.blood").write_text(manifest + "\n")
        files = app / "agent-files"
        hashes = {
            p.name: hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(files.iterdir())
            if p.is_file() and p.suffix in (".blood", ".txt")
        }
        if len(hashes) != 13:
            raise RuntimeError(
                "Stage the four examples before generating the public text manifest"
            )
        (app / "agent-hashes.json").write_text(json.dumps(hashes, indent=2) + "\n")


if __name__ == "__main__":
    main()
