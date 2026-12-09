# State

## Now (2026-12-09 19:20 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; cap 12-09: 43.9 %, then +5 %/day (owner 12-08 14:13); tokens.py 18:27 week: 42.8 %
trunk: dev 9c3c6408 (19:10, stack landing; every cell green in its land.sh run); last full-green: none (trunk-watch 04:00 under the 12-10 cap)

burn-down: none verified on dev (no full-green); F1-4, F5, F6, F8 green on lane heads only; F7 = demo open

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
| stack-pull-fix.md: pull green 2/2 (3ca1164e0); land.sh 11:50 red: acts-construct I6 4.08:1, red alone | sonnet high | archived |
| stack-label-fix.md | sonnet high | LANDED 9c3c6408 19:10 (stack, proof, pull, label, tier fix), 91 steps green; archived |
| beat4-replace.md: beat 4 re-place on pose change (sh-89) | sonnet high, session_016iS3kPnRXxaJSZpgC8owpA | started 19:14 on 9c3c6408 |
| sh87-zebra.md: tiling Apps click starts the app (sh-87 MAJOR, red since 12-08) | sonnet high, session_016iS3kPTmsLPz1gQS2qAyxh | started 19:15 on 9c3c6408 |
## Queue (% week; reserve 0.7 %)
CAP 12-08 38.9 %, 12-09 43.9, 12-10 48.9, 12-11 53.9 (owner 14:13).
0. (rc 11, F7, sh-89) beat4-replace (running). beat3-bisect dropped: beats 1-3 PASS on 9c3c6408. Beats 5-9 red (I5 labels): a lane after beat 4. sh-89 ends 12-11 06:00.
2. 12-10 04:00 land-fast (owner 19:19, 19:2x: block only new reds; core paths pick smoke cells, full gate on dev only; target < 20 min) sonnet high ~0.6 %; trunk-watch runner on dev (procedures 4), sonnet low ~0.3 %; flake lane sh-88 + sh-90, sonnet high ~0.5 %. No new known-red (owner 19:15).
1. (rc 1, 9) co-89, co-93, ti-72..76 merged t182; co-94 MINOR open.
3. (renderer, design/renderer-plan.md) steps 0-3 after fix5 (dj2-3 demo blocker, no timer fix); D22, GPU stall after the take
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/morning-r1 (proxy refuses).
- Push tag v0.9.0-rc.4 (Q15; proxy refuses; on d060dc03).
