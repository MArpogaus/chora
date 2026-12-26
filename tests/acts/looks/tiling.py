"""The acts of tiling. The door acts: the key list (tests/doors keys-key, keys-alias)."""

from common import door_acts, helper_acts, keysheet_acts, notice_acts, window_acts
from harness import Expect, key


def shows_tag(tag):
    """A check: the output shows this tag alone."""

    def check(after):
        shown = [d.get("shown") for d in (after.states.get("tiling") or {}).get("desks", [])]
        return [] if shown == [[tag]] else [f"the output shows {shown}, expected tag {tag}"]

    return check


def tag_acts(s):
    """The keys go to the next tag and back, one at a time."""
    for keys, name, tag in (("Super+Right", "next", 2), ("Super+Right", "next", 3), ("Super+Left", "previous", 2), ("Super+Left", "previous", 1)):
        s.act(f"{keys} shows the {name} tag, {tag}", [key(keys)], expect=Expect(verify=shows_tag(tag)))


def run(s):
    """A window opens and closes; the tags turn; the key list opens and shuts."""
    window_acts(s)
    tag_acts(s)
    door_acts(s, "tiling-keys", "Escape")
    keysheet_acts(s, "tiling-keys", "Escape")
    notice_acts(s)
    helper_acts(s)
