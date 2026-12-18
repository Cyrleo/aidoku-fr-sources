#!/usr/bin/env python3
"""Generate opaque 128x128 RGB PNG icons with centered monograms for Aidoku sources."""

import pathlib
import struct
import sys
import zlib

SIZE = 128

# (source_id, monogram, top_left_rgb, bottom_right_rgb, accent_rgb)
ICON_SPECS = {
    "fr.sushiscan": ("SS", (180, 32, 48), (68, 12, 24), (255, 245, 240)),
    "fr.mangasorigines": ("MO", (82, 54, 178), (30, 18, 72), (245, 242, 255)),
    "fr.lelscan": ("LS", (24, 102, 208), (12, 42, 96), (240, 248, 255)),
    "fr.animesama": ("AS", (16, 138, 168), (8, 52, 76), (240, 252, 255)),
    "fr.scanmanga": ("SM", (212, 86, 28), (92, 32, 10), (255, 248, 240)),
    "fr.toonaki": ("TK", (18, 152, 106), (8, 62, 46), (242, 255, 250)),
    "fr.phenixscans": ("PX", (196, 52, 24), (78, 18, 10), (255, 244, 236)),
    "fr.webtoon": ("WT", (0, 184, 92), (0, 96, 46), (255, 255, 255)),
    "fr.mangaplus": ("MP", (218, 28, 36), (108, 10, 18), (255, 250, 250)),
    "fr.mangascantrad": ("MS", (28, 128, 198), (12, 52, 92), (242, 248, 255)),
    "fr.fmteam": ("FM", (46, 114, 212), (16, 44, 98), (242, 248, 255)),
    "fr.astralmanga": ("AM", (112, 62, 196), (42, 18, 86), (248, 244, 255)),
    "fr.mangadex": ("MD", (230, 97, 62), (108, 36, 18), (255, 248, 244)),
    "en.mangadex": ("MD", (255, 103, 64), (124, 38, 20), (255, 250, 246)),
    "en.mangaplus": ("MP", (200, 24, 32), (96, 8, 14), (255, 248, 248)),
    "en.weebcentral": ("WC", (34, 142, 184), (12, 56, 78), (240, 252, 255)),
    "en.atsumaru": ("AT", (148, 68, 204), (56, 20, 88), (250, 244, 255)),
    "en.mangakatana": ("MK", (36, 138, 92), (12, 54, 36), (242, 255, 248)),
}

FONT_5X7 = {
    "A": ["01110", "10001", "10001", "11111", "10001", "10001", "10001"],
    "C": ["01111", "10000", "10000", "10000", "10000", "10000", "01111"],
    "D": ["11110", "10001", "10001", "10001", "10001", "10001", "11110"],
    "F": ["11111", "10000", "10000", "11110", "10000", "10000", "10000"],
    "K": ["10001", "10010", "10100", "11000", "10100", "10010", "10001"],
    "L": ["10000", "10000", "10000", "10000", "10000", "10000", "11111"],
    "M": ["10001", "11011", "10101", "10101", "10001", "10001", "10001"],
    "O": ["01110", "10001", "10001", "10001", "10001", "10001", "01110"],
    "P": ["11110", "10001", "10001", "11110", "10000", "10000", "10000"],
    "S": ["01111", "10000", "10000", "01110", "00001", "00001", "11110"],
    "T": ["11111", "00100", "00100", "00100", "00100", "00100", "00100"],
    "W": ["10001", "10001", "10001", "10101", "10101", "11011", "10001"],
    "X": ["10001", "10001", "01010", "00100", "01010", "10001", "10001"],
}


def lerp_color(c1: tuple[int, int, int], c2: tuple[int, int, int], t: float) -> tuple[int, int, int]:
    return (
        int(c1[0] + (c2[0] - c1[0]) * t),
        int(c1[1] + (c2[1] - c1[1]) * t),
        int(c1[2] + (c2[2] - c1[2]) * t),
    )


def blend(bg: tuple[int, int, int], fg: tuple[int, int, int], alpha: float) -> tuple[int, int, int]:
    return (
        int(bg[0] * (1.0 - alpha) + fg[0] * alpha),
        int(bg[1] * (1.0 - alpha) + fg[1] * alpha),
        int(bg[2] * (1.0 - alpha) + fg[2] * alpha),
    )


def png_chunk(chunk_type: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(chunk_type + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + chunk_type + data + struct.pack(">I", crc)


def encode_rgb_png(pixels: list[list[tuple[int, int, int]]]) -> bytes:
    raw_rows = bytearray()
    for row in pixels:
        raw_rows.append(0)
        for r, g, b in row:
            raw_rows.extend((r, g, b))
    ihdr = struct.pack(">IIBBBBB", SIZE, SIZE, 8, 2, 0, 0, 0)
    idat = zlib.compress(bytes(raw_rows), level=9)
    return b"".join([
        b"\x89PNG\r\n\x1a\n",
        png_chunk(b"IHDR", ihdr),
        png_chunk(b"IDAT", idat),
        png_chunk(b"IEND", b""),
    ])


def render_icon(monogram: str, c1: tuple[int, int, int], c2: tuple[int, int, int], accent: tuple[int, int, int]) -> bytes:
    pixels = []
    for y in range(SIZE):
        row = []
        for x in range(SIZE):
            t = (x + y) / (2.0 * (SIZE - 1))
            col = lerp_color(c1, c2, t)
            margin = 8
            border = 3
            in_outer = margin <= x < SIZE - margin and margin <= y < SIZE - margin
            in_inner = (margin + border) <= x < (SIZE - margin - border) and (margin + border) <= y < (SIZE - margin - border)
            if in_outer and not in_inner:
                col = blend(col, accent, 0.28)
            elif in_inner and (x + y) % 16 == 0:
                col = blend(col, accent, 0.04)
            row.append(col)
        pixels.append(row)

    scale = 7
    gap = 8
    char_w = 5 * scale
    char_h = 7 * scale
    total_w = len(monogram) * char_w + (len(monogram) - 1) * gap
    start_x = (SIZE - total_w) // 2
    start_y = (SIZE - char_h) // 2

    for idx, ch in enumerate(monogram):
        glyph = FONT_5X7.get(ch, FONT_5X7["A"])
        ox = start_x + idx * (char_w + gap)
        for gy, line in enumerate(glyph):
            for gx, bit in enumerate(line):
                if bit != "1":
                    continue
                for dy in range(scale):
                    for dx in range(scale):
                        px = ox + gx * scale + dx
                        py = start_y + gy * scale + dy
                        if 0 <= px < SIZE and 0 <= py < SIZE:
                            pixels[py][px] = accent
    return encode_rgb_png(pixels)


def main() -> int:
    repo_root = pathlib.Path(__file__).resolve().parent.parent
    sources_dir = repo_root / "sources"
    targets = sys.argv[1:] if len(sys.argv) > 1 else sorted(p.name for p in sources_dir.iterdir() if p.is_dir())
    for source_id in targets:
        spec = ICON_SPECS.get(source_id)
        if spec is None:
            print(f"Skipping unknown source id: {source_id}", file=sys.stderr)
            return 1
        out_path = sources_dir / source_id / "res" / "icon.png"
        out_path.parent.mkdir(parents=True, exist_ok=True)
        out_path.write_bytes(render_icon(*spec))
        print(f"Generated {out_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
