#!/usr/bin/env python3
"""Build a native release without changing the toolchain, shared source or lockfile."""

import argparse
import platform
import shutil
import subprocess as sp
import sys
import time
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
ENTRIES = (
    "gallery.main",
    "benchmarks.main",
    "checks.main",
    "hello.main",
    "form.main",
    "workspace.main",
    "theme_switch.main",
)


def build(entry, output, stock=None):
    target = output.resolve()
    system = platform.system()
    if system not in ("Darwin", "Linux", "Windows"):
        raise RuntimeError(f"Unsupported native host {system}")
    if system == "Windows" and target.suffix.lower() != ".exe":
        raise ValueError("Windows application output must end with .exe")
    if stock and stock.resolve() == target:
        raise ValueError("Stock and release paths must differ")
    started = time.perf_counter()
    target.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="hero-native-") as temp:
        base = Path(temp)
        app = base / target.name
        if stock:
            stock.parent.mkdir(parents=True, exist_ok=True)
            sp.run(
                ["blood", "build", entry, "--release", "-o", stock.resolve()],
                cwd=ROOT,
                check=True,
            )
        if system == "Darwin":
            if stock:
                shutil.copyfile(stock, app)
            else:
                sp.run(
                    ["blood", "build", entry, "--release", "-o", app],
                    cwd=ROOT,
                    check=True,
                )
        else:
            ir = base / "modules"
            sp.run(
                ["blood", "build", entry, "--release", "--emit", "ir", "-o", ir],
                cwd=ROOT,
                check=True,
            )
            adapter = ROOT / "scripts" / system.lower() / "accelerate.py"
            sp.run(
                [sys.executable, adapter, "--ir", ir, "-o", app], cwd=ROOT, check=True
            )
        if not app.is_file() or app.stat().st_size == 0:
            raise RuntimeError("Empty native artifact")
        if system == "Windows":
            data = app.read_bytes()
            pe = int.from_bytes(data[0x3C:0x40], "little")
            if data[pe : pe + 6] != b"PE\0\0\x64\x86":
                raise RuntimeError("Expected Windows x86-64 binary")
        # A failed compile must leave the preceding executable usable.
        with TemporaryDirectory(prefix=".stage-", dir=target.parent) as stage:
            staged = Path(stage) / target.name
            shutil.copyfile(app, staged)
            staged.chmod(0o755)
            staged.replace(target)
    print(
        f"{entry} → {target.name} · {target.stat().st_size} bytes · {time.perf_counter() - started:.3f}s"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("entry", choices=ENTRIES)
    parser.add_argument("-o", "--out", type=Path, required=True)
    parser.add_argument(
        "--stock", type=Path, help="Also build a stock binary for an A/B comparison"
    )
    args = parser.parse_args()
    build(args.entry, args.out, args.stock)
