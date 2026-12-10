## beat4-lay (sh-89, rc 11, F7)

Lane claude/beat4-lay, base dev 9c3c6408b, head e9aeb21d9 (rounds 1-2 kept, 25d2d5216 reverted by cabc3d0d6, no force push).

Command: `BIN=target/debug python3 demo/playbook.py --beats 1,2,3,4` (PATH=/root/.local/bin:$PATH).

Red on c580fa5e2: beats 1, 2 PASS; beat 3 FAIL, beat 4 FAIL, both `I5: 'Foot' (construct-label-n-1-text) overlaps 'Sunset' (construct-label-n-3-text) at [74.0, 416.0, 28.0, 18.0]` (acts 15-17).
Green on ac49a4c88: `beat 1 PASS, beat 2 PASS, beat 3 PASS, beat 4 PASS`; summary `4 PASS, 7 FAIL`: the 7 are `beat 0` (static x3, pop, flight x2, pace), line for line the same as in the red run, so not placement (the take-wide frame metrics, 5-6 fps headless).

### What changed (plugins/chora-construct)
- Red tests, each its own commit (place_tests.rs): `a_third_pane_on_a_full_side_lays_the_row_again`, `a_pane_goes_to_the_side_with_fewer_panes`, `the_row_is_laid_again_when_the_shape_bends` red on head; `a_side_with_room_keeps_its_panes_still` is a **guard that is green on head** (nothing in the old code moves other panes; it holds rule 2). Tests 1-2 (ec6926b83, c580fa5e2) went green with the fix.
- ac49a4c88: new `cube/lay.rs` (rules 1-4 of the report: the side with fewer panes, a free gap at the natural width keeps everything else still, else the row is laid again at one width outward from the shape edge, else the outermost pane of the fuller side crosses). SHARES is gone (the revert took it). `aside.rs`: `slots_at` caps at the room, not at beside/2; `make_room` places the pane and re-lays members by `lay` (a pane that gave way keeps its home, gets a new `beside`); `make_way` lays covering panes one by one the same way; `make_rooms(false)` keeps held asides unless they were re-laid. `shape.rs`: `step_morph` ends with `make_rooms(true)` (the bend and the unbend). The label clamp is back: `with_label` cuts the label to the pane; `Look::neighbour_label(k, name, cap)` and `label_width_in`; `voice.rs` cache key holds the cap (`label_fits`: redrawn when the pane grew 16 px or no longer fits).
- A check that asserted old behaviour changed: `two_panes_on_one_side_go_beside_the_cube_without_overlap` (tests_construct.rs) asserted the nearer of two panes takes the inner place of ONE side; since rule 1 the second pane takes the side across. The no-overlap asserts stay; the last assert names the sides. Named in the commit as sh-89.
- be46f9d4b: gate step `playbook-beat4` (tests/gate-playbook-beat4.sh, listed in tests/merge-gate.sh): runs beats 1-4 and needs beats 3 and 4 `PASS` (the `known-red-playbook` step runs only when named, so beat 4 was in no landing gate). Beat 0 is not required there.

Unit tests: `cargo test -p chora-construct` 382 passed; `cargo clippy --workspace --all-targets -- -D warnings` clean.

### Beats 5-9 once (`--beats 1,…,9`, ac49a4c88): `7 PASS, 14 FAIL, 27 stage known`
Beats 1, 2, 3, 4, 7, 8, 9 PASS. The placement acts 33 and 36-42 are all `known` (the known-red toml line only), none RED. RED acts:
- act 24 `no node hud-line` (beat 5 stage 1), not placement.
- act 32 `the tooltip says None, expected 'Volume 40%'` (beat 5 stage 9), not placement.
- act 34 (beat 6 stage 2) `I2: gaps: HEADLESS-1: construct-label-n-1-glass and construct-label-n-2-glass are 35 apart, no whole number of 8` plus the known `construct-mode-step-in ... 9 apart` (x2). **The label line is new compared with the cause report's act 34 line, and probably mine**: the two pane labels are now cut to their pane width and the panes sit 8 apart, so the glass edges of two labels fall at 8 + (pane - label). Open: either the labels of a laid row take the width of their pane (whole-unit gaps) or I2 skips label glasses of neighbours; not fixed here.
- beat 0 static/pop/flight/blend FAIL: take metrics, as in the red run.

### Open points
- act 34 label gap above; acts 24 and 32 need their own lane or rows (not checked on dev).
- The laid row moves the other panes at once (one `lift` at a time exists), only the pane that was pulled glides; the pop check did not flag it in beats 1-4 or 7-9 (beat 0 pop FAIL is the same as red).
- `lay` ignores the leash bump of the old `slots_at` for a laid row (a row of four per side shows 87 px wide, far out); beats 3 and 4 do not show fog on it.

