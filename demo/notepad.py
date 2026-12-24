#!/usr/bin/env python3
"""A small Notepad for the demo: a menu bar (File Edit Format View Help), a white page and an I-beam caret.

    notepad.py FILE

It runs in a terminal window that the stub `mousepad` of the demo opens, takes every key as an editor does (letters,
Return, Backspace) and writes the whole text to FILE after each key, so the take can read the letter back. The menus
are drawn, not opened.
"""

import os
import signal
import sys
import termios
import tty

ESC = "\x1b"
BAR = f"{ESC}[48;2;236;233;216m{ESC}[38;2;0;0;0m"
PAGE = f"{ESC}[48;2;255;255;255m{ESC}[38;2;0;0;0m"
MENUS = ["File", "Edit", "Format", "View", "Help"]


def draw(text):
    """The whole window: the menu bar on the first row, the page under it, the caret after the last letter."""
    columns, _ = os.get_terminal_size()
    bar = "".join(f" {name} " for name in MENUS)
    lines = text.split("\n")
    out = [f"{ESC}[2J{ESC}[H{BAR}{bar:<{columns}}{PAGE}{ESC}[K"]
    for line in lines:
        out.append(f"\r\n{PAGE}{line}{ESC}[K")
    row = len(lines) + 1
    out.append(f"{ESC}[{row};{len(lines[-1]) + 1}H")
    sys.stdout.write("".join(out))
    sys.stdout.flush()


def main():
    path = sys.argv[1]
    text = ""
    fd = sys.stdin.fileno()
    old = termios.tcgetattr(fd)
    tty.setraw(fd)
    sys.stdout.write(f"{ESC}[6 q{ESC}[?25h{PAGE}{ESC}[2J")
    signal.signal(signal.SIGWINCH, lambda *_: draw(text))
    try:
        draw(text)
        while True:
            data = os.read(fd, 4096).decode("utf-8", "ignore")
            if not data:
                break
            if data.startswith((f"{ESC}[", f"{ESC}O")):
                continue
            for ch in data:
                if ch in "\r\n":
                    text += "\n"
                elif ch in "\x7f\b":
                    text = text[:-1]
                elif ch >= " ":
                    text += ch
            with open(path, "w") as f:
                f.write(text)
            draw(text)
    finally:
        termios.tcsetattr(fd, termios.TCSADRAIN, old)


if __name__ == "__main__":
    main()
