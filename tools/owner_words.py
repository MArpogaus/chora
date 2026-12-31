#!/usr/bin/env python3
"""Print what the owner typed in the session since a date, and what they chose in dialogs, from the transcript on this machine.

Usage: owner_words.py SINCE   (ISO date or time, UTC)
The words are private: they are printed, never written to a file."""
import json
import re
import sys
from pathlib import Path

FOREIGN = re.compile(r"<task-notification>|<agent-message|<system-reminder>|^\[SYSTEM|continued from a previous conversation|^Tool loaded|^Caveat:")
ANSWERS = ("Your questions have been answered", "The user answered:")


def texts(content):
    if isinstance(content, str):
        return [content]
    out = []
    for part in content or []:
        if part.get("type") == "text":
            out.append(part["text"])
        elif part.get("type") == "tool_result":
            out += [t for t in texts(part.get("content")) if t.lstrip().startswith(ANSWERS)]
    return out


since = sys.argv[1]
seen = set()
for path in sorted(Path("/root/.claude/projects").glob("*/*.jsonl")):
    for line in path.open(encoding="utf-8", errors="replace"):
        try:
            row = json.loads(line)
        except ValueError:
            continue
        when = row.get("timestamp", "")
        if when < since:
            continue
        words = []
        if row.get("type") == "user" and not row.get("isMeta"):
            words = texts(row.get("message", {}).get("content"))
        elif row.get("type") == "attachment" and row.get("attachment", {}).get("type") == "queued_command":
            prompt = row["attachment"].get("prompt")
            words = texts(prompt)
        for text in words:
            text = text.strip()
            if text and not FOREIGN.search(text[:400]) and text not in seen:
                seen.add(text)
                print(f"{when[:16]}Z  {text}\n")
