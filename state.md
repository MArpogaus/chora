# State

## Now (2026-12-08 15:26 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; cap 12-08: 38.9 %, then +5 %/day (owner 14:13); tokens.py 15:22 week: 35.8 % (ledger)
session branch: dc6834319 (t182 green 21:19: co-89, co-93, ti-72..76); 121 greens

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
| demo-pull-a.md: plain pull stood back, lift follows (beat3-cause lane A; B after) | sonnet high, session_016iS3kLUMWJpAaXgsARN8ze | running |
| demo-fix4-shell.md: done at 230 k, head 35e44def9 (items 1-4 green; gate partial); lands via land.sh | sonnet high | archived |
| t184 train-runner-r3.md: 528542c82 ff on dc6834319 | sonnet medium, session_016iS3kQ8xZfBfaRQ3CbaACi | running |
| land-r2.md: land-r1 head 14b6219a9 + workflow-r3 points 1-11 (one --no-ff merge, cells-for.sh, known-red per check), then first landing | sonnet high, session_016iS3kQLpSTQSez4rbfJpkz | running |
| workflow-judge.md: DONE design/workflow-r3.md: adopt r2 with fixes; land-r2 (21 points); land the demo stack first | Fable high | archived |
| stack-triage.md: 8 base reds of the stack: box, flake, stale, regression | sonnet medium, session_016iS3kLAh889WY5s21MNyh8 | running |
## Queue (% week; reserve 0.7 %)
CAP 12-08 38.9 %, 12-09 43.9, 12-10 48.9, 12-11 53.9 (owner 14:13).
0. (merge, owner 14:17, 14:36; design/workflow-r3.md) land-r1 hands back, land-r2 fixes it (one --no-ff merge per landing, cells-for.sh, keep-going, known-red per check); then trunk = dev; workflow-r3 rules apply then. Demo stack lands first: stack-triage, fixes, one landing; pull A runs; B, C after
1. (rc 1, 9) co-89, co-93, ti-72..76 merged t182; co-94 MINOR open.
3. (renderer, design/renderer-plan.md) steps 0-3 after fix5 (dj2-3 demo blocker, no timer fix); D22, GPU stall after the take
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/morning-r1 (proxy refuses).
- Push tag v0.9.0-rc.4 (Q15; proxy refuses; on d060dc03).
