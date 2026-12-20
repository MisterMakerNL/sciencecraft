"""Draws ScienceCraft's placeholder brand: every logo, app icon and tray icon the launcher uses.

    python -I docs/brand/make_placeholder_brand.py      (or packaging/icons.sh, which also packs
                                                         the .ico and .icns)

One design, our own work: a pixel-style "S" (5 x 7 cells) on a rounded teal tile, and the
wordmark SCIENCECRAFT in the same pixel letters. No fonts or third-party artwork. Replace these
with a real logo later by changing the drawing here and running the script again.

Writes:
  docs/brand/sciencecraft-mark.svg, -mark-black.svg, -logo.svg, -logo-white.svg
  docs/brand/sciencecraft-mark-64.png, -mark-black-44.png (tray)
  assets/logo-parts/a.svg, wordmark-a.svg, wordmark-letters.svg (white, for tinting)
  assets/app-icon/artcraft-launcher.svg, -1024.png, hicolor/*, and the PNGs packing needs in
      <out>/ico-*.png and <out>/icns-*.png when given an output folder as the first argument
  assets/nightly-icons/artcraft-launcher.png
"""

import pathlib
import struct
import sys
import zlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
BRAND = ROOT / "docs" / "brand"
ICON_ID = "ai.storyteller.artcraft-launcher"

# Must match BRAND_ACCENT, BRAND_BLACK and BRAND_WHITE in crates/ui-egui/src/brand.rs.
ACCENT = (0x1F, 0x8A, 0x70)
BLACK = (0x0B, 0x0B, 0x0C)
WHITE = (0xF2, 0xF1, 0xEE)
NIGHTLY = (0x2A, 0x33, 0x3B)

GLYPHS = {
    "A": [".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"],
    "C": [".###.", "#...#", "#....", "#....", "#....", "#...#", ".###."],
    "E": ["#####", "#....", "#....", "####.", "#....", "#....", "#####"],
    "F": ["#####", "#....", "#....", "####.", "#....", "#....", "#...."],
    "I": ["#####", "..#..", "..#..", "..#..", "..#..", "..#..", "#####"],
    "N": ["#...#", "##..#", "#.#.#", "#.#.#", "#..##", "#...#", "#...#"],
    "R": ["####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#"],
    "S": [".####", "#....", "#....", ".###.", "....#", "....#", "####."],
    "T": ["#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#.."],
}
WORD = "SCIENCECRAFT"
# Wordmark view box: one cell of padding around 12 letters of 5 cells with 1-cell gaps.
WORD_W = len(WORD) * 6 - 1
WORD_BOX = (-0.5, -0.5, WORD_W + 1, 8)  # aspect 72 / 8 = 9, ICONS ARTCRAFT_LOGO_ASPECT
# The mark: a 100-unit square, a tile with corner radius 22 and the "S" in 10-unit cells.
TILE_R = 22
S_LEFT, S_TOP, S_CELL = 25, 15, 10


def hexc(c):
    return "#%02x%02x%02x" % c


def cells(letter, x0, y0, cell):
    for gy, row in enumerate(GLYPHS[letter]):
        for gx, ch in enumerate(row):
            if ch == "#":
                yield x0 + gx * cell, y0 + gy * cell, cell


def rects(letter, x0, y0, cell, fill):
    return "".join(f'<rect x="{x:g}" y="{y:g}" width="{c:g}" height="{c:g}"/>' for x, y, c in cells(letter, x0, y0, cell)).join(
        [f'<g fill="{fill}">', "</g>"]
    )


def svg(box, body, label):
    x, y, w, h = box
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x:g} {y:g} {w:g} {h:g}" role="img" aria-label="{label}">'
        f"<title>{label}</title>{body}</svg>\n"
    )


def word_letters(start, fill):
    return "".join(rects(ch, i * 6, 0, 1, fill) for i, ch in enumerate(WORD) if i >= start)


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    if isinstance(data, str):
        path.write_text(data, encoding="utf-8")
    else:
        path.write_bytes(data)


