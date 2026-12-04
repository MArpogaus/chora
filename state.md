# State

## Now (2026-12-04 15:34 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week to 12-05 04:00 UTC (05:00 German time); owner 65 % at 15:33; 35 % over 12.5 h = 2.8 %/h (did 2.0); tokens.py 14:43; 1 opus (qc)
session branch: 670e79d0 (t172 green); 114 greens

lanes: 8 build + swarm-7, runner (standing); cap 8; MERGE-OK waiting: swarm-7 0e7a2dcb1, call-deadline db153353, tidy-s1 0f22d147, xp-drop e7aa02287, cylinder 6104afd4, burn-r2 f8141461, screencast-r2 550dcb704 (t175)
burn-down: F1-4, F6, F8 met; F5 open (sh-52..57 flake-hunt; kit cov.); F7 open (TOUR-ROWS r9 t170; next TAKE r7)

## RC
| # | Criterion | State |
|---|---|---|
| 1, 1b | No BLOCK/MAJOR; owner sees v9 | xp, mc, co met; tiling met (pass r3; rpt2-1 fix in t159) |
| 2 | Persona r4 | xp, mc meet; co r17: rco17-1 MAJOR: CO-CLICK r1, co-drop r1 merged t172; tiling: ti-57, rpt2-1 fixed |
| 3 | 3 greens, no flake | open: r12 5/5 green on 56ee05d5; rc 3 needs 3 greens on the candidate + opt-in gates once; sh-52, sh-53 open (seen once) |
| 4, 5 | CI on a PR; packaging | CI PR at release |
| 6 | Review per area | r1 MERGE-OK (shas: reports/review-*.md) |
| 7 | deny, machete | GUARD-3 (t118) |
| 8 | Docs, CHANGELOG, known issues | DOCS-RC r2 37730187 |
| 9 | Flakes, window loss | sl-1, sl-2: MEM-SETTLE r4 merged t172; end loop confirms |
| 11 | Tour v9 | open = F7 |

## Lanes
| Lane | Model, branch | State |
|---|---|---|
| flake-hunt-r1.md | sonnet high, 670e79d0 | session_016iS3kQidNBFz3tiT93DGRF |
| qc-r1.md | opus high, standing | session_016iS3kLjxsggFVEnG8Jd7ZN |
| beats24-r1.md | sonnet medium, 043384c6 | session_016iS3kMr2XLBXxQaurjG7Er |
| morning-r1.md | sonnet high, 043384c6, r1b | session_016iS3kNXWKiYzQMmgTUt1TW |
| tiling-close-r1.md | sonnet high, 670e79d0 | session_016iS3kMDPNmKxP5hg2E89dJ |
| settings-dark-r4.md | sonnet high, 1d117e8f | session_016iS3kP4hJhxx8iWtnBxfbc |
| cylinder-r2.md (beat 7) | sonnet high, 6104afd4 | session_016iS3kNhZZos3VJotKmPhsT |
| burn-effect-r3.md (beat 9) | sonnet medium, f8141461 | session_016iS3kP7s3pYnsv7CCNf7ke |
| gate-shard-r1.md (13:01 item 4) | sonnet high, 670e79d0 | session_016iS3kNbpXYNaE3PuiD2x7J |
| swarm-7-r2.md | sonnet medium, standing | session_016iS3kLC9CK9NFZ4a7HusKh |
| train-runner-r1.md (queue 1) | sonnet medium, standing | session_016iS3kL62M4AwYmHoszWGPJ |
## Queue (% week; 5 % reserve)
1. (F7) t174 = 043384c6: doors red, rerun; t175: swarm-7 harness, screencast-r2, settings-dark a46f7ce3, demo-playbook, one-cube, burn-effect, call-deadline, tidy-s1, xp-drop.
2. (F7 demo) beat lanes; round 2 per handback; record when playbook green 3x.
3. (rc 9, 1) ti-58; swarm-7-r2 (harness, quiet perf, waves); CALL-DEADLINE (ar-1); ar-4/5/6/9 into round-2 briefs (backlog: Code review 12-04).
4. (rc 6) end review loop (dev-conventions 4) on the session branch after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/release-rc4, claude/morning-r1 (bad identity).
- rc.4 tag: kept local (owner).
