
## r1

Brief: briefs/flake-sh63-r1.md. Lane: cloud, claude/flake-sh63-r1, base 127be1e14, head a2897bedd (cell diagnostics only). Step 0: unshallow, `cargo check --workspace` and `cargo build --workspace` exit 0.

Result: NOT closed. Not reproduced at the rate of the gate; the red was seen twice, both in solo foreground runs, and one of them carried the cause. sh-63 stays FLAKE, watched.

Reproduction tried (layout-light-s, 1280x720; the cell is wall-time bound, so a run takes 340 s alone and 343 to 346 s at load 6; FAST_GIVE=1 reaches the refused give in 165 s):
| load | runs | red |
|---|---|---|
| 3 cohorts of the full cell, 1 busy loop each (load 6) | 9 | 0 |
| 4 gate shards at once, `merge-gate.sh --jobs 4 --only layout` | 4 cells | 0 |
| FAST_GIVE, 4 cohorts, 1 busy loop (load 9) | 16 | 0 |
| FAST_GIVE, 4 cohorts, 3 busy loops (load 16) | 16 | 0 |
| FAST_GIVE, 4 cohorts + a loop of `cargo test --workspace` | 20 | 0 |
| FAST_GIVE, 4 cohorts, 2 busy loops | 8 | 0 |
| FAST_GIVE, foreground, no cohort | 3 | 2 (`reads ''`, 20 s, notify accepted no id) |

