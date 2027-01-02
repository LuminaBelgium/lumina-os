#!/usr/bin/env python3
"""Writes kernel/core/src/logo.rgba from assets/brand/lumina-mark.png (needs Pillow).

The source is the mark on black, so alpha is recovered from brightness."""
import pathlib
from PIL import Image

SIDE = 128
root = pathlib.Path(__file__).parents[2]
source = Image.open(root / "assets/brand/lumina-mark.png").convert("RGB")
# shortcut: assumes a pure black background and a mark with no dark ink (min channel max ~200).
pixels = []
for r, g, b in source.get_flattened_data() if hasattr(source, "get_flattened_data") else source.getdata():
    alpha = min(255, max(r, g, b) * 255 // 200) if max(r, g, b) > 12 else 0
    pixels.append(tuple(min(255, c * 255 // alpha) if alpha else 0 for c in (r, g, b)) + (alpha,))
mark = Image.new("RGBA", source.size)
mark.putdata(pixels)
mark = mark.crop(mark.getchannel("A").getbbox())
square = Image.new("RGBA", (max(mark.size),) * 2)
square.paste(mark, ((square.width - mark.width) // 2, (square.height - mark.height) // 2))
data = square.resize((SIDE, SIDE), Image.LANCZOS).tobytes()
assert len(data) == SIDE * SIDE * 4
(root / "kernel/core/src/logo.rgba").write_bytes(data)
