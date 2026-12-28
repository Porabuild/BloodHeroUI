#!/usr/bin/env python3
"""Place unmodified screenshots in a labeled row for visual review."""

import argparse
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont


def compare(panels, output):
    sources = []
    for label, file in panels:
        with Image.open(file) as im:
            sources.append((label, im.convert("RGB")))
    height = max(im.height for _, im in sources)
    # Keep labels readable on high-density captures without ever resizing a panel.
    scale = 2 if height >= 1080 else 1
    header = 40 * scale
    width = sum(im.width for _, im in sources) + (len(sources) - 1) * scale
    sheet = Image.new("RGB", (width, height + header), "#454548")
    draw = ImageDraw.Draw(sheet)
    fonts = [
        "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
        "DejaVuSans-Bold.ttf",
        "arialbd.ttf",
    ]
    for file in fonts:
        try:
            font = ImageFont.truetype(file, 16 * scale)
            break
        except OSError:
            font = ImageFont.load_default(size=16 * scale)
    x = 0
    for label, im in sources:
        draw.rectangle((x, 0, x + im.width - 1, header - 1), fill="#17171a")
        draw.text((x + 14 * scale, 11 * scale), label, font=font, fill="#fafafa")
        sheet.paste(im, (x, header))
        x += im.width + scale
    output = Path(output)
    output.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(output)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output")
    parser.add_argument("panels", nargs="+", help="Label=source.png")
    args = parser.parse_args()
    compare([v.split("=", 1) for v in args.panels], args.output)
