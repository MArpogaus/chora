import json, os, sys, time, subprocess
sys.path.insert(0, "/home/user/wt/fix/tests/acts")
from harness import Core
env = dict(l.rstrip("\n").split("=", 1) for l in open(sys.argv[1])); out = sys.argv[2]; combo = sys.argv[3]
env["WAYLAND_DISPLAY"] = "wayland-1"
hand = Core(env["CHORA_SOCKET"], name="persona")
send = lambda ev: hand.call("input.inject", {"events": [ev]})
open(out, "w").close()
subprocess.Popen(["choractl", "run", "--", os.path.dirname(os.path.abspath(__file__)) + "/foot.sh"], env=dict(os.environ, **env), stdout=subprocess.DEVNULL)
time.sleep(4)
send({"text": {"text": "z"}}); time.sleep(0.5)
print("window behind takes keys:", "got" in open(out).read())
for r in range(5):
    size = len(open(out).read()); t0 = time.monotonic()
    send({"shortcut": {"keys": combo}})
    for n in range(60):
        time.sleep(max(0, t0 + 0.012 * (n + 1) - time.monotonic())); send({"text": {"text": "abcdefghij"[n % 10]}})
    time.sleep(0.3)
    got = [l.split(" ", 2) for l in open(out).read()[size:].splitlines()]
    letters = "".join(g[2] for g in got if g[0] == "got")
    print(json.dumps({"round": r, "leaked": len(letters), "until_ms": round((float(got[-1][1]) - t0) * 1000) if got else None}), flush=True)
    send({"shortcut": {"keys": "Escape"}}); time.sleep(1.2)
