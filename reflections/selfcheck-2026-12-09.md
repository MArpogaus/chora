# Selfcheck 2026-12-09 (workday close, done 14:40 UTC, 110 min late: usage-limit stop)

## Answers
- RC burn-down on track? No. F7 (demo) open; dev has not moved since cec0ff3d (12-08 23:45). The stack landing went red three times on three different checks (playbook 06:02, pull 07:43, label contrast I6 11:50); each got its own fix lane. Pull was a cell fault, not product.
- Reviewed branch unmerged > 12 h? Yes: the demo stack (stack-fix-r1/r2, proof, pull fix) is about 14 h unlanded.
- Running but not queued? No. stack-label-fix is Queue 0.
- Pace: 42.2 % at 14:25 against the 43.9 % cap for 12-09; under the cap, but the spend bought no landing.
- Models: every lane today ran sonnet (medium or high) per its Model line; the PM is opus. No haiku for code. Fable not used today.
- Vision drift: none in content; the stack fixes look and stability (demo beats 3-4), no new features.
- Longest wait: the stack landing itself (07:43 to now, ~7 h), then the lane idle after the usage limit (13:40 to 14:26).

## Frictions resolved
- 12-09 10:05 gate lost with its box: deferred as backlog fr-0910 (land.sh refuses a HEAD not on origin); a harness landing goes alone, after the stack.
- 12-09 14:26 usage-limit idle: routines 1 now resumes a usage-limit stop at the pulse.

## Workflow change
- routines.md 1: the pulse reads each FAILED child; a usage-limit stop gets a resume message in the same turn.

## Critic (sonnet, read-only)
Pending at commit time; points and actions are appended below when it reports.
