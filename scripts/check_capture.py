#!/usr/bin/env python3
"""Exercise the release CLI with real GPU captures, path aliases and encoder failures."""

import argparse
import os
import subprocess as sp
import tempfile
from pathlib import Path

from PIL import Image


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin", required=True, type=Path)
    parser.add_argument("--video", action="store_true", help="Require a working FFmpeg")
    args = parser.parse_args()
    binary = args.bin.resolve()
    with tempfile.TemporaryDirectory(prefix="hero-capture-") as directory:
        root = Path(directory)
        target = root / "existing.mp4"
        target.write_bytes(b"previous run")
        source = root / "input.json"
        body = b'{"events":[]}'
        source.write_bytes(body)
        folder = root / "frames 100%"
        folder.mkdir()

        def run(*options, ok=True, env=None):
            p = sp.run(
                [binary, "--scene", "tile:button", "--frames", "3", *options],
                cwd=root,
                env=env,
                stdout=sp.PIPE,
                stderr=sp.STDOUT,
                check=False,
            )
            if p.returncode != (0 if ok else 2):
                raise RuntimeError(
                    f"Unexpected exit {p.returncode} for {options}: {p.stdout[-800:]}"
                )
            return p.stdout

        run("--script", "input.json", "--trace", source, ok=False)
        run("--script", source, "--snap", "./input.json", ok=False)
        run("--out", folder, "--trace", folder / "frame-000002.png", ok=False)
        run("--video", "pipe:12.mp4", ok=False)
        alias = root / "hardlink.json"
        os.link(source, alias)
        run("--script", source, "--trace", alias, ok=False)
        if os.name == "posix":
            link = root / "link.json"
            link.symlink_to(source)
            run("--script", source, "--snap", link, ok=False)
            assert link.is_symlink()
        assert alias.read_bytes() == source.read_bytes() == body
        assert not list(folder.iterdir())
        run(
            "--script",
            source,
            "--out",
            folder,
            "--snap",
            "shot.png",
            "--strip",
            "strip.png",
        )
        for img, size in [("shot.png", (624, 361)), ("strip.png", (2496, 361))]:
            with Image.open(root / img) as im:
                im.load()
                assert im.size == size
        assert len(list(folder.glob("frame-*.png"))) == 3
        assert source.read_bytes() == body
        print("Capture paths, file identities and generated sequence names checked.")
        if args.video:
            # Remove the encoder only from this subprocess's search path.
            empty = root / "empty"
            empty.mkdir()
            failed = run(
                "--video", target, ok=False, env=dict(os.environ, PATH=str(empty))
            )
            assert b"FFmpeg" in failed
            assert target.read_bytes() == b"previous run"
            assert not list(root.glob("*.hero-*"))
            run("--out", folder, "--video", target)
            assert target.read_bytes()[4:8] == b"ftyp"
            assert not list(root.glob("*.hero-*"))
            print(
                "A failed encoder preserved the original recording. A valid MP4 replaced it on success."
            )


if __name__ == "__main__":
    main()
