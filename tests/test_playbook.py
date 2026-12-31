#!/usr/bin/python3
"""Selftest of demo/playbook.py and demo/playbook.yaml, without a session: the file has the nine beats of
design/demo-playbook.md, each with a caption; a beat whose feature is missing is `pending: <backlog id>` and is
reported PENDING (never PASS or FAIL); the asserts of a stage turn red on a wrong scene.

Usage: python3 -I tests/test_playbook.py [-v]
"""

import copy
import fcntl
import json
import os
import pathlib
import re
import pty
import select
import shlex
import shutil
import signal
import struct
import subprocess
import sys
import tempfile
import termios
import time
import types
import unittest
from unittest import mock

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEMO_HOME = tempfile.TemporaryDirectory(prefix="chora-test-home-")
os.environ["DEMO_HOME"] = DEMO_HOME.name
sys.path.insert(0, str(ROOT / "demo"))
sys.path.insert(0, str(ROOT / "demo" / "tour"))
sys.path.insert(0, str(ROOT / "tests" / "acts"))

import playbook  # noqa: E402

TEMPORARY = tempfile.TemporaryDirectory(prefix="chora-test-")
tempfile.tempdir = os.environ["TMPDIR"] = TEMPORARY.name


def snap(toplevels=(), nodes=(), cube=None, boxes=None):
    nodes = list(nodes)
    return types.SimpleNamespace(
        toplevels=set(toplevels),
        nodes=nodes,
        cube=cube or {},
        boxes=boxes or {},
        states={},
        by_id=lambda: {n["id"]: n for n in nodes},
    )


class Take:
    """The part of `playbook.Take` that the asserts read, without a session."""

    remembered = {}
    seen = {}
    screen = "HEADLESS-1"
    fill = staticmethod(lambda text: text.replace("{face}", "VIRTUAL-2"))
    output_of = staticmethod(lambda name=None: {"mc": "HEADLESS-3", "tiling": "HEADLESS-2"}.get(name, "VIRTUAL-2"))

    def surface(self, app_id, snap=None):
        return {"sunset": "s1"}.get(app_id)

    def menu_rows(self, snap):
        return {n["meta"]["text"] for n in snap.nodes if n["id"].startswith("xp-item-")}


class File(unittest.TestCase):
    def setUp(self):
        self.doc = playbook.load()

    def test_the_file_is_well_formed(self):
        self.assertEqual(playbook.validate(self.doc), [])

    def test_every_blend_allowance_has_a_mark_in_the_playbook(self):
        """beat0-blend: an allowance of BLEND_ALLOWED applies only to a key some stage `mark:`s or a `setting` step sets."""
        keys = set()
        for beat in self.doc["beats"]:
            for stage in beat.get("stages") or []:
                if stage.get("mark"):
                    keys.add(stage["mark"])
                for step in stage.get("steps") or []:
                    if step.get("do") == "setting":
                        keys.add(step["key"])
        self.assertEqual(sorted(set(playbook.BLEND_ALLOWED) - keys), [])

    def test_nine_beats_in_order_with_a_caption_each(self):
        beats = self.doc["beats"]
        self.assertEqual([b["id"] for b in beats], list(range(1, 10)))
        for b in beats:
            self.assertTrue(2 <= len(b["caption"]["title"].split()) <= 3, b["caption"])
            self.assertTrue(b["caption"]["line"], b["id"])

    def test_all_nine_beats_are_not_pending(self):
        by_id = {b["id"]: b for b in self.doc["beats"]}
        for n in range(1, 10):
            self.assertFalse(by_id[n].get("pending"), n)
            self.assertTrue(by_id[n]["stages"], n)

    def test_the_rest_wait_for_a_backlog_item(self):
        pending = {b["id"]: b["pending"] for b in self.doc["beats"] if b.get("pending")}
        self.assertEqual(sorted(pending), [])
        self.assertTrue(set(pending.values()) <= playbook.BACKLOG)

    def test_the_answer_of_the_voice_counts_the_entries_of_the_agenda(self):
        """The rec50 take opened on "2 entries today" of the collector and went on with "3 entries today" of the voice."""
        agenda = (ROOT / "demo" / "morning" / "agenda.org").read_text()
        entries = len(re.findall(r"^  <@TODAY@ ", agenda, re.MULTILINE))
        said = re.findall(r"(\d+) entries today", (ROOT / "demo" / "playbook.yaml").read_text())
        self.assertEqual(said, [str(entries)] * 2)

    def test_the_file_matches_the_design_table(self):
        names = [b["name"] for b in self.doc["beats"]]
        self.assertEqual(len(names), 9)
        text = (ROOT / "demo" / "playbook.yaml").read_text()
        for word in ("Morning", "Fly out", "xp", "Notepad", "Control Panel", "Start"):
            self.assertIn(word, text)

    def test_the_helper_has_one_name_across_the_demo(self):
        """dj1-18: beat 9 asks as "Coder", the helper that beat 2 and the mc page name; Atlas is never introduced."""
        text = (ROOT / "demo" / "playbook.yaml").read_text()
        self.assertNotIn("Atlas", text)

    def test_a_card_wears_the_colours_of_its_look_do_4(self):
        """do-4: a card or a toast that stands in xp is Luna: the pixel inside its box has the colour of XP's balloon or of its white
        group box, not the glass of construct."""
        from PIL import Image

        image = Image.new("RGB", (200, 100), (30, 60, 200))
        image.paste((255, 255, 225), (100, 50, 180, 90))
        rect = [100, 50, 80, 40]
        spec = {"at": [0.1, 0.1], "rgb": [255, 255, 225], "tol": 6}
        self.assertEqual(playbook.ink_red(image, rect, spec, "toast"), [])
        glass = {"at": [0.1, 0.1], "rgb": [248, 249, 251], "tol": 6}
        self.assertTrue(any("toast" in m and "255, 255, 225" in m for m in playbook.ink_red(image, rect, glass, "toast")))
        self.assertEqual(len(playbook.ink_red(image, [0, 0, 0, 0], spec, "toast")), 1, "no box")

    def test_a_toast_that_is_not_yet_mapped_is_waited_for_sh_90(self):
        """sh-90: under load the notice is in the state of chora-notify while its card is not yet a node with a box; the capture
        waits for the card's own state (a node with a box on the screen), it does not read a box that is not there. A card that
        never maps is still red, and says so."""
        from PIL import Image

        spec = {"node": "notify-card-body", "at": [0.1, 0.1], "rgb": [255, 255, 225], "tol": 6}
        card = {"id": "notify-card-body", "visible": True, "rects": {"HEADLESS-1": [100, 50, 80, 40]}}

        def take(mapped_after):
            queries = []

            def query(selector):
                queries.append(selector)
                return [card] if len(queries) > mapped_after else []

            def capture(path, _output):
                image = Image.new("RGB", (200, 100), (30, 60, 200))
                image.paste((255, 255, 225), (100, 50, 180, 90))
                image.save(path)

            t = object.__new__(playbook.Take)
            t.S = types.SimpleNamespace(query=query, capture=capture)
            t.out, t.pngs, t.screen = tempfile.mkdtemp(), {}, "HEADLESS-1"
            return t

        playbook.CARD_WAIT = 0.6
        self.assertEqual(take(3).capture("toast", 0, None, ink=spec), [], "the card maps after three reads")
        red = take(10**6).capture("toast", 0, None, ink=spec)
        self.assertTrue(any("notify-card-body" in m and "no box" in m for m in red), red)

    def test_the_toast_of_the_costumes_outlives_a_loaded_stage_sh_90(self):
        """sh-90: under load the stage of the toast takes minutes between the notice and the capture (155 s measured with all cores
        busy); a toast of 60 s has closed by then and has no box. The toast of the stage lives for ten minutes."""
        import yaml

        beats = yaml.safe_load((ROOT / "tests" / "configs" / "costumes.yaml").read_text())["beats"]
        stage = next(st for b in beats if b["id"] == 5 for st in b["stages"] if "toast" in st["name"])
        shows = [s["params"] for s in stage["steps"] if s.get("method") == "settings.set" and s.get("client") == "notify"]
        self.assertEqual(len(shows), 1, stage["steps"])
        self.assertGreaterEqual(min(shows[0]["shortest"], shows[0]["longest"]), 600, shows)

    def test_the_take_does_only_what_a_person_or_the_helper_can(self):
        """The demo bar of the owner (12-14): no step reaches into the files of the session, starts a program behind the back
        of the person or sets the look of the HUD, which follows the look by itself; each sentence of the captions is heard
        by the real voice agent, whose helper calls the tool."""
        steps = [s for b in playbook.load()["beats"] for st in b["stages"] for key in ("before", "steps") for s in st.get(key) or []]
        self.assertEqual({"forget", "start"} & playbook.STEPS, set())
        self.assertEqual([s for s in steps if s["do"] in ("forget", "start") or "said" in s], [])
        calls = {(s["client"], s["method"]) for s in steps if s["do"] == "call"}
        self.assertEqual(calls, {("construct", "pane.fly")})
        spoken = [s["tool"] for s in steps if s["do"] == "say"]
        self.assertEqual(spoken[:2], ["mc__panel__set", "mc__panel__set"])

    def test_the_paperclip_greets_at_the_first_step_into_xp(self):
        """The paperclip greets once per state, as the person first steps into xp (do-5): beat 3 steps in and sees the balloon."""
        beat = next(b for b in playbook.load()["beats"] if b["id"] == 3)
        asks = [st["name"] for st in beat["stages"] for c in st["assert"] if "hud-line" in (c.get("node") or {}).get("present", [])]
        self.assertEqual(asks, ["The step in ends, the windows lie flat at 1:1"])

    def test_the_hints_show_in_the_space_at_its_foot_and_over_no_flat_look(self):
        """The hints of the walk stand 6 s after a fly-out out of mc (docs/configuration.md, Context hints)."""
        def red(cube, walks, top=700):
            boxes = {"H": {"size": [1280, 800], "boxes": [{"node": "construct-hints", "rect": [300, top, 600, 40]}]}}
            nodes = [{"id": "construct-look", "focused": walks}]
            after = types.SimpleNamespace(boxes=boxes, cube=cube, nodes=nodes)
            return playbook.hud_rule(types.SimpleNamespace(screen="H"))(after)

        none, back = {"faces": [], "mode": "use"}, {"faces": [1], "mode": "navigate"}
        self.assertEqual([red(none, True), red(back, True)], [[], []])
        self.assertIn("mid-screen", red(none, True, top=300)[0])
        for flat in [(none, False), ({"faces": [1], "mode": "use"}, True)]:
            self.assertIn("flat look", red(*flat)[0])

    def test_the_notice_of_a_saved_recording_names_the_file_and_its_folder(self):
        """As the notice of a screenshot does: the name first, then the folder, so that a narrow card shows the name."""
        want = {"summary": "Screencast saved", "folder": "~/Videos/Screencasts", "dated": "2026-12-06"}
        for body, green in [
            ("2026-12-06_07-42-00.mp4 in ~/Videos/Screencasts", True),
            ("2026-12-06_07-42-00.mp4 in ~/Videos", False),
            ("2026-12-07_07-42-00.mp4 in ~/Videos/Screencasts", False),
        ]:
            take = types.SimpleNamespace(notices=lambda body=body: [{"summary": want["summary"], "body": body}], seen={})
            self.assertEqual(not playbook.a_notice(take, want)(None), green, body)

    def test_a_wait_lasts_until_the_node_or_the_text_shows(self):
        nodes = [{"id": "hud-line", "text": "Good morning", "visible": False, "rects": {"H": [0, 0, 1, 1]}}]
        t = object.__new__(playbook.Take)
        t.S = types.SimpleNamespace(query=lambda selector: nodes)
        node, text = {"node": "hud-line"}, {"text": {"owner": "mc", "has": "morning"}}
        self.assertIn("hud-line", t.missing(node))
        self.assertIn("morning", t.missing(text))
        nodes[0]["visible"] = True
        self.assertEqual([t.missing(node), t.missing(text)], [None, None])
        self.assertIn("evening", t.missing({"text": {"owner": "mc", "has": "evening"}}))

    def test_the_burn_card_is_the_one_of_the_helper_dj2_18(self):
        """dj2-18: the card of the burn is the question of the real helper about its tool, so the take writes no words of
        its own into it; the burn closes what it burns."""
        beat = next(b for b in playbook.load()["beats"] if b["id"] == 9)
        steps = [s for st in beat["stages"] for s in st["steps"]]
        self.assertFalse([s for s in steps if s.get("event") == "voice.confirm"], "a staged card")
        asked = [s for s in steps if s.get("tool") == "effects__burn"]
        self.assertEqual([(s["do"], s["args"]["after"], s["args"]["all"]) for s in asked], [("say", "close", True)])


