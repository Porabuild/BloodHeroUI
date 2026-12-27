#!/usr/bin/env python3
"""Stage pinned compiler and graphics dependencies on disposable CI runners."""

import argparse
import os
import platform
import shutil
import subprocess as sp
import tarfile
import time
import zipfile
from hashlib import sha256
from pathlib import Path
from urllib.request import urlopen

BLOOD = "0.0.23"
WGPU = "29.0.1.1"
DIGESTS = {
    "blood-0.0.23-linux-arm64.tar.gz": "d91624e00ac7560d213b17b6e0e44bd147710971a15a4fbd6985bf6efb506d7e",
    "blood-0.0.23-linux-x86_64.tar.gz": "22bc7b4896607dfc0d69dab91db54416b94367b81646e77d12054f682866ec9a",
    "blood-0.0.23-macos-arm64.tar.gz": "f211878a859e2c230a952092a10b07979783afc18d68ab321f4ea927c3e34355",
    "blood-0.0.23-windows-x86_64.zip": "5db3eb5c56217271f373b0000e5e6f8943a2eb22bf043af9d9da8aa95a2869dc",
    "wgpu-linux-aarch64-release.zip": "015fcdf1dbae82e614a783cc38017e5399ae0927a889fe9b69c9b664bc61b47a",
    "wgpu-linux-x86_64-release.zip": "95a4d90c071005a98d03eab348beaa6b07e16eb00d1dcdb9f8348f75eb97ec5a",
}
ROOT = Path(__file__).resolve().parents[2]


def download(root, repo, version, name, dest):
    url = f"https://github.com/{repo}/releases/download/v{version}/{name}"
    archive = root / name
    for attempt in range(3):
        try:
            with urlopen(url, timeout=90) as response, archive.open("wb") as out:
                shutil.copyfileobj(response, out)
            break
        except OSError:
            if attempt == 2:
                raise
            time.sleep(2**attempt)
    if sha256(archive.read_bytes()).hexdigest() != DIGESTS[name]:
        raise RuntimeError(f"Release digest mismatch for {name}")
    dest.mkdir(parents=True, exist_ok=True)
    if name.endswith(".zip"):
        with zipfile.ZipFile(archive) as files:
            files.extractall(dest)
    else:
        with tarfile.open(archive) as files:
            files.extractall(dest, filter="data")
    print(f"{name} verified")


def linux(root, arch):
    gpu = root / "wgpu"
    platform_name = "aarch64" if arch == "arm64" else arch
    download(
        root, "gfx-rs/wgpu-native", WGPU, f"wgpu-linux-{platform_name}-release.zip", gpu
    )
    for name in ["webgpu.h", "wgpu.h"]:
        (source,) = gpu.rglob(name)
        sp.run(
            ["sudo", "install", "-Dm644", source, "/usr/local/include/webgpu/" + name],
            check=True,
        )
    (library,) = gpu.rglob("libwgpu_native.so")
    sp.run(
        ["sudo", "install", "-Dm755", library, "/usr/local/lib/libwgpu_native.so"],
        check=True,
    )
    sp.run(
        [
            "sudo",
            "install",
            "-Dm644",
            ROOT / "scripts/linux/blood_ui_dependencies.h",
            "/usr/local/include/blood_ui_dependencies.h",
        ],
        check=True,
    )
    sp.run(["sudo", "ldconfig"], check=True)
    (root / "runtime").mkdir(exist_ok=True, mode=0o700)
    driver = next(Path("/usr/share/vulkan/icd.d").glob("*lvp*.json"))
    return {
        "BLOOD_CC": str(ROOT / "scripts/linux/blood-cc"),
        "VK_DRIVER_FILES": str(driver),
        "VK_ICD_FILENAMES": str(driver),
        "XDG_RUNTIME_DIR": str(root / "runtime"),
        "LP_NUM_THREADS": "3",
        "BLOODHERO_ACCESSKIT_TARGET": str(root / "atspi-target"),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--compiler-only",
        action="store_true",
        help="Install only the verified Blood compiler (skip wgpu-native and Vulkan setup)",
    )
    args = parser.parse_args()
    if (
        os.environ.get("GITHUB_ACTIONS") != "true"
        or os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted"
    ):
        raise SystemExit(
            "For GitHub-hosted CI only. See docs/platforms.md for local setup."
        )
    root = Path(os.environ["RUNNER_TEMP"]) / "bloodheroui"
    root.mkdir(exist_ok=True)
    tool = root / "compiler"
    system = {"Linux": "linux", "Windows": "windows", "Darwin": "macos"}[
        platform.system()
    ]
    arch = {
        "arm64": "arm64",
        "aarch64": "arm64",
        "amd64": "x86_64",
        "x86_64": "x86_64",
    }[platform.machine().lower()]
    ext = "zip" if system == "windows" else "tar.gz"
    download(
        root, "anomalyco/blood", BLOOD, f"blood-{BLOOD}-{system}-{arch}.{ext}", tool
    )
    env = {
        "BLOOD_DB": str(root / "db"),
        "BLOOD_PKG_CACHE": str(root / "pkgs"),
        "BLOOD_JOBS": "3",
        "BLOOD_THREADS": "3",
        "BLOOD_NO_VERDICT_CACHE": "1",
        "PYTHONUTF8": "1",
        "PYTHONDONTWRITEBYTECODE": "1",
        "GIT_TERMINAL_PROMPT": "0",
    }
    path = [tool]
    if system == "linux" and not args.compiler_only:
        env.update(linux(root, arch))
        path.insert(0, Path("/usr/lib/llvm-19/bin"))
    if system == "windows":
        path = [tool / "bin", Path("C:/Program Files/LLVM/bin")]
        env.update(BLOOD_CC=str(path[1] / "clang.exe"))
    if system == "macos":
        env["BLOOD_CC"] = sp.check_output(
            ["xcrun", "--find", "clang"], text=True
        ).strip()
    with Path(os.environ["GITHUB_ENV"]).open("a", encoding="utf-8") as out:
        for key, value in env.items():
            print(f"{key}={value}", file=out)
    with Path(os.environ["GITHUB_PATH"]).open("a", encoding="utf-8") as out:
        for folder in path:
            print(folder, file=out)


if __name__ == "__main__":
    main()
