# demo-scene (beats 7-8 of design/demo-playbook.md)

## r1

Lane claude/demo-scene-r1, from cb62d4456; head 36fada4f1. Stopped at the context limit: the full gate is red
(below), the final take of the head was not recorded.

Red: 908a20519 (unit test a_spawned_cylinder_grows_out_of_the_cube_without_a_jump; playbook asserts `node: curved`
and the node construct-cube-ambient; red on head in a beats 7,8 run: no ambient node, faces and panes flat, the turn
to the first pane ended in 360 ms). The `cube: {turning: true}` red of 908a20519 cannot pass (the quiet read waits
for the turn): replaced in the fix by `slid: 2.0` (cube.list `turn_ms`, new optional field), red on head too
(head has no `turn_ms`, and the head steps turn in 360 ms).
Fix: 888b406c1 (morph, curved cylinder, ambient, slides), 846c0a4b7 (the wallpaper blurs itself: ambient.frag; the
backdrop blur draws nothing inside the 3D context of the cube), 36fada4f1 (pane text back to 6.4/4 hundredths).

- dm-13: Cylinder of chora-kit has a `bend` (0 the cube, 1 the cylinder); geometry.spawn morphs over 1.6 s, eased in
  and out, despawn back over 1.2 s. Unit test: faces start on the cube, no face moves over 128 px a frame at 60 fps,
  >= 72 frames. Take 2 (846c0a4b7), 30 fps strip at 108.3 s: continuous, no frame jump.
- dm-14: each slot is a part of one round mantle, a face wide, no gap (kit tests: ring closed for bend 0 to 1 and
  5/8/12 slots); faces, fills, panes and mirrors draw through meshes with depth; the back-facing part of a slot folds
  onto its edge. Blurred xp wallpaper behind (take 2: blurred; take 1 showed it sharp).
- dm-15, dm-16: turns of 1 s or more are slides (eased in and out); beat 8 slides to three facts, 2.6 s each, no
  click whip; the panes fade in over 0.7 s. Takes 1 and 2: no static stretch in beats 7-8 (105.5-128.0 s).

Takes: take 1 (888b406c1) and take 2 (846c0a4b7) in media/demo-scene-r1/: 9 beats PASS in take 1; take 2 red in
beat 8 I5 (text 10/6.4 hundredths, fixed in 36fada4f1, beats 7-8 check of 36fada4f1 not rerun after the revert).
Static reds of both takes are outside beats 7-8: 25.3 s (beat 2), 79.2 or 84.3 s (beat 5), 140.0 s (beat 9).

Gate `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` at 36fada4f1: EXIT 1, red in acts-construct (the hint Keys of
a face names / opens the key list, co-42, I2 gap of construct-face-label-glass in 'the key of the step back stands
back'); every step before it PASS (log media/demo-scene-r1/gate-36fada4f1.log). Not triaged: may be my change (the
hint/label of a face) or a flake.

Left:
- Triage acts-construct on 36fada4f1 against cb62d4456 (run `--only acts-construct` on both).
- A hard vertical edge in the blurred wallpaper at about 72 % of the width (take 1 and take 2): an edge of the ambient
  or the blur node, not found.
- Pane text is about 7 px body on the 720p take: bigger text breaks I5 (the flat boxes of the curved text overlap
  between neighbours); needs a closer camera in beat 8 or I5 on the drawn mesh.
- Playbook 1x PASS and the take of the final head; no judge.
