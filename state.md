# State

## Now (2026-12-05 08:08 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; cap today 20 % (owner 05:27); est ~6 % at 07:46 (PM 2.7 % + lanes); pace ~2 %/h; tokens.py 07:46; 1 opus (qc-r2)
session branch: c6a72cf06 (t178 green 07:32, 88/88, no flake); 119 greens

t179 on c6a72cf06 from 07:33: ff7a87630 (demo, gate 91 PASS, playbook 9/9) + 94ac3524b (qc-r5)
t180 next: 4cb187d99 (qc-r6: qc6-1 mc Mute word, qc6-2 kit test)
burn-down: F1-4, F6, F8 met; F5 met (t177 green, no flake); F7 = demo (05:24) open

## RC
| # | Criterion | State |
|---|---|---|
| 1, 1b | No BLOCK/MAJOR; owner sees v9 | xp-61 fixed 5fc1b5125 (t178 green); mc-72 fixed 4dd478c86 (t177); mc-75 fixed 0be953614 (t178 green); co-83..86, 88 fixed 1ff6aaa6f (t178 green); co-87 by design (PM); ti-69 not reproduced, MERGE-OK 08e67ece9; ti-66: core, backlog |
| 2 | Persona r4 | xp, mc meet; co r17: rco17-1 MAJOR: CO-CLICK r1, co-drop r1 merged t172; tiling: ti-57, rpt2-1 fixed |
| 3 | 3 greens, no flake | open: r12 5/5 green on 56ee05d5; rc 3 needs 3 greens on the candidate + opt-in gates once; sh-52, 53 open |
| 4, 5 | CI on a PR; packaging | CI PR at release |
| 6 | Review per area | r1 MERGE-OK (shas: reports/review-*.md) |
| 7 | deny, machete | GUARD-3 (t118) |
| 8 | Docs, CHANGELOG, known issues | DOCS-RC r2 37730187 |
| 9 | Flakes, window loss | sl-1, sl-2: MEM-SETTLE r4 merged t172; end loop confirms |
| 11 | Demo playbook: 9 beats 3x green, recorded, video published | open: ff7a87630 in t179; then playbook 3x, record |

## Lanes
| Lane | Model, branch | State |
|---|---|---|
| train-runner-r2.md (t178, t179) | sonnet medium, 56e5528d7 | session_016iS3kN1oPXKY1YbDKno3o3 |
| qc-r2.md (r7 on c6a72cf06; r6 4cb187d99 MERGE-OK -> t180) | opus high, c6a72cf06 | session_016iS3kLK4RPdmo8PogUpkEm |
## Queue (% week; 5 % reserve)
CAP (owner 05:27, 05:28): 20 % this week for today; demo first, then swarm tests + fixes; start nothing above 17 %.
0. (DEMO, top, owner 12-05) all 9 beats built: 3, 5, 7, 8 on head; 1, 2, 4, 6, 9 in ff7a87630 (rebase-t175-r1 done 07:19, archived) -> t179 -> playbook 3x green -> record.
1. (rc 1) t178 green c6a72cf06 07:32: co-majors-r2, mc-chat-r1, xp-61-r1 merged; xp-61, mc-75, co-83..86, 88 closed.
2. (F7) t177 green 5fbae54cb 05:59 (6 branches).
3. (rc 9, 1) swarm-7-r5 stopped 04:42 (xp-61 new); next swarm on the t177 head; CALL-DEADLINE (ar-1); ar-4/5/6/9 into round-2 briefs (backlog: Code review 12-04).
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/release-rc4, claude/morning-r1 (bad identity).
- rc.4 tag: local (owner).
