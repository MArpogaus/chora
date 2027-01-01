#!/usr/bin/env python3
"""A random walk over screens in one look: what a person with a dock does in weeks, in any order.

    walk.py LOOK [--minutes 10] [--seed 1] [--out DIR]      LOOK: xp tiling mc construct
    walk.py LOOK --replay FILE [--shrink]                   FILE: a walk that `--out` holds

With real terminals open it plugs and unplugs up to three screens, scales, turns, moves and switches them off and on, restarts
the look, locks the session, also while a screen changes, and uses the keys and the pointer. A look or a program beside it stands
still for a moment, as on a machine with other work, also right at a restart, a plug, a lock or a cube that opens. The headless backend has no lid: a
screen that is switched off stands for it. The numbers of a step choose among what is there, so that a replay does the same.

Red after a step (exit 1 at the end): a program of chora ended; a window that no look or two looks own, that lost its node, that
shows on no screen or lies out of reach; a keyboard that nobody or two have, or whose text reaches another window than the one
that has it; a screen without a bar; a refused drawing, an error or a panic in the logs. A window with the keyboard on an empty
screen is no fault. Each new kind of red is replayed, shrunk to the fewest steps and written to DIR with the state of the
session. WALK_SLOW multiplies the waits, for a machine with other work. It takes long, so it is no gate.
"""

import argparse
import contextlib
import json
import os
import pathlib
import random
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import soak  # noqa: E402

import harness  # noqa: E402
import invariants  # noqa: E402

SLOW = float(os.environ.get("WALK_SLOW", "1"))
LENGTH = 50
MOST_SCREENS, MOST_WINDOWS = 3, 7
SPECS = ["1280x720", "1920x1080", "2560x1440@1.5", "800x1280", "1920x1200@2", "1024x768"]
SCALES = ["1", "1.25", "1.5", "2"]
TURNS = ["normal", "90", "180", "270", "flipped"]
ALL_SHOW = {"xp", "tiling"}
KEYS = {
    "tiling": "Super+j Super+k Alt+Tab Super+Shift+j Super+Ctrl+Return Super+Ctrl+space Super+f Super+m Super+t Super+n Super+Ctrl+n "
    "Super+Shift+space Super+Ctrl+Shift+space Super+Ctrl+j Super+Ctrl+k Super+o Super+Left Super+Right Super+Escape Super+1 Super+2 "
    "Super+3 Super+Ctrl+2 Super+Shift+1 Super+Shift+2 Super+Ctrl+Shift+2 Super+Ctrl+h Super+Shift+h F11",
    "xp": "Alt+Tab Alt+Shift+Tab Super+d Ctrl+Alt+Left Ctrl+Alt+Right Ctrl+Alt+Shift+Left Ctrl+Alt+Shift+Right F11",
    "mc": "Super+Right Super+Left Super+Home Super+o Super+Return Super+n Super+Up Super+Down XF86Back F11",
    "construct": "Tab Alt+Tab Alt+Shift+Tab Return Alt+Escape Super+c Escape Ctrl+Alt+Left Ctrl+Alt+Right Super+Shift+y Super+Alt+2 "
    "Super+Alt+4 F11",
}
WEIGHTS = {
    "plug": 9, "unplug": 8, "scale": 8, "turn": 6, "place": 6, "off": 6, "on": 6, "restart": 3, "lock": 4,
    "key": 22, "open": 7, "close": 4, "click": 6, "drag": 5, "title": 3,
    "still": 8,
}
"""How often each step comes; its method is `do_NAME`."""
NUMBERS = {"plug": 2, "scale": 2, "turn": 2, "place": 2, "lock": 2, "drag": 4, "still": 5}
"""How many numbers a step takes, one unless it stands here."""
BESIDE = ["", "restart", "plug", "unplug", "cube", "lock", "key"]
"""What happens while a program stands still: nothing, or another step."""
BROKE = (RuntimeError, OSError, ValueError, subprocess.SubprocessError)


def choose(rng):
    """One step: its name and the numbers that choose what it does."""
    name = rng.choices(list(WEIGHTS), list(WEIGHTS.values()))[0]
    return [name, *(rng.randrange(60) for _ in range(NUMBERS.get(name, 1)))]


def signature(red):
    """The kinds of a red, without the numbers and names of its windows and screens."""
    return sorted({re.sub(r"\b(s\d+|HEADLESS-\d+|VIRTUAL-\d+|\d+(\.\d+)?)\b", "#", line)[:160] for line in red})


