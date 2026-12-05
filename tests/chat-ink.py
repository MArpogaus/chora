#!/usr/bin/python3
"""Find the ink of the chat field of the margin column in a capture.

Usage: tests/chat-ink.py label FILE
       tests/chat-ink.py bright FILE X Y W H

`label` finds the field by its hairline (the lowest long run of one colour
in the right part of the capture, a column of at least 250 px), and prints
`X0 Y0 X1 Y1 LEFT TOP` for the ink of its send key, the rightmost word on
the first line of the field: its box (X1 and Y1 are the last ink pixels),
the left end of the hairline and the first row under it. It prints
nothing and exits 1 when there is no field or no ink on its first line.
`bright` prints how many pixels of the rect are in the colour of typed
text (the sum of the channels at least 600; the hint colour and the send
key are below it, the focus mark above).
"""

import importlib.util
import pathlib
import sys

spec = importlib.util.spec_from_file_location(
    "png_pixel", pathlib.Path(__file__).with_name("png-pixel.py")
)
png = importlib.util.module_from_spec(spec)
spec.loader.exec_module(png)

BRIGHT = 600
NEAR = 60
LINE = 28
RUN = 250


def load(path):
    """The rows of the capture as lists of (r, g, b)."""
    lines = list(png.rows(pathlib.Path(path).read_bytes()))
    return [[tuple(r[c * 4:c * 4 + 3]) for c in range(len(r) // 4)] for r in lines]


def hairline(rows):
    """The lowest row with a run of RUN one-colour non-background pixels in
    the right part of the capture: (y, x0, x1), or None."""
    height, width = len(rows), len(rows[0])
    back = rows[height - 1][width - 1]
    for y in range(height - 1, height * 2 // 5, -1):
        run, start = 0, 0
        for x in range(width * 11 // 20, width):
            p = rows[y][x]
            same = run and p == rows[y][x - 1]
            if p != back and (same or not run):
                if not run:
                    start = x
                run += 1
            else:
                if run >= RUN:
                    return y, start, x
                run = 1 if p != back else 0
                start = x
        if run >= RUN:
            return y, start, width
    return None


def label(rows, scale=1):
    """The box of the rightmost word on the first line of the field."""
    found = hairline(rows)
    if not found:
        return None
    hy, x0, x1 = found
    top = hy + 1
    back = rows[top][x1 - 1]
    cols = [
        x
        for x in range(x0, x1)
        if any(
            sum(abs(a - b) for a, b in zip(rows[y][x], back)) > NEAR
            for y in range(top, min(top + LINE * scale, len(rows)))
        )
    ]
    if not cols:
        return None
    end = cols[-1]
    start = end
    for x in reversed(cols):
        if start - x > 8 * scale:
            break
        start = x
    ys = [
        y
        for y in range(top, min(top + LINE * scale, len(rows)))
        if any(
            sum(abs(a - b) for a, b in zip(rows[y][x], back)) > NEAR
            for x in range(start, end + 1)
        )
    ]
    return start, ys[0], end, ys[-1], x0, top


def main():
    """Run the subcommand."""
    cmd, path = sys.argv[1:3]
    rows = load(path)
    if cmd == "label":
        found = label(rows)
        if not found:
            sys.exit(1)
        print(*found)
    else:
        x, y, w, h = (int(v) for v in sys.argv[3:7])
        print(
            sum(
                1
                for r in range(y, y + h)
                for c in range(x, x + w)
                if sum(rows[r][c]) >= BRIGHT
            )
        )


if __name__ == "__main__":
    main()
