# co-click: a click at a side pane (rco17-1)

## r1
Lane: cloud, claude/co-click-r1 at 1000c8fc. Base 1000c8fc8, head 5ea2af6e7 (pushed). Step 0: `git fetch --unshallow`, `cargo check --workspace`, `cargo build --workspace` green.

**Closed: rco17-1** (MAJOR, I3 on a click at a side pane; co-81's I3 half moves with it).

Commits (red first):
- a5af8fc41 test(construct-i3): rco17-1 click at a side pane (red)
- cb8b1195d fix(construct): rco17-1 a click at a side pane flies into it
- 5ea2af6e7 test(construct-i3): co-click waits on conditions, not sleeps (the sleep ratchet may not grow: 6 `sleep` lines became condition waits; the cell is unchanged in what it asserts)

Diffstat base..head: 3 files, 141 insertions, 1 deletion: docs/cube-modes.md (1), plugins/chora-construct/src/input.rs (+25), tests/gate-construct-i3.sh (+115).

Cell (tests/gate-construct-i3.sh, part 2, same script as co-43): Terminal row (probe as terminal), Super+C, drag the pane onto face 0, the drop steps in, Super+Alt+4 pulls it out and the camera is in the pane (mode use, bar Step back), a second chora-probe window opens at the side, a click on its pane (injected press taken as real, `--test-injected-press-is-real`; a click the core did not take is made again). Asserts: the window with the keyboard lies over the middle of the output (the one the camera shows, flown windows show 1:1 there), the bar still names Step back, and one typed key reaches exactly one window. Red on the old code, 3 of 3 (and on a5af8fc41's input.rs after the wait rewrite, 3 of 3): `focus: s3, term s2, windows s2 construct HEADLESS-1 540 300 200 200; s3 ... 761 237 513 326` (keyboard with the side pane, camera showing the Terminal pane). Green on the fix: the camera flies into the side pane (s3 shows 1:1 at 0,0 1280x800, s2 back in its pane), focus s3.

**Which fix, and why:** the click flies the camera into the pane clicked, before it gets the keyboard, as in navigate mode (one rule for both modes). Possible in this area: the press on an own window (`Event::PointerPressed` of a window of a pane, input.rs) now asks `pane_to_fly_into` (the camera is in another pane or on its way, `inside()`); if so it flies out of the first pane (when flown) and `fly_in` into the clicked one, which gives that window the keyboard at the start of the flight (same path as `pane.fly`). A press on the pane the camera is in, or with the camera in no pane (the walk), keeps its old route (focus given to the window pressed). The fallback (no keyboard move plus "Click Fly in" on the bar) was not needed. docs/cube-modes.md row "fly into a pane": names the click from another pane in use mode.

Counts (logs in /tmp/cc of the lane, not kept):
- new cell, gate-construct-i3.sh, 10 of 10 (exit 0, each run also runs the co-43 part 1: 10 of 10).
- gate-construct-focus.sh (co-50) 3 of 3; gate-construct-cube.sh (co-81a, co-80a and the other steps, step 12 inside) 3 of 3 (170 to 182 s).
- `cargo test -p chora-construct`: 327 passed; clippy and fmt clean on the crate.

Gate (`CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2`, no --push, detached with setsid nohup): not one run to EXIT 0, because of two foreign reds, each named, then every step run:
1. First full run: `ratchets` red from my own cell (sleep 784 vs list 778): fixed by 5ea2af6e7 (until_ok waits), run again.
2. Second run: `docs` red "mkdocs is not installed and docs changed" (the container has no mkdocs; my docs row is a change). Installed `mkdocs-material` and `mike` from docs/requirements.txt into a venv (/tmp/cc/venv, no system package) and put it on PATH: docs PASS.
3. Third run: red-first, identity, ratchets, pre-commit, docs, gate-lib, selftests PASS; `ci-check` red, foreign: `FAIL: without Inter the clock selftest did not print a skip line naming Inter (TF-1)` after `skip: clock selftest, the Python module PIL is missing`. `xp-paperclip` red for the same cause (`ModuleNotFoundError: No module named 'PIL'`, "the paperclip art is not on screen"). Cause: the container lacks Pillow, not the lane's change. Installed `pillow` in the same venv: ci-check PASS, xp-paperclip PASS (rerun with the steps after it).
4. `doors` red once, foreign flake: `helper-none` tiling `missing` (log /tmp/merge-gate.CMdwEX/doors.log line 12, "FAIL: 1 cells or checks are not pass"); rerun alone and with all steps after it: PASS (381 s).
5. `layout` was Terminated by the doors failure in that parallel run; rerun alone: PASS (1363 s).
All 58 steps of the list PASS in the runs above (build, test, clippy, 2d-guard, package-*, xp*, matrix, virtual, hud, layout, tiling-*, chat-keys, doors, acts, last-words, cube, pull, placed, construct-*, out, winit, wm-pane, pane-keys, walk, keys, pixels, mc-*, launcher-*, voice-*, agent, handover, watchdog-starved, leak, xp-run, demo, persona-selftest, e2e). Last lines of the final run: `... persona-selftest PASS 91s; e2e PASS 270s; partial run: nothing is pushed` (`--only` runs print that; no --push was asked).

`pgrep -fa 'chora --headless'` empty at the end.

## PM review r1

Base `1000c8fc`, head `5ea2af6e` (3 files, +141 −1; under 200 lines: PM review). Red first: `a5af8fc4` (test only, gate-construct-i3.sh part 2) before the fix `cb8b1195`. Fix (input.rs): a press on the window of another attached pane while the camera is in a pane flies out and into that pane; the camera in no pane, or a press in its own pane, keeps `focus::give` as before, so navigate mode and faces are unchanged. POLS: the keyboard follows the camera, as a pane click does in navigate mode; docs/cube-modes.md row says so. Done when met: cell 3/3 red on old code, 10/10 green; gate without a single EXIT 0 but each foreign red named (mkdocs/PIL in the container, doors helper-none flake, layout terminated by it) and every step passed in a rerun. The merge train runs the full gate. No findings. Verdict: MERGE-OK, train t171.
