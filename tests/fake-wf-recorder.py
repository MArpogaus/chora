#!/usr/bin/env python3
"""A stand-in wf-recorder for tests/gate-screencast.sh: `fake-wf-recorder.py
[-o OUTPUT] -f FILE` records a screen of the session as wf-recorder does, with
grim and ffmpeg, five frames a second into an MP4 in fragments, so that the
file grows while it records. SIGINT or SIGTERM ends the frames and lets
ffmpeg write the end of the file, as wf-recorder does. With more than one output, as the cube of the construct
has, and no -o, wf-recorder asks which one, and ends when nobody answers; so does this one."""
import argparse
import json
import signal
import subprocess
import sys
import time

parser = argparse.ArgumentParser()
parser.add_argument("-o", dest="output")
parser.add_argument("-f", dest="file", required=True)
args = parser.parse_args()
outputs = [o["name"] for o in json.loads(subprocess.run(["choractl", "outputs"], capture_output=True, text=True, check=True).stdout)]
if args.output is None and len(outputs) > 1:
    sys.exit("Failed to select output, exiting")
if args.output not in (None, *outputs):
    sys.exit(f"Couldn't find requested output {args.output}")
stop = False


def end(*_):
    global stop
    stop = True


signal.signal(signal.SIGINT, end)
signal.signal(signal.SIGTERM, end)
grim_cmd = ["grim", "-t", "ppm", "-o", args.output or outputs[0], "-"]
ffmpeg = subprocess.Popen(
    ["ffmpeg", "-loglevel", "error", "-y", "-f", "image2pipe", "-framerate", "5",
     "-c:v", "ppm", "-i", "-", "-pix_fmt", "yuv420p", "-preset", "ultrafast",
     "-tune", "zerolatency", "-g", "5", "-movflags", "frag_keyframe+empty_moov", args.file],
    stdin=subprocess.PIPE,
)
while not stop:
    grim = subprocess.run(grim_cmd, capture_output=True)
    if grim.returncode == 0:
        try:
            ffmpeg.stdin.write(grim.stdout)
            ffmpeg.stdin.flush()
        except BrokenPipeError:
            break
    time.sleep(0.2)
try:
    ffmpeg.stdin.close()
except BrokenPipeError:
    pass
sys.exit(ffmpeg.wait())
