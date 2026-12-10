#!/usr/bin/python3
"""An MCP client drives chora, for tests/agent.sh.

It starts `choractl --name agent mcp`, asks for "describe the screen",
calls `tiling.set_layout`, and asks again. It saves both screenshots as
OUT_DIR/before.png and OUT_DIR/after.png and both descriptions as JSON, for
the checks of tests/agent.sh. Then it subscribes to events, clicks a rect
of its own and presses a key that it grabbed, and waits for both. It
puts a shader as an asset, draws it as a shader node and saves a capture
of the node as OUT_DIR/asset.png and the path as OUT_DIR/asset-path.txt.

With the layout `panel`, it runs the panel test instead: see panel(). With
`hud`, it runs the HUD test: see hud().

With `give`, it gives a window instead: see give().

Usage: tests/mcp-client.py CHORACTL OUT_DIR (LAYOUT | panel | hud)
       tests/mcp-client.py CHORACTL OUT_DIR give OWNER SURFACE TO
"""

import base64
import json
import os
import signal
import subprocess
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from gate_mcp import free_apply  # noqa: E402


class Mcp:
    """A client of an MCP server over stdio."""

    def __init__(self, command):
        self.server = subprocess.Popen(
            command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True
        )
        self.next = 1

    def send(self, message):
        self.server.stdin.write(json.dumps(message) + "\n")
        self.server.stdin.flush()

    def request(self, method, params=None):
        number = self.next
        self.next += 1
        self.send({"jsonrpc": "2.0", "id": number, "method": method, "params": params or {}})
        line = self.server.stdout.readline()
        if not line:
            sys.exit(f"the server closed during {method}")
        answer = json.loads(line)
        if answer.get("id") != number or "error" in answer:
            sys.exit(f"{method}: {answer}")
        return answer["result"]

    def tool(self, name, arguments):
        result = self.request("tools/call", {"name": name, "arguments": arguments})
        if result.get("isError"):
            sys.exit(f"{name}: {result['content']}")
        return result["content"]

    def close(self):
        self.server.stdin.close()
        self.server.wait(timeout=10)


def describe(mcp, out, name):
    """Saves the screenshot and the description of describe_screen."""
    content = mcp.tool("describe_screen", {"max_side": 1280})
    images = [c for c in content if c["type"] == "image"]
    texts = [c for c in content if c["type"] == "text"]
    if len(images) != 1 or images[0]["mimeType"] != "image/png" or len(texts) != 1:
        sys.exit(f"describe_screen gave {[c['type'] for c in content]}")
    with open(f"{out}/{name}.png", "wb") as f:
        f.write(base64.b64decode(images[0]["data"]))
    with open(f"{out}/{name}.json", "w") as f:
        f.write(texts[0]["text"])
    return json.loads(texts[0]["text"])


def wait_for(mcp, wanted, tries=10):
    """Waits for events until one of them matches; returns all of them."""
    seen = []
    for _ in range(tries):
        content = mcp.tool("wait_events", {"timeout_ms": 1000})
        batch = json.loads(content[0]["text"])
        if batch["ended"]:
            sys.exit(f"wait_events: {batch}")
        seen += batch["events"]
        if any(wanted(e) for e in seen):
            return seen
    sys.exit(f"no such event in {seen}")


def events(mcp):
    """A click on a rect and a grabbed key arrive through wait_events."""
    try:
        mcp.tool("wait_events", {})
        sys.exit("wait_events worked before subscribe_events")
    except SystemExit as err:
        if "subscribe_events first" not in str(err):
            raise
    content = mcp.tool(
        "subscribe_events",
        {"events": ["pointer.pressed", "input.key"], "keys": ["Ctrl+Shift+F9"]},
    )
    subscribed = json.loads(content[0]["text"])
    if subscribed["keys"] != ["Ctrl+Shift+F9"]:
        sys.exit(f"subscribe_events: {subscribed}")
    mcp.tool(
        "apply_commands",
        {
            "commands": [
                {
                    "create": {
                        "id": "mcp-button",
                        "kind": "rect",
                        "parent": "root",
                        "props": {
                            "size": [80, 40],
                            "color": [0, 1, 0, 1],
                            "input": "accept",
                            "transform": {"translate": [1100, 700]},
                        },
                    }
                }
            ]
        },
    )
    mcp.tool(
        "inject_input",
        {"events": [{"pointer_move": {"position": [1140, 720]}}, {"click": {}}]},
    )
    seen = wait_for(
        mcp, lambda e: e["event"] == "pointer.pressed" and e["node"] == "mcp-button"
    )
    if any(e["event"] not in ("pointer.pressed", "input.key") for e in seen):
        sys.exit(f"unsubscribed events: {seen}")
    mcp.tool("inject_input", {"events": [{"shortcut": {"keys": "Ctrl+Shift+F9"}}]})
    key = lambda state: lambda e: e == {
        "event": "input.key",
        "binding": "Ctrl+Shift+F9",
        "injected": True,
        "state": state,
    }
    seen = wait_for(mcp, key("pressed"))
    if not any(key("released")(e) for e in seen):
        wait_for(mcp, key("released"))
    mcp.tool("apply_commands", {"commands": [{"remove": {"id": "mcp-button"}}]})


