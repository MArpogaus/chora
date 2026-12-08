# Self-check 2026-12-08 (workday close, 12:50 UTC)

## Answers
- RC burn-down on track? No. F7 (demo) open: beats 1-2 pass, 3-4 red on demo-int 3615c5d51 (gate 77/92). Session branch last moved dc6834319 (12-05 19:46); t184 (sh-82, sh-83) running, 20+ cells PASS so far, pull green (529 s).
- Reviewed branch unmerged > 12 h? Yes: 528542c82 (panel-env) waits in t184; fix3/fix4 heads wait for green beats. Cause: base reds and lane-brought reds (Train step 0).
- Running but not queued? No: demo-fix4-shell, demo-fix5-construct (Queue 0), t184 (Queue 0).
- Pace: 32.9 % at 12:52 against the 12-08 day cap 38.9 %: within. Week cap 27 % was passed with the owner's +10 % for the day; caps for 12-09..11 asked (Needs owner, proposal 5 %/day).
- Models: all lanes sonnet high (briefs say so); opus only for the renderer judge, the requirements reader and this critic; no haiku.
- Drift from vision/rc: dj2-3 (window blank crossing looks) had been parked behind the demo train, while the owner calls the crossing central. Corrected: renderer steps 1-3 join the demo path, dj2-3 blocks the take.

## Critic (opus, independent) and actions
1. PM runs t184 in its own shell (rule 5 "a local agent only reads"). Disagree in part: procedures Train step 3 makes the PM run trains in a background shell since 12-04; kept. Risk is the PM container dying: t184 is checked every pulse.
2. Construct had fix3, fix4, fix5; briefs with 4 items overrun context. Action: fix5 is the last construct rebrief; red after it: opus root cause (Queue 0). Not a pixel round (rule 6 counts pixel rounds), but the loop is real: friction 12-08 13:00.
3. dj2-3 deferred against "central": fixed (Queue 0, 3).
4. state.md overstated F5 and RC rows 1, 11: rewritten (4 load flakes; judge r2 13 MAJOR; beats 3-4 red).
5. No day caps after 12-08: asked (Needs owner).
6. Repeated owner corrections: "glitch spotting misses things" (12-05, 12-07 x2) and "reread my prompts / sharpen requirements" (12-05, 12-07, 12-08). Both now have standing artefacts: 2 opus judges per take and the PM watches it first (rules.md 7); design/open-questions.md and design/scope.md.
7. Land green first: adopted as Queue 0.

## Frictions resolved
8 entries marked "resolved 12-08" in friction.md (no-verify, context stop x2, take sending, merge-conflict markers, stale cells, fuzzel boxes, pull load flake) plus the new loop entry.

## Workflow change
check-merge-conflict in the session-log pre-commit (.pre-commit-config.yaml); passes on all files, so it never blocks a valid commit. Plus Queue 0 rule: count fix rounds per look; round 5 of construct is the last rebrief.
