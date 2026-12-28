#!/usr/bin/env python3
"""A fake voice agent for the gates.

It connects to CHORA_SOCKET as the client `voice`, exports
`indicator.claim` and `confirm.answer`, and emits the events of stdin.

Each line of stdin is `EVENT JSON`, for example
`voice.state {"state": "listening"}`; the event goes out with
`events.emit`. The count of the calls of `indicator.claim` goes to the
file of the first argument after each call; the parameters of each
call of `confirm.answer` go as a line of JSON to that file plus
`.answers`.

With FAKE_VOICE_KEYS=1 the agent grabs Alt+y and Alt+n; a press of one
answers the question that it emitted last with `voice.confirm` and is not
done, as the real agent does: the answer goes to the file of the first
argument plus `.answers`, and the agent ends the question with
`voice.confirm {id, done: true}`.

FAKE_VOICE_ENTRIES names a JSON file with the transcript of the helper
`atlas`; then the agent also exports `agent`, `agent.read`,
`agent.cancel`, `chat.open` and `chat.close`. `agent.read` answers the
entries after `after`, `agent` answers `agent_list` with one helper (or the text of FAKE_VOICE_LIST), and
every call of these goes as a line of JSON to the file of the first
argument plus `.chat`.

With FAKE_VOICE_ANSWER (a text), a call of `agent` with `agent_say` makes the
helper `atlas` answer: the transcript gets a user entry and, after
FAKE_VOICE_WORK seconds (default 3) of `working`, an agent entry with that
text, and `atlas` is `idle` again. With FAKE_VOICE_LATE (seconds) the first
state `working` comes that long after the say, as of a helper that is slow
to start; the file of the first argument plus `.works` gets a line of the helper
just before that first state goes out, so that a gate can tell a header that
says Working because of the send from one that says it because of the helper.
`atlas` reports `idle` 2 seconds after the start, when the looks
hear it, and is in `agents` of the answer of `state`.

The agent exports `state` too: it answers the data of the last
`voice.state` without a name that it emitted, or FAKE_VOICE_STATE (a
JSON object) before the first, or `{}`; a state says `muted` as that of
the real agent does, both on where nothing else is known. It exports `mute` as well: a call
sets `muted` of that state, goes as a line of JSON to the file of the
first argument plus `.mute`, and the state goes out again as
`voice.state`. FAKE_VOICE_STATE_DELAY (seconds)
exports `state` that long after the other methods, and
FAKE_VOICE_HANG_STATE=1 never answers a call of it.
"""

import json
import os
import socket
import sys
import threading

claims_file = sys.argv[1] if len(sys.argv) > 1 else os.devnull
entries_file = os.environ.get("FAKE_VOICE_ENTRIES")
CHAT_METHODS = ["agent", "agent.read", "agent.cancel", "chat.open", "chat.close"]
sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
sock.connect(os.environ["CHORA_SOCKET"])
lock = threading.Lock()
next_id = 0
state = json.loads(os.environ.get("FAKE_VOICE_STATE", "{}"))
state_delay = float(os.environ.get("FAKE_VOICE_STATE_DELAY", "0"))
pending = {"id": None}
agents = {"atlas": "idle"} if os.environ.get("FAKE_VOICE_ANSWER") else {}


def send(method, params):
    """Send one request; the answers come to serve."""
    global next_id
    with lock:
        next_id += 1
        line = {"jsonrpc": "2.0", "id": next_id, "method": method, "params": params}
        sock.sendall((json.dumps(line) + "\n").encode())


def add_entry(role, text):
    """Append an entry to the transcript file and return its seq."""
    with open(entries_file, encoding="utf-8") as f:
        entries = json.load(f)
    seq = entries[-1]["seq"] + 1 if entries else 1
    entries.append({"seq": seq, "role": role, "text": text})
    with open(entries_file, "w", encoding="utf-8") as f:
        json.dump(entries, f)
    return seq


def helper_state(name, state, seq):
    agents[name] = state
    send(
        "events.emit",
        {"event": "voice.state", "data": {"name": name, "state": state, "task": "", "seq": seq, "epoch": 1}},
    )


def helper_works(name, seq):
    """The first state of the helper after a say; the file `.works` has its line before the state goes out."""
    with open(claims_file + ".works", "a", encoding="utf-8") as f:
        f.write(f"{name}\n")
    helper_state(name, "working", seq)


def answer_say(name, text):
    """The helper works on the text of the person and answers."""
    seq = add_entry("user", text)
    late = float(os.environ.get("FAKE_VOICE_LATE", "0"))
    if late:
        threading.Timer(late, helper_works, [name, seq]).start()
    else:
        helper_works(name, seq)

    def finish():
        helper_state(name, "idle", add_entry("agent", os.environ["FAKE_VOICE_ANSWER"]))

    threading.Timer(late + float(os.environ.get("FAKE_VOICE_WORK", "3")), finish).start()


