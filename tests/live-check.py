#!/usr/bin/env python3
"""Measures the running session on the real machine and prints a table.

Usage: tests/live-check.py [--frames N] [--idle SECONDS] [BIN_DIR]
  BIN_DIR   directory with choractl and chora-probe (default: target/release)
  --frames  frames of the moving window per motion (default 600)
  --idle    seconds without any input for the idle rows (default 30)

Run it in a terminal of the session, once per look, with a release build and
the hands off the mouse and the keyboard:

    cargo build --release && tests/live-check.py

The rows and their limits (interview of 12-08, D11):

  idle pictures  the frames with damage while nothing happens: at most 2 per
                 output, since a clock may turn twice
  idle processor the time of the core, the looks and the bar: under 5 percent
                 of one processor
  motion         a window draws on every frame callback while the look moves
                 the others: 99 of 100 frames come within 20 ms. At 60 Hz a
                 frame takes 16.7 ms and a missed one 33 ms
  windows        60 windows open and close: the core holds no more files and
                 no more windows than before

Exit status: 0 when every row passes, 1 when one fails, 2 when the session
does not answer.
"""

import argparse
import contextlib
import json
import os
import pathlib
import re
import socket
import struct
import subprocess
import sys
import threading
import time

IDLE_PICTURES = 2
IDLE_PERCENT = 5.0
LATE_MS = 20.0
SPARE_FILES = 4
WINDOWS = 60
STILL = 5
COLORS = ("70", "110", "150")
PARTS = ("chora", "waybar", "swaybg")


class Silent(Exception):
    """The session does not answer."""


class Session:
    """The session of the terminal: its tools, its core and its look."""

    def __init__(self, tools):
        self.tools = pathlib.Path(tools)
        self.path = os.environ.get("CHORA_SOCKET") or ""
        if not self.path:
            raise Silent("CHORA_SOCKET is not set: run this in a terminal of the chora session")
        self.core = core_pid(self.path)

    def ctl(self, *words):
        """The answer of choractl as JSON; an error of the core raises Silent.

        It has a name of its own, since the bar of a session from the package
        holds the name `choractl` with the program of the package.
        """
        command = [self.tools / "choractl", "--name", "live-check", *words]
        done = subprocess.run(command, capture_output=True, text=True)
        if done.returncode != 0:
            raise Silent(f"choractl {' '.join(words)}: {done.stderr.strip().splitlines()[-1:]}")
        return json.loads(done.stdout) if done.stdout.strip() else None

    def call(self, look, method, **params):
        return self.ctl("call", look, method, json.dumps(params))

    def look(self):
        """The look that runs on the first output: the one that has nodes in the scene."""
        for name in ("construct", "tiling", "xp", "mc"):
            if self.ctl("query", f"owner:{name}"):
                return name
        raise Silent("no look runs in this session")

    def windows(self):
        return [node["id"] for node in self.ctl("query", "app_id:chora-probe kind:surface")]

    def pictures(self):
        """The frames with damage of each output so far."""
        outputs = self.ctl("render-stats")["outputs"]
        return {name: count["damaged_frames"] for name, count in outputs.items()}

    def probe(self, *words):
        return subprocess.Popen(
            [self.tools / "chora-probe", *words],
            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)


def core_pid(path):
    """The process at the other end of the socket."""
    with socket.socket(socket.AF_UNIX) as link:
        link.connect(path)
        peer = link.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, struct.calcsize("3i"))
    return struct.unpack("3i", peer)[0]


def parts(session):
    """The processes that draw the session: the core, the looks and the bar."""
    found = {session.core}
    mark = f"CHORA_SOCKET={session.path}".encode()
    for entry in pathlib.Path("/proc").glob("[0-9]*"):
        with contextlib.suppress(OSError):
            name = (entry / "comm").read_text().strip()
            if name.startswith(PARTS) and mark in (entry / "environ").read_bytes().split(b"\0"):
                found.add(int(entry.name))
    return found


def spent(pids):
    """The processor seconds of each process that still runs, with those of its children that ended."""
    times = {}
    for pid in pids:
        with contextlib.suppress(OSError):
            fields = pathlib.Path(f"/proc/{pid}/stat").read_text().rpartition(")")[2].split()
            times[pid] = sum(map(int, fields[11:15])) / os.sysconf("SC_CLK_TCK")
    return times


def files(pid):
    return len(os.listdir(f"/proc/{pid}/fd"))


def intervals(line):
    """The p99 and the longest interval of a line of `chora-probe live`, in ms."""
    found = re.search(r"p99 ([\d.]+) ms, max ([\d.]+) ms", line)
    return (float(found[1]), float(found[2])) if found else None


def wait_until(state, seconds=20):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if state():
            return True
        time.sleep(0.05)
    return False