class Validate(unittest.TestCase):
    def setUp(self):
        self.doc = copy.deepcopy(playbook.load())

    def beat(self, n):
        return next(b for b in self.doc["beats"] if b["id"] == n)

    def test_a_missing_beat_is_named(self):
        del self.doc["beats"][4]
        self.assertTrue(any("expected 1 to 9" in e for e in playbook.validate(self.doc)))

    def test_a_pending_beat_with_stages_is_an_error(self):
        self.beat(9)["pending"] = "S3"
        self.assertTrue(
            any("beat 9: pending S3 and has stages" in e for e in playbook.validate(self.doc))
        )

    def test_a_beat_with_no_stage_and_no_pending_is_an_error(self):
        del self.beat(9)["stages"]
        self.assertTrue(any("no stages and not pending" in e for e in playbook.validate(self.doc)))

    def test_a_stage_that_claims_nothing_is_an_error(self):
        self.beat(3)["stages"][0]["assert"] = []
        self.assertTrue(any("no assert" in e for e in playbook.validate(self.doc)))

    def test_an_unknown_step_and_an_unknown_assert_are_named(self):
        self.beat(3)["stages"][0]["steps"] = [{"do": "teleport"}]
        self.beat(3)["stages"][1]["assert"] = [{"vibes": "good"}]
        errors = playbook.validate(self.doc)
        self.assertTrue(any("teleport" in e for e in errors), errors)
        self.assertTrue(any("vibes" in e for e in errors), errors)

    def test_a_caption_of_five_words_is_an_error(self):
        self.beat(3)["caption"]["title"] = "one two three four five"
        self.assertTrue(any("beat 3: the caption title" in e for e in playbook.validate(self.doc)))

    def test_a_pending_id_that_is_no_backlog_item_is_an_error(self):
        self.beat(9)["pending"] = "ZZ99"
        self.assertTrue(any("ZZ99" in e for e in playbook.validate(self.doc)))


def fake_run(code, out):
    return lambda *a, **k: types.SimpleNamespace(returncode=code, stdout=out, stderr="")


OKS = "ok: agenda: the entries\nok: mail: three\nok: lead: Record a chora screencast\nok: card: Start\n"


CELL = {
    "name": "The page of the morning",
    "cell": "tests/gate-mc-morning.sh",
    "assert": ["agenda", "mail", "lead", "card"],
}


class Cell(unittest.TestCase):
    """A stage with `cell:` is a gate script with a session of its own (a beat in a look that the take is not in)."""

    def setUp(self):
        self.doc = copy.deepcopy(playbook.load())
        beat = next(b for b in self.doc["beats"] if b["id"] == 1)
        beat["stages"] = [copy.deepcopy(CELL)]
        beat.pop("uses", None)
        self.stage = beat["stages"][0]

    def test_a_cell_names_what_it_shows(self):
        self.assertEqual(self.stage["cell"], "tests/gate-mc-morning.sh")
        self.assertEqual(self.stage["assert"], ["agenda", "mail", "lead", "card"])
        self.assertTrue((ROOT / self.stage["cell"]).exists())

    def test_the_asserts_of_a_cell_are_names_and_the_cell_exists(self):
        self.stage["assert"] = [{"owner": {}}]
        self.assertTrue(
            any(
                "beat 1 stage 1" in e and "name of an ok line" in e
                for e in playbook.validate(self.doc)
            )
        )
        self.stage["assert"] = ["agenda"]
        self.stage["cell"] = "tests/gate-no-such-cell.sh"
        self.assertTrue(any("gate-no-such-cell.sh" in e for e in playbook.validate(self.doc)))

    def test_a_beat_is_cells_or_acts_not_both(self):
        beat = next(b for b in self.doc["beats"] if b["id"] == 1)
        beat["stages"].append(
            copy.deepcopy(next(b for b in self.doc["beats"] if b["id"] == 3)["stages"][0])
        )
        self.assertTrue(
            any("beat 1" in e and "cells or acts" in e for e in playbook.validate(self.doc))
        )

    def test_a_green_cell_with_every_ok_line_is_green(self):
        self.assertEqual(playbook.run_cell(self.stage, fake_run(0, OKS)), [])

    def test_a_missing_ok_line_is_red_with_its_name(self):
        red = playbook.run_cell(self.stage, fake_run(0, OKS.replace("ok: card: Start\n", "")))
        self.assertEqual(len(red), 1)
        self.assertIn("card", red[0])

    def test_a_failed_cell_is_red_with_its_fail_line(self):
        red = playbook.run_cell(self.stage, fake_run(1, "ok: agenda: x\nFAIL: mail: no mails\n"))
        self.assertTrue(any("FAIL: mail: no mails" in line for line in red), red)

    def test_a_skipped_cell_is_not_a_pass(self):
        red = playbook.run_cell(self.stage, fake_run(0, "SKIP: foot is not installed here\n"))
        self.assertTrue(any("SKIP" in line for line in red), red)

    def test_a_beat_of_cells_runs_without_a_take(self):
        results = playbook.run_beats(self.doc, None, {1}, run=fake_run(0, OKS))
        self.assertEqual([(r["beat"], r["status"]) for r in results], [(1, playbook.PASS)])
        results = playbook.run_beats(self.doc, None, {1}, run=fake_run(1, "FAIL: lead\n"))
        self.assertEqual([r["status"] for r in results], [playbook.FAIL])


class Known(unittest.TestCase):
    def test_a_known_stage_is_listed_and_counted_apart_and_does_not_fail(self):
        results = [
            {
                "beat": 3,
                "name": "Fly out",
                "status": playbook.PASS,
                "pending": None,
                "needs": None,
                "red": [],
                "stages": [
                    {
                        "stage": 1,
                        "name": "x",
                        "status": playbook.KNOWN,
                        "red": [],
                        "known": "I2: why",
                    }
                ],
            }
        ]
        lines = playbook.summary(results)
        self.assertIn("  stage 1 x: KNOWN (I2: why)", lines)
        self.assertEqual(lines[-1], "playbook: 1 PASS, 0 FAIL, 0 PENDING, 1 stage known")

    def test_a_known_line_that_names_no_invariant_is_an_error(self):
        doc = copy.deepcopy(playbook.load())
        next(b for b in doc["beats"] if b["id"] == 3)["stages"][0]["known"] = "because"
        self.assertTrue(any("beat 3 stage 1" in e and "known" in e for e in playbook.validate(doc)))


class Report(unittest.TestCase):
    def results(self, status):
        return [
            {
                "beat": 1,
                "name": "Morning",
                "status": playbook.PENDING,
                "pending": "C0",
                "needs": "mail",
                "red": [],
                "stages": [],
            },
            {
                "beat": 3,
                "name": "Fly out",
                "status": status,
                "pending": None,
                "needs": None,
                "red": [],
                "stages": [
                    {
                        "stage": 1,
                        "name": "x",
                        "status": status,
                        "red": ["the windows are []"] if status == playbook.FAIL else [],
                    }
                ],
            },
        ]

    def test_pending_is_listed_and_counted_apart(self):
        lines = playbook.summary(self.results(playbook.PASS))
        self.assertIn("beat 1 Morning: PENDING (C0: mail)", lines)
        self.assertEqual(lines[-1], "playbook: 1 PASS, 0 FAIL, 1 PENDING (1:C0)")

    def test_a_red_stage_is_a_fail_with_its_line(self):
        lines = playbook.summary(self.results(playbook.FAIL))
        self.assertIn("    RED the windows are []", lines)
        self.assertEqual(lines[-1], "playbook: 0 PASS, 1 FAIL, 1 PENDING (1:C0)")

    def test_a_row_is_a_pass_only_when_green_or_inv(self):
        for status, want in (
            ("green", playbook.PASS),
            ("inv", playbook.PASS),
            ("RED", playbook.FAIL),
            ("known", playbook.KNOWN),
            ("todo", playbook.FAIL),
        ):
            self.assertEqual(playbook.verdict({"status": status}), want, status)

    def test_a_pending_beat_runs_no_session(self):
        doc = {
            "beats": [
                {
                    "id": 1,
                    "name": "n",
                    "caption": {"title": "a b", "line": "l"},
                    "pending": "C0",
                    "needs": "x",
                }
            ]
        }
        results = playbook.run_beats(doc, None, set())
        self.assertEqual([r["status"] for r in results], [playbook.PENDING])


