#!/usr/bin/env python3
"""A stand-in wf-recorder for tests/gate-screencast.sh: `fake-wf-recorder.py
-f FILE` records the real screen of the session as wf-recorder does, with
grim and ffmpeg, five frames a second into an MP4 in fragments, so that the
file grows while it records. SIGINT or SIGTERM ends the frames and lets
ffmpeg write the end of the file, as wf-recorder does. FAKE_WF_OUTPUT names the one output to record (a session with
virtual outputs, as the cube of the playbook has, cannot be copied whole by grim); wf-recorder asks for it with -o."""
import os
import signal
import subprocess
import sys
import time

if sys.argv[1:2] != ["-f"] or len(sys.argv) != 3:
    sys.exit("usage: fake-wf-recorder.py -f FILE")
stop = False


def end(*_):
    global stop
    stop = True


signal.signal(signal.SIGINT, end)
signal.signal(signal.SIGTERM, end)
grim_cmd = ["grim", "-t", "ppm"] + (["-o", os.environ["FAKE_WF_OUTPUT"]] if os.environ.get("FAKE_WF_OUTPUT") else []) + ["-"]
ffmpeg = subprocess.Popen(
    ["ffmpeg", "-loglevel", "error", "-y", "-f", "image2pipe", "-framerate", "5",
     "-c:v", "ppm", "-i", "-", "-pix_fmt", "yuv420p", "-preset", "ultrafast",
     "-tune", "zerolatency", "-g", "5", "-movflags", "frag_keyframe+empty_moov", sys.argv[2]],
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
