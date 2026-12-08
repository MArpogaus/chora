# beat3-cause: why beats 3-4 stay red, and three small lanes to fix them

Base 0cb17d0d9 (claude/demo-fix5-construct head). No product code. Step 0 green (`cargo check`, `cargo build --workspace`).
Evidence comes from one `python3 demo/playbook.py --check --beats 1,2,3,4` run and three probe runs in this container. A probe is
the same Take (beats 1, 2, then beat 3 stages 1-8), followed by reads of the scene. Beat 3 needs the mc pane of beats 1-2, so
`--beats 3,4` alone cannot pass (as the demo-fix4 report says).

The playbook run on the head shows the same reds as the demo-fix5 report:
- 3.4: `chromium-browser and cube overlap on the screen (287 x 193 px)`
- 3.8 and 3.9: I5 `'Index of /home/user/chora/docs/…' (construct-label-n-2-text) overlaps 'mc' (construct-label-n-0-text) at [210, 470, 21, 20]`
- 3.9: `sunset is owned by xp, expected construct` and `the pane of the pulled window never showed`
- 4.1: `tiling is not shown in the space`. The beat then breaks at stage 2 with `RuntimeError: no pane tiling on the screen` (playbook.py:952).

## Causes

### 1. The pull works in the cell but not in the take: the take lets go of Super before it presses the button

