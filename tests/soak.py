#!/usr/bin/env python3
"""A long run of one look: random acts of a person, to find what ends, grows or stays.

    soak.py LOOK [--minutes 10] [--seed 1]      LOOK: xp tiling mc construct

The acts come from the look itself: every binding that `settings.get` tells, plain keys that type nothing (arrows,
Tab, Return, Escape), clicks, drags and the wheel anywhere, windows that open and close. Programs that would lock,
end or change the machine are stand-ins, and HOME is a new folder. After each ROUND acts the run comes to rest: it closes
what is open and ends the programs that it started. Then it measures the memory and the files of each program of chora.

Red (exit 1): a program of chora ended; the core or a look logged an error or a panic; the core refused a drawing; a window, a menu or a dialog that
stays at rest; a window that has the keyboard and shows on no screen; an invariant of tests/acts that breaks at rest;
memory that grows by more than GROWTH_KB for each thousand acts, or files by more than one for each round. A red prints
the seed and the last acts. The memory of the core moves up and down by 10 MB and more, so each growth comes with its
error; a run whose error is too large to tell a leak from that is no pass either (exit 2): it needs more minutes, about 45.
The core tells what it holds (`render.stats`): what grows of that is named, and its memory in use without the textures of
the picture, which come and go with what is in view, decides where the resident memory cannot tell. Acts also build: a room
with more cylinders, or a cube left open, holds more. Where the count of the nodes grows, the run cannot judge the memory of
the core; `heaptrack` tells then which place holds it.
At the end nobody touches the session for REST_SECONDS: a program that grows by more than REST_KB in that time is red.
"""

import argparse
import atexit
import contextlib
import json
import math
import os
import pathlib
import random
import shutil
import signal
import statistics
import sys
import tempfile
import time

REPO = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO / "demo" / "tour"))
sys.path.insert(0, str(REPO / "tests" / "acts"))
HOME = os.environ["DEMO_HOME"] = tempfile.mkdtemp(prefix="soak-home.")
atexit.register(shutil.rmtree, HOME, ignore_errors=True)

import gaps  # noqa: E402
import launch  # noqa: E402
import tour  # noqa: E402

ROUND = 60
GROWTH_KB = 4096
REST_SECONDS = 90
REST_KB = 2048
WARM_ROUNDS = 3
SIZE = (launch.WIDTH, launch.HEIGHT)
HOME_KEYS = {"mc": ["Super+Home"]}
PLAIN = ["Escape", "Up", "Down", "Left", "Right", "Tab", "Return"]
STANDINS = ["loginctl", "systemctl", "swaylock", "xdg-open", "thunar", "nautilus", "pcmanfm", "libreoffice", "soffice", "wf-recorder"]
KEPT = {"dbus-daemon", "dbus-run-session", "Xwayland", "python3", "sh", "bash", "waybar", "swaybg", "tail"}
LOOKS = {
    "xp": ["--theme", f"{REPO}/flavors/xp/theme"],
    "tiling": [],
    "mc": ["--manage-windows"],
    "construct": [],
}


def bindings(settings):
    """Each key and pointer binding of a look, with its modifier in it."""
    modifier = settings.get("modifier") or "Super"
    return sorted(keys.replace("MOD", modifier) for keys, action in (settings.get("bindings") or {}).items() if action is not None)


