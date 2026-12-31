#!/usr/bin/env python3
"""Runs demo/playbook.yaml, "A morning with chora" of design/demo-playbook.md, as an end-to-end test.

    playbook.py [--check] [--beats 3,5] [--file demo/playbook.yaml]

One headless session (the cube scene of demo/scene-cube.sh), one take: the beats run in order and the session is
never restarted. A stage of a beat is one act of the tour harness (demo/tour): the steps run with the pace of the
tour, then the invariants I1 to I14 of tests/acts and the `assert` list of the stage are judged. A beat with
`pending: <backlog id>` has no stages and is reported PENDING: neither PASS nor FAIL. Exit 1 when a stage is red or
the take breaks; PENDING beats are listed and do not fail it.

`--check` runs the take without video and without pace work (the gate step `playbook`). Without it the take is
recorded as one MP4 in PLAYBOOK_OUT (default /tmp/claude-0/playbook); the recording is only made from a green run.
The captions come from the file: `captions.json` in the output folder lists them per beat with the frames.
"""

import fnmatch
import glob
import json
import os
import pathlib
import re
import signal
import subprocess
import sys
import tempfile
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "tour"))

import yaml  # noqa: E402
from encode import h264  # noqa: E402
from services import Services  # noqa: E402

ROOT = os.path.dirname(HERE)
DEFAULT_FILE = os.path.join(HERE, "playbook.yaml")
REPO = os.environ.get("TOUR_REPO") or os.path.dirname(HERE)
CELL_SECONDS = 900
BEATS = 9
PASS, FAIL, PENDING, KNOWN = "PASS", "FAIL", "PENDING", "KNOWN"
BACKLOG = {"C0", "N2", "A14", "S3", "DB12", "X10", "X11", "X12"}
STEPS = {"burning", "walk", "scroll", "windows", "drag", "move", "key", "call", "click", "hover", "menu", "pull", "drag_edge", "drag_pull_back", "type", "wait", "voice", "answer", "say", "setting", "give", "config", "edit", "focus", "show", "pause"}
ASSERTS = {"edge", "space", "panes", "text", "cube", "windows", "owner", "node", "open", "menu", "tooltip", "capture", "file", "new_window", "focus", "recording", "notice", "video", "setting", "faded", "answered", "tiling", "cylinder", "burn", "pulled", "tray", "title", "cards", "greycards"}
SERVICES = {"screencast", "voice", "tiling", "mc"}
OUTPUTS = {"mc": "mc_output", "tiling": "tiling_output"}
BEFORE_SECONDS = 0.8
CAPTION_SECONDS = 6.0
SAID_SECONDS = 3.0
CLOSING_FADE = 1.5
OUTPUT_OF = {"tiling": "tiling_output", "mc": "mc_output"}
DEMO_HOME = os.environ.get("DEMO_HOME", "/home/user")
FILES = {"letter": f"{DEMO_HOME}/notes/letter.txt"}
EDGE = "640x720+1280+0"
FPS = 30
FACE_OUTPUT = "VIRTUAL-{}"
CHROMIUM = os.environ.get("CHORA_CHROMIUM", "/opt/pw-browsers/chromium-*/chrome-linux64/chrome")


def load(path=DEFAULT_FILE):
    """The playbook as a dict (a file that is no mapping with `beats` is an error)."""
    with open(path, encoding="utf-8") as f:
        doc = yaml.safe_load(f)
    if not isinstance(doc, dict) or not isinstance(doc.get("beats"), list):
        raise ValueError(f"{path}: no `beats` list")
    return doc


def validate(doc):
    """The errors of a playbook as sentences (none: it is well formed). Nine beats, numbered 1 to 9 in order; each with
    a caption (a title of two or three words, one line), a look and either `pending: <backlog id>` (and no stages) or
    stages that have steps and asserts of the vocabulary of this file."""
    errors = []
    beats = doc.get("beats") or []
    if [b.get("id") for b in beats] != list(range(1, BEATS + 1)):
        errors.append(f"the beats are {[b.get('id') for b in beats]}, expected 1 to {BEATS} in order")
    for beat in beats:
        at = f"beat {beat.get('id')}"
        caption = beat.get("caption") or {}
        words = str(caption.get("title") or "").split()
        if not 2 <= len(words) <= 3:
            errors.append(f"{at}: the caption title is {len(words)} words, expected two or three")
        if not str(caption.get("line") or "").strip():
            errors.append(f"{at}: no caption line")
        if not beat.get("look"):
            errors.append(f"{at}: no look")
        pending, stages = beat.get("pending"), beat.get("stages")
        if pending and stages:
            errors.append(f"{at}: pending {pending} and has stages: delete one of them")
        if pending and pending not in BACKLOG:
            errors.append(f"{at}: pending {pending!r} is no backlog id of {sorted(BACKLOG)}")
        if pending and not beat.get("needs"):
            errors.append(f"{at}: pending {pending} says nothing under `needs`")
        if not pending and not stages:
            errors.append(f"{at}: no stages and not pending")
        errors += [f"{at}: uses {u!r} is no service of {sorted(SERVICES)}" for u in beat.get("uses") or [] if u not in SERVICES]
        if stages and 0 < sum(1 for st in stages if "cell" in st) < len(stages):
            errors.append(f"{at}: a beat is cells or acts, not both")
        for n, stage in enumerate(stages or [], 1):
            where = f"{at} stage {n}"
            if "cell" in stage:
                errors += cell_errors(where, stage)
                continue
            if stage.get("known") is not None:
                try:
                    from tour import known_keys

                    known_keys(stage["known"])
                except ValueError as err:
                    errors.append(f"{where}: {err}")
            if not stage.get("assert"):
                errors.append(f"{where}: no assert (a stage that claims nothing is no test)")
            for key in ("output", "dissolve"):
                if key in stage:
                    errors.append(f"{where}: `{key}` films another screen or dissolves to it; spec r2 P1 wants one camera, a look is reached by a flight through the space (dj2-1)")
            for step in stage.get("steps") or []:
                if step.get("do") not in STEPS:
                    errors.append(f"{where}: step {step.get('do')!r} is not one of {sorted(STEPS)}")
            for step in stage.get("before") or []:
                if step.get("do") not in STEPS:
                    errors.append(f"{where}: before step {step.get('do')!r} is not one of {sorted(STEPS)}")
            for key in ("assert", "start"):
                for check in stage.get(key) or []:
                    if len(check) != 1 or next(iter(check)) not in ASSERTS:
                        errors.append(f"{where}: {key} {check!r} is not one of {sorted(ASSERTS)}")
    return errors + quiet_errors(doc)


STAGE_LEAD = 0.2
STAGE_SETTLE = 0.8
STILL_STEPS = {"wait", "move", "hover", "show"}


def step_seconds(step):
    """The seconds that a step takes on the clock of the take: a wait, a move and a hover their own, any other step a frame, also a
    wait `for` a state: it lasts as long as the scene needs, which only the film shows (`static_red`)."""
    if step.get("for"):
        return 1 / FPS
    if step["do"] in STILL_STEPS or step["do"] in ("scroll", "walk"):
        return float(step.get("seconds", 1.4 if step["do"] == "hover" else 1.0))
    return 1 / FPS


def quiet_errors(doc):
    """Dj1-9: a beat with `quiet: SECONDS` lets the page stand still for no longer than that, pointer moves and waits aside. From the
    steps of its stages (each stage adds the lead and the settle of an act) the time between two steps that change the page, from
    the first frame to the first change and from the last change to the end of the beat, is at most `quiet`."""
    errors = []
    for beat in doc.get("beats") or []:
        limit = beat.get("quiet")
        if not limit:
            continue
        clock = last = 0.0
        where = f"beat {beat.get('id')}"
        for n, stage in enumerate(beat.get("stages") or [], 1):
            clock += STAGE_LEAD
            for step in stage.get("steps") or []:
                clock += step_seconds(step)
                if step["do"] not in STILL_STEPS or step.get("for"):
                    if clock - last > limit + 1e-6:
                        errors.append(f"{where} stage {n}: the page stands still for {clock - last:.1f} s before the {step['do']} step, the beat wants at most {limit}")
                    last = clock
            clock += STAGE_SETTLE
        if clock - last > limit + 1e-6:
            errors.append(f"{where}: the page stands still for {clock - last:.1f} s at the end of the beat, the beat wants at most {limit}")
    return errors


def in_repo(value):
    """A param of a call step with `{repo}` (the tree of the take) and `{chromium}` (the browser of the machine) in its
    strings: the facts file of the panes, the browser that the voice starts."""
    if isinstance(value, str):
        browser = next(iter(sorted(glob.glob(CHROMIUM))), "chromium")
        return value.replace("{repo}", REPO).replace("{chromium}", browser)
    if isinstance(value, dict):
        return {k: in_repo(v) for k, v in value.items()}
    if isinstance(value, list):
        return [in_repo(v) for v in value]
    return value
def cell_errors(where, stage):
    """The errors of a stage with `cell:`: the script exists, `assert` names the `ok: NAME:` lines it must print."""
    errors = []
    if not os.path.exists(os.path.join(ROOT, str(stage["cell"]))):
        errors.append(f"{where}: no cell {stage['cell']}")
    names = stage.get("assert") or []
    if not names or not all(isinstance(n, str) for n in names):
        errors.append(f"{where}: the assert of a cell is a list of names of ok lines (a name of an ok line each)")
    return errors


def run_cell(stage, run=subprocess.run):
    """The red lines of a stage with `cell:`: the gate script runs in a session of its own (BIN is the CHORA_BIN of the
    take) and must exit 0, skip nothing and print an `ok: NAME:` line for each name of the stage's `assert`."""
    env = dict(os.environ)
    if "CHORA_BIN" in env:
        env["BIN"] = env["CHORA_BIN"]
    try:
        done = run(["bash", os.path.join(ROOT, stage["cell"])], capture_output=True, text=True, timeout=CELL_SECONDS, env=env, check=False)
    except subprocess.TimeoutExpired:
        return [f"{stage['cell']} took more than {CELL_SECONDS} s"]
    lines = (done.stdout or "").splitlines() + (done.stderr or "").splitlines()
    red = [line for line in lines if line.startswith(("FAIL:", "SKIP:"))]
    if done.returncode != 0 and not red:
        red.append(f"{stage['cell']} exits {done.returncode}")
    said = {line[4:].split(":", 1)[0] for line in lines if line.startswith("ok: ")}
    return red + [f"{stage['cell']} says no ok: {name}" for name in stage["assert"] if name not in said]


def verdict(row):
    """PASS, KNOWN or FAIL of one act row of the tour harness: `green` and `inv` held; `known` is a red that the stage names
    in its `known:` line (an invariant that is red in the look today, with its reason): reported, not failed."""
    return {"green": PASS, "inv": PASS, "known": KNOWN}.get(row.get("status"), FAIL)


def summary(results):
    """The lines of the report: one per beat (PASS, FAIL or PENDING with its backlog id), the pending list, the counts.
    `results` is a list of dicts `{beat, name, status, pending, red, stages}`."""
    lines = []
    for r in results:
        tail = f" ({r['pending']}: {r['needs']})" if r["status"] == PENDING else ""
        lines.append(f"beat {r['beat']} {r['name']}: {r['status']}{tail}")
        for stage in r.get("stages") or []:
            lines.append(f"  stage {stage['stage']} {stage['name']}: {stage['status']}" + (f" ({stage['known']})" if stage.get("known") else ""))
            lines += [f"    RED {line}" for line in stage.get("red") or []]
    count = {s: sum(1 for r in results if r["status"] == s) for s in (PASS, FAIL, PENDING)}
    known = sum(1 for r in results for stage in r.get("stages") or [] if stage["status"] == KNOWN)
    pending = [f"{r['beat']}:{r['pending']}" for r in results if r["status"] == PENDING]
    lines.append(f"playbook: {count[PASS]} PASS, {count[FAIL]} FAIL, {count[PENDING]} PENDING" + (f" ({' '.join(pending)})" if pending else "") + (f", {known} stage known" if known else ""))
    return lines


def expect_of(asserts, take):
    """The `Expect` of the act harness for the asserts of a stage: `cube`, `open`, `new_window` and `focus` are its own
    fields, everything else is one `verify` over the snapshot."""
    from harness import Expect

    fields, checks = {}, []
    for check in asserts:
        (name, arg), = check.items()
        if name in ("cube", "open", "new_window"):
            fields[name] = arg
        elif name == "focus":
            fields["focus"] = arg
        else:
            checks.append(ASSERT_FUNCS[name](take, arg))
    checks.append(hud_rule(take))
    return Expect(**fields, verify=lambda after: [m for c in checks for m in c(after)])


def with_start(expect, problems):
    """The expectation of a stage with the mismatches of its first frame (`start`) as its own."""
    if problems:
        verify = expect.verify
        expect.verify = lambda after: [f"at the first frame: {p}" for p in problems] + verify(after)
    return expect


PATIENCE = 20.0

HUD = ("construct-hints", "construct-face-label")
HUD_BAND = 120


def hud_rule(take):
    """dm-1, after every stage: the HUD of construct (the hints capsule, the face label) shows only in the space, on the
    view of the cube stood back and in the walk without a cube, as after a fly-out (docs/configuration.md, Context hints),
    never over a flat look (a face stepped into, a pane flown into, xp, mc, tiling), and there only at the bottom edge of
    the screen (within HUD_BAND pixels of it), never in the middle."""

    def check(after):
        shown = after.boxes.get(take.screen) if isinstance(after.boxes, dict) else None
        if not shown:
            return []
        height = (shown.get("size") or [0, 720])[1]
        mode = (after.cube or {}).get("mode")
        walks = not (after.cube or {}).get("faces") and any(n.get("id") == "construct-look" and n.get("focused") for n in after.nodes)
        out = []
        for b in shown.get("boxes") or []:
            node = str(b.get("node") or "")
            if not node.startswith(HUD) or node.endswith("-hit") or "-hit-" in node:
                continue
            x, y, w, h = b.get("rect") or [0, 0, 0, 0]
            if w <= 0 or h <= 0:
                continue
            if mode != "navigate" and not walks:
                out.append(f"the HUD node {node} shows over a flat look (cube mode {mode})")
            elif y + h < height - HUD_BAND:
                out.append(f"the HUD node {node} shows mid-screen at y {y:.0f} to {y + h:.0f} of {height:.0f}")
        return sorted(set(out))[:4]

    return check


