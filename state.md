# State

## Now (2026-12-08 07:43 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; cap 12-08: 38.9 % (owner +10 % for the day 07:20); tokens.py 07:11 week: 28.9 % (ledger)
session branch: dc6834319 (t182 green 21:19: co-89, co-93, ti-72..76); 121 greens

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
| 11 | rc = demo-ready (owner r3): spec r2 passes 2 opus judges; same bar on every user path | open: round 2 running; scene tools next |

## Lanes
| Lane | Model, branch | State |
|---|---|---|
| cyl-turn r5: sh-82 pixels cells to dm-1, full gate --push lands t184 | sonnet high, session_016iS3kNRQToKVRZVUWibihk | r5 running 07:25 |
| demo-int.md: merge 5 fix3 heads on 1ff1f5fe4, playbook conflicts, clippy restyle 61/60, full gate | sonnet high, session_016iS3kQQdPm52yVZ5RvKiU2 | pending 07:31 |
| demo-fix4-construct.md: dj2-20, 21, do-2 (spec wins), do-3, dj2-3 on 8b1130048 | sonnet high, session_016iS3kLgeS7U14ZaxWLi1oD | pending 07:31 |
| demo-fix3-construct.md PARTIAL 8b1130048: dj1-2/do-1, dj1-3 closed; choractl record clock fix; do-2, 3, dj2-3 open; 55 gate steps unrun | sonnet high, $7.5 | archived |
| demo-fix3-story PARTIAL de6835ec3 (beats 1-2 PASS), tiling DONE e33369184 | opus, sonnet | archived |
| demo-fix3-shell.md PARTIAL 8113756e5: do-4 closed (Luna card, XP balloon); beats 7, 8 red; beat 5 red (volume tooltip, base) | sonnet high | archived |
| demo-fix3-xp.md PARTIAL 691028fa9: do-6, dj2-10, 11, 13 closed; do-5 open (greeting needs the shell xp-context switch); dj2-12 menus inert; no full gate | sonnet high | archived |
## Queue (% week; reserve 0.7 %)
CAP 12-08: 38.9 % (owner +10 % for the day).
0. (DEMO, RC 11) owner 12-08 07:20 +10 %: r5 (0.2), demo-int (0.5), fix4-construct (0.6); then fix4-shell on demo-int (chat over cylinder, tooltip, clock, do-5 ~0.5); train; take; 2 judges (~0.6). Reader: design/open-questions.md
1. (rc 1, 9) co-89, co-93, ti-72..76 merged t182; co-94 MINOR open.
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/morning-r1 on GitHub (owner ok 12-07; proxy refuses; release-rc4 already gone).
- rc.4 tag: local (owner).