def next_act(rng, keys, windows):
    """One act as (words, events); `windows` is the count of the windows that the run opened."""
    x, y = rng.randrange(SIZE[0]), rng.randrange(SIZE[1])
    kind = rng.choices(["key", "plain", "click", "drag", "wheel", "open", "close"], [30, 16, 24, 10, 6, 9 if windows < 6 else 0, 5 if windows else 0])[0]
    if kind == "key":
        binding = rng.choice(keys)
        if "BTN_" not in binding and "wheel" not in binding.lower() and "scroll" not in binding.lower():
            return f"key {binding}", [{"shortcut": {"keys": binding}}]
        kind = "click"
    if kind == "plain":
        name = rng.choice(PLAIN)
        return f"key {name}", [{"shortcut": {"keys": name}}]
    if kind == "drag":
        u, v = rng.randrange(SIZE[0]), rng.randrange(SIZE[1])
        steps = [{"pointer_move": {"position": [x + (u - x) * k / 6, y + (v - y) * k / 6]}} for k in range(1, 7)]
        return f"drag {x},{y} to {u},{v}", [{"pointer_move": {"position": [x, y]}}, {"button": {"state": "pressed"}}, *steps, {"button": {"state": "released"}}]
    if kind == "wheel":
        return f"wheel at {x},{y}", [{"pointer_move": {"position": [x, y]}}, {"scroll": {"dy": rng.choice([-60, 60])}}]
    if kind in ("open", "close"):
        return kind, []
    button = rng.choices([272, 273], [4, 1])[0]
    return f"click {x},{y}" + (" right" if button == 273 else ""), [{"pointer_move": {"position": [x, y]}}, {"click": {"button": button}}]


def growth(samples, acts_a_round=ROUND):
    """The growth of a series for each thousand acts and its error (one standard deviation): the step from the median of the first
    third of the rounds to that of the last third, so that one bounded jump of the heap counts little."""
    kept = samples[WARM_ROUNDS:]
    third = len(kept) // 3
    if third < 2:
        return 0.0, math.inf
    first, last = kept[:third], kept[-third:]
    acts = (len(kept) - third) * acts_a_round / 1000
    error = 1.25 * math.sqrt((statistics.variance(first) + statistics.variance(last)) / third)
    return (statistics.median(last) - statistics.median(first)) / acts, error / acts


def in_use(held):
    """The memory in kB that the core uses and that is no texture of a layer, from its own count."""
    return held["heap.in_use_kb"] + held["heap.mmap_kb"] - held["layers.texture_kb"]


def builds(counts):
    """Whether the scene of the core surely has more nodes with each round: what it holds is content then."""
    per_1000, error = growth([held["scene.nodes"] for held in counts])
    return per_1000 > max(1, 2 * error)


def growing(counts):
    """The counts of the core that surely grow, as lines: `counts` has one dictionary for each round."""
    lines = []
    for name in sorted(set.intersection(*map(set, counts))) if counts else []:
        series = [held[name] for held in counts]
        per_1000, error = growth(series)
        if per_1000 > max(1, 2 * error):
            lines.append(f"{name}: {series[0]} -> {series[-1]}, {per_1000:+.0f} for each 1000 acts (error {error:.0f})")
    return lines


def unseen_window(focused, shown):
    """The line about a window that has the keyboard, with no node before it, and is not among the nodes shown."""
    if len(focused) != 1 or focused[0].get("kind") != "surface" or focused[0]["id"] in shown:
        return []
    return [f"the window {focused[0]['id']} has the keyboard and shows on no screen"]


def lost_keys(look, holder, focused):
    """The line about a look that says it has the keyboard while the core gives the keys to nothing of it."""
    if holder != look or any(node.get("owner") == look for node in focused):
        return []
    return [f"{look} says that it has the keyboard, and the core gives the keys to {[node['id'] for node in focused] or 'nobody'}"]


def grown_at_rest(name, samples):
    """The line about a program whose memory grows while nobody touches the session; a heap that settles may jump
    once, so each half of the time has to add its part."""
    half = len(samples) // 2
    steps = [samples[half] - samples[0], samples[-1] - samples[half]]
    if min(steps) <= REST_KB / 2:
        return []
    return [f"the memory of {name} grows at rest: {sum(steps)} kB in {REST_SECONDS} s"]


def grows(per_1000, error):
    """Whether a growth is above the bound: True, False, or None when the error is too large to tell."""
    if per_1000 - 2 * error > GROWTH_KB:
        return True
    return False if per_1000 + 2 * error <= GROWTH_KB else None


