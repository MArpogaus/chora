# State

## Now (2026-11-29 03:16 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 11-28 04:00 to 12-05 03:59 UTC, no day cap; tokens.py 03:16 PM only, week use UNMEASURED (lanes not summed); prior week 100 %; need 95 %/168 h = 0.57 %/h; lanes 5, opus only reviews
session branch: 1000c8fc (t169 green); 111 greens

lanes: 4 of 6 (tour-rows-r9, mem-settle-r2, co-click-r1, flake-busy-r2); t169 1000c8fc green 70 PASS (co-reach r11)
burn-down: F1-4, F6, F8 met; F5 open (r11 4/5, sh-52 new: layout click fly-in), flake-xp r2, flake-gate merged; F7 open (take r6: regr 7, t9 break; TOUR-ROWS r9)

## RC
| # | Criterion | State |
|---|---|---|
| 1, 1b | No BLOCK/MAJOR (ledger-sync r1: 14 to 4 open: co-80, co-81, rp9-1 fixed t166, rtr4-4 cell: TOUR-ROWS r8); owner sees v9 | xp, mc, co met; tiling met (pass r3; rpt2-1 fix in t159) |
| 2 | Persona r4 | xp, mc meet; co r17 not met: C2 3/4 (co-80 closed), co-81 lost-window closed; rco17-1 MAJOR (I3): CO-CLICK r1; tiling: ti-57, rpt2-1 fixed (pass r3) |
| 3 | 3 greens, no flake | open: reds t141, t142, t148, t153 (sh-37); FLAKE-SERIES r10 reruns |
| 4, 5 | CI on a PR; packaging | CI PR at release |
| 6 | Review per area | r1 MERGE-OK (shas: reports/review-*.md) |
| 7 | deny, machete; updates | GUARD-3 49f65382 (t118) |
| 8 | Docs, CHANGELOG, known issues | DOCS-RC r2 MERGE-OK 37730187 |
| 9 | Flakes, window loss | sl-1, sl-2 open (sim-long r3: settled RSS +19..50 %, fds rise): MEM-SETTLE r1 |
| 11 | Tour v9 | open = F7 |

## Lanes
| Lane | Model, branch | State |
|---|---|---|
| co-click-r1.md (rc 1, 2, 0.8 %) | sonnet high, 1000c8fc, s..PupndeSHnoSTRjTRY | rco17-1 MAJOR (I3, click at side pane in use mode): red cell, fix, gate |
| tour-rows-r9.md (F7, 0.8 %) | sonnet high, 6c283081, s..PJzmnvAZDbxYMW4HU | take r6: t9 break 2/2 (rtr7-1 MAJOR), m9 other page, m5b new; regr 7 |
| mem-settle-r2.md (rc 9, 1.2 %) | opus high, 9dd8eb21, s..Mu7p71KLvBDMJRFPP | fix 9468f6cd, W11/W9 rerun; r1 FIX (rmsr1-1, rmsr1-2); row-9 bar: stricter proposed |
| flake-busy-r2.md (rc 3, 0.5 %) | sonnet medium, 1000c8fc | sh-51: forced late subscriber repro, red cell, state wait |
## Queue (% week; 5 % reserve)
2. (rc 2) P2 r17-co: C2 3/4, co-80 closed; rco17-1 MAJOR (I3): CO-CLICK r1 running; then rcrr11-1 (rule 6).
3. (rc 2) tiling: pass r3 met; done for the week.
4. (F7, rc 1, 11) TOUR-ROWS r7, r8 merged t167, t168; TAKE r6: t9 breaks 2/2, regr 7, m9 other page; TOUR-ROWS r9 (rtr7-1 MAJOR) running.
4c. (rc 1b) mc pass r2 met; done for the week.
5. (F5, rc 3) FLAKE-SERIES r11 4/5 on f0c322cb: run 2 layout red, sh-52 new (construct click fly-in, maybe rco17-1); sh-51: FLAKE-BUSY r2 (forced late subscriber). After CO-CLICK r1 merges: FLAKE-SERIES r12 (haiku, 0.6 %).

## Needs owner
- Delete claude/release-rc4 (403).
- rc.4 tag: kept local (owner).
