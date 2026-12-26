#!/usr/bin/python3
"""The tests of tests/pnglib.py: a picture comes back the same from each filter of the PNG format.

Usage: python3 tests/test_pnglib.py
"""

import pathlib
import random
import struct
import sys
import unittest
import zlib

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import pnglib  # noqa: E402

WIDTH, HEIGHT = 13, 9


def neighbours(line, above, i, step):
    """The left, the upper and the upper left byte."""
    return (line[i - step] if i >= step else 0), above[i], (above[i - step] if i >= step else 0)


def guess(kind, left, up, corner):
    """What the filter expects a byte to be, word for word from the format."""
    if kind == 4:
        nearest = left + up - corner
        return min((left, up, corner), key=lambda v: abs(nearest - v))
    return (0, left, up, (left + up) // 2)[kind]


def png(lines, kinds, step):
    """A PNG file of the rows, each told with its filter."""
    raw, above = b"", bytes(len(lines[0]))
    for kind, line in zip(kinds, lines):
        told = [(x - guess(kind, *neighbours(line, above, i, step))) & 255 for i, x in enumerate(line)]
        raw, above = raw + bytes([kind, *told]), line
    header = struct.pack(">IIBBBBB", WIDTH, HEIGHT, 8, 6 if step == 4 else 2, 0, 0, 0)
    parts = [(b"IHDR", header), (b"IDAT", zlib.compress(raw)), (b"IEND", b"")]
    return b"\x89PNG\r\n\x1a\n" + b"".join(
        struct.pack(">I", len(data)) + name + data + struct.pack(">I", zlib.crc32(name + data)) for name, data in parts
    )


class Rows(unittest.TestCase):
    def setUp(self):
        self.random = random.Random(7)

    def lines(self, step):
        """Rows of noise and rows of few colours, in which neighbours are equal."""
        return [bytes(self.random.choices((0, 128, 255) if r % 2 else range(256), k=WIDTH * step)) for r in range(HEIGHT)]

    def test_each_filter_gives_the_picture_back(self):
        for kind in range(5):
            with self.subTest(kind=kind):
                lines = self.lines(4)
                self.assertEqual(list(pnglib.rows(png(lines, [kind] * HEIGHT, 4))), lines)

    def test_the_filters_mix_and_a_picture_without_alpha_is_opaque(self):
        lines = self.lines(3)
        full = [b"".join(line[i:i + 3] + b"\xff" for i in range(0, len(line), 3)) for line in lines]
        self.assertEqual(list(pnglib.rows(png(lines, [4, 2, 1, 3, 0, 4, 3, 2, 1], 3))), full)


if __name__ == "__main__":
    unittest.main()
