# demo-fix

## demo-fix-b-r1

Lane claude/demo-fix-b-r1 from 0a980f101, head **81f138a6b** (pushed). **Not done**: stopped at the context limit
with the plugin half of dm-23 and dm-24 in; dm-22, the wallpaper, the editor, the take and ci-check are open. Rows
dm-22, dm-23 and dm-24 stay open in findings/demo.md.

Done (tiling plugin, unit tests, cargo test -p chora-tiling green, clippy -D warnings green):
- Red 5d672b05c (dress.rs: a tile-in is >= 250 ms, ease-in-out, never see-through; a reshape of gaps, border width or
  corners animates the group, the clip, both borders and both shadows for >= 300 ms; no size update at once). Both new
  tests failed on the head (`tw-s1` 200 ms, opacity 0).
- Fix 81f138a6b: OPEN and MOVE 300 ms (were 180 and 200), EaseInOut (was EaseOut), a window opens opaque from 94 %
  (was transparent, the see-through overlap of the judge), RESHAPE 600 ms: `changes` fades the frame, the borders
  (inactive ring and focus ring) and the shadows to new gaps, so gaps and inactive borders no longer jump (dm-24
  MINOR 56.6); `changes` split in `reshaping`, `clip_updates`, `border_commands` (clippy). Docs and tiling.yaml
  say 300/600 ms.

Found, not yet done (what the next lane needs):
- dm-22: the fly-in at 44.3 s is `window.show` of stage 1 (camera.glide through the cube, 380 ms = 7 frames, step 82
  luma; the XP sliver is the cube edge). Plan: drop that step, add a `mark` step (flush, then the frame of the next
  chunk) at the start of stage 2 and of stage 7, make the dissolve of tour.py (12 frames, DISSOLVE_FRAMES) a stage
  value of >= 20 frames, check it with `fade_red(steps, mark, minimum=0.5)` in the video checks and add beat 4 to
  `pop_red`; baseline steps of beat 4 (frame_steps of the 3,4 take): fly 13.87-14.07 s up to 82, hard cut 15.47 s 30,
  dissolve 16.4-16.8 s about 10 each (12 frames, 0.4 s).
- Wallpaper and top bar: services.py `start_tiling` starts chora-tiling with `--no-companions`, which is why the
  tiling output is black and has no bar. swaybg and waybar are installed; the shipped `flavors/tiling/wallpaper.png`
  and waybar.sh (outputs of chora-tiling only) come with the companions. Untried: drop the flag.
- dm-24 editor: the "editor" window is `wobbly.rs` (demo/content.py `code`, a static viewer with a fixed NORMAL bar,
  scene-cube.sh line 129). Needs a key-driven `edit FILE` kind in content.py (modes, insert, `:w` writing the real
  file) and the `config` step typing into it before `settings.reload`; plus `watch_border` generalised to read the
  clip size (gaps) and the inactive ring colour 0.3 s after the reload.
- Beat 4 needs beat 3 first: `--beats 4` alone fails stage 1 ("sunset is owned by xp"); use `--beats 3,4`. The
  `--beats 3,4` take of 0a980f101 still shows `the border had changed its colours at once` (the red of dm-24 on the
  head); the take of my head was not recorded.
- Recording note: the scene steps 1/30 s per frame while clients redraw in real time (about 9 frames/s), so a client
  that resizes during a motion shows stretched or black frames in a take; the plugin cannot fix that alone (hold the
  window invisible until its first commit at the new size, or let the harness wait).

Not done: take, 4 fps sheet, `tests/merge-gate.sh --only ci-check`, one full take.

## demo-fix-c-r2

Head 28ba6ac4c on claude/demo-fix-c-r2 (base 0a980f101). ci-check PASS (81 s). Take of beats 7,9 (recorded, 34 s): media/demo-fix-c-r2/playbook-beats-7-9.mp4, 4 fps sheet of beat 9: media/demo-fix-c-r2/beat9-4fps-sheet.png.

**dm-25 closed.** Red 218a9f327 (tests/test_playbook.py: beat 9 answers by the card, asserts answered:true and node absent hud-card, card closes before the burn). Fix 46fbc86ef + 28ba6ac4c: stage "The person says yes, the card closes" uses `{do: answer, button: yes}`; beat 9 has `uses: [screencast]` (without it a take of beats 6-9 has no HUD host and no card: "no button hud-card-yes"). `--check --beats 7,9`: beat 9 PASS. The sheet shows the card closing before the fire.

