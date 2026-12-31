"""The second half of chapter construct: a person walks through an empty space, fills it with windows, a cylinder and
a cube, and a helper does the same by its methods.

`run(ctx)` has a session of its own, with no cube at its start."""

import json
import math
import os

import gaps
from chapters.checks import *
from harness import Expect
from human import Quick
from launch import *
from slides import slide
from tour import Session, checker_for

O = "HEADLESS-1"
SHEET, LIST, SETTINGS = "construct-help", "construct-list", "construct-settings"


def run(ctx):
    os.environ["DEMO_SPACE"] = "1"
    try:
        L = SceneScript("space4", "scene-cube.sh", "light")
    finally:
        del os.environ["DEMO_SPACE"]
    try:
        with open(f"{L.dir}/stub/foot", "w", encoding="utf-8") as f:
            f.write(pane_stub(["page", "picture 5", "bars"]))
        os.chmod(f"{L.dir}/stub/foot", 0o755)
        S = Session(L.env, L.pids, BIN)
        for program in ("chora-notify", "chora-assistant"):
            L.companion([f"{BIN}/{program}"])
        t = Quick(S, ctx.out, f"{L.dir}/work", checker=checker_for(S, ["construct"], L.dir, wallpaper={O}))
        t.begin("4b construct: a space of one's own", "04b-construct-space")
        t.jump(*at(640, 360))
        play(t, S, L)
        slide(f"{L.dir}/slide.png", 4, "construct: the space", ["A person walks through the space and fills it", "with windows, a cylinder and a cube."], accent=(187, 154, 247))
        gaps.note(t, "construct", f"{L.dir}/chora.log")
        t.finish("04b-construct-space.mp4", slide=f"{L.dir}/slide.png")
        with open(f"{ctx.out}/rows-construct-space.json", "w", encoding="utf-8") as f:
            json.dump(t.rows, f, indent=1)
    finally:
        L.stop()


