#!/usr/bin/python3 -I
"""Selftest of the pointer actions of tests/persona/act.py, without a session.

A stand-in choractl in the PATH of a fake session file writes the events of
each `inject` to a file. A real hand moves the pointer many times before it
presses: a program that reads the first motion as the start of the pointer
(fuzzel 1.11.1, wayland.c wl_pointer_motion) selects the row under the pointer
only from the second motion on, and a pointer_move that enters its surface is
an enter, not a motion. So a click or the press of a drag has to come after
at least three moves that all end on the target and stay within a few pixels
of it, so that the target is under the pointer at the second motion and no
neighbour is crossed.

  click, drag   at least MIN_MOVES moves before the first press, the last one
                on the target, all within NEAR pixels of it
  drag          then at least MIN_CARRY equal steps to the end, each sent alone:
                a word processor selects only up to the last motion that it saw;
                MIN_MOVES small moves on the end follow, for a file manager takes
                a drop only at a motion after it read what is dragged
  double click  two clicks, each sent alone: a file manager does not open at two
                clicks in one instant
  move          one move on the target
  scroll        no move: it acts where the pointer is, and takes no position
  type          a line break in the text is the key Return

Usage: python3 -I tests/test_act_pointer.py
"""

import json
import os
import subprocess
import sys
import tempfile
import unittest

TEMPORARY = tempfile.TemporaryDirectory(prefix="chora-test-")
tempfile.tempdir = TEMPORARY.name

HERE = os.path.dirname(os.path.abspath(__file__))
ACT = os.path.join(HERE, "persona", "act.py")
MIN_MOVES = 3
NEAR = 8
MIN_CARRY = 8
MIN_PAUSE = 0.08


