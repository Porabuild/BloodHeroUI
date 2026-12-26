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
    width = sum(im.width for _, im in sources) + len(sources) - 1
    height = max(im.height for _, im in sources)
    sheet = Image.new("RGB", (width, height + 40), "#454548")
    draw = ImageDraw.Draw(sheet)
    fonts = [
        "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
        "DejaVuSans-Bold.ttf",
        "arialbd.ttf",
    ]
    for file in fonts:
        try:
            font = ImageFont.truetype(file, 16)
            break
        except OSError:
            font = ImageFont.load_default(size=16)
    x = 0
    for label, im in sources:
        draw.rectangle((x, 0, x + im.width - 1, 39), fill="#17171a")
        draw.text((x + 14, 11), label, font=font, fill="#fafafa")
        sheet.paste(im, (x, 40))
        x += im.width + 1
    output = Path(output)
    output.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(output)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output")
    parser.add_argument("panels", nargs="+", help="Label=source.png")
    args = parser.parse_args()
    compare([v.split("=", 1) for v in args.panels], args.output)
