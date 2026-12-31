#!/usr/bin/python3 -I
"""The hands and eyes of a simulated user: screen and input, nothing else.

Usage: PERSONA_ENV=FILE python3 -I tests/persona/act.py ACTION ...
  look [--max-side N] [--output NAME]
                             save a capture as PNG, print its path, the
                             size of the capture, of the screen and the scale;
                             NAME is the screen (default: the first one)
  click X Y [--button left|right] [--double]
  move X Y
  drag X1 Y1 X2 Y2 [--beyond] [--look]
                             --beyond: the end may lie outside the capture,
                             as on the screen beside it; --look: save a
                             capture before the button goes up, as `look`
  type TEXT...               the rest of the line is the text, also when it
                             starts with a dash; a line break in it is the
                             key Return, as a hand ends a line
  key COMBO                  for example Super+Return, Return, Ctrl+c
  scroll DX DY               logical pixels; positive DY scrolls down

PERSONA_ENV is the session.env that tests/persona/session.sh wrote. Each
action appends one JSON line to its PERSONA_LOG: time, action,
arguments, ok, result. Exit status 0 on success, 1 on a failed action,
2 on a bad command.

With PERSONA_CHECK=1 each action is followed by tests/persona/check.py, which
runs the invariants of the acts and writes $PERSONA_DIR/breaches.jsonl; the
persona sees nothing of it and does not wait for it: the check runs in a
process of its own, and only the next input (not a look) and `check.py end`
wait for the checks before them.

A click, and the press of a drag, come after four small moves that end on
the target, each sent alone, as a hand moves: a launcher (fuzzel) selects the
row under the pointer only from its second motion on, and a click after one
move starts the row that was highlighted before. A drag carries in small
steps, each sent alone, and settles at the end, and a double click pauses between its clicks: a word
processor selects up to the last motion that it saw before the release, and a
file manager does not open at two clicks in one instant.

Coordinates of click, move and drag are pixels of the last capture, as the
persona sees them on the PNG; act.py scales them to the logical pixels of
the output (the capture size divided by the scale that `look` printed).
Before the first look they are logical pixels. Scroll takes no position and
is never scaled.
"""

import argparse
import contextlib
import fcntl
import json
import os
import subprocess
import sys
import time

BUTTONS = {"left": 272, "right": 273}
TIMEOUT = 20
CHECK_TIMEOUT = 60
LAST_LOOK = "last_look.json"
PENDING = "checks.pending"
CHAIN = "checks.chain"
TICKET = "checks.ticket"
TURN_POLL = 0.05
TURN_LIMIT = 4 * CHECK_TIMEOUT
APPROACH_STEPS = 3
APPROACH_PAUSE = 0.05
CARRY_STEPS = 12
CARRY_PAUSE = 0.03
SETTLE_MOVES = 3
SETTLE_STEP = 0.08
DOUBLE_PAUSE = 0.12
SETTLE_PAUSE = 0.1
SETTLE_LIMIT = 1.5


def load_env(path):
    """Read the KEY=VALUE lines of the session file into a dict."""
    env = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            key, sep, value = line.rstrip("\n").partition("=")
            if sep:
                env[key] = value
    return env


def choractl(env, *args, stdin=None):
    """Run choractl as the client persona; return (ok, output)."""
    run_env = {
        "PATH": env["PATH"],
        "CHORA_SOCKET": env["CHORA_SOCKET"],
        "XDG_RUNTIME_DIR": env["XDG_RUNTIME_DIR"],
        "HOME": os.environ.get("HOME", "/"),
    }
    try:
        p = subprocess.run(
            ["choractl", "--name", "persona", *args],
            input=stdin,
            capture_output=True,
            text=True,
            timeout=TIMEOUT,
            env=run_env,
            check=False,
        )
    except (OSError, subprocess.TimeoutExpired) as e:
        return False, str(e)
    text = (p.stdout + p.stderr).strip()
    return p.returncode == 0, text


def last_look_path(env):
    """Name the file that holds the scale and origin of the last capture."""
    return os.path.join(env["PERSONA_DIR"], LAST_LOOK)