def svgs():
    tile = f'<rect width="100" height="100" rx="{TILE_R}" fill="{hexc(ACCENT)}"/>'
    mark = svg((0, 0, 100, 100), tile + rects("S", S_LEFT, S_TOP, S_CELL, "#ffffff"), "ScienceCraft")
    write(BRAND / "sciencecraft-mark.svg", mark)
    write(ROOT / "assets/app-icon/artcraft-launcher.svg", mark)
    write(ROOT / f"assets/app-icon/hicolor/scalable/apps/{ICON_ID}.svg", mark)
    write(BRAND / "sciencecraft-mark-black.svg", svg((-1, 0, 7, 7), rects("S", 0, 0, 1, hexc(BLACK)), "ScienceCraft"))
    for name, ink in (("sciencecraft-logo.svg", BLACK), ("sciencecraft-logo-white.svg", WHITE)):
        write(BRAND / name, svg(WORD_BOX, rects("S", 0, 0, 1, hexc(ACCENT)) + word_letters(1, hexc(ink)), "ScienceCraft"))
    parts = ROOT / "assets/logo-parts"
    write(parts / "a.svg", svg((-1, 0, 7, 7), rects("S", 0, 0, 1, "#ffffff"), "S"))
    write(parts / "wordmark-a.svg", svg(WORD_BOX, rects("S", 0, 0, 1, "#ffffff"), "S"))
    write(parts / "wordmark-letters.svg", svg(WORD_BOX, word_letters(1, "#ffffff"), "CIENCECRAFT"))


def png(width, height, pixel):
    """`pixel(x, y)` gives (r, g, b, a) for the centre of each pixel, sampled 4 x 4 for smooth edges."""
    sub = 4 if width * height <= 256 * 256 else 2
    rows = []
    for y in range(height):
        row = bytearray([0])
        for x in range(width):
            acc = [0, 0, 0, 0]
            for sy in range(sub):
                for sx in range(sub):
                    r, g, b, a = pixel(x + (sx + 0.5) / sub, y + (sy + 0.5) / sub)
                    acc[0] += r * a
                    acc[1] += g * a
                    acc[2] += b * a
                    acc[3] += a
            alpha = acc[3] / (sub * sub)
            if acc[3]:
                row += bytes([round(acc[0] / acc[3]), round(acc[1] / acc[3]), round(acc[2] / acc[3]), round(alpha)])
            else:
                row += bytes(4)
        rows.append(bytes(row))

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    head = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", head) + chunk(b"IDAT", zlib.compress(b"".join(rows), 9)) + chunk(b"IEND", b"")


def in_glyph(letter, u, v):
    """Whether (u, v), in cells from the glyph's top left, is inside one of its cells."""
    gx, gy = int(u // 1), int(v // 1)
    return 0 <= u and 0 <= v and gx < 5 and gy < 7 and GLYPHS[letter][gy][gx] == "#"


def tile_icon(size, margin=0.0, tile=ACCENT):
    """The mark: `margin` is the transparent share kept around the tile (Apple's icon grid)."""
    inner = size * (1 - 2 * margin)
    off = size * margin

    def pixel(x, y):
        u, v = (x - off) / inner * 100, (y - off) / inner * 100
        cx, cy = min(max(u, TILE_R), 100 - TILE_R), min(max(v, TILE_R), 100 - TILE_R)
        if not (0 <= u <= 100 and 0 <= v <= 100) or (u - cx) ** 2 + (v - cy) ** 2 > TILE_R**2:
            return (0, 0, 0, 0)
        if in_glyph("S", (u - S_LEFT) / S_CELL, (v - S_TOP) / S_CELL):
            return (255, 255, 255, 255)
        return (*tile, 255)

    return png(size, size, pixel)


def glyph_icon(size, colour):
    """The "S" alone, filling the square like sciencecraft-mark-black.svg (view box -1 0 7 7)."""

    def pixel(x, y):
        u, v = x / size * 7 - 1, y / size * 7
        return (*colour, 255) if in_glyph("S", u, v) else (0, 0, 0, 0)

    return png(size, size, pixel)


def pngs(pack_dir):
    icons = ROOT / "assets/app-icon"
    write(icons / "artcraft-launcher-1024.png", tile_icon(1024, margin=0.1))
    for s in (16, 24, 32, 48, 64, 128, 256, 512):
        write(icons / f"hicolor/{s}x{s}/apps/{ICON_ID}.png", tile_icon(s))
    write(BRAND / "sciencecraft-mark-64.png", tile_icon(64))
    write(BRAND / "sciencecraft-mark-black-44.png", glyph_icon(44, BLACK))
    write(ROOT / "assets/nightly-icons/artcraft-launcher.png", tile_icon(256, tile=NIGHTLY))
    if pack_dir:
        for s in (16, 20, 24, 32, 40, 48, 64, 128, 256):
            write(pack_dir / f"ico-{s}.png", tile_icon(s))
        for s in (16, 32, 64, 128, 256, 512, 1024):
            write(pack_dir / f"icns-{s}.png", tile_icon(s, margin=0.1))


if __name__ == "__main__":
    svgs()
    pngs(pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else None)
    print("placeholder brand written")
