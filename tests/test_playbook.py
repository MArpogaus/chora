#!/usr/bin/python3
"""Selftest of demo/playbook.py and demo/playbook.yaml, without a session: the file has the nine beats of
design/demo-playbook.md, each with a caption; a beat whose feature is missing is `pending: <backlog id>` and is
reported PENDING (never PASS or FAIL); the asserts of a stage turn red on a wrong scene.

Usage: python3 -I tests/test_playbook.py [-v]
"""

import copy
import fcntl
import os
import pathlib
import pty
import select
import signal
import struct
import sys
import tempfile
import termios
import time
import types
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "demo"))
sys.path.insert(0, str(ROOT / "demo" / "tour"))
sys.path.insert(0, str(ROOT / "tests" / "acts"))

import playbook  # noqa: E402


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
    screen = "HEADLESS-1"
    fill = staticmethod(lambda text: text.replace("{face}", "VIRTUAL-2"))

    def surface(self, app_id, snap=None):
        return {"sunset": "s1"}.get(app_id)

    def menu_rows(self, snap):
        return {n["meta"]["text"] for n in snap.nodes if n["id"].startswith("xp-item-")}


class File(unittest.TestCase):
    def setUp(self):
        self.doc = playbook.load()

    def test_the_file_is_well_formed(self):
        self.assertEqual(playbook.validate(self.doc), [])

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

    def test_the_file_matches_the_design_table(self):
        names = [b["name"] for b in self.doc["beats"]]
        self.assertEqual(len(names), 9)
        text = (ROOT / "demo" / "playbook.yaml").read_text()
        for word in ("Morning", "Fly out", "xp", "Notepad", "Control Panel", "Start"):
            self.assertIn(word, text)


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

    def test_a_blurred_wallpaper_has_no_hard_edge_in_the_clear_rows_of_the_cylinder(self):
        from PIL import Image

        def wallpaper(edge):
            image = Image.new("RGB", (1280, 720))
            for x in range(1280):
                level = 200 - x // 40 - (edge if x >= 916 else 0)
                for y in range(720):
                    image.putpixel((x, y), (level, level, level))
            return image

        rows, x = [0.2, 0.28], [0.05, 0.98]
        self.assertEqual(playbook.row_steps(wallpaper(0), rows, x, 4), [])
        hard = playbook.row_steps(wallpaper(9), rows, x, 4)
        self.assertEqual([(r, at) for r, at, _ in hard], [(0.2, 913), (0.28, 913)], hard)
        for beat in playbook.load()["beats"]:
            for stage in beat.get("stages", []):
                for c in stage["assert"]:
                    if "capture" in c and c["capture"]["name"] in ("cylinder", "panes"):
                        self.assertIn("smooth", c["capture"], c)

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
        self.assertEqual(named, {"first-pane": 14, "second-pane": 14, "third-pane": 14})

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
        self.assertTrue(any("construct-cube-face-0 shows but did not burn" in m for m in missed), missed)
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
        late = film(170, 215, closing=100 + 390)
        self.assertTrue(any("fade to black wants" in m for m in late), late)
        pop = playbook.burn_film_red([(100 + i, 15.0 if i < 215 else 0.0) for i in range(400)], 100, 7000, 1.0, None, fps)
        self.assertTrue(any("in one frame" in m for m in pop), pop)
        self.assertEqual(playbook.burn_film_red([], 100, 7000, 1.0, None, fps), ["no frame of the burn was recorded"])

    def test_the_stages_of_beat_9_record_the_burn_to_its_end_dm_26(self):
        beat = next(b for b in playbook.load()["beats"] if b["id"] == 9)
        steps = [s for stage in beat["stages"] for s in stage.get("steps") or []]
        call = next(i for i, s in enumerate(steps) if s["do"] == "call" and s.get("method") == "burn")
        ms = steps[call]["params"]["duration_ms"]
        waited = sum(s["seconds"] for s in steps[call:] if s["do"] == "wait" and not s.get("closing"))
        self.assertGreaterEqual(waited, ms / 1000 + 1.0)

    def test_beat_9_answers_the_question_of_the_helper_by_the_card_dm_25(self):
        beat = next(b for b in playbook.load()["beats"] if b["id"] == 9)
        stages = beat["stages"]
        steps = [s for stage in stages for s in stage.get("steps") or []]
        self.assertFalse([s for s in steps if s["do"] == "key" and s["keys"] == "Alt+y"], "the card has buttons")
        answer = next(i for i, stage in enumerate(stages) if any(x["do"] == "answer" and x["button"] in (True, "yes") for x in stage.get("steps") or []))
        asserts = stages[answer]["assert"]
        self.assertIn({"answered": True}, asserts)
        self.assertIn({"node": {"absent": ["hud-card"]}}, asserts)
        burn = next(i for i, stage in enumerate(stages) if any(s.get("method") == "burn" for s in stage.get("steps") or []))
        self.assertLess(answer, burn, "the card closes before the burn")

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
        spans = [{"beat": 3, "start": 0.0, "end": 20.0}, {"beat": 4, "start": 20.0, "end": 40.0}]
        steps = [(7.0, 5.0), (7.6, 28.0), (12.6, 62.0), (26.9, 140.0), (27.17, 110.0), (31.0, 90.0)]
        pops = playbook.pop_red(steps, spans)
        self.assertEqual(len(pops), 1, pops)
        self.assertIn("12.60", pops[0])
        flash = playbook.flash_red(steps, spans)
        self.assertEqual(len(flash), 1, flash)
        self.assertEqual(playbook.flash_red([(26.9, 140.0), (31.0, 90.0)], spans), [])
        ramp = [(16.87, 44.0), (16.9, 69.0), (16.93, 82.0), (16.97, 13.0)]
        self.assertEqual(playbook.flash_red(ramp, spans), [])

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


class Showcase(unittest.TestCase):
    """dm-10, dm-12, dm-17: the rice showcase of beat 4, the dark crossfade of beat 6, the ending of beat 9."""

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

    def test_beat_4_tiles_three_windows_in_one_by_one_and_edits_the_config(self):
        steps = self.steps(4)
        gives = [s for s in steps if s["do"] == "give"]
        self.assertGreaterEqual(len(gives), 2, "the voice gives the first window, two more tile in")
        edits = [s for s in steps if s["do"] == "config"]
        self.assertEqual(len(edits), 1, "one live edit of the plain-text config")
        stages = self.beats()[4]["stages"]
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

    def test_beat_6_shows_construct_tiling_and_mc_dark_and_xp_in_luna(self):
        beat = self.beats()[6]
        self.assertLessEqual({"mc", "tiling"}, set(beat.get("uses") or []))
        outputs = {st.get("output") for st in beat["stages"]}
        self.assertLessEqual({"mc", "tiling"}, outputs)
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
            return sum(float(s["seconds"]) for s in stages[name]["steps"] if s["do"] == "wait")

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


class Morning(unittest.TestCase):
    def test_beat_1_is_in_the_take_on_the_screen_of_mc(self):
        beat = next(b for b in playbook.load()["beats"] if b["id"] == 1)
        self.assertIn("mc", beat.get("uses") or [])
        for stage in beat["stages"]:
            self.assertNotIn("cell", stage)
            self.assertEqual(stage.get("output"), "mc")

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
