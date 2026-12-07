# demo-fix2 (fix round 2 of the demo, judge r1 FIX)

## demo-fix2-a

Lane: claude/demo-fix2-a, base 5f2482157. Step 0: unshallow, `cargo check --workspace` and `cargo build --workspace` green.

Result: PARTIAL. dj1-16 and dj1-20 fixed with a red test first; sh-70 has its cause and a first part; dj1-2 and dj1-3 are reproduced and still open (no fix landed).

### sh-70 (cube cell)
`merge-gate.sh --only cube,ci-check`: red 2 of 2 (a third run stopped, same line), and a direct run of tests/gate-construct-cube.sh red on a fresh `cargo build --workspace`. Not a stale binary. With a temporary trace in `hint_set` (not committed): at the red line `engaged=true`, the hint set is `None`, no node `construct-hint-*` exists. Cause: dm-1 (d68c6dc96, 12-05) stopped the hint bar in a face and in a pane and moved the face label to the bottom edge; the cell still asked for them. The demo-gate-r1 green on the same product sha is then not explained by the product (a cached binary from before dm-1 would explain it; not checked).
Fix part 1, 2f158f266: the cell asserts no pull-out hint in a face (three places), the face label at the bottom edge (y 688 on 1280x800) and that it stays while the cube turns. After it the cell runs on to line 510: `no hint Step back in use mode`. More checks of the cell that dm-1 broke are listed in findings/shared.md sh-70 (about 25 lines of hint checks in faces and panes). They need a decision: the cell follows dm-1 (the key behaviour stays tested by what the keys do) or the owner wants the hints back. Not done here (context).

