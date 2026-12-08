#!/usr/bin/env python3
"""The content of the panes of the demo scene, for a terminal with sixel.

Usage: demo/content.py [--follow] KIND [FILE]
  --follow        stay and draw again at each new size of the terminal
                  (SIGWINCH), as a program does when its window is resized
  picture [SEED]  a generated landscape that fills the terminal
  mosaic [SEED]   the landscape from half-block characters, two pixels a
                  cell, for a terminal with a small font and no sixel
  code FILE     a Rust file with syntax colours; with --follow it takes the
                keys `:e PATH` and then shows PATH in the editor
  edit FILE     an editor on FILE, in large type (a sixel picture): NORMAL
                has `/text` (search), `i a A o` (insert), `h j k l 0 $ x`
                and `:w`; INSERT types, Backspace deletes, Esc leaves it
  page          a page with headings, text and two generated pictures
  notes         a page of text only: headings, a list and small charts
  palette       a colour chart with bars
  bars          a bar chart from half-block characters
  top           the program top itself, which shows the real load

Everything is generated here: no asset has a licence of a third party.
The pictures need Pillow. The terminal size comes from the terminal;
the cell size comes from its pixel size, or is 8x17 if it gives none.
"""

import fcntl
import math
import os
import random
import re
import select
import shutil
import signal
import struct
import sys
import termios
import tty

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ESC = "\x1b"


def rgb(color, text, bold=False):
    weight = "1;" if bold else ""
    return f"{ESC}[{weight}38;2;{color[0]};{color[1]};{color[2]}m{text}{ESC}[0m"


