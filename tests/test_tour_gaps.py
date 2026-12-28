#!/usr/bin/python3
"""The tests of demo/tour/gaps.py: what a look can do and its tour does not show.

Usage: python3 tests/test_tour_gaps.py
"""

import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "demo" / "tour"))
import gaps  # noqa: E402

KEYS = {"Super+F1": "keys", "Super+slash": "keys", "Alt+Tab": {"switch": "next"}, "Super+x": None}
METHODS = [{"client": "xp", "name": "activate"}, {"client": "mc", "name": "page.open"}]


def line(who, act):
    return f"2026-12-26T20:19:29.234037Z DEBUG chora_kit::acts: {who} {act}"


class Gaps(unittest.TestCase):
    def setUp(self):
        self.can = gaps.able({"bindings": KEYS}, METHODS, "xp", ["xp-menu"])

    def test_a_look_can_do_its_actions_its_methods_and_its_dialogs(self):
        self.assertEqual(sorted(self.can), ["action keys", "action switch next", "method activate", "open xp-menu"])
        self.assertEqual(self.can["action keys"], {"key Super+F1", "key Super+slash"})

    def test_the_keys_of_nine_tags_are_one_action_and_mod_is_the_key_of_the_settings(self):
        keys = {"MOD+1": {"view_tag": 1}, "MOD+2": {"view_tag": 2}, "MOD+l": {"inc_masters": 1}, "MOD+h": {"inc_masters": -1}}
        can = gaps.able({"bindings": keys, "modifier": "Alt"}, [], "tiling")
        self.assertEqual(sorted(can), ["action inc_masters", "action inc_masters less", "action view_tag"])
        self.assertEqual(can["action view_tag"], {"key Alt+1", "key Alt+2"})

    def test_one_of_the_keys_of_an_action_shows_it(self):
        done = {"key Super+slash", "key Alt+Tab", "method activate", "open xp-menu"}
        self.assertEqual(gaps.gaps(self.can, done, {}), [])

    def test_what_no_act_shows_is_a_gap_unless_it_has_a_reason(self):
        done = {"key Super+F1", "key Alt+Tab", "open xp-menu"}
        self.assertEqual(gaps.gaps(self.can, done, {}), ["not shown: method activate (method activate)"])
        self.assertEqual(gaps.gaps(self.can, done, {"method activate": "why"}), [])

    def test_a_reason_that_nothing_needs_is_a_gap_too(self):
        done = {"key Super+F1", "key Alt+Tab", "method activate", "open xp-menu"}
        reasons = {"method activate": "why", "method gone": "why"}
        self.assertEqual(
            gaps.gaps(self.can, done, reasons),
            [
                "shown, but listed as unshown: method activate",
                "listed as unshown, but the look has no such thing: method gone",
            ],
        )

    def test_the_log_gives_a_look_its_own_acts_only(self):
        log = "\n".join([line("xp", "key Shift+Super+e"), line("mc", "method activate"), "a line of another kind"])
        done = gaps.acts(log, "xp")
        self.assertEqual(len(done), 1)
        self.assertEqual(gaps.gaps(gaps.able({"bindings": {"Super+Shift+e": "power"}}, [], "xp"), done, {}), [])

    def test_a_drawing_that_the_core_refused_is_named_once(self):
        log = '''mc: command 46: node "mc-s-foot-s2-page" does not exist (code 5)
mc: command 52: node "mc-s-foot-s7-page" does not exist (code 5)
mc: rebuilt; command 3: node "a" exists already (code 1); the theme builds anew
2026-12-28T13:43:04.4Z TRACE chora_kit::acts: mc key Super+n
2026-12-28T13:43:05.4Z  WARN chora_tiling: chora-tiling: command 3: node "tw-s4" does not exist (code 5)
2026-12-28T13:43:05.4Z  WARN chora_tiling: chora-tiling: s4: command 2: node "s4" does not exist (code 2)
2026-12-28T13:43:05.4Z  INFO chora::ipc: refused conn=0 client="xp" code=1 command=12
2026-12-28T13:43:05.4Z  INFO chora::ipc: refused conn=0 client="xp" code=1
'''
        page = 'refused: mc: node "mc-s-foot-sN-page" does not exist (code N)'
        found = gaps.refused(log)
        self.assertEqual((len(found), page in found), (4, True), found)
        self.assertIn("refused: xp: code=1", found)
        self.assertIn('refused: chora_tiling: node "tw-sN" does not exist (code N)', found)

    def test_every_row_of_the_list_has_a_reason(self):
        listed = gaps.listed()
        opens = listed.pop("opens")
        self.assertTrue(set(opens) <= set(listed))
        for look, rows in listed.items():
            for name, reason in rows.items():
                self.assertTrue(name.startswith(("action ", "method ", "open ")) and reason, f"{look} {name}")


if __name__ == "__main__":
    unittest.main()
