#!/usr/bin/env python3
"""Verify the bundled Google Fonts Inter Latin webfont and its redistribution terms."""

from __future__ import annotations

import argparse
import hashlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FONT = "inter-latin.woff2"
LICENSE = "OFL.txt"
FONT_SHA256 = "b7d69bafd0704aab5f420a560e89d7d1d9794670d298c0f9c643313cc15fbe38"
LICENSE_SHA256 = "5dd548d31a85f756e01d63e00d7faf1e324103ed3e9102fcbbabf2cc2db6dd39"
FONT_BYTES = 48_260
FONT_SOURCE = (
    "https://fonts.gstatic.com/s/inter/v21/"
    "UcC73FwrK3iLTeHuS_nVMrMxCp50SjIa1ZL7W0Q5nw.woff2"
)
LICENSE_SOURCE = (
    "https://raw.githubusercontent.com/google/fonts/"
    "23e54b51ddffbc7713c583748e3bd86f62b1fa4a/ofl/inter/OFL.txt"
)


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def verify(path: Path, expected: str, size: int | None = None) -> bytes:
    data = path.read_bytes()
    if size is not None and len(data) != size:
        raise SystemExit(f"Unexpected size for {path}: {len(data)} bytes")
    actual = sha256(data)
    if actual != expected:
        raise SystemExit(f"Unexpected SHA-256 for {path}: {actual}")
    print(f"{path}: {len(data)} bytes, SHA-256 {actual}")
    return data


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--website", type=Path, help="Also verify a Porabuild/website checkout")
    args = parser.parse_args()
    library = ROOT / "assets/inter"
    font = verify(library / FONT, FONT_SHA256, FONT_BYTES)
    if font[:4] != b"wOF2":
        raise SystemExit("Expected WOFF2")

    license_text = verify(library / LICENSE, LICENSE_SHA256)
    if b"The Inter Project Authors" not in license_text:
        raise SystemExit("Missing original Inter copyright")
    if args.website:
        website = args.website.resolve() / "public/poraui-blood/fonts"
        verify(website / FONT, FONT_SHA256, FONT_BYTES)
        verify(website / LICENSE, LICENSE_SHA256)
    if b"SIL Open Font License, Version 1.1" not in license_text:
        raise SystemExit("Missing SIL Open Font License 1.1")

    print("Verified Inter v21 Latin variable, weights 100–900.")
    print("Upstream font", FONT_SOURCE)
    print("Upstream license", LICENSE_SOURCE)


if __name__ == "__main__":
    main()
