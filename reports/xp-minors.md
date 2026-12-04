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