**dm-26 open.** Cause: the take records each stage as its own `record` stretch; between two stages nothing is recorded, the core's scene clock runs on wall time (`advance_animations`, state.rs) and the checks of a stage (invariants, live captures) take more than 4 s. A 7 s burn that starts in a recorded stage has lost 4.5 s of its life before the next stage records: the sheet shows about 2 s of fire, then the cube is gone for the rest. I split beat 9 into answer / fire (1.5 s) / burn through (7 s), the first take showed this, so the playbook change alone does not fix it. What stays: assert `burn: {recorded: S}` (the stages after the burn call record its duration plus S s) and its unit test; both pass and do not prove the video (the check must read the frame of the burn in the video, not the length of the recording). Not done: ashes >= 1 s visible, no cut.
Fix to pick (not mine, core or harness): hold the scene clock between stretches (a `record` that keeps its recording, so no second connection steps; today "another connection records" refuses it), or run the live captures of the burn stage inside the recorded stretch, or one stage for the whole burn with the checks after it and the `fire` capture read from a recorded frame. `--beats 7,9` runs in 1.5 to 2.5 min and is enough for beat 9 (beat 6 stages 3,4 stay red in `--beats 6,7,8,9`: they need beats 1-5, as at 0a980f101; dm-27 is the later lane).

## demo-fix-a-r1

Head 31979ff1b on claude/demo-fix-a-r1 (base 0a980f101). Sonnet lane, stopped at the context budget.

- dm-19 (beat 1): the date stub of the tour now says Sunday 6 December 07:42 UTC and is on the PATH of mc (it was the machine clock, 01:44); weather is seeded in the cache that collectors/morning.py reads; the mixer stub is on mc's PATH; beat 1 uses the screencast service, so the helper door shows a helper; the overnight panel is seeded. Both sentences change the page (lead, day line; the screencast card is put at the second one). The stage asserts the clock and `lacks` No weather yet / Sound unavailable / No helper / Nothing overnight / Nothing to read yet (new `lacks` of the text assert). Beat 1 PASS.
- dm-20 (beat 2): flavors/shared/screencast.sh says a home-relative path; the take has a home of its own (SceneScript home=True), so the toast reads ~/Videos/Screencasts/2026-12-06_07-42-00.mp4. The toast lives about 2 s of video time (a wall-clock expiry), so the step reads it as it shows (`await_notice`). Assert `notice: {path, dated}`. Beat 2 PASS.
- dm-21 (beat 3): NOT done. Beat 3 PASS as before; no pane-box jump check and no fix yet. Look at the lift of plugins/chora-construct/src/pull.rs (lift_out, 700 ms); the XP frame fade is on the chora-xp side (wm/state.rs).
- Not run: full take, 4 fps sheet, tests/merge-gate.sh --only ci-check. Red first was not kept apart: the assertions and the fix are one commit; the red is judge 183 and the first beat-2 run (no toast, old path).

`playbook.py --check --beats 1,2,3`: 3 PASS, 0 FAIL, 8 stage known. tests/test_tour.py: 118 passed (clock pins moved to 07:42).


## demo-fix-b-r2

Lane claude/demo-fix-b-r2 from 81f138a6b, head **94bf854f7** (pushed). Take of beats 3,4: media/demo-fix-b-r2/ (beats3-4.mp4,
beat4-sheet-4fps.png, playbook.log). `tests/merge-gate.sh --only ci-check`: PASS (74 s). cargo test -p chora-tiling 247 passed,
tests/test_playbook.py 65 and tests/test_tour.py 118 green. No full take.

dm-22 closed (red 4062caf22, fixes 27b66c35c, 11c7913ce, eefda3c65, b5708b946):
- demo/playbook.py: stage keys `mark` (first frame of the chunk, in `marks`) and `dissolve: N` (frames of the dissolve into the stage,
  Tour.dissolve_frames); new unrecorded step `show` (window.show, then view.step_back, both on the wall clock outside a recording, so
  the fly-in is never filmed but the pane is focused for `open_desktop`); `pop_red` covers beats 3 and 4; video check `dissolve`
  (fade_red, 0.65 s = 20 frames) at marks tiling.in and tiling.out.
- demo/playbook.yaml beat 4: stage 2 and stage 7 `mark` + `dissolve: 24` (0.8 s). Sheet: cube dissolves into the tiling desktop and back,
  no lone pane, no XP sliver, no hard cut; no `dissolve` line red, the 82 step of the fly-in is gone.
