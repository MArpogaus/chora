# co95-fix: the stood-back cube stands still while the camera flies to a pane (co-95)

Base fecb3276f (dev). Branch claude/co95-fix: red check c016e2c63, fix 800d71d15. Landed on dev: d7b662316.

Command: `BIN=target/debug python3 demo/playbook.py --beats 1,2,3,4,5`

## Red (on base)
```
RED flight: tiling.in: 67.57 s: the picture jumps by 39 in one frame after the switch
RED flight: tiling.in: 67.60 s: the picture jumps by 41 in one frame after the switch
RED flight: tiling.out: 98.10 s: the picture jumps by 32 in one frame after the switch
playbook: 5 PASS, 3 FAIL
```
Unit check `the_cube_stands_still_while_the_camera_flies_to_a_pane` (tests_construct/reach_tests.rs): red, `fly-in, frame 1: the cube moved from 88.7 to 103.6`.

## Fix
`cube_faces` (cube/construct.rs) aims from `stood`: `g.into.back` (or `g.to`) during a zoom flight, `flown.back` while in a pane, else the pose now (the 6 lines of reports/co95-cause.md). No limit changed.

## Green
Run 1: no RED flight, no RED pop; one `RED blend: 34.33 to 34.37 s` (not seen before or after; row dm-flake-blend). Run 2 (identical command): `playbook: 4 PASS, 1 FAIL`, only beat 5 `RED I5` (xp-66, ignored). Unit check and the 30 reach tests green. `LAND_JOBS=4 tools/land.sh`: gate green twice (trunk moved once), landed d7b662316.

## Open
- The same snap outside a flight (a walk or turn past a corner of the stood-back cube drops the shift to 0 in one frame, cube.rs:664, :686) is not fixed; not in the take.
- The fly-out start step was 27.4 of the limit 30 in the scratch take (FLY_OUT_MS is the lever).
- dm-flake-blend: one `RED blend` at 34.3 s in run 1, not reproduced.
