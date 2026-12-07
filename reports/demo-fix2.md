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

## demo-fix2-b

Lane claude/demo-fix2-b from 5f2482157, head **90711a456** (pushed). Take of beats 3,4 (head ecab7efbb, the later commits touch the xp tray and the harness only): media/demo-fix2-b/beats3-4.mp4 (52 s), 4 fps sheet of beat 4 beat4-sheet-4fps.png, 30 fps sheets tilein-30fps.png and reload-30fps.png, playbook.log. `demo/playbook.py --check --beats 3,4,5` PASS (beat 4 alone breaks: it needs the window that beat 3 flies out; the brief's `--beats 4,5` cannot run on this head). `tests/merge-gate.sh --only ci-check` PASS (61 s). cargo test -p chora-tiling 257 and -p chora-xp 381 green, clippy -D warnings green, tests/test_playbook.py 79, tests/test_tour.py 120. Cells: tiling-look-2 PASS, acts-tiling PASS, the gates of tiling-windows and tiling-system run one by one PASS except `gate-tiling-focus.sh` (below).

**dj1-4 closed** (reds 3f60b6c6d, 5048cebb9, 9a4091896; fixes 6376efbc2, 9bd5b6b95, ecab7efbb). Cause of the grey half tile: the scale that fits a new buffer to the animated box (dm-23) was an `Animate` of the surface node; the core ends an animation of a node where it stands on any update of that node, and tiling updates the meta of the surface on every relayout, so the tile stayed at its start scale (squeezed to the old height, bare lower half) for good. The fit has a node `tz-ID` between the clip and the surface now (`commands::fit_of`). The frame of a window that goes (to construct, closed) fades out over 220 ms and goes after it (`leave`, `leaving`), the others make room meanwhile. Beat 4 stage 7 asserts `tiling: {windows: 2, filled: true}` (every surface covers the box of its clip; unit test in tests/test_playbook.py). Take: the chora tile fills the right column at once, no grey, no stale buffer.

**dj1-5 closed** (reds cf5594555, d5deac74a; fixes 0a37985b6, 2ec450a4e): a new tile opens from 60 % (was 94 %, docs/configuration.md says so) and waits while a tile that makes room is held (`holding`), so it no longer covers its neighbour in the frame it commits. 30 fps: the first-frame change of the picture is 24 (was 41), then a ramp over about 12 frames.

**dj1-8 closed** (reds 433feb309, a81493458, 6b0fdf864, bd8bd254a, 90711a456; fixes be85cba84, 265f5c2e8, f14bcb30e): the tiling service of the take ran with a PATH without the stub dir, so waybar found no `wpctl` ("No sound") and its clock reads the machine. `demo/services.py` puts the stub dir first and writes `waybar.json` into chora/tiling of the config folder: `flavors/tiling/waybar/waybar.sh` merges that file over the flavor config (new feature, header of the script, selftest in tests/tiling-scripts-selftest.sh), the take swaps the clock for a `custom/clock` that runs `date`. The tray of chora-xp reads `CHORA_NOW` (epoch, UTC) when set (`datetime::clock_of`, all five readers), the launcher sets it in `base_env` and in the cube scene. Take: bar "Sun 06 Dec 07:42", "Volume 40%"; beat 5 stage 1 asserts `tray: ['7:42 AM']` (new assert `tray`).

**dj1-17 closed** (red 78c74d1ca, fix e69bb9332): the fill of the left column of the Start menu leaves out the terminal emulators of the desktop files (`apps::terminal_emulators`, category TerminalEmulator); All Programs still lists them.

**dj1-7 open.** On the take the gaps and the borders now fade smoothly over about 15 frames (reload-30fps.png; the cut fit animation was part of the one-frame change), but the content of the tiles still changes in one frame: the clients lay out again for the new size (the editor re-scrolls, the chora page wraps differently) and tiling shows either the old buffer or the new one. A cross-fade of the old picture needs a snapshot of the window (`snapshot: true` shader node with a node texture of the surface, docs/api.md) over each reshaping tile; not started.

**Not mine, red on the base too:** `tests/gate-tiling-focus.sh` fails `after Super+j the old window keeps the accent at 12,400` (3 runs on this head, 1 run with only chora-tiling of 5f2482157 swapped in: same line); the cell tiling-windows stops there, its later gates ran one by one and pass.

Sha: 90711a456 on claude/demo-fix2-b.

## demo-fix2-e

Lane: claude/demo-fix2-e, base 5f2482157, head 433b7b905. Step 0: unshallow, `cargo check --workspace`, `cargo build --workspace` green.

Result: all five rows closed (dj1-11 to dj1-14, dj1-18). Take of 433b7b905 (full, 176.7 s): 9 PASS; two `pop` REDs in beat 4 at 54.40 and 54.43 s (tiling, lane b), none in beats 1, 2, 6, 9. Cells (merge-gate --only): xp-readable, xp-chat-idle, hud, chat-keys, acts-mc, mc-morning, mc-host, mc-column, mc-sofa, screencast, construct-hud-light, construct-hud-dark, ci-check: all PASS (1311 s).

- dj1-12 (mc heading). Cause: the baseline grid lifts a text by up to half a line, and a title with a negative lift went above the clip of its panel group (the clip starts at the group top); the Overnight title was 16 px of 28 high. Red 9572468ae (unit test over five sizes, light and dark), fix 2296ff26e: the group starts `clip_pad` (half a line) above its box, children keep their absolute places. `gate-mc-morning.sh` now checks that Overnight is as high as the mail heading in dark and light. Sheet: overnight-16s-124s.png (take), overnight-before.png (before).
- dj1-11 (pills). Two plugins draw them: construct (capsule of the doors and the hints) and the assistant (island, "LISTENING"). `Material::mix` in chora-kit; construct `styled()` mixes the glass of the old and new theme over the space fade and redraws both capsules each fade frame (red bde03c092, fix 52e705977); the assistant island mixes its glass the same way and redraws per frame (cdb238f1d; its test landed with the fix: the stub was dead code for clippy). Sheet: pills-fade-116.9-119.2s.png (the bar and the pill go through grey over about a second).
- dj1-14 (card, toast). Assistant card: created clear, fade-in 160 ms; on answer or end it fades out in 160 ms, takes no click, and is removed by `leaving_step` (11f0e6850). Notify toast the same (15f768008). Tests land with the fixes (new API). Fade-in of the card seen on the take (card-fade-in-20.8s.png); the fade-out and the toast were not looked at on frames.
- dj1-13 (card text). The stand-in helper (tests/screencast-helper.sh) asked with a title "Record the screen (screencast.start of mc)", kind execute. Now "record the screen", kind other: "Coder wants to record the screen. Allow?" and the box says the same words once. Red 4565ae2d7 (screencast cell), fix 59b77d843. Take shows the new text.
- dj1-18 (name). Beat 9 of playbook.yaml said Atlas; now Coder (one-line change of two fields, red d59132d92 in tests/test_playbook.py, fix 433b7b905). The xp tour chapter (demo/tour/chapters/xp.py, a test, not the take) and test fixtures still use Atlas.

Notes: a local run of tests/gate-screencast.sh in this container failed at "yes: no recording" with the old helper too; the same cell passes in merge-gate. Ran no cell outside the brief. Not judged by eye: fade-out of card and toast, dark pills at full size.

## demo-fix2-c

Lane claude/demo-fix2-c from 5f2482157, head **5cae9f34e** (pushed). Full take of this head: media/demo-fix2-c/playbook.mp4 (163 s), sheet-1fps.png, playbook.log: **9 beats PASS**, one take line RED left: `pop: beat 4, 43.83 s, 57` (the tile-in of the third window, dm-27 family; it also showed with the dj1-6 change reverted, so it is not from that change; the r5 take on 932e1052d had no pop, this lane shifted the clock of beat 4 by about 10 s, not proven the cause). `tests/merge-gate.sh --only ci-check` PASS 184 s. tests/test_playbook.py 81 OK.

**dj1-1 closed** (red c47c560a2, fix b33fa199c): a stage may have `before:` steps (page set up, 0.8 s on the clock, all frames dropped but the last) and `start:` asserts judged at the first frame; beat 1 sets the lead to Good morning. Red: `RED at the first frame: no visible text of mc says 'Good morning'` and `'Also due'`. Green; first 2.5 s of the take step at most 0.88.
**dj1-9 closed** (red 1d3380208, fix dac32d9b4): a `quiet: 2.0` lint of the steps (`quiet_errors`, in `validate`); beat 1 timeline rebuilt, 7.2 s long.
**dj1-15 closed** (red bb33c10e4, fix dac32d9b4): beat 2 presses Start of the task card in mc (`click ... at: mc`), the helper asks, the take dissolves to the screen with the card. The card shows only on the first screen (chora-assistant picks it), so the dissolve stays but follows the click. mc now runs on the home of the take, else the recording landed in another folder.
**dj1-10 closed** (red bb33c10e4: `the stage is empty for 3.3 s`, fix dac32d9b4): `burn_film_red` has `visible`/`tail`; stage 5 waits 3.2 s (was 6.0); `ran_out` moved to the last stage. The static test `test_the_stages_of_beat_9...` now counts all waits and the act overhead and adds the upper bound; this changes its form (the closing wait counts), the film checks (`recorded: 1.0`, ashes 1.0 s) still hold on the take.
**dj1-19 closed** (red bb33c10e4, on the r5 mp4 grey 255; fix dac32d9b4): the picture fades to black over 0.8 s as the closing line starts; `closing_clear_red` checks the take.
**dj1-6 open.** The editor opened on chora-tiling.yaml before the tile-in (content.py request file, title assert) was done and then reverted (5cae9f34e): its sixel picture misses the 300 ms commit wait of the held tile and pops. Needs a faster pane or the tiling lane. Its red check is dropped with it.
Note: the commit hook refuses attribution lines, none are added.

## sh70-cell
Pushed claude/sh70-cell c6e9ff8ed (tests/gate-construct-cube.sh only, ~50 lines; no gate push, PM stop). The cell now has `no_hint_bar` (no construct-hint node with a rect) for use mode, the step-in, fly_out Escape, the face landings and every pane entry; the hint-only checks of the old stood-back kept (put-in/cube keys); the key list in a pane opens by Super+F1, not a click on the hint. Not asserted any more: the hint names a key (Alt Esc Step back, pull-out word/keys, Escape).
`merge-gate.sh --only ci-check,cube`: red. First red (cell stops): cube.log line 1195 `rpc2-2`: after Super+F1 in a pane and Escape the cube is in use mode (camera back at the origin), Alt+Escape stands back, and the bar reads "Fly in, All keys", with no "Into face" (put-in keys empty); before dm-1 the bar named Super Alt 2. Run with fail() non-fatal (scratch copy, removed) the reds are:
- 1195 rpc2-2: stood back after the key list: no put-in hint (product: the pane window has no keyboard focus after the list flew out).
- 1218 co-79 r7: in the pane of the Terminal row a hint bar shows (product: bar over a pane).
- 1221 co-79 r7: right after Alt+Escape out of that pane the bar names no Into face; cube.list shows mode use, 0 faces (later cascade of the line before? not proven).
- 1239 co-79 r7: in the pane pulled out of the face a hint bar shows (bar empty at the time; pane not reached).
- 1272 co-79 r8 (xp cannot start): in the pane of the Terminal row a hint bar shows.
- 1374 co-79 r8: in the pane of Super+t a hint bar shows ("All keys, Pull out").
Earlier runs showed the bar over a face too (co-80c "All keys, Put back" / "Pull out" with mode use and the program on the face; co-80b "All keys, Put back" in a pulled pane); it flickers: the hint follows whether the window has the keyboard, so it shows in a face or pane while the keyboard is not yet in the window. These are restored as asserted. Not proven whether that is dm-1's intent (hint while no keyboard) or a bug; the cell asserts none.

## dm1-hint
Pushed claude/dm1-hint d25638c3f (4 commits on c6e9ff8ed). No push to the session branch: the full gate is red at `cylinder`, which is red on the base too (below).
Cause:
- sh-77a (bar over a face or pane): `hint_set` was already None while engaged and never follows the keyboard. The stale bar was the Cube bar left behind by `close_cube`: it removes the mode nodes with the chips, and the next `draw_hints` hid the words of the gone chips in the same batch as the removal of the bar; the core refused the batch, `hints.shown` was already cleared, so "All keys, Put back/Pull out" stayed over a pane or face for good (a race with the close, hence the flicker; reds 1272, 1374, co-80b/80c). Chip words are now hidden only while the cube is open (overlay.rs `draw_hints`).
- sh-77b (rpc2-2, 1195): Super+F1 in a pane flies out first, which gives the keyboard to the walk; the face covers the pane in use mode, so the window cannot hold the keyboard and nothing was noted, and the step back noted None. Now the close of the list notes the pane window (`help_left`, or `help_back` when the core still names it) and `take_the_keyboard` keeps a noted pane window while nothing has the keyboard (keys.rs, overlay.rs, modes.rs, main.rs). The window is only noted, not given the keyboard: giving it took Return from the walk and turned doors-b red (3 of 3), fixed by the note-only form.
- 1218, 1221: cascade (green after the two fixes). 1239: a bug of the cell, not of the product: `until_ok 'in_pane'` called a function no script defines, so it always failed; its message says "a hint bar shows", so it now asks `no_hint_bar` (stricter, not weaker; hand back if you read it otherwise). The bar-check failures now print the cube and the state (`bar_state`). No check removed, no fail() made non-fatal, no wait loosened.
Tests (red first): tests_construct/help_tests.rs (pane window noted when the list closes under a covering face; the window still named by the core; no keyboard given to a window in the walk without a cube) and bar_tests.rs (no bar after the cube closed).
Gate: `--only cube` green 3 of 3 on d25638c3f (also 3 of 3 before the last commit's final form), `--only ci-check,cube` green, `--only doors-b` green. Full gate (`--jobs 2 --push`): 46 cells PASS, then `cylinder` FAIL (gate-cylinder.sh: "Ctrl+Alt+Right did not turn to slot 1 in navigate mode", front 0, mode navigate; log /tmp/merge-gate.3XbJRj/cylinder.log). Alone 3 of 3 red; with the product code of c6e9ff8ed (before my fixes) 2 of 2 red too, so it is red on the train, not from this lane. The steps after cylinder did not run. Not in the known list (sh-71/72/73); needs a finding or a fix before t184 lands.

## cyl-turn

Lane cyl-turn on claude/cyl-turn (d25638c3f + 4 commits, head 2c9c0a665), pushed. **Not landed**: the cell `cylinder` is red at its blur check, which I did not touch (see below). No full gate run, no push to the session branch.

**Base runs** (`--only build,cylinder`; note `--only ci-check,cylinder` does not rebuild, so it ran the binaries of the last `cargo build`; I rebuilt each time): 5f2482157 (demo base) red at `Ctrl+Alt+Right did not turn to slot 1 in navigate mode`; f24f6d972 (lane a) the same. So the cause is in the demo base (the morph of 888b406c1), not in lane a's backdrop/slot-opacity/despawn-slide change.

**Cause and fix 1 (sh-78).** `start_turn` called `view.act(Turn)` first (marks the view turning), then returned false because a morph runs: the key was lost and the view stayed marked turning, so later turn keys were ignored too. Fix: during a morph a turn asked for by a person (`queue`) waits (`Host::after_morph`, one at most) and `step_morph` runs it when the morph ends (spawn and despawn alike); any other turn is ignored before the view is touched. Chosen over "`rests_on` reports not resting": a key is never lost (POLS), the beat keeps its 1.6 s morph, and cube.list `turning` keeps its meaning. Tests (sibling file `tests_construct/morph_turn_tests.rs`, red first in 0232287ba, fix 6372767ea): the key waits and runs at the morph end, one waits behind it; an API turn during a morph is ignored and leaves the view able to turn.

**Behind it, fix 2 (sh-79).** The click step of the cell failed (`a click on the pane of slot 4 did not turn the cylinder to it`): the press lands on the pane group node `construct-cube-pane-4`, which `face_of` did not map (only fill, face and plane nodes), so the click was dropped. `face_of` now maps the pane group to its slot. Test `tests_construct/pane_click_tests.rs` red in 30c07a11d, fix 2c9c0a665.

**Red that stays: the blur check** (tests/gate-cylinder.sh `blur:`), deterministic 3 of 3: `variance 49.75, the cube stood back 10.37 (want below 0.6 of it)`. I believe the check is wrong since 846c0a4b7 (dm-14): the wallpaper now draws itself blurred (ambient.frag), so the strip beside the cylinder holds the smooth sky-to-hill gradient of the wallpaper, whose luminance variance is high; the cube-stood-back baseline is the plain marble floor. The picture shows a well blurred wallpaper (shots: scratchpad `shots/cylinder-cylinder.png`); a neighbour-difference (high-frequency) measure of the same strips is lower on the cylinder (0.141, 0.152) than on the cube (0.184, 0.188). Variance cannot tell blur from gradient here; the check needs a different measure (high-pass energy of the strip, with a limit set from a render of the same wallpaper unblurred) — a check change that is the PM's to decide, so I handed back. With only the blur line turned into an echo (scratch copy, not committed), every other step of the cell is green: seam, turns, despawn, voice, key, panes, click, playbook beats 7 and 8.

**Gate.** `--only cube` green once on 2c9c0a665. `cylinder` red at blur (above); `cargo test -p chora-construct` 360 passed. The full gate was not run: it stops at `cylinder`.

## cyl-turn r2

Head 84f021aed on claude/cyl-turn (2c9c0a665 + 1 commit), pushed. **Not landed**: the full gate is red at `construct-extra`, a cell this lane did not touch; no push to the session branch.

**Blur check.** `tests/gate-cylinder.sh` now measures the high-pass energy (mean absolute difference of horizontal and vertical neighbour pixels) of the two strips beside the cylinder (x 0-10 % and 90-100 %, y 30-55 %) against the same strips of a capture of the xp face (`ctl capture --output <first virtual>`, the unblurred wallpaper). The pair on the cell: blurred cylinder 0.146 (earlier probe 0.141 / 0.152 per strip), unblurred wallpaper 0.664 (0.668 / 0.660 per strip); ratio 0.22, under the 0.5 mark, so the limit is the PM's 0.6 x sharp. Controls in the cell: the wallpaper must have energy over 0.25 (else the measure is blind), and the sharp value against itself must fail the limit (a sharp render never passes). The old variance line is gone (it measured the gradient, r1); `construct-cube-blur` node check stays. The cube-floor capture with `blur: 0` has 0.184, which is no wallpaper, so it is not the reference. Red first: the limit function rejecting the sharp wallpaper is the in-cell control; the old measure was red on the blurred wallpaper (r1 numbers).

**Cell runs.** `cylinder` alone 3 of 3 green (310 s each, playbook beats 7 and 8 included), `cube` green once on 2c9c0a665 (the r2 change touches only the cylinder script).

**Full gate** (`--jobs 2 --push`, 50 cells PASS in order, incl. pull 531 s, cube, cylinder): red at `construct-extra`, `FAIL: co-76: no hint Step back rests over the pane` (tests/gate-construct-k1.sh:112; log /tmp/merge-gate.UcD79g/construct-extra.log). Alone 3 of 3 red, so deterministic. Likely cause (not checked on the base): the dm-1 hint lane (d68c6dc96 "the HUD shows on the cube only", d25fc131b "no bar over a closed cube") removed the bar over a pane, and the co-76 check still wants the Step back hint there. Not touched, as ordered; the check or the product needs a PM call (dm-1 says no bar over a pane/face, so the check may be stale). The cells after construct-extra did not run.
