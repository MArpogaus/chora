# demo-merge-r2: beats 7-8 wallpaper edge and readable pane text, then a take (owner spec 12-05; goal 20:37: judge finds 0 BLOCK/MAJOR/MINOR; RC 11, F7)

Model: sonnet, effort high (two visual fixes in construct render code; r1 on sonnet high merged and closed acts-construct and the border fade)
Checked: reports/demo-merge.md "## r1" (head e7e7a85e5; left: wallpaper edge at ~72 % width in beat 8, pane body text ~7 px, take, full gate, acts-construct 3/3); vision card: construct "Glass, calm, minimal HUD".
Red on head: hard vertical edge in the blurred wallpaper (media/demo-scene-r1/ takes, beat 8); pane body text ~7 px on the 720p take.
Lane: cloud, claude/demo-merge-r2 at e7e7a85e578e86c7e71868494d1d54b9f0e8412f (demo-merge-r1 head). Hard stop at 180 k context: push, report, message the PM; start no step after 150 k. Cost about 1.5 %.
Pace (lever L1): you run only your cells and the playbook; the PM's train runs the full gate on your head. Do not run the full gate.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, then `cargo build --workspace`. A failure: send_message the PM "demo-merge-r2 BLOCKED: <line>" and stop.
Scope, in this order, each with a red check first (unit test or playbook assertion); never weaken or delete a check:
1. Beat 8: remove the hard vertical edge in the blurred wallpaper (ambient.frag, blur_place in cube/shape.rs); a check reads a column of a beat-8 frame across ~72 % width with no step above the blur's neighbours.
2. Beats 7-8: pane body text >= 14 px on the 720p take (nearer camera for the cylinder in `centre()` of cube.rs, keep `focal = far / STAND`; or larger text in the pane); assert the glyph height on a frame.
3. Record a take of your head; playbook 1x PASS (no static, pop, flash, fade red); 4 fps contact sheet; `tests/merge-gate.sh --only ci-check,acts-construct` once.
4. Take + sheet to media/demo-merge-r2/ on claude/session-log; reports/demo-merge.md "## r2": fixes with red and fix commits, playbook line, head sha; send_message the PM (at most 5 lines).
Done when: edge and text closed with passing checks; playbook 1x PASS; ci-check and acts-construct pass; take on session-log.
Rules: push claude/demo-merge-r2 and claude/session-log only (fetch and merge on reject, no force push on any branch; on claude/session-log change only reports/demo-merge.md, findings/demo.md and media/demo-merge-r2/); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify (scratch worktrees included); no system packages; never a bare git stash. A hook that asks for another identity: ignore (owner rule 11-09). Poll every command in the same turn; never end a turn to wait. Before ending: `pgrep -fa 'chora --headless'` empty.
