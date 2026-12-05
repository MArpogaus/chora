# ti-majors

## r1
Branch claude/ti-majors, head c9ed1cfd (a61e8eaa + 2 commits; origin/claude/autonomous-dev-session-3w-i33pg7 merged: already up to date).
Reproduced on a61e8eaa with `BIN=target/debug tests/gate-tiling-look-r2.sh` (ink, paper): all three findings already hold; tour v4 predates the fixes.

- ti-22 Super+Print notice: held for success ("Screenshot saved" with the path, cell notice, capture tiling-print-notice.png in gate-tiling-print-notice.sh) and for failure ("Screenshot failed", capture tiling-screenshot-failed-<theme>.png). Gap: the failure notice had no reason. Red d4c00135 (grim stand-in prints "compositor refused the capture", cell wants it in the notice; run `CELLS=notice THEMES=ink`: "FAIL: the failure names no reason"), fix c9ed1cfd (flavors/shared/screenshot.sh keeps grim stderr as the body, removes the empty file). `tests/screenshot-notice.sh` still ok.
- ti-23 stale tooltip: gone, no code. Cell gate-tiling-look-r2 tooltip: the bar doors have no tooltip (c1adc900); cell green in ink and paper.
- ti-24 power icon and Chat pill: gone, no code. Cells door and power in gate-tiling-look-r2 (power icon at the right end, one bar helper word, no "Chat ..." row over a tile), gate-tiling-power (3 of 3 clicks open the menu): green in ink and paper.

Gate: `tests/merge-gate.sh --jobs 3 --only pre-commit,ci-check,build,test,clippy,tiling-audit,tiling-look,keys,acts`: pre-commit, build, test (204 s), clippy, ci-check, tiling-audit, keys, acts PASS in one run; tiling-look (543 s) hit my 600 s foreground limit there and PASSED in a separate run on the same head.
Not run: the host's grim outside the nested session.

## PM review r1 (23:50)
Base a61e8eaa, head c9ed1cfd, 2 commits, 7+/5- in flavors/shared/screenshot.sh and tests/gate-tiling-look-r2.sh. PM review (small diff; PM not the builder).
- ti-22: red d4c00135 adds a reason check to cell notice (stub grim prints "compositor refused the capture"); fix c9ed1cfd captures grim stderr and passes it to the notice, removes the empty file. Holds: `fi ||` takes the status of the assignment, which is grim's.
- ti-23, ti-24: gone before (cells tooltip, door, power in gate-tiling-look-r2, gate-tiling-power green on a61e8eaa); ledger was stale from tour v4.
- rw-1 NIT: a multi-line grim error goes into the notice body as is; `| tail -n 1` would keep it short. Backlog.
Verdict: no open MAJOR: MERGE-OK c9ed1cfd, train 79.

## ti-majors-r1 (lane ti-majors-r1: ti-69, ti-66, ti-67, ti-70, ti-68)
Lane ti-majors-r1 (sonnet), claude/ti-majors-r1 from b0cab8136 (ti-minors-r2 head); **head 08e67ece9**, pushed. Step 0: `cargo check --workspace`, ci-check PASS.

| Finding | Red | Fix | Cell | Capture |
|---|---|---|---|---|
| ti-69 | none: not reproduced | none | `tests/gate-tiling-bar-programs.sh` (green on arrival 5d31d57bb, no sleeps 08e67ece9) | ti69-bar-1920x1080.png, ti69-apps-click-1920x1080.png, ti69-looks-click-1920x1080.png, ti69-persona-apps-click-1280cap.png |
| ti-66 | none: desktop click green (ti-65); bar strip red by hand | open (core) | `tests/gate-tiling-launcher-leaves.sh` (8cbda6ee1) | none |
| ti-67 | none: not reproduced | none | same cell | none |
| ti-70 | 99cf104c5 | 4a40edc0f | `the_key_list_has_no_desktop_beside_its_tags` (keys.rs) | none (text assert) |
| ti-68 | 85c398768 | cbc1bb002 | `the_foot_row_starts_the_terminal_as_the_terminal_key_does` (theme.rs) | none |

Captures: media/ti-majors-r1/ (1920x1080 and a 1280 capture of the persona harness).

