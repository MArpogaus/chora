# beat0-flight (F7, take-metrics cause 1)

Command: `BIN=target/debug python3 demo/playbook.py --beats 1,2,3,4` (base 182ea5eaf).

## Red on base
```
RED static: 74.4 to 78.4 s / 78.4 to 86.7 s / 86.7 to 95.0 s / 95.0 to 101.7 s
RED flight: tiling.in: 67.3 s: the switch changes the picture for 0.03 s, the fade wants 0.65 s
RED flight: tiling.out: 98.9 s: ... 0.00 s
```

## Cause of the click (found)
Geometry is fine: a live query shows `construct-manager-tiling` at [1157, 333, 114, 54] on a 1280x720 output, centre (1214, 360), inside the screen. The pane's source node is built with `forward: true` (panes.rs:685, `Pane::forwards`): a press on a pane of a window manager goes into its virtual output (docs/configuration.md pane.manager, D69: "passes the pointer into the output at any place and turn"), so the construct never sees it, as the temporary log showed. The doc line "a click on a pane flies into it" names panes of other clients and plugins only. So the playbook step was wrong, not the geometry. Beat 1 already flies into mc by `pane.fly`.

## Commits (claude/beat0-flight)
1. 68993fe4b test: beat 4 asserts the construct entered the tiling pane (red): `space: {entered: tiling}` (pane box >= 90 % of the screen), unit test in tests/test_playbook.py.
2. 0ab0747bd fix(demo): beat 4 flies into the tiling pane by pane.fly. Result: no `RED static`, the entered assert green.
3. 681bc4ee8 test: the fly-out of a manager pane flies back (red; plugins/chora-construct reach_tests.rs).
4. 06ab6c398 fix(construct): `fly_in` to a manager pane noted no `Flown`, so Alt+Escape had no pose to go back to (camera stayed in the pane, `mc is not shown in the space`). Now noted, `snap` keeps it as for a plugin pane. 385 construct tests green.

## Green: not reached. Run after commit 4 (green2.log)
```
RED act 23 Fly out...: I3: the core focuses construct-look of construct, no look says it holds the focus
RED flight: tiling.in: 67.3 s: ... 0.40 s, the fade wants 0.65 s
RED flight: tiling.out: 97.47 s / 97.50 s: the picture jumps by 38 / 40 in one frame after the switch
RED pop: beat 3 (another lane)   RED pace: 100 s
```
No `RED static` any more. Open, each a cause of its own:
- **tiling.in 0.40 s**: `FLY_MS` is 380 ms (main.rs:179), the check wants 0.65 s of change (DISSOLVE_SECONDS, from the dissolve of 27b66c35c). Either the fly-in to a pane is longer (product, all panes) or `pane.fly` takes a time param. I did not loosen the limit.
- **tiling.out jump 38-40 in one frame**: the first frame of the 900 ms fly-out jumps (like dj1-3, the unsnap of the pane at the start). Not looked at.
- **act 23 I3**: after the fly-out from the manager pane the core focuses construct-look and `state.get` focus says no holder; `unsnap(None, true)` and the `focus_value` for a manager `Flown` are the place to look.
**Not landed.** `LAND_JOBS=4 tools/land.sh` (merge at 2a402503d, 54 gate steps, 1 h): `playbook-beat4 is red on the lane and green on the trunk head: a new red; nothing is pushed` (RED act 23 I3, above). The gate's beat 4 checks the stages (state), not the static and flight lines of a full take, so on the trunk it is green. Commit 4 (the fly-out works now) is what shows the I3 red; without commit 4 act 23 reds `mc is not shown in the space`. So a landing needs the I3 of the fly-out out of a manager pane fixed first (Alt+Escape from the tiling pane: `fly_out` -> `unsnap(None, true)` -> `keys_to_the_walk` focuses construct-look, but `state.get` focus of construct says no holder; suspect `focus_value`: stale `core_focus` of a tiling window, or `overlay`/`active`). Branch pushed: origin/claude/beat0-flight @ 06ab6c398 (4 commits, 385 construct tests and 102 playbook tests green). The tiling pane click is a product decision: a click on a manager pane forwards (D69); if a click should fly in while stood back, forwards must follow the cube rule (`stand <= 0`, cube.rs:708).
