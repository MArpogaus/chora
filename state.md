# State

## Now (2026-12-04 12:54 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week to 12-05 04:00 UTC (05:00 German time); owner 58 % used at 12:04; 42 % over 15.9 h = 2.6 %/h; tokens.py 12:51 PM 1.1 % today (lanes not counted); 1 opus lane (cylinder)
session branch: 670e79d0 (t172 green, co-drop + mem-settle r4); 114 greens

lanes: 6 build + swarm-7 (run only); cap 8 from t173b; one end review loop
burn-down: F1-4, F6, F8 met; F5 open (flakes sh-52..55: flake-hunt-r1; kit coverage not measured); F7 open (TOUR-ROWS r9 merged t170; next TAKE r7)

## RC
| # | Criterion | State |
|---|---|---|
| 1, 1b | No BLOCK/MAJOR; owner sees v9 | xp, mc, co met; tiling met (pass r3; rpt2-1 fix in t159) |
| 2 | Persona r4 | xp, mc meet; co r17 not met: C2 3/4 (co-80 closed), co-81 lost-window closed; rco17-1 MAJOR (I3): CO-CLICK r1, co-drop r1 merged t172; tiling: ti-57, rpt2-1 fixed (pass r3) |
| 3 | 3 greens, no flake | open: r12 5/5 green on 56ee05d5; rc 3 needs 3 greens on the candidate + opt-in gates once; sh-52, sh-53 open (seen once) |
| 4, 5 | CI on a PR; packaging | CI PR at release |
| 6 | Review per area | r1 MERGE-OK (shas: reports/review-*.md) |
| 7 | deny, machete; updates | GUARD-3 49f65382 (t118) |
| 8 | Docs, CHANGELOG, known issues | DOCS-RC r2 MERGE-OK 37730187 |
| 9 | Flakes, window loss | sl-1, sl-2: MEM-SETTLE r4 merged t172 670e79d0 (review r1 MERGE-OK); end loop confirms |
| 11 | Tour v9 | open = F7 |

## Lanes
| Lane | Model, branch | State |
|---|---|---|
| flake-hunt-r1.md (rc 3, sh-52..55) | sonnet high, 670e79d0 | running session_016iS3kQidNBFz3tiT93DGRF (12:10) |
| swarm-7-r1.md (queue 2, haiku tests) | sonnet medium, standing | running session_016iS3kNLPLuEPiwxTCSooAM (12:14) |
| call-deadline-r1.md (queue 3, ar-1) | sonnet medium, 56ee05d5 | r1b: agent 800 ms < voice 1 s; session_016iS3kMhoRSzQ6A8k2tqniA |
| tidy-s1-r1.md (queue 3, sr-2) | sonnet high, 043384c6 | running session_016iS3kNSRyy6zP5NmA9MNfA (12:54) |
| cylinder-r1.md (queue 2, ar-6) | opus high, 7f314781 | running session_016iS3kNeRoMVJ6xcxQjFCjp (11:59); one-cube-r1 7f314781, screencast-r2 550dcb70 DONE, join t174 |
| settings-dark-r2.md (queue 2, ar-4/12) | sonnet high, 5770989a | running session_016iS3kP2mTw66C5qQayVsEW (11:04) |
| burn-effect-r2.md (queue 2, beat 9) | sonnet medium, ba2e3292 | running session_016iS3kLFi1UxkK8zR7GiwBv (11:13) |
## Queue (% week; 5 % reserve)
1. (F7 demo) t173 red: wm-pane flake (still panes draw), 3/3 green alone; t173b rerun since 12:04, ~100 min. Then t174.
2. (F7 demo) six beat lanes running; round 2 per handback; record when playbook green 3x.
3. (rc 9 code) CALL-DEADLINE (ar-1); rolling TIDY lane (owner 12:07), one round per train from t173b, 6th slot; ar-4/5/6/9 into round-2 briefs (backlog: Code review 12-04).
4. (rc 6) end review loop (dev-conventions 4) on the session branch after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/release-rc4 (403).
- rc.4 tag: kept local (owner).
