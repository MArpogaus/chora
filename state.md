# State

## Now (2026-12-04 19:15 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week to 12-05 04:00 UTC; owner 65 % at 15:33, est 69.5 % 17:48; 30.5 % / 10.2 h = 3.0 %/h (did 2.0); tokens.py 17:48; 1 opus (qc)
session branch: 670e79d0 (t172 green); 114 greens

lanes: cap 8 + runner; MERGE-OK waiting: swarm-7 891058e9, call-deadline db153353, tidy-s1 0f22d147, xp-drop e7aa02287, cylinder-r2 607cb090, beats24 d7d1627f, burn-r3 da7a8730, screencast-r2 550dcb704, tiling-close c03d433f3, qc-r1 22edcc6a, morning-r1b e0acb981 (t175)
burn-down: F1-4, F6, F8 met; F5 open (sh-52..61); F7 open

## RC
| # | Criterion | State |
|---|---|---|
| 1, 1b | No BLOCK/MAJOR; owner sees v9 | xp met; co-83, co-84, mc-66 MAJOR open (swarm-7 r3); tiling met (pass r3; rpt2-1 fix in t159) |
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
| flake-load-r1.md | sonnet high, 670e79d0 | session_016iS3kMLJMF9sqnfVmwf4Wx |
| xp-minors-r1.md (xp-51..53) | sonnet medium, 670e79d0 | session_016iS3kQ5u1D4qCVbfvo28EU |
| settings-dark-r4.md | sonnet high, 1d117e8f | session_016iS3kP4hJhxx8iWtnBxfbc |
| ti-minors-r1.md | sonnet high, 670e79d0 | session_016iS3kNDQuH5FmUHdEyN39Z |
| mc-remote-r1.md | sonnet high, 670e79d0 | session_016iS3kMfxncA57uAQFEUYTx |
| gate-shard-r1.md | sonnet high, 670e79d0 | session_016iS3kNbpXYNaE3PuiD2x7J |
| sh56-r1.md | sonnet high, 670e79d0 | session_016iS3kLKr3q6MTGdQ9pJNzS |
| co-majors-r1.md (morning slot) | sonnet high, 670e79d0 | session_016iS3kMkrUMtTK7xaXNFfkc |
| train-runner-r1.md (queue 1) | sonnet medium, standing | session_016iS3kL62M4AwYmHoszWGPJ |
## Queue (% week; 5 % reserve)
0. (rc 1) co-majors-r1, mc-remote-r1 (mc-66 MAJOR), ti-minors-r1 running; next slot: co-82 after co MAJORs, xp-54/55.
1. (F7) t174 = 043384c6 (gate 3, --jobs 2); t175 = MERGE-OK list in Now; settings-dark a46f7ce3, demo-playbook, one-cube.
2. (F7 demo) beat lanes; round 2 per handback; record when playbook green 3x.
3. (rc 9, 1) swarm-7 waves; CALL-DEADLINE (ar-1); ar-4/5/6/9 into round-2 briefs (backlog: Code review 12-04).
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/release-rc4, claude/morning-r1 (bad identity).
- rc.4 tag: local (owner).
