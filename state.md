# State

## Now (2026-12-05 17:45 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; cap today 20 % (owner 05:27); owner reads 6 % at 17:02; tokens.py 17:45 MISSING (never built, H-BUD; no measure); 1 opus (demo-polish-r2)
session branch: 127be1e14 (t179b green 13:30); 120 greens

t180 = 127be1e14 + demo-hang-r1: run 1 RED (mc-remote flake); run 2 RED layout-light-s (sh-63: 3/3 alone; load race) -> flake-sh63-r1; run 3 on afbfc057b. Pipelined: t181 + demo-polish-r1 4ec92e9ce (draft video 5BbuP6Fm; playbook 3x), t182 + co-89-r1, t183 + ti-majors-r2
burn-down: F1-4, F6, F8 met; F5 met (t177 green, no flake); F7 = demo (05:24) open

## RC
| # | Criterion | State |
|---|---|---|
| 1, 1b | No BLOCK/MAJOR; owner sees v9 | xp-61, mc-72/75, co-83..86, 88 fixed (t177/178); co-87 by design; ti-66 backlog |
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
| train-runner-r2.md (t180 demo, running) | sonnet medium, 56e5528d7 | session_016iS3kN1oPXKY1YbDKno3o3 |
| co-93-r1.md (MAJOR? keys dead in construct+xp) | sonnet high, 523afa0c3 | session_016iS3kMCr9BkVkqCm9vKhCq |
| ti-majors-r3.md (ti-76 MAJOR keys under calendar) | sonnet high, 3d2bd0d0a | session_016iS3kLddNhC7B2429uzCg8 |
| demo-polish-r2.md (owner 17:02) | opus high, 4ec92e9ce | session_016iS3kQ95ksbAdS8iKxe9vY |
| flake-sh63-r1.md (rc 3; notice '' under load) | sonnet high, 127be1e14 | starting |
## Queue (% week; 5 % reserve)
CAP (owner 05:27, 05:28): 20 % this week for today; demo first, then swarm tests + fixes; start nothing above 17 %.
0. (DEMO, top, owner 12-05) demo-hang-r1 -> t180; demo-polish-r1 partial 15:42; owner 17:02: dm-1..4 -> demo-polish-r2 (opus judge, burn in construct); swarm-8-r1 done 14:17.
1. (rc 1, 9) swarm-8 r1 stopped 14:17 (rule): co-89 fixed 523afa0c3 -> t182; co-93 -> co-93-r1; ti-72 fixed, ti-73 not reproduced (cell) 3d2bd0d0a -> t183; ti-76 -> ti-majors-r3; next swarm after t180 with a cube-scene persona start (beats 1, 2, 7-9 unwalked).
3. (rc 9, 1) CALL-DEADLINE (ar-1); ar-4/5/6/9 into round-2 briefs (backlog: Code review 12-04).
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/release-rc4, claude/morning-r1 (bad identity).
- rc.4 tag: local (owner).
