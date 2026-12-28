#!/usr/bin/env python3
"""Verify the visible Win32 client, pointer input, live resize and presentation."""

import ctypes as c
import struct
import subprocess as sp
import sys
import time
import zlib
from argparse import ArgumentParser
from ctypes import wintypes as w
from pathlib import Path

user = c.WinDLL("user32", use_last_error=True)
gdi = c.WinDLL("gdi32", use_last_error=True)
user.SetProcessDpiAwarenessContext(c.c_void_p(-4))
user.FindWindowW.restype = w.HWND
user.FindWindowW.argtypes = [w.LPCWSTR, w.LPCWSTR]
user.GetForegroundWindow.restype = w.HWND
user.GetDC.restype = w.HDC
user.GetDC.argtypes = [w.HWND]
user.GetDpiForWindow.argtypes = [w.HWND]
gdi.CreateCompatibleDC.restype = w.HDC
gdi.CreateCompatibleDC.argtypes = [w.HDC]
gdi.CreateCompatibleBitmap.restype = w.HBITMAP
gdi.CreateCompatibleBitmap.argtypes = [w.HDC, c.c_int, c.c_int]
gdi.SelectObject.restype = w.HGDIOBJ
gdi.SelectObject.argtypes = [w.HDC, w.HGDIOBJ]
gdi.BitBlt.argtypes = [
    w.HDC,
    c.c_int,
    c.c_int,
    c.c_int,
    c.c_int,
    w.HDC,
    c.c_int,
    c.c_int,
    w.DWORD,
]
gdi.GetDIBits.argtypes = [
    w.HDC,
    w.HBITMAP,
    w.UINT,
    w.UINT,
    c.c_void_p,
    c.c_void_p,
    w.UINT,
]


def require(result):
    if not result:
        raise c.WinError(c.get_last_error())
    return result


def size(hwnd, client=True):
    box = w.RECT()
    require((user.GetClientRect if client else user.GetWindowRect)(hwnd, c.byref(box)))
    return box.right - box.left, box.bottom - box.top


def capture(hwnd, target):
    """Read the client DC for this process only, never the full desktop."""
    width, height = size(hwnd)
    # DirectComposition bypasses the window DC. Read the DWM composition
    # limited to the foreground client's bounds, ignoring desktop chrome.
    offset = w.POINT(0, 0)
    require(user.ClientToScreen(hwnd, c.byref(offset)))
    if user.GetForegroundWindow() != hwnd.value:
        raise RuntimeError("Smoke gallery must be in the foreground")
    if (
        min(offset.x, offset.y) < 0
        or offset.x + width > user.GetSystemMetrics(0)
        or offset.y + height > user.GetSystemMetrics(1)
    ):
        raise RuntimeError(
            f"Smoke window outside display {user.GetSystemMetrics(0)}x{user.GetSystemMetrics(1)}"
        )
    src = require(user.GetDC(None))
    dst = require(gdi.CreateCompatibleDC(src))
    image = require(gdi.CreateCompatibleBitmap(src, width, height))
    prev = require(gdi.SelectObject(dst, image))
    try:
        try:
            require(
                gdi.BitBlt(
                    dst, 0, 0, width, height, src, offset.x, offset.y, 0x40CC0020
                )
            )
        finally:
            gdi.SelectObject(dst, prev)
        bits = c.create_string_buffer(width * height * 4)
        info = c.create_string_buffer(
            struct.pack("<IiiHH", 40, width, -height, 1, 32), 40
        )
        if gdi.GetDIBits(dst, image, 0, height, bits, info, 0) != height:
            raise RuntimeError("No D3D12 client readback")
        bgra = bits.raw
    finally:
        gdi.DeleteObject(w.HGDIOBJ(image))
        gdi.DeleteDC(w.HDC(dst))
        user.ReleaseDC(None, w.HDC(src))
    scanlines = bytearray()
    for y in range(height):
        row = bgra[y * width * 4 : (y + 1) * width * 4]
        rgb = bytearray(1 + width * 3)
        rgb[1::3], rgb[2::3], rgb[3::3] = row[2::4], row[1::4], row[0::4]
        scanlines.extend(rgb)

    def chunk(key, data):
        return (
            struct.pack(">I", len(data))
            + key
            + data
            + struct.pack(">I", zlib.crc32(key + data))
        )

    print(target.name, width, height, "levels", len(set(scanlines)), flush=True)
    if len(set(scanlines)) < 60:
        raise RuntimeError("No rendered output in the visible window")
    header = struct.pack(">2I5B", width, height, 8, 2, 0, 0, 0)
    target.write_bytes(
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(scanlines))
        + chunk(b"IEND", b"")
    )
    return (width, height), scanlines


