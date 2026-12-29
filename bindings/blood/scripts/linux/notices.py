#!/usr/bin/env python3
"""Regenerate Linux release attributions from the locked, locally fetched crates."""

import argparse
import json
import os
import subprocess as sp
import textwrap
import xml.etree.ElementTree as ET
from pathlib import Path

HERE = Path(__file__).resolve().parent
NOTICE = (
    HERE.parents[3] / "NOTICE"
    if (HERE.parents[3] / "NOTICE").is_file()
    else HERE.parents[1] / "NOTICE"
)
MARKER = "---\nLinux release components\n"
PROTOCOL = "unstable/text-input/text-input-unstable-v3.xml"


def normalize(value):
    return "\n".join(line.rstrip() for line in value.strip().splitlines())


def packages(arch):
    data = sp.check_output(
        [
            "cargo",
            "metadata",
            "--locked",
            "--offline",
            "--format-version",
            "1",
            "--filter-platform",
            f"{arch}-unknown-linux-gnu",
            "--manifest-path",
            HERE / "accessibility/Cargo.toml",
        ],
        text=True,
    )
    meta = json.loads(data)
    return {
        (p["name"], p["version"]): (p["license"], Path(p["manifest_path"]).parent)
        for p in meta["packages"]
        if p["id"] != meta["resolve"]["root"]
    }


def terms(license_id, directory):
    choices = {
        "Apache-2.0 OR MIT",
        "MIT OR Apache-2.0",
        "Apache-2.0",
        "Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT",
    }
    if license_id in choices:
        name, file = "Apache-2.0", None
    elif license_id in {"MIT", "Unlicense OR MIT"}:
        name = "MIT"
        file = "LICENSE-MIT" if (directory / "LICENSE-MIT").exists() else "LICENSE"
    elif license_id == "Zlib":
        name, file = license_id, "LICENSE"
    elif license_id == "(MIT OR Apache-2.0) AND Unicode-3.0":
        name, file = "Apache-2.0 AND Unicode-3.0", "LICENSE-UNICODE"
    else:
        raise ValueError(f"Review license {license_id} at {directory.name}")
    files = ([directory / file] if file else []) + sorted(directory.glob("NOTICE*"))
    return name, "\n\n".join(normalize(f.read_text(encoding="utf-8")) for f in files)


def generate(prefix):
    crates = packages("aarch64")
    if packages("x86_64") != crates:
        raise ValueError("Review platform-specific crate licenses")
    root = Path(os.environ.get("WAYLAND_PROTOCOLS_DIR", "/usr/share/wayland-protocols"))
    protocol = ET.parse(root / PROTOCOL).findtext("copyright")
    if not protocol:
        raise ValueError(f"Missing copyright in {PROTOCOL}")
    section = [
        prefix.rstrip(),
        MARKER.rstrip(),
        "Wayland text-input-v3 bindings generated from wayland-protocols",
        normalize(textwrap.dedent(protocol)),
        (
            "The Linux gallery links a Rust accessibility adapter and the Rust standard\n"
            "library. The dependency list includes build-time tools. Sources are available\n"
            "from https://crates.io and https://github.com/rust-lang/rust.\n"
            "See LICENSE for the Apache License, Version 2.0."
        ),
    ]
    names, notices = [], {}
    for (name, version), (license_id, directory) in sorted(crates.items()):
        selected, note = terms(license_id, directory)
        label = f"{name} {version}"
        names.append(f"{label} ({selected})")
        if note:
            notices.setdefault(note, []).append(label)
    section.append("\n".join(names))
    for note, labels in notices.items():
        section.extend([", ".join(labels), note])
    return "\n\n".join(section) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    current = NOTICE.read_text(encoding="utf-8")
    head, sep, rest = current.partition(MARKER)
    tail = ""
    if sep and "\n---\n" in rest:
        _, tail_sep, tail_body = rest.partition("\n---\n")
        tail = tail_sep + tail_body
    updated = (generate(head).rstrip("\n") + tail) if tail else generate(head)
    if args.check:
        if current != updated:
            raise SystemExit("Run python3 scripts/linux/notices.py after cargo build")
        print("Verified Linux attributions for both targets")
    else:
        NOTICE.write_text(updated, encoding="utf-8")