def a_windows(take, arg):
    """`windows`: `remember: NAME` keeps the toplevels now, `same_as: NAME` wants them again (none lost, none new), `count: N`."""

    def check(after):
        if "remember" in arg:
            take.remembered[arg["remember"]] = set(after.toplevels)
            return []
        if "same_as" in arg:
            want = take.remembered.get(arg["same_as"])
            if want is None:
                return [f"no windows remembered as {arg['same_as']}"]
            return [] if after.toplevels == want else [f"the windows are {sorted(after.toplevels)}, expected {sorted(want)}"]
        if len(after.toplevels) == arg["count"]:
            return []
        apps = {n.get("id"): ((n.get("surface") or {}).get("app_id"), n.get("owner")) for n in after.nodes if n.get("id") in after.toplevels}
        return [f"{len(after.toplevels)} windows, expected {arg['count']}: {sorted(apps.items())}"]

    return check


def a_space(take, arg):
    """`space: {entered: NAME}`: the pane of the window manager NAME fills the screen, the construct flew into it (take-metrics
    cause 1: a click that never reached the construct left the cube stood back with every state assert green; a pane flown
    into fills the screen at 1:1, a pane stood back in the space does not). `space: {panes: [NAMES], cube: true}`: spec r2 beat 3 (dj2-2): each view stands in the space side by side, shown on
    the screen with no overlap: a window manager pane by its client name (mc, tiling), a window pane by its app id, and the
    front face of the cube. No pane label (the pill under a pane, focused or not) lies over a view or another label
    (design/beat3-cause.md cause 2)."""
    def check(after):
        boxes = {}
        for name in arg.get("panes") or []:
            sid = None if name in ("mc", "tiling", "xp") else take.surface(name)
            boxes[name] = take.S.rect(f"id:construct-manager-{name}" if sid is None else f"id:construct-pane-{sid}", take.screen)
        if arg.get("cube"):
            boxes["cube"] = take.S.rect("id:construct-cube-face-0", take.screen)
        red = [f"{name} is not shown in the space" for name, box in boxes.items() if not box]
        entered = arg.get("entered")
        if entered:
            screen = take.S.rect("id:construct-look", take.screen)
            box = take.S.rect(f"id:construct-manager-{entered}", take.screen)
            if not screen or not box:
                red.append(f"{entered} is not shown, the construct did not enter it")
            elif box[2] < 0.9 * screen[2] or box[3] < 0.9 * screen[3]:
                red.append(f"the construct did not enter the pane {entered}: it shows {box[2]:.0f} x {box[3]:.0f} px of a screen of {screen[2]:.0f} x {screen[3]:.0f}")
        shown = [(n, b) for n, b in boxes.items() if b]
        for i, (n, b) in enumerate(shown):
            for m, c in shown[i + 1:]:
                w = min(b[0] + b[2], c[0] + c[2]) - max(b[0], c[0])
                h = min(b[1] + b[3], c[1] + c[3]) - max(b[1], c[1])
                if w > 0.1 * min(b[2], c[2]) and h > 0.1 * min(b[3], c[3]):
                    red.append(f"{n} and {m} overlap on the screen ({w:.0f} x {h:.0f} px)")
        labels = []
        for node in (after.nodes if after else []):
            nid = str(node.get("id") or "")
            shows = node.get("visible", True) and (node.get("opacity") or 0) > 0
            if shows and re.fullmatch(r"construct-label-\d+-text", nid):
                box = take.S.rect(f"id:{nid}", take.screen)
                if box and box[2] > 0 and box[3] > 0:
                    labels.append((nid, box))
        def over(b, c):
            w = min(b[0] + b[2], c[0] + c[2]) - max(b[0], c[0])
            h = min(b[1] + b[3], c[1] + c[3]) - max(b[1], c[1])
            return (w, h) if w > 2 and h > 2 else None
        for i, (n, b) in enumerate(labels):
            for m, c in [*shown, *labels[i + 1:]]:
                hit = over(b, c)
                if hit:
                    red.append(f"the label {n} and {m} overlap on the screen ({hit[0]:.0f} x {hit[1]:.0f} px)")
        if os.environ.get("PULL_DEBUG"):
            print("labels", [(n.get("id"), n.get("visible"), n.get("opacity"), (n.get("text") or (n.get("meta") or {}).get("text")), [round(v) for v in ((n.get("rects") or {}).get(take.screen) or [])]) for n in after.nodes if str(n.get("id") or "").startswith("construct-label")], file=sys.stderr)
            print("panes", [(n.get("id"), n.get("visible"), [round(v) for v in ((n.get("rects") or {}).get(take.screen) or [])]) for n in after.nodes if str(n.get("id") or "").startswith(("construct-pane-", "construct-manager-"))], file=sys.stderr)
            print("space", [(n, [round(v) for v in b]) for n, b in shown], [(n, [round(v) for v in b]) for n, b in labels], file=sys.stderr)
        return red

    return check


def a_edge(take, arg):
    """`edge: {window: APP_ID}`, 0:50: while the drag of `drag_edge` holds the pointer on the edge screen, the window still
    shows on its face, in each sample of the crossing: it does not vanish and come back."""

    def check(after):
        seen = take.edge_seen.get(arg["window"])
        if not seen:
            return [f"no sample of {arg['window']} while the pointer was on the edge screen"]
        def shows(sample):
            rect = sample.get(sample["face"])
            return bool(rect) and rect[2] > 0 and rect[3] > 0

        gone = [sample for sample in seen if not shows(sample)]
        return [f"{arg['window']} left its face while the pointer was on the edge screen: {seen}"] if gone else []

    return check


def a_owner(take, arg):
    """`owner: {window: APP_ID, look: LOOK}`: the node of the window says that the look owns it."""

    def check(after):
        sid = take.surface(arg["window"], after)
        node = after.by_id().get(sid) if sid else None
        if node is None:
            return [f"no window {arg['window']} in the scene"]
        return [] if node.get("owner") == arg["look"] else [f"{arg['window']} is owned by {node.get('owner')}, expected {arg['look']}"]

    return check


def a_node(take, arg):
    """`node: {present: [IDS], absent: [IDS], shown: {LOOK: [IDS]}}` (each id of `shown` has a box on the screen of the look: mc or tiling); `{face}` in an id is the output of the front face."""

    def check(after):
        have = {n.get("id") for n in after.nodes if n.get("visible", True)}
        out = [f"no node {i}" for i in map(take.fill, arg.get("present") or []) if i not in have]
        by_rects = {n.get("id"): n.get("rects") or {} for n in after.nodes if n.get("visible", True)}
        for name, ids in (arg.get("shown") or {}).items():
            out += [f"node {i} does not show on the screen of {name} ({sorted(by_rects.get(i) or {})})" for i in ids if take.output_of(name) not in (by_rects.get(i) or {})]
        return out + [f"node {i} is still there" for i in map(take.fill, arg.get("absent") or []) if i in have]

    return check


def a_text(take, arg):
    """`text: {owner: LOOK, has: [TEXTS], lacks: [TEXTS]}`: a visible text node of the look says each text of `has` (a part of its line) and none of
    `lacks` (dm-19: no empty or failure state on a page)."""

    def check(after):
        shown = [str(n.get("text") or (n.get("meta") or {}).get("text") or "") for n in after.nodes if n.get("kind") == "text" and n.get("owner") == arg["owner"] and n.get("visible", True) and n.get("rects")]
        return [f"no visible text of {arg['owner']} says {want!r}" for want in arg.get("has") or [] if not any(want in line for line in shown)] + [
            f"a visible text of {arg['owner']} says {bad!r}, an empty or failure state" for bad in arg.get("lacks") or [] if any(bad in line for line in shown)
        ]

    return check


def a_title(take, arg):
    """`title: {has: [TITLES], lacks: [TITLES]}` (dj2-12, dj2-13): the windows of xp have a window titled so, and none titled as `lacks`;
    the bar of a window draws its title as a picture, so the title is read from the surface."""

    def check(after):
        titles = [str((n.get("surface") or {}).get("title") or "") for n in after.nodes if n.get("owner") == "xp" and n.get("surface")]
        return [f"no window of xp is titled {want!r}: {titles}" for want in arg.get("has") or [] if want not in titles] + [
            f"a window of xp is titled {bad!r}, a stand-in: {titles}" for bad in arg.get("lacks") or [] if bad in titles
        ]

    return check


def a_tray(take, arg):
    """`tray: [TEXTS]` (dj1-8): the tray of xp (`xp-tray-*`) says each text, as its clock says the time of the take and not the wall clock."""

    def check(after):
        shown = [str((n.get("meta") or {}).get("text") or n.get("text") or "") for n in after.nodes if str(n.get("id", "")).startswith("xp-tray-")]
        return [f"the tray of xp says {shown}, expected {want!r}" for want in arg if not any(want in line for line in shown)]

    return check


def a_menu(take, arg):
    """`menu: {has: [TEXTS], lacks: [TEXTS]}`: the rows of the menu that is open say every text of `has` and none of `lacks` (dj2-10: no row that XP never had)."""

    def check(after):
        rows = take.menu_rows(after)
        return [f"the menu has no row {w!r}: {sorted(rows)}" for w in arg.get("has") or [] if w not in rows] + [
            f"the menu has the row {w!r}, which XP never had: {sorted(rows)}" for w in arg.get("lacks") or [] if w in rows
        ]

    return check


def a_tooltip(take, arg):
    """`tooltip: TEXT`: the tooltip on screen says the text (the speaker of the tray: the level of the mixer)."""

    def check(after):
        text = ((after.by_id().get("xp-tooltip") or {}).get("meta") or {}).get("text")
        return [] if text == arg else [f"the tooltip says {text!r}, expected {arg!r}"]

    return check


def a_capture(take, arg):
    """`capture: {name, colours: N, differs_from: NAME, output: tiling, luma: {min, max}}`: a PNG
    of the screen (of the output of the tiling look with `output: tiling`, of mc with `output: mc`) is taken and kept as
    NAME; it has at least N colours (not a flat screen), differs from the capture NAME in at least 1 percent of its pixels,
    its mean luma (0 to 255) is within `luma`: a dark look is dark, xp keeps Luna. `ink: {node, at, rgb, tol}`: the pixel at the fractions `at` of the box of the node
    (a card, a toast) has the colour `rgb` of its look (do-4). `xheight: {box, min}`: the x-height of the last line of text in the `box`
    (fractions of the screen, left, top, right, bottom) is at least `min` px: a body text that reads on a 720p take (dm-16)."""

    def check(after):
        return take.capture(arg["name"], arg.get("colours", 0), arg.get("differs_from"), arg.get("output"), arg.get("luma"), arg.get("xheight"), arg.get("ink"))

    return check


def ink_red(image, rect, spec, name):
    """The mismatches of the pixel of `image` at the fractions `spec["at"]` of `rect` (x, y, width, height) with the colour
    `spec["rgb"]`, within `spec["tol"]` of each channel: a card or toast wears the colours of its look (do-4)."""
    x, y, w, h = rect
    if w <= 0 or h <= 0:
        return [f"{name} has no box on the screen to read its colour"]
    px = image.getpixel((min(image.size[0] - 1, int(x + w * spec["at"][0])), min(image.size[1] - 1, int(y + h * spec["at"][1]))))
    if all(abs(a - b) <= spec.get("tol", 6) for a, b in zip(px, spec["rgb"])):
        return []
    return [f"{name} reads {tuple(px)} at {spec['at']} of its box, expected {tuple(spec['rgb'])}: it does not wear the colours of its look"]


def x_height(image, box, share=0.4, light=False):
    """The x-height in px of the last line of body text in `box` (fractions of the image: left, top, right, bottom): the rows
    of the line whose ink is at least `share` of the ink of its fullest row, where only the letters without ascender or
    descender reach; 0 when the box has no ink. A line of ink across the whole box is a bar (status line, scrollbar),
    chrome and not text. With `light` the text is light on a dark pane."""
    width, height = image.size
    grey = image.convert("L").crop((int(box[0] * width), int(box[1] * height), int(box[2] * width), int(box[3] * height)))
    cols, rows = grey.size
    ink = [sum(1 for x in range(cols) if (grey.getpixel((x, y)) > 110 if light else grey.getpixel((x, y)) < 140)) for y in range(rows)]
    line = None
    start = None
    for y, count in enumerate(ink + [0]):
        if count and start is None:
            start = y
        elif not count and start is not None:
            if ink[start] < 0.98 * cols:
                line = (start, y)
            start = None
    if line is None:
        return 0
    most = max(ink[line[0] : line[1]])
    return sum(1 for y in range(*line) if ink[y] >= share * most)


def hex_of(rgb):
    return "#" + "".join(f"{round(c * 255):02x}" for c in rgb[:3])


def edit_plan(text, settings):
    """The keys that type `settings` (a key and its value, or `palette:` with a mapping of colours) over the lines of the config `text`
    in the editor of demo/content.py: search the line (`/key:` and Return), append (`A`), Backspace over the old value, the new value, Escape."""
    import re

    plan = []
    for key, value in settings.items():
        if key == "palette":
            value = "{" + ", ".join(f"{name}: '{color}'" for name, color in value.items()) + "}"
        match = re.search(rf"^\s*{re.escape(key)}: (.*)$", text, flags=re.M)
        if not match:
            raise RuntimeError(f"the config has no line {key}")
        plan += [("type", f"/{key}:\r"), ("type", "A")] + [("key", "BackSpace")] * len(match.group(1)) + [("type", str(value)), ("key", "Escape")]
    return plan


def faded(before, seen, late):
    """dm-24: a reshape and a recolour are fades: the size of a clip (the gaps) and the colour of an inactive ring were each neither at the old value nor
    at the new one in one of the states `seen` between the state `before` the reload and the `late` one (`sizes` and `rings`, by node)."""

    def on_its_way(kind):
        old, new = before[kind], late[kind]
        return any(old[n] != new[n] and state[kind].get(n) not in (old[n], new[n]) for state in seen for n in old)

    return on_its_way("sizes") and on_its_way("rings")