MAGENTA = """precision mediump float;
uniform float alpha;
varying vec2 v_uv;
void main() { gl_FragColor = vec4(1.0, 0.0, 1.0, 1.0) * alpha; }
"""


def asset(mcp, out):
    """A shader of the client, which chora cannot read, draws a node."""
    content = mcp.tool("put_asset", {"name": "magenta.frag", "text": MAGENTA})
    path = json.loads(content[0]["text"])["path"]
    mcp.tool(
        "apply_commands",
        {
            "commands": [
                {
                    "create": {
                        "id": "mcp-shader",
                        "kind": "shader",
                        "parent": "root",
                        "props": {"size": [100, 100], "shader": path},
                    }
                }
            ]
        },
    )
    content = mcp.tool("capture", {"node": "mcp-shader"})
    images = [c for c in content if c["type"] == "image"]
    with open(f"{out}/asset.png", "wb") as f:
        f.write(base64.b64decode(images[0]["data"]))
    with open(f"{out}/asset-path.txt", "w") as f:
        f.write(path)
    mcp.tool("apply_commands", {"commands": [{"remove": {"id": "mcp-shader"}}]})


CYAN = """precision mediump float;
uniform float alpha;
varying vec2 v_uv;
void main() { gl_FragColor = vec4(0.0, 1.0, 1.0, 1.0) * alpha; }
"""


def node(id, kind, props):
    return {"create": {"id": id, "kind": kind, "parent": "root", "props": props}}

def panel(mcp, out):
    """The panel test: a panel of the agent beside a camera of the user.

    The client puts a shader, reserves the top of the output, draws the
    panel as a rounded shader node with two buttons, and waits for a click.
    tests/agent.sh clicks the right button once OUT_DIR/panel-ready.txt
    exists. A camera command of the confined client is refused. A free
    client named user then moves the camera with an animation, and the
    client waits for its end.
    """
    content = mcp.tool("put_asset", {"name": "panel.frag", "text": CYAN})
    shader = json.loads(content[0]["text"])["path"]
    output = json.loads(mcp.tool("reserve_space", {"top": 60})[0]["text"])
    if output["work_area"][1] != 60:
        sys.exit(f"reserve_space: {output}")
    button = {"size": [100, 40], "radius": 8, "input": "accept"}
    mcp.tool(
        "apply_commands",
        {
            "commands": [
                node(
                    "panel",
                    "shader",
                    {"size": [1280, 60], "shader": shader, "clip": {"radius": 16}},
                ),
                node(
                    "panel-left",
                    "rect",
                    {**button, "color": [1, 1, 0, 1], "transform": {"translate": [20, 10]}},
                ),
                node(
                    "panel-right",
                    "rect",
                    {**button, "color": [0, 1, 0, 1], "transform": {"translate": [140, 10]}},
                ),
            ]
        },
    )
    mcp.tool("subscribe_events", {"events": ["pointer.pressed", "animation.done"]})
    content = mcp.tool("capture", {"node": "panel"})
    images = [c for c in content if c["type"] == "image"]
    with open(f"{out}/panel.png", "wb") as f:
        f.write(base64.b64decode(images[0]["data"]))
    with open(f"{out}/panel-ready.txt", "w") as f:
        f.write(output["name"])
    # The user clicks; a press of the other button changes nothing.
    wait_for(
        mcp,
        lambda e: e["event"] == "pointer.pressed" and e.get("node") == "panel-right",
        tries=30,
    )
    camera = {
        "output": output["name"],
        "transform": {"translate": [-200, 0]},
        "duration": 300,
        "easing": "ease_in_out",
    }
    denied = mcp.request(
        "tools/call", {"name": "apply_commands", "arguments": {"commands": [{"camera": camera}]}}
    )
    if not denied.get("isError") or "no camera commands" not in denied["content"][0]["text"]:
        sys.exit(f"a camera command of the confined client: {denied}")
    free_apply([{"camera": camera}])
    wait_for(
        mcp,
        lambda e: e["event"] == "animation.done" and e.get("output") == output["name"],
    )
    after = describe(mcp, out, "panned")
    # The work area keeps the reserve and follows the camera.
    moved = [o for o in after["outputs"] if o["name"] == output["name"]]
    if not moved or moved[0]["work_area"] != [200, 60, 1280, 740]:
        sys.exit(f"the camera: {after['outputs']}")
    removals = [{"remove": {"id": i}} for i in ["panel", "panel-left", "panel-right"]]
    free_apply([{"camera": {"output": output["name"]}}])
    mcp.tool("apply_commands", {"commands": removals})


