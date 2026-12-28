#!/usr/bin/env python3
"""Install verified wgpu-native 29.0.1.1 locally on Linux and check host prerequisites."""

from __future__ import annotations

import argparse
import importlib.util
import os
import platform
import re
import shutil
import subprocess as sp
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_PREFIX = Path("/usr/local")
LD_SO_CONF_DIR = Path("/etc/ld.so.conf.d")
LD_SO_CONF_FILE = LD_SO_CONF_DIR / "bloodheroui-local.conf"
MIN_CLANG_MAJOR = 16
RECOMMENDED_CLANG_MAJOR = 19
MIN_RUST_VERSION = (1, 89)
LLVM19_BIN = Path("/usr/lib/llvm-19/bin")

# (label, pkg-config name, candidate relative header paths)
SYSTEM_HEADERS = (
    ("wayland", "wayland-client", ("wayland-client.h",)),
    ("xcb", "xcb", ("xcb/xcb.h",)),
    ("xcb-randr", "xcb-randr", ("xcb/randr.h",)),
    ("xkbcommon", "xkbcommon", ("xkbcommon/xkbcommon.h",)),
    ("harfbuzz", "harfbuzz", ("harfbuzz/hb.h",)),
    ("freetype", "freetype2", ("freetype2/ft2build.h", "ft2build.h")),
    ("fontconfig", "fontconfig", ("fontconfig/fontconfig.h",)),
)


