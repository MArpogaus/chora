#!/usr/bin/python3
"""Selftest of the walk over screens (tests/walk.py), without a session.

Usage: python3 -I tests/test_walk.py [-v]
"""

import pathlib
import random
import signal
import sys
import unittest
from unittest import mock

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import walk  # noqa: E402


class WalkTest(unittest.TestCase):
    def test_a_seed_gives_the_same_steps_and_each_has_its_method(self):
        first, second = ([walk.choose(rng) for _ in range(300)] for rng in (random.Random(7), random.Random(7)))
        self.assertEqual(first, second)
        self.assertEqual({step[0] for step in first}, set(walk.WEIGHTS))
        for name, *numbers in first:
            method = getattr(walk.Walk, f"do_{name}")
            self.assertEqual(method.__code__.co_argcount, 1 + len(numbers), name)

    def test_a_kind_of_red_has_no_numbers_and_no_names(self):
        one = walk.signature(["the focused s2 is on HEADLESS-3", "code 5"])
        other = walk.signature(["code 7", "the focused s14 is on HEADLESS-1"])
        self.assertEqual(one, other)

    def test_a_window_needs_enough_of_it_on_the_screen(self):
        self.assertTrue(walk.in_reach([-300, 10, 400, 200], [1280, 800]))
        self.assertFalse(walk.in_reach([-380, 10, 400, 200], [1280, 800]))
        self.assertFalse(walk.in_reach([100, 795, 400, 200], [1280, 800]))

    def test_a_low_window_is_in_reach_by_its_title_bar(self):
        def said(title_x):
            nodes = {"s1": {"rects": {"A": [10, 50, 400, 1]}}, "xp-title-s1": {"rects": {"A": [title_x, 20, 400, 30]}}}
            shot = mock.Mock(outputs=[{"name": "A", "size": [1280, 800]}], states={"xp": {"windows": [{"surface": "s1", "shown": True}]}})
            shot.by_id.return_value = nodes
            return walk.Walk.unreachable(mock.Mock(look="xp"), shot)

        self.assertEqual(said(10), [])
        self.assertEqual(said(1270), ["a window that shows is out of reach"])

    def test_the_field_of_the_chat_has_the_keyboard_and_is_no_node(self):
        bare = walk.harness.Snapshot(states={"construct": {}}, nodes=[], toplevels=set(), colours={}, wallpaper=set(), clients=set())
        one = mock.Mock(look="construct", writes=False, apps={"a": {"surface": "s1", "file": pathlib.Path("/nowhere")}})
        one.focused.return_value = [{"id": "s1"}]
        one.chat_writes = lambda: walk.Walk.chat_writes(one)
        for told, writes in [([], False), ([True], True), ([], True), ([False, True, False], False)]:
            one.chat.drain.return_value = [{"event": "assistant.chat.keyboard", "data": {"on": on}} for on in told]
            self.assertEqual(walk.Walk.keyboard(one, bare), [] if writes else ["nobody has the keyboard"], told)
        one.chat.drain.return_value, one.writes = [], True
        self.assertEqual(walk.Walk.typed(one), [], "a word for the chat is none for the window behind it")
        one.inject.assert_not_called()

    def standing(self, who, **more):
        one = mock.Mock(look="construct", **more)
        one.programs.all.return_value = {1: "chora", 4: "chora-construct", 5: "chora-xp", 6: "waybar", 7: "chora-probe", 8: "foot"}
        one.pause = lambda *numbers: walk.Walk.pause(one, *numbers)
        with mock.patch.object(walk.time, "sleep"), mock.patch.object(walk.os, "kill") as kill:
            try:
                did = walk.Walk.do_still(one, who, 20, 59, 1, 3)
            except RuntimeError:
                did = None
        return did, [call.args for call in kill.call_args_list]

    def test_the_look_or_a_program_beside_it_stands_still_and_goes_on(self):
        for who, name, pid in [(0, "chora-construct", 4), (1, "chora-xp", 5), (3, "waybar", 6), (5, "chora-xp", 5)]:
            did, kills = self.standing(who)
            self.assertEqual(did, ((name, 0.5, 2.5), "restart"))
            self.assertEqual(kills, [(pid, signal.SIGSTOP), (pid, signal.SIGCONT)], "neither the core nor a window")

    def test_a_program_goes_on_when_the_step_beside_it_breaks(self):
        _, kills = self.standing(0, do_restart=mock.Mock(side_effect=RuntimeError))
        self.assertEqual(kills, [(4, signal.SIGSTOP), (4, signal.SIGCONT)])

    def test_the_desktop_of_a_face_is_judged_as_a_flat_one_without_its_cube(self):
        one = mock.Mock(look="construct", first={4: "chora-construct", 2: "chora-notify"})
        one.faults = lambda: [one.look, *one.first.values()]
        self.assertEqual(walk.Walk.without_the_look(one, [4]), ["without construct: xp", "without construct: chora-notify"])
        self.assertEqual((one.look, len(one.first)), ("construct", 2))

    def test_only_the_steps_that_make_the_red_stay(self):
        def play(_look, steps, _wanted):
            names = [step[0] for step in steps]
            if "off" not in names or "restart" not in names[: names.index("off")]:
                return None
            return names.index("off") + 1, ["red"]

        steps = [[name, 0] for name in ("key", "restart", "plug", "key", "off", "open")]
        with mock.patch.object(walk, "play", play):
            self.assertEqual(walk.shrink("xp", steps, ["red"]), [["restart", 0], ["off", 0]])


if __name__ == "__main__":
    unittest.main()
