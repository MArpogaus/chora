# demo-fix3

## demo-fix3-shell

Head 8113756e5 on claude/demo-fix3-shell (pushed). Gate: `tests/merge-gate.sh` NOT run (context limit); cells run: unit tests of chora-assistant, -construct, -kit, -notify green, `tests/test_playbook.py` green, `demo/playbook.py --check` all nine beats once on this head (below), the new cell `tests/configs/costumes.yaml` PASS.

Rows
- do-4 (MAJOR) closed for the card and the toast, in a cell: the HUD wears the look of the face the camera stands in (construct.view {face: MANAGER}, also told again on assistant.ready; Switcher.set_face), chora-notify wears the folder the HUD names (assistant.look, `--look NAME=DIR`, folders in plugins/chora-notify/looks, xp stays Luna). Red first: 19ae061d3, f7591aafb, cb4b447c9, 01d513c35, 62c7c67a7, 641094cae, 7bb666c12; fixes 1ee9f7948, 48109c5c5, 0db60fb05, b52d08e81, 8a6a824d0, 8113756e5. Pixel check: the question card reads (255,255,255) and the toast (255,255,225) inside their boxes in the xp face; before the fix the card read (208,209,214), glass. Frames: media/demo-fix3-shell/do4-xp-question.png, do4-xp-toast.png. Gate step: tests/gate-playbook.sh runs the cell after the nine beats.
- dj2-18 closed for beat 9 (518a923d0, red 796abe5c9): the card is spoken, says ashes. Beat 2 stays open: the stand-in helper's request is physical by the security rule, so the card says a spoken yes does not count; the story says "says yes": story wording (demo-fix3-story).
- dj1-11, dj1-13, dj1-14, dj1-18: fixes were already on the base (cdb238f1d, 52e705977; 59b77d843; 11f0e6850, 15f768008; 433b7b905, the judged take 5cae9f34e predates them); not re-judged here, no frames of mine.

Open, with cause (the full take on this head: beats 1-4, 6, 9 PASS; 5, 7, 8 FAIL)
- Beat 7 and 8 RED (new): `capture cylinder/panes has a hard edge at x 962 row 0.20`: the glass chat of the helper is open at the right in the cylinder (transcript of beat 2). The earlier run on the base had no chat there. Cause not isolated: the HUD now changes folder with the face (xp, back to construct), and the chat that beat 2's question opened stays open across the switch. Suggest: close the chat when the folder changes, or revert the face switch (0db60fb05) while keeping the notify looks.
- Beat 5 RED "the tooltip says None, expected 'Volume 40%'" is on the base too (first run, before the face switch worked); the paperclip now stands over the tray clock in a face (work area of the physical output has no taskbar, xp HUD margin 8): needs a taskbar-high margin in a face (xp lane).
- Toast of xp is Tahoma 11 px as in XP; the I6 guide wants 14: marked known in the cell.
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

## demo-fix3-tiling

Lane claude/demo-fix3-tiling from 2c9c0a665, head **e33369184** (pushed). Full take of the head: media/demo-fix3-tiling/ (4 fps sheets beat4-sheet-4fps-a/-b.jpg, beat6-sheet-4fps.jpg); playbook run on the head: **9 PASS, 0 FAIL, no RED line** (pop, flash, flat, static, pace all quiet). On the base head a take of beats 3 to 5 showed the red the judge saw (`pop: beat 4, 23.57 s, 54`, two flat lavender frames at 20.17 s and 23.57 s); the same take on the fix shows neither.

**dj2-4 closed** (red 084f5ee68, cfef4446b; fix eac8922f4, a405e4fea). Cause: the client commits the new size when asked, the core draws that buffer in the old box one frame before tiling answers the commit, and the glow and shadow of the old frame (a flat accent colour inside the box) show under the smaller buffer: lavender where the tile grew its neighbour out of the way, grey beside it. Now a tile that is resized gets a snapshot of its old picture first (`snapshots.rs`, `snapshot.frag`: a shader node over the surface with `snapshot: true`), the client is asked 60 ms later, the snapshot fades out over the new picture (200 ms) and goes. New video check `flat_red` (a run of at most 2 frames with more than 10 % flat light colour between quiet frames), red on the old take (20.17 s, 23.57 s), green on the new one.
**dj1-5 closed** with it: the tile-in grows from 60 % and no tile covers its neighbour in the commit frame (frames in beat4-sheet-4fps-a.jpg).
**dj1-7 closed**: on save the contents of the three tiles cross-fade (snapshot over the new picture) where they cut; the gaps fade as before.
**dj2-5 closed** (red 05610193a, fix c9e373850): `content.py` edit wraps the lines and the message at the pane edge (`edit_rows`, `wrapped`), the view never scrolls sideways, the save line is whole (a second prompt row), the picture is one cell row shorter than the pane so that foot does not scroll the title bar half out. Take: light and dark, beat4-sheet-4fps-b.jpg and beat6-sheet-4fps.jpg.
**dj1-4 closed** (reds 7d53c30b2, d3b5574ba, e0403d4e3; fixes d56c7743a, 4d4491bf1, 87e7b1ab7, e33369184): on "back to construct" the empty frame of the leaver kept its glow, shadow and clip (a grey box) and the chora tile jumped in a squashed picture. Now the glow, shadow and clip of a leaver go at once, the ring fades over the reshape time, a tile that grows is not scaled (`surface_fit` scales shrinking axes only), and the chora page grows its chart with the pane (`notes`), so the tall tile has no dark void (beat 6 in dark too).
**dj2-15 partly**: the terminal glyphs are no longer squashed on a growing tile (dress.rs test narrowed from scale (2.0, 0.5) to (2.0, 1.0) on purpose: growth is resized, not scaled); along an axis that shrinks the new smaller buffer is still stretched to the old frame at the start of the motion, under the fading snapshot. The fact panes on the cylinder (beat 8) are construct, not mine.
**dj2-17 closed** (red 3390cf6fc, fix 62b3fdc10): the rice bar of the take says "Looks" (waybar.json of the take swaps the module).
**dj1-6 open.** The editor opens on wobbly.rs in the code view and switches to the yaml with one cut when `:e` runs. Opening it on the yaml before the tile-in was tried by demo-fix2-c and reverted (the sixel picture of the editor arrives after the 300 ms commit wait and pops). A real fix needs the editor to paint its first picture before it commits, or a cross-fade of a content change at the same size (the snapshot node could do it); not started.

Changed on purpose: `LEAVE` 220 ms to 600 ms (the ring of a leaver fades while the neighbours grow); the Configure of a resized tile waits 60 ms for its snapshot (animations on only; no shader, no snapshot); main.rs picker code moved to picker.rs (size ratchet).
`tests/merge-gate.sh` full run on the head: build, test, clippy, ci-check, gate-lib, selftests, 2d-guard, package steps, red-first, identity, ratchets PASS, then **`pull` FAIL, outside my scope** (`FAIL: a pane dropped over the front face did not go back to xp: s1 construct HEADLESS-1 540 300`, construct/xp pane drop), which ends the run. My cells one by one (`--only`): tiling-look-1, -2, -3, tiling-empty, acts-tiling, tiling-keys-more, tiling-system, tiling-bar, tiling-theme, demo, playbook (1059 s) PASS; `tiling-windows` FAIL `after Super+j the old window keeps the accent at 12,400`, the same line as on the base (demo-fix2-b, not touched). cargo test -p chora-tiling 259 green, clippy -D warnings green, tests/test_playbook.py 88 green.
Sha: e33369184 on claude/demo-fix3-tiling.

