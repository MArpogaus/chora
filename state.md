# State

## Now (2026-12-11 00:35 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; cap 12-11: 53.9 %, then +5 %/day (owner 12-08 14:13); tokens.py 00:23 week: 48.5 % (lanes: seven_day warning)
trunk: dev 93652763 (23:14 beat0-flight-r2); last full-green: 5fc41d7f (23:43, 92 PASS, no flake, 4451 s at --jobs 4)

burn-down: F7 demo: beats 1-9 PASS (6eb05ea9); left: beat 0, take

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
| trunk-watch-r1.md | sonnet medium, standing | 23:43 5fc41d7f full GREEN 92/0, 4451 s; next 93652763 |
| beat0-take.md (F7, co-95, co-96, xp-65) | sonnet high | 00:45 start |
| qc8-1.md (rc 1) | sonnet medium, …y4AmFx | 00:23 fix in, landing |
| cube-flake.md (rc 3, sh-98) | sonnet medium, …Tdk7MU | 00:23 counting |
| xp-readable-flake.md (rc 3, xp-64) | sonnet medium, …kDt1y9 | 00:23 red 1/2 loaded |
## Queue (% week; reserve 0.7 %)
CAP 12-08 38.9 %, 12-09 43.9, 12-10 48.9, 12-11 53.9 (owner 14:13).
0. (rc 11, F7) beat 0: round 2: beat0-blend LANDED 2a402503 19:34; beat0-flight-r2 LANDED 93652763 23:14; beat0-cause (Fable) 00:34: 3 product causes; lane beat0-take; xp-66 (I5 start menu) after xp-readable-flake; pace; then a take on a full-green head, 12-11 (owner 12:28).
1. (rc 3, owner 11:03) test-strategy 1 LANDED 5fc41d7f (full gate 4451 s, was 12842); then 3 (gate-steps.txt); 4, 8 after a day of gate-steps.tsv rows.
2. (rc 1, vision: core lean) qc8-1 MAJOR place.rs:56 give chord in core: lane qc8-1 00:04; qc8-2, 5, 6 MINOR after.
3. (rc 3) lanes cube-flake, xp-readable-flake 00:04; load flakes sh-91..97 (6 at --jobs 5 in one run): a fix lane per cell that flakes twice in 7 days (procedures 4); trunk-watch full runs decide.
4. (rc 1, 9) co-94 MINOR open.
5. (renderer, design/renderer-plan.md) steps 0-3 after fix5 (dj2-3 demo blocker, no timer fix); D22, GPU stall after the take
6. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/morning-r1 (proxy refuses).
- Push tag v0.9.0-rc.4 (Q15; proxy refuses; on d060dc03).
