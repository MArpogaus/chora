import json, os, sys, time
sys.path.insert(0, "/home/user/wt/fix/tests/acts")
from harness import Core
env = dict(l.rstrip("\n").split("=", 1) for l in open(sys.argv[1])); out = sys.argv[2]; combo = sys.argv[3]
hand = Core(env["CHORA_SOCKET"], name="persona")
send = lambda ev: hand.call("input.inject", {"events": [ev]})
for wait in (100, 200, 300, 400):
    for how in ("burst", "hand"):
        ok = []
        for r in range(4):
            open(out, "w").close(); t0 = time.monotonic(); send({"shortcut": {"keys": combo}})
            time.sleep(max(0, t0 + wait / 1000 - time.monotonic()))
            if how == "burst": send({"text": {"text": "letters"}})
            else:
                for c in "letters": send({"text": {"text": c}}); time.sleep(0.09)
            time.sleep(1.2)
            up = [float(l.split()[1]) for l in open(out) if l.startswith("up")]
            ok.append("".join(l.split(" ", 2)[2].strip() for l in open(out) if l.startswith("got") and up))
            send({"shortcut": {"keys": os.environ["CLOSE"]}}); time.sleep(0.8)
        print(wait, how, ok, flush=True)
