# State

## Now (2026-12-10 12:03 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; cap 12-10: 48.9 %, then +5 %/day (owner 12-08 14:13); tokens.py 11:13 week: 45.8 % (lanes show a seven_day limit warning: check at selfcheck)
trunk: dev 414420a6 (11:19 beat4-lay; a83e9e4f qc-r8; trunk-watch on 6e26ad64, 11:00 23 PASS); last full-green: 9c3c6408 (08:00, 91 PASS, 9500 s)

burn-down: F1-6, F8 to check against full-green 9c3c6408 at the 12:50 selfcheck; F7 = demo open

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
| 11 | rc = demo-ready (owner r3): spec r2 passes 2 opus judges; same bar on every user path | open: judge r2 FIX; beats 1-2 pass, 3-4 red (demo-int) |

## Lanes
| Lane | Model, branch | State |
|---|---|---|
| beat4-lay-r2.md (sh-89) | sonnet high | 11:19 LANDED 414420a6: beats 1-4 PASS; archived |
| trunk-watch-r1.md | sonnet medium, standing | 08:00 9c3c6408 GREEN 91/91; 09:32 resumed after container restart (6e26ad64) |
| beat5-xp.md (F7) | sonnet high, session_016iS3kM1n8qA3Acs49ov8hg | 11:56 beat 5 passes 9/9 stages; landing |
| gate-harness.md (test-strategy 2, 6, 7) | sonnet high, session_016iS3kMGHFk6EFoQf7Jcvx4 | 11:46 landing; xp-readable flake rerun |
## Queue (% week; reserve 0.7 %)
CAP 12-08 38.9 %, 12-09 43.9, 12-10 48.9, 12-11 53.9 (owner 14:13).
0. (rc 11, F7) beat 5 acts 24, 32: lane beat5-xp; act 34 label gap (I2; beat4-lay.md r2): lane after beat5-xp.
2. (rc 1, vision: core lean) qc8-1 MAJOR place.rs:56 give chord in core: a grab flag; after beat4-lay-r2 and beat5-xp land (core path, full gate); qc8-2, 5, 6 MINOR after.
6. (rc 3, owner 11:03) test-strategy 1 (trunk-watch --jobs 4, last green from tsv), then 3 (gate-steps.txt); 4, 8 after a day of gate-steps.tsv rows.
5. (rc 3) load flakes sh-91..97 (6 at --jobs 5 in one run): a fix lane per cell that flakes twice in 7 days (procedures 4); trunk-watch full runs decide.
1. (rc 1, 9) co-89, co-93, ti-72..76 merged t182; co-94 MINOR open.
3. (renderer, design/renderer-plan.md) steps 0-3 after fix5 (dj2-3 demo blocker, no timer fix); D22, GPU stall after the take
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/morning-r1 (proxy refuses).
- Push tag v0.9.0-rc.4 (Q15; proxy refuses; on d060dc03).