- Dropping window.show alone failed (take 1: `sunset is owned by construct`, open_desktop takes the focused window); hence `show`.

dm-23 half done (red 4062caf22 services test, 6d02b5797 panel test):
- services.py start_tiling drops --no-companions and gives chora-tiling CHORA_FLAVOR_DIR and PATH: the bar (waybar) and the wallpaper
  (swaybg, Paper wallpaper in the light take) show on the tiling output.
- Found by a repro (tests headless session): flavors/tiling/waybar/waybar.sh reset USR2 to the default (`trap - USR1 USR2 ...` after
  the launch), so the first theme change (the rice stage, settings.reload with a palette) ended the script and the bar: fix 49cabb55a
  (test a_theme_change_does_not_end_the_panel_script). The bar now stays to 33 s.
- NOT closed: playbook line `pop: beat 4, 22.77 s: the picture changes by 50 in one frame` (limit 50) at the editor tile-in: the
  reflow of the three tiles shows the new editor, a stretched sunset pane and a bare wallpaper strip in one frame, because the clients
  redraw in real time while the scene steps 1/30 s per frame (the recording note of b-r1). An 85 % open opacity did not change it
  (51); reverted (94bf854f7). Needs a harness fix (hold the resized windows until their commit) or the tiling plugin; not tried.

Playbook beats 3,4 (recorded take, head 49cabb55a, same code as 94bf854f7): beat 3 PASS; beat 4 FAIL with `pop` above and, in this take, the
dm-24 line (`the focus border starts in #6d4aff`, `changed its colours at once`; it was green in the next take, so flaky), and `pace`
(a take of two beats is 35 s, the playbook wants 140 to 240 s: expected for a partial run). The `--check` run was not made apart:
the recorded take runs the same asserts. Not mine: dm-24 editor.

Rule note: the commit hook refuses Co-Authored-By and Claude-Session lines; none added.

## demo-fix-b-r3

Lane claude/demo-fix-b-r3 from 94bf854f7, head **f60132b92** (pushed). Take of beats 3,4: media/demo-fix-b-r3/ (beats3-4.mp4, beat4-sheet-4fps.png,
beat4-editor-4fps.png, playbook-rice-typing.png, playbook.log). `tests/merge-gate.sh --only ci-check`: PASS (88 s). cargo test -p chora-tiling 250 passed,
clippy -D warnings green, tests/test_playbook.py 71 and tests/test_tour.py 118 green. No full take, not the full gate.

dm-23 closed (red a1716a8f0, fix f2a23c130): chora-tiling holds a tile that gets a new size: it sends the configure and keeps box, place and borders
until the client has committed the new size (`surface.changed`; 300 ms at most, `HOLD`, `release` on the loop wake), then it reflows: the clip and the
group animate as before and the surface (the new buffer) is scaled to the animated box, from old frame over new frame to 1 over RESHAPE
(`commands::surface_fit`): no bare strip, no cut picture. A window that tiles in is shown after its commit the same way. Tests `hold::` (two) and
`dress::a_resized_window_shows_its_surface_scaled_to_the_animated_box`. In the takes of 3,4 (b-r3 head and the one before) the playbook has no `pop` line;
the b-r2 line was `beat 4, 22.77 s: changes by 50`.

dm-24 half done (red a990c6e6c, fixes 5e2a05125, ad5731fba, f60132b92):
- demo/content.py: `edit FILE` kind (modal editor as a sixel picture, DejaVu Sans Mono 28 px: x-height 15 px; NORMAL `/text` search that skips comments, `i a A o`,
  `h j k l 0 $ x`, `:w` writes the real file, `:e PATH`; INSERT types, Backspace, Esc); a `code` pane (the wobbly.rs window) takes `:e PATH` and is then the
  editor, so no window is added. `sixel()` is now bytes arithmetic (same output as before, checked, 3 times faster).
- demo/playbook.py: step `edit` (focus the editor, paste `:e PATH`, type `edit_plan` keys over the old values, `:w`, read the file back); `config` without
  `set` only reloads; `xheight` takes `window` and `light` (light text on a dark pane); beat 4 stage 5 types gap_outer 32, gap_inner 24, border 6 and the palette
  (accent, accent_2, line), capture `rice-typing` x-height >= 14 (green), stage 6 reloads. The sheet (beat4-editor-4fps.png) shows INSERT, the typed text, `:w`,
  `written`; then the reload.
