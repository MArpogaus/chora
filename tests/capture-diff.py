#!/usr/bin/python3
"""Print how many pixels differ between two captures in a region.

Usage: tests/capture-diff.py A.png B.png X0 Y0 X1 Y1
The region is in pixels of the captures; the captures need the same size.
"""

import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import pnglib  # noqa: E402


def main():
    a, b = sys.argv[1:3]
    x0, y0, x1, y1 = (int(v) for v in sys.argv[3:7])
    rows_a = pnglib.load(a)[0]
    rows_b = pnglib.load(b)[0]
    if len(rows_a) != len(rows_b):
        print("size")
        return
    count = 0
    for y in range(y0, min(y1, len(rows_a))):
        ra, rb = rows_a[y], rows_b[y]
        count += sum(1 for x in range(x0, x1) if ra[x * 4:x * 4 + 3] != rb[x * 4:x * 4 + 3])
    print(count)


main()
