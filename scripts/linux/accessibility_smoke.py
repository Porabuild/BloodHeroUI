#!/usr/bin/env python3
"""Exercise the real AT-SPI registry on a fresh display, private session bus and in-memory settings."""

import argparse
import os
import subprocess as sp
import sys
import time
from contextlib import contextmanager
from pathlib import Path
from tempfile import TemporaryDirectory

from window_smoke import close_window, xdo

A = "org.a11y.atspi.Accessible"
ACTION = "org.a11y.atspi.Action"
COMPONENT = "org.a11y.atspi.Component"
TEXT = "org.a11y.atspi.Text"
P = "org.freedesktop.DBus.Properties"
STATUS = "org.a11y.Status"
CHECKED = 4
ENABLED = 8
FOCUSED = 12
MIXED = 32


def wait_for(description, probe):
    deadline = time.monotonic() + 6
    while time.monotonic() < deadline:
        result = probe()
        if result:
            return result
        time.sleep(0.06)
    raise RuntimeError(f"No {description} in the accessibility tree")


def states(node):
    low, high = node.GetState(dbus_interface=A)
    return int(low) | (int(high) << 32)


def has_state(node, bit):
    return bool(states(node) & (1 << bit))


def activate(node):
    assert node.DoAction(0, dbus_interface=ACTION)


def focus(node):
    assert node.GrabFocus(dbus_interface=COMPONENT)
    wait_for("keyboard focus", lambda: has_state(node, FOCUSED))


@contextmanager
def gallery(binary, scene, **changes):
    with sp.Popen([binary, "--scene", scene], env={**os.environ, **changes}) as proc:
        try:
            window = xdo(
                "search", "--sync", "--onlyvisible", "--name", "^BloodHeroUI Gallery$"
            ).splitlines()[0]
            xdo("windowfocus", "--sync", window)
            time.sleep(0.25)
            assert proc.poll() is None
            yield window
            close_window(window, "wm-delete")
            assert proc.wait(timeout=5) == 0
        finally:
            if proc.poll() is None:
                proc.terminate()
                try:
                    proc.wait(timeout=3)
                except sp.TimeoutExpired:
                    proc.kill()
                    proc.wait()