def to_screen(env, x, y, beyond=False):
    """Turn a position on the last capture into logical pixels."""
    try:
        with open(last_look_path(env), encoding="utf-8") as f:
            last = json.load(f)
    except FileNotFoundError:
        return x, y
    width, height = last.get("width"), last.get("height")
    if not beyond and width and height and not (0 <= x <= width and 0 <= y <= height):
        msg = (
            f"the point ({x:g}, {y:g}) is outside the last capture ({width}x{height}): "
            "positions are pixels of that capture, not of the screen; "
            "`look --max-side 1280` gives a capture of the logical size"
        )
        raise ValueError(msg)
    ox, oy = last["origin"]
    return ox + x / last["scale"], oy + y / last["scale"]


def move_to(env, x, y):
    """The event that moves the pointer to (x, y) of the screen of the last
    capture: a position counts from the top left of its output."""
    move = {"position": [x, y]}
    with contextlib.suppress(FileNotFoundError), open(last_look_path(env), encoding="utf-8") as f:
        output = json.load(f).get("output")
        if output:
            move["output"] = output
    return {"pointer_move": move}


def inject(env, events):
    """Send input events through choractl inject."""
    return choractl(env, "inject", "-", stdin=json.dumps(events))


def settled_capture(env, path, max_side, output=None):
    """Capture until two frames SETTLE_PAUSE apart are equal (at most
    SETTLE_LIMIT s): a capture right after an action reads animation frames
    that a person would not see as the result. The last frame is kept."""
    cmd = ["capture", path]
    if max_side:
        cmd += ["--max-side", str(max_side)]
    if output:
        cmd += ["--output", output]
    ok, text = choractl(env, *cmd)
    if not ok:
        return False, text
    tmp = path + ".settle"
    deadline = time.monotonic() + SETTLE_LIMIT
    while True:
        time.sleep(SETTLE_PAUSE)
        cmd[1] = tmp
        ok2, text2 = choractl(env, *cmd)
        if not ok2:
            break
        with open(path, "rb") as a, open(tmp, "rb") as b:
            same = a.read() == b.read()
        os.replace(tmp, path)
        text = text2
        if same or time.monotonic() >= deadline:
            break
    with contextlib.suppress(OSError):
        os.remove(tmp)
    return True, text


def look(env, args):
    """Capture the screen to a numbered PNG file."""
    shots = env["PERSONA_SHOTS"]
    n = len([f for f in os.listdir(shots) if f.endswith(".png")]) + 1
    path = os.path.join(shots, f"{n:03d}.png")
    ok, text = settled_capture(env, path, args.max_side, args.output)
    if not ok:
        return False, text
    info = json.loads(text)
    with open(last_look_path(env), "w", encoding="utf-8") as f:
        json.dump(
            {
                "scale": info["scale"],
                "origin": info["origin"],
                "width": info["width"],
                "height": info["height"],
                "output": args.output,
            },
            f,
        )
    return True, {"path": path, "info": info}


def approach(env, x, y):
    """Move the pointer onto (x, y) as a hand does: several small moves, each
    sent alone with a pause, that end on the target. A program that reads the
    first motion as the start of the pointer (fuzzel) selects the row under it
    only from the second motion on, a move that enters its surface is an
    enter, not a motion, and moves that arrive in one frame count as one."""
    for d in range(APPROACH_STEPS, 0, -1):
        ok, text = inject(env, [move_to(env, x - d, y - d)])
        if not ok:
            return False, text
        time.sleep(APPROACH_PAUSE)
    return inject(env, [move_to(env, x, y)])


def do_click(env, args):
    """Approach, then click once or twice."""
    b = BUTTONS[args.button]
    x, y = to_screen(env, args.x, args.y)
    ok, text = approach(env, x, y)
    if not ok:
        return False, text
    time.sleep(APPROACH_PAUSE)
    ok, text = inject(env, [{"click": {"button": b}}])
    if ok and args.double:
        time.sleep(DOUBLE_PAUSE)
        ok, text = inject(env, [{"click": {"button": b}}])
    return ok, text


def carry(env, start, end):
    """Press at the start and move to the end in small steps, each sent alone
    with a pause, and settle on it with small moves, as a hand does: a file
    manager reads what is dragged first and takes the drop only at a later
    motion. The button stays down."""
    (x1, y1), (x2, y2) = start, end
    ok, text = inject(env, [{"button": {"state": "pressed", "hold": True}}])
    parts = [i / CARRY_STEPS for i in range(1, CARRY_STEPS + 1)]
    way = [(x1 + (x2 - x1) * p, y1 + (y2 - y1) * p, CARRY_PAUSE) for p in parts]
    way += [(x2 - d, y2 - d, SETTLE_STEP) for d in range(SETTLE_MOVES - 1, -1, -1)]
    for x, y, pause in way:
        if not ok:
            break
        time.sleep(pause)
        ok, text = inject(env, [move_to(env, x, y)])
    time.sleep(CARRY_PAUSE)
    return ok, text


