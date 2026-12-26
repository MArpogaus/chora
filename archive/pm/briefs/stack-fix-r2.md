# stack-fix-r2: the last 5 reds of the demo stack, then it lands (RC 11, F7; ~0.6 %)

Model: sonnet, effort high (round 2 of the stack; small fixes, one bisect)
Red on head: pull, xp-helper, doors-a, e2e-1, playbook red on 57f2b7f4c (stack-fix-r1 land run, reports/demo-fix3.md "## stack-fix-r1"); all green on dev cec0ff3d (full gate 12-08 23:45), so the stack brought them.
Base: 57f2b7f4c (claude/stack-fix-r1 head, origin/dev merged). Branch claude/stack-fix-r2. Started by hand (stack exception: the base is not on dev yet).
Command: `tests/merge-gate.sh --only pull,xp-helper,doors-a,e2e-1,playbook` (PATH=/root/.local/bin:$PATH).
Scope (red first, then the fix; two rounds per check at most, then stop on it and report the cause):
1. xp-helper, PM decision 12-09 03:15: the paperclip greets over a window only on a look change into xp (do-5, demo beat 5); the first start in xp keeps xp-30 (the greeting waits while a window lies under the balloon). Fix `greet_on_entry` / `greet_over` so both hold; a unit test for each case, red first.
2. pull: "stood back only the faces [0] show" (gate-construct-pull.sh:467, co-21). Bisect first-parent from cec0ff3d to 57f2b7f4c with `--only pull`, name the first bad commit, fix in its area.
3. doors-a: xp cells lock-door and screenshot-door missing. Run alone, name the cause, fix.
4. e2e-1: `agent` failed. Run alone; red: name the cause, fix; green 3 of 3 alone: a flake row in findings/shared.md.
5. playbook I5: a label holds the land.sh work tree path (.git/land/wt/...) and overlaps 'mc'. Run from /home/user/chora; green there: make the take not show the checkout path (or the check not depend on it), whichever docs/ and design/demo-spec.md say; red there: fix the overlap.
Not yours: beat 4 re-place (its own lane after this lands), the renderer, the full --keep-going run (the trunk-watch runner does it on dev).
Read: reports/demo-fix3.md "## stack-fix-r1"; tests/gate-xp-helper.sh 120-160; the greet code by `grep -rn greet_over crates/`.
Done when: the command green on the branch; `git merge origin/dev`; `LAND_JOBS=3 tools/land.sh` green and pushed to dev (run it as a background task; poll with `tools/land.sh --status`, verdict lines only).
Handback: "## stack-fix-r2" in reports/demo-fix3.md (each item: red, fix sha, green), the landed dev sha; tokens.py dump; send_message the PM, at most 6 lines.
Context: stop at 200 k (push, report, message the PM).