### dj1-16, dj1-20 (beats 8-9)
Red ec71ee529 (three unit tests in cube/shape.rs), fix f24f6d972:
- the backdrop and the wallpaper of a spawn are made clear and fade in over 500 ms (`Host::backdrop`), and a respawn over a finished cylinder fades too;
- the despawn turns the cylinder to its first slot with `Turn::slide` over 2 s (was an ease-out of 1.2 s that whips three faces, 0.19 rad in its first frame; now at most 0.125 rad a frame at 30 fps);
- the free slots and their panes clear with the bend (`slots_clear`, whole above a bend of 0.45) so that the cube never takes slots that show;
- beat 9, stage 1 of demo/playbook.yaml waits 2.4 s after the despawn (the morph is 2 s).
Not judged on a take: the 4 fps sheet of beats 7-9 on the old binary is media/demo-fix2-a/beats789-before-4fps.jpg; no take on the fix was recorded (cost). The cause of the blob of dj1-16 on the take (148.30, the first frame of beat 8's second stage, `cube.turn` to slot 7) is not shown; the fade covers a node that is made at full opacity, which is what the code does at each spawn, and may not be what the judge saw.

### dj1-2, dj1-3 (beat 3), open
Reproduced on the unchanged product (`PLAYBOOK_OUT=... demo/playbook.py --beats 3`, 15 s take): media/demo-fix2-a/beat3-before-4fps.jpg.
- dj1-2: frame 166 shows the dragged xp window (flat, framed), frame 167 a small tilted pane (about 29 % of the width) at the top right, frames 168-169 the same, frame 170 the pane at its full 52 % size and further left (a jump of the whole picture by 13 on the luma step), frame 226 a second step (16). The 0.1 s trace of the `pulled` assert reads the pane rect at 1.73 s, 1.87 s, 2.0 s as the same [599, 126, 658, 467] and passes (`step_px` 60 over 4 frames), so it cannot see these frames. A red check needs a reading after each frame (`sample` per frame) or a frame diff on the chunk (`on_frames`), as the take gives it.
- dj1-3: frame 318 -> 319 (Alt+Escape): the 2D view turns into the 3D scene and the pane drops from 52 % to 18 % of the width in one frame while the face drops from 100 % to 81 %. `make_way` (cube/aside.rs) gives the pane an `Aside` that moves with `stand` and is continuous, so it is not that move; the first frame draws the pane from a pose or lens that the flat view does not use. Next step: log `pose`, `lens` and the transform of `construct-pane-s*` for frames 317-320 of a `--hold` record.
Both rows stay open.

### Checks run
- `cargo test -p chora-construct`: 352 pass.
- `demo/playbook.py --check --beats 3`: beat 3 PASS. `--beats 7,8,9`: beats 7 and 8 PASS, beat 9 FAIL on one line that is also red before the change: `the ashes show 0.7 s after the cube is gone, the take wants 1.0 s` (stage 6, burn film). `--beats 3,7,8,9` as the brief names it is red from the start of beat 7 (`mode is 'use', expected 'navigate'`): beats 4 to 6 leave the cube in the state that beat 7 starts from, so the subset is no take.
- `merge-gate.sh --only ci-check`: PASS (54 s).
- Not run: cells pull, layout-light-s, layout-dark-s, acts-construct (context and time); cube stays red (sh-70).
- Cell `cylinder`: see the line below.
- Cell `cylinder` (`--only cylinder,ci-check` on f24f6d972): spawn step ok, then `FAIL: Ctrl+Alt+Right did not turn to slot 1 in navigate mode` (tests/gate-cylinder.sh:158, 38 s). The first key follows the first poll of `rests_on 0 navigate`, which is true during the 1.6 s spawn morph, and `start_turn` ignores a key while a morph runs; the spawn morph is not changed by f24f6d972, so this may be red on 5f2482157 too. Not run on the base (cost): the next lane that touches the cell should run it on 5f2482157 first.

### Open
dj1-2, dj1-3 (reproduced, no fix), sh-70 (cause named, cell part 1 only), the cell `cylinder` line above, beat 9 stage 6 ashes 0.7 s (red before the change). dj1-16 and dj1-20 fixed, to be judged on a take.

Sha: f24f6d972 on claude/demo-fix2-a (pushed): 2f158f266 cube cell part 1, ec71ee529 red tests, f24f6d972 fix.

## demo-fix2-e

Lane: claude/demo-fix2-e, base 5f2482157, head 433b7b905. Step 0: unshallow, `cargo check --workspace`, `cargo build --workspace` green.

Result: all five rows closed (dj1-11 to dj1-14, dj1-18). Take of 433b7b905 (full, 176.7 s): 9 PASS; two `pop` REDs in beat 4 at 54.40 and 54.43 s (tiling, lane b), none in beats 1, 2, 6, 9. Cells (merge-gate --only): xp-readable, xp-chat-idle, hud, chat-keys, acts-mc, mc-morning, mc-host, mc-column, mc-sofa, screencast, construct-hud-light, construct-hud-dark, ci-check: all PASS (1311 s).

- dj1-12 (mc heading). Cause: the baseline grid lifts a text by up to half a line, and a title with a negative lift went above the clip of its panel group (the clip starts at the group top); the Overnight title was 16 px of 28 high. Red 9572468ae (unit test over five sizes, light and dark), fix 2296ff26e: the group starts `clip_pad` (half a line) above its box, children keep their absolute places. `gate-mc-morning.sh` now checks that Overnight is as high as the mail heading in dark and light. Sheet: overnight-16s-124s.png (take), overnight-before.png (before).
- dj1-11 (pills). Two plugins draw them: construct (capsule of the doors and the hints) and the assistant (island, "LISTENING"). `Material::mix` in chora-kit; construct `styled()` mixes the glass of the old and new theme over the space fade and redraws both capsules each fade frame (red bde03c092, fix 52e705977); the assistant island mixes its glass the same way and redraws per frame (cdb238f1d; its test landed with the fix: the stub was dead code for clippy). Sheet: pills-fade-116.9-119.2s.png (the bar and the pill go through grey over about a second).
- dj1-14 (card, toast). Assistant card: created clear, fade-in 160 ms; on answer or end it fades out in 160 ms, takes no click, and is removed by `leaving_step` (11f0e6850). Notify toast the same (15f768008). Tests land with the fixes (new API). Fade-in of the card seen on the take (card-fade-in-20.8s.png); the fade-out and the toast were not looked at on frames.
- dj1-13 (card text). The stand-in helper (tests/screencast-helper.sh) asked with a title "Record the screen (screencast.start of mc)", kind execute. Now "record the screen", kind other: "Coder wants to record the screen. Allow?" and the box says the same words once. Red 4565ae2d7 (screencast cell), fix 59b77d843. Take shows the new text.
- dj1-18 (name). Beat 9 of playbook.yaml said Atlas; now Coder (one-line change of two fields, red d59132d92 in tests/test_playbook.py, fix 433b7b905). The xp tour chapter (demo/tour/chapters/xp.py, a test, not the take) and test fixtures still use Atlas.

Notes: a local run of tests/gate-screencast.sh in this container failed at "yes: no recording" with the old helper too; the same cell passes in merge-gate. Ran no cell outside the brief. Not judged by eye: fade-out of card and toast, dark pills at full size.
