# State

## Now (2026-11-29 11:18 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 11-28 04:00 to 12-05 03:59 UTC, no day cap; tokens.py 11:18 PM only, week use UNMEASURED (lanes not summed); prior week 100 %; need 95 %/168 h = 0.57 %/h; lanes 5, opus only reviews
session branch: 56ee05d5 (t171 green); 113 greens

lanes: 0 of 6, session stopped 11-29 11:16 (HANDOFF.md); PM triggers disabled; t171 56ee05d5 green 70 PASS (co-click-r1)
burn-down: F1-4, F6, F8 met; F5 open (r11 4/5, sh-52 new: layout click fly-in), flake-xp r2, flake-gate merged; F7 open (TOUR-ROWS r9 merged t170; next TAKE r7)

## RC
| # | Criterion | State |
|---|---|---|
| 1, 1b | No BLOCK/MAJOR; owner sees v9 | xp, mc, co met; tiling met (pass r3; rpt2-1 fix in t159) |
| 2 | Persona r4 | xp, mc meet; co r17 not met: C2 3/4 (co-80 closed), co-81 lost-window closed; rco17-1 MAJOR (I3): CO-CLICK r1; tiling: ti-57, rpt2-1 fixed (pass r3) |
| 3 | 3 greens, no flake | open: reds t141, t142, t148, t153 (sh-37); FLAKE-SERIES r10 reruns |
| 4, 5 | CI on a PR; packaging | CI PR at release |
| 6 | Review per area | r1 MERGE-OK (shas: reports/review-*.md) |
| 7 | deny, machete; updates | GUARD-3 49f65382 (t118) |
| 8 | Docs, CHANGELOG, known issues | DOCS-RC r2 MERGE-OK 37730187 |
| 9 | Flakes, window loss | sl-1, sl-2 open: live heap no leak (W9 bound +0.155 N=25); held cameras grow (rmsr2-2), closed app scene (rmsr2-1): MEM-SETTLE r3 review FIX (rmsr3-1 MAJOR; sl-1 may close, sl-2 waits): MEM-SETTLE r4 |
| 11 | Tour v9 | open = F7 |

## Lanes
STOPPED 11-29 11:16 (owner: tokens out). co-drop-r1, mem-settle-r4, tour-baseline-r1 interrupted, told to push WIP; flake-series-r12 idle. None merged. See HANDOFF.md.
## Queue (% week; 5 % reserve)
Stopped. Next steps and estimate: HANDOFF.md. Script: design/demo-playbook.md.
## Needs owner
- Delete claude/release-rc4 (403).
- rc.4 tag: kept local (owner).
