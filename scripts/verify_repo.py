#!/usr/bin/env python3
"""Verify integrity of the generated Aidoku source repository in public/."""

import hashlib
import json
import pathlib
import struct
import sys
import zipfile
import zlib

EXPECTED_SOURCES = (
    "en.atsumaru", "en.mangadex", "en.mangakatana", "en.mangaplus",
    "en.weebcentral", "fr.animesama", "fr.astralmanga", "fr.fmteam",
    "fr.lelscan", "fr.mangadex", "fr.mangaplus", "fr.mangascantrad",
    "fr.mangasorigines", "fr.phenixscans", "fr.scanmanga", "fr.sushiscan",
    "fr.toonaki", "fr.webtoon",
)
EXPECTED_ICON_SIZE = 128
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
WASM_MAGIC = b"\x00asm\x01\x00\x00\x00"
OPTIONAL_RES_FILES = ("filters.json", "settings.json")


def parse_png_chunks(png_bytes: bytes) -> tuple[list[str], bytes | None, bytes]:
    """Extract and CRC-check PNG chunks."""
    if not png_bytes.startswith(PNG_SIGNATURE):
        return ["invalid PNG signature"], None, b""
    offset, ihdr_data, idat_parts, saw_iend, errors = len(PNG_SIGNATURE), None, [], False, []
    while offset + 12 <= len(png_bytes):
        length, chunk_type = struct.unpack(">I4s", png_bytes[offset : offset + 8])
        end = offset + 8 + length
        if end + 4 > len(png_bytes):
            errors.append(f"truncated chunk {chunk_type!r}")
            break
        data = png_bytes[offset + 8 : end]
        (crc_actual,) = struct.unpack(">I", png_bytes[end : end + 4])
        if crc_actual != (zlib.crc32(chunk_type + data) & 0xFFFFFFFF):
            errors.append(f"CRC mismatch in {chunk_type.decode('ascii', 'replace')}")
        if chunk_type == b"IHDR" and ihdr_data is None:
            ihdr_data = data
        elif chunk_type == b"IDAT":
            idat_parts.append(data)
        elif chunk_type == b"IEND":
            saw_iend = True
            break
        offset = end + 4
    if not saw_iend:
        errors.append("missing IEND chunk")
    return errors, ihdr_data, b"".join(idat_parts)


def unfilter_scanline(filter_type: int, raw: bytes, prev: bytes, bpp: int) -> bytearray:
    """Reconstruct one filtered PNG scanline for opacity validation."""
    recon = bytearray(len(raw))
    for i, val in enumerate(raw):
        a = recon[i - bpp] if i >= bpp else 0
        b = prev[i]
        c = prev[i - bpp] if i >= bpp else 0
        if filter_type == 0:
            pred = 0
        elif filter_type == 1:
            pred = a
        elif filter_type == 2:
            pred = b
        elif filter_type == 3:
            pred = (a + b) >> 1
        elif filter_type == 4:
            p = a + b - c
            pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
            pred = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
        else:
            raise ValueError(f"unsupported PNG filter type {filter_type}")
        recon[i] = (val + pred) & 0xFF
    return recon


def verify_png(png_bytes: bytes, label: str) -> list[str]:
    """Validate 128x128 8-bit opaque RGB or RGBA PNG data."""
    errors, ihdr_data, idat_compressed = parse_png_chunks(png_bytes)
    if ihdr_data is None or len(ihdr_data) != 13:
        return errors + [f"{label}: missing or invalid IHDR chunk"]
    w, h, depth, color_type, comp, flt, interlace = struct.unpack(">IIBBBBB", ihdr_data)
    if (w, h) != (EXPECTED_ICON_SIZE, EXPECTED_ICON_SIZE):
        errors.append(f"{label}: expected {EXPECTED_ICON_SIZE}x{EXPECTED_ICON_SIZE}, got {w}x{h}")
    if depth != 8 or color_type not in (2, 6):
        errors.append(f"{label}: unsupported bit_depth={depth} color_type={color_type}")
    if (comp, flt, interlace) != (0, 0, 0):
        errors.append(f"{label}: unsupported PNG encoding {(comp, flt, interlace)}")
    if errors:
        return errors
    try:
        raw_stream = zlib.decompress(idat_compressed)
    except zlib.error as exc:
        return [f"{label}: IDAT decompression failed: {exc}"]
    bpp = 3 if color_type == 2 else 4
    row_len = EXPECTED_ICON_SIZE * bpp
    if len(raw_stream) != EXPECTED_ICON_SIZE * (1 + row_len):
        return [f"{label}: unexpected pixel stream length {len(raw_stream)}"]
    if color_type == 6:
        prev = bytes(row_len)
        for row_idx in range(EXPECTED_ICON_SIZE):
            start = row_idx * (1 + row_len)
            recon = unfilter_scanline(raw_stream[start], raw_stream[start + 1 : start + 1 + row_len], prev, bpp)
            if any(recon[alpha_idx] < 255 for alpha_idx in range(3, row_len, 4)):
                errors.append(f"{label}: non-opaque pixel on row {row_idx}")
                break
            prev = bytes(recon)
    return errors


