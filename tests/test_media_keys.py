#!/usr/bin/env python3
"""The scripts of the microphone key and of the brightness keys.

flavors/shared/mic.sh and flavors/shared/brightness.sh run with stand-ins
of wpctl, busctl and choractl in a folder of the test; the stand-ins keep
the state of the microphone, of the voice agent and of the screen in files.

Usage: python3 -I tests/test_media_keys.py
"""

import os
import subprocess
import tempfile
import unittest
from pathlib import Path

SHARED = Path(__file__).resolve().parent.parent / "flavors" / "shared"

WPCTL = """#!/bin/sh
[ -e "$FAKES/source" ] || exit 1
case $1 in
get-volume) echo "Volume: 0.50$(cat "$FAKES/source")" ;;
set-mute) [ "$3" = 1 ] && echo " [MUTED]" >"$FAKES/source" || : >"$FAKES/source" ;;
esac
"""
CHORACTL = """#!/bin/sh
echo "$*" >>"$FAKES/calls"
case "$2 $3" in
"voice state") [ -e "$FAKES/voice" ] && printf '{"muted": {\\n  "mic": %s}}' "$(cat "$FAKES/voice")" ;;
"voice mute") printf '%s' "$4" | sed 's/.*: *//; s/}//' >"$FAKES/voice" ;;
"notify notify.show") echo '{"id": 7}' ;;
esac
"""
BUSCTL = """#!/bin/sh
for level; do :; done
echo "$level" >"$FAKES/light/panel/brightness"
"""


class Keys(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        self.addCleanup(self.folder.cleanup)
        self.fakes = Path(self.folder.name)
        for name, text in (("wpctl", WPCTL), ("choractl", CHORACTL), ("busctl", BUSCTL)):
            (self.fakes / name).write_text(text)
            (self.fakes / name).chmod(0o755)

    def press(self, script, *args, code=0):
        env = {
            "PATH": f"{self.fakes}:{os.environ['PATH']}",
            "FAKES": str(self.fakes),
            "XDG_RUNTIME_DIR": str(self.fakes),
            "CHORA_BACKLIGHT_DIR": str(self.fakes / "light"),
            "LC_ALL": "C",
        }
        done = subprocess.run(["sh", SHARED / script, *args], env=env, capture_output=True, text=True, timeout=20)
        self.assertEqual((done.returncode, done.stderr), (code, ""))
        return (self.fakes / "calls").read_text().splitlines()[-1]

    def hears(self):
        return (self.fakes / "source").read_text() == "", (self.fakes / "voice").read_text() == "false"

    def microphone(self, *, helper):
        (self.fakes / "source").write_text("")
        (self.fakes / "voice").write_text("false" if helper else "true")

    def test_the_key_switches_the_machine_and_the_helper_off_and_on(self):
        self.microphone(helper=True)
        self.assertIn("Microphone off", self.press("mic.sh"))
        self.assertEqual(self.hears(), (False, False))
        said = self.press("mic.sh")
        self.assertIn("Microphone on", said)
        self.assertIn('"replaces": 7', said)
        self.assertEqual(self.hears(), (True, True))

    def test_a_helper_that_was_off_before_stays_off(self):
        self.microphone(helper=False)
        self.press("mic.sh")
        self.assertEqual(self.hears(), (False, False))
        self.press("mic.sh")
        self.assertEqual(self.hears(), (True, False))

    def test_a_helper_that_the_person_switched_off_after_the_key_stays_off(self):
        self.microphone(helper=True)
        self.press("mic.sh")
        self.microphone(helper=False)
        self.press("mic.sh")
        self.press("mic.sh")
        self.assertEqual(self.hears(), (True, False))

    def test_the_key_works_without_a_voice_agent_and_says_when_there_is_no_microphone(self):
        (self.fakes / "source").write_text("")
        self.assertIn("Microphone off", self.press("mic.sh"))
        self.assertFalse((self.fakes / "voice").exists())
        (self.fakes / "source").unlink()
        self.assertIn("No microphone found", self.press("mic.sh", code=1))

    def screen(self, level, most):
        panel = self.fakes / "light" / "panel"
        panel.mkdir(parents=True, exist_ok=True)
        (panel / "max_brightness").write_text(f"{most}\n")
        (panel / "brightness").write_text(f"{level}\n")

    def steps(self, way, count):
        levels = []
        for _ in range(count):
            self.press("brightness.sh", way)
            levels.append(int((self.fakes / "light" / "panel" / "brightness").read_text()))
        return levels

    def test_the_brightness_goes_in_steps_of_five_percent_and_never_dark(self):
        self.screen(520, 1000)
        self.assertEqual(self.steps("down", 2), [500, 450])
        self.assertEqual(self.steps("up", 2), [500, 550])
        self.screen(100, 1000)
        self.assertEqual(self.steps("down", 7), [50, 40, 30, 20, 10, 10, 10])
        self.assertEqual(self.steps("up", 5), [20, 30, 40, 50, 100])
        self.screen(970, 1000)
        self.assertEqual(self.steps("up", 2), [1000, 1000])

    def test_a_screen_of_few_levels_moves_with_each_press(self):
        self.screen(15, 15)
        self.assertEqual(self.steps("down", 16), [*range(14, 0, -1), 1, 1])
        self.assertEqual(self.steps("up", 15), [*range(2, 16), 15])

    def test_the_notice_says_the_level_or_that_there_is_none(self):
        self.screen(500, 1000)
        self.assertIn("Brightness 55%", self.press("brightness.sh", "up"))
        (self.fakes / "light" / "panel" / "max_brightness").unlink()
        self.assertIn("no brightness to set", self.press("brightness.sh", "up", code=1))


if __name__ == "__main__":
    unittest.main()
