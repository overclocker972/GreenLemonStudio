# Copyright (C) 2026 overclocker972
# SPDX-License-Identifier: GPL-3.0-or-later
# This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

"""Draw the GreenLemonStudio app icon: a lime slice on a rounded square, with a glassy highlight.

    python3 tools/logo/glstudio_icon.py     (needs Pillow; on macOS, iconutil makes the .icns)

Writes, in crates/os-app/assets:
  glstudio.png   256 px (Linux: window icon and desktop entry)
  glstudio.ico   16..256 px (Windows: exe, window, taskbar)
  glstudio.icns  every size an .icns holds (macOS)
and the same as glstudio-nightly.* for nightly builds (a night-blue square instead of a green one).
"""
import math
import os
import shutil
import struct
import subprocess
import sys
import tempfile
from io import BytesIO

from PIL import Image, ImageDraw, ImageFilter

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
ASSETS = os.path.join(ROOT, "crates", "os-app", "assets")
S = 4  # supersampling
N = 1024 * S


def vertical_gradient(size, top, bottom):
    img = Image.new("RGBA", (1, size))
    for y in range(size):
        t = y / (size - 1)
        img.putpixel((0, y), tuple(round(a + (b - a) * t) for a, b in zip(top, bottom)) + (255,))
    return img.resize((size, size))


def icon(nightly):
    img = Image.new("RGBA", (N, N), (0, 0, 0, 0))
    # The macOS grid: an 824 px square, corners of 185 px, centred in 1024 px.
    inset, radius = 100 * S, 185 * S
    mask = Image.new("L", (N, N), 0)
    ImageDraw.Draw(mask).rounded_rectangle((inset, inset, N - inset, N - inset), radius, fill=255)
    top, bottom = ((30, 38, 82), (8, 10, 32)) if nightly else ((24, 92, 46), (5, 34, 16))
    img.paste(vertical_gradient(N, top, bottom), (0, 0), mask)

    d = ImageDraw.Draw(img)
    c = N // 2

    def circle(r, fill):
        d.ellipse((c - r, c - r, c + r, c + r), fill=fill)

    # A soft shadow under the slice.
    shadow = Image.new("L", (N, N), 0)
    ImageDraw.Draw(shadow).ellipse((c - 330 * S, c - 300 * S, c + 330 * S, c + 360 * S), fill=110)
    shadow = shadow.filter(ImageFilter.GaussianBlur(28 * S))
    img.paste((0, 0, 0, 255), (0, 0), Image.composite(shadow, Image.new("L", (N, N), 0), mask))
    d = ImageDraw.Draw(img)

    # The leaf, behind the rind, top right.
    leaf = [(c + 170 * S, c - 260 * S)]
    for i in range(41):
        t = i / 40
        x = c + (170 + 190 * t) * S
        y = c - (260 + 140 * t) * S
        leaf.append((x + math.sin(t * math.pi) * 55 * S, y - math.sin(t * math.pi) * 40 * S))
    for i in range(41):
        t = 1 - i / 40
        x = c + (170 + 190 * t) * S
        y = c - (260 + 140 * t) * S
        leaf.append((x - math.sin(t * math.pi) * 55 * S, y + math.sin(t * math.pi) * 40 * S))
    d.polygon(leaf, fill=(70, 150, 40, 255))
    d.line([(c + 175 * S, c - 262 * S), (c + 355 * S, c - 398 * S)], fill=(150, 210, 90, 255), width=8 * S)

    # The slice: rind, pith, flesh in eight segments.
    circle(330 * S, (52, 128, 34, 255))
    circle(302 * S, (232, 246, 196, 255))
    flesh = (166, 222, 64, 255) if not nightly else (150, 214, 70, 255)
    r = 284 * S
    for k in range(8):
        a0, a1 = k * 45 + 4.5, (k + 1) * 45 - 4.5
        d.pieslice((c - r, c - r, c + r, c + r), a0 - 90, a1 - 90, fill=flesh)
    # Separators: pith lines from the core to the pith ring.
    for k in range(8):
        a = math.radians(k * 45 - 90)
        d.line([(c, c), (c + math.cos(a) * r, c + math.sin(a) * r)], fill=(232, 246, 196, 255), width=16 * S)
    circle(46 * S, (232, 246, 196, 255))
    # Juice cells: lighter strokes along each segment.
    for k in range(8):
        mid = math.radians(k * 45 + 22.5 - 90)
        for f, length in ((0.45, 60), (0.72, 70)):
            px, py = c + math.cos(mid) * r * f, c + math.sin(mid) * r * f
            dx, dy = math.cos(mid) * length * S / 2, math.sin(mid) * length * S / 2
            d.line([(px - dx, py - dy), (px + dx, py + dy)], fill=(200, 240, 120, 255), width=12 * S)

    # The glass: a translucent highlight over the top half of the slice.
    glass = Image.new("L", (N, N), 0)
    ImageDraw.Draw(glass).ellipse((c - 300 * S, c - 318 * S, c + 300 * S, c + 40 * S), fill=70)
    cut = Image.new("L", (N, N), 0)
    ImageDraw.Draw(cut).ellipse((c - 330 * S, c - 330 * S, c + 330 * S, c + 330 * S), fill=255)
    glass = Image.composite(glass, Image.new("L", (N, N), 0), cut).filter(ImageFilter.GaussianBlur(10 * S))
    img.paste((255, 255, 255, 255), (0, 0), glass)

    # The square's own glass edge: a thin light rim at the top.
    rim = Image.new("L", (N, N), 0)
    ImageDraw.Draw(rim).rounded_rectangle((inset, inset, N - inset, N - inset), radius, outline=90, width=6 * S)
    fade = vertical_gradient(N, (255, 255, 255), (0, 0, 0)).convert("L")
    img.paste((255, 255, 255, 255), (0, 0), Image.composite(rim, Image.new("L", (N, N), 0), fade))

    # Nightly: three small stars in the corner.
    if nightly:
        d = ImageDraw.Draw(img)
        for x, y, s in ((230, 230, 14), (300, 180, 9), (200, 320, 8)):
            d.ellipse(((x - s) * S, (y - s) * S, (x + s) * S, (y + s) * S), fill=(255, 245, 200, 255))
    return img.resize((1024, 1024), Image.LANCZOS)


