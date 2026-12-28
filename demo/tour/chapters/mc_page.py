"""The second half of chapter mc: each key of the page, and what a helper can do to it.

`run(t, S, L)` starts and ends on the first page."""

from chapters.checks import *
from harness import Expect

O = "HEADLESS-1"
KEYS, SETTINGS = "mc-keys", "mc-settings"


def run(t, S, L):
    stub = f"{L.dir}/stub/wpctl.state"

    def act(kind, description, expected, do, wait=0.9, scene="m11", **more):
        t.act(kind, description, expected, settle=0.3, lead=0.1, capture="Q", scene=scene, **more)
        do()
        t.wait(wait)
        t.done()

    def key(name, description, expected, **more):
        act("key", f"{name}: {description}", expected, lambda: t.key(name) if "+" in name or name.startswith("XF86") else t.hold(name, 0.1), **more)

    def asks(method, description, expected, wait=0.9, scene="m14", still=None, opens=(), closes=(), disconnects=(), expect=None, **params):
        act("look", description, expected, lambda: t.call("mc", method, params), wait=wait, scene=scene, still=still, opens=opens, closes=closes, disconnects=disconnects, expect=expect)

    pages(S, key)
    regions(S, key)
    dialogs(S, key, stub)
    helper(t, S, key, asks)


def page(S, name):
    """A check: mc shows this page."""

    def check(_after):
        got = S.call("mc", "scene.list")["current"]
        return [] if got == name else [f"the page is {got}, expected {name}"]

    return check


def pages(S, key):
    """The keys that turn to a page."""
    key("Super+Right", "the next page", "The second page", expect=Expect(verify=page(S, "morning")))
    key("Super+Left", "the page before", "The first page", expect=Expect(verify=page(S, "agenda")))
    key("Super+o", "all pages", "A list of the pages by number", still="03-20-overview", expect=Expect(verify=page(S, "overview")))
    key("Super+Home", "the first page", "The agenda", expect=Expect(verify=page(S, "agenda")))
    key("Super+Return", "the terminal", "A page that is a terminal, which has the keyboard", wait=2.5, still="03-21-terminal",
        expect=Expect(new_window={"app_id": "foot", "owner": "mc", "focused": True}, verify=page(S, "terminal")))
    key("XF86Back", "back, on the remote", "The page has the keyboard, no longer the terminal", expect=Expect(focus="mc", verify=lambda after: [] if not after.states["mc"]["focus"].get("surface") else ["the terminal still has the keyboard"]))
    key("XF86HomePage", "home, on the remote", "The agenda", expect=Expect(gone=0, verify=page(S, "agenda")))


def region(name, want):
    """A check: a region of the page shows, or it does not."""

    def check(after):
        got = any(f"-{name}-" in str(n.get("id")) and n.get("visible") and n.get("rects") and n.get("kind") in ("text", "image") for n in after.nodes)
        return [] if got is want else [f"the region {name} shows: {got}, expected {want}"]

    return check


def regions(S, key):
    """The keys that show and hide the parts around the page."""
    for name, what in (("Super+Up", "header"), ("Super+Down", "footer")):
        key(name, f"hides the {what}", "The page has one line more", scene="m12", expect=Expect(verify=region(what, False)))
        key(name, "and back", f"The {what} shows again", scene="m12", expect=Expect(verify=region(what, True)))


def dialogs(S, key, stub):
    """Each key that opens something over the page, and the sound."""
    key("Super+comma", "the settings of every look", "Light or dark, sound, clock and motion", scene="m13", still="03-23-settings", opens=[SETTINGS], expect=Expect(open=[SETTINGS]))
    key("Escape", "shuts them", "The page is back", scene="m13", closes=[SETTINGS], expect=Expect(open=[]))
    key("Super+space", "the launcher", "The programs show over the page", scene="m13", wait=1.5, expect=Expect())
    key("Escape", "shuts it", "The page is back", scene="m13", wait=1.0, disconnects=["launcher"], expect=Expect(open=[]))
    key("Super+Shift+e", "the power menu", "Lock, Log out, Restart and Shut down stand in a menu", scene="m13", wait=1.5, expect=Expect())
    key("Escape", "shuts it", "The page is back", scene="m13", wait=1.0, disconnects=["launcher"], expect=Expect(open=[]))
    key("Super+a", "the chat of the helper", "The chat opens in the column", scene="m13", wait=1.2, expect=Expect(verify=shown("hud-chat")))
    key("Escape", "shuts it", "The page is back", scene="m13", expect=Expect(verify=gone("hud-chat")))
    key("Super+Print", "a screenshot", "A notice names the file", scene="m13", wait=2.0, expect=Diff(delta=notice_is_new, verify=picture_is_saved(S)))
    S.dismiss_notices()
    before = level(stub)
    key("XF86AudioLowerVolume", "softer", "The level shows for a moment", scene="m13", expect=Expect(verify=lambda after: [] if level(stub) < before else ["it is not softer"]))
    key("XF86AudioRaiseVolume", "louder", "The level from before", scene="m13", expect=Expect(verify=volume_is(before, stub)))
    key("XF86AudioMute", "mute", "No sound", scene="m13", expect=Expect(verify=muted(stub, True)))
    key("XF86AudioMute", "and sound again", "The level shows", scene="m13", expect=Expect(verify=muted(stub, False)))
    key("XF86AudioMicMute", "the microphone off", "A notice says that no program hears it", scene="m13", wait=1.0, expect=Expect(verify=microphone_is(stub, False)))
    key("XF86AudioMicMute", "and on again", "The notice says that it is on", scene="m13", wait=1.0, expect=Expect(verify=microphone_is(stub, True)))
    S.dismiss_notices()


