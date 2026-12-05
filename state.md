# State

## Now (2026-12-05 00:46 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week to 12-05 04:00 UTC; owner 65 % at 15:33, est 72 % 20:16 (2.0 %/h); 28 % / 7.7 h = 3.6 %/h; tokens.py 23:09 (PM 2.8 % today); 1 opus (qc)
session branch: 9be27cade (t175 green 23:40); 116 greens

cap 8; t176 (4 shas) started 23:41; t177: f0fbe4df8 (flake-load-r1) first, + rebase-t175-r1 + 71dd6203d
burn-down: F1-4, F6, F8 met; F5 open (sh-54, 62-66: flake-load-r2; 56, 58-60 fixed; 57, 61 not reproduced); F7 open

## RC
| # | Criterion | State |
|---|---|---|
| 1, 1b | No BLOCK/MAJOR; owner sees v9 | xp met; mc-72 MAJOR: mc-volume-r1; mc-75 MAJOR: next mc round; co-83 fixed (t176), co-84 NOT fixed (r4 w4), co-85, co-86 MAJOR: co round after co-82-r1; ti-69 MAJOR: ti-majors-r1 |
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
| co-82-r1.md (co-82) | sonnet medium, 3884f9ed3 | session_016iS3kLvkGMecpvmeg6HtZF |
| xp-minors-r3.md (xp-56..60) | sonnet medium, d9475eef7 | session_016iS3kMdLnVds31t68zFD6U |
| rebase-t175-r1.md (4 t175 OUT shas) | sonnet medium, 9be27cade | session_016iS3kNVeD8HuihRcrsYov1 |
| ti-majors-r1.md (ti-69 MAJOR) | sonnet high, b0cab8136 | session_016iS3kMTWw1B3mFnQiBAPVM |
| flake-load-r2.md (sh-54, 62-66) | sonnet high, 9be27cade | session_016iS3kPJdCe6NNfv7mEHXre |
| mc-volume-r1.md (mc-72 MAJOR, mc-74) | sonnet high, 9be27cade | session_016iS3kNf9i4tz9gq54zUDob |
| train-runner-r1.md (queue 1) | sonnet medium, standing | session_016iS3kL62M4AwYmHoszWGPJ |
## Queue (% week; 5 % reserve)
0. (rc 1) t176 holds co-83/84, mc-65, xp, ti-65 fixes; co-82-r1; mc-volume-r1 (mc-72).
1. (F7) t175 green 9be27cade 23:40; t176: d9475eef7 (xp-minors-r2), 3884f9ed3 (co-majors-r1), f1ee113f0 (mc-remote-r2), b0cab8136 (ti-minors-r2); t177: f0fbe4df8 (flake-load-r1: sh-58/59/60 fixed), rebase-t175-r1 head, 71dd6203d (screencast-r4, MERGE-OK 00:45).
2. (F7 demo) beat lanes; round 2 per handback; record when playbook green 3x.
3. (rc 9, 1) swarm-7-r5 (fresh) on t177 head when a slot frees (r4 stopped 00:18, context); CALL-DEADLINE (ar-1); ar-4/5/6/9 into round-2 briefs (backlog: Code review 12-04).
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/release-rc4, claude/morning-r1 (bad identity).
- rc.4 tag: local (owner).
