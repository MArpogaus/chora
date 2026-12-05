# State

## Now (2026-12-05 14:08 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; cap today 20 % (owner 05:27); owner reads 3 % at 13:24; tokens.py 14:08; 0 opus (qc-r2 done r7 08:09)
session branch: 127be1e14 (t179b green 13:30, qc-r6, 88/88, layout-dark-s flake run 1); 120 greens

t179 RED 11:16 (settings-dark-paths hang on ff7a87630, fixed acfe672e by demo-hang-r1)
t180 next: 127be1e14 + demo-hang-r1 head (demo); demo-hang-r1 full gate running, playbook beat 4 flaked once (lane checking)
burn-down: F1-4, F6, F8 met; F5 met (t177 green, no flake); F7 = demo (05:24) open

## RC
| # | Criterion | State |
|---|---|---|
| 1, 1b | No BLOCK/MAJOR; owner sees v9 | xp-61, mc-72, mc-75, co-83..86, 88 fixed (t177, t178 green); co-87 by design; ti-69 not reproduced; ti-66: core, backlog |
| 2 | Persona r4 | xp, mc meet; co r17: rco17-1 MAJOR: CO-CLICK r1, co-drop r1 merged t172; tiling: ti-57, rpt2-1 fixed |
| 3 | 3 greens, no flake | open: r12 5/5 green on 56ee05d5; rc 3 needs 3 greens on the candidate + opt-in gates once; sh-52, 53 open |
| 4, 5 | CI on a PR; packaging | CI PR at release |
| 6 | Review per area | r1 MERGE-OK (shas: reports/review-*.md) |
| 7 | deny, machete | GUARD-3 (t118) |
| 8 | Docs, CHANGELOG, known issues | DOCS-RC r2 37730187 |
| 9 | Flakes, window loss | sl-1, sl-2: MEM-SETTLE r4 merged t172; end loop confirms |
| 11 | Demo playbook: 9 beats 3x green, recorded, video published | open: hang in settings-dark-paths -> demo-hang-r1 -> t180; then playbook 3x, record |

## Lanes
| Lane | Model, branch | State |
|---|---|---|
| train-runner-r2.md (t180 demo) | sonnet medium, 56e5528d7 | session_016iS3kN1oPXKY1YbDKno3o3 |
| demo-hang-r1.md (settings-dark-paths hang on ff7a87630) | sonnet high, ff7a87630 | session_016iS3kLLGbbxktKj5EikzWv |
| swarm-8-r1.md (haiku swarm on demo head) | sonnet medium + haiku, acfe672e | session_016iS3kPiCHTBjRYFvgAhdj9 |
| demo-polish-r1.md (demo to perfection) | opus high, acfe672e | session_016iS3kQjq3P8nraJAjrfU3E |
| co-89-r1.md (MAJOR lost Terminal on To XP) | sonnet high, 127be1e14 | session_016iS3kLpdfAaoNahZmmUWv8 |
| ti-majors-r2.md (ti-72, ti-73 MAJOR) | sonnet high, 127be1e14 | session_016iS3kQ6geLxzb9zWaDpxdo |
## Queue (% week; 5 % reserve)
CAP (owner 05:27, 05:28): 20 % this week for today; demo first, then swarm tests + fixes; start nothing above 17 %.
0. (DEMO, top, owner 12-05) all 9 beats built: 3, 5, 7, 8 on head; 1, 2, 4, 6, 9 in ff7a87630 (rebase-t175-r1 done 07:19, archived) -> demo-hang-r1 -> t180; demo-polish-r1 (opus, owner 13:26) records and polishes; swarm-8-r1 tests the demo head.
1. (rc 1, 9) swarm-8 MAJORs: co-89 -> co-89-r1; ti-72, ti-73 -> ti-majors-r2.
3. (rc 9, 1) CALL-DEADLINE (ar-1); ar-4/5/6/9 into round-2 briefs (backlog: Code review 12-04).
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/release-rc4, claude/morning-r1 (bad identity).
- rc.4 tag: local (owner).
