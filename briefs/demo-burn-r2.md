# demo-burn-r2: the ashes lie at least 1.0 s before the closing, then land the burn (rc 11, F7; dj3a-1, dj3b-4, dj2-16 MAJOR; ~0.4 %)

Model: sonnet, effort high
Red on head: dj3a-1 red on e08c3c99f (claude/demo-burn on dev d3efbc778): full take beat 9 stage 6 `burn_film_red` "the ashes show 0.8-0.9 s after the cube is gone, the take wants 1.0 s" in 5 of 5 takes (0.8 on the base too); the pane-box and ash checks of r1 are green.
Base: d3efbc7781cc8e70f53406d0d6c93bd0e757581f (dev); the branch starts at e08c3c99f (r1: red b8feb1491, fix e08c3c99f): land them with this fix.
Command: the full take `BIN=target/debug python3 demo/playbook.py` (never `--beats N` alone); red = any RED line in beat 9.
Known take flakes: beat 0 static/blend (sh-122), act 37 (sh-123), beat 5 xp I5 Control Panel overlap (sh-125, lane xp66-r2 owns it). A RED only there: rerun once and report both.
Steps:
1. Read burn_film_red (demo/playbook.py:740-790) and the beat 9 rows of demo/demo-playbook.md: what ends the ash time (the closing caption or fade comes 0.9 s after the cube is gone, or the frames stop being still).
2. Fix the cause, never the check: the beat holds the settled ash at least 1.0 s with margin (aim 1.5 s) before the closing line and fade (the demo call already asks ash_ms 12000), as the spec beat 9 says; a playbook pacing change needs its test_playbook.py case.
3. Two full takes with beat 9 PASS; land with `LAND_JOBS=4 tools/land.sh`.
Read: reports/demo-burn.md; demo/playbook.py:740-790; demo/demo-playbook.md beat 9 rows; tests/test_playbook.py:530-560.
Done when: beat 9 PASS in two full takes, landed on dev, dj3a-1, dj3b-4, dj2-16 closed in findings/demo.md with the take frame, reports/demo-burn-r2.md on claude/session-log, message to the PM.
Context: stop at 150 k.
