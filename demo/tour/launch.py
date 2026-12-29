#!/usr/bin/env python3
"""Starts the sessions of the tour: a headless chora with a look, its
companions, a stand-in wpctl, the fake voice agent. Every pid is kept, and
`stop` ends them by pid."""

import contextlib
import json
import os
import pathlib
import shutil
import signal
import subprocess
import sys
import tempfile
import time

REPO = os.environ.get("TOUR_REPO") or str(pathlib.Path(__file__).resolve().parents[2])
BIN = os.environ.get("CHORA_BIN") or f"{REPO}/target/debug"
DEMO_HOME = os.environ.get("DEMO_HOME", "/home/user")
SIZE = os.environ.get("DEMO_SIZE", "1280x720")
"""The output of a session, the name that the scripts of the construct film read too."""
WIDTH, HEIGHT = map(int, SIZE.split("x"))


def at(x, y):
    """The point of the output that lies where `x, y` lies on one of 1280x720."""
    return x * WIDTH / 1280, y * HEIGHT / 720


NOTES = f"{DEMO_HOME}/notes"
SCRATCH = os.environ.get("TOUR_SCRATCH") or os.path.join(tempfile.gettempdir(), "tour")
CONTENT = f"{REPO}/demo/content.py"
WALLPAPER = ["swaybg", "-m", "fill", "-i", f"{REPO}/flavors/tiling/wallpaper.png"]
"""The wallpaper of the tiling look, as `chora-tiling --launch swaybg` starts it for the dark theme."""
PAPER = [*WALLPAPER[:-1], f"{REPO}/flavors/tiling/wallpaper-paper.png"]
"""The wallpaper of tiling in the light theme."""
SAMPLE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "sample.rs")

ENTRIES = [
    {"seq": 1, "role": "user", "text": "Please tidy the notes for Friday."},
    {"seq": 2, "role": "agent", "text": "I will go through your notes and group them by day."},
    {"seq": 3, "role": "tool", "text": "Read notes/friday.md"},
    {"seq": 4, "role": "agent", "text": "Friday has three items now. I would like to write the summary."},
]


NOTICE_SECONDS = 600
NOTIFY_WAIT = 15

LAUNCHER_PATH = "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
LAUNCHER_DATA_DIRS = "/usr/local/share:/usr/share"
LAUNCHER_CONFIG_DIRS = "/etc/xdg"
"""TOUR-LAUNCH: the xp start menu lists the desktop files that PATH and XDG_DATA_DIRS reach, so a
run that took the environment of its shell showed other launchers than another run (xp-item-3
"UXTerm" in the replay, "Foot" in the take). Every session of the tour gets this one."""


MIN_FUZZEL = (1, 11)
"""The package minimum (tests/gate-package-deps.sh, merge-gate tool_minimums): fuzzel 1.9.2 ignores clicks."""


TOOL_VERSION = pathlib.Path(__file__).resolve().parents[2] / "tests/tool-version.sh"
"""The version parse of the harness's own tree, not of TOUR_REPO: the v8 tree of the replay has none (rtr4-5)."""


def fuzzel_version(binary):
    out = subprocess.run([str(TOOL_VERSION), binary], capture_output=True, text=True).stdout.strip()
    return tuple(int(x) for x in out.split(".")) if out else ()


def supported_fuzzel():
    """The first fuzzel of the shell PATH or LAUNCHER_PATH that is MIN_FUZZEL or later; the tour stops
    with one line when there is none, because it would judge an unsupported setup (rml1-1)."""
    seen = []
    for d in (os.environ.get("PATH", "") + ":" + LAUNCHER_PATH).split(":"):
        path = shutil.which("fuzzel", path=d) if d else None
        if path and path not in seen:
            seen.append(path)
            if fuzzel_version(path) >= MIN_FUZZEL:
                return path
    raise RuntimeError("harness: no fuzzel >= %d.%d on PATH (found: %s)" % (*MIN_FUZZEL, ", ".join(seen) or "none"))


def notify_config(position="bottom_right"):
    """The chora-notify.yaml of every session of the tour, in one place. chora-notify expires a card
    on the wall clock (default 10 s) and `choractl record` steps the scene clock (a frame takes
    seconds of wall time), so a card was gone before its frames were reached (tour r1 F-1, rt-2).
    This keeps it for NOTICE_SECONDS. Notify on the scene clock is the product fix (backlog)."""
    return f"position: {position}\nshortest: {NOTICE_SECONDS}\nlongest: {NOTICE_SECONDS}\n"


