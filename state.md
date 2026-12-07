# State

## Now (2026-12-07 19:44 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; owner 12-07 r4: cap up to 27 % (18 % read 07:05); tokens.py 19:44 week: 24.7 % (ledger); plan -> 27.0 % (tight: story r2 on sonnet medium if needed)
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
| demo-judge-r2.md FIX 9d26ea750: MAJOR 13, MINOR 24, COSMETIC 4; groups A-H | opus high | done |
| cyl-turn-r2.md r1 2c9c0a665 fixed sh-78, 79; r2: blur check by high-pass vs sharp render, full gate lands t184 | sonnet high, session_016iS3kNRQToKVRZVUWibihk | r2 running 18:23 |
| demo-fix3-construct.md A+B pull, float, fly-out, drag-in, vanish (6 MAJOR) | sonnet high, session_016iS3kL5dGvS7dkZpwfG4WE | running (18:28) |
| demo-fix3-story.md PARTIAL de6835ec3: dj2-1, dj2-7 fixed, beats 1-2 PASS; beat 3 needs dj2-20, 21 (construct); $11.7 | opus high | archived |
| demo-fix3-tiling.md D flash, editor, grey tile (3 MAJOR) | sonnet high, session_016iS3kQUES15SYWd1T3H7fr | running (18:28) |
| demo-fix3-shell.md E overlays in xp costume (1 MAJOR) | sonnet high, session_016iS3kMuVdgHHYevh9WW65Q | running (18:28) |
| demo-fix3-xp.md F paperclip, xp authenticity (1 MAJOR) | sonnet high, session_016iS3kPU5j1BhMxbBrdyfs6 | running (18:28) |
## Queue (% week; reserve 0.7 %)
CAP (owner 12-07 r4): up to 27 %; demo-ready today as far as quality allows.
0. (DEMO, RC 11) cyl-turn-r2 lands t184 (0.4 %) || fix3 A-F (2.4 %; story spent ~0.9) -> construct r2: dj2-20, 21 on story head (0.4 %) -> story r2 sonnet: beats 3-9, take (0.5 %) -> train -> 2 opus judges (0.4 %). G, H, style refactor after the cap.
1. (rc 1, 9) co-89, co-93, ti-72..76 merged t182; co-94 MINOR open.
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/morning-r1 on GitHub (owner ok 12-07; proxy refuses; release-rc4 already gone).
- rc.4 tag: local (owner).
