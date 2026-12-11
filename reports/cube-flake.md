# cube-flake (sh-98, sh-100 second landing)

Command: `for i in $(seq 8); do tests/merge-gate.sh --only cube --jobs 4 || echo RED $i; done`, 4 busy `yes` loops beside it.

## Before (base 93652763c)
- 2 runs under load: run 1 green, run 2 RED (rc 3, 239 s).
- Red line: `co-79 r8: the told Super+Alt+2 in a pane with xp running did not give the window to it: s28 construct HEADLESS-1 0 0, notices ''` (the sibling of the sh-98 line, same block, same signature).

## Cause (harness)
`in_new_pane` and the xp manager pane waited on `no_hint_bar`, which is true before the pane is ready. `pane_window` needs `flown` (set at the end of the glide into the pane; `in_pane` is true while gliding, `cube_window` then returns None). A told Super+Alt+2 during the glide finds no pane window: no cube, no notice. Product behaviour is by design.

## Change
- 27e49b65a test (red): gate-lib-selftest asserts the cell waits for `camera_still` before the key (red on base).
- 1f8f209bb fix: `camera_still` (the camera equal 3 polls in a row, no extra sleep) after the new pane and after `pane.manager xp`; the fail lines show camera and focus.
- A first try (wait for focus of the pane) was red 1 of 1 and dropped.

## After
- Under load: 8 of 8 green on the final code (a first 6 + 2 on an earlier form of camera_still, then 8 of 8 again on the final one; sleep-ratchet forced a form without its own sleep).
- Landed 1d88091b4 on dev (LAND_JOBS=4, third try: the trunk moved twice during the gate).

## Open
- sh-100's xp-readable part (assistant.chat.show) is another flake and stays open.
- The stop hook asked for another commit identity; ignored (owner rule 11-09).
