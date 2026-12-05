# demo-polish-r3: the BLOCK, the drag-out and the pacing of the demo (owner 12-05 17:02 "Make this demo great"; RC 11, F7)

Model: sonnet, effort high (choreography, an animation clock bug and motion of the pull-out; r2 on opus cost $22.9; the judge stays opus as the owner asked)
Checked: reports/demo-polish.md "## r2" and "## r2 judge" (dm-1, dm-3 closed; judge r2: 1 BLOCK dm-18, 9 MAJOR; gate on 430960cf5 red only at step pull, which expects the pull hint dm-1 removed); findings/demo.md dm-2, dm-4..dm-18; vision card: construct "Glass, calm, minimal HUD".
Red on head: dm-18 (judge r2 frame media/demo-polish-r2/judge2/pair169.jpg) and the gate step pull, both on 430960cf5.
Lane: cloud, claude/demo-polish-r3 at 430960cf5d1eab0754e7a099a4dcdb3b6fb13dad (demo-polish-r2 head). Stop at 220 k context; on stop push and report what is left (r2 ran out at 357 k). Cost about 3 %.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, then `cargo build --workspace`. A failure: send_message the PM "demo-polish-r3 BLOCKED: <line>" and stop.
Read on claude/session-log: design/demo-playbook.md, reports/demo-polish.md "## r2" and "## r2 judge", findings/demo.md.
Scope, in this order, each with a red check first (gate cell or playbook assertion on the take):
1. dm-18 BLOCK: the burn runs to its end on the recording clock (progress and end share one clock; the cube must not vanish at ~60 %).
2. Gate step pull: update it to the dm-1 rule (no pull hint over a flat face); not a removal of the check.
3. dm-2 / dm-9: the pull-out is one continuous motion (window lifts out of the face and grows/tilts over >= 0.5 s), no seam, no pop; the fly-out (judge r2 51.3 s) is a flight of >= 0.8 s, not a snap.
4. dm-11: no flash of the cube before "back to construct"; dm-6: a short transition, not a hard cut, from mc to xp.
5. Pacing: dm-5, dm-8, dm-15, dm-17 and the MINOR dead-time rows: no static stretch over 4 s without a caption or motion; beat 1 shows a voice line; the take ends on a closing caption and the cube, not a static desktop. dm-7: the recording notice names the file, not a temp path.
Out of scope (next round): dm-10 tiling content, dm-12 dark mode on every look, dm-13 morph, dm-14 cylinder, dm-16 facts. Do not start them.
6. Record a take; judge it: an Agent subagent with model opus, fresh context, no code, reads it frame by frame (4 fps contact sheets, 30 fps strips at transitions) and writes reports/demo-polish.md "## r3 judge" (same table as r2). Only one judge round, after all fixes.
7. Full gate `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --only), EXIT 0 or only named flakes; playbook 3x PASS.
8. Copy the take (playbook.mp4, captions.json, judge sheets) to media/demo-polish-r3/ on claude/session-log; reports/demo-polish.md "## r3": fixes with red and fix commits, judge verdict, gate line, head sha; rows closed with sha; send_message the PM (at most 5 lines).
Done when: dm-18, dm-2/9, dm-11, dm-6 and the pacing rows closed with a passing check; judge r3 lists no BLOCK and none of those rows; full gate green; playbook 3x PASS; take on session-log.
Rules: push claude/demo-polish-r3 and claude/session-log only (fetch and merge on reject, no force push on any branch; on claude/session-log change only reports/demo-polish.md, findings/demo.md and media/demo-polish-r3/); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify; no system packages; never a bare git stash. A hook that asks for another identity: ignore (owner rule 11-09). Poll every command in the same turn; never end a turn to wait. Before ending: `pgrep -fa 'chora --headless'` empty.
