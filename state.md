# State

## Now (2026-12-10 19:23 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; cap 12-10: 48.9 %, then +5 %/day (owner 12-08 14:13); tokens.py 19:23 week: 47.6 % (lanes: seven_day warning, real use higher)
trunk: dev 182ea5ea (18:28 gate-harness); last full-green: 15574328 (16:27, 92 PASS, no flake, 12842 s)

burn-down: F7 demo: beats 1-9 PASS on 6eb05ea9; left: beat 0 take metrics, full green, take

## RC
| # | Criterion | State |
|---|---|---|
| 1, 1b | No BLOCK/MAJOR; owner sees v9 | open: judge r2 13 MAJOR (findings/demo.md); earlier xp/mc/co fixed t177/178 |
| 2 | Persona r4 | xp, mc meet; co r17: rco17-1 MAJOR: CO-CLICK r1, co-drop r1 merged t172; tiling: ti-57, rpt2-1 fixed |
| 3 | 3 greens, no flake | open: r12 5/5 green on 56ee05d5; rc 3 needs 3 greens on the candidate + opt-in gates once; sh-52, 53 open |
| 4, 5 | CI on a PR; packaging | CI PR at release |
| 6 | Review per area | r1 MERGE-OK (shas: reports/review-*.md) |
| 7 | deny, machete | GUARD-3 (t118) |
| 8 | Docs, CHANGELOG, known issues | DOCS-RC r2 37730187 |
| 9 | Flakes, window loss | sl-1, sl-2: MEM-SETTLE r4 merged t172; end loop confirms |
| 11 | rc = demo-ready (owner r3): spec r2 passes 2 opus judges; same bar on every user path | open: beats 1-9 pass on dev 6eb05ea9 (15:05); beat 0: lane take-metrics; take 12-11 |

## Lanes
| Lane | Model, branch | State |
|---|---|---|
| trunk-watch-r1.md | sonnet medium, standing | 19:15 6eb05ea9 full: 74 PASS, 0 FAIL, running |
| beat0-blend.md (F7, cause 4) | sonnet medium, session_016iS3kPGTjBRs5ZVpUCmMAv | 19:20 red check committed; marks fix |
| beat0-flight.md (F7, cause 1) | sonnet high, session_016iS3kMJ8dufnaR1JCSKDfn | 19:16 red run; press path |
| trunk-jobs.md (test-strategy 1) | sonnet medium, session_016iS3kPtiZAyTzz1T1Kb934 | 19:10 landing gate 7/92 |
## Queue (% week; reserve 0.7 %)
CAP 12-08 38.9 %, 12-09 43.9, 12-10 48.9, 12-11 53.9 (owner 14:13).
0. (rc 11, F7) beat 0: take-metrics round 1 red at context (4 causes); round 2: lanes beat0-blend, beat0-flight; pops (causes 2, 3) 12-11 00:00; then a take on a full-green head, 12-11 (owner 12:28).
1. (rc 3, owner 11:03) test-strategy 1: lane trunk-jobs; then 3 (gate-steps.txt); 4, 8 after a day of gate-steps.tsv rows.
2. (rc 1, vision: core lean) qc8-1 MAJOR place.rs:56 give chord in core: a grab flag; 12-11 00:00 (day cap; core path, full gate); qc8-2, 5, 6 MINOR after.
3. (rc 3) cube (sh-98 + 18:13: 2 in 7 d, fix lane next), load flakes sh-91..97 (6 at --jobs 5 in one run): a fix lane per cell that flakes twice in 7 days (procedures 4); trunk-watch full runs decide.
4. (rc 1, 9) co-94 MINOR open.
5. (renderer, design/renderer-plan.md) steps 0-3 after fix5 (dj2-3 demo blocker, no timer fix); D22, GPU stall after the take
6. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/morning-r1 (proxy refuses).
- Push tag v0.9.0-rc.4 (Q15; proxy refuses; on d060dc03).
