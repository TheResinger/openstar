#!/usr/bin/env python3
"""Draws crates/client/assets/icon/openstar.svg into openstar.ico beside it, which the client takes its icons from.

    python tools/gen_icon.py        (needs Pillow)

It knows what that picture is made of and no more: a rounded <rect> at the origin, and <path>s of straight lines
(M, L, l, z). Anything else stops it.
"""

import io
import re
import struct
import xml.etree.ElementTree as ET
from pathlib import Path

from PIL import Image, ImageDraw

ICON = Path(__file__).resolve().parent.parent / "crates/client/assets/icon"
SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]
FINER = 8  # drawn this much larger, then scaled down for smooth edges


def points(d):
    out, command = [], None
    for c, x, y in re.findall(r"([A-Za-z])|(-?\d*\.?\d+)[ ,]*(-?\d*\.?\d+)", d):
        if c:
            if c not in "MLlz":
                raise SystemExit(f"cannot draw the path command {c}")
            command = c
            continue
        x, y = float(x), float(y)
        out.append((out[-1][0] + x, out[-1][1] + y) if command == "l" else (x, y))
    return out


def draw(svg, size):
    scale = size * FINER / float(svg.get("viewBox").split()[2])
    image = Image.new("RGBA", (size * FINER,) * 2)
    pen = ImageDraw.Draw(image)
    for shape in svg:
        kind, fill = shape.tag.split("}")[-1], shape.get("fill")
        if kind == "rect":
            box = [0, 0, float(shape.get("width")) * scale - 1, float(shape.get("height")) * scale - 1]
            pen.rounded_rectangle(box, float(shape.get("rx", 0)) * scale, fill)
        elif kind == "path":
            pen.polygon([(x * scale, y * scale) for x, y in points(shape.get("d"))], fill)
        else:
            raise SystemExit(f"cannot draw <{kind}>")
    # Scaled with its alpha multiplied in, so that the edge does not take on the black of what is see-through.
    return image.convert("RGBa").resize((size, size), Image.BOX).convert("RGBA")


def main():
    svg = ET.parse(ICON / "openstar.svg").getroot()
    pictures = []
    for size in SIZES:
        png = io.BytesIO()
        draw(svg, size).save(png, "PNG", optimize=True)
        pictures.append(png.getvalue())
    at = 6 + 16 * len(SIZES)
    head = struct.pack("<3H", 0, 1, len(SIZES))
    for size, png in zip(SIZES, pictures):
        head += struct.pack("<4B2H2I", size % 256, size % 256, 0, 0, 1, 32, len(png), at)
        at += len(png)
    (ICON / "openstar.ico").write_bytes(head + b"".join(pictures))


if __name__ == "__main__":
    main()