def click(hwnd, x, y, scale):
    point = (round(y * scale) << 16) | round(x * scale)
    for event, keys in ((0x200, 0), (0x201, 1), (0x202, 0)):
        require(user.PostMessageW(hwnd, event, keys, point))
        time.sleep(0.04)
    time.sleep(0.5)


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--idle-seconds", type=int, default=0)
    args = parser.parse_args()
    args.out.mkdir(exist_ok=True, parents=True)
    with sp.Popen(
        [str(args.binary.resolve()), "--theme", "light", "--size", "1200x800"]
    ) as proc:
        hwnd = None
        try:
            for _ in range(250):
                handle = user.FindWindowW(None, "BloodHeroUI Gallery")
                if handle:
                    candidate = w.HWND(handle)
                    pid = w.DWORD()
                    user.GetWindowThreadProcessId(candidate, c.byref(pid))
                    if pid.value == proc.pid and user.IsWindowVisible(candidate):
                        hwnd = candidate
                        break
                if proc.poll() is not None:
                    raise RuntimeError(f"Window exited early: {proc.returncode}")
                time.sleep(0.06)
            if hwnd is None:
                raise RuntimeError("No visible gallery in the interactive desktop")
            dpi = require(user.GetDpiForWindow(hwnd))
            scale = dpi / 96
            print(f"Visible Win32 window, {dpi} dpi, PID {proc.pid}", flush=True)
            user.SetForegroundWindow(hwnd)
            user.ShowWindow(hwnd, 5)
            require(user.SetWindowPos(hwnd, None, 12, 12, 0, 0, 0x0041))
            time.sleep(1)
            initial, start = capture(hwnd, args.out / "window-initial.png")
            click(hwnd, 80, 154, scale)
            actual, changed = capture(hwnd, args.out / "window-click.png")
            if actual != initial or sum(a != b for a, b in zip(start, changed)) < 10000:
                raise RuntimeError("Click failed to update the visible page")
            click(hwnd, 1018, 29, scale)
            _, dark = capture(hwnd, args.out / "window-dark.png")
            if sum(dark) >= 0.5 * sum(changed):
                raise RuntimeError("The live theme did not switch to dark")
            if args.idle_seconds:
                sp.run(
                    [
                        sys.executable,
                        Path(__file__).parents[1] / "idle_sample.py",
                        str(proc.pid),
                        args.out / "idle.json",
                        "--seconds",
                        str(args.idle_seconds),
                    ],
                    check=True,
                )
            click(hwnd, 1018, 29, scale)
            _, light = capture(hwnd, args.out / "window-light.png")
            if sum(light) <= 2 * sum(dark):
                raise RuntimeError("The live theme did not return to light")
            ow, oh = size(hwnd, False)
            desired = (round(1000 * scale), round(630 * scale))
            require(
                user.MoveWindow(
                    hwnd,
                    12,
                    12,
                    ow - initial[0] + desired[0],
                    oh - initial[1] + desired[1],
                    1,
                )
            )
            time.sleep(0.8)
            resized, _ = capture(hwnd, args.out / "window-resized.png")
            if resized != desired or proc.poll() is not None:
                raise RuntimeError(f"Expected {desired}, got {resized}")
            require(user.PostMessageW(hwnd, 0x0010, 0, 0))
            if proc.wait(timeout=8):
                raise RuntimeError("Window did not close normally")
        finally:
            if hwnd and proc.poll() is None:
                user.PostMessageW(hwnd, 0x0010, 0, 0)
            try:
                proc.wait(timeout=2)
            except sp.TimeoutExpired:
                proc.terminate()
                proc.wait(timeout=5)


if __name__ == "__main__":
    main()
