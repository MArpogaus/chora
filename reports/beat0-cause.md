# beat0-cause: the first frames are NOT missing; three product causes, no harness cause (read-only)

Command: `BIN=target/debug python3 demo/playbook.py --beats 1,2,3,4,5` on dev 93652763c. No commit to chora.

## Red (this run, `playbook: 4 PASS, 7 FAIL`)
```
RED pop: beat 3, 24.70 s: the picture changes by 57 in one frame, a pop
RED pop: beat 5, 128.20 s: the picture changes by 60 in one frame, a pop      (130.27 s in the full take)
RED flight: tiling.in: 67.47 s: jumps by 37 / 67.50 s: jumps by 40
RED flight: tiling.out: 97.47 s: jumps by 38 / 97.50 s: jumps by 40
```
Also red, not in the brief: beat 5 stage 6 `RED I5: 'Control Panel' (xp-item-10) overlaps 'Accessories'` (3 lines, xp start menu).
Frame numbers below are 0-based frames of playbook.mp4 (30 fps); steps are YDIF of `frame_steps`.

## Answer to the PM question
No. Neither the flight nor the two pops is the take clock. Every frame of every motion is in the take. The three red groups are three causes in the product; no fix clears more than its own group.

## The hypothesis of beat0-flight-r2 ("the first ~0.4 s of the glide is not recorded") is wrong
- Clock, read: `choractl record` steps the clocks before the first cue (crates/choractl/src/record.rs:138), a cue of frame N runs before the step of frame N (:140-145), `glide_to` takes `start: clock::now()` on the held clock (plugins/chora-construct/src/camera.rs:150), `clock.step` draws one frame (plugin.rs:62-66). The first recorded frame after the call is k = 1/21 of a 700 ms glide.
- Frames, measured: mark tiling.in = frame 2019, the act leads 0.2 s (demo/playbook.py:1604 `lead=0.2`, 6 frames), the call is cue frame 6 = take frame 2024. The picture changes in 2024..2044 = 21 frames = 700 ms. Fly-out: mark 2917, key at 2922, change in 2922..2949 = 28 frames (900 ms). Nothing is lost. The "5 still frames" are the lead; the "glide in ~8 frames" is the fast part of the ease-out, the tail to 2044 steps by 2 to 4.

## Cause 1: flight tiling.in and tiling.out (4 lines, co-95): PRODUCT, the path and the easing of the flight
Steps: in `2024:34.5 2025:36.7 2026:4.8 2027:10.3 .. 2044:0.8`; out `2922:9.3 2923:25.0 2924:37.7 2925:40.4 2926:33.4 .. 2939:2.3 2940:40.8 2941:27.5 .. 2949:1.1`.
- a. The flight is a straight lerp of the pose between the stood-back pose in front of the cube and the pane (camera.rs:475-481, `back = self.target()` :441). That line passes the corner of the xp cube: frame 2024 (in) and frame 2940 (out) show the cube filling the picture at an angle, one frame each; 2023 is the stood-back view, 2025 has no cube.
- b. The fly-in is an ease-out (`glide_to` sets `smooth: false`, camera.rs:143-155; `ease` :52-54): its first frame moves 13.6 % of the path, the second 12.3 %. On this long path that is the cube pass of 2024/2025.
- c. The fly-out is smooth, but the pose is linear in distance and the picture is 1/distance: the path is about 7 focal lengths, so the full-screen pane is at 85 % after 2.6 % of the path (frames 2923..2926, steps 25 to 40).
- The check hides a line: `fade_red` prints the first two jumps only (`[:2]`, playbook.py:1883). Frame 2940 (98.00 s, 40.8) is a third jump on tiling.out; it shows once the first two are gone.

