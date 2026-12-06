# State

## Now (2026-12-06 20:22 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; STOP at 20 % weekly use, then tidy up, resume near week end (owner 20:34); owner reads 16 % at 14:29 ("16% continue"); tokens.py 20:22 week: 17.1 % computed (PM + lanes cost_usd; fit 6/9/16/16 -> 6.8/9.3/15.1/15.8); 0 opus lanes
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
| demo-gate-r1.md BLOCKED: layout-light-s red 2/2 on 932e1052d (sh-63 now reproducible), all else green | sonnet medium | archived |
| flake-sh63-r2.md (fix refused give -> put, cube_window; then full gate --push) | sonnet high, session_016iS3kQ6e9tvei2agpMuxKD | cause: cell race (click hit s9 during the 380 ms step back), test-only fix 5f2482157, light+dark PASS; full gate 2nd run, xp-readable red (known chat.show race), rerun |
| demo-judge-r1.md FIX: 0 BLOCK, 4 MAJOR (dj1-1..4), 12 MINOR, 4 COSMETIC; groups A-G (reports/demo-judge.md r1) | opus high, $6.61 | archived |
## Queue (% week; 5 % reserve)
CAP (owner 05:27, 05:28): 20 % this week for today; demo first, then swarm tests + fixes; start nothing above 17 %.
0. (DEMO, RC 11) judge r1 FIX (4 MAJOR, 12 MINOR). Fix round, 4 sonnet high lanes on 932e1052d+sh-63 (~1.3 %): construct A+G; tiling B+D+dj1-17; playbook C; shell E+F. Then judge r2 (0.5 %). HELD: 17.1 % >= 17 % start cap; owner to raise, else resume near week end.
1. (rc 1, 9) co-89, co-93, ti-72..76 merged t182; co-94 MINOR open.
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Budget: 17.1 % used; demo fix round + judge r2 needs ~2 % (to ~19.5 %). Raise the start cap? Default: hold, resume near week end.
- Delete claude/release-rc4, claude/morning-r1 (bad identity).
- rc.4 tag: local (owner).