def play(t, S, L):
    wpctl_state = f"{L.dir}/stub/wpctl.state"

    def space():
        return S.call("construct", "construct.list")

    def camera():
        return space()["camera"]

    def act(kind, description, expected, do, wait=0.8, scene="c6", **more):
        t.act(kind, description, expected, settle=0.3, lead=0.1, capture="Q", scene=scene, **more)
        do()
        t.wait(wait)
        t.done()

    def key(name, description, expected, **more):
        act("key", f"{name}: {description}", expected, lambda: t.key(name) if "+" in name or name.startswith("XF86") else t.hold(name, 0.1), **more)

    def asks(method, description, expected, wait=1.0, scene="c9", still=None, opens=(), closes=(), disconnects=(), expect=None, **params):
        act("look", description, expected, lambda: t.call("construct", method, params), wait=wait, scene=scene, still=still, opens=opens, closes=closes, disconnects=disconnects, expect=expect)

    def walk(name, field, sign, description, expected, still=None):
        """A key of the walk held for a moment: the camera changes in one direction."""
        t.flush("before")
        before = camera()[field]

        def went(after):
            now = camera()[field]
            return [] if (now - before) * sign > 0.01 else [f"{field} went from {before:.2f} to {now:.2f}"]

        act("key", f"{name}: {description}", expected, lambda: t.hold(name, 0.5), still=still, expect=Expect(verify=went))

    def at_home(after):
        return [] if all(abs(v) < 0.01 for v in camera().values()) else [f"the camera is at {camera()}"]

    def panes_are(count):
        return lambda after: [] if len(space()["panes"]) == count else [f"the panes are {[p['name'] for p in space()['panes']]}, expected {count}"]

    def cylinders_are(count, taken=None):
        def check(after):
            got = space()["cylinders"]
            seats = sum(seat is not None for c in got for seat in c["seats"])
            return ([] if len(got) == count else [f"{len(got)} cylinders, expected {count}"]) + ([] if taken in (None, seats) else [f"{seats} seats are taken, expected {taken}"])

        return check

    def holds(want):
        """A check: the person is inside a window, or in the space."""

        def check(after):
            inside = after.states["construct"]["focus"].get("surface") is not None
            return [] if inside is want else [f"a window has the keyboard: {inside}, expected {want}"]

        return check

    def types_into(surface):
        """A check: this window has the keyboard."""
        return lambda after: [] if (got := after.states["construct"]["focus"].get("surface")) == surface else [f"{got} has the keyboard, expected {surface}"]

    def pane(name):
        return next(p for p in space()["panes"] if p["name"] == name)

    act("look", "An empty space", "A floor under a sky, nothing else", lambda: None, still="04-30-empty", expect=Expect(verify=both(panes_are(0), at_home)))
    key("Super+Return", "a terminal", "It opens ahead and the person flies into it", wait=2.5, still="04-31-terminal", expect=Expect(new_window={"app_id": "foot", "owner": "construct"}, verify=holds(True)))
    key("Alt+Escape", "steps out of the window", "The window stands in the space", wait=1.2, expect=Expect(verify=holds(False)))
    key("h", "home", "The place and the look of the start", wait=1.2, expect=Expect(verify=at_home))
    walk("w", "z", 1, "ahead", "The window comes nearer")
    walk("s", "z", -1, "back", "The window is farther away")
    walk("d", "x", 1, "to the right", "The window moves to the left")
    walk("a", "x", -1, "to the left", "The window moves to the right")
    walk("e", "yaw", 1, "looks to the right", "The window goes to the left of the view", still="04-32-look-right")
    walk("q", "yaw", -1, "looks to the left", "The window is ahead again")
    walk("r", "pitch", 1, "looks up", "More of the sky")
    walk("f", "pitch", -1, "looks down", "More of the floor")
    key("h", "home again", "The place and the look of the start", wait=1.2, expect=Expect(verify=at_home))
    key("Return", "flies into the window ahead", "The window fills the screen", wait=1.5, expect=Expect(verify=holds(True)))
    key("Super+t", "a second terminal", "It opens and the person is in it", wait=2.5, expect=Expect(new_window={"app_id": "foot", "owner": "construct"}, verify=both(panes_are(2), holds(True))))
    first, second = (p["surface"] for p in sorted(space()["panes"], key=lambda p: int(p["surface"][1:])))
    key("Alt+Tab", "back to the first terminal", "It fills the screen", wait=1.5, expect=Expect(verify=types_into(first)))
    key("Alt+Shift+Tab", "and to the second again", "It fills the screen", wait=1.5, expect=Expect(verify=types_into(second)))
    key("Alt+Escape", "steps out", "Both windows stand in the space", wait=1.2, still="04-33-two-windows", expect=Expect(verify=holds(False)))
    overview(t, S, act, key, camera, holds)
    dialogs(t, S, key, wpctl_state)
    key("Super+Shift+n", "hides the names", "No name stands under a window", scene="c7", expect=Expect(verify=lambda after: [] if S.call("construct", "settings.get")["labels"] is False else ["the names still show"]))
    key("Super+Shift+n", "shows them again", "Each window has its name", scene="c7", expect=Expect(verify=lambda after: [] if S.call("construct", "settings.get")["labels"] is True else ["no names"]))
    helper(t, S, act, key, asks, space, camera, pane, panes_are, cylinders_are, holds)


def owned_by(S, surface, owner):
    """A check: a window belongs to this client."""

    def check(after):
        got = S.query(f"id:{surface}")[0].get("owner")
        return [] if got == owner else [f"{surface} belongs to {got}, expected {owner}"]

    return check


def overview(t, S, act, key, camera, holds):
    """All windows at once: the camera steps back from the room and goes back to the person."""
    t.flush("overview")
    stood = camera()

    def from_everything(want):
        def check(after):
            now = camera()
            away = math.dist((now["x"], now["z"], now.get("y", 0)), (stood["x"], stood["z"], 0)) > 1
            return [] if away is want else [f"the camera is at {now}"]

        return check

    def door():
        t.reach(*S.centre("id:construct-door-windows", O))
        t.click()

    key("Super+w", "all windows at once", "Every window is in view with its name", wait=1.4, still="04-33-all-windows", expect=Expect(verify=both(from_everything(True), shown("construct-hint-overview"))))
    key("Super+w", "back again", "The person stands where they stood", wait=1.0, expect=Expect(verify=from_everything(False)))
    act("click", "All windows, the word in the corner", "Every window is in view", door, wait=1.4, expect=Expect(verify=from_everything(True)))
    key("Tab", "marks the next window", "Its frame is lit", expect=Expect(verify=from_everything(True)))
    key("Return", "flies into it", "The window fills the screen", wait=1.4, expect=Expect(verify=holds(True)))
    key("Alt+Escape", "steps out", "Both windows stand in the space", wait=1.2, expect=Expect(verify=holds(False)))


