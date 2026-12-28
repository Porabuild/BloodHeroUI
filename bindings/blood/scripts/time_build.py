#!/usr/bin/env python3
"""Measure a single release build and report binary bytes, time and peak resident memory."""

import json
import os
import platform
import subprocess
import sys
import time
from argparse import ArgumentParser
from pathlib import Path


def peak_rss(process):
    if os.name == "nt":
        import ctypes as c
        from ctypes import wintypes

        class Counters(c.Structure):
            _fields_ = [("size", wintypes.DWORD), ("faults", wintypes.DWORD)] + [
                (name, c.c_size_t)
                for name in (
                    "peak",
                    "current",
                    "pool_peak",
                    "pool",
                    "nonpaged_peak",
                    "nonpaged",
                    "pagefile",
                    "pagefile_peak",
                )
            ]

        read = c.WinDLL("psapi", use_last_error=True).GetProcessMemoryInfo
        read.argtypes = [wintypes.HANDLE, c.POINTER(Counters), wintypes.DWORD]
        read.restype = wintypes.BOOL
        counters = Counters()
        counters.size = c.sizeof(Counters)
        if not read(int(process._handle), c.byref(counters), counters.size):
            raise c.WinError(c.get_last_error())
        return counters.peak
    import resource

    value = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    return value * (1 if sys.platform == "darwin" else 1024)


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("entry")
    parser.add_argument("-o", "--out", required=True, type=Path)
    parser.add_argument("--report", required=True, type=Path)
    args = parser.parse_args()
    args.out.parent.mkdir(parents=True, exist_ok=True)
    command = ["blood", "build", args.entry, "-o", str(args.out)]
    start = time.perf_counter()
    with subprocess.Popen(command) as process:
        status = process.wait()
        elapsed = time.perf_counter() - start
        if status:
            raise SystemExit(status)
        peak = peak_rss(process)
    arch = platform.machine()
    if os.name == "nt":
        data = args.out.read_bytes()
        pe = int.from_bytes(data[0x3C:0x40], "little")
        if data[pe : pe + 6] != b"PE\0\0\x64\x86":
            raise ValueError("Expected an x86-64 PE executable")
        arch = "AMD64"
    result = {
        "entry": args.entry,
        "binary": args.out.name,
        "bytes": args.out.stat().st_size,
        "seconds": round(elapsed, 4),
        "peak_rss_bytes": peak,
        "arch": arch,
        "os": platform.system(),
    }
    args.report.parent.mkdir(parents=True, exist_ok=True)
    args.report.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(result))


if __name__ == "__main__":
    main()
