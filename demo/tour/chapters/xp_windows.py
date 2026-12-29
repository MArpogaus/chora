"""The second half of chapter xp: two windows, each way to move them, the keys that open a part of xp, each
dialog of the Control Panel, and what a helper can do.

`run(t, S, L)` plays on a session of xp with nothing open and leaves nothing open; the settings of xp are the
file `settings_file(L)`, beside the shared ones, as in a session of a person."""

import json
import os
import re

from chapters.checks import *
from harness import Expect
from invariants import reported_texts
from launch import CONTENT

O = "HEADLESS-1"
APPS = ["Letters", "Pictures"]


def settings_file(L):
    """The settings of xp in the session of a tour, where a person has them."""
    folder = f"{L.dir}/config/chora"
    os.makedirs(folder, exist_ok=True)
    return f"{folder}/chora-xp.yaml"


def clock_shows(want):
    """A check: the taskbar has the time in its tray, or it has none."""

    def check(after):
        tray = [run["text"] for _, run in reported_texts(after) if run["node"] == f"xp-tray-{O}"]
        has = any(re.match(r"\d+:\d\d", text) for text in tray)
        return [] if has == want else [f"the clock {'is missing' if want else 'still shows'}"]

    return check


def windows(snap):
    """The windows of xp by their app, as its state tells them."""
    return {w.get("app_id"): w for w in snap.states["xp"]["windows"]}


def window_is(app, **fields):
    """A check: the window of an app has these fields in the state of xp."""

    def check(after):
        got = windows(after).get(app)
        if got is None:
            return [f"no window {app}"]
        return [f"{app}: {key} is {got.get(key)!r}, expected {want!r}" for key, want in fields.items() if got.get(key) != want]

    return check


def in_front(app):
    """A check: the window of an app has the keyboard."""

    def check(after):
        has = (after.states["xp"].get("focus") or {}).get("surface")
        return [] if has == windows(after)[app]["surface"] else [f"{app} has not the keyboard, {has} has"]

    return check


def wider(app):
    """A delta: the window of an app grew."""

    def delta(before, after):
        was, now = (windows(s)[app]["rect"][2:] for s in (before, after))
        return [] if now[0] > was[0] and now[1] > was[1] else [f"{app} did not grow: {was} to {now}"]

    return delta


def setting_is(session, key, want):
    """A check: a setting of the system, as `choractl get` tells it."""

    def check(after):
        got = json.loads(session.ctl("get", key))
        return [] if got == want else [f"{key} is {got}, expected {want}"]

    return check


def program(folder, name, app, kind="page"):
    """A stand-in program of the session: a window with the name of the app that draws `kind` of demo/content.py."""
    path = os.path.join(folder, name)
    with open(path, "w", encoding="utf-8") as f:
        f.write(f"#!/bin/sh\nexec foot --app-id={app} --title={app} --window-size-pixels=420x240 -o colors-dark.background=1a1b26 -o pad=8x6 -e python3 -I {CONTENT} --follow {kind}\n")
    os.chmod(path, 0o755)