def dialogs(t, S, key, wpctl_state):
    """Each key that opens something over the space, and the sound."""
    key("Tab", "the list of the windows", "A list names both windows", scene="c7", still="04-34-list", opens=[LIST], expect=Expect(open=[LIST]))
    key("Escape", "shuts it", "The space is back", scene="c7", closes=[LIST], expect=Expect(open=[]))
    key("Super+comma", "the settings of every look", "A sheet lists light or dark, sound, clock and motion", scene="c7", still="04-35-settings", opens=[SETTINGS], expect=Expect(open=[SETTINGS]))
    key("Escape", "shuts them", "The space is back", scene="c7", closes=[SETTINGS], expect=Expect(open=[]))
    key("Super+space", "the launcher", "The programs show over the space", scene="c7", wait=1.5, expect=Expect())
    key("Escape", "shuts it", "The space is back", scene="c7", wait=1.0, disconnects=["launcher"], expect=Expect(open=[]))
    key("Super+Shift+e", "the power menu", "Lock, Log out, Restart and Shut down stand in a menu", scene="c7", wait=1.5, expect=Expect())
    key("Escape", "shuts it", "The space is back", scene="c7", wait=1.0, disconnects=["launcher"], expect=Expect(open=[]))
    key("Super+a", "the chat of the helper", "The chat opens", scene="c7", wait=1.2, expect=Expect(verify=shown("hud-chat-close")))
    key("Escape", "shuts it", "The space is back", scene="c7", expect=Expect(verify=gone("hud-chat-close")))
    key("Super+Print", "a screenshot", "A notice names the file", scene="c7", wait=2.0, expect=Diff(delta=notice_is_new, verify=picture_is_saved(S)))
    S.dismiss_notices()
    before = level(wpctl_state)
    key("XF86AudioRaiseVolume", "louder", "The level shows for a moment", scene="c7", expect=Expect(verify=lambda after: [] if level(wpctl_state) > before else ["it is not louder"]))
    key("XF86AudioLowerVolume", "softer", "The level from before", scene="c7", expect=Expect(verify=volume_is(before, wpctl_state)))
    key("XF86AudioMute", "mute", "No sound", scene="c7", expect=Expect(verify=muted(wpctl_state, True)))
    key("XF86AudioMute", "and sound again", "The level shows", scene="c7", expect=Expect(verify=muted(wpctl_state, False)))
    key("XF86AudioMicMute", "the microphone off", "A notice says that no program hears it", scene="c7", wait=1.0, expect=Expect(verify=microphone_is(wpctl_state, False)))
    key("XF86AudioMicMute", "and on again", "The notice says that it is on", scene="c7", wait=1.0, expect=Expect(verify=microphone_is(wpctl_state, True)))
    S.dismiss_notices()


