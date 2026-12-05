# xp minors

## r1

Brief: briefs/xp-minors-r1.md. Lane branch claude/xp-minors-r1, base 670e79d09, head 4b8204268.
Rows xp-51, xp-52, xp-53 of findings/xp.md are fixed.

| Row | Red sha | Fix sha | Cell | Capture (1280x800) |
|-----|---------|---------|------|--------------------|
| xp-51 Date and Time stays after Escape and Alt+F4 | f5d146968 | 83f1e97da | tests/gate-xp-readable.sh, cell datetime-keys (red: both keys left the window) | media/2026-12-04/xp-minors-r1/xp-51-open.png, xp-51-after-escape.png |
| xp-52 helper bubble covers the tray volume popup | 209cdefb7 | 08d64990c, 4b8204268 | tests/gate-xp-popup-bubble.sh (new, in the xp-readable step; red: rows 0 and 1 of the popup showed the bubble fill 255 255 225) | media/2026-12-04/xp-minors-r1/xp-52-popup.png |
| xp-53 Help gives Alt+Tab with no mouse way | 31054a038 | 5a1219cd7 | help::tests::a_line_with_alt_tab_names_the_mouse_way (text assert) | media/2026-12-04/xp-minors-r1/xp-53-help.png |

What changed:
- xp-51: Escape and Alt+F4 close the topmost Date and Time panel (Help too for Alt+F4, which Escape already closed).
- xp-52: the HUD of the helper lives under `screen:NAME`, above any root order of `root`, so a root of the overlay order did not help (tried first, red). A context menu now opens a group of its own under `screen:NAME` (created last, so on top) and removes it at close. Menus on a cube face keep the menu group. The fake core of chora-kit makes the overlay root of an output when a node is created on it.
- xp-53: one line, "With the mouse, click the button of the window on the taskbar.", under the Alt+Tab line.

Gate: `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` EXIT 0 on 4b8204268.
- First full run on the lane: `cube` red twice alone with my first xp-52 fix (a group made per output collided on the flat to cube switch); fixed in 4b8204268 by creating the group per menu.
- Second run: `cube` co-81a "Alt+Escape did not stand back", the filed flake sh-56; cube alone green 3 of 3. Third run (full): EXIT 0.
- The sleep ratchet refused the first form of the new cells (sleep lines); they wait on conditions now (b8dd4bf11).

## r2

Brief: briefs/xp-minors-r2.md. Lane branch claude/xp-minors-r2, base 4b8204268, head d9475eef7.
Rows xp-54 (fixed) and xp-55 (harness) of findings/xp.md.

| Row | Red sha | Fix sha | Cell | Capture (1280x800) |
|-----|---------|---------|------|--------------------|
| xp-54 slider drag closes the volume popup | cfd03206f | 1c9bd9973 | tests/gate-xp-popup-drag.sh (new, in the xp-readable step; red: the popup was gone after the drag) | media/2026-12-04/xp-minors-r2/xp-54-popup-after-drag.png |
| xp-55 left border moves the window | none: not a product fault | none | tests/gate-xp-border.sh (new, 1170043c1, d9475eef7; green: each press 0 to 3 px inside the left border resizes) | media/2026-12-04/xp-minors-r2/xp-55-border-resized.png |

What changed:
- xp-54: a release on the slider row sets the level and leaves the popup open; it closes on a click outside or Escape. The thumb does not move after a set (the rows hold the level read at the opening).
- xp-55: the product resizes from the whole 4 px border. The frame node of a window reaches 10 px of shadow beyond the frame, so a harness that presses at the node edge lands 10 px outside the border (the grip is 6). The cell takes the shadow into account.

Gate: `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` EXIT 0 on d9475eef7. The first run failed the sleep ratchet (a `sleep 900` in the border cell); the cell holds foot with `tail -f /dev/null` now.

## r3

Brief: briefs/xp-minors-r3.md. Lane branch claude/xp-minors-r3, base d9475eef7, head 80c00dfd1. Rows xp-56 to xp-60 of findings/xp.md.
The lane base lacked the xp-50 clamp, so the four commits of xp-drop-r1 were cherry-picked first (f32930c4a, a9e086f68, ef05cdee5, ea9d98b70).