def verify_source_item(repo_root: pathlib.Path, public_dir: pathlib.Path, item: dict) -> tuple[list[str], tuple[str, int, int, str] | None]:
    """Validate one index entry against its .aix archive, icon, and source res/."""
    errors: list[str] = []
    sid = str(item.get("id", ""))
    aix_rel, icon_rel = item.get("downloadURL", ""), item.get("iconURL", "")
    aix_path, icon_path = public_dir / aix_rel, public_dir / icon_rel
    if not aix_path.is_file() or not icon_path.is_file():
        return [f"{sid}: missing artifact ({aix_rel} or {icon_rel})"], None

    icon_disk_bytes = icon_path.read_bytes()
    errors.extend(verify_png(icon_disk_bytes, icon_rel))
    res_dir = repo_root / "sources" / sid / "res"

    with zipfile.ZipFile(aix_path, "r") as zf:
        names = set(zf.namelist())
        for req in ("Payload/main.wasm", "Payload/source.json", "Payload/icon.png"):
            if req not in names:
                errors.append(f"{sid}: {aix_rel} missing {req}")
        if errors:
            return errors, None
        wasm_bytes = zf.read("Payload/main.wasm")
        if not wasm_bytes.startswith(WASM_MAGIC):
            errors.append(f"{sid}: invalid WASM magic header in {aix_rel}")
        if zf.read("Payload/icon.png") != icon_disk_bytes:
            errors.append(f"{sid}: Payload/icon.png differs from public/{icon_rel}")
        for opt_name in OPTIONAL_RES_FILES:
            local_opt, zip_entry = res_dir / opt_name, f"Payload/{opt_name}"
            if local_opt.is_file() and (zip_entry not in names or zf.read(zip_entry) != local_opt.read_bytes()):
                errors.append(f"{sid}: {zip_entry} missing or differs from {local_opt}")

        info = json.loads(zf.read("Payload/source.json").decode("utf-8")).get("info", {})
        ver = info.get("version")
        base_url = info.get("url") or (info.get("urls") or [None])[0]
        checks = (
            ("id", info.get("id")), ("name", info.get("name")), ("version", ver),
            ("languages", info.get("languages")), ("minAppVersion", info.get("minAppVersion")),
            ("maxAppVersion", info.get("maxAppVersion")), ("contentRating", info.get("contentRating", 0)),
            ("altNames", info.get("altNames")), ("iconURL", f"icons/{sid}-v{ver}.png"),
            ("downloadURL", f"sources/{sid}-v{ver}.aix"), ("baseURL", base_url),
        )
        for field, expected in checks:
            if item.get(field) != expected:
                errors.append(f"{sid}: field '{field}'={item.get(field)!r} != {expected!r}")
    return errors, (sid, aix_path.stat().st_size, len(wasm_bytes), hashlib.sha256(wasm_bytes).hexdigest())


def main() -> int:
    repo_root = pathlib.Path(__file__).resolve().parent.parent
    public_dir = repo_root / "public"
    index_path, index_min_path = public_dir / "index.json", public_dir / "index.min.json"
    if not index_path.is_file() or not index_min_path.is_file():
        print("ERROR: missing public/index.json or public/index.min.json", file=sys.stderr)
        return 1

    errors: list[str] = []
    min_raw = index_min_path.read_text(encoding="utf-8")
    if "\n" in min_raw.strip():
        errors.append("public/index.min.json is not minified (contains newlines)")
    index_data, index_min_data = json.loads(index_path.read_text(encoding="utf-8")), json.loads(min_raw)
    if index_data != index_min_data:
        errors.append("public/index.json and public/index.min.json decode differently")
    if not isinstance(index_data.get("name"), str) or not index_data["name"].strip():
        errors.append("index name must be a non-empty string")
    sources = index_data.get("sources")
    if not isinstance(sources, list) or [s.get("id") for s in sources] != list(EXPECTED_SOURCES):
        errors.append(f"source list mismatch: got {[s.get('id') for s in (sources or [])]}")
        sources = sources if isinstance(sources, list) else []

    expected_aix, expected_icons, wasm_hashes, rows = set(), set(), {}, []
    for item in sources:
        item_errors, summary = verify_source_item(repo_root, public_dir, item)
        errors.extend(item_errors)
        if summary is not None:
            sid, _, _, sha = summary
            rows.append(summary)
            wasm_hashes[sid] = sha
            expected_aix.add(pathlib.Path(item["downloadURL"]).name)
            expected_icons.add(pathlib.Path(item["iconURL"]).name)

    actual_aix = {p.name for p in (public_dir / "sources").iterdir() if p.is_file()}
    actual_icons = {p.name for p in (public_dir / "icons").iterdir() if p.is_file()}
    if actual_aix != expected_aix:
        errors.append(f"public/sources mismatch: {sorted(actual_aix)} != {sorted(expected_aix)}")
    if actual_icons != expected_icons:
        errors.append(f"public/icons mismatch: {sorted(actual_icons)} != {sorted(expected_icons)}")
    if len(set(wasm_hashes.values())) != len(EXPECTED_SOURCES):
        errors.append(f"duplicate Payload/main.wasm detected: {wasm_hashes}")

    if errors:
        for err in errors:
            print(f"FAIL: {err}", file=sys.stderr)
        return 1
    print(f"Verified {len(rows)} Aidoku sources in {public_dir}:")
    print(f"{'Source ID':<20} {'AIX (bytes)':>12} {'WASM (bytes)':>13} {'WASM SHA-256':>14}")
    for sid, aix_size, wasm_size, sha in rows:
        print(f"{sid:<20} {aix_size:>12} {wasm_size:>13} {sha[:12]:>14}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
