# State

## Now (2026-12-08 10:44 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; cap 12-08: 38.9 % (owner +10 % for the day 07:20); tokens.py 10:44 week: 32.2 % (ledger)
session branch: dc6834319 (t182 green 21:19: co-89, co-93, ti-72..76); 121 greens

burn-down: F1-4, F6, F8 met; F5 met (t177 green, no flake); F7 = demo (05:24) open

## RC
| # | Criterion | State |
|---|---|---|
| 1, 1b | No BLOCK/MAJOR; owner sees v9 | xp-61, mc-72/75, co-83..86, 88 fixed (t177/178); co-87 by design; ti-66 backlog |
| 2 | Persona r4 | xp, mc meet; co r17: rco17-1 MAJOR: CO-CLICK r1, co-drop r1 merged t172; tiling: ti-57, rpt2-1 fixed |
| 3 | 3 greens, no flake | open: r12 5/5 green on 56ee05d5; rc 3 needs 3 greens on the candidate + opt-in gates once; sh-52, 53 open |
| 4, 5 | CI on a PR; packaging | CI PR at release |
| 6 | Review per area | r1 MERGE-OK (shas: reports/review-*.md) |
| 7 | deny, machete | GUARD-3 (t118) |
| 8 | Docs, CHANGELOG, known issues | DOCS-RC r2 37730187 |
| 9 | Flakes, window loss | sl-1, sl-2: MEM-SETTLE r4 merged t172; end loop confirms |
| 11 | rc = demo-ready (owner r3): spec r2 passes 2 opus judges; same bar on every user path | open: round 2 running; scene tools next |

## Lanes
| Lane | Model, branch | State |
|---|---|---|
| panel-env.md: sh-83 waybar dies (portal crash, env), precheck red first, fix, full gate --push lands t184 (sh-82 eccf0b2d2) | sonnet high, session_016iS3kLE7zx8ZKf7y7wMwUT | fix green, gate --push running 10:44 |
| cyl-turn r7 eccf0b2d2: sh-82 fixed; sh-83 cause found; $8.8 | sonnet high | archived |
| demo-int.md: merge 5 fix3 heads on 1ff1f5fe4, playbook conflicts, clippy restyle 61/60, full gate | sonnet high, session_016iS3kQQdPm52yVZ5RvKiU2 | gate ~50/92 10:42 (reds: doors, cylinder, pixels; pixels = sh-82 not on base) |
| demo-fix4-construct PARTIAL 9655e9135 (context cap): dj2-20, dj2-21, do-3 closed (unit tests); do-2 owner variant, dj2-3 open, routes in reports/demo-fix3.md; no gate, no playbook | sonnet high | archived |
| demo-fix3-shell PARTIAL 8113756e5: beats 5, 7, 8 red | sonnet high | archived |
| demo-fix3-xp PARTIAL 691028fa9: do-5 open (needs shell xp-context switch); dj2-12 menus inert | sonnet high | archived |
## Queue (% week; reserve 0.7 %)
CAP 12-08: 38.9 % (owner +10 % for the day).
0. (DEMO, RC 11) owner 12-08 07:20 +10 %: r5, demo-int running; then fix4-shell (~0.5), fix5-construct (9655e9135 on demo-int: do-2, beats 3-6 ~0.6); train; take; 2 judges (~0.6). Reader: design/open-questions.md
1. (rc 1, 9) co-89, co-93, ti-72..76 merged t182; co-94 MINOR open.
3. (renderer, design/renderer-plan.md) core lanes after the demo train: perf harness, event redraw, frame clock, atomic multi-client tx (dj2-3, no timer fix), D22, GPU stall
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/morning-r1 (proxy refuses).
- Push tag v0.9.0-rc.4 (Q15; proxy refuses; on d060dc03).
