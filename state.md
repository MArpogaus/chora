# State

## Now (2026-12-07 16:18 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 12-05 04:00 to 12-12 04:00 UTC; owner 12-07 r4: cap up to 27 % (18 % read 07:05); tokens.py 16:17 week: 22.1 % (ledger; ~24 % est.); plan -> 26.3 %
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
| demo-fix2-a.md PARTIAL f24f6d972: dj1-16, 20 closed; dj1-2/3 -> S1 (opus); sh-70 follows dm-1 | sonnet high, $5.89 | archived |
| demo-fix2-b.md DONE 90711a456: dj1-4, 5, 8, 17 closed; dj1-7 open (snapshot cross-fade); tiling-focus red on base (sh-73) | sonnet high | archived |
| demo-fix2-c.md DONE 5cae9f34e: dj1-1, 9, 10, 15, 19 closed; take 9/9 PASS; dj1-6 open; beat-4 pop 43.8 s open | sonnet high | archived |
| arch-scene.md DONE 2b8f3cf43: holds; BLOCK A1 (look field -> `inside`), MAJOR A2-A6 into S1/S2 briefs | opus high | archived |
| style-guide.md DONE 865925c3e: guide + guards a-e green; test-mods 106, dup 55, docs 104; worklist | opus high, $5.69 | archived |
| sh70-cell.md DONE c6e9ff8ed: strict checks restored; reds = product sh-77 | sonnet medium | archived |
| dm1-hint.md sh-77 fix (no bar in face/pane, focus after key list), then full gate lands t184 | sonnet high, session_016iS3kPaKWoiMeR9hZ8WiGh | gate red at doors-b (own sh-77b change), fixing |
## Queue (% week; reserve 0.7 %)
CAP (owner 12-07 r4): up to 27 %; demo-ready today as far as quality allows.
0. (DEMO, RC 11) t184 (a, b, e, c, style-guide): run 3 red only on cube (sh-70, base) -> dm1-hint fixes sh-77, lands it (0.5 %) -> sonnet refactor / opus judge / sonnet cleanup (1.0 %) -> S3, S1, S2 sonnet (2.2 %) -> S4 playbook r2 (0.6 %) + 2 opus judges (0.4 %). Est. 26.3 %.
1. (rc 1, 9) co-89, co-93, ti-72..76 merged t182; co-94 MINOR open.
4. (rc 6) end review loop after the demo trains; then rc 3: 3 greens on the candidate.
## Needs owner
- Delete claude/morning-r1 on GitHub (owner ok 12-07; proxy refuses; release-rc4 already gone).
- rc.4 tag: local (owner).
