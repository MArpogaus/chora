# State

## Now (2026-12-05 05:28 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; ~0 % at 04:00 (new week); pace 0.6 %/h; tokens.py 04:06 (PM 2.0 % today); 1 opus (qc-r2)
session branch: 56e5528d7 (t176b green 04:21, 88/88); 117 greens

cap 8; t176 red co83 (load); co-majors-r1 waits for r2; t177: 74a278132 (flake-load-r2, holds r1) first, + c27493414 (swarm harness) + rebase-t175-r1 + 71dd6203d + 08e67ece9 + 80c00dfd1 + 4dd478c86
burn-down: F1-4, F6, F8 met; F5 open until t177 green; F7 = demo (05:24) open

## RC
| # | Criterion | State |
|---|---|---|
| 1, 1b | No BLOCK/MAJOR; owner sees v9 | xp-61 MAJOR (swarm r5): xp-61-r1; mc-72 fixed 4dd478c86 (t177); mc-75 MAJOR: mc-chat-r1; co-83..86, 88 fixed 1ff6aaa6f (t178); co-87 by design (PM); ti-69 not reproduced, MERGE-OK 08e67ece9; ti-66: core, backlog |
| 2 | Persona r4 | xp, mc meet; co r17: rco17-1 MAJOR: CO-CLICK r1, co-drop r1 merged t172; tiling: ti-57, rpt2-1 fixed |
| 3 | 3 greens, no flake | open: r12 5/5 green on 56ee05d5; rc 3 needs 3 greens on the candidate + opt-in gates once; sh-52, 53 open |
| 4, 5 | CI on a PR; packaging | CI PR at release |
| 6 | Review per area | r1 MERGE-OK (shas: reports/review-*.md) |
| 7 | deny, machete | GUARD-3 (t118) |
| 8 | Docs, CHANGELOG, known issues | DOCS-RC r2 37730187 |
| 9 | Flakes, window loss | sl-1, sl-2: MEM-SETTLE r4 merged t172; end loop confirms |
| 11 | Demo playbook: 9 beats 3x green, recorded, video published | open: rebase-t175-r1 -> t178 |

## Lanes
| Lane | Model, branch | State |
|---|---|---|
| rebase-t175-r1.md (4 t175 OUT shas) | sonnet medium, 9be27cade | session_016iS3kNVeD8HuihRcrsYov1 |
| mc-chat-r1.md (mc-75 MAJOR) | sonnet high, 4dd478c86 | session_016iS3kP9KryNPUFPXvqzJ79 |
| train-runner-r2.md (t177) | sonnet medium, 56e5528d7 | session_016iS3kN1oPXKY1YbDKno3o3 |
| qc-r2.md (r5: t176b diff, qc1-3) | opus high, 56e5528d7 | session_016iS3kLK4RPdmo8PogUpkEm |
| xp-61-r1.md (xp-61 MAJOR slider knob) | sonnet high, 56e5528d7 | session_016iS3kQ34cRUbotRzu2iAhP |
## Queue (% week; 5 % reserve)
CAP (owner 05:27, 05:28): 20 % this week for today; demo first, then swarm tests + fixes; start nothing above 17 %.
0. (DEMO, top, owner 12-05) all 9 beats built: 3, 5, 7, 8 on head; 1, 2, 4, 6, 9 in rebase-t175-r1 (morning-r1b, beats24, settings-dark-r4, burn-effect-r3) -> t178 -> playbook 3x green -> record.
1. (rc 1) mc-chat-r1 (mc-75); xp-61-r1; t178: 1ff6aaa6f (co-majors-r2) + rebase-t175-r1 head.
2. (F7) t176b green 56e5528d7 04:21; t177 gate on 5fbae54cb (74a278132, c27493414, 71dd6203d, 08e67ece9, 80c00dfd1, 4dd478c86).
3. (rc 9, 1) swarm-7-r5 stopped 04:42 (xp-61 new); next swarm on the t177 head; CALL-DEADLINE (ar-1); ar-4/5/6/9 into round-2 briefs (backlog: Code review 12-04).
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/release-rc4, claude/morning-r1 (bad identity).
- rc.4 tag: local (owner).
