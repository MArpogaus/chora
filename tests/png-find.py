#!/usr/bin/python3
"""Print the first column of a row of an 8-bit RGBA PNG that holds a colour.

Prints nothing when no column from X0 to X1 has the colour.

Usage: tests/png-find.py FILE X0 X1 Y R G B
"""

import importlib.util
import pathlib
import sys

spec = importlib.util.spec_from_file_location(
    "png_pixel", pathlib.Path(__file__).with_name("png-pixel.py")
)
png = importlib.util.module_from_spec(spec)
spec.loader.exec_module(png)


def main():
    path, x0, x1, y, r, g, b = sys.argv[1], *map(int, sys.argv[2:8])
    with open(path, "rb") as f:
        line = list(png.rows(f.read()))[y]
    for x in range(x0, x1 + 1):
        if tuple(line[x * 4:x * 4 + 3]) == (r, g, b):
            print(x)
            return


if __name__ == "__main__":
    main()
