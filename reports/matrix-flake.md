# matrix-flake: "tiling-first: no rect of the tile"

Base 93652763c (dev). Landed e5b8b4745 on dev (land.sh try 3, 92 steps green, 10370 s).

Cause (harness): after `surface_owner` is non-empty the step read `.[0].rects | to_entries[0].value` at once; a surface listed before its first rect has empty rects, so the value is null and `null[2] / 2` fails ("null and number cannot be divided"). The scene query at that moment was not caught (no repro of the line in 22 runs); the cause follows from the jq error and the code. Not shown to be a product fault.

Commits on claude/matrix-flake:
- 57be971b5 test: print the surface query when the tile has no rect
- 0466f1a6d test: pin that the tile click waits for the rect (red: tile_spot missing in gate-lib-selftest)
- 71372b417 fix: tile_spot (gate-lib.sh) waits with until_ok on the rect; gate-join-keys.sh uses it

Counts (4-way `yes` load, `tests/merge-gate.sh --only matrix --jobs 4`):
- before: 1 of 1 green (run 2 to 8 killed at the 30 min background cap); gate-join-keys.sh alone, 14 runs under load: 5 RED, none "no rect" (4x xp-window sh-85, 1x xp-first). The flake did not reproduce at ~0.5 %.
- after: 7 of 8 green; RED 3 = xp-window "Super+Return of tiling opened no second tile beside xp" (sh-85, known, different step).
8 of 8 not reached: the one red is sh-85, not this finding.

Open: the red pin is a selftest of the new helper (fails with "tile_spot: command not found" on the base), not a repro of the race. sh-85 reds under 4-way `yes` load about 1 in 4 on gate-join-keys.sh.
