# State

## Now (2026-12-05 07:12 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; cap today 20 % (owner 05:27); est ~4-5 % at 06:15 (PM 2.6 % + lanes); pace ~2 %/h; tokens.py 06:15; 1 opus (qc-r2)
session branch: 5fbae54cb (t177 green 05:59, 88/88); 118 greens

t178 now: 1ff6aaa6f, 0be953614, 5fc1b5125; t179 pipelined: rebase-t175-r1 head (demo beats) ~07:10 + 94ac3524b (qc-r5)
burn-down: F1-4, F6, F8 met; F5 met (t177 green, no flake); F7 = demo (05:24) open

## RC
| # | Criterion | State |
|---|---|---|
| 1, 1b | No BLOCK/MAJOR; owner sees v9 | xp-61 fixed 5fc1b5125 (t178); mc-72 fixed 4dd478c86 (t177); mc-75 fixed 0be953614 (t178); co-83..86, 88 fixed 1ff6aaa6f (t178); co-87 by design (PM); ti-69 not reproduced, MERGE-OK 08e67ece9; ti-66: core, backlog |
| 2 | Persona r4 | xp, mc meet; co r17: rco17-1 MAJOR: CO-CLICK r1, co-drop r1 merged t172; tiling: ti-57, rpt2-1 fixed |
| 3 | 3 greens, no flake | open: r12 5/5 green on 56ee05d5; rc 3 needs 3 greens on the candidate + opt-in gates once; sh-52, 53 open |
| 4, 5 | CI on a PR; packaging | CI PR at release |
| 6 | Review per area | r1 MERGE-OK (shas: reports/review-*.md) |
| 7 | deny, machete | GUARD-3 (t118) |
| 8 | Docs, CHANGELOG, known issues | DOCS-RC r2 37730187 |
| 9 | Flakes, window loss | sl-1, sl-2: MEM-SETTLE r4 merged t172; end loop confirms |
| 11 | Demo playbook: 9 beats 3x green, recorded, video published | open: rebase-t175-r1 -> t179 |

## Lanes
| Lane | Model, branch | State |
|---|---|---|
| rebase-t175-r1.md (4 t175 OUT shas) | sonnet medium, 9be27cade | session_016iS3kNVeD8HuihRcrsYov1 |
| train-runner-r2.md (t178, t179) | sonnet medium, 56e5528d7 | session_016iS3kN1oPXKY1YbDKno3o3 |
| qc-r2.md (r6 on 5fbae54cb; r5 94ac3524b MERGE-OK) | opus high, 5fbae54cb | session_016iS3kLK4RPdmo8PogUpkEm |
## Queue (% week; 5 % reserve)
CAP (owner 05:27, 05:28): 20 % this week for today; demo first, then swarm tests + fixes; start nothing above 17 %.
0. (DEMO, top, owner 12-05) all 9 beats built: 3, 5, 7, 8 on head; 1, 2, 4, 6, 9 in rebase-t175-r1 (morning-r1b, beats24, settings-dark-r4, burn-effect-r3) -> t179 -> playbook 3x green -> record.
1. (rc 1) t178 running: 1ff6aaa6f (co-majors-r2), 0be953614 (mc-chat-r1), 5fc1b5125 (xp-61-r1).
2. (F7) t177 green 5fbae54cb 05:59 (6 branches).
3. (rc 9, 1) swarm-7-r5 stopped 04:42 (xp-61 new); next swarm on the t177 head; CALL-DEADLINE (ar-1); ar-4/5/6/9 into round-2 briefs (backlog: Code review 12-04).
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/release-rc4, claude/morning-r1 (bad identity).
- rc.4 tag: local (owner).