## demo-fix4-construct

Lane claude/demo-fix4-construct, base 8b1130048, head **9655e9135** (pushed; ef47e78d8 left the do-2 test in, removed after). Step 0 green. Stopped at the context cap: the full gate and the playbook run on the head were **not run**.

Rows closed (red first as its own commit, then the fix; unit tests, `cargo test -p chora-construct` 365, clippy -D warnings green):
- **dj2-20** a window that opened by itself (voice, shell) stays a pane at the step in: red ac15eec6e, fix 6ef31b7c9 (`Construct.spawned`, `give_covered_asides` skips it). Live on the base: s5/s6 owned by xp after the step in (poll of the take), sunset pull failed.
- **dj2-21** a new pane lands beside the others: red ac15eec6e, fix c9190dc9b (`open_beside_cube` repacks the panes beside the cube into a row per side, `space::slot_beside`; none covers another or the cube, all whole on screen). Live on the base: browser rect [164,278,290,164] on mc [154,278,292,164]. Panes of the row move at once (no glide).
- **do-3** a held pane stays in front of the face: red e5f2178a1, fix c3f1d3c93 (`before_the_face`: the drag eases the pane to 0.9 x face depth along its line of sight over LIFT_MS, each frame while the pointer is still; `Moving.since`).

Rows open:
- **do-2**: the owner call (07:35, "no drag-out from xp in use; fly out to the cube, then drag the window from the face") reached me after I had built the PM's variant (step back with the pull, c77b61cb3; pull cell edited). Both reverted (1d260fde2, ef47e78d8); nothing of it remains. Not started on the owner variant. Cause/route: the give of the drag to the construct is decided by xp at the screen edge (`take_pulled` receives a window already given); the construct cannot refuse it, so xp must not give while the face is in use (needs the cube mode in xp or a `view` fact), then beat 3 steps and tests/gate-construct-pull.sh, handover, drop cells move to "stood back, drag from the face".
- **dj2-3**: not changed. Cause read: `windows.float` hides the xp groups (opacity 0) in the same call that answers the list; the planes are created in a second transaction (`float.rs lift_face` -> `set_planes`), so a frame can draw neither. Route: have the construct create the planes before the hide (list from a scene query of `xp-win-*` groups on the face output, reconciled with the answer), or xp answers first and hides on the construct's next call.

