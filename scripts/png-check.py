#!/usr/bin/env python3
# SPDX-License-Identifier: EUPL-1.2
"""Fail unless PNG is a decodable 8-bit RGB(A) image of exactly WxH with real content.

Usage: png-check.py PNG WIDTH HEIGHT
Blank means fewer than MIN_COLOURS distinct pixel values (a uniform or
near-uniform frame is what a failed render looks like).
"""
import struct
import sys
import zlib

MIN_COLOURS = 16
SIGNATURE = b"\x89PNG\r\n\x1a\n"


def check(path, width, height):
    data = open(path, "rb").read()
    if not data.startswith(SIGNATURE):
        raise ValueError("not a PNG")
    pos, header, idat = len(SIGNATURE), None, b""
    while pos + 8 <= len(data):
        size, kind = struct.unpack(">I4s", data[pos:pos + 8])
        body = data[pos + 8:pos + 8 + size]
        if kind == b"IHDR":
            header = struct.unpack(">IIBBBBB", body)
        elif kind == b"IDAT":
            idat += body
        pos += 12 + size
    if header is None:
        raise ValueError("no IHDR")
    w, h, depth, colour, _, _, interlace = header
    if (w, h) != (width, height):
        raise ValueError(f"size {w}x{h}, expected {width}x{height}")
    if depth != 8 or colour not in (2, 6) or interlace:
        raise ValueError("unsupported PNG format")
    bpp = 3 if colour == 2 else 4
    raw = zlib.decompress(idat)
    stride = w * bpp
    if len(raw) != (stride + 1) * h:
        raise ValueError("truncated image data")
    prev = bytearray(stride)
    colours = set()
    for y in range(h):
        mode = raw[y * (stride + 1)]
        row = bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
        for i in range(stride):
            a = row[i - bpp] if i >= bpp else 0
            b = prev[i]
            c = prev[i - bpp] if i >= bpp else 0
            if mode == 1:
                row[i] = (row[i] + a) & 255
            elif mode == 2:
                row[i] = (row[i] + b) & 255
            elif mode == 3:
                row[i] = (row[i] + (a + b) // 2) & 255
            elif mode == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                row[i] = (row[i] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
            elif mode != 0:
                raise ValueError("bad filter")
        colours.update(bytes(row[i:i + bpp]) for i in range(0, stride, bpp))
        prev = row
    if len(colours) < MIN_COLOURS:
        raise ValueError(f"blank image ({len(colours)} distinct colours)")
    return len(colours)


if __name__ == "__main__":
    try:
        n = check(sys.argv[1], int(sys.argv[2]), int(sys.argv[3]))
    except (OSError, ValueError, zlib.error, struct.error) as error:
        sys.exit(f"png-check: {error}")
    print(f"png-check ok: {sys.argv[2]}x{sys.argv[3]}, {n} distinct colours")