def tiling_argv(binary, *args):
    """The command of chora-tiling. A build that knows `--no-companions` (ccf7ebab: chora-tiling starts
    its own bar and wallpaper) gets it, because a chapter starts the companions itself: two bars on one
    output put the tiles 40 px lower and left the second bar without its modules. A build that does not
    know it (733967aa) is started as it is."""
    help_text = subprocess.run([binary, "--help"], capture_output=True, text=True).stdout
    return [binary, *(["--no-companions"] if "--no-companions" in help_text else []), *args]


TILE_WAIT = 3
"""Seconds a content window waits for its tile before it draws; it draws again at each new size."""


FOOT = "/usr/bin/foot -o colors-dark.background=1a1b26 -o colors-dark.foreground=c0caf5 -o pad=14x12 -o cursor.blink=no"
"""The real terminal in the colors of the drawn programs."""


def pane_stub(kinds):
    """The `foot` of a chapter with panes: each new window draws the next of `kinds` of demo/content.py and
    the last one from then on. The app stays foot, so a pane has the name that a person sees."""
    cases = " ".join(f"{n}) k='{kind}' ;;" for n, kind in enumerate(kinds[:-1]))
    return f"""#!/bin/sh
c=$0.count; n=$(cat "$c" 2>/dev/null || echo 0); echo $((n+1)) >"$c"
case $n in {cases} *) k='{kinds[-1]}' ;; esac
exec {FOOT} -o 'font=DejaVu Sans Mono:size=13' -e sh -c "exec python3 -I {CONTENT} --follow $k"
"""


def foot_stub(directory, history, sample):
    """The `foot` of the tiling chapter: the first terminal is a shell with a fixed prompt in the
    notes folder, the others show code, notes and page of the tour once their tile is in place."""
    return f"""#!/bin/sh
c={directory}/count; n=$(cat $c 2>/dev/null || echo 0); echo $((n+1)) >$c
if [ $n = 0 ]; then echo "PS1='$ '" >$c.rc; exec env HISTFILE={history} PROMPT_COMMAND='history -a' {FOOT} --app-id=shell --title=shell -o 'font=DejaVu Sans Mono:size=10' sh -c 'cd {NOTES}; exec bash --rcfile {directory}/count.rc -i'; fi
case $((n % 3)) in 1) k=code;; 2) k=notes;; 0) k=page;; esac
args=""; [ $k = code ] && args={sample}
exec {FOOT} --app-id=$k --title=$k -o 'font=DejaVu Sans Mono:size=13' -e sh -c "sleep {TILE_WAIT}; exec python3 -I {CONTENT} --follow $k $args"
"""


CLOCK_EPOCH = 1796542920
"""2026-12-06 07:42 UTC, a Sunday morning: the one time of day of every take (dm-19, dm-20)."""
LOG_ACTS = "info,chora_kit::acts=trace"
"""The runtime of the plugins logs each act; gaps.py reads from it what a tour shows."""


def date_stub(directory):
    """A `date` first on PATH that tells CLOCK_EPOCH in UTC, whatever the format: mc runs `date` for its
    clocks (plugins/chora-mc/src/region.rs), so two takes an hour apart would show two times."""
    path = os.path.join(directory, "date")
    with open(path, "w") as f:
        f.write(f"#!/bin/sh\nexec env TZ=UTC /bin/date -d @{CLOCK_EPOCH} \"$@\"\n")
    os.chmod(path, 0o755)


def recorder_stub(directory):
    """A wf-recorder on PATH: the stand-in of tests/gate-screencast.sh that records with grim and ffmpeg
    (the playbook beat 2 runs the shipped door, `screencast.sh`, which looks for `wf-recorder`)."""
    path = os.path.join(directory, "wf-recorder")
    with open(path, "w") as f:
        f.write(f'#!/bin/sh\nexec python3 -I "{REPO}/tests/fake-wf-recorder.py" "$@"\n')
    os.chmod(path, 0o755)