class Asserts(unittest.TestCase):
    def check(self, asserts, after, take=None):
        take = take or Take()
        take.remembered = {}
        return playbook.expect_of(asserts, take).verify(after)

    def test_the_construct_hud_shows_only_on_the_cube_at_the_bottom_edge(self):
        def boxes(*shown):
            return {"HEADLESS-1": {"size": [1280, 720], "boxes": [{"node": n, "rect": r} for n, r in shown]}}

        capsule = ("construct-hints-glass", [380, 640, 520, 48])
        label = ("construct-face-label-glass", [560, 592, 160, 32])
        under_cube = ("construct-face-label-glass", [560, 500, 160, 32])
        navigate, use = {"mode": "navigate"}, {"mode": "use"}
        self.assertEqual(self.check([], snap(cube=navigate, boxes=boxes(capsule, label))), [])
        self.assertEqual(self.check([], snap(cube=use, boxes=boxes())), [])
        self.assertEqual(self.check([], snap(cube=use, boxes=boxes(("construct-hints-hit-step-back", [0, 0, 9, 9])))), [])
        over_xp = self.check([], snap(cube=use, boxes=boxes(capsule)))
        self.assertTrue(any("over a flat look" in m for m in over_xp), over_xp)
        mid = self.check([], snap(cube=navigate, boxes=boxes(capsule, under_cube)))
        self.assertTrue(any("mid-screen" in m for m in mid), mid)

    def test_the_body_text_of_a_pane_has_an_x_height_that_reads_on_a_720p_take(self):
        from PIL import Image, ImageDraw

        def panel(x_rows):
            image = Image.new("RGB", (1280, 720), (248, 248, 248))
            draw = ImageDraw.Draw(image)
            draw.rectangle((400, 200, 700, 200 + x_rows + 8), fill=(20, 20, 20))
            draw.rectangle((402, 204, 698, 200 + x_rows + 4), fill=(248, 248, 248))
            for x in range(410, 690, 12):
                draw.rectangle((x, 400, x + 6, 400 + x_rows), fill=(20, 20, 20))
                draw.rectangle((x + 8, 396, x + 9, 400 + x_rows + 4), fill=(20, 20, 20))
            return image

        box = [0.3, 0.38, 0.55, 0.64]
        self.assertEqual(playbook.x_height(panel(7), box), 8)
        self.assertEqual(playbook.x_height(panel(15), box), 16)
        self.assertEqual(playbook.x_height(Image.new("RGB", (1280, 720), (248, 248, 248)), box), 0)
        named = {}
        for beat in playbook.load()["beats"]:
            for stage in beat.get("stages", []):
                for c in stage["assert"]:
                    if "capture" in c and "xheight" in c["capture"]:
                        named[c["capture"]["name"]] = c["capture"]["xheight"]["min"]
        self.assertEqual(named, {"rice-typing": 14, "first-fact": 14, "second-fact": 14})

    def test_the_burn_sets_every_pane_on_fire_and_hides_them_all(self):
        face = {"id": "construct-cube-face-0", "rects": {"HEADLESS-1": [400, 200, 400, 260]}}
        away = {"id": "construct-cube-face-2", "rects": {}, "visible": False}
        take = Take()

        def burning(fired, nodes):
            take.effects_state = lambda: {"fired": fired}
            return self.check([{"panes": {"burning": "all"}}], snap(nodes=nodes), take)

        self.assertEqual(burning({"panes": ["construct-cube-face-0"], "fires": ["fx-1-0"]}, [face, away]), [])
        cold = burning({"panes": ["construct-cube-face-0"], "fires": []}, [face, away])
        self.assertTrue(any("0 fires for 1 panes" in m for m in cold), cold)
        self.assertTrue(any("nothing burnt" in m for m in burning(None, [face])))
        missed = burning({"panes": ["construct-cube-face-1"], "fires": ["fx-1-0"]}, [face])
        self.assertTrue(any("construct-cube-face-0 did not burn" in m for m in missed), missed)
        gone = [{**face, "opacity": 0}, {**away, "opacity": 0}]
        self.assertEqual(self.check([{"panes": {"hidden": "all"}}], snap(nodes=gone)), [])
        self.assertTrue(self.check([{"panes": {"hidden": "all"}}], snap(nodes=[face, gone[1]])))
        self.assertEqual(self.check([{"panes": {"hidden": 0}}], snap(nodes=[face, away])), [])

    def test_a_burn_must_run_out_in_the_take(self):
        take = Take()

        def ran_out(ended):
            take.effects_state = lambda: {"fired": {"ended": ended}}
            return self.check([{"panes": {"ran_out": True}}], snap(), take)

        self.assertEqual(ran_out([{"id": "fx-1-0", "progress": 1.0}]), [])
        cut = ran_out([{"id": "fx-1-0", "progress": 0.58}, {"id": "fx-1-1", "progress": 1.0}])
        self.assertEqual(cut, ["fx-1-0 ended at 0.58"])
        self.assertTrue(any("no burn ended" in m for m in ran_out([])))

    def test_the_take_records_the_whole_burn_and_the_ashes_dm_26(self):
        take = Take()
        take.t = types.SimpleNamespace(frame=0)
        take.burn = {"frame": 100, "ms": 7000}

        def after(seconds):
            take.recorded = 100 + round(seconds * playbook.FPS)
            return self.check([{"burn": {"recorded": 1.0}}], snap(), take)

        self.assertEqual(after(8.5), [])
        short = after(4.2)
        self.assertTrue(any("4.2 s of the take follow the burn" in m for m in short), short)
        take.burn = None
        self.assertTrue(any("no burn was called" in m for m in self.check([{"burn": {"recorded": 1.0}}], snap(), take)))

    def test_the_video_holds_the_whole_burn_and_the_ashes_dm_26(self):
        fps = 30

        def diffs(gone, settled, length=400):
            """A picture that burns down to 2 at the frame `gone` of the burn and settles to 0 at `settled`, the frames from the call on."""
            def distance(i):
                if i < gone:
                    return 15.0 - 13.0 * i / gone
                return max(0.0, 2.0 * (settled - i) / (settled - gone)) if i < settled else 0.0

            return [(100 + i, distance(i)) for i in range(length)]

        def film(gone, settled, closing=None):
            return playbook.burn_film_red(diffs(gone, settled), 100, 7000, 1.0, closing, fps)

        self.assertEqual(film(170, 215), [])
        self.assertEqual(film(170, 215, closing=100 + 240), [])
        cut = film(75, 76)
        self.assertTrue(any("the cube vanishes before it is burnt" in m for m in cut), cut)
        self.assertTrue(any("the ashes show 0.0 s" in m for m in cut), cut)
        short = film(200, 215)
        self.assertTrue(any("the ashes show 0.5 s" in m for m in short), short)
        early = film(170, 215, closing=150)
        self.assertTrue(any("closing caption comes" in m for m in early), early)
        empty = film(170, 215, closing=100 + 300)
        self.assertTrue(any("the stage is empty for" in m for m in empty), empty)
        late = film(170, 215, closing=100 + 390)
        self.assertTrue(any("fade to black wants" in m for m in late), late)
        pop = playbook.burn_film_red([(100 + i, 15.0 if i < 215 else 0.0) for i in range(400)], 100, 7000, 1.0, None, fps)
        self.assertTrue(any("in one frame" in m for m in pop), pop)
        self.assertEqual(playbook.burn_film_red([], 100, 7000, 1.0, None, fps), ["no frame of the burn was recorded"])

    def test_the_screencast_starts_from_the_task_card_in_mc_dj1_15(self):
        """The r5 take pressed the key in construct and dissolved to xp for no reason a viewer can see: the click on Start of the task card
        in mc asks, and the take moves to the screen of the person, where the helper asks (the card shows there, on the first screen)."""
        beats = {b["id"]: b for b in playbook.load()["beats"]}
        beat = beats[2]
        self.assertIn("mc", beat.get("uses") or [])
        press, ask = beat["stages"][0], beat["stages"][1]
        self.assertIsNone(press.get("output"), "the mc page fills the screen as the pane flown into, no other screen is filmed")
        first = press["steps"][0]
        self.assertEqual((first["do"], first.get("at")), ("click", "mc"))
        self.assertIn("screencast-door", first["node"])
        self.assertIsNone(ask.get("output"), "the helper asks on the screen of the person")
        card = [c["node"] for c in ask["assert"] if "node" in c and c["node"].get("shown")]
        self.assertEqual(card[0]["shown"], {"screen": ["hud-card"]})
        self.assertNotIn("Super+Shift+Print", str([s["steps"] for s in beat["stages"]]))
        self.assertIsNone(beats[3]["stages"][0].get("output"), "beat 3 stays on the screen of the person")

    def test_a_door_of_mc_is_found_whatever_number_its_column_has(self):
        """The column came back under another number after the question, and the click on Stop found no node (12-24)."""
        take = playbook.Take.__new__(playbook.Take)
        take.screen = "HEADLESS-1"
        node = {"id": "mc-r0-right-screencast-door-hit", "rects": {"HEADLESS-3": [0, 0, 9, 9]}}
        old = {"id": "mc-r1-right-screencast-door-hit", "rects": {}}
        take.S = types.SimpleNamespace(query=lambda selector: [old, node])
        self.assertEqual(take.named("mc-*-right-screencast-door-hit", "HEADLESS-3"), node["id"])
        self.assertIsNone(take.named("mc-*-right-screencast-door-hit"))

    def test_a_node_assert_reads_the_screen_that_shows_it(self):
        node = {"id": "hud-card", "visible": True, "rects": {"HEADLESS-1": [0, 0, 9, 9]}}
        on_mc = {"node": {"shown": {"mc": ["hud-card"]}}}
        self.assertTrue(any("does not show on the screen of mc" in m for m in self.check([on_mc], snap(nodes=[node]))))
        node["rects"] = {"HEADLESS-3": [0, 0, 9, 9]}
        self.assertEqual(self.check([on_mc], snap(nodes=[node])), [])

    def test_the_closing_line_stands_alone_on_black_dj1_19(self):
        """The r5 take kept the top bar and the pointer over the closing line and the fade: from a second into the line the picture
        outside its band is black."""
        shown = [(171.7, 255), (172.7, 255), (173.7, 255), (174.7, 251)]
        red = playbook.closing_clear_red(shown, start=171.7)
        self.assertEqual(len(red), 3, red)
        self.assertEqual(playbook.closing_clear_red([(171.7, 90), (172.7, 6), (173.7, 0)], start=171.7), [])
        self.assertEqual(playbook.closing_clear_red([(171.7, 255)], start=171.7), [], "the first second is the fade")
        graph = playbook.caption_filter([], [], tempfile.mkdtemp(), closing=[{"text": "x", "start": 10.0}], length=14.0)
        self.assertIn("fade=t=out:st=10.000:d=", graph.split("drawtext")[0], "the picture fades to black before the line is drawn")

    def test_the_stages_of_beat_9_record_the_burn_to_its_end_dm_26(self):
        stages = next(b for b in playbook.load()["beats"] if b["id"] == 9)["stages"]
        first = next(i for i, st in enumerate(stages) if any(s["do"] == "burning" for s in st["steps"]))
        asked = next(s for st in stages for s in st["steps"] if s.get("tool") == "effects__burn")
        steps = [s for st in stages[first:] for s in st["steps"]]
        burning = next(i for i, s in enumerate(steps) if s["do"] == "burning")
        ms = asked["args"]["duration_ms"]
        self.assertEqual(steps[burning]["ms"], ms, "the take films the burn that the person asked for")
        waits = [s for s in steps[burning:] if s["do"] == "wait"]
        between = (playbook.STAGE_LEAD + playbook.STAGE_SETTLE) * (len(stages) - first - 1)
        whole = sum(s["seconds"] for s in waits) + between
        self.assertGreaterEqual(whole, ms / 1000 + 1.0, "the stages from the yes on record the burn, the ashes and the closing line")
        before = sum(s["seconds"] for s in waits if not s.get("closing")) + between
        self.assertLessEqual(before, ms / 1000 + 1.5, "dj1-10: the closing line follows the ashes within 1.5 s, the stage is not empty")

    def test_beat_9_answers_the_question_of_the_helper_by_the_card_dm_25(self):
        beat = next(b for b in playbook.load()["beats"] if b["id"] == 9)
        steps = [s for stage in beat["stages"] for s in stage["steps"]]
        self.assertFalse([s for s in steps if s["do"] == "key" and s["keys"] == "Alt+y"], "the card has buttons")
        self.assertFalse([s for s in steps if s.get("method") == "burn"], "the helper starts the burn, not the take")
        order = [next(i for i, s in enumerate(steps) if match(s)) for match in (
            lambda s: s.get("tool") == "effects__burn", lambda s: s["do"] == "answer", lambda s: s["do"] == "burning")]
        self.assertEqual(order, sorted(order), "the question, the yes, the burn")
        yes = next(st for st in beat["stages"] if any(s["do"] == "answer" for s in st["steps"]))
        self.assertIn({"node": {"absent": ["hud-card"]}}, yes["assert"])

    def test_the_windows_of_the_take_are_kept(self):
        take = Take()
        take.remembered = {"take": {"s1", "s2"}}
        verify = playbook.expect_of([{"windows": {"same_as": "take"}}], take).verify
        self.assertEqual(verify(snap({"s1", "s2"})), [])
        self.assertTrue(any("expected" in m for m in verify(snap({"s1"}))))
        self.assertTrue(any("expected" in m for m in verify(snap({"s1", "s2", "s3"}))))

    def test_remember_keeps_what_is_there(self):
        take = Take()
        take.remembered = {}
        playbook.expect_of([{"windows": {"remember": "take"}}], take).verify(snap({"s1"}))
        self.assertEqual(take.remembered["take"], {"s1"})

    def test_an_owner_that_is_another_look_is_red(self):
        node = {"id": "s1", "owner": "xp"}
        self.assertEqual(
            self.check([{"owner": {"window": "sunset", "look": "xp"}}], snap(nodes=[node])), []
        )
        self.assertTrue(
            self.check([{"owner": {"window": "sunset", "look": "construct"}}], snap(nodes=[node]))
        )

    def test_a_missing_node_is_named(self):
        got = self.check([{"node": {"present": ["xp-start-{face}"]}}], snap(nodes=[]))
        self.assertEqual(got, ["no node xp-start-VIRTUAL-2"])

    def test_the_menu_rows_are_looked_for(self):
        nodes = [{"id": "xp-item-0", "meta": {"text": "Notepad"}}]
        self.assertEqual(self.check([{"menu": {"has": ["Notepad"]}}], snap(nodes=nodes)), [])
        self.assertTrue(self.check([{"menu": {"has": ["Control Panel"]}}], snap(nodes=nodes)))

    def test_cube_open_and_new_window_are_fields_of_the_expect(self):
        expect = playbook.expect_of(
            [{"cube": {"mode": "use"}}, {"open": ["xp-menu"]}, {"new_window": {"owner": "xp"}}],
            Take(),
        )
        self.assertEqual(
            (expect.cube, expect.open, expect.new_window),
            ({"mode": "use"}, ["xp-menu"], {"owner": "xp"}),
        )

    def test_the_door_state_and_the_sign_of_a_recording(self):
        take = Take()
        take.recording = lambda: True
        take.notices = lambda: [{"summary": "Recording the screen"}]
        self.assertEqual(
            self.check([{"recording": True}, {"notice": "Recording the screen"}], snap(), take), []
        )
        self.assertTrue(self.check([{"recording": False}], snap(), take))
        self.assertTrue(self.check([{"notice": "Something else"}], snap(), take))

    def test_the_sign_of_a_recording_names_a_file_and_no_path(self):
        take = Take()
        want = [{"notice": {"summary": "Recording the screen", "names_file": True}}]

        def shows(body):
            take.notices = lambda: [{"summary": "Recording the screen", "body": body}]
            return self.check(want, snap(), take)

        self.assertEqual(shows("2026-12-05_10-00-00.mp4"), [])
        self.assertTrue(any("no path" in m for m in shows("/tmp/claude-0/tour/x/Screencasts/a.mp4")))
        self.assertTrue(shows(""))

    def film_of(self, boxes):
        """Six seconds of a white 1280x720 picture with black boxes, each as (x, y, w, h, when it shows)."""
        out = os.path.join(self.enterContext(tempfile.TemporaryDirectory()), "film.mkv")
        draw = ",".join(f"drawbox=x={x}:y={y}:w={w}:h={h}:color=black:t=fill:enable='{when}'" for x, y, w, h, when in boxes)
        source = "color=c=white:s=1280x720:r=30:d=6"
        subprocess.run(["ffmpeg", "-v", "error", "-f", "lavfi", "-i", f"{source},{draw}", "-c:v", "ffv1", out], check=True)
        return out

    @unittest.skipUnless(shutil.which("ffmpeg"), "ffmpeg draws the films")
    def test_a_few_letters_and_the_pointer_on_its_way_are_no_frozen_picture(self):
        """Film 72, 91.6 s: the end of a line is typed and the pointer goes to the tray; the check saw 4 s with no change."""
        letters = [(100 + 7 * i, 60, 3, 9, f"gte(t,{i / 10})") for i in range(7)]
        pointer = [(100 + 40 * i, 500, 10, 12, f"between(t,{2.3 + i / 30},{2.3 + (i + 1) / 30})") for i in range(28)]
        rests = [(1220, 500, 10, 12, "gte(t,3.23)")]
        start = [(100, 500, 10, 12, "lt(t,2.3)")]
        self.assertEqual(playbook.frozen_stretches(self.film_of(letters + start + pointer + rests)), [])

    @unittest.skipUnless(shutil.which("ffmpeg"), "ffmpeg draws the films")
    def test_a_picture_with_only_a_blinking_cursor_is_frozen(self):
        cursor = [(100, 60, 8, 16, "lt(mod(t,1),0.5)")]
        self.assertEqual(len(playbook.frozen_stretches(self.film_of(cursor))), 1)

    def test_a_frozen_stretch_with_no_caption_is_red(self):
        log = "freeze_start: 6.0\nfreeze_end: 19.3\nfreeze_start: 100.0\n"
        stretches = playbook.parse_frozen(log, 110.0)
        self.assertEqual(stretches, [(6.0, 19.3), (100.0, 110.0)])
        spans = [{"start": 0.0, "end": 19.3}]
        red = playbook.static_red(stretches, spans, [])
        self.assertEqual(len(red), 2, red)
        self.assertTrue(red[0].startswith("6.0 to 19.3"), red)
        said = [{"start": 6.0}, {"start": 9.0}, {"start": 12.0}, {"start": 15.0}]
        self.assertEqual(len(playbook.static_red([(6.0, 19.3)], spans, said)), 0)
        self.assertEqual(playbook.static_red([(10.0, 13.9)], [], []), [])

    def test_a_change_of_screen_is_a_dissolve_and_no_cut(self):
        from PIL import Image

        import tour

        with tempfile.TemporaryDirectory() as work:
            tail = os.path.join(work, "tail.png")
            Image.new("RGB", (8, 8), (240, 230, 200)).save(tail)
            for k in range(1, 21):
                Image.new("RGB", (8, 8), (40, 100, 200)).save(os.path.join(work, f"frame-{k:05d}.png"))
            tour.dissolve(work, 20, tail, frames=10)
            reds = [Image.open(os.path.join(work, f"frame-{k:05d}.png")).getpixel((0, 0))[0] for k in range(1, 22 - 1)]
        steps = [abs(a - b) for a, b in zip([240] + reds, reds)]
        self.assertLess(max(steps), 25, steps)
        self.assertEqual(reds[10:], [40] * 10)

    def test_a_pop_and_a_flash_in_a_beat_are_red(self):
        spans = [{"beat": 3, "start": 0.0, "end": 20.0}, {"beat": 5, "start": 20.0, "end": 40.0}]
        steps = [(7.0, 5.0), (7.6, 28.0), (12.6, 62.0), (26.9, 140.0), (27.17, 110.0), (31.0, 90.0)]
        pops = playbook.pop_red(steps, spans)
        self.assertEqual(len(pops), 4, pops)
        self.assertIn("12.60", pops[0])
        self.assertEqual(len(playbook.pop_red(steps, spans, beats=(3,))), 1)
        flash = playbook.flash_red(steps, spans)
        self.assertEqual(len(flash), 1, flash)
        self.assertEqual(playbook.flash_red([(26.9, 140.0), (31.0, 90.0)], spans), [])
        ramp = [(16.87, 44.0), (16.9, 69.0), (16.93, 82.0), (16.97, 13.0)]
        self.assertEqual(playbook.flash_red(ramp, spans), [])

    def test_a_tile_that_paints_a_flat_colour_for_a_frame_is_red(self):
        """Dj2-4: the box of a tile that was resized showed the glow or the shadow of the old frame, a flat light colour over a fifth of
        the picture, for one frame. Wallpaper that shows while the tiles move stays for many frames; a fade of the whole picture too."""
        spans = [{"beat": 3, "start": 0.0, "end": 20.0}, {"beat": 5, "start": 20.0, "end": 40.0}]
        fps = 30
        quiet = [(20.0 + k / fps, 0.002) for k in range(300)]
        shares = [(t, 0.19 if k == 150 else s) for k, (t, s) in enumerate(quiet)]
        red = playbook.flat_red(shares, spans)
        self.assertEqual(len(red), 1, red)
        self.assertIn("25.00", red[0])
        wallpaper = [(t, 0.2 if 140 <= k < 160 else s) for k, (t, s) in enumerate(quiet)]
        self.assertEqual(playbook.flat_red(wallpaper, spans), [], "wallpaper that stays for 20 frames is a window that moves")
        self.assertEqual(playbook.flat_red([(t, 0.5 if k == 5 else s) for k, (t, s) in enumerate(quiet)], spans, beats=(3,)), [], "only the named beats")
        self.assertEqual(len(playbook.flat_red(shares, spans, share=0.3)), 0)

    def test_the_video_of_a_recording(self):
        take = Take()
        take.video = lambda grows, valid: ["the file does not grow"] if grows else []
        self.assertTrue(self.check([{"video": {"grows": True}}], snap(), take))
        self.assertEqual(self.check([{"video": {"valid": True}}], snap(), take), [])

    def test_the_new_steps_and_services_are_in_the_vocabulary(self):
        self.assertLessEqual({"answer", "say"}, playbook.STEPS)
        self.assertLessEqual({"recording", "notice", "video"}, playbook.ASSERTS)
        self.assertEqual(playbook.SERVICES, {"screencast", "voice", "tiling", "mc"})
        doc = playbook.load()
        by_id = {b["id"]: b for b in doc["beats"]}
        by_id[2]["uses"] = ["nothing"]
        self.assertTrue(any("beat 2: uses" in e for e in playbook.validate(doc)))

    def test_the_tooltip_of_the_tray(self):
        nodes = [{"id": "xp-tooltip", "meta": {"text": "Volume 40%"}}]
        self.assertEqual(self.check([{"tooltip": "Volume 40%"}], snap(nodes=nodes)), [])
        self.assertTrue(self.check([{"tooltip": "Volume 75%"}], snap(nodes=nodes)))
        self.assertTrue(self.check([{"tooltip": "Volume 40%"}], snap(nodes=[])))

    def test_the_file_of_the_stand_in_editor(self):
        import tempfile

        with tempfile.NamedTemporaryFile("w+") as f:
            f.write("A morning with chora\n")
            f.flush()
            ok = self.check([{"file": {"path": f.name, "text": "A morning with chora"}}], snap())
            bad = self.check([{"file": {"path": f.name, "text": "other"}}], snap())
        self.assertEqual(ok, [])
        self.assertTrue(bad)


