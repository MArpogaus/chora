#!/usr/bin/env python3
"""Check that the notes stay short and that the judge (JUDGE.md) is heard: a fresh verdict, no point left open for long."""
import re
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path

MAX_BYTES = {"NOW.md": 1900, "RULES.md": 9000, "PLAN.md": 9000, "VERDICT.md": 4000}
VERDICT_AGE = timedelta(hours=36)
POINT_AGE = timedelta(hours=48)
root = Path(__file__).resolve().parent.parent
now = datetime.now(timezone.utc)


def moment(text):
    """The UTC time of an ISO date or time."""
    return datetime.fromisoformat(text).replace(tzinfo=timezone.utc)


red = [f"{name} has {size} bytes, at most {most}" for name, most in MAX_BYTES.items() if (size := (root / name).stat().st_size) > most]
verdict = (root / "VERDICT.md").read_text()
given = re.search(r"^Given: (\S+)Z", verdict, re.M)
if not given or now - moment(given[1]) > VERDICT_AGE:
    red.append("the last verdict is older than 36 hours: start the judge with JUDGE.md first")
if not re.search(r"^Verdict: (ON COURSE|CORRECT|STOP)$", verdict, re.M):
    red.append("VERDICT.md has no result: ON COURSE, CORRECT or STOP")
for day, point in re.findall(r"^- \[ \] (\d{4}-\d\d-\d\d) (.*)$", verdict, re.M):
    if now - moment(day) > POINT_AGE:
        red.append(f"open since {day}: {point[:80]}")
print("\n".join(red))
sys.exit(bool(red))