def _load_ci_setup():
    path = ROOT / "scripts/ci/setup.py"
    spec = importlib.util.spec_from_file_location("bloodheroui_ci_setup", path)
    if spec is None or spec.loader is None:
        raise RuntimeError(f"Unable to load {path}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


CI_SETUP = _load_ci_setup()
BLOOD = CI_SETUP.BLOOD
WGPU = CI_SETUP.WGPU
WGPU_FILES = CI_SETUP.WGPU_FILES
DIGESTS = CI_SETUP.DIGESTS
linux_wgpu_archive = CI_SETUP.linux_wgpu_archive


def wgpu_targets(prefix: Path) -> dict[str, tuple[Path, int]]:
    return {
        filename: (prefix / rel_dest, mode)
        for filename, rel_dest, mode in WGPU_FILES
    }


def _missing_wgpu_targets(prefix: Path) -> list[str]:
    return [str(dst) for dst, _ in wgpu_targets(prefix).values() if not dst.is_file()]


def _find_ldconfig() -> str | None:
    return shutil.which("ldconfig") or shutil.which("ldconfig", path="/sbin:/usr/sbin")


def _is_root() -> bool:
    geteuid = getattr(os, "geteuid", None)
    return geteuid is not None and geteuid() == 0


def _nearest_existing_parent(path: Path) -> Path:
    cur = path
    while not cur.exists():
        parent = cur.parent
        if parent == cur:
            break
        cur = parent
    return cur


def _needs_sudo(prefix: Path) -> bool:
    if _is_root():
        return False
    probe_dirs = (prefix / "include/webgpu", prefix / "lib")
    return any(
        not os.access(_nearest_existing_parent(folder), os.W_OK)
        for folder in probe_dirs
    )


def _install_file(source: Path, dest: Path, mode: int, *, use_sudo: bool) -> None:
    if use_sudo:
        sp.run(
            ["sudo", "install", f"-Dm{mode:o}", str(source), str(dest)],
            check=True,
        )
        return
    dest.parent.mkdir(parents=True, exist_ok=True)
    staged = dest.parent / f".{dest.name}.tmp-{os.getpid()}"
    try:
        shutil.copyfile(source, staged)
        staged.chmod(mode)
        staged.replace(dest)
    except Exception:
        if staged.exists():
            staged.unlink()
        raise


def _run_text(cmd: list[str], *, timeout: int = 10) -> tuple[int, str]:
    try:
        res = sp.run(
            cmd,
            stdout=sp.PIPE,
            stderr=sp.STDOUT,
            text=True,
            timeout=timeout,
            check=False,
        )
        return res.returncode, (res.stdout or "").strip()
    except (OSError, sp.SubprocessError) as exc:
        return 1, str(exc)


def _ldconfig_has_wgpu(ldconfig: str) -> bool:
    rc, out = _run_text([ldconfig, "-p"])
    return rc == 0 and "libwgpu_native.so" in out


def _refresh_ldconfig(prefix: Path, *, no_sudo: bool) -> None:
    if prefix.resolve() != DEFAULT_PREFIX.resolve():
        return
    ldconfig = _find_ldconfig()
    if not ldconfig:
        return
    need_sudo = not _is_root()
    if need_sudo and (no_sudo or not shutil.which("sudo")):
        return
    cmd = ["sudo", ldconfig] if need_sudo else [ldconfig]
    sp.run(cmd, check=True)
    # Fedora and Arch do not index /usr/local/lib in /etc/ld.so.conf by default.
    if not _ldconfig_has_wgpu(ldconfig) and LD_SO_CONF_DIR.is_dir():
        with TemporaryDirectory(prefix="bloodheroui-ldconf-") as temp:
            conf_src = Path(temp) / LD_SO_CONF_FILE.name
            conf_src.write_text(f"{DEFAULT_PREFIX / 'lib'}\n", encoding="utf-8")
            _install_file(conf_src, LD_SO_CONF_FILE, 0o644, use_sudo=need_sudo)
        sp.run(cmd, check=True)


def install_wgpu(
    prefix: Path,
    *,
    force: bool = False,
    no_sudo: bool = False,
    dry_run: bool = False,
    machine: str | None = None,
) -> tuple[str, str]:
    targets = wgpu_targets(prefix)
    missing = _missing_wgpu_targets(prefix)
    archive_name = linux_wgpu_archive(machine)
    digest = DIGESTS[archive_name]

    if not missing and not force:
        return (
            "ok",
            f"already installed under {prefix} (use --force to reinstall wgpu-native {WGPU})",
        )

    use_sudo = _needs_sudo(prefix)
    if use_sudo and no_sudo:
        raise RuntimeError(
            f"{prefix} is not writable and --no-sudo was passed. "
            "Re-run without --no-sudo, run as root, or pass a writable --prefix."
        )
    if use_sudo and not dry_run and not shutil.which("sudo"):
        raise RuntimeError(
            f"{prefix} is not writable and sudo was not found. "
            "Run as root or pass a writable --prefix."
        )

    if dry_run:
        via = "via sudo" if use_sudo else "directly"
        return (
            "plan",
            f"would download {archive_name} (sha256 {digest[:12]}...) and install to {prefix} {via}",
        )

    with TemporaryDirectory(prefix="bloodheroui-wgpu-") as temp:
        root = Path(temp)
        extracted = root / "wgpu"
        CI_SETUP.download(root, "gfx-rs/wgpu-native", WGPU, archive_name, extracted)
        for filename, (dest, mode) in targets.items():
            matches = [p for p in extracted.rglob(filename) if p.is_file()]
            if len(matches) != 1:
                raise RuntimeError(
                    f"Expected exactly 1 {filename} inside {archive_name}, found {len(matches)}"
                )
            _install_file(matches[0], dest, mode, use_sudo=use_sudo)

    _refresh_ldconfig(prefix, no_sudo=no_sudo)

    return (
        "ok",
        f"installed wgpu-native {WGPU} ({archive_name}, sha256 {digest[:12]}...) to {prefix}",
    )


def check_wgpu(prefix: Path) -> tuple[str, str]:
    missing = _missing_wgpu_targets(prefix)
    if missing:
        return (
            "fail",
            f"missing {', '.join(missing)} — run: python3 scripts/linux/setup.py",
        )
    if prefix.resolve() != DEFAULT_PREFIX.resolve():
        return (
            "warn",
            f"installed under {prefix} (Blood {BLOOD} expects /usr/local/include/webgpu and /usr/local/lib)",
        )
    ldconfig = _find_ldconfig()
    if ldconfig and not _ldconfig_has_wgpu(ldconfig):
        return (
            "warn",
            f"files present under {prefix}, but libwgpu_native.so is missing from ldconfig cache "
            f"(add /usr/local/lib to {LD_SO_CONF_FILE.as_posix()} on Fedora/Arch and run: sudo ldconfig)",
        )
    return ("ok", f"{prefix / 'lib/libwgpu_native.so'} + webgpu headers")


def check_blood() -> tuple[str, str]:
    exe = shutil.which("blood")
    if not exe:
        return (
            "fail",
            f"not found on PATH — install Blood {BLOOD} from https://github.com/anomalyco/blood/releases/tag/v{BLOOD}",
        )
    rc, out = _run_text([exe, "--version"])
    if rc != 0:
        return ("fail", f"{exe} --version failed: {out}")
    first = out.splitlines()[0] if out else exe
    if not re.search(rf"\b{re.escape(BLOOD)}\b", out):
        return (
            "warn",
            f"{first} (this workspace pins Blood {BLOOD})",
        )
    db = os.environ.get("BLOOD_DB")
    if db:
        try:
            if Path(db).resolve().is_relative_to(ROOT.resolve()):
                return (
                    "warn",
                    f"{first} — BLOOD_DB ({db}) is inside this checkout; move it outside (e.g. export BLOOD_DB=\"$(mktemp -d)/store\")",
                )
        except OSError:
            pass
    return ("ok", first)


def _find_clang() -> tuple[str | None, bool]:
    """Return (compiler_path, from_llvm19_dir)."""
    env_cc = os.environ.get("BLOOD_CC")
    if env_cc:
        found = shutil.which(env_cc) or (env_cc if Path(env_cc).is_file() else None)
        return found, False
    for name in ("clang-19", "clang"):
        found = shutil.which(name)
        if found:
            return found, False
    llvm19_clang = LLVM19_BIN / "clang-19"
    if llvm19_clang.is_file():
        return str(llvm19_clang), True
    return None, False


def parse_clang_major(version_text: str) -> int | None:
    match = re.search(r"clang version (\d+)\.(\d+)", version_text)
    return int(match.group(1)) if match else None


def check_clang() -> tuple[str, str]:
    compiler, in_llvm19_dir = _find_clang()
    if not compiler:
        env_cc = os.environ.get("BLOOD_CC")
        hint = f"BLOOD_CC={env_cc!r} not found" if env_cc else "clang not found on PATH"
        return (
            "fail",
            f"{hint} — install Clang {RECOMMENDED_CLANG_MAJOR}+ (see docs/platforms.md)",
        )
    rc, out = _run_text([compiler, "--version"])
    if rc != 0:
        return ("fail", f"{compiler} --version failed: {out}")
    major = parse_clang_major(out)
    first = out.splitlines()[0] if out else compiler
    if major is None:
        return ("warn", f"{compiler} ({first}) — could not parse Clang major version")
    if major < MIN_CLANG_MAJOR:
        return (
            "fail",
            f"{compiler} is Clang {major}; BloodHeroUI requires Clang {MIN_CLANG_MAJOR}+ ({RECOMMENDED_CLANG_MAJOR}+ recommended on Linux)",
        )
    notes = []
    if major < RECOMMENDED_CLANG_MAJOR:
        notes.append(
            f"Clang {RECOMMENDED_CLANG_MAJOR}+ is recommended on Linux and required for build_release.py"
        )
    if in_llvm19_dir:
        notes.append(f'add {LLVM19_BIN} to PATH or set BLOOD_CC="{compiler}"')
    elif not os.environ.get("BLOOD_CC") and Path(compiler).name == "clang-19":
        notes.append("set export BLOOD_CC=clang-19 so Blood selects clang-19")
    if notes:
        return ("warn", f"{compiler} (Clang {major}) — {'; '.join(notes)}")
    return ("ok", f"{compiler} (Clang {major})")


def check_lld() -> tuple[str, str]:
    for name in ("ld.lld", "lld"):
        found = shutil.which(name)
        if found:
            return ("ok", found)
    for name in ("ld.lld", "lld"):
        candidate = LLVM19_BIN / name
        if candidate.is_file():
            return (
                "warn",
                f"{candidate} (add {LLVM19_BIN} to PATH so clang -fuse-ld=lld finds ld.lld)",
            )
    for name in ("ld.lld-19", "lld-19"):
        found = shutil.which(name)
        if found:
            return (
                "warn",
                f"{found} (add {LLVM19_BIN} to PATH so clang -fuse-ld=lld finds unversioned ld.lld)",
            )
    return ("fail", "lld not found — install lld-19 (Ubuntu/Debian) or lld (Fedora/Arch)")


def _header_exists(candidates: tuple[str, ...], include_dirs: list[Path]) -> bool:
    for base in include_dirs:
        for rel in candidates:
            if (base / rel).is_file():
                return True
    return False


def check_headers() -> tuple[str, str]:
    pkg_config = shutil.which("pkg-config")
    include_dirs = [Path("/usr/include"), Path("/usr/local/include")]
    usr_inc = Path("/usr/include")
    if usr_inc.is_dir():
        for entry in sorted(usr_inc.iterdir()):
            if entry.is_dir() and entry.name.endswith("-linux-gnu"):
                include_dirs.append(entry)

    missing = []
    for label, pc_name, rel_headers in SYSTEM_HEADERS:
        found = False
        if pkg_config:
            rc, _ = _run_text([pkg_config, "--exists", pc_name])
            found = rc == 0
        if not found:
            found = _header_exists(rel_headers, include_dirs)
        if not found:
            missing.append(label)
    if missing:
        return (
            "fail",
            f"missing dev headers for {', '.join(missing)} — install the distro packages in docs/platforms.md",
        )
    return ("ok", ", ".join(label for label, _, _ in SYSTEM_HEADERS))


def parse_vulkan_devices(summary: str) -> list[tuple[str, str]]:
    devices: list[tuple[str, str]] = []
    name: str | None = None
    kind: str | None = None

    def flush() -> None:
        nonlocal name, kind
        if name is not None:
            devices.append((name, kind or "UNKNOWN"))
        name = None
        kind = None

    for raw in summary.splitlines():
        line = raw.strip()
        if re.fullmatch(r"GPU\d+:", line):
            flush()
            continue
        if line.startswith("deviceName"):
            _, _, val = line.partition("=")
            if name is not None:
                flush()
            name = val.strip()
        elif line.startswith("deviceType"):
            _, _, val = line.partition("=")
            if kind is not None and name is not None:
                flush()
            kind = val.strip()
    flush()
    return devices


def check_vulkan() -> tuple[str, str]:
    exe = shutil.which("vulkaninfo")
    if exe:
        rc, out = _run_text([exe, "--summary"], timeout=15)
        devices = parse_vulkan_devices(out)
        if rc == 0 and devices:
            desc = ", ".join(f"{name} ({kind})" for name, kind in devices)
            if all("CPU" in kind for _, kind in devices):
                return (
                    "ok",
                    f"{desc} — software Vulkan (install GPU vendor drivers for hardware acceleration)",
                )
            return ("ok", desc)
        detail = out.splitlines()[0] if out else "no Vulkan physical devices reported"
        return (
            "fail",
            f"vulkaninfo --summary found no usable adapter ({detail}) — install Vulkan drivers (e.g. mesa-vulkan-drivers)",
        )

    icds = []
    for folder in (Path("/usr/share/vulkan/icd.d"), Path("/etc/vulkan/icd.d")):
        if folder.is_dir():
            icds.extend(sorted(folder.glob("*.json")))
    if icds:
        return (
            "warn",
            f"found {len(icds)} Vulkan ICD manifest(s), but vulkaninfo is not installed (install vulkan-tools to verify the active GPU)",
        )
    return (
        "fail",
        "no vulkaninfo or Vulkan ICD manifests found — install mesa-vulkan-drivers, libvulkan1 and vulkan-tools",
    )


def parse_rust_version(text: str) -> tuple[int, int] | None:
    match = re.search(r"rustc (\d+)\.(\d+)\.\d+", text)
    return (int(match.group(1)), int(match.group(2))) if match else None


def check_release_tools() -> list[tuple[str, str, str]]:
    results: list[tuple[str, str, str]] = []
    cargo = shutil.which("cargo")
    rustc = shutil.which("rustc")
    if not cargo or not rustc:
        results.append(
            (
                "rust/cargo",
                "fail",
                "cargo/rustc not found — required only for scripts/build_release.py (Rust 1.89+)",
            )
        )
    else:
        rc, out = _run_text([rustc, "--version"])
        ver = parse_rust_version(out) if rc == 0 else None
        if ver is None:
            results.append(("rust/cargo", "warn", f"could not parse rustc version ({out})"))
        elif ver < MIN_RUST_VERSION:
            results.append(
                (
                    "rust/cargo",
                    "fail",
                    f"rustc {ver[0]}.{ver[1]} is older than required {MIN_RUST_VERSION[0]}.{MIN_RUST_VERSION[1]}+",
                )
            )
        else:
            results.append(("rust/cargo", "ok", out.splitlines()[0]))

    scanner = shutil.which("wayland-scanner")
    if scanner:
        results.append(("wayland-scanner", "ok", scanner))
    else:
        results.append(
            (
                "wayland-scanner",
                "fail",
                "not found — install libwayland-bin (Ubuntu/Debian) or wayland-devel (Fedora) for scripts/build_release.py",
            )
        )

    proto_dir = Path(os.environ.get("WAYLAND_PROTOCOLS_DIR", "/usr/share/wayland-protocols"))
    xml = proto_dir / "unstable/text-input/text-input-unstable-v3.xml"
    if xml.is_file():
        results.append(("wayland-protocols", "ok", str(xml)))
    else:
        results.append(
            (
                "wayland-protocols",
                "fail",
                f"missing {xml} — install wayland-protocols (or set WAYLAND_PROTOCOLS_DIR)",
            )
        )
    return results


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check",
        action="store_true",
        help="Only verify wgpu-native and Linux host prerequisites without installing anything",
    )
    parser.add_argument(
        "--force",
        action="store_true",
        help="Re-download and reinstall wgpu-native even if it is already present",
    )
    parser.add_argument(
        "--prefix",
        type=Path,
        default=DEFAULT_PREFIX,
        help=f"Install prefix for wgpu-native (default: {DEFAULT_PREFIX})",
    )
    parser.add_argument(
        "--no-sudo",
        action="store_true",
        help="Never invoke sudo when installing into --prefix",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Show what would be installed and run host checks without modifying the system",
    )
    parser.add_argument(
        "--wgpu-only",
        action="store_true",
        help="Install/check wgpu-native and Vulkan only (skip Blood, Clang, lld and dev-header checks; useful for prebuilt binaries)",
    )
    parser.add_argument(
        "--release",
        action="store_true",
        help="Also verify optional maintainer release-builder tools (Rust 1.89+/Cargo, wayland-scanner, wayland-protocols)",
    )
    args = parser.parse_args(argv)

    if platform.system() != "Linux":
        raise SystemExit(
            f"scripts/linux/setup.py is for Linux hosts (detected {platform.system()}). "
            "See docs/platforms.md for your platform."
        )

    arch = platform.machine()
    print(f"BloodHeroUI Linux setup ({arch} | Blood {BLOOD} | wgpu-native {WGPU})")

    rows: list[tuple[str, str, str]] = []
    planned_install = False
    if not args.check:
        try:
            status, detail = install_wgpu(
                args.prefix,
                force=args.force,
                no_sudo=args.no_sudo,
                dry_run=args.dry_run,
            )
        except Exception as exc:
            rows.append(("wgpu-install", "fail", str(exc)))
        else:
            rows.append(("wgpu-install", status, detail))
            planned_install = args.dry_run and status == "plan"

    if planned_install:
        rows.append(("wgpu-native", "plan", f"would install under {args.prefix} (--dry-run)"))
    else:
        rows.append(("wgpu-native", *check_wgpu(args.prefix)))

    if not args.wgpu_only:
        rows.extend(
            [
                ("blood", *check_blood()),
                ("clang", *check_clang()),
                ("lld", *check_lld()),
                ("headers", *check_headers()),
            ]
        )
    rows.append(("vulkan", *check_vulkan()))
    if args.release:
        rows.extend(check_release_tools())

    for label, status, detail in rows:
        print(f"  [{status:<4}] {label:<18} {detail}")

    failures = [label for label, status, _ in rows if status == "fail"]
    if failures:
        print(f"\nMissing or invalid prerequisites: {', '.join(failures)}")
        print("See docs/platforms.md#linux-x86-64-and-arm64 for distro install commands.")
        return 1

    if args.dry_run:
        print("\nDry run complete (no files were modified).")
        return 0

    if args.wgpu_only:
        print("\nwgpu-native and Vulkan runtime are ready.")
        return 0

    print("\nLinux Quick Start environment is ready.")
    print('  export BLOOD_DB="$(mktemp -d)/store"')
    if not os.environ.get("BLOOD_CC") and shutil.which("clang-19"):
        print("  export BLOOD_CC=clang-19")
    if not shutil.which("ld.lld") and (LLVM19_BIN / "ld.lld").is_file():
        print(f'  export PATH="{LLVM19_BIN}:$PATH"')
    print("  blood pkg fetch && blood load .")
    print("  blood build gallery.main -o ../gallery-app && ../gallery-app --accent blood-red")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