def a_tiling(take, arg):
    """`tiling: {windows, outer, inner, border, accent, fade, filled}` (dm-10): what the tiling desktop looks like, read from the scene: the
    surfaces of tiling on its output (`windows`), the gap from the edge of the work area to the border of a window (`outer`),
    the gap between two borders (`inner`), the width of the border, the accent of the focus border (`#rrggbb`) and with `fade` the gaps and the
    borders seen on their way at the last reload of the config (a fade, not a change at once); with `filled` the surface of each tile covers the box of its clip."""

    def uniforms(node):
        return node.get("uniforms") or (node.get("props") or {}).get("uniforms") or node.get("props") or {}

    def check(after):
        out = take.services.tiling_output
        wins = [n for n in after.nodes if n.get("kind") == "surface" and n.get("owner") == "tiling" and (n.get("rects") or {}).get(out)]
        borders = [uniforms(n) for n in after.nodes if str(n.get("id", "")).startswith("tg-") and n.get("owner") == "tiling"]
        red = []
        if "windows" in arg and len(wins) != arg["windows"]:
            red.append(f"{len(wins)} windows on the tiling desktop, expected {arg['windows']}")
        if not wins:
            return red
        rects = [n["rects"][out] for n in wins]
        width = float((borders[0] if borders else {}).get("width", 0) or 0)
        if "border" in arg and abs(width - arg["border"]) > 0.5:
            red.append(f"the border is {width:g} px wide, expected {arg['border']}")
        edge = min(min(r[0] for r in rects), min(r[1] for r in rects)) - width
        if "outer" in arg and abs(edge - arg["outer"]) > 1.5:
            red.append(f"the outer gap is {edge:g} px, expected {arg['outer']}")
        gaps = [b[0] - (a[0] + a[2]) for a in rects for b in rects if b[0] > a[0] and b[1] < a[1] + a[3] and a[1] < b[1] + b[3]]
        gaps += [b[1] - (a[1] + a[3]) for a in rects for b in rects if b[1] > a[1] and b[0] < a[0] + a[2] and a[0] < b[0] + b[2]]
        gaps = [g for g in gaps if g > 0]
        if "inner" in arg and gaps:
            inner = min(gaps) - 2 * width
            if abs(inner - arg["inner"]) > 1.5:
                red.append(f"the inner gap is {inner:g} px, expected {arg['inner']}")
        if arg.get("filled"):
            boxes = {n["id"]: n["rects"][out] for n in after.nodes if str(n.get("id", "")).startswith("tc-") and n.get("owner") == "tiling" and (n.get("rects") or {}).get(out)}
            for n in wins:
                box, own = boxes.get(f"tc-{n['id']}"), n["rects"][out]
                if box and (own[2] < box[2] - 2 or own[3] < box[3] - 2):
                    red.append(f"the tile {n['id']} shows its surface {own[2]:g} x {own[3]:g} in a box of {box[2]:g} x {box[3]:g}: a bare part of the box (dj1-4)")
        if "accent" in arg:
            got = sorted(set(getattr(take, "accents", None) or [hex_of(b["from"]) for b in borders if b.get("from")]))
            if got != [arg["accent"]]:
                red.append(f"the focus border starts in {', '.join(got) or 'none'}, expected {arg['accent']}")
        if arg.get("fade"):
            fades = getattr(take, "border_fade", None)
            if fades is None:
                red.append("the gaps and the borders were not watched after the reload")
            elif not fades:
                red.append("the gaps or the borders changed at once after the reload, expected them to fade")
        return red

    return check


def a_file(take, arg):
    """`file: {path, text}`: the file that a stand-in app writes (`letter`) ends with the text."""

    def check(after):
        with open(FILES.get(arg["path"], arg["path"])) as f:
            got = f.read().rstrip("\n")
        return [] if got.endswith(arg["text"]) else [f"{arg['path']} holds {got!r}, expected it to end with {arg['text']!r}"]

    return check


def a_recording(take, arg):
    """`recording: BOOL`: the door `screencast.state` of the look says whether a recording runs."""

    def check(after):
        got = take.recording()
        return [] if got == arg else [f"screencast.state says recording {got}, expected {arg}"]

    return check


def a_faded(take, arg):
    """`faded: N|all`: N surfaces (all of them) are hidden (opacity 0 of the window or of the group of its look), as a burn leaves them."""

    def check(after):
        by_id = after.by_id()
        n = sum(1 for node in after.nodes if node.get("kind") == "surface" and 0 in (node.get("opacity", 1.0), (by_id.get(node.get("parent")) or {}).get("opacity", 1.0)))
        want = sum(1 for node in after.nodes if node.get("kind") == "surface") if arg == "all" else arg
        return [] if n == want else [f"{n} windows are hidden, expected {want}"]

    return check


PANES = ("construct-cube-face-", "construct-cube-float-", "construct-cylinder-", "construct-note-", "construct-pane-", "construct-manager-", "construct-plugin-")
PARTS = ("-mirror", "-source", "-fill", "-word")


def is_pane(node):
    """Whether a node is a pane of the space: not its mirror image, and not what a card is made of."""
    name = str(node.get("id", ""))
    return name.startswith(PANES) and not name.endswith(PARTS)


def a_panes(take, arg):
    """`panes`, dm-3, the burn of construct: `burning: all` every pane of the space has a fire of the effects (a node
    `fx-*` beside it), so the person stood back far enough to see them all; `off_screen: N` N panes do not show whole on the screen; `hidden: all` every pane is hidden
    (opacity 0); `hidden: 0` none is; `ran_out: true` (dm-18) every fire of the last burn had `progress` 1 when it was removed,
    so the recording shows the burn to its end."""

    def check(after):
        panes = [n for n in after.nodes if is_pane(n)]
        if "off_screen" in arg:
            off = take.panes_off_screen()
            return [] if len(off) == arg["off_screen"] else [f"{len(off)} panes do not show whole on the screen: {off}"]
        if "burning" in arg:
            fired = (take.effects_state() or {}).get("fired") or {}
            seen = sorted(fired.get("panes") or [])
            if not seen:
                return ["no pane showed on the screen when the burn began, nothing burnt"]
            out = [f"{len(fired.get('fires') or [])} fires for {len(seen)} panes that showed: {seen}"] if len(fired.get("fires") or []) != len(seen) else []
            return out + [f"the pane {n['id']} did not burn" for n in panes if n["id"] not in seen and n.get("visible") is not False]
        if "ran_out" in arg:
            ended = ((take.effects_state() or {}).get("fired") or {}).get("ended") or []
            short = [f"{e['id']} ended at {e['progress']}" for e in ended if (e.get("progress") or 0) < 0.99]
            return short + ([] if ended else ["no burn ended"])
        hidden = [n["id"] for n in panes if n.get("opacity", 1.0) == 0]
        want = len(panes) if arg["hidden"] == "all" else arg["hidden"]
        return [] if len(hidden) == want and panes else [f"{len(hidden)} of {len(panes)} panes are hidden, expected {arg['hidden']}"]

    return check


BURN_EMPTY = 2.0
BURN_SETTLED = 0.05
BURN_SLACK = 0.25
BURN_JUMP = 0.5
BURN_VISIBLE = 0.5
BURN_TAIL = 1.5


def film_diffs(thumbs):
    """The distance of each thumbnail of the burn to the last one (the ashes gone), as (frame, mean grey-level difference) pairs."""
    import numpy as np

    last = thumbs[max(thumbs)].astype(np.int16)
    return [(i, float(np.abs(thumbs[i].astype(np.int16) - last).mean())) for i in sorted(thumbs)]


def last_above(diffs, limit):
    """The frame after the last one that is more than `limit` away from the last frame of the take."""
    live = [i for i, d in diffs if d > limit]
    return (live[-1] + 1) if live else diffs[0][0]


def burn_film_red(diffs, call, ms, ashes, closing_at, fps=30, empty=BURN_EMPTY, settled=BURN_SETTLED, slack=BURN_SLACK, jump=BURN_JUMP, fade=CLOSING_FADE, visible=BURN_VISIBLE, tail=BURN_TAIL):
    """Dm-26: the frames of the video hold the whole burn. `diffs` are the distances of each frame from `call` on to the last one of
    the take (the ashes gone; the closing caption and the fade to black are drawn later). The cube is gone from the frame after the
    last one that is more than `empty` away from it, the ashes are settled from the frame after the last one that differs at all
    (`settled`). Red when the ashes settle before the burn of `ms` ends (less `slack` s: the burn was cut), when they show less than
    `ashes` s between the cube gone and settled, when the stage stands empty (dj1-10: the closing caption comes more than `tail` s after the last
    frame that is more than `visible` away from the end, the ashes a viewer still sees), when the picture drops by more than `jump` of the whole change in one frame (the cube
    vanishes at once), when the closing caption comes before the ashes settle, or when the take ends less than `fade` s after it."""
    if not diffs:
        return ["no frame of the burn was recorded"]
    gone, still = last_above(diffs, empty), last_above(diffs, settled)
    end = call + ms / 1000 * fps
    red = []
    if still < end - slack * fps:
        red.append(f"the picture is still {(still - call) / fps:.1f} s after the burn starts, the burn runs {ms / 1000:.1f} s: the cube vanishes before it is burnt")
    if (still - gone) < ashes * fps:
        red.append(f"the ashes show {(still - gone) / fps:.1f} s after the cube is gone, the take wants {ashes} s")
    peak = max(d for _, d in diffs)
    drops = [a - b for (_, a), (_, b) in zip(diffs, diffs[1:]) if a - b > jump * peak]
    if drops and peak > empty:
        red.append(f"the picture drops by {max(drops):.0f} of {peak:.0f} in one frame: the cube vanishes at once")
    if closing_at is not None:
        if closing_at < still:
            red.append(f"the closing caption comes {(still - closing_at) / fps:.1f} s before the ashes settle")
        seen = last_above(diffs, visible)
        if closing_at - seen > tail * fps:
            red.append(f"the stage is empty for {(closing_at - seen) / fps:.1f} s between the last ash that shows and the closing caption, the take wants at most {tail} s")
        if diffs[-1][0] - closing_at < fade * fps:
            red.append(f"the take ends {(diffs[-1][0] - closing_at) / fps:.1f} s after the closing caption, the fade to black wants {fade} s")
    return red


def a_burn(take, arg):
    """`burn: {recorded: SECONDS}` (dm-26): the take recorded the whole of the last burn of the effects and `recorded` seconds more
    (the ashes settle): the stages after its `call` add up to its `duration_ms` plus those seconds. The scene clock runs on
    the wall clock between two stages, where nothing is recorded, so a burn that outlasts the recorded stretch ends
    unseen: the video cuts the cube off in the middle of the fire. With `film: true` it reads the frames of the take: the cube stays
    until the burn ends, the ashes show `recorded` s longer, no frame drops the cube at once, the closing caption comes after."""

    def check(after):
        burn = take.burn
        if not burn:
            return ["no burn was called in this take"]
        have = (take.recorded + take.t.frame - burn["frame"]) / FPS
        want = burn["ms"] / 1000 + float(arg["recorded"])
        red = [] if have >= want else [f"{have:.1f} s of the take follow the burn, it wants {want:.1f} s ({burn['ms']} ms of fire, {arg['recorded']} s of ashes)"]
        if arg.get("film"):
            closing = take.closing[-1].get("at") if take.closing else None
            red += burn_film_red(film_diffs(take.thumbs) if take.thumbs else [], burn["frame"], burn["ms"], float(arg["recorded"]), closing, FPS)
        return red

    return check


def a_setting(take, arg):
    """`setting: {key, value}`: `choractl get KEY` answers the value (the settings of the system, `appearance.dark`)."""

    def check(after):
        got = take.S.ctl("get", arg["key"]).strip()
        want = json.dumps(arg["value"])
        return [] if got == want else [f"{arg['key']} is {got}, expected {want}"]

    return check


CARD_BAD = (
    (re.compile(r'[{\[]\s*"|"\s*:'), "JSON"),
    (re.compile(r"\b[a-z][a-z0-9_]*(?:\.(?!(?:txt|md|mp4|yaml|yml|org|py|rs|sh|png|toml)\b)[a-z][a-z0-9_]*)+\b"), "a dotted method name"),
    (re.compile(r"(?:^|[\s=:(])/[\w.-]+/|file://"), "an absolute path"),
    (re.compile(r"(?:^|\s)--[a-z][\w-]*"), "a --flag"),
)


def card_plain_errors(text):
    """The words of a card of the take (the question card of the assistant, the chat of the helper) in plain speech, never a call
    (dj3a-2, dj3b-20): no JSON, no dotted method name, no absolute path, no --flag."""
    return [f"a card says {m.group(0).strip()!r}, {what}: {text!r}" for pattern, what in CARD_BAD for m in [pattern.search(text)] if m]


def card_texts(nodes):
    """The texts of the card nodes (the card, the chat of the helper) in a query answer; the buttons say Yes and No."""
    return [str((n.get("meta") or {}).get("text") or "") for n in nodes if n.get("id") in ("hud-card", "hud-chat") and (n.get("meta") or {}).get("text")]


def a_cards(take, arg):
    """`cards: plain`: every card text of the take so far (those read when a question was answered, and those on the screen now)
    says nothing but plain words (card_plain_errors)."""

    def check(after):
        seen, take.card_texts = take.card_texts + card_texts(after.nodes), []
        unread = ["the card of an answer shows no text to read"] * ("" in seen)
        return unread + [e for text in dict.fromkeys(seen) if text for e in card_plain_errors(text)]

    return check


def a_greycards(take, arg):
    """`greycards: none`: no pane of a window shows without the first buffer of its window (owner 12-14, 1:05)."""

    def check(after):
        nodes = {str(n.get("id")): n for n in (after.nodes if after else [])}
        found = []
        for nid, node in nodes.items():
            window = nodes.get(nid.removeprefix("construct-pane-"))
            if not nid.startswith("construct-pane-") or window is None or not node.get("visible") or not node.get("opacity", 1.0):
                continue
            if not any((window.get("surface") or {}).get("size") or []):
                found.append(f"the pane {nid} shows without a buffer of its window")
        return found

    return check


def a_answered(take, arg):
    """`answered: true|false`: the helper got a yes (true) or a no (false) to its question (the fake voice agent keeps them)."""

    def check(after):
        try:
            with open(f"{take.L.dir}/claims.answers", encoding="utf-8") as f:
                last = json.loads([line for line in f.read().splitlines() if line.strip()][-1])
        except (OSError, IndexError, ValueError):
            return ["the helper got no answer"]
        return [] if last.get("yes") is bool(arg) else [f"the answer was {last}, expected yes: {bool(arg)}"]

    return check


def a_notice(take, arg):
    """`notice: TEXT`: a notice of chora-notify on the screen says the text (the sign of a recording). `notice: {summary:
    TEXT, names_file: true}` (dm-7): its body is the name of a file, never a path of directories; `{summary, folder: FOLDER, dated: TEXT}`
    (dm-20): the body of a toast of a saved recording is the name of the file and `in FOLDER`, home-relative, and has the seeded date of the demo in the name."""

    def check(after):
        want = arg["summary"] if isinstance(arg, dict) else arg
        shown = take.notices()
        got = [n.get("summary") for n in shown]
        if want not in got and want not in take.seen:
            return [f"no notice {want!r}: {got}"]
        if isinstance(arg, dict) and (arg.get("folder") or arg.get("dated")):
            body = str((next((n for n in shown if n.get("summary") == want), None) or take.seen.get(want) or {}).get("body") or "")
            red = [] if not arg.get("folder") or body.endswith(f" in {arg['folder']}") else [f"the body of the notice {want!r} is {body!r}, expected a file in {arg['folder']}"]
            return red + ([] if not arg.get("dated") or arg["dated"] in body else [f"the body of the notice {want!r} is {body!r}, expected the seeded date {arg['dated']} in the file name"])
        if isinstance(arg, dict) and arg.get("names_file"):
            body = next(str(n.get("body") or "") for n in shown if n.get("summary") == want)
            return [] if body and "/" not in body else [f"the body of the notice {want!r} is {body!r}, expected a file name and no path"]
        return []

    return check


