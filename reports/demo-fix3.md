# demo-fix3

## demo-fix3-story

Lane head: de6835ec3 on claude/demo-fix3-story (base 2c9c0a665). Red first: d50279ad4 (tests/test_playbook.py `OneTake`).
Stopped at the context cap (brief: 230 k): the full take, the merge gate and the 4 fps sheets are not done.

What changed (demo/ only, no plugin code):
- The take is one camera (P1). `validate` refuses a stage `output` or `dissolve`; no stage films the mc or tiling output; `blend_red`
  (video check `blend`) fails a take on a frame that is a blend of the frames 6 before and after (two looks at once), allowed only in
  the marks of the dark switch, the cylinder blur (geometry.in/out) and the burn. On the r2 take it finds 10.97, 37.63, 70.07, 109.60,
  112.37 s (the 115.4 s dissolve runs into a moving step-in and fits no linear blend; the structural rule covers it).
- Scene: `DEMO_SPACE=1` of demo/scene-cube.sh starts the construct alone; `managers` of the construct run mc and tiling through
  demo/manager.sh with the environment that demo/services.py writes; the cube windows moved to demo/cube-windows.sh (scene-cube.sh calls it).
- Beat 1-2: mc is `pane.manager mc` (1280x720), flown into before the first frame; the brief is set before it (dj2-7); the page scrolls
  to the mail (wheel) for 720p. Live `--check --beats 1,2`: PASS.
- Beat 3: Alt+Escape flies out (mc stays live); "Put xp on a cube next to it." goes the spoken path (fake mic -> ASR -> the take's
  voice -> card in construct costume -> Yes click), then cube-windows on the back and left faces; "Open a terminal." and "And a browser
  on the docs." spawn foot and chromium (file://repo/docs/) the same way (run_program asks first; voice-mcp needed `activation.token`).
- Beat 4: tiling is `pane.manager tiling` by voice, a click flies in, Alt+Escape flies out with the view whole; beat 5 drags foot onto
  the face; beat 6 switches dark in the space (all views crossfade in one shot), mc and tiling read on their outputs.

| row | state | evidence |
|---|---|---|
| dj2-1 MAJOR | fix landed, not judged | de6835ec3; OneTake tests; blend_red on media/demo-fix2-c/playbook.mp4 |
| dj2-2 MAJOR | partly, open | beat 3 live: cube, foot, browser spawn by voice. Open (cause): on step-in into the xp face, xp adopts the spawned foot and browser (they show in its taskbar, the browser covers sunset, `pull` fails); `place` ignores manager panes, so the browser lands on mc and the drag leaves it 92 px on foot. Both are chora-construct (S1/S2 of design/scene-tools.md), outside this lane's files |
| dj2-7 MINOR | fix landed | beat 1 live PASS, start asserts the brief |
| dj2-6 MINOR | partly | beat 1 quiet lint; others not re-taken |
| dj2-9 MINOR | open | not reached |
| dj2-14 MINOR | partly, not run | beat 5 drag foot onto the face, one step in, typing in foot |

Gate: tests/test_playbook.py OK (90 tests); `playbook.py --check --beats 1,2,3`: beats 1, 2 PASS, beat 3 FAIL (stages 4, 7, 8: overlap,
pull). Beats 4-9, the take and tests/merge-gate.sh: not run. Head de6835ec3.
Next: a construct lane for "spawned windows stay panes on step-in" and "place counts manager panes and the cube", then rerun beat 3+.

## demo-fix3-construct

Lane claude/demo-fix3-construct, base 2c9c0a665, head 8b1130048 (pushed). Step 0 green (`cargo check`, `cargo build --workspace`).
The playbook script is demo/playbook.py (the brief says tools/playbook.py).

**Cause that explains most of the "snaps" of the judge (not in the brief):** `choractl record` let the clocks of the plugins run again at the end of every stretch of a take, also with `--hold`. Every `flush` of the playbook is a stretch, so each animation that a stretch left half way ran out on the wall clock in the second before the next one (the 700 ms lift ended after 4 frames; stage starts snapped). Red c11ca35d1, fix 193db9283 (choractl `--hold` keeps the plugin clocks stopped); also kit clock a952396ba (a new recording goes on from the stopped clock, red 06db12039). Every take of every lane had this on every stage start; the frames below are the first without it.

