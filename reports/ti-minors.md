# ti-minors: chora-tiling MINORs from swarm-7

## r1

Lane ti-minors-r1 (sonnet, ti-59, ti-63, ti-64, ti-60; ti-61 not attempted), claude/ti-minors-r1. **Base 670e79d09** (session head) with the close button of tiling-close-r1 merged (c03d433f3); **head 0176a9ccf**, pushed.

| Finding | Red | Fix | Cell | Capture |
|---|---|---|---|---|
| ti-59 | b98f2c125 | 1e0d04ca9 | `tests/doors/tiling.sh` check looks-none (prompt) | picker-open.png |
| ti-63 | 213c3af8a | 1e0d04ca9 | `tests/gate-tiling-picker.sh` | picker-open.png, picker-after-click.png |
| ti-64 | e607a89ab | 6a68154d7 | `tests/gate-tiling-close-full.sh` | close-full.png |
| ti-60 | 76eae2d8a | 28fcc4e5d | `tests/gate-tiling-drag.sh` | grip-before.png, grip-hover.png, grip-after.png |

Captures: media/2026-12-04/ti-minors-r1/ (1280x800 headless). Extra commits: 2885d1f59 (the new cells wait on state and run `tail`, so the sleep ratchet stays at 778/928), 0176a9ccf (`Conn::listen` and `Conn::outputs` in chora-kit, because the plugin-runtime check forbids a plugin to name `events.subscribe` and `output.list`).

### ti-59: the picker names itself
With no other look running (or no window to move) the menu said "Move this window to" over the one row "No other look is running". Now the prompt is `Looks ` over such a row; "Move this window to " stays over rows that move the window. Same menu, same row, no new widget. The cell reads the fuzzel line of the stand-in: red with `--prompt Move this window to`, green with `Looks`. Unit tests in `looks.rs`.

### ti-63: the picker leaves
Real fuzzel in a headless session: Escape closed it; a click in the gap beside the tile and Super+2 left it open (a click on a window already closed it, fuzzel leaves on a lost keyboard focus; the gap has no node, so no event). Fix in the launch process (`chora-tiling --launch looks`): it keeps its connection while fuzzel runs and puts a clear rect over each output (`looks-scrim-OUTPUT`, below the layers, as the scrim of the key list; the bar is a layer and stays clickable), listens for `pointer.pressed` and polls `get_tags` every 150 ms; a press or a change of the tags shown kills the picker. The rects go with the connection. The Apps launcher (also fuzzel) has the same gap; not in this brief, a candidate for one findings row.

