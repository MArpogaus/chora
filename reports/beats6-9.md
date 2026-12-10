# beats6-9 (rc 11, F7)

Command: `BIN=target/debug python3 demo/playbook.py --beats 1,2,3,4,5,6,7,8,9` (base 15574328a).

## Red (base)
`playbook: 8 PASS, 14 FAIL, 27 stage known`. Beats 1-5, 7, 8, 9 PASS (no flake row, no rerun). Only red outside beat 0: beat 6 stage 2 (act 34, "Switch to dark mode"):
- `I2: gaps: HEADLESS-1: construct-label-n-1-glass and construct-label-n-2-glass are 35 apart, no whole number of 8` (this lane's cause)
- `I2: ... construct-mode-step-in and construct-mode-turn-left/right are 9 apart` (known, tests/acts/known-red.toml)

One cause, so the "first 4 causes" cap was not reached.

## Cause and fix
The pill of a neighbour label was as wide as its text, centred under its pane: the gap between two pills was the gap of the panes plus half of the unused width of each, so no unit of 8.
- ae007f124 test: red `the_labels_of_a_laid_row_take_the_width_of_their_panes` (place_tests.rs): `pills [72,449,48,32] and [246,453,63,32] are 126 apart, no whole number of 8`.
- a9eafc96e fix: while the cube stands back (laid row) a neighbour label is as wide as its pane (rounded edges) and hangs at its left edge: `neighbour_label_of` (hud.rs, text centred in the pill), `neighbour_width` (voice.rs, redrawn when the pane width changes by 0.5 px). The walk keeps the text-wide pill. The I2 check is untouched. Unit tests 384 green.
- bb1ae0256 test: beat 6 stage 2 carries the same `known:` line as stage 1 (the step-in/turn chips gap, known-red.toml); without it that known line made the stage FAIL once the label line was gone. No check weakened.

## Green
`playbook: 9 PASS, 11 FAIL, 0 PENDING, 28 stage known`: beats 1-9 PASS; the 11 FAIL are beat 0 (static, pop, flight, blend), not this lane's.

## Landed
6eb05ea9d on dev (`LAND_JOBS=4 tools/land.sh`, try 1, gate green in 3196 s, 54 steps).

## Open
- Pill edges are rounded, so a pane gap of 8 +/- 0.25 could in theory show as 7 or 9 across a rounding boundary; not met in the playbook or the unit test.
- Stop hook asked for the noreply@anthropic.com identity; ignored (lane rule 5). The commits carry the owner identity.
