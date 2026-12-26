# stack-land: the demo stack and the placement proof land on dev in one landing (RC 11, F7; ~0.4 %)

Model: sonnet, effort medium (merge, one known-red line, land.sh; no product code)
Red on head: playbook red on e1c34964f (stack-fix-r2 report, reports/demo-fix3.md "## stack-fix-r2"): I5 overlap, beat 3 stages 4 and 9, beat 4 BROKE.
Base: e1c34964f (claude/stack-fix-r2 head; origin/dev cec0ff3d is in it). Branch claude/stack-land. Started by hand (stack exception: the base is not on dev yet).
PM decision 12-09 05:50: origin/claude/demo-place-b-proof (7e557ce81, 10 commits, built on the stack, merges clean) lands with the stack, one landing. Beat 4 stays red until its own lane: known-red under sh-89 (findings/shared.md), the only entry.
Command: `tests/merge-gate.sh --only playbook` (PATH=/root/.local/bin:$PATH).
Steps:
1. `git merge --no-edit origin/claude/demo-place-b-proof`; run the command. Expect I5 and beat 3 green, beat 4 red. Any other red: stop and report it (no fix here).
2. Add the beat 4 fail text of the playbook to tests/known-red.txt as `playbook|<exact FAIL text>|sh-89|<UTC now>`; the command green with `KNOWN-RED:` for it. Commit names sh-89.
3. `git merge origin/dev`; `LAND_JOBS=3 tools/land.sh` as a background task, poll `tools/land.sh --status` (verdict lines only). e2e-1 agent red is sh-88, a flake 1 of 3: land.sh's flake rule reruns it alone. Another red: report it with its line, do not fix.
Not yours: beat 4 itself, sh-88, the full --keep-going run (the trunk-watch runner).
Read: reports/demo-fix3.md "## stack-fix-r2" (last 30 lines); tests/known-red.txt.
Done when: land.sh green and dev pushed; the landed dev sha in the report.
Handback: "## stack-land" in reports/demo-fix3.md; tokens.py dump; send_message the PM, at most 5 lines.
Context: stop at 150 k (push, report, message the PM).
