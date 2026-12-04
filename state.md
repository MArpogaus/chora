# State

## Now (2026-12-04 21:39 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week to 12-05 04:00 UTC; owner 65 % at 15:33, est 72 % 20:16 (2.0 %/h); 28 % / 7.7 h = 3.6 %/h; tokens.py 21:26 (PM 2.8 % today); 1 opus (qc)
session branch: 6a92bd45a (t174b green 21:21); 115 greens

cap 8; t175: ti-min 0176a9ccf, shard 320a5500e, xp-min 4b8204268, swarm-7 891058e9, cdl db153353, tidy-s1 0f22d147, xp-drop e7aa02287, cyl 607cb090, beats24 d7d1627f, fhunt 47be96c9e, sdark fcf6ae034, burn da7a8730, scast 550dcb704, ti-close c03d433f3, qc-r1 22edcc6a, morn e0acb981
burn-down: F1-4, F6, F8 met; F5 open (sh-54, 56-62); F7 open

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
| qc-r1.md | opus high, standing | session_016iS3kLjxsggFVEnG8Jd7ZN |
| flake-load-r1.md | sonnet high, 670e79d0 | session_016iS3kMLJMF9sqnfVmwf4Wx |
| xp-minors-r2.md (xp-54, 55) | sonnet medium, 4b8204268 | session_016iS3kNcVDsrHBGYRchudaz |
| ti-minors-r2.md (ti-65, 61, 62) | sonnet medium, 0176a9ccf | session_016iS3kPvrJAzHTkze4Tedd8 |
| mc-remote-r1.md | sonnet high, 670e79d0 | session_016iS3kMfxncA57uAQFEUYTx |
| co-majors-r1.md (morning slot) | sonnet high, 670e79d0 | session_016iS3kMkrUMtTK7xaXNFfkc |
| screencast-r4.md (t175 ci-check, qc3-1, qc3-2) | sonnet medium, 550dcb704 | session_016iS3kMEuA7yKjtmxjQp4A8 |
| train-runner-r1.md (queue 1) | sonnet medium, standing | session_016iS3kL62M4AwYmHoszWGPJ |
## Queue (% week; 5 % reserve)
0. (rc 1) co-majors-r1, mc-remote-r1 (mc-66 MAJOR), xp-minors-r2 (xp-54/55) 20:30, ti-minors-r2 (ti-65/61/62) 21:20; free slot held for co-82 after co MAJORs (rule 5: one lane per look).
1. (F7) t174b green 6a92bd45a; t175 rebuilt 21:38 on 6a92bd45a (10 in, tidy-s1 clean); t176 needs rebase: beats24, sdark-r4, burn-r3, morn-r1b; scast via r4; demo-playbook, one-cube.
2. (F7 demo) beat lanes; round 2 per handback; record when playbook green 3x.
3. (rc 9, 1) swarm-7 waves; CALL-DEADLINE (ar-1); ar-4/5/6/9 into round-2 briefs (backlog: Code review 12-04).
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/release-rc4, claude/morning-r1 (bad identity).
- rc.4 tag: local (owner).
