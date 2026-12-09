# stack-pull-fix: the do-2 drop on the stack + proof merge (RC 11, F7, sh-89; ~0.6 %)

Model: sonnet, effort high (two construct pull versions met in one merge: stack do-2 Super drag, proof plain drag, owner call 12-08)
Red on head: pull red on 27de819c1 (claude/stack-land, red alone too, not sh-88): "FAIL: the window is not at the drop point (700, 400), in the face 700 400 (do-2: the cube stands back): s1 xp VIRTUAL-1 867 413".
Base: 27de819c1 (stack exception: claude/stack-land, dev cec0ff3d inside; by hand, not start_lane.sh). Branch claude/stack-pull-fix.
Cause: reports/demo-fix3.md "## stack-land" (lines 300-322)
Command: `BIN=target/debug tests/gate-construct-pull.sh` (or `tests/merge-gate.sh --only pull`).
Scope: the drop of a pulled window lands at the drop point stood back, with the plain drag of the proof (owner call 12-08: no Super). A unit test red first in plugins/chora-construct (pull.rs or cube/aside.rs; the merge 9c4a8507 joined e1c34964f and 7e557ce81 there). Keep the gate text of the proof (plain drag); do not weaken the cell.
Likely the same cause: playbook beat 3 stage 9 ("sunset is owned by xp, expected construct; the pane of the pulled window never showed"). After pull is green run `--beats 3` once and report it; no fix for beat 3 or 4 here; known-red-playbook stays.
Read: reports/demo-fix3.md lines 300-322; `git diff e1c34964f 9c4a8507 -- plugins/chora-construct/src/pull.rs tests/gate-construct-pull.sh`; `git show e1c34964f --stat`.
Done when: pull green 2 of 2 on the branch; then `LAND_JOBS=3 tools/land.sh` green and pushed to dev (this lands the stack, the proof and the fix as one landing).
Context: stop at 150 k (push, report under "## stack-pull-fix" in reports/demo-fix3.md, message the PM).
