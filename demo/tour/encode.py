"""The arguments of ffmpeg for a film: x264, or OpenH264 where ffmpeg comes without it, as in Fedora.

A key frame each second: OpenH264 writes one for a whole film otherwise, and what it keeps of the screen before shows as a
ghost on a dark one."""

import functools
import subprocess


@functools.cache
def has_x264():
    out = subprocess.run(["ffmpeg", "-hide_banner", "-encoders"], capture_output=True, text=True, check=False).stdout
    return "libx264 " in out


def h264(preset="veryfast", crf=16):
    codec = ["-c:v", "libx264", "-preset", preset, "-crf", str(crf)] if has_x264() else ["-c:v", "libopenh264", "-b:v", "8M" if crf < 20 else "3M"]
    return [*codec, "-g", "30", "-pix_fmt", "yuv420p"]
