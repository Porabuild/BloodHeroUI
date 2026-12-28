#!/usr/bin/env python3
"""Validate committed PoraUI visual baselines under baselines/{blood,rune,gpui}."""

from __future__ import annotations

import hashlib
import json
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASELINES = ROOT / "baselines"
BASELINES_RESOLVED = BASELINES.resolve()
BINDINGS = ("blood", "rune", "gpui")
PNG_SIG = b"\x89PNG\r\n\x1a\n"


def png_dimensions(data: bytes, path: Path) -> tuple[int, int]:
    if len(data) < 24 or data[:8] != PNG_SIG or data[12:16] != b"IHDR":
        raise ValueError(f"Invalid PNG header: {path}")
    w, h = struct.unpack(">II", data[16:24])
    if w <= 0 or h <= 0:
        raise ValueError(f"Invalid PNG dimensions {w}x{h}: {path}")
    return w, h


def main() -> int:
    manifest_path = BASELINES / "manifest.json"
    if not manifest_path.is_file():
        print(f"ERROR: missing {manifest_path}", file=sys.stderr)
        return 1
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    errors: list[str] = []
    total = 0
    for binding in BINDINGS:
        entries = manifest.get("bindings", {}).get(binding, [])
        if not entries:
            errors.append(f"No baselines recorded for binding '{binding}'")
            continue
        for entry in entries:
            rel = entry.get("file", "")
            png = (BASELINES / rel).resolve()
            if not png.is_relative_to(BASELINES_RESOLVED):
                errors.append(f"Baseline path escapes baselines/: {rel}")
                continue
            if not png.is_file():
                errors.append(f"Missing baseline PNG: baselines/{rel}")
                continue
            if "bytes" not in entry or "sha256" not in entry:
                errors.append(f"Missing required bytes/sha256 metadata for baselines/{rel}")
                continue
            try:
                raw = png.read_bytes()
                w, h = png_dimensions(raw, png)
                if [w, h] != entry["size"]:
                    errors.append(
                        f"Dimension mismatch for baselines/{rel}: got {w}x{h}, expected {entry['size'][0]}x{entry['size'][1]}"
                    )
                if len(raw) != entry["bytes"]:
                    errors.append(
                        f"Byte-size mismatch for baselines/{rel}: got {len(raw)}, expected {entry['bytes']}"
                    )
                actual_sha = hashlib.sha256(raw).hexdigest()
                if actual_sha != entry["sha256"]:
                    errors.append(
                        f"SHA-256 mismatch for baselines/{rel}: got {actual_sha}, expected {entry['sha256']}"
                    )
                total += 1
            except ValueError as exc:
                errors.append(str(exc))
    if errors:
        for e in errors:
            print(f"ERROR: {e}", file=sys.stderr)
        return 1
    print(f"OK: verified {total} PoraUI screenshot baselines across {', '.join(BINDINGS)}.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
