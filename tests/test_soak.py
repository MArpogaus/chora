#!/usr/bin/python3
"""Selftest of the long run (tests/soak.py), without a session.

Usage: python3 -I tests/test_soak.py [-v]
"""

import contextlib
import io
import pathlib
import random
import sys
import types
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tests"))

import hotplug  # noqa: E402
import soak  # noqa: E402

KEYS = ["Super+Return", "Super+BTN_LEFT", "Super+wheel_up"]


class TestSoak(unittest.TestCase):
    def test_the_bindings_carry_the_modifier_and_leave_out_the_dropped_ones(self):
        settings = {"modifier": "Alt", "bindings": {"MOD+a": "chat", "MOD+b": None, "XF86Back": "back"}}
        self.assertEqual(soak.bindings(settings), ["Alt+a", "XF86Back"])

    def test_a_seed_gives_the_same_acts_again(self):
        def acts(seed):
            rng = random.Random(seed)
            return [soak.next_act(rng, KEYS, 2) for _ in range(200)]

        self.assertEqual(acts(4), acts(4))
        self.assertNotEqual(acts(4), acts(5))

    def test_a_binding_of_the_pointer_is_no_key(self):
        rng = random.Random(1)
        words = [soak.next_act(rng, KEYS, 2)[0] for _ in range(2000)]
        self.assertIn("key Super+Return", words)
        self.assertFalse([w for w in words if "BTN_" in w or "wheel_up" in w])

    def test_no_window_closes_without_one_and_no_seventh_opens(self):
        rng = random.Random(1)
        self.assertNotIn("close", [soak.next_act(rng, KEYS, 0)[0] for _ in range(1000)])
        self.assertNotIn("open", [soak.next_act(rng, KEYS, 6)[0] for _ in range(1000)])

    def test_a_leak_grows_and_a_heap_that_swings_does_not(self):
        rng = random.Random(1)
        swings = [160000 + rng.randrange(-8000, 8000) for _ in range(150)]
        leaks = [kb + 600 * k for k, kb in enumerate(swings)]
        self.assertIs(soak.grows(*soak.growth(swings)), False)
        self.assertIs(soak.grows(*soak.growth(leaks)), True)

    def test_what_grows_at_rest_is_a_leak_and_one_jump_is_not(self):
        leaks, settles = [160000 + 900 * k for k in range(7)], [160000, 160000, 166000, 166000, 166000, 166000, 166000]
        self.assertEqual(len(soak.grown_at_rest("chora", leaks)), 1)
        self.assertEqual(soak.grown_at_rest("chora", settles) + soak.grown_at_rest("chora", [160000] * 7), [])

    def test_a_short_run_cannot_tell(self):
        megabytes = [181, 171, 187, 185, 171, 193, 192, 191, 175, 175, 188, 190, 200, 170, 185, 183, 197, 198, 198, 195]
        for rounds in (2, 8, 20):
            self.assertIsNone(soak.grows(*soak.growth([mb * 1024 for mb in megabytes[:rounds]])), rounds)

    def test_the_core_names_what_grows_and_textures_do_not_count(self):
        rng = random.Random(1)

        def held(k):
            textures = rng.randrange(40000)
            return {"heap.in_use_kb": 90000, "heap.mmap_kb": 5000 + textures, "layers.texture_kb": textures, "ipc.conns": 4 + k, "images": rng.randrange(9)}

        counts = [held(k) for k in range(60)]
        self.assertEqual({soak.in_use(count) for count in counts}, {95000})
        self.assertEqual([line.split(":")[0] for line in soak.growing(counts)], ["ipc.conns"])
        self.assertEqual(soak.growing([]), [])

    def test_a_scene_that_grows_is_content(self):
        rng = random.Random(1)
        self.assertTrue(soak.builds([{"scene.nodes": 80 + 9 * k + rng.randrange(20)} for k in range(40)]))
        self.assertFalse(soak.builds([{"scene.nodes": 80 + rng.randrange(20)} for k in range(40)]))

    def test_a_start_that_fills_its_caches_is_no_leak(self):
        self.assertEqual(soak.growth([100000, 140000, 155000] + [160000] * 60), (0, 0))

    def test_a_window_with_the_keyboard_shows_on_a_screen(self):
        window, page = {"id": "s1", "kind": "surface"}, {"id": "page", "kind": "group"}
        for focused, shown, red in (([window], {"page"}, True), ([window], {"s1"}, False), ([window, page], {"page"}, False), ([], set(), False)):
            self.assertEqual(bool(soak.unseen_window(focused, shown)), red, (focused, shown))

    def test_a_look_that_says_it_has_the_keyboard_has_it(self):
        own, other = {"id": "look", "owner": "construct"}, {"id": "s1", "owner": "mc"}
        for holder, focused, red in (("construct", [own], False), ("construct", [], True), ("construct", [other], True), (None, [], False)):
            self.assertEqual(bool(soak.lost_keys("construct", holder, focused)), red, (holder, focused))

    def test_a_window_stays_on_a_screen_that_is_there(self):
        screens = {"A": [1280, 720]}
        for look, owner, rects, red in (
            ("xp", "xp", {"A": [100, 50, 200, 200]}, False),
            ("xp", "xp", {"A": [1216, 50, 200, 200]}, True),
            ("xp", "xp", {}, True),
            ("mc", "mc", {}, False),
            ("mc", "mc", {"B": [0, 0, 200, 200]}, True),
            ("mc", None, {"A": [0, 0, 200, 200]}, True),
        ):
            windows = [{"id": "s1", "owner": owner, "rects": rects}]
            self.assertEqual(bool(hotplug.wrong_windows(look, windows, screens)), red, (look, owner, rects))

    def test_a_window_that_glides_to_its_screen_is_no_fault_and_one_that_hangs_is(self):
        left, right = {"A": [10, 10, 100, 80]}, {"B": [10, 10, 180, 180]}
        glides = {"A": [150, 10, 140, 130], "B": [-50, 10, 140, 130]}
        for looks, holds in (
            ([left, glides, right, right], True),
            ([left, left], True),
            ([right, right, glides], True),
            ([left, glides], False),
            ([glides], False),
        ):
            plugged = Glides(looks)
            with contextlib.redirect_stdout(io.StringIO()) as told:
                self.assertEqual(plugged.holds("a step", 1), holds, looks)
            self.assertEqual("over the edge" in told.getvalue(), not holds, looks)


class Glides(hotplug.Plugged):
    """A look with one window that shows each of `looks` in turn and then stays at the last one."""

    def __init__(self, looks):
        self.looks, self.look, self.first = list(looks), "tiling", {}
        self.programs = types.SimpleNamespace(of_chora=dict)

    def screens(self):
        return {"A": [200, 200], "B": [200, 200]}

    def windows(self):
        rects = self.looks.pop(0) if len(self.looks) > 1 else self.looks[0]
        return [{"id": "s1", "owner": "tiling", "rects": rects}]

    def unseen(self):
        return []

    @staticmethod
    def wait_until(done, seconds=8):
        any(done() for _ in range(seconds))


if __name__ == "__main__":
    unittest.main()
