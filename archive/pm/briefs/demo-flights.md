# demo-flights: a flight between looks never cuts, whips or shows an empty desktop (rc 11, F7; dj3a-5, dj3a-4, dj3b-3 MAJOR; ~0.6 %)

Model: sonnet, effort high
Red on head: dj3a-5 red on d7b662316 (take r1 beat 4, 67.5-70.1 s f2024-f2101: the cube whips left, cube, mc and sunset vanish in one frame f2027->f2028, black block f2030-f2033, then 2.0 s of an empty lavender desktop); same class at beat 3 "Put xp on a cube" 24.6-26.6 s f740-f798 (dj3a-4: mc dissolves to xp, xp labelled mc; dj3b-3: one grey frame, then xp over the mc pane as a double exposure).
Base: 730487ec74b9e3917c9736c0d3a3250df17ad99f (dev, demo-tilein landed)
Command: the red check you add (step 1), then the full take `BIN=target/debug python3 demo/playbook.py` (never `--beats N` alone for later beats); red = the new check red or any RED line.
Known take flakes: beat 0 static (sh-122), act 37 cube on cylinder (sh-123), beat 5 act 29 xp cascade (sh-125). A RED only there: rerun the take once and report both; do not change those checks.
Steps:
1. Red first, own commit: a check at the beat 4 flight to tiling and the beat 3 "Put xp on a cube" (playbook capture or a chora-construct unit test of the glide): no frame where the scene loses all cubes or panes, no camera jump larger than one eased step, the target look visible when the flight ends. Red on the base.
2. Fix in plugins/chora-construct (camera.rs flights and glides; the hand-over that shows the new cube): the camera eases the whole way, the old view stays until the new one is drawn, the new look's label and content arrive together.
3. Not in scope: pane fade and relayout (demo-panes-r2 owns them), window drag (dj3a-3), the burn (demo-burn).
Read: reports/demo-judge.md "## r3a" rows dj3a-4, dj3a-5 and "## r3b" row dj3b-3; findings/demo.md the same rows; plugins/chora-construct/src/camera.rs:60-240, :500-560; media/demo-judge-r3a/b4-whip-cut-f2027-f2028.jpg, b4-empty-lavender-f2070.jpg.
Done when: the new check red on the base and green after, the full take 9 PASS, landed on dev, the rows closed in findings/demo.md with the take frame, reports/demo-flights.md on claude/session-log, message to the PM.
Context: stop at 150 k.
