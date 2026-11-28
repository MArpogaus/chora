# State

## Now (2026-11-28 16:46 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 11-28 04:00 to 12-05 03:59 UTC, no day cap; tokens.py 16:46 PM only, week use UNMEASURED (lanes not summed); prior week: 100 %, 28 h early; need 95 %/168 h = 0.57 %/h; lanes 5, opus only reviews
session branch: 275acd1e (t163 green); 107 greens

lanes: 4 of 6 (co-reach-r10, gate-cells-r1, flake-chat-r1, tour-rows-r7); t164c red = flake sh-50; t165 d0c65b88 red only mc-sofa (sh-50, 3rd): t166 = d0c65b88 + flake-chat-r1 after its review
burn-down: F1-4, F6, F8 met; F5 open (r10 4/5), flake-xp r2, flake-gate merged; F7 open (take r3: 5 regr, 0 open; 12 red co-44)

## RC
| # | Criterion | State |
|---|---|---|
| 1, 1b | No BLOCK/MAJOR (ledger-sync r1: 14 to 4 open: co-80, co-81, rp9-1 no gate cell, rtr4-4 no cell: next tour round); owner sees v9 | xp, mc, co met; tiling met (pass r3; rpt2-1 fix in t159) |
| 2 | Persona r4 | xp, mc meet; co r16 not met (C2 0/8 persona; co-79 fixed by hand; co-80, co-81 open); tiling: ti-57, rpt2-1 fixed (pass r3) |
| 3 | 3 greens, no flake | open: reds t141, t142, t148, t153 (sh-37); FLAKE-SERIES r10 reruns |
| 4, 5 | CI on a PR; packaging | CI PR at release |
| 6 | Review per area | r1 MERGE-OK (shas: reports/review-*.md) |
| 7 | deny, machete; updates | GUARD-3 49f65382 (t118) |
| 8 | Docs, CHANGELOG, known issues | DOCS-RC r2 MERGE-OK 37730187 |
| 9 | Flakes, window loss | sl-1, sl-2 open |
| 11 | Tour v9 | open = F7 |

## Lanes
| Lane | Model, branch | State |
|---|---|---|
| co-minor-r3.md (Q 2, 0.6 %) | sonnet high, 9fe32136 | MERGE-OK 13:45, t166 |
| co-reach-r10.md (Q 2, 0.9 %) | opus high, 87a9edd3 | s..P8itcorG4qUYB4UHn |
| gate-cells-r1.md (rc 1, 0.3 %) | sonnet medium, 275acd1e | s..N3BywGNDKzG7qPASY |
| flake-xp-r2 (Q 5) | ccf5e94c | MERGE-OK 15:17, t166 |
| flake-chat-r1.md (Q 5, 0.7 %) | sonnet high, 275acd1e | s..N7Vhbq16F4MFHMy5J |
| mc-minor-r7.md (Q 4c, 0.6 %) | sonnet high, d9b79a69 | MERGE-OK 13:40, t164c |
| tour-rows-r7.md (Q 4, F7, 0.8 %) | sonnet high, 0da7c058 | s..N45ZQ3AYY1Zb82eAz |
| tiling-minor-r3.md (Q 3, 0.5 %) | sonnet high, 8f83720c | MERGE-OK 13:30, t164c |
## Queue (% week; 5 % reserve)
2. (rc 2) P2 r16: co-79 fixed by hand 5/5, C2 0/8 persona: co-80 MAJOR (drag path), co-81 verify (lost window): CO-REACH r9 87a9edd3: 5 ids red+fix, stopped 250 k; r10 finishes (co-80c accepted, co-67 kept); co-reach r8 + CO-MINOR r3 9fe32136: t166.
3. (rc 2) tiling: pass r3 met; TILING-MINOR r3 8f83720c in t164c; done for the week.
4. (F7, rc 1, 11) take r2: 88 open, 10 regr; TAKE r4: r3's 5 cleared, 7 new (h1-h1d, m3b, m9, t9); media lost again (friction): TOUR-ROWS r7.
4c. (rc 1b) mc pass r2 met; MC-MINOR r7 d9b79a69 in t164c; done for the week.
5. (F5, rc 3) FLAKE-SERIES r10 4/5 (sh-47); FLAKE-XP r2 ccf5e94c review r2 MERGE-OK (4 minor): t165; then FLAKE-SERIES r11 (haiku) on t166; sh-49, sh-50 chat flakes: FLAKE-CHAT r1.

## Needs owner
- Delete claude/release-rc4 (403).
- rc.4 tag: kept local (owner).
