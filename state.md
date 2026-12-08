# State

## Now (2026-12-08 12:22 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; cap 12-08: 38.9 % (owner +10 % for the day 07:20); tokens.py 12:03 week: 32.8 % (ledger)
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
| demo-fix5-construct.md: 9655e9135 into demo-int; beats 3-4, do-2 owner call, cylinder cell | sonnet high, session_016iS3kMXv6pAhD8ijYg1V5Z | running |
| demo-fix4-shell.md: 2 allows, cut-check, xp-helper, doors-a; beats 5, 7, 8 shell items | sonnet high, session_016iS3kME7HqDb2WVWT8aAog | running |
| panel-env PARTIAL 528542c82: sh-83 fixed (companions get standard XDG_DATA_DIRS); pull red 2x in full gate, green alone (load); $1.8 | sonnet high | archived |
| t184 PM train: 528542c82 (sh-82 + sh-83) ff on dc6834319, --jobs 1, PM box fuzzel 1.11; 14 PASS 12:22 incl. pull (529 s) | PM bash | running 11:20 |
| demo-int DONE 3615c5d51: beats 1-2 PASS, 3 FAIL, 4 BROKE; gate 77/92; lane reds xp/shell/story; base reds (1ff1f5fe4) pixels, mc-sofa, xp-run, effects, settings-dark(-paths), e2e-2, tiling-windows: t184 decides | sonnet high | archived |
## Queue (% week; reserve 0.7 %)
CAP 12-08: 38.9 % (owner +10 % for the day).
0. (DEMO, RC 11) owner 12-08 07:20 +10 %: demo-int done; fix4-shell, fix5-construct running (~1.2); base reds: fix lane if t184 shows them; train; take; 2 judges (~0.6). Reader: design/open-questions.md
1. (rc 1, 9) co-89, co-93, ti-72..76 merged t182; co-94 MINOR open.
3. (renderer, design/renderer-plan.md) core lanes after the demo train: perf harness, event redraw, frame clock, atomic multi-client tx (dj2-3, no timer fix), D22, GPU stall
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/morning-r1 (proxy refuses).
- Push tag v0.9.0-rc.4 (Q15; proxy refuses; on d060dc03).
