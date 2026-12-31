#!/usr/bin/env python3
"""A second screen comes and goes in a look, and then the first one, as when the lid of a laptop closes.

    hotplug.py LOOK...      LOOK: xp tiling mc construct

After each change every window belongs to the look and lies on a screen that is there, a window with the keyboard shows, no
program of chora ended and no error is in the log. In xp, tiling and mc a window lies on the second screen before it goes, in
xp in its far corner; in xp and tiling every window shows whole all the time, in mc one page on each screen. In xp and tiling
each window is back at its place there when the screen is switched off and on, and when its monitor comes back on another
connector. The construct shows its windows on the first screen only. A window that opens with the lid closed shows. Red is
exit 1, with the state at the red step.
"""

import json
import pathlib
import signal
import subprocess
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import soak  # noqa: E402

SECOND = "2560x1440@1.5+1280+0#desk"
FIRST = "1280x720+0+0"
ALL_SHOW = {"xp", "tiling"}
TWO_SCREENS = ALL_SHOW | {"mc"}


def over_the_edge(rect, size):
    x, y, w, h = rect
    return size is not None and (min(x, y) < 0 or x + w > size[0] or y + h > size[1])


def wrong_windows(look, windows, screens):
    """The lines about windows that nobody owns, that lie on a screen that went, or that a look with every window up hides or
    lets stand over the edge. `screens` has the size of each screen by its name."""
    wrong = [f"{w['id']} belongs to nobody" for w in windows if not w.get("owner")]
    wrong += [f"{w['id']} lies on {name}, which is gone" for w in windows for name in (w.get("rects") or {}) if name not in screens]
    if look in ALL_SHOW:
        wrong += [f"{w['id']} shows on no screen" for w in windows if not w.get("rects")]
        wrong += [f"{w['id']} stands over the edge of {name}" for w in windows for name, rect in (w.get("rects") or {}).items() if over_the_edge(rect, screens.get(name))]
    return wrong


class Plugged(soak.Soak):
    """A session of one look whose screens come and go."""

    def screens(self):
        """The size of each screen by its name, in the units of the windows."""
        return {screen["name"]: screen["size"] for screen in self.checker.session.outputs()}

    def windows(self):
        return self.core.call("scene.query", {"selector": "app_id:chora-probe kind:surface"})

    def opens(self):
        """Opens a window and gives its id."""
        before = {w["id"] for w in self.windows()}
        self.session.ctl("run", f"{soak.launch.BIN}/chora-probe", "window", "90", "120", "200", "--server-deco")
        self.wait_until(lambda: {w["id"] for w in self.windows() if w.get("owner")} - before)
        new = {w["id"] for w in self.windows()} - before
        if not new:
            raise RuntimeError("no window opened")
        return new.pop()

    def goes_to_the_second(self, window, second):
        """In tiling and mc a click on that screen, where the next window opens then; in xp that is the first one, so a drag."""
        if self.look in ("tiling", "mc"):
            empty = {"pointer_move": {"position": [800, 500], "output": second}}
            self.core.call("input.inject", {"events": [empty, {"click": {"button": 272}}]})
        if self.look == "xp":
            x, y, w, _ = next(w["rects"] for w in self.windows() if w["id"] == window).popitem()[1]
            path = [{"position": [x + w / 2, y - 12]}, *({"position": [250 * k, 110 * k], "output": second} for k in range(1, 7))]
            press, *moves = [{"pointer_move": at} for at in path]
            self.core.call("input.inject", {"events": [press, {"button": {"state": "pressed"}}, *moves, {"button": {"state": "released"}}]})

    def shows_on(self, screen):
        return any(screen in (w.get("rects") or {}) for w in self.windows())

    def lies_on(self, screen):
        """The windows on a screen with their places."""
        return sorted((w["id"], w["rects"][screen]) for w in self.windows() if screen in (w.get("rects") or {}))

    def rests_on(self, screen):
        """The windows on a screen with their places, once a window that opens stands still."""
        seen = [None, None]

        def still():
            seen[:] = [seen[1], self.lies_on(screen)]
            return seen[0] == seen[1]

        self.wait_until(still)
        return seen[1]

    def is_back(self, screen, before):
        """Whether the windows of a screen lie on it again as before."""
        self.wait_until(lambda: self.lies_on(screen) == before)
        now = self.lies_on(screen)
        print(f"{'ok' if now == before else 'RED'}: {self.look}: its windows are back on it", *([before, now] if now != before else []))
        return now == before

    def shows(self, window):
        return any(w["id"] == window and w.get("rects") for w in self.windows())

    def has_wallpapers(self):
        nodes = {node["id"] for node in self.core.call("scene.query", {"selector": "*"})}
        return all(f"xp-wall-{name}" in nodes for name in self.screens())

    def plug(self, mode):
        """Connects a screen; xp and tiling put a bar on it, and a person drags nothing there before. A new window of xp waits
        behind the wallpaper of the screen, which a debug build decodes for seconds, and a release build at once."""
        self.session.ctl("add-output", mode)
        if self.look in ALL_SHOW:
            self.wait_until(lambda: all(o["work_area"][3] < o["size"][1] for o in self.checker.session.outputs()))
        if self.look == "xp":
            self.wait_until(self.has_wallpapers, 40)
        if self.look == "mc":
            self.wait_until(lambda: len(self.core.call("methods.call", {"client": "mc", "method": "scene.list"})["screens"]) == len(self.screens()))

    def unplug(self, name):
        self.session.ctl("remove-output", name)

    def switch(self, name, state):
        """Switches a screen off or on, as kanshi does with the screen of a docked laptop. It keeps its name, unlike one that
        the headless backend adds again."""
        subprocess.run(["wlr-randr", "--output", name, state], env=self.session.env, check=True, timeout=20)

    def faults(self, windows, screens):
        alive = self.programs.of_chora()
        ended = [f"{name} ended" for pid, name in self.first.items() if pid not in alive]
        return ended or wrong_windows(self.look, windows, screens) + self.unseen()

    def holds(self, step, count):
        """Whether the look has `count` windows and no fault after a step; says so. The last look decides: a window that goes
        to its screen glides over the edge, so it counts once two looks in a row find every window at one place."""
        seen = [None, None]
        faults, screens, windows = [], {}, []

        def good():
            screens.clear()
            screens.update(self.screens())
            windows[:] = self.windows()
            faults[:] = self.faults(windows, screens)
            if len(windows) != count:
                faults.append(f"{len(windows)} windows, not {count}")
            seen[:] = [seen[1], sorted((w["id"], sorted((w.get("rects") or {}).items())) for w in windows)]
            return seen[0] == seen[1] and not faults

        self.wait_until(good)
        print(f"{'RED' if faults else 'ok'}: {self.look}: {step}", *faults, sep="\n  " if faults else "", flush=True)
        if faults:
            print(f"  screens: {screens}\n  windows: {json.dumps(windows)[:1500]}")
        return not faults


