#!/usr/bin/env python3
"""A short film per look, cut from the chapters that `run.py` recorded in TOUR_OUT.

    film.py [LOOK...]     LOOK: xp tiling mc construct handover (default all that have a chapter)

It records nothing and has no list of its own: an act of the tour with a still is one worth seeing, so
the film is these acts, each with its words under the picture, and the full tour stays the check. An act that takes
longer than LONGEST shows its end, where the result is, and each clip rests on its last picture for HOLD frames. Writes `film-LOOK.mp4`.
"""

import os
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import assemble  # noqa: E402
from encode import h264  # noqa: E402

FPS = 30
LONGEST = 5 * FPS
SHORTEST = 2 * FPS
SLIDE = 75
FADE = 8
HOLD = 25
SIZE = (1280, 720)
STRIP = 64


def clips(rows, frames):
    """The parts of a chapter of `frames` frames that its film shows, as (first frame, frames, words); the slide is first."""
    starts = [row["abs"] for row in rows] + [frames]
    found = [(0, min(SLIDE, frames), "")]
    for row, start, end in zip(rows, starts, starts[1:]):
        if row.get("still"):
            first = max(start, end - LONGEST)
            length = min(max(end - first, SHORTEST), frames - first)
            found.append((first, length, row["description"]))
    return [clip for clip in found if clip[1] > 2 * FADE]


def graph(lengths):
    """The filters that hold the end of each clip, put it over its words and dissolve it into the next one; input 2k is a
    clip, 2k + 1 its words. `lengths` are the frames of the clips without the hold."""
    width, height = SIZE
    parts = [
        f"[{2 * k}:v]scale={width}:{height}:force_original_aspect_ratio=decrease,pad={width}:{height + STRIP}:(ow-iw)/2:0:0x1a1b26,setsar=1,fps={FPS},tpad=stop_mode=clone:stop_duration={HOLD / FPS:.4f}[p{k}];"
        f"[p{k}][{2 * k + 1}:v]overlay=0:{height}:shortest=1,settb=AVTB,format=yuv420p[c{k}]"
        for k in range(len(lengths))
    ]
    last, at = "c0", 0
    for k in range(1, len(lengths)):
        at += lengths[k - 1] + HOLD - FADE
        parts.append(f"[{last}][c{k}]xfade=transition=fade:duration={FADE / FPS:.4f}:offset={at / FPS:.4f}[x{k}]")
        last = f"x{k}"
    return ";".join(parts), last


def words(path, text):
    """The strip under the picture with the words of an act."""
    from PIL import Image, ImageDraw, ImageFont

    from slides import PLAIN

    image = Image.new("RGB", (SIZE[0], STRIP), (26, 27, 38))
    size = 24
    while ImageFont.truetype(PLAIN, size).getlength(text) > SIZE[0] - 80 and size > 12:
        size -= 1
    ImageDraw.Draw(image).text((40, STRIP // 2), text, font=ImageFont.truetype(PLAIN, size), fill=(192, 202, 245), anchor="lm")
    image.save(path)


def cut(out, look, chapters):
    """Writes the film of a look from its chapters, as (path of the film of the chapter, its rows)."""
    parts = [(path, clip) for path, rows in chapters for clip in clips(rows, round(assemble.duration(path) * FPS))]
    with tempfile.TemporaryDirectory(prefix="film-") as work:
        inputs = []
        for k, (path, (first, length, text)) in enumerate(parts):
            strip = os.path.join(work, f"{k}.png")
            words(strip, text)
            seconds = f"{length / FPS:.4f}"
            shown = f"{(length + HOLD) / FPS:.4f}"
            inputs += ["-ss", f"{first / FPS:.4f}", "-t", seconds, "-i", path, "-loop", "1", "-framerate", str(FPS), "-t", shown, "-i", strip]
        filters, last = graph([clip[1] for _, clip in parts])
        film = os.path.join(out, f"film-{look}.mp4")
        command = ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", *inputs, "-filter_complex", filters, "-map", f"[{last}]", *h264("slow", 23)]
        subprocess.run([*command, "-movflags", "+faststart", film], check=True)
    print(f"film {look}: {len(parts)} clips, {assemble.mmss(assemble.duration(film))}, {film}")


def main(argv):
    out = os.environ.get("TOUR_OUT") or os.path.join(tempfile.gettempdir(), "tour-out")
    looks = {}
    for name, mp4, rows in assemble.CHAPTERS:
        path = os.path.join(out, mp4)
        if os.path.exists(path):
            looks.setdefault(name.split()[1], []).append((path, assemble.load_rows(os.path.join(out, rows))))
    missing = [name for name in argv if name not in looks]
    if missing or not looks:
        print(f"film.py: {out} has no chapter {' '.join(missing) or 'of the tour'}: run.py records them")
        return 2
    for look in argv or looks:
        cut(out, look, looks[look])
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
