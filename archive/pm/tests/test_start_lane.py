"""Red and green cases for tools/start_lane.sh (workflow r3). Run: python3 -m unittest discover tests"""
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent / "tools" / "start_lane.sh"
STATE = "## Lanes\n| Lane | Model | State |\n|---|---|---|\n| tiling-r1.md | sonnet | queued |\n\n## Queue\n1. x. (process)\n"
RULES = "# Lane rules\n1. Step 0.\n"


def git(d, *a):
    p = subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", *a], cwd=d, check=True, capture_output=True, text=True)
    return p.stdout.strip()


class StartLane(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.d = Path(self.tmp.name) / "log"
        self.repo = Path(self.tmp.name) / "chora"
        self.d.mkdir()
        self.repo.mkdir()
        git(self.repo, "init", "-q")
        git(self.repo, "commit", "-q", "--allow-empty", "-m", "on dev")
        self.on_dev = git(self.repo, "rev-parse", "HEAD")
        git(self.repo, "update-ref", "refs/remotes/origin/dev", self.on_dev)
        git(self.repo, "commit", "-q", "--allow-empty", "-m", "off dev")
        self.off_dev = git(self.repo, "rev-parse", "HEAD")
        git(self.d, "init", "-q")
        (self.d / "briefs").mkdir()
        (self.d / "state.md").write_text(STATE)
        (self.d / "lane-rules.md").write_text(RULES)
        git(self.d, "add", "state.md", "lane-rules.md")
        git(self.d, "commit", "-q", "-m", "x")

    def tearDown(self):
        self.tmp.cleanup()

    def brief(self, model="Model: sonnet, effort medium (routine)", red="Red on head: ti-1 red on abc1234", base=None, extra=""):
        base = base if base is not None else f"Base: {self.on_dev[:9]} (dev)"
        return f"# tiling-r1\n\n{model}\n{red}\n{base}\n{extra}"

    def commit(self, text, name="tiling-r1.md"):
        (self.d / "briefs" / name).write_text(text)
        git(self.d, "add", "-A")
        git(self.d, "commit", "-q", "-m", "z")

    def run_it(self, arg="briefs/tiling-r1.md"):
        env = {**os.environ, "LOG_ROOT": str(self.d), "CHORA_REPO": str(self.repo), "START_LANE_NO_FETCH": "1"}
        p = subprocess.run(["bash", str(SCRIPT), arg], capture_output=True, text=True, env=env)
        return p.returncode, p.stdout, p.stderr

    def test_green_prints_prompt_brief_and_lane_rules(self):
        self.commit(self.brief())
        code, out, err = self.run_it()
        self.assertEqual(code, 0, err)
        self.assertIn("You are a build lane", out)
        self.assertIn("Red on head: ti-1", out)
        self.assertIn("# Lane rules", out)
        self.assertIn("send_later delay_minutes=6", out)

    def test_no_argument(self):
        self.assertEqual(self.run_it("")[0], 1)

    def test_missing_file(self):
        self.assertIn("does not exist", self.run_it("briefs/none-r1.md")[2])

    def test_outside_briefs(self):
        self.assertIn("not a briefs/", self.run_it("state.md")[2])

    def test_not_committed(self):
        (self.d / "briefs" / "tiling-r1.md").write_text(self.brief())
        self.assertIn("not committed", self.run_it()[2])

    def test_modified_after_commit(self):
        self.commit(self.brief())
        (self.d / "briefs" / "tiling-r1.md").write_text("changed\n")
        self.assertIn("uncommitted changes", self.run_it()[2])

    def test_no_lane_row(self):
        self.commit(self.brief(), name="xp-r1.md")
        self.assertIn("no row", self.run_it("briefs/xp-r1.md")[2])

    def test_no_model(self):
        self.commit(self.brief(model="no model"))
        self.assertIn("Model", self.run_it()[2])

    def test_opus_needs_reason(self):
        self.commit(self.brief(model="Model: opus, effort high"))
        self.assertIn("because", self.run_it()[2])

    def test_opus_refused_when_budget_says_no(self):
        (self.d / "state.md").write_text("budget: 70 %. No new opus today.\n" + STATE)
        self.commit(self.brief(model="Model: opus, effort high because a hard root cause"))
        self.assertIn("no new opus", self.run_it()[2])

    def test_opus_allowed_on_pace(self):
        self.commit(self.brief(model="Model: opus, effort high because a hard root cause"))
        self.assertEqual(self.run_it()[0], 0)

    def test_no_red_on_head(self):
        self.commit(self.brief(red=""))
        self.assertIn("Red on head", self.run_it()[2])

    def test_no_base(self):
        self.commit(self.brief(base=""))
        self.assertIn("Base:", self.run_it()[2])

    def test_base_not_on_dev(self):
        self.commit(self.brief(base=f"Base: {self.off_dev[:9]} (a stack)"))
        code, _, err = self.run_it()
        self.assertEqual(code, 1)
        self.assertIn("not an ancestor of origin/dev", err)

    def test_old_greps_gone(self):
        self.commit(self.brief(extra="`tests/merge-gate.sh --only build` green\n"))
        self.assertEqual(self.run_it()[0], 0)

    def third_brief(self, extra=""):
        for n in ("tiling-a.md", "tiling-b.md"):
            (self.d / "briefs" / n).write_text("Red on head: ti-1 red on 1234567\n")
        self.commit(self.brief(extra=extra))
        return self.run_it()

    def test_third_brief_on_one_check_needs_cause(self):
        code, _, err = self.third_brief()
        self.assertEqual(code, 1)
        self.assertIn("Cause:", err)

    def test_third_brief_cause_file_must_exist(self):
        self.assertIn("does not exist", self.third_brief("Cause: design/none.md\n")[2])

    def test_third_brief_with_cause(self):
        (self.d / "design").mkdir()
        (self.d / "design" / "ti-1-cause.md").write_text("cause\n")
        self.assertEqual(self.third_brief("Cause: design/ti-1-cause.md\n")[0], 0)

    def test_none_is_no_check_id(self):
        for n in ("a.md", "b.md"):
            (self.d / "briefs" / n).write_text("Red on head: none (a review)\n")
        self.commit(self.brief(red="Red on head: none (a review round)"))
        self.assertEqual(self.run_it()[0], 0)

    def test_second_brief_needs_no_cause(self):
        (self.d / "briefs" / "tiling-a.md").write_text("Red on head: ti-1 red on 1234567\n")
        self.commit(self.brief())
        self.assertEqual(self.run_it()[0], 0)


if __name__ == "__main__":
    unittest.main()
