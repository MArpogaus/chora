#!/usr/bin/python3
"""Print the first column of a row of an 8-bit RGBA PNG that holds a colour,
within two levels a channel: the glow of a window tints the bar above it.

Prints nothing when no column from X0 to X1 has the colour.

Usage: tests/png-find.py FILE X0 X1 Y R G B
"""

import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import pnglib  # noqa: E402


def main():
    path, x0, x1, y, r, g, b = sys.argv[1], *map(int, sys.argv[2:8])
    with open(path, "rb") as f:
        line = list(pnglib.rows(f.read()))[y]
    for x in range(x0, x1 + 1):
        if all(abs(have - want) <= 2 for have, want in zip(line[x * 4:x * 4 + 3], (r, g, b))):
            print(x)
            return


if __name__ == "__main__":
    main()
