# State

## Now (2026-12-04 09:09 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week to 12-05 04:00 UTC (owner 12-04: reset 05:00 German time); owner 52 % used at 08:3x; 48 % over 19.4 h = 2.5 %/h; tokens.py 09:09 PM 0.3 % today (lanes not counted); 2 opus build lanes because design (DB12, N2)
session branch: 56ee05d5 (t171 green); 113 greens

lanes: 6 of 6, resumed 12-04; reviews postponed to one end loop (owner 09:03) (owner: full pace to demo); triggers on; t171 56ee05d5 green 70 PASS (co-click-r1)
burn-down: F1-4, F6, F8 met; F5 open (flake part: r12 5/5 on 56ee05d5; kit coverage 80 % not measured), flake-xp r2, flake-gate merged; F7 open (TOUR-ROWS r9 merged t170; next TAKE r7)

## RC
| # | Criterion | State |
|---|---|---|
| 1, 1b | No BLOCK/MAJOR; owner sees v9 | xp, mc, co met; tiling met (pass r3; rpt2-1 fix in t159) |
| 2 | Persona r4 | xp, mc meet; co r17 not met: C2 3/4 (co-80 closed), co-81 lost-window closed; rco17-1 MAJOR (I3): CO-CLICK r1; tiling: ti-57, rpt2-1 fixed (pass r3) |
| 3 | 3 greens, no flake | open: r12 5/5 green on 56ee05d5 (PM check 12-04: logs gone, report only); rc 3 needs 3 greens on the candidate + opt-in gates once; sh-52, sh-53 open (seen once) |
| 4, 5 | CI on a PR; packaging | CI PR at release |
| 6 | Review per area | r1 MERGE-OK (shas: reports/review-*.md) |
| 7 | deny, machete; updates | GUARD-3 49f65382 (t118) |
| 8 | Docs, CHANGELOG, known issues | DOCS-RC r2 MERGE-OK 37730187 |
| 9 | Flakes, window loss | sl-1, sl-2 open: live heap no leak (W9 bound +0.155 N=25); held cameras grow (rmsr2-2), closed app scene (rmsr2-1): MEM-SETTLE r3 review FIX (rmsr3-1 MAJOR; sl-1 may close, sl-2 waits): MEM-SETTLE r4 |
| 11 | Tour v9 | open = F7 |

## Lanes
| Lane | Model, branch | State |
|---|---|---|
| demo-playbook-r1.md (beats 3, 5, rc 11) | sonnet high, 56ee05d5 | running session_016iS3kMKmrJ9jQQ8qWkGzDE (08:45) |
| voice-look-r1.md (beat 4) | sonnet high, 56ee05d5 | running session_016iS3kNjX8z8V7Ruh8RgUrq (08:45) |
| screencast-r1.md (beat 2) | sonnet high, 56ee05d5 | running session_016iS3kNjtTmnbrFE7gTjzyw (08:45) |
| one-cube-r1.md (DB12, beats 3, 5) | opus high, 56ee05d5 | running session_016iS3kQG1TxMrpQZeTefz7i (08:45) |
| settings-dark-r1.md (N2, beat 6) | opus high, 56ee05d5 | running session_016iS3kM5cZQdixBxvoCU9fb (08:45) |
| arch-review-r1.md | opus high, 56ee05d5 | starting |
| style-review-r1.md | sonnet high, 56ee05d5 | starting |
| burn-effect-r1.md (S3, beat 9) | sonnet high, 56ee05d5 | running session_016iS3kLRGixPDQnsn94to6E (08:45) |
## Queue (% week; 5 % reserve)
1. (rc 2, 9) train t172 (co-drop ed685915 + mem-settle caa5c813, review r1 MERGE-OK) running since 09:03, ~100 min.
2. (demo) six beat lanes running; round 2 per handback; record when playbook green 3x.
3. (rc 6) end review loop (dev-conventions 4) on the session branch after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/release-rc4 (403).
- rc.4 tag: kept local (owner).
