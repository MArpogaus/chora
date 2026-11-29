# State

## Now (2026-11-29 09:15 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 11-28 04:00 to 12-05 03:59 UTC, no day cap; tokens.py 09:15 PM only, week use UNMEASURED (lanes not summed); prior week 100 %; need 95 %/168 h = 0.57 %/h; lanes 5, opus only reviews
session branch: 56ee05d5 (t171 green); 113 greens

lanes: 4 of 6 (review-mem-settle-r3, co-drop-r1, flake-series-r12, tour-v9-take-r7); t171 56ee05d5 green 70 PASS (co-click-r1)
burn-down: F1-4, F6, F8 met; F5 open (r11 4/5, sh-52 new: layout click fly-in), flake-xp r2, flake-gate merged; F7 open (TOUR-ROWS r9 merged t170; next TAKE r7)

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
| co-drop-r1.md (rc 2, 0.8 %) | sonnet high, 56ee05d5, session_016iS3kN9WzndRoLPgpah6B5 | rcrr11-1 (late manager drop) + C2 20 px put-back shift; red first |
| flake-series-r12.md (F5, rc 3, 0.6 %) | haiku high, 56ee05d5, session_016iS3kMedvCHZbC7NScXFUJ | 5 gates on t171 head |
| tour-v9-take-r7.md (F7, rc 1b, 11, 1 %) | haiku high, 56ee05d5, session_016iS3kMF279bHNR6ZdmmuPZ | take on t171: t9, m9, m5b |
| mem-settle-r3.md (rc 9, 1 %) | opus high, fdc894e0, done | rmsr2-1 red 31fb6541 fix fd2b55ed; rmsr2-2 red 3048daf6 fix 5696ef07; held N=10 equal W9, W11; W9 slope bound +3.0 unmet (mmap); gate 70 PASS |
| review-mem-settle-r3.md (rc 9, 0.5 %) | opus high, fdc894e0, session_016iS3kPcidxyze4jRkd6xUk | seeded review, running (start check 09:15) |
## Queue (% week; 5 % reserve)
2. (rc 2) P2 r17-co: C2 3/4, co-80 closed; rco17-1 fixed, CO-CLICK r1 merged t171; CO-DROP r1 running (rcrr11-1, 20 px).
3. (rc 2) tiling: pass r3 met; done for the week.
4. (F7, rc 1, 11) TOUR-ROWS r9 merged (t170, d7e961bc; m5b open). TOUR-V9 TAKE r7 running (haiku, 1 %).
4c. (rc 1b) mc pass r2 met; done for the week.
5. (F5, rc 3) FLAKE-SERIES r11 4/5 on f0c322cb: run 2 layout red, sh-52 new (construct click fly-in, maybe rco17-1); sh-51: FLAKE-BUSY r2 merged t170. FLAKE-SERIES r12 running (haiku, 0.6 %).

## Needs owner
- Delete claude/release-rc4 (403).
- rc.4 tag: kept local (owner).