def wpctl_stub(directory):
    path = os.path.join(directory, "wpctl")
    state = os.path.join(directory, "wpctl.state")
    with open(state, "w") as f:
        f.write("0.40 0\n")
    with open(f"{state}.mic", "w") as f:
        f.write("1.00 0\n")
    with open(path, "w") as f:
        f.write(
            """#!/bin/bash
state=%s
case "$*" in *SOURCE*) state=$state.mic ;; esac
read -r vol mute <"$state"
case "$1" in
get-volume)
    if [ "$mute" = 1 ]; then echo "Volume: $vol [MUTED]"; else echo "Volume: $vol"; fi ;;
set-volume) last=${@: -1}
    case "$last" in
    *%%+) vol=$(awk "BEGIN{printf \\"%%.2f\\", $vol+${last%%%%?+}/100}") ;;
    *%%-) vol=$(awk "BEGIN{printf \\"%%.2f\\", $vol-${last%%%%?-}/100}") ;;
    *%%) vol=$(awk "BEGIN{printf \\"%%.2f\\", ${last%%%%?}/100}") ;;
    *) vol=$last ;;
    esac
    echo "$vol $mute" >"$state" ;;
set-mute) case "$3" in 1) mute=1 ;; 0) mute=0 ;; toggle) mute=$((1-mute)) ;; esac; echo "$vol $mute" >"$state" ;;
esac
"""
            % state
        )
    os.chmod(path, 0o755)


def programs_yaml(stub):
    items = [
        ("Editor", "editor", f"nano {NOTES}/friday.md"),
        ("Notes", "notes", "python3 -I %s notes" % CONTENT),
        ("Chart", "chart", "python3 -I %s palette" % CONTENT),
        ("Page", "page", "python3 -I %s page" % CONTENT),
    ]
    out = "programs:\n"
    for title, script, command in items:
        path = os.path.join(stub, f"chora-{script}")
        with open(path, "w") as f:
            f.write(
                "#!/bin/sh\nexec foot --app-id=%s --title=%s -o pad=14x12 -o colors-dark.background=1a1b26 "
                "-o colors-dark.foreground=c0caf5 -o 'font=DejaVu Sans Mono:size=9' -o cursor.blink=no "
                "-e sh -c '%s; exec sleep infinity'\n" % (title, title, command)
            )
        os.chmod(path, 0o755)
        out += f"  - title: {title}\n    command: chora-{script}\n    icon: utilities-terminal\n"
    return out


def without_writers(directory, path):
    """PATH without the writers: every PATH entry that resolves to /usr/bin (/bin is a link
    to it) is replaced by one link farm that lacks lowriter and mousepad. This container has
    LibreOffice, which opens no window in the headless session, so Notepad would try it first
    and say nothing (tour v7 F-1: /bin was left in PATH and leaked it). Without a GUI editor
    Notepad shows its honest notice. Asserts the leak is gone."""
    farm = f"{directory}/usrbin"
    if not os.path.isdir(farm):
        os.makedirs(farm)
        for name in os.listdir("/usr/bin"):
            if name not in ("lowriter", "mousepad", "soffice", "libreoffice"):
                os.symlink(f"/usr/bin/{name}", f"{farm}/{name}")
    real = os.path.realpath("/usr/bin")
    out = []
    for p in path.split(":"):
        if p and os.path.isdir(p) and os.path.realpath(p) == real:
            if farm not in out:
                out.append(farm)
        else:
            out.append(p)
    joined = ":".join(out)
    if shutil.which("lowriter", path=joined):
        raise RuntimeError("harness: lowriter still on PATH: " + joined)
    return joined


def notepad_stub(stub, letter=f"{NOTES}/letter.txt"):
    """The GUI editor that Notepad of xp finds (a `mousepad` on PATH): a foot window that appends what is typed to
    `letter`, so a gate reads the text from a file. Returns the path of the stub."""
    path = f"{stub}/mousepad"
    with open(path, "w") as f:
        f.write(f"#!/bin/sh\nexec foot --app-id=Notepad --title=Notepad -o pad=14x12 -o colors-dark.background=ffffff -o colors-dark.foreground=000000 -o 'font=DejaVu Sans Mono:size=11' -o cursor.blink=no -e sh -c \'cat >>{letter}\'\n")
    os.chmod(path, 0o755)
    return path


def notepad_app(stub, letter=f"{NOTES}/letter.txt"):
    """The Notepad of the demo (a `mousepad` on PATH): demo/notepad.py in a white foot window titled "Untitled - Notepad", a menu
    bar on its first row and a beam as caret; its size is a whole number of letters, so the bar ends at its edge. It writes the
    whole text to `letter` after each key. Returns the path."""
    path = f"{stub}/mousepad"
    app = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "notepad.py")
    with open(path, "w") as f:
        f.write(
            f"#!/bin/sh\nexec foot --app-id=Notepad --title='Untitled - Notepad' -o pad=0x0 -o colors-dark.background=ffffff -o colors-dark.foreground=000000"
            f" -o 'font=DejaVu Sans Mono:size=11' -o cursor.style=beam -o cursor.blink=no --window-size-chars=77x28 -e python3 -I {os.path.realpath(app)} {letter}\n"
        )
    os.chmod(path, 0o755)
    return path


