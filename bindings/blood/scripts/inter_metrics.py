#!/usr/bin/env python3
"""Generate proportional BloodInter 13pt advance tables in packages/core/inter_metrics.blood."""

from __future__ import annotations

import argparse
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FONT_PATH = ROOT / "assets/inter/inter-latin.woff2"
OUT_PATH = ROOT / "packages/core/inter_metrics.blood"
PLAYWRIGHT_DIR = Path("/Users/svecherenko/work/porabuild-website/node_modules/playwright")

UNICODE_SYMBOLS = [
    ("—", 0x2014),
    ("–", 0x2013),
    ("…", 0x2026),
    ("•", 0x2022),
    ("·", 0x00B7),
    ("⌘", 0x2318),
    ("×", 0x00D7),
    ("✓", 0x2713),
    ("∶", 0x2236),
    ("‹", 0x2039),
    ("›", 0x203A),
    ("«", 0x00AB),
    ("»", 0x00BB),
    ("°", 0x00B0),
    ("±", 0x00B1),
    ("€", 0x20AC),
    ("£", 0x00A3),
    ("¥", 0x00A5),
]

MEASURE_JS = r"""
const fs = require("node:fs");
const { chromium } = require(process.argv[1]);

const fontB64 = fs.readFileSync(process.argv[2]).toString("base64");
const symbols = JSON.parse(process.argv[3]);

(async () => {
  const browser = await chromium.launch({ headless: true });
  try {
    const page = await browser.newPage();
    await page.setContent(`<!doctype html><html><head><style>
      @font-face {
        font-family: BloodInter;
        src: url("data:font/woff2;base64,${fontB64}") format("woff2");
        font-weight: 100 900;
        font-style: normal;
        font-display: block;
      }
    </style></head><body><canvas id="c" width="256" height="64"></canvas></body></html>`);
    const data = await page.evaluate(async (unicodeList) => {
      await Promise.all(
        ["400", "500", "600", "700"].map((w) => document.fonts.load(`${w} 13px BloodInter`))
      );
      await document.fonts.ready;
      const loaded = document.fonts.check("500 13px BloodInter");
      if (!loaded) throw new Error("BloodInter failed to load in Chromium");
      const ctx = document.getElementById("c").getContext("2d");
      const specs = {
        regular: "400 13px BloodInter",
        medium: "500 13px BloodInter",
        semibold: "600 13px BloodInter",
        bold: "700 13px BloodInter",
        mono: "400 13px ui-monospace, SFMono-Regular, Menlo, monospace",
      };
      const out = {};
      for (const [name, font] of Object.entries(specs)) {
        ctx.font = font;
        const ascii = [];
        for (let cp = 0x20; cp <= 0x7e; cp++) {
          ascii.push(Number(ctx.measureText(String.fromCodePoint(cp)).width.toFixed(4)));
        }
        const uni = {};
        for (const [ch, cp] of unicodeList) {
          uni[String(cp)] = Number(ctx.measureText(ch).width.toFixed(4));
        }
        out[name] = { ascii, uni };
      }
      return out;
    }, symbols);
    process.stdout.write(JSON.stringify(data));
  } finally {
    await browser.close();
  }
})().catch((err) => {
  console.error(err);
  process.exit(1);
});
"""


def measure() -> dict[str, dict[str, list[float] | dict[str, float]]]:
    if not PLAYWRIGHT_DIR.is_dir():
        raise SystemExit(f"Playwright not found at {PLAYWRIGHT_DIR}")
    raw = subprocess.check_output(
        [
            "node",
            "-e",
            MEASURE_JS,
            str(PLAYWRIGHT_DIR),
            str(FONT_PATH),
            json.dumps(UNICODE_SYMBOLS, ensure_ascii=False),
        ],
        text=True,
    )
    return json.loads(raw)


def fmt_f32(val: float) -> str:
    text = f"{val:.4f}".rstrip("0")
    if text.endswith("."):
        text += "0"
    return text


def format_table(name: str, values: list[float]) -> list[str]:
    if len(values) != 95:
        raise ValueError(f"{name}: expected 95 ASCII widths, got {len(values)}")
    lines = [f"priv const {name}: [f32; 95] = ["]
    for i in range(0, len(values), 10):
        chunk = ", ".join(fmt_f32(v) for v in values[i : i + 10])
        suffix = "," if i + 10 < len(values) else ""
        lines.append(f"    {chunk}{suffix}")
    lines.append("]")
    return lines