def in_reach(rect, size):
    """Whether enough of a window lies on a screen to take hold of it."""
    x, y, w, h = rect
    return min(x + w, size[0]) - max(x, 0) >= 32 and min(y + h, size[1]) - max(y, 0) >= 16


class Walk(soak.Soak):
    """A session of one look that takes steps, each by a method that gives what it did."""

    def __init__(self, look):
        super().__init__(look, 1)
        self.dir = pathlib.Path(self.launcher.dir)
        self.argv = [f"{soak.launch.BIN}/chora-{look}", *soak.LOOKS[look]]
        self.restarts = self.dir / "restart.log"
        self.restarts.touch()
        self.read[str(self.restarts)] = 0
        self.apps, self.count, self.texts, self.off, self.extra = {}, 0, 0, set(), []
        self.chat = harness.Core(self.session.env["CHORA_SOCKET"], "walk-chat", ["assistant.chat.keyboard"])
        self.writes = False
        for _ in range(2):
            self.do_open(0)
        self.wait_until(lambda: not self.faults(), 10 * SLOW)

    def stop(self):
        for app in self.apps.values():
            app["process"].kill()
        super().stop()
        shutil.rmtree(self.dir, ignore_errors=True)

    def screens(self):
        """The screens by name; the faces of a cube are none."""
        return sorted((o for o in self.checker.session.outputs() if not o.get("virtual")), key=lambda o: o["name"])

    def right(self):
        return max(o["position"][0] + o["size"][0] for o in self.screens())

    def configure(self, name, *words):
        """Runs wlr-randr for a screen; a configuration that the core refuses is no fault."""
        done = subprocess.run(["wlr-randr", "--output", name, *words], env=self.session.env, capture_output=True, text=True, timeout=20)
        return done.returncode == 0

    def surfaces(self):
        return self.core.call("scene.query", {"selector": "kind:surface"})

    def inject(self, *events):
        self.core.call("input.inject", {"events": list(events)})

    def do_open(self, kind):
        """A terminal that writes what it is told to a file, or a window without a program in it."""
        if len(self.apps) >= MOST_WINDOWS:
            return "enough"
        self.count += 1
        name, file = f"walk-{self.count}", self.dir / f"walk-{self.count}.txt"
        argv = ["foot", "-o", "cursor.blink=no", f"--app-id={name}", f"--title={name}", "sh", "-c", f"stty -echo; exec cat >{file}"]
        if kind % 3 == 2:
            argv, file = [f"{soak.launch.BIN}/chora-probe", "window", "90", "120", "200", "--server-deco"], None
        before = {node["id"] for node in self.surfaces()}
        process = subprocess.Popen(argv, env=self.session.env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True, cwd=self.dir)

        def mine():
            new = (node for node in self.surfaces() if node["id"] not in before)
            return [node["id"] for node in new if (node.get("surface") or {}).get("app_id") in (name, "chora-probe")]

        self.wait_until(mine, 15 * SLOW)
        self.apps[name] = {"process": process, "surface": next(iter(mine()), None), "file": file}
        return name

    def do_close(self, i):
        if len(self.apps) < 2:
            return "the last"
        name = sorted(self.apps)[i % len(self.apps)]
        app = self.apps.pop(name)
        app["process"].terminate()
        app["process"].wait(10)
        self.wait_until(lambda: app["surface"] not in {node["id"] for node in self.surfaces()}, 5 * SLOW)
        return name

    def do_plug(self, i, side):
        if len(self.screens()) + len(self.off) >= MOST_SCREENS:
            return "enough"
        spec = SPECS[i % len(SPECS)] + (f"+{self.right()}+0" if side % 2 else "")
        self.session.ctl("add-output", spec)
        return spec

    def pick(self, i):
        """The name of a screen that may go; none while there is only one."""
        names = [o["name"] for o in self.screens()]
        return names[i % len(names)] if len(names) > 1 else None

    def do_unplug(self, i):
        name = self.pick(i)
        if name:
            self.session.ctl("remove-output", name)
        return name

    def do_off(self, i):
        name = self.pick(i)
        if name and self.configure(name, "--off"):
            self.off.add(name)
        return name

    def do_on(self, i):
        if not self.off:
            return "none is off"
        name = sorted(self.off)[i % len(self.off)]
        if self.configure(name, "--on", "--pos", f"{self.right()},0"):
            self.off.discard(name)
        return name

    def do_scale(self, i, scale):
        screens = self.screens()
        name, scale = screens[i % len(screens)]["name"], SCALES[scale % len(SCALES)]
        return name, scale, self.configure(name, "--scale", scale)

    def do_turn(self, i, turn):
        screens = self.screens()
        name, turn = screens[i % len(screens)]["name"], TURNS[turn % len(TURNS)]
        return name, turn, self.configure(name, "--transform", turn)

    def do_place(self, i, side):
        """Moves a screen to a side of the next one, unless a third lies there."""
        screens = self.screens()
        if len(screens) < 2:
            return "only one"
        moved, anchor = screens[i % len(screens)], screens[(i + 1) % len(screens)]
        (x, y), (w, h), (u, v) = anchor["position"], anchor["size"], moved["size"]
        px, py = [(x + w, y), (x - u, y), (x, y + h), (x, y - v)][side % 4]
        for (ox, oy), (ow, oh) in ((o["position"], o["size"]) for o in screens if o not in (moved, anchor)):
            if px < ox + ow and ox < px + u and py < oy + oh and oy < py + v:
                return "taken"
        return moved["name"], self.configure(moved["name"], "--pos", f"{px},{py}")

    def do_restart(self, how):
        """The look ends as in an update or as in a crash, and starts again; after half of the crashes only once the rest is judged."""
        name, sign = f"chora-{self.look}"[:15], signal.SIGKILL if how % 2 else signal.SIGTERM
        old = [pid for pid, program in self.first.items() if program == name]
        for pid in old:
            with contextlib.suppress(ProcessLookupError):
                os.kill(pid, sign)
        self.wait_until(lambda: not self.programs.of_chora().keys() & set(old))
        if how % 4 == 3 and "chora-xp" in self.programs.of_chora().values() and self.look != "xp":
            self.extra += self.without_the_look(old)
        with open(self.restarts, "a", encoding="utf-8") as log:
            subprocess.Popen(self.argv, env=self.session.env, stdout=log, stderr=log, start_new_session=True)
        self.wait_until(lambda: self.checker.session.state(self.look) is not None, 20 * SLOW)
        time.sleep(SLOW)
        beside = {pid: program for pid, program in self.first.items() if pid not in old}
        faces = self.programs.of_chora()
        self.first = {pid: program for pid, program in faces.items() if pid in beside or program == name}
        return sign.name

    def without_the_look(self, old):
        """What is wrong with the desktop of a face that goes on without its cube: it is flat on the screens then.

        The core keeps what a look had for 10 s after it went, so that it can come back to it.
        """
        look, first = self.look, self.first
        self.look, self.first = "xp", {pid: name for pid, name in first.items() if pid not in old}
        try:
            self.wait_until(lambda: not self.faults(), 12 * SLOW)
            return [f"without {look}: {line}" for line in self.faults()]
        finally:
            self.look, self.first = look, first

    def do_lock(self, inner, i):
        """Locks with swaylock and unlocks, with a change of the screens in between or none."""
        lock = subprocess.Popen(["/usr/bin/swaylock", "-c", "203040"], env=self.session.env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
        time.sleep(1.2 * SLOW)
        name, change = [("", None), ("plug", self.do_plug), ("unplug", self.do_unplug), ("off", self.do_off), ("on", self.do_on), ("scale", self.do_scale)][inner % 6]
        if change:
            change(*[i] * NUMBERS.get(name, 1))
        time.sleep(0.5 * SLOW)
        if lock.poll() is None:
            lock.send_signal(signal.SIGUSR1)
            lock.wait(10)
        else:
            self.extra.append(f"the lock program ended by itself: {lock.returncode}")
        self.wait_until(self.unlocked, 8 * SLOW)
        return name

    def unlocked(self):
        """Whether the core takes input again, which it refuses over a lock."""
        try:
            self.inject({"pointer_move": {"position": [5, 5]}})
        except RuntimeError:
            return False
        return True

    def do_key(self, i):
        keys = KEYS[self.look].split()
        self.inject({"shortcut": {"keys": keys[i % len(keys)]}})
        return keys[i % len(keys)]

    def do_still(self, who, after, long, beside, i):
        """A program stands still for 0.3 to 2.5 s, as on a machine with other work: on its own, or right at another step."""
        name, stood = BESIDE[beside % len(BESIDE)], []
        pause = threading.Thread(target=lambda: stood.append(self.pause(who, after / 40, 0.3 + 2.2 * long / 59)))
        pause.start()
        try:
            if name == "cube":
                self.inject({"shortcut": {"keys": "Super+c"}})
            elif name:
                getattr(self, f"do_{name}")(*[i] * NUMBERS.get(name, 1))
        finally:
            pause.join()
        return stood[0], name

    def pause(self, who, after, seconds):
        """Stops a program after a while and lets it go on: the look for an even number, another one beside the core for an odd."""
        time.sleep(after)
        there = sorted((name, pid) for pid, name in self.programs.all().items() if name.startswith("chora-") and name != "chora-probe" or name == "waybar")
        looks = [one for one in there if one[0] == f"chora-{self.look}"[:15]]
        others = [one for one in there if one not in looks]
        chosen = others if who % 2 and others or not looks else looks
        if not chosen:
            return "nobody is there"
        name, pid = chosen[who // 2 % len(chosen)]
        with contextlib.suppress(ProcessLookupError):
            os.kill(pid, signal.SIGSTOP)
            try:
                time.sleep(seconds)
            finally:
                os.kill(pid, signal.SIGCONT)
        return name, round(after, 2), round(seconds, 2)

    def spot(self, i, title):
        """A point of a window that shows, in the title bar or in the middle, as a move of the pointer; none without a window."""
        sizes = {o["name"]: o["size"] for o in self.screens()}
        shown = sorted((name, node["id"], rect) for node in self.surfaces() for name, rect in (node.get("rects") or {}).items() if name in sizes)
        if not shown:
            return None
        name, _, (x, y, w, h) = shown[i % len(shown)]
        point = [x + w * 0.4, y - 12] if title else [x + w / 2, y + h / 2]
        return {"pointer_move": {"position": [min(max(p, 2), size - 3) for p, size in zip(point, sizes[name])], "output": name}}

    def do_click(self, i):
        spot = self.spot(i, False)
        if spot:
            self.inject(spot, {"click": {"button": 272}})
        return spot

    def do_title(self, i):
        """A double click on a title bar."""
        spot = self.spot(i, True)
        if spot:
            self.inject(spot, *[{"click": {"button": 272}}] * 2)
        return spot

    def do_drag(self, i, j, right, down):
        """A window to a place on any screen: by its title bar, in tiling with Super."""
        spot, screens = self.spot(i, self.look != "tiling"), self.screens()
        if not spot:
            return None
        target = screens[j % len(screens)]
        to = [target["size"][0] * right / 60, target["size"][1] * down / 60]
        path = [{"pointer_move": {"position": [to[0] * k / 4, to[1] * k / 4], "output": target["name"]}} for k in range(1, 5)]
        drag = [spot, {"button": {"state": "pressed"}}, *path, {"button": {"state": "released"}}]
        if self.look == "tiling":
            drag = [{"key": {"key": "Super_L", "state": "pressed"}}, *drag, {"key": {"key": "Super_L", "state": "released"}}]
        self.inject(*drag)
        return spot, target["name"], to

    def snapshot(self):
        """What the invariants of the acts read, without the pictures."""
        source = self.checker.session
        source.looks = self.looks_now()
        nodes = self.core.call("scene.query", {"selector": "*"})
        surfaces = {node["id"] for node in nodes if node.get("kind") == "surface"}
        return harness.Snapshot(states=source.states(), nodes=nodes, toplevels=surfaces, colours={}, wallpaper=set(), clients=source.clients(), outputs=source.outputs())

    def faults(self):
        """What is wrong now, as lines."""
        alive = self.programs.of_chora()
        ended = [f"{name} ended" for pid, name in self.first.items() if pid not in alive]
        if ended:
            return ended
        shot = self.snapshot()
        act = harness.Act("walk", [], [], [], False)
        wrong = [f"{key}: {line}" for key in ("I1", "I3") for line in invariants.ALL[key](shot, shot, act)]
        return wrong + self.lost_windows(shot) + self.unreachable(shot) + self.bars(shot) + self.keyboard(shot) + [re.sub(r"\bs\d+", "S", line) for line in self.unseen()]

    def lost_windows(self, shot):
        wrong, nodes, names = [], shot.by_id(), {o["name"] for o in shot.outputs}
        for app in self.apps.values():
            node = nodes.get(app["surface"])
            if app["process"].poll() is not None:
                wrong.append("a program ended by itself")
            elif node is None:
                wrong.append("a window lost its node while its program runs")
            elif node.get("rects", {}).keys() - names:
                wrong.append("a window lies on a screen that went")
        return wrong

    def unreachable(self, shot):
        """The windows that a look with all of them in sight says it shows, and that a person cannot take hold of, by the title bar neither."""
        if self.look not in ALL_SHOW:
            return []
        wrong, nodes, sizes = [], shot.by_id(), {o["name"]: o["size"] for o in shot.outputs}
        for window in (shot.states[self.look] or {}).get("windows") or []:
            surface = window.get("surface")
            holds = [pair for node in (surface, f"xp-title-{surface}") for pair in (nodes.get(node, {}).get("rects") or {}).items()]
            if window.get("shown") and not any(name in sizes and in_reach(rect, sizes[name]) for name, rect in holds):
                wrong.append("a window that shows is out of reach")
        return wrong

    def bars(self, shot):
        """The screens without room for a bar, unless a window fills one. A waybar that died starts again, as its unit does it."""
        windows = (shot.states.get(self.look) or {}).get("windows") or []
        if self.look not in ALL_SHOW or any(window.get("fullscreen") for window in windows):
            return []
        if self.look == "tiling" and "waybar" not in self.programs.all().values():
            folder = f"{soak.REPO}/flavors/tiling/waybar"
            argv = ["dbus-run-session", "--", "sh", f"{folder}/waybar.sh", folder]
            subprocess.Popen(argv, env=self.session.env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
            self.wait_until(lambda: "waybar" in self.programs.all().values(), 4 * SLOW)
        screens = (o for o in shot.outputs if not o.get("virtual"))
        return ["a screen has no bar" for o in screens if o["work_area"][3] >= o["size"][1]]

    def chat_writes(self):
        """Whether the field of the chat has the keyboard, as the assistant told last."""
        for event in self.chat.drain():
            self.writes = event["data"]["on"]
        return self.writes

    def keyboard(self, shot):
        """Whether one node or window has the keyboard. The field of the chat may have it and is no node; in tiling nobody has it
        while the screen with the focus is empty."""
        focused = [node for node in shot.nodes if node.get("focused")]
        surfaces = sum(node.get("kind") == "surface" for node in focused)
        if max(surfaces, len(focused) - surfaces) > 1:
            return ["two have the keyboard"]
        windows = (shot.states.get(self.look) or {}).get("windows") or []
        if focused or self.chat_writes() or self.look == "tiling" or self.look == "xp" and not any(window.get("shown") for window in windows):
            return []
        return ["nobody has the keyboard"]

    def typed(self):
        """Types a word: it must reach the terminal that has the keyboard, and no other."""
        focused = [node["id"] for node in self.focused()]
        writers = {app["surface"]: app["file"] for app in self.apps.values() if app["file"]}
        if len(focused) != 1 or focused[0] not in writers or self.chat_writes():
            return []
        self.texts += 1
        word = f"t{self.texts}x"
        self.inject({"text": {"text": word}}, {"shortcut": {"keys": "Return"}})
        got = lambda: [surface for surface, file in writers.items() if word in file.read_text(encoding="utf-8", errors="replace")]
        self.wait_until(got, 3 * SLOW)
        return [] if got() == focused else [f"typed text reached {'another window' if got() else 'nobody'}"]

    def logged(self):
        """The refused drawings, errors and panics since the last step."""
        text = self.news()
        errors = {line.strip()[28:260] for line in text.splitlines() if " ERROR " in line or "panicked at" in line}
        return soak.gaps.refused(text) + sorted(f"log: {line}" for line in errors)

    def step(self, step):
        """Does a step; gives what it did and what is wrong once it had time to settle."""
        self.extra = []
        did = getattr(self, f"do_{step[0]}")(*step[1:])
        time.sleep(0.5 * SLOW)
        seen = []
        self.wait_until(lambda: seen.append(self.faults()) or not seen[-1], 8 * SLOW)
        return did, self.extra + (seen[-1] or self.typed()) + self.logged()

    def evidence(self, path):
        """Writes the state of the session, its programs and a picture of each screen."""
        with contextlib.suppress(*BROKE):
            states = {look: {k: v for k, v in (state or {}).items() if k != "texts"} for look, state in self.snapshot().states.items()}
            log = pathlib.Path(self.session.env["CHORA_LOG"]).read_text(encoding="utf-8", errors="replace")[-6000:]
            facts = {"outputs": self.checker.session.outputs(), "programs": sorted(self.programs.all().values()), "focused": self.focused(), "states": states, "windows": self.surfaces(), "log": log}
            path.with_suffix(".state").write_text(json.dumps(facts, indent=1))
            for screen in self.screens():
                self.session.capture(str(path.with_suffix(f".{screen['name']}.png")), screen["name"])


def play(look, steps, wanted=None, say=False):
    """Takes the steps in a new session until a wanted red, any without `wanted`; gives how many it took and the red, or None."""
    walk = Walk(look)
    try:
        for count, step in enumerate(steps, 1):
            over = False
            try:
                did, red = walk.step(step)
            except BROKE as err:
                did, over, red = None, True, [f"the session broke: {type(err).__name__}: {str(err)[:200]}"]
            if say:
                print(count, step, did, *red, flush=True)
            if red and (wanted is None or set(signature(red)) & set(wanted)):
                return count, red
            if over:
                return None
    finally:
        walk.stop()
    return None


def shrink(look, steps, wanted, minutes=8):
    """The fewest steps that still show the wanted red, as far as the time goes."""
    end, size = time.monotonic() + minutes * 60, max(1, len(steps) // 2)
    while time.monotonic() < end:
        at, less = 0, False
        while at < len(steps) and time.monotonic() < end:
            rest = steps[:at] + steps[at + size :]
            hit = play(look, rest, wanted) if rest else None
            if hit:
                steps, less = rest[: hit[0]], True
            else:
                at += size
        if size == 1 and not less:
            break
        size = max(1, size // 2)
    return steps


def wander(look, rng, out, seen):
    """One walk in a session of its own; gives its steps and its red. The state of a new kind of red goes to `out`."""
    steps, red, walk = [], [], Walk(look)
    try:
        while len(steps) < LENGTH and not red:
            steps.append(choose(rng))
            try:
                _, red = walk.step(steps[-1])
            except BROKE as err:
                red = [f"the session broke: {type(err).__name__}: {str(err)[:200]}"]
        if red and str(signature(red)) not in seen:
            walk.evidence(out / f"{look}-{len(seen) + 1}")
    finally:
        walk.stop()
    return steps, red


def replay(look, file, less):
    """Shows a saved walk again; gives the exit code."""
    told = json.loads(file.read_text())
    if less:
        told["steps"] = shrink(look, told["steps"], told["signature"])
        file.write_text(json.dumps(told))
    hit = play(look, told["steps"], told["signature"], say=True)
    print(f"RED at step {hit[0]}: {hit[1]}" if hit else "the red did not come back")
    return 1 if hit else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("look", choices=sorted(KEYS))
    parser.add_argument("--minutes", type=float, default=10)
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--out", type=pathlib.Path)
    parser.add_argument("--replay", type=pathlib.Path)
    parser.add_argument("--shrink", action="store_true")
    args = parser.parse_args()
    signal.signal(signal.SIGTERM, lambda *_: sys.exit("ended from outside"))
    if args.replay:
        return replay(args.look, args.replay, args.shrink)
    out = args.out or pathlib.Path(tempfile.mkdtemp(prefix="walk."))
    out.mkdir(parents=True, exist_ok=True)
    rng, end, total, seen = random.Random(args.seed), time.monotonic() + args.minutes * 60, 0, {}
    while time.monotonic() < end:
        steps, red = wander(args.look, rng, out, seen)
        total += len(steps)
        kind = str(signature(red))
        seen.update({kind: seen.get(kind, 0) + 1} if red else {})
        if not red or seen[kind] > 1:
            print(f"{total} steps, {f'RED again: {kind}' if red else 'ok'}", flush=True)
            continue
        hit = play(args.look, steps, signature(red))
        steps = shrink(args.look, steps[: hit[0]], signature(red)) if hit else steps
        file = out / f"{args.look}-{len(seen)}.json"
        file.write_text(json.dumps({"look": args.look, "signature": signature(red), "red": red, "replayed": bool(hit), "steps": steps}))
        print(f"{total} steps, RED {file}, {'replayed' if hit else 'not seen again'}, {len(steps)} steps:", *red, *(steps if len(steps) < 15 else []), sep="\n  ", flush=True)
    print(json.dumps({"look": args.look, "seed": args.seed, "steps": total, "red": seen}))
    return 1 if seen else 0


if __name__ == "__main__":
    sys.exit(main())
