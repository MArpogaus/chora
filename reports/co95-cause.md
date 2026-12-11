# co95-cause: the stood-back cube follows the view axis during the flight and snaps back in one frame (product; read-only)

Command: `BIN=target/debug python3 demo/playbook.py --beats 1,2,3,4,5` on dev fecb3276f. No commit to chora.

## Red (this run, `playbook: 5 PASS, 3 FAIL`)
```
RED flight: tiling.in: 67.57 s: the picture jumps by 39 in one frame after the switch
RED flight: tiling.in: 67.60 s: the picture jumps by 41 in one frame after the switch
RED flight: tiling.out: 98.10 s: the picture jumps by 32 in one frame after the switch
```
Frames are 0-based frames of playbook.mp4 (30 fps). YDIF per frame: in `2024:3.6 2025:6.8 2026:14.7 2027:36.0 2028:38.3 2029:4.5`; out `2941:5.0 2942:4.8 2943:32.0 2944:22.1 2945:8.6`.

## Cause: PRODUCT, `Host::aim` runs on the flying camera
What changes in the frames: only the xp cube. 2024..2026 it stays in the middle of the picture and grows; 2027 it covers about two thirds of the picture at an angle (36); 2028 it is gone, the far panes are alone (38). Fly-out: 2942 a sliver of it at the left edge; 2943 it stands in the middle, higher than the picture (32); 2944 it is back at a third of the width. The panes, the bar and the caption move evenly in all of these frames.

Where it is set:
- `cube_faces` calls `host.aim(&lens, &pose)` in every frame with the pose of the camera now (plugins/chora-construct/src/cube/construct.rs:306).
- `aim` (plugins/chora-construct/src/cube.rs:663-675) sets `shift` to 0, then, while the cube stands back (`stand > 0`), `centre_on_axis` (:679-698) moves the cube sideways until its corners on the screen are centred on the view axis, at most one face width. `centre()` (:607-614) adds that shift.
- `outline` is none as soon as one corner is behind the eye (`corners`, :618-626). Then the loop of `centre_on_axis` breaks and the shift stays at the 0 that `aim` set.

So the cube is made to stay in front of a camera that flies away from it, and when the camera passes its first corner it drops back to its place in one frame.

Measured (scratch log of pose and `Host::round()` per frame, same take, reverted): cube centre x, depth 3136, reach 640, focal 832; flight (0, 0) to (7358, 10694).
```
fly-in   t ms    0     33    67    100   133    167
centre x         88.7  115.8 284.4 652.5 1120.9 0.0      camera to centre at 133 ms: 1622, at 167 ms: 1859
fly-out  t ms    700   733    767   800   833   867
centre x         0.0   1072.7 703.6 385.7 185.6 101.7
```
The 1121 px back in one frame is frame 2028; the frame before, the cube pushed into the way of the camera, is 2027; the 1073 px in one frame is 2943. The times are fixed because the shift depends on the pose only.

Why the camera design of beat0-take changed nothing: `detour` measures against the centre at the start (88.7, 3136). The straight way passes it at 1705, more than the radius focal + reach = 1472, so `via` is none in the take in both directions (logged). The cube then moves 1032 px towards the way and the camera passes its centre at 859, inside the reach of its corners (905). A wider detour factor does not change a `via` that is none.

## Checked and ruled out
- Pane content, resize, new buffer, scale: the panes and the tiling view change by 1 to 5 a frame around the jumps; the `snap` of a manager pane moves nothing (camera.rs:625-631).
- Focus or z-order: `focus::give` is not sent for a manager pane (camera.rs:551-555); no node is moved at these frames.
- Face or pane visibility: `back_faces` (frame.rs:253-270) hides nothing here; the cube is not hidden in 2028, it is out of the picture after the shift.
- The metric: `fade_red` reads the plain YDIF and is right; the cube does jump in the picture.
- Clock and frames: all 21 and 28 frames are in the take (as beat0-cause).
- Not explained: beat0-take reports the same numbers with `share` off. `share` changes the poses of the first frames, so the numbers should differ a little; I did not repeat that take.

## Design (construct.rs, 6 lines; measured in a scratch take, not committed)
During a flight into or out of a pane and while the camera is in a pane, aim the cube from where the person stood, not from the flying camera:
```rust
// cube_faces, in place of host.aim(&lens, &pose)
let stood = match (&self.glide, &self.flown) {
    (Some(g), _) if g.zoom.is_some() => g.into.as_ref().map_or(g.to, |f| f.back),
    (_, Some(f)) => f.back,
    _ => pose,
};
host.aim(&lens, &stood);
```
The cube then stands still at (88.7, 3136) through both flights and lands with no step, since the fly-out ends at the same pose. Walks, turns and `camera.glide` keep the aim as it is (`zoom` is none).

Scratch take with this change (`--beats 1,2,3,4`, same marks): no RED flight. YDIF in `67.53:20.7 67.57:18.4 67.60:16.6`, out `97.57:27.4 (the zoom at the start, unchanged) .. 98.10:15.9 98.13:14.7`. The largest step is 27.4, under the limit of 30 by 2.6; the limit stays.

Red check (unit, tests_construct/reach_tests.rs, own commit first): `the_cube_stands_still_while_the_camera_flies_to_a_pane`: cube stood back, `a_pane_behind_the_cube`, clock stepped by 33.3 ms, `fly_in_for(0, 700.0)` then `fly_out`; in every frame `construct.cube.round().0` is within 1 px of its value before the flight. Red today from frame 1 of the fly-in (27 px, then 169, 368, 468, then 1121 back). The take check `flight` stays as it is. The geometry of the take (pane 13 focal lengths away, right of the cube) may need a pane further out than the helper's, so that `via` is none as in the take.

## Open
- The same snap exists outside a flight: a walk or turn past a corner of the stood-back cube drops the shift to 0 in one frame (cube.rs:664, :686). Not in the take; a finding of its own if the owner wants it (no id given here).
- The fly-out start is at 27.4 of 30: close. `FLY_OUT_MS` is the lever if a later take goes over.
- `--beats 1,2,3,4` alone prints `RED pace` (100 s of 140); that is the short run, not a finding.
- Evidence (container only): /tmp/claude-0/s/699484504835/scratchpad/{take.log,take2.log,take3.log,glide-red.log,glide.log,ydif.txt,ydif3.txt,f/in.png,f/out.png}.
