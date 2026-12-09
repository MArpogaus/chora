# State

## Now (2026-12-09 10:27 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; cap 12-09: 43.9 %, then +5 %/day (owner 12-08 14:13); tokens.py 10:26 week: 41.7 %
trunk: dev cec0ff3d (12-08 23:45; old session branch frozen there); last full-green: none (e2e-2 tiling-apps-click red on trunk, sh-87)

burn-down: F1-4, F6, F8 met; F5 met (t177 green; 4 load flakes in todo); F7 = demo (05:24) open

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
| land-r2.md: LANDED e6cbd2a87; dev = cec0ff3d (full gate: gate-lib fixed, 3 flakes, sh-87 base red) | sonnet high | archived; landed |
| stack-fix-r2.md: stopped 05:41 at 256 k, head e1c34964f; e2e-1 flake sh-88 | sonnet high | archived |
| stack-land.md: land.sh 07:43 red: pull (do-2 drop 867,413 not 700,400; red alone, real); nothing on dev | sonnet medium | archived |
| stack-pull-fix.md: pull red on 27de819c1, unit first, then land.sh | sonnet high, session_016iS3kMZ54bHHyKMVxqM3x2 | 10:23 land.sh died at 83/92 (worker restart), rerun; fix unpushed (PM 10:25) |
## Queue (% week; reserve 0.7 %)
CAP 12-08 38.9 %, 12-09 43.9, 12-10 48.9, 12-11 53.9 (owner 14:13).
0. (rc 11, F7) stack-pull-fix (timebox 11:00 UTC, else split: stack alone, proof after): pull red on the stack + proof merge; then land.sh lands stack + proof + fix as one landing, playbook known-red sh-89 (48 h: to 12-11 06:00). Trunk = dev cec0ff3d; workflow-r3 applied 12-09 00:40.
2. (rc 11, F7, sh-89) after the landing: beat3-bisect.md (beat 3 red at act 1 after the pull fix) and briefs/beat4-replace.md: re-place panes on a pose change (fly-out): red unit first; base = dev after stack-land; removes sh-89 known-red; sonnet high ~0.5 %
1. (rc 1, 9) co-89, co-93, ti-72..76 merged t182; co-94 MINOR open.
3. (renderer, design/renderer-plan.md) steps 0-3 after fix5 (dj2-3 demo blocker, no timer fix); D22, GPU stall after the take
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/morning-r1 (proxy refuses).
- Push tag v0.9.0-rc.4 (Q15; proxy refuses; on d060dc03).
