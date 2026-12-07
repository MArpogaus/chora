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
