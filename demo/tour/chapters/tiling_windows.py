"""The second half of chapter tiling: each key of a window, of the layouts and of the tags, and what a helper
can do.

`run(t, S, L)` plays on tag 5, which has no window, and leaves it empty."""

import json
import os

from chapters.checks import *
from harness import Expect
from launch import CONTENT, HEIGHT, WIDTH

KINDS = {"one": "palette", "two": "picture 5", "three": "bars"}
"""What demo/content.py draws in the window of each app."""
APPS = list(KINDS)
TAG = 5
O = "HEADLESS-1"
HELPER = (WIDTH - 350, 24)
"""The word of the helper in the bar, which waybar draws: it is no node of the scene."""


def windows(snap):
    """The windows of tiling by their app."""
    apps = {n["id"]: (n.get("surface") or {}).get("app_id") for n in snap.nodes}
    return {apps.get(w["surface"]): w for w in snap.states["tiling"]["windows"]}


def window_is(app, **fields):
    """A check: the window of an app has these fields in the state of tiling."""

    def check(after):
        got = windows(after).get(app)
        if got is None:
            return [f"no window {app}"]
        return [f"{app}: {key} is {got.get(key)!r}, expected {want!r}" for key, want in fields.items() if got.get(key) != want]

    return check


def focused(snap):
    """The app that has the keyboard."""
    has = snap.states["tiling"]["focus"].get("surface")
    return next((app for app, w in windows(snap).items() if w["surface"] == has), None)


def in_front(app):
    """A check: the window of an app has the keyboard."""
    return lambda after: [] if focused(after) == app else [f"{focused(after)} has the keyboard, expected {app}"]


def tags_are(*tags):
    """A check: these tags show."""

    def check(after):
        got = after.states["tiling"]["desks"][0]["shown"]
        return [] if got == list(tags) else [f"the tags {got} show, expected {list(tags)}"]

    return check


def places(snap):
    """The place of each window of the tag."""
    return {app: tuple(w["rect"]) for app, w in windows(snap).items() if app in APPS and w.get("rect")}


def retiled(before, after):
    """A delta: the tiles lie elsewhere than before."""
    return [] if places(before) != places(after) else ["no tile moved"]


def as_at(kept):
    """A delta: every tile is where `kept` has it (filled by `keep`)."""
    return lambda before, after: [] if places(after) == kept else [f"the tiles are at {places(after)}, expected {kept}"]


def keep(kept):
    """A delta that keeps the places before the act for a later `as_at`; the tiles must move."""

    def delta(before, after):
        kept.update(places(before))
        return retiled(before, after)

    return delta


def layout_is(S, *names):
    """A check: the tag has one of these layouts."""

    def check(after):
        got = S.call("tiling", "get_layout")
        got = got.get("layout") if isinstance(got, dict) else got
        return [] if got in names else [f"the layout is {got}, expected {' or '.join(names)}"]

    return check


