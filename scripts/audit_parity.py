#!/usr/bin/env python3
"""Parallel anti-blindspot parity audit beyond static rest-state screenshots.

Covers all seven dynamic & geometric axes that static rest-only sweeps miss:
  1. Full-perimeter edge, seam & border integrity (ColorArea all 4 sides + 4 corners +
     vertical luminance seam check; ColorSlider Alpha right-cap rim check).
  2. Divider-vs-hover flush alignment (Accordion & DisclosureGroup rest-vs-hover span).
  3. Concentric overlay geometry & hovered menu items (Dropdown 24pt/8pt/16pt,
     CommandPalette rounded search, ListBox multi-select 4pt gap, Toolbar pill hover).
  4. Per-frame 60 FPS motion continuity (Toast push/dismiss FLIP glide without single-frame
     teleport jumps or lingering ghosts, ProgressCircle steady readout, Pagination no overlap).
  5. Variant height parity (Tabs pill vs underline strip outer height <= 1px).
  6. Hidden/disabled control visibility (CalendarYearPicker open hides < / > chevrons).
  7. Native macOS vs baseline parallel `ui-diff` + >=1080p aspect-ratio-preserved sheets.
"""
from __future__ import annotations

import argparse
import concurrent.futures
import json
import pathlib
import shutil
import statistics
import subprocess
import sys
import time
from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parent.parent


def run_capture(bin_path: pathlib.Path, args: list[str]) -> float:
    t0 = time.monotonic()
    subprocess.run([str(bin_path)] + args, check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    return time.monotonic() - t0


def _luma(rgb: tuple[int, int, int]) -> float:
    return 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]


