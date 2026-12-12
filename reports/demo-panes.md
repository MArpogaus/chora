# demo-panes: lane report (PARTIAL, not landed)

Lane branch: claude/demo-panes (ea5364243 red check, 556812a85 fix). Base d3efbc778.

## Command
`BIN=target/debug python3 demo/playbook.py` (full take, ~15 min with the per-frame probe).

## Step 1: red check (ea5364243)
`choractl record --watch SELECTOR --trace FILE` (an `id:PREFIX*` selector matches by prefix) reads
panes and label pills of the scene after every frame; `playbook.pane_red` (part of the `pop` check)
reads them in beats 3 and 7: a pane box may not go, come or move by more than 120 px between two
frames; a label pill may not show with no pane box. The lift of a pane the person picks up is allowed
(`pane.pickup`, 0.6 s from the press). Unit test in tests/test_playbook.py.

Red on the base (take-red2, 9 PASS / 29 RED lines before the mirror and source nodes were left out):
- beat 3, 24.70 s: construct-manager-mc moves by 129 px in one frame
- beat 3, 30.63 s: construct-pane-s5 appears in one frame (foot)
- beat 3, 34.47 s: construct-manager-mc moves by 168 px; construct-pane-s6 appears (dj3b-2 first)
- beat 3, 40.37 s: construct-pane-s6 moves by 198 px (the drop, dj3b-2 second)
- beat 3, 59.20 s: construct-manager-mc moves by 165 px; construct-pane-s1 appears
- beat 7, 153.47 s: construct-manager-mc moves by 176 px, construct-pane-s6 by 191 px (dj3b-1 cylinder)

## Step 2: fix (556812a85), plugins/chora-construct
- panes.rs: `pane_nodes` creates the pane and its mirror at opacity 0 and fades both in over
  `SETTLE_MS` (250 ms); `settled()` turns the placed commands into `Animate` with EaseInOut.
- cube/aside.rs: `relay` uses `settled()`, so make_room / make_rooms / spawn / drop / cylinder
  re-lays tween.
- demo/playbook.yaml: a 0.4 s wait after the mouse drag (act 10 read rects before the tween ended).
- Not done: fade-out of a removed pane (no red line asks for it; remove is still one frame).
- dj3b-8, dj3b-16 left (other code).

## Green after (full take, take-full1)
Gone: 30.63, 34.47 (mc and pane), 40.37, 59.20, 153.47 (beat 7). cargo test -p chora-construct 390 passed.
Still red:
1. beat 3, 24.70 s: construct-manager-mc moves by 129 px in one frame. Also on the base, not a
   dj3b row. mc jumps to [438,247,403,227] on the frame of the key Alt+Escape (fly out of the flown
   mc), grows back to [374,210,532,300] by 25.5 s, the real move away is at 26.5 s. mc group opacity
   is 0.971 there. Not tweenable by `settled`: the path is not `relay`. Suspects: the first frame of
   `fly_out` (camera.rs:824 glide from `self.pose`, `unsnap`, `regrab`, `frame`) or a lift of the
   manager pane. Needs a debug take (beats 1-3 only take ~5 min: `--beats 1,2,3`).
2. `static: 71.0 to 97.8 s nothing moves for 26.8 s` in this one take (beat 4/5 video check, the
   known take flake class): not rerun, report only.
Result: 8 PASS, 3 FAIL (two RED lines + pace none), so the brief is NOT done: nothing landed.

## Open
- Find and fix the 24.70 s jump, then full take twice (static flake), then `LAND_JOBS=4 tools/land.sh`.
- findings/demo.md rows dj3b-1, dj3b-2 not closed (take green only apart from 24.70 s).
- The new probe makes the take slower (scene.query of all nodes per frame, 10 fps to 2.5 fps in
  the busy stretches); `--watch` could take an owner selector instead.