def sixel(image, colors=128):
    """An image as a sixel string with an adaptive palette."""
    quantized = image.convert("RGB").quantize(colors, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    palette = quantized.getpalette()[: colors * 3]
    width, height = quantized.size
    pixels = quantized.load()
    out = [f"{ESC}Pq", f'"1;1;{width};{height}']
    for index in range(len(palette) // 3):
        r, g, b = (round(v * 100 / 255) for v in palette[index * 3 : index * 3 + 3])
        out.append(f"#{index};2;{r};{g};{b}")
    data = quantized.tobytes()
    shift = bytes(range(63, 127)) + bytes(192)
    for top in range(0, height, 6):
        band = [data[y * width : (y + 1) * width] for y in range(top, min(top + 6, height))]
        for color in sorted(set().union(*band)):
            table = bytes(int(c == color) for c in range(256))
            bits = sum(int.from_bytes(row.translate(table), "big") << i for i, row in enumerate(band))
            line = bits.to_bytes(width, "big").translate(shift).decode("ascii")
            out.append(f"#{color}" + compress(line) + "$")
        out.append("-")
    out.append(f"{ESC}\\")
    return "".join(out)


def compress(line):
    return re.sub(r"(.)\1{3,}", lambda m: f"!{len(m.group(0))}{m.group(1)}", line)


def landscape(size, seed=7):
    """A sunset over layered hills."""
    width, height = size
    rng = random.Random(seed)
    image = Image.new("RGB", size)
    draw = ImageDraw.Draw(image)
    sky = [(24, 18, 62), (96, 40, 120), (232, 96, 96), (255, 190, 110)]
    horizon = int(height * 0.62)
    for y in range(horizon):
        t = y / horizon * (len(sky) - 1)
        a, b = sky[int(t)], sky[min(int(t) + 1, len(sky) - 1)]
        k = t - int(t)
        draw.line([(0, y), (width, y)], fill=tuple(round(a[i] + (b[i] - a[i]) * k) for i in range(3)))
    sun = (int(width * 0.64), int(horizon * 0.86))
    glow = Image.new("RGB", size)
    ImageDraw.Draw(glow).ellipse(
        [sun[0] - height // 4, sun[1] - height // 4, sun[0] + height // 4, sun[1] + height // 4],
        fill=(255, 150, 80),
    )
    image = Image.blend(image, Image.composite(glow, image, glow.convert("L").filter(ImageFilter.GaussianBlur(height // 9))), 0.55)
    draw = ImageDraw.Draw(image)
    radius = height // 11
    draw.ellipse([sun[0] - radius, sun[1] - radius, sun[0] + radius, sun[1] + radius], fill=(255, 236, 190))
    for _ in range(60):
        x, y = rng.randrange(width), rng.randrange(int(horizon * 0.45))
        draw.point((x, y), fill=(230, 220, 255))
    hills = [(88, 44, 110), (62, 34, 96), (40, 26, 76), (22, 18, 52)]
    for layer, color in enumerate(hills):
        base = horizon - height * 0.12 + layer * height * 0.13
        phase = [rng.uniform(0, math.tau) for _ in range(3)]
        points = [(0, height)]
        for x in range(0, width + 4, 4):
            y = base
            for octave in range(3):
                y -= math.sin(x / width * math.tau * (1.3 + octave * 1.7) + phase[octave]) * height * 0.07 / (octave + 1)
            points.append((x, y))
        points.append((width, height))
        draw.polygon(points, fill=color)
    water = int(height * 0.9)
    for y in range(water, height):
        k = (y - water) / max(height - water, 1)
        draw.line([(0, y), (width, y)], fill=(round(30 + 90 * k), round(22 + 40 * k), round(64 + 30 * k)))
    return image


def chart(size, seed=3):
    """A bar chart on a dark card."""
    width, height = size
    rng = random.Random(seed)
    image = Image.new("RGB", size, (26, 27, 38))
    draw = ImageDraw.Draw(image)
    colors = [(247, 118, 142), (255, 158, 100), (224, 175, 104), (158, 206, 106), (125, 207, 255), (187, 154, 247)]
    count = 12
    gap = width / (count * 1.5 + 0.5)
    for i in range(count):
        value = 0.25 + 0.7 * abs(math.sin(i * 0.7 + rng.random()))
        left = gap * (0.5 + i * 1.5)
        draw.rounded_rectangle(
            [left, height * (1 - value) + 6, left + gap, height - 6], radius=4, fill=colors[i % len(colors)]
        )
    return image


def cells():
    size = shutil.get_terminal_size((80, 24))
    return size.columns, size.lines


def cell():
    """The width and height of a cell in pixels."""
    columns, lines = cells()
    try:
        packed = fcntl.ioctl(sys.stdout.fileno(), termios.TIOCGWINSZ, b"\0" * 8)
        _, _, width, height = struct.unpack("HHHH", packed)
    except OSError:
        width = height = 0
    if width and height:
        return width / columns, height / lines
    return 8.0, 17.0


TOKENS = re.compile(
    r"(?P<comment>//[^\n]*)"
    r'|(?P<string>"(?:\\.|[^"\\])*")'
    r"|(?P<attribute>#!?\[[^\]\n]*\])"
    r"|(?P<number>\b\d[\d_]*(?:\.\d+)?(?:f64|u32|usize|u64|i32)?\b)"
    r"|(?P<keyword>\b(?:fn|let|mut|pub|use|impl|struct|enum|const|static|for|in|if|else|match|while|loop|return|self|Self|crate|super|mod|where|as|move|ref|trait|type|unsafe|break|continue)\b)"
    r"|(?P<type>\b[A-Z][A-Za-z0-9]*\b)"
    r"|(?P<call>\b[a-z_][a-z0-9_]*(?=\())"
    r"|(?P<macro>\b[a-z_]+!)"
)
PALETTE = {
    "comment": (86, 95, 137),
    "string": (158, 206, 106),
    "attribute": (224, 175, 104),
    "number": (255, 158, 100),
    "keyword": (187, 154, 247),
    "type": (42, 195, 222),
    "call": (122, 162, 247),
    "macro": (125, 207, 255),
}
TEXT = (192, 202, 245)


def highlight(line):
    out, last = [], 0
    for match in TOKENS.finditer(line):
        out.append(rgb(TEXT, line[last : match.start()]))
        out.append(rgb(PALETTE[match.lastgroup], match.group(0)))
        last = match.end()
    out.append(rgb(TEXT, line[last:]))
    return "".join(out)


def bar(color, text, columns):
    """A full line with a coloured background."""
    line = f" {text} ".ljust(columns)[:columns]
    return f"{ESC}[1;48;2;{color[0]};{color[1]};{color[2]};38;2;26;27;38m{line}{ESC}[0m"


def code(path):
    columns, lines = cells()
    with open(path, encoding="utf-8") as file:
        source = file.read().splitlines()
    start = next((i for i, line in enumerate(source) if line.startswith("impl ")), 0)
    marks = {0: (158, 206, 106), 1: (158, 206, 106), 2: (158, 206, 106), 9: (224, 175, 104), 15: (125, 207, 255)}
    print(bar((122, 162, 247), f"{os.path.basename(path)}  ·  rust", columns))
    shown = source[start : start + lines - 3]
    for row, line in enumerate(shown):
        mark = marks.get(row % 20)
        gutter = rgb(mark, "▎") if mark else " "
        print(gutter + rgb((86, 95, 137), f"{start + row + 1:4} ") + highlight(line[: columns - 7]))
    sys.stdout.write(bar((187, 154, 247), f"NORMAL  {start + 1}:1  utf-8", columns))


FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
FONT_PIXELS = 28
BACK = (26, 27, 38)
MODES = {"NORMAL": (187, 154, 247), "INSERT": (158, 206, 106), "COMMAND": (224, 175, 104), "SEARCH": (224, 175, 104)}


class Editor:
    """A small modal editor on a text file, driven by keys (`key`): the model of the pane `edit`."""

    def __init__(self, path):
        self.path = path
        with open(path, encoding="utf-8") as file:
            self.lines = file.read().split("\n")
        if self.lines[-1] == "":
            self.lines.pop()
        self.row = self.col = 0
        self.mode = "NORMAL"
        self.line = ""
        self.message = ""
        self.changed = False

    def key(self, ch):
        """One key: a character, `\\r` for Return, `\\x7f` for Backspace, `\\x1b` for Escape."""
        ch = "\r" if ch == "\n" else ch
        self.message = "" if self.mode in ("NORMAL", "INSERT") else self.message
        {"NORMAL": self.normal, "INSERT": self.insert, "COMMAND": self.command, "SEARCH": self.command}[self.mode](ch)

    def move(self, row, col):
        self.row = max(0, min(row, len(self.lines) - 1))
        stop = len(self.lines[self.row]) - (0 if self.mode == "INSERT" else 1)
        self.col = max(0, min(col, stop))

    def normal(self, ch):
        text = self.lines[self.row]
        if ch in ":/":
            self.mode, self.line = ("COMMAND" if ch == ":" else "SEARCH"), ""
        elif ch in "iaAo":
            self.mode = "INSERT"
            if ch == "o":
                self.lines.insert(self.row + 1, "")
                self.row, self.col = self.row + 1, 0
            else:
                self.col = {"i": self.col, "a": min(self.col + 1, len(text)), "A": len(text)}[ch]
        elif ch in "hjkl0$":
            row, col = {"h": (self.row, self.col - 1), "l": (self.row, self.col + 1), "j": (self.row + 1, self.col), "k": (self.row - 1, self.col), "0": (self.row, 0), "$": (self.row, len(text))}[ch]
            self.move(row, col)
        elif ch == "x" and text:
            self.lines[self.row] = text[: self.col] + text[self.col + 1 :]
            self.changed = True
            self.move(self.row, self.col)

    def insert(self, ch):
        text = self.lines[self.row]
        if ch == "\x1b":
            self.mode = "NORMAL"
            self.move(self.row, self.col - 1)
        elif ch == "\r":
            self.lines[self.row : self.row + 1] = [text[: self.col], text[self.col :]]
            self.row, self.col = self.row + 1, 0
            self.changed = True
        elif ch in "\x7f\x08":
            if self.col:
                self.lines[self.row] = text[: self.col - 1] + text[self.col :]
                self.col -= 1
                self.changed = True
        elif ch.isprintable():
            self.lines[self.row] = text[: self.col] + ch + text[self.col :]
            self.col += 1
            self.changed = True

    def command(self, ch):
        if ch == "\x1b":
            self.mode = "NORMAL"
        elif ch in "\x7f\x08":
            self.line = self.line[:-1]
            self.mode = self.mode if self.line else "NORMAL"
        elif ch == "\r":
            run, self.line, mode = self.line, "", self.mode
            self.mode = "NORMAL"
            self.search(run) if mode == "SEARCH" else self.execute(run)
        elif ch.isprintable():
            self.line += ch

    def search(self, text):
        """The first line below the cursor, from the top again at the end, with `text` that is no comment."""
        order = list(range(self.row + 1, len(self.lines))) + list(range(self.row + 1))
        hit = next((i for i in order if text in self.lines[i] and not self.lines[i].lstrip().startswith("#")), None)
        if hit is None:
            self.message = f"not found: {text}"
            return
        self.row, self.col = hit, len(self.lines[hit]) - len(self.lines[hit].lstrip())

    def execute(self, run):
        name, _, argument = run.strip().partition(" ")
        if name in ("w", "wq", "x"):
            self.write()
        elif name == "e" and argument:
            self.__init__(os.path.expanduser(argument.strip()))
            self.message = f'"{os.path.basename(self.path)}" {len(self.lines)}L'
        else:
            self.message = f"not an editor command: {run}"

    def write(self):
        with open(self.path, "w", encoding="utf-8") as file:
            file.write("\n".join(self.lines) + "\n")
        self.changed = False
        self.message = f'"{os.path.basename(self.path)}" {len(self.lines)}L written'

    def prompt(self):
        """The line under the picture: what is typed after `:` or `/`, else the message."""
        return {"COMMAND": ":", "SEARCH": "/"}.get(self.mode, "") + self.line if self.mode in ("COMMAND", "SEARCH") else self.message


YAML = re.compile(r"^(\s*)([A-Za-z_][\w.-]*)(:)(.*)$")


def line_colors(text):
    """The colour of each character of one line of YAML: comments muted, keys blue, strings green, numbers orange."""
    if text.lstrip().startswith("#"):
        return [PALETTE["comment"]] * len(text)
    match = YAML.match(text)
    if not match:
        return [TEXT] * len(text)
    indent, key, colon, rest = match.groups()
    colors = [TEXT] * len(indent) + [PALETTE["call"]] * len(key) + [PALETTE["comment"]] * len(colon)
    for part in re.split(r"(\'[^\']*\'|\"[^\"]*\"|\b\d+(?:\.\d+)?\b)", rest):
        color = PALETTE["string"] if part[:1] in "'\"" and part else PALETTE["number"] if re.fullmatch(r"\d+(?:\.\d+)?", part) else TEXT
        colors += [color] * len(part)
    return colors


def wrapped(text, columns):
    """`text` in pieces of at most `columns` characters, one more row for each; an empty text is one empty piece."""
    return [text[start : start + columns] for start in range(0, len(text), columns)] or [""]


def edit_rows(editor, columns):
    """The rows of the view: (line, first column, text) for each piece of each line, and the index of the row of the cursor. The cursor
    past the end of a line that fills its last row has a row of its own."""
    rows, at = [], 0
    for index, line in enumerate(editor.lines):
        pieces = wrapped(line, columns)
        if index == editor.row:
            pieces += [""] * (editor.col // columns + 1 - len(pieces))
            at = len(rows) + editor.col // columns
        rows += [(index, n * columns, piece) for n, piece in enumerate(pieces)]
    return rows, at


def edit_picture(editor, size):
    """The editor as an image of `size`: a bar with the name, the lines in large type wrapped at the edge of the pane, so that the view
    never scrolls sideways, the mode bar and the rows for the message or for what is typed after `:`."""
    width, height = size
    font = ImageFont.truetype(FONT, FONT_PIXELS)
    advance = font.getlength("m")
    line_height = round(FONT_PIXELS * 1.4)
    image = Image.new("RGB", size, BACK)
    draw = ImageDraw.Draw(image)
    columns = max(2, int(width // advance))
    prompt = wrapped(editor.prompt(), columns - 1)[-2:]
    top = line_height
    count = max(1, (height - (2 + len(prompt)) * line_height) // line_height)
    rows, at = edit_rows(editor, columns)
    first = max(0, min(at - count // 2, len(rows) - count))
    draw.rectangle([0, 0, width, line_height - 2], fill=(122, 162, 247))
    draw.text((advance, 2), f"{os.path.basename(editor.path)}  yaml{'  [+]' if editor.changed else ''}", font=font, fill=BACK)
    for n in range(first, min(first + count, len(rows))):
        index, start, piece = rows[n]
        y = top + (n - first) * line_height
        if index == editor.row:
            draw.rectangle([0, y, width, y + line_height - 2], fill=(41, 46, 66))
        for offset, (char, color) in enumerate(zip(piece, line_colors(editor.lines[index])[start:])):
            draw.text((offset * advance, y), char, font=font, fill=color)
    cursor_x = (editor.col - rows[at][1]) * advance
    cursor_y = top + (at - first) * line_height
    if editor.mode == "INSERT":
        draw.rectangle([cursor_x, cursor_y, cursor_x + 3, cursor_y + line_height - 3], fill=MODES["INSERT"])
    elif editor.mode == "NORMAL":
        draw.rectangle([cursor_x, cursor_y, cursor_x + advance, cursor_y + line_height - 3], fill=(192, 202, 245))
        draw.text((cursor_x, cursor_y + 1), (editor.lines[editor.row][editor.col : editor.col + 1] or " "), font=font, fill=BACK)
    bar_y = height - (1 + len(prompt)) * line_height
    mode = f" -- {editor.mode} -- " if editor.mode in ("INSERT", "NORMAL") else f" {editor.mode} "
    draw.rectangle([0, bar_y, width, bar_y + line_height - 2], fill=MODES[editor.mode])
    draw.text((0, bar_y + 2), f"{mode}  {editor.row + 1}:{editor.col + 1}", font=font, fill=BACK)
    for n, piece in enumerate(prompt):
        draw.text((advance, height - (len(prompt) - n) * line_height + 2), piece, font=font, fill=TEXT)
    return image


def edit(editor):
    columns, lines = cells()
    width, height = cell()
    sys.stdout.write(sixel(edit_picture(editor, (int(columns * width), int((lines - 1) * height) - 1)), 12))


def picture(seed):
    columns, lines = cells()
    width, height = cell()
    sys.stdout.write(sixel(landscape((int(columns * width), int(lines * height) - 1), seed), 200))


def mosaic(image):
    """An image of the size of the terminal in half blocks: the upper
    pixel of a cell is its foreground, the lower one its background."""
    columns, lines = cells()
    pixels = image.convert("RGB").resize((columns, lines * 2), Image.Resampling.LANCZOS).load()
    rows = []
    for line in range(lines):
        row = []
        for x in range(columns):
            top, bottom = pixels[x, line * 2], pixels[x, line * 2 + 1]
            row.append(f"{ESC}[38;2;{top[0]};{top[1]};{top[2]};48;2;{bottom[0]};{bottom[1]};{bottom[2]}m▀")
        rows.append("".join(row) + f"{ESC}[0m")
    sys.stdout.write("\r\n".join(rows))


def scene(draw, seed):
    """A picture of four times the pixels of the mosaic, so that the
    mosaic is smooth."""
    columns, lines = cells()
    return draw((columns * 4, lines * 8), seed)


def page():
    columns, _ = cells()
    width = min(columns, 72)
    cell_w, cell_h = cell()
    heading, accent, muted = (192, 202, 245), (122, 162, 247), (130, 139, 184)
    print()
    print("  " + rgb(heading, "chora", bold=True) + rgb(muted, "  ·  a compositor that gives forms a place"))
    print("  " + rgb(accent, "─" * (width - 4)))
    print()
    sys.stdout.write("  " + sixel(landscape((int((width - 4) * cell_w), int(8 * cell_h)), seed=21), 160) + "\n")
    print()
    print("  " + rgb(heading, "Windows stand in a space", bold=True))
    for line in (
        "Every window is a pane. Walk between them, turn, fly into one",
        "and work in it at 1:1. Grab a pane and it bends like a sail.",
    ):
        print("  " + rgb(TEXT, line[: width - 4]))
    print()
    sys.stdout.write("  " + sixel(chart((int((width - 4) * cell_w), int(6 * cell_h))), 32) + "\n")
    print()
    print("  " + rgb((158, 206, 106), "●") + rgb(muted, " scene  ") + rgb((224, 175, 104), "●") + rgb(muted, " plugins  ") + rgb((247, 118, 142), "●") + rgb(muted, " effects"))


def notes():
    columns, lines = cells()
    width = min(columns, 72) - 4
    heading, accent, muted = (192, 202, 245), (122, 162, 247), (130, 139, 184)
    colors = [(247, 118, 142), (255, 158, 100), (224, 175, 104), (158, 206, 106), (125, 207, 255), (187, 154, 247)]
    rng = random.Random(9)
    print()
    print("  " + rgb(heading, "chora", bold=True) + rgb(muted, "  ·  a compositor that gives forms a place"))
    print("  " + rgb(accent, "─" * width))
    print()
    print("  " + rgb(heading, "A desktop on every face", bold=True))
    for line in (
        "Each face of the cube is a screen of its own, with a",
        "taskbar and windows. Step back and the windows float.",
    ):
        print("  " + rgb(TEXT, line[:width]))
    print()
    items = [("step back", "see the whole cube"), ("turn", "go to the next face"), ("pull", "take a window into the space")]
    for color, (name, text) in zip(colors[3:], items):
        print("  " + rgb(color, "●") + " " + rgb(heading, f"{name:<10}", bold=True) + rgb(muted, text[: width - 13]))
    print()
    print("  " + rgb(heading, "frames", bold=True) + rgb(muted, "  ms, last minute"))
    for row in range(max(4, min(12, lines - 16))):
        color = colors[row % 4]
        levels = [abs(math.sin(i / 6 + row * 1.3)) * (0.55 + 0.45 * rng.random()) for i in range(width)]
        print("  " + rgb(color, "".join("▁▂▃▄▅▆▇█"[min(int(v * 8), 7)] for v in levels)))
    print()
    sys.stdout.write("  " + rgb(colors[3], "●") + rgb(muted, " scene  ") + rgb(colors[2], "●") + rgb(muted, " plugins  ") + rgb(colors[0], "●") + rgb(muted, " effects"))


def palette():
    columns, lines = cells()
    names = ["red", "orange", "yellow", "green", "cyan", "blue", "violet"]
    colors = [(247, 118, 142), (255, 158, 100), (224, 175, 104), (158, 206, 106), (125, 207, 255), (122, 162, 247), (187, 154, 247)]
    rng = random.Random(5)
    print()
    print("  " + rgb((192, 202, 245), "load", bold=True) + rgb((86, 95, 137), "  per core, last minute"))
    print()
    for row in range(min(lines - 5, 14)):
        color = colors[row % len(colors)]
        value = int((columns - 16) * (0.2 + 0.8 * rng.random()))
        print("  " + rgb((130, 139, 184), f"{names[row % len(names)]:>7} ") + rgb(color, "█" * value) + rgb((59, 66, 97), "░" * (columns - 16 - value)))


def main():
    args = sys.argv[1:]
    follow = args[:1] == ["--follow"]
    if follow:
        args = args[1:]
    if args[:1] == ["top"]:
        os.execvp("top", ["top", "-d", "2"])
    draw(args)
    if not follow:
        return
    wake, poke = os.pipe()
    os.set_blocking(poke, False)
    signal.signal(signal.SIGWINCH, lambda *_: os.write(poke, b"w"))
    fd = sys.stdin.fileno()
    keyed = os.isatty(fd)
    if keyed:
        tty.setcbreak(fd)
    while True:
        ready = select.select([wake, fd] if keyed else [wake], [], [])[0]
        again = False
        if wake in ready:
            os.read(wake, 64)
            again = True
        if fd in ready:
            again |= typed(os.read(fd, 4096).decode("utf-8", "ignore"))
        if again:
            draw(args)


EDITING = {"editor": None, "line": None}


def typed(data):
    """The keys that came in. A pane that shows `code` takes `:e PATH` and from then on is the editor; the editor takes every key. True when the picture changes."""
    if data.startswith(("\x1b[", "\x1bO")):
        return False
    changed = False
    for ch in data:
        editor = EDITING["editor"]
        line = EDITING["line"]
        if editor:
            editor.key(ch)
            changed = True
        elif line is None:
            EDITING["line"] = "" if ch == ":" else None
        elif ch == "\x1b":
            EDITING["line"] = None
        elif ch in "\r\n":
            EDITING["line"] = None
            name, _, path = line.partition(" ")
            if name == "e" and os.path.isfile(os.path.expanduser(path.strip())):
                EDITING["editor"] = Editor(os.path.expanduser(path.strip()))
                changed = True
        else:
            EDITING["line"] = line + ch
    return changed


def draw(args):
    """One picture of KIND at the size that the terminal has now."""
    sys.argv[1:] = args
    kind = sys.argv[1] if len(sys.argv) > 1 else ""
    sys.stdout.write(f"{ESC}[?2026h{ESC}[?25l{ESC}[2J{ESC}[H")
    if kind == "picture":
        picture(int(sys.argv[2]) if len(sys.argv) > 2 else 7)
    elif kind == "mosaic":
        mosaic(scene(landscape, int(sys.argv[2]) if len(sys.argv) > 2 else 7))
    elif kind == "bars":
        mosaic(scene(chart, 11))
    elif kind == "edit" and len(sys.argv) > 2:
        EDITING["editor"] = EDITING["editor"] or Editor(sys.argv[2])
        edit(EDITING["editor"])
    elif kind == "code" and len(sys.argv) > 2:
        edit(EDITING["editor"]) if EDITING["editor"] else code(sys.argv[2])
    elif kind == "page":
        page()
    elif kind == "notes":
        notes()
    elif kind == "palette":
        palette()
    else:
        sys.exit(__doc__)
    sys.stdout.write(f"{ESC}[?2026l")
    sys.stdout.flush()


if __name__ == "__main__":
    main()