def helper(t, S, act, key, asks, space, camera, pane, panes_are, cylinders_are, holds):
    """What a helper does to the space for the person, by its methods, and the keys of the same things."""
    asks("help.toggle", "The helper shows the key list", "The list opens as by its key", opens=[SHEET], expect=Expect(open=[SHEET]))
    asks("help.toggle", "The helper hides it", "The space is back", closes=[SHEET], expect=Expect(open=[]))
    asks("settings.toggle", "The helper shows the settings", "The sheet opens as by its key", opens=[SETTINGS], expect=Expect(open=[SETTINGS]))
    asks("settings.toggle", "The helper hides them", "The space is back", closes=[SETTINGS], expect=Expect(open=[]))
    names = lambda want: lambda after: [] if S.call("construct", "settings.get")["labels"] is want else [f"the names: not {want}"]
    asks("labels.toggle", "The helper hides the names", "No name stands under a window", expect=Expect(verify=names(False)))
    asks("labels.toggle", "The helper shows the names", "Each window has its name", expect=Expect(verify=names(True)))
    asks("settings.set", "The helper hides the names for good", "The file keeps it", labels=False, expect=Expect(verify=names(False)))
    asks("settings.set", "The helper shows them for good", "The file keeps it", labels=True, expect=Expect(verify=names(True)))
    asks("settings.reload", "The helper reads the settings file again", "Nothing changes: the file is the same", expect=Expect(verify=names(True)))

    t.flush("first pane")
    first = space()["panes"][0]["name"]
    at, size = pane(first)["at"], pane(first)["size"]
    listed = lambda after: [] if len(S.call("construct", "window.list")["windows"]) == 2 else ["window.list has not both windows"]
    asks("window.list", "The helper asks for the windows", "It gets both by name", scene="c10", expect=Expect(verify=listed))
    asks("construct.list", "The helper asks what stands in the space", "It gets the panes and their places", scene="c10", expect=Expect(verify=panes_are(2)))
    asks("pane.move", "The helper moves a window to the right", "The window stands farther to the right", scene="c10", name=first, right=700, still="04-36-moved",
         expect=Expect(verify=lambda after: [] if math.dist(pane(first)["at"], at) > 300 else [f"the window is still at {pane(first)['at']}"]))
    asks("pane.resize", "The helper makes it larger", "It is a quarter larger", scene="c10", name=first, scale=1.25,
         expect=Expect(verify=lambda after: [] if pane(first)["size"][0] > size[0] * 1.2 else [f"the size is {pane(first)['size']}"]))
    asks("pane.resize", "The helper makes it as large as before", "The size from before", scene="c10", name=first, scale=0.8,
         expect=Expect(verify=lambda after: [] if abs(pane(first)["size"][0] - size[0]) < 2 else [f"the size is {pane(first)['size']}"]))
    asks("pane.fly", "The helper flies the person into a window", "The window fills the screen", scene="c10", name=first, wait=2.0, expect=Expect(verify=holds(True)))
    key("Alt+Escape", "steps out", "The space is back", scene="c10", wait=1.2, expect=Expect(verify=holds(False)))
    asks("window.show", "The helper shows a window by its name", "The person flies into it", scene="c10", name=first, wait=2.0, expect=Expect(verify=holds(True)))
    key("Alt+Escape", "steps out", "The space is back", scene="c10", wait=1.2, expect=Expect(verify=holds(False)))
    turned = lambda after: [] if abs(camera()["yaw"] - 0.6) < 0.01 and abs(camera()["x"] - 300) < 1 else [f"the camera is at {camera()}"]
    asks("camera.glide", "The helper takes the person to another place", "The view glides there", scene="c10", x=300, z=0, yaw=0.6, pitch=0, ms=600, wait=1.5, expect=Expect(verify=turned))
    key("h", "home", "The place of the start", scene="c10", wait=1.2, expect=Expect(verify=lambda after: [] if abs(camera()["x"]) < 0.01 else [f"the camera is at {camera()}"]))

    asks("construct.save", "The helper saves the space", "The space has a name", scene="c12", name="tour", expect=Expect(verify=lambda after: [] if "tour" in space()["constructs"] else [f"the spaces are {space()['constructs']}"]))
    asks("pane.note", "The helper pins a fact into the space", "A card with a title and a text stands there", scene="c12", title="Chora", text="A stage that people rearrange as they like", still="04-37-note", wait=1.5, expect=Expect(verify=panes_are(3)))
    t.flush("card")
    asks("pane.remove", "The helper takes the card away", "Both windows are left", scene="c12", name=space()["panes"][-1]["name"], expect=Expect(gone=0, verify=panes_are(2)))
    asks("pane.manager", "The helper adds a pane with a whole xp desktop", "A small screen with a taskbar stands in the space", scene="c12", manager="xp", wait=5.0, still="04-38-manager", expect=Expect(verify=panes_are(3)))
    t.flush("desktop")
    asks("pane.remove", "The helper takes the desktop away", "Its program ends, both windows are left", scene="c12", name=space()["panes"][-1]["name"], wait=2.0, disconnects=["xp", "desk", "panel"], expect=Expect(gone=0, verify=panes_are(2)))

    key("Super+Shift+y", "a cylinder", "A ring of eight seats stands ahead", scene="c11", wait=1.5, still="04-39-cylinder", expect=Expect(verify=cylinders_are(1, taken=0)))
    asks("geometry.seat", "The helper puts a window on it", "The window stands on the ring", scene="c11", pane=first, wait=1.5, still="04-40-seat", expect=Expect(verify=cylinders_are(1, taken=1)))

    def front():
        return space()["cylinders"][0]["front"]

    t.flush("front")
    was = front()
    asks("geometry.turn", "The helper turns the ring by one seat", "The next seat is in front", scene="c11", by=1, wait=1.5, expect=Expect(verify=lambda after: [] if front() != was else ["the ring did not turn"]))
    asks("geometry.despawn", "The helper takes the ring away", "The window stays in the space", scene="c11", expect=Expect(gone=0, verify=both(cylinders_are(0), panes_are(2))))
    asks("geometry.spawn", "The helper puts a ring of five seats there", "A smaller ring stands ahead", scene="c11", shape="cylinder", slots=5, wait=1.5, expect=Expect(verify=lambda after: [] if [len(c["seats"]) for c in space()["cylinders"]] == [5] else ["no ring of five seats"]))
    asks("geometry.despawn", "The helper takes it away as well", "No ring is left", scene="c11", expect=Expect(verify=cylinders_are(0)))

    faces = lambda count: lambda after: [] if len(S.call("construct", "cube.list")["faces"]) == count else [f"the cube has not {count} faces"]
    key("Super+c", "a cube of four desktops", "The cube stands beside the windows", scene="c8", wait=8.0, still="04-41-cube", expect=Expect(verify=faces(4)))
    t.checker.session.looks.append("xp")
    asks("view.step_in", "The helper takes the person into the front face", "The desktop fills the screen", scene="c8", wait=1.5, expect=Expect(cube={"mode": "use"}))
    asks("view.step_back", "The helper takes the person back", "The whole cube shows", scene="c8", wait=1.5, expect=Expect(cube={"mode": "navigate"}))
    t.flush("window")
    window = pane(first)["surface"]
    asks("pane.fly", "The helper flies the person into a window beside the cube", "The window fills the screen", scene="c8", name=first, wait=2.0, expect=Expect(verify=holds(True)))
    key("Super+Alt+2", "puts the window into the face of the cube", "It is a window of that desktop", scene="c8", wait=3.0, still="04-41b-into-face", expect=Expect(gone=0, verify=both(owned_by(S, window, "xp"), panes_are(1))))
    asks("cube.pull", "The helper takes the window out of the face", "It stands in the space again", scene="c8", surface=window, wait=2.0, expect=Expect(gone=0, verify=both(owned_by(S, window, "construct"), panes_are(2))))
    t.flush("faces")
    t.checker.session.looks.remove("xp")
    asks("cube.close", "The helper closes the cube", "The windows are left", scene="c8", wait=2.0, disconnects=["xp", "desk", "panel"], expect=Expect(gone=0, verify=both(faces(0), panes_are(2))))

    asks("screencast.start", "The helper records the screen", "A notice tells it as long as it records", scene="c12", wait=3.0, expect=Diff(delta=notice_is_new, verify=recording(S, "construct", True)))
    key("Super+Shift+Print", "stops the recording", "A notice names the file", scene="c12", wait=3.0, expect=Expect(verify=recording(S, "construct", False)))
    asks("screencast.start", "The helper records once more", "It records", scene="c12", wait=3.0, expect=Expect(verify=recording(S, "construct", True)))
    asks("screencast.stop", "The helper stops the recording", "A notice names the file", scene="c12", wait=3.0, expect=Expect(verify=recording(S, "construct", False)))
    S.dismiss_notices()

    asks("pane.fly", "The helper flies the person into a window", "The window fills the screen", scene="c12", name=first, wait=2.0, expect=Expect(verify=holds(True)))
    key("Super+x", "closes the window", "One window is left", scene="c12", wait=1.5, expect=Expect(gone=1, verify=panes_are(1)))
    asks("construct.load", "The helper opens the saved space", "Both windows of the space start where they were; the one that was open stays", name="tour", wait=4.0, scene="c12", still="04-42-loaded", expect=Expect(gone=0, verify=panes_are(3)))
