"""Chapter construct: one function `run(ctx)`; the rows are `t.act(..., expect=, contract=, cells=, capture=)`."""

import sys, time, os, json, subprocess
from launch import *
import gaps
from chapters import construct_screens, construct_space
from chapters.checks import picture_is_saved
import launch
from human import Quick
from tour import NO_METHOD, Session, checker_for
from harness import Expect
from slides import slide

def pane_and_face(S, O):
    """The rects of the pane of s1 and of the face it goes back to; an error when one is missing,
    so the act is not skipped silently (rt-5)."""
    pane = S.rect("id:construct-pane-s1", O)
    face = S.rect("id:construct-cube-face-0", O)
    if not pane:
        raise RuntimeError("no pane: id:construct-pane-s1")
    if not face:
        raise RuntimeError("no face: id:construct-cube-face-0")
    return pane, face


def floating_window(S, O):
    """The middle of the plane of s1 that floats in front of the front face of the cube stood back."""
    middle = S.centre("id:construct-cube-float-0-s1", O)
    if not middle:
        raise RuntimeError("no floating window: id:construct-cube-float-0-s1")
    return middle


def window_back_on_face(after):
    """`Expect.verify`: s1 is a window of xp again, no longer a pane of construct."""
    owners = [n.get("owner") for n in after.nodes if n.get("id") == "s1"]
    if not owners:
        return ["no node s1"]
    return [f"s1 is still owned by construct: {owners}"] if "construct" in owners else []


def window_is_pane(after):
    """`Expect.verify`: s1 is a pane of construct, no longer a window of xp."""
    owners = [n.get("owner") for n in after.nodes if n.get("id") == "s1"]
    if not owners:
        return ["no node s1"]
    return [] if "construct" in owners else [f"s1 is not a pane of construct: {owners}"]


def cube_is(**fields):
    """An `Expect` on the answer of `cube.list` (`faces` by its count, `front`, `mode`, `turning`)."""
    return Expect(cube=fields)


def front_now(S):
    """The front face of the cube now."""
    return S.call("construct", "cube.list").get("front")


def stepped_in(S):
    """The person is inside a face (`use`), not stood back from the cube (`navigate`). The 733967aa build of the
    replay has no `cube.list`; its drop leaves the person stood back, so a missing method reads as stood back."""
    try:
        return S.call("construct", "cube.list").get("mode") == "use"
    except RuntimeError as err:
        if not NO_METHOD.search(str(err)):
            raise
        return False


def step_out(t, inside):
    """Alt+Escape where the person is inside a face. Since 75d4623e a pane dropped on the front face steps into it;
    the 733967aa build of the replay stays stood back, where Alt+Escape is no key of construct. The frame is spent
    either way, so the acts after it keep their frames in both takes."""
    if inside:
        t.key("Alt+Escape")
    else:
        t.frame += 1


def sheet_open(shown):
    """An `Expect` on the key sheet of construct: open or shut (the id the doors gate reads)."""
    return Expect(open=["construct-help"] if shown else [])


def plain(t, name):
    """A key pressed and released with no modifier, as the acts of tests/acts/looks/construct.py send it."""
    t.inject([{"key": {"key": name, "state": "pressed"}}, {"key": {"key": name, "state": "released"}}])
    t.frame += 1


def run(ctx):
    cube(ctx)
    construct_space.run(ctx)
    construct_screens.run(ctx)


