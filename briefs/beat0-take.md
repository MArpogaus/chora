# beat0-take: the flight and cube.open are motions; the xp window map is an XP cut (rc 11, F7; co-95, co-96, xp-65; ~1.0 %)

Model: sonnet, effort high
Red on head: playbook take red on dev 93652763c (reports/beat0-cause.md, Fable cause lane): RED flight tiling.in 67.47/67.50 s, tiling.out 97.47/97.50 s (+ a hidden 98.00 s); RED pop beat 3 24.70 s; RED pop beat 5 128.20 s.
Base: 93652763cb3e43e843bd84b30cdcd16933a8b80e (dev)
Cause: reports/beat0-cause.md (causes 1, 2, 3 with designs; Fable 12-11 00:34). Product causes, no harness cause.
Command: `BIN=target/debug python3 demo/playbook.py --beats 3,4,5` (PATH=/root/.local/bin:$PATH; stop leftover chromium on target/demo-browser first); green = no `RED flight`, no `RED pop` (beat 5 stage 6 RED I5 is xp-66, another lane: ignore).
Steps:
1. co-95: the red unit check `a_flight_between_the_stood_back_cube_and_a_pane_is_even` (own commit), then design 1 of the report (camera.rs: zoom share + a via point round the cube). Also `fade_red` prints every jump, not `[:2]` (playbook.py:1883; own commit, it shows more red, never less).
2. co-96: red unit check `opening_a_cube_is_a_motion`, then design 2 (cube/construct.rs: opacity 0 to 1 over 400 ms and a smooth glide in).
3. xp-65, PM decision 12-11 00:4x (owner 12-08 "xp strict"; the real XP maps a window whole): no fade-in in chora-xp. The pop check is for camera motion (dm-2, dm-9): add `POP_ALLOWED` (like BLEND_ALLOWED, playbook.py:1831) with one mark at the step of beat 5 that opens Notepad, allowed 0.1 s, a comment naming xp-65 and this decision; a pop test in demo tests shows a 60 step at that mark passes and one 0.2 s later is red. No other limit changes.
4. Run the command once; red after the unit checks: the step `ms` is the second lever (report "Design 1 ... not measured"), the limit stays. Land: `LAND_JOBS=4 tools/land.sh`.
Read: reports/beat0-cause.md (all); plugins/chora-construct/src/camera.rs 40-60, 140-160, 430-490; plugins/chora-construct/src/cube/construct.rs 30-95; demo/playbook.py 1700-1720, 1826-1835, 1875-1890, 1990-2005.
Done when: the command green, landed on dev, co-95, co-96, xp-65 closed, reports/beat0-take.md on claude/session-log, message to the PM.
Context: stop at 150 k.
