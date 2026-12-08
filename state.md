# State

## Now (2026-12-08 23:10 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; cap 12-08: 38.9 %, then +5 %/day (owner 14:13); tokens.py 23:10 week: 39.0 % (cap 12-08 reached; PM only till 00:05)
session branch: e6cbd2a87 (land-r2 landed 21:21, land.sh + flake rule); next: dev = trunk (claude/trunk-dev f00371ad)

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
| demo-place-b.md: stopped at context cap; items 1-3 in, head 065f6bac0 (373 unit green); beats 1-4, cells, PULL_DEBUG not rerun | opus high | archived |
| demo-fix4-shell.md: done at 230 k, head 35e44def9 (items 1-4 green; gate partial); lands via land.sh | sonnet high | archived |
| land-r2.md: LANDED e6cbd2a87 21:21 (try 4; flakes matrix, mc-remote, playbook green alone: sh-84..86); full gate on f00371ad: 5 red, rerun alone; gate-lib real (cec0ff3d fix) | sonnet high | archived; landed |
| stack-fix-r1.md: blocked 16:49 at step 0 (fuzzel: codeberg 504 in setup; curl now retries); restart 12-09 00:05 (day cap) | sonnet high | archived |
| demo-place-b-proof.md: proof of 065f6bac0 (beats 1-4, cells, stage 9 cause); start 12-09 00:05 | sonnet medium | queued |
## Queue (% week; reserve 0.7 %)
CAP 12-08 38.9 %, 12-09 43.9, 12-10 48.9, 12-11 53.9 (owner 14:13).
0. (merge, owner 14:17, 14:36; design/workflow-r3.md) land-r1 hands back, land-r2 fixes it; then trunk = dev; workflow-r3 rules apply then. Demo stack lands first: stack-fix-r1 (restart 12-09 00:05), one landing; pull A done b544600fb; B 065f6bac0 unproven: proof lane 12-09 00:05 (~0.3 %)
1. (rc 1, 9) co-89, co-93, ti-72..76 merged t182; co-94 MINOR open.
3. (renderer, design/renderer-plan.md) steps 0-3 after fix5 (dj2-3 demo blocker, no timer fix); D22, GPU stall after the take
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/morning-r1 (proxy refuses).
- Push tag v0.9.0-rc.4 (Q15; proxy refuses; on d060dc03).