# The probe runs through `choractl run` (D42), which returns while the
# probe runs, so it writes its stdout, its stderr and its exit status into
# files for the client to read.
PROBE = (
    "( echo probe; echo warning >&2; exit 7 ) "
    '>"{out}/probe.out" 2>"{out}/probe.err"; echo $? >"{out}/probe.status"'
)


def text(content):
    return json.loads(content[0]["text"])


def save_capture(mcp, out, name, output):
    content = mcp.tool("capture", {"output": output})
    images = [c for c in content if c["type"] == "image"]
    with open(f"{out}/{name}.png", "wb") as f:
        f.write(base64.b64decode(images[0]["data"]))


def run_probe(choractl, out):
    """Starts the probe with `choractl run` and checks the files it wrote.

    `run` returns while the program runs (D42), so the client waits for the
    status file and then checks stdout, stderr and the exit status of the
    probe.
    """
    probe = subprocess.run(
        [choractl, "--name", "user", "run", "sh", "-c", PROBE.format(out=out)],
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    for _ in range(100):
        if os.path.exists(f"{out}/probe.status"):
            break
        time.sleep(0.1)
    got = {
        "stdout": open(f"{out}/probe.out").read(),
        "stderr": open(f"{out}/probe.err").read(),
        "status": open(f"{out}/probe.status").read(),
    }
    wanted = {"stdout": "probe\n", "stderr": "warning\n", "status": "7\n"}
    if got != wanted:
        sys.exit(f"probe {probe.stdout.strip()}: {got}")


def hud(choractl, mcp, out):
    """The HUD test: a probe, the scale, and a HUD on the screen.

    The client runs a probe with `choractl run` and reads the files it
    wrote, sets the scale of the output and back, and draws a mark in the
    scene. A free client named user draws a HUD under the overlay root of
    the output and moves the camera, as a confined client may do neither. The client captures
    the output during an animated camera move, as OUT_DIR/hud-moving.png,
    and after it, as OUT_DIR/hud-moved.png, for the checks of
    tests/agent.sh.
    """
    run_probe(choractl, out)
    # run_program needs the grant activation.token, which agent lacks here.
    args = {"name": "run_program", "arguments": {"argv": ["true"]}}
    denied = mcp.request("tools/call", args)
    if not denied.get("isError") or "activation.token" not in denied["content"][0]["text"]:
        sys.exit(f"run_program without the grant: {denied}")
    output = describe(mcp, out, "hud-start")["outputs"][0]
    name = output["name"]
    scaled = text(mcp.tool("configure_output", {"output": name, "scale": 2}))
    if scaled["scale"] != 2 or scaled["size"] != [640, 400]:
        sys.exit(f"configure_output: {scaled}")
    back = text(mcp.tool("configure_output", {"output": name, "scale": 1}))
    if back["size"] != [1280, 800]:
        sys.exit(f"configure_output: {back}")
    overlay = f"screen:{name}"
    free_apply(
        [
            {
                "create": {
                    "id": "hud",
                    "kind": "rect",
                    "parent": overlay,
                    "props": {
                        "size": [160, 40],
                        "color": [1, 0, 1, 1],
                        "transform": {"translate": [1100, 20]},
                    },
                }
            }
        ]
    )
    mcp.tool(
        "apply_commands",
        {
            "commands": [
                node(
                    "mark",
                    "rect",
                    {"size": [100, 100], "color": [1, 1, 1, 1], "transform": {"translate": [500, 300]}},
                ),
            ]
        },
    )
    mcp.tool("subscribe_events", {"events": ["animation.done"]})
    camera = {
        "output": name,
        "transform": {"translate": [-400, 0]},
        "duration": 2000,
        "easing": "linear",
    }
    free_apply([{"camera": camera}])
    time.sleep(0.8)
    save_capture(mcp, out, "hud-moving", name)
    wait_for(mcp, lambda e: e["event"] == "animation.done" and e.get("output") == name)
    save_capture(mcp, out, "hud-moved", name)
    mcp.tool(
        "apply_commands",
        {
            "commands": [{"remove": {"id": "mark"}}]
        },
    )
    free_apply([{"camera": {"output": name}}, {"remove": {"id": "hud"}}])


def give(mcp, owner, surface, to):
    """Gives a window to another window manager.

    Prints `tool: NAME` and then the answer.

    The tool `give_window` does it when the server has one. Without it,
    the tool is the `window.give` of the owner, `OWNER.window.give`.
    """
    names = [t["name"] for t in mcp.request("tools/list")["tools"]]
    if "give_window" in names:
        tool, arguments = "give_window", {"to": to, "surface": surface}
    else:
        tool, arguments = f"{owner}.window.give", {"surface": surface, "to": to}
    print(f"tool: {tool}")
    content = mcp.tool(tool, arguments)
    print(content[0]["text"])


def start(choractl):
    """Starts the server and initializes the session."""
    mcp = Mcp([choractl, "--name", "agent", "mcp"])
    info = mcp.request(
        "initialize",
        {
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "chora-e2e", "version": "1"},
        },
    )
    if info["protocolVersion"] != "2025-06-18":
        sys.exit(f"initialize: {info}")
    mcp.send({"jsonrpc": "2.0", "method": "notifications/initialized"})
    names = [t["name"] for t in mcp.request("tools/list")["tools"]]
    for wanted in ["describe_screen", "call_method", "put_asset", "reserve_space"]:
        if wanted not in names:
            sys.exit(f"no tool {wanted} in {names}")
    return mcp


