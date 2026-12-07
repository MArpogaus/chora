# State

## Now (2026-12-07 08:41 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; owner 12-07 r4: cap up to 27 % (18 % read 07:05); tokens.py 07:47 week: 17.7 % computed (fit 6/9/16/16/18 -> 6.8/9.4/15.2/15.9/17.7); 0 opus lanes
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
| demo-fix2-a.md PARTIAL f24f6d972: dj1-16, dj1-20 closed; dj1-2/3 open (cause not found -> S1, opus allowed: sonnet failed); sh-70 = cell predates dm-1 (decided: follow dm-1) | sonnet high, $5.89 | archived |
| demo-fix2-b.md tiling B+D+dj1-17 | sonnet high, session_016iS3kN3teox14aV8LDbtTP | stop sent 08:10, 08:41 |
| demo-fix2-c.md playbook C | sonnet high, session_016iS3kQqJT22Wkro1JTctCB | stop sent 08:10, 08:41 (take recording) |
| demo-fix2-e.md shell E+F | sonnet high, session_016iS3kPMkjAaabqwyySWE7u | stop sent; pushed 433b7b90 |
| scene-design.md DONE dd21fdd54: lanes S1 hold (0.7 %), S2 compose (0.8 %), S3 costume (0.4 %), S4 playbook (0.6 %) | opus high | archived |
| arch-scene.md DONE 2b8f3cf43: holds; BLOCK A1 (look field -> `inside`), MAJOR A2-A6 into S1/S2 briefs; dup mostly tests | opus high | archived |
| style-guide.md Rust guide + guards a-e + worklist | opus high, session_016iS3kQ3FWZzb9rhpHPmmd6 | running |
## Queue (% week; 5 % reserve)
CAP (owner 12-07 r4): up to 27 %; demo-ready today as far as quality allows.
0. (DEMO, RC 11) spec r2 = free composition. fix2 b/c/e handback -> demo train, full gate (0.3 %) -> style: opus guide+guards (now) / sonnet refactor / opus judge / sonnet cleanup (owner; 1.4 %) -> S3, S1, S2 sonnet (2.2 %) -> S4 playbook r2 (0.6 %) + 2 opus judges (0.4 %). Est. 26.3 %.
1. (rc 1, 9) co-89, co-93, ti-72..76 merged t182; co-94 MINOR open.
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/morning-r1 on GitHub (owner ok 12-07; proxy refuses; release-rc4 already gone).
- rc.4 tag: local (owner).
