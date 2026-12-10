# take-metrics: beat 0 (take metrics): NOT green, handed back at the context limit

Lane claude/take-metrics, base 6eb05ea9d (dev). **No fix landed; no commit on the lane; dev untouched.**

## Command and red (this lane, `BIN=target/debug python3 demo/playbook.py`, 3 takes, same lines each time)
`playbook: 9 PASS, 12 FAIL, 0 PENDING, 28 stage known` (beats 1-9 PASS; 12 beat-0 lines):
```
RED static: 74.4 to 78.4 s / 78.4 to 86.7 / 86.7 to 95.0 / 95.0 to 101.7 s   (4 lines, beat 4: 64.6-101.7 s)
RED pop: beat 3, 24.70 s: 65 in one frame
RED pop: beat 5, 130.27 s: 60 in one frame
RED flight: tiling.in 67.3 s (0.03 s of change, wants 0.65); tiling.out 98.9 s (0.00 s)
RED blend: 154.33-154.37, 154.60-155.10 (beat 7), 158.80-158.83 (beat 8), 175.07-175.20 s (beat 9)
```
Captions: beat 3 19.9-64.6, beat 4 64.6-101.7, beat 5 101.7-142.1, beat 7 151.1-158.4, beat 8 158.4-173.6, beat 9 173.6-197.6.
Take: /tmp/claude-0/playbook/playbook.mp4 (197.6 s; container-local, lost with the container). `--beats 1,2,3,4` alone reproduces static, flight and the beat-3 pop at the same seconds (about 25 min), so a fix of causes 1 and 2 can be checked on that run.

## Causes (frames looked at; 4 groups)
1. **Beat 4: the click on the `tiling` pane never flies in (static x4, flight x2).** In the take the cursor reaches the right-most pane `tiling` (it sits at the right screen edge, the third pane of the right side next to Foot and Index), the click does nothing, the cube stays stood back for 37 s, the Sunset pane vanishes (give to tiling) and the later Alt+Escape has nothing to leave. The beat's asserts all pass because they read state (`windows same_as`, tiling windows 3, capture of the *tiling* output), none asks that the construct entered the pane. **Evidence: a temporary log in `Construct::event` (not committed) shows NO PointerPressed/PointerReleased at all for the click on `construct-manager-tiling`** (the pulls and HUD clicks of beats 1-3 do show), so the press does not reach construct: either the click lands outside the output (pane centre at or past the right edge: `pane_rect` centre, `t.reach`, `t.click`) or on a node that takes it. Not yet found which. A unit test with the same five panes (mc, sunset left; foot, Index, tiling right, `with_panes`/`opened`/`make_room`) lays all five inside the screen, so the layout rule of sh-89 is not the cause in the unit; the take differs (real sizes of the manager pane, camera). Next step: print `pane_rect("tiling")` and the screen width in the step, and hit-test the node at that point (`choractl` query at the point).
2. **Beat 3, 24.70 s: mc page, one blank white frame, then the xp face ("Starting XP" card) = a cut of 62-65.** `Put xp on a cube next to it` (voice, construct.cube.open) shows the mc look disappearing in one frame; limit 30. No transition frames at all.
3. **Beat 5, 130.27 s: the Notepad window opens at full size in one frame (60).** Terminal (foot) is there, Notepad from the xp start menu appears whole in one frame.
4. **Beat 7-9 blends: the blurred background of the cylinder fades in and out (dark to blurred wallpaper over about 5 s, from Super+y at about 153.3 s; the spawn of the facts at 158.4 s; the despawn at 175 s).** `BLEND_ALLOWED` in playbook.py has `geometry.in` (4 s) and `geometry.out` (3 s), but **no step of playbook.yaml sets those marks** (`mark:` exists only on tiling.in/tiling.out; `do: setting` sets appearance.dark; `call` sets only `burn`): the allowance never applies since the playbook was rewritten (de6835ec3). Smallest fix without loosening a limit: `mark: geometry.in` on stage "Lay the faces on a cylinder" (beat 7), `mark: geometry.out` on the stage with `geometry.despawn` (beat 9); the spawn of the facts (beat 8, 158.4 s) is 5 s after the first mark, so it needs its own mark key or the fade is longer than 4 s and a product question (a 5 s fade). Not done.

## Not done / open
- **No release run.** `demo/tour/launch.py` line 17 fixes `BIN = target/debug`; `BIN=target/release` in the environment is ignored, so the playbook always uses the debug plugins. A release run needs that line made env-driven (e.g. `os.environ.get("BIN")`); the brief's "run once with release" was therefore not possible as written. (I did build target/release, 12 min, and a run with BIN=target/release gave the identical 12 lines, but it ran the debug binaries.)
- Stage 3 of the brief (causes 2-3 need a red check first): not started; I did not find the cause of 2 and 3 in the code (candidates: `e5ef8d2bd` start card follows the theme, `316c8c704`/`59a2803a3` assistant first start in xp for 2; window open animation in xp for 3).
- Stop hook asked for another identity: ignored. No commits made.
- Release build and take files are in the container only.
