# State

## Now (2026-12-11 04:35 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; cap 12-11: 53.9 %, then +5 %/day (owner 12-08 14:13); tokens.py 04:23 week: 50.1 % (lanes: seven_day warning)
trunk: dev fecb3276 (03:46 beat0-take); last full-green: a2c8d673 (03:35, 89 PASS + 3 flakes, 4325 s)

burn-down: F7 demo: beats 1-9 PASS (6eb05ea9); left: beat 0, take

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
| 9 | Flakes, window loss | sl-1, sl-2: MEM-SETTLE r4 merged t172; end loop confirms |
| 11 | rc = demo-ready (owner r3): spec r2 passes 2 opus judges; same bar on every user path | open: beats 1-9 pass (6eb05ea9); beat 0: lane beat0-take; take 12-11 |

## Lanes
| Lane | Model, id | State |
|---|---|---|
| trunk-watch-r1.md | sonnet med, standing | 03:36 a2c8d673 GREEN, sh-105..107; a784e666 run |
| matrix-flake.md | sonnet med, …djeYAd | 04:00 land gate step 87/92 |
| co95-fix.md (F7, co-95) | sonnet med | 04:40 start (cause: cube aimed from the flying camera) |
| cube-flake.md (sh-98) | sonnet med, …Tdk7MU | 03:24 landing |
| xp-readable-flake.md (xp-64) | sonnet med, …kDt1y9 | 03:30 8/8 fixed; land retry (nohup) |
## Queue (% week; reserve 0.7 %)
CAP 12-08 38.9 %, 12-09 43.9, 12-10 48.9, 12-11 53.9 (owner 14:13).
0. (rc 11, F7) beat 0: round 2: beat0-blend, beat0-flight-r2 LANDED; beat0-take LANDED fecb3276 (co-96, xp-65 closed; co-95 open): co95-cause DONE (cube aim), co95-fix; xp-66 (I5 start menu) after xp-readable-flake; pace; then a take on a full-green head, 12-11 (owner 12:28).
1. (rc 3, owner 11:03) test-strategy 1 LANDED 5fc41d7f (full gate 4451 s, was 12842); then 3 (gate-steps.txt); 4, 8 after a day of gate-steps.tsv rows.
2. (rc 1, vision: core lean) qc8-1 LANDED a2c8d673 01:46 (grab flag); qc8-2, 5, 6 MINOR after.
3. (rc 3) lanes cube-, xp-readable-, matrix-flake; mc-remote-flake LANDED a784e666; next construct-extra (sh-93, 106), pull (sh-105) after cube-flake; a fix lane per cell that flakes twice in 7 days (procedures 4).
4. (rc 1, 9) co-94 MINOR open.
5. (renderer, design/renderer-plan.md) steps 0-3 after fix5 (dj2-3 demo blocker, no timer fix); D22, GPU stall after the take
6. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/morning-r1 (proxy refuses).
- Push tag v0.9.0-rc.4 (Q15; proxy refuses; on d060dc03).
