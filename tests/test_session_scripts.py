#!/usr/bin/env python3
"""The scripts of a session: the lock.

flavors/shared/power.sh and idle.sh run with stand-ins of the programs of the system in a
folder of the test. The stand-in of swaylock covers the screen until it gets
SIGUSR1, as the real one does, and writes one line for each start.

Usage: python3 -I tests/test_session_scripts.py
"""

import os
import shutil
import signal
import subprocess
import tempfile
import time
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SHARED = ROOT / "flavors" / "shared"

SWAYLOCK = """#!/bin/sh
case " $* " in
*" -f "*)
    "$0" --forked >/dev/null 2>&1 &
    echo "$!" >>"$FAKES/locks"
    exit 0
    ;;
*" --ready-fd 1 "*) echo ;;
esac
[ "$*" = --forked ] || echo "$$" >>"$FAKES/locks"
trap 'exit 0' USR1
while [ -d "$FAKES" ]; do sleep 0.05; done
"""
CHORACTL = """#!/bin/sh
echo "choractl $*" >>"$FAKES/calls"
[ ! -e "$FAKES/no-core" ]
"""
NOTIFY = """#!/bin/sh
echo "notify-send $*" >>"$FAKES/calls"
"""


def until(true, what, within=10):
    """Wait until a condition holds."""
    end = time.monotonic() + within
    while not true():
        if time.monotonic() > end:
            raise AssertionError(what)
        time.sleep(0.02)


class Scripts(unittest.TestCase):
    """A folder of stand-ins, in front of the programs of the machine."""

    def setUp(self):
        self.folder = tempfile.TemporaryDirectory(ignore_cleanup_errors=True)
        self.addCleanup(self.folder.cleanup)
        self.fakes = Path(self.folder.name)
        self.fake("choractl", CHORACTL)
        self.fake("notify-send", NOTIFY)

    def fake(self, name, text):
        (self.fakes / name).write_text(text)
        (self.fakes / name).chmod(0o755)

    def lines(self, name):
        file = self.fakes / name
        return file.read_text().splitlines() if file.exists() else []

    def run_script(self, script, *args, **more):
        env = {
            "PATH": f"{self.fakes}:{os.environ['PATH']}",
            "FAKES": str(self.fakes),
            "HOME": str(self.fakes),
            "XDG_RUNTIME_DIR": str(self.fakes),
            "WAYLAND_DISPLAY": "wayland-7",
            "LC_ALL": "C",
            **more,
        }
        return subprocess.run(
            ["sh", script, *args],
            env=env, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=20,
        ).returncode


class Lock(Scripts):
    """The lock of power.sh, with a locker that can die."""

    def setUp(self):
        super().setUp()
        self.fake("swaylock", SWAYLOCK)

    def lock(self, **more):
        return self.run_script(SHARED / "power.sh", "lock", **more)

    def lockers(self):
        return [int(line) for line in self.lines("locks")]

    def end(self, pid, how):
        os.kill(pid, how)

        def gone():
            try:
                return Path(f"/proc/{pid}/stat").read_text().split()[2] == "Z"
            except (FileNotFoundError, ProcessLookupError):
                return True

        until(gone, f"{pid} does not end")

    def test_a_locker_that_dies_starts_again_until_the_person_unlocks(self):
        self.assertEqual(self.lock(), 0)
        self.assertEqual(len(self.lockers()), 1)
        for count in (2, 3):
            self.end(self.lockers()[-1], signal.SIGKILL)
            until(lambda: len(self.lockers()) == count, "a dead locker leaves the screen black")
        self.end(self.lockers()[-1], signal.SIGUSR1)
        time.sleep(1.5)
        self.assertEqual(len(self.lockers()), 3, "the screen locks again after the unlock")
        self.assertEqual(self.lock(), 0)
        self.assertEqual(len(self.lockers()), 4, "the next lock does nothing")
        self.end(self.lockers()[-1], signal.SIGUSR1)

    def test_a_second_lock_leaves_the_first_one_alone(self):
        self.assertEqual(self.lock(), 0)
        self.assertEqual(self.lock(), 0)
        self.assertEqual(len(self.lockers()), 1)
        self.assertEqual([line for line in self.lines("calls") if "notify-send" in line], [])
        self.end(self.lockers()[-1], signal.SIGUSR1)

    def test_a_locker_that_dies_with_the_core_stays_away(self):
        self.assertEqual(self.lock(), 0)
        (self.fakes / "no-core").touch()
        self.end(self.lockers()[-1], signal.SIGKILL)
        time.sleep(1.5)
        self.assertEqual(len(self.lockers()), 1)

    def test_a_locker_that_never_locks_is_an_error_with_a_notice(self):
        self.fake("swaylock", "#!/bin/sh\necho try >>\"$FAKES/locks\"\nexit 2\n")
        self.assertEqual(self.lock(), 1)
        self.assertIn("Cannot lock the screen", self.lines("calls")[-1])
        self.assertEqual(len(self.lines("locks")), 1)

    def test_the_screen_locks_without_a_runtime_directory(self):
        self.assertEqual(self.lock(XDG_RUNTIME_DIR="/nonexistent"), 0)
        self.assertEqual(len(self.lockers()), 1)
        self.end(self.lockers()[-1], signal.SIGUSR1)


class Idle(Scripts):
    """What idle.sh gives swayidle, and what it says without it."""

    def setUp(self):
        super().setUp()
        self.fake("swaylock", SWAYLOCK)

    def idle(self, **more):
        return self.run_script(SHARED / "idle.sh", **more)

    def only(self, *programs):
        """Leave a folder with these programs of the machine alone."""
        for name in ("sh", "dirname", "basename", "sed", *programs):
            if not (self.fakes / name).exists():
                (self.fakes / name).symlink_to(shutil.which(name))
        return {"PATH": str(self.fakes)}

    def test_the_screen_locks_after_a_while_before_sleep_and_on_request(self):
        self.fake("swayidle", """#!/bin/sh\nprintf '%s\\n' "$@" >"$FAKES/idle"\n""")
        self.assertEqual(self.idle(), 0)
        wait, timeout, seconds, first, sleep, second, lock, third = self.lines("idle")
        self.assertEqual((wait, timeout, seconds, sleep, lock), ("-w", "timeout", "300", "before-sleep", "lock"))
        self.assertEqual((second, third), (first, first))
        self.assertEqual(self.run_script("-c", second), 0)
        self.assertEqual(len(self.lines("locks")), 1)
        os.kill(int(self.lines("locks")[0]), signal.SIGUSR1)

    def test_a_missing_program_is_a_notice_at_the_start(self):
        self.assertEqual(self.idle(**self.only()), 0)
        self.assertIn("swayidle is not installed", self.lines("calls")[-1])
        self.fake("swayidle", "#!/bin/sh\n")
        (self.fakes / "swaylock").unlink()
        self.assertEqual(self.idle(**self.only()), 0)
        self.assertIn("swaylock is not installed", self.lines("calls")[-1])
        self.assertEqual(self.idle(**self.only(), LC_ALL="de_DE.UTF-8"), 0)
        self.assertIn("swaylock ist nicht installiert", self.lines("calls")[-1])
        (self.fakes / "no-core").touch()
        self.assertEqual(self.idle(**self.only()), 1, "the unit does not try again")


if __name__ == "__main__":
    unittest.main()