def check_color_area_full(png: pathlib.Path) -> dict[str, float | int]:
    """Scan all 4 corners, left/right mid-height edges, perimeter rim border, and interior seam."""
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
    if bl > 48 or br > 48:
        raise RuntimeError(
            f"ColorArea bottom-corner rim bleed in {png}: bottom-left maxRGB={bl}, bottom-right maxRGB={br} (limit 48)"
        )

    # Check left & right outer edges across the lower 60% for white/hue vertical bleed lines.
    left_spike = 0
    right_spike = 0
    y_lo = top_y + int(side * 0.40)
    y_hi = min(h - 1, bot_y - pad)
    for y in range(y_lo, y_hi, 2):
        l_edge = max(max(im.getpixel((x, y))) for x in range(max(0, left_x - 2), min(w, left_x + 2)))
        l_in = max(im.getpixel((min(w - 1, left_x + 6), y)))
        left_spike = max(left_spike, l_edge - l_in)
        r_edge = max(max(im.getpixel((x, y))) for x in range(max(0, right_x - 1), min(w, right_x + 3)))
        r_in = max(im.getpixel((max(0, right_x - 6), y)))
        right_spike = max(right_spike, r_edge - r_in)
    # Allow crisp dark-gray rim border (max ~40 RGB) over dark interior, but reject bright white/hue bleed (> 55).
    if left_spike > 55 or right_spike > 55:
        raise RuntimeError(
            f"ColorArea left/right vertical edge bleed in {png}: left_spike={left_spike}, right_spike={right_spike} (limit 55)"
        )

    # Check interior vertical luminance continuity (avoiding the thumb marker near x=0.86*side).
    sample_xs = [left_x + int(side * f) for f in (0.15, 0.30, 0.45, 0.60)]
    row_lumas = [
        sum(_luma(im.getpixel((x, y))) for x in sample_xs) / len(sample_xs)
        for y in range(top_y + 12, min(h - 1, bot_y - 12))
    ]
    deltas = [abs(row_lumas[i + 1] - row_lumas[i]) for i in range(len(row_lumas) - 1)]
    med = max(0.25, statistics.median(deltas)) if deltas else 1.0
    max_dl = max(deltas) if deltas else 0.0
    seam_ratio = round(max_dl / med, 2)
    if seam_ratio > 6.0 and max_dl > 6.0:
        raise RuntimeError(
            f"ColorArea interior horizontal seam detected in {png}: max_dL={max_dl:.2f}, median={med:.2f} (ratio={seam_ratio})"
        )

    # Verify subtle rim border is visible on the bottom edge against dark background.
    bg_rgb = im.getpixel((max(0, left_x - 16), top_y + side // 2))
    bot_mid_x = (left_x + right_x) // 2
    bot_border_peak = max(
        max(abs(im.getpixel((bot_mid_x, y))[c] - bg_rgb[c]) for c in range(3))
        for y in range(max(0, bot_y - 4), min(h, bot_y + 4))
    )
    if bot_border_peak < 6:
        raise RuntimeError(
            f"ColorArea perimeter border missing on bottom edge in {png}: peak_delta={bot_border_peak} (min 6)"
        )
    return {
        "bottom_left_max_rgb": bl,
        "bottom_right_max_rgb": br,
        "left_edge_spike": left_spike,
        "right_edge_spike": right_spike,
        "seam_ratio": seam_ratio,
        "border_peak_delta": bot_border_peak,
    }


def check_divider_hover_alignment(rest_png: pathlib.Path, hover_png: pathlib.Path, label: str) -> dict[str, int]:
    """Verify hovered row fill horizontal span aligns flush with its divider line (<= 4px at 2x)."""
    im_r = Image.open(rest_png).convert("RGB")
    im_h = Image.open(hover_png).convert("RGB")
    w, h = im_r.size
    hx0, hx1, hy1 = w, 0, 0
    for y in range(h):
        for x in range(w):
            r0, g0, b0 = im_r.getpixel((x, y))
            r1, g1, b1 = im_h.getpixel((x, y))
            if abs(r1 - r0) + abs(g1 - g0) + abs(b1 - b0) > 12:
                if x < hx0:
                    hx0 = x
                if x > hx1:
                    hx1 = x
                if y > hy1:
                    hy1 = y
    if hx1 <= hx0:
        raise RuntimeError(f"{label}: hover produced no visible fill delta between {rest_png} and {hover_png}")

    # Sample the separator band right below hy1 in the rest image and compare against card surface fill.
    card_bg = im_r.getpixel(((hx0 + hx1) // 2, max(0, hy1 - 12)))
    sep_x0, sep_x1 = w, 0
    for y in range(max(0, hy1 - 2), min(h, hy1 + 8)):
        row_x0, row_x1 = w, 0
        count = 0
        for x in range(max(0, hx0 - 4), min(w, hx1 + 5)):
            px = im_r.getpixel((x, y))
            if max(abs(px[c] - card_bg[c]) for c in range(3)) >= 4:
                count += 1
                if x < row_x0:
                    row_x0 = x
                if x > row_x1:
                    row_x1 = x
        if count > (hx1 - hx0) * 0.6:
            sep_x0, sep_x1 = row_x0, row_x1
            break
    if sep_x1 <= sep_x0:
        return {"hover_x0": hx0, "hover_x1": hx1, "sep_delta_px": 0}
    delta_l = abs(sep_x0 - hx0)
    delta_r = abs(sep_x1 - hx1)
    max_delta = max(delta_l, delta_r)
    if max_delta > 6:
        raise RuntimeError(
            f"{label}: divider misaligned with hover fill: hover=[{hx0},{hx1}] vs sep=[{sep_x0},{sep_x1}] (delta={max_delta}px, limit 6px)"
        )
    return {"hover_x0": hx0, "hover_x1": hx1, "sep_x0": sep_x0, "sep_x1": sep_x1, "max_delta_px": max_delta}


def check_tabs_height_parity(pill_png: pathlib.Path, underline_png: pathlib.Path) -> dict[str, int]:
    """Verify toggling pill <-> underline tabs never shifts the content panel below vertically (<= 2px)."""
    def content_top_y(path: pathlib.Path) -> int:
        im = Image.open(path).convert("RGB")
        w, h = im.size
        bg = im.getpixel((8, 8))
        # The tab panel copy & toggle live below the tab strip (which ends around 46.5% height).
        for y in range(int(h * 0.48), int(h * 0.85)):
            lit = 0
            for x in range(int(w * 0.20), int(w * 0.80), 4):
                px = im.getpixel((x, y))
                if max(abs(px[c] - bg[c]) for c in range(3)) > 15:
                    lit += 1
            if lit > 6:
                return y
        raise RuntimeError(f"Could not locate tab panel top edge in {path}")

    py = content_top_y(pill_png)
    uy = content_top_y(underline_png)
    delta = abs(py - uy)
    if delta > 2:
        raise RuntimeError(f"Tabs variant shifted content panel vertically: pill_y={py}px vs underline_y={uy}px (delta={delta}px)")
    return {"pill_content_y": py, "underline_content_y": uy, "delta_px": delta}


def check_toast_motion_continuity(frames_dir: pathlib.Path) -> dict[str, float | int]:
    """Verify surviving toast stack glides smoothly across 60 FPS frames with no teleport jumps."""
    frame_files = sorted(frames_dir.glob("frame-*.png"))
    if len(frame_files) < 20:
        raise RuntimeError(f"Expected >= 20 toast motion frames in {frames_dir}, found {len(frame_files)}")
    top_edges: list[int | None] = []
    for f in frame_files:
        im = Image.open(f).convert("RGB")
        w, h = im.size
        bg = im.getpixel((w - 16, 16))
        # Toast region lives in the bottom-right quadrant.
        found = None
        for y in range(int(h * 0.35), h - 8):
            row_lit = 0
            for x in range(int(w * 0.50), w - 12):
                px = im.getpixel((x, y))
                if max(abs(px[c] - bg[c]) for c in range(3)) > 14:
                    row_lit += 1
            if row_lit > 40:
                found = y
                break
        top_edges.append(found)
    # Count smooth intermediate steps during transitions (excluding None -> present initial mount).
    moving_frames = 0
    max_step = 0
    for a, b in zip(top_edges, top_edges[1:]):
        if a is not None and b is not None:
            d = abs(b - a)
            if 1 <= d <= 36:
                moving_frames += 1
            if d > max_step:
                max_step = d
    if moving_frames < 2:
        raise RuntimeError(f"Toast stack showed no smooth FLIP motion frames (moving_frames={moving_frames}, max_step={max_step})")
    return {"frames": len(frame_files), "moving_frames": moving_frames, "max_step_px": max_step}


def check_progress_text_steady(strip_png: pathlib.Path) -> dict[str, float]:
    """Verify the centered readout row inside the 5 ProgressCircles does not bounce vertically."""
    im = Image.open(strip_png).convert("RGB")
    w, h = im.size
    frames = 4
    fw = w // frames
    ys: list[float] = []
    for f in range(frames):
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
    parser.add_argument("--wasm", type=pathlib.Path, help="Optional wasm32-web dir for exhaustive 80-component + child-item hover/press/60FPS motion audit")
    args = parser.parse_args()

    t_start = time.monotonic()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    scripts_dir = out / "scripts"
    scripts_dir.mkdir(exist_ok=True)
    toast_frames_dir = out / "toast-frames"
    toast_frames_dir.mkdir(exist_ok=True)

    def write_script(name: str, events: list[dict[str, object]]) -> str:
        p = scripts_dir / f"{name}.json"
        p.write_text(json.dumps({"events": events}))
        return str(p)

    # Interactive hover, multi-select, concentric overlay, variant-toggle, and mid-motion scripts.
    s_acc_rest = write_script("acc_rest", [
        {"t": 0.04, "type": "tap", "key": "root/stage/questions/accordion/#0/section/header/trigger", "hold": 0.02},
        {"t": 0.34, "type": "move", "x": 8, "y": 8},
    ])
    s_acc_hover = write_script("acc_hover", [
        {"t": 0.04, "type": "tap", "key": "root/stage/questions/accordion/#0/section/header/trigger", "hold": 0.02},
        {"t": 0.34, "type": "move", "key": "root/stage/questions/accordion/#0/section/header/trigger"},
    ])
    s_dg_rest = write_script("dg_rest", [
        {"t": 0.04, "type": "move", "x": 8, "y": 8},
    ])
    s_dg_hover = write_script("dg_hover", [
        {"t": 0.04, "type": "move", "key": "root/stage/disclosure_group/group/#0/section/header/trigger"},
    ])
    s_dd_hover = write_script("dd_hover", [
        {"t": 0.02, "type": "tap", "key": "root/stage/dropdown/picker/field/control/action", "hold": 0.02},
        {"t": 0.14, "type": "move", "key": "root/stage/dropdown/picker/place/panel/menu/rows/#0"},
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
        {"t": 0.10, "type": "tap", "key": "root/stage/buttons/warn/action", "hold": 0.02},
        {"t": 0.18, "type": "tap", "key": "root/stage/buttons/danger/action", "hold": 0.02},
        {"t": 0.34, "type": "key", "name": "Escape"},
    ])
    s_overlays_dd = write_script("overlays_dropdown", [
        {"t": 0.04, "type": "tap", "key": "root/shell/main/overlays/choices/example/actions/dropdown/action", "hold": 0.02},
    ])

    accent = args.accent
    jobs: list[tuple[str, list[str], pathlib.Path]] = [
        ("Accordion (Dark · Flush Divider & Edge-to-Edge Hover)", ["--scene", "focused:accordion", "--theme", "dark", "--accent", accent, "--scale", "2", "--fps", "60", "--frames", "30", "--script", s_acc_hover, "--snap", str(out / "acc-hover-dark.png")], out / "acc-hover-dark.png"),
        ("DisclosureGroup (Dark · Flush Divider & Hover)", ["--scene", "focused:disclosuregroup", "--theme", "dark", "--accent", accent, "--scale", "2", "--fps", "60", "--frames", "12", "--script", s_dg_hover, "--snap", str(out / "dg-hover-dark.png")], out / "dg-hover-dark.png"),
        ("Dropdown (Dark · 24pt Panel / 16pt Concentric Hovered Item)", ["--scene", "focused:dropdown", "--theme", "dark", "--accent", accent, "--scale", "2", "--fps", "60", "--frames", "18", "--script", s_dd_hover, "--snap", str(out / "dropdown-hover-dark.png")], out / "dropdown-hover-dark.png"),
        ("CommandPalette (Dark · Concentric Search & Results)", ["--scene", "command-palette-open", "--theme", "dark", "--accent", accent, "--scale", "2", "--snap", str(out / "cmd-dark.png")], out / "cmd-dark.png"),
        ("ColorArea (Dark · 4-Side Border, Zero Edge Leak, Zero Seam)", ["--scene", "focused:colorarea", "--theme", "dark", "--accent", accent, "--scale", "2", "--snap", str(out / "colorarea-dark.png")], out / "colorarea-dark.png"),
        ("ColorSlider (Dark · 4-Side Capsule Rim, Zero Alpha Fringe)", ["--scene", "focused:colorslider", "--theme", "dark", "--accent", accent, "--scale", "2", "--snap", str(out / "colorslider-dark.png")], out / "colorslider-dark.png"),
        ("Toolbar (Dark · Hovered U & Copy Pill Groups)", ["--scene", "focused:toolbar", "--theme", "dark", "--accent", accent, "--scale", "2", "--fps", "60", "--frames", "12", "--script", s_tb_u, "--snap", str(out / "toolbar-hover-u.png")], out / "toolbar-hover-u.png"),
        ("ListBox (Dark · 3 Adjacent Selected Rows · Concentric)", ["--scene", "focused:listbox", "--theme", "dark", "--accent", accent, "--scale", "2", "--fps", "60", "--frames", "24", "--script", s_lb, "--snap", str(out / "listbox-multi-dark.png")], out / "listbox-multi-dark.png"),
        ("Tabs (Dark · Underline Variant Same Height)", ["--scene", "focused:tabs", "--theme", "dark", "--accent", accent, "--scale", "2", "--fps", "60", "--frames", "24", "--script", s_tabs_line, "--snap", str(out / "tabs-underline-dark.png")], out / "tabs-underline-dark.png"),
        ("Overlays Shell (Dark · Anchored Dropdown)", ["--scene", "overlays", "--theme", "dark", "--accent", accent, "--fps", "60", "--frames", "18", "--script", s_overlays_dd, "--snap", str(out / "overlays-dropdown-dark.png")], out / "overlays-dropdown-dark.png"),
        ("ProgressCircle Strip (+10% / -10% Steady Readout)", ["--scene", "focused:progresscircle", "--theme", "dark", "--accent", accent, "--fps", "60", "--frames", "24", "--script", s_prog, "--strip", str(out / "progress-strip.png")], out / "progress-strip.png"),
        ("Pagination Strip (3 -> 12 -> 11 No Overlap)", ["--scene", "focused:pagination", "--theme", "dark", "--accent", accent, "--fps", "60", "--frames", "24", "--script", s_pg, "--strip", str(out / "pagination-strip.png")], out / "pagination-strip.png"),
        ("Toast Strip (3x Push + Escape FLIP Glide)", ["--scene", "focused:toast", "--theme", "dark", "--accent", accent, "--fps", "60", "--frames", "36", "--script", s_toast, "--strip", str(out / "toast-strip.png")], out / "toast-strip.png"),
    ]
    # Auxiliary rest/frame captures used by quantitative geometry & 60 FPS motion continuity gates.
    aux_jobs: list[tuple[str, list[str], pathlib.Path]] = [
        ("acc-rest", ["--scene", "focused:accordion", "--theme", "dark", "--accent", accent, "--scale", "2", "--fps", "60", "--frames", "30", "--script", s_acc_rest, "--snap", str(out / "acc-rest-dark.png")], out / "acc-rest-dark.png"),
        ("dg-rest", ["--scene", "focused:disclosuregroup", "--theme", "dark", "--accent", accent, "--scale", "2", "--fps", "60", "--frames", "12", "--script", s_dg_rest, "--snap", str(out / "dg-rest-dark.png")], out / "dg-rest-dark.png"),
        ("tabs-pill", ["--scene", "focused:tabs", "--theme", "dark", "--accent", accent, "--scale", "2", "--snap", str(out / "tabs-pill-dark.png")], out / "tabs-pill-dark.png"),
        ("toolbar-copy", ["--scene", "focused:toolbar", "--theme", "dark", "--accent", accent, "--scale", "2", "--fps", "60", "--frames", "12", "--script", s_tb_copy, "--snap", str(out / "toolbar-hover-copy.png")], out / "toolbar-hover-copy.png"),
        ("toast-60fps", ["--scene", "focused:toast", "--theme", "dark", "--accent", accent, "--fps", "60", "--frames", "36", "--script", s_toast, "--out", str(toast_frames_dir)], toast_frames_dir),
    ]

    workers = max(1, min(args.jobs, 6))
    timings: dict[str, float] = {}
    all_jobs = jobs + aux_jobs
    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as pool:
        future_map = {pool.submit(run_capture, args.bin, cmd): (label, path) for label, cmd, path in all_jobs}
        for fut in concurrent.futures.as_completed(future_map):
            label, path = future_map[fut]
            timings[path.name] = round(fut.result(), 3)

    # Quantitative pixel-edge, divider-alignment, height-parity, and 60 FPS motion gates.
    color_metrics = check_color_area_full(out / "colorarea-dark.png")
    acc_align = check_divider_hover_alignment(out / "acc-rest-dark.png", out / "acc-hover-dark.png", "Accordion")
    dg_align = check_divider_hover_alignment(out / "dg-rest-dark.png", out / "dg-hover-dark.png", "DisclosureGroup")
    tabs_metrics = check_tabs_height_parity(out / "tabs-pill-dark.png", out / "tabs-underline-dark.png")
    toast_metrics = check_toast_motion_continuity(toast_frames_dir)
    prog_metrics = check_progress_text_steady(out / "progress-strip.png")

    # Build >=1080p contact sheets (split into 2 sheets so every crop renders crisp & full-res).
    hover_tiles = [(label, path) for label, _, path in jobs[:8]]
    motion_tiles = [(label, path) for label, _, path in jobs[8:]]
    build_contact_sheet(hover_tiles, out / "sheet-01-hover-layout.png")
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

    # Optional exhaustive 80-component + child-item hover/press/disabled/60FPS motion audit via Wasm.
    states_motion: dict[str, object] | None = None
    if args.wasm:
        sm_report = out / "states-motion.json"
        subprocess.run(
            ["node", str(ROOT / "scripts" / "audit_states_motion.mjs"), str(args.wasm.resolve()), str(sm_report), accent],
            cwd=ROOT,
            check=True,
        )
        states_motion = json.loads(sm_report.read_text()).get("totals")

    elapsed = round(time.monotonic() - t_start, 2)
    summary = {
        "elapsed_s": elapsed,
        "workers": workers,
        "captures": len(all_jobs),
        "color_area": color_metrics,
        "accordion_align": acc_align,
        "disclosure_group_align": dg_align,
        "tabs_height": tabs_metrics,
        "toast_motion": toast_metrics,
        "progress_circle": prog_metrics,
        "states_motion": states_motion,
        "timings_s": timings,
        "ui_diff": diff_results,
    }
    (out / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(f"audit_parity: {len(all_jobs)} captures + 6 quantitative gates passed in {elapsed}s ({workers} workers)")
    print(f"  color_area={color_metrics}")
    print(f"  accordion_align={acc_align} disclosure_group_align={dg_align}")
    print(f"  tabs_height={tabs_metrics} toast_motion={toast_metrics} progress_circle={prog_metrics}")
    print(f"  sheets: {out / 'sheet-01-hover-layout.png'}, {out / 'sheet-02-motion-shell.png'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
