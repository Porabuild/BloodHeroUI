#!/usr/bin/env python3
"""CI guard blocking HeroUI brand, package, and reference mentions outside legal files.

Allowed locations:
- LICENSE / NOTICE / third-party license files
- Existing source copyright / Apache 2.0 attribution lines
- This script itself
"""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

# Paths where third-party legal notices are required and allowed.
ALLOWLIST_FILENAMES = {
    "LICENSE",
    "LICENSE.txt",
    "LICENSE.md",
    "NOTICE",
    "NOTICE.txt",
    "OFL.txt",
}

ALLOWLIST_REL_PATHS = {
    "scripts/check_no_heroui.py",
}

# Binary extensions skipped from text scanning.
BINARY_EXTS = {
    ".png",
    ".jpg",
    ".jpeg",
    ".webp",
    ".gif",
    ".ico",
    ".woff",
    ".woff2",
    ".ttf",
    ".otf",
    ".wasm",
    ".gz",
    ".zip",
    ".tar",
    ".mp4",
    ".pdf",
    ".bin",
    ".exe",
    ".dll",
    ".so",
    ".dylib",
}

FORBIDDEN_PATH_RE = re.compile(
    r"(heroui|bloodheroui|runeheroui|herogpui|blood-heroui|rune-heroui|hero-?gpui)",
    re.IGNORECASE,
)

FORBIDDEN_TEXT_RE = re.compile(
    r"(\bheroui\b|\bbloodheroui\b|\bruneheroui\b|\bherogpui\b|"
    r"blood-heroui|rune-heroui|rune_heroui|herogpui[-_]|@heroui/|"
    r"heroui\.com|\bheroicon\b|\bhero_icon\b|"
    r"\bhero\.(?:core|theme|scene|capture|terminal)\b|"
    r"BLOODHERO_|HEROGPUI_)",
    re.IGNORECASE,
)

# Existing source copyright/attribution header lines allowed under Apache 2.0.
LEGAL_LINE_RE = re.compile(
    r"(Copyright\b.*NextUI|Copyright\b.*HeroUI|NextUI Inc\.)",
    re.IGNORECASE,
)


def tracked_files() -> list[str]:
    out = subprocess.check_output(["git", "ls-files", "-z"], cwd=ROOT)
    return [p for p in out.decode("utf-8", errors="replace").split("\0") if p]


def is_allowlisted(rel: str) -> bool:
    if rel in ALLOWLIST_REL_PATHS:
        return True
    p = Path(rel)
    if p.name in ALLOWLIST_FILENAMES:
        return True
    if any(part in {"node_modules", ".git"} for part in p.parts):
        return True
    return False


def main() -> int:
    violations: list[str] = []
    for rel in tracked_files():
        if is_allowlisted(rel):
            continue
        if FORBIDDEN_PATH_RE.search(rel):
            violations.append(f"PATH: {rel}")
        p = ROOT / rel
        if not p.is_file() or p.suffix.lower() in BINARY_EXTS:
            continue
        try:
            text = p.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            continue
        for lineno, line in enumerate(text.splitlines(), 1):
            m = FORBIDDEN_TEXT_RE.search(line)
            if m and not LEGAL_LINE_RE.search(line):
                violations.append(f"{rel}:{lineno}: matched {m.group(0)!r}")
                if len(violations) >= 200:
                    break
        if len(violations) >= 200:
            break

    if violations:
        print(f"Found {len(violations)} forbidden HeroUI reference(s):")
        for v in violations:
            print(f"  {v}")
        if len(violations) >= 200:
            print("  ... truncated at 200 matches")
        return 1
    print("OK: zero forbidden HeroUI references outside LICENSE/NOTICE/copyright headers.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
