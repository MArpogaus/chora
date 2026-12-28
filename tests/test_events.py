#!/usr/bin/python3
"""A plugin asks the core for each event that its code handles.

The core sends an event only to who subscribed to it. An arm of a match for
an event that the plugin never named is dead code, and no unit test sees
that, because a unit test hands the event over itself. The core sends the
events in UNASKED without a subscription, to the holder of a grab and to the
owner of a method.

Usage: python3 -I tests/test_events.py [-v]
"""

import pathlib
import re
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
UNASKED = {"input.button", "input.key", "input.moved", "method.called"}
RENAMED = re.compile(r'#\[serde\(rename = "([^"]+)"\)\]\s*(?:#\[[^\]]*\]\s*)*(\w+)')
TESTS = re.compile(r"#\[cfg\(test\)\]\s*mod \w+ \{.*", re.S)


def names_of_events():
    """The name on the wire of each variant of the enum Event."""
    text = (ROOT / "crates/chora-scene/src/event.rs").read_text(encoding="utf-8")
    return {variant: name for name, variant in RENAMED.findall(text)}


def unheard(source, names):
    """The events that a source handles and does not name in a string."""
    handled = {names[v] for v in re.findall(r"\bEvent::(\w+)", source) if v in names}
    asked = set(re.findall(r'"([a-z]+\.[a-z_.*]+)"', source))
    asked |= {name for name in handled if name.split(".")[0] + ".*" in asked}
    return handled - asked - UNASKED


def source_of(plugin):
    """The sources of a plugin without its tests."""
    files = [f for f in sorted(plugin.glob("src/**/*.rs")) if "test" not in str(f.relative_to(plugin))]
    return "\n".join(TESTS.sub("", f.read_text(encoding="utf-8")) for f in files)


class Events(unittest.TestCase):
    def test_each_plugin_asks_for_what_it_handles(self):
        names = names_of_events()
        for manifest in sorted(ROOT.glob("plugins/*/Cargo.toml")):
            with self.subTest(plugin=manifest.parent.name):
                self.assertEqual(unheard(source_of(manifest.parent), names), set())

    def test_an_arm_without_a_subscription_is_found(self):
        names = names_of_events()
        arm = "Event::PointerLeft { node } => {}, Event::InputKey { .. } => {}"
        self.assertEqual(unheard(arm, names), {"pointer.left"})
        self.assertEqual(unheard(arm + '"pointer.left"', names), set())
        self.assertEqual(unheard(arm + '"pointer.*"', names), set())


if __name__ == "__main__":
    unittest.main()