def a_pulled(take, arg):
    """`pulled: {window, once: true, step_px}` (owner 12-14, 0:59): the pull-out of the window, read in the scene after each
    0.1 s (`pull`): the window shows once in every reading, on its plane before the face or as its pane, never on both and
    never on none; and the pane moves by at most `step_px` (its left edge and its width) between two readings: one smooth
    motion, no jump. The pane lifts from the window and eases in to its place, so it may go back by what the lift takes
    (dj1-2); a snap shows in the video (`pop`, one frame, limit per beat)."""

    def check(after):
        rows = take.trace
        shown = [k for k, row in enumerate(rows) if row[1] and row[3]]
        if not shown:
            return ["the pane of the pulled window never showed"]
        red = []
        for at, rect, plane, pane in (row[:4] for row in rows if arg.get("once")):
            copies = [name for name, on in (("its plane", bool(plane)), ("its pane", bool(rect and pane))) if on]
            if len(copies) != 1:
                red.append(f"at {at:.2f} s the window shows on {' and '.join(copies) or 'nothing'}, expected it once")
        for name, at in (("left edge", 0), ("width", 2)):
            values = [rows[k][1][at] for k in shown]
            for a, b, k in zip(values, values[1:], shown[1:]):
                if abs(b - a) > arg["step_px"]:
                    red.append(f"the {name} of the pane jumps by {abs(b - a):.0f} px in {rows[k][0] - rows[k - 1][0]:.2f} s at {rows[k][0]:.2f} s, expected at most {arg['step_px']}")
        return red

    return check


def a_video(take, arg):
    """`video: {grows: true}`: the file of the recording is bigger a moment later; `{valid: true}`: ffprobe reads a length above zero."""

    def check(after):
        return take.video(bool(arg.get("grows")), bool(arg.get("valid")))

    return check


def a_cylinder(take, arg):
    """`cylinder`: the cylinder of the space. `count: N` as many stand there (1 if not said); `seats: N` seats; `taken: [PANES]` exactly
    these sit on it; `front: PANE` the pane of the seat ahead of the person, `null` an empty one. A pane is its name in the
    construct (a view, a note by its title in small letters with dashes) or the app id or title of its window."""

    def check(after):
        space = take.S.call("construct", "construct.list") or {}
        rings = space.get("cylinders") or []
        if len(rings) != arg.get("count", 1):
            return [f"{len(rings)} cylinders in the space, expected {arg.get('count', 1)}"]
        if not rings:
            return []
        names = {p["surface"]: p["name"] for p in space.get("panes") or [] if p.get("surface")}
        name = lambda pane: names.get(pane and take.surface(pane), pane)  # noqa: E731
        seats, ring = rings[0]["seats"], rings[0]
        out = ["the cylinder still turns"] if ring.get("turning") else []
        if "seats" in arg and len(seats) != arg["seats"]:
            out.append(f"{len(seats)} seats, expected {arg['seats']}")
        if "taken" in arg and sorted(p for p in seats if p) != sorted(map(name, arg["taken"])):
            out.append(f"on the seats {[p for p in seats if p]}, expected {arg['taken']}")
        if "front" in arg and seats[ring["front"]] != name(arg["front"]):
            out.append(f"the seat ahead holds {seats[ring['front']]}, expected {arg['front']}")
        return out

    return check


ASSERT_FUNCS = {"edge": a_edge, "space": a_space, "cylinder": a_cylinder, "text": a_text, "faded": a_faded, "panes": a_panes, "answered": a_answered, "burn": a_burn, "setting": a_setting, "recording": a_recording, "notice": a_notice, "video": a_video, "windows": a_windows, "owner": a_owner, "node": a_node, "menu": a_menu, "tooltip": a_tooltip, "capture": a_capture, "file": a_file, "tiling": a_tiling, "pulled": a_pulled, "tray": a_tray, "title": a_title, "cards": a_cards, "greycards": a_greycards}


CARD_WAIT = 20.0
CARD_READS = 0.38
CARD_AHEAD = 0.06


