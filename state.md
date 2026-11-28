# State

## Now (2026-11-28 23:26 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 11-28 04:00 to 12-05 03:59 UTC, no day cap; tokens.py 23:26 PM only, week use UNMEASURED (lanes not summed); prior week: 100 %, 28 h early; need 95 %/168 h = 0.57 %/h; lanes 5, opus only reviews
session branch: 96a54a72 (t167 green); 109 greens

lanes: 4 of 6 (tour-v9-take-r5, review-co-reach-r11, flake-series-r11, mem-settle-r1); t168 6c283081 (+ tour-rows r8) gate since 22:05; t167 96a54a72 green 70 PASS (tour-rows r7)
burn-down: F1-4, F6, F8 met; F5 open (r10 4/5), flake-xp r2, flake-gate merged; F7 open (take r3: 5 regr, 0 open; 12 red co-44)

## RC
| # | Criterion | State |
|---|---|---|
| 1, 1b | No BLOCK/MAJOR (ledger-sync r1: 14 to 4 open: co-80, co-81, rp9-1 fixed t166, rtr4-4 cell: TOUR-ROWS r8); owner sees v9 | xp, mc, co met; tiling met (pass r3; rpt2-1 fix in t159) |
| 2 | Persona r4 | xp, mc meet; co r16 not met (C2 0/8 persona; co-79 fixed by hand; co-80, co-81 open); tiling: ti-57, rpt2-1 fixed (pass r3) |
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
| co-reach-r11 (Q 2) | 56ff70cb | DONE 23:25: rcrr10-1/2/3 red+fix, gate 70 PASS
| review-co-reach-r11.md (0.4 %) | opus high, 56ff70cb | starting
| tour-v9-take-r5.md (F7, 1 %) | haiku high, 96a54a72 | s..MfL6EkUZdjYQVsGoG |
| mem-settle-r1.md (rc 9, 1.2 %) | opus high, 0dee767d | s..QU3WqDmVyai98ht3i |
| tour-rows-r8 (Q 4) | e5bb342b | MERGE-OK 22:05 (PM, 62 lines): rtr7-1 red+fix, rtr4-4 cell exists; t168 running
| flake-series-r11.md (Q 5, rc 3, 0.6 %) | haiku high, f0c322cb | s..NGPjQbaDZcCwQjddm |
## Queue (% week; 5 % reserve)
2. (rc 2) P2 r16: co-79 fixed by hand 5/5, C2 0/8 persona: co-80 MAJOR (drag path), co-81 verify (lost window): CO-REACH r9 87a9edd3: 5 ids red+fix, stopped 250 k; r10 4b053fd6 review FIX (rcrr10-1 MAJOR); r11 fixes; co-reach r8, CO-MINOR r3 merged t166.
3. (rc 2) tiling: pass r3 met; done for the week.
4. (F7, rc 1, 11) TAKE r4: 7 new; TOUR-ROWS r7 463487de: 5 rowed, m9/t9 not reproduced (rtr7-1/2 MINOR), merged t167; r8 e5bb342b MERGE-OK (mc-sofa red = sh-50 on old base), t168; TAKE r5 on t167.
4c. (rc 1b) mc pass r2 met; done for the week.
5. (F5, rc 3) FLAKE-SERIES r10 4/5 (sh-47); FLAKE-XP r2, FLAKE-CHAT r1 merged t166 (sh-49, sh-50 fixed); FLAKE-SERIES r11 (haiku) on f0c322cb; sh-51 not reproduced 0/40 (FLAKE-BUSY r1; lead: late events subscriber), watched by r11.

## Needs owner
- Delete claude/release-rc4 (403).
- rc.4 tag: kept local (owner).