def run(t, S, L):
    stub, wpctl_state = f"{L.dir}/stub", f"{L.dir}/stub/wpctl.state"

    def act(kind, description, expected, do, wait=0.7, scene="t11", **more):
        t.act(kind, description, expected, settle=0.3, lead=0.1, capture="Q", scene=scene, **more)
        do()
        t.wait(wait)
        t.done()

    def key(name, description, expected, scene="t11", still=None, wait=0.7, **more):
        act("key", f"{name}: {description}", expected, lambda: t.key(name), wait=wait, scene=scene, still=still, **more)

    def there_and_back(first, second, what, scene, still=None):
        """Two keys that undo each other: the first moves the tiles, the second puts them back."""
        kept = {}
        key(first, what, "The tiles share the screen another way", scene=scene, still=still, expect=Diff(delta=keep(kept)))
        key(second, "and back", "The tiles are where they were", scene=scene, expect=Diff(delta=as_at(kept)))

    def surface(app):
        t.flush("surface")
        return next(n["id"] for n in S.query("kind:surface") if (n.get("surface") or {}).get("app_id") == app)

    def click_at(x, y):
        t.reach(x, y)
        t.click()

    def click(selector):
        t.flush("aim")
        click_at(*S.centre(selector, O))

    with open(f"{stub}/slurp", "w", encoding="utf-8") as f:
        f.write("#!/bin/sh\necho 200,150 400x300\n")
    os.chmod(f"{stub}/slurp", 0o755)
    key(f"Super+{TAG}", "an empty tag", "The tag shows no window", expect=Expect(verify=tags_are(TAG)))
    for app, kind in KINDS.items():
        with open(f"{stub}/{app}", "w", encoding="utf-8") as f:
            f.write(f"#!/bin/sh\nexec /usr/bin/foot --app-id={app} --title={app} -o colors-dark.background=1a1b26 -o pad=14x12 -o 'font=DejaVu Sans Mono:size=13' -e python3 -I {CONTENT} --follow {kind}\n")
        os.chmod(f"{stub}/{app}", 0o755)
        act("look", f"The window {app} opens", "It opens on this tag and has the keyboard", lambda: S.ctl("run", app), wait=2.0,
            expect=Expect(new_window={"app_id": app, "owner": "tiling", "focused": True}))

    key("Super+k", "the window before", "The mark of the keyboard goes back by one", expect=Expect(verify=in_front("one")))
    key("Super+Tab", "back to the window that had the keyboard", "That window has it again", expect=Expect(verify=in_front("three")))
    key("Alt+Tab", "to the window used before", "That window has the keyboard", expect=Expect(verify=in_front("one")))
    key("Alt+Shift+Tab", "the other way round, to the one used longest ago", "That window has it", expect=Expect(verify=in_front("two")))
    key("Alt+Shift+Tab", "and once more", "The window from the start has it again", expect=Expect(verify=in_front("three")))
    there_and_back("Super+Shift+j", "Super+Shift+k", "changes places with the next window", "t11")
    there_and_back("Super+h", "Super+l", "a narrower master", "t12")
    there_and_back("Super+Shift+h", "Super+Shift+l", "one more master", "t12", "02-32-two-masters")
    there_and_back("Super+Ctrl+h", "Super+Ctrl+l", "one more column", "t12")
    there_and_back("Super+Shift+space", "Super+Ctrl+Shift+space", "the next layout", "t12")

    key("Super+f", "the window fills the screen", "Nothing but this window shows, no bar", scene="t13", still="02-33-fullscreen", expect=Expect(verify=window_is("three", fullscreen=True)))
    key("Super+f", "and back", "The tiles are back", scene="t13", expect=Expect(verify=window_is("three", fullscreen=False)))
    key("Super+m", "the window fills the tag", "The window covers the other tiles", scene="t13", still="02-34-maximized", expect=Expect(verify=window_is("three", maximized=True)))
    key("Super+m", "and back", "The tiles are back", scene="t13", expect=Expect(verify=window_is("three", maximized=False)))
    there_and_back("Super+Shift+m", "Super+Shift+m", "the window takes the whole width", "t13")
    there_and_back("Super+Ctrl+m", "Super+Ctrl+m", "the window takes the whole height", "t13")
    key("Super+n", "puts the window away", "The window goes, the others share the screen", scene="t13", expect=Expect(verify=window_is("three", minimized=True, shown=False)))
    key("Super+Ctrl+n", "brings it back", "The window is a tile again", scene="t13", expect=Expect(verify=window_is("three", minimized=False, shown=True)))
    key("Super+n", "puts it away once more", "The bar says 1 hidden", scene="t13", still="02-34b-hidden", expect=Expect(verify=window_is("three", minimized=True, shown=False)))
    act("look", "A click on 1 hidden in the bar", "The window is a tile again and has the keyboard", lambda: t.call("tiling", "restore_minimized", {}), scene="t13",
        expect=Expect(verify=both(window_is("three", minimized=False, shown=True), in_front("three"))))
    key("Super+t", "keeps the window on top", "The window stays above the others", scene="t13", expect=Diff(delta=lambda before, after: on_top("three")(after)))
    key("Super+t", "and no longer", "It is a tile as the others", scene="t13", expect=Expect(verify=window_is("three", shown=True)))

    key("Super+Right", "the next tag", "Tag 6 shows", scene="t14", expect=Expect(verify=tags_are(TAG + 1)))
    key("Super+Left", "the tag before", "Tag 5 shows", scene="t14", expect=Expect(verify=tags_are(TAG)))
    key("Super+Escape", "back to the tag that showed before", "Tag 6 shows again", scene="t14", expect=Expect(verify=tags_are(TAG + 1)))
    key("Super+Escape", "and once more", "Tag 5 shows again", scene="t14", expect=Expect(verify=tags_are(TAG)))
    key("Super+Ctrl+6", "shows tag 6 beside this one", "The windows of both tags share the screen", scene="t14", expect=Expect(verify=tags_are(TAG, TAG + 1)))
    key("Super+Ctrl+6", "and hides it", "Only tag 5 shows", scene="t14", expect=Expect(verify=tags_are(TAG)))
    key("Super+Ctrl+Shift+6", "puts the window on tag 6 as well", "The window is on two tags", scene="t14", expect=Expect(verify=window_is("three", desks=[TAG, TAG + 1])))
    key("Super+Ctrl+Shift+6", "and takes it off", "The window is on tag 5 only", scene="t14", expect=Expect(verify=window_is("three", desks=[TAG])))

    def drag_the_grip():
        t.flush("grip")
        x, y, w, h = next(w["rect"] for w in S.call("tiling", "state.get")["windows"] if w["surface"] == surface("one"))
        t.drag(*S.centre(f"id:txg-{surface('three')}", O), x + w / 2, y + h / 2, seconds=0.8, hold=0.1)

    act("pointer", "Drags the grip of the window onto another tile", "The two change places", drag_the_grip, scene="t14", expect=Diff(delta=retiled))
    parts(t, S, key, wpctl_state)
    helper(t, S, act, surface, click, click_at)
    two_screens(t, S, act, key)
    three = surface("three")
    act("look", "The helper picks the third window", "It has the keyboard", lambda: t.call("tiling", "focus", {"surface": three}), scene="t17", expect=Expect(verify=in_front("three")))
    act("pointer", "Clicks the cross of the tile", "The window closes, two are left", lambda: click(f"id:txd-{three}"), scene="t17", wait=1.0, expect=Expect(gone=1))
    for left in ("one is left", "the tag is empty"):
        key("Super+Shift+c", f"closes the window, {left}", "The window goes", scene="t17", wait=1.0, expect=Expect(gone=1))