So the red is not a function of CPU load here: 0 of 93 under load, 2 of 3 in a plain foreground shell (the same script, without CHORA_GATE_LOCK_HELD and without under-load.sh's `timeout` wrapper). The difference between those two ways of running is not found yet.

Cause (one red with the log): the notice is not lost and not late. In the red, `chora.log` says `chora-construct: s9 goes into the face at the front` at the moment of Super+Alt+2: the give key took the first branch of `give_key`, `pane_to_face()` -> `put_pane`, and put the window of the pane into the xp face instead of refusing it. `pane_to_face()` is Some when `cube_window()` is Some: no cube, camera out of the panes, `core_focus` is a window of a pane. `cube_window()` does not look at `walk_keys`, which the press on the floor sets (`keys_to_the_walk`); it follows only `core_focus`, which `focus_heard` writes from `focus.changed`. A `focus.changed` that names a pane window after the press (and before the key) makes the key a put. Passing runs never print that line (counter in the new output: `put into a face: 0`).

Ruled out: a slow or stalled chora-notify. With notify SIGSTOPped for 4 s around the key the notice still shows after SIGCONT (8 of 8 green, notice after 4 to 5 s): `notice::show` times out after 2 s but the call is still delivered. The kit shows a notice for 10 to 30 s (`Config::timeout` clamps NOTICE_MS 4000 to the 10 s minimum), so the 0.25 s poll cannot miss a shown notice either.

What is in a2897bedd (cell only, no product change): the cell keeps every distinct notice it read and prints them with the time, on a red prints `chora-notify` state.get, the tail of the session env, the construct/give/notice lines of chora.log, and every run prints how often a give was a put (`put into a face`). FAST_GIVE=1 skips the audits between the first pane and the three panes. The next red names its path.

Next, for the lane that has a reproduction: (1) find why a plain foreground run reds and the wrapped one does not (stdin, process group, the gate lock); (2) if `put into a face: 1` shows in a red, make `cube_window()` follow the keyboard (`!walk_keys`, as `keys_with_pane` does) and ignore a `focus.changed` that arrives for a window the construct did not give the keyboard to after a press on the floor; the cell stays as is, since the product answer to a give key after a click on the floor must be the refusal.

No gate run: nothing to gate (cell diagnostics only; `shellcheck`, typos and the inline-comment hook pass). `pgrep -fa 'chora --headless'` empty at the end.

## r2

Brief: briefs/flake-sh63-r2.md. Lane: cloud, claude/flake-sh63-r2, base 932e1052d (demo-merge-r5 head). Step 0: unshallow, `cargo check --workspace` and `cargo build --workspace` exit 0.

Result: CLOSED. The cause is a race of the cell, not of the product; the lead of r1 (a stale `core_focus` in `cube_window()`) is not the cause, and no product code changed.

Red on 932e1052d: layout-light-s red in 3 of 3 solo runs of `merge-gate.sh --jobs 2 --only layout-light-s,ci-check` (and 2 of 2 in demo-gate-r1); with the diagnostics of r1 (a2897bedd, cherry-picked as 7b8665ead) 3 more FAST_GIVE=1 reds: `give: notice after 20 s, seen: ; put into a face: 1`, `s9 goes into the face at the front` at the key.

Cause, from a temporary trace (not committed) in `give_key`, `press` and the pointer arm of `on_event`, run on the unchanged product:
- the click of the cell at [24, 700], which stands for "the floor", is a `PointerPressed` on the node `s9`, the window of the terminal that the hint Terminal started: `node: "s9", position [24, 700], local [24, 700], injected: false`, 1 s after the press on the hint;
- at that press `glide=true`, `flown=false`: the step back (`Alt+Escape`, FLY_MS 380) still runs, the pane of s9 still covers the whole screen (`ctl query id:s9` on HEADLESS-1: `[0, 0, 1280, 720]`, parent `construct-pane-s9`), and every pane is out of sight (`in_sight` false);
- `any_front` turns false when the window leaves the front, at the start of the step back, not at its end, and the cell went on with two `ctl` calls and the click inside the 380 ms;
- a press on the window of a pane gives it the keyboard (`walk_keys = false`, `focus::give`): the product did what the spec says; the key `Super+Alt+2` then found `core_focus = s9`, `walk_keys = false`, `pane_to_face() = Some(s9)` and put the window into the face, which is also the right answer to that key.
So the red was the cell pressing the window, not the floor; r1's `put into a face` counter was right, its reading of why was not. A product fix (`cube_window()` follows `!walk_keys`, tried first with a red unit test) broke the hint set of the cell after a step back (the hint `put-in` names the window that holds the keyboard after `Alt+Escape`, with `walk_keys` still true until the `focus.changed` is heard) and did not touch the red; dropped, test and fix both.

Fix: tests/gate-construct-layout.sh `more_panes`, after `Alt+Escape` out of the terminal of the hint: `until_ok construct_quiet` (`construct state.get`: `busy` empty, no glide) before the window count and the click on the floor. Commit 5f2482157 (the diagnostics of r1 are 7b8665ead).

Cell results on 5f2482157 (jobs 2, no load): `--only layout-light-s,layout-dark-s,ci-check`: layout-light-s PASS 341 s, layout-dark-s PASS 338 s, ci-check PASS 42 s.

Full gate (`--jobs 2 --push claude/autonomous-dev-session-3w-i33pg7`, head 5f2482157, product identical to 932e1052d): NOT green, nothing pushed to the session branch.
- run 1: xp-readable red (`choractl: assistant.chat.show is no exported method (code 1)`, `FAIL: chat.show failed`); alone once: PASS 89 s.
- run 2: pull red once (`a pane dropped over the front face did not go back to xp: s1 construct HEADLESS-1 540 300`); alone once: PASS 512 s.
- run 3: red layout cells none: layout-light-s, layout-light-l, layout-dark-s, layout-dark-l all PASS (340 to 352 s); pull PASS; then `cube` red: `FAIL: co-79: in a face with the keyboard in its window the hint bar names no Super Alt 4 Pull out` (tests/gate-construct-cube.sh:358, 14 s). Alone: red 6 of 6 (`--only cube`, 14 s each; log kept as the first of them). The cell does not use the file that this lane changed and the product is the base's, so cube is red on 932e1052d in this lane's container; the demo-gate-r1 run on that head had it green, so something differs between the containers or in the timing of the 3 s hint set (`hints::FLOWN`) that the cell polls after the key list closes. Not looked into (context).
Open: cube red (new, hand back), xp-readable and pull one-off reds (new, green alone; `assistant.chat.show` not exported yet is a start race of the helper).

Sha: 5f2482157 on claude/flake-sh63-r2 (pushed). The session branch is not moved.
