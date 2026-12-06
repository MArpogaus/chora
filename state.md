# State

## Now (2026-12-06 12:55 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; STOP at 20 % weekly use, then tidy up, resume near week end (owner 20:34); owner reads 16 % at 08:58 (resume: "Continue. Finalize demo"); stopped 12:56 (~19 %, owner stop 20 %); tokens.py 12:55 MISSING (never built, H-BUD; no measure); 0 opus lanes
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
| demo-lls-r1.md PARTLY 58bc15e07: layout cell follows dm-1 (passes); ~1/3 runs sh-63 refused-give flake left | sonnet high | archived |
| demo-merge-r3.md PARTIAL 9d6e51146: beats 1-8 PASS, dm-21/24 closed; beat 9 film + 2 take lines red; gate not run | sonnet high | archived |
| demo-merge-r4.md PARTIAL c541d4976: beat 9 + static line fixed, 9/9 beats; fade 117.37 s (dm-27), beat 4 pop, matrix cell drag red | sonnet high | archived
| demo-fix-a-r2.md PARTIAL bad5374b6: lift fixed; beat 3 fade line needs held clock | sonnet high | archived |
| demo-fix-b-r3.md DONE f60132b92: dm-23 closed (no pop); dm-24 editor in, fade line waits on held clock | sonnet high | archived |
| demo-clock-r1.md DONE 89d6f5b58: dm-26 closed (held clock, film check) | sonnet high | archived |
## Queue (% week; 5 % reserve)
CAP (owner 05:27, 05:28): 20 % this week for today; demo first, then swarm tests + fixes; start nothing above 17 %.
0. (DEMO; goal: fresh opus judge 0 BLOCK/MAJOR/MINOR, then owner draft) BUDGET STOP ~19 %; resume 12-11 08:00Z: demo-merge-r5 (1.5 %, brief ready, base c541d4976), gate session, then judge.
1. (rc 1, 9) co-89, co-93, ti-72..76 merged t182; co-94 MINOR open; flake-sh63-r2 deferred until after the demo judge (20 % stop).
3. (rc 9, 1) CALL-DEADLINE (ar-1); ar-4/5/6/9 into round-2 briefs (backlog: Code review 12-04).
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/release-rc4, claude/morning-r1 (bad identity).
- rc.4 tag: local (owner).
