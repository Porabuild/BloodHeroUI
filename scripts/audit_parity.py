#!/usr/bin/env python3
"""Parallel anti-blindspot parity audit beyond static rest-state screenshots.

Covers the five dynamic axes that static rest-only sweeps miss:
  1. Interactive hover, multi-select and variant-toggle captures (accordion,
     toolbar, listbox multi-select, range-calendar midpoint hover, command palette).
  2. Mid-animation frame strips (progress_circle, pagination, toast, overlays shell).
  3. Rendered pixel-edge corner checks (ColorArea bottom-left / bottom-right AA rim).
  4. Native macOS vs HeroUI / baseline parallel `ui-diff` comparison (optional `--ref`).
  5. Contact-sheet output (`>=1080p`, aspect-ratio preserved) for instant visual review.
"""
from __future__ import annotations

import argparse
import concurrent.futures
import json
import pathlib
import shutil
import subprocess
import sys
import time
from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parent.parent


def run_capture(bin_path: pathlib.Path, args: list[str]) -> float:
    t0 = time.monotonic()
    subprocess.run([str(bin_path)] + args, check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    return time.monotonic() - t0


def check_color_area_corners(png: pathlib.Path) -> dict[str, int]:
    """Fail if dual-pass SDF AA fringing bleeds bright white/hue pixels at bottom corners."""
    im = Image.open(png).convert("RGB")
    w, h = im.size
    top_y = left_x = right_x = None
    for y in range(h):
        for x in range(w):
            r, g, b = im.getpixel((x, y))
            if r > 200 and g > 200 and b > 200:
                if top_y is None:
                    top_y = y
                if left_x is None or x < left_x:
                    left_x = x
                if right_x is None or x > right_x:
                    right_x = x
    if top_y is None or left_x is None or right_x is None:
        raise RuntimeError(f"Could not locate ColorArea top-left bright corner in {png}")
    # 224pt square at 2x = 448px; auto-scale if 1x.
    side = 448 if w >= 1200 else 224
    bot_y = top_y + side
    pad = 24 if side == 448 else 12
    bl = max(
        max(im.getpixel((x, y)))
        for y in range(max(0, bot_y - pad), min(h, bot_y + 4))
        for x in range(max(0, left_x - 4), min(w, left_x + pad))
    )
    br = max(
        max(im.getpixel((x, y)))
        for y in range(max(0, bot_y - pad), min(h, bot_y + 4))
        for x in range(max(0, right_x - pad), min(w, right_x + 4))
    )
    if bl > 35 or br > 35:
        raise RuntimeError(
            f"ColorArea bottom-corner rim bleed in {png}: bottom-left maxRGB={bl}, bottom-right maxRGB={br} (limit 35)"
        )
    return {"bottom_left_max_rgb": bl, "bottom_right_max_rgb": br}


def check_progress_text_steady(strip_png: pathlib.Path) -> dict[str, float]:
    """Verify the centered readout row inside the 5 ProgressCircles does not bounce vertically."""
    im = Image.open(strip_png).convert("RGB")
    w, h = im.size
    frames = 4
    fw = w // frames
    ys: list[float] = []
    for f in range(frames):
        # Sample bright white readout text pixels near vertical center band.
        xs0 = f * fw + int(fw * 0.15)
        xs1 = f * fw + int(fw * 0.85)
        ys0 = int(h * 0.30)
        ys1 = int(h * 0.56)
        sum_y = 0.0
        cnt = 0
        for y in range(ys0, ys1):
            for x in range(xs0, xs1):
                r, g, b = im.getpixel((x, y))
                if r > 220 and g > 220 and b > 220:
                    sum_y += y
                    cnt += 1
        if cnt > 0:
            ys.append(sum_y / cnt)
    drift = (max(ys) - min(ys)) if len(ys) >= 2 else 0.0
    if drift > 2.5:
        raise RuntimeError(f"ProgressCircle readout bounced vertically across frames: drift={drift:.2f}px (limit 2.5px)")
    return {"vertical_centroid_drift_px": round(drift, 2)}


def build_contact_sheet(tiles: list[tuple[str, pathlib.Path]], dest: pathlib.Path) -> None:
    """Build a crisp >=1920px wide labeled 2-column grid preserving every tile's native aspect ratio."""
    cols = 2
    cell_w = 940
    pad = 24
    header_h = 34
    rows = (len(tiles) + cols - 1) // cols
    rendered: list[tuple[str, Image.Image]] = []
    for label, path in tiles:
        im = Image.open(path).convert("RGB")
        scale = cell_w / im.width
        resized = im.resize((cell_w, max(1, round(im.height * scale))), Image.Resampling.LANCZOS)
        rendered.append((label, resized))
    row_heights: list[int] = []
    for r in range(rows):
        chunk = rendered[r * cols : (r + 1) * cols]
        row_heights.append(max(im.height for _, im in chunk) + header_h)
    total_w = cols * cell_w + (cols + 1) * pad
    total_h = sum(row_heights) + (rows + 1) * pad
    canvas = Image.new("RGB", (total_w, total_h), (12, 12, 15))
    draw = ImageDraw.Draw(canvas)
    y = pad
    for r in range(rows):
        chunk = rendered[r * cols : (r + 1) * cols]
        x = pad
        for label, im in chunk:
            draw.text((x + 6, y + 8), label, fill=(235, 235, 240))
            canvas.paste(im, (x, y + header_h))
            x += cell_w + pad
        y += row_heights[r] + pad
    canvas.save(dest)


def main() -> int:
    parser = argparse.ArgumentParser(description="Parallel anti-blindspot parity audit for BloodHeroUI.")
    parser.add_argument("--bin", required=True, type=pathlib.Path, help="Path to gallery-app binary")
    parser.add_argument("--out", required=True, type=pathlib.Path, help="Output directory")
    parser.add_argument("--accent", default="blood-red", help="Accent preset (default: blood-red)")
    parser.add_argument("--jobs", type=int, default=4, help="Parallel capture/diff workers (default: 4)")
    parser.add_argument("--ref-dir", type=pathlib.Path, help="Optional reference directory for parallel ui-diff")
    args = parser.parse_args()

    t_start = time.monotonic()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    scripts_dir = out / "scripts"
    scripts_dir.mkdir(exist_ok=True)

    def write_script(name: str, events: list[dict[str, object]]) -> str:
        p = scripts_dir / f"{name}.json"
        p.write_text(json.dumps({"events": events}))
        return str(p)

    # 1. Interactive hover, multi-select, variant-toggle, and mid-motion scripts.
    s_acc = write_script("acc_hover", [
        {"t": 0.04, "type": "tap", "key": "root/stage/questions/accordion/#0/section/header/trigger", "hold": 0.02},
        {"t": 0.34, "type": "move", "key": "root/stage/questions/accordion/#0/section/header/trigger"},
    ])
    s_tb_u = write_script("toolbar_u", [
        {"t": 0.04, "type": "move", "key": "root/stage/toolbar/format/#2/action"},
    ])
    s_tb_copy = write_script("toolbar_copy", [
        {"t": 0.04, "type": "move", "key": "root/stage/toolbar/clipboard/copy/action"},
    ])
    s_lb = write_script("listbox_multi", [
        {"t": 0.02, "type": "tap", "key": "root/stage/box/list/rows/#1", "hold": 0.02},
        {"t": 0.08, "type": "tap", "key": "root/stage/box/list/rows/#2", "hold": 0.02},
        {"t": 0.14, "type": "move", "x": 10, "y": 10},
    ])
    s_tabs_line = write_script("tabs_underline", [
        {"t": 0.04, "type": "tap", "key": "root/stage/secondary/action", "hold": 0.02},
    ])
    s_prog = write_script("progress_step", [
        {"t": 0.04, "type": "tap", "key": "root/stage/adjust/more/action", "hold": 0.02},
        {"t": 0.16, "type": "tap", "key": "root/stage/adjust/less/action", "hold": 0.02},
    ])
    s_pg = write_script("pagination_jump", [
        {"t": 0.04, "type": "tap", "key": "root/stage/pagination/#12/action", "hold": 0.02},
        {"t": 0.14, "type": "tap", "key": "root/stage/pagination/#11/action", "hold": 0.02},
    ])
    s_toast = write_script("toast_stack", [
        {"t": 0.02, "type": "tap", "key": "root/stage/buttons/success/action", "hold": 0.02},
        {"t": 0.08, "type": "tap", "key": "root/stage/buttons/warn/action", "hold": 0.02},
        {"t": 0.14, "type": "tap", "key": "root/stage/buttons/danger/action", "hold": 0.02},
        {"t": 0.30, "type": "key", "name": "Escape"},
    ])
    s_overlays_dd = write_script("overlays_dropdown", [
        {"t": 0.04, "type": "tap", "key": "root/shell/main/overlays/choices/example/actions/dropdown/action", "hold": 0.02},
    ])

    accent = args.accent
    jobs: list[tuple[str, list[str], pathlib.Path]] = [
        ("CommandPalette (Light · Rounded Search)", ["--scene", "command-palette-open", "--theme", "light", "--accent", accent, "--scale", "2", "--snap", str(out / "cmd-light.png")], out / "cmd-light.png"),
        ("CommandPalette (Dark · Rounded Search)", ["--scene", "command-palette-open", "--theme", "dark", "--accent", accent, "--scale", "2", "--snap", str(out / "cmd-dark.png")], out / "cmd-dark.png"),
        ("Accordion (Dark · Hovered Item #0 Edge-to-Edge)", ["--scene", "focused:accordion", "--theme", "dark", "--accent", accent, "--scale", "2", "--fps", "60", "--frames", "30", "--script", s_acc, "--snap", str(out / "acc-hover-dark.png")], out / "acc-hover-dark.png"),
        ("Toolbar (Dark · Hovered U Pill Group)", ["--scene", "focused:toolbar", "--theme", "dark", "--accent", accent, "--scale", "2", "--fps", "60", "--frames", "12", "--script", s_tb_u, "--snap", str(out / "toolbar-hover-u.png")], out / "toolbar-hover-u.png"),
        ("Toolbar (Dark · Hovered Copy Pill Group)", ["--scene", "focused:toolbar", "--theme", "dark", "--accent", accent, "--scale", "2", "--fps", "60", "--frames", "12", "--script", s_tb_copy, "--snap", str(out / "toolbar-hover-copy.png")], out / "toolbar-hover-copy.png"),
        ("ListBox (Dark · 3 Adjacent Selected Rows · 4pt Gap)", ["--scene", "focused:listbox", "--theme", "dark", "--accent", accent, "--scale", "2", "--fps", "60", "--frames", "24", "--script", s_lb, "--snap", str(out / "listbox-multi-dark.png")], out / "listbox-multi-dark.png"),
        ("ColorArea (Dark · Zero Bottom-Corner Rim Bleed)", ["--scene", "focused:colorarea", "--theme", "dark", "--accent", accent, "--scale", "2", "--snap", str(out / "colorarea-dark.png")], out / "colorarea-dark.png"),
        ("Tabs (Dark · Underline Variant Same Height)", ["--scene", "focused:tabs", "--theme", "dark", "--accent", accent, "--scale", "2", "--fps", "60", "--frames", "24", "--script", s_tabs_line, "--snap", str(out / "tabs-underline-dark.png")], out / "tabs-underline-dark.png"),
        ("Overlays Shell (Dark · Dropdown Without Blur/Tray)", ["--scene", "overlays", "--theme", "dark", "--accent", accent, "--fps", "60", "--frames", "18", "--script", s_overlays_dd, "--snap", str(out / "overlays-dropdown-dark.png")], out / "overlays-dropdown-dark.png"),
        ("ProgressCircle Strip (+10% / -10% Steady Readout)", ["--scene", "focused:progresscircle", "--theme", "dark", "--accent", accent, "--fps", "60", "--frames", "24", "--script", s_prog, "--strip", str(out / "progress-strip.png")], out / "progress-strip.png"),
        ("Pagination Strip (3 -> 12 -> 11 No Overlap)", ["--scene", "focused:pagination", "--theme", "dark", "--accent", accent, "--fps", "60", "--frames", "24", "--script", s_pg, "--strip", str(out / "pagination-strip.png")], out / "pagination-strip.png"),
        ("Toast Strip (3x Push + Escape No Ghosts)", ["--scene", "focused:toast", "--theme", "dark", "--accent", accent, "--fps", "60", "--frames", "30", "--script", s_toast, "--strip", str(out / "toast-strip.png")], out / "toast-strip.png"),
    ]

    workers = max(1, min(args.jobs, 6))
    timings: dict[str, float] = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as pool:
        future_map = {pool.submit(run_capture, args.bin, cmd): (label, path) for label, cmd, path in jobs}
        for fut in concurrent.futures.as_completed(future_map):
            label, path = future_map[fut]
            timings[path.name] = round(fut.result(), 3)

    # Quantitative pixel-edge and mid-motion gates.
    color_metrics = check_color_area_corners(out / "colorarea-dark.png")
    prog_metrics = check_progress_text_steady(out / "progress-strip.png")

    # Build >=1080p contact sheets (split into 2 sheets so every crop renders crisp & full-res).
    static_tiles = [(label, path) for label, _, path in jobs[:8]]
    motion_tiles = [(label, path) for label, _, path in jobs[8:]]
    build_contact_sheet(static_tiles, out / "sheet-01-hover-layout.png")
    build_contact_sheet(motion_tiles, out / "sheet-02-motion-shell.png")

    # Optional parallel `ui-diff` against a reference directory.
    diff_results: list[dict[str, object]] = []
    ui_diff = shutil.which("ui-diff") or str(pathlib.Path.home() / ".local/bin/ui-diff")
    if args.ref_dir and pathlib.Path(ui_diff).exists():
        ref_dir = args.ref_dir.resolve()
        pairs = [(ref_dir / p.name, p) for _, _, p in jobs if (ref_dir / p.name).exists()]
        def run_diff(pair: tuple[pathlib.Path, pathlib.Path]) -> dict[str, object]:
            ref_p, cur_p = pair
            res = subprocess.run([ui_diff, str(ref_p), str(cur_p), "--json"], capture_output=True, text=True, check=False)
            return {"file": cur_p.name, "exit": res.returncode, "output": res.stdout.strip()[:400]}
        with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as pool:
            diff_results = list(pool.map(run_diff, pairs))

    elapsed = round(time.monotonic() - t_start, 2)
    summary = {
        "elapsed_s": elapsed,
        "workers": workers,
        "captures": len(jobs),
        "color_area": color_metrics,
        "progress_circle": prog_metrics,
        "timings_s": timings,
        "ui_diff": diff_results,
    }
    (out / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(f"audit_parity: {len(jobs)} captures + pixel/motion gates passed in {elapsed}s ({workers} workers)")
    print(f"  color_area={color_metrics} progress_circle={prog_metrics}")
    print(f"  sheets: {out / 'sheet-01-hover-layout.png'}, {out / 'sheet-02-motion-shell.png'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