class Take:
    """The live part: the one session, the tour harness on it, and what the steps and asserts need to look at."""

    def __init__(self, out):
        from launch import SceneScript, notepad_app

        self.out = out
        self.last_sig = None
        self.remembered = {}
        self.pngs = {}
        self.voice = None
        self.started = []
        self.said = []
        self.card_texts = []
        self.seen = {}
        self.closing = []
        self.burn = None
        self.recorded = 0
        self.thumbs = {}
        self.marks = {}
        self.trace = []
        self.scene_t = 0.0
        self.looks = ["construct", "xp"] if os.environ.get("PLAYBOOK_CUBE_SCENE") else ["construct"]
        if not os.environ.get("PLAYBOOK_CUBE_SCENE"):
            os.environ["DEMO_SPACE"] = "1"
        try:
            self.L = SceneScript("playbook", "scene-cube.sh", "light", writers=False, home=True, notepad=notepad_app)
        finally:
            os.environ.pop("DEMO_SPACE", None)
        self.services = None
        try:
            self.attach(out)
        except BaseException:
            self.stop()
            raise

    def attach(self, out):
        """The harness on the session that stands: the clients, the screens and the services of the take."""
        from launch import BIN
        from human import Quick
        from tour import Session, checker_for

        self.S = Session(self.L.env, [self.L.proc.pid], BIN)
        os.makedirs(os.path.dirname(FILES["letter"]), exist_ok=True)
        open(FILES["letter"], "w").close()
        self.S.ctl("set", "appearance.dark", "false")
        self.edge = json.loads(self.S.ctl("add-output", EDGE))["name"]
        self.edge_seen = {}
        self.screen = "HEADLESS-1"
        self.t = Quick(self.S, out, f"{self.L.dir}/work", checker=checker_for(self.S, self.looks, self.L.dir, wallpaper={self.screen}))
        self.t.scale = "1280:720"
        self.t.run_segment = self.counted(self.t.run_segment)
        self.t.on_frames = self.keep_frames
        self.t.hold_clock = True
        self.services = Services(self.S, self.L.dir, BIN)
        self.services.home = f"{self.L.dir}/home"
        self.t.begin("playbook: a morning with chora", "playbook")
        self.t.jump(900, 330)

    def stop(self):
        if self.services:
            self.services.stop()
        for pid in self.started:
            try:
                os.kill(pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
        self.L.stop()

    def judge_looks(self, looks):
        """A look that starts in the take (a voice sentence opens the tiling desktop) is a look of the invariants from then on:
        the checker attaches again with the looks that run (I1 and I3 read the list of them)."""
        from tour import checker_for

        old = self.t.checker
        if old is not None:
            old.close()
        self.t.checker = checker_for(self.S, looks, self.L.dir, wallpaper={self.screen})

    def recording(self):
        try:
            return bool((self.S.call("construct", "screencast.state") or {}).get("recording"))
        except Exception:  # noqa: BLE001
            return None

    def notices(self):
        try:
            shown = list((self.S.call("notify", "state.get") or {}).get("shown", []))
        except Exception:  # noqa: BLE001
            return []
        for n in shown:
            self.seen[n.get("summary")] = n
        return shown

    def await_notice(self, summary, seconds=4.0):
        """A toast lives a few seconds of the wall clock, which are many frames of the take: the notice that a step brings is read as it
        shows (and kept in `seen`), not after the stage has settled."""
        end = time.time() + seconds
        while time.time() < end and summary not in self.seen:
            self.notices()
            time.sleep(0.1)

    def notice_texts(self):
        return [n.get("summary") for n in self.notices()]

    def videos(self):
        return sorted(glob.glob(os.path.join(self.L.videos, "**", "*.mp4"), recursive=True))

    def video(self, grows, valid):
        """The file of the recording: it grows (a second look, a second later) or it is a video of a length above zero."""
        end = time.monotonic() + PATIENCE
        while not (files := self.videos()):
            if time.monotonic() >= end:
                return ["no video file in the videos folder"]
            time.sleep(0.1)
        file = files[-1]
        red = []
        if grows:
            first = os.path.getsize(file)
            for _ in range(40):
                time.sleep(0.25)
                if os.path.getsize(file) > first:
                    break
            else:
                red.append(f"{os.path.basename(file)} does not grow ({first} bytes)")
        if valid:
            out = subprocess.run(["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", file], capture_output=True, text=True).stdout.strip()
            if not out or float(out) <= 0:
                red.append(f"{os.path.basename(file)} is no video of a length above zero (duration {out!r})")
        return red

    def front(self):
        return (self.S.call("construct", "cube.list") or {}).get("front", 0)

    def output_of(self, name=None):
        """The screen that a step or an assert names: `screen` (the output of the take), `mc` or `tiling` (the screens of those looks), else the front face."""
        if name == "screen":
            return self.screen
        if name in OUTPUTS:
            return getattr(self.services, OUTPUTS[name])
        return self.face_output()

    def face_output(self):
        """The output of the front face of the cube: the cube's outputs follow those of the panes opened before it."""
        cube = self.S.call("construct", "cube.list") or {}
        faces = cube.get("faces") or []
        front = cube.get("front", 0)
        return faces[front]["output"] if front < len(faces) else FACE_OUTPUT.format(front + 1)

    def pane_output(self, manager, seconds=20.0):
        """The virtual output of the pane of a window manager, once the voice has opened it."""
        end = time.time() + seconds
        while time.time() < end:
            for pane in (self.S.call("construct", "construct.list") or {}).get("panes") or []:
                if pane.get("manager") == manager and pane.get("output"):
                    return pane["output"]
            time.sleep(0.25)
        raise RuntimeError(f"no pane of {manager} in the space")

    def pane_rect(self, name):
        """The box on the screen of a pane: a window manager by its client name (mc, tiling), else a window by its app id."""
        sid = None if name in ("mc", "tiling", "xp") else self.surface(name)
        rect = self.S.rect(f"id:construct-manager-{name}" if sid is None else f"id:construct-pane-{sid}", self.screen)
        if not rect:
            raise RuntimeError(f"no pane {name} on the screen")
        return rect

    def free_seat(self):
        """The middle of the free card of the cylinder that shows widest on the screen, where the person drops a pane."""
        ring = self.S.call("construct", "construct.list")["cylinders"][0]
        cards = [self.S.rect(f"id:construct-cylinder-{ring['name']}-{i}", self.screen) for i, pane in enumerate(ring["seats"]) if pane is None]
        width = float(os.environ.get("DEMO_SIZE", "1280x720").split("x")[0])
        shown = [r for r in cards if r and 0 < r[0] + r[2] / 2 < width]
        if not shown:
            raise RuntimeError(f"no free card of the cylinder on the screen: {ring}")
        x, y, w, h = max(shown, key=lambda r: r[2])
        return x + w / 2, y + h / 2

    def fill(self, text):
        return text.replace("{face}", self.face_output())

    def surface(self, app_id, snap=None):
        nodes = snap.nodes if snap is not None else self.S.query("kind:surface")
        return next((n["id"] for n in nodes if (n.get("surface") or {}).get("app_id") == app_id), None)

    def menu_rows(self, snap):
        return {str((n.get("meta") or {}).get("text")) for n in snap.nodes if str(n.get("id")).startswith("xp-item-")}

    def card_box(self, node, wait=None):
        """The box of the node of a card or toast on the screen, `[0, 0, 0, 0]` when it has none. A card is a client of its own: its
        notice is in the state of chora-notify before its node has a box (a loaded host maps it late, sh-90), so the box is waited
        for, up to `wait` seconds (CARD_WAIT), by the node's own state and not by a sleep of fixed length."""
        end = time.time() + (CARD_WAIT if wait is None else wait)
        while True:
            found = [n for n in self.S.query(f"id:{node}") if n.get("visible", True)]
            rect = ((found[0].get("rects") or {}).get(self.screen) or [0, 0, 0, 0]) if found else [0, 0, 0, 0]
            if rect[2] > 0 and rect[3] > 0 or time.time() >= end:
                return rect
            time.sleep(0.1)

    def capture(self, name, colours, differs_from, output=None, luma=None, xheight=None, ink=None):
        from PIL import Image, ImageChops, ImageStat

        path = os.path.join(self.out, f"playbook-{name}.png")
        if ink:
            self.card_box(ink["node"])
        self.S.capture(path, getattr(self.services, OUTPUT_OF[output]) if output else self.screen)
        image = Image.open(path).convert("RGB")
        self.pngs[name] = image
        red = []
        if luma:
            mean = ImageStat.Stat(image.convert("L")).mean[0]
            if "min" in luma and mean < luma["min"]:
                red.append(f"capture {name} has a mean luma of {mean:.0f}, expected at least {luma['min']}: too dark")
            if "max" in luma and mean > luma["max"]:
                red.append(f"capture {name} has a mean luma of {mean:.0f}, expected at most {luma['max']}: not dark")
        if xheight:
            box = xheight.get("box") or self.window_box(xheight["window"], image.size, output)
            px = x_height(image, box, light=xheight.get("light", False))
            if px < xheight["min"]:
                red.append(f"capture {name} has body text with an x-height of {px} px, expected at least {xheight['min']}: it does not read on a 720p take")
        if ink:
            red += ink_red(image, self.card_box(ink["node"], 0), ink, ink["node"])
        small = image.resize((320, 180))
        bins = len({(r >> 3, g >> 3, b >> 3) for _, (r, g, b) in small.getcolors(maxcolors=320 * 180)})
        if bins < colours:
            red.append(f"capture {name} has {bins} colours, expected at least {colours}: a flat screen")
        if differs_from:
            other = self.pngs.get(differs_from)
            if other is None:
                red.append(f"no capture {differs_from} to compare {name} with")
            else:
                diff = ImageChops.difference(image, other.resize(image.size)).convert("L").point(lambda v: 255 if v > 24 else 0)
                share = 1 - diff.histogram()[0] / (image.size[0] * image.size[1])
                if share < 0.01:
                    red.append(f"capture {name} differs from {differs_from} in {share:.4f} of its pixels, expected 1 percent")
        return red

    def window_box(self, window, size, output, inset=0.02):
        """The rectangle of a window of the output as fractions of a capture of `size`, a little inside."""
        sid = self.surface(window)
        out = getattr(self.services, OUTPUT_OF[output]) if output else self.screen
        rect = next((n["rects"][out] for n in self.S.query(f"id:{sid}") if (n.get("rects") or {}).get(out)), None)
        if not rect:
            raise RuntimeError(f"no window {window} on {out}")
        x, y, w, h = rect
        return [(x + w * inset) / size[0], (y + h * inset) / size[1], (x + w * (1 - inset)) / size[0], (y + h * (1 - inset)) / size[1]]

    def centre(self, selector, output=None):
        self.t.flush("aim")
        selector = self.fill(selector)
        if "*" in selector:
            selector = self.named(selector, output) or selector
        c = self.S.centre(selector if ":" in selector else f"id:{selector}", output)
        if c is None:
            raise RuntimeError(f"no node {selector} on {output}")
        return c

    def named(self, pattern, output=None):
        """The id of the node on the output that the pattern names: mc draws a margin column anew under another number."""
        shows = (n for n in self.S.query("*") if n.get("visible", True) and (n.get("rects") or {}).get(output or self.screen))
        return next((n["id"] for n in shows if fnmatch.fnmatchcase(str(n["id"]), pattern)), None)

    def item(self, text):
        """The centre of the menu row with the text, on the output of the front face."""
        self.t.flush("item")
        out = self.face_output()
        for n in range(0, 60):
            q = self.S.query(f"id:xp-item-{n}")
            if q and (q[0].get("meta") or {}).get("text") == text:
                r = (q[0].get("rects") or {}).get(out)
                if r:
                    return r[0] + r[2] / 2, r[1] + r[3] / 2
        raise RuntimeError(f"no menu item {text}")

    def emit(self, event, data):
        """An event of the fake voice agent (tests/fake-voice.py), which starts with the first one; it answers the
        questions that it emits to the keys Alt+y and Alt+n."""
        if self.voice is None:
            self.services.drop_voice()
            fifo = f"{self.L.dir}/voice.in"
            os.mkfifo(fifo)
            env = dict(self.L.env, FAKE_VOICE_KEYS="1")
            self.voice = subprocess.Popen(
                ["python3", "-I", f"{ROOT}/tests/fake-voice.py", f"{self.L.dir}/claims"],
                env=env, stdin=os.open(fifo, os.O_RDWR), stdout=subprocess.DEVNULL, stderr=subprocess.STDOUT, start_new_session=True,
            )
            self.started.append(self.voice.pid)
            self.fifo = os.open(fifo, os.O_RDWR)
            self.t.wait(1.0)
        os.write(self.fifo, f"{event} {json.dumps(data)}\n".encode())

    def sample(self, sid, frames):
        """One reading of the pull-out of the window `sid` after a chunk of `frames` frames (a chunk records one more): (seconds of
        the scene since the press, the pane rect on the screen, the opacity of the XP frame or None when it is gone, the opacity of the
        pane or None)."""
        self.scene_t += (frames + 1) / FPS
        def one(selector):
            for n in self.S.query(selector):
                return n
            return None

        pane, frame = one(f"id:construct-pane-{sid}"), one(f"id:{getattr(self, 'frame_node', None) or f'xp-win-{sid}'}")
        rect = ((pane or {}).get("rects") or {}).get(self.screen)
        row = round(self.scene_t, 3), rect, None if frame is None else frame.get("opacity", 1.0), None if pane is None else pane.get("opacity", 1.0)
        if os.environ.get("PULL_DEBUG"):
            print("visible", None if pane is None else pane.get("visible"), file=sys.stderr)
        if os.environ.get("PULL_DEBUG"):
            print("pull", row, file=sys.stderr)
        if os.environ.get("CHORA_TRACE"):
            extra = {}
            for tag in ("construct-manager-mc",):
                node = one(f"id:{tag}")
                if node is not None:
                    extra[tag] = ((node.get("rects") or {}).get(self.screen), node.get("opacity", 1.0), node.get("visible"))
            sig = self.scene_signature()
            if self.last_sig is not None:
                moved = [s for s in sig if s not in self.last_sig]
                if moved:
                    print("moved", self.scene_t, moved, file=sys.stderr)
            self.last_sig = sig
            print("trace", self.scene_t, extra, file=sys.stderr)
            row = (*row, extra)
        return row

    def sampled_wait(self, sid, seconds, step=0.1):
        """`seconds` of the scene in steps of `step`, the pull-out read after each (the take of a pull is a motion that the
        scene shows at 30 frames a second, so the reading is at the time of the scene)."""
        for _ in range(max(1, round(seconds / step))):
            self.t.wait(step)
            frames = self.t.frame
            self.t.flush("pull")
            self.trace.append(self.sample(sid, frames))

    def sampled_move(self, sid, x, y, seconds, step=0.1, output=None):
        """`Quick.move` in pieces of `step` seconds, the pull-out read after each piece."""
        from tour import SMOOTH, MOVE

        t = self.t
        n = max(1, round(seconds * FPS * MOVE))
        x0, y0 = t.px, t.py
        per = max(1, round(step * FPS * MOVE))
        for start in range(0, n, per):
            size = min(per, n - start)
            for j in range(1, size + 1):
                k = SMOOTH((start + j) / n)
                move = t._pm(x0 + (x - x0) * k, y0 + (y - y0) * k)
                if output:
                    move["pointer_move"]["output"] = output
                t.cue_at(j, "input.inject", {"events": [move]})
            t.frame += size
            self.t.flush("pull")
            self.trace.append(self.sample(sid, size))
        t.px, t.py = float(x), float(y)

    def drag_edge(self, window):
        """xp in use (do-2, owner call 12-08): the title bar dragged out over the edge of the face stays in xp, and goes back to
        where it was; nothing leaves xp in use."""
        t = self.t
        sid = self.surface(window)
        x, y = self.centre(f"id:xp-title-{sid}", self.face_output())
        t.reach(x, y, hesitate=False)
        self.press()
        t.move(1240, 300, 1.2)
        t.inject([{"pointer_move": {"position": [8, 300], "output": self.edge}}])
        t.px, t.py = 8.0, 300.0
        seen = self.edge_seen.setdefault(window, [])
        for _ in range(3):
            t.wait(0.1)
            t.flush("aim")
            node = (self.S.query(f"id:{sid}") or [{}])[0]
            seen.append({"face": self.face_output(), **(node.get("rects") or {})})
        t.inject([{"pointer_move": {"position": [1240, 300], "output": self.screen}}])
        t.px, t.py = 1240.0, 300.0
        t.move(x, y, 1.0)
        self.release()

    def uncovered(self, plane):
        """A point of the floating plane `plane` that no other floating plane covers (the drag takes the plane under the pointer)."""
        self.t.flush("aim")
        mine = self.S.rect(f"id:{plane}", self.screen)
        if mine is None:
            raise RuntimeError(f"no node {plane} on {self.screen}")
        prefix = plane.rsplit("-", 1)[0]
        others = [(n.get("rects") or {}).get(self.screen) for n in self.S.query(f"id:{prefix}-*") if n["id"] != plane]
        others = [box for box in others if box]
        for fy in (0.5, 0.3, 0.7, 0.15, 0.85):
            for fx in (0.5, 0.3, 0.7, 0.15, 0.85):
                x, y = mine[0] + mine[2] * fx, mine[1] + mine[3] * fy
                if not any(b[0] <= x <= b[0] + b[2] and b[1] <= y <= b[1] + b[3] for b in others):
                    return x, y
        return mine[0] + mine[2] / 2, mine[1] + mine[3] / 2

    def bare_point(self, near):
        """The point of the screen nearest `near` that no pane, manager pane or face of the cube covers (the drop of a pull
        lands in the space, not on the pane of mc that stands there: a window dropped on a manager pane joins it)."""
        self.t.flush("aim")
        boxes = []
        for n in self.S.query("*"):
            nid = str(n.get("id") or "")
            if nid.startswith(("construct-pane-", "construct-manager-", "construct-cube-face-")) and n.get("visible", True):
                box = (n.get("rects") or {}).get(self.screen)
                if box:
                    boxes.append(box)
        pad = 40
        best = None
        for gy in range(120, 640, 20):
            for gx in range(60, 1220, 20):
                if any(b[0] - pad <= gx <= b[0] + b[2] + pad and b[1] - pad <= gy <= b[1] + b[3] + pad for b in boxes):
                    continue
                d = (gx - near[0]) ** 2 + (gy - near[1]) ** 2
                if best is None or d < best[0]:
                    best = (d, gx, gy)
        if os.environ.get("PULL_DEBUG"):
            print("bare", best, boxes, file=sys.stderr)
        return (best[1], best[2]) if best else near

    def pull_standing_back(self, window, onto=None):
        """Stood back from the cube (do-2, owner call 12-08): the person flew out to the cube, then drags the window from its
        face to the construct; the plane of the window takes the drag. It goes to a bare point of the space, or `onto` a free card of the
        cylinder."""
        t = self.t
        sid = self.surface(window)
        plane = f"construct-cube-float-{self.front()}-{sid}"
        x, y = self.uncovered(plane)
        drop = self.free_seat() if onto == "cylinder" else self.bare_point((260, 340))
        t.reach(x, y, hesitate=False)
        self.frame_node = plane
        self.press()
        self.trace = []
        self.scene_t = 0.0
        if onto is None:
            self.sampled_move(sid, 640, 420, 0.8)
            self.sampled_wait(sid, 0.3)
        self.sampled_move(sid, drop[0], drop[1], 1.2)
        self.release()
        self.frame_node = None

    def press(self):
        self.t.inject([{"button": {"button": 272, "state": "pressed", "hold": True}}])
        self.t.wait(0.3)

    def release(self):
        self.t.inject([{"button": {"button": 272, "state": "released"}}])
        self.t.wait(1.0)

    def keep_frames(self, frames_dir, count):
        """The thumbnails of the frames from the call of a burn on (dm-26): what the video shows of it, read by `burn: {film: true}`.
        `run_segment` has counted this stretch already, so its frame k is the take's frame `recorded - count + k`."""
        if not self.burn:
            return
        from PIL import Image
        import numpy as np

        first = self.recorded - count
        for k in range(1, count + 1):
            if first + k >= self.burn["frame"]:
                with Image.open(os.path.join(frames_dir, f"frame-{k:05d}.png")) as image:
                    self.thumbs[first + k] = np.asarray(image.convert("L").resize((96, 54), Image.BOX))

    def counted(self, run_segment):
        """`run_segment` of the tour that adds the frames it records to `recorded`, which `--check` (it records no chunk) keeps too."""

        def run(label=""):
            if self.t.frame > 0:
                self.recorded += self.t.frame + 1
            run_segment(label)

        return run

    def panes_off_screen(self):
        """The panes of the space that do not show whole on the screen of the take: not their mirror images, not the hidden
        ones, not a face of the cube that faces away (`visible: false`)."""
        width, height = (int(v) for v in os.environ.get("DEMO_SIZE", "1280x720").split("x"))
        off = []
        for n in self.S.query("*"):
            nid = str(n.get("id", ""))
            if not is_pane(n) or n.get("opacity", 1.0) <= 0 or n.get("visible") is False:
                continue
            rect = (n.get("rects") or {}).get(self.screen)
            inside = rect and rect[0] >= 0 and rect[1] >= 0 and rect[0] + rect[2] <= width and rect[1] + rect[3] <= height
            if not inside:
                off.append(nid)
        return off

    def missing(self, wanted):
        """What of the state `wanted` of a wait is not there yet, as words, or None: `faces: N` is a cube with its window
        manager up on N faces, `window: APP` a window of the program that shows its picture, `node: ID` a node on the screen,
        `text: {owner: LOOK, has: TEXT}` a text of the look on the screen."""
        if "faces" in wanted:
            faces = (self.S.call("construct", "cube.list") or {}).get("faces") or []
            up = sum(1 for f in faces if f.get("health") == "up")
            if up != wanted["faces"]:
                return f"{up} of {wanted['faces']} faces are up"
        if "window" in wanted:
            shown = [n for n in self.S.query("kind:surface") if (n.get("surface") or {}).get("app_id") == wanted["window"]]
            if not any(any((n["surface"].get("size")) or []) for n in shown):
                return f"the window {wanted['window']} shows no picture"
        if "node" in wanted and not any(n.get("visible", True) and n.get("rects") for n in self.S.query(f"id:{wanted['node']}")):
            return f"no node {wanted['node']} on the screen"
        if "text" in wanted:
            nodes = self.S.query(f"owner:{wanted['text']['owner']}")
            if not any(wanted["text"]["has"] in str(n.get("text") or "") and n.get("visible", True) and n.get("rects") for n in nodes):
                return f"no text of {wanted['text']['owner']} says {wanted['text']['has']!r}"
        return None

    def click_the_card(self):
        """The click on a button of the question: a card that has just come takes none (`GUARD` of chora_kit::ask), so the
        person clicks again while it still asks."""
        end = time.monotonic() + PATIENCE
        while True:
            self.t.click()
            self.t.flush("answer")
            if "hud-card" not in (self.S.call("assistant", "state.get") or {}).get("shown", []):
                return
            if time.monotonic() >= end:
                raise RuntimeError("the question stays after the click on its button")
            time.sleep(0.25)

    def wait_until(self, what, limit, wanted=None):
        """The take runs on in tenths of a second until the scene reaches the state `what`: `flying` is the first reading
        that differs from the one before the motion, `still` two readings that hold once the state `wanted` (`missing`)
        is there: a scene that has not begun to move is still too. Red after `limit` seconds of the take; a state that a
        program brings has PATIENCE seconds of the wall clock too, since a take without pictures runs faster than programs
        start."""
        t = self.t
        walked, start, last, held, lacks = 0.0, None, None, 0, None
        patience = time.monotonic() + (PATIENCE if wanted else 0)
        while walked < limit or time.monotonic() < patience:
            if walked >= limit:
                time.sleep(0.1)
            t.wait(0.1)
            t.flush("wait")
            walked += 0.1
            lacks = self.missing(wanted or {})
            if lacks:
                continue
            sig = self.scene_signature()
            if what == "flying":
                if start is None:
                    start = sig
                elif sig != start:
                    return
            else:
                held = held + 1 if sig == last else 0
                last = sig
                if held >= 2:
                    return
        raise RuntimeError(f"the scene never reached {what} within {limit:.1f} s of the take" + (f": {lacks}" if lacks else ""))

    def scene_signature(self):
        """What the person sees of the construct and xp scene: the rect and the opacity of every pane and face node,
        rounded to a whole pixel."""
        sig = []
        for n in self.S.query("*"):
            nid = str(n.get("id", ""))
            if not nid.startswith(PANES) and not nid.startswith("construct-cube-") and not nid.startswith("xp-"):
                continue
            rect = (n.get("rects") or {}).get(self.screen) or []
            sig.append((nid, tuple(round(v) for v in rect), n.get("opacity")))
        return tuple(sig)

    def walk_until(self, what, keys, limit):
        """The person holds the walk key until the screen shows `what`: the key goes down, the scene is read every tenth of
        a second of the take, the key comes up once nothing lacks. `all_panes`: every pane of the space whole; `shapes`: the
        front face of the cube and the cards of the cylinder that face the person whole; `ahead`: the card of the cylinder
        that is turned to the front in the middle; `card`: that card large enough to read. Red after `limit` seconds of walking."""
        lacks = {"all_panes": self.panes_off_screen, "shapes": self.shapes_off_screen, "card": self.card_too_small, "ahead": self.card_aside}[what]
        t = self.t
        t.inject([{"key": {"key": keys, "state": "pressed", "hold": True}}])
        walked, off = 0.0, lacks()
        while off and walked < limit:
            t.wait(0.1)
            t.flush("walk")
            walked += 0.1
            off = lacks()
        t.inject([{"key": {"key": keys, "state": "released"}}])
        t.frame += 1
        if off:
            raise RuntimeError(f"walked {keys} for {walked:.1f} s and still not {what}: {off}")

    def shapes_off_screen(self):
        """The front face of the cube and the three cards of the cylinder ahead that do not show whole on the screen."""
        ring = self.S.call("construct", "construct.list")["cylinders"][0]
        seats = len(ring["seats"])
        cards = [f"construct-cylinder-{ring['name']}-{(ring['front'] + k) % seats}" for k in (-1, 0, 1)]
        want = {f"construct-cube-face-{self.front()}", *cards}
        return sorted(want & set(self.panes_off_screen()))

    def front_card(self):
        """The card of the cylinder that is turned to the front, its place and the width of the screen."""
        ring = self.S.call("construct", "construct.list")["cylinders"][0]
        card = f"construct-cylinder-{ring['name']}-{ring['front']}"
        return card, self.S.rect(f"id:{card}", self.screen), float(os.environ.get("DEMO_SIZE", "1280x720").split("x")[0])

    def card_too_small(self):
        """The front card with its place while it is under `CARD_READS` of the width of the screen."""
        card, rect, width = self.front_card()
        return [] if rect and rect[2] >= CARD_READS * width else [(card, rect)]

    def card_aside(self):
        """The front card with its place while its middle is further than `CARD_AHEAD` of the width from the middle of the screen."""
        card, rect, width = self.front_card()
        return [] if rect and abs(rect[0] + rect[2] / 2 - width / 2) <= CARD_AHEAD * width else [(card, rect)]

    def burn_began(self, ms):
        """The burn that the helper started after the yes: the frame of the take where its fires began, read from the
        `progress` of a fire as the core has it (the helper calls the tool on its own time, not on a cue of the take)."""
        t = self.t
        t.flush("burning")
        for _ in range(40):
            fires = ((self.effects_state() or {}).get("fired") or {}).get("fires") or []
            nodes = self.S.query(f"id:{fires[0]}") if fires else []
            progress = (nodes[0].get("uniforms") or {}).get("progress") if nodes else None
            if isinstance(progress, (int, float)):
                back = round(float(progress) * ms / 1000 * FPS)
                self.marks["burn"] = t.chapter_frames + t.frame - back
                self.burn = {"frame": self.recorded + t.frame - back, "ms": ms}
                return
            time.sleep(0.25)
        raise RuntimeError(f"the helper started no burn after the yes: {self.last_words('voice', 'effects')}")

    def last_words(self, *names):
        """The last lines of the logs of services of the take, for the message of a step that waited for them in vain."""
        said = []
        for name in names:
            path = pathlib.Path(self.L.dir, "services", f"{name}.log")
            lines = path.read_text(encoding="utf-8", errors="replace").splitlines()[-12:] if path.exists() else ["no log"]
            said.append(f"{name}: " + " | ".join(lines))
        return "\n".join(said)

    def effects_state(self):
        """What chora-effects holds (`state.get`), or None while it does not run."""
        try:
            return self.S.call("effects", "state.get", {})
        except Exception:  # noqa: BLE001
            return None

    def preroll(self, stage):
        """Dj1-1: `before: [STEPS]` set the screen up for the first frame of the take: the steps run and BEFORE_SECONDS pass on the
        clock (the page fades to its new state), the frames of that stretch are dropped but the last, and that one opens the take."""
        steps = stage.get("before")
        if not steps:
            return
        t = self.t
        for s in steps:
            self.step(s)
        t.wait(BEFORE_SECONDS)
        t.cuts.append((1, t.frame))
        t.flush("before")

    def start_red(self, stage):
        """Dj1-1: what the stage says of the screen at its first frame (`start`, the asserts of the vocabulary), judged on the
        scene as it stands before the first frame of the stage records: the take must open on the state that the beat starts from."""
        if not stage.get("start"):
            return []
        self.t.flush("start")
        try:
            before = self.t.checker.snapshot()
        except Exception as err:  # noqa: BLE001
            return [f"the start of the stage could not be read: {err}"]
        return expect_of(stage["start"], self).verify(before)

    def begin_stage(self, stage):
        """A stage with `mark: KEY` notes the first frame of its chunk in `marks` (a flight between two views of the space, or a
        crossfade of one look, which the video checks find again)."""
        if stage.get("mark"):
            self.marks[stage["mark"]] = self.t.chapter_frames + self.t.frame

    def step(self, s):
        """One step of a stage, as cues of the tour. `answer` takes a bare yes of the YAML file (it reads true) for yes; `say`
        flushes the cues before it (a window.show) so that the voice hears the person after they acted."""
        t, do = self.t, s["do"]
        if s.get("closing"):
            self.closing.append({"text": s["closing"], "frame": t.chapter_frames + t.frame, "at": self.recorded + t.frame})
        if do == "key":
            t.key(s["keys"])
        elif do == "call":
            if s["method"] == "burn":
                self.marks["burn"] = t.chapter_frames + t.frame
                self.burn = {"frame": self.recorded + t.frame, "ms": (s.get("params") or {}).get("duration_ms", 1800)}
            t.call(s["client"], s["method"], in_repo(s.get("params") or {}))
            if s["method"] == "notify.show":
                self.await_notice(s["params"]["summary"])
        elif do == "click" and s.get("pane"):
            t.flush("pane")
            rect = self.pane_rect(s["pane"])
            t.reach(rect[0] + rect[2] / 2, rect[1] + rect[3] / 2)
            t.click()
        elif do == "drag":
            t.flush("drag")
            start, mods = s.get("from"), ()
            if not start:
                rect, mods = self.pane_rect(s["pane"]), ("Super_L",)
                start = rect[0] + rect[2] / 2, rect[1] + rect[3] * 0.4
            t.drag(*map(float, start), float(s["x"]), float(s["y"]), seconds=float(s.get("seconds", 1.0)), mods=mods, hold=0.2)
        elif do == "click" and s.get("window"):
            sid = self.surface(s["window"])
            pane = self.S.rect(f"id:construct-pane-{sid}", self.screen)
            t.flush("pane")
            if not pane:
                raise RuntimeError(f"no pane of {s['window']} to click")
            t.reach(pane[0] + pane[2] / 2, pane[1] + pane[3] / 2, hesitate=False)
            t.click()
        elif do == "click":
            t.reach(*self.centre(s["node"], self.output_of(s.get("at"))))
            t.click()
            if s.get("notice"):
                t.flush("notice")
                self.await_notice(s["notice"])
        elif do == "hover":
            t.reach(*self.centre(s["node"], self.face_output()))
            t.wait(float(s.get("seconds", 1.4)))
        elif do == "menu":
            t.reach(*self.item(s["item"]))
            if s.get("mark"):
                self.marks[s["mark"]] = t.chapter_frames + t.frame
            t.click()
        elif do == "drag_edge":
            self.drag_edge(s["window"])
        elif do == "pull":
            self.pull_standing_back(s["window"], s.get("onto"))
        elif do == "drag_pull_back":
            sid = self.surface(s["window"])
            pane = self.S.rect(f"id:construct-pane-{sid}", self.screen)
            if pane is None:
                pane = self.S.rect(f"id:{sid}", self.screen)
            t.flush("back-prep")
            face = self.S.rect(f"id:construct-cube-face-{self.front()}", self.screen)
            if not pane or not face:
                raise RuntimeError(f"no pane of {s['window']} ({pane}) or no face ({face}) to drag it back to")
            t.reach(pane[0] + pane[2] / 2, pane[1] + pane[3] / 2, hesitate=False)
            self.press()
            t.move(face[0] + face[2] * 0.4, face[1] + face[3] * 0.5, 0.8)
            t.wait(0.3)
            self.release()
        elif do == "move":
            t.move(float(s["x"]), float(s["y"]), float(s.get("seconds", 1.0)))
        elif do == "walk" and s.get("until"):
            self.walk_until(s["until"], s["keys"], float(s.get("seconds", 8.0)))
        elif do == "walk":
            t.hold(s["keys"], float(s.get("seconds", 1.0)))
        elif do == "burning":
            self.burn_began(int(s["ms"]))
        elif do == "scroll":
            notches = int(s["notches"])
            for _ in range(abs(notches)):
                t.inject([{"scroll": {"dy": 15 if notches > 0 else -15}}])
                t.wait(float(s.get("seconds", 1.0)) / abs(notches))
        elif do == "type":
            t.type_quick(s["text"])
        elif do == "wait" and s.get("until"):
            self.wait_until(s["until"], float(s.get("seconds", 8.0)), s.get("for"))
        elif do == "wait":
            t.wait(float(s["seconds"]))
        elif do == "pause":
            t.flush("pause")
            time.sleep(float(s["seconds"]))
        elif do == "answer":
            self.t.flush("answer")
            s = {**s, "button": {True: "yes", False: "no"}.get(s["button"], s["button"])}
            out, rect = None, None
            for _ in range(40):
                found = self.S.query(f"id:hud-card-{s['button']}")
                for node in found:
                    for out, rect in (node.get("rects") or {}).items():
                        break
                if rect is not None:
                    break
                time.sleep(0.25)
            read = card_texts(self.S.query("*"))
            self.card_texts += read or [""]
            if rect is None:
                raise RuntimeError(f"no button hud-card-{s['button']} on the screen: {[(n.get('id'), n.get('visible'), n.get('rects')) for n in found]}, cards {[n.get('id') for n in self.S.query('id:hud-card*')]}")
            t.reach(rect[0] + rect[2] / 2, rect[1] + rect[3] / 2)
            self.click_the_card()
        elif do == "say":
            self.t.flush("say")
            self.said_now(s["text"])
            if s.get("heard"):
                self.services.hear(s["text"], s["tool"], in_repo(s.get("args") or {}))
            else:
                self.services.say(s["text"], s["tool"], in_repo(s.get("args") or {"look": s["look"]}), yes=bool(s.get("yes") or s.get(True)))
            if s.get("output"):
                look = s["args"]["manager"]
                setattr(self.services, OUTPUTS[look], self.pane_output(look))
                self.looks.append(look)
                self.judge_looks(self.looks)
        elif do == "voice":
            self.emit(s["event"], s.get("data") or {})
        elif do == "setting":
            t.flush("setting")
            self.marks[s["key"]] = t.chapter_frames + t.frame
            self.S.ctl("set", "--quiet", s["key"], json.dumps(s["value"]))
            t.cue("events.emit", {"event": "setting.changed", "data": {"key": s["key"], "value": s["value"]}})
        elif do == "show":
            t.flush("show")
            self.S.call("construct", "window.show", {"name": s["window"]})
            time.sleep(float(s.get("seconds", 1.2)))
            if s.get("back"):
                self.S.call("construct", "view.step_back", {})
                time.sleep(float(s["back"]))
        elif do == "give":
            t.flush("give")
            sid = self.surface(s["window"])
            owner = next((n.get("owner") for n in self.S.query(f"id:{sid}")), None) if sid else None
            if not owner:
                raise RuntimeError(f"no window {s['window']} to give to {s['look']}")
            t.call(owner, "window.give", {"surface": sid, "to": s["look"]})
        elif do == "focus":
            t.flush("focus")
            sid = self.surface(s["window"])
            if not sid:
                raise RuntimeError(f"no window {s['window']} to focus")
            t.call(s["look"], "focus", {"surface": sid})
        elif do == "edit":
            t.flush("edit")
            self.edit_typed(s)
        elif do == "config":
            t.flush("config")
            self.edit_config(s)
        elif do == "windows":
            t.flush("windows")
            faces = [f["output"] for f in (self.S.call("construct", "cube.list") or {}).get("faces") or []]
            outputs = [faces[k] if k is not None else "-" for k in s["faces"]]
            subprocess.run([f"{ROOT}/demo/cube-windows.sh", self.L.env["XDG_CONFIG_HOME"], *outputs], env=self.L.env, check=True, timeout=120)
            if "xp" not in self.looks:
                self.looks.append("xp")
                self.judge_looks(self.looks)
        else:
            raise ValueError(f"no step {do}")

    def config_file(self, look):
        """The path of the plain-text config of a look and its text (the printed defaults, with their comments, when it has none yet)."""
        from launch import BIN

        path = os.path.join(self.services.dir, "chora", f"chora-{look}.yaml")
        if not os.path.exists(path):
            text = subprocess.run([f"{BIN}/chora-{look}", "--print-config"], capture_output=True, text=True, check=True).stdout
            with open(path, "w", encoding="utf-8") as f:
                f.write(text)
        with open(path, encoding="utf-8") as f:
            return path, f.read()

    def edit_typed(self, s):
        """dm-24: the config is edited by hand, as a person does: the editor window gets the focus, opens the file (`:e PATH`, one paste) and takes the
        keys of `edit_plan` for the lines of `set`; `:w` writes the file, which the step then reads back. The look does not reload here (`config` does)."""
        t = self.t
        path, text = self.config_file(s["look"])
        plan = edit_plan(text, s["set"])
        sid = self.surface(s["window"])
        if not sid:
            raise RuntimeError(f"no window {s['window']} to edit in")
        t.call(s["look"], "focus", {"surface": sid})
        t.wait(0.4)
        t.inject([{"text": {"text": f":e {path}"}}])
        t.key("Return")
        t.wait(0.8)
        for kind, keys in plan + [("type", ":w\r")]:
            if kind == "key":
                t.key(keys)
                t.wait(0.07)
            else:
                t.type_quick(keys.replace("\r", "\n"))
                t.wait(0.15)
        t.wait(0.4)
        t.flush("written")
        with open(path, encoding="utf-8") as f:
            written = f.read()
        for key, value in s["set"].items():
            wanted = "{" + ", ".join(f"{n}: '{c}'" for n, c in value.items()) + "}" if key == "palette" else str(value)
            if f"{key}: {wanted}\n" not in written:
                raise RuntimeError(f"the editor did not write {key}: {wanted} into {path}")

    def edit_config(self, s):
        """A plain-text config of a look, saved by hand: the file of the look gets the lines of `set` (a key and its text, or `palette:` with a mapping
        of colours; without `set` the file is as it is) and the person presses the reload key of the look (MOD+Ctrl+r)."""
        import re

        look = s["look"]
        path, text = self.config_file(look)
        for key, value in (s.get("set") or {}).items():
            if key == "palette":
                block = "".join(f"\n    {name}: '{color}'" for name, color in value.items())
                text, n = re.subn(r"^(\s*)palette: \{\}$", lambda m: f"{m.group(1)}palette:{block}", text, count=1, flags=re.M)
            else:
                text, n = re.subn(rf"^(\s*){re.escape(key)}: .*$", lambda m: f"{m.group(1)}{key}: {value}", text, count=1, flags=re.M)
            if n != 1:
                raise RuntimeError(f"the config of {look} has no line {key}")
        if s.get("set"):
            with open(path, "w", encoding="utf-8") as f:
                f.write(text)
        before = self.reshape_state()
        self.t.key("Super+Ctrl+r")
        self.border_fade = self.watch_reshape(before)

    def reshape_state(self):
        """What the tiling desktop shows now of its gaps and borders: the size of each clip (`sizes`), the colour of each inactive ring (`rings`) and the
        start colour of each focus gradient (`accents`), by node id."""

        def uniforms(n):
            return n.get("uniforms") or (n.get("props") or {}).get("uniforms") or n.get("props") or {}

        sizes, rings, accents = {}, {}, {}
        for n in self.S.query("owner:tiling"):
            name = str(n.get("id", ""))
            if name.startswith("tc-"):
                sizes[name] = tuple(round(v, 1) for v in (n.get("size") or (n.get("props") or {}).get("size") or ()))
            elif name.startswith("tb-") and uniforms(n).get("from"):
                rings[name] = hex_of(uniforms(n)["from"])
            elif name.startswith("tg-") and uniforms(n).get("from"):
                accents[name] = hex_of(uniforms(n)["from"])
        return {"sizes": sizes, "rings": rings, "accents": accents}

    def watch_reshape(self, before):
        """dm-24: whether the gaps and the inactive borders change on their way at a reload, and not at once. The scene runs only while a chunk records, so
        the reload is recorded in chunks of one frame until the gaps and the colours stand still again, and the state is read after each (`faded`). The
        layout waits for the clients to commit their new sizes, so the first ones may show no change. The accents of the focus border at the end are kept
        in `accents`."""
        t = self.t
        seen = [before]
        still = 0
        for _ in range(200):
            t.wait(1 / FPS)
            t.flush("reload")
            seen.append(self.reshape_state())
            moved = any(seen[-1][kind] != before[kind] for kind in ("sizes", "rings"))
            still = still + 1 if moved and seen[-1] == seen[-2] else 0
            if still == 5:
                break
        t.wait(1.0)
        t.flush("late")
        late = self.reshape_state()
        self.accents = list(late["accents"].values())
        if os.environ.get("WATCH_DEBUG"):
            print(f"watch seen {seen} late {late}", file=sys.stderr)
        return faded(before, seen, late)

    def said_now(self, text):
        """A sentence that the person says from this frame on: the recording shows it as a line of its own."""
        self.said.append({"text": text, "frame": self.t.chapter_frames + self.t.frame})

    def beat(self, beat, results):
        """Runs the stages of one beat, one act each; the result of the beat is the worst of them. `frames` of the
        beat (its first and its last frame in the video) give the time of its caption."""
        from tour import Tour  # noqa: F401

        t = self.t
        stages = []
        looks = [u for u in self.services.need(beat.get("uses")) if u in OUTPUTS and hasattr(self.services, OUTPUTS[u])]
        if looks:
            self.looks += looks
            self.judge_looks(self.looks)
        beat["frames"] = [t.chapter_frames + t.frame, None]
        for n, stage in enumerate(beat["stages"], 1):
            self.begin_stage(stage)
            steps = stage.get("steps") or []
            self.preroll(stage)
            starts = self.start_red(stage)
            kind = {"key": "key", "click": "pointer", "hover": "pointer", "menu": "pointer", "pull": "pointer", "drag_pull_back": "pointer", "type": "keys", "voice": "look"}.get(steps[0]["do"] if steps else "", "look")
            row = t.act(kind, stage["name"], beat["caption"]["line"], scene=f"b{beat['id']}s{n}", settle=0.8, lead=0.2, expect=with_start(expect_of(stage["assert"], self), starts), known=stage.get("known"), opens=stage.get("opens") or (), disconnects=stage.get("disconnects") or (), closes=stage.get("closes") or ())
            for s in steps:
                self.step(s)
            t.done()
            t.flush("stage")
            stages.append((n, stage["name"], row))
        beat["frames"][1] = t.chapter_frames
        return stages


def run_cells(beat, run):
    """The stages of a beat of cells: one result row each, the red lines of its script."""
    return [(n, stage["name"], {"status": "green" if not red else "RED", "red": red}) for n, stage in enumerate(beat["stages"], 1) for red in [run_cell(stage, run)]]


def run_beats(doc, take, only, run=subprocess.run):
    results = []
    for beat in doc["beats"]:
        base = {"beat": beat["id"], "name": beat["name"], "pending": beat.get("pending"), "needs": beat.get("needs"), "caption": beat["caption"], "stages": []}
        if only and beat["id"] not in only:
            continue
        if beat.get("pending"):
            results.append({**base, "status": PENDING, "red": []})
            continue
        try:
            stages = run_cells(beat, run) if "cell" in beat["stages"][0] else take.beat(beat, results)
        except Exception as err:  # noqa: BLE001
            print(f"beat {beat['id']}: BROKE\n{traceback.format_exc()}", flush=True)
            results.append({**base, "status": FAIL, "red": [f"broke: {type(err).__name__}: {err}"]})
            break
        done = [{"stage": n, "name": name, "status": verdict(row), "red": row.get("red") or [], "known": row.get("known")} for n, name, row in stages]
        results.append({**base, "status": FAIL if any(s["status"] == FAIL for s in done) else PASS, "red": [], "stages": done, "frames": beat.get("frames")})
    return results


def caption_spans(results, fps):
    """The caption of each beat with the seconds of the video that the beat fills (`frames` of the take)."""
    return [{"beat": r["beat"], **r["caption"], "start": r["frames"][0] / fps, "end": r["frames"][1] / fps} for r in results if r.get("frames") and r["frames"][1] is not None]


def caption_filter(spans, said, work, closing=(), length=None):
    """The ffmpeg filter that draws the captions of the playbook on the video: the title and the line of a beat for
    its first CAPTION_SECONDS at the lower left, a sentence the person says for SAID_SECONDS, or until the next one, at the right of the title. The
    texts go through files (`textfile`), so no character of a caption needs escaping."""
    font = font_file()
    parts = []

    def text(name, value):
        path = os.path.join(work, f"{name}.txt")
        with open(path, "w", encoding="utf-8") as f:
            f.write(value)
        return path.replace("\\", "/").replace(":", "\\:")

    def fade(a, b):
        return f"if(lt(t,{a + 0.4:.3f}),(t-{a:.3f})/0.4,if(gt(t,{b - 0.4:.3f}),({b:.3f}-t)/0.4,1))"

    for n, s in enumerate(spans):
        a, b = s["start"], min(s["end"], s["start"] + CAPTION_SECONDS)
        on = f"enable='between(t,{a:.3f},{b:.3f})'"
        common = f"fontfile={font}:fontcolor=white:alpha='{fade(a, b)}':box=1:boxcolor=0x1a1b26@0.82:{on}"
        parts.append(f"drawtext=textfile={text(f'title-{n}', s['title'])}:{common}:fontsize=34:boxborderw=14|18:x=48:y=h-226")
        parts.append(f"drawtext=textfile={text(f'line-{n}', s['line'])}:{common}:fontsize=22:boxborderw=10|18:x=48:y=h-166")
    for n, s in enumerate(said):
        a, b = s["start"], min([s["start"] + SAID_SECONDS] + [later["start"] for later in said[n + 1 :]])
        parts.append(f"drawtext=textfile={text(f'said-{n}', chr(8220) + s['text'] + chr(8221))}:fontfile={font}:fontcolor=white:fontsize=30:box=1:boxcolor=0x000000@0.6:boxborderw=12|20:x=w-text_w-48:y=h-226:alpha='{fade(a, b)}':enable='between(t,{a:.3f},{b:.3f})'")
    for n, c in enumerate(closing):
        a, b = c["start"], length if length is not None else c["start"] + 4.0
        parts.append(f"drawtext=textfile={text(f'closing-{n}', c['text'])}:fontfile={font}:fontcolor=white:fontsize=56:box=1:boxcolor=0x000000@0.55:boxborderw=18|30:x=(w-text_w)/2:y=(h-text_h)/2:alpha='{fade(a, b + 0.4)}':enable='between(t,{a:.3f},{b:.3f})'")
    if length is not None and closing:
        parts.insert(0, f"fade=t=out:st={closing[0]['start']:.3f}:d={CLOSING_CLEAR_FADE}")
        parts.append(f"fade=t=out:st={length - CLOSING_FADE:.3f}:d={CLOSING_FADE}")
    return ",".join(parts)


def font_file():
    """The sans font of the captions: Inter if the machine has it, else DejaVu Sans."""
    for pattern in ("Inter:style=SemiBold", "DejaVu Sans:style=Bold"):
        done = subprocess.run(["fc-match", "-f", "%{file}", pattern], capture_output=True, text=True)
        if done.returncode == 0 and done.stdout.strip():
            return done.stdout.strip().replace(":", "\\:")
    return "DejaVuSans.ttf"


POP_LIMIT = 50.0
POP_LIMITS = {3: 30.0, 4: 30.0, 6: 30.0}
FLASH_SECONDS = 0.4
FLASH_LIMIT = 40.0


def frame_steps(path):
    """The mean luma change from each frame of a video to the next, as (time, change) pairs (ffmpeg signalstats)."""
    done = subprocess.run(["ffmpeg", "-hide_banner", "-nostats", "-i", path, "-vf", "signalstats,metadata=print:key=lavfi.signalstats.YDIF:file=-", "-an", "-f", "null", "-"], capture_output=True, text=True, check=True)
    steps, at = [], None
    for line in done.stdout.splitlines():
        if "pts_time:" in line:
            at = float(line.split("pts_time:")[1].split()[0])
        elif "YDIF=" in line and at is not None:
            steps.append((at, float(line.split("YDIF=")[1])))
    return steps


POP_ALLOWED = {"notepad.open": 0.1, "control.open": 0.1}
"""The pops of the take that the check allows, from the mark of their step for those seconds (xp-65, PM decision 12-11, owner 12-08
"xp strict"): the Notepad and the Control Panel that beat 4 opens show whole in one frame, as the real XP maps a window, so chora-xp has no fade-in. The pop
check is for camera motion (dm-2, dm-9), not for a window that maps."""


def pop_red(steps, spans, beats=(3, 4, 5, 6), limit=POP_LIMIT, limits=POP_LIMITS, allowed=()):
    """Dm-2, dm-9: the pull out of a face and the fly out of a pane are motions, never a pop: no step from one frame to the next
    of a beat in `beats` changes the picture by more than its limit: 30 in the beats of the construct (3, 4, 6; dj1-3: a fly out eases in and
    peaks at about 20 a frame, where the ease-out that stepped from the first frame was 46 to 53), `limit` (50) in the others. An `allowed` span holds one frame more at each end: the mark
    counts the frames before the press, and a window can show in the frame of the press itself."""
    red = []
    slack = 1.5 / FPS
    for span in spans:
        if span["beat"] in beats:
            top = limits.get(span["beat"], limit)
            red += [
                f"beat {span['beat']}, {t:.2f} s: the picture changes by {c:.0f} in one frame, a pop"
                for t, c in steps
                if span["start"] <= t <= span["end"] and c > top and not any(lo - slack <= t <= hi + slack for lo, hi in allowed)
            ]
    return red


def flash_red(steps, spans, beats=(5,), within=FLASH_SECONDS, limit=FLASH_LIMIT):
    """Dm-11: a flash is a picture that comes and goes again within `within` seconds: two changes above `limit` in a beat of
    `beats`, each of one run of frames, that start more than 0.1 s and at most `within` apart."""
    red = []
    for span in spans:
        if span["beat"] not in beats:
            continue
        big = [t for t, c in steps if c > limit and span["start"] <= t <= span["end"]]
        starts = [t for k, t in enumerate(big) if k == 0 or t - big[k - 1] > 0.1]
        red += [f"beat {span['beat']}, {a:.2f} to {b:.2f} s: a picture flashes and goes" for a, b in zip(starts, starts[1:]) if b - a <= within]
    return red


FLAT_SHARE = 0.10
FLAT_QUIET = 0.04
FLAT_FRAMES = 2


def flat_shares(path):
    """The share of each frame of a video that is a flat light colour, as (time, share) pairs: the pixels that equal their right and
    lower neighbour within 3 levels in every channel and are lighter than 90, the top bar aside (a picture of 160 by 90 from ffmpeg)."""
    import numpy as np

    width, height = 160, 90
    done = subprocess.run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-i", path, "-vf", f"scale={width}:{height}:flags=area", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"], capture_output=True, check=True)
    frames = np.frombuffer(done.stdout, dtype=np.uint8).reshape(-1, height, width, 3).astype(int)
    shares = []
    for k, frame in enumerate(frames):
        right = np.abs(frame[:, :-1] - frame[:, 1:]).max(axis=2) <= 3
        below = np.abs(frame[:-1] - frame[1:]).max(axis=2) <= 3
        flat = right[:-1] & below[:, :-1] & (frame[:-1, :-1].mean(axis=2) > 90)
        flat[:6] = False
        shares.append((k / FPS, float(flat.mean())))
    return shares


