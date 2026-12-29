"""Builds ScienceCraft's signed app catalog from catalog/apps.toml.

    python -I catalog/tools/build_catalog.py <path to catalog-signing-key.pem>
    python -I catalog/tools/build_catalog.py --sample
    python -I catalog/tools/build_catalog.py --check

The second form writes the tests' catalog in catalog/sample/: this list plus the sample apps in
catalog/sample/extra-apps.toml, signed with the test-only key catalog/sample/test-signing-key.pem.
Run it too after changing apps.toml. Only the core crate's `sample-apps` feature, which tests turn
on, reads it; real builds read catalog/ and trust only the real key.
The third form only checks that the signed catalog matches apps.toml and the icons (no key needed).

1. Draws a placeholder icon for every app that has none yet (catalog/icons/<id>.png, 128 x 128):
   a rounded square in the app's colour with its initial in white. Our own work, no fonts or
   third-party artwork. The launcher shows the app's own icon instead once it has downloaded it
   (`remote_icon_url` in apps.toml).
2. Writes catalog/launcher-catalog.toml: apps.toml plus each icon's URL and SHA-256.
3. Signs it with the Ed25519 key (openssl) into catalog/launcher-catalog.toml.sig.

The private key never goes in this repository; its public half is
crates/core/assets/launcher-catalog-public-key.pem. Standard library and openssl only.
"""

import base64
import hashlib
import pathlib
import re
import subprocess
import sys
import tomllib
import zlib
import struct

# Must match `catalog::ICON_BASE_URL` in crates/core/src/catalog.rs.
ICON_BASE_URL = "https://sciencecraft.invalid/launcher-app-icons"

SIZE = 128
RADIUS = 28

# 5 x 7 bitmap capitals, one string per row.
GLYPHS = {
    "B": ["####.", "#...#", "#...#", "####.", "#...#", "#...#", "####."],
    "C": [".###.", "#...#", "#....", "#....", "#....", "#...#", ".###."],
    "D": ["####.", "#...#", "#...#", "#...#", "#...#", "#...#", "####."],
    "F": ["#####", "#....", "#....", "####.", "#....", "#....", "#...."],
    "G": [".###.", "#...#", "#....", "#.###", "#...#", "#...#", ".###."],
    "I": ["#####", "..#..", "..#..", "..#..", "..#..", "..#..", "#####"],
    "K": ["#...#", "#..#.", "#.#..", "##...", "#.#..", "#..#.", "#...#"],
    "L": ["#....", "#....", "#....", "#....", "#....", "#....", "#####"],
    "M": ["#...#", "##.##", "#.#.#", "#.#.#", "#...#", "#...#", "#...#"],
    "N": ["#...#", "##..#", "#.#.#", "#.#.#", "#..##", "#...#", "#...#"],
    "O": [".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."],
    "P": ["####.", "#...#", "#...#", "####.", "#....", "#....", "#...."],
    "S": [".####", "#....", "#....", ".###.", "....#", "....#", "####."],
    "V": ["#...#", "#...#", "#...#", "#...#", "#...#", ".#.#.", "..#.."],
    "W": ["#...#", "#...#", "#...#", "#.#.#", "#.#.#", "##.##", "#...#"],
}


def inside_rounded_square(x: int, y: int) -> bool:
    cx = min(max(x, RADIUS), SIZE - 1 - RADIUS)
    cy = min(max(y, RADIUS), SIZE - 1 - RADIUS)
    return (x - cx) ** 2 + (y - cy) ** 2 <= RADIUS**2


def draw(letter: str, colour: list[int]) -> bytes:
    glyph = GLYPHS.get(letter, ["....."] * 7)  # a plain tile for letters we have no glyph for
    cell = 10  # 5 x 7 glyph drawn as 50 x 70 px, centred
    left, top = (SIZE - 5 * cell) // 2, (SIZE - 7 * cell) // 2
    rows = []
    for y in range(SIZE):
        row = bytearray([0])  # filter: none
        for x in range(SIZE):
            if not inside_rounded_square(x, y):
                row += bytes([0, 0, 0, 0])
                continue
            gx, gy = (x - left) // cell, (y - top) // cell
            on = 0 <= gx < 5 and 0 <= gy < 7 and x >= left and y >= top and glyph[gy][gx] == "#"
            row += bytes([255, 255, 255, 255] if on else [*colour, 255])
        rows.append(bytes(row))

    def chunk(kind: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    header = struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(b"".join(rows), 9)) + chunk(b"IEND", b"")