def render(data: dict[str, dict[str, list[float] | dict[str, float]]]) -> str:
    lines = [
        "// Generated from assets/inter/inter-latin.woff2 by scripts/inter_metrics.py.",
        "// Measured in Playwright Chromium Canvas 2D at 13.0pt.",
        "namespace poraui.core",
        "",
    ]
    for key, const_name in (
        ("regular", "INTER_ADV_REGULAR"),
        ("medium", "INTER_ADV_MEDIUM"),
        ("semibold", "INTER_ADV_SEMIBOLD"),
        ("bold", "INTER_ADV_BOLD"),
        ("mono", "INTER_ADV_MONO"),
    ):
        lines.extend(format_table(const_name, data[key]["ascii"]))  # type: ignore[arg-type]
        lines.append("")

    lines.extend(
        [
            "priv fn inter_unicode_advance(cp: u32, slot: u8) -> f32 {",
            "    match cp {",
        ]
    )
    for ch, cp in UNICODE_SYMBOLS:
        key = str(cp)
        vals = [fmt_f32(data[name]["uni"][key]) for name in ("regular", "medium", "semibold", "bold", "mono")]  # type: ignore[index]
        lines.append(
            f"        {cp}u32 => match slot {{ 1u8 => {vals[1]}, 2u8 => {vals[2]}, 3u8 => {vals[3]}, 4u8 => {vals[4]}, _ => {vals[0]} }} // {ch}"
        )
    lines.extend(
        [
            "        _ => if slot == 4u8 { 7.8 } else { 7.0 }",
            "    }",
            "}",
            "",
            "priv fn face_slot(face: u8) -> u8 {",
            "    match face {",
            "        1u8 => 1u8",
            "        2u8 => 2u8",
            "        3u8 => 3u8",
            "        4u8 | 6u8 => 4u8",
            "        _ => 0u8",
            "    }",
            "}",
            "",
            "/// Advance width in points at 13.0pt for one Unicode scalar in the requested ui.FACE_* slot.",
            "@budget(max_heap_allocs: 0)",
            "pub fn inter_glyph_advance(cp: u32, face: u8) -> f32 {",
            "    let slot = face_slot(face)",
            "    if cp >= 32u32 && cp <= 126u32 {",
            "        let idx = (cp - 32u32).to_u64()",
            "        return match slot {",
            "            1u8 => INTER_ADV_MEDIUM[idx]",
            "            2u8 => INTER_ADV_SEMIBOLD[idx]",
            "            3u8 => INTER_ADV_BOLD[idx]",
            "            4u8 => INTER_ADV_MONO[idx]",
            "            _ => INTER_ADV_REGULAR[idx]",
            "        }",
            "    }",
            "    if cp < 32u32 { return 0.0 }",
            "    inter_unicode_advance(cp, slot)",
            "}",
            "",
            "/// Advance width of a UTF-8 `str` using measured 13pt BloodInter tables scaled by `scale`.",
            "/// Adds `letter_spacing` per decoded scalar and performs zero heap allocations.",
            "@budget(max_heap_allocs: 0)",
            "pub fn inter_advance_str(text: str, face: u8, scale: f32, letter_spacing: f32) -> f32 {",
            "    let sc = if scale.is_finite() && scale > 0.0 { scale } else { 0.0 }",
            "    if sc <= 0.0 || text.len() == 0u64 { return 0.0 }",
            "    let ls = if letter_spacing.is_finite() { letter_spacing } else { 0.0 }",
            "    let total: f32 = 0.0",
            "    let i: u64 = 0u64",
            "    let n = text.len()",
            "    while i < n {",
            "        let b0 = text.byte(i).to_u32()",
            "        let cp: u32 = 0xfffdu32",
            "        let step: u64 = 1u64",
            "        if b0 < 0x80u32 {",
            "            cp = b0",
            "        } else if (b0 & 0xe0u32) == 0xc0u32 && i + 1u64 < n {",
            "            let b1 = text.byte(i + 1u64).to_u32()",
            "            if (b1 & 0xc0u32) == 0x80u32 {",
            "                cp = ((b0 & 0x1fu32) << 6u32) | (b1 & 0x3fu32)",
            "                step = 2u64",
            "            }",
            "        } else if (b0 & 0xf0u32) == 0xe0u32 && i + 2u64 < n {",
            "            let b1 = text.byte(i + 1u64).to_u32()",
            "            let b2 = text.byte(i + 2u64).to_u32()",
            "            if (b1 & 0xc0u32) == 0x80u32 && (b2 & 0xc0u32) == 0x80u32 {",
            "                cp = ((b0 & 0x0fu32) << 12u32) | ((b1 & 0x3fu32) << 6u32) | (b2 & 0x3fu32)",
            "                step = 3u64",
            "            }",
            "        } else if (b0 & 0xf8u32) == 0xf0u32 && i + 3u64 < n {",
            "            let b1 = text.byte(i + 1u64).to_u32()",
            "            let b2 = text.byte(i + 2u64).to_u32()",
            "            let b3 = text.byte(i + 3u64).to_u32()",
            "            if (b1 & 0xc0u32) == 0x80u32 && (b2 & 0xc0u32) == 0x80u32 && (b3 & 0xc0u32) == 0x80u32 {",
            "                cp = ((b0 & 0x07u32) << 18u32) | ((b1 & 0x3fu32) << 12u32) | ((b2 & 0x3fu32) << 6u32) | (b3 & 0x3fu32)",
            "                step = 4u64",
            "            }",
            "        }",
            "        total += inter_glyph_advance(cp, face) * sc + ls",
            "        i += step",
            "    }",
            "    total",
            "}",
            "",
            "/// Advance width of UTF-8 bytes using measured 13pt BloodInter tables scaled by `scale`.",
            "/// Adds `letter_spacing` per decoded scalar and performs zero heap allocations.",
            "@budget(max_heap_allocs: 0)",
            "pub fn inter_advance_bytes(bytes: [u8], face: u8, scale: f32, letter_spacing: f32) -> f32 {",
            "    let sc = if scale.is_finite() && scale > 0.0 { scale } else { 0.0 }",
            "    if sc <= 0.0 || bytes.len() == 0u64 { return 0.0 }",
            "    let ls = if letter_spacing.is_finite() { letter_spacing } else { 0.0 }",
            "    let total: f32 = 0.0",
            "    let i: u64 = 0u64",
            "    let n = bytes.len()",
            "    while i < n {",
            "        let b0 = bytes[i].to_u32()",
            "        let cp: u32 = 0xfffdu32",
            "        let step: u64 = 1u64",
            "        if b0 < 0x80u32 {",
            "            cp = b0",
            "        } else if (b0 & 0xe0u32) == 0xc0u32 && i + 1u64 < n {",
            "            let b1 = bytes[i + 1u64].to_u32()",
            "            if (b1 & 0xc0u32) == 0x80u32 {",
            "                cp = ((b0 & 0x1fu32) << 6u32) | (b1 & 0x3fu32)",
            "                step = 2u64",
            "            }",
            "        } else if (b0 & 0xf0u32) == 0xe0u32 && i + 2u64 < n {",
            "            let b1 = bytes[i + 1u64].to_u32()",
            "            let b2 = bytes[i + 2u64].to_u32()",
            "            if (b1 & 0xc0u32) == 0x80u32 && (b2 & 0xc0u32) == 0x80u32 {",
            "                cp = ((b0 & 0x0fu32) << 12u32) | ((b1 & 0x3fu32) << 6u32) | (b2 & 0x3fu32)",
            "                step = 3u64",
            "            }",
            "        } else if (b0 & 0xf8u32) == 0xf0u32 && i + 3u64 < n {",
            "            let b1 = bytes[i + 1u64].to_u32()",
            "            let b2 = bytes[i + 2u64].to_u32()",
            "            let b3 = bytes[i + 3u64].to_u32()",
            "            if (b1 & 0xc0u32) == 0x80u32 && (b2 & 0xc0u32) == 0x80u32 && (b3 & 0xc0u32) == 0x80u32 {",
            "                cp = ((b0 & 0x07u32) << 18u32) | ((b1 & 0x3fu32) << 12u32) | ((b2 & 0x3fu32) << 6u32) | (b3 & 0x3fu32)",
            "                step = 4u64",
            "            }",
            "        }",
            "        total += inter_glyph_advance(cp, face) * sc + ls",
            "        i += step",
            "    }",
            "    total",
            "}",
            "",
        ]
    )
    return "\n".join(lines)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Fail if packages/core/inter_metrics.blood is out of date")
    args = parser.parse_args()
    body = render(measure())
    if args.check:
        if not OUT_PATH.exists() or OUT_PATH.read_text(encoding="utf-8") != body:
            raise SystemExit(
                f"Drift in {OUT_PATH.relative_to(ROOT)}. Run python3 scripts/inter_metrics.py"
            )
        print(f"ok: {OUT_PATH.relative_to(ROOT)}")
        return
    OUT_PATH.write_text(body, encoding="utf-8")
    print(f"Wrote {OUT_PATH.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
