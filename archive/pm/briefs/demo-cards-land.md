# demo-cards-land: land claude/demo-cards (fecabe3be, green: full take 9 PASS, gate try 1 green 4323 s) on dev with tools/land.sh (rc 11, F7; dj3a-2; ~0.3 %)

Model: sonnet, effort medium (no code: run land.sh to the end and report)
Red on head: dj3a-2 red on 730487ec (dev has no card fix; demo-cards fixed it on fecabe3be, not landed: land.sh cut twice by the 2 h background-task cap)
Base: d3efbc7781cc8e70f53406d0d6c93bd0e757581f (dev; the branch claude/demo-cards = 4 commits over it)
Command: `tools/land.sh` on the branch claude/demo-cards (check it out by that name; do not rename, do not commit code).
Why this lane: try 1 gate green (4323 s), dev moved; try 2 red only tiling-windows (key typing ':end', no card link; known flake rows sh-116, sh-120) and tiling-audit at step 54/56, then the 2 h cap killed the task. The old lane is past its context limit.
Steps:
0. `git fetch --unshallow` (if shallow), `git fetch origin dev claude/session-log`, `cargo build --workspace`.
1. Run land.sh DETACHED so no harness cap can cut it: `setsid nohup tools/land.sh > /tmp/land.log 2>&1 < /dev/null &`; record its pid. Poll in this same turn with foreground loops of at most 9 min each: `timeout 540 bash -c 'until ! kill -0 PID 2>/dev/null; do sleep 20; done'; tail -3 /tmp/land.log`. Never end the turn while it runs.
2. Green and pushed: dev head is a merge of claude/demo-cards; done.
3. Red: rerun only the red cells alone (`tests/merge-gate.sh --only <cell>`), once each. Green alone: a flake row in findings/shared.md (next sh-NNN) and run land.sh again (step 1); at most 3 land.sh runs in all. Red alone in a cell this branch touches: stop and report (no fix here). Red alone in a cell it does not touch: run that cell alone on origin/dev; red there too: report it as a trunk red.
Read only: tools/land.sh usage (`tools/land.sh --help`), reports/demo-cards.md on claude/session-log.
Done when: dev head is the landing merge of claude/demo-cards; rows dj3a-2, dj3b-20, dj3a-16 in findings/demo.md say landed with the merge sha; "## land" section in reports/demo-cards.md; message the PM (at most 4 lines).
Context: stop at 120 k (push, report, message the PM).