class ActPointer(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.mkdtemp(prefix="act-pointer.")
        stub = os.path.join(self.dir, "bin")
        os.mkdir(stub)
        self.sent = os.path.join(self.dir, "sent.jsonl")
        script = os.path.join(stub, "choractl")
        with open(script, "w", encoding="utf-8") as f:
            f.write(
                f'#!/bin/sh\ndate +%s.%N >>"{self.sent}.times"\n'
                f'cat >>"{self.sent}"\necho >>"{self.sent}"\n'
            )
        os.chmod(script, 0o755)
        self.env_file = os.path.join(self.dir, "session.env")
        with open(self.env_file, "w", encoding="utf-8") as f:
            for key, value in {
                "PATH": f"{stub}:/usr/bin:/bin",
                "CHORA_SOCKET": os.path.join(self.dir, "sock"),
                "XDG_RUNTIME_DIR": self.dir,
                "PERSONA_DIR": self.dir,
                "PERSONA_LOG": os.path.join(self.dir, "actions.jsonl"),
                "PERSONA_SHOTS": self.dir,
            }.items():
                f.write(f"{key}={value}\n")

    def act(self, *args):
        env = {k: v for k, v in os.environ.items() if k != "PERSONA_CHECK"}
        env["PERSONA_ENV"] = self.env_file
        p = subprocess.run(
            [sys.executable, "-I", ACT, *args],
            env=env,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(p.returncode, 0, p.stderr)
        with open(self.sent, encoding="utf-8") as f:
            self.calls = [json.loads(line) for line in f.read().splitlines() if line]
        with open(self.sent + ".times", encoding="utf-8") as f:
            self.times = f.read().split()
        os.remove(self.sent)
        os.remove(self.sent + ".times")
        return [e for call in self.calls for e in call]

    @staticmethod
    def kind(event):
        return next(iter(event))

    def moves_before_press(self, events, press):
        first = next(i for i, e in enumerate(events) if self.kind(e) == press)
        before = events[:first]
        self.assertTrue(
            all(self.kind(e) == "pointer_move" for e in before),
            f"only moves before the first {press}: {events}",
        )
        return [e["pointer_move"]["position"] for e in before]

    def assert_hand(self, positions, target):
        self.assertGreaterEqual(
            len(positions),
            MIN_MOVES,
            f"{len(positions)} move(s) before the press, a hand makes at least {MIN_MOVES}: {positions}",
        )
        self.assertEqual(positions[-1], list(target), "the last move is on the target")
        for x, y in positions:
            self.assertLessEqual(abs(x - target[0]), NEAR, f"{positions}: a move leaves the target")
            self.assertLessEqual(abs(y - target[1]), NEAR, f"{positions}: a move leaves the target")
        self.assertGreater(
            len({tuple(p) for p in positions}), 1, "the moves differ, else they are no motion"
        )

    def test_a_line_break_in_a_text_is_the_key_return(self):
        enter = {"shortcut": {"keys": "Return"}}
        for text, events in {
            "- one": [{"text": {"text": "- one"}}],
            "one\n\ntwo\n": [{"text": {"text": "one"}}, enter, enter, {"text": {"text": "two"}}, enter],
        }.items():
            self.assertEqual(self.act("type", text), events)

    def test_click_moves_as_a_hand_then_presses(self):
        events = self.act("click", "400", "300")
        self.assert_hand(self.moves_before_press(events, "click"), (400, 300))
        self.assertEqual([self.kind(e) for e in events].count("click"), 1)

    def test_double_click_moves_once_then_clicks_twice(self):
        events = self.act("click", "400", "300", "--double")
        spent = [float(t) for t in self.times]
        self.assert_hand(self.moves_before_press(events, "click"), (400, 300))
        self.assertEqual([self.kind(e) for e in events].count("click"), 2)
        clicks = [c for c in self.calls if any(self.kind(e) == "click" for e in c)]
        self.assertEqual(len(clicks), 2, "the two clicks go out in one instant")
        self.assertGreater(spent[-1] - spent[-2], MIN_PAUSE, "a hand needs time between its clicks")

    def test_right_click_keeps_its_button(self):
        events = self.act("click", "400", "300", "--button", "right")
        self.assertEqual([e["click"]["button"] for e in events if self.kind(e) == "click"], [273])

    def test_drag_moves_as_a_hand_before_the_press(self):
        events = self.act("drag", "100", "120", "500", "420")
        self.assert_hand(self.moves_before_press(events, "button"), (100, 120))
        kinds = [self.kind(e) for e in events]
        self.assertEqual(events[kinds.index("button")]["button"]["state"], "pressed")
        self.assertEqual(events[-1]["button"]["state"], "released")
        self.assertEqual(events[-2]["pointer_move"]["position"], [500, 420])

    def test_drag_carries_in_small_steps_each_sent_alone(self):
        self.act("drag", "100", "120", "500", "420")
        held = self.calls[[self.kind(c[0]) for c in self.calls].index("button") + 1 : -1]
        self.assertTrue(all(len(c) == 1 for c in held), f"a step shares its call: {held}")
        settle = [c[0]["pointer_move"]["position"] for c in held[-MIN_MOVES:]]
        self.assert_hand(settle, (500, 420))
        way = [100, *(c[0]["pointer_move"]["position"][0] for c in held[:-MIN_MOVES])]
        steps = [b - a for a, b in zip(way, way[1:])]
        self.assertGreaterEqual(len(steps), MIN_CARRY, f"{way}")
        self.assertLess(max(steps) - min(steps), 1, f"a jump: {way}")

    def test_move_is_one_move_on_the_target(self):
        events = self.act("move", "250", "260")
        self.assertEqual(events, [{"pointer_move": {"position": [250.0, 260.0]}}])

    def test_scroll_takes_no_position_and_sends_no_move(self):
        events = self.act("scroll", "0", "-3")
        self.assertEqual([self.kind(e) for e in events], ["scroll"])

    def test_a_point_outside_the_last_capture_is_refused(self):
        with open(os.path.join(self.dir, "last_look.json"), "w", encoding="utf-8") as f:
            json.dump({"scale": 0.625, "origin": [0, 0], "width": 800, "height": 500}, f)
        env = {k: v for k, v in os.environ.items() if k != "PERSONA_CHECK"}
        env["PERSONA_ENV"] = self.env_file
        p = subprocess.run(
            [sys.executable, "-I", ACT, "click", "60", "784"],
            env=env,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertNotEqual(p.returncode, 0, "a click at y=784 on a capture of 500 px was sent")
        self.assertIn("800x500", p.stderr)
        self.assertFalse(os.path.exists(self.sent), "no event went out")

    def test_a_drag_beyond_the_capture_ends_on_the_screen_beside_it(self):
        with open(os.path.join(self.dir, "last_look.json"), "w", encoding="utf-8") as f:
            last = {"scale": 0.5, "origin": [0, 0], "width": 960, "height": 540}
            json.dump({**last, "output": "HEADLESS-2"}, f)
        events = self.act("drag", "100", "20", "-400", "300", "--beyond")
        self.assert_hand(self.moves_before_press(events, "button"), (200, 40))
        self.assertEqual(events[-2]["pointer_move"]["position"], [-800, 600])
        moves = [e["pointer_move"] for e in events if self.kind(e) == "pointer_move"]
        self.assertEqual({m.get("output") for m in moves}, {"HEADLESS-2"})


if __name__ == "__main__":
    unittest.main()