class Programs:
    """The processes of a session, by the runtime folder in their environment."""

    def __init__(self, runtime):
        self.mark = f"XDG_RUNTIME_DIR={runtime}".encode()

    def all(self):
        found = {}
        for entry in pathlib.Path("/proc").iterdir():
            if entry.name.isdigit():
                try:
                    if self.mark in (entry / "environ").read_bytes().split(b"\0"):
                        found[int(entry.name)] = (entry / "comm").read_text().strip()
                except OSError:
                    continue
        return found

    def of_chora(self):
        return {pid: name for pid, name in self.all().items() if name.startswith("chora") and name not in ("chora-probe", "choractl")}

    def end_others(self):
        for pid, name in self.all().items():
            if name not in KEPT and pid not in self.of_chora():
                try:
                    os.kill(pid, signal.SIGTERM)
                except OSError:
                    continue


def measure(pid):
    """The resident memory in kB and the open files of a process."""
    try:
        status = pathlib.Path(f"/proc/{pid}/status").read_text()
        kb = next(int(line.split()[1]) for line in status.splitlines() if line.startswith("VmRSS:"))
        return kb, len(os.listdir(f"/proc/{pid}/fd"))
    except (OSError, StopIteration):
        return None


class Soak:
    def __init__(self, look, seed):
        self.look = look
        self.rng = random.Random(seed)
        self.launcher = launch.Launcher(f"soak-{look}")
        stub = pathlib.Path(self.launcher.dir) / "stub"
        stub.mkdir(exist_ok=True)
        for name in STANDINS:
            (stub / name).write_text("#!/bin/sh\nexit 0\n")
            (stub / name).chmod(0o755)
        argv = [f"{launch.BIN}/chora-{look}", *LOOKS[look]]
        env = self.launcher.start(argv, flavor=look, companions=[[f"{launch.BIN}/chora-notify"], [f"{launch.BIN}/chora-assistant"]])
        self.session = tour.Session(env, self.launcher.pids, launch.BIN)
        time.sleep(6)
        self.checker = tour.checker_for(self.session, [look], self.launcher.dir)
        self.core = self.checker.session.core
        self.programs = Programs(env["XDG_RUNTIME_DIR"])
        self.first = self.programs.of_chora()
        self.keys = bindings(self.session.call(look, "settings.get"))
        log = f"{self.launcher.dir}/chora.log"
        self.read = {log: 0, launch.beside(log): 0}
        self.acts = []
        self.picture = None
        self.probes = []
        self.series = {pid: [] for pid in self.first}
        self.held = []
        self.red = []
        self.open = []

    def stop(self):
        """Ends the session, and what a program of it left behind, as a message bus that it started."""
        self.programs.end_others()
        self.launcher.stop()
        for pid in self.programs.all():
            with contextlib.suppress(ProcessLookupError):
                os.kill(pid, signal.SIGKILL)

    def do(self):
        words, events = next_act(self.rng, self.keys, len(self.probes))
        self.acts.append(words)
        if words == "open":
            hue = str(self.rng.randrange(256))
            answer = self.session.ctl("run", f"{launch.BIN}/chora-probe", "window", hue, "120", "200", check=False)
            self.probes += launch.started_pids(answer)
        elif words == "close":
            try:
                os.kill(self.probes.pop(self.rng.randrange(len(self.probes))), signal.SIGTERM)
            except OSError:
                pass
        else:
            self.core.call("input.inject", {"events": events})
        time.sleep(self.rng.choice([0.02, 0.08, 0.2, 0.5]))

    def rest(self):
        """Ends the programs of the round and closes what is open, as a person does: five times Escape, and again while a
        dialog is open, for many may lie on each other. Then the chat with its button: it stays when a click beside it took the
        keyboard. Escape may turn a page of mc back to one that starts its program again, so the programs end twice."""
        self.end_programs()
        for more in range(10):
            if more < 5 or self.left():
                self.press("Escape")
        self.close_chat()
        for keys in HOME_KEYS.get(self.look, []):
            self.press(keys)
        self.end_programs()
        self.session.dismiss_notices()
        self.wait_until(lambda: not self.left() and not self.state().get("busy"))

    def press(self, keys):
        self.core.call("input.inject", {"events": [{"shortcut": {"keys": keys}}]})
        time.sleep(0.4)

    def close_chat(self):
        boxes = [box for screen in self.core.call("scene.boxes", {}).values() for box in screen["boxes"]]
        for x, y, w, h in [box["rect"] for box in boxes if str(box.get("node")).endswith("chat-close")][:1]:
            press = [{"pointer_move": {"position": [x + w / 2, y + h / 2]}}, {"click": {"button": 272}}]
            self.core.call("input.inject", {"events": press})
            self.wait_until(lambda: not self.core.call("scene.query", {"selector": "id:hud-chat"}))

    def end_programs(self):
        self.programs.end_others()
        self.probes = []
        self.wait_until(lambda: not self.state().get("windows"))

    @staticmethod
    def wait_until(done, seconds=8):
        end = time.monotonic() + seconds
        while time.monotonic() < end and not done():
            time.sleep(0.3)

    def state(self):
        """What the look tells of itself; a busy look answers late on a slow machine, and one that never does is a fault."""
        told = []
        self.wait_until(lambda: told.append(self.checker.session.state(self.look)) or told[-1] is not None, 30)
        if told[-1] is None:
            raise RuntimeError(f"{self.look} does not answer state.get")
        return told[-1]

    def left(self):
        state = self.state()
        chat = ["open: the chat"] if self.core.call("scene.query", {"selector": "id:hud-chat"}) else []
        return chat + [f"open: {o.get('id')}" for o in state.get("open") or []] + [f"window: {json.dumps(w)}" for w in state.get("windows") or []]

    def looks_now(self):
        """The look of the run first, then those that joined it, as the desktop in a face of the construct."""
        return [self.look, *sorted(LOOKS.keys() & self.checker.session.clients() - {self.look})]

    def unseen(self):
        """The window that has the keyboard and shows on no screen, before the rest; one that opens or closes has it for a moment.
        The camera of the construct may look away from its window, and a node or the chat takes the keys before a window."""
        if self.look == "construct" or self.core.call("scene.query", {"selector": "id:hud-chat"}):
            return []
        nodes = self.focused()
        shown = {box.get("node") for screen in self.core.call("scene.boxes", {}).values() for box in screen["boxes"]}
        return unseen_window(nodes, shown)

    def focused(self):
        return self.core.call("scene.query", {"selector": "*", "filter": {"focused": True}})

    def broken(self):
        """What ended, stays open, lost the keyboard or stands in the log at rest, as lines."""
        alive = self.programs.of_chora()
        wrong = [f"{name} ({pid}) ended" for pid, name in self.first.items() if pid not in alive]
        if wrong:
            return wrong
        wrong += [f"at rest stays {what}" for what in self.left()]
        holder = (self.state().get("focus") or {}).get("holder")
        wrong += lost_keys(self.look, holder, self.focused())
        text = self.news()
        wrong += gaps.refused(text)
        wrong += sorted({f"log: {line.strip()[:300]}" for line in text.splitlines() if " ERROR " in line or "panicked at" in line})
        return wrong

    def news(self):
        """What the look and the programs beside it wrote since the last round."""
        text = ""
        for path in self.read:
            with contextlib.suppress(FileNotFoundError), open(path, encoding="utf-8", errors="replace") as log:
                log.seek(self.read[path])
                text += log.read()
                self.read[path] = log.tell()
        return text

    def judge(self):
        """What is wrong at rest, the invariants of the picture included, as lines; measures the programs."""
        wrong = self.broken()
        if any(" ended" in line for line in wrong):
            return wrong
        self.checker.session.looks = self.looks_now()
        self.picture = self.capture()
        shot = self.checker.snapshot()
        wrong += self.checker.judge({"description": "rest"}, None, shot, shot)
        for pid in self.first:
            self.series[pid].append(measure(pid) or (0, 0))
        self.held.append(self.core.call("render.stats")["held"])
        return wrong

    def capture(self):
        return self.checker.session.capture(self.checker.session.outputs()[0]["name"], SIZE[0])[1]

    def evidence(self, name):
        """What a red round looks like: its state, its programs, the picture that was judged and its acts."""
        state = self.state()
        words = {k: v for k, v in state.items() if k != "texts"}
        picture = pathlib.Path(tempfile.gettempdir()) / f"soak-{self.look}-{name}.png"
        picture.write_bytes(self.picture or self.capture())
        programs = ", ".join(sorted(self.programs.all().values()))
        return [f"picture: {picture}", f"programs: {programs}", f"state: {json.dumps(words)[:600]}", "acts: " + "; ".join(self.acts[-ROUND:])]

    def idle(self):
        """What grows while nobody touches the session, as lines."""
        kb = {pid: [] for pid in self.first}
        for _ in range(7):
            for pid, series in kb.items():
                series.append((measure(pid) or (0, 0))[0])
            time.sleep(REST_SECONDS / 6)
        return [line for pid, name in self.first.items() for line in grown_at_rest(name, kb[pid])]

    def verdict(self):
        """The table of the programs and what grows."""
        for pid, name in self.first.items():
            kb, files = zip(*self.series[pid]) if self.series[pid] else ((0,), (0,))
            per_1000, error = growth(list(kb))
            print(f"{name:16} {kb[0] / 1024:7.1f} MB at first, {kb[-1] / 1024:7.1f} MB at last, {per_1000:+8.0f} kB for each 1000 acts (error {error:.0f}), files {files[0]} -> {files[-1]}")
            verdict = grows(per_1000, error)
            if verdict is None and name == "chora":
                verdict = grows(*growth([in_use(held) for held in self.held]))
            if verdict and name == "chora" and builds(self.held):
                self.open.append("the scene grew, so the run cannot judge the memory of chora")
            elif verdict:
                self.red.append(f"the memory of {name} grows: {[round(k / 1024, 1) for k in kb]} MB")
            elif verdict is None:
                self.open.append(f"the run is too short to judge the memory of {name}")
            if files[-1] - files[min(WARM_ROUNDS, len(files) - 1)] > len(files):
                self.red.append(f"the files of {name} grow: {list(files)}")
        per_1000, error = growth([in_use(held) for held in self.held])
        print(f"chora uses without textures {per_1000:+.0f} kB more for each 1000 acts (error {error:.0f}); what grows of what it holds:")
        for line in growing(self.held):
            print(f"  {line}")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("look", choices=sorted(LOOKS))
    parser.add_argument("--minutes", type=float, default=10)
    parser.add_argument("--seed", type=int, default=1)
    args = parser.parse_args()
    signal.signal(signal.SIGTERM, lambda *_: sys.exit("ended from outside"))
    soak = Soak(args.look, args.seed)
    end = time.monotonic() + args.minutes * 60
    rounds = 0
    over = False
    try:
        while time.monotonic() < end:
            try:
                for _ in range(ROUND):
                    soak.do()
                time.sleep(0.6)
                soak.wait_until(lambda: not soak.unseen(), 2)
                unseen = soak.unseen()
                soak.rest()
                wrong = unseen + soak.judge()
            except (RuntimeError, OSError, ValueError) as err:
                wrong = [f"the session broke: {type(err).__name__}: {str(err)[:300]}"]
            rounds += 1
            if wrong:
                over = any(" ended" in line or "broke" in line for line in wrong)
                seen = ["acts: " + "; ".join(soak.acts[-ROUND:])] if over else soak.evidence(f"{args.seed}-{rounds}")
                print(f"RED round {rounds}, seed {args.seed}:", *wrong, *seen, sep="\n  ", flush=True)
                soak.red += wrong
                if over:
                    break
        before = len(soak.red)
        if not over:
            soak.red += soak.idle() + soak.broken()
        soak.verdict()
        for line in soak.red[before:]:
            print(f"RED {line}")
        for line in soak.open:
            print(f"OPEN {line}")
    finally:
        soak.stop()
    print(json.dumps({"look": args.look, "seed": args.seed, "rounds": rounds, "acts": len(soak.acts), "red": len(soak.red), "open": len(soak.open)}))
    return 1 if soak.red else 2 if soak.open else 0


if __name__ == "__main__":
    sys.exit(main())
