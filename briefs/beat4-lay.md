# beat4-lay: lay a side of panes beside the cube again (rc 11, F7, sh-89; ~0.6 %)

Model: sonnet, effort high (placement rewrite in one file set from a written design; 6 red unit tests)
Red on head: playbook beats 3 and 4 FAIL on claude/beat4-replace c580fa5e2 (I5 Foot label over Sunset label [74,416,28,18]); beat 4 FAILS on dev 9c3c6408 (reports/beat4-cause.md).
Base: 9c3c6408b81e73b98738d6190ae1a8ab2cc78c36 (dev); branch claude/beat4-lay starts at c580fa5e2 (the kept round 1-2 commits).
Cause: reports/beat4-cause.md (opus, 12-10 05:10): aside.rs:294/305 place one pane at a time against fixed boxes, aside.rs:170 caps a slot at strip/2; nothing re-places at a shape change; the label clamp was lost (in no ref).
Command: `BIN=target/debug python3 demo/playbook.py --beats 1,2,3,4` (PATH=/root/.local/bin:$PATH); green = 4 PASS.
Steps:
1. `git revert --no-edit 25d2d5216` (drop list; restores ec6926b83's 47-char title). No force push.
2. Red unit tests 3-6 of the report's design (place_tests.rs), each its own commit; tests 1-2 are already on the branch.
3. Implement "Design: lay a side" from the report (rules 1-4, delete SHARES, the label clamp again with the voice.rs cache key). Unit tests green, then the command.
4. Run `--beats 5,6,7,8,9` once: the placement acts 33 and 36-42 must pass; acts 24, 32, 34 are not yours (report their lines).
5. Make the gate's playbook cell run beat 4 if it does not yet; then `tools/land.sh` (background, poll `--status`).
Read: reports/beat4-cause.md (all, 77 lines); plugins/chora-construct/src aside.rs 150-320; hud.rs 550-575; cube/tests_construct/place_tests.rs (layout of the tests).
Done when: the command 4 PASS, the placement acts of beats 5-9 pass, landed on dev with tools/land.sh; sh-89 row updated with the gate run.
Context: stop at 150 k (push, report, message the PM).
