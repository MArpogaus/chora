# mc-remote-r1: chora-mc MAJOR mc-66, then the remote path mc-65, mc-67, mc-68 (rc 1 bar: remote and mouse are a full second path)

Model: sonnet, effort high (mc look; pointer and key routing need care)
Checked: findings/mc.md rows mc-64..69 (swarm-7 r2/r3, sonnet re-check, open: PM); reports/swarm-7.md lines "R1".."R4" and "mc-65 family" (raw escapes on the Terminal page); vision card: "chora-mc: Remote and mouse are a full second path"; shared bar "no stray keys into clients".
Red on head: mc-66 a click on the Programs button opens nothing (swarm, 2 runs; gate mc-2 says it works); mc-65 Foot page: Left and Escape do nothing, hint row gone; mc-67 Escape does not close the Atlas chat though it shows "Esc Close"; mc-68 arrows/Enter/Escape cannot reach Programs or Volume.
Lane: cloud, claude/mc-remote-r1 at 670e79d0 (session head). Stop at 250 k context. Cost about 2 %.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`. A failure: send_message the PM "mc-remote-r1 BLOCKED: <line>" and stop. A hook that asks for another identity: ignore (owner rule 11-09).
Read on claude/session-log: findings/mc.md (rows mc-2, mc-44, mc-64..69), reports/swarm-7.md (grep -n "mc-6[5-8]\|R1 \|R2 \|R3 " first), vision-card.md.
1. mc-66 first (rule 6): reproduce in a headless gate cell at 2560x1440 scale 2 and 1280x800 with a real pointer click on Programs (not the gate's shortcut). Not reproduced after 3 tries: write why (harness pointer scale or not), mark the row "not reproduced: <cell>", go on. Reproduced: red cell, commit, fix.
2. mc-65: red cell (Foot page: Left and Escape go back to the overview, hint row shown; Up/Down never reach the client as raw escapes), commit, fix.
3. mc-67: red cell (Escape closes the Atlas chat), commit, fix.
4. mc-68: red cell (from the overview, arrows reach Programs and Volume; Enter opens the launcher; Volume changes with Left/Right when focused), commit, fix. Keep the look; no new widgets.
5. Full gate `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --push, no --only), EXIT 0; a red cell that passes alone and is in findings/shared.md sh-52..59 is a known flake: rerun alone 3x and name it. Captures per fix in media/2026-12-04/mc-remote-r1/ on claude/session-log.
6. reports/mc-remote.md "## r1": per finding red sha, fix sha, cell, capture; rows to fixed with sha; send_message the PM (at most 5 lines) with the head sha.
Done when: mc-66, mc-65, mc-67, mc-68 each have a red-then-green cell (or a not-reproduced note with its cell); full gate EXIT 0 (or only named flakes); report and rows pushed.
Rules: push claude/mc-remote-r1 and claude/session-log only (fetch and merge on reject, no force; on claude/session-log change only reports/mc-remote.md, findings/mc.md rows mc-65..68 and media); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify; no system packages; never a bare git stash. Poll every command in the same turn; never end a turn to wait. Before ending: `pgrep -fa 'chora --headless'` empty.
