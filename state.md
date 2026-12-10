# State

## Now (2026-12-10 09:24 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; cap 12-10: 48.9 %, then +5 %/day (owner 12-08 14:13); tokens.py 09:24 week: 45.1 %
trunk: dev 6e26ad64 (07:09 land-fast; 2e887ae4 sh90-toast, 082fabd0 sh88-reflow; trunk-watch on 6e26ad64); last full-green: 9c3c6408 (08:00, 91 PASS, 9500 s)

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
| beat4-lay.md (sh-89) | sonnet high | r1 07:37 NOT LANDED: beats 1-4 4 PASS, gate pull red (rv-1 overlap, lay.rs); 275 k context; archived |
| beat4-lay-r2.md (sh-89) | sonnet high, session_016iS3kPk5tVPsSRAFH4kGxs | 09:22 landing gate step 29/92, green so far |
| trunk-watch-r1.md | sonnet medium, standing | 08:00 9c3c6408 GREEN 91/91; idle since 08:01 (6e26ad64 run lost?), PM nudged 09:25 |
| beat5-xp.md (F7) | sonnet high, session_016iS3kM1n8qA3Acs49ov8hg | 09:09 red run at beat 5 act 29 |
| qc-r8.md (rc 6) | opus high, session_016iS3kLezUPgCsq7kUU1xUT | 09:24 started on 9c3c6408 |
## Queue (% week; reserve 0.7 %)
CAP 12-08 38.9 %, 12-09 43.9, 12-10 48.9, 12-11 53.9 (owner 14:13).
0. (rc 11, F7) beat 5 acts 24, 32: lane beat5-xp; act 34 label gap: beat4-lay-r2 step 3.
2. (rc 6) qc-r8 running (moved up from 12:00: day spend 45.1 of 48.9 %).
5. (rc 3) load flakes sh-91..97 (6 at --jobs 5 in one run): a fix lane per cell that flakes twice in 7 days (procedures 4); trunk-watch full runs decide.
1. (rc 1, 9) co-89, co-93, ti-72..76 merged t182; co-94 MINOR open.
3. (renderer, design/renderer-plan.md) steps 0-3 after fix5 (dj2-3 demo blocker, no timer fix); D22, GPU stall after the take
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/morning-r1 (proxy refuses).
- Push tag v0.9.0-rc.4 (Q15; proxy refuses; on d060dc03).