### ti-64: full screen keeps the close button
The close button hid in full screen (ti-58's own rule). Now it shows in full screen, 16 px from the right edge and 8 px down (half of it would be off the screen at the top edge). Same nodes, same click; unit tests move with it. Cell: foot -F fills the output, one `txd-` shows on the screen, three-step pointer move and click closes the window. Right-click menu not needed.

### ti-60: a grip moves a tile
The look has no title strip, and Super+drag moves only floating windows (a tiled one cannot be dragged anywhere, only handed to another look), so the finding is a missing feature, not a bug in the drag. Smallest POLS option, done: a **grip** (a pill of 36x20 px with two bars) left of the close button on the focused tile; press on it, move over another tile, let go: the two tiles swap places (`Wm::swap_windows`, as the swap keys do). A drag in the window stays the client's, so a terminal still selects text. Nodes `txg-ID`, `txh-ID`, `txi-ID` in the `tx-ID` group (closer.rs); events `pointer.pressed` and `pointer.released` of the grip. Not done, on purpose: dragging a tile to an arbitrary place, a drop onto a tag, a drop onto another look (Super+drag and the Looks door do those). The key list names the grip in no line (the Mouse line is at its width, see ti-58); docs/configuration.md says it.

### ti-61: not attempted
The brief asks for it only with 150 k context left; the lane was past that. Row stays open.

### Gate
- Full run `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` on 0176a9ccf (/tmp/merge-gate.5zGKfY): every step PASS from red-first to `chat-keys`, `layout` and `doors` included, then `cube` FAIL `co-81a: Alt+Escape did not stand back` (the filed cube flake, not tiling): `--only cube` alone 3 times PASS (184, 180, 182 s).
- Then the rest in one run (`--only acts,pull,placed,construct-hud,construct-extra,out,winit,wm-pane,pane-keys,walk,keys,pixels,mc-paths,mc-sofa,mc-column,mc-handover,launcher-click,launcher-mc,voice-acp,voice-events,agent,tiling-keys-more,tiling-windows,tiling-system,handover,mc-scale,watchdog-starved,leak,xp-run,demo,tiling-bar,tiling-theme,tiling-disc,mc-host,persona-selftest,e2e`, /tmp/merge-gate.WFtM6I): EXIT 0, all PASS, `tiling-windows` with the four new cells.
- An earlier full run stopped at `ratchets` (sleep count +2 from my cells, fixed in 2885d1f59) and one at `ci-check` (plugin-runtime check, fixed in 0176a9ccf).
- `cargo test -p chora-tiling` 238 passed, clippy clean, fmt clean. One thing seen on the red run of the doors gate: `helper-beside-tiles` failed once ("closing the chat gave no width back") on the old and the new build; the doors step passes in the full run.
- `pgrep -fa 'chora --headless'` empty at the end.

## r2

Lane ti-minors-r2 (sonnet, ti-65, ti-61, ti-62), claude/ti-minors-r2 from 0176a9ccf; **head b0cab8136**, pushed.

| Finding | Red | Fix | Cell | Capture |
|---|---|---|---|---|
| ti-65 | 8e2d284c1 | b0cab8136 | `tests/gate-tiling-picker.sh` (Apps launcher: Escape, click outside, workspace switch) | apps-open.png, apps-after-click.png |
| ti-61 | none | none (foot-side) | repro by script, no cell | ti61-tile-bottom-4-panes.png |
| ti-62 | not attempted | open | none | none |

Captures: media/2026-12-04/ti-minors-r2/ (1280x800 headless).

### ti-65: the Apps launcher leaves
One helper for both pickers: `close_when_left(running)` in chora-tiling `main.rs` (the ti-63 scrim and tag poll, scrim renamed `picker-scrim-OUTPUT`) and `close_fuzzel` (`pkill -P` own pid, fuzzel). The Looks picker runs it while its child lives; the Apps launcher runs `run_ordered` inside `ask_while_watched`, a scoped thread that does the same until the list ends (it asks in rounds, so the watch spans all of them). The cell gained the Apps cases and waits for the last scrim to go before each open. Red: click beside the tile left the Apps launcher open. The workspace case of the Apps cell uses Super+1 (the Looks case before it leaves the tag on 2).

### ti-61: a foot-side redraw
Reproduced with four foot panes (bash, a 40 column prompt), Tile bottom: the three foot panes in the row (407x378) show the first prompt line wrapped and a second prompt line. Chora is not the cause: `WAYLAND_DEBUG=1` on a foot shows one `xdg_toplevel.configure(407, 378)` for the layout swap, acked with `ack_configure`; the earlier configures are from the windows opening. Foot reflows the wrapped prompt line, and bash redraws the prompt after SIGWINCH on top of it. No workaround in chora. Row updated.

### ti-62: left open
Not attempted for lack of a small fix: the tooltip is waybar's (GTK) tooltip from `layout.sh`; waybar has no tooltip timeout, and the hide on pointer leave is GTK's. The Listening pill is placed by the assistant island; where it may stand without covering a pane is a placement choice. Row stays open.

### Gate
Full run `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` on b0cab8136 (/tmp/merge-gate.LdaUMS): every step PASS, EXIT 0, no flakes. `pgrep -fa 'chora --headless'` checked at the end.