def cube(ctx):
    OUT = ctx.out
    L = SceneScript("cube4", "scene-cube.sh", "light")
    S = Session(L.env, L.pids, BIN)
    t = Quick(S, OUT, f"{L.dir}/work", checker=checker_for(S, ["construct", "xp"], L.dir, wallpaper={"HEADLESS-1"}))
    t.begin("4 construct: a demo watcher at the cube", "04-construct")
    O = "HEADLESS-1"
    try:
        t.jump(*at(900, 330))
        t.act("look", "A watcher at a demo stands in front of the first face", "The front face fills the screen: xp with sunset and chora windows, the chip STEP BACK", scene="c1", still="04-01-use-mode", lead=0.1, settle=1.2, cells=["doors launcher-key"], capture="Q", expect=cube_is(faces=4, front=0, mode="use"))
        t.done()
        t.act("key", "Alt+Escape: steps back to see the cube", "The whole cube, its windows float in front of the face", scene="c2", still="04-10-stepped-back", settle=0.8, lead=0.1, contract="C1", cells=["act: the cube opens with one xp on four faces", "act: the key of the step back stands back"], capture="Q", expect=cube_is(faces=4, mode="navigate"))
        t.key("Alt+Escape"); t.cut(0.6); t.wait(0.8); t.done()
        t.flush("pull-prep")
        fx, fy = floating_window(S, O)
        t.act("pointer", "Drags the window that floats in front of the face out of the cube", "The window leaves the face and floats as a pane beside the cube", scene="c5", still=None, settle=0.2, lead=0.1, contract="C2", cells=["gate-construct-pull.sh"], capture="H50", expect=Expect(verify=window_is_pane))
        t.reach(fx, fy, hesitate=False)
        t.inject([{"button": {"button": 272, "state": "pressed", "hold": True}}]); t.wait(0.3)
        t.move(*at(1120, 260), 0.9); t.still("04-11-pull-out"); t.wait(0.3)
        t.inject([{"button": {"button": 272, "state": "released"}}]); t.cut(0.5); t.wait(1.0); t.done()
        t.act("look", "The window is a pane of the space, beside the cube", "A pane with the sunset picture floats beside the cube", scene="c5", still="04-12-pane-in-space", settle=1.0, lead=0.1, contract="C2", capture="Q", expect=Expect(verify=window_is_pane))
        t.done()
        t.flush("back-prep")
        pr, fr = pane_and_face(S, O)
        t.act("pointer", "Drags the pane back over the face with a plain drag (v6 held Super: a script slip)", "The pane lands on the face, is a window of xp again, and the person steps into that face", scene="c5", still=None, settle=0.2, lead=0.1, contract="C2", cells=["gate-construct-pull.sh", "act: a pulled window goes back to the xp of its face when its pane goes"], capture="H50", expect=Expect(verify=window_back_on_face))
        px, py = pr[0] + pr[2] / 2, pr[1] + pr[3] / 2
        t.reach(px, py, hesitate=False)
        t.inject([{"button": {"button": 272, "state": "pressed", "hold": True}}]); t.wait(0.3)
        t.move(fr[0] + fr[2] * 0.4, fr[1] + fr[3] * 0.5, 0.8); t.wait(0.3)
        t.inject([{"button": {"button": 272, "state": "released"}}]); t.cut(0.5); t.wait(1.0); t.done()
        t.act("look", "The window is back on its face: the drop stepped into that face", "The first face at 1:1: xp with the sunset window on it, no pane, the hint Alt Esc Step back", scene="c5", still="04-13-back-on-face", settle=1.0, lead=0.1, contract="C2", capture="Q", expect=Expect(cube={"front": 0, "mode": "use"}, verify=window_back_on_face))
        t.done()
        inside = stepped_in(S)
        t.act("key", "Alt+Escape steps back out of the face, Ctrl+Alt+Right turns the cube by key", "The whole cube again; it turns to the second face", scene="c3", still=None, settle=0.1, lead=0.1, contract="C1", cells=["act: the key of the step back stands back", "act: the turn key turns the cube", "act: the cube is held halfway through a turn"], capture="H50", expect=cube_is(front=1, mode="navigate", turning=False))
        step_out(t, inside); t.cut(0.6); t.wait(0.4)
        t.key("Ctrl+Alt+Right"); t.wait(0.5); t.still("04-03-turn-mid"); t.cut(0.5); t.wait(0.6); t.still("04-04-face-2"); t.done()
        t.act("key", "Ctrl+Alt+Right again: the third face", "The cube turns to the third face", scene="c3", still="04-06-face-3", settle=0.4, lead=0.1, cells=["act: the turn key turns the cube"], capture="Q", expect=cube_is(front=2, turning=False))
        t.key("Ctrl+Alt+Right"); t.cut(0.4); t.wait(0.6); t.done()
        t.flush("chips")
        c = S.centre("id:construct-mode-turn-left", O)
        t.act("pointer", "Clicks the TURN LEFT chip", "The cube turns back one face", scene="c3", still="04-07-chip", settle=0.4, lead=0.1, cells=["act: the pager turns the cube by one face to the left"], capture="Q", expect=cube_is(front=1, turning=False))
        if c:
            t.reach(*c); t.click()
        t.cut(0.6); t.wait(0.5); t.done()
        t.act("key", "Ctrl+Alt+Left: back to the first face", "The first face (sunset and chora) is in front", scene="c3", still="04-08-face-1", settle=0.5, lead=0.1, cells=["act: the turn key turns the cube"], capture="Q", expect=cube_is(front=0, turning=False))
        t.key("Ctrl+Alt+Left"); t.cut(0.6); t.wait(0.5); t.done()
        t.act("key", "Super+F1: the key overlay", "A list of the keys that work now", scene="c4", still="04-09-keys", settle=1.0, lead=0.1, contract="T2", cells=["doors keys-key"], capture="Q", opens=["construct-help"], expect=sheet_open(True))
        t.key("Super+F1"); t.done()
        t.act("key", "Escape closes the overlay", "The overlay closes", scene="c4", still=None, settle=0.2, lead=0.1, contract="T2", cells=["doors keys-key"], capture="Q", closes=["construct-help"], expect=sheet_open(False))
        plain(t, "Escape"); t.wait(0.3); t.done()
        t.act("key", "Return: steps into the face", "The camera goes into the face: the xp desktop at 1:1 with the chip STEP BACK", scene="c5", still="04-14-step-in", settle=0.5, lead=0.1, contract="C2", cells=["gate-construct-pull.sh"], capture="Q", expect=cube_is(mode="use"))
        plain(t, "Return"); t.cut(0.8); t.wait(0.5); t.done()
        t.act("key", "Alt+Escape: steps back out", "The whole cube again", scene="c2", still="04-15-out", settle=0.4, lead=0.1, contract="C1", cells=["act: the key of the step back stands back"], capture="Q", expect=cube_is(faces=4, mode="navigate"))
        t.key("Alt+Escape"); t.cut(0.8); t.wait(0.6); t.done()
        t.act("key", "Super+Print: a screenshot of the cube", "The picture shows the whole screen, without the faces that lie elsewhere", scene="c2", still=None, settle=0.2, lead=0.1, contract="T4:screenshot", capture="Q", expect=Expect(verify=picture_is_saved(S)))
        t.key("Super+Print"); t.wait(1.5); t.done()
        t.flush("drag-prep")
        front_before = front_now(S)
        t.act("pointer", "Drags the cube itself to turn it by hand", "The cube follows the pointer and turns to the third face", scene="c3", still=None, settle=0.1, lead=0.1, cells=["act: a drag on a face turns the cube"], capture="H50", expect=Expect(cube={"mode": "navigate", "turning": False}, verify=lambda after: [] if (after.cube or {}).get("front") != front_before else [f"the cube is still on face {front_before}"]))
        t.drag(*at(780, 360), *at(80, 360), seconds=0.9, hold=0.1, mid_still="04-05-drag-turn")
        t.cut(0.4); t.wait(0.5); t.still("04-06-face-3"); t.done()

        t.act("look", "Stepped back, the cube at rest (0 degrees)", "The cube from outside, one face square on", scene="c3", still="04-20-seam-0", settle=0.8, lead=0.1, cells=["act: the cube is held halfway through a turn"], capture="Q", expect=cube_is(mode="navigate", turning=False))
        t.done()
        t.act("pointer", "Drags the cube half way and holds: about 45 degrees", "The cube stands between two faces, the seam between them in view", scene="c3", still=None, settle=0.1, lead=0.1, cells=["act: the cube is held halfway through a turn"], capture="H50", expect=cube_is(mode="navigate", turning=False))
        t.move(*at(640, 360), 0.6)
        t.inject([{"button": {"button": 272, "state": "pressed", "hold": True}}]); t.wait(0.3)
        t.move(*at(500, 360), 0.5); t.wait(0.6); t.still("04-21-seam-45a")
        t.move(*at(460, 360), 0.3); t.wait(0.6); t.still("04-21-seam-45b")
        t.inject([{"button": {"button": 272, "state": "released"}}]); t.cut(0.5); t.wait(0.8); t.done()
        t.flush("turn-prep")
        front_at_rest = front_now(S)
        t.act("key", "Ctrl+Alt+Right: one face turned (90 degrees)", "The cube rests on the next face", scene="c3", still="04-22-seam-90", settle=0.3, lead=0.1, cells=["act: the turn key turns the cube"], capture="Q", expect=Expect(cube={"mode": "navigate", "turning": False}, verify=lambda after: [] if (after.cube or {}).get("front") == (front_at_rest + 1) % 4 else [f"the front is {(after.cube or {}).get('front')}, expected {(front_at_rest + 1) % 4}"]))
        t.key("Ctrl+Alt+Right"); t.cut(0.6); t.wait(0.8); t.done()
        slide(f"{L.dir}/slide.png", 4, "construct: the cube", ["A watcher steps back, turns the cube by key and by chip,", "steps into a face and out, and drags the cube by hand."], accent=(187, 154, 247))
        gaps.note(t, "construct", f"{L.dir}/chora.log")
        t.finish("04-construct.mp4", slide=f"{L.dir}/slide.png")
        json.dump(t.rows, open(f"{OUT}/rows-construct.json", "w"), indent=1)
    finally:
        L.stop()
