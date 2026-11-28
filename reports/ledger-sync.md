# ledger-sync

## r1

Lane: rc 1, rules.md 6, on 275acd1e (t163 green). Cloud, read-only on code. Step 0: `git fetch --unshallow` ok, `cargo check --workspace` EXIT 0. No gates or sessions run.

Method: for each checked line, the fix merge sha was tested with `git merge-base --is-ancestor <sha> 275acd1e`. A cell counts only if a file under tests/ that the fix or its red test touched is run from tests/merge-gate.sh (directly, or through a tests/gate-*.sh it calls, cited as file:line). Lines without both are left open with the reason.

Checked 16 lines: the 14 BLOCK/MAJOR rows in findings/*.md whose state was not fixed, closed or merged, plus xp-46 and mc-60 (MERGE-OK) and rtb5-1 (ambiguous state).

| id | file | before | after | evidence |
|---|---|---|---|---|
| ti-55 | tiling.md | reopened r9; TILING-DOORS r2 | fixed 35e31662 + tests/gate-looks-move.sh (merge-gate.sh:330) | 35e31662 ancestor (PM review r3 MERGE-OK, TILING-DOORS r2 fixes 3142aea3); persona r12 pass 2/2 contract, persona "reached, not verified" |
| ti-56 | tiling.md | reopened r9; TILING-DOORS r2 (HINT_TIME 8 s) | fixed 35e31662 + tests/doors/tiling.sh:276 (gate-doors.sh:28, merge-gate.sh:303) | 9d416c21 HINT_TIME 8 s, ancestor; persona not reached in r12 (driver chip pass only) |
| ti-57 | tiling.md | open (r12 half fixed; TILING-FOCUS r4) | fixed 7c6955c80 + tests/gate-looks-move.sh (red 21cb41016; merge-gate.sh:330) | TILING-FOCUS r4 merge 7c6955c80 ancestor, fix 7ef97ab85 |
| rp9-1 | tiling.md | open; TILING-DOORS r2 | open: fix merged, no wired cell | fix 2ae1e3ff (L2 reads gap_inner) ancestor; its cell tests/persona-selftest.sh:15 is not run by tests/merge-gate.sh |
| co-79 | construct.md | reopened r13..r16; fixed by hand p2-r16 | fixed fb0f9deca + tests/gate-construct-cube.sh (red 5f8f0c84a; merge-gate.sh:306) | 1916f517b in fb0f9deca (ancestor); bcecb671f in tests/gate-construct-layout.sh (merge-gate.sh:298); persona reach split to co-80 |
| rcc1-1 | construct.md | open; CO-CLOSE r2 | fixed 7f519bc8 + tests/gate-construct-close.sh (fbdcd6e2 step 4; merge-gate.sh:310) | fix f0ab2938 (adopt.rs close_focused) ancestor; CO-CLOSE r2 MERGE-OK, co-close.md:269 |
| co-80 | construct.md | open; CO-REACH r9 | open; running r9 (CO-REACH r9) | no change: CO-REACH r9 runs now |
| co-81 | construct.md | open, verify 5x by hand; CO-REACH r9 | open, verify 5x by hand; running r9 (CO-REACH r9) | no change: CO-REACH r9 runs now |
| sh-42 | shared.md | open (confirmed 5/5 xp, 5/5 mc) | fixed 8e63e0ed5 + tests/gate-handover-shared.sh (merge-gate.sh:287) | SH42-FIX r2 merge 8e63e0ed5 ancestor, touches gate-handover-shared.sh; r1 review MERGE-OK (sh42-fix.md:226) |
| rtb5-1 | shared.md | r6 9311e155 (review r6: closed) | closed 9311e155 (review r6) | 9311e155 ancestor; tour-base.md Review r6 closes it, rtb6-1 follows |
| rtb6-1 | shared.md | open; TOUR-BASE r7 | fixed 721be5926 + tests/test_tour_diff.py (run by gate-acts.sh:23; merge-gate.sh:304) | TOUR-BASE r7 merge 721be5926 ancestor, touches test_tour_diff.py; tour-base.md review r7 "rtb6-1 ... ok", PM review r8 MERGE-OK |
| rtr4-3 | shared.md | open; tour take r3 | fixed 84e31324c + tests/test_tour_diff.py (gate-acts.sh:23; merge-gate.sh:304) | 84e31324c ancestor, touches construct.py and test_tour_diff.py; tour-rows.md:347 "rtr4-3 fixed" |
| rtr4-4 | shared.md | open; tour take r3 | open: fix merged, no cell | fix aafd56112 ancestor, but it touches only demo/tour/launch.py; no test covers it |
| rpt2-1 | shared.md | open; KIT-SWALLOW r1 | fixed 48984859d + tests/gate-swallow-chords.sh (merge-gate.sh:328) | KIT-SWALLOW r1 merge 48984859d ancestor, fix 37af98809 touches gate-swallow-chords.sh; state.md "rpt2-1 fixed (pass r3)" |
| xp-46 | xp.md | MERGE-OK 73c6b19c (stray-super r3) | fixed ae689f1ac + tests/gate-swallow-chords.sh (merge-gate.sh:328) | 73c6b19c ancestor; stray-super r3 merge ae689f1ac; red b279bd093 touches gate-swallow-chords.sh |
| mc-60 | mc.md | MERGE-OK 73c6b19c (stray-super r3) | fixed ae689f1ac + tests/gate-swallow-chords.sh (merge-gate.sh:328) | same as xp-46 |

Counts, open BLOCK/MAJOR per ledger (open = state not fixed, closed or merged):

| ledger | before | after |
|---|---|---|
| tiling.md | 4 | 1 |
| construct.md | 4 | 2 |
| shared.md | 6 | 1 |
| xp.md, mc.md, shared-doors.md | 0 | 0 |
| total | 14 | 4 |

Open after r1: rp9-1, rtr4-4, co-80, co-81 (co-80 and co-81 are running in CO-REACH r9).

Notes:
- ti-55, ti-56, ti-57 and co-79 meet the rule (merge sha on 275acd1e plus a cell). Persona reach on them is not verified: ti-55 "reached, not verified" (p2-r12), ti-56 not reached (p2-r12), co-79 reach split to co-80.
- Cells in tests/doors/tiling.sh and tests/test_tour_diff.py are reached through tests/gate-doors.sh and tests/gate-acts.sh; both are wired in merge-gate.sh.
- rp9-1 becomes fixed once tests/persona-selftest.sh is wired into the merge gate, or once another wired cell covers L2.
- rtr4-4 needs a test for the ensure_notify change in demo/tour/launch.py.
- Only findings/*.md (state column) and this report were changed.
