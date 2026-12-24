#!/usr/bin/python3
"""Print the color of a pixel of an 8-bit RGBA PNG file as "r g b a".

Usage: tests/png-pixel.py FILE X Y
       tests/png-pixel.py --band FILE X

--band prints "top height" of the first band down the column X that is
8 to 60 pixels tall, of a color other than the runs above and below it,
which are alike: the selected row of a launcher. A blended edge of the
band, a run of 1 or 2 pixels, does not count. Exit status 1 and no output when the column has none.
"""

import struct
import sys
import zlib


def rows(data):
    """Decode the rows of an 8-bit RGBA or RGB PNG file; RGB gets alpha 255."""
    assert data[:8] == b"\x89PNG\r\n\x1a\n", "no PNG file"
    pos, idat, width, height, color = 8, b"", 0, 0, 6
    while pos < len(data):
        size, kind = struct.unpack(">I4s", data[pos:pos + 8])
        chunk = data[pos + 8:pos + 8 + size]
        if kind == b"IHDR":
            width, height, depth, color = struct.unpack(">IIBB", chunk[:10])
            assert depth == 8 and color in (2, 6), "not 8-bit RGB or RGBA"
        elif kind == b"IDAT":
            idat += chunk
        pos += 12 + size
    raw, stride = zlib.decompress(idat), width * (4 if color == 6 else 3)
    prev = bytearray(stride)
    for r in range(height):
        start = r * (stride + 1)
        kind, line = raw[start], bytearray(raw[start + 1:start + 1 + stride])
        for i in range(stride):
            step = 4 if color == 6 else 3
            a = line[i - step] if i >= step else 0
            b = prev[i]
            c = prev[i - step] if i >= step else 0
            if kind == 1:
                line[i] = (line[i] + a) & 255
            elif kind == 2:
                line[i] = (line[i] + b) & 255
            elif kind == 3:
                line[i] = (line[i] + (a + b) // 2) & 255
            elif kind == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                best = a if pa <= pb and pa <= pc else b if pb <= pc else c
                line[i] = (line[i] + best) & 255
        prev = line
        if color == 2:
            line = bytearray(b"".join(bytes(line[i:i + 3]) + b"\xff" for i in range(0, stride, 3)))
        yield line


def apart(a, b):
    """The largest difference of a channel between two colors."""
    return max(abs(p - q) for p, q in zip(a[:3], b[:3]))


def band(path, x):
    """The first run of 8 to 60 pixels in column x that stands between two alike runs of another color; the runs of its blended edges do not count."""
    with open(path, "rb") as f:
        column = [bytes(line[x * 4:x * 4 + 4]) for line in rows(f.read())]
    runs = []
    for y, color in enumerate(column):
        if runs and runs[-1][0] == color:
            runs[-1][2] += 1
        else:
            runs.append([color, y, 1])
    runs = [run for run in runs if run[2] > 2]
    for i in range(1, len(runs) - 1):
        color, top, height = runs[i]
        before, after = runs[i - 1][0], runs[i + 1][0]
        if 8 <= height <= 60 and apart(before, after) <= 12 and apart(color, before) >= 4:
            return top, height
    return None


def main():
    if sys.argv[1] == "--band":
        found = band(sys.argv[2], int(sys.argv[3]))
        if found is None:
            sys.exit(1)
        print(*found)
        return
    path, x, y = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    with open(path, "rb") as f:
        data = f.read()
    for r, line in enumerate(rows(data)):
        if r == y:
            print(*line[x * 4:x * 4 + 4])
            return


if __name__ == "__main__":
    main()
