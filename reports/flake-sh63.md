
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