### Landing: NOT landed (gate red, tools/land.sh try 1 stopped by me at step 17 of 87)
Gate log (`.git/land/gate.log`):
- `gate-lib FAIL`: `tests/cells-all.txt` lacked the new step's script; fixed in e9aeb21d9 (not run again).
- `pull FAIL` (tests/gate-construct-pull.sh:362, 526 s): `stood back with two panes the cube is not closed or the panes overlap (rv-1): construct-pane-s1 [42, 281, 255, 238] and construct-pane-s2 [23, 298, 340, 204] overlap`. The cell moves the first pane `right -700`, `pane.resize scale 3`, opens a second probe window and steps back with Alt+Escape. **This is mine**: after the rewrite the second pane ends on the left, 340 px wide, over the first (213 px wide); by rule 1 it should have joined the right (left 1, right 0) or, with no gap, laid the row. Not reproduced in a unit test yet (a probable cause: the pane is not 'covering' at the step back, so `make_rooms(false)` re-places it by `make_room` and `lay` ends in the least-overlap fallback `free_slot_among(None)`; or `side_members` counts the first pane on the wrong side because it is cut by the screen). Next: a red unit test of that cell (first pane at -700 and scaled 3, a second pane in front, `stepped_back`), then fix `lay`; run `tests/gate-construct-pull.sh` alone, then `tools/land.sh`.
- acts-construct PASS, matrix PASS, build/test/clippy PASS in that run; steps 18-87 not run.

## r2 (pull cell rv-1, 12-10)

Command: `tests/gate-construct-pull.sh` alone (PATH=/root/.local/bin:$PATH).
Red on e9aeb21d9: `FAIL: stood back with two panes the cube is not closed or the panes overlap (rv-1): construct-pane-s1 [42, 281, 255, 238] and construct-pane-s2 [23, 298, 340, 204] overlap` (tests/gate-construct-pull.sh:362).
Green on fe0a4757f: rc=0, 34 `ok`, no FAIL.
Beats: `BIN=target/debug python3 demo/playbook.py --beats 1,2,3,4` is `beat 1 PASS, beat 2 PASS, beat 3 PASS, beat 4 PASS`, summary `4 PASS, 7 FAIL`; the 7 are `beat 0` (take metrics), line for line as in round 1.
Landed: 414420a6e on dev (tools/land.sh, LAND_JOBS=4; try 1 green in 4014 s with e2e-2 a flake, trunk moved, try 2 green in 5061 s, 13 steps).

### Cause: not `lay`, and not the step back
Both guesses of round 1 were wrong. I printed the nodes of the cell (a copy of the gate with a dump before the step): at `pane.move right -700` the cube already stands back (`stood_back` is true, face 0 is 375 px wide), so no Alt+Escape is sent and `make_way`/`make_rooms` never run. `pane.move` places the pane again by `make_room`; **`pane.resize scale 3` (`resize_pane`) did not**: the pane grew from 76 to 255 px over the second pane (and, at other positions, over the cube), and nothing looked at it again. rv-1 was red in the cell before the lay rewrite too in principle; it showed only now because the old rule had left the first pane elsewhere.

### Commits (claude/beat4-lay)
- 8fdc708fc test: red unit test `a_pane_scaled_beside_the_cube_that_stands_back_lays_clear_of_the_others` (place_tests.rs): two panes laid beside the stood back cube, clear; `resize_pane(0, 3.0)`; the pane `[199, 322, 438, 518]` lies over the cube `[416, 255, 864, 545]`.
- fe0a4757f fix: `resize_pane` ends with `make_room(i, None)` (at once, no glide): a pane that grows over the cube or another pane is placed again as a pane that moves is; `lay` is untouched. Unit tests 383 green.
- 94b502976 test(gate) sh-89: `construct-extra` (gate-construct-3d.sh, "the label follows the pointer over the window of pane b") was red on the lane (alone too): the neighbour label of pane b is cut to its pane by round 1 and reads `Chora pr…` while the pointer label says the whole title, and the cell compared them with `grep -x`. It now takes a cut label (ending in `…`) as the beginning of the title and keeps the exact match for an uncut one. The other gates of the step (i3, focus, close, drop, handover) were never reached because of the `&&` chain: green alone.

### Open
- act 34 label gap (`construct-label-n-1-glass and n-2-glass 35 apart`, I2 wants whole units of 8): not touched; it needs the labels of a laid row to take the width of their pane (or I2 to skip neighbour label glasses), a rule across `with_label`, `neighbour_label` and the check, not a one-line change here. Not re-measured after the landing.
- e2e-2 flake in the first landing gate (green alone, 103 s); row added to sh-95. The red line is lost: try 2 overwrote the gate log.
- acts 24 and 32 as in r1.
