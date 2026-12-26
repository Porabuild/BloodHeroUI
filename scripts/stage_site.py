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
    "bridge.js",
    "surface.wasm",
    "ui.wgsl",
    "host.js",
    "render.js",
    "editor.js",
    "window.js",
    "abi.js",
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--site", type=Path, required=True)
    parser.add_argument("--gallery", type=Path)
    parser.add_argument("--wasm", type=Path)
    parser.add_argument("--clips", type=Path)
    parser.add_argument("--examples", type=Path)
    parser.add_argument("--docs", action="store_true")
    args = parser.parse_args()
    base = args.site.resolve()
    if not (base / "app/runeheroui").is_dir():
        parser.error("Expected a Porabuild/website checkout")
    app = base / "app/bloodheroui"
    public = base / "public/bloodheroui"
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
        print("364 native snapshots")
    if args.clips:
        clips = json.loads((args.clips / "clips.json").read_text())
        if len(clips) != 8:
            raise ValueError("Expected eight recordings")
        for c in clips:
            if c.get("accent") != "blood-red":
                raise ValueError("Use record_parity_videos.py --accent blood-red")
            if (
                hashlib.sha256(
                    (args.clips / (c["name"] + ".mp4")).read_bytes()
                ).hexdigest()
                != c["sha256"]
            ):
                raise ValueError(f"Recording changed after verification: {c['name']}")
            for suffix in ["mp4", "png"]:
                name = c["name"] + "." + suffix
                copy(args.clips / name, public / "motion" / name)
        print("8 recordings and contact strips")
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
    if args.gallery or args.examples or args.clips:
        manifest = app / "preview-hashes.json"
        hashes = json.loads(manifest.read_text()) if manifest.is_file() else {}
        hashes["accent"] = "blood-red"
        for source, folder, count in [
            (args.gallery, "snapshots", 364),
            (args.examples, "examples", 36),
            (args.clips, "motion", 16),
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
