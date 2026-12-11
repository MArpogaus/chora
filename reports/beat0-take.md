# beat0-take: pops green, flight still red (3 lines); the jumps do not depend on the camera path

Command: `BIN=target/debug python3 demo/playbook.py --beats 1,2,3,4,5` (the brief's `--beats 3,4,5` breaks: beat 3 needs the mc pane that beats 1 and 2 leave, `RED act 1 ... mc is not shown`, `beat 3: BROKE`; the cause lane ran 1..5 too).

## Red on base 93652763c (this lane, same as the cause report)
```
RED pop: beat 3, 24.67 s: 200 / 24.70 s: 145 ; beat 5, 128.20 s: 60
RED flight: tiling.in 67.47 s 37, 67.50 s 40 ; tiling.out 97.47 s 38, 97.50 s 40
```
## Green after the fixes (last take, green3.log)
```
no RED pop (beat 3 and beat 5)         -- co-96, xp-65
RED flight: tiling.in: 67.57 s: 39 / 67.60 s: 41 / tiling.out: 98.10 s: 32      -- OPEN
playbook: 5 PASS, 3 FAIL   (3 FAIL = the 3 flight lines; beat 5 stage 6 I5 xp-66 did not show in this take)
```
## What landed: dev fecb3276f (gate green, 3173 s; branch claude/beat0-take)
- co-95 unit check `a_flight_between_the_stood_back_cube_and_a_pane_is_even` (red, own commit), then camera.rs: `share` (zoom, constant factor of the pane per frame), `detour` (via point, Bezier, clear of the cube corners: 0.75 radius, check 1.5 reach), `Host::round`. Unit check green. `fade_red` prints every jump (test red, then fix).
- co-96 unit check `opening_a_cube_is_a_motion` (red) then construct.rs: cube group created clear, camera starts `reach` further back and glides to the use pose in FLY_OUT_MS. FINDING (changed check, commit names co-96): the designed core animation `Animate opacity 0 to 1` on CUBE never runs: `Host::faces` updates the CUBE node (its place) in every frame and an update ends a core animation where it is, so the cube stayed clear (take: static reds, Notepad capture red 0.0000, beat 5 showed mc instead of xp). The opacity is now set in those per-frame updates (`Host::opening`, 400 ms ease-out); the check reads the opacities of the frames.
- xp-65: `POP_ALLOWED = {"notepad.open": 0.1}`, mark on the `menu` step `Start the Notepad`, `pop_red(allowed=...)` with half a frame slack; test: 60 at the mark passes, 0.2 s later red, none without the mark. chora-xp unchanged (no fade-in).

## Open: flight lines (co-95 NOT closed)
Evidence that the 3 flight jumps are not the camera path: the steps are the same to the digit with design 1 off, on, and with the wider detour (tiling.in 36/38 at 67.57/67.60, tiling.out 32 at 98.10; frames 3 to 4 after the start of the flight and one frame 0.1 s before its end), while the path, the easing and the cube clearance changed. So the cause report's cause 1 (path and easing) was not the jump: something in the picture steps at a fixed time of the flight, not with the camera. Next lane: take frames 67.53..67.63 and 98.07..98.13 (video at /tmp/claude-0/playbook/playbook.mp4 in the container only) and read what changes: tiling windows mapping/tile-in of the pane, the cube group hiding (`visible` of the cube when the camera is in a pane), or the face outputs painting. The step `ms` lever (700) was not tried: it would not move a fixed-time event.
Also: a headless process or two of earlier takes can stay (pgrep before ending).

Closed by this lane: co-96 (pop beat 3 green in the take), xp-65 (pop beat 5 green, allowed 0.1 s). Not closed: co-95 (flight).