def run(t, S, L):
    stub, wpctl_state = f"{L.dir}/stub", f"{L.dir}/stub/wpctl.state"

    def aim(node):
        t.flush("aim")
        c = S.centre(f"id:{node}", O)
        if c is None:
            raise RuntimeError(f"no node {node}")
        return c

    def surface(app):
        t.flush("surface")
        return next(w["surface"] for w in S.call("xp", "state.get")["windows"] if w["app_id"] == app)

    def click(node):
        t.reach(*aim(node))
        t.click()

    def act(kind, description, expected, do, wait=0.6, **more):
        t.act(kind, description, expected, settle=0.3, lead=0.1, capture="Q", **more)
        do()
        t.wait(wait)
        t.done()

    for app, kind in zip(APPS, ("notes", "mosaic 5")):
        program(stub, app.lower(), app, kind)
        act("look", f"The window {app} opens", "It opens in front, with its button in the taskbar", lambda: S.ctl("run", app.lower()), wait=2.5,
            scene="x13", still=f"01-21-{app.lower()}", expect=Expect(new_window={"app_id": app, "owner": "xp", "focused": True}))
    letters, pictures = map(surface, APPS)

    act("key", "Alt+Tab: back to the window before", "The other window comes to the front and has the keyboard", lambda: t.key("Alt+Tab"),
        scene="x13", still="01-22-alt-tab", expect=Expect(verify=in_front("Letters")))
    act("key", "Alt+Shift+Tab: the switcher the other way round", "The first window is in front again", lambda: t.key("Alt+Shift+Tab"),
        scene="x13", expect=Expect(verify=in_front("Pictures")))
    act("pointer", "Clicks the button Minimize", "The window goes into its taskbar button; the window below has the keyboard", lambda: click(f"xp-min-{pictures}"), wait=1.2,
        scene="x14", still="01-23-minimized", expect=Expect(verify=both(window_is("Pictures", minimized=True, shown=False), in_front("Letters"))))
    act("pointer", "Clicks the taskbar button", "The window comes back in front", lambda: click(f"xp-task-{pictures}-{O}"), wait=1.2,
        scene="x14", expect=Expect(verify=both(window_is("Pictures", minimized=False, shown=True), in_front("Pictures"))))
    act("pointer", "Clicks the button Maximize", "The window fills the desktop above the taskbar", lambda: click(f"xp-max-{pictures}"), wait=1.2,
        scene="x14", still="01-24-maximized", expect=Diff(delta=wider("Pictures"), verify=window_is("Pictures", maximized=True)))
    act("pointer", "Clicks the button again", "The window has its size and place from before", lambda: click(f"xp-max-{pictures}"), wait=1.2,
        scene="x14", expect=Expect(verify=window_is("Pictures", maximized=False)))

    def pull_the_corner():
        t.flush("corner")
        x, y, w, h = next(w["rect"] for w in S.call("xp", "state.get")["windows"] if w["surface"] == pictures)
        t.drag(x + w - 2, y + h - 2, x + w + 90, y + h + 60, seconds=0.8, hold=0.1)

    act("pointer", "Pulls the lower right corner", "The window grows with the pointer", pull_the_corner,
        scene="x14", expect=Diff(delta=wider("Pictures")))
    act("key", "Super+D: shows the desktop", "Both windows go", lambda: t.key("Super+d"), wait=1.2,
        scene="x15", still="01-25-desktop", expect=Expect(verify=both(*(window_is(a, minimized=True) for a in APPS))))
    act("key", "Super+D again", "Both windows come back", lambda: t.key("Super+d"), wait=1.2,
        scene="x15", expect=Expect(verify=both(*(window_is(a, minimized=False) for a in APPS))))
    here = S.call("xp", "state.get")["desks"][0]["shown"][0]
    act("key", "Ctrl+Alt+Shift+Right: takes the window along to the next desktop", "The desktop turns and the window comes with it", lambda: t.key("Ctrl+Alt+Shift+Right"), wait=1.4,
        scene="x15", expect=Expect(verify=window_is("Pictures", desks=[here + 1], shown=True)))
    act("key", "Ctrl+Alt+Shift+Left: and back", "The window is on the desktop it came from", lambda: t.key("Ctrl+Alt+Shift+Left"), wait=1.4,
        scene="x15", expect=Expect(verify=window_is("Pictures", desks=[here], shown=True)))

    def by_an_agent(method, app, target):
        t.call("xp", method, {"surface": target})

    act("look", "The helper puts a window away", "The window goes into its taskbar button", lambda: by_an_agent("minimize", "Letters", letters), wait=1.2,
        scene="x16", expect=Expect(verify=window_is("Letters", minimized=True)))
    act("look", "The helper brings it back", "The window shows again", lambda: by_an_agent("restore", "Letters", letters), wait=1.2,
        scene="x16", expect=Expect(verify=window_is("Letters", minimized=False)))
    def switched(step):
        t.call("xp", "switch", {"step": step})
        t.wait(0.4)
        t.call("xp", "switch", {"step": "choose"})

    act("look", "The construct asks for Alt+Tab over a face of its cube", "The other window comes to the front and has the keyboard", lambda: switched("next"),
        scene="x16", expect=Expect(verify=in_front("Pictures")))
    act("look", "And the other way round", "The first window is in front again", lambda: switched("previous"),
        scene="x16", expect=Expect(verify=in_front("Letters")))
    act("look", "The helper brings the other window to the front", "That window has the keyboard", lambda: by_an_agent("activate", "Pictures", pictures),
        scene="x16", expect=Expect(verify=in_front("Pictures")))
    act("key", "Alt+F4: closes the window in front", "The window goes; the other one has the keyboard", lambda: t.key("Alt+F4"), wait=1.0,
        scene="x16", expect=Expect(gone=1, verify=in_front("Letters")))
    act("pointer", "Clicks the button Close of the last one", "No window is left", lambda: click(f"xp-close-{letters}"), wait=1.0,
        scene="x16", still="01-26-closed", expect=Expect(gone=1))
    program(stub, "thunar", "Thunar")
    keys(t, act, wpctl_state)
    dialogs(t, S, act, click)
    helper(t, S, L, act)


