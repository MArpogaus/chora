"""The PNG decoder of the checks: 8-bit RGB and RGBA files, no package needed.

A script beside it imports it after it put its own directory into sys.path,
which python3 -I leaves out; a heredoc of a gate gets the path of
tests/pnglib.py as its first argument.
"""

import itertools
import struct
import zlib


def added(line, above):
    """The sums of two rows, byte by byte: all at once in one long number, whose upper bits are added apart
    so that no byte carries into the next."""
    size = len(line)
    low, high = (int.from_bytes(bit * size, "little") for bit in (b"\x7f", b"\x80"))
    a, b = int.from_bytes(line, "little"), int.from_bytes(above, "little")
    return bytearray((((a & low) + (b & low)) ^ ((a ^ b) & high)).to_bytes(size, "little"))


def averaged(line, above):
    """One channel of a row that was told as the difference to the mean of the left and the upper byte."""
    left, out = 0, []
    for x, up in zip(line, above):
        left = (x + (left + up) // 2) & 255
        out.append(left)
    return bytes(out)


def predicted(line, above):
    """One channel of a row that was told as the difference to the nearest of three neighbours (kind 4)."""
    left, corner, out = 0, 0, []
    for x, up in zip(line, above):
        if left == corner:
            left = (x + up) & 255
        elif up == corner:
            left = (x + left) & 255
        else:
            guess = left + up - corner
            to_left, to_up, to_corner = abs(guess - left), abs(guess - up), abs(guess - corner)
            nearest = left if to_left <= to_up and to_left <= to_corner else up if to_up <= to_corner else corner
            left = (x + nearest) & 255
        corner = up
        out.append(left)
    return bytes(out)


def unfiltered(kind, line, above, step):
    """A row as it was before its filter (the kinds 0 to 4 of the PNG format), `step` bytes to a pixel."""
    if kind == 2:
        return added(line, above)
    for c in range(step if kind else 0):
        channel = line[c::step]
        if kind == 1:
            line[c::step] = bytes(itertools.accumulate(channel, lambda left, x: (left + x) & 255))
        else:
            line[c::step] = (averaged if kind == 3 else predicted)(channel, above[c::step])
    return line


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
    step = 4 if color == 6 else 3
    raw, stride = zlib.decompress(idat), width * step
    prev = bytearray(stride)
    for r in range(height):
        start = r * (stride + 1)
        prev = unfiltered(raw[start], bytearray(raw[start + 1:start + 1 + stride]), prev, step)
        if color == 6:
            yield bytes(prev)
            continue
        line = bytearray(b"\xff" * (width * 4))
        for c in range(3):
            line[c::4] = prev[c::3]
        yield bytes(line)


def load(path):
    """The rows of a PNG file and px(x, y), the red, green and blue of a pixel."""
    with open(path, "rb") as f:
        lines = list(rows(f.read()))
    return lines, lambda x, y: tuple(lines[y][x * 4:x * 4 + 3])
