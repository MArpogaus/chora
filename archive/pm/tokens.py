#!/usr/bin/env python3
"""Compute the weekly token use of the chora session (PM and every lane).

Owner 12-06: "Never guess what can be calculated!"

Usage:
  tokens.py dump [--since ISO] [--name NAME]
      One JSON line: this container's usage per UTC hour and model, read
      from ~/.claude/projects (subagents included). A lane runs this at
      handback and appends the line to usage/ledger.jsonl on
      claude/session-log (procedures.md, Lane start).
  tokens.py week
      Sums this container (the PM) and every ledger line since the week
      start, fits the tokens of one percent to the owner's READINGS and
      prints the computed weekly use. Sessions without a ledger line are
      listed as "not counted"; the estimate never fills them in.
  tokens.py --forecast
      Pace and projected use at the reset from READINGS only.

Weight: tokens count in opus equivalents by list-price ratio (MODEL_WEIGHT);
the cost of a message = input + 1.25 cache write + 0.1 cache read + 5 output
(price ratios of the API). The fit refines the percent; the ratios stay fixed.
"""

import json
import os
import socket
import sys
from collections import defaultdict
from datetime import datetime, timedelta, timezone
from pathlib import Path

UTC = timezone.utc
RESET = "2026-12-19T04:00"  # next reset, Saturday 04:00 UTC
# Owner readings (UTC, percent of the week, all models). Append each one.
READINGS = [
    ("2026-12-05T17:02", 6),
    ("2026-12-05T20:35", 9),
    ("2026-12-06T08:58", 16),
    ("2026-12-06T14:29", 16),
    ("2026-12-07T07:05", 18),
]
# Week 12-05: every lane got "weekly limit" (seven_day 429) at 12-12 00:40 UTC
# while this script counted 247.4 Mtok (it read 53.8 %: sessions.json stale
# since 12-06, running lanes have no ledger line). Counted Mtok per percent
# when no reading lies inside the week; the same blind spots, so it holds.
CAL_K = 247.4e6 / 100
MODEL_WEIGHT = {"opus": 1.0, "fable": 2.0, "sonnet": 0.6, "haiku": 0.2}
COST = (1.0, 1.25, 0.1, 5.0)  # input, cache write, cache read, output
KEYS = ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens", "output_tokens")
LEDGER = Path(__file__).resolve().parent / "usage" / "ledger.jsonl"
# get_session external_metadata.usage per session (PM writes it; list of
# {id,title,created,updated,model,usage{cost_usd,...}}). Lanes count from here
# (cost_usd, spread evenly over their life); a ledger line for a lane listed
# here is skipped, so nothing counts twice.
SESSIONS = LEDGER.parent / "sessions.json"


def ts(text):
    d = datetime.fromisoformat(text.replace("Z", "+00:00"))
    return (d if d.tzinfo else d.replace(tzinfo=UTC)).astimezone(UTC)


def week_start():
    return ts(RESET) - timedelta(days=7)


def local_hours(since):
    """{hour ISO: {model: [in, cw, cr, out]}} of this container since `since`."""
    seen, hours = set(), defaultdict(lambda: defaultdict(lambda: [0, 0, 0, 0]))
    for path in Path.home().glob(".claude/projects/**/*.jsonl"):
        for line in path.open(encoding="utf-8", errors="replace"):
            try:
                event = json.loads(line)
            except json.JSONDecodeError:
                continue
            msg = event.get("message")
            if not isinstance(msg, dict) or msg.get("role") != "assistant":
                continue
            usage, mid, stamp = msg.get("usage"), msg.get("id"), event.get("timestamp")
            if not usage or not mid or not stamp or mid in seen:
                continue
            t = ts(stamp)
            if t < since:
                continue
            seen.add(mid)
            row = hours[t.strftime("%Y-%m-%dT%H")][msg.get("model", "?")]
            for i, key in enumerate(KEYS):
                row[i] += usage.get(key) or 0
    return {h: dict(m) for h, m in sorted(hours.items())}


def weighted(model, row):
    w = next((v for k, v in MODEL_WEIGHT.items() if k in model), 1.0)
    return w * sum(c * n for c, n in zip(COST, row))


def dump(args):
    since = ts(args[args.index("--since") + 1]) if "--since" in args else week_start()
    name = args[args.index("--name") + 1] if "--name" in args else os.environ.get("CLAUDE_SESSION_ID", socket.gethostname())
    print(json.dumps({"name": name, "since": since.strftime("%Y-%m-%dT%H:%M"),
                      "dumped": datetime.now(UTC).strftime("%Y-%m-%dT%H:%M"), "hours": local_hours(since)}))


