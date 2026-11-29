# State

## Now (2026-11-29 05:35 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 11-28 04:00 to 12-05 03:59 UTC, no day cap; tokens.py 05:35 PM only, week use UNMEASURED (lanes not summed); prior week 100 %; need 95 %/168 h = 0.57 %/h; lanes 5, opus only reviews
session branch: 1000c8fc (t169 green); 111 greens

lanes: 1 of 6 (mem-settle-r3); co-click-r1 MERGE-OK for t171; train t170 (tour-rows-r9, flake-busy-r2) gate running; t169 1000c8fc green 70 PASS (co-reach r11)
burn-down: F1-4, F6, F8 met; F5 open (r11 4/5, sh-52 new: layout click fly-in), flake-xp r2, flake-gate merged; F7 open (TOUR-ROWS r9 MERGE-OK: t9 = xp emptied transcript, fixed; t170; then TAKE r7)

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
| 9 | Flakes, window loss | sl-1, sl-2 open: live heap no leak (W9 bound +0.155 N=25); held cameras grow (rmsr2-2), closed app scene (rmsr2-1): MEM-SETTLE r3 |
| 11 | Tour v9 | open = F7 |

## Lanes
| Lane | Model, branch | State |
|---|---|---|
| co-click-r1.md (rc 1, 2, 0.8 %) | sonnet high, 5ea2af6e, done | rco17-1 fixed (red a5af8fc4, fix cb8b1195), cell 10/10; PM review MERGE-OK: train t171 after t170 |
| mem-settle-r3.md (rc 9, 1 %) | opus high, cbd95989 | r2 review FIX: rmsr2-1 (closed app window keeps scene meta), rmsr2-2 (held cameras grow, D43); red, fix, held N=10, gate |
## Queue (% week; 5 % reserve)
2. (rc 2) P2 r17-co: C2 3/4, co-80 closed; rco17-1 fixed, CO-CLICK r1 MERGE-OK (t171); then rcrr11-1 (sonnet).
3. (rc 2) tiling: pass r3 met; done for the week.
4. (F7, rc 1, 11) TOUR-ROWS r9 MERGE-OK (PM review, 51 lines; rtr7-1 red a98b0962, fix dc1192cb; m9 same cause; m5b open): t170. Then TOUR-V9 TAKE r7 (sonnet, 1 %).
4c. (rc 1b) mc pass r2 met; done for the week.
5. (F5, rc 3) FLAKE-SERIES r11 4/5 on f0c322cb: run 2 layout red, sh-52 new (construct click fly-in, maybe rco17-1); sh-51: FLAKE-BUSY r2 MERGE-OK (forced 10/10 red, then state wait; PM review): t170. After CO-CLICK r1 merges: FLAKE-SERIES r12 (haiku, 0.6 %).

## Needs owner
- Delete claude/release-rc4 (403).
- rc.4 tag: kept local (owner).
