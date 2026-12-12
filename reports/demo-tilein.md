# demo-tilein: tiles grow in, no pop, no stretched or doubled snapshot (dj3a-6)

Landed on dev as 730487ec7 (commits ee184235f red checks, 4ffc3093d fix). Land gate green in 3391 s, 58 steps; one flake (mc-remote, green alone, sh-124).

## Command and output
- Red on the base d3efbc778, `cargo test -p chora-tiling`: `a_new_window_grows_and_fades_in_eased_out_from_nothing` FAILED (the tile starts at opacity 1.0, EaseInOut), `the_old_picture_of_a_tile_is_never_scaled_by_the_fit_of_its_surface` FAILED (snapshot parent `tz-s1`, not `tc-s1`), `the_old_picture_stands_until_the_box_has_its_new_size_and_goes_without_a_blend` FAILED (a size update, a 200 ms opacity animation and a Remove at once). After the fix: 265 passed, 0 failed.
- Full take `BIN=target/debug python3 demo/playbook.py`: take 4 on the fix 9 PASS, 0 RED; take 3 (chora-tiling reverted to the base) 9 PASS. Takes 1 and 2 on the fix: 8 PASS 1 FAIL, beat 5 stage 6 (act 29) RED in both (see open point 1); take 2 also `blend` 34.33 s (beat 0/3, take flake). Beat 4 was PASS in every take.

## Fix
- dress.rs `place`: a new tile opens from 60 % **and from opacity 0**, over OPEN (300 ms), eased out (new `dress::open`); it was opaque at 60 % in one frame. The tile is held until the tiles that make room for it have committed (windows.rs `holding`), so it is not see-through over a neighbour (dm-23's old worry).
- snapshots.rs: the old picture hangs under the clip `tc-` of the tile, not the fit `tz-`, so the fit never scales it (it was drawn at the old size and then brought down to the new, condensed, text stretched, dj2-15). Size = old frame, never updated. Release no longer fades it: it stands, cropped by the moving box, for RESHAPE + 40 ms (the time the box takes to its new size) and is removed at once: the new picture comes, never a blend of two layouts (the double image, dj3a-6 f2263).
- Two old tests assert the old behaviour and changed in the fix commit, naming dj3a-6: `a_tile_in_lasts_250_ms_or_more_is_eased_and_a_move_stays_opaque` (was ..._stays_opaque, EaseInOut and opacity 1.0 for the open) and `a_tile_that_resizes_is_covered_by_its_old_picture_before_the_client_is_asked`.

## Frames (take 4, media not committed)
Contact sheets at 8 fps: 69.6-71.0 s the sunset tile fades in and grows (frames 6-8 of the sheet), no one-frame pop at 60 %; 74.6-76.0 s the tiles make room for the editor, no stretched chora text, no double sun. The take records at about 6-10 fps here (segments 3.7-10 fps), so the 300 ms open is 2-3 frames of it.

## Open points
1. beat 5 act 29 RED in takes 1 and 2 (and in none of takes 3 and 4): I5 xp-item-10 over xp-menu-row-0-0, frame shows the All Programs cascade still open when Control Panel opens. xp, not tiling; reports/xp66-fix.md said "no I5 line in every take". sh-125.
2. Not covered by a check: a window with radius 0 has no clip on its box (`clip_updates` clears it), so the old picture is not cropped on a shrinking side for 640 ms; the default theme has radius 10. A unit test for the cropping needs the clip to be set always.
3. dj1-6 (editor shows wobbly.rs before the yaml) is a playbook/editor sequence matter, not a tile-in: stays open. dj2-15: the fact panes of beat 8 (squeezed type) stay open.
4. No video check was added (unit tests only, as the brief allows): the take flake and 6-10 fps capture make a pop/blend check on a 300 ms tile-in unreliable here.
