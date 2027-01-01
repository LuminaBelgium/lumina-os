#!/usr/bin/env python3
"""usage: icons.py PATH/TO/lucide-static - writes userspace/init/src/icons.bin (needs cairosvg)."""
import io, pathlib, sys
import cairosvg
from PIL import Image

NAMES = ["monitor", "folder", "trash-2", "globe", "shopping-bag", "settings",
         "square-terminal", "music", "image", "circle-play", "notebook-text"]
out = pathlib.Path(__file__).parents[2] / "userspace/init/src/icons.bin"
data = b""
for name in NAMES:
    svg = (pathlib.Path(sys.argv[1]) / "icons" / f"{name}.svg").read_text()
    png = cairosvg.svg2png(bytestring=svg.replace("currentColor", "#000").encode(),
                           output_width=32, output_height=32)
    data += Image.open(io.BytesIO(png)).convert("RGBA").getchannel("A").tobytes()
out.write_bytes(data)