| Row | Red sha | Fix sha | Cell | Capture (1280x800) |
|-----|---------|---------|------|--------------------|
| xp-60 dialog dragged to the bottom edge | caf148e2a (title bar at y 787, taskbar at 770, also at 1920x1080@1.5) | ee23b55b2 (Dialog::drag takes the work area and uses reachable, the helper of xp-50; 80c00dfd1 finds the output by the frame, no new lint allow) | tests/gate-xp-dialog-drag.sh part 2 (xp-readable step) | media/2026-12-05/xp-minors-r3/xp-60-dragged-down.png |
| xp-59 Date and Time snaps back, Cancel dead | none: not reproduced | none | tests/gate-xp-dialog-drag.sh part 1 (green: drag to the top, click, Cancel closes on one click; 1280x800, 1920x1080, 1920x1080@1.5) | media/2026-12-05/xp-minors-r3/xp-59-dragged.png |
| xp-58 no file manager toast | f1f87f20e (unit test of the text) | c0be02938 (the icon double-click shows the notice of Start and Super+E: "No file manager is installed. Install one, or set file_manager in chora-xp.yaml.") | unit test the_notice_without_a_file_manager_says_what_to_do; tests/xp.sh step 13 green | none (text) |
| xp-56 Calc balloon 20 s | none | none | none new | none |

xp-56 stays open: launch.rs already fails a start that ends with a failure at once, and keeps "Please wait" for a program that runs (unit tests a_program_that_ended_without_a_window_is_a_failure_at_once, a_program_that_runs_shows_a_message_only_after_a_moment). A launcher that exits 0 without a window waits 30 s by design. Which case Calc was stays unproven without the real program.

Gate: `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` on 80c00dfd1: all steps passed. The first run failed the ratchets (4 sleeps in the new cell, one new lint allow); both removed. No flake.

## xp-61 r1

Brief: briefs/xp-61-r1.md. Lane branch claude/xp-61-r1, base 56e5528d7 plus 4dd478c86 (mc-volume-r1) and 80c00dfd1 (xp-minors-r3), head 5fc1b5125.
Row xp-61 of findings/xp.md (fixed).

| Row | Red sha | Fix sha | Cell | Captures (1280x800) |
|-----|---------|---------|------|---------------------|
| xp-61 volume slider knob one step behind | b7be78336 | 27ee10416 | tests/gate-xp-volume-knob.sh (new, in the xp-readable step; stateful stand-in wpctl, clicks on the track at 50, 82, 11, 25 %; reads thumb and check marks from a capture; red: after the click at 50 % wpctl reports 0.50, the knob stays at x=1115.5 (30 %) and no row is checked) | media/2026-12-05/xp-61-r1/before-click-50.png, after-click-50.png, after-click-82.png, after-click-11.png, after-click-25.png |

Root cause: xp-54 (1c9bd9973) made a release on the slider row set the level and leave the popup open. The popup rows are built once from the reading at the opening and were never redrawn, so the knob and the check marks stayed at the level of the opening while wpctl, the tray icon and the tooltip had the new one.
Fix (one source of truth): the tick already reads the mixer into `Wm::volume`; `show_volume` now hands that reading to an open volume popup (`Menu::show_volume`), which rebuilds its rows from `context::volume(reading)` and redraws them (thumb, check mark of a preset, Mute check). No second redraw path; another menu or a reading that is not a level is left alone. Unit test: a_new_reading_moves_the_thumb_and_the_check_of_the_open_popup. The check mark follows the level: a preset (50, 25) is checked, 82 and 11 are no preset and nothing is checked.
Also: the sleep ratchet failed on the first gate run (`sleep` in the new cell); the cell waits with until_ok (5fc1b5125). tests/cells-all.txt regenerated (it lacked gate-xp-dialog-drag.sh after the merge of 80c00dfd1).

Gate: `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` on 5fc1b5125: 31 steps PASS, 1 FAIL: layout-dark-s ("dark-1280x720: the notice of a refused give reads ''", the dark twin of sh-63). Rerun alone 3 times: PASS, PASS, PASS (337 s each). Not a cell of this lane; sh-63 stays watched.