def on_top(app):
    """A check: no window is above the one of an app."""

    def check(after):
        all_of = windows(after)
        return [] if all_of[app]["z"] == max(w["z"] for w in all_of.values() if w.get("z") is not None) else [f"a window is above {app}"]

    return check


def other_focus(before, after):
    """A delta: another window of the tag has the keyboard."""
    was, now = focused(before), focused(after)
    return [] if now in APPS and now != was else [f"{now} has the keyboard, before {was}"]


def parts(t, S, key, wpctl_state):
    """Each key that opens a part of tiling, and the sound."""
    key("Super+s", "the settings of every look", "A sheet lists light or dark, sound, clock and motion", scene="t15", still="02-35-settings", opens=["tiling-settings"],
        expect=Expect(open=["tiling-settings"]))
    key("Escape", "shuts them", "The tiles are back", scene="t15", closes=["tiling-settings"], expect=Expect(open=[]))
    key("Super+Shift+s", "a screenshot of an area", "A notice names the file", scene="t15", wait=2.0, expect=Diff(delta=notice_is_new))
    S.dismiss_notices()
    key("Super+space", "the launcher", "The programs show over the tiles", scene="t15", wait=1.5, expect=Expect())
    key("Escape", "shuts it", "The tiles are back", scene="t15", wait=1.0, disconnects=["launcher"], expect=Expect(open=[]))
    key("Super+Shift+e", "the power menu", "Lock, Log out, Restart and Shut down stand in a menu", scene="t15", wait=1.5, expect=Expect())
    key("Escape", "shuts it", "The tiles are back", scene="t15", wait=1.0, disconnects=["launcher"], expect=Expect(open=[]))
    key("Super+Ctrl+r", "reads the settings file again", "Nothing moves: the file is the same", scene="t15", expect=Expect(verify=tags_are(TAG)))
    before = level(wpctl_state)
    key("XF86AudioRaiseVolume", "louder", "The sound follows and the bar shows the level", scene="t15",
        expect=Expect(verify=lambda after: [] if level(wpctl_state) > before else ["it is not louder"]))
    key("XF86AudioLowerVolume", "softer", "The level from before", scene="t15", expect=Expect(verify=volume_is(before, wpctl_state)))
    key("XF86AudioMute", "mute", "The bar shows no sound", scene="t15", expect=Expect(verify=muted(wpctl_state, True)))
    key("XF86AudioMute", "and sound again", "The bar shows the level", scene="t15", expect=Expect(verify=muted(wpctl_state, False)))
    key("XF86AudioMicMute", "the microphone off", "A notice says that no program hears it", scene="t15", wait=1.0, expect=Expect(verify=microphone_is(wpctl_state, False)))
    key("XF86AudioMicMute", "and on again", "The notice says that it is on", scene="t15", wait=1.0, expect=Expect(verify=microphone_is(wpctl_state, True)))
    S.dismiss_notices()


