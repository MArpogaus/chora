# beat5-xp: demo beat 5 "Cube to xp", acts 24 and 32 (rc 11, F7)

Lane claude/beat5-xp, base 6e26ad643 (dev). **Landed 15574328a on dev** (gate green, 58 steps, 3864 s, `LAND_JOBS=4 tools/land.sh`, try 1; the matrix step was red in the gate and green alone: flake row sh-85).

## Command
`BIN=target/debug PATH=/root/.local/bin:$PATH python3 demo/playbook.py --beats 1,2,3,4,5` (about 25 min; run it in the background, it outlasts a 10 min tool call).

## Red on dev (base 6e26ad643)
```
beat 5 Cube to xp: FAIL
  stage 1 Drag the terminal onto the xp face and step into it: FAIL (known I2,I6 ...)
    RED no node hud-line
  stage 9 Rest on the speaker in the tray: FAIL (known I6 ...)
    RED the tooltip says None, expected 'Volume 40%'
```
Both red on dev as on ac49a4c88; neither is placement.

## Green after the fix (head e78f7916c)
```
beat 1 Morning: PASS    beat 2 Start the screencast: PASS    beat 3 Fly out to construct: PASS
beat 4 A tiling desktop by voice: FAIL   (red on dev, sh-89, lane beat4-lay-r2; ignored by the brief)
beat 5 Cube to xp: PASS  (stages 1 to 9 PASS)
```
Beat 0 (static, pop, flight, pace: take metrics) stays FAIL as in the red run.

## Causes (three, two in the product, one in the playbook)
1. **Act 32, the tooltip (product, xp-62).** In a face of xp the work area of the physical output holds no taskbar (the bar is drawn on the face), so the paperclip stood at `[1190, 608, 80, 104]` over the tray `[1152, 690, 128, 30]`: it covered the clock and the pointer at the middle of the speaker `(1196, 705)` lay in the box of `hud-figure`, which takes the clicks. The speaker saw no `PointerEntered`, so no `xp-tooltip`. Found with a probe copy of the playbook (queries after the hover) and the capture `tail.png`. The fix already existed: demo-fix3 wrote it (red 573d4c720, fix 90a8fa987 on claude/demo-fix4-shell) and it never reached dev. I took both commits (cherry-pick -x; the red test is red on dev code: work area `720` instead of `690`). The figure now stands at y 578.
2. **Act 24, the greeting balloon, first reason (playbook, b5-1).** The paperclip greets once per state, at the first look of xp (do-5, file `state/chora/assistant-greeted`). The HUD wears the look of its face (do-4), so the cube of xp that beat 3 opens shows xp first and spends the greeting (log of chora-assistant, temporary DBG lines: `greet_on_entry` pending=true, `greet_step` fired, `greeting_gone` 6 s later, all in beat 3). When beat 5 asserts the balloon at its own entry into xp, `assistant-greeted` exists. New playbook step `forget: greeting` (unlinks the file of the state home of the services after the cues before it ran), first step of beat 5 stage 1. The assert on `hud-line` is not touched.
3. **Act 24, the greeting balloon, second reason (product, xp-63).** With the file gone the greeting fired (`greet_step` due, covered=false) and 1.3 s later `settings.set hud: xp` (a step of beat 5) ran `replace_assistant`, which builds the figure again and drops the balloon; `redraw` (change of the look) says the sentence again with `say_again`, `replace_assistant` did not. Probe: `hud-body`, `hud-figure`, `hud-rows`, `hud-state` present, no `hud-line`, no `greeting_gone`. `replace_assistant` now ends with `say_again` (before the badge and the row, after the card is back).

## Commits on claude/beat5-xp (red before fix)
- 3ceea4820 test(playbook) b5-1 red (two tests in tests/test_playbook.py) , 2f94e304b fix
- d4658b7d5 test(assistant) b5-2 red, d7c9712b5 fix (from 573d4c720 and 90a8fa987)
- 6fb108705 test(assistant) b5-3 red, e78f7916c fix

`cargo test -p chora-assistant` 288 passed, `tests/test_playbook.py` 100 OK. The temporary DBG logging in voice.rs was reverted before the commits (the diff of the lane has no eprintln or log line).

## Open points
- The matrix step of the landing gate was red once and green alone: `xp-window: Super+Return of tiling opened no second tile beside xp` (sh-85 row added).
- Beat 4 is red in this run (sh-89, beat4-lay-r2); beat 3 was green in this run and in two of the probe runs, so the flake of beat 3 in earlier runs is not from this lane.
- The `forget` step resets product state of the take (a fixture, as a first morning in xp has not greeted). If the owner wants the greeting to be seen in beat 3 (the first look of xp in the story), the assert belongs there and the balloon is gone by the end of that stage (a window opens under it); not done, no assert weakened or moved.
- A figure that already stands when the camera steps into a face is not lifted by the fix of xp-62 (it applies when the figure is built); the take builds it again with `settings.set hud: xp`.
