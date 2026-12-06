# demo-merge

## r1

Lane claude/demo-merge-r1 from dc6834319, head **e7e7a85e5** (pushed). Stopped at the context limit (brief
stop 200 k, PM message at 270 k); steps 3 to 5 not started.

Merges (--no-ff, in the order of the brief): bb11f515f (demo-hang-r2), 82f7a7b8b (demo-polish-r4), 36fada4f1
(demo-scene-r1). Conflicts: plugins/chora-construct/src/camera.rs (kept both: `stepped_out` and `FLY_OUT_MS`) and
demo/playbook.py (STEPS, ASSERTS and ASSERT_FUNCS: the union, `slid` and `tiling`); demo/playbook.yaml merged without
a conflict (beats 7-8 from scene-r1). `cargo check --workspace` and `cargo build --workspace` green.

Step 1, acts-construct:
- Red on the merge head (ecba45e5a): 4 blocking cells: I2 "construct-face-label-glass and construct-mode-turn-right
  are 12 apart" in 'the key of the step back stands back', and the acts 'the hint Keys of a face names a key',
  'co-42 ... stays after 3 s' and 'opens the key list by a click' ("no the hint construct-hint-keys").
- Cause: d68c6dc96 "the HUD shows on the cube only, at the edge (dm-1)" (named by its message and diff, not by a
  bisect run; the run on cb62d4456 was not made: its worktree had no build). dm-1 took the hint bar and the resting
  chip off every flat look and moved the face label to 8 over the capsule of the hints.
- Acts: the three hint acts and their Escape acts now read "no hint Keys over a face, pointer low or after 5 s"
  (67aa1c923; the key list of a face stays covered by the F1 act).
- I2: measured on the live act (label y 688-720, capsule y 728, hint hit boxes y 732, 4 inside the capsule: 8 to the
  capsule and 12 to the hit boxes). Fix e7e7a85e5: hint items 24 high, 8 inside the capsule (16 to the label), unit
  test `a_hint_stands_a_whole_unit_inside_the_capsule...`. The known red (step-in and turn chips 9 apart) stays.
- Result: `tests/merge-gate.sh --only acts-construct` on e7e7a85e5: PASS (1269 s). Once, not 3/3.

