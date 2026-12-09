# stack-label-fix: the neighbour pane label reads 4.08:1 over the wallpaper (RC 11, F7; ~0.5 %)

Model: sonnet, effort high (a look fix in construct: glass, calm, readable over any wallpaper)
Red on head: acts-construct red on 3ca1164e0 (claude/stack-pull-fix, red alone too; also red in stack-land 07:42): "FAIL: construct I6: in act 'Alt+Escape with a pane in the space leaves one client with the focus': on HEADLESS-1 'Chora probe' (construct-label-n-0-text) has the contrast 4.08:1 ((83, 102, 71) on (179, 222, 134)), the guide wants 4.5:1".
Base: 3ca1164e0485a3686a4eabd0b41f5a6921e7106f (stack exception: the stack, the proof and the pull fix; dev cec0ff3d inside; started by hand). Branch claude/stack-label-fix.
Command: `tests/merge-gate.sh --only acts-construct`.
Scope: the label of a pane that is not the focus (hud.rs neighbour_label, NEIGHBOUR_OPACITY 0.6 dims the text with its glass) must read 4.5:1 or more on any wallpaper, the bright xp hill included. A unit test red first in plugins/chora-construct (hud.rs or its test file): the text contrast of a neighbour label over a white and a bright green ground. Likely fix: dim the glass, not the text, or a stronger glass under the text; keep the calm look. Do not touch known-red.toml or the I6 check.
Read: reports/demo-fix3.md "## stack-pull-fix" (the Landing paragraph); plugins/chora-construct/src/hud.rs lines 550-600; `git log --oneline cec0ff3d..3ca1164e0 -- plugins/chora-construct/src/hud.rs`.
Done when: acts-construct green 2 of 2 on the branch; then `LAND_JOBS=3 tools/land.sh` green and pushed to dev (this lands the stack, the proof, the pull fix and this fix as one landing).
Context: stop at 150 k (push, report under "## stack-label-fix" in reports/demo-fix3.md, message the PM).
