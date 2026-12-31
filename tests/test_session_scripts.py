#!/usr/bin/env python3
"""The scripts of a session: the lock, the password, the log out, the next login
and its view.

flavors/shared/power.sh, idle.sh and polkit.sh, and dist/session/chora-session and
chora-flavor run with stand-ins of the programs of the system in a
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
UNIT = """#!/bin/sh
echo "$*" >"$FAKES/unit"
while [ "$1" != sh ]; do shift; done
"$@"
grep -q "ExitType=cgroup" "$FAKES/unit" || touch "$FAKES/killed"
touch "$FAKES/unit-ended"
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

    def env(self, **more):
        return {
            "PATH": f"{self.fakes}:{os.environ['PATH']}",
            "FAKES": str(self.fakes),
            "HOME": str(self.fakes),
            "XDG_RUNTIME_DIR": str(self.fakes),
            "WAYLAND_DISPLAY": "wayland-7",
            "LC_ALL": "C",
            **more,
        }

    def run_script(self, script, *args, **more):
        return subprocess.run(
            ["sh", script, *args],
            env=self.env(**more), stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=20,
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

    def test_a_locker_that_goes_to_the_background_outlives_its_unit(self):
        self.fake("systemd-run", UNIT)
        self.fake("swaylock", """#!/bin/sh
"$FAKES/covers" >/dev/null &
echo
""")
        self.fake("covers", SWAYLOCK)
        self.assertEqual(self.lock(), 0)
        until(lambda: (self.fakes / "unit-ended").exists() and self.lockers(), "the unit does not end")
        os.kill(self.lockers()[0], signal.SIGUSR1)
        self.assertFalse((self.fakes / "killed").exists(), "the end of the unit takes the locker with it")

    def test_a_locker_that_never_locks_is_an_error_with_a_notice(self):
        self.fake("swaylock", "#!/bin/sh\necho try >>\"$FAKES/locks\"\nexit 2\n")
        self.assertEqual(self.lock(), 1)
        self.assertIn("Cannot lock the screen", self.lines("calls")[-1])
        self.assertEqual(len(self.lines("locks")), 1)

    def test_a_locker_that_dies_before_it_is_ready_gets_one_more_try(self):
        self.fake("swaylock", SWAYLOCK.replace("\n", '\n[ -e "$FAKES/tried" ] || { touch "$FAKES/tried"; kill -BUS $$; }\n', 1))
        self.assertEqual(self.lock(), 0, "the core is locked, and nobody asks for the password")
        self.assertEqual(len(self.lockers()), 1)
        self.assertEqual([line for line in self.lines("calls") if "notify-send" in line], [])
        self.end(self.lockers()[-1], signal.SIGUSR1)

    def test_a_second_lock_leaves_the_second_try_alone(self):
        dies = '[ -e "$FAKES/tried" ] || { touch "$FAKES/tried"; sleep 1 & kill -BUS $$; }'
        self.fake("swaylock", SWAYLOCK.replace("\n", f"\n{dies}\n", 1))
        self.assertEqual(self.lock(), 0)
        time.sleep(1.2)
        self.assertEqual(self.lock(), 0)
        self.assertEqual(len(self.lockers()), 1, "a second locker, while the first one holds the screen")
        self.end(self.lockers()[-1], signal.SIGUSR1)

    def test_a_locker_that_always_dies_is_an_error_with_a_notice(self):
        self.fake("swaylock", "#!/bin/sh\necho try >>\"$FAKES/locks\"\nkill -BUS $$\n")
        self.assertEqual(self.lock(), 1)
        self.assertIn("Cannot lock the screen", self.lines("calls")[-1])
        self.assertEqual(len(self.lines("locks")), 2)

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
        config, empty, wait, timeout, seconds, first, sleep, second, lock, third = self.lines("idle")
        self.assertEqual((wait, timeout, seconds, sleep, lock), ("-w", "timeout", "300", "before-sleep", "lock"))
        self.assertEqual((config, empty), ("-C", "/dev/null"))
        self.assertEqual((second, third), (first, first))
        self.assertEqual(self.run_script("-c", second), 0)
        self.assertEqual(len(self.lines("locks")), 1)
        os.kill(int(self.lines("locks")[0]), signal.SIGUSR1)

    def test_the_lock_stays_when_the_idle_program_dies(self):
        """The unit of the idle program ends with each process in it."""
        self.fake("systemd-run", '#!/bin/sh\nwhile [ "$1" != sh ]; do shift; done\nexec setsid "$@"\n')
        self.fake("swayidle", """#!/bin/sh\nshift 5\nsh -c "$1" && touch "$FAKES/locked"\nexec sleep 20\n""")
        idle = subprocess.Popen(
            ["sh", SHARED / "idle.sh"], env=self.env(), start_new_session=True,
            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )
        until((self.fakes / "locked").exists, "the screen does not lock")
        os.killpg(idle.pid, signal.SIGKILL)
        idle.wait()
        time.sleep(0.3)
        [locker] = map(int, self.lines("locks"))
        os.kill(locker, signal.SIGUSR1)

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


class Polkit(Scripts):
    """The window that asks for the password of an administrator."""

    def test_the_agent_that_is_installed_starts(self):
        self.assertEqual(self.run_script(SHARED / "polkit.sh"), 0)
        self.fake("polkit-mate-authentication-agent-1", "#!/bin/sh\necho agent >>\"$FAKES/calls\"\nexit 3\n")
        self.assertEqual(self.run_script(SHARED / "polkit.sh"), 3, "the unit does not see that the agent ended")
        self.assertEqual(self.lines("calls"), ["agent"])


class Refused(Scripts):
    """Restart and Shut down that the system does not do."""

    def test_the_question_says_that_unsaved_work_is_lost(self):
        self.fake("fuzzel", '#!/bin/sh\necho "fuzzel $*" >>"$FAKES/calls"\ncat >"$FAKES/rows"\ncat "$FAKES/word"\n')
        for lang, words, lost in (
            ("C", ("Log out", "Restart", "Shut down"), "Unsaved work will be lost."),
            ("de_DE.UTF-8", ("Abmelden", "Neustart", "Herunterfahren"), "Nicht Gespeichertes geht verloren."),
        ):
            for word in words:
                (self.fakes / "word").write_text(word)
                self.run_script(SHARED / "power.sh", LC_ALL=lang)
                [question] = [line for line in self.lines("calls")[-2:] if "--lines 2" in line]
                asked = f"{lost} {word}?"
                self.assertIn(f"--prompt {asked} ", question)
                self.assertGreater(int(question.split("--width ")[1]), len(asked), "the line is cut")
                self.assertEqual(self.lines("rows"), [{"C": "Cancel"}.get(lang, "Abbrechen"), word])

    def test_a_refused_restart_or_shut_down_says_so(self):
        self.fake("systemctl", "#!/bin/sh\n[ -e \"$FAKES/may\" ]\n")
        for word, lang, words in (
            ("restart", "C", "Cannot restart"),
            ("shutdown", "C", "Cannot shut down"),
            ("restart", "de_DE.UTF-8", "Neustart nicht möglich"),
            ("shutdown", "de_DE.UTF-8", "Herunterfahren nicht möglich"),
        ):
            self.assertEqual(self.run_script(SHARED / "power.sh", word, LC_ALL=lang), 1)
            self.assertIn(words, self.lines("calls")[-1])
        (self.fakes / "may").touch()
        (self.fakes / "calls").unlink()
        self.assertEqual(self.run_script(SHARED / "power.sh", "restart"), 0)
        self.assertEqual(self.lines("calls"), [])


SYSTEMCTL = """#!/bin/sh
echo "systemctl $*" >>"$FAKES/calls"
case "$*" in *" import-environment "*CHORA_SHARED_DIR*) echo "$CHORA_SHARED_DIR" >"$FAKES/shared-dir" ;; esac
case "$*" in *" import-environment "*XDG_CURRENT_DESKTOP*) echo "$XDG_CURRENT_DESKTOP" >"$FAKES/desktop" ;; esac
[ "$*" != "--user import-environment" ] || env | grep "^XCURSOR_THEME=" >>"$FAKES/manager"
case "$*" in
*" is-active chora@xp.service")
    state=$(sed -n 1p "$FAKES/states" 2>/dev/null)
    sed -i 1d "$FAKES/states" 2>/dev/null
    echo "${state:-inactive}" | grep -v no-bus
    [ "$state" = active ]
    ;;
*" is-active "*) [ -e "$FAKES/chora-runs" ] ;;
*" show -P ActiveState "*) [ ! -e "$FAKES/chora-runs" ] || echo active ;;
*" stop chora@"*) rm "$FAKES/chora-runs" ;;
*" show-environment") cat "$FAKES/manager" ;;
*" unset-environment "*)
    shift 2
    for name; do sed -i "/^$name=/d" "$FAKES/manager"; done
    ;;
*" --wait start "*) cp "$FAKES/manager" "$FAKES/during"; [ ! -e "$FAKES/states" ] ;;
esac
"""
LOGINCTL = """#!/bin/sh
echo "loginctl $*" >>"$FAKES/calls"
case "$*" in "show-session "*) cat "$FAKES/login"; [ "$(cat "$FAKES/login")" = active ] ;; esac
"""


class Logins(Scripts):
    """The end of a session and the start of the next one, without uwsm. No chora of the machine counts."""

    def setUp(self):
        super().setUp()
        self.fake("systemctl", SYSTEMCTL)
        self.fake("loginctl", LOGINCTL)
        self.fake("dbus-update-activation-environment", "#!/bin/sh\n")
        self.fake("pgrep", "#!/bin/sh\nexit 1\n")
        (self.fakes / "manager").write_text("XDG_SESSION_ID=c2\n")

    def called(self, words):
        return [line for line in self.lines("calls") if words in line]

    def test_log_out_ends_chora_so_that_chora_session_cleans_up(self):
        (self.fakes / "chora-runs").touch()
        self.assertEqual(self.run_script(SHARED / "power.sh", "logout", XDG_SESSION_ID="c2"), 0)
        self.assertEqual(self.lines("calls")[-1], "choractl quit")
        self.assertEqual(self.called("loginctl"), [])

    def test_log_out_ends_the_login_under_uwsm_and_when_chora_does_not_answer(self):
        self.assertEqual(self.run_script(SHARED / "power.sh", "logout", XDG_SESSION_ID="c2"), 0)
        self.assertEqual(self.lines("calls")[-1], "loginctl terminate-session c2")
        self.assertEqual(self.called("choractl"), [])
        (self.fakes / "chora-runs").touch()
        (self.fakes / "no-core").touch()
        self.assertEqual(self.run_script(SHARED / "power.sh", "logout", XDG_SESSION_ID="c2"), 0)
        self.assertEqual(self.lines("calls")[-2:], ["choractl quit", "loginctl terminate-session c2"])

    def session(self, look, **more):
        return self.run_script(ROOT / "dist" / "session" / "chora-session", look, **more)

    def bus_dies(self, *states, process):
        """The wait for chora breaks; then the user manager answers these states."""
        (self.fakes / "states").write_text("".join(f"{state}\n" for state in states))
        self.fake("pgrep", f"#!/bin/sh\nexit {0 if process else 1}\n")
        self.assertEqual(self.session("xp"), 0)
        self.assertEqual(len(self.called(" --wait start ")), 1, "chora starts a second time")
        self.assertEqual(len(self.called("chora-shutdown.target")), 1)

    def test_a_bus_that_ends_does_not_end_the_session(self):
        self.bus_dies("active", "no-bus", "active", "deactivating", "inactive", process=True)
        self.assertEqual(self.lines("states"), [], "the session ends while chora runs")

    def test_a_session_ends_when_chora_is_gone_and_nobody_can_say_so(self):
        self.bus_dies("active", "no-bus", "active", process=False)
        self.assertEqual(self.lines("states"), ["active"])

    def test_the_mouse_pointer_of_xp_stays_in_xp(self):
        self.assertEqual(self.session("xp", XCURSOR_THEME="ModernXP"), 0)
        self.assertIn("XCURSOR_THEME=ModernXP", self.lines("during"))
        self.assertNotIn("XCURSOR_THEME=ModernXP", self.lines("manager"), "GNOME gets the pointer of xp")
        with (self.fakes / "manager").open("a") as manager:
            manager.write("XCURSOR_THEME=ModernXP\n")
        self.assertEqual(self.session("tiling"), 0)
        self.assertNotIn("XCURSOR_THEME=ModernXP", self.lines("during"), "tiling gets the pointer of xp")

    def login(self, before):
        (self.fakes / "chora-runs").touch()
        (self.fakes / "login").write_text(before)
        return self.session("xp")

    def test_a_login_ends_the_chora_that_the_one_before_left(self):
        for before in ("closing\n", "Failed to get path for session 'c2': No session 'c2' known\n"):
            self.assertEqual(self.login(before), 0, before)
            calls = self.called("systemctl")
            stop = calls.index("systemctl --user stop chora@*.service")
            self.assertIn("chora-shutdown.target", calls[stop + 1])
            self.assertLess(stop, calls.index("systemctl --user --wait start chora@xp.service"))
            (self.fakes / "calls").unlink()

    def test_a_login_leaves_a_chora_alone_whose_login_is_open(self):
        for before in ("active\n", "online\n", "Failed to connect to bus: Connection refused\n"):
            self.assertEqual(self.login(before), 1, before)
        self.assertEqual(self.called(" stop ") + self.called(" start "), [])


class Flavor(Scripts):
    """What chora-flavor does before a look starts."""

    def setUp(self):
        super().setUp()
        self.fake("systemctl", SYSTEMCTL)
        self.fake("loginctl", "#!/bin/sh\n")
        self.fake("dbus-update-activation-environment", "#!/bin/sh\n")
        (self.fakes / ".config/chora/flavors/own").mkdir(parents=True)

    def start(self):
        self.assertEqual(self.run_script(ROOT / "dist" / "session" / "chora-flavor", "own"), 0)
        calls = self.lines("calls")
        self.assertEqual(calls[-1], "systemctl --user start --no-block chora-own.target")
        return calls

    def test_the_view_of_the_login_loads_before_the_look_starts(self):
        self.assertNotIn("choractl view load login", self.start())
        (self.fakes / ".config/chora/views").mkdir()
        (self.fakes / ".config/chora/views/login.yaml").write_text("name: login\n")
        self.assertEqual(self.start().count("choractl view load login"), 1)

    def test_a_copy_of_one_flavor_finds_the_shared_scripts(self):
        self.start()
        self.assertEqual(self.lines("shared-dir"), ["/usr/share/chora/flavors/shared"])
        beside = self.fakes / ".config/chora/flavors/shared"
        beside.mkdir()
        self.start()
        self.assertEqual(self.lines("shared-dir"), [str(beside)])

    def test_the_programs_of_xp_draw_the_three_buttons_of_a_window(self):
        """GTK reads the default of a schema that an override gives the desktop of the session."""
        (self.fakes / ".config/chora/flavors/xp").mkdir()
        self.assertEqual(self.run_script(ROOT / "dist" / "session" / "chora-flavor", "xp", XDG_CURRENT_DESKTOP="chora"), 0)
        desktops = self.lines("desktop")[-1].split(":")
        self.assertEqual(desktops[0], "chora", "the files of the portals have its name")
        override = (ROOT / "dist" / "session" / "chora-xp.gschema.override").read_text().splitlines()
        self.assertIn("button-layout=':minimize,maximize,close'", override)
        named = [line for line in override if line.startswith("[")]
        self.assertEqual(named, [f"[org.gnome.desktop.wm.preferences:{desktops[-1]}]"])
        self.start()
        self.assertNotIn(desktops[-1], self.lines("desktop")[-1].split(":"), "another look")

    def test_a_broken_view_keeps_nobody_out(self):
        (self.fakes / ".config/chora/views").mkdir()
        (self.fakes / ".config/chora/views/login.yaml").write_text("name: other\n")
        (self.fakes / "no-core").touch()
        self.start()


if __name__ == "__main__":
    unittest.main()
