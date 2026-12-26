#!/usr/bin/python3
"""Print the color of a pixel of an 8-bit RGBA PNG file as "r g b a".

Usage: tests/png-pixel.py FILE X Y
       tests/png-pixel.py --band FILE X [RRGGBB]

--band prints "top height" of the first band down the column X that is
8 to 60 pixels tall, of a color other than the runs above and below it,
which are alike: the selected row of a launcher. A blended edge of the
band, a run of 1 or 2 pixels, does not count. With a color only a band of
that color counts, so that a bar above the launcher is none. tests/pnglib.py decodes the
file. Exit status 1 and no output when the column has none.
"""

import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from pnglib import rows  # noqa: E402


def apart(a, b):
    """The largest difference of a channel between two colors."""
    return max(abs(p - q) for p, q in zip(a[:3], b[:3]))


def band(path, x, wanted=None):
    """The first run of 8 to 60 pixels in column x that stands between two alike runs of another color; the runs of its blended edges do not count. With `wanted` it has about that color."""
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
        if wanted and apart(color, wanted) > 4:
            continue
        if 8 <= height <= 60 and apart(before, after) <= 12 and apart(color, before) >= 4:
            return top, height
    return None


def main():
    if sys.argv[1] == "--band":
        found = band(sys.argv[2], int(sys.argv[3]), *map(bytes.fromhex, sys.argv[4:5]))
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