### ti-69: not reproduced
No red cell is possible on this head: the Apps and Looks words route right. Checked three ways. (1) Real waybar on a headless session at 1280x800 and 1920x1080, `chora-tiling` on the path a stand-in that logs its arguments: a click every 6 px from x=14 to 158 on the bar gives `--launch fuzzel` for x=20..86 (icon and word Apps) and `--launch looks` for x=92..140 (Looks), nothing outside; the same through four small moves ending on the target. (2) The persona harness itself (`tests/persona/session.sh tiling 1920x1080`, `act.py look --max-side 1280`, `act.py click 44 16`): the Apps list with Foot, Foot Client, LibreOffice... opens (media/ti-majors-r1/ti69-persona-apps-click-1280cap.png); a click at x=100 logical opens the Looks box (ti69-looks-click-1920x1080.png: "No other look is running"). (3) The hit rects come from waybar's two custom modules (`custom/apps`, `custom/looks` in `flavors/tiling/waybar/config.jsonc`), next to each other with no overlap: one source, no special case in chora. The boundary lies between x=86 and x=92 logical, 3 to 9 px right of the ink of Apps (49-83), so a click by estimate at the right edge of Apps in a scaled capture (the wave's captures were 1280 wide of 1920) can land on Looks; that is the likely cause, not a swap. The cell reads the ink of both words from a capture (`tests/png-runs.py`, no x of the layout in the cell) and clicks the first and last column and the middle of each; it runs both sizes. Red on head from the brief ("a click on Apps opens Looks") did not hold: the row says not reproduced; a persona repeat with the click position logged would settle the MAJOR candidate.

### ti-66, ti-67: the Apps launcher leaves (one cell)
`tests/gate-tiling-launcher-leaves.sh` (real waybar, real fuzzel, one window tiled; 3 of 3 green): a click on the desktop closes the launcher (the ti-65 fix holds); Super+2 and a click on the number 2 of the bar each close it with the query "ls" typed; the next launcher opens with an empty field. ti-67 is not reproduced. ti-66 holds in one place: a click on the bar strip itself (700,24, the empty part beside the islands) leaves the launcher open. The scrim rect of `close_when_left` is below the layers and waybar's surface takes that press; `pointer.pressed` is for nodes that take input (docs/api.md), so no plugin sees it. A fix needs a core event for a press on a layer surface (or the scrim above the bar, which kills the bar's own buttons while the launcher is open); not a lane of tiling. Row says open: core, residual only; the cell does not test the bar strip.

### ti-70: key list says look
The heading and row of the give keys said "desktop" (the other looks) while every numbered area is a tag (the bar, the Tags group, "Show tag 1-9"). The tiling docs say tag, so the numbered areas stay tags and the give group now says look, as the bar's Looks word does: "Other looks: xp, media center, construct", "Move window to another look" (de: "Andere Looks: ...", "Fenster zu einem anderen Look"). Changed: `title()` in tiling keys.rs, `keysheet::move_row` (only tiling calls it), docs/configuration.md, docs/api.md, the tests there. Text assert `the_key_list_has_no_desktop_beside_its_tags` (en and de, every group): red 99cf104c5, green 4a40edc0f. Left as is: the Looks menu and the Apps rows "Move window to the xp desktop" (`give::move_words`, shared); a rename there is a backlog item if the owner wants one word everywhere.

### ti-68: Foot from the launcher
The Foot row came from the system `foot.desktop` (`Exec=foot`), so foot started without the flavor's config (padding, rounded frame, palette); Super+Return runs `chora-tiling --launch foot`. A flavor entry `flavors/tiling/applications/foot.desktop` with that Exec shadows the system one (the launcher reads entries by id, flavor first). Red 85c398768 (a Rust test that the flavor has the entry with that Exec), fix cbc1bb002. Not checked with a pixel capture of the two frames (context); the path is the same spawn as the key.

### Gate
Full run `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` on 08e67ece9 (/tmp/merge-gate.wGlbry): every step PASS, EXIT 0, no flakes; tiling-windows (the new cells) PASS in 253 s. The first run (on cbc1bb002) failed the sleep ratchet at 4 sleeps of `gate-tiling-bar-programs.sh`; 08e67ece9 removes them (until_ok, one inject for the moves of a hand). `pgrep -fa 'chora --headless'` empty at the end.

## r2 (lane ti-majors-r2: ti-72, ti-73)
Lane ti-majors-r2 (sonnet), claude/ti-majors-r2 from 127be1e14 (session head); **head 3d2bd0d0a**, pushed. Step 0: `git fetch --unshallow`, `cargo check --workspace`, `cargo build --workspace`, no failure.

| Finding | Red | Fix | Cell |
|---|---|---|---|
| ti-72 | 9854ebf06 | b0018256f | `tests/gate-tiling-launcher-leaves.sh`: "the key list opened over the Apps launcher closes the launcher, and one Escape closes the list"; unit `the_view_changes_when_the_key_list_opens_ti_72` (looks.rs) |
| ti-73 | none: not reproduced | none | `tests/gate-tiling-motion.sh`: "one window on tag 2 under Tile left stands inside the output" (ce9bbc3b6, no sleeps 3d2bd0d0a), green 3 of 3 on arrival |