def run(look):
    """The steps in one look; gives whether every one held."""
    session = Plugged(look, 1)
    try:
        held = []
        [first] = session.screens()
        window = session.opens()
        session.plug(SECOND)
        second = next(name for name in session.screens() if name != first)
        session.goes_to_the_second(window, second)
        session.opens()
        held.append(session.holds("a second screen comes", 2))
        if look in TWO_SCREENS:
            session.wait_until(lambda: session.shows_on(second))
            held.append(session.shows_on(second))
            print(f"{'ok' if held[-1] else 'RED'}: {look}: a window lies on it")
        if look in ALL_SHOW:
            before = session.rests_on(second)
            session.switch(second, "--off")
            held.append(session.holds("the second screen is switched off", 2))
            session.switch(second, "--on")
            held.append(session.holds("the second screen is switched on", 2))
            held.append(session.is_back(second, before))
        session.unplug(second)
        held.append(session.holds("the second screen goes", 2))
        session.plug(SECOND)
        held.append(session.holds("the second screen comes again", 2))
        if look in ALL_SHOW:
            held.append(session.is_back(next(name for name in session.screens() if name != first), before))
        session.unplug(first)
        held.append(session.holds("the lid closes", 2))
        new = session.opens()
        held.append(session.holds("a window opens with the lid closed", 3))
        session.wait_until(lambda: session.shows(new))
        shown = session.shows(new)
        print(f"{'ok' if shown else 'RED'}: {look}: that window shows")
        session.plug(FIRST)
        held.append(session.holds("the lid opens", 3))
        session.rest()
        left = session.broken()
        print(*([f"RED: {look}: at rest"] + left if left else [f"ok: {look}: at rest"]), sep="\n  ", flush=True)
        return all(held) and shown and not left
    finally:
        session.stop()


def main():
    looks = sys.argv[1:]
    if not looks or not set(looks) <= soak.LOOKS.keys():
        sys.exit(__doc__)
    signal.signal(signal.SIGTERM, lambda *_: sys.exit("ended from outside"))
    return 0 if all([run(look) for look in looks]) else 1


if __name__ == "__main__":
    sys.exit(main())