def chat_answer(method, params):
    """The answer of a chat method, and a line of its call in the log."""
    with open(claims_file + ".chat", "a", encoding="utf-8") as f:
        f.write(json.dumps({"method": method, "params": params}, sort_keys=True) + "\n")
    if method == "agent" and params.get("tool") == "agent_list":
        return os.environ.get("FAKE_VOICE_LIST", "projects: demo; agents: atlas (demo, working)")
    if method == "agent" and params.get("tool") == "agent_say" and os.environ.get("FAKE_VOICE_ANSWER"):
        answer_say(params.get("name", "atlas"), params.get("text", ""))
        return "ok"
    if method == "agent":
        return "ok"
    if method == "agent.read":
        with open(entries_file, encoding="utf-8") as f:
            entries = [e for e in json.load(f) if e["seq"] > params.get("after", 0)]
        return {"entries": entries, "seq": entries[-1]["seq"] if entries else params.get("after", 0), "epoch": 1}
    return {}


def answer_by_key(params):
    """A press of a grabbed answer key answers the question that waits, and
    the agent ends it, as the real agent does."""
    asked = pending["id"]
    if asked is None or params.get("state", "pressed") != "pressed":
        return
    yes = {"Alt+y": True, "Alt+n": False}.get(params.get("binding"))
    if yes is None:
        return
    pending["id"] = None
    with open(claims_file + ".answers", "a", encoding="utf-8") as f:
        f.write(json.dumps({"id": asked, "yes": yes}, sort_keys=True) + "\n")
    send("events.emit", {"event": "voice.confirm", "data": {"id": asked, "done": True}})


def serve():
    """Answer the calls of indicator.claim and count them."""
    claims = 0
    for line in sock.makefile("r", encoding="utf-8"):
        message = json.loads(line)
        if "error" in message:
            print(f"fake-voice: {message['error']}", file=sys.stderr)
        params = message.get("params") or {}
        if message.get("method") == "event" and params.get("event") == "input.key" and claims_file != os.devnull:
            # FAKE_VOICE_KEYS=1: the grabbed Alt+y and Alt+n of a physical question
            with open(claims_file + ".keys", "a", encoding="utf-8") as f:
                f.write(json.dumps(params, sort_keys=True) + "\n")
            answer_by_key(params)
        if message.get("method") == "event" and params.get("event") == "method.called":
            if params.get("method") == "indicator.claim":
                claims += 1
                with open(claims_file, "w", encoding="utf-8") as f:
                    f.write(f"{claims}\n")
            if params.get("method") == "confirm.answer" and claims_file != os.devnull:
                with open(claims_file + ".answers", "a", encoding="utf-8") as f:
                    f.write(json.dumps(params.get("params"), sort_keys=True) + "\n")
            result = {}
            if params.get("method") == "mute" and claims_file != os.devnull:
                muted = dict(state.get("muted") or {})
                muted.update(params.get("params") or {})
                state["muted"] = muted
                with open(claims_file + ".mute", "a", encoding="utf-8") as f:
                    f.write(json.dumps(muted, sort_keys=True) + "\n")
                send("events.emit", {"event": "voice.state", "data": state})
            if params.get("method") == "state":
                if os.environ.get("FAKE_VOICE_HANG_STATE") == "1":
                    continue
                result = dict(state, agents=[{"name": n, "state": v} for n, v in agents.items()])
                if "state" in state:
                    result.setdefault("muted", {"mic": False, "speaker": False})
            if entries_file and params.get("method") in CHAT_METHODS:
                result = chat_answer(params["method"], params.get("params") or {})
            send("methods.return", {"call": params["call"], "result": result})
    os._exit(0)


# FAKE_VOICE_PRIVILEGED=1: both methods are privileged, as in the agent.
send("hello", {"name": "voice"})
privileged = os.environ.get("FAKE_VOICE_PRIVILEGED") == "1"
send(
    "methods.export",
    {"names": [{"name": n, "privileged": True} if privileged else n for n in ["indicator.claim", "confirm.answer", "mute"] + ([] if state_delay else ["state"]) + (CHAT_METHODS if entries_file else [])]},
)
if os.environ.get("FAKE_VOICE_KEYS") == "1":
    for binding in ("Alt+y", "Alt+n"):
        send("input.grab", {"binding": binding})
if state_delay:
    threading.Timer(state_delay, send, ["methods.export", {"names": ["state"]}]).start()
threading.Thread(target=serve, daemon=True).start()
if os.environ.get("FAKE_VOICE_ANSWER"):
    threading.Timer(2.0, helper_state, ["atlas", "idle", 0]).start()
for line in sys.stdin:
    event, _, data = line.strip().partition(" ")
    if event == "voice.state" and "name" not in json.loads(data or "{}"):
        state = json.loads(data)
    if event == "voice.confirm":
        asked = json.loads(data or "{}")
        pending["id"] = None if asked.get("done") else asked.get("id")
    if event:
        send("events.emit", {"event": event, "data": json.loads(data or "null")})