Playbook (demo/playbook.py; the brief's tools/playbook.py does not exist): on the base with the story lane's demo/ overlaid, `--check --beats 1,2,3,4,5,6`: beats 1, 2 PASS; beat 3 FAIL stages 3, 4, 5, 7, 8 (I5 label overlap, "foot and chromium overlap 92x164", "sunset is owned by xp"); beat 4 aborts the take: "no pane of tiling in the space" (story/tiling, not mine), so beats 5, 6 never ran. `--beats 3,5,6` alone cannot pass: beat 3 needs mc from beats 1-2, beat 6 needs beat 4. Not rerun on the head. The beat 3 order change of the owner call is not done.
Gate: `tests/merge-gate.sh` not run. The pull cell on c77b61cb3 (since reverted) was green up to the co-21 check; on the head the cell is as on the base.
No 4 fps sheet (no recording; `--check` records none).
Hooks asked for noreply@anthropic.com; ignored (owner rule 11-09).

## demo-int

Lane claude/demo-int, base 1ff1f5fe4 (cyl-turn head, the session branch had no new commit), head **3615c5d51** (pushed). Merges --no-ff in the order of the brief: tiling e33369184, xp 691028fa9, shell 8113756e5, story de6835ec3, construct 8b1130048. Conflicts: shell (demo/playbook.py STEPS/ASSERTS: union), story (demo/playbook.py sets, ASSERT_FUNCS, Take init: the story's DEMO_SPACE scene with the xp lane's `notepad`; demo/playbook.yaml: story's beat order, the xp helper stages and the xp `settings.set` calls kept; demo/scene-cube.sh: the story's call of demo/cube-windows.sh, and the xp lane's window `top` moved into demo/cube-windows.sh). The playbook script is demo/playbook.py (the brief says tools/playbook.py).

Clippy: `restyle` of chora-assistant split into `restyle` and `redraw` (no allow, no clippy.toml change), in the merge commit of shell; `cargo clippy --workspace --all-targets -D warnings` green.

Two fixes after the merges (own commits, droppable): 53b48b865 the take starts with the look list `["construct"]` (the story scene starts the construct alone, xp joins when it stands; the xp lane's list made the checker wait for an xp that did not run: a mistake of the merge; beats 1 and 2 PASS after it); 3615c5d51 beat 4 answers yes to the question of `pane.manager` (the voice declined it, no tiling pane stood; the story lane never ran beat 4; not a merge mistake; `yes: true` is a bare key of the YAML file, which reads true, playbook.py reads both).

**Playbook `--check`: 2 PASS (beats 1, 2), beat 3 FAIL, beat 4 BROKE, beats 5-9 not reached.** The take is one session, so beats 5-9 need the cube and the windows of beat 3. Beat 3 reds are the story lane's own open rows (dj2-20, dj2-21): `foot and chromium-browser overlap`, `I5 label overlaps`, `sunset is owned by xp, expected construct`, `the pane of the pulled window never showed`; the story head alone shows the same beat 3 and the same beat 4 break (checked on de6835ec3 plus the beat 4 fix). Beats 5-9 alone: 5 BROKE (no pane of foot), 6 and 9 `choractl record` fails, 7 red (no cube). No full take recorded (a recording needs a green run). Sheets of beats 1 and 2 (take of the head, 19.9 s, `--beats 1,2`): media/demo-int/beats1-2-sheet-4fps-1.jpg, -2.jpg. tests/test_playbook.py 96 OK.

**Gate `tests/merge-gate.sh` full run on 3615c5d51, then every cell by itself (`--only`): 77 of 92 PASS, 15 red.** The full run stops at the first red (ratchets); the cells one by one:
| cell | result | brought by (tested on that head alone) |
|---|---|---|
| ratchets, selftests | red: `allow: list 355, tree 357` | xp lane (+1 allow in chora-assistant main.rs, head alone: tree 356) and shell lane (+1 allow in context.rs, head alone: tree 356); each should drop it or raise the list with a reason. Not touched. selftests fails only on the ratchets line |
| ci-check | red: `cut-check: chora-construct names chora-xp on 6 lines` | shell lane (a test line naming chora-xp in plugins/chora-construct/.../view_tests.rs; shell head alone red, construct head alone green). Not touched (construct code) |
| xp-helper | red: `xp-30: the paperclip greets over a window` | xp lane (head alone red, base green) |
| doors-a | red: `lock-door`, `screenshot-door` missing in xp | xp lane (it took Lock and Screenshot out of the Start menu; the door cell wants one per action; head alone red, base green) |
| cylinder | red: beats 7 and 8 run alone have no cube (`faces is 0`) | story lane (its scene starts the space empty and beat 3 builds the cube; story head alone red in 40 s, base green) |
| playbook | red: beats 3, 4 (above) | story lane rows dj2-20, dj2-21 |
| pixels, mc-sofa, xp-run, effects, settings-dark, settings-dark-paths, e2e-2, tiling-windows | red | red on the base 1ff1f5fe4 too (run there; tiling-windows is the demo-fix2-b line of the tiling report), not brought by the merges |
All other cells PASS, among them red-first, identity, gate-lib, build, test, clippy, 2d-guard, acts-construct, pull (green here, red on the tiling lane head), leak, matrix, xp, virtual, the layout and tiling cells, acts-tiling/-xp/-mc, doors-b, cube, one-cube, placed, the construct-hud cells, voice and mc cells, demo, handover. Logs: /tmp/claude-0/s/680207459017/scratchpad/cells/ (this container only).
Rows: no row of the judge rounds closed by this lane (no judged frames); dj2-20 and dj2-21 stay open with the construct lane (demo-fix4-construct).

## demo-fix4-shell

Head **35e44def9** on claude/demo-fix4-shell (pushed; base 3615c5d51). Step 0: `git fetch --unshallow`, `cargo check` and `cargo build --workspace` green; fuzzel 1.11.1.

Items 1-3 (cells green on this head: ratchets, selftests, ci-check, xp-helper, doors-a, xp-fields)
- 1 allows (7499f7a5e, the ratchets cell was the red): the `struct_excessive_bools` allow of Switcher needed none; `Agent::start` split into `start` and `begin` (no allow, no list raise). allow count back to 355.
- 2 cut-check (974f556dd): view_tests.rs uses the neutral `chora-foo`, as role.rs does; cut-check had been red at 6 names of chora-xp, known max 5.
- 3 xp-30 (red 01b22a69d unit test, fix 2def2d578): `greet_over` (greeting over windows, do-5) is set only by a step in of a running agent (`begun`), not by the start in xp, so a window under the balloon holds the greeting again.
- 3 doors-a (red fb14419ae, fixes b2f06a197, 35e44def9, cells a9e788942): the Start menu stays as XP SP2 has it (spec P5, owner 12-08 Q6 "strict XP", do-6, dj2-10), so the doors are: Lock = the Lock button of the dialog Turn Off Computer (existed), Screenshot = new last row of the desktop menu (`Act::Screenshot`, shared script). The two cell routes changed (Start menu -> dialog / desktop menu); each still asks for a visible click that runs the shared script. **PM decision:** a desktop-menu row is not a place XP had either; if spec P5 forbids it, the screenshot door needs another place (tray). The first try put the row before Properties and broke xp-fields (scripts click `xp-ctx-0-6` = Properties); caught by the full gate, moved after it (35e44def9).

Item 4, shell beats
- Burn (red 09afbd979 python tests, fix 505921a37): beat 9 caption line "closes the apps, every pane burns to ashes", `burn {after: close}`, new assert `windows: {closed: before}` at the end. The live beat 9 is not run (beat 3 blocked); the effects cell covers `after: close`.
- Paperclip over the clock and volume tooltip, beat 5 (red 573d4c720 unit test, fix 90a8fa987): in a face of xp the work area of the physical output holds no taskbar, so the paperclip stood over the clock and the speaker (the figure covered the node the pointer went to, hence "tooltip says None"). The HUD host now takes 30 px off the work area while the camera stands in a face and the folder is xp. A probe take (demo/playbook.py --check --beats 1,2,3,5 on a copy of the file with the beat 5 drag replaced by the step in; copy and frames only in the scratchpad of this container) shows: tooltip `Volume 40%` PASS, clock 7:42 AM visible, paperclip above the taskbar. Limit: the lift applies when the figure is created in a face (the take calls `settings.set {hud: xp}` after the step in); a figure that already stands when the camera steps in is not moved.
- do-5 greeting, **open**: `no node hud-line` 2.5 s after the step in, also with greet_over. Found: the file `state/chora/assistant-greeted` of the take is written about 3 s after the assistant starts (beat 1), i.e. before xp loads; so `greeting_pending_in` is false at the step in and nothing arms. Who calls `greet_with` at that time is not found (greet_step returns early in a non-xp look, remember_greeting has one caller). Next step: RUST_LOG on chora-assistant for the first 5 s of the take. I tried `greeting_under_a_window` not hushing a greet_over greeting; no effect, reverted.
- Chat over the cylinder (beats 7, 8), **open**: not reproduced. After beat 2 on this head `hud-chat` is absent (probe stage: node absent hud-chat, PASS), so the chat that stood in the cylinder take comes from a later step (beat 5 paperclip click and X, beat 6 settings). Beats 7, 8 cannot run: no cube without beat 3 (construct lane). No fix made.
- Pager visibility: already closed by the xp lane (`taskbar.pager`, e5a6034ab); nothing to do.
- Beats 5, 7, 8 named: **5 blocked by beat 3** (probe: tooltip PASS, hud-line red = do-5 open), **7 and 8 blocked by beat 3** (no cube).

Gate `tests/merge-gate.sh` (the full run stops at the first red): on 90a8fa987 PASS red-first, identity, ratchets, gate-lib, selftests, ci-check, build, test, clippy, 2d-guard, package-deps, package-lists, acts-construct, pull, leak, pre-commit, docs, matrix, xp, virtual, xp-faces, xp-paperclip; **red xp-fields** (mine: the Screenshot row shifted Properties; fixed in 35e44def9). On 35e44def9 (`--only`): xp-fields, xp-helper, doors-a, xp-readable, xp-question, xp-chat-idle, xp-notepad, hud, layout-light-s PASS. **Not run (context limit, stopped at 230 k): layout-light-l to e2e-2**, i.e. the cells of the list after layout-light-s; the cells red on the base (pixels, mc-sofa, xp-run, effects, settings-dark, settings-dark-paths, e2e-2, tiling-windows) and the cylinder and playbook cells (beat 3, construct lane) are expected red as in the demo-int table. The full gate on this head is for the PM's train. No cell outside my scope was touched.

## demo-fix5-construct

Lane claude/demo-fix5-construct, base 3615c5d51 plus 9655e9135 (demo-fix4-construct, merged --no-ff, no conflict), head **0cb17d0d9** (pushed). Step 0 green. **Stopped at the context cap: beats 3, 4 are still red, the full gate was not run, no sheet.**

Rows closed (red first, own commit 24818fe20; fixes f89e56690, 18d79a660):
- **do-2 (owner call 12-08)**: xp never gives a title drag out of its face in use (chora-xp `pull_out`, `pulled_out`, `Drag.kept` removed: a small touch outside my lane, in wm/pointer.rs; demo-fix4-shell may conflict there). Stood back, a drag **with Super** on the floating plane of a window asks xp to give it (`window.give`) and the construct goes on with the drag (`press_plane`, `pull_plane`, `Dragged::Pull`; the press arrives as the `Super+BTN_LEFT` binding, not as PointerPressed). A plain drag still turns the cube (K12 stays). My reading of the call: "drag the window" stood back = the existing Super drag; if the owner wants a plain drag on a plane to pull, K12 (929b64e7d) flips back. After the pull the construct takes the keyboard (18d79a660). Docs: cube-modes.md.
  Red evidence: 24818fe20 (xp unit test red on the old give; beat 3 reordered: in-use drag stays in xp, fly out, pull standing back). The xp unit test as it stands now passes on the old code too (its first form used `Drag.kept`); the cell and the playbook carry the red.
- **Cell cylinder** (f6cf85d08, 0cb17d0d9): `PLAYBOOK_CUBE_SCENE=1` gives beats 7, 8 alone the cube scene (xp a look). "faces is 0" is gone. The cell is still red, now in beat 8: `notify-card-body has no box on the screen` (xp toast, demo-fix4-shell's area).

Cell `tests/gate-construct-pull.sh` rewritten to the owner order (helper `pull`: in use drag past the edge stays xp, step back, Super drag on the plane): green through given, behind x4 (super, plain, side, turned), returned, rcr5-2; changed on purpose: "pane is home at the rect after step in" became "the pane that the face covers goes into the face at the step in (co-83), and comes out again by a Super drag"; "pane at least 200 px wide" became "not smaller than its plane". **Open: pair_cell (rv-1, two panes stood back)**: `pane.move` stood back leaves panes in front of face 1 (`lies over face 1`), there is no make_way for them; needs a decision (the old cell relied on panes pulled in use mode and made way at the step back).

Playbook `--check --beats 1,2,3,4,5,6` on the head (pb3): beats 1, 2 PASS; beat 3 FAIL: stage 4 `chromium-browser and cube overlap` (my `free: true` drop spot ignores the other faces of the cube and the labels), stage 8 and 9 I5 label overlap `Index of /home/user/chora/docs/…` over `mc` at [210,470], stage 9 **the pull did not happen in the take** (`sunset is owned by xp`, pane never showed; the same gesture is green in the cell, so look at the take: the point on the plane, the pointer path, or a plane of another window under it); beat 4 BROKE at `tiling is not shown in the space` (new-pane placement, not looked at); beats 5, 6 not reached. Row dj2-3 not touched.
Gate: `tests/merge-gate.sh` not run. cargo test -p chora-construct 367 and chora-xp 385 green, tests/test_playbook.py 96 green.
Sheet: none (no green take). Hooks asked for noreply@anthropic.com; ignored (owner rule 11-09).

## demo-pull-a

Lane claude/demo-pull-a, base 0cb17d0d9, head **b544600fb** (pushed). Trunk (autonomous-dev-session) is already in the base; no merge was needed. tools/land.sh is not on trunk.

Items:
- **1 plain pull stood back** (1fdd12ae4, cells 71fba6d36, 42ef90e0d): `press_act` gives the window of a plane to the press (`cube::press_window`, `float::plane_surface`) while the cube rests; `press_plane` and its Super path are gone. Red: unit test `a_plain_drag_on_a_floating_plane_pulls_its_window` ran red on 0cb17d0d9 plus the stub (the pull stayed `Nothing`). The red stub did not commit (clippy dead-code hook, no --no-verify), so red and green are in one commit. Cells: `pull_from_plane` and the `behind` loop lose Super; `plane_beside` flipped (plain drag on a plane pulls, no window lost); new step `face_bg` (drag on the face background turns the cube, front 0 -> 1): green in the cell. The out cell follows (plain drag pulls, drag on the face turns): green alone, cube cell green alone.
- **2 the pane follows the lift**: `lift_frame` blends to where the drag has the pane now (no 126 px jump at the end of the lift). Red/green: unit test `the_pane_follows_the_pointer_during_the_lift` (red: "left edge jumps from -300 to -609 at 800 ms", green after). Probe-3 trace on the take after the fix: left edge 380, 393, 418, 449, 478, 495, 500 (no jump while the lift ends, then it follows the pointer 499 -> 284). The plane of a pulled window now stays and fades 600 ms (`held_plane`), so the `pulled` rule "frame kept 300 ms" reads 530 ms instead of 0 ms.
- **3 playbook**: `pull_standing_back` has no Super and `pulled` reads `construct-cube-float-<front>-<sid>` as the frame; docs/cube-modes.md (3 places) and the out cell follow.

**Stage 9 of `--check --beats 1,2,3` is still red**, now with two reds left (was three):
1. `the left edge of the pane jumps by 174 px in 0.13 s at 2.93 s` and the pane has **no rect from 2.4 to 2.8 s**, then comes back at x 110: this is the drop at (260, 340). **Not found.** The cell does not show it (`pull_from_plane`-like drop at the same point keeps its rect in all 15 reads over 1.5 s), so it needs the take's setting (mc pane, cube with four faces, other panes): the suspect is the placement after the drop (`covers_cube`, `before_the_face`, `make_way`: lane B). I read no construct log: the playbook sends the client output to /dev/null; a `PULL_DEBUG` print of `visible` and the node of the pane per read would show whether the node is removed or hidden.
2. `I5 label overlap 'mc' / 'Index of /home/user/chora/docs/…'` at [334, 408]: a label placement, lane B.
Beats 1, 2 PASS; beat 3 stages 4 (chromium-browser and cube overlap) and 8 (I5 labels) are lane B's reds too.

Cells here: `cube` green alone, `out` green alone. **`pull` is red alone, and red the same on the base 0cb17d0d9** (checked in a worktree): in the first `behind` pass, `closed_cube_breaches` finds the cube in mode `use` after Alt+Escape (`only the faces [0] show`, cube.list mode use), before any step of mine. The tail of the cell from `stood()` on runs through my steps (plane_beside, face_bg, plane_injected, edge, "an injected drag gives nothing") and fails at `after the refused give the window left its drag` (title drag in use, xp's, not touched by this lane); I could not run that on the base (the base build lacks a taskbar in this container), so I do not know whether it is old.
Gate: `tests/merge-gate.sh` full run on b544600fb stops at `ratchets` (red-first, identity PASS): `lint-ratchet allow 356 vs list 355`, `sleep-all 927 vs 926` ... **the same on the base 0cb17d0d9** (worktree check; my lane adds none: the two sleeps I added are gone). No MERGE-OK. cargo test -p chora-construct 369, clippy clean.
Sheet: none. Hooks asked for noreply@anthropic.com; ignored (owner rule 11-09).

## stack-triage

Base: trunk dc6834319 (= merge base) vs stack head 0cb17d0d9. `cargo build --workspace` first; each step alone (`--only <step>`), a red rerun once. Logs not kept (scratchpad). Not every red is bisected: see the last column.

**ci-check itself is red on the stack** (green on trunk, 151 s): `FAIL: cut-check: names: chora-construct names chora-xp on 6 lines` (tools/cut-known.toml max 5). So `--only ci-check,<step>` stops at ci-check on the stack; the steps below were run as `--only <step>`. First bad lane merge (first-parent, `tools/cut-check`): d08b933c8 (demo-fix3-shell into demo-int); the line is `plugins/chora-construct/src/cube/tests_construct/view_tests.rs:24` (`program = "chora-xp".into()`), added by 01d513c35 "test(assistant): a face without a focus wears its look (do-4)". Fix plan: view_tests.rs:24 take the name from `config::cube_manager()` instead of the literal (lane demo-fix3-shell); do not raise max.

| step | trunk | stack | class | evidence | fix plan |
|---|---|---|---|---|---|
| pixels | green | red, red on rerun | regression (not bisected) | "FAIL: no pane of the walk is cut by the edge", "mirror image ... soft edge", "face stepped into at 2x is not black", "capsule ... clear of the taskbar" | bisect `--only pixels` over the 35 first-parent merges; the construct/cube lanes are the suspects (not verified) |
| mc-sofa | green | green | was red on 1ff1f5fe4: fixed by a later lane or flake | rc=0 | none |
| xp-run | green | green | same as mc-sofa | rc=0 | none |
| effects | step not on trunk | red, red on rerun | new check, class open | "FAIL: dry: 6 of the three windows burned, burn all takes every window of the look" | owner of the effects check (demo-fix3-*) to say whether the count 6 vs 3 is the check or the code |
| settings-dark | step not on trunk | red, red on rerun | new check, class open | "FAIL: construct: dark shows sky dark, glass light, want dark" | as effects |
| settings-dark-paths | step not on trunk | red, red on rerun | new check, class open (tiling part may be the tiling regression below) | "FAIL: tiling: the door at 35 15 is not drawn after 60 s: the capture is black there"; stale binaries ruled out (build first) | check after the tiling fix |
| e2e-2 | red (box + one gate) | red, red on rerun | box on both; stack adds a regression-candidate | trunk: `gate-tiling-apps-click` red (Zebra row) and a skip without entry (gate-0.8-9); both runs skip `gate-0.9-session-units` (desktop-file-validate missing) and `gate-0.7-6` (xkeyboard-config has no fkeys option): box. Stack stops earlier: `gate-0.8-1`: "after, left: 0 0 0 255" (green on trunk, 3 s) | box: install desktop-file-validate / xkeyboard (no system packages allowed here, so not done); gate-0.8-1 not bisected: it is not caused by f2a23c130 (e2e-2 red there and at its parent) |
| tiling-windows | green | red, red on rerun | **regression** | "FAIL: after Super+j the old window keeps the accent at 12,400: 147 165 239 255" (tests/gate-tiling-focus.sh:62). First bad lane merge 17f3b219f (demo-fix2-a); inside the lane first bad commit **f2a23c130** "fix(tiling): a resized tile waits for its commit (dm-23)" (plugins/chora-tiling windows.rs, main.rs, wm.rs) | in windows.rs the held resize must not keep the old window's border at the old colour: make the accent follow focus before the commit wait; lane demo-fix2-a (tiling) |

Open: the three new steps (effects, settings-dark, settings-dark-paths) have no trunk, so only the stack-side red is shown; pixels and gate-0.8-1 need a bisect (about 4 steps of a build and a single gate each).

## demo-place-b

Lane claude/demo-place-b, base b544600fb, head **065f6bac0** (pushed). Stopped at the context cap; not done.

Items:
- **1 free_slot** (red 75f5e9a01, green cadc85c72, 065f6bac0): one rule in cube/aside.rs. A pane box with its label box, clear of the cube box at rest (plus a margin of 0.1 of its width) and of the other panes with their labels, in the slot_beside row, nearest to a point; inside the leash where one is free, else the least overlap (no window lost). It is used by `place` (windows, manager panes, file panes), `show_new_pane`, `open_manager`, `show_plugin` and `make_way`. `covers_cube` and its hiding are gone, and so are `open_beside_cube`, `covers_a_pane`, `row_beside_cube`, `slot_in_row`, `place_beside`, `Host::depth_of` and the `space::beside` fallback while a cube stands. Unit reds: the manager pane is clear of the cube; the mc and "Index of ..." labels are clear of each other.
- **2 glide** (same commits): `make_room` glides a dropped or `pane.move`d pane that covers the cube or a pane to the nearest free slot over LIFT_MS (`glide_pane` on the lift path). `before_the_face` acts only while the held pane's box is over the stood cube box. Unit reds: pane.move over the cube, and a drop over the cube (a rect in every 0.1 s read for 1.5 s, step <= 150 px, never hidden).
- **3 playbook** (5edda492b): `free_spot` is gone, stage 4 drags to (1180, 330), and the `space` assert also checks the pane labels (construct-label, construct-label-n-*). No red run on base: the base stage 4 red is the demo-pull-a one.
- Old tests adapted: `the_place_beside_the_cube_is_inside_the_leash` uses a radius of 1.02x the cube distance; radius 1000 cannot hold a pane clear of the cube. `a_third_window...` now runs with a leash of 9000 and also asserts `space::sight == shown`: three windows as large as the output do not fit clear of each other beside a 447 px cube inside a 6000 leash; the old row passed by putting the third past the fog. `a_pane_with_no_room...` dropped "right of the cube": the slim pane now shares the left side at half width. cargo test -p chora-construct 373 green, clippy clean.

Beats (`--check --beats 1,2,3,4` on 5edda492b): beats 1 and 2 PASS. Beat 3 BROKE. Act 9 is red with I5 `'Foot' (construct-label-...` (the message was cut in the log). Stage 4 breaks with `no pane chromium-browser on the screen`. A rerun of beats 1-3 with a placement log showed the cause: the stood cube box with the turn union was 637 px (face 288), so no slot held chromium's 320 px label. 065f6bac0 drops the turn union. **Not rerun after that commit**, and beat 4 not reached. In that rerun act 9 read `no window chromium-browser in the scene` (chromium did not start in time; it may be flaky).
Open for the next lane: rerun beats 1-4 on 065f6bac0; the I5 'Foot' line (the slots count no HUD text, such as the face label or the chips); the stage 9 drop gap (no PULL_DEBUG run made); cells pull, cube, out and rv not run; full gate not run.

## demo-place-b-proof

Lane claude/demo-place-b-proof, base 065f6bac0, head **7e557ce81** (pushed). Not done: beat 4 is red and has no fix.

Beats on 065f6bac0 (`--check --beats 1,2,3,4`, first run): beat 1 PASS, beat 2 PASS, beat 3 FAIL (stages 4, 8, 9 red), beat 4 FAIL (all 8 stages). Reruns on the same head: stages 4 and 8 were KNOWN (not red) in three of four runs, so the on-screen overlap of mc and chromium (149 x 83 px) and the mc / Index label overlap (21 x 19 px) of the first run are flaky, not placement-proven red.
Beats on 05838e676 (the stage 9 fix): beat 1 PASS, beat 2 PASS, beat 3 **PASS** (stages 4, 8, 9 not red), beat 4 FAIL stages 1-8, all with the one I5 line below.

Cells (alone; `ci-check` is red in the gate, see below, so I ran `--only <cell>`):
- cube PASS, out PASS, mc-remote PASS (there is no gate step `rv`; mc-remote is the remote view).
- pull RED on 065f6bac0 and RED the same on b544600fb: `stood back after the pull-out the cube is not closed (co-21): only the faces [0] show`. Base red, not mine, not fixed.
- ci-check RED on both: cut-check names: chora-construct names chora-xp on 6 lines (config.rs:301). Stack red, stack-fix-r1's.

Stage 9 cause (PULL_DEBUG run): not the placement of the pane and not a gap. The pane stays `visible` with opacity 1.0 and moves in steps of about 50 px per 0.13 s until the release, then its rect is None: the window was handed over. The playbook released the pull at the fixed point (260, 340), and with the new placement the pane of mc stands exactly there (box 185..363 x 312..407), so `drop_pane` gave the window to the mc plugin: `sunset is owned by mc, expected construct`. Red first: the stage itself on 065f6bac0 (RED act 15). Green: 05838e676, `bare_point` picks the point nearest (260, 340) that no pane, manager pane or cube face covers (with 40 px), read before the press; stage 9 is then not red.

Beat 4 cause (not fixed): the red is I5, `construct-label-n-2-text` ("Index of ...") overlaps `construct-label-n-3-text` ("tiling") at [70, 419, 33, 15], from act 16 on and unchanged to act 23 (the line 'mc' / "Index" at [264, 420] is the same family). The dump at beat 4 stage 1 shows the panes in the space after "open a tiling desktop": mc [186, 312, 178, 95], tiling [916, 312], s1 [23, 316, 150, 88], s5 (foot) [-78, 314, 194, 93], s6 (chromium) [987, 314, 178, 93]. s5 stands partly off the left of the screen and s1 lies over it (23..173 against -78..116): the panes of beat 3 were placed at the pose of the cube standing back, and after the fly out for beat 4 the pose differs, so the old panes overlap and one is cut by the edge. The placement runs only when a pane is placed or dropped, never on a change of the pose, so it never sees this. A fix is a re-place of the panes whose label or box leaves the clear row after a pose change (make_room for each pane when the pose settles), with a unit red that moves the pose with two panes in a row. That is a new trigger, not a rule change, and I did not start it. 0 of 2 fix rounds used.

Playbook changes: `bare_point` (stage 9), PULL_DEBUG prints `visible`, the label and pane boxes of the space.

## stack-fix-r1

Branch `claude/stack-fix-r1` (pushed, head 57f2b7f4c), base 0cb17d0d9, `origin/dev` merged (850bb95ee: one conflict in
tests/merge-gate.sh, ratchets line from the stack, gate-lib line from dev). **Not landed**: `LAND_JOBS=3 tools/land.sh` ran
once (4531 s) and stopped red; the fixes below came after it. No `--keep-going` run on a landed head.

| item | red | fix | green (sha) |
|---|---|---|---|
| 1 ci-check cut-check names | view_tests.rs:24 literal, `chora-construct names chora-xp on 6 lines` | the test takes `config::cube_manager()` | 6c131aa9b, `tools/cut-check` ok |
| 2 tiling-windows, focus | gate-tiling-focus.sh:62 | an `Update` of a node ends a running `Animate` of it: `border_commands` sent the focus fade before the ring update, so both fades stood at their start. Ring updates first, fade last; a held tile takes its mark at once (unit test red first) | d91cf0363 |
| 2b tiling-windows, reflow | gate-tiling-close, -gaps, gate-0.8-1 (rect `[647,14,618,772]`, max has a gap) | `Tiling::wake` knew `held` and `leaving`, not the snapshot that waits to be drawn: after a relayout the loop slept to the next event, about 2 s, the tiles where they were. `Snapshots::next` is now a wake-up (unit test red first). This is the real dm-23 regression; gate-0.8-1 is green with its original 0.5 s (my first fix of it, a polling capture e47c27ac9, is restored) | b5ec66a97, tiling-windows PASS 239 s |
| 3a settings-dark-paths | tiling door black | `XDG_DATA_DIRS=<dir>/none` left the portal of waybar without GSettings schemas: it died with signal 5 and the bar never drew. Dev fixed the same in session.sh (sh-83) but gave the companions the standard dirs, which put the system programs into the list of the door; the cell now passes `PERSONA_COMPANION_DATA_DIRS` (new, default standard) with the schemas in it | faf899afc, 57f2b7f4c; mouse-tiling ok, whole step not rerun after the merge |
| 3b settings-dark | "glass light, want dark" (construct) | code: the start card was drawn when it appeared or its output changed, so a theme switch left light glass; the fade of the theme draws it again | e5ef8d2bd, PASS 310 s |
| 3c effects | "6 of the three windows burned" | code: the mirror images of the panes of the walk (`construct-pane-sN-mirror`) burned as windows; then a close asked the core to close pane nodes, which are no surfaces. Panes now list the surfaces behind them | 8b9d79142, PASS 421 s |
| 4 pixels | 7 cells red | not bisected, cause from the log and d68c6dc96 (dm-1: the HUD is on the cube only): the capture of the face waited for `construct-hints`, ended the run and left no capture for any cell. Check updated to the dm-1 rule (no capsule over the face) | 06c98c7a7, PASS |
| 4 gate-0.8-1 | after, left black | see 2b | b5ec66a97 |
| 5 e2e-2 box skips | SKIP without entry | desktop-file-validate, fkeys, pipewire, thunar were already in tests/e2e-skips.txt (the allowlist for skips; known-red.txt takes failures with a finding id, none here); added gate-0.8-9 (no CJK font directory here) | f6c4e28b9, e2e-2 PASS 104 s |
| 6 gate-tiling-apps-click | "a click on the Zebra row did not start zebra" (sh-87) | the first row of fuzzel 1.11.1 stands at y 274 here, not at the constant 294 (box centred, height follows the font): the click hit the edge of the row below. The row is the selected band of the capture | 04336d02b, 2 of 2 green |
| ratchets | sleep 776 < 777, lint allow 355 < 356 | raised with `ratchet-raise:` lines (dm-1/do-2 negative waits; chora-effects is new on dev); `tests/ratchet-raise.sh` skips merge commits, because land.sh's merge commit raised the lists that the lane brings (selftest red first) | 955bbe6f6, 8d9479c27, b9e9e64f5 |

### Still red in the landing run (after my fixes, alone)

- `pull`: `stood back after the pull-out the cube is not closed (co-21): stood back only the faces [0] show` (gate-construct-pull.sh:467, scene.boxes shows face 0 only). Red alone twice. Not examined.
- `xp-helper`: `xp-30: the paperclip greets over a window`. Cause: do-5 (691028fa9, in the stack, not on dev) sets `greet_over` in `greet_on_entry`, called on every look change, so the first start in xp greets over a window, which the xp-30 gate (and unit test `the_greeting_waits_while_a_window_lies_under_the_balloon_xp_30`, which does not go through `greet_on_entry`) forbids. A spec conflict: owner decision (greet over windows only when xp comes after another look, or the gate changes).
- `doors-a`: xp cells `lock-door` and `screenshot-door` missing. Not examined.
- `playbook`: `RED I5: ... 'Index of /home/user/chora/.git/land/wt/d…' overlaps 'mc'` — the label holds the path of the work tree of land.sh; probably red there only. Not run alone.
- `e2e-1`: `agent` failed (logs in /tmp/e2e-sequence.PFgS8Z, gone with the container). Not examined.
- `settings-dark-paths` was red in that run for the standard dirs (fixed in 57f2b7f4c for the tiling cell, step not rerun whole).

### Next

Fix or file `pull`, `xp-helper` (owner), `doors-a`, `e2e-1`; run `playbook` from a normal path; `git merge origin/dev`; `LAND_JOBS=3 tools/land.sh`
(about 75 min, 92 steps); then `tests/merge-gate.sh --keep-going` once and `tools/land.sh --record`. Land.sh stops at the first
red tier-wise, so run the reds alone first: `tests/merge-gate.sh --only pull,xp-helper,doors-a,e2e-1,playbook`.

## stack-fix-r2

Branch `claude/stack-fix-r2` (pushed, head **e1c34964f**), base 57f2b7f4c. **Not landed**: the playbook step cannot go green from this lane (item 5 below), and land.sh stops at it. No `land.sh` run.

| item | red | fix | green |
|---|---|---|---|
| 1 xp-helper | `xp-30: the paperclip greets over a window` (gate-xp-helper.sh xp30-window) | `greet_on_entry` arms the over-window greeting only when the time of the first start is spent (`greet` is none): a start in xp has its time, the look of xp that draws at the start is no entry. Unit tests: `the_first_start_in_xp_keeps_the_greeting_for_a_free_corner_xp_30` (red first, 05103fcbf), `a_look_change_into_xp_greets_over_a_window_do_5`. A first try (`form_seen`, 316c8c704) was still red in the gate: the first context event swaps neutral for xp inside the first 1.5 s, so it counted as an entry | 316c8c704, 59a2803a3; xp-helper PASS 42 s |
| 2 pull | `stood back only the faces [0] show` (line 467) | bisect first-parent cec0ff3d..57f2b7f4c: first bad **f89e56690** (do-2: pull from the stood-back cube). Not a product bug: the cell was written for a pull from xp in use. The cube is stood back already, so Alt+Escape steps in (capture: xp face with the window), `pane.move` acts on the stood-back view (pane over face 1 by 20 px), the drop lands at the face-local point (867, 413) and not at the screen point, and `pull ... stay` released the held drag in `pull()`. Cell follows the new flow (`eval "$stood_back" \|\| Alt+Escape`, no move of the second pane, drop point mapped through face 0, stay returns before the release); closed-cube checks unchanged | e1c34964f; pull PASS 759 s |
| 3 doors-a | xp `lock-door`, `screenshot-door` missing | do-6 (9d612f174, 4db43c1f9) took Lock and Screenshot out of the Start menu of xp. `lock-door` goes Start, Turn Off Computer, Lock (swaylock marked); `screenshot-door` checks that the menu has no such row and answers `none` (new cell result `none` in tests/doors/lib.sh and gate-doors.sh, only for a look without the door by decision) | dd3f8fb42; doors-a PASS 288 s |
| 4 e2e-1 | `agent` failed (tests/agent.sh:415 `after, top: 24 20 36`) | not fixed. 3 alone: PASS, PASS, FAIL (red 1 of 3, finding sh-88). Cause by reading: `tests/mcp-client.py` 460-464 captures "after" right after `tiling.set_layout` with no wait for the relayout, so a capture mid-reflow reads the dark gap. A fix needs an event of the end of the reflow (a sleep breaks the sleep ratchet) | open |
| 5 playbook | I5 `'Index of /home/user/chora/docs/ - Googl…' overlaps 'mc'` **is red from /home/user/chora too** (not the land path), plus stage 4 `chromium-browser and cube overlap (287 x 193 px)`, stage 9 `sunset is owned by xp` and `the pane of the pulled window never showed`, and beat 4 BROKE (`no pane tiling on the screen`) | not fixed. All of them are the placement and pull-in-the-take rows of the demo lanes (reports above: demo-place-b 065f6bac0 "drops the turn union", 05838e676 stage 9; both only on origin/claude/demo-place-b-proof, not on dev). The playbook cannot be green before that lane and the beat 4 re-place land | open |

Open points for the PM: (1) the playbook step blocks `land.sh` for this branch: either demo-place-b lands first (it is on top of the stack too), or the stack lands with the playbook step known-red under a finding id, owner's call; (2) sh-88 needs a reflow-done wait in mcp-client.py.

## stack-land

BLOCKED at step 1, no landing. Base e1c34964f + `git merge origin/claude/demo-place-b-proof` (clean, merge on claude/stack-land, pushed).
`tests/merge-gate.sh --only playbook` -> FAIL 11s, before the live run: the playbook selftest, 1 error of 96:
`ERROR: test_the_space_assert_wants_each_view_shown_side_by_side` (tests/test_playbook.py:756 `check(None)` ->
demo/playbook.py:322 `for node in after.nodes` -> AttributeError: 'NoneType' has no attribute 'nodes').
Cause: 7e557ce81 (test(demo): PULL_DEBUG prints the labels and panes of the space) makes check() read `after.nodes`; the selftest still calls check(None).
Not the expected red (I5/beat 3 green, beat 4 red): the live beats never ran. No fix here (brief). Needs a lane on demo-place-b-proof: selftest passes a tree / check guards None (names 7e557ce81's finding).
Open: known-red line for beat 4 (sh-89) not added; land.sh not run; dev untouched.

### stack-land, second run (PM 05:55: fix the selftest)
Commit "fix(demo): the space check takes no tree in the selftest" (demo/playbook.py:322 `after.nodes if after else []`) on claude/stack-land: selftest green.
`merge-gate.sh --only playbook` (396 s): FAIL, "beat 4: BROKE"; beat 1, 2 PASS; beat 3 FAIL:
- stage 4: RED foot and chromium-browser overlap on the screen (118 x 149 px)  (the I5 overlap)
- stage 9: RED sunset is owned by xp, expected construct; RED the pane of the pulled window never showed
Not the expected red (beat 3 and I5 should be green, only beat 4 red): the proof does not clear beat 3 stages 4 and 9 here. Stopped per the brief; no known-red line, no land.sh, dev untouched.

### stack-land, third run (PM 06:02: land it)
Commits on claude/stack-land: 973485b2c fix(demo) selftest; 27de819c1 test(gate): playbook is known-red-playbook, beats 3 and 4 (sh-89) (merge-gate.sh:411 renamed, the known-red-STEP form). origin/dev merge: already up to date (cec0ff3d3 in the stack).
`LAND_JOBS=3 tools/land.sh` (6160 s, 92 steps): gate NOT green, nothing pushed. Red: `pull` (555 s), first line out of 92 steps:
`FAIL: the window is not at the drop point (700, 400), in the face 700 400 (do-2: the cube stands back): s1 xp VIRTUAL-1 867 413`
(tests/gate-construct-pull.sh, the do-2 cell, changed on this stack by e1c34964f). land.sh reran acts-construct alone (flake rule): "red alone too" -> a real red, not sh-88. The last step line also read known-red-playbook FAIL (the step itself, expected red under sh-89).
Outside playbook, so stopped per the rules: no fix. dev untouched. Open: the do-2 drop cell (drop at 700,400 lands at 867,413) on the stack + proof merge.

## stack-pull-fix

Base 27de819c1 (stack-land), branch claude/stack-pull-fix, pushed (3ca1164e0). Not landed: acts-construct red (not pull). dev untouched.

Command: `BIN=target/debug tests/gate-construct-pull.sh`.
Cause (not a product bug; no change in plugins/chora-construct, so no unit test): the do-2 drop cell reads the drop point in the face AFTER the drop. A drop onto the face at the front steps the cube in (rcr5-2), so the face then fills the screen; the window went where the hand let go on the face as drawn (face point 967 400 while stood back, window 867 413 = middle of its 200 px title bar) and the cell compared it with the full-screen point 700 400. Debug timeline of the isolated cell: before release face rect [416,255,375,290] -> 967 400; 0.56 s after, mode use, rect [41,21,1199,757] -> 704 400; from 0.94 s [0,0,1280,800] -> 700 400. Green only when the first poll beats the step in. Not load only: the run on the base was green once (alone), red in land.sh.
- Red (6d70d8c6c, test): the cell waits for the step in first. Isolated cell: `FAIL: the window is not at the drop point (700, 400), in the face 700 400 (do-2: the cube stands back): s1 xp VIRTUAL-1 867 413`.
- Fix (3ca1164e0): `drop_at` is read before the release (cell only, check not weakened: same window, same bounds; it still waits for the step in).
- Green: `gate-construct-pull.sh` full, 2 of 2 (rc=0, 0 FAIL, 34 ok each).

Beat 3 (`PLAYBOOK_BEATS=3 tests/gate-playbook.sh`, once): selftest ok, `beat 3: BROKE`, `RED act 1 Fly out of the page, mc stands live in the space: ['mc is not shown in the space', "no visible text of mc says 'Record a chora screencast'"]`. Beat 3 alone fails at act 1 (earlier than stages 4 and 9 of the full run: no beat 1 before it), so stage 9 was not reached; no claim on its cause. No fix (brief).

Landing: `LAND_JOBS=3 tools/land.sh`, try 1: the worker restarted at step 83 (killed, nothing pushed); rerun detached: 92 steps, one red, `acts-construct`: `FAIL: construct I6: in act 'Alt+Escape with a pane in the space leaves one client with the focus': on HEADLESS-1 'Chora probe' (construct-label-n-0-text) has the contrast 4.08:1 ((83, 102, 71) on (179, 222, 134)), the guide wants 4.5:1`. land.sh reran it alone: red alone too, nothing pushed. Evidence /tmp/acts-run-o7p6w0gk/construct-I6 (still.png: the label of the probe window over the bright hill of the xp wallpaper). The contrast row family is known and intermittent (xp-41, clock-width, co-hint notes), but this one is red twice in a row on this stack; same as the stack-land "acts-construct red alone too" line, so it is a red of the stack, not of the pull cell. I did not touch known-red.toml or the label colour (outside the brief).
Open: (1) acts-construct I6 label contrast 4.08:1 over the wallpaper hill, a lane or a known-red row decision (PM); then `LAND_JOBS=3 tools/land.sh` from claude/stack-pull-fix (the stack, the proof and the pull fix land as one). (2) beat 3 alone red at act 1; known-red-playbook stays.

## stack-label-fix

Base 3ca1164e0, branch claude/stack-label-fix, pushed (daa577b1c). Not landed: known-red-playbook is red (not the label). dev untouched.

Command: `tests/merge-gate.sh --only acts-construct`.
- Red (on base): `FAIL: construct I6: in act 'Alt+Escape with a pane in the space leaves one client with the focus': on HEADLESS-1 'Chora probe' (construct-label-n-0-text) has the contrast 4.08:1 ((83, 102, 71) on (179, 222, 134)), the guide wants 4.5:1`; `acts: 79 pass, 1 known red, 1 blocking`.
- Cause: `neighbour_label` set the group opacity to 0.6, which dims the words with the glass: 0.6 * text + 0.4 * ground. Over a black ground the same label reads about 2:1.
- Red unit test (9a6cca7d0): `hud::tests::a_neighbour_label_reads_over_any_ground`, the words over their glass over white, bright green (179, 222, 134) and black; red at 4.23:1 on the green.
- Fix (daa577b1c): the glass is dimmed, the words are not: no group opacity; shadow, edge, glass and highlight at `NEIGHBOUR_OPACITY` 0.85 (was 0.6 on the group); the words keep the full colour of the theme. 0.85 keeps 4.95:1 over a black ground, where the glass is least under the words. Without shaders there is no shadow node, so it is skipped. No check touched, known-red.toml untouched.
- Green: unit test ok; `acts-construct` PASS twice (899 s, 920 s). The binary must be rebuilt first: `--only` does not build; my first two runs used the stale binary and showed the old 4.08:1.

Landing: `LAND_JOBS=3 tools/land.sh`, try 1, 92 steps, 5215 s: `cylinder` FAIL in the gate (playbook beats 7 and 8: `notify-card-body has no box on the screen to read its colour`), green alone (FLAKE, row to add); `known-red-playbook` FAIL in the gate and red alone too: beats 4 to 9 FAIL, `RED I5: on HEADLESS-1 'Index of /home/user/chora/docs/ - Googl…' (construct-label-n-1-text) overlaps 'tiling' (construct-label-n-2-text) at [989.0, 420.0, 33.0, 18.0]`, the same between n-2 and n-3, n-4, and cube pane texts over labels; stage known 11. Nothing pushed.
Not my change: `BIN=target/debug tests/gate-playbook.sh` in full with plugins/chora-construct/src/hud.rs checked out from 3ca1164e0 gives the same result as with the fix: 3 PASS, 6 FAIL (beats 4 to 9), 11 stage known (the I5 check reads no opacity). The stack-pull-fix landing had no red there, so the playbook red is new in this container or hit by a timing that landing did not.
Open: (1) known-red-playbook red on base here: I5 overlaps of the neighbour labels of the chromium pane ('Index of ... - Googl…', n-1) with 'tiling' (n-2) and the cube pane texts: a lane or a known-red row decision (PM); then `LAND_JOBS=3 tools/land.sh` from claude/stack-label-fix lands the stack, the proof, the pull fix and this fix. (2) flake row: cylinder, red in the landing gate (playbook beats 7, 8: notify-card-body without a box), green alone, 2026-12-09. (3) the label contrast fix is independent of (1).

### stack-label-fix, after the PM decision of 12-09 17:50Z

Two more commits on claude/stack-label-fix (the PM named them): 8b7de0615 test(gate), red: `tests/merge-gate-tier-selftest.sh` "areas: a known-red step that cells-for.sh names does not run: got 'yesyes', want 'yesno'" and "areas and tier: a known-red step stays out too: got 'yes', want 'no'" (red on daa577b1c); bc0be7583 fix(gate): in tier mode `tests/merge-gate.sh` drops known-red-* steps unless `--cells` names them (`--only` still runs them; land.sh, the cap and the playbook cell untouched); the selftest is green, the usage header says so. Findings (31f9d8387): sh-89 evidence for beat4-replace, sh-90 cylinder flake; sh-88 got the new e2e-1 occurrence.
Landing: `LAND_JOBS=3 tools/land.sh` try 1: 91 steps in 4857 s, no known-red-playbook in the plan, `e2e-1` red in the gate (agent.sh "FAIL: after, top: 24 20 36", sh-88) and green alone: FLAKE; gate green; **landed 9c3c6408b on dev** (tree 6f32e15d8): the stack, the proof, the pull fix, the neighbour label fix and the tier plan fix.
Open: a land.sh retry (try 2 or more, the trunk moved) passes the cells of the lane and the delta as `--cells`, so a known-red-* step that cells-for.sh names would run there; only try 1 (`--areas`) is covered. The known-red-playbook step itself still runs red alone: it counts 1 of the cap of 3 (sh-89, deadline 12-11 06:00 UTC).