- NOT done: the fade check. `watch_reshape` reads the clip sizes and the inactive ring colours (new `reshape_state`, `faded`), but in the take they are
  already at the new value when read (`early` = `late`; sizes within 0.2 px, rings final) and the line `the gaps and the borders had changed at once` is red in
  every take (it is no longer flaky: it is always red). Cause found: the scene clock runs on the wall clock between recorded stretches (a poll, a query
  and a chunk setup take longer than the 600 ms fade); that is demo-clock-r1's lane (core state.rs, playbook.py record path). With the clock held the same
  reading should give the middle values; then `fade: 0.3` here is the check to rerun (3 takes in a row).

Playbook beats 3,4 (recorded take, head f60132b92): beat 3 PASS; beat 4 FAIL with the one line above and `pace` (51 s, a take of two beats). The `--check` run
(no video) shows the same fade line.

## demo-lls-r1
PARTLY (PM go on the dm-1 spec update). Lane head 58bc15e07 on claude/demo-lls-r1 (pushed; base 0a980f101).
- Culprit: d68c6dc96 (dm-1, owner order: no cube HUD flown in), not one of the five suspects; revert-test of its hints.rs and overlay.rs part: `--only layout-light-s` PASS 342 s.
- Fix 58bc15e07 (tests/gate-construct-layout.sh only; no red commit, the code already follows dm-1 so the new assertion is green on 0a980f101): use_mode asserts no hint flown in (`no_hint`) and steps back with Alt+Escape instead of clicking the hint Step back. All stood-back hint checks kept. ci-check PASS (45 s; a first try with `sleep 1` failed sleep-ratchet, removed).
- Gate with the fix (fresh binary): the use-mode lines, the hint bar (centred, 32 up), the three-pane set and "a window is lost" now pass. Runs of light-s and dark-s together: 1: both PASS; 2: light PASS, dark FAIL; another run light FAIL; so 3x in a row is NOT reached: about 1 run in 3 fails later in the round, a flake of the cell.
- The flake (two shapes, same place, after "a click on the hint Terminal started a terminal flown in" and Alt+Escape): (a) "the notice of a refused give reads ''" (Super+Alt+2 gives startcell, no notice at all; the windows s6-s9 stand in xp-win-*); (b) with a wait added for the stood-back hints, "the hints after the step back ... are: ''" (waits the full time, the set never shows). Probe of hint_set in the failing run: not busy, active, engaged=0, stood_back=0 (`forwards`), so the timed walk set (hints.until, 6 s from the step-back start) is the only source and its set never matched; the glide of the fly-out (900 ms, dm-2) is `busy` first. Not found whether the 6 s timer runs out under load (frames slow warnings in the log) or the set differs; the cell has no wait that fits. I did not weaken anything and kept no probe code.
- Next: the sibling dm-2 lane (demo-fix-a, pull.rs lift_out/fly-out timings) or a brief for the cause of the flake: log hint_set per frame and the walk items in the failing window; compare the same cell on 69e45319e 3x to see whether the flake is old.

## demo-clock-r1

Head **89d6f5b58** on claude/demo-clock-r1 (base 28ba6ac4c, pushed). Take of beats 7,9: media/demo-clock-r1/playbook-beats-7-9.mp4 (34 s), 4 fps sheet of beat 9: media/demo-clock-r1/beat9-4fps-sheet.png, log playbook.log. `--check --beats 7,9` PASS, `--check --beats 1,2,3` PASS, `tests/merge-gate.sh --only ci-check` PASS (52 s). cargo test chora record:: 10, choractl 47, tests/test_playbook.py 65 green.

