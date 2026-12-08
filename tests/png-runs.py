#!/usr/bin/python3
"""Print the runs of ink along a band of an 8-bit RGBA PNG, as "FIRST LAST" columns.

A column is ink when a pixel of the band, from Y to Y+H-1, is far from the
colour of the band's pixel in the leftmost column of the range; runs closer
than GAP columns are one run (the letters of a word). Prints nothing for no ink.

Usage: tests/png-runs.py FILE X Y W H GAP
"""

import importlib.util
import pathlib
import sys

spec = importlib.util.spec_from_file_location(
    "png_pixel", pathlib.Path(__file__).with_name("png-pixel.py")
)
png = importlib.util.module_from_spec(spec)
spec.loader.exec_module(png)

FAR = 90


def runs(path, x, y, w, h, gap):
    """The runs of ink columns of the band as (first, last) pairs."""
    with open(path, "rb") as f:
        rows = list(png.rows(f.read()))[y:y + h]
    ink = []
    for col in range(x, x + w):
        for line in rows:
            base = line[x * 4:x * 4 + 3]
            px = line[col * 4:col * 4 + 3]
            if sum(abs(a - b) for a, b in zip(px, base)) > FAR:
                ink.append(col)
                break
    out = []
    for col in ink:
        if out and col - out[-1][1] <= gap:
            out[-1][1] = col
        else:
            out.append([col, col])
    return out


def main():
    path, x, y, w, h, gap = sys.argv[1], *map(int, sys.argv[2:7])
    for first, last in runs(path, x, y, w, h, gap):
        print(first, last)


if __name__ == "__main__":
    main()
