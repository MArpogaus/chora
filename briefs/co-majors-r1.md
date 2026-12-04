# co-majors-r1: construct MAJORs co-83, co-84 from swarm-7 r3 (rc 1 bar: no lost window, no stray keys)

Model: sonnet, effort high (construct look; window loss and key routing need care)
Checked: findings/construct.md rows co-83, co-84 (swarm-7 r3 wave 2, sonnet re-check, open: PM); predecessors co-54, co-67 (fixed), co-77, co-82; vision card: "no lost window in any handover; no stray keys into clients".
Red on head: co-83 two full-screen terminals opened at start vanish from every face and the taskbar after stepping into the cube at 2560x1440@2; co-84 Super+C and Super+T do nothing while a full-screen terminal has focus.
Lane: cloud, claude/co-majors-r1 at 670e79d0 (session head). Stop at 250 k context. Cost about 2 %.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`. A failure: send_message the PM "co-majors-r1 BLOCKED: <line>" and stop. A hook that asks for another identity: ignore (owner rule 11-09).
Read on claude/session-log: findings/construct.md (rows co-54, co-67, co-77, co-82..84), reports/swarm-7.md "## r3 wave 2" (grep -n "co-8[234]" first), vision-card.md.
1. Reproduce each in a headless gate cell at the swarm's size (2560x1440 scale 2) and at 1280x800. A finding that does not reproduce after 3 tries in a cell: write why (harness artifact or not), mark the row "not reproduced: <cell>", go on.
2. co-83: red cell first (window count per face and taskbar before and after step-in), commit, then the fix; no window lost in the handover.
3. co-84: red cell first (Super+C opens the overview, Super+T opens a terminal, with a full-screen client focused), commit, then the fix; compositor bindings win over a full-screen client, keys never reach it.
4. Full gate `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --push, no --only), EXIT 0; a red cell that passes alone and is in findings/shared.md sh-52..58 is a known flake: rerun alone 3x and name it. Captures per fix in media/2026-12-04/co-majors-r1/ on claude/session-log.
5. reports/co-majors.md "## r1": per finding red sha, fix sha, cell, capture; rows to fixed with sha; send_message the PM (at most 5 lines) with the head sha.
Done when: co-83, co-84 each have a red-then-green cell (or a not-reproduced note with its cell); full gate EXIT 0 (or only named flakes); report and rows pushed.
Rules: push claude/co-majors-r1 and claude/session-log only (fetch and merge on reject, no force; on claude/session-log change only reports/co-majors.md, findings/construct.md rows co-83, co-84 and media); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify; no system packages; never a bare git stash. Poll every command in the same turn; never end a turn to wait. Before ending: `pgrep -fa 'chora --headless'` empty.
