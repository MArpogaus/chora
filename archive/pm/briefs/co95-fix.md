# co95-fix: the stood-back cube stands still while the camera flies to a pane (rc 11, F7; co-95; ~0.6 %)

Model: sonnet, effort medium
Red on head: playbook take red on dev fecb3276f: RED flight tiling.in 67.57 s 39 / 67.60 s 41, tiling.out 98.10 s 32 (co-95).
Base: fecb3276f9d06bcfcb8e961966d2b34c4d30855d (dev)
Cause: reports/co95-cause.md (Fable 12-11 04:34): product; cube_faces aims the stood-back cube from the flying camera (cube/construct.rs:306, Host::aim cube.rs:663-675), the cube slides up to 1121 px and snaps back in one frame.
Command: `BIN=target/debug python3 demo/playbook.py --beats 1,2,3,4,5` (PATH=/root/.local/bin:$PATH; about 30 min; stop leftover headless and chromium processes first); green = no `RED flight`, no `RED pop`, no new red (beat 5 RED I5 is xp-66: ignore).
Steps:
1. Red unit check first, own commit: `the_cube_stands_still_while_the_camera_flies_to_a_pane` in tests_construct/reach_tests.rs as the report describes (cube centre within 1 px through fly-in and fly-out).
2. The design of the report (6 lines in cube_faces: aim from the pose the person stood at during a zoom flight and while in a pane). Nothing else; never lower a limit.
3. Run the command once, then land: `LAND_JOBS=4 tools/land.sh`.
Read: reports/co95-cause.md (all); plugins/chora-construct/src/cube/construct.rs 290-320; plugins/chora-construct/src/cube.rs 600-700; grep -n "fn fly_in_for\|fn a_pane_behind_the_cube" -r plugins/chora-construct/src.
Done when: the command green, landed on dev, co-95 closed, reports/co95-fix.md on claude/session-log, message to the PM.
Context: stop at 150 k.
