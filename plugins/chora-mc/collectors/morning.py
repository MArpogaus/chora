#!/usr/bin/env python3
"""Fill the scene `morning` of chora-mc, the front page of the day.

Panels: the lead (the one thing due today, else the next entry), the
weather of wttr.in (cached for an hour, nothing when offline), the day
from agenda.sh, the mail of notmuch (a hint without it), what the agents
of agent.set finished (nothing without them) and the reading list. All
sources are only read.

Without emacs the day comes from a plain reader of the org files: the
timestamps and the SCHEDULED and DEADLINE dates of today, as agenda.sh
gives them, but a repeating entry shows on its own date only and a range
of dates is not expanded. A Maildir or an mbox file that MC_MAIL names
takes the place of notmuch, and without notmuch ~/Maildir does.

Usage: morning.py [--print] [--agenda] [ORG_FILE...]   (agenda.sh takes the files)
  --agenda  also the entries of today for the scene `agenda`, and the next
            one for the footer, so that agenda.sh need not run beside it

Environment:
  MC_WEATHER  a place for wttr.in, for example Konstanz (default: by IP);
              off asks nobody and shows no weather
  MC_MAIL     a Maildir (a directory) or an mbox file whose unread mails
              the mail panel shows, instead of notmuch
  ORG_TODO    the TODO keywords, as in #+TODO, for files that have none
              (default: PROJ TODO NEXT WAIT | DONE KILL)
  MC_READING  the reading list, one entry per line; markdown or org
              items, done ones ([x], DONE) left out
              (default: ~/Notes/reading.md)
  CHORA_NOW   the time of the page as seconds since the epoch, read in UTC,
              as the clocks of the looks take it (default: the time now)
"""

import email.errors
import email.header
import email.utils
import json
import mailbox
import os
import re
import shutil
import subprocess
import sys
import time
import urllib.parse
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
CACHE_SECONDS = 3600
MOST_BYTES = 4000
LONGEST = 500
RAIN_CHANCE = 50  # percent
CACHE = Path(os.environ.get("XDG_CACHE_HOME", Path.home() / ".cache")) / "chora-mc"


def say(en, de):
    """Answer the words in the language of the session, by the variables that the looks read too."""
    names = (os.environ.get(name) for name in ("LC_ALL", "LC_MESSAGES", "LANG"))
    return de if re.match(r"(?i)de([_.@-]|$)", next(filter(None, names), "")) else en


def now():
    """The time of the page: that of the machine, or the one that CHORA_NOW pins."""
    pin = os.environ.get("CHORA_NOW", "").strip()
    return time.gmtime(int(pin)) if pin.isdecimal() else time.localtime()


def run(*args, timeout=30):
    """Stdout of a command, or None when it is missing or fails."""
    try:
        out = subprocess.run(args, capture_output=True, text=True, timeout=timeout, check=True)
    except (OSError, subprocess.SubprocessError):
        return None
    return out.stdout


def day(org_files):
    """Lines TIME<tab>TEXT of today from agenda.sh, else from the plain reader of the files."""
    out = run(str(HERE / "agenda.sh"), "--print", *org_files, timeout=60)
    if out:
        return json.loads(out.splitlines()[0])["lines"]
    return org_day(org_files or [Path.home() / "Notes/agenda/gtd.org"])


STAMP = re.compile(r"<(\d{4}-\d\d-\d\d)(?: [^\s>\d]+)?(?: (\d{1,2}:\d\d(?:-\d{1,2}:\d\d)?))?[^>]*>")
PLANNING = re.compile(r"\b(?:SCHEDULED|DEADLINE): *" + STAMP.pattern)


def org_keywords(text):
    """The TODO keywords of #+TODO lines of a file, else of ORG_TODO; answer (all, done)."""
    spec = re.findall(r"^#\+(?:SEQ_|TYP_)?TODO: *(.*)$", text, re.M)
    spec = " ".join(spec) or os.environ.get("ORG_TODO", "PROJ TODO NEXT WAIT | DONE KILL")
    words = [re.sub(r"\(.*\)$", "", w) for w in spec.split()]
    todo, _, done = " ".join(words).partition("|")
    return todo.split() + done.split(), done.split() or todo.split()[-1:]


