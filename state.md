# State

## Now (2026-12-10 07:37 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; cap 12-10: 48.9 %, then +5 %/day (owner 12-08 14:13); tokens.py 07:24 week: 44.5 %
trunk: dev 6e26ad64 (07:09 land-fast; 2e887ae4 sh90-toast, 082fabd0 sh88-reflow; trunk-watch on 9c3c6408); last full-green: none (trunk-watch 04:00 under the 12-10 cap)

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
| beat4-cause.md (sh-89) | opus high, read-only | done 05:10: cause aside.rs:294/305 + 170 (one pane at a time, slot cap strip/2); design "lay a side"; drop 25d2d521; archived |
| beat4-lay.md (sh-89) | sonnet high | r1 07:37 NOT LANDED: beats 1-4 4 PASS, gate pull red (rv-1 overlap, lay.rs); 275 k context; archived |
| beat4-lay-r2.md (sh-89) | sonnet high | 07:37 started: pull overlap, red unit test first |
| land-fast.md (owner 19:19, 19:20) | sonnet high | LANDED 6e26ad64 07:09 (8521 s, 3 tries): old reds pass, core diff = 9 cells; --jobs 5 gave 6 flakes sh-92..97, lanes use LAND_JOBS=4; archived |
| trunk-watch-r1.md | sonnet medium, standing | 06:55 full gate on 9c3c6408: 51 PASS, 0 FAIL |
## Queue (% week; reserve 0.7 %)
CAP 12-08 38.9 %, 12-09 43.9, 12-10 48.9, 12-11 53.9 (owner 14:13).
0. (rc 11, F7) after beat4-lay: beat 5-6 non-placement acts 24 (no hud-line), 32 (tooltip None), 34 (I2 9 px): check on dev, one lane each or flake rows.
2. qc lane r8 after a full-green dev head (trunk-watch).
5. (rc 3) load flakes sh-91..97 (6 at --jobs 5 in one run): a fix lane per cell that flakes twice in 7 days (procedures 4); trunk-watch full runs decide.
1. (rc 1, 9) co-89, co-93, ti-72..76 merged t182; co-94 MINOR open.
3. (renderer, design/renderer-plan.md) steps 0-3 after fix5 (dj2-3 demo blocker, no timer fix); D22, GPU stall after the take
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/morning-r1 (proxy refuses).
- Push tag v0.9.0-rc.4 (Q15; proxy refuses; on d060dc03).
