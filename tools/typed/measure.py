import json, os, sys, time, subprocess
sys.path.insert(0, "/home/user/wt/fix/tests/acts")
from harness import Core
import queue
env = dict(l.rstrip("\n").split("=", 1) for l in open(sys.argv[1]))
env["WAYLAND_DISPLAY"] = "wayland-1"
kind, rounds, out = sys.argv[2], int(sys.argv[3]), sys.argv[4]
combo = sys.argv[5] if len(sys.argv) > 5 else "Super+Return"
ABC = "abcdefghijklmnopqrstuvwxyz0123456789"
hand = Core(env["CHORA_SOCKET"], name="persona")
ear = Core(env["CHORA_SOCKET"], name="persona-check", events=["surface.created", "surface.destroyed", "focus.changed"])
for r in range(rounds):
    open(out, "w").close(); ear.drain()
    t0 = time.monotonic(); seen = []; sent = []
    if kind == "key":
        hand.call("input.inject", {"events": [{"shortcut": {"keys": combo}}]})
    else:
        e = dict(os.environ, **env)
        subprocess.Popen(["choractl", "run", "--", os.path.dirname(os.path.abspath(__file__)) + f"/{kind}.sh"], env=e, stdout=subprocess.DEVNULL)
    n = 0; stop = None
    while time.monotonic() - t0 < 8:
        due = t0 + 0.012 * (n + 1)
        time.sleep(max(0, due - time.monotonic()))
        sent.append(time.monotonic())
        hand.call("input.inject", {"events": [{"text": {"text": ABC[n % 36]}}]}); n += 1
        for ev in ear.drain():
            seen.append((time.monotonic(), ev))
        if stop is None and "got" in open(out).read(): stop = n + 40
        if stop and n >= stop: break
    time.sleep(0.4)
    lines = [l.split(" ", 2) for l in open(out)]
    text = "".join(l[2].rstrip("\n") for l in lines if l[0] == "got")
    up = next((float(l[1]) for l in lines if l[0] == "up"), None)
    ms = lambda t: None if t is None else round((t - t0) * 1000)
    when = lambda name: next((t for t, ev in seen if ev.get("event", ev.get("name", ev.get("type"))) == name), None)
    first = n - len(text) if text else None
    whole = bool(text) and text == "".join(ABC[i % 36] for i in range(first, n))
    print(json.dumps({"round": r, "sent": n, "arrived": len(text), "whole": whole, "created": ms(when("surface.created")), "focus": ms(when("focus.changed")), "up": ms(up), "first_letter": ms(sent[first]) if text else None, "tail": text[:12] if not whole else ""}), flush=True)
    if r == 0: print("events", [ev for _, ev in seen][:4], file=sys.stderr)
    hand.call("input.inject", {"events": [{"shortcut": {"keys": os.environ.get("CLOSE", "Super+Shift+q")}}]})
    time.sleep(1.5)