def org_entries(text, today):
    """Entries (TIME, TEXT) of one org file that fall on the date today."""
    keywords, done = org_keywords(text)
    found = []
    for block in re.split(r"^(?=\*+ )", text, flags=re.M):
        head, _, body = block.partition("\n")
        match = re.match(r"\*+ +(?:([A-Z]+) +)?(.*?)(?: +:[\w@#%:]+:)? *$", head)
        if not match:
            continue
        state, title = match.groups()
        if state not in keywords:
            state, title = None, f"{state} {title}" if state else title
        if state in done:
            continue
        stamps = [m.groups() for m in PLANNING.finditer(block)]
        stamps += [m.groups() for m in STAMP.finditer(PLANNING.sub("", block))]
        found += [(when or "", title) for date, when in stamps if date == today]
    return found


def org_day(org_files):
    """Lines TIME<tab>TEXT of today from org files that are read as plain text; None when none is."""
    today = time.strftime("%Y-%m-%d", now())
    entries, read = [], False
    for name in org_files:
        try:
            text = Path(name).expanduser().read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        read = True
        entries += org_entries(text, today)
    if not read:
        return None
    timed = sorted((e for e in entries if e[0]), key=lambda e: e[0].zfill(5))
    return [f"{t}\t{x}" for t, x in timed + [e for e in entries if not e[0]]]


def split(lines):
    """Split the entries with a time, as (HH:MM, text), from the tasks."""
    timed = [line.split("\t", 1) for line in lines if not line.startswith("\t")]
    timed = [(t.split("-")[0].zfill(5), x) for t, x in timed]
    due = [line.split("\t", 1)[1] for line in lines if line.startswith("\t")]
    return timed, due


def day_lines(lines):
    """Set the day as the agenda does: each start in the margin of its entry, then the tasks."""
    if lines is None:
        hint = say(
            "Your appointments show here once they are in ~/Notes/agenda/gtd.org.",
            "Deine Termine stehen hier, sobald sie in ~/Notes/agenda/gtd.org sind.",
        )
        return [hint]
    timed, due = split(lines)
    out = [f"{t}\t{x}" for t, x in timed]
    if due:
        out += ["", say("Due today: ", "Heute fällig: ") + "; ".join(due) + "."]
    return out


def lead(lines):
    """Pick the one thing that matters: a task due today, else the next entry."""
    if lines is None:
        return say("A new day", "Ein neuer Tag"), [say("There is no calendar yet.", "Es gibt noch keinen Kalender.")]
    timed, due = split(lines)
    clock = time.strftime("%H:%M", now())
    coming = [(t, x) for t, x in timed if t >= clock]
    text = []
    if timed:
        many = say("entry", "Termin") if len(timed) == 1 else say("entries", "Termine")
        rest = say("none left", "keiner mehr offen")
        if coming:
            rest = say("the next at ", "der nächste um ") + f"{coming[0][0]}: {coming[0][1]}"
        text.append(f"{len(timed)} {many} {say('today', 'heute')}, {rest}.")
    if len(due) > 1:
        text += ["", say("Also due: ", "Auch fällig: ") + "; ".join(due[1:]) + "."]
    if due:
        return due[0], text
    if coming:
        return coming[0][1], text
    return say("A free day", "Ein freier Tag"), text or [say("Nothing in the agenda today.", "Heute steht nichts an.")]


