# State

## Now (2026-12-06 20:09 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; STOP at 20 % weekly use, then tidy up, resume near week end (owner 20:34); owner reads 16 % at 14:29 ("16% continue"); tokens.py 20:09 week: 16.4 % computed (PM + lanes cost_usd; fit 6/9/16/16 -> 6.8/9.3/15.1/15.8); 1 opus lane (judge)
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
| demo-merge-r5.md DONE 932e1052d: cell drag, dm-27, beat 4 pop fixed; take 9/9 | sonnet high | archived |
| demo-gate-r1.md BLOCKED: layout-light-s red 2/2 on 932e1052d (sh-63 now reproducible), all else green | sonnet medium | archived |
| flake-sh63-r2.md (fix refused give -> put, cube_window; then full gate --push) | sonnet high, session_016iS3kQ6e9tvei2agpMuxKD | cause: cell race (click hit s9 during the 380 ms step back), test-only fix 5f2482157, light+dark PASS; full gate 2nd run, xp-readable red (known chat.show race), rerun |
| demo-judge-r1.md (opus frame judge of the r5 take, 932e1052d) | opus high, session_016iS3kNHQFVMBreyVZn1qz7 | running (20:09: beats 1-5) |
| demo-clock-r1.md DONE 89d6f5b58: dm-26 closed (held clock, film check) | sonnet high | archived |
## Queue (% week; 5 % reserve)
CAP (owner 05:27, 05:28): 20 % this week for today; demo first, then swarm tests + fixes; start nothing above 17 %.
0. (DEMO; goal: fresh opus judge 0 BLOCK/MAJOR/MINOR, then owner draft) 932e1052d gate red only layout-light-s (sh-63, 2/2) -> flake-sh63-r2 (0.4 %) fixes + gates -> session branch; judge (1 %) starts now on the r5 take (fix is cell-only).
1. (rc 1, 9) co-89, co-93, ti-72..76 merged t182; co-94 MINOR open.
3. (rc 9, 1) CALL-DEADLINE (ar-1); ar-4/5/6/9 into round-2 briefs (backlog: Code review 12-04).
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/release-rc4, claude/morning-r1 (bad identity).
- rc.4 tag: local (owner).