def flat_red(shares, spans, beats=(5,), share=FLAT_SHARE, quiet=FLAT_QUIET, frames=FLAT_FRAMES):
    """Dj2-4: a tile-in never paints a flat colour: a run of at most `frames` frames of a beat in `beats` in which more than `share` of
    the picture is flat light colour, between frames in which less than `quiet` is, is the box of a tile that shows the glow or the
    shadow of its old frame (a buffer smaller than the box). Wallpaper that shows while the tiles move stays for more frames."""
    red = []
    for span in spans:
        if span["beat"] not in beats:
            continue
        inside = [(t, v) for t, v in shares if span["start"] <= t <= span["end"]]
        k = 0
        while k < len(inside):
            if inside[k][1] <= share:
                k += 1
                continue
            end = k
            while end + 1 < len(inside) and inside[end + 1][1] > share:
                end += 1
            before = inside[k - 1][1] if k else None
            after = inside[end + 1][1] if end + 1 < len(inside) else None
            if end - k + 1 <= frames and before is not None and after is not None and before < quiet and after < quiet:
                red.append(f"beat {span['beat']}, {inside[k][0]:.2f} s: a tile paints a flat colour over {inside[k][1]:.0%} of the picture for {end - k + 1} frames")
            k = end + 1
    return red


STATIC_SECONDS = 4.0
STILL = 0.0002


