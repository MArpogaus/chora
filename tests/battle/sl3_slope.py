#!/usr/bin/env python3
"""mem-settle r2: per round tables of a kept core from the <id>.proc files.

usage: sl3_slope.py <SL3_DIR> <workflow> [first round of the fit, default 2]
       sl3_slope.py <SL3_DIR> cold

cold: every mark of cold.proc and the end marks of cold-w9-<n>, each with
the live heap, RssAnon, RssFile and the text and layer counts (the cold
rise split by component, sl3-runs.sh cold).

For each round keep-<wf>-<n> the end mark (after the settle): core RSS, the
live heap (heap.in_use_kb + heap.mmap_kb of render.stats held), the fds of
the core, and the held counts. The fit is the least-squares slope of the
live heap over the rounds from the first round of the fit on, with the
upper end of its two-sided 95 % confidence interval (Student t). The held
counts, without heap.*, layers.* and texts.*, are compared with those of
the first round of the fit: every key that differs in a later round is
listed.
"""
import json
import math
import os
import re
import sys

T975 = [12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228,
        2.201, 2.179, 2.160, 2.145, 2.131, 2.120, 2.110, 2.101, 2.093, 2.086]
SKIP = ("heap.", "layers.", "texts.")


def end_mark(path):
    """The core line and the held counts of the last end mark of a file."""
    core = held = None
    phase = None
    with open(path) as f:
        for line in f:
            if line.startswith("== "):
                phase = line.split()[3]
            elif phase == "end" and line.startswith("chora "):
                core = dict(re.findall(r"(\S+)=(\S+)", line))
            elif phase == "end" and line.startswith("held "):
                held = json.loads(line[5:])
    return core, held


def marks(path):
    """Every mark of a file: phase, core line, held counts."""
    out, phase, core = [], None, None
    with open(path) as f:
        for line in f:
            if line.startswith("== "):
                phase = line.split()[3]
            elif line.startswith("chora "):
                core = dict(re.findall(r"(\S+)=(\S+)", line))
            elif line.startswith("held "):
                out.append((phase, core, json.loads(line[5:])))
    return out


def cold(root):
    rows = [(p, c, h) for p, c, h in marks(f"{root}/cold.proc")]
    n = 1
    while os.path.exists(f"{root}/cold-w9-{n}.proc"):
        core, held = end_mark(f"{root}/cold-w9-{n}.proc")
        if core and held:
            rows.append((f"W9 round {n} end", core, held))
        n += 1
    print("| mark | live heap MB | step MB | RssAnon MB | RssFile MB | texts.nodes | layers.texture_kb | fds |")
    print("|---|---|---|---|---|---|---|---|")
    prev = None
    for phase, core, held in rows:
        live = (held["heap.in_use_kb"] + held["heap.mmap_kb"]) / 1024
        step = "" if prev is None else f"{live - prev:+.1f}"
        prev = live
        print(f"| {phase} | {live:.1f} | {step} | {int(core['RssAnon']) / 1024:.1f} "
              f"| {int(core['RssFile']) / 1024:.1f} | {held.get('texts.nodes')} "
              f"| {held.get('layers.texture_kb')} | {core['fds']} |")


def fit(xs, ys):
    """Slope and the upper end of its 95 % interval; None for < 3 points."""
    n = len(xs)
    if n < 3:
        return None, None
    mx, my = sum(xs) / n, sum(ys) / n
    sxx = sum((x - mx) ** 2 for x in xs)
    b = sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / sxx
    a = my - b * mx
    sse = sum((y - a - b * x) ** 2 for x, y in zip(xs, ys))
    se = math.sqrt(sse / (n - 2) / sxx)
    return b, b + T975[min(n - 2, len(T975)) - 1] * se


def main():
    root, wf = sys.argv[1], sys.argv[2]
    if wf == "cold":
        cold(root)
        return
    first = int(sys.argv[3]) if len(sys.argv) > 3 else 2
    rounds = []
    n = 1
    while os.path.exists(f"{root}/keep-{wf}-{n}.proc"):
        core, held = end_mark(f"{root}/keep-{wf}-{n}.proc")
        if core and held:
            rounds.append((n, core, held))
        n += 1
    print(f"| round | core RSS MB | live heap MB | fds | windows held | held keys off round {first} |")
    print("|---|---|---|---|---|---|")
    base = next((h for r, _, h in rounds if r == first), None)
    xs, ys = [], []
    for r, core, held in rounds:
        live = (held["heap.in_use_kb"] + held["heap.mmap_kb"]) / 1024
        off = ""
        if base is not None and r > first:
            keys = sorted(k for k in set(base) | set(held)
                          if not k.startswith(SKIP) and base.get(k) != held.get(k))
            off = " ".join(f"{k} {base.get(k)}->{held.get(k)}" for k in keys) or "none"
        print(f"| {r} | {int(core['VmRSS']) / 1024:.1f} | {live:.1f} | {core['fds']} "
              f"| {held.get('windows', '-')} | {off} |")
        if r >= first:
            xs.append(r)
            ys.append(live)
    b, up = fit(xs, ys)
    if b is None:
        print("slope: n/a (fewer than 3 rounds)")
    else:
        print(f"live heap slope rounds {first}..{xs[-1]}: {b:+.3f} MB/round, "
              f"95 % upper bound {up:+.3f} MB/round (n={len(xs)})")


main()