def weather():
    """One or two sentences, from the cache when it is young enough."""
    place = os.environ.get("MC_WEATHER", "")
    if place == "off":
        return None
    cache = CACHE / say("weather.json", "weather-de.json")
    data = None
    if cache.exists() and time.time() - cache.stat().st_mtime < CACHE_SECONDS:
        data = json.loads(cache.read_text())
    if data is None:
        url = f"https://wttr.in/{urllib.parse.quote(place)}?format=j1&lang={say('en', 'de')}"
        try:
            with urllib.request.urlopen(url, timeout=8) as answer:
                data = json.load(answer)
            CACHE.mkdir(parents=True, exist_ok=True)
            cache.write_text(json.dumps(data))
        except (OSError, ValueError):
            # Offline: an old cache is better than nothing.
            data = json.loads(cache.read_text()) if cache.exists() else None
    if data is None:
        return None
    current = data["current_condition"][0]
    today = data["weather"][0]
    sky = current.get(say("weatherDesc", "lang_de")) or current["weatherDesc"]
    lines = [
        f"{sky[0]['value'].strip()}, {current['temp_C']}\u00a0°C, "
        + say("from {} to {}\u00a0°C today.", "heute {} bis {}\u00a0°C.").format(today["mintempC"], today["maxtempC"])
    ]
    hour = now().tm_hour * 100
    rain = [
        int(h["time"]) // 100
        for h in today["hourly"]
        if int(h["time"]) >= hour - 200 and int(h["chanceofrain"]) >= RAIN_CHANCE
    ]
    if rain:
        lines.append(say("Rain likely from {:02d}:00.", "Regen wahrscheinlich ab {:02d}:00.").format(rain[0]))
    return lines


def header(value):
    """A header of a mail as text, its encoded words decoded; as it stands when its charset is unknown."""
    text = email.header.Header()
    try:
        for part, charset in email.header.decode_header(value or ""):
            text.append(part, charset, errors="replace")
    except (LookupError, email.errors.HeaderParseError):
        return str(value).strip()
    return str(text).strip()


def unread_mail(path):
    """Answer the unread mails of a Maildir or an mbox file, the newest first, as (author, subject)."""
    box = mailbox.Maildir(path, create=False) if path.is_dir() else mailbox.mbox(path, create=False)
    found = []
    try:
        for message in box:
            flags = message.get_flags()
            if "S" in flags or "R" in flags:
                continue
            sent = email.utils.parsedate_tz(message["Date"] or "")
            name, address = email.utils.parseaddr(header(message["From"]))
            when = email.utils.mktime_tz(sent) if sent else 0
            found.append((when, name or address, header(message["Subject"])))
    finally:
        box.close()
    return [(who, subject) for _, who, subject in sorted(found, reverse=True)]


def mail_title(count):
    """Answer the title of the mail panel."""
    return f"Mail, {count} {say('new', 'neu')}" if count else "Mail"


def more(count):
    """Answer the line for the mails or the entries that have none."""
    return say("… and {} more.", "… und {} weitere.").format(count)


def mail_of_files(path):
    """Answer the title and the lines of the unread mail of a Maildir or an mbox file."""
    try:
        found = unread_mail(Path(path).expanduser())
    except (OSError, mailbox.Error) as err:
        return "Mail", [f"{path}: {err}."]
    lines = [f"{who}: {subject}" for who, subject in found[:6]]
    if len(found) > 6:
        lines.append(more(len(found) - 6))
    return mail_title(len(found)), lines or [say("Nothing new.", "Nichts Neues.")]


def mail():
    """Answer the title and the lines of the unread mail in the inbox."""
    files = os.environ.get("MC_MAIL")
    if not files and not shutil.which("notmuch") and (Path.home() / "Maildir").is_dir():
        files = str(Path.home() / "Maildir")
    if files:
        return mail_of_files(files)
    query = "tag:inbox and tag:unread"
    count = run("notmuch", "count", query)
    if count is None:
        return "Mail", [say("No mailbox is set up yet.", "Es ist noch kein Postfach eingerichtet.")]
    found = json.loads(run("notmuch", "search", "--format=json", "--limit=6", query) or "[]")
    n = int(count)
    lines = [f"{m['authors'].split(',')[0].split('|')[0]}: {m['subject']}" for m in found]
    if n > len(found):
        lines.append(more(n - len(found)))
    return mail_title(n), lines or [say("Nothing new.", "Nichts Neues.")]


