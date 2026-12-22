"""Cuts the pictures of the codex out of the sheets the forge draws: `python crates/sg-menu/portraits.py` in the root of the project.

Writes src/portraits.bin: for each model its key (12 bytes), 64 colours and SIDE x SIDE numbers of colours. Run it again when models
have changed; a model without a sheet simply has no picture.
"""
import pathlib
from PIL import Image, ImageEnhance

SIDE, CELL, INKS = 72, 352, 64
root = pathlib.Path(__file__).resolve().parents[2]


def box(picture):
    """Where the model is: everything that is brighter or more colourful than the stage."""
    r, g, b = picture.split()
    mark = Image.new("L", picture.size)
    mark.putdata([255 if max(p) > 84 or max(p) - min(p) > 34 else 0 for p in zip(r.getdata(), g.getdata(), b.getdata())])
    return mark.getbbox() or (0, 0, *picture.size)


out, n = bytearray(), 0
for sheet in sorted((root / "art/previews").glob("*/sheet.png")):
    # The second picture of the first row looks at the model from the front left; its name stands above the first 20 dots.
    cell = Image.open(sheet).convert("RGB").crop((CELL, 0, 2 * CELL, CELL))
    x0, y0, x1, y1 = box(cell)
    half = max(x1 - x0, y1 - y0) / 2 * 1.08 + 2
    mx, my = (x0 + x1) / 2, (y0 + y1) / 2
    cut = Image.new("RGB", (round(2 * half),) * 2, (30, 28, 38))
    cut.paste(cell, (round(half - mx), round(half - my)))
    small = ImageEnhance.Brightness(cut.resize((SIDE, SIDE), Image.LANCZOS)).enhance(1.12)
    flat = small.quantize(INKS, dither=Image.Dither.NONE)
    inks = bytes(flat.getpalette()[: 3 * INKS]).ljust(3 * INKS, b"\0")
    out += sheet.parent.name.encode().ljust(12, b"\0") + inks + bytes(flat.getdata())
    n += 1
(root / "crates/sg-menu/src/portraits.bin").write_bytes(out)
print(n, "pictures,", len(out), "bytes")
