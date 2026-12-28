#!/usr/bin/env python3
"""Measure CPU consumption of one already settled gallery process."""

import argparse
import ctypes
import json
import os
import subprocess
import sys
import time
from pathlib import Path


def cpu_seconds(pid):
    if sys.platform == "win32":
        from ctypes import wintypes

        api = ctypes.WinDLL("kernel32", use_last_error=True)
        api.OpenProcess.restype = wintypes.HANDLE
        api.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
        api.CloseHandle.argtypes = [wintypes.HANDLE]
        api.GetProcessTimes.argtypes = [
            wintypes.HANDLE,
            *([ctypes.POINTER(wintypes.FILETIME)] * 4),
        ]
        handle = api.OpenProcess(0x1000, False, pid)
        if not handle:
            raise ctypes.WinError(ctypes.get_last_error())
        try:
            values = [wintypes.FILETIME() for _ in range(4)]
            if not api.GetProcessTimes(handle, *(ctypes.byref(v) for v in values)):
                raise ctypes.WinError(ctypes.get_last_error())
            return (
                sum((v.dwHighDateTime << 32) + v.dwLowDateTime for v in values[2:])
                / 10_000_000
            )
        finally:
            api.CloseHandle(handle)
    if sys.platform.startswith("linux"):
        fields = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
        return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")
    value = subprocess.check_output(
        ["ps", "-p", str(pid), "-o", "time="], text=True
    ).strip()
    return sum(float(part) * 60**i for i, part in enumerate(reversed(value.split(":"))))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pid", type=int)
    parser.add_argument("output", type=Path)
    parser.add_argument("--seconds", type=int, default=20)
    args = parser.parse_args()
    if args.seconds <= 0 or args.pid <= 0:
        parser.error("Expected a positive duration and process ID")
    start = cpu_seconds(args.pid)
    wall = time.monotonic()
    time.sleep(args.seconds)
    consumed = cpu_seconds(args.pid) - start
    elapsed = time.monotonic() - wall
    if consumed < 0:
        raise RuntimeError("Counter reset during the observation")
    result = {
        "os": sys.platform,
        "duration_seconds": round(elapsed, 6),
        "cpu_seconds": round(consumed, 6),
        "percent_one_core": round(100 * consumed / elapsed, 5),
    }
    args.output.write_text(json.dumps(result, indent=2) + "\n")
    print("Settled window", result)


if __name__ == "__main__":
    main()
