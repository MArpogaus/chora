# State

## Now (2026-12-04 23:57 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week to 12-05 04:00 UTC; owner 65 % at 15:33, est 72 % 20:16 (2.0 %/h); 28 % / 7.7 h = 3.6 %/h; tokens.py 23:09 (PM 2.8 % today); 1 opus (qc)
session branch: 9be27cade (t175 green 23:40); 116 greens

cap 8; t176 (4 shas) started 23:41; t177: f0fbe4df8 (flake-load-r1) first, + rebase-t175-r1 + screencast-r4
burn-down: F1-4, F6, F8 met; F5 open (sh-54, 62-66: flake-load-r2; 56, 58-60 fixed; 57, 61 not reproduced); F7 open

## RC
| # | Criterion | State |
|---|---|---|
| 1, 1b | No BLOCK/MAJOR; owner sees v9 | xp met; co-83, co-84 fixed (co-majors-r1 3884f9ed3, t176); mc-66 not reproduced 21:49; tiling met (pass r3; rpt2-1 fix in t159) |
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
| co-82-r1.md (co-82 after co-83 fix) | sonnet medium, 3884f9ed3 | session_016iS3kLvkGMecpvmeg6HtZF |
| screencast-r4.md (t175 ci-check, qc3-1, qc3-2) | sonnet medium, 550dcb704 | session_016iS3kMEuA7yKjtmxjQp4A8 |
| rebase-t175-r1.md (4 t175 OUT shas) | sonnet medium, 9be27cade | session_016iS3kNVeD8HuihRcrsYov1 |
| swarm-7-r4.md (harness + waves) | sonnet medium, 9be27cade | session_016iS3kNxWjeCv7A1uejbdi1 |
| flake-load-r2.md (sh-54, 62-66) | sonnet high, 9be27cade | starting |
| train-runner-r1.md (queue 1) | sonnet medium, standing | session_016iS3kL62M4AwYmHoszWGPJ |
## Queue (% week; 5 % reserve)
0. (rc 1) co-majors-r1 MERGE-OK 3884f9ed3 (t176), mc-remote-r2 MERGE-OK f1ee113f0 (t176; mc-65), xp-minors-r2 MERGE-OK d9475eef7 (t176), ti-minors-r2 MERGE-OK b0cab8136 (t176; ti-65 fixed, ti-61 not chora, ti-62 to known issues); co-82-r1 started 23:08.
1. (F7) t175 green 9be27cade 23:40; t176: d9475eef7 (xp-minors-r2), 3884f9ed3 (co-majors-r1), f1ee113f0 (mc-remote-r2), b0cab8136 (ti-minors-r2); t177: f0fbe4df8 (flake-load-r1: sh-58/59/60 fixed), rebase-t175-r1 head, screencast-r4 (call-deadline).
2. (F7 demo) beat lanes; round 2 per handback; record when playbook green 3x.
3. (rc 9, 1) swarm-7-r4 waves (on t175 + t176 shas); CALL-DEADLINE (ar-1); ar-4/5/6/9 into round-2 briefs (backlog: Code review 12-04).
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/release-rc4, claude/morning-r1 (bad identity).
- rc.4 tag: local (owner).
