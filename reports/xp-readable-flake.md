# xp-readable-flake (sh-86, sh-100, xp-64)

Command: `for i in $(seq 8); do tests/merge-gate.sh --only xp-readable --jobs 4 || echo RED $i; done`, with a 4-way `while :; do :; done` beside it (4 CPUs). Base 93652763c.

## Before (base)
1 red in 8 (`RED 2`): `choractl: assistant.chat.show is no exported method (code 1)` / `FAIL: chat.show failed`, gate 64 s. assistant.log showed only the fontdb warning, no crash. I did not log the exported methods at the red moment (the run was over when I looked), so the cause is read from the code: the gate starts chora-assistant in the background and calls chat.show at its end, with no wait; the harness calls before the export (not a product drop).

## Fix
- 803e5326f red first: gate-lib-selftest cases for `wait_exported` (red on base: command not found).
- 003d8e057 `wait_exported OWNER [rounds]` in tests/gate-lib.sh (until_ok on `state.get`, no sleep); used before the bare `chat.show` in gate-xp-readable, gate-chat, gate-mc-column, gate-mc-paths (the cells that start the assistant and call right away).
- c1a3db5d5 the pin without `sleep` (sleep-ratchet: the first land try went red on 778 vs 777).

## After
8 of 8 green under the same load (`fix.out`: only DONE, no RED line).

## Landing: NOT landed
`LAND_JOBS=4 tools/land.sh` ran 92 steps in ~5300 s. Reds in the gate: matrix (xp-first, Super+Return opened tiling), construct-extra, cube, screencast: all green alone (flake rows needed, land.sh says so); mc-remote red alone too, the rerun on the trunk head 93652763c was running when the background task hit its 2 h limit. No push to dev.

## Open
- Run `LAND_JOBS=4 tools/land.sh` again from claude/xp-readable-flake (pushed); the 4-CPU box with a 92-step gate takes about 90 min, the loaded gate flakes in matrix/cube/construct-extra/screencast (flake rows not written by me).
- mc-remote: is it red on the trunk head? Not answered.
- gate-hud, gate-construct-layout, gate-tiling-audit, xp.sh, xp-fields, xp-question, mc-host also call assistant after a background start; not changed (they do not call chat.show right after the start or have a wait of their own).
- sh-86, sh-100, xp-64 left open with a pointer to the fix, to close on landing.