def idle(session, seconds):
    """The two rows of a session that nobody touches."""
    wait_until(lambda: still(session), 30)
    pids = parts(session)
    frames, times, start = session.pictures(), spent(pids), time.monotonic()
    time.sleep(seconds)
    took = time.monotonic() - start
    after = spent(pids)
    percent = 100 * sum(after[pid] - times[pid] for pid in after if pid in times) / took
    drawn = {name: count - frames.get(name, 0) for name, count in session.pictures().items()}
    most = max(drawn.values(), default=0)
    return [
        ("idle pictures", most <= IDLE_PICTURES, f"{most} in {took:.0f} s", f"at most {IDLE_PICTURES}"),
        ("idle processor", percent < IDLE_PERCENT, f"{percent:.1f} %", f"under {IDLE_PERCENT:.0f} %"),
    ]


def still(session):
    """Whether no output draws for one second."""
    before = session.pictures()
    time.sleep(1)
    return session.pictures() == before


def tiling_motions(session):
    names = ["tile", "fair", "spiral", "dwindle"]
    return {"windows change their places": lambda step: session.call(
        "tiling", "set_layout", layout=names[step % len(names)])}


def xp_motions(session):
    window = session.windows()[0]

    def lamp(step):
        session.call("xp", "restore" if step % 2 else "minimize", surface=window)
    return {"a window goes to the taskbar and back": lamp}


def mc_motions(session):
    region = next(iter(session.call("mc", "region.list")["regions"]))
    name = region["name"] if isinstance(region, dict) else region
    return {"a column goes and comes": lambda step: session.call(
        "mc", "region.toggle", region=name, shown=bool(step % 2))}


def construct_motions(session):
    pose = session.call("construct", "construct.list")["camera"]
    return {"the camera glides": lambda step: session.call(
        "construct", "camera.glide", x=pose["x"], z=pose["z"],
        yaw=pose["yaw"] + (0 if step % 2 else 8), ms=500)}


MOTIONS = {"tiling": tiling_motions, "xp": xp_motions, "mc": mc_motions, "construct": construct_motions}


def motion(session, name, move, frames):
    """The row of one motion: a window draws all the time while the look moves."""
    before, step = len(session.windows()), 0
    probe = session.probe("live", str(frames))
    wait_until(lambda: len(session.windows()) > before)
    guard = threading.Timer(frames * 0.5, probe.kill)
    guard.start()
    while probe.poll() is None:
        move(step)
        step += 1
        time.sleep(0.6)
    guard.cancel()
    found = intervals(probe.stdout.read())
    if step % 2:
        move(step)
    if found is None:
        return name, False, "no frames", f"p99 up to {LATE_MS:.0f} ms"
    return name, found[0] <= LATE_MS, f"p99 {found[0]:.1f} ms, worst {found[1]:.1f} ms", f"p99 up to {LATE_MS:.0f} ms"


def churn(session):
    """The row of many windows that open and close."""
    before, held = len(session.windows()), files(session.core)
    for _ in range(WINDOWS // 10):
        some = [session.probe("window", *COLORS) for _ in range(10)]
        shown = wait_until(lambda: len(session.windows()) >= before + 10)
        for probe in some:
            probe.terminate()
            probe.wait()
        if not shown:
            return "windows", False, "a window did not show in 20 s", "all of them"
    gone = wait_until(lambda: len(session.windows()) == before)
    wait_until(lambda: files(session.core) <= held + SPARE_FILES)
    more = files(session.core) - held
    return ("windows", gone and more <= SPARE_FILES,
            f"{WINDOWS} opened and closed, {more:+d} files", f"at most +{SPARE_FILES} files")


def table(rows):
    """The rows as text, one line each, with the verdict in front."""
    wide = max(len(row[0]) for row in rows)
    return "\n".join(
        f"{'PASS' if good else 'FAIL'}  {name:<{wide}}  {value}  (want {limit})"
        for name, good, value, limit in rows)


def main():
    parser = argparse.ArgumentParser(usage=__doc__.split("\n\n")[1])
    parser.add_argument("tools", nargs="?", default="target/release")
    parser.add_argument("--frames", type=int, default=600)
    parser.add_argument("--idle", type=float, default=30)
    given = parser.parse_args()
    try:
        session = Session(given.tools)
        look = session.look()
        build = os.readlink(f"/proc/{session.core}/exe")
        print(f"{look}, {build}: about {given.idle + 60:.0f} s, hands off, please", flush=True)
        rows = [("release build", "/debug/" not in build, build, "no debug build")]
        rows += idle(session, given.idle)
        still_windows = [session.probe("window", *COLORS) for _ in range(STILL)]
        try:
            wait_until(lambda: len(session.windows()) >= STILL and still(session), 60)
            rows += [motion(session, name, move, given.frames)
                     for name, move in MOTIONS[look](session).items()]
        finally:
            for probe in still_windows:
                probe.terminate()
                probe.wait()
        rows.append(churn(session))
    except (Silent, OSError) as why:
        print(f"live-check: {why}", file=sys.stderr)
        return 2
    print(table(rows))
    return 0 if all(row[1] for row in rows) else 1


if __name__ == "__main__":
    sys.exit(main())