FRIDAY = "# Friday\n\n- Release notes for 0.9 (Anna, by noon)\n- Review the cube merge request\n- Design review at 15:30\n"


def started_pids(answer):
    """The pid in the answer of `choractl run`; none for a unit of systemd, or when nothing started."""
    try:
        pid = json.loads(answer).get("pid")
    except ValueError:
        return []
    return [pid] if pid else []


def beside(log):
    """The log of the programs that stand beside the look of a session with this log."""
    return os.path.join(os.path.dirname(log), "companions.log")


def companion_pids(argv, env):
    """Starts a program beside a look, and what a session has to end of it: a program of chora waits on its own
    30 s for a core that comes back (COME_BACK of chora_kit::runtime), and the next step would find it. Any other
    program goes with the core; a `dbus-run-session` that a signal ends would leave its daemon."""
    said = ["sh", "-c", 'log=$1; shift; exec "$@" >>"$log" 2>&1', "sh", beside(env["CHORA_LOG"])]
    started = subprocess.run([f"{BIN}/choractl", "run", "setsid", *said, *argv], env=env, check=False, capture_output=True, text=True)
    return started_pids(started.stdout) if argv[0].startswith(f"{BIN}/") else []


class Launcher:
    def __init__(self, name, size=SIZE, entries=None):
        """`entries`: the transcript of the fake voice agent, `ENTRIES` unless the chapter says another (rtr7-1:
        a chapter never changes the list itself, `run.py` runs them in one process)."""
        self.entries = ENTRIES if entries is None else entries
        os.makedirs(SCRATCH, exist_ok=True)
        self.dir = tempfile.mkdtemp(prefix=f"{name}.", dir=SCRATCH)
        os.makedirs(NOTES, exist_ok=True)
        with open(f"{NOTES}/friday.md", "w") as f:
            f.write(FRIDAY)
        os.makedirs(f"{self.dir}/data/nano", exist_ok=True)
        self.name = name
        self.size = size
        self.pids = []
        self.env = None
        self.core_env = {}

    def base_env(self):
        env = dict(os.environ)
        fuzzel_dir = f"{self.dir}/fuzzel"
        os.makedirs(fuzzel_dir, exist_ok=True)
        if not os.path.lexists(f"{fuzzel_dir}/fuzzel"):
            os.symlink(supported_fuzzel(), f"{fuzzel_dir}/fuzzel")
        env["PATH"] = f"{self.dir}/stub:{BIN}:{fuzzel_dir}:{self.path_without_writer(LAUNCHER_PATH)}"
        env["XDG_DATA_DIRS"] = LAUNCHER_DATA_DIRS
        env["XDG_CONFIG_DIRS"] = LAUNCHER_CONFIG_DIRS
        env["CHORA_TEST_ACCEPT_INJECTED_KEYS"] = "1"
        env["CHORA_FRAME_BUDGET_US"] = "500000"
        env["CHORA_NOW"] = str(CLOCK_EPOCH)
        env["RUST_LOG"] = LOG_ACTS
        env.pop("DBUS_SESSION_BUS_ADDRESS", None)
        env["XDG_CONFIG_HOME"] = f"{self.dir}/config"
        env["XDG_DATA_HOME"] = f"{self.dir}/data"
        env["XDG_STATE_HOME"] = f"{self.dir}/state"
        env["XDG_PICTURES_DIR"] = f"{self.dir}/pictures"
        env["GALLIUM_DRIVER"] = "llvmpipe"
        env["LIBGL_ALWAYS_SOFTWARE"] = "1"
        egl = os.path.expanduser("~/.local/opt/mesa-egl")
        if os.path.isdir(egl):
            env["LD_LIBRARY_PATH"] = f"{egl}/usr/lib64:{env.get('LD_LIBRARY_PATH', '')}"
            env["__EGL_VENDOR_LIBRARY_FILENAMES"] = f"{egl}/usr/share/glvnd/egl_vendor.d/50_mesa.json"
        return env

    def path_without_writer(self, path):
        """PATH without the writers: see `without_writers`."""
        return without_writers(self.dir, path)

    def spawn(self, argv, env, log, **kw):
        out = open(os.path.join(self.dir, log), "w")
        p = subprocess.Popen(argv, env=env, stdout=out, stderr=subprocess.STDOUT, start_new_session=True, cwd=NOTES, **kw)
        self.pids.append(p.pid)
        return p

    def start(self, startup, flavor=None, test_flags="--test-injected-press-is-real", voice=True, companions=(), extra_config=None, xp=False, outputs=None):
        os.makedirs(f"{self.dir}/stub", exist_ok=True)
        os.makedirs(f"{self.dir}/config/chora", exist_ok=True)
        wpctl_stub(f"{self.dir}/stub")
        date_stub(f"{self.dir}/stub")
        for name, text in {"chora-notify.yaml": notify_config(), **(extra_config or {})}.items():
            with open(f"{self.dir}/config/chora/{name}", "w") as f:
                f.write(text)
        env = self.base_env()
        if test_flags:
            env["CHORA_TEST_FLAGS"] = test_flags
        env["CHORA_LOG"] = f"{self.dir}/chora.log"
        if flavor:
            env["CHORA_FLAVOR_DIR"] = f"{REPO}/flavors/{flavor}"
        bus_env = {}
        if xp:
            addr = f"unix:path={self.dir}/bus"
            self.spawn(["dbus-daemon", "--session", "--nofork", f"--address={addr}"], env, "dbus.log")
            env["DBUS_SESSION_BUS_ADDRESS"] = addr
            env["CHORA_TEST_KEEP_BUS"] = "1"
            time.sleep(0.5)
        head = self.spawn([f"{REPO}/tests/headless-session.sh", outputs or self.size] + (["--", *startup] if startup else []), env, "headless.out")
        self.session_pid = head.pid
        out = f"{self.dir}/headless.out"
        for _ in range(240):
            if "CHORA_SOCKET=" in open(out).read():
                break
            time.sleep(0.25)
        else:
            raise RuntimeError("no session: " + open(out).read()[-500:])
        kv = dict(line.split("=", 1) for line in open(out).read().splitlines() if "=" in line)
        self.core_env = {
            "CHORA_SOCKET": kv["CHORA_SOCKET"],
            "XDG_RUNTIME_DIR": kv["XDG_RUNTIME_DIR"],
            "WAYLAND_DISPLAY": kv["WAYLAND_DISPLAY"],
        }
        env.update(self.core_env)
        self.env = env
        subprocess.run([f"{BIN}/choractl", "grant", "choractl", "input.inject", "methods.call", "methods.privileged", "screen.capture"], env=env, check=True, capture_output=True)
        if voice:
            self.start_voice(env)
        for argv in companions:
            self.companion(argv, env)
        if not any(argv[0].endswith("chora-notify") for argv in companions):
            self.ensure_notify(env)
        return env

    def companion(self, argv, env):
        """Starts a program beside the look as its flavor does; `stop` ends it."""
        self.pids += companion_pids(argv, env)

    def ensure_notify(self, env):
        """Every product starts chora-notify; a look without it shows no notice and no launcher failure.
        Returns once `choractl call notify state.get` answers, or stops with one line (rtl1-1). On the v8 replay
        (TOUR_BASELINE) it does nothing: the 733967aa chora-notify has no method to ask, and a v8 look that did
        not start it ran without it, as the r3 replay did (rtr4-4)."""
        if os.environ.get("TOUR_BASELINE"):
            return
        state = [f"{BIN}/choractl", "call", "notify", "state.get"]
        serving = lambda: subprocess.run(state, env=env, capture_output=True).returncode == 0
        if serving():
            return
        self.companion([f"{BIN}/chora-notify"], env)
        end = time.monotonic() + NOTIFY_WAIT
        while not serving():
            if time.monotonic() > end:
                raise RuntimeError("harness: chora-notify does not answer notify state.get after %d s" % NOTIFY_WAIT)
            time.sleep(0.2)

    def start_voice(self, env):
        entries = f"{self.dir}/entries.json"
        with open(entries, "w") as f:
            json.dump(self.entries, f)
        fifo = f"{self.dir}/voice.in"
        os.mkfifo(fifo)
        venv = dict(env)
        venv["FAKE_VOICE_ENTRIES"] = entries
        venv["FAKE_VOICE_KEYS"] = "1"
        log = open(f"{self.dir}/voice.log", "w")
        self.voice = subprocess.Popen(
            ["python3", "-I", f"{REPO}/tests/fake-voice.py", f"{self.dir}/claims"],
            env=venv,
            stdin=os.open(fifo, os.O_RDWR),
            stdout=log,
            stderr=subprocess.STDOUT,
            start_new_session=True,
        )
        self.pids.append(self.voice.pid)
        self.fifo = os.open(fifo, os.O_RDWR)

    def emit(self, event, data):
        os.write(self.fifo, f"{event} {json.dumps(data)}\n".encode())

    def stop(self):
        for pid in reversed(self.pids):
            try:
                os.kill(pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
        time.sleep(1.5)
        for pid in self.pids:
            try:
                os.kill(pid, signal.SIGKILL)
            except ProcessLookupError:
                pass


class SceneScript:
    """Runs one of demo/scene-*.sh and takes its session as the one of the tour."""

    def __init__(self, name, script, theme="light", writers=True, home=False, notepad=notepad_stub):
        """`writers=False`: the PATH of the scene has no LibreOffice and no mousepad (`without_writers`), and the stand-in
        editor of `notepad_stub` is first on it before the scene starts (xp looks for its editor once, at its start)."""
        os.makedirs(SCRATCH, exist_ok=True)
        self.dir = tempfile.mkdtemp(prefix=f"{name}.", dir=SCRATCH)
        os.makedirs(f"{self.dir}/stub", exist_ok=True)
        wpctl_stub(f"{self.dir}/stub")
        date_stub(f"{self.dir}/stub")
        recorder_stub(f"{self.dir}/stub")
        self.videos = f"{self.dir}/videos"
        if home:
            self.videos = f"{self.dir}/home/Videos"
            os.makedirs(self.videos, exist_ok=True)
        path = os.environ["PATH"] if writers else without_writers(self.dir, os.environ["PATH"])
        if not writers:
            notepad(f"{self.dir}/stub")
        env = dict(
            os.environ,
            CHORA_BIN=BIN,
            PATH=f"{self.dir}/stub:{path}",
            XDG_VIDEOS_DIR=self.videos,
            CHORA_NOW=str(CLOCK_EPOCH),
            CHORA_LOG=f"{self.dir}/chora.log",
            RUST_LOG=LOG_ACTS,
        )
        if home:
            env["HOME"] = f"{self.dir}/home"
        self.log = f"{self.dir}/scene.out"
        out = open(self.log, "w")
        self.proc = subprocess.Popen([f"{REPO}/demo/{script}", theme], env=env, stdout=out, stderr=subprocess.STDOUT, start_new_session=True)
        self.pids = [self.proc.pid]
        self.companions = []
        try:
            self.await_scene()
        except BaseException:
            self.stop()
            raise
        kv = dict(line.split("=", 1) for line in open(self.log).read().splitlines() if "=" in line)
        self.env = dict(os.environ, CHORA_NOW=str(CLOCK_EPOCH), PATH=f"{BIN}:{os.environ['PATH']}", CHORA_SOCKET=kv["CHORA_SOCKET"], XDG_RUNTIME_DIR=kv["XDG_RUNTIME_DIR"], WAYLAND_DISPLAY=kv["WAYLAND_DISPLAY"], CHORA_LOG=f"{self.dir}/chora.log")
        if kv.get("XDG_CONFIG_HOME"):
            self.env["XDG_CONFIG_HOME"] = kv["XDG_CONFIG_HOME"]

    def await_scene(self):
        for _ in range(480):
            if "DEMO_READY=1" in open(self.log).read():
                return
            time.sleep(0.5)
        raise RuntimeError("scene did not stand: " + open(self.log).read()[-600:])

    def companion(self, argv):
        """Starts a program beside the look; `stop` ends it."""
        self.companions += companion_pids(argv, self.env)

    def stop(self):
        """The script ends its programs itself; a slow machine needs longer than two seconds for it. What is still
        there after 20 seconds goes with its whole group, so that no program stays."""
        for pid in self.companions:
            with contextlib.suppress(ProcessLookupError):
                os.kill(pid, signal.SIGTERM)
        self.proc.terminate()
        try:
            self.proc.wait(timeout=20)
        except subprocess.TimeoutExpired:
            os.killpg(self.proc.pid, signal.SIGKILL)
            self.proc.wait()
