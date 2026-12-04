#!/usr/bin/env python3
"""Rewrite the sessions rows of status/index.html from the state.md Lanes table.

Row: [lane, brief title (after the first colon), model, start HH:MM UTC, state].
Start time: "started HH:MM" in the note, else the newest commit that added the brief. State: a note in
status/notes.txt ("<brief> | <state>"), else "running".
Usage: tools/status_rows.py  (then commit and publish the status page)
"""
import json
import pathlib
import re
import subprocess

ROOT = pathlib.Path(__file__).resolve().parent.parent
state = (ROOT / "state.md").read_text()
lanes = state.split("## Lanes", 1)[1].split("\n## ", 1)[0]
notes = {}
nf = ROOT / "status/notes.txt"
if nf.exists():
    for line in nf.read_text().splitlines():
        if "|" in line:
            k, v = line.split("|", 1)
            notes[k.strip()] = v.strip()
rows = []
for line in lanes.splitlines():
    cells = [c.strip() for c in line.strip().strip("|").split("|")]
    if len(cells) != 3 or not cells[0].endswith(".md") and ".md " not in cells[0]:
        continue
    brief = cells[0].split()[0]
    path = ROOT / "briefs" / brief
    title = brief[:-3]
    if path.exists():
        head = path.read_text().splitlines()[0].lstrip("# ")
        title = head.split(":", 1)[1].strip() if ":" in head else head
    since = subprocess.run(
        ["git", "log", "--diff-filter=A", "--format=%cd", "--date=format-local:%H:%M", "--", f"briefs/{brief}"],
        cwd=ROOT, capture_output=True, text=True, env={"TZ": "UTC", "PATH": "/usr/bin:/bin"},
    ).stdout.split()
    model = cells[1].split(",")[0]
    m = re.search(r"started (\d\d:\d\d)", notes.get(brief, ""))
    if m:
        since = [m.group(1)]
    rows.append([brief[:-3], title, model, since[0] if since else "", notes.get(brief, "running")])
html = ROOT / "status/index.html"
text = html.read_text()
body = "".join("    " + json.dumps(r, ensure_ascii=False) + ",\n" for r in rows)
new, n = re.subn(r"(  sessions: \[\n).*?(  \],\n)", lambda m: m.group(1) + body + m.group(2), text, count=1, flags=re.S)
if n != 1:
    raise SystemExit("sessions block not found")
html.write_text(new)
print(f"{len(rows)} session rows")
