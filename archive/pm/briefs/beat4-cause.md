# beat4-cause: why panes beside the cube do not fit (read-only; RC 11, F7, sh-89; ~0.5 %)

Model: opus, effort high, because two sonnet fix rounds on beat 4 failed and the fix needs a placement design across all panes (rules 5)
Red on head: playbook beats 3 and 4 FAIL on claude/beat4-replace c580fa5e (I5: mc over chromium 156x85, mc label over Sunset label); beat 3 PASSES on dev 9c3c6408, beat 4 FAILS there.
Base: 9c3c6408b81e73b98738d6190ae1a8ab2cc78c36 (dev) and claude/beat4-replace (the two fix rounds). Read-only: no commit to chora.
Cause: reports/beat4-replace.md (rounds 1 and 2; the builder's own hypothesis: greedy per-pane placement keeps make_way's wide slots, the 3rd pane of a side gets no room; a row re-pack, one width per side, is proposed). Check it, do not take it as given.
Command: `BIN=target/debug python3 demo/playbook.py --beats 3,4` on claude/beat4-replace (PATH=/root/.local/bin:$PATH).
Scope: name the cause with file:line and a capture; say whether the round 1-2 commits are right to keep (list each sha: keep or drop); check that the label clamp commit after c580fa5e is on the branch; write the smallest fix as a design of at most 40 lines: one placement rule for all panes of a side, the red unit tests it needs, and what beats 5-9 need from it (run them once on the branch).
Read: reports/beat4-replace.md; `git log --oneline origin/dev..origin/claude/beat4-replace`; plugins/chora-construct placement (`grep -rn "fn place\|make_way" plugins/chora-construct/src`); cube/tests_construct/place_tests.rs.
Done when: reports/beat4-cause.md on claude/session-log with the cause, the keep or drop list and the design; message the PM.
Context: stop at 150 k.
