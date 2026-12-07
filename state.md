# State

## Now (2026-12-07 07:22 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; owner 12-07 07:05: 18 %, overshoot max 3 % (to ~23 %), finish the demo today; tokens.py 07:22 week: 17.7 % computed (fit 6/9/16/16/18 -> 6.8/9.4/15.2/15.9/17.7); 0 opus lanes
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
| 11 | Demo playbook: 9 beats 3x green, recorded, video published | open: settings-dark-paths -> demo-hang-r2; then playbook 3x, record |

## Lanes
| Lane | Model, branch | State |
|---|---|---|
| flake-sh63-r2.md DONE-RED: sh-63 fixed 5f2482157 (test only, layout 4/4 PASS); full gate 3 runs red: xp-readable, pull (flakes sh-71/72), cube co-79 6/6 alone (sh-70); not pushed | sonnet high, $2.82 | archived |
| demo-judge-r1.md FIX: 0 BLOCK, 4 MAJOR (dj1-1..4), 12 MINOR, 4 COSMETIC; groups A-G (reports/demo-judge.md r1) | opus high, $6.61 | archived |
| demo-fix2-a.md construct A+G + sh-70 | sonnet high, session_016iS3kPYDX5Pj26MJdEohGF | running (Step 0) |
| demo-fix2-b.md tiling B+D+dj1-17 | sonnet high, session_016iS3kN3teox14aV8LDbtTP | running (Step 0) |
| demo-fix2-c.md playbook C | sonnet high, session_016iS3kQqJT22Wkro1JTctCB | running (Step 0) |
| demo-fix2-e.md shell E+F | sonnet high, session_016iS3kPMkjAaabqwyySWE7u | running (Step 0) |
## Queue (% week; 5 % reserve)
CAP (owner 12-07 07:05): 18 % read; max ~23 %; finish the demo today.
0. (DEMO, RC 11) spec: design/demo-spec.md r1 (owner 07:18; construct = bridge). Round 2 (4 lanes, judge r1 rows) -> demo train, full gate (0.3 %) -> round 3 to the spec on the train head: drag do-1..3, xp do-4..6, playbook bridge (1.5 %) -> 2 opus judges vs spec (1 %). Est. 22.5 %.
1. (rc 1, 9) co-89, co-93, ti-72..76 merged t182; co-94 MINOR open.
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/release-rc4, claude/morning-r1 (bad identity).
- rc.4 tag: local (owner).
