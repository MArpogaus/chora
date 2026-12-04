#!/usr/bin/env python3
"""todo.py: the PM's GTD list (owner 12-04 13:07: plan, delegate, self-optimize).

todo.md lines: `- [MM-DD ]HH:MMZ what | who | reminder`.
  Next: the PM's own steps; Waiting: delegated (who = lane or session); Scheduled: timed checks;
  Self-optimize: process changes with a due time. Inbox lines need no time; Done is pruned daily.
Checks (run by check_log.py on every session-log commit): each line outside Inbox and Done has a
due time and a who; Waiting and Scheduled name a reminder (a trig_ id, "runner", "report", "hook");
nothing is more than OVERDUE minutes past its due time. Usage: todo.py [check|due|show].
"""
import re
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path

OVERDUE = 60
LINE = re.compile(r"^- (?:(\d\d)-(\d\d) )?(\d\d):(\d\d)Z (.+)$")
TIMED = ("Next", "Waiting", "Scheduled", "Self-optimize")
REMINDED = ("Waiting", "Scheduled")


def sections(text):
    current = None
    for line in text.splitlines():
        if line.startswith("## "):
            current = line[3:].split(" (")[0].strip()
        elif line.startswith("- ") and current:
            yield current, line


def due(match, now):
    month, day, hour, minute = match.group(1), match.group(2), int(match.group(3)), int(match.group(4))
    month = int(month) if month else now.month
    day = int(day) if day else now.day
    return datetime(now.year, month, day, hour, minute, tzinfo=timezone.utc)


def check(text, now):
    for section, line in sections(text):
        if section not in TIMED:
            continue
        match = LINE.match(line)
        if not match:
            yield f"todo.md: {section} line without a due time: {line[:80]}"
            continue
        fields = [f.strip() for f in match.group(5).split("|")]
        if len(fields) < 2 or not fields[1]:
            yield f"todo.md: {section} line without a who: {line[:80]}"
        if section in REMINDED and (len(fields) < 3 or not fields[2]):
            yield f"todo.md: {section} line without a reminder: {line[:80]}"
        late = (now - due(match, now)) / timedelta(minutes=1)
        if late > OVERDUE:
            yield f"todo.md: overdue {int(late)} min ({section}): {line[:80]}"


def due_now(text, now):
    for section, line in sections(text):
        match = LINE.match(line)
        if section in TIMED and match and due(match, now) <= now:
            yield f"{section}: {line[2:]}"


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "check"
    path = Path(sys.argv[2]) if len(sys.argv) > 2 else Path(__file__).resolve().parent.parent / "todo.md"
    text = path.read_text() if path.exists() else ""
    now = datetime.now(timezone.utc)
    if mode == "check":
        problems = list(check(text, now))
        print("\n".join(problems) or "todo: ok")
        return 1 if problems else 0
    if mode == "due":
        print("\n".join(due_now(text, now)) or "todo: nothing due")
        return 0
    print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