def helper(t, S, act, surface, click, click_at):
    """What a helper does to tiling for the person, by its methods."""

    def asks(method, description, expected, wait=0.8, still=None, opens=(), closes=(), expect=None, **params):
        act("look", description, expected, lambda: t.call("tiling", method, params), wait=wait, scene="t16", still=still, opens=opens, closes=closes, expect=expect)

    keys, sheet = "tiling-keys", "tiling-settings"
    asks("show_keys", "The helper shows the key list", "The list opens as by its key", opens=[keys], expect=Expect(open=[keys]))
    asks("hide_keys", "The helper hides it", "The tiles are back", closes=[keys], expect=Expect(open=[]))
    asks("show_settings", "The helper shows the settings", "The sheet opens as by its key", opens=[sheet], expect=Expect(open=[sheet]))
    asks("show_settings", "The helper hides them", "The tiles are back", closes=[sheet], expect=Expect(open=[]))
    asks("show_helper", "The helper opens its chat", "The chat opens and takes no keyboard: nobody asked for it", wait=1.2,
         expect=Expect(verify=both(shown("hud-chat-close"), in_front("three"))))
    act("pointer", "Clicks the cross of the chat", "The chat goes", lambda: click("id:hud-chat-close"), scene="t16", expect=Expect(verify=gone("hud-chat-close")))
    act("pointer", "Clicks the helper in the bar", "The chat opens with the keyboard", lambda: click_at(*HELPER), scene="t16", wait=1.2, expect=Expect(verify=shown("hud-chat-close")))
    act("key", "Escape shuts the chat", "The chat goes: it had the keyboard", lambda: t.tap("Escape", 0.4), scene="t16", expect=Expect(verify=gone("hud-chat-close")))
    one, two = surface("one"), surface("two")
    asks("focus", "The helper picks the first window", "It has the keyboard", surface=one, expect=Expect(verify=in_front("one")))
    asks("focus_next", "The helper picks the next window", "Another window has the keyboard", expect=Diff(delta=other_focus))
    asks("focus_prev", "The helper goes back by one", "The first window has it again", expect=Expect(verify=in_front("one")))
    asks("switch", "The construct asks for Alt+Tab over a face of its cube", "Another window has the keyboard", step="next", expect=Diff(delta=other_focus))
    asks("switch", "It lets go of Alt", "That window keeps it", step="choose", expect=Expect())
    asks("swap_master", "The helper gives the second window the large place", "The tiles change places", surface=two, expect=Diff(delta=retiled))
    asks("set_layout", "The helper sets the windows side by side", "The tiles share the screen evenly", layout="fair", gap=24, still="02-36-fair",
         expect=Diff(delta=retiled, verify=layout_is(S, "fair")))
    asks("next_layout", "The helper goes on to the next layout", "The tiles share the screen another way", expect=Diff(delta=retiled))
    asks("move_to_tag", "The helper puts a window on tag 6", "The window goes from this tag", surface=two, tag=TAG + 1, expect=Expect(verify=window_is("two", desks=[TAG + 1], shown=False)))
    asks("focus", "The helper asks for the window that nobody sees", "Tag 5 stays: the tag of the window only calls for it in the bar", surface=two, still="02-36b-urgent", expect=Expect(verify=tags_are(TAG)))
    act("key", "Super+u: goes to the window that calls", "Tag 6 shows, the window has the keyboard", lambda: t.key("Super+u"), scene="t16", expect=Expect(verify=both(tags_are(TAG + 1), in_front("two"))))
    asks("view_tag", "The helper shows tag 5", "The other two windows are there", tag=TAG, expect=Expect(verify=both(tags_are(TAG), window_is("two", shown=False))))
    asks("view_tag", "The helper shows tag 6", "The window is there alone", tag=TAG + 1, expect=Expect(verify=both(tags_are(TAG + 1), window_is("two", shown=True))))
    asks("move_to_tag", "The helper brings it back", "Tag 6 is empty", surface=two, tag=TAG, expect=Expect(verify=window_is("two", desks=[TAG], shown=False)))
    asks("view_tag", "The helper goes back to tag 5", "All three windows are there", tag=TAG, expect=Expect(verify=both(tags_are(TAG), window_is("two", shown=True))))
    asks("screencast.start", "The helper records the screen", "A notice tells it as long as it records", wait=3.0, still="02-37-recording",
         expect=Diff(delta=notice_is_new, verify=recording(S, "tiling", True)))
    act("key", "Super+Shift+Print: stops the recording", "A notice names the file", lambda: t.key("Super+Shift+Print"), wait=3.0, scene="t16",
        expect=Expect(verify=recording(S, "tiling", False)))
    asks("screencast.start", "The helper records once more", "It records", wait=3.0, expect=Expect(verify=recording(S, "tiling", True)))
    asks("screencast.stop", "The helper stops the recording", "A notice names the file", wait=3.0, expect=Expect(verify=recording(S, "tiling", False)))
    S.dismiss_notices()
    square = lambda after: [] if S.call("tiling", "settings.get")["look"]["radius"] == 0 else ["the corners are still round"]
    asks("settings.set", "The helper gives the tiles square corners", "The corners change at once and the file keeps them", look={"radius": 0}, still="02-38-square", expect=Expect(verify=square))
    asks("settings.reload", "The helper reads the settings file again", "Nothing changes: the file has the new corners", expect=Expect(verify=square))


