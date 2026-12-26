# beat3-bisect: beat 3 green on the proof, red after the stack fixes: name the commit, fix (RC 11, F7, sh-89; ~0.5 %)

Model: sonnet, effort high (a merge bisect over about 25 commits, then one fix in the area it names)
Red on head: playbook beat 3 red on DEVSHA (known-red-playbook, sh-89): stage 4 "foot and chromium-browser overlap (118 x 149 px)", stage 9 "sunset is owned by xp, expected construct" and "the pane of the pulled window never showed".
Base: DEVSHA (dev after stack-land). Branch claude/beat3-bisect.
Cause: findings/shared.md
Why a bisect: beats 1-3 PASSED on 7e557ce81 alone (reports/demo-fix3.md "## demo-place-b-proof"); after the merge with stack-fix-r1/r2 (0cb17d0d9..e1c34964f) beat 3 is red. One of those commits broke it (suspects: f89e56690 do-2 pull from the stood-back cube; e1c34964f pull cell; faf899afc companion data dirs).
Command: `BIN=target/debug python3 demo/playbook.py --beats 3` (PATH=/root/.local/bin:$PATH; or the way tests/gate-playbook.sh calls it).
Steps: for commit c on `git rev-list --first-parent 0cb17d0d9..e1c34964f`, test `git merge --no-commit 7e557ce81` on c (bisect by halves, scratch worktree); name the first bad c. Then on your branch: the red check first (a unit test or the beat 3 stage), the fix in that area, beat 3 green 2 of 2.
Not yours: beat 4 (lane beat4-replace); playbook beats 1-2 must stay green; the known-red line stays while beat 4 is red (the lane that turns the whole step green renames known-red-playbook back to playbook and removes the entry).
Read: reports/demo-fix3.md lines 233-320; tests/gate-playbook.sh.
Done when: beat 3 green 2 of 2 on the branch; `tools/land.sh` green and pushed to dev.
Context: stop at 150 k (push, report, message the PM).
