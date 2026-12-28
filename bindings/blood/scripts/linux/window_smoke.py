#!/usr/bin/env python3
"""Check mapping, pointer routing, live resize and presentation on a private X11 display."""

import argparse
import ctypes as ct
import struct
import subprocess as sp
import sys
import time
import zlib
from pathlib import Path


class Image(ct.Structure):
    _fields_ = (
        [(name, ct.c_int) for name in ("width", "height", "offset", "format")]
        + [("pixels", ct.c_void_p)]
        + [
            (name, ct.c_int)
            for name in (
                "byte_order",
                "unit",
                "bit_order",
                "pad",
                "depth",
                "stride",
                "bits",
            )
        ]
    )


def capture(window, path, width, height):
    # Read only the test window. xvfb-run is started with a 24-bit root.
    api = ct.CDLL("libX11.so.6")
    api.XOpenDisplay.argtypes = [ct.c_char_p]
    api.XOpenDisplay.restype = ct.c_void_p
    api.XGetImage.restype = ct.POINTER(Image)
    api.XGetImage.argtypes = [
        ct.c_void_p,
        ct.c_ulong,
        ct.c_int,
        ct.c_int,
        ct.c_uint,
        ct.c_uint,
        ct.c_ulong,
        ct.c_int,
    ]
    api.XDestroyImage.argtypes = [ct.POINTER(Image)]
    api.XCloseDisplay.argtypes = [ct.c_void_p]
    display = api.XOpenDisplay(None)
    if not display:
        raise RuntimeError("No X display")
    image = api.XGetImage(display, int(window), 0, 0, width, height, 0xFFFFFFFF, 2)
    try:
        if not image or image.contents.bits != 32 or image.contents.byte_order:
            raise RuntimeError(
                "Expected a 24-bit little-endian X11 display with 32-bit pixels"
            )
        stride = image.contents.stride
        bgra = ct.string_at(image.contents.pixels, height * stride)
    finally:
        if image:
            api.XDestroyImage(image)
        api.XCloseDisplay(display)
    scanlines = bytearray()
    for y in range(height):
        row = bgra[y * stride : y * stride + width * 4]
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

    if len(set(scanlines)) < 60:
        raise RuntimeError("The window is blank or failed to present")
    header = struct.pack(">2I5B", width, height, 8, 2, 0, 0, 0)
    path.write_bytes(
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(scanlines))
        + chunk(b"IEND", b"")
    )
    return scanlines


def xdo(*args):
    return sp.check_output(["xdotool", *args], text=True, timeout=15).strip()


def snap(window, output):
    info = xdo("getwindowgeometry", "--shell", window)
    geometry = dict(line.split("=", 1) for line in info.splitlines())
    width, height = (int(geometry[k]) for k in ("WIDTH", "HEIGHT"))
    print(output.name, width, height, flush=True)
    return (width, height), capture(window, output, width, height)


class ClientMessage(ct.Structure):
    _fields_ = [
        ("type", ct.c_int),
        ("serial", ct.c_ulong),
        ("send_event", ct.c_int),
        ("display", ct.c_void_p),
        ("window", ct.c_ulong),
        ("message_type", ct.c_ulong),
        ("format", ct.c_int),
        ("data", ct.c_long * 5),
    ]


class Event(ct.Union):
    _fields_ = [("message", ClientMessage), ("pad", ct.c_long * 24)]


def close_window(window, mode):
    # Xvfb has no window manager. Exercise both the normal ICCCM protocol
    # and a compositor removing the actual surface before a pending frame.
    if mode == "destroy":
        xdo("windowclose", window)
        return
    api = ct.CDLL("libX11.so.6")
    api.XOpenDisplay.argtypes = [ct.c_char_p]
    api.XOpenDisplay.restype = ct.c_void_p
    api.XCloseDisplay.argtypes = [ct.c_void_p]
    api.XInternAtom.argtypes = [ct.c_void_p, ct.c_char_p, ct.c_int]
    api.XInternAtom.restype = ct.c_ulong
    api.XSendEvent.argtypes = [
        ct.c_void_p,
        ct.c_ulong,
        ct.c_int,
        ct.c_long,
        ct.POINTER(Event),
    ]
    api.XResizeWindow.argtypes = [ct.c_void_p, ct.c_ulong, ct.c_uint, ct.c_uint]
    api.XDestroyWindow.argtypes = [ct.c_void_p, ct.c_ulong]
    api.XFlush.argtypes = [ct.c_void_p]
    display = api.XOpenDisplay(None)
    if not display:
        raise RuntimeError("No X display")
    try:
        target = int(window)
        if mode == "resize-destroy":
            api.XResizeWindow(display, target, 1112, 731)
            api.XDestroyWindow(display, target)
        else:
            event = Event()
            message = event.message
            message.type = 33  # ClientMessage
            message.display = display
            message.window = target
            message.message_type = api.XInternAtom(display, b"WM_PROTOCOLS", 0)
            message.format = 32
            message.data[0] = api.XInternAtom(display, b"WM_DELETE_WINDOW", 0)
            if not api.XSendEvent(display, target, 0, 0, ct.byref(event)):
                raise RuntimeError("Could not request an orderly window-manager close")
        api.XFlush(display)
    finally:
        api.XCloseDisplay(display)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--idle-seconds", type=int, default=0)
    parser.add_argument(
        "--close",
        choices=("wm-delete", "destroy", "resize-destroy"),
        default="wm-delete",
    )
    args = parser.parse_args()
    args.out.mkdir(exist_ok=True, parents=True)
    with sp.Popen(
        [str(args.binary.resolve()), "--theme", "light", "--size", "1200x800"]
    ) as proc:
        try:
            window = xdo(
                "search", "--sync", "--onlyvisible", "--name", "^BloodHeroUI Gallery$"
            ).splitlines()[0]
            time.sleep(0.7)
            size, start = snap(window, args.out / "window-initial.png")
            xdo("mousemove", "--window", window, "86", "154", "click", "1")
            time.sleep(0.5)
            actual, changed = snap(window, args.out / "window-click.png")
            assert size == actual == (1200, 800)
            assert sum(a != b for a, b in zip(start, changed)) > 10000, (
                "Pointer action did not update the page"
            )
            xdo("mousemove", "--window", window, "1018", "29", "click", "1")
            time.sleep(0.5)
            _, dark = snap(window, args.out / "window-dark.png")
            assert sum(dark) < 0.5 * sum(changed), (
                "The live theme did not switch to dark"
            )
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
            xdo("mousemove", "--window", window, "1018", "29", "click", "1")
            time.sleep(0.5)
            _, light = snap(window, args.out / "window-light.png")
            assert sum(light) > 2 * sum(dark), "The live theme did not return to light"
            xdo("windowsize", "--sync", window, "1100", "720")
            time.sleep(0.5)
            resized, _ = snap(window, args.out / "window-resized.png")
            assert resized == (1100, 720) and proc.poll() is None
            close_window(window, args.close)
            code = proc.wait(timeout=5)
            if code:
                raise RuntimeError(f"Gallery failed on {args.close}, exit code {code}")
            print(f"{args.close} closed normally", flush=True)
        finally:
            if proc.poll() is None:
                proc.terminate()
                try:
                    proc.wait(timeout=3)
                except sp.TimeoutExpired:
                    proc.kill()
                    proc.wait()


if __name__ == "__main__":
    main()
