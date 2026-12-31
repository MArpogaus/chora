#!/usr/bin/env python3
"""Check that the session of every look starts what the look needs.

Usage: tests/flavor-units.py   (from any directory; exits 1 on a gap)

Each unit in flavors/ that runs on comes back however often it dies, at growing
intervals: with the limit of systemd five deaths in ten seconds would end it for
the rest of the session. Only a collector that ends by itself (oneshot) may stay
away until its next run.

Each look has a target in flavors/*/ and two sessions of the login screen,
with and without uwsm. The target wants units of its own flavor only, and
among them the look, chora-notify, the one server of notices, the assistant,
the lock before sleep (idle.sh), the question for the password of an
administrator (polkit.sh) and X11 programs: chora-flavor gives every session a DISPLAY, which nothing
serves without the last one. The collectors of chora-mc run in its session,
as its pages stay empty without them, and run as mc starts again and as the
machine wakes. The bar and the wallpaper of tiling have units, so the look
must not start its own: each would be there twice. The start of mc in README.md, which is
no session, runs chora-notify too.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LOOKS = ("construct", "mc", "tiling", "xp")
NEEDS = ("/usr/bin/chora-notify", "/usr/bin/chora-assistant", "/usr/libexec/chora/chora-xwayland")
SHARED = "ExecStart=/bin/sh /usr/share/chora/flavors/shared/"
SCRIPTS = {"idle.sh": "nothing locks before sleep", "polkit.sh": "nothing asks for the password of an administrator"}
COMES_BACK = {"StartLimitIntervalSec=0", "Restart=on-failure", "RestartSec=1", "RestartSteps=4", "RestartMaxDelaySec=10"}
COLLECTORS = ("morning.py", "system.py")


def wants(target):
    """Answer the units that a target wants, a timer with its service."""
    lines = target.read_text().splitlines()
    units = [target.parent / w for line in lines if line.startswith("Wants=") for w in line[6:].split()]
    return units + [u.with_suffix(".service") for u in units if u.suffix == ".timer"]


def programs(unit):
    """Answer the programs that a unit runs."""
    return re.findall(r"^ExecStart=-?(\S+)", unit.read_text(), re.M)


def stale(folder):
    """Answer what leaves the pages of mc with the day before, or empty.

    A timer that only counts an interval stands still while the machine sleeps; one with OnCalendar runs as it wakes.
    mc keeps no lines over a restart, so each of its starts fills the pages.
    """
    bad = []
    if not re.search(r"^OnCalendar=", (folder / "chora-mc-morning.timer").read_text(), re.M):
        bad.append("mc: the timer of the pages stands still while the machine sleeps")
    if folder / "chora-mc-morning.service" not in wants(folder / "chora-mc.service"):
        bad.append("mc: a new start of chora-mc leaves its pages empty")
    return bad


def other_idle():
    """Answer the files that start swayidle with the config file of another desktop, which it reads by itself."""
    starts = re.compile(r"^(?:ExecStart=|exec )\S*swayidle (?!.*-C /dev/null).*$", re.M)
    files = [f for f in (ROOT / "flavors").rglob("*") if f.suffix in (".service", ".sh")]
    return [f"{f.name}: swayidle also reads ~/.config/swayidle/config" for f in files if starts.search(f.read_text())]


def gaps(look):
    """Answer what the session of a look lacks."""
    target = ROOT / f"flavors/{look}/chora-{look}.target"
    if not target.is_file():
        return [f"{look} has no target"]
    units = wants(target)
    bad = [f"{look}: no unit {unit.name}" for unit in units if not unit.is_file()]
    runs = {program for unit in units if unit.is_file() for program in programs(unit)}
    needs = [f"/usr/bin/chora-{look}", *NEEDS]
    lines = {line for unit in units if unit.is_file() for line in unit.read_text().splitlines()}
    bad += [f"{look}: {gap}" for script, gap in SCRIPTS.items() if SHARED + script not in lines]
    if look == "mc":
        needs += [f"/usr/share/chora/mc/collectors/{name}" for name in COLLECTORS]
        bad += stale(target.parent)
    bad += [f"{look}: no unit runs {program}" for program in needs if program not in runs]
    if look == "tiling" and "ExecStart=/usr/bin/chora-tiling --no-companions" not in lines:
        bad.append("tiling: the bar and the wallpaper start twice")
    session = "chora" if look == "tiling" else f"chora-{look}"
    files = [ROOT / f"dist/session/{session}{kind}.desktop" for kind in ("", "-uwsm")]
    return bad + [f"{look}: no {file.name}" for file in files if not file.is_file()]


def stays_away():
    """Answer the units of all flavors that may stay away after they died."""
    units = {unit: set(unit.read_text().splitlines()) for unit in sorted(ROOT.glob("flavors/*/*.service"))}
    return [
        f"{unit.name}: may stay away after it died"
        for unit, lines in units.items()
        if "Type=oneshot" not in lines and not COMES_BACK <= lines
    ]


def main():
    """Print the gaps of all looks."""
    bad = [gap for look in LOOKS for gap in gaps(look)] + stays_away() + other_idle()
    readme = (ROOT / "README.md").read_text()
    row = re.search(r"^\| mc \|.*$", readme, re.M)
    if not row or "chora-notify & exec chora-mc" not in row.group(0):
        bad.append("README.md: the start of mc runs no chora-notify")
    print("\n".join(bad))
    print(f"{len(LOOKS)} looks, {len(bad)} gaps")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
