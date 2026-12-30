# Area clipboard: the clipboard, drag and drop, the keyboard after the lock

Each finding was seen in fresh sessions by a test session. In this order, a commit each:

1. **The keyboard after unlock.** After lock and unlock nobody has the keyboard when a page, a card or the walk had it before: mc on the Agenda and construct in the walk after every
   lock without a program in use; xp with the Control Panel; tiling with the settings card (its keys go to the terminal behind). mc 3 of 3, construct 3 of 3, xp and tiling 1 of 1, with the
   real swaylock (`/usr/bin/swaylock -c 225588 &`, 2 s, `kill -USR1`; the swaylock in the PATH of sess.sh is a stand-in). Cause: `update_focus()` in crates/chora/src/state.rs calls
   `scene.unfocus_node()` while locked, and `unlock()` in lock.rs gives nothing back. Remember the node at the lock, give it the keyboard at the unlock while its owner lives, as
   `node_under_layer` and `node_gets_keyboard_back()` do for a layer. One place, all looks; docs/api.md:810. Red: focus_node, lock, unlock, a key reaches the owner.
2. **The clipboard of tools.** The core has no data-control protocol, so `wl-copy` opens a 1x1 window and waits for the keyboard: in construct a screenshot never reaches the clipboard, shows no
   notice, and `echo x | wl-copy` hangs. Smithay has `selection::ext_data_control` and `wlr_data_control`. Offer the ext one (and the wlr one if wl-clipboard or cliphist of Fedora 43 and 44
   and Arch need it). Its global is privileged like screencopy: a sandbox and the client sockets with their limits do not see it. A locked session gives nothing out. Red: a client without
   the keyboard sets and reads the selection; a sandbox does not see the global. And flavors/shared/screenshot.sh shows its notice before it copies, so that a slow copy never holds it back.
   Then wl-clipboard goes into dist/fedora-gate-requires.txt, with a gate: a screenshot in construct, the notice, `wl-paste -l` says image/png.
3. **A drag out of a window that is not in use** does nothing (construct 5 of 5): construct focuses after the press, GTK sends `start_drag` with the serial of the keyboard enter, and
   `drag_allowed()` (handlers.rs, about 391) wants that of the press. Accept the enter that this very press caused, nothing older, nothing of another client.
4. **Tests of drag and drop.** Injected input cancels every client drag (inject.rs:365), also with `--test-injected-press-is-real`. With that flag it must not, without it nothing changes. Then
   one cell that drags a file between two windows in each look, under 30 s, and `act.sh drag` (tools/swarm on the log branch: tell me the change) in small steps.