def keys(t, act, wpctl_state):
    """Each key that opens a part of xp, and Escape, which shuts it."""
    parts = [
        ("Ctrl+Escape", "the Start menu", "xp-menu", "27-start"),
        ("Super+F1", "Help on its key list", "xp-dlg-help", "28-help"),
        ("Super+comma", "the Control Panel", "xp-dlg-control", "29-control-panel"),
        ("Super+Shift+e", "Turn Off Computer", "xp-session", "30-turn-off"),
    ]
    for key, what, node, still in parts:
        act("key", f"{key}: opens {what}", "It opens over the desktop", lambda: t.key(key), wait=1.0,
            scene="x17", still=f"01-{still}", opens=[node], expect=Expect(open=[node]))
        act("key", f"Escape shuts {what}", "The desktop is as before", lambda: t.tap("Escape", 0.4),
            scene="x17", closes=[node], expect=Expect(open=[]))
    act("key", "Super+A: opens the chat with the helper", "The chat stands at the bottom right", lambda: t.key("Super+a"), wait=1.0,
        scene="x18", still="01-31-chat", expect=Expect(verify=shown("hud-chat-close")))
    act("key", "Escape shuts the chat", "The chat goes", lambda: t.tap("Escape", 0.4),
        scene="x18", expect=Expect(verify=gone("hud-chat-close")))
    act("key", "Super+Space: opens the Run box", "The Run box stands over the desktop", lambda: t.key("Super+space"), wait=1.5,
        scene="x18", still="01-32-run", expect=Expect())
    act("key", "Escape shuts the Run box", "The desktop is as before", lambda: t.tap("Escape", 0.4),
        scene="x18", disconnects=["launcher"], expect=Expect(open=[]))
    act("key", "Super+E: opens the file manager", "The window of the files opens in front", lambda: t.key("Super+e"), wait=2.5,
        scene="x18", still="01-33-files", expect=Expect(new_window={"app_id": "Thunar", "owner": "xp", "focused": True}))
    act("key", "Alt+F4 closes it", "The desktop is empty", lambda: t.key("Alt+F4"), wait=1.0,
        scene="x18", expect=Expect(gone=1))
    before = level(wpctl_state)
    for key, description, check in [
        ("XF86AudioRaiseVolume", "The key Louder", lambda after: [] if level(wpctl_state) > before else ["it is not louder"]),
        ("XF86AudioLowerVolume", "The key Softer", volume_is(before, wpctl_state)),
        ("XF86AudioMute", "The key Mute", muted(wpctl_state, True)),
        ("XF86AudioMute", "The key Mute again", muted(wpctl_state, False)),
    ]:
        act("key", description, "The sound follows and the level shows", lambda: t.key(key), wait=1.0,
            scene="x19", expect=Expect(verify=check))
    for description, hears in [("The key Microphone", False), ("The key Microphone again", True)]:
        act("key", description, "A notice says what holds now", lambda: t.key("XF86AudioMicMute"), wait=1.0,
            scene="x19", expect=Expect(verify=microphone_is(wpctl_state, hears)))
    t.s.dismiss_notices()


PANEL = "xp-dlg-control"


