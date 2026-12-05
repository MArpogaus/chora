#!/usr/bin/python3
"""Selftest of demo/playbook.py and demo/playbook.yaml, without a session: the file has the nine beats of
design/demo-playbook.md, each with a caption; a beat whose feature is missing is `pending: <backlog id>` and is
reported PENDING (never PASS or FAIL); the asserts of a stage turn red on a wrong scene.

Usage: python3 -I tests/test_playbook.py [-v]
"""

import copy
import pathlib
import sys
import types
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "demo"))
sys.path.insert(0, str(ROOT / "demo" / "tour"))
sys.path.insert(0, str(ROOT / "tests" / "acts"))

import playbook  # noqa: E402


def snap(toplevels=(), nodes=(), cube=None):
    nodes = list(nodes)
    return types.SimpleNamespace(toplevels=set(toplevels), nodes=nodes, cube=cube or {}, states={}, by_id=lambda: {n["id"]: n for n in nodes})


class Take:
    """The part of `playbook.Take` that the asserts read, without a session."""

    remembered = {}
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

    def test_beats_1_to_5_7_and_8_are_not_pending(self):
        by_id = {b["id"]: b for b in self.doc["beats"]}
        for n in (1, 2, 3, 4, 5, 7, 8):
            self.assertFalse(by_id[n].get("pending"), n)
            self.assertTrue(by_id[n]["stages"], n)

    def test_the_rest_wait_for_a_backlog_item(self):
        pending = {b["id"]: b["pending"] for b in self.doc["beats"] if b.get("pending")}
        self.assertEqual(sorted(pending), [6, 9])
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
        self.beat(6)["stages"] = self.beat(3)["stages"]
        self.assertTrue(any("beat 6: pending N2 and has stages" in e for e in playbook.validate(self.doc)))

    def test_a_beat_with_no_stage_and_no_pending_is_an_error(self):
        del self.beat(6)["pending"]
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
        self.beat(6)["pending"] = "ZZ99"
        self.assertTrue(any("ZZ99" in e for e in playbook.validate(self.doc)))


def fake_run(code, out):
    return lambda *a, **k: types.SimpleNamespace(returncode=code, stdout=out, stderr="")


OKS = "ok: agenda: the entries\nok: mail: three\nok: lead: Record a chora screencast\nok: card: Start\n"


class Cell(unittest.TestCase):
    """A stage with `cell:` is a gate script with a session of its own (a beat in a look that the take is not in)."""

    def setUp(self):
        self.doc = copy.deepcopy(playbook.load())
        self.stage = next(b for b in self.doc["beats"] if b["id"] == 1)["stages"][0]

    def test_beat_1_is_a_cell_that_names_what_it_shows(self):
        self.assertEqual(self.stage["cell"], "tests/gate-mc-morning.sh")
        self.assertEqual(self.stage["assert"], ["agenda", "mail", "lead", "card"])
        self.assertTrue((ROOT / self.stage["cell"]).exists())

    def test_the_asserts_of_a_cell_are_names_and_the_cell_exists(self):
        self.stage["assert"] = [{"owner": {}}]
        self.assertTrue(any("beat 1 stage 1" in e and "name of an ok line" in e for e in playbook.validate(self.doc)))
        self.stage["assert"] = ["agenda"]
        self.stage["cell"] = "tests/gate-no-such-cell.sh"
        self.assertTrue(any("gate-no-such-cell.sh" in e for e in playbook.validate(self.doc)))

    def test_a_beat_is_cells_or_acts_not_both(self):
        beat = next(b for b in self.doc["beats"] if b["id"] == 1)
        beat["stages"].append(copy.deepcopy(next(b for b in self.doc["beats"] if b["id"] == 3)["stages"][0]))
        self.assertTrue(any("beat 1" in e and "cells or acts" in e for e in playbook.validate(self.doc)))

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
        results = [{"beat": 3, "name": "Fly out", "status": playbook.PASS, "pending": None, "needs": None, "red": [], "stages": [{"stage": 1, "name": "x", "status": playbook.KNOWN, "red": [], "known": "I2: why"}]}]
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
            {"beat": 1, "name": "Morning", "status": playbook.PENDING, "pending": "C0", "needs": "mail", "red": [], "stages": []},
            {"beat": 3, "name": "Fly out", "status": status, "pending": None, "needs": None, "red": [], "stages": [{"stage": 1, "name": "x", "status": status, "red": ["the windows are []"] if status == playbook.FAIL else []}]},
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
        for status, want in (("green", playbook.PASS), ("inv", playbook.PASS), ("RED", playbook.FAIL), ("known", playbook.KNOWN), ("todo", playbook.FAIL)):
            self.assertEqual(playbook.verdict({"status": status}), want, status)

    def test_a_pending_beat_runs_no_session(self):
        doc = {"beats": [{"id": 1, "name": "n", "caption": {"title": "a b", "line": "l"}, "pending": "C0", "needs": "x"}]}
        results = playbook.run_beats(doc, None, set())
        self.assertEqual([r["status"] for r in results], [playbook.PENDING])


class Asserts(unittest.TestCase):
    def check(self, asserts, after, take=None):
        take = take or Take()
        take.remembered = {}
        return playbook.expect_of(asserts, take).verify(after)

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
        self.assertEqual(self.check([{"owner": {"window": "sunset", "look": "xp"}}], snap(nodes=[node])), [])
        self.assertTrue(self.check([{"owner": {"window": "sunset", "look": "construct"}}], snap(nodes=[node])))

    def test_a_missing_node_is_named(self):
        got = self.check([{"node": {"present": ["xp-start-{face}"]}}], snap(nodes=[]))
        self.assertEqual(got, ["no node xp-start-VIRTUAL-2"])

    def test_the_menu_rows_are_looked_for(self):
        nodes = [{"id": "xp-item-0", "meta": {"text": "Notepad"}}]
        self.assertEqual(self.check([{"menu": {"has": ["Notepad"]}}], snap(nodes=nodes)), [])
        self.assertTrue(self.check([{"menu": {"has": ["Control Panel"]}}], snap(nodes=nodes)))

    def test_cube_open_and_new_window_are_fields_of_the_expect(self):
        expect = playbook.expect_of([{"cube": {"mode": "use"}}, {"open": ["xp-menu"]}, {"new_window": {"owner": "xp"}}], Take())
        self.assertEqual((expect.cube, expect.open, expect.new_window), ({"mode": "use"}, ["xp-menu"], {"owner": "xp"}))

    def test_the_door_state_and_the_sign_of_a_recording(self):
        take = Take()
        take.recording = lambda: True
        take.notice_texts = lambda: ["Recording the screen"]
        self.assertEqual(self.check([{"recording": True}, {"notice": "Recording the screen"}], snap(), take), [])
        self.assertTrue(self.check([{"recording": False}], snap(), take))
        self.assertTrue(self.check([{"notice": "Something else"}], snap(), take))

    def test_the_video_of_a_recording(self):
        take = Take()
        take.video = lambda grows, valid: ["the file does not grow"] if grows else []
        self.assertTrue(self.check([{"video": {"grows": True}}], snap(), take))
        self.assertEqual(self.check([{"video": {"valid": True}}], snap(), take), [])

    def test_the_new_steps_and_services_are_in_the_vocabulary(self):
        self.assertLessEqual({"answer", "say"}, playbook.STEPS)
        self.assertLessEqual({"recording", "notice", "video"}, playbook.ASSERTS)
        self.assertEqual(playbook.SERVICES, {"screencast", "voice", "tiling"})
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


if __name__ == "__main__":
    unittest.main()