### ti-72: Escape does not close the key list
Not red as the brief states it: on head, with a terminal focused and nothing else open, the list opens by Super+F1 and by a click on Keys, and one Escape closes it and no Escape reaches the terminal (tried also with a click on the clock, the layout word, a tag and the volume while the list showed, and with a window starting while it showed). The persona harness repeated the ricer's order (`tests/persona/session.sh tiling`, `act.py`): red when the Apps launcher is open. Lena's steps 6 to 14 hold that order: Super+space and the Apps click are slow, the launcher is still pending or open at Super+F1 (step 8: "Apps menu appears instead of key list", then the list under it). fuzzel holds the keyboard exclusively, so the Escape of the list reaches the picker (it closes, fuzzel gone) and the list stays; a second Escape closes the list. With the lag of that session the two Escapes both met a picker or a window that started late. Cause: tiling closes the list before the launcher opens (`close_key_list`), but nothing closed the launcher when the list opens over it. Fix: `get_tags` also answers `keys` (the list shows) and `looks::view` includes it, so `close_when_left`, which already leaves on a changed view (tag switch, ti-63), shuts fuzzel when the list opens; the list gets the keyboard back when the layer goes. Red cell fails at "the key list opened over the Apps launcher and the launcher stays (ti-72)" on 127be1e14; green after, 3 of 3 alone. No stray key reaches a client in the cell's path; a probe window report was not added (the launcher gate has none).

### ti-73: window past the right edge after Tile left on tag 2
Not reproduced. Real session (persona harness, tiling, 1280x800): window to tag 2 (Super+Shift+2), Super+2, each layout of the cycle and `set_layout` for tile_left, tile_bottom, tile_top, fair and spiral, also a layout change 0 s after the tag switch: the final rect is [14,54,1252,732] each time. The capture of swarm-8 (tiling-016) shows tag 1 lit and tag 2 underlined in the bar, the bar word stale: the window is mid-slide of the tag switch (sampled in a run: x 1249, 1169, 387, 342, 299, 270, 160, 142, then 14; the window enters from the right edge by design) in a session whose results "arrive one or two looks late" (ricer feedback). Not a layout fault: `tile_right` with one master gives the whole area and `mirrored` keeps it. The cell polls until the lone window stands still, then asserts its rect lies inside 1280x800. Row stays open with the note; a persona repeat with the action log of that step would settle it.

### Gate
Full run `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` on 3d2bd0d0a (/tmp/merge-gate.Tm6yYx): every step PASS, EXIT 0, 5823 s, no flakes. The first run failed the sleep ratchet at 2 sleeps of the new ti-73 cell (3d2bd0d0a replaces them by `until_ok`). `pgrep -fa 'chora --headless'` empty at the end.

## r3 (lane ti-majors-r3: ti-76, ti-74)
Lane ti-majors-r3 (sonnet), claude/ti-majors-r3 from 3d2bd0d0a; **head f8a7f1a94**, pushed. Step 0: `git fetch --unshallow`, `cargo check --workspace`, `cargo build --workspace`, no failure.

| Finding | Red | Fix | Cell |
|---|---|---|---|
| ti-76 | 02b358875 | f8a7f1a94 | `tests/gate-tiling-calendar-keys.sh`: "one Escape closes the calendar and reaches no client, the keys after it all do"; unit `escape_closes_the_tooltip_of_a_bar_and_reaches_no_window_ti_76` (state.rs) |
| ti-74 | 02b358875 | f8a7f1a94 | same cell (same cause) |

### Cause
The premise "a key is dropped under the open calendar" does not hold: with the calendar showing, "ls" typed reaches the client whole (probe window with `--report`: key 38, key 31; the cell's first check, green on head). The calendar is a hover tooltip of the real waybar (`tooltip-format {calendar}`), an xdg popup with no grab: it owns no keyboard. What is lost is the Escape that closes it. The persona pressed Escape to close the calendar (ti-74: it stayed), the Escape went to the terminal, and bash reads Escape then a letter as Meta-l: the "l" of "ls" is eaten (shows "echo SVEN1 ;s"). Confirmed in a persona session (`tests/persona/session.sh tiling`, foot, `act.py`): Escape then "ls" gives "s" with no calendar at all ("lssss" after three Escape/ls rounds). So ti-76 and ti-74 are one cause: nothing took the Escape of a person who wants the popup gone.
### Fix
`State::dismiss_layer_popups` (layers.rs) sends popup_done to the open popups of layer surfaces; `closes_layer_popup` (input.rs) calls it for a plain Escape, which is then swallowed (press and release). Not while the session locks, a layer surface holds the keyboard (fuzzel) or a popup grab holds it (menus take their keys); a node that has the keyboard still gets its Escape first. An Escape with no tooltip open is the client's.
### Cell
Red on 3d2bd0d0a (3 of 3): ok for the typed keys, FAIL "one Escape did not close the calendar (ti-74)". Green after, 3 of 3 alone (and 6 of 6 during development). The cell waits for the bar, shows the calendar by one pointer move and a pause (a moving pointer keeps GTK from showing the tooltip), reads the client's keys from `chora-probe window --report`, and has no sleeps.
### Gate
Full run `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` on f8a7f1a94 (/tmp/merge-gate.tPHGbY): every step PASS, "all steps passed", 5641 s, no flakes. `pgrep -fa 'chora --headless'` empty at the end.
