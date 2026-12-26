#!/usr/bin/env python3
"""Build the four standalone projects and capture every declared scene in both appearances."""

import argparse
import json
import os
import re
import subprocess as sp
from pathlib import Path
from tempfile import TemporaryDirectory

from check_consumer import verify_preview
from installations import EXAMPLES, ROOT


def capture(directory, accent):
    directory.mkdir(parents=True, exist_ok=True)
    records = []
    with TemporaryDirectory(prefix="bloodhero-examples-") as tmp:
        for name, (_, width, height) in EXAMPLES.items():
            exe = Path(tmp) / (name + (".exe" if os.name == "nt" else ""))
            sp.run(["blood", "build", name + ".main", "-o", exe], cwd=ROOT, check=True)
            scenes = sp.check_output([exe, "--list-scenes"], text=True).splitlines()
            if len(scenes) != len(set(scenes)) or not all(
                re.fullmatch(r"[a-z0-9-]+", s) for s in scenes
            ):
                raise ValueError(f"Invalid scene set for {name}")
            for scene in scenes:
                for mode in ("light", "dark"):
                    file = directory / f"{name}-{scene}-{mode}.png"
                    sp.run(
                        [
                            exe,
                            "--scene",
                            scene,
                            "--theme",
                            mode,
                            "--accent",
                            accent,
                            "--snap",
                            file,
                        ],
                        check=True,
                    )
                    verify_preview(file, (width, height))
                    records.append(file.name)
            print(
                f"{name} · {len(scenes)} scenes · {exe.stat().st_size} bytes",
                flush=True,
            )
    if len(records) != 36:
        raise ValueError(f"Expected 36 example captures, got {len(records)}")
    (directory / "report.json").write_text(
        json.dumps({"accent": accent, "files": records}, indent=2) + "\n",
        encoding="utf-8",
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--accent", default="default-blue")
    args = parser.parse_args()
    capture(args.out.resolve(), args.accent)
