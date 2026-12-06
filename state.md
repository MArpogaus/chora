# State

## Now (2026-12-06 04:19 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; STOP at 20 % weekly use, then tidy up, resume near week end (owner 20:34); owner reads 9 % at 20:35; tokens.py 04:19 MISSING (never built, H-BUD; no measure); 0 opus lanes
session branch: dc6834319 (t182 green 21:19: co-89, co-93, ti-72..76); 121 greens

t180 RED 19:26 settings-dark-paths: fixed demo-hang-r2 bb11f515f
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
| 11 | Demo playbook: 9 beats 3x green, recorded, video published | open: settings-dark-paths -> demo-hang-r2; then playbook 3x, record |

## Lanes
| Lane | Model, branch | State |
|---|---|---|
| demo-lls-r1.md (t183 red: layout-light-s, culprit merge 064dc55fc) | sonnet high, 0a980f101 | session_016iS3kLhU41T5NT5apMvQeR |
| demo-fix-a-r2.md (dm-21, beat 3; a-r1 31979ff1b fixed dm-19, 20) | sonnet high, 31979ff1b | session_016iS3kLszK2R9PAn3B6nmrX |
| demo-fix-b-r3.md DONE f60132b92: dm-23 closed (no pop); dm-24 editor in, fade line waits on held clock | sonnet high | archived |
| demo-clock-r1.md (dm-26: held scene clock between takes; c-r2 28ba6ac4c closed dm-25) | sonnet high, 28ba6ac4c | session_016iS3kMLTnaRah8Ax748umy |
## Queue (% week; 5 % reserve)
CAP (owner 05:27, 05:28): 20 % this week for today; demo first, then swarm tests + fixes; start nothing above 17 %.
0. (DEMO; goal: fresh opus judge 0 BLOCK/MAJOR/MINOR, then owner draft) judge 183 on 0a980f101: FIX, 9 MAJOR 19 MINOR (dm-19..27). Running: a-r2, b-r3, clock-r1, lls-r1 (0.7 % each; t183 RED layout-light-s: 064dc55fc); dm-27 MINOR: known issue. Then train with a+b+clock+lls, judge 2 (last loop).
1. (rc 1, 9) co-89, co-93, ti-72..76 merged t182; co-94 MINOR open; flake-sh63-r2 deferred until after the demo judge (20 % stop); next swarm after t180 with a cube-scene persona start (beats 1, 2, 7-9 unwalked).
3. (rc 9, 1) CALL-DEADLINE (ar-1); ar-4/5/6/9 into round-2 briefs (backlog: Code review 12-04).
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/release-rc4, claude/morning-r1 (bad identity).
- rc.4 tag: local (owner).