def do_drag(env, args):
    """Approach the start, press, move to the end, release."""
    x1, y1 = to_screen(env, args.x1, args.y1)
    x2, y2 = to_screen(env, args.x2, args.y2, args.beyond)
    ok, text = approach(env, x1, y1)
    if not ok:
        return False, text
    time.sleep(APPROACH_PAUSE)
    release = {"button": {"state": "released"}}
    ok, text = carry(env, (x1, y1), (x2, y2))
    if not ok:
        inject(env, [release])
        return False, text
    if not args.look:
        return inject(env, [release])
    seen = look(env, args)
    ok, text = inject(env, [release])
    return seen if ok else (False, text)


def type_takes_the_rest(argv):
    """Put `--` after `type`, so that a text with a dash is text."""
    if argv[:1] == ["type"] and argv[1:2] != ["--"]:
        return ["type", "--", *argv[1:]]
    return argv


def typed(text):
    """The events of a text: its lines, with the key Return between them. The
    core gives a program that takes text a text with a line break without any
    key, and so sees a person who waits, not one who types."""
    first, *others = text.split("\n")
    events = [{"text": {"text": first}}]
    for line in others:
        events += [{"shortcut": {"keys": "Return"}}, {"text": {"text": line}}]
    return [e for e in events if e != {"text": {"text": ""}}]


def parser():
    """Build the command line: exactly the allowed actions."""
    p = argparse.ArgumentParser(prog="act.py", description=__doc__.split("\n")[0])
    sub = p.add_subparsers(dest="action", required=True)
    s = sub.add_parser("look")
    s.add_argument("--max-side", type=int, default=800)
    s.add_argument("--output")
    s = sub.add_parser("click")
    s.add_argument("x", type=float)
    s.add_argument("y", type=float)
    s.add_argument("--button", choices=sorted(BUTTONS), default="left")
    s.add_argument("--double", action="store_true")
    s = sub.add_parser("move")
    s.add_argument("x", type=float)
    s.add_argument("y", type=float)
    s = sub.add_parser("drag")
    for name in ("x1", "y1", "x2", "y2"):
        s.add_argument(name, type=float)
    s.add_argument("--beyond", action="store_true")
    s.add_argument("--look", action="store_true")
    s.add_argument("--max-side", type=int, default=800)
    s.add_argument("--output")
    s = sub.add_parser("type")
    s.add_argument("text", nargs="*")
    s = sub.add_parser("key")
    s.add_argument("combo")
    s = sub.add_parser("scroll")
    s.add_argument("dx", type=float)
    s.add_argument("dy", type=float)
    return p


def run(env, args):
    """Do the action; return (ok, result)."""
    a = args.action
    if a == "look":
        return look(env, args)
    if a == "click":
        ok, text = do_click(env, args)
    elif a == "move":
        ok, text = inject(env, [move_to(env, *to_screen(env, args.x, args.y))])
    elif a == "drag":
        ok, text = do_drag(env, args)
    elif a == "type":
        ok, text = inject(env, typed(args.text))
    elif a == "key":
        ok, text = inject(env, [{"shortcut": {"keys": args.combo}}])
    else:
        ok, text = inject(env, [{"scroll": {"dx": args.dx, "dy": args.dy}}])
    return ok, text or "ok"


def lock_file(env, name):
    """Open (create) the lock file `name` in the session folder."""
    return open(os.path.join(env["PERSONA_DIR"], name), "a", encoding="utf-8")  # noqa: SIM115


def wait_for_checks(env):
    """Return when no check of an earlier action is still running: an input
    changes the scene a check of the action before it has not read yet."""
    with lock_file(env, PENDING) as f:
        fcntl.flock(f, fcntl.LOCK_EX)


def take_ticket(env):
    """Number this check among the checks of the session, in the order of the
    actions: the processes that run them start in any order."""
    with lock_file(env, TICKET) as f:
        fcntl.flock(f, fcntl.LOCK_EX)
        path = os.path.join(env["PERSONA_DIR"], TICKET + ".n")
        try:
            with open(path, encoding="utf-8") as n:
                ticket = int(n.read() or 0) + 1
        except (FileNotFoundError, ValueError):
            ticket = 1
        with open(path, "w", encoding="utf-8") as n:
            n.write(str(ticket))
    return ticket


