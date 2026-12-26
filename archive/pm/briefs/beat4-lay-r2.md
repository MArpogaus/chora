# beat4-lay-r2: the pull cell's second pane overlaps the first after "lay a side" (rc 11, F7, sh-89 round 2; ~0.4 %)

Model: sonnet, effort high (one placement fault in cube/lay.rs, found by a red unit test first)
Red on head: pull red on claude/beat4-lay e9aeb21d9 (tests/gate-construct-pull.sh:362 rv-1: construct-pane-s1 [42,281,255,238] and construct-pane-s2 [23,298,340,204] overlap); dev 6e26ad64 has no such red (lay.rs is not on dev).
Base: 9c3c6408b81e73b98738d6190ae1a8ab2cc78c36 (dev); branch claude/beat4-lay continues at e9aeb21d9 (round 1 of this lane is on it).
Cause: reports/beat4-cause.md (design "lay a side"); round 1: reports/beat4-lay.md.
Command: `tests/gate-construct-pull.sh` alone (green = PASS), then `BIN=target/debug python3 demo/playbook.py --beats 1,2,3,4` stays 4 PASS (PATH=/root/.local/bin:$PATH).
Steps:
1. Red unit test of the cell's scene (place_tests.rs, its own commit): first pane moved `right -700` and `pane.resize scale 3`, a second pane opened in front, then stepped back (`stepped_back`). Expect by rule 1: the second pane goes to the side with fewer panes, or the row is laid again; never an overlap. Round 1's guesses: the pane is not 'covering' at the step back, so `make_rooms(false)` re-places it by `make_room` and `lay` ends in the least-overlap fallback `free_slot_among(None)`; or `side_members` counts the first pane on the wrong side because the screen cuts it.
2. Fix `lay` (or its caller). Unit tests green; the command green.
3. If cheap and clearly yours: act 34 label gap (labels of a laid row cut to the pane give 35 px between glasses, I2 wants whole units of 8); else one line in the report.
4. `LAND_JOBS=4 tools/land.sh` (background, poll `--status`).
Read: reports/beat4-lay.md (all); plugins/chora-construct/src/cube/lay.rs; aside.rs make_room/make_rooms; tests/gate-construct-pull.sh 300-370.
Done when: pull PASS alone, beats 1-4 4 PASS, landed on dev with tools/land.sh; sh-89 row updated with the gate run; reports/beat4-lay.md "## r2".
Context: stop at 150 k (push, report, message the PM).
