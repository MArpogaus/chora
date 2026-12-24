"""The services that a beat of demo/playbook.yaml needs on top of the cube scene (`uses:` of the beat).

Nothing here is demo-only code: it starts the shipped programs beside the session, the way a person's login would
(chora-notify for the sign of a recording, the voice agent with a helper, the HUD host for the question card, chora-tiling
as a look), and puts the fakes of the gates where the real thing needs hardware: the helper (tests/screencast-helper.sh,
an ACP stand-in that asks before it records), the recorder (tests/fake-wf-recorder.py, via `recorder_stub`) and the
voice backends (tests/battle/w16-fakes.py: ASR, TTS and an LLM that answers by a script).

    screencast  chora-notify, chora-voice with the stand-in helper (started), chora-assistant (the card of the question), chora-effects (turned on)
    voice       the fakes, chora-voice with the LLM of the fakes (the typed question `chora-voice ask`)
    tiling      the environment of chora-tiling, for the pane that the voice spawns (`pane.manager tiling` of the construct)
    mc          chora-mc as a pane of the construct (`pane.manager mc`, a live view in the space) with the morning page
                (collectors/morning.py over the plain files of demo/morning, as tests/gate-mc-morning.sh) and the task card
                of the screencast beside the lead
The panes of mc and tiling start through the setting `managers` of the construct (demo/scene-cube.sh), which runs
demo/manager.sh: it reads the environment that `look_env` writes here.
"""

import glob
import json
import os
import shlex
import subprocess
import time
import urllib.request
import wave

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(HERE)
SERVICES = ("screencast", "voice", "tiling", "mc")