Step 2, border fade: red 04f535aeb (beat 4 asserts `tiling: {fade: 0.3}`: the focus border is still on its way
0.3 s after the reload; red on the head, the colour was final at once), fix 86bfba08c (`Dress.fade_from`: after a
config reload or a theme change the borders and the glow start in the old colours and animate over 600 ms, not with
animations off; unit test `new_colours_fade_in_over_300_ms_from_the_old_ones`). Playbook beats 3,4 check: 2 PASS
(border #ee9918 at 0.3 s, #f59e0b at the end). Note: the scene runs only while a chunk records, so the watch reads the
border after a 0.3 s chunk and after a 1 s chunk.

Left (not done):
- Step 3: hard vertical edge at ~72 % width in the blurred wallpaper (ambient.frag / blur_place in
  cube/shape.rs; not located, needs a frame of beat 8 per try); pane body text ~7 px (size is a hundredth of the slot
  width; a nearer camera for the cylinder is the plan: `centre()` in cube.rs uses `stand * far`, `focal = far / STAND`
  must stay).
- Step 4: take of the final head, playbook 1x PASS, 4 fps sheet (beat 4 stage wait was cut from 1.6 to 0.4 s).
- Step 5: full gate (only acts-construct was run on the head; ci-check passed on the merge).
- acts-construct 3/3 and the run on cb62d4456.
- No judge round.

## r2

Lane claude/demo-merge-r2 from e7e7a85e5, head **0a980f101** (pushed; the gate cells ran on 24e60df94, the last
commit changes a docstring only). Beats 7-8 edge and text closed; the full playbook is not 1x PASS (see below).

Step 1, wallpaper edge (dm-14):
- Red c585bf285: capture asserts `smooth` (rows 0.2 and 0.28, x 5 to 98 %, at most 4 luma over 3 px) on `cylinder` and
  `panes`; red on the head with a hard edge at x 915, 8 luma over 3 px (live take, beats 7,8).
- Cause (found live: `geometry.spawn blur 2` and an ambient shader that wrote uv gave the same step, blur 0 none): the
  shader node of the wallpaper had no mesh, the core drew it in pieces and the uv jumped at 72 % of the width. The place of
  the node was right (rect -152..1431 px, covers the view). Fix fe2cf534a: a flat mesh of one cell, as `blur_node` has
  (unit tests `the_wallpaper_is_one_cell...`, `the_wallpaper_covers_the_view...`). Beats 7,8 PASS after.
- The commits c585bf285 and fe2cf534a name dm-17 by mistake: the finding is dm-14 (history not rewritten).

Step 2, pane text (dm-16): red 4993cdc4e and 0d41a3a3e (capture `xheight`: x-height of the last text line in the
panel at least 14 px on first-pane, second-pane, third-pane; the head reads 9, 9, 9). Fix 24e60df94: body 6.8, title 7.2
and edge 8 hundredths of the slot width (were 4.0, 6.4, 6; the camera is unchanged), facts shortened (titles at most
18 characters, texts 75). The x-height reads 19, 18, 17 px. First try (edge 6) was red on I5 (two text boxes overlap by
2.6 px at the far pane); edge 8 closes it.

Step 3, take and gates:
- Full take of 24e60df94 (media/demo-merge-r2/playbook.mp4, 152 s, sheets sheet-01..03.jpg at 4 fps, beats78.jpg): NOT
  PASS, 7 PASS 3 FAIL: beat 4 "border had changed its colours at once" (the border fade of r1 was PASS in a beats 3,4
  run, red in the full take), beat 9 "the helper got no answer", and the video check "fade: 100.53 s: the picture jumps by
  40 in one frame after the switch to dark mode" (beat 6). Beats 7 and 8 are PASS; none of the three reds is in the diff
  of this lane, not looked into. Log: media/demo-merge-r2/playbook.log.
- `tests/merge-gate.sh --only ci-check,acts-construct` on 24e60df94: ci-check PASS 86 s, acts-construct PASS 970 s.
- Not done: playbook 1x PASS; the full gate (the PM's train); a judge round.

## r3

Lane claude/demo-merge-r3, head **9d6e51146** (pushed to claude/demo-merge-r3 only; NOT on the session branch). **Not done**: full take red on beat 9 and the
take-level lines; the full gate was not run (context limit).

Merges: dc6834319 (already an ancestor), 89d6f5b58 (clock-r1), f60132b92 (b-r3, conflict in demo/playbook.py STEPS/ASSERTS: union), bad5374b6 (a-r2, same
lists and ASSERT_FUNCS: union). Merge fixes 766f98d5b: the test `Take` has `seen`; the stop wait of beat 2 is 0.5 s again (a-r2 carried 1.5 s, the r3 take
test wants at most 0.6 s; the notice is awaited in the call step). Unit tests of chora-tiling, chora-construct, choractl, chora-xp green.

Playbook with the held clock, `--check --beats 3,4` red on two lines, both fixed at the cause:
- beat 4 `gaps and borders had changed at once`: not the clock. A reload cleared the sent state and ran with `still`, so the clips jumped and nothing faded; and
  `watch_reshape` polled six seconds on the wall clock before the cue of the reload ever ran (the cue runs in the first chunk). Red 65b9fc965 + 042efe79e,
  fix 2d258f087 (chora-tiling: reload keeps `sent`, animates; the focus ring and the glow carry their opacity in the recolor animation so no later update ends it),
  a8b935459 (playbook records the reload in 0.1 s chunks until it moves).
- beat 3 `XP frame is gone 267 ms after the pane shows`: the frame fade (core animation, 400 ms) is read 130 ms after it began. Red 350820c75, fix 9d6e51146
  (LEAVE_MS 500). Beat 3 was green once before that change, so the line was phase dependent.
`--check --beats 3,4`: 2 PASS. dm-21 and dm-24 closed in findings/demo.md.

Full take (`demo/playbook.py`, 9 beats): beats 1 to 8 PASS, **beat 9 FAIL**: `the picture is still 6.3 s after the burn starts, the burn runs 7.0 s: the cube
vanishes before it is burnt`. Take lines: `static 168.2 to 172.5 s: nothing moves for 4.3 s and no caption shows`, `fade 117.33 s: the picture jumps by 173 in one frame after
the switch` (twice). No video is made from a red run, so no mp4 and no sheet; log: media/demo-merge-r3/playbook.log. Not looked at (out of context): whether the
beat 9 line is the burn film check of clock-r1 reading a shorter picture in a full take (clock-r1 was green on `--beats 7,9`), and the 117 s switch is beat 5/6.
Gate: not run. Flakes seen: none. Next lane: beat 9 film line and the two pace lines on 9d6e51146, then the full gate.

## r4

Lane claude/demo-merge-r4, head **c541d4976** (pushed to claude/demo-merge-r4 only; NOT on the session branch). **Not done**: full take 9 beats PASS, but two take lines
are red (fade at 117.37 s, pop in beat 4 at 54.4 s); full gate red on `matrix` (cell drag of gate-start-tap.sh), not a listed flake.

Beat 9 and static, fixed at the cause (commits on 9d6e51146):
- Beat 9 `the picture is still 6.3 s ...`: not the full take vs `--beats 7,9`; both read the same film (diff to the settled frame 0.35 at 6.0 s, 0.02 at 6.5 s), the
  7,9 take was only a little slower to fade. The fire shader ran out of things to show at 0.86 of the burn: the last part of a pane lit at 0.72, was gone at 0.88, the
  ash faded from 0.82 and is dark grey on the dark space. Red 69ee44497 + fix df6d01a7f (ash fades from 0.9), red 59223e17d + fix 78c670164 (lights spread 0.8,
  heat to 1.0), tuned in c541d4976 (spread 0.74: the film wants 1.0 s of ash between the cube gone and settled; test `the_last_of_a_pane_burns_away_at_the_end_of_the_burn`).
  Full take after: `the ashes show 0.9 s ... wants 1.0 s` (spread 0.8), then beat 9 PASS (spread 0.74).
- Static `168.2 to 172.5 s`: the freeze begins when the burn ends (call + 7.0 s), the stages add 1.0 s of lead and settle each, the closing line came at call + 11.1 s.
  Waits kept (test `the_stages_of_beat_9_record_the_burn_to_its_end` still holds: 8.0 s after the call); stage 5 waits 6.0 s and the pre-wait of stage 6 is 0.5 s: the closing
  comes at about call + 10.1 s. No static line in the take of c541d4976 (c541d4976, playbook.yaml).
Fade (dm-27), partly fixed, **still red in the full take**: `fade: 117.37 s: the picture jumps by 165 in one frame after the switch` and `the switch changes the picture
for 0.07 s`. Found and fixed: (a) the construct fade of the sky began on the clock before the recording (a recording starts ~0.5 s after the setting), so the first frame
was half-way (beat 6 alone: jump 83); the setting is now a cue of the chunk (`choractl set --quiet` saves, the cue `events.emit setting.changed` applies it with the
stepped clock; test a_quiet_set..., test_a_setting_is_a_cue_of_the_recording_dm_27; feat a5dc6466b, fix 8f2cbfd5e), and the plugin fade starts again when the clock changes
between recording and monotonic time (red 132aa880b, fix ef695c575). Beat 6 alone and `--beats 3,4,5,6` have no fade line. In the full take the first frame is still fully
dark (frames 117.30 light, 117.37 black, HUD pill LISTENING visible). Not found: the full take has the helper/HUD host and mc running; the plugin's handler of the theme
change probably blocks long (name_theme answers late), see construct `system_changed`. Next: log timing of `settings_changed` in a full take; what else makes the first frame black.
Pop (`pop: beat 4, 54.40 s ... 54`) showed in `--beats 3,4,5,6` (23.63 s) and the full take of c541d4976, not in the take of 8f2cbfd5e; phase dependent (dm-23 area), not touched.
Single-commit pair (the clippy hook refuses a commit that does not compile): a5dc6466b has test and feature together.

Full gate `tests/merge-gate.sh --jobs 2` (detached) on c541d4976: red-first, identity, ratchets, gate-lib, selftests, ci-check, build, test, clippy, 2d-guard,
package-*, pull (528 s), leak (483 s), pre-commit, docs PASS; **matrix FAIL** (419 s; again alone, 401 s, same): `choractl: the node "s1" shows no point [100, 60]` then
`FAIL: inject [{"pointer_move": {"node": "s1", "point": [100, 60]}}]`, after `cell tap pass`, `cell cube pass` = the cell **drag** of tests/gate-start-tap.sh line 127
(`cell_drag` injects onto the new foot before it shows the point; the cell `give` got the wait in 176938d17, `drag` did not). Reproduced twice: a test race, not caused by
these changes (no code of chora-tiling or the core touched), not on the flake list. Other steps after matrix were not reported (gate stopped). Wall about 41 min to the fail.
Not pushed to the session branch. Media: media/demo-merge-r4/ (playbook.mp4 of c541d4976 with the two red take lines, 4 fps sheet, log).
Next lane: the fade first frame in a full take; a wait in `cell_drag` (gate-start-tap.sh) like `give`; then the full gate.

## r5

Lane claude/demo-merge-r5, head **932e1052d** (pushed to claude/demo-merge-r5 only; NOT on the session branch). Base c541d4976. Full gate **not run** (the PM runs it in a fresh gate session). Full take: **9 beats PASS, no take line red** (no pop, flash, fade, static, pace or dissolve line).

Commits (red first, each pair):
- c36443f6a test(matrix): `cell_drag` waits with `until_ok` until the foot shows [100, 60], as `cell_give`. Gate `tests/merge-gate.sh --jobs 2 --only matrix,ci-check --base c541d4976` on c36443f6a: run 1 ci-check PASS 127 s, matrix PASS 386 s; run 2 ci-check PASS 31 s, matrix PASS 348 s (`cell drag pass`; media/demo-merge-r5/gate-matrix-run2.log). Not rerun on the later commits (they touch chora-kit clock and chora-tiling, not the matrix script).
- dm-27 (fade, 117.37 s): timed in a full take with temporary logs (not committed): `settings_changed` of the construct is quick (225 ms from enter to the first frame), the fade starts at the first stepped frame (0 ms, then 33 ms, 67 ms, 100 ms). Then `choractl record` waited 3083 ms for the **assistant** (HUD host) to answer its `clock.step` of frame 3 (885 ms again at frame 4; it loads its look after the theme change), the construct was stepped after it. The stepped clock of a plugin ends 2 s after its last step (`STALE`), so the clock of the construct ran on the wall clock, the fade restarted and finished in 1 s with no frame drawn, and the next recorded frame was fully dark. Beat 6 alone has no slow HUD host, hence green. Red 566c28a3c (a clock must stand through a 4 s frame), fix b84b0fba7 (`STALE` 10 s; test of the dead recording now 11 s).
- Beat 4 pop (54.40 s, 54 in one frame): frames at 54.3 s show the new window tile as a bare lilac tile and a grey tile beside it for one frame, then the editor. Cause: the wait of 300 ms (`HOLD`) of tiling for the commit of a new size ran on the wall clock while a take shows a frame each 150 ms or more and the foot client commits in real time under that load; the tile was let go after two frames, uncommitted. Red 2f2771c3f (a held window waits on the clock of the take), fix 932e1052d (chora-tiling exports `clock.step`, the hold and its wake use `chora_kit::clock::now()`; no change without a recording). The method list test of tiling got `clock.step`. Not shown by a smaller take here: this one is verified by the full take only (the pop was phase dependent).
- Unit tests: chora-kit clock (4), chora-tiling (253 + others) green.

Capture per claim: media/demo-merge-r5/playbook.mp4 (176.6 s, full take of 932e1052d), sheet-4fps.png (4 fps contact sheet, 12 columns), playbook.log (`playbook: 9 PASS, 0 FAIL, 0 PENDING, 39 stage known`, no `RED` line). Baseline of the same code before the fixes (this lane, same take): `RED pop: beat 4, 54.40 s ... 54`, `RED pop: 54.43 s ... 53`, `RED fade: 117.37 s ... 165`, `RED fade: 117.3 s ... 0.07 s` (as r4).
Open: tiling now exports `clock.step` (new method; docs and other gates that list methods were not run); the 10 s `STALE` means a killed recording holds the clocks of plugins for 10 s instead of 2 s. Gate: run in a fresh session (selfcheck 12-06).

## gate-r1
Head 932e1052d (171 ahead, 0 behind `claude/autonomous-dev-session-3w-i33pg7`). Step 0: `cargo check --workspace` and `cargo build --workspace` green. The checkout was shallow (R18), so I ran `git fetch --unshallow` and refreshed the origin ref before the gate.
- Full gate (`--jobs 2 --push`): every cell PASS except `layout-light-s` (359 s). Docs, package-lists, package-deps and ci-check (the clock.step cells) are green.
- Rerun `--only layout-light-s,ci-check`: ci-check PASS, `layout-light-s` FAIL again with identical lines, so it is not a flake.
  - `FAIL: light-1280x720: the notice of a refused give reads ''`
  - `FAIL: the layout audit of the construct HUD has findings`
- Source: tests/gate-construct-layout.sh:407-410. After `key Super+Alt+2` the notice "XP did not take the window: it is not running." never appears. Everything before it in the cell is ok.
- Not docs or method-list, so no fix here: handed back with the cell and log.
- Sha pushed: none. The session branch on origin is unchanged.
