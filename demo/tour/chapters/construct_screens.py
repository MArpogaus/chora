"""The third part of chapter construct: a laptop and a monitor. Each screen shows the room or a window in full view, and
the bar goes where the person works.

`run(ctx)` has a session of its own with two screens."""

import json
import os

import gaps
from chapters.checks import *
from harness import Expect
from human import Quick
from launch import *
from slides import slide
from tour import Session, checker_for

WORDS = ["notes on the left", "a letter on the right"]


def windows(after):
    """The screen of each window that shows, as the construct says."""
    return {w["surface"]: w["output"] for w in after.states["construct"]["windows"] if w["shown"]}


def in_use(S, screen):
    """A check: this screen has the space with the bar, the others a resting room."""
    return lambda after: [] if (parent := after.by_id()["construct"]["parent"]) == f"screen:{screen}" else [f"the space is on {parent}, expected {screen}"]


def on(surface, screen):
    return lambda after: [] if windows(after).get(surface) == screen else [f"{surface} is not on {screen}: {windows(after)}"]


def types_into(surface):
    return lambda after: [] if (got := after.states["construct"]["focus"].get("surface")) == surface else [f"{got} has the keyboard, expected {surface}"]


def start():
    L = Launcher("screens")
    os.makedirs(f"{L.dir}/stub", exist_ok=True)
    env = L.start(None, voice=False, extra_config={
        "chora-construct.yaml": "test_accept_injected_keys: true\n",
        "settings.yaml": "appearance:\n  dark: false\n",
    })
    S = Session(env, L.pids, BIN)
    S.ctl("grant", "tourrec", "input.inject", "methods.call", "methods.privileged", "screen.capture")
    S.ctl("add-output", f"{SIZE}+{WIDTH}+0")
    L.spawn([f"{BIN}/chora-construct"], env, "construct.log")
    S.ctl("wait", "id:construct-look", "--timeout", "30")
    names = [o["name"] for o in sorted(json.loads(S.ctl("outputs")), key=lambda o: o["position"][0])]
    return L, S, names


def run(ctx):
    os.environ.setdefault("TOUR_PAIR_FILTER", "[0][1]hstack=inputs=2,scale=1920:540,pad=1920:1080:0:270:0x20242c")
    os.environ.setdefault("TOUR_SLIDE_SIZE", "1920:1080")
    L, S, (left, right) = start()
    try:
        t = Quick(S, ctx.out, f"{L.dir}/work", checker=checker_for(S, ["construct"], L.dir, wallpaper={left, right}))
        t.begin("4c construct: two screens", "04c-construct-screens")
        t.pair = [left, right]
        t.pointer_output = left
        t.jump(*at(640, 360))
        play(t, S, left, right)
        slide(f"{L.dir}/slide.png", 4, "construct: two screens", ["The same room on each screen,", "or a window in full view on each."], accent=(187, 154, 247))
        gaps.note(t, "construct", f"{L.dir}/construct.log")
        t.finish("04c-construct-screens.mp4", slide=f"{L.dir}/slide.png")
        with open(f"{ctx.out}/rows-construct-screens.json", "w", encoding="utf-8") as f:
            json.dump(t.rows, f, indent=1)
    finally:
        L.stop()


def play(t, S, left, right):
    def act(kind, description, expected, do, wait=1.5, **more):
        t.act(kind, description, expected, settle=0.3, lead=0.1, capture="Q", scene="c10", cells=["gate-construct-screens.sh"], **more)
        do()
        t.wait(wait)
        t.done()

    def key(name, description, expected, **more):
        act("key", f"{name}: {description}", expected, lambda: t.key(name), **more)

    def click(screen, selector):
        x, y, w, h = S.rect(selector, screen)
        t.pointer_output = screen
        t.jump(x + w / 2, y + h / 2)
        t.wait(0.3)
        t.click()

    key("Super+Return", "a terminal on the left screen", "It fills the left screen; the right one shows the room with its picture", wait=2.5, still="04-60-room-beside", expect=Expect(new_window={"app_id": "foot", "owner": "construct"}, verify=both(in_use(S, left), on("s1", left))))
    act("keys", "The person writes", "The words stand on the left screen and in the picture on the right", lambda: t.type_quick(WORDS[0]), expect=Expect(verify=types_into("s1")))
    key("Super+Ctrl+j", "to the next screen", "The bar comes to the right screen; the terminal stays on the left", still="04-61-next-screen", expect=Expect(verify=both(in_use(S, right), on("s1", left))))
    key("Super+t", "a second terminal", "Each screen has a window in full view", wait=2.5, still="04-62-two-in-full-view", expect=Expect(new_window={"app_id": "foot", "owner": "construct"}, verify=both(on("s1", left), on("s2", right))))
    act("keys", "The person writes there", "The words stand on the right screen only", lambda: t.type_quick(WORDS[1]), expect=Expect(verify=types_into("s2")))
    act("pointer", "Click into the window on the left screen", "It has the keyboard at once, and the left screen is the one in use", lambda: click(left, "id:s1"), expect=Expect(verify=both(in_use(S, left), types_into("s1"))))
    key("Alt+Escape", "steps out", "The left screen shows the room; the right window stays in full view", still="04-63-room-and-window", expect=Expect(verify=both(in_use(S, left), on("s2", right))))
    key("Super+Ctrl+k", "to the screen before", "The bar is on the right screen again", expect=Expect(verify=both(in_use(S, right), types_into("s2"))))
    key("Alt+Escape", "steps out there too", "Both screens show the room, each from its own place", still="04-64-two-rooms", expect=Expect(verify=in_use(S, right)))
    act("pointer", "Click the picture of the first terminal on the left screen", "The left screen is in use and the terminal has the keyboard", lambda: click(left, "id:construct-rest-" + left + "-construct-pane-s1"), expect=Expect(verify=both(in_use(S, left), types_into("s1"))))
    key("Super+o", "takes the terminal to the next screen", "It fills the right screen", wait=2.5, still="04-65-along", expect=Expect(verify=both(in_use(S, right), on("s1", right))))