def frozen_stretches(path, minimum=STATIC_SECONDS):
    """The stretches of a video in which nothing moves for at least `minimum` seconds, as (start, end) pairs (ffmpeg freezedetect).
    `STILL` is the mean difference to the first picture of the stretch below which it counts as the same: a blinking text cursor is
    below it, a few letters and the pointer on its way are above."""
    done = subprocess.run(["ffmpeg", "-hide_banner", "-nostats", "-i", path, "-vf", f"freezedetect=n={STILL}:d={minimum}", "-map", "0:v", "-f", "null", "-"], capture_output=True, text=True, check=True)
    return parse_frozen(done.stderr, video_seconds(path))


def parse_frozen(log, length):
    """The (start, end) pairs of the freezedetect lines of a log; a freeze with no end lasts to the end of the video."""
    stretches, start = [], None
    for line in log.splitlines():
        if "freeze_start:" in line:
            start = float(line.rsplit(":", 1)[1])
        elif "freeze_end:" in line and start is not None:
            stretches.append((start, float(line.rsplit(":", 1)[1])))
            start = None
    if start is not None:
        stretches.append((start, length))
    return stretches


def static_red(stretches, spans, said, limit=STATIC_SECONDS):
    """Dm-5, dm-8, dm-15, dm-17: a frozen stretch is red where `limit` seconds or more of it show no caption and no line that the
    person says (a caption shows CAPTION_SECONDS from the start of its beat, a line SAID_SECONDS)."""
    covers = sorted([(s["start"], min(s["end"], s["start"] + CAPTION_SECONDS)) for s in spans] + [(s["start"], s.get("end", s["start"] + SAID_SECONDS)) for s in said])
    red = []
    for a, b in stretches:
        at = a
        for c, d in covers + [(b, b)]:
            if d <= at:
                continue
            gap = min(c, b) - at
            if gap >= limit:
                red.append(f"{at:.1f} to {at + gap:.1f} s: nothing moves for {gap:.1f} s and no caption shows")
            at = max(at, d)
        if b - at >= limit:
            red.append(f"{at:.1f} to {b:.1f} s: nothing moves for {b - at:.1f} s and no caption shows")
    return red