def main() -> None:
    catalog_dir = pathlib.Path(__file__).resolve().parents[1]
    if sys.argv[1:] == ["--sample"]:
        root = catalog_dir / "sample"
        key = root / "test-signing-key.pem"
        # The sample apps come first: tests take the first entry as an example official app. A real
        # app that is also a sample app (WordCraft, GridCraft, DeckCraft) keeps its sample entry,
        # which the tests were written against.
        extra = (root / "extra-apps.toml").read_text(encoding="utf-8")
        sample_ids = {app["id"] for app in tomllib.loads(extra)["apps"]}
        real = (catalog_dir / "apps.toml").read_text(encoding="utf-8")
        blocks = re.split(r"(?m)^(?=\[\[apps\]\]$)", real)
        kept = [b for b in blocks if not (m := re.search(r'(?m)^id = "([a-z0-9-]+)"$', b)) or m.group(1) not in sample_ids]
        source = "\n".join((extra, "".join(kept)))
    elif len(sys.argv) == 2:
        root = catalog_dir
        key = None if sys.argv[1] == "--check" else pathlib.Path(sys.argv[1])
        source = (catalog_dir / "apps.toml").read_text(encoding="utf-8")
    else:
        sys.exit("usage: build_catalog.py <catalog-signing-key.pem> | --sample | --check")
    apps = tomllib.loads(source)["apps"]
    icons = root / "icons"
    icons.mkdir(exist_ok=True)

    hashes = {}
    for app in apps:
        icon = icons / f"{app['id']}.png"
        real = catalog_dir / "icons" / f"{app['id']}.png"
        if root != catalog_dir and real.exists():
            icon.write_bytes(real.read_bytes())
        elif not icon.exists():
            if key is None:
                sys.exit(f"{app['id']} has no icon yet: run build_catalog.py with the signing key")
            icon.write_bytes(draw(app["name"][0].upper(), app["color"]))
            print(f"drew placeholder icon for {app['id']}")
        hashes[app["id"]] = hashlib.sha256(icon.read_bytes()).hexdigest()

    # Add the icon fields right after each app's `id = "..."` line, keeping apps.toml's text.
    def with_icon(match: re.Match) -> str:
        app_id = match.group(1)
        sha = hashes[app_id]
        return f'{match.group(0)}\nicon_url = "{ICON_BASE_URL}/{app_id}-{sha}.png"\nicon_sha256 = "{sha}"'

    header = "# Generated from apps.toml by tools/build_catalog.py: edit apps.toml, then run the script.\n"
    catalog = header + re.sub(r'^id = "([a-z0-9-]+)"$', with_icon, source, flags=re.MULTILINE)
    if len(re.findall(r"(?m)^icon_sha256 = ", catalog)) != len(apps):
        sys.exit("every [[apps]] entry needs its own `id = \"...\"` line")
    out = root / "launcher-catalog.toml"
    if key is None:
        if out.read_text(encoding="utf-8") != catalog:
            sys.exit("catalog/launcher-catalog.toml is older than apps.toml or the icons: run build_catalog.py with the signing key")
        print(f"{out.name} is up to date ({len(apps)} apps)")
        return
    out.write_bytes(catalog.encode("utf-8"))

    signature = subprocess.run(
        ["openssl", "pkeyutl", "-sign", "-inkey", str(key), "-rawin", "-in", str(out)], check=True, capture_output=True
    ).stdout
    if len(signature) != 64:
        sys.exit("openssl did not produce an Ed25519 signature")
    (root / "launcher-catalog.toml.sig").write_text(base64.b64encode(signature).decode("ascii") + "\n", encoding="ascii")
    print(f"signed {len(apps)} apps into {out.name}")


if __name__ == "__main__":
    main()
