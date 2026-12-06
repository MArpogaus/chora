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
