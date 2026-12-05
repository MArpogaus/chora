# mc-volume (RC bar "volume reachable" by mouse and keys; mc-72, mc-74)

## r1

Lane: cloud, branch claude/mc-volume-r1, base 9be27cade, merged mc-remote-r2 f1ee113f0 first (923d50508; one conflict, the step list comment of tests/merge-gate.sh, kept both lists). Step 0 green (`cargo check --workspace`, `--only ci-check`, `cargo build --workspace`). Head 4dd478c86, pushed.

| item | red | fix | gate cell |
|---|---|---|---|
| mc-72 MAJOR | 20173efda | 9ac63c9dc, 3da9b485b (lint allows out) | gate-mc-remote `volume-mouse` at 1280x800 and 1920x1080 |
| mc-74 MINOR | 7ba6d7b53 | 4e5867d4f | gate-mc-remote `window-back` at 1280x800 and 1920x1080 |

Follow-ups of the same change: e927887cf (tests/cells-all.txt lists gate-mc-remote, which the merge of mc-remote-r2 had left out; shard-selftest was red on it), 4dd478c86 (cell volume-door of tests/doors/mc.sh asked a set-mute after a click on the door; it now opens the level control and clicks Mute).

### mc-72: what was red and what is now
Red on the head (cell volume-mouse): a click on the Volume door flipped "Volume 50%" to "Muted" and opened nothing; no mouse path set a level. The wheel over the door already stepped by 5 per notch (rpx1-15) when the scroll is a notch of 40 px or more. The swarm's "scroll leaves the level" was not reproduced at that size: the persona's scroll is a touchpad-style one, and rmm2-3 and rmm3-4 (unit tests) keep a move under one notch from stepping on purpose, so the cell asks one notch (40 px) and I left that rule alone. If the PM wants a few pixels to step, that is a change to those two tests, not a bug of the control.

The fix (plugins/chora-mc/src/level.rs, new): a click on the Volume door opens a level control over the end of the column, in the styles of the page and no widget: the level in `margin` at the left (`50%`, or `Muted`), the word `Mute` (`Unmute` while muted) at the right with the usual hover bar, and under them a hairline track in `faint` whose fill in `text` (`muted` while muted) ends in a 2 by 14 pixel bar. A click or a drag on the track sets the level in steps of 5, a wheel over the box steps as over the door, a click on Mute mutes and unmutes. A second click on the door, a click elsewhere, a page turn and Escape close it. The door words keep following the mixer, and the volume keys and the keys on the door (Left, Right, Return, Escape; mc-68) work as before. mc now subscribes to `pointer.moved` for the drag; a drag needs it and nothing else read it.

Cell volume-mouse asserts, in this order, at both sizes: the door says 50%; a wheel of one notch over the door raises and lowers by a step; a click opens the control (node `mc-volume-ctl-track-hit` has a rect) and calls no `wpctl set-mute`; a wheel over the control steps; a click at 80% of the track sets 80% and the fill is 80% of the track wide (pixel width within 2%), and the pixel on the fill is brighter than the pixel on the track after it in the capture; a drag from 20% to 60% ends at 60%; a click on Mute sets Muted and a second one sets the level back; Escape closes the control and the page stays; a click on the door opens it and a second one closes it. Keys unchanged: doors-keys, foot-keys, foot-typing, chat-esc and programs-click of the same script stay green.

### mc-74: what was red and what is now
Red on the head: the page of a window in the left column (foot, started by the Programs door) had no footer line, so the page's Back (`← 6  Overview`, the footer-prev content) was gone; Esc was the only way back. mc.yaml rules put `prev` in the footer for `@page` scenes only. The fix adds `@app` to both rules (default and the studio preset): the window page now has the same item as a page, at the left edge of the window, one footer line under it (the window gets that line from its height). Cell window-back: the agenda has a Back; the page of the window has one whose rect is on the same row and height as the agenda's, with ink in the pixels of its hit; a click on it shows the page before and the window stays (state.get still lists it); Right comes back; Escape still goes back from the window (the keyboard stays on the page after a door start, mc-65). Unit test `the_first_rule_wins_by_content_kind_and_scene` now names `prev` in the footer of an app. docs/mc-style.md names both.

### Captures (1280x800 and 1920x1080, before on 7ba6d7b53 with the fix reverted, after on the head)
In the lane's scratchpad, not pushed (the rule of this lane lets claude/session-log change only this report and the two rows): /tmp/claude-0/s/564522135885/scratchpad/cap/
- mc-72-volume-click-before-{1280x800,1920x1080}.png: after a click on the door, the door reads "Muted".
- mc-72-volume-click-after-{1280x800,1920x1080}.png: the level control open at 50%.
- mc-72-volume-80-after-{1280x800,1920x1080}.png: after a click at 80% of the track (before: no control, nothing to capture).
- mc-74-window-before-{1280x800,1920x1080}.png: the foot window, no line under it.
- mc-74-window-after-{1280x800,1920x1080}.png: the foot window and `← 6  Overview` under it.

### Gate
`CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --push, no --only), detached, on 4dd478c86: EXIT 0, "all steps passed; no --push, nothing is pushed", gate wall 5093 s.
Runs before it, on earlier heads of this lane, and why they stopped:
- run 1 on the refactor head: lint-ratchet (my level.rs carried two `allow`s; removed in 3da9b485b) and then the cells-all list (e927887cf).
- run 2 on e927887cf: xp-readable stopped at "choractl: assistant.chat.show is no exported method" (a start race of the assistant, not mc and not this change); alone on the same tree `--only xp-readable` PASS three times (56, 57, 56 s). The gate stops at the first red step, so that run did not reach the later steps.
- run 3 on e927887cf: doors-b: mc volume-door "no set-mute after the click", which was this change; fixed in 4dd478c86, run 4 above is green.
Last lines of run 4:

```
tiling-bar PASS   154s
mc-host    PASS    19s
persona-selftest PASS    87s
e2e-1      PASS   161s
e2e-2      PASS   100s
gate wall: 5093 s
all steps passed; no --push, nothing is pushed
EXIT 0
```

No `chora --headless` process stays (checked before the end of the lane).