def read_done(env):
    """The number of the last check that ended."""
    try:
        with open(os.path.join(env["PERSONA_DIR"], CHAIN + ".done"), encoding="utf-8") as f:
            return int(f.read() or 0)
    except (FileNotFoundError, ValueError):
        return 0


def check(env, env_path, action):
    """Start tests/persona/check.py on what the action changed, as a process
    of its own: the checker waits for a quiet scene (the hint chip of tiling
    keeps it busy for 8 s) and the persona must not wait with it. Its answer
    goes to $PERSONA_DIR/breaches.jsonl and never to the persona; a checker
    that fails changes nothing for the persona. The shared lock on PENDING
    that the process inherits ends with it: the next input and `check.py
    end` wait for it, so no check is lost or run against a later scene."""
    pending = lock_file(env, PENDING)
    with contextlib.suppress(OSError):
        fcntl.flock(pending, fcntl.LOCK_SH)
        subprocess.Popen(  # noqa: S603
            [
                sys.executable,
                "-I",
                os.path.abspath(__file__),
                "--check",
                action,
                str(take_ticket(env)),
            ],
            env={**os.environ, "PERSONA_ENV": env_path},
            stdin=subprocess.DEVNULL,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            pass_fds=[pending.fileno()],
            start_new_session=True,
        )
    pending.close()


def run_check(action, ticket):
    """The process of one check: one at a time, in the order of the tickets
    (the order of the actions), each against the snapshot the check before
    it saved. A check whose turn does not come in TURN_LIMIT seconds (an
    earlier one was killed) runs anyway."""
    env_path = os.environ["PERSONA_ENV"]
    env = load_env(env_path)
    here = os.path.dirname(os.path.abspath(__file__))
    deadline = time.monotonic() + TURN_LIMIT
    with lock_file(env, CHAIN) as chain:
        while True:
            fcntl.flock(chain, fcntl.LOCK_EX)
            if read_done(env) >= ticket - 1 or time.monotonic() > deadline:
                break
            fcntl.flock(chain, fcntl.LOCK_UN)
            time.sleep(TURN_POLL)
        with contextlib.suppress(OSError, subprocess.TimeoutExpired):
            subprocess.run(
                [sys.executable, "-I", os.path.join(here, "check.py"), "after", action],
                env={**os.environ, "PERSONA_ENV": env_path},
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                timeout=CHECK_TIMEOUT,
                check=False,
            )
        last = max(ticket, read_done(env))
        with open(os.path.join(env["PERSONA_DIR"], CHAIN + ".done"), "w", encoding="utf-8") as f:
            f.write(str(last))


def main():
    """Parse, run, log, report."""
    if sys.argv[1:2] == ["--check"]:
        run_check(sys.argv[2], int(sys.argv[3]))
        return
    args = parser().parse_args(type_takes_the_rest(sys.argv[1:]))
    if args.action == "type":
        args.text = " ".join(args.text)
    path = os.environ.get("PERSONA_ENV")
    if not path:
        sys.exit("act.py: PERSONA_ENV is not set")
    env = load_env(path)
    arguments = {k: v for k, v in vars(args).items() if k != "action"}
    checking = (env.get("PERSONA_CHECK") or os.environ.get("PERSONA_CHECK")) == "1"
    if checking and args.action != "look":
        wait_for_checks(env)
    started = time.time()
    try:
        ok, result = run(env, args)
    except Exception as e:  # a log line for every attempt, also a crash
        ok, result = False, f"{type(e).__name__}: {e}"
    entry = {
        "time": round(started, 3),
        "action": args.action,
        "args": arguments,
        "ok": ok,
        "seconds": round(time.time() - started, 3),
        "result": result,
    }
    with open(env["PERSONA_LOG"], "a", encoding="utf-8") as f:
        f.write(json.dumps(entry) + "\n")
    if checking:
        check(env, path, args.action)
    if not ok:
        print(f"failed: {result}", file=sys.stderr)
        sys.exit(1)
    if args.action == "look" or getattr(args, "look", False):
        info = result["info"]
        scale = info["scale"]
        print(
            f"{result['path']} capture={info['width']}x{info['height']}"
            f" screen={round(info['width'] / scale)}x{round(info['height'] / scale)}"
            f" scale={scale}"
        )
    else:
        print("ok")


if __name__ == "__main__":
    main()