def write_ico(big, path):
    """An .ico whose entries are PNGs (Windows Vista and later read them)."""
    sizes = (256, 128, 64, 48, 40, 32, 24, 20, 16)
    blobs = []
    for s in sizes:
        buf = BytesIO()
        big.resize((s, s), Image.LANCZOS).save(buf, "PNG")
        blobs.append(buf.getvalue())
    out = struct.pack("<HHH", 0, 1, len(sizes))
    offset = 6 + 16 * len(sizes)
    for s, blob in zip(sizes, blobs):
        out += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(blob), offset)
        offset += len(blob)
    with open(path, "wb") as f:
        f.write(out + b"".join(blobs))


def write_icns(big, path):
    if not shutil.which("iconutil"):
        print("no iconutil (not macOS): skipping", path, file=sys.stderr)
        return
    with tempfile.TemporaryDirectory() as work:
        iconset = os.path.join(work, "glstudio.iconset")
        os.mkdir(iconset)
        for pt in (16, 32, 128, 256, 512):
            for scale in (1, 2):
                name = "icon_%dx%d%s.png" % (pt, pt, "@2x" if scale == 2 else "")
                big.resize((pt * scale, pt * scale), Image.LANCZOS).save(os.path.join(iconset, name))
        subprocess.run(["iconutil", "-c", "icns", iconset, "-o", path], check=True)


def main():
    for nightly, name in ((False, "glstudio"), (True, "glstudio-nightly")):
        big = icon(nightly)
        big.resize((256, 256), Image.LANCZOS).save(os.path.join(ASSETS, name + ".png"))
        write_ico(big, os.path.join(ASSETS, name + ".ico"))
        write_icns(big, os.path.join(ASSETS, name + ".icns"))
        print("wrote", name)


if __name__ == "__main__":
    main()