FADE_SECONDS = 0.5
FADE_STEP = 30.0
FADE_QUIET = 0.2
FLIGHT_STEP = 50.0
"""The step a camera flight may take in one frame: the pop limit of dm-2 and
dm-9 for a flight outside the construct beats (POP_LIMIT). A flight is camera
motion over a whole scene, not a cross-fade of a still picture, so FADE_STEP
does not fit it."""
DISSOLVE_SECONDS = 0.65


BLEND_SPAN = 6
BLEND_LOOKS = 12.0
BLEND_DARK = 30.0
BLEND_FIT = 0.15
BLEND_SIZE = (160, 90)
BLEND_ALLOWED = {"appearance.dark": 2.0}
"""The crossfade of one look that P1 allows: the dark switch (beat 6), from its mark for those seconds."""


def film_frames(path, size=BLEND_SIZE):
    """The frames of a video in grey at `size`, as float arrays."""
    import numpy

    done = subprocess.run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-i", path, "-vf", f"scale={size[0]}:{size[1]},format=gray", "-f", "rawvideo", "-"], capture_output=True, check=True)
    count = len(done.stdout) // (size[0] * size[1])
    return list(numpy.frombuffer(done.stdout[: count * size[0] * size[1]], dtype=numpy.uint8).reshape(count, size[1], size[0]).astype(numpy.float32))


def blend_red(frames, fps=FPS, allowed=(), span=BLEND_SPAN, looks=BLEND_LOOKS, dark=BLEND_DARK, fit=BLEND_FIT):
    """Dj2-1 (spec r2 P1): no frame is a double exposure of two looks. A frame `f` that is the blend `a + w (b - a)` of the
    frames `span` before and after it, with `w` well inside 0 to 1 and a residue under `fit` of the change, while that change
    is a new picture (a mean step above `looks` grey levels), neither end is dark and the later is no dimmed copy of the
    earlier (a fade to black is the ending), is two pictures at once; a cut, a flight or a turn moves the picture and fits no blend. `allowed` spans (seconds) are the
    crossfade of one look (the dark switch) and the burn."""
    import numpy

    hits = []
    for i in range(span, len(frames) - span):
        t = i / fps
        if any(lo <= t <= hi for lo, hi in allowed):
            continue
        a, b, f = frames[i - span], frames[i + span], frames[i]
        d = b - a
        change = float(numpy.abs(d).mean())
        if change < looks or a.mean() < dark or b.mean() < dark:
            continue
        dim = float((a * b).sum() / max(float((a * a).sum()), 1e-6))
        if float(numpy.abs(b - dim * a).mean()) < fit * change:
            continue
        w = float(((f - a) * d).sum() / max(float((d * d).sum()), 1e-6))
        if 0.25 < w < 0.75 and float(numpy.abs(f - a - w * d).mean()) < fit * change:
            hits.append(i)
    runs = []
    for i in hits:
        if runs and i - runs[-1][1] <= 1:
            runs[-1][1] = i
        else:
            runs.append([i, i])
    return [f"{lo / fps:.2f} to {hi / fps:.2f} s: a double exposure, two pictures blended (a dissolve between looks, P1)" for lo, hi in runs if hi > lo]


def fade_red(steps, start, minimum=FADE_SECONDS, limit=FADE_STEP, fps=FPS):
    """Dm-12: a switch of dark mode at `start` seconds is a cross-fade, never a jump: from `start` the picture changes in each
    frame for at least `minimum` seconds (every step above FADE_QUIET) and no step is above `limit` (one frame of the whole change
    steps by about 150)."""
    after = [(t, c) for t, c in steps if start - 0.05 <= t <= start + 2.0]
    red = [f"{t:.2f} s: the picture jumps by {c:.0f} in one frame after the switch" for t, c in after if c > limit]
    run, longest = 0, 0
    for _, c in after:
        run = run + 1 if c > FADE_QUIET else 0
        longest = max(longest, run)
    if longest / fps < minimum - 1e-6:
        red.append(f"{start:.1f} s: the switch changes the picture for {longest / fps:.2f} s, the fade wants {minimum} s")
    return red


def closing_cover(closing, end):
    """The (start, end) seconds that the closing captions show: from their frame to the end of the take (the fade to black)."""
    return [(c["start"], end) for c in closing]


CLEAR_LUMA = 24
CLOSING_CLEAR_FADE = 0.8
CLEAR_AFTER = 1.0


def closing_luma(path, start, end, fps=1):
    """The brightest grey level (0 to 255) of the picture outside the middle band of the closing caption, at each of `fps` frames a second
    from `start` to `end` seconds of a video, as (time, level) pairs."""
    import numpy as np

    width, height = 320, 180
    done = subprocess.run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-ss", f"{start:.3f}", "-t", f"{max(end - start, 0.1):.3f}", "-i", path, "-vf", f"fps={fps},scale={width}:{height}:flags=area,format=gray", "-f", "rawvideo", "-"], capture_output=True, check=True)
    frames = np.frombuffer(done.stdout, dtype=np.uint8).reshape(-1, height, width)
    keep = np.ones(height, dtype=bool)
    keep[int(height * 0.35):int(height * 0.65)] = False
    return [(start + k / fps, int(f[keep].max())) for k, f in enumerate(frames)]


def closing_clear_red(levels, after=CLEAR_AFTER, limit=CLEAR_LUMA, start=0.0):
    """Dj1-19: from `after` s into the closing line the take shows the line and nothing else (the top bar and the pointer have faded with the
    picture): no `levels` pair at or past `start` + `after` is brighter than `limit`."""
    return [f"{t:.1f} s: the picture shows something (grey level {level}, the limit is {limit}) over the closing line, the top bar or the pointer" for t, level in levels if t >= start + after and level > limit][:3]


def pace_red(seconds, doc):
    """A take that is shorter or longer than `take.seconds` of the playbook (3 to 4 minutes) is red."""
    low, high = (doc.get("take") or {}).get("seconds") or (180, 240)
    return [] if low <= seconds <= high else [f"the take is {seconds:.0f} s, the playbook wants {low} to {high} s"]


def video_seconds(path):
    done = subprocess.run(["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", path], capture_output=True, text=True, check=True)
    return float(done.stdout.strip())


def caption_video(path, spans, said, work, closing=()):
    """Draws the captions on the video in place; the closing caption stands in the middle until the take fades to black."""
    graph = caption_filter(spans, said, work, closing, video_seconds(path) if closing else None)
    if not graph:
        return
    tmp = path + ".captions.mp4"
    subprocess.run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-i", path, "-vf", graph, *h264("slow", 26), "-movflags", "+faststart", tmp], check=True)
    os.replace(tmp, path)


def film_gates(video, spans, said, closing, marks):
    """The gates of the record path over a finished video: every red line
    as `(kind, [lines])`, in the order the record run prints them."""
    steps = frame_steps(video)
    covers = [{"start": a, "end": b} for a, b in closing_cover(closing, video_seconds(video))]
    popped = [(marks[k], marks[k] + sec) for k, sec in POP_ALLOWED.items() if k in marks]
    found = [("static", static_red(frozen_stretches(video), spans, said + covers)), ("pop", pop_red(steps, spans, allowed=popped)), ("flash", flash_red(steps, spans)), ("flat", flat_red(flat_shares(video), spans))]
    if "appearance.dark" in marks:
        found.append(("fade", fade_red(steps, marks["appearance.dark"])))
    for key in ("tiling.in", "tiling.out"):
        if key in marks:
            found.append(("flight", [f"{key}: {m}" for m in fade_red(steps, marks[key], minimum=DISSOLVE_SECONDS, limit=FLIGHT_STEP)]))
    allowed = [(marks[k], marks[k] + s) for k, s in BLEND_ALLOWED.items() if k in marks]
    found.append(("blend", blend_red(film_frames(video), allowed=allowed + [(marks.get("burn", 1e9), 1e9)])))
    return found


def end_on_signals():
    """A take that is told to end (a timeout, a closed terminal) ends as by an error, so that `finally` stops its session and
    its services: a signal alone leaves them running."""
    for number in (signal.SIGTERM, signal.SIGHUP):
        signal.signal(number, lambda n, _: sys.exit(128 + n))


def main(argv):
    check = "--check" in argv
    gates = "--gates-only" in argv
    only, path = set(), DEFAULT_FILE
    args = [a for a in argv if a not in ("--check", "--gates-only")]
    while args:
        a = args.pop(0)
        if a == "--beats":
            only = {int(x) for x in args.pop(0).split(",")}
        elif a == "--file":
            path = args.pop(0)
        else:
            print(f"playbook.py: unknown argument {a}")
            return 2
    doc = load(path)
    errors = validate(doc)
    if errors:
        print("\n".join(f"playbook: {e}" for e in errors))
        return 2
    if check:
        os.environ["TOUR_CHECK"] = "1"
        out = tempfile.mkdtemp(prefix="playbook-check-")
    else:
        out = os.environ.get("PLAYBOOK_OUT", "/tmp/claude-0/playbook")
        os.makedirs(out, exist_ok=True)
    if gates:
        video = os.path.join(out, "playbook.mp4")
        with open(os.path.join(out, "captions.json"), encoding="utf-8") as f:
            data = json.load(f)
        spans = [{"beat": b["beat"], "start": b["start"], "end": b["end"]} for b in data["beats"]]
        found = film_gates(video, spans, data.get("said", []), data.get("closing", []), data.get("marks", {}))
        red = 0
        for kind, lines in found:
            for line in lines:
                print(f"playbook: RED {kind}: {line}")
                red += 1
        print(f"playbook: gates over {video}: {red} red lines")
        return 1 if red else 0
    take = None
    results = []
    said = []
    closing = []
    marks = {}
    end_on_signals()
    try:
        wants_session = any(not b.get("pending") and "cell" not in b["stages"][0] and (not only or b["id"] in only) for b in doc["beats"])
        if wants_session:
            take = Take(out)
        results = run_beats(doc, take, only)
        if take and not check:
            take.t.finish("playbook.mp4")
            said = [{"text": s["text"], "start": s["frame"] / FPS} for s in take.said]
            closing = [{"text": c["text"], "start": c["frame"] / FPS} for c in take.closing]
            marks = {k: v / FPS for k, v in take.marks.items()}
    finally:
        if take:
            take.stop()
    spans = caption_spans(results, FPS) if not check else []
    with open(os.path.join(out, "captions.json"), "w", encoding="utf-8") as f:
        by_beat = {s["beat"]: s for s in spans}
        json.dump({"beats": [{"beat": r["beat"], "status": r["status"], **r["caption"], **{k: by_beat[r["beat"]][k] for k in ("start", "end") if r["beat"] in by_beat}} for r in results], "said": said, "closing": closing, "marks": marks}, f, indent=1)
    video = os.path.join(out, "playbook.mp4")
    if take and not check and os.path.exists(video):
        for kind, lines in film_gates(video, spans, said, closing, marks):
            for line in lines:
                print(f"playbook: RED {kind}: {line}")
                results.append({"beat": 0, "name": kind, "status": FAIL, "pending": None, "needs": None, "caption": {}, "red": [line], "stages": []})
        caption_video(video, spans, said, tempfile.mkdtemp(prefix="playbook-captions-"), closing)
        if closing:
            at, end = closing[-1]["start"], video_seconds(video)
            for line in closing_clear_red(closing_luma(video, at, end - CLOSING_FADE - 0.1), start=at):
                print(f"playbook: RED closing: {line}")
                results.append({"beat": 0, "name": "closing", "status": FAIL, "pending": None, "needs": None, "caption": {}, "red": [line], "stages": []})
        for line in pace_red(video_seconds(video), doc):
            print(f"playbook: RED pace: {line}")
            results.append({"beat": 0, "name": "pace", "status": FAIL, "pending": None, "needs": None, "caption": {}, "red": [line], "stages": []})
    with open(os.path.join(out, "playbook-report.json"), "w", encoding="utf-8") as f:
        json.dump(results, f, indent=1)
    print("\n".join(summary(results)))
    return 1 if any(r["status"] == FAIL for r in results) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