Design (camera.rs, about 25 lines; clears the 4 flight lines and the hidden 98.00 s):
```
struct Glide { .., zoom: Option<(f64, bool)>, via: Option<[f64; 2]> }   // set by fly_in_for and fly_out only
// rho = (focal + |to - from|) / focal; the picture of the pane then scales by the same factor in each frame
fn share(&self, k: f64) -> f64 {
    let e = ease_in_out(k);
    match self.zoom {
        Some((rho, true)) => 1.0 - (rho.powf(1.0 - e) - 1.0) / (rho - 1.0),   // fly-in
        Some((rho, false)) => (rho.powf(e) - 1.0) / (rho - 1.0),              // fly-out
        None if self.smooth => e,
        None => ease(k),
    }
}
// via: when the segment from..to comes closer to the cube centre c than r = shape.reach() + focal,
// via = c + unit(nearest point of the segment - c) * 2 r; x and z follow the quadratic Bezier from, via, to; yaw lerps as now
```
`glide_to` without a pane (walk, home) keeps `ease`. Not measured: whether 700 ms then stays under 30 a frame; the take check decides, `ms` of the step is the second lever, the limit stays.
Red check (unit, chora-construct, clock stepped by 33.3 ms): `a_flight_between_the_stood_back_cube_and_a_pane_is_even`: cube open and stood back, a manager pane right of it, `fly_in_for(i, 700.0)`, then `fly_out`; in every frame (1) the camera is at least `reach` from the cube centre, (2) focal/distance to the pane changes by at most a factor 1.25 from the frame before. Red today on frame 1 of the fly-in (both) and on frames 2 to 5 of the fly-out (2). The take check `flight` stays as it is.

## Cause 2: pop beat 3, 24.70 s (frame 741, step 52.9 to 57): PRODUCT, `cube.open` has no transition
Frames 738..740: the space with the mc pane and the question card, the pointer on Yes. Frame 741: the xp desktop over the whole screen. The click and the frames after it are one stretch of the recording, so nothing was cut. `open_cube` (plugins/chora-construct/src/cube/construct.rs:34-86) creates the cube ahead of the camera in use mode (`host`, :90 "in use mode", reach = focal + shape.reach()) and draws it with one `frame()` (:85); there is no glide and no fade.
Design (construct.rs, about 12 lines): create `CUBE` with `opacity: 0.0` and animate it to 1 in the core over `OPEN_MS = 400` (the core steps it with `record.step`, as the lamp of xp), and start the camera `shape.reach()` further back with a smooth glide to the use pose over `FLY_OUT_MS`. Red check (unit, cube/tests_construct): `opening_a_cube_is_a_motion`: after `open_cube` the commands hold `CUBE` at opacity 0 with an animation to 1 of at least 300 ms, and `construct.glide` is some. Take check: `pop` beat 3 unchanged. Clears: the beat 3 pop only.

## Cause 3: pop beat 5, 128.20 s (frame 3846, step 60.1): PRODUCT, a new window of xp shows whole in one frame
Frame 3843: the start menu closes (13.5). Frames 3844/3845: desktop and terminal. Frame 3846: Notepad, frame and content, at full size. chora-xp has no clock and one animation only, the lamp of minimise (plugins/chora-xp/src/wm/effects.rs:113-126); a mapped window gets none (wm/lifecycle.rs:447 `mapped`).
Design (chora-xp, about 10 lines): the frame group of a newly mapped window starts at `opacity: 0.0` and animates to 1 over `self.slow(OPEN_TIME)` with `OPEN_TIME = 200 ms` (core animation, stepped by the recording; 60 over 6 frames is about 10 a frame). Red check (unit, chora-xp wm tests): `a_new_window_fades_in`: the commands of the first map of a window hold its group at opacity 0 and an animation to 1 of `OPEN_TIME`. Take check: `pop` beat 5 unchanged. Clears: the beat 5 pop only.
Owner question: the real XP opens a window without a fade; this adds 200 ms that the replica did not have. Without it the line stays red (the limit is not to be lowered).

## Which fix clears what
| fix | lines |
|---|---|
| 1 flight path and easing (construct camera) | flight tiling.in x2, tiling.out x2, and the hidden third jump at 98.00 s |
| 2 cube.open transition (construct cube) | pop beat 3 |
| 3 window fade-in (xp) | pop beat 5 |
No harness change is needed for any of them.

## Open
- Design 1 is not measured; a build lane needs one take (30 min) after the unit check is green.
- A real risk next to this, not a cause of these lines: `chora_kit::clock::STALE` is 10 s (crates/chora-kit/src/clock.rs:35). A step of the playbook that starts an animation between two stretches more than 10 s after the last step would run on the wall clock and be lost. None of the red lines is that case (all three start inside a stretch).
- Evidence (container only): /tmp/claude-0/s/589522190554/scratchpad/{take.mp4,ydif.txt,in.png,out1.png,out2.png,pop3.png,pop5.png,red.log}.