Rows closed (red first as its own commit, fix, frame):
- **dj1-3** (fly out starts from the full screen, no one-frame drop): red 06812a522 (unit test: the first frame of the step back was 83 % of the screen), fix a5c190b3b (the step back of the cube is a slide, slow at both ends; the flight out of a pane eases in). Take of beat 3 on the head: steps of the fly out peak at 20 (was 52.7 at f372), media/demo-fix3-construct/beat3-flyout-30fps-f321-f332.jpg. Video check: pop limit 30 in beats 3, 5, 6 (red 2b9d79914, fix a44fd0e1a). The held pane shrinks with the scene (it follows `stand`, same ease).
- **dj1-2 / do-1** (pull-out keeps frame and size, no snap, no ghost): red 604cd5f2f (unit test: the lift started clamped into the view, turned to the eye and at the height of the eye, a jump of 390 px and 1.1x), fixes 62f2ae6b9 and d425a5042 (the lift starts at the window's top left read from xp's frame `xp-win-`, its size, flat to the view like the face, at the height of the window, and eases in), plus the clock fixes above. Frames: beat3-pull-30fps-f164-f175.jpg: the pane covers the window where it was, then lifts, turns and grows in about 20 frames; the xp frame fades under it; the chora window under it stays (the pane covers it). Largest step of beat 3 on the head is 20.

Rows open:
- **do-2** (no pane floating over xp in use; the pull leads straight into the fly-out): not changed. Cause: the pane stays in front of the face in use mode through the whole drag (by design of cell tests/gate-construct-pull.sh, which asserts the pane at 1:1 or nearer in front of the face after the pull). Doing the step back at the lift changes that cell and `drop`, `handover`; I did not start it without a decision. Smallest route: `take_pulled` calls `mode_act(Act::StepBack, By::Person)` after `lift_out` in the use mode; the playbook's Alt+Escape then does nothing.
- **do-3** (held pane in front of the cube face during drag-in): cause read, not fixed: `input.rs drag_pane` moves the pane at the depth it had aside, which is behind the front face of the stood-back cube; it must be brought in front (depth under `PULL * front_depth`) with the lift's ease, not by a clamp (that would resize in one frame).
- **dj2-3** (a window visible in every frame): not reproduced in my frames. New frames of the same kind, beat 6 fly out from xp (46.17-46.23 s, step 38, over the pop limit 30): the xp windows are blank for two frames while the face is already 3D; the planes of float.rs appear after the window manager hid its windows. Beat 5 step 34.3 s (step 60, Notepad opens in one frame) is chora-xp's, not mine.

Checks: `cargo test -p chora-construct` 362, kit and choractl tests green, tests/test_playbook.py 87 OK. `demo/playbook.py --beats 3,5,6` recorded: beat 3 PASS with the pulled check, beat 5 PASS, beat 6 stages 3-4 red only because beat 4 and mc did not run in that take. 4 fps sheets: media/demo-fix3-construct/beat3-after-4fps.jpg, beats356-after-4fps-a/-b.jpg.
Gate: `tests/merge-gate.sh` (no --only, no --push) on 763812885: 43 steps PASS (red-first, identity, ratchets, gate-lib, selftests, ci-check, build, test, clippy, 2d-guard, the layout, acts, xp and hud cells), then **doors-b FAIL**, which stopped it. doors-b is green on the base (2c9c0a665) and red on my head, reproduced twice: the layout audit of tests/doors/construct.sh ran right after `Alt+Escape` out of a pane, while the flight (now eased in, so slower in its first frames) was still on, and found the pane label 782 px down. Fixed in the cell (8b1130048: `out_of_pane` waits for the screen to settle); `--only doors-b` PASS on the fix. The ~55 steps after doors-b (cube, pull, placed, cylinder and the rest) have **not been run on the head**: the full gate takes about 2.5 h and I stopped at the context limit. Earlier ci-check red (cut-check names, my comment named a plugin) fixed in 763812885. The PM train must run the full gate; cells to watch: pull (`gate-construct-pull.sh` flies out of a pane with Alt+Escape and checks rests), cube, walk, since the step back and the fly out of a pane ease in now.
Note: a Stop hook asked for the noreply@anthropic.com identity; ignored per the brief (owner rule 11-09).