def overnight():
    """Answer what the agents finished, by their last words; None without any."""
    out = run("choractl", "call", "mc", "agent.list", "{}", timeout=5)
    agents = json.loads(out)["agents"] if out else []
    lines = [
        f"{a['name'].capitalize()}: {a['said'] or a['task']}"
        for a in agents
        if a["state"] == "done" and (a["said"] or a["task"])
    ]
    return lines or None


def reading():
    """Up to five open entries of the reading list."""
    path = Path(os.environ.get("MC_READING", Path.home() / "Notes/reading.md"))
    if not path.exists():
        name = f"~/{path.relative_to(Path.home())}" if path.is_relative_to(Path.home()) else path
        hint = say(
            "What you want to read shows here, one line each in {}.",
            "Was du lesen willst, steht hier, je eine Zeile in {}.",
        )
        return [hint.format(name)]
    items = []
    for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
        if re.search(r"\[[xX]\]|^\*+ (DONE|KILL) ", line):
            continue
        text = re.sub(r"^(\s*[-+*]\s+(\[ \]\s+)?|\*+\s+(TODO\s+)?)", "", line).strip()
        # An org or markdown link shows its description.
        text = re.sub(r"\[\[[^]]*\]\[([^]]*)\]\]|\[([^]]*)\]\([^)]*\)", r"\1\2", text)
        if text and not text.startswith(("#", ":")):
            items.append(text)
    return items[:5] or [say("The list is empty.", "Die Liste ist leer.")]


def agenda(lines):
    """Answer the calls that fill the scene `agenda`: its entries, and the next one for the footer."""
    clock = time.strftime("%H:%M", now())
    coming = [f"{t}  {x}" for t, x in split(lines or [])[0] if t >= clock]
    shown = day_lines(None) if lines is None else lines
    return [
        ("panel.set", {"scene": "agenda", "panel": "today", "lines": shown}),
        ("content.set", {"content": "next", "lines": coming[:1]}),
    ]


def short(line):
    """Answer a line without its end when it is very long."""
    return line if len(line) <= LONGEST else f"{line[: LONGEST - 1]}…"


def fit(lines):
    """Answer the lines that a panel holds, the last one with the number of those left out.

    mc refuses a panel with more than 4 KiB.
    """
    cut = [short(line) for line in lines]
    size = 0
    for n, line in enumerate(cut):
        size += len(line.encode()) + 1
        if size > MOST_BYTES:
            return [*cut[:n], more(len(cut) - n)]
    return cut


def send(calls, show):
    """Send the calls to mc, or print their parameters."""
    for method, params in calls:
        fitting = {**params, "lines": fit(params["lines"])}
        if "title" in params:
            fitting["title"] = short(params["title"])
        text = json.dumps(fitting, ensure_ascii=False)
        if show:
            print(text)
        elif run("choractl", "call", "mc", method, text, timeout=5) is None:
            sys.exit(f"morning.py: {method} {params.get('panel', '')} failed")


def main():
    """Fill the panels, or print their parameters: the agenda first, before a source that is slow or fails."""
    args = sys.argv[1:]
    options = [a for a in args if a in ("--print", "--agenda")]
    show = "--print" in options
    lines = day([a for a in args if a not in options])
    if "--agenda" in options:
        send(agenda(lines), show)
    title, text = lead(lines)
    w = weather()
    title_of_mail, mail_lines = mail()
    done = overnight()
    panels = [
        ("lead", title, text),
        ("weather", say("Weather", "Wetter") if w else "", w or []),
        ("day", say("The day", "Der Tag"), day_lines(lines)),
        ("mail", title_of_mail, mail_lines),
        ("overnight", say("Overnight", "Über Nacht") if done else "", done or []),
        ("reading", say("To read", "Lesen"), reading()),
    ]
    send(
        [("panel.set", {"scene": "morning", "panel": p, "title": t, "lines": words}) for p, t, words in panels],
        show,
    )


if __name__ == "__main__":
    main()