class Services:
    """One per take. `need(name)` starts a service once; `stop()` ends every process by its pid."""

    def __init__(self, session, scene_dir, bin_dir):
        self.s = session
        self.dir = os.path.join(scene_dir, "services")
        self.bin = bin_dir
        self.procs = []
        self.started = set()
        self.llm_port = None
        self.fakes = None
        self.voice_proc = None
        self.home = None
        os.makedirs(os.path.join(self.dir, "chora"), exist_ok=True)
        self.share_settings(session.env.get("XDG_CONFIG_HOME"))
        self.terminal_profile()
        self.env = dict(
            session.env,
            XDG_CONFIG_HOME=self.dir,
            XDG_DATA_HOME=os.path.join(self.dir, "data"),
            XDG_STATE_HOME=os.path.join(self.dir, "state"),
            CHORA_BIN=bin_dir,
            RUST_LOG="chora_voice=debug,info,tract_linalg=warn,rmcp=warn",
        )
        self.env.pop("DBUS_SESSION_BUS_ADDRESS", None)
        self.env["PATH"] = f"{self.browser_stub()}:{self.env.get('PATH', '')}"

    def browser_stub(self):
        """The folder of `browser`, the browser of the demo on the docs: the question before it names the program, as it does
        for `foot`, and not the chromium of this machine with its path and its flags (dj3a-2, dj3b-20); they stay in this script."""
        folder = os.path.join(self.dir, "stub-bin")
        os.makedirs(folder, exist_ok=True)
        found = sorted(glob.glob(os.environ.get("CHORA_CHROMIUM", "/opt/pw-browsers/chromium-*/chrome-linux64/chrome")))
        chromium = found[0] if found else "chromium"
        flags = ["--ozone-platform=wayland", "--no-sandbox", "--disable-gpu", "--no-first-run", f"--user-data-dir={REPO}/target/demo-browser", f"file://{REPO}/docs/"]
        path = os.path.join(folder, "browser")
        with open(path, "w", encoding="utf-8") as f:
            f.write(f"#!/bin/sh\nexec {shlex.quote(chromium)} {' '.join(shlex.quote(a) for a in flags)}\n")
        os.chmod(path, 0o755)
        return folder

    def terminal_profile(self):
        """The dotfiles of the person's terminal: a shell that greets with the start of the readme, so a fresh one is no empty
        dark sheet across the space. It stays a shell, which the beat in xp types into."""
        folder = os.path.join(self.dir, "foot")
        os.makedirs(folder, exist_ok=True)
        rc = os.path.join(folder, "bashrc")
        with open(rc, "w", encoding="utf-8") as f:
            f.write(f"PS1='$ '\nhead -n 12 {shlex.quote(os.path.join(REPO, 'README.md'))} | fmt -w 72\necho\n")
        with open(os.path.join(folder, "foot.ini"), "w", encoding="utf-8") as f:
            f.write(f"[main]\nfont=DejaVu Sans Mono:size=13\nshell=bash --noprofile --rcfile {shlex.quote(rc)} -i\n")

    def share_settings(self, config):
        """The services keep their own config folder, but the settings of the system are one file for every look
        (chora_kit::system): theirs is a link to the file of the session."""
        if not config:
            return
        link = os.path.join(self.dir, "chora", "settings.yaml")
        if not os.path.lexists(link):
            os.symlink(os.path.join(config, "chora", "settings.yaml"), link)

    def need(self, names):
        """Starts the services that are not up; answers the names it started."""
        new = []
        for name in names or []:
            if name not in self.started:
                getattr(self, f"start_{name}")()
                self.started.add(name)
                new.append(name)
        return new

    def spawn(self, argv, log, env=None):
        proc = subprocess.Popen(argv, env=env or self.env, stdout=open(os.path.join(self.dir, log), "w"), stderr=subprocess.STDOUT, start_new_session=True)
        self.procs.append(proc)
        return proc

    def until(self, check, seconds, what):
        for _ in range(int(seconds * 4)):
            if check():
                return
            time.sleep(0.25)
        raise RuntimeError(f"services: {what}")

    def answers(self, client, method):
        try:
            self.s.call(client, method)
            return True
        except Exception:  # noqa: BLE001
            return False

    def stop(self):
        for proc in self.procs:
            try:
                os.killpg(proc.pid, 15)
            except (ProcessLookupError, PermissionError):
                pass
        time.sleep(1)
        for proc in self.procs:
            try:
                os.killpg(proc.pid, 9)
            except (ProcessLookupError, PermissionError):
                pass

    def voice_config(self, extra):
        """The one chora-voice of the take: the fakes' ASR, TTS and LLM, and the stand-in helper of the screencast."""
        if self.fakes is None:
            self.fakes = os.path.join(self.dir, "fakes")
            os.makedirs(self.fakes, exist_ok=True)
            with wave.open(f"{REPO}/services/voice/tests/data/corpus/hallo-chora/mic.wav") as w, open(os.path.join(self.fakes, "speech.pcm"), "wb") as out:
                out.write(w.readframes(w.getnframes()))
            open(os.path.join(self.fakes, "mic.cmd"), "w").close()
            self.spawn(["python3", "-I", f"{REPO}/tests/battle/w16-fakes.py", "servers", self.fakes], "fakes.log")
            self.until(lambda: os.path.getsize(os.path.join(self.fakes, "ports")) > 0 if os.path.exists(os.path.join(self.fakes, "ports")) else False, 15, "the fakes write no ports")
            with open(os.path.join(self.fakes, "ports")) as f:
                self.ports = json.load(f)
            self.llm_port = self.ports["llm"]
        work = os.path.join(self.dir, "demo")
        os.makedirs(work, exist_ok=True)
        return f"""asr_url: ws://127.0.0.1:{self.ports['asr']}
tts_url: ws://127.0.0.1:{self.ports['tts']}
llm_url: http://127.0.0.1:{self.llm_port}/v1
capture_cmd: [python3, -I, {REPO}/tests/battle/w16-fakes.py, mic, {self.fakes}]
playback_cmd: [sh, -c, exec cat >/dev/null]
earcons: false
indicator: false
unsandboxed: true
agent_cmd: [sh, {REPO}/tests/screencast-helper.sh]
agent_projects: {{demo: {work}}}
{extra}"""

    def start_voice(self):
        """chora-voice answers the typed question `chora-voice ask` through the LLM of the fakes; its tools are those of
        `choractl mcp` (switch_look, open_desktop), which need methods.call and methods.privileged."""
        self.voice_up()

    def voice_up(self):
        with open(os.path.join(self.dir, "chora", "chora-voice.yaml"), "w") as f:
            f.write(self.voice_config(""))
        for name in ("voice-mcp", "vtext-mcp", "agent"):
            self.s.ctl("grant", name, "methods.call", "methods.privileged", "activation.token")
        self.voice_proc = self.spawn([f"{self.bin}/chora-voice"], "voice.log")
        self.until(lambda: self.answers("voice", "state"), 40, "chora-voice does not answer")

    def drop_voice(self):
        """Ends the chora-voice of the take, so that a fake voice agent (tests/fake-voice.py) is the only one that
        answers the questions of the helper."""
        proc = self.voice_proc
        if proc is None:
            return
        self.voice_proc = None
        try:
            os.killpg(proc.pid, 15)
        except (ProcessLookupError, PermissionError):
            pass
        proc.wait(timeout=10)
        self.until(lambda: not self.answers("voice", "state"), 15, "chora-voice does not go")

    def start_screencast(self):
        with open(os.path.join(self.dir, "chora", "chora-assistant.yaml"), "w") as f:
            f.write("enabled: true\nposition: null\n")
        looks = [f"{name}={REPO}/plugins/chora-notify/looks/{name}" for name in ("construct", "construct-dark", "mc", "mc-dark", "tiling", "tiling-dark")]
        looks.append(f"xp={REPO}/flavors/xp/assets/notify")
        notify = [f"{self.bin}/chora-notify", "--assets", f"{REPO}/plugins/chora-notify/assets"]
        self.spawn(notify + [arg for look in looks for arg in ("--look", look)], "notify.log")
        self.until(lambda: self.answers("notify", "state.get"), 15, "chora-notify does not answer")
        self.need(["voice"])
        self.spawn([f"{self.bin}/chora-assistant"], "assistant.log")
        self.until(lambda: bool(self.s.query("owner:assistant")), 20, "the HUD host does not start")
        self.s.call("voice", "agent", {"tool": "agent_start", "project": "demo", "name": "coder"})
        with open(os.path.join(self.dir, "chora", "chora-effects.yaml"), "w") as f:
            f.write("enabled: true\n")
        self.spawn([f"{self.bin}/chora-effects"], "effects.log")
        self.until(lambda: self.answers("effects", "state.get"), 20, "chora-effects does not answer")

    def look_env(self, look, env):
        """The environment of the pane of `look` for demo/manager.sh, in the config folder of the scene."""
        config = self.s.env["XDG_CONFIG_HOME"]
        with open(os.path.join(config, f"{look}.env"), "w", encoding="utf-8") as f:
            f.write("".join(f"{k}={shlex.quote(v)}\n" for k, v in env.items() if k.isidentifier()))

    def start_tiling(self):
        """The voice spawns the tiling pane (beat 5); its output is known once the pane stands (`tiling_output`)."""
        stub = os.path.join(os.path.dirname(self.dir), "stub")
        self.take_clock()
        self.look_env("tiling", dict(self.env, CHORA_FLAVOR_DIR=f"{REPO}/flavors/tiling", PATH=f"{stub}:{self.bin}:{os.environ['PATH']}"))

    def take_clock(self):
        """The bar of the tiling look shows the clock of the take (dj1-8): the clock module of waybar reads the wall clock of the
        machine, so waybar.json of the config folder swaps it for one that runs `date`, the stand-in of the take (07:42, a Sunday). The Looks
        word is the plain word, not the list of the looks that run (dj2-17)."""
        folder = os.path.join(self.dir, "chora", "tiling")
        os.makedirs(folder, exist_ok=True)
        over = {"modules-center": ["custom/clock"], "custom/clock": {"exec": "date '+%a %d %b %H:%M'", "interval": 5, "tooltip": False}, "custom/looks": {"exec": "echo '{\"text\": \"Looks\"}'"}}
        with open(os.path.join(folder, "waybar.json"), "w", encoding="utf-8") as f:
            json.dump(over, f)

    def start_mc(self):
        sources = os.path.join(self.dir, "morning")
        home = self.home or os.path.join(self.dir, "home")
        os.makedirs(home, exist_ok=True)
        cache = os.path.join(self.dir, "cache")
        self.seed_weather(os.path.join(cache, "chora-mc"))
        stub = os.path.join(os.path.dirname(self.dir), "stub")
        env = dict(self.env, HOME=home, XDG_VIDEOS_DIR=os.path.join(home, "Videos"), XDG_CACHE_HOME=cache, MC_WEATHER="Konstanz", MC_MAIL=f"{sources}/Maildir", MC_READING=f"{sources}/reading.md", PATH=f"{stub}:{self.bin}:{os.environ.get('PATH', '')}")
        subprocess.run(["sh", f"{REPO}/demo/morning/seed.sh", sources], env=env, check=True)
        with open(os.path.join(self.dir, "chora", "chora-mc.yaml"), "w") as f:
            f.write("theme: light\n")
        self.look_env("mc", env)
        self.mc_output = self.s.call("construct", "pane.manager", {"manager": "mc", "size": [1280, 720]})["output"]
        self.until(lambda: self.answers("mc", "scene.list"), 40, "chora-mc does not answer")
        subprocess.run(["python3", "-I", f"{REPO}/plugins/chora-mc/collectors/morning.py", f"{sources}/agenda.org"], env=env, check=True, capture_output=True, timeout=60)
        self.s.call("mc", "panel.set", {"scene": "morning", "panel": "overnight", "title": "Overnight", "lines": ["Coder: tidied the notes for Friday.", "Coder: nothing needs you before the standup."]})
        self.s.call("mc", "region.put", {"content": "screencast", "region": "right", "slot": -3})
        self.s.call("mc", "scene.show", {"name": "morning"})

    def seed_weather(self, folder):
        """The weather of the demo, in the cache that collectors/morning.py reads (an hour young): the page shows a day of the
        weather and the take reaches no network (dm-19)."""
        os.makedirs(folder, exist_ok=True)
        hours = [{"time": str(h * 100), "chanceofrain": "5"} for h in range(0, 24, 3)]
        data = {"current_condition": [{"weatherDesc": [{"value": "Sunny intervals"}], "temp_C": "9"}], "weather": [{"mintempC": "4", "maxtempC": "12", "hourly": hours}]}
        with open(os.path.join(folder, "weather.json"), "w") as f:
            json.dump(data, f)

    def hear(self, text, tool, args):
        """A sentence by the spoken path of the voice of the take: the microphone of the fakes speaks, their ASR hears it, the LLM
        of the fakes answers it with the tool call, and a tool that asks first shows its question on the screen (the person
        answers it with a click, not with the voice)."""
        for path, body in (("_llm", {"tool": tool, "args": args}), ("_llm", {"text": "Done."}), ("_asr", {"text": text})):
            request = urllib.request.Request(f"http://127.0.0.1:{self.llm_port}/{path}", data=json.dumps(body).encode(), method="POST")
            urllib.request.urlopen(request, timeout=5).read()
        with open(os.path.join(self.fakes, "mic.cmd"), "a", encoding="utf-8") as f:
            f.write("speech\n")

    def say(self, text, tool, args, yes=False):
        """A sentence by the typed path of the voice: the LLM of the fakes answers it with the tool call, then with one word.
        `yes`: the person confirms the tool (cube.open and run_program ask first), as `chora-voice ask --yes`."""
        for body in ({"tool": tool, "args": args}, {"text": "Done."}):
            request = urllib.request.Request(f"http://127.0.0.1:{self.llm_port}/_llm", data=json.dumps(body).encode(), method="POST")
            urllib.request.urlopen(request, timeout=5).read()
        done = subprocess.run([f"{self.bin}/chora-voice", "--name", "vtext", "ask", *(["--yes"] if yes else []), text], env=self.env, capture_output=True, text=True, timeout=60)
        with open(os.path.join(self.dir, "say.log"), "a", encoding="utf-8") as f:
            f.write(f"{text!r} {tool} {json.dumps(args)}: {done.returncode}\n{done.stdout}{done.stderr}\n")
        if done.returncode != 0:
            raise RuntimeError(f"chora-voice ask {text!r}: {done.stdout[-300:]} {done.stderr[-300:]}")
