# State

## Now (2026-12-06 16:38 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; STOP at 20 % weekly use, then tidy up, resume near week end (owner 20:34); owner reads 16 % at 14:29 ("16% continue"); tokens.py 16:38 week: 16.6 % computed (PM only, fit 1.25 Mtok/%); lanes join via usage/ledger.jsonl; 0 opus lanes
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
| demo-lls-r1.md PARTLY 58bc15e07: sh-63 flake left | sonnet high | archived |
| demo-merge-r4.md PARTIAL c541d4976: 9/9 beats; dm-27 fade, beat 4 pop, cell drag red | sonnet high | archived |
| demo-merge-r5.md DONE 932e1052d: cell drag, dm-27 (STALE 10 s), beat 4 pop fixed; full take 9/9, no red line; full gate not run | sonnet high | dump asked, then archive |
| demo-gate-r1.md (full gate on 932e1052d -> session branch) | sonnet medium, 932e1052d | starting |
| demo-clock-r1.md DONE 89d6f5b58: dm-26 closed (held clock, film check) | sonnet high | archived |
## Queue (% week; 5 % reserve)
CAP (owner 05:27, 05:28): 20 % this week for today; demo first, then swarm tests + fixes; start nothing above 17 %.
0. (DEMO; goal: fresh opus judge 0 BLOCK/MAJOR/MINOR, then owner draft) r5 DONE 932e1052d (9/9, no red line); demo-gate-r1 (0.5 %) -> session branch; then judge (1 %).
1. (rc 1, 9) co-89, co-93, ti-72..76 merged t182; co-94 MINOR open; flake-sh63-r2 deferred until after the demo judge (20 % stop).
3. (rc 9, 1) CALL-DEADLINE (ar-1); ar-4/5/6/9 into round-2 briefs (backlog: Code review 12-04).
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/release-rc4, claude/morning-r1 (bad identity).
- rc.4 tag: local (owner).
