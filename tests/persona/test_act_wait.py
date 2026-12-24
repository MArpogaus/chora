"""Selftest of the wait of tests/persona/act.py on the checker, without a
session: a slow check.py (a look that is busy until the hint chip is gone,
9 s) must not hold the persona (r1: act.py returned from an unbound key 9.7 s
later, so a look after it missed the 8 s chip), every check still runs, and
an input waits for the checks of the actions before it.

Usage: python3 -I tests/persona/test_act_wait.py
"""

import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import time
import unittest

HERE = pathlib.Path(__file__).resolve().parent
SLOW = 4
FAST = 3

FAKE_CHECK = """
import pathlib, sys, time
d = pathlib.Path(sys.argv[0]).parent
time.sleep(SLEEP)
with open(d / "checked", "a") as f:
    f.write(sys.argv[2] + "\\n")
"""


class Base(unittest.TestCase):
    check_sleep = SLOW
    slow_start = None

    def setUp(self):
        self.dir = pathlib.Path(tempfile.mkdtemp(prefix="act-wait-"))
        self.addCleanup(shutil.rmtree, self.dir, True)
        shutil.copy(HERE / "act.py", self.dir / "act.py")
        (self.dir / "check.py").write_text(FAKE_CHECK.replace("SLEEP", str(self.check_sleep)))
        if self.slow_start:
            act = (self.dir / "act.py").read_text()
            delay = f'    import time as _t; _t.sleep(1) if {self.slow_start!r} == action else None\n'
            act = re.sub(r"(def run_check\((\w+)[^)]*\):\n)", lambda m: m.group(1) + delay.replace("action", m.group(2)), act)
            (self.dir / "act.py").write_text(act)
        bin_dir = self.dir / "bin"
        bin_dir.mkdir()
        choractl = bin_dir / "choractl"
        choractl.write_text('#!/bin/sh\n[ "$4" = - ] || echo x >"$4"\necho \'{"scale":1,"origin":[0,0],"width":1,"height":1}\'\n')
        choractl.chmod(0o755)
        (self.dir / "shots").mkdir()
        env = self.dir / "session.env"
        env.write_text(
            f"PATH={bin_dir}:/usr/bin:/bin\nCHORA_SOCKET=x\nXDG_RUNTIME_DIR={self.dir}\n"
            f"PERSONA_DIR={self.dir}\nPERSONA_SHOTS={self.dir}/shots\n"
            f"PERSONA_LOG={self.dir}/log\nPERSONA_CHECK=1\n"
        )
        self.env = env

    def act(self, *args):
        start = time.monotonic()
        subprocess.run(
            [sys.executable, "-I", str(self.dir / "act.py"), *args],
            env={"PERSONA_ENV": str(self.env), "PATH": "/usr/bin:/bin"},
            check=True,
            capture_output=True,
        )
        return time.monotonic() - start

    def checked(self):
        path = self.dir / "checked"
        return path.read_text().split() if path.exists() else []


class ActWait(Base):
    def test_key_returns_before_the_check_ends(self):
        took = self.act("key", "Super+q")
        self.assertLess(took, FAST, f"act.py held the persona {took:.1f} s for the checker")

    def test_a_look_returns_at_once_after_a_key(self):
        self.act("key", "Super+q")
        took = self.act("look")
        self.assertLess(took, FAST, f"a look after a key waited {took:.1f} s")

    def test_every_check_still_runs(self):
        self.act("key", "Super+q")
        self.act("look")
        deadline = time.monotonic() + 3 * SLOW + 5
        while len(self.checked()) < 2 and time.monotonic() < deadline:
            time.sleep(0.2)
        self.assertEqual(self.checked(), ["key", "look"])

    def test_an_input_waits_for_the_checks_before_it(self):
        self.act("key", "Super+q")
        self.act("key", "Super+w")
        self.assertEqual(self.checked(), ["key"], "the second input ran before the first check ended")


class LookSettles(Base):
    """A look waits for the frame to settle: two captures 100 ms apart that
    are equal (at most 1.5 s), so an animation is not read as a defect."""

    check_sleep = 0
    changing = 5

    def setUp(self):
        super().setUp()
        counter = self.dir / "counter"
        fake = self.dir / "bin" / "choractl"
        fake.write_text(
            "#!/bin/sh\n"
            f"c={counter}\n"
            "n=$(cat $c 2>/dev/null || echo 0); n=$((n+1)); echo $n >$c\n"
            f"if [ $n -gt {self.changing} ]; then n=stable; fi\n"
            'echo "frame-$n" >"$4"\n'
            'echo \'{"scale":1,"origin":[0,0],"width":1,"height":1}\'\n'
        )

    def test_a_look_saves_the_settled_frame(self):
        self.act("look")
        self.assertEqual((self.dir / "shots" / "001.png").read_text().strip(), "frame-stable")

    def test_a_never_settling_look_ends_within_the_limit(self):
        self.changing = 10**6
        self.setUp()
        took = self.act("look")
        self.assertLess(took, 4, f"a look of a screen that never settles took {took:.1f} s")

    def test_a_still_screen_costs_one_pause(self):
        self.changing = 0
        self.setUp()
        took = self.act("look")
        self.assertLess(took, 1, f"a look of a still screen took {took:.1f} s")


class CheckOrder(Base):
    check_sleep = 0
    slow_start = "key"

    def test_checks_keep_the_order_of_their_actions(self):
        self.act("key", "Super+q")
        self.act("look")
        deadline = time.monotonic() + 8
        while len(self.checked()) < 2 and time.monotonic() < deadline:
            time.sleep(0.2)
        self.assertEqual(self.checked(), ["key", "look"])


if __name__ == "__main__":
    os.environ.pop("PERSONA_CHECK", None)
    unittest.main()