def on_bus(binary):
    # The parent creates both the display and bus. Never change a user's settings.
    if os.environ.get("GSETTINGS_BACKEND") != "memory" or not os.environ.get(
        "BLOODHERO_PRIVATE_ATSPI"
    ):
        raise RuntimeError("Run the smoke driver directly")
    import dbus

    bus = dbus.SessionBus()
    status = bus.get_object("org.a11y.Bus", "/org/a11y/bus")
    address = status.GetAddress(dbus_interface="org.a11y.Bus")
    reader = dbus.bus.BusConnection(str(address))
    root = reader.get_object(
        "org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root"
    )

    def enabled(on):
        for name in ("IsEnabled", "ScreenReaderEnabled"):
            status.Set(STATUS, name, dbus.Boolean(on), dbus_interface=P)

    def children(node):
        return [
            reader.get_object(*pair, introspect=False)
            for pair in node.GetChildren(dbus_interface=A)
        ]

    def tree():
        found = {}
        pending = children(root)
        while pending:
            node = pending.pop()
            try:
                label = str(node.Get(A, "Name", dbus_interface=P))
                pending += children(node)
            except dbus.DBusException as error:
                if error.get_dbus_name() not in (
                    "org.freedesktop.DBus.Error.UnknownObject",
                    "org.freedesktop.DBus.Error.UnknownInterface",
                ):
                    raise
                return {}
            if label:
                found[label] = node
        return found

    def locate(label):
        return wait_for(label, lambda: tree().get(label))

    def detached():
        wait_for("unregistration", lambda: not children(root))

    enabled(False)
    detached()
    with gallery(binary, "state:checkbox-states"):
        assert not children(root)
        enabled(True)
        off = locate("Unchecked")
        assert int(off.GetRole(dbus_interface=A)) == 7
        assert not has_state(off, CHECKED)
        assert has_state(locate("Checked"), CHECKED)
        assert has_state(locate("Mixed"), MIXED)
        locked = locate("Disabled")
        assert not has_state(locked, ENABLED)
        assert ACTION not in locked.GetInterfaces(dbus_interface=A)
        focus(off)
        x, y, w, h = off.GetExtents(dbus.UInt32(0), dbus_interface=COMPONENT)
        assert 0 <= x < 624 and 0 <= y < 361 and w > 40 and h >= 20
        activate(off)
        wait_for("checked state", lambda: has_state(off, CHECKED))
        enabled(False)
        detached()
        enabled(True)
        assert has_state(locate("Unchecked"), CHECKED)
        print(
            "AT-SPI state, checked, mixed, disabled, focus, bounds, activation and reactivation passed",
            flush=True,
        )
    detached()
    with gallery(binary, "focused:input"):
        field = locate("Enter your name")
        assert TEXT in field.GetInterfaces(dbus_interface=A)
        assert str(field.GetText(0, -1, dbus_interface=TEXT)) == "Ada Lovelace"
        focus(field)
        xdo("key", "ctrl+a", "type", "--delay", "22", "Mira")
        wait_for(
            "updated text",
            lambda: str(field.GetText(0, -1, dbus_interface=TEXT)) == "Mira",
        )
        editable = "org.a11y.atspi.EditableText"
        assert editable in field.GetInterfaces(dbus_interface=A)
        assert field.SetTextContents("Zoë García", dbus_interface=editable)
        wait_for(
            "Unicode replacement in the focused field",
            lambda: str(field.GetText(0, -1, dbus_interface=TEXT)) == "Zoë García",
        )
        assert (
            str(locate("Your email").GetText(0, -1, dbus_interface=TEXT))
            == "ada@example.com"
        )
        print("AT-SPI text readback and native field changes passed", flush=True)
    detached()
    with gallery(binary, "focused:modal"):
        button = locate("Open Modal")
        activate(button)
        close = locate("Close dialog")
        wait_for("dialog focus", lambda: has_state(close, FOCUSED))
        assert "Open Modal" not in tree()
        assert "Workspace name" in tree()
        activate(close)
        reopened = locate("Open Modal")
        wait_for("restored trigger focus", lambda: has_state(reopened, FOCUSED))
        assert "Workspace name" not in tree()
        assert button.object_path != reopened.object_path
        print(
            "AT-SPI modal isolation, stale ID retirement and focus return passed",
            flush=True,
        )
    detached()
    with gallery(binary, "focused:checkbox", NO_AT_BRIDGE="1"):
        assert not children(root)
    sp.run(
        [
            binary,
            "--scene",
            "focused:input",
            "--snap",
            Path(os.environ["XDG_RUNTIME_DIR"]) / "headless.png",
        ],
        check=True,
    )
    detached()
    print("AT-SPI opt-out, headless exclusion and clean teardown passed", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--private-worker", action="store_true", help=argparse.SUPPRESS)
    args = parser.parse_args()
    binary = args.binary.resolve()
    if args.private_worker:
        on_bus(binary)
        return
    with TemporaryDirectory(prefix="bloodhero-access-") as root:
        env = {
            **os.environ,
            "GSETTINGS_BACKEND": "memory",
            "NO_AT_BRIDGE": "0",
            "XDG_RUNTIME_DIR": root,
            "XDG_CACHE_HOME": root,
            "XDG_CONFIG_HOME": root,
            "BLOODHERO_PRIVATE_ATSPI": "1",
        }
        for k in ("AT_SPI_BUS_ADDRESS", "DBUS_SESSION_BUS_ADDRESS", "WAYLAND_DISPLAY"):
            env.pop(k, None)
        sp.run(
            [
                "xvfb-run",
                "-a",
                "-s",
                "-screen 0 1600x1000x24",
                "dbus-run-session",
                "--",
                sys.executable,
                __file__,
                binary,
                "--private-worker",
            ],
            env=env,
            check=True,
        )


if __name__ == "__main__":
    main()