def sessions_hours(start):
    """Lanes of SESSIONS as {title: {hour: {"usd-eq": opus-eq tokens}}}.

    USD turns into opus-equivalent tokens at the PM's own ratio (its
    cost_usd over its weighted tokens), the unit local_hours counts in.
    """
    if not SESSIONS.exists():
        return {}
    rows = json.loads(SESSIONS.read_text())
    pm = next((r for r in rows if r["title"] == "PM"), None)
    if not pm:
        return {}
    u = pm["usage"]
    pm_w = weighted("opus", [u["input_tokens"], u["cache_write_tokens"], u["cache_read_tokens"], u["output_tokens"]])
    per_usd = pm_w / u["cost_usd"]
    out = {}
    for r in rows:
        cost = (r.get("usage") or {}).get("cost_usd") or 0
        if r["title"] == "PM" or not cost:
            continue
        a, b = ts(r["created"]), max(ts(r["updated"]), ts(r["created"]) + timedelta(minutes=1))
        hours, t = [], a.replace(minute=0, second=0, microsecond=0)
        while t < b:
            hours.append(t)
            t += timedelta(hours=1)
        share = cost * per_usd / len(hours)
        kept = {h.strftime("%Y-%m-%dT%H"): {"usd-eq": share} for h in hours if h >= start}
        if kept:
            out[r["title"]] = kept
    return out


def week(_args):
    start = week_start()
    sources = {"pm (this container)": local_hours(start)}
    if LEDGER.exists():
        for line in LEDGER.read_text().splitlines():
            if line.strip():
                rec = json.loads(line)
                sources[rec["name"]] = {h: m for h, m in rec["hours"].items() if ts(h + ":00") >= start}
    lane_hours = sessions_hours(start)
    for name in list(sources):
        if any(name in t for t in lane_hours):
            del sources[name]
    sources.update(lane_hours)
    per_hour = defaultdict(float)
    print(f"week from {start:%m-%d %H:%M} UTC; cost in opus-equivalent Mtok")
    for name, hours in sources.items():
        total = 0.0
        for h, models in hours.items():
            for model, row in models.items():
                v = row if model == "usd-eq" else weighted(model, row)
                per_hour[h] += v
                total += v
        print(f"  {name:40} {total / 1e6:8.2f}")
    grand = sum(per_hour.values())
    print(f"  {'total counted':40} {grand / 1e6:8.2f}")

    def upto(t):
        return sum(v for h, v in per_hour.items() if ts(h + ":00") < t)

    # Fit: percent = counted cost / K over readings whose window the ledger covers.
    pts = [(ts(t), p) for t, p in READINGS if ts(t) > start]
    pairs = [(upto(t), p) for t, p in pts if upto(t) > 0 and p > 0]
    if pairs:
        k = sum(c for c, _ in pairs) / sum(p for _, p in pairs)  # ratio of sums
        print(f"fit: {k / 1e6:.2f} Mtok per percent over {len(pairs)} readings")
        for c, p in pairs:
            print(f"  reading {p:3d} %  computed {c / k:5.1f} %")
        print(f"computed now: {grand / k:.1f} % (counts only listed sources)")
    else:
        print(f"fit: no reading this week; CAL_K {CAL_K / 1e6:.2f} Mtok per percent (12-12 limit hit)")
        print(f"computed now: {grand / CAL_K:.1f} % (counts only listed sources)")


def forecast(_args):
    pts = [(ts(t), v) for t, v in READINGS]
    now = datetime.now(UTC)
    last_t, last_v = pts[-1]
    base = next((p for p in reversed(pts[:-1]) if (last_t - p[0]).total_seconds() >= 20 * 3600), pts[0])
    days = (last_t - base[0]).total_seconds() / 86400
    pace = (last_v - base[1]) / days if days > 0 else 0.0
    reset = ts(RESET)
    left = (reset - last_t).total_seconds() / 86400
    print(f"last reading: {last_v} % at {last_t:%a %H:%M} UTC ({(now - last_t).total_seconds() / 3600:.1f} h ago)")
    print(f"pace: {pace:.1f} %/day since {base[0]:%a %H:%M} UTC")
    print(f"forecast at reset {reset:%a %H:%M} UTC: {last_v + pace * left:.0f} %")


def main():
    args = sys.argv[1:]
    cmd = {"dump": dump, "week": week, "--forecast": forecast}.get(args[0] if args else "week")
    if cmd is None:
        sys.exit(__doc__)
    cmd(args[1:])


if __name__ == "__main__":
    main()