def says(S, text, want=True):
    """A check: a text of the page has these words."""

    def check(after):
        got = any(text in str((n.get("meta") or {}).get("text") or n.get("text") or "") for n in after.nodes if n.get("visible") and n.get("rects"))
        return [] if got is want else [f"the page says {text!r}: {got}, expected {want}"]

    return check


def helper(t, S, key, asks):
    """What a helper does to the page for the person, by its methods."""
    names = lambda: [a["name"] for a in S.call("mc", "agent.list")["agents"]]
    working = lambda want: lambda after: [] if ("Coder" in names()) is want else [f"the helpers are {names()}"]
    asks("agent.set", "A helper starts and tells its task", "Its name stands in the column with the sign of work", name="Coder", state="working", task="Tidies the notes", expect=Expect(verify=both(working(True), says(S, "Coder"))))
    asks("agent.focus", "The helper shows itself alone", "The page of the helpers with this one and its task", name="Coder", still="03-24-helper", expect=Expect(verify=both(page(S, "agents"), says(S, "Tidies the notes"))))
    asks("agent.list", "The helper asks who works", "It gets the helpers", expect=Expect(verify=working(True)))
    asks("agent.remove", "The helper is done and goes", "Its name is gone", name="Coder", expect=Expect(verify=working(False)))
    key("Super+Home", "the first page", "The agenda", scene="m14", expect=Expect(verify=page(S, "agenda")))

    asks("content.set", "The helper sets the notes", "The notes have a line", content="notes", title="Notes", lines=["Call Anna"], expect=Expect(verify=lambda after: [] if "Call Anna" in S.call("mc", "region.list")["contents"]["notes"]["text"] else ["no line in the notes"]))
    asks("content.add", "The helper adds a line", "The notes have two lines", content="notes", line="Buy olive oil", expect=Expect(verify=lambda after: [] if "Buy olive oil" in S.call("mc", "region.list")["contents"]["notes"]["text"] else ["no second line"]))
    asks("region.put", "The helper puts the notes into the column at the left", "They have a place", content="notes", region="left", slot=0, expect=Expect())
    asks("region.toggle", "The helper shows the left column", "The notes stand beside the page", region="left", shown=True, still="03-25-notes", expect=Expect(verify=both(region("left", True), says(S, "Buy olive oil"))))
    asks("region.list", "The helper asks what shows where", "It gets each region", expect=Expect(verify=says(S, "Buy olive oil")))
    asks("region.toggle", "The helper hides the left column", "The page is as before", region="left", shown=False, expect=Expect(verify=region("left", False)))
    asks("region.solo", "The helper shows the notes alone from below", "The notes stand in the drawer", content="notes", region="drawer", shown=True, expect=Expect(verify=both(region("drawer", True), says(S, "Buy olive oil"))))
    asks("region.solo", "The helper takes them away", "The page is as before", content="notes", region="drawer", shown=False, expect=Expect(verify=region("drawer", False)))

    asks("notify.push", "The helper tells something", "A notice shows", title="Dinner is ready", expect=Diff(delta=notice_is_new))
    asks("notify.clear", "The helper takes the notice back", "It is gone", expect=Expect(verify=says(S, "Dinner is ready", False)))

    scenes = lambda *want: lambda after: [f"no page {n}" for n in want if n not in S.call("mc", "scene.list")["scenes"]]
    panels = [{"id": "lead", "cell": [0, 0, 2, 1], "title": "Shopping", "lines": ["Oil", "Garlic"]}]
    asks("scene.save", "The helper makes a new page", "The page is in the list", name="shopping", panels=panels, expect=Expect(verify=scenes("shopping")))
    asks("scene.rename", "The helper gives it another name", "The page has the new name", name="shopping", to="market", expect=Expect(verify=scenes("market")))
    asks("scene.show", "The helper turns to it", "The page shows its list", name="market", still="03-26-market", expect=Expect(verify=both(page(S, "market"), says(S, "Garlic"))))
    asks("app.open", "The helper opens a program", "It fills a page of its own", command="foot --app-id=pad", wait=2.5, expect=Expect(new_window={"app_id": "pad", "owner": "mc"}))
    t.flush("page")
    opened = S.call("mc", "scene.list")["current"]
    asks("pane.focus", "The helper gives the program the keyboard", "The program has it", name=opened, expect=Expect(verify=lambda after: [] if after.states["mc"]["focus"].get("surface") else ["the program has no keyboard"]))
    key("Super+x", "closes the program", "Its window goes", scene="m14", wait=1.5, expect=Expect(gone=1))

    asks("screencast.start", "The helper records the screen", "The page tells it as long as it records", wait=3.0, expect=Expect(verify=recording(S, "mc", True)))
    key("Super+Shift+Print", "stops the recording", "A notice names the file", scene="m14", wait=3.0, expect=Expect(verify=recording(S, "mc", False)))
    asks("screencast.start", "The helper records once more", "It records", wait=3.0, expect=Expect(verify=recording(S, "mc", True)))
    asks("screencast.stop", "The helper stops the recording", "A notice names the file", wait=3.0, expect=Expect(verify=recording(S, "mc", False)))
    S.dismiss_notices()
    hours = lambda want: lambda after: [] if S.call("mc", "settings.get")["chapter"]["layout"] == want else ["the head is as before"]
    asks("settings.set", "The helper hides the head of the pages", "The number and the title go", chapter={"layout": "none"}, expect=Expect(verify=hours("none")))
    asks("settings.reload", "The helper reads the settings file again", "Nothing changes: the file has it", expect=Expect(verify=hours("none")))
    asks("settings.set", "The helper shows the head again", "The number and the title are back", chapter={"layout": "number"}, expect=Expect(verify=hours("number")))
    key("Super+Home", "the first page", "The agenda", scene="m14", expect=Expect(verify=page(S, "agenda")))