def boxes_of(mcp):
    """The box of every window as the core reports it, with the size of the
    window geometry that the app has drawn: {id: ([x, y, w, h], [w, h])}."""
    nodes = json.loads(mcp.tool("query_scene", {"selector": "kind:surface"})[0]["text"])
    return {n["id"]: (list(n["rects"].values())[0], n["surface"]["size"]) for n in nodes}


def settle(mcp, before, stalled, deadline=10):
    """Polls the scene until every window stands in a box other than before
    and has drawn the size of its box: the reflow of the layout is over, so
    that a capture shows the new layout. The held apps (`stall_from_env`)
    are released after the first poll that finds the reflow not over."""
    end = time.monotonic() + deadline
    while time.monotonic() < end:
        now = boxes_of(mcp)
        if now.keys() == before.keys() and all(
            now[i][0] != before[i][0] and now[i][0][2:] == [float(v) for v in now[i][1]]
            for i in now
        ):
            release(stalled)
            return
        release(stalled)
    sys.exit(f"no settled layout in {deadline} s: before {before}, now {boxes_of(mcp)}")


def stall_from_env():
    """Holds the apps of CHORA_TEST_STALL_PIDS, so that their windows do not
    redraw at a new size until `release`: a slow reflow on demand (sh-88)."""
    pids = [int(p) for p in os.environ.get("CHORA_TEST_STALL_PIDS", "").split()]
    for pid in pids:
        os.kill(pid, signal.SIGSTOP)
    return pids


def release(pids):
    """Lets the apps that `stall_from_env` holds draw again."""
    for pid in pids:
        os.kill(pid, signal.SIGCONT)


def main():
    choractl, out, layout = sys.argv[1:4]
    mcp = start(choractl)
    if layout == "give":
        give(mcp, *sys.argv[4:7])
        mcp.close()
        return
    if layout == "panel":
        panel(mcp, out)
        mcp.close()
        print("the MCP client moved the camera from its panel")
        return
    if layout == "hud":
        hud(choractl, mcp, out)
        mcp.close()
        print("the MCP client read its probe, scaled the output and kept its HUD")
        return
    before = describe(mcp, out, "before")
    boxes_before = boxes_of(mcp)
    tiling = [p for p in before["plugins"] if p["name"] == "tiling"]
    if not tiling or "set_layout" not in tiling[0]["methods"]:
        sys.exit(f"tiling exports no set_layout: {before['plugins']}")
    stalled = stall_from_env()
    result = mcp.tool(
        "call_method",
        {"client": "tiling", "method": "set_layout", "params": {"layout": layout}},
    )
    if json.loads(result[0]["text"])["layout"] != layout:
        sys.exit(f"set_layout: {result}")
    settle(mcp, boxes_before, stalled)
    describe(mcp, out, "after")
    events(mcp)
    asset(mcp, out)
    mcp.close()
    print("the MCP client saw the screen before and after set_layout")
    print("the MCP client saw its click and its key")
    print("the MCP client drew its own shader")


main()
