# State

## Now (2026-11-28 14:59 UTC)
pm: session_016iS3kLFcYmUQ3S8Zp7sDaN
budget: week 11-28 04:00 to 12-05 03:59 UTC, no day cap; tokens.py 14:59 PM only, week use UNMEASURED (lanes not summed); prior week: 100 %, 28 h early; need 95 %/168 h = 0.57 %/h; lanes 5, opus only reviews
session branch: 275acd1e (t163 green); 107 greens

lanes: 2 of 6 (flake-xp-r2, co-reach-r9 s..PqFTCSu8wUsxMuytP); TOUR-ROWS r7 after t164c; t164 red xp-chat-idle: t164b lost (container restart); t164c 0da7c058 runs with mc-minor-r7 added; FLAKE r11 (haiku) after flake-xp r2
burn-down: F1-4, F6, F8 met; F5 open (r10 4/5), flake-xp r2, flake-gate merged; F7 open (take r3: 5 regr, 0 open; 12 red co-44)

## RC
| # | Criterion | State |
|---|---|---|
| 1, 1b | No BLOCK/MAJOR, independent pass; owner sees v9 | xp, mc, co met; tiling met (pass r3; rpt2-1 fix in t159) |
| 2 | Persona r4 | xp, mc meet; co r16 not met (C2 0/8 persona; co-79 fixed by hand; co-80, co-81 open); tiling: ti-57, rpt2-1 fixed (pass r3) |
| 3 | 3 greens, no flake | open: reds t141, t142, t148, t153 (sh-37); FLAKE-SERIES r10 reruns |
| 4, 5 | CI on a PR; packaging | CI PR at release |
| 6 | Review per area | r1 MERGE-OK (shas: reports/review-*.md) |
| 7 | deny, machete; updates | GUARD-3 49f65382 (t118) |
| 8 | Docs, CHANGELOG, known issues | DOCS-RC r2 MERGE-OK 37730187 |
| 9 | Flakes, window loss | sl-1, sl-2 open |
| 11 | Tour v9 | open = F7 |

## Lanes
| Lane | Model, branch | State |
|---|---|---|
| co-minor-r3.md (Q 2, 0.6 %) | sonnet high, 9fe32136 | MERGE-OK 13:45, t165 |
| co-reach-r9.md (Q 2, rc 2, 1.2 %) | opus high, 9fe32136 | s..PqFTCSu8wUsxMuytP |
| flake-xp-r2.md (Q 5, 0.6 %) | sonnet high, 7fc05748 | s..QqGiX8M41oLod17kM |
| mc-minor-r7.md (Q 4c, 0.6 %) | sonnet high, d9b79a69 | MERGE-OK 13:40, t164c |
| tour-rows-r7.md (Q 4, F7, 0.8 %) | sonnet high, 0da7c058 | after t164c |
| tiling-minor-r3.md (Q 3, 0.5 %) | sonnet high, 8f83720c | MERGE-OK 13:30, t164c |
## Queue (% week; 5 % reserve)
1. (rc 3) t163 green 275acd1e.
2. (rc 2) P2 r16: co-79 fixed by hand 5/5, C2 0/8 persona: co-80 MAJOR (drag path), co-81 verify (lost window): CO-REACH r9 runs on 9fe32136; co-reach r8 + CO-MINOR r3 9fe32136 merge in t165.
3. (rc 2) tiling: pass r3 met rc 1; TILING-MINOR r1-r2 merged; r3 8f83720c MERGE-OK: t164c; tiling minor done for the week.
4. (F7, rc 1, 11) take r2: 88 open, 10 regr; TAKE r3: 5 regr; TOUR-ROWS r6 7b09b623 MERGE-OK: t164c runs; TAKE r4: r3's 5 cleared, 7 new (h1-h1d, m3b, m9, t9); media lost again (friction): TOUR-ROWS r7.
4c. (rc 1b) mc pass r2 met (rpm2-6, rpx2-5 backlog); MC-MINOR r6 e7e4bca0 MERGE-OK: t164 runs; MC-MINOR r7 d9b79a69 PM review MERGE-OK: t164c; mc minor rounds done for the week.
5. (F5, rc 3) FLAKE-SERIES r10 4/5 (sh-47, launcher family): FLAKE-GATE r1 merged t162; FLAKE-XP r1 7fc05748 review FIX (rfxr1-1 MAJOR construct drag; -2,-3 MINOR, -4 NIT): FLAKE-XP r2 runs; then r11.

## Needs owner
- Delete claude/release-rc4 (403).
- rc.4 tag: kept local (owner).