**The one difference.** `pull_standing_back` sends Super in an inject call of its own: `t.inject([{"key": Super_L pressed}])`
(demo/playbook.py:1177). It then sends the button press in a second call (`self.press()`). The core releases every key that a
call leaves down when that call ends; only a button can carry `hold` (crates/chora/src/inject.rs:4-6: "Keys and buttons that a
request leaves down go up at its end … A button press with `hold` stays down"). So the press reaches the core without Super. It is
a plain press on the plane, and stood back a plain press turns the cube (K12). The cell puts the pointer move, Super, the button
and the moves in **one** inject (tests/gate-construct-pull.sh:281-287), so Super is still down at the press.

Evidence, all from the same take state (front 3, plane `construct-cube-float-3-s1`, the press at 483,318):
- **Super in its own call (the playbook as it is):** run three times, red every time. No `window.give` was asked, because the
  construct log has no `stays on its face` line. In probe 2 the cube had turned by the second press: `t.front()` read 1, and the
  next aim failed with `no node construct-cube-float-1-s1`. In the trace the XP frame goes from opacity 0 to 1 at 2.5 s, which is
  face 3 turning away, not a pull.
- **Super and the button in one call (probe 3, nothing else changed):** the pane of s1 shows 0.27 s after the press, the front
  stays 3, and the pane ends at [108, 285, 236, 150].
- **Ruled out:** the second holder of `Super+BTN_LEFT` (mc, started in beat 1). Its claim lies off-screen at
  [-262144, -262088, 1280, 608]. The construct's claim is [0, 0, 1280, 720], so the binding goes to the construct
  (crates/chora/src/ipc.rs:490-499). Probe 3 pulled with mc still running. Probe 3 also ruled out planes of other faces under the
  point and the timing of the clock: it kept the same point and the same frame times, and only joined the two calls.

**The next reds in the same stage, once the take presses with Super** (probe 3 trace, pane left edge every 0.13 s):
`377, 374, 372, 370, 369, 495 …`.
- During the lift the pane does not follow the pointer, then jumps 126 px when the lift ends (pull.rs:857-861: "its placements
  wait for the end of the lift").
- At the drop (2.4 to 2.8 s) the pane has **no rect for 0.4 s**, then comes back 177 px away at x 110.
- The `pulled` assert reads the opacity of `xp-win-<sid>`. Stood back, that frame is already at 0, because the plane is what
  shows, so its "frame kept 300 ms" rule always reads 0 ms.

All three break P3 ("no window lost, no one-frame snap"). The cell cannot see them: it checks the owner and the rests, not the
path of the pane.

### 2. Placement: seven ways to place a pane, and none of them sees the labels

Each new kind of pane gained its own placement path, and each red row added one more:

| path | used by | sees the cube | sees panes | sees labels |
|---|---|---|---|---|
| `Construct::place` → `space::place` / `space::beside` (panes.rs:402, space.rs:431, 513) | windows (adopt.rs:98), managers (wm.rs:102), construct files (scene.rs:243) | no | yes | no |
| `show_new_pane` → `open_beside_cube` → `place_beside` (aside.rs:221-271) | windows only (adopt.rs:152) | yes | partly | no |
| `row_beside_cube` / `slot_in_row` → `space::slot_beside` (aside.rs:286, space.rs:478; dj2-21) | windows that cover a pane | yes | yes | no |
| `make_way` → `place_beside` (aside.rs:145) | panes at the step back | yes | yes | no |
| `beside_spot` (camera.rs:748) | adopt.rs:320, camera.rs:779 | no | yes | no |
| `before_the_face` (input.rs:938; do-3) | a held pane, every drag | depth only | no | no |
| `covers_cube` → `visible: false` (frame.rs:238, 272) | **hides** any pane not `placed` that is in front of a stood-back cube | yes | no | no |

The test adds one more of its own: `free_spot` (playbook.py:1118). It picks a drop point in screen space from the pane's size
before the drag.

What each red comes from:
- **Stage 4 (chromium over the cube).** Before the drag, chromium is [266, 313, 170, 94]. After it, chromium is
  [463, 259, 359, 202], and face 0 is [463, 263, 288, 193]. `before_the_face` pulled the held pane to 0.9× the depth of the face,
  so it grew 2.1×. `free_spot` had planned with the old size, found (1180, 330) blocked by foot (by 2 px) and (100, 330) blocked
  by mc, and took (640, 110). The pane lands on the ground on the cube's line of sight, so it ends up in front of the cube.
- **Stages 8-9 (I5).** At the fly-out, `make_way` and the row put chromium next to mc at the same depth. In the take, mc is at x
  -1515 and chromium at x -1561, both at z 4304, which is 46 units apart for panes 1280 wide. In probe 4 they stand side by side,
  but the labels still overlap at [334, 408], because a label is wider than its pane and no path counts it.
- **rv-1 (pair cell).** `pane.move` while stood back goes through none of these paths. The pane stays where it was put, over
  face 1.

**One rule (KISS).** A pane that the construct shows while a cube stands back gets the **nearest free slot**: a box that holds
the pane and its label, clear of the cube box and of every other pane-and-label box, beside the cube in the row of
`space::slot_beside`. The rule applies to a new window, a new manager pane, a construct-file pane, a drop or `pane.move` that
would cover the cube or another pane, and every pane at the step back. A pane that has to move to a slot glides there over
`LIFT_MS` (no snap). No pane is ever hidden to make room.
- **Keep:** `space::slot_beside`, plus `space::place` for when no cube stands.
- **Delete:**
  - `covers_cube` and its use in `back_faces`. A pane never hides to make way.
  - `open_beside_cube`, `covers_a_pane`, `row_beside_cube` and `slot_in_row`, which fold into one `free_slot`.
  - The force fallback through `space::beside` while a cube stands.
  - `free_spot` in the playbook. Stage 4 drags to a fixed point and asserts that nothing overlaps, because the construct
    guarantees it.
- **Narrow:** `before_the_face` acts only while the held pane's box overlaps the cube box. That is all do-3 asked for: a pane
  held over the face comes in front of it, and a pane beside the cube keeps its size.

### 3. Beat 4: the tiling pane opens in front of the cube and `covers_cube` hides it

- `pane.manager` → `open_manager` (wm.rs:72-131) places the pane with `self.place(None, size, true)` (wm.rs:102). That path
  does not see the cube, and it does not call `show_new_pane`. In the take the pane lands dead ahead at `at: [0, 3668]`, with the
  camera at z 1168. That is nearer than the cube and right on its line of sight (construct.list, probe 1).
- The next frame's `back_faces` finds `covers_cube(pane)` true, because the manager pane is not `placed`. It sets
  `visible: false` on `construct-manager-tiling` (frame.rs:272-286). Probe 4 after stage 4.1 reads
  `construct-manager-tiling: rect None, visible False`, while its `-source` node exists.
- So `a_space` finds no rect: "tiling is not shown in the space". The click of stage 2 then breaks the beat in `pane_rect`.
- The pane exists and its output is there (VIRTUAL-6); only its placement is wrong. The rule of cause 2 closes this too.

### 4. PM decision: stood back, a plain drag on a window plane pulls the window, a drag elsewhere turns the cube, no Super

**Right, and simpler than what is in the code now.**
- It is the desktop convention (drag a window: it moves) and the 3D-viewer convention (drag the background: the view turns).
- Stood back, a plain drag on a **pane** already moves the pane (`press_on_a_pane`, modes.rs:680). Only the plane of a window
  on a face needs Super, and the doc comment there still says "as a plain drag on a floating plane pulls a window out", the rule
  before K12.
- Super today brings a rect search of its own: `press_plane` (pull.rs:731) sends one `scene.query` per plane on every face and
  takes the first rect that holds the point, not the topmost. It also brings the stuck-modifier trap of cause 1.
- With a plain press, the compositor's hit test picks the plane, so z-order is right for free.

K12 (929b64e7d) fixed a different fault: at the time the pull lost the window ("the cube did not move and the window was gone
from its face"). That loss is now covered by the lift (`lift_out`), the `window.give` round trip, and the cell's "no window
lost" checks. Keep that guard: the cell must still prove that the window shows in every frame of the pull.

What the code and the cells need:
- **Code (about 20 lines changed, about 60 deleted):**
  - In `press_act` (modes.rs:471), `host.press(*face, None, at)` becomes `host.press(*face, plane_surface(node), at)`, but only
    when the cube rests in navigate mode. `plane_surface` is the counterpart of `float::plane_face` (float.rs:41).
  - Delete `press_plane` (pull.rs:731-770) and its `|| self.press_plane(at)` call (input.rs:472).
  - `drag_of` (cube.rs:238) already turns `Press.window = Some` into `Dragged::Pull`.
  - Empty space: with a cube open, a press on the space starts nothing today (input.rs:487 `else if self.cube.is_none()`). It
    turns the cube only where a cube node is under it (face, fill, slot: `face_of`, cube.rs:360). If "empty space turns" is
    meant literally, a press on `LOOK` while stood back calls `host.press(front, None, at)` (3 lines).
- **Unit test:** `a_drag_with_the_modifier_on_a_floating_plane_pulls_its_window` (cube.rs:1305) becomes the plain version, and
  a press on a face fill stays a turn.
- **Cell `tests/gate-construct-pull.sh`:**
  - `pull_from_plane` loses Super (lines 281-289).
  - The `behind` loop drops `super`, so `plain` is the pull.
  - `plane_beside` (lines 592-598) flips: a plain drag on a plane pulls it, and the window shows in every read.
  - A new step `face_bg` is green when a drag on the face background (no plane) turns the cube.
  - The `plane_injected` step stays as it is.
  - Header §2b and §5 flip (K12 → owner call 12-08).
- **Other cells and docs:**
  - tests/gate-construct-cube.sh and tests/gate-construct-out.sh: their K12 lines (929b64e7d touched both).
  - docs/cube-modes.md lines 50, 215, 286.
- **Playbook:** `pull_standing_back` loses its Super inject, and that removes cause 1 too.

### 5. Why construct lanes hit the context cap

Measured, not read from their transcripts:
- **Ledger.** demo-fix5-construct made 298 requests with 34.1 M cache-read tokens, a mean context of about 115 k per request,
  and 256 k tokens written to cache: everything the lane read went in once and stayed. demo-fix3 and demo-fix4 look the same.
  All three lanes ran on sonnet.
- **Code.** chora-construct is 57 files and 1.1 MB, about 280 k tokens, more than the whole cap. The files these rows need are
  large on their own: cube.rs 78 kB, pull.rs 51 kB, input.rs 42 kB, modes.rs 34 kB, the pull cell 41 kB, playbook.py 101 kB,
  playbook.yaml 35 kB. Read whole, a handful of them fill half the context.
- **Playbook output.** One `--check` of beats 1-4 prints 11.4 kB. 80 % of that is the same 260-char `known` text, repeated on
  every stage line and every "known act … green" line (about 3 k tokens per run). A lane runs it 4 to 6 times.
- **Reports and gates.** The reports file a lane reads first is 30 kB. A full `merge-gate.sh` run (about 2.5 h, 92 cells) and
  its cell logs are more on top. Frames and sheets cost about 1.5 k tokens per image.

**One rule for briefs:** every command a lane runs prints only its verdict lines (at most 20: pipe through `grep -E 'RED|BROKE|FAIL|^beat|^playbook'`
or `tail`), and code is read by `grep -n` and `sed -n` ranges, never as a whole file. Follow-ons that fit inside the rule: one frame per
closed row, and no full merge gate in a lane (the PM train runs it).

## Fix plan: three lanes

Lanes A and B touch different functions (A: modes.rs press, pull.rs, the pull cell, `pull_standing_back`; B: aside.rs, frame.rs,
wm.rs, `before_the_face`, `free_spot`), so they can run in parallel. Lane C runs after both. Each item lands red-first, as its own
commit.

### Lane A: plain pull, stood back (causes 1 and 4). Model sonnet, effort high, about 0.4 %
1. A plain press on a floating plane, with the cube resting stood back, carries the window (`press_act`). Delete `press_plane`
   and the Super path. Red: unit test in cube.rs (the plain drag on a plane pulls), and the pull cell `plane_beside` flipped plus
   the new `face_bg` step.
2. The pane follows the pointer during the lift (no 126 px jump at its end), and a drop never leaves the pane without a rect
   (the 0.4 s gap at 2.4 to 2.8 s; find which command drops the node). Red: the probe-3 trace as a unit test (left edge step
   ≤ 150 px per 0.1 s, rect in every read). In the take: the `pulled` assert of stage 9.
3. Playbook: `pull_standing_back` without Super. `pulled` reads `construct-cube-float-*` as the frame when stood back. Update
   docs/cube-modes.md and the K12 lines of the cube and out cells. Red: stage 9 of `--check --beats 1,2,3`.

### Lane B: one placement rule (causes 2 and 3). Model opus, effort high, about 0.6 %
1. Add `free_slot`: the pane box together with its label box, clear of the cube and of the other panes with their labels, in the
   slot_beside row. Use it for windows, manager panes (wm.rs:102), file panes and `make_way`. Delete `covers_cube` hiding,
   `open_beside_cube`, `covers_a_pane`, `row_beside_cube`, `slot_in_row` and the `space::beside` fallback while a cube stands.
   Red: beat 4 stage 1 (`tiling is not shown in the space`) and stage 8 I5.
2. A drop or `pane.move` that would cover the cube or another pane glides to the nearest free slot over `LIFT_MS`.
   `before_the_face` acts only over the cube box. Red: stage 4 (`chromium-browser and cube overlap`) and the pair cell rv-1
   (`lies over face 1`).
3. Delete `free_spot` (playbook.py:1118-1135). Stage 4 drags to (1180, 330), and the `space` assert of stage 4 also checks the
   label boxes. Red: stage 4 with the plain drop.

### Lane C: proof run (after A and B are merged). Model sonnet, effort medium, about 0.2 %
1. `--check --beats 1-9`, filtered to its verdict lines. Fix only test-side reds; send product reds back to A or B as rows.
2. The cells pull, cube, out, placed and doors-b, one by one (`--only`).
3. One recorded take of beats 3-4 with a 4 fps sheet for the judge. The checks are `pop` and `static` of the playbook video.

Costs are in the unit of the brief, judged from the ledger rows of demo-fix3, demo-fix4 and demo-fix5-construct. Each of those
lanes ran out of context before its gate. With the rule of cause 5 these lanes should fit.