class OneTake(unittest.TestCase):
    """Spec r2 P1 and beat 3 (dj2-1, dj2-2): one camera, no cut and no dissolve between looks; mc is a live view in the
    space and the person spawns the other views by voice beside it."""

    def beats(self):
        return {b["id"]: b for b in playbook.load()["beats"]}

    def steps(self, beat, key="steps"):
        return [s for stage in self.beats()[beat]["stages"] for s in stage.get(key) or []]

    def test_no_stage_films_another_screen_or_dissolves_dj2_1(self):
        """P1: the take is filmed on its one screen from the first frame to the last; a look is reached by a flight
        through the space, never by a cut or a dissolve to the output of the look."""
        for beat in self.beats().values():
            for stage in beat.get("stages") or []:
                self.assertNotIn("output", stage, f"beat {beat['id']}: {stage['name']}")
                self.assertNotIn("dissolve", stage, f"beat {beat['id']}: {stage['name']}")
        doc = copy.deepcopy(playbook.load())
        doc["beats"][0]["stages"][0]["dissolve"] = 24
        self.assertTrue(any("P1" in e for e in playbook.validate(doc)), playbook.validate(doc))

    def test_a_double_exposure_is_red_a_cut_a_flight_and_a_fade_to_black_are_not_dj2_1(self):
        import numpy

        rows, cols = numpy.mgrid[0:90, 0:160]
        a = (rows * 2.5).astype(numpy.float32)
        b = 230.0 - (cols * 1.3).astype(numpy.float32)
        still = [a] * 10
        dissolve = still + [a + (b - a) * k / 25 for k in range(1, 25)] + [b] * 10
        red = playbook.blend_red(dissolve, fps=30)
        self.assertTrue(red and "double exposure" in red[0], red)
        self.assertEqual(playbook.blend_red(still + [b] * 20, fps=30), [], "a hard cut has no blended frame")
        checker = (((rows // 8) + (cols // 8)) % 2 * 200 + 20).astype(numpy.float32)
        flight = [numpy.roll(checker, 3 * k, axis=1) for k in range(40)]
        self.assertEqual(playbook.blend_red(flight, fps=30), [], "a motion is no blend")
        black = still + [a * (1 - k / 30) for k in range(1, 31)]
        self.assertEqual(playbook.blend_red(black, fps=30), [], "the fade to black of the ending")
        self.assertEqual(playbook.blend_red(dissolve, fps=30, allowed=[(0.2, 1.4)]), [], "the dark crossfade of one look")

    def test_beat_1_opens_flown_into_the_mc_pane_dj2_2(self):
        before = self.steps(1, "before")
        flights = [s for s in before if s.get("method") == "pane.fly"]
        self.assertEqual([s["params"]["name"] for s in flights], ["mc"], before)

    def test_beat_3_flies_out_of_mc_and_spawns_views_by_voice_dj2_2(self):
        steps = self.steps(3)
        self.assertEqual(steps[0], {"do": "key", "keys": "Alt+Escape"}, "beat 3 starts with the fly out of the mc pane")
        said = [(s["tool"], s.get("args") or {}) for s in steps if s["do"] == "say"]
        tools = [t for t, _ in said]
        self.assertIn("construct__cube__open", tools)
        argv = [a["argv"][0] for t, a in said if t == "run_program"]
        self.assertIn("foot", argv)
        self.assertIn("browser", argv)
        self.assertTrue(any(s["do"] == "drag" for s in steps), "the person arranges the views with the mouse")
        spaces = [c["space"] for st in self.beats()[3]["stages"] for c in st["assert"] if "space" in c]
        self.assertTrue(any({"mc", "foot"} <= set(sp["panes"]) and sp.get("cube") for sp in spaces), spaces)

    def test_every_pull_is_watched(self):
        """The take of 12-24 passed while the Notepad was gone from the screen for 0.3 s of its way to the cylinder: only the
        first pull of the playbook read its samples."""
        for beat in self.beats().values():
            for stage in beat["stages"]:
                for step in stage["steps"]:
                    if step.get("do") == "pull":
                        watched = [a["pulled"]["window"] for a in stage["assert"] if "pulled" in a]
                        self.assertEqual(watched, [step["window"]], stage["name"])

    def test_beat_9_looks_round_before_the_walk_back(self):
        """The take of 12-24: straight back from the cylinder the browser never came into the view, so the person walked to the
        edge of the space and the take broke. They drag the empty space first, with no key held, as anyone looks round."""
        steps = self.steps(9)
        self.assertEqual([s["do"] for s in steps[:2]], ["drag", "walk"])
        drags = []
        take = types.SimpleNamespace(t=types.SimpleNamespace(flush=lambda tag: None, drag=lambda *a, **k: drags.append((a, k["mods"]))))
        playbook.Take.step(take, steps[0])
        self.assertEqual(drags, [((716.0, 130.0, 564.0, 130.0), ())])

    def test_the_space_assert_wants_each_view_shown_side_by_side(self):
        take = Take()
        take.S = types.SimpleNamespace(rect=lambda sel, out=None: {"id:construct-manager-mc": [10, 100, 300, 200], "id:construct-pane-s3": [400, 100, 300, 200], "id:construct-cube-face-0": [720, 80, 400, 300]}.get(sel))
        take.surface = lambda name, snap=None: {"foot": "s3"}.get(name)
        check = playbook.a_space(take, {"panes": ["mc", "foot"], "cube": True})
        self.assertEqual(check(None), [])
        take.S = types.SimpleNamespace(rect=lambda sel, out=None: {"id:construct-manager-mc": [10, 100, 300, 200], "id:construct-pane-s3": [200, 100, 300, 200], "id:construct-cube-face-0": [720, 80, 400, 300]}.get(sel))
        self.assertTrue(any("overlap" in m for m in check(None)), check(None))
        take.S = types.SimpleNamespace(rect=lambda sel, out=None: None)
        self.assertTrue(any("not shown" in m for m in check(None)), check(None))

    def test_the_space_assert_entered_reds_a_pane_that_still_stands_back_in_the_space(self):
        """Take-metrics cause 1: the click on the tiling pane never reached the construct, every state assert stayed green; the
        pane of a window manager that the construct flew into fills the screen, one that stands back in the space does not."""
        take = Take()
        screen = [0, 0, 1280, 720]
        take.S = types.SimpleNamespace(rect=lambda sel, out=None: {"id:construct-look": screen, "id:construct-manager-tiling": [1157, 333, 114, 54]}.get(sel))
        check = playbook.a_space(take, {"entered": "tiling"})
        self.assertTrue(any("did not enter the pane tiling" in m for m in check(None)), check(None))
        take.S = types.SimpleNamespace(rect=lambda sel, out=None: {"id:construct-look": screen, "id:construct-manager-tiling": [0, 0, 1280, 720]}.get(sel))
        self.assertEqual(check(None), [])
        take.S = types.SimpleNamespace(rect=lambda sel, out=None: None)
        self.assertTrue(any("not shown" in m for m in check(None)), check(None))

    def test_the_fly_in_to_the_tiling_pane_asserts_that_the_construct_entered_it(self):
        stage = next(st for st in {b["id"]: b for b in playbook.load()["beats"]}[5]["stages"] if st.get("mark") == "tiling.in")
        self.assertIn({"space": {"entered": "tiling"}}, stage["assert"])


class Showcase(unittest.TestCase):
    """dm-10, dm-12, dm-17: the rice showcase of beat 5, the dark crossfade of beat 6, the ending of beat 9."""

    def beats(self):
        return {b["id"]: b for b in playbook.load()["beats"]}

    def steps(self, beat):
        return [s for stage in self.beats()[beat]["stages"] for s in stage.get("steps") or []]

    def test_the_tiling_assert_reads_the_gaps_the_border_and_the_accent_of_the_windows(self):
        take = Take()
        take.services = types.SimpleNamespace(tiling_output="HEADLESS-3")

        def window(sid, rect):
            return {"id": sid, "kind": "surface", "owner": "tiling", "rects": {"HEADLESS-3": rect}}

        def border(sid, width, accent):
            return {"id": f"tg-{sid}", "kind": "shader", "owner": "tiling", "uniforms": {"width": width, "from": accent + [1.0]}}

        orange = [0.961, 0.620, 0.043]
        nodes = [window("s2", [14, 14, 618, 692]), window("s3", [648, 14, 618, 338]), window("s1", [648, 368, 618, 338])]
        nodes += [border(s, 2.0, orange) for s in ("s1", "s2", "s3")]
        want = [{"tiling": {"windows": 3, "outer": 12, "inner": 12, "border": 2, "accent": "#f59e0b"}}]
        self.assertEqual(Asserts.check(self, want, snap(nodes=nodes), take), [])
        wide = [{"tiling": {"windows": 3, "outer": 32, "inner": 24, "border": 6, "accent": "#f59e0b"}}]
        red = Asserts.check(self, wide, snap(nodes=nodes), take)
        self.assertTrue(any("outer gap" in m for m in red) and any("inner gap" in m for m in red) and any("border" in m for m in red), red)
        self.assertTrue(Asserts.check(self, [{"tiling": {"windows": 4}}], snap(nodes=nodes), take))

    def test_the_tiling_assert_filled_reds_a_tile_whose_surface_does_not_fill_its_box(self):
        """dj1-4: a tile that grew showed its old buffer in the top half and a grey box below, until the take ended."""
        take = Take()
        take.services = types.SimpleNamespace(tiling_output="HEADLESS-3")

        def nodes(surface):
            return [
                {"id": "s2", "kind": "surface", "owner": "tiling", "rects": {"HEADLESS-3": surface}},
                {"id": "tc-s2", "kind": "group", "owner": "tiling", "rects": {"HEADLESS-3": [648, 14, 618, 692]}},
            ]

        want = [{"tiling": {"windows": 1, "filled": True}}]
        self.assertEqual(Asserts.check(self, want, snap(nodes=nodes([648, 14, 618, 692])), take), [])
        red = Asserts.check(self, want, snap(nodes=nodes([648, 14, 618, 338])), take)
        self.assertTrue(any("s2" in m and "box" in m for m in red), red)

    def test_the_tray_assert_reads_the_clock_of_the_tray(self):
        take = Take()
        tray = lambda text: [{"id": "xp-tray-1", "kind": "group", "owner": "xp", "meta": {"text": text}}]  # noqa: E731
        want = [{"tray": ["7:42 AM"]}]
        self.assertEqual(Asserts.check(self, want, snap(nodes=tray("7:42 AM")), take), [])
        self.assertTrue(Asserts.check(self, want, snap(nodes=tray("4:07 PM")), take))

    def test_the_xp_demo_follows_the_spawn_of_xp(self):
        """Owner 12-14 (0:54, 1:42): xp came at 0:54 and was shown at 1:42, with the tiling desktop between the two."""
        beats = playbook.load()["beats"]
        spawn = next(i for i, b in enumerate(beats) if any(s.get("tool") == "construct__cube__open" for st in b["stages"] for s in st.get("steps") or []))
        self.assertEqual(beats[spawn + 1]["look"], "xp")
        self.assertEqual([b["id"] for b in beats], list(range(1, len(beats) + 1)))

    def test_the_tiling_beat_counts_the_windows_that_the_xp_beat_left(self):
        """The Notepad of the xp beat stays open: the windows that no later beat may lose are taken down after it."""
        last = self.beats()[4]["stages"][-1]
        self.assertIn({"windows": {"remember": "take"}}, last["assert"])

    def test_the_tiling_beat_tiles_three_windows_in_one_by_one_and_edits_the_config(self):
        steps = self.steps(5)
        gives = [s for s in steps if s["do"] == "give"]
        self.assertGreaterEqual(len(gives), 2, "the voice gives the first window, two more tile in")
        edits = [s for s in steps if s["do"] == "config"]
        self.assertEqual(len(edits), 1, "one live edit of the plain-text config")
        stages = self.beats()[5]["stages"]
        counts = [c["tiling"]["windows"] for st in stages for c in st["assert"] if "tiling" in c and "windows" in c["tiling"]]
        self.assertEqual(sorted(set(counts)), [1, 2, 3])
        edited = [c["tiling"] for st in stages for c in st["assert"] if "tiling" in c and c["tiling"].get("border", 2) != 2]
        self.assertTrue(edited and edited[0]["outer"] != 12 and edited[0]["accent"], edited)

    def test_a_dark_switch_fades_over_half_a_second_and_never_jumps(self):
        fade = [(5.0 + k / 30, 9.0) for k in range(21)]
        self.assertEqual(playbook.fade_red(fade, 5.0), [])
        jump = [(5.0, 160.0)] + [(5.0 + k / 30, 0.0) for k in range(1, 21)]
        self.assertTrue(any("jump" in m for m in playbook.fade_red(jump, 5.0)))
        short = [(5.0 + k / 30, 9.0) for k in range(6)] + [(5.0 + k / 30, 0.0) for k in range(6, 21)]
        self.assertTrue(any("0.5 s" in m for m in playbook.fade_red(short, 5.0)))

    def test_the_move_into_tiling_and_back_is_a_flight_through_the_space(self):
        """Dm-22 under spec r2 P1 (dj2-1): the voice spawns the tiling view as a pane in the space, pane.fly flies in
        (take-metrics cause 1: a click on a manager pane goes into its output, D69, and never reaches the construct)
        and the fly-out key flies back out; both moves are marked in the take and neither dissolves."""
        stages = self.beats()[5]["stages"]
        said = [s for st in stages for s in st.get("steps") or [] if s["do"] == "say"]
        self.assertEqual([(s["tool"], s["args"]) for s in said][0], ("construct__pane__manager", {"manager": "tiling", "size": [1280, 720]}))
        marked = {st["mark"]: st for st in stages if st.get("mark")}
        self.assertEqual(sorted(marked), ["tiling.in", "tiling.out"])
        self.assertEqual(marked["tiling.in"]["steps"][0], {"do": "call", "client": "construct", "method": "pane.fly", "params": {"name": "tiling", "ms": 1400}})
        self.assertIn({"do": "key", "keys": "Alt+Escape"}, marked["tiling.out"]["steps"])

    def test_a_fly_out_that_steps_by_more_than_a_third_of_the_picture_is_a_pop_in_beats_3_4_6(self):
        spans = [{"beat": 3, "start": 0.0, "end": 20.0}, {"beat": 4, "start": 20.0, "end": 40.0}, {"beat": 6, "start": 40.0, "end": 60.0}, {"beat": 5, "start": 60.0, "end": 80.0}]
        steps = [(5.0, 21.0), (6.0, 46.0), (25.0, 46.0), (45.0, 53.0), (65.0, 46.0)]
        pops = playbook.pop_red(steps, spans)
        self.assertEqual([p.split(",")[0] for p in pops], ["beat 3", "beat 4", "beat 6"], pops)

    def test_a_fade_names_every_jump_after_the_switch(self):
        steps = [(10.0 + k / 30, 40.0) for k in range(5)] + [(11.0, 2.0)]
        jumps = [line for line in playbook.fade_red(steps, 10.0, minimum=0.1) if "jumps" in line]
        self.assertEqual(len(jumps), 5, jumps)

    def test_the_mark_of_a_menu_step_is_the_frame_of_its_click(self):
        """The film of 12-24, 89.27 s: the mark stood one frame after the click, and the Notepad opened in the frame of the click."""
        clicked = []
        t = types.SimpleNamespace(chapter_frames=100, frame=7, reach=lambda *a: None)
        t.click = lambda: (clicked.append(t.frame), setattr(t, "frame", t.frame + 1))
        take = types.SimpleNamespace(t=t, marks={}, item=lambda name: (1, 2))
        playbook.Take.step(take, {"do": "menu", "item": "Notepad", "mark": "notepad.open"})
        self.assertEqual((clicked, take.marks), ([7], {"notepad.open": 107}))

    def test_the_pop_of_a_window_that_opens_whole_is_allowed_and_no_other(self):
        """Xp-65: the real XP maps a window whole, in one frame; the pop check is for camera motion (dm-2, dm-9). The steps that
        open the Control Panel and the Notepad in beat 4 mark their pop, which allows it for 0.1 s; a pop 0.2 s later is red."""
        spans = [{"beat": 5, "start": 100.0, "end": 140.0}]
        allowed = [(120.0, 120.0 + playbook.POP_ALLOWED["notepad.open"])]
        self.assertEqual(playbook.POP_ALLOWED, {"notepad.open": 0.1, "control.open": 0.1})
        self.assertEqual(playbook.pop_red([(120.0, 60.0)], spans, allowed=allowed), [])
        self.assertEqual(playbook.pop_red([(120.0 - 1 / playbook.FPS, 60.0)], spans, allowed=allowed), [])
        self.assertEqual(len(playbook.pop_red([(120.0 - 2 / playbook.FPS, 60.0)], spans, allowed=allowed)), 1)
        self.assertEqual(len(playbook.pop_red([(120.2, 60.0)], spans, allowed=allowed)), 1)
        self.assertEqual(len(playbook.pop_red([(120.0, 60.0)], spans)), 1)
        marks = {st["name"]: s["mark"] for b in playbook.load()["beats"] if b["id"] == 4 for st in b["stages"] for s in st["steps"] if s["do"] == "menu"}
        self.assertEqual(marks, {"Open the Control Panel": "control.open", "Start the Notepad": "notepad.open"})

    def test_a_pop_in_beat_4_is_red_and_a_hard_cut_into_tiling_is_not_a_fade(self):
        spans = [{"beat": 4, "start": 10.0, "end": 40.0}]
        self.assertEqual(len(playbook.pop_red([(13.9, 82.0)], spans)), 1)
        cut = [(15.4, 2.0), (15.47, 30.0)] + [(15.5 + k / 30, 10.0 if k < 12 else 0.0) for k in range(30)]
        self.assertTrue(playbook.fade_red(cut, 15.47, minimum=0.5))
        dissolve = [(15.47 + k / 30, 6.0) for k in range(24)] + [(16.5, 0.0)]
        self.assertEqual(playbook.fade_red(dissolve, 15.47, minimum=0.5), [])

    def test_a_stage_marks_its_first_frame_and_never_dissolves_the_chunk(self):
        take = types.SimpleNamespace(t=types.SimpleNamespace(chapter_frames=300, frame=0, dissolve_frames=None), marks={})
        playbook.Take.begin_stage(take, {"mark": "tiling.in"})
        self.assertEqual(take.marks, {"tiling.in": 300})
        self.assertIsNone(take.t.dissolve_frames, "P1: no dissolve into a stage")

    def test_a_setting_is_a_cue_of_the_recording_dm_27(self):
        """The plugins fade to dark with the clock of the recording only when the change reaches them inside it: the file is saved
        quietly and the event is a cue of the chunk, so that the first frame shows the fade begin, whatever the plugins did
        before the recording started."""
        calls, cues = [], []
        t = types.SimpleNamespace(chapter_frames=300, frame=0, flush=lambda label="": None, cue=lambda m, p, frame=None: cues.append((m, p)))
        take = types.SimpleNamespace(t=t, marks={}, S=types.SimpleNamespace(ctl=lambda *a: calls.append(a)))
        playbook.Take.step(take, {"do": "setting", "key": "appearance.dark", "value": True})
        self.assertEqual(calls, [("set", "--quiet", "appearance.dark", "true")])
        self.assertEqual(cues, [("events.emit", {"event": "setting.changed", "data": {"key": "appearance.dark", "value": True}})])
        self.assertEqual(take.marks, {"appearance.dark": 300})

    def test_beat_6_shows_construct_tiling_and_mc_dark_and_xp_in_luna(self):
        beat = self.beats()[6]
        self.assertLessEqual({"mc", "tiling"}, set(beat.get("uses") or []))
        outputs = {c["capture"].get("output") for st in beat["stages"] for c in st["assert"] if "capture" in c}
        self.assertLessEqual({"mc", "tiling"}, outputs, "the dark pages of mc and tiling are read on their outputs, the camera stays in the space")
        names = {c["capture"]["name"]: c["capture"] for st in beat["stages"] for c in st["assert"] if "capture" in c}
        self.assertTrue(any("dark" in n and c.get("luma", {}).get("max") for n, c in names.items()), names)
        self.assertTrue(any("luna" in n and c.get("luma", {}).get("min") for n, c in names.items()), names)

    def test_the_burn_ends_the_take_with_ashes_a_closing_caption_and_no_restore(self):
        text = (ROOT / "demo" / "playbook.yaml").read_text()
        self.assertNotIn("method: restore", text)
        steps = self.steps(9)
        self.assertTrue(any(s.get("closing") == "That was a morning with chora." for s in steps), steps)
        self.assertEqual(playbook.closing_cover([{"text": "x", "start": 10.0}], 14.0), [(10.0, 14.0)])

    def test_the_four_static_stretches_of_the_r3_take_wait_one_second_less(self):
        stages = {st["name"]: st for beat in playbook.load()["beats"] for st in beat["stages"]}

        def waits(name):
            return sum(float(s["seconds"]) for s in stages[name]["steps"] if s["do"] == "wait" and "until" not in s)

        self.assertLessEqual(waits("The person says yes"), 2.0)
        self.assertLessEqual(waits("Stop the recording"), 0.6)
        self.assertLessEqual(waits("Open the Start menu"), 1.0)
        self.assertLessEqual(waits("Open the Control Panel"), 1.2)


class Recorder:
    """A tour harness that only notes the names of the calls."""

    def __init__(self):
        self.names = []

    def __getattr__(self, name):
        return lambda *a, **k: self.names.append(name)


class Steps(unittest.TestCase):
    def take(self):
        take = object.__new__(playbook.Take)
        take.t = Recorder()
        return take

    def test_no_step_cuts_the_take(self):
        """One take, no cut (design/demo-playbook.md): the motion after a key or a drop is the show."""
        take = self.take()
        take.step({"do": "key", "keys": "Alt+Escape"})
        take.release()
        self.assertNotIn("cut", take.t.names)


class Pulled(unittest.TestCase):
    """The pull-out of a window from its face, as the readings of the take have it (owner 12-14, 0:59)."""

    def red(self, *readings):
        """The mismatches of readings of (left edge or None, plane opacity or None, pane opacity or None)."""
        rows = [(k / 10, left and [left, 200, 300, 200], plane, pane) for k, (left, plane, pane) in enumerate(readings)]
        check = playbook.a_pulled(types.SimpleNamespace(trace=rows), {"window": "sunset", "once": True, "step_px": 150})
        return check(snap())

    def test_a_window_that_goes_from_its_plane_to_its_pane_is_one_window(self):
        self.assertEqual(self.red((None, 1.0, None), (None, 1.0, None), (400, None, 1.0), (380, None, 1.0)), [])

    def test_a_ghost_on_the_face_is_red(self):
        self.assertIn("its plane and its pane", " ".join(self.red((None, 1.0, None), (400, 1.0, 1.0), (380, None, 1.0))))

    def test_a_window_that_shows_nowhere_is_red(self):
        self.assertIn("nothing", " ".join(self.red((None, 1.0, None), (400, None, 0.0), (380, None, 1.0))))


class Waits(unittest.TestCase):
    """A wait names the state it waits for: a scene that has not begun to move is still too."""

    def take(self, readings):
        """A take whose scene never moves and whose cube and windows are those of `readings`, one per tenth of a second."""
        take = object.__new__(playbook.Take)
        take.screen = "screen"
        now = {"n": 0}

        class Clock:
            def wait(self, seconds):
                now["n"] += 1

            def flush(self, what):
                pass

        def reading():
            return readings[min(now["n"], len(readings)) - 1]

        take.t = Clock()
        take.S = types.SimpleNamespace(
            query=lambda selector: reading().get("nodes", []),
            call=lambda client, method, params=None: {"faces": reading().get("faces", [])},
        )
        return take, now

    def test_still_waits_for_the_faces_to_be_up(self):
        up, starting = {"health": "up"}, {"health": "starting"}
        readings = [{}] * 5 + [{"faces": [up, starting]}] * 5 + [{"faces": [up, up]}]
        take, now = self.take(readings)
        take.wait_until("still", 4.0, {"faces": 2})
        self.assertGreaterEqual(now["n"], 11, "the wait passed before the manager was on every face")

    def test_still_waits_for_the_window_with_its_picture(self):
        def window(size):
            return {"nodes": [{"id": "s4", "owner": "construct", "surface": {"app_id": "foot", "size": size}}]}

        take, now = self.take([{}] * 5 + [window(None)] * 5 + [window([640, 480])])
        take.wait_until("still", 4.0, {"window": "foot"})
        self.assertGreaterEqual(now["n"], 11, "the wait passed before the window had a picture")

    def test_a_program_that_starts_slower_than_the_take_runs_is_waited_for(self):
        """A check draws no pictures: its 4 s are over before the terminal of beat 3 has started."""
        window = {"nodes": [{"id": "s4", "owner": "construct", "surface": {"app_id": "foot", "size": [640, 480]}}]}
        take, now = self.take([{}] * 45 + [window])
        take.wait_until("still", 4.0, {"window": "foot"})
        self.assertGreaterEqual(now["n"], 46)

    def test_a_state_that_never_comes_is_red_and_named(self):
        take, _ = self.take([{}])
        with mock.patch.object(playbook, "PATIENCE", 0.2), self.assertRaisesRegex(RuntimeError, "faces"):
            take.wait_until("still", 1.0, {"faces": 4})


class Answers(unittest.TestCase):
    """The question of the helper takes no click in its first moments, so that nobody says yes to a card that just came."""

    def clicks(self, ignored):
        """How often the take clicks on a card that ignores the first `ignored` clicks."""
        take, clicks = object.__new__(playbook.Take), []
        take.t = types.SimpleNamespace(click=lambda: clicks.append(1), flush=lambda what: None)
        shown = lambda: ["hud-card"] if len(clicks) <= ignored else []  # noqa: E731
        take.S = types.SimpleNamespace(call=lambda client, method: {"shown": shown()})
        take.click_the_card()
        return len(clicks)

    def test_a_click_that_came_too_soon_comes_again(self):
        self.assertEqual([self.clicks(0), self.clicks(1)], [1, 2])

    def test_a_question_that_stays_is_red(self):
        with mock.patch.object(playbook, "PATIENCE", 0.2), self.assertRaisesRegex(RuntimeError, "stays"):
            self.clicks(1000)


class Killed(unittest.TestCase):
    """A take that is told to end takes its session with it."""

    def test_a_take_that_gets_a_signal_stops_its_session(self):
        code = f"""if True:
            import sys, time
            sys.path[:0] = [{str(ROOT / "demo")!r}, {str(ROOT / "demo" / "tour")!r}]
            import playbook
            playbook.Take = lambda out: type("T", (), {{"stop": lambda self: print("stopped", flush=True)}})()
            playbook.run_beats = lambda *_: (print("runs", flush=True), time.sleep(30))
            playbook.main(["--check"])
        """
        for number in (signal.SIGTERM, signal.SIGHUP):
            take = subprocess.Popen([sys.executable, "-I", "-c", code], stdout=subprocess.PIPE, text=True)
            self.assertEqual(take.stdout.readline(), "runs\n")
            take.send_signal(number)
            out, _ = take.communicate(timeout=20)
            self.assertEqual((out, take.returncode), ("stopped\n", 128 + number))


class Morning(unittest.TestCase):
    def test_beat_1_is_in_the_take_in_the_pane_of_mc(self):
        beat = next(b for b in playbook.load()["beats"] if b["id"] == 1)
        self.assertIn("mc", beat.get("uses") or [])
        for stage in beat["stages"]:
            self.assertNotIn("cell", stage)
            self.assertNotIn("output", stage)

    def test_beat_1_has_no_static_stretch_above_2_s_dj1_9(self):
        """The r5 take stood still from 14.3 to 19.4 s (only the pointer moved): the lint of `quiet` reads the steps."""
        beat = next(b for b in playbook.load()["beats"] if b["id"] == 1)
        self.assertEqual(beat.get("quiet"), 2.0)
        self.assertEqual(playbook.quiet_errors(playbook.load()), [])
        slow = {"beats": [{"id": 1, "quiet": 2.0, "stages": [{"steps": [{"do": "call"}, {"do": "move", "seconds": 3.0}, {"do": "call"}, {"do": "wait", "seconds": 3.0}]}]}]}
        self.assertEqual(len(playbook.quiet_errors(slow)), 2, playbook.quiet_errors(slow))
        quick = {"beats": [{"id": 1, "quiet": 2.0, "stages": [{"steps": [{"do": "call"}, {"do": "move", "seconds": 0.9}, {"do": "call"}, {"do": "wait", "seconds": 0.5}]}]}]}
        self.assertEqual(playbook.quiet_errors(quick), [])

    def test_beat_1_opens_on_its_start_state_not_on_a_stale_page_dj1_1(self):
        """The r5 take opened on "2 entries today, none left." and "Also due", the live page of the clock of the machine, and
        snapped to the lead of the morning at 1.2 s: the first stage judges the screen at its first frame (`start`)."""
        stage = next(b for b in playbook.load()["beats"] if b["id"] == 1)["stages"][0]
        self.assertEqual(playbook.validate(playbook.load()), [])
        start = stage.get("start") or []
        text = next((c["text"] for c in start if "text" in c), {})
        self.assertIn("Record a chora screencast", text.get("has") or [], "the lead that the collector of mc writes")
        self.assertIn("none left", text.get("lacks") or [])

        def line(text):
            return {"id": text, "kind": "text", "owner": "mc", "text": text, "rects": {"HEADLESS-3": [0, 0, 10, 10]}}

        stale = snap(nodes=[line("Record a chora screencast"), line("2 entries today, none left."), line("Also due: Water the plants.")])
        fresh = snap(nodes=[line("Record a chora screencast"), line("3 entries today, the next at 09:30: Standup with the team."), line("Also due: Water the plants.")])
        self.assertTrue(playbook.expect_of(start, Take()).verify(snap(nodes=[line("Record a chora screencast"), line("No briefing yet.")])), "dj2-7: the first frame shows the brief")
        expect = playbook.with_start(playbook.expect_of(stage["assert"][:0] + [{"node": {"absent": ["nothing"]}}], Take()), playbook.expect_of(start, Take()).verify(stale))
        red = expect.verify(fresh)
        self.assertTrue(any("at the first frame" in m and "none left" in m for m in red), red)
        self.assertEqual(playbook.expect_of(start, Take()).verify(fresh), [])

    def test_a_text_assert_reads_the_visible_texts_of_a_look(self):
        def node(text, owner="mc", visible=True):
            return {
                "id": text,
                "kind": "text",
                "owner": owner,
                "text": text,
                "visible": visible,
                "rects": {"MC-1": [0, 0, 9, 9]} if visible else {},
            }

        after = snap(
            nodes=[
                node("3 new"),
                node("Standup with the team"),
                node("Hidden", visible=False),
                node("Elsewhere", owner="xp"),
            ]
        )
        check = Asserts.check
        self.assertEqual(
            check(
                self, [{"text": {"owner": "mc", "has": ["3 new", "Standup with the team"]}}], after
            ),
            [],
        )
        for missing in ("Hidden", "Elsewhere"):
            self.assertTrue(
                check(self, [{"text": {"owner": "mc", "has": [missing]}}], after), missing
            )


class Captions(unittest.TestCase):
    SPANS = [
        {
            "beat": 1,
            "title": "Morning brief",
            "line": "the content shapes the view, voice first",
            "start": 0.0,
            "end": 20.0,
        },
        {
            "beat": 2,
            "title": "Agent asks first",
            "line": "it asks: 'yes' or no",
            "start": 20.0,
            "end": 41.5,
        },
    ]

    def test_each_beat_shows_its_caption_from_its_start(self):
        with tempfile.TemporaryDirectory() as work:
            graph = playbook.caption_filter(self.SPANS, [], work)
            self.assertEqual(graph.count("drawtext="), 4)
            self.assertIn("between(t,0.000,", graph)
            self.assertIn("between(t,20.000,", graph)
            texts = sorted(pathlib.Path(work).glob("*.txt"))
            self.assertIn("it asks: 'yes' or no", [t.read_text() for t in texts])

    def test_a_spoken_sentence_is_shown_while_it_is_said(self):
        with tempfile.TemporaryDirectory() as work:
            graph = playbook.caption_filter(
                [], [{"text": "open a tiling desktop", "start": 30.0}], work
            )
            self.assertEqual(graph.count("drawtext="), 1)
            self.assertIn("between(t,30.000,", graph)

    def test_a_spoken_sentence_goes_when_the_next_one_starts(self):
        said = [{"text": "open a terminal", "start": 30.0}, {"text": "and a browser", "start": 31.5}]
        with tempfile.TemporaryDirectory() as work:
            graph = playbook.caption_filter([], said, work)
        self.assertIn("between(t,30.000,31.500)", graph)
        self.assertIn("between(t,31.500,34.500)", graph)

    def test_a_spoken_sentence_stands_beside_the_title_of_its_beat(self):
        """The film of 12-23, 158 s: the sentence lay on the title; of 12-24, 158 s: it lay on the last line of the
        fact that it asked for. It stands in the row of the title, at the right edge. A letter is half an em wide."""
        self.assertRegex(self.box("Agent", "Hello.", "said"), r"x=w-text_w-48:y=h-226")
        self.assertRegex(self.box("Agent", "Hello.", "title"), r"x=48:y=h-226")
        for beat in playbook.load()["beats"]:
            title = beat["caption"]["title"]
            for step in (s for stage in beat["stages"] for s in stage.get("steps") or [] if s["do"] == "say"):
                width = sum(
                    len(words) * int(re.search(r"fontsize=(\d+)", part)[1]) / 2
                    + 2 * int(re.search(r"boxborderw=\d+\|(\d+)", part)[1])
                    for words in [title, step["text"] + "  "]
                    for part in [self.box(title, step["text"], "title" if words == title else "said")]
                )
                self.assertLess(width, 1280 - 2 * 48, (title, step["text"]))

    def test_the_captions_leave_room_for_the_card_of_a_notice(self):
        """The film of 12-24, 23 to 28 s: the line of beat 3 lay over the card "Screencast saved", and the sentence of the person
        touched it. The card of the space is 71 px high, 104 px over the lower edge (its look), and starts at x 845."""
        values = (ROOT / "plugins/chora-notify/looks/construct/values.yaml").read_text()
        top = int(re.search(r"margin: \[\d+, (\d+)\]", values)[1]) + 71
        said = self.box("Agent", "Hello.", "said")
        size, up = (int(re.search(rf"{key}(\d+)", said)[1]) for key in ("fontsize=", "y=h-"))
        self.assertGreaterEqual(up - size * 1.2 - 12, top, "the sentence stands over the card")
        for beat in playbook.load()["beats"]:
            line = beat["caption"]["line"]
            self.assertLessEqual(48 + len(line) * 11 + 18, 845, line)

    def box(self, title, said, name):
        """The filter part of the box `name` of a beat with this title in which the person says `said`."""
        with tempfile.TemporaryDirectory() as work:
            graph = playbook.caption_filter([self.SPANS[0] | {"title": title}], [{"text": said, "start": 2.0}], work)
        return next(p for p in graph.split("drawtext=") if f"{name}-0.txt" in p)

    def test_the_caption_of_a_beat_stands_above_the_label_of_the_face(self):
        """The label of the face starts 112 px above the lower edge of a screen of 720 px."""
        with tempfile.TemporaryDirectory() as work:
            graph = playbook.caption_filter(self.SPANS[:1], [], work)
        line = next(p for p in graph.split("drawtext=") if "fontsize=22" in p)
        self.assertGreaterEqual(int(re.search(r"y=h-(\d+)", line)[1]) - 22 - 10, 112)

    def test_the_spans_of_the_beats_come_from_their_frames(self):
        results = [
            {"beat": 1, "caption": {"title": "a b", "line": "l"}, "frames": [0, 300]},
            {"beat": 2, "caption": {"title": "c d", "line": "m"}, "frames": [300, 450]},
        ]
        spans = playbook.caption_spans(results, 30)
        self.assertEqual(
            [(s["beat"], s["start"], s["end"]) for s in spans], [(1, 0.0, 10.0), (2, 10.0, 15.0)]
        )


class Pace(unittest.TestCase):
    def test_a_take_of_86_seconds_is_too_fast(self):
        doc = playbook.load()
        self.assertTrue(playbook.pace_red(86, doc))
        self.assertEqual(playbook.pace_red(200, doc), [])
        self.assertTrue(playbook.pace_red(300, doc))


class Tiling(unittest.TestCase):
    """Dm-23: the tiling output of the take shows its wallpaper and its bar, so chora-tiling starts with its companions."""

    def test_a_fresh_terminal_greets_with_the_readme_and_stays_a_shell(self):
        """The film of 12-24: the terminal of the space was an empty dark sheet, and the beat in xp types into it."""
        import services

        with tempfile.TemporaryDirectory() as scene:
            home = services.Services(types.SimpleNamespace(env={}), scene, "/bin").dir
            lines = pathlib.Path(home, "foot", "foot.ini").read_text().splitlines()
            shell = next(line.partition("=")[2] for line in lines if line.startswith("shell="))
            seen = subprocess.run(shlex.split(shell), input="echo typed\n", capture_output=True, text=True, timeout=20).stdout
        self.assertIn("chora is a Wayland compositor", seen)
        self.assertIn("typed", seen.splitlines())
        self.assertLessEqual(max(map(len, seen.splitlines())), 72, "the terminal of the space breaks the line in a word")

    def test_the_tiling_service_starts_the_companions(self):
        import services

        with tempfile.TemporaryDirectory() as config, tempfile.TemporaryDirectory() as scene:
            os.makedirs(f"{config}/chora")
            session = types.SimpleNamespace(env={"XDG_CONFIG_HOME": config, "CHORA_SOCKET": "x"})
            s = services.Services(session, scene, "/bin")
            spawned = []
            s.spawn = lambda argv, log, env=None: spawned.append((argv, env))
            s.s = types.SimpleNamespace(env=session.env, ctl=lambda *a, **k: '{"name": "HEADLESS-3"}', query=lambda *a, **k: [1])
            s.start_tiling()
            self.assertEqual(spawned, [], "the voice spawns the tiling pane through the setting `managers` of the construct")
            with open(f"{config}/tiling.env", encoding="utf-8") as f:
                env = dict(line.rstrip("\n").split("=", 1) for line in f)
            self.assertTrue(env["CHORA_FLAVOR_DIR"].endswith("flavors/tiling"), "the bar scripts find no flavor folder")
            self.assertTrue(env["PATH"].lstrip("'").startswith(f"{scene}/stub:/bin:"), "the bar finds no stand-in wpctl and date first: it says No sound and the wall clock (dj1-8)")
            manager = (ROOT / "demo" / "scene-cube.sh").read_text()
            self.assertIn("tiling: sh $repo/demo/manager.sh $config tiling chora-tiling", manager)

    def test_the_bar_of_the_take_reads_the_clock_of_the_take(self):
        """dj1-8: the clock module of waybar reads the wall clock of the machine; the take wants its one time of day, so the config
        folder of the tiling service holds a waybar.json that swaps the module for one that runs `date` (the stand-in of the take)."""
        import services

        with tempfile.TemporaryDirectory() as config, tempfile.TemporaryDirectory() as scene:
            os.makedirs(f"{config}/chora")
            session = types.SimpleNamespace(env={"XDG_CONFIG_HOME": config, "CHORA_SOCKET": "x"})
            s = services.Services(session, scene, "/bin")
            s.spawn = lambda argv, log, env=None: None
            s.s = types.SimpleNamespace(env=session.env, ctl=lambda *a, **k: '{"name": "HEADLESS-3"}', query=lambda *a, **k: [1])
            s.start_tiling()
            with open(f"{s.dir}/chora/tiling/waybar.json", encoding="utf-8") as f:
                over = json.load(f)
            self.assertEqual(over["modules-center"], ["custom/clock"])
            self.assertIn("date", over["custom/clock"]["exec"])
            self.assertIn("%H:%M", over["custom/clock"]["exec"])
            self.assertNotIn("xp", over["custom/looks"]["exec"], "dj2-17: the Looks word of the rice bar is the plain word, not the list of the looks that run")
            self.assertIn("Looks", over["custom/looks"]["exec"])


class OneSystem(unittest.TestCase):
    """Every program of the take reads the one file of the system settings (chora/settings.yaml), also the looks and
    services that the take starts with a config folder of their own: dark mode switches every look at once."""

    def test_the_services_read_the_settings_of_the_session(self):
        import services

        with tempfile.TemporaryDirectory() as config, tempfile.TemporaryDirectory() as scene:
            os.makedirs(f"{config}/chora")
            with open(f"{config}/chora/settings.yaml", "w") as f:
                f.write("appearance:\n  dark: false\n")
            session = types.SimpleNamespace(env={"XDG_CONFIG_HOME": config, "CHORA_SOCKET": "x"})
            s = services.Services(session, scene, "/bin")
            with open(os.path.join(s.env["XDG_CONFIG_HOME"], "chora", "settings.yaml")) as f:
                self.assertIn("dark: false", f.read())


class CardWords(unittest.TestCase):
    """dj3a-2, dj3b-20: the cards of the take speak plain words, never a call, a path or a command line."""

    def test_a_card_with_a_call_a_path_or_a_flag_is_red(self):
        for bad in [
            'construct.cube.open {"faces":4}',
            "Shall I start the program /opt/pw-browsers/chromium-1243/chrome-linux64/chrome --no-sandbox?",
            "call the method screencast.start of the client mc",
            "file:///srv/site/docs/",
            "chrome --disable-gpu",
        ]:
            self.assertTrue(playbook.card_plain_errors(bad), bad)

    def test_plain_words_pass(self):
        for good in [
            "Shall I open a cube with 4 faces?",
            "Shall I start the program browser?",
            "Atlas wants to write the file notes.txt.",
            "Press Alt+y for yes or Alt+n for no. Yes/No",
            "Record a screencast of the screen",
        ]:
            self.assertEqual(playbook.card_plain_errors(good), [], good)

    def test_the_cards_check_reads_what_was_seen_at_the_answer(self):
        take = Take()
        take.card_texts = ['Shall I run construct.cube.open {"faces":4}?']
        errors = playbook.a_cards(take, "plain")(snap())
        self.assertTrue(errors, errors)
        self.assertEqual(take.card_texts, [])
        self.assertEqual(playbook.a_cards(take, "plain")(snap()), [])

    def test_an_answer_that_read_no_card_is_red(self):
        take = Take()
        take.card_texts = [""]
        self.assertTrue(playbook.a_cards(take, "plain")(snap()))


class Notes(unittest.TestCase):
    """dj1-4: the chora page of beat 5 grows with its tile: a tile that fills a column showed the page in its upper part and a dark void
    below, which read as a grey tile."""

    def bars(self, lines):
        import contextlib
        import io

        import content

        content.cells = lambda: (60, lines)
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            content.notes()
        return sum(1 for line in out.getvalue().split("\n") if "\u2581" in line or "\u2588" in line)

    def test_the_bars_fill_the_rows_of_a_taller_pane(self):
        self.assertEqual(self.bars(20), 4, "a pane of the size of a half column keeps its four rows of bars")
        self.assertGreaterEqual(self.bars(40), 12, "a pane that fills the column fills it with bars, not with a dark void")


class Editing(unittest.TestCase):
    """dm-24: the editor of beat 5 is key-driven (demo/content.py edit): the config is typed, never shown as a still."""

    CONFIG = "look:\n  gap_outer: 12\n  gap_inner: 12\n  # border: the width\n  border: 2\n  palette: {}\n"

    def editor(self, directory):
        import content

        path = os.path.join(directory, "chora-tiling.yaml")
        with open(path, "w", encoding="utf-8") as f:
            f.write(self.CONFIG)
        return content, content.Editor(path), path

    def test_the_keys_search_insert_and_write(self):
        with tempfile.TemporaryDirectory() as d:
            content, editor, path = self.editor(d)
            for ch in "/border:\rA\x7f4":
                editor.key(ch)
            self.assertEqual((editor.mode, editor.row), ("INSERT", 4), "the search skips the comment and A inserts")
            for ch in "\x1b:w\r":
                editor.key(ch)
            self.assertEqual(editor.mode, "NORMAL")
            with open(path, encoding="utf-8") as f:
                self.assertIn("  border: 4\n", f.read())
            self.assertIn("written", editor.message)

    def test_the_plan_types_every_value_over_the_old_one(self):
        plan = playbook.edit_plan(self.CONFIG, {"gap_outer": 32, "palette": {"accent": "#f59e0b"}})
        typed = "".join(text if kind == "type" else {"BackSpace": "<"}.get(text, "") for kind, text in plan)
        self.assertIn("/gap_outer:\rA<<32", typed)
        self.assertIn("/palette:\rA<<{accent: '#f59e0b'}", typed)
        self.assertEqual(plan[-1], ("key", "Escape"))

    def test_a_pane_that_shows_code_opens_the_file_with_colon_e(self):
        with tempfile.TemporaryDirectory() as d:
            _, _, path = self.editor(d)
            pid, fd = pty.fork()
            if pid == 0:
                os.execvp("python3", ["python3", "-I", str(ROOT / "demo" / "content.py"), "--follow", "code", str(ROOT / "crates/chora-kit/src/wobbly.rs")])
            try:
                fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 80, 640, 408))
                read_until(fd, 1.5)
                os.write(fd, f":e {path}\r/gap_inner:\rA\x7f\x7f24\x1b:w\r".encode())
                shown = read_until(fd, 2.5)
                self.assertIn("\x1bPq", shown, "the editor is a sixel picture")
            finally:
                os.kill(pid, signal.SIGKILL)
                os.waitpid(pid, 0)
                os.close(fd)
            with open(path, encoding="utf-8") as f:
                self.assertIn("  gap_inner: 24\n", f.read())

    LONG = "look:\n  # The bar, the launcher, the terminal and the editor take the colours: chora-tiling writes them at a start and a reload, at most 16 of them.\n  gap_outer: 12\n  palette: {accent: '#6366f1', accent_2: '#ec4899', line: '#64748b'}\n"

    def long_editor(self, directory, row, col=0):
        import content

        path = os.path.join(directory, "long.yaml")
        with open(path, "w", encoding="utf-8") as f:
            f.write(self.LONG)
        editor = content.Editor(path)
        editor.row, editor.col = row, col
        return content, editor

    def test_a_long_line_stays_inside_the_pane_and_the_view_never_scrolls_sideways(self):
        """dj2-5: the lines of the config run past the tile edge and the view scrolled sideways, so the live edit could not be read. A pane of
        the width of the tile in beat 5 (a bit more than 30 columns of the large type) shows every line whole, wrapped: no bright pixel of text
        on the last column of the picture, and the cursor at the end of the longest line leaves the line whole, in rows."""
        with tempfile.TemporaryDirectory() as d:
            for row, col in ((1, 0), (1, 150), (3, 60)):
                content, editor = self.long_editor(d, row, col)
                image = content.edit_picture(editor, (600, 420))
                height = image.size[1]
                top, bar = round(content.FONT_PIXELS * 1.4), height - 2 * round(content.FONT_PIXELS * 1.4)
                edge = image.crop((599, top, 600, bar)).convert("L")
                self.assertLess(max(edge.getdata()), 100, f"row {row}, col {col}: text runs to the right edge of the pane")
            content, end = self.long_editor(d, 1, 150)
            rows, at = content.edit_rows(end, 34)
            self.assertEqual("".join(piece for index, _, piece in rows if index == 1), end.lines[1], "the line is whole, in rows")
            self.assertLessEqual(rows[at][1], 150 - 0)
            self.assertLess(150 - rows[at][1], 34, "the cursor is in its row")
            self.assertEqual(content.wrapped("abcdefgh", 3), ["abc", "def", "gh"])

    def test_light_text_on_a_dark_pane_has_an_x_height(self):
        from PIL import Image, ImageDraw, ImageFont

        image = Image.new("RGB", (400, 120), (26, 27, 38))
        ImageDraw.Draw(image).text((10, 40), "morning", font=ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf", 28), fill=(192, 202, 245))
        self.assertGreaterEqual(playbook.x_height(image, [0, 0, 1, 1], light=True), 14)
        self.assertLess(playbook.x_height(image, [0, 0, 1, 1], light=True), 20)

    def test_the_seat_ahead_holds_the_note_that_is_asked_for(self):
        panes = [{"name": "foot", "surface": "s1"}, {"name": "one-scene"}, {"name": "looks", "surface": None}]
        ring = {"seats": ["foot", "one-scene", "looks"], "front": 1}
        session = types.SimpleNamespace(call=lambda *_: {"cylinders": [ring], "panes": panes})
        take = types.SimpleNamespace(S=session, surface=lambda app: {"foot-app": "s1"}.get(app))
        red = lambda **arg: playbook.a_cylinder(take, arg)(None)  # noqa: E731
        self.assertEqual(red(front="one-scene", taken=["foot-app", "one-scene", "looks"]), [], "a note has no window")
        self.assertEqual(len(red(front="looks")), 1)
        self.assertEqual(len(red(front="foot-app")), 1)

    def test_a_fade_is_on_its_way_in_the_gaps_and_in_the_ring(self):
        before = {"sizes": {"tc-a": (100, 80)}, "rings": {"tb-a": "#334155"}}
        late = {"sizes": {"tc-a": (140, 100)}, "rings": {"tb-a": "#64748b"}}
        mid = {"sizes": {"tc-a": (118, 90)}, "rings": {"tb-a": "#4a5a6e"}}
        self.assertTrue(playbook.faded(before, [before, mid, late], late))
        self.assertFalse(playbook.faded(before, [before, late], late), "at once: the gaps are there already")
        half = {**mid, "rings": before["rings"]}
        self.assertFalse(playbook.faded(before, [half, late], late), "the ring changed at once")
        after = {**late, "rings": mid["rings"]}
        self.assertTrue(playbook.faded(before, [half, after, late], late), "the ring came after the gaps")

    def test_beat_4_types_the_config_before_the_reload(self):
        beat = next(b for b in playbook.load()["beats"] if b["id"] == 5)
        kinds = [s["do"] for st in beat["stages"] for s in st.get("steps", [])]
        self.assertIn("edit", kinds)
        self.assertLess(kinds.index("edit"), kinds.index("config"))
        stage = next(st for st in beat["stages"] if any(s["do"] == "edit" for s in st["steps"]))
        capture = next(a["capture"] for a in stage["assert"] if "capture" in a)
        self.assertGreaterEqual(capture["xheight"]["min"], 14)


class Content(unittest.TestCase):
    """The stand-in programs of the scene redraw at a new size, as a program does (demo/content.py --follow)."""

    def test_a_new_size_draws_the_picture_again(self):
        pid, fd = pty.fork()
        if pid == 0:
            os.execvp(
                "python3",
                ["python3", "-I", str(ROOT / "demo" / "content.py"), "--follow", "mosaic", "7"],
            )
        try:
            fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 80, 0, 0))
            first = read_until(fd, 2)
            fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 30, 100, 0, 0))
            os.kill(pid, signal.SIGWINCH)
            second = read_until(fd, 2)
            self.assertIn("\x1b[2J", first)
            self.assertIn("\x1b[2J", second, "no second picture after SIGWINCH")
        finally:
            os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)
            os.close(fd)


def read_until(fd, seconds):
    out, end = b"", time.time() + seconds
    while time.time() < end:
        ready, _, _ = select.select([fd], [], [], 0.1)
        if ready:
            try:
                out += os.read(fd, 65536)
            except OSError:
                break
    return out.decode(errors="replace")


if __name__ == "__main__":
    unittest.main()
