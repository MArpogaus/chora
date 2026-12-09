# beat4-replace: panes re-placed on a pose change at the fly-out (RC 11, F7, sh-89; ~0.5 %)

Model: sonnet, effort high (one rule in construct placement, unit test first)
Red on head: playbook beat 4 BROKE on 9c3c6408 (known-red-playbook, sh-89): "no pane tiling on the screen"; placement does not run again when the pose changes at the fly-out (foot at x=-78, Index over it).
Base: 9c3c6408b81e73b98738d6190ae1a8ab2cc78c36 (dev after stack-land). Branch claude/beat4-replace.
Cause: findings/shared.md
Command: `BIN=target/debug python3 demo/playbook.py --beats 4` (PATH=/root/.local/bin:$PATH; or the way tests/gate-playbook.sh calls it).
Scope: a unit test red first (a pose change from the fly-out re-places the panes: none off screen, none under a label); then the fix in plugins/chora-construct placement (one placement rule, cadc85c7, is the rule to reuse, not a second one); beat 4 green 2 of 2; beats 1-2 stay green.
Not yours: beat 3 (lane beat3-bisect). The known-red line stays while beat 3 is red; the lane that turns the whole step green renames known-red-playbook back to playbook and removes the entry.
Read: reports/demo-fix3.md lines 233-250; `git show cadc85c7 --stat`; the placement code by `grep -rn "fn place" plugins/chora-construct/src` and cube/tests_construct/place_tests.rs.
Done when: beat 4 green 2 of 2 on the branch; `tools/land.sh` green and pushed to dev.
Also: on 9c3c6408 beats 1-3 PASS, beats 4-9 FAIL (I5: the 'Index of ... - Googl…' label n-1 over 'tiling' n-2; sh-89 row). After beat 4 is green, run all beats once and list which of 5-9 stay red in the report; no fix for them in this lane.
Context: stop at 150 k (push, report, message the PM).
