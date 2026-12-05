# State

## Now (2026-12-05 20:37 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; STOP at 20 % weekly use, then tidy up, resume near week end (owner 20:34); owner reads 9 % at 20:35; tokens.py 20:37 MISSING (never built, H-BUD; no measure); 1 opus lane (demo-scene-r1, cylinder)
session branch: 127be1e14 (t179b green 13:30); 120 greens

t180 RED 19:26: settings-dark-paths launcher click misses, 2/2 alone; bisect 19:46: ti-majors-r1 08e67ece9 + demo-polish-r1 (row moved, cell clicks y 253) -> demo-hang-r2; demo trains wait. t182 now = 127be1e14 + ti-majors-r3 f8a7f1a94 + co-93-r1 f1217bc63 (co-89, ti-72..76, co-93)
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
| 11 | Demo playbook: 9 beats 3x green, recorded, video published | open: settings-dark-paths -> demo-hang-r2; then playbook 3x, record |

## Lanes
| Lane | Model, branch | State |
|---|---|---|
| train-runner-r2.md (t182 combined, 19:48) | sonnet medium, 56e5528d7 | session_016iS3kN1oPXKY1YbDKno3o3 |
| demo-scene-r1.md (cylinder, dm-13..16) | opus high, cb62d4456 | session_016iS3kNJyX2KBDaAEUF7KCJ |
| demo-polish-r4.md (rice, dark, ending, pacing) | sonnet high, cb62d4456 | session_016iS3kLAu2bZkehsfE4EYTY |
| demo-hang-r2.md (t180 red, tiling launcher row) | sonnet high, acfe672e8 | session_016iS3kL3bVM5EEAtJvvS3jt |
## Queue (% week; 5 % reserve)
CAP (owner 05:27, 05:28): 20 % this week for today; demo first, then swarm tests + fixes; start nothing above 17 %.
0. (DEMO, top, owner 12-05) demo-hang-r1 t180 RED -> demo-hang-r2; demo-polish-r1 partial 15:42; r2 ($22.9) closed dm-1, dm-3 (fire); judge r2: dm-18 BLOCK + 9 MAJOR -> r3 (BLOCK, drag-out, pacing), r4 (owner spec 20:34, demo-playbook); swarm-8-r1 done 14:17.
1. (rc 1, 9) co-89, co-93, ti-72..76 -> t182 (co-94 MINOR open); next swarm after t180 with a cube-scene persona start (beats 1, 2, 7-9 unwalked).
3. (rc 9, 1) CALL-DEADLINE (ar-1); ar-4/5/6/9 into round-2 briefs (backlog: Code review 12-04).
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/release-rc4, claude/morning-r1 (bad identity).
- rc.4 tag: local (owner).
