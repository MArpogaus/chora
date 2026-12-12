# State

## Now (2026-12-12 04:09 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-12 04:00 to 12-19 04:00 UTC; cap 12-12: 14 %, +14 %/day, 98 % 12-18 (true scale: tokens.py CAL_K); tokens.py 04:09 week: 0.1 %
trunk: dev d3efbc77 = last full-green (17:20, 4808 s; flakes sh-119 xp-readable, sh-120 tiling-windows, sh-121 e2e-2)

burn-down: F7 demo: take r1 judged FIX by both (r3a 6 MAJOR, r3b 4 MAJOR); left: fix lanes, take r2

## RC
| # | Criterion | State |
|---|---|---|
| 1, 1b | No BLOCK/MAJOR; owner sees v9 | open: judge r2 13 MAJOR (findings/demo.md) |
| 2 | Persona r4 | xp, mc meet; co rco17-1 fixed t172; tiling ti-57, rpt2-1 fixed |
| 3 | 3 greens, no flake | open: r12 5/5 green on 56ee05d5; rc 3 needs 3 greens on the candidate + opt-in gates once; sh-52, 53 open |
| 4, 5 | CI on a PR; packaging | CI PR at release |
| 6 | Review per area | r1 MERGE-OK (shas: reports/review-*.md) |
| 7 | deny, machete | GUARD-3 (t118) |
| 8 | Docs, CHANGELOG, known issues | DOCS-RC r2 37730187 |
| 9 | Flakes, window loss | sl-1, sl-2 fixed t172; end loop confirms |
| 11 | rc = demo-ready (owner r3): spec r2 passes 2 opus judges; same bar on every user path | open: beats 1-9 pass (6eb05ea9); beat 0: lane beat0-take; take 12-11 |

## Lanes
| Lane | Model, id | State |
|---|---|---|
| trunk-watch-r1.md | sonnet med, standing | d3efbc77 GREEN 17:20; idle |
| take-flake.md (rc 11) | sonnet med, Q1Wb | 429 00:40, resumed 04:09 |
| demo-burn.md (dj3a-1) | sonnet high, NRUB | 429 00:40, resumed 04:09 |
| demo-panes.md (dj3b-1, 2) | sonnet high, NvSh | 429 00:40, resumed 04:09 |
| demo-tilein.md (dj3a-6) | sonnet high, M8iq | 429 00:40, resumed 04:09 |
| demo-cards.md (dj3a-2) | sonnet high, QkCc | 429 00:40, resumed 04:09 |
## Queue (% week; reserve 0.7 %)
CAP 12-12 14 %, 12-13 28, 12-14 42, 12-15 56, 12-16 70, 12-17 84, 12-18 98. Old week ended at the limit 12-12 00:40 (lanes 429 until 04:00).
0. (rc 11, F7) take r1 (d7b66231): judges r3a, r3b FIX; 00:27 take-flake, demo-burn, demo-panes, demo-tilein, demo-cards started (old-week budget); then construct drag, flights; take r2 (owner 12:28).
1. (rc 3, owner 11:03) test-strategy 1 LANDED 5fc41d7f (full gate 4451 s, was 12842); then 3 (gate-steps.txt); 4, 8 after a day of gate-steps.tsv rows.
2. (rc 1, vision: core lean) qc8-1 LANDED a2c8d673 01:46 (grab flag); qc8-2, 5, 6 MINOR after.
3. (rc 3) after the 12-12 reset: construct-extra (sh-117, 4/7 full runs; first), pull (sh-105), matrix (sh-85, 108, 110), mc-remote (sh-99, 101, 107), tiling-windows (sh-116, 120), xp-readable (sh-119 after its fix); fix lane per cell flaking twice in 7 days.
4. (rc 1, 9) co-94 MINOR open.
5. (renderer, design/renderer-plan.md) steps 0-3 after fix5 (dj2-3 demo blocker, no timer fix); D22, GPU stall after the take
6. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/morning-r1 (proxy refuses).
- Push tag v0.9.0-rc.4 (Q15; proxy refuses; on d060dc03).