def dialogs(t, S, act, click):
    """Each dialog of the Control Panel, by the way that a person takes to it. Add or Remove Programs opens
    its dialog at once: the panel stays on its categories, and the next one needs no Back."""

    def part(dialog, name):
        return f"xp-dlg-{dialog}-content-c-{name}"

    def press(*names, dialog="control"):
        for name in names:
            click(part(dialog, name))
            t.wait(0.4)

    def twice(name):
        click(part("control", name))
        t.wait(0.1)
        t.click()

    def shows(description, expected, do, dialog, under=(), still=None):
        node = f"xp-dlg-{dialog}"
        act("pointer", description, expected, do, wait=1.0, scene="x20", still=still, opens=[node], expect=Expect(open=[node, *under]))

    def shuts(description, expected, dialog, under=(), verify=None, *names):
        act("pointer", description, expected, lambda: press(*names, dialog=dialog), wait=1.0, scene="x20", closes=[f"xp-dlg-{dialog}"],
            expect=Expect(open=list(under), verify=verify))

    display, taskbar = "xp-dlg-display", "xp-dlg-taskbar"
    act("key", "Super+Comma: the Control Panel once more", "It opens on its categories", lambda: t.key("Super+comma"), wait=1.0,
        scene="x20", still="01-34-control-panel", opens=[PANEL], expect=Expect(open=[PANEL]))
    shows("Appearance and Themes, Change the effects and dark mode", "Display Properties opens on its tab Appearance",
          lambda: press("category-0", "task-1"), "display", [PANEL], "01-35-display")
    shows("Clicks Effects", "The dialog Effects opens over it", lambda: press("effects", dialog="display"), "effects", [display, PANEL], "01-36-effects")
    shuts("Chooses dark mode, OK", "The desktop turns dark at once", "effects", [display, PANEL], setting_is(S, "appearance.dark", True), "dark", "ok")
    t.still("01-37-dark")
    shuts("OK in Display Properties", "The dialog closes", "display", [PANEL], None, "ok")
    act("look", "The helper turns the light on again", "The desktop is light: one setting for every look", lambda: (t.flush("light"), S.ctl("set", "appearance.dark", "false")), wait=1.5,
        scene="x20", expect=Expect(verify=setting_is(S, "appearance.dark", False)))
    shows("Double click on Taskbar and Start Menu", "Taskbar and Start Menu Properties opens", lambda: twice("item-1"), "taskbar", [PANEL], "01-38-taskbar")
    act("pointer", "Takes the clock off the taskbar, Apply", "The clock goes, the dialog stays", lambda: press("clock", "apply", dialog="taskbar"), wait=1.0,
        scene="x20", expect=Expect(open=[taskbar, PANEL], verify=clock_shows(False)))
    act("pointer", "Puts it back, Apply", "The clock is there again", lambda: press("clock", "apply", dialog="taskbar"), wait=1.0,
        scene="x20", expect=Expect(open=[taskbar, PANEL], verify=clock_shows(True)))
    shows("The tab Start Menu, Customize", "Customize Start Menu opens over it", lambda: press("tab-1", "customize-start", dialog="taskbar"), "start", [taskbar, PANEL], "01-39-customize")
    shuts("Cancel", "The dialog closes", "start", [taskbar, PANEL], None, "cancel")
    shuts("Cancel", "The dialog closes", "taskbar", [PANEL], None, "cancel")
    for category, item, dialog, title in [
        (1, None, "defaults", "Set Program Access and Defaults"),
        (2, "item-0", "datetime", "Date and Time Properties"),
        (3, "item-0", "sound", "Sounds and Audio Devices Properties"),
    ]:
        def go():
            if category != 2:
                press("back")
            press(f"category-{category}")
            if item:
                twice(item)

        shows(f"The next category: {title}", "Its dialog opens", go, dialog, [PANEL], f"01-4{category}-{dialog}")
        shuts("Cancel", "The dialog closes", dialog, [PANEL], None, "cancel")
    act("key", "Escape shuts the Control Panel", "The desktop is as before", lambda: t.tap("Escape", 0.4),
        scene="x20", closes=[PANEL], expect=Expect(open=[]))

    def right_click():
        t.reach(700, 300)
        t.click(273)

    act("pointer", "Right click on the desktop", "The menu of the desktop opens", right_click,
        scene="x21", still="01-44-desktop-menu", opens=["xp-ctx"], expect=Expect(open=["xp-ctx"]))
    act("key", "Escape shuts the menu", "The desktop is as before", lambda: t.tap("Escape", 0.4),
        scene="x21", closes=["xp-ctx"], expect=Expect(open=[]))


def helper(t, S, L, act):
    """What a helper does to xp for the person, by its methods."""
    act("look", "The helper opens the Start menu", "The menu opens as by a click", lambda: t.call("xp", "start_menu", {"open": True}), wait=1.0,
        scene="x22", opens=["xp-menu"], expect=Expect(open=["xp-menu"]))
    act("look", "The helper shuts it", "The desktop is as before", lambda: t.call("xp", "start_menu", {"open": False}),
        scene="x22", closes=["xp-menu"], expect=Expect(open=[]))

    def edit():
        with open(settings_file(L), "a", encoding="utf-8") as f:
            f.write("taskbar:\n  pager: false\n")
        t.call("xp", "settings.reload")

    def no_pager(after):
        return [] if S.call("xp", "settings.get")["taskbar"]["pager"] is False else ["xp still has its pager"]

    act("look", "The settings file loses the desk buttons, and the bar follows at once", "The buttons of the desktops go from the taskbar", edit, wait=1.0,
        scene="x22", still="01-45-no-pager", expect=Expect(verify=no_pager))

    act("look", "The helper records the screen", "A notice tells it as long as it records", lambda: t.call("xp", "screencast.start"), wait=3.0,
        scene="x23", still="01-46-recording", expect=Diff(delta=notice_is_new, verify=recording(S, "xp", True)))
    act("key", "Super+Shift+Print: stops the recording", "A notice names the file", lambda: t.key("Super+Shift+Print"), wait=3.0,
        scene="x23", still="01-47-recorded", expect=Expect(verify=recording(S, "xp", False)))
    act("look", "The helper records once more", "It records", lambda: t.call("xp", "screencast.start"), wait=3.0,
        scene="x23", expect=Expect(verify=recording(S, "xp", True)))
    act("look", "The helper stops the recording", "A notice names the file", lambda: t.call("xp", "screencast.stop"), wait=3.0,
        scene="x23", expect=Expect(verify=recording(S, "xp", False)))
    S.dismiss_notices()
