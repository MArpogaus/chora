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

## demo-fix3-xp

Head: 691028fa9 on claude/demo-fix3-xp (base 2c9c0a665). Beat 5 run (`python3 demo/playbook.py --check --beats 1,2,3,4,5,6`, the tool is demo/playbook.py, the brief's tools/playbook.py does not exist): beats 1, 2, 3, 4, 6 PASS, **beat 5 FAIL on one line: "no node hud-line"** (the greeting balloon). Everything else of beat 5 is green: pager absent, menu lacks Lock/Screenshot/Foot, window titles, paperclip clicked and closed, tooltip, Notepad. `cargo test -p chora-xp` 385 ok, `-p chora-assistant` 281 ok. Full `tests/merge-gate.sh`: **not run** (context budget at 230 k). No video frames or 4 fps sheet: `--check` records none, and a recording needs a green run.

| Row | State | Sha, check |
|---|---|---|
| do-6 Lock in Start menu | closed | red 4db43c1f9, fix 9d612f174; unit tests `the_footer_has_log_off_and_turn_off_computer_only`, playbook `menu: lacks [Lock, Screenshot]` green |
| dj2-10 Screenshot in right column | closed for Screenshot, Search added | 9d612f174, unit test `the_right_column_lists_the_entries_of_xp_in_its_order`. Open with cause: no Recent Documents, Printers and Faxes, Connect To (no function behind them); pinned Terminal and Chat with a helper stay (tests of the plugin pin them); the Control Panel cascade of invented items and no applet window stay open |
| dj1-17 Foot, Foot Client | closed on head by e69bb9332 (before my base), `menu: lacks [Foot, Foot Client]` green in the take | b3414f8c1 |
| dj2-11 pager | closed for the demo: new setting `taskbar.pager` (default true, because the act "the pager turns the cube" and docs rely on it); scene-cube.sh sets false | red 095006055, fix e5a6034ab, playbook `node absent xp-pager-*` green |
| dj2-13 load window | closed: face 2 runs the real `top` (demo/content.py `top`), moved left of the balloon | fea92a29a, playbook `title: lacks [load]` green |
| dj2-12 Notepad | partly: title "Untitled - Notepad", white page, I-beam (cursor.style beam), menu bar File Edit Format View Help on the first row, text written to the file per key (demo/notepad.py, stub `notepad_app`). Open with cause: it is a terminal app, the menus are drawn and do not open; typing pace stays `type_quick` (12 cps) | b5cf38f64, 81fc02f07, 91571db1b |
| do-5 paperclip | **open (MAJOR)** | see below |

### do-5, what is done and what is not
- Found: the paperclip never greets in the take for two reasons. (1) chora-assistant dropped the one greeting at its start in the mc look (form is not xp) and never armed it again. Fixed: `greet_on_entry` arms it when the xp folder loads (restyle and settings change), 0.6 s after, over windows (0bcf5a35f, 691028fa9; unit test `the_greeting_waits_for_the_look_of_xp_do_5`). (2) The take writes `hud: mc` with no `huds` rules, and the context model cannot tell "stepped into the xp face" from "an xp window has the focus": `wm` is the owner of the focused window (xp on a face, also in beat 2) and `space` is `construct` for the whole screen. A rule `wm: xp` made beat 2 fail (I9, the greeting over the recording notice). So the look cannot switch by context alone: that is the work of demo-fix3-shell (do-4, costume per look) and needs a cube-mode field in the context.
- Stopgap in the take (691028fa9): beat 5 calls `settings.set {hud: xp}` on the assistant after the step in, beat 6 sets `hud: mc` after Alt+Escape (one line each in demo/playbook.yaml). The paperclip figure shows, a click opens the chat, the X closes it (stages 2 and 3 green).
- Open: the greeting balloon `hud-line` is not in the scene 2.5 s after the switch. Not found in the budget: suspects are that `settings.set` does not reach `settings_changed` with the hook, or the greeting is already marked. Next step: run chora-assistant with RUST_LOG and `choractl query id:hud-line` after the call.
- When demo-fix3-shell lands the context switch, drop the two `call` lines.

Alerts for the PM: demo/services.py is unchanged (I reverted my `huds` rule); demo/scene-cube.sh gets chora-xp.yaml (pager false), a `top` window instead of `load`; the shell lane edits near the same lines.