**dm-26 closed.** Red be30383e9 + aa6076c90 (demo/playbook.py `burn: {recorded, film: true}`, tests/test_playbook.py): the take keeps a thumbnail of every recorded frame from the burn call on (new `Tour.on_frames` hook, called with the frames of a stretch before they are cut or, in `--check`, deleted) and `burn_film_red` reads them: distance of each frame to the last one of the take. Red when the ashes settle before the burn ends (less 0.25 s), when they show less than 1 s between the cube gone and settled, when the picture drops by more than half of the change in one frame, when the closing caption comes before the ashes settle or the take ends less than the 1.5 s fade after it. On 28ba6ac4c (hold off): "the picture is still 2.5 s after the burn starts, the burn runs 7.0 s", "the ashes show 0.0 s", "the picture drops by 13 of 15 in one frame".
Fix 89d6f5b58, one mechanism for every beat: core `record.hold(on)` (crates/chora/src/record.rs, state.rs `scene_clock`): with a hold, `advance_animations` does not move the scene on the wall clock when no recording steps it, and the shader time stays at its last step; the hold belongs to no connection. `choractl record --hold` sends it first; the tour (`Tour.hold_clock`) passes it for every stretch of the playbook take (`Take`: `self.t.hold_clock = True`), so what one stretch starts goes on in the next where it stopped. Live behaviour (no hold) unchanged: unit tests `a_hold_keeps_the_scene_clock_still_between_two_recordings`, `a_hold_takes_a_boolean_and_works_only_for_the_admin`, `a_recording_holds_the_clock_only_when_asked`; docs/api.md Recording. Playbook line: beat 9 stage 6 `{burn: {recorded: 1.0, film: true}}`; the YAML of the stages did not change.
Sheet: fire grows from the edges (about 2 s), the cube burns through to about 5.7 s, ashes drift to 7 s, empty ground, closing caption, fade to black. Not held: plugin clocks (`clock.step` goes back to wall time after 2 s without a step); the burn runs on the core clock, so it does not matter here, a plugin with animations of its own between stretches (the glide of construct) still runs.
The pace line (34 s of a take of two beats, wants 140 to 240 s) stays red for a partial run, as in every partial take. With the clock held b-r3's `fade: 0.3` reading of dm-24 should be rerun (it said the chunk setup between stages ate the fade).

## demo-fix-a-r2

Lane claude/demo-fix-a-r2 from 31979ff1b, head **bad5374b6** (pushed). **Not done**: stopped at the context limit; dm-21 stays
open. No take on media/, no 4 fps sheet, no `ci-check` run (no green take of beat 3 to record).

Root cause of dm-21 (found, fixed in the plugin, not yet seen green in a take):
- The lift of a pulled pane (pull.rs `lift_out`, 700 ms) was a core `Animate` of the pane node. The core drops an animation on
  any update of its node (scene.rs, `animations.remove(id)` in `change_props`), and the wobble of the drag updates the mesh of the
  pane at once. So the pane stood small at the start of the lift, then `lifted()` placed it at the drag: pop, size jump, position jump.
- The XP frame was removed in the frame of the handover (`give_dragged` -> `forget` -> `Remove`).
- The playbook pull teleported the pointer (8 -> 120 -> 260 on the edge output): jumps of 109 and 134 px.

Commits:
- Red 92c7e1df1: `pulled: {window, frame_ms: 300, step_px: 60}` in beat 3 stage 2 of playbook.yaml (the pull reads the pane and the XP
  frame every 0.1 s of the scene, `Take.sample`), plus unit tests `the_frame_of_a_window_pulled_out_fades_before_it_goes` (xp) and
  `the_end_of_a_lift_does_not_place_a_dragged_pane_again` (construct). On 31979ff1b all fail: frame gone 0 ms after the pane shows,
  pane jumps 109 and 134 px, width 90 px.
- Fix bad5374b6: the lift runs in frames of the plugin (`lift_frame`, EaseOut, `lift_path`, test `the_lift_moves_the_pane_frame_by_frame_to_its_place`);
  `lift_end` leaves a dragged pane alone; chora-xp fades the frame of a window given with a drag for 400 ms and removes it on
  `animation.done` (`fading_out`, `frame_left`; EVENTS +`animation.done`); the playbook pull is one smooth drag on the edge output.
- `cargo test -p chora-xp -p chora-construct` green (378 + 347), `cargo clippy --workspace --all-targets -D warnings` green.

Playbook, `--check --beats 1,2,3` on bad5374b6: beat 1 PASS, beat 2 PASS, beat 3 **FAIL** on one line only:
`RED the XP frame is gone 134 ms after the pane shows, expected it to stay or fade for 300 ms`. The pane jumps are gone (steps
at most 41 px per reading, no step back). Open: the readings between chunks do not show the animations in scene time: the pane
is at its place and the frame at opacity 0.06 at the first reading after the handover, so the fade/lift runs faster than the
scene steps in a take (the recording note of demo-fix-b-r1: clients run in real time, about 9 frames/s, the scene steps 1/30 s).
Next: look at the 30 fps frames of a take after this head (the take of 0a980f101 showed the pane small for about 0.3 s, then a jump;
check it is gone), and either drive the fade and the lift from `clock.step` (chora_kit::clock::now in the plugins, `LEAVE_SAFETY`
in xp uses the wall clock) or relax `frame_ms` to what a reading can see; do not drop the jump check (`step_px`).
Scratch: `demo/playbook.py` prints every reading with `PULL_DEBUG=1`.