def two_screens(t, S, act, key):
    """A second screen comes, takes a window and goes, as a laptop on its dock."""

    def outputs():
        return sorted(o["name"] for o in json.loads(S.ctl("outputs")))

    def screens_are(count):
        return lambda after: [] if len(after.states["tiling"]["desks"]) == count else [f"tiling has the screens {after.states['tiling']['desks']}"]

    def on(app, output):
        return lambda after: window_is(app, output=output, shown=True)(after)

    def plug():
        t.flush("plug")
        S.ctl("add-output", f"{WIDTH}x{HEIGHT}+{WIDTH}+0")

    act("look", "A second screen is plugged in", "It shows its own tags; the windows stay where they are", plug, scene="t18", wait=2.0, expect=Expect(verify=both(screens_are(2), on("three", O))))
    other = next(name for name in outputs() if name != O)
    app = focused_app(S)
    key("Super+o", "the window goes to the other screen", "It fills the second screen and keeps the keyboard", scene="t18", wait=1.2, expect=Expect(verify=both(on(app, other), in_front(app))))
    key("Super+Ctrl+k", "the screen before", "A window of the first screen has the keyboard", scene="t18", expect=Diff(delta=other_focus))
    key("Super+Ctrl+j", "the next screen", "The window of the second screen has it again", scene="t18", expect=Expect(verify=in_front(app)))

    def unplug():
        t.flush("unplug")
        S.ctl("remove-output", other)

    act("look", "The second screen is unplugged", "Its window is back on the first screen, none is lost", unplug, scene="t18", wait=2.0,
        expect=Expect(gone=0, verify=both(screens_are(1), window_is(app, output=O))))


def focused_app(S):
    """The app that has the keyboard now."""
    has = S.call("tiling", "state.get")["focus"]["surface"]
    return S.query(f"id:{has}")[0]["surface"]["app_id"]
