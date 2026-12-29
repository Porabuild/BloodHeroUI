#!/usr/bin/env python3
"""CI extraction firewall guard for `blood-bridge` and `blood-bindgen`.

Ensures the generic bridge runtime and schema generator directories contain
zero references to `poraui` in file paths, manifests, or source code so
`blood-bridge` can be extracted into a standalone repository cleanly.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

FIREWALL_DIRS = (
    "bindings/blood/packages/bridge",
    "tools/blood-bindgen",
    "crates/blood-bridge",
    "crates/blood-bridge-rune",
    "crates/blood-bridge-gpui",
)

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
    ".lib",
    ".a",
}

SKIP_DIR_NAMES = {"target", "__pycache__", ".git", "node_modules", ".pytest_cache"}

FORBIDDEN_RE = re.compile(r"pora[\s_-]?ui", re.IGNORECASE)


def iter_files(base: Path):
    if not base.exists():
        return
    for path in sorted(base.rglob("*")):
        if any(part in SKIP_DIR_NAMES for part in path.relative_to(base).parts):
            continue
        if path.is_file():
            yield path


def main() -> int:
    violations: list[str] = []
    scanned_files = 0
    present_dirs = 0

    for rel_dir in FIREWALL_DIRS:
        base = ROOT / rel_dir
        if not base.exists():
            continue
        present_dirs += 1
        for path in iter_files(base):
            rel = path.relative_to(ROOT).as_posix()
            scanned_files += 1
            if FORBIDDEN_RE.search(rel):
                violations.append(f"PATH: {rel}")
            if path.suffix.lower() in BINARY_EXTS:
                continue
            try:
                text = path.read_text(encoding="utf-8")
            except UnicodeDecodeError:
                continue
            for lineno, line in enumerate(text.splitlines(), 1):
                match = FORBIDDEN_RE.search(line)
                if match:
                    violations.append(f"{rel}:{lineno}: forbidden reference {match.group(0)!r}")
                    if len(violations) >= 200:
                        break
            if len(violations) >= 200:
                break

    if violations:
        print(f"FAIL: found {len(violations)} PoraUI leakage violation(s) inside blood-bridge firewall:")
        for v in violations:
            print(f"  {v}")
        return 1

    if present_dirs == 0:
        print("FAIL: zero blood-bridge firewall directories found.")
        return 1

    print(
        f"OK: blood-bridge extraction firewall clean "
        f"({scanned_files} files across {present_dirs} present directories)."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
