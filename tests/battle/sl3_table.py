#!/usr/bin/env python3
"""sim-long r3: tables from settle.csv (rows of sl3_mark in lib.sh).

usage: sl3_table.py [settle.csv]

fresh-<wf>-<n>: one fresh core per run. Verdict per run: settled core RSS
(end, after all windows closed and 30 s) at most start + 10 %.
keep-<wf>-<n>: one core for all rounds. Per round the settled RSS after each
pass; the least-squares slope of the settled RSS across the rounds is the
run-to-run rise (bar: no rise).
"""
import csv
import sys
from collections import defaultdict

path = sys.argv[1] if len(sys.argv) > 1 else "/tmp/sim-long-r3/settle.csv"
rows = defaultdict(dict)
with open(path) as f:
    for r in csv.DictReader(f):
        rows[r["id"]][r["phase"]] = r


def num(v):
    return float(v) if v not in ("", None) else None


def mb(v):
    return "n/a" if v is None else f"{v / 1024:.1f}"


def fit(xs, ys):
    n = len(xs)
    if n < 2:
        return None
    mx, my = sum(xs) / n, sum(ys) / n
    sxx = sum((x - mx) ** 2 for x in xs)
    return sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / sxx if sxx else None


print("## fresh cores (step 1)\n")
print("| run | windows at start/end | core start MB | core peak MB | core end (settled) MB | end/start | fds start/end | mc start/end MB | verdict |")
print("|---|---|---|---|---|---|---|---|---|")
ratios = defaultdict(list)
for rid in sorted(k for k in rows if k.startswith("fresh-")):
    s, e = rows[rid].get("start"), rows[rid].get("end")
    if not s or not e:
        print(f"| {rid} | missing start or end row | | | | | | | incomplete |")
        continue
    cs, ce = num(s["core_rss_kb"]), num(e["core_rss_kb"])
    ratio = ce / cs if cs and ce else None
    if ratio is not None:
        ratios[s["workflow"]].append(ratio)
    verdict = "closed" if ratio is not None and ratio <= 1.10 else "open"
    mcs = f"{mb(num(s['mc_rss_kb']))} / {mb(num(e['mc_rss_kb']))}" if s["mc_rss_kb"] else "-"
    print(f"| {rid} | {s['windows']} / {e['windows']} | {mb(cs)} | {mb(num(e['core_hwm_kb']))} | "
          f"{mb(ce)} | {ratio * 100:.1f} % | {s['core_fds']} / {e['core_fds']} | {mcs} | {verdict} |"
          if ratio is not None else f"| {rid} | | | | | | | | incomplete |")

for wf, rs in sorted(ratios.items()):
    print(f"\n{wf}: end/start over {len(rs)} runs: min {min(rs) * 100:.1f} %, "
          f"max {max(rs) * 100:.1f} %, mean {sum(rs) / len(rs) * 100:.1f} %")

print("\n## one core, rounds of W9 then W11 (step 2)\n")
print("| round | W9 start MB | W9 settled MB | W9 end/start | W11 start MB | W11 settled MB | W11 end/start | W11 mc settled MB | fds settled |")
print("|---|---|---|---|---|---|---|---|---|")
series = {"keep-w9": ([], []), "keep-w11": ([], [])}
for n in range(1, 100):
    cells = []
    any_row = False
    for wf in ("w9", "w11"):
        rid = f"keep-{wf}-{n}"
        s, e = rows.get(rid, {}).get("start"), rows.get(rid, {}).get("end")
        if s and e:
            any_row = True
            cs, ce = num(s["core_rss_kb"]), num(e["core_rss_kb"])
            series[f"keep-{wf}"][0].append(n)
            series[f"keep-{wf}"][1].append(ce)
            cells += [mb(cs), mb(ce), f"{ce / cs * 100:.1f} %"]
            if wf == "w11":
                cells += [mb(num(e["mc_rss_kb"]))]
            if wf == "w9":
                cells_fd = e["core_fds"]
        else:
            cells += ["-", "-", "-"] + (["-"] if wf == "w11" else [])
    if any_row:
        print(f"| {n} | {cells[0]} | {cells[1]} | {cells[2]} | {cells[3]} | {cells[4]} | {cells[5]} | {cells[6]} | {cells_fd} |")

print()
for key, (xs, ys) in series.items():
    slope = fit(xs, ys)
    if slope is None or not ys:
        print(f"{key}: not enough rounds for a fit")
        continue
    first = ys[0]
    print(f"{key} settled RSS: linear fit over {len(xs)} rounds: {slope / 1024:+.2f} MB/round "
          f"({slope / first * 100:+.1f} % of round 1 per round), round 1 {mb(first)} MB, last {mb(ys[-1])} MB")
