## Goal 1 not reached: no visible way to find the tiling config from the desktop
kind: ux
persona: hacker, tech affinity 4, keyboard
flavor: tiling
severity: high
task: L2
check: none
steps: super+Return to open a terminal; ls ~/.config; ls /home/user; grep -rl gap_inner /etc /root /home/user/.config; find / -iname '*tiling*'; clicked Looks in the top bar. Only found unrelated files (logs, design notes, my own Claude transcripts). Config was only reached later by accident with super+s (Edit settings, listed at the bottom of the Keys panel).
expected: a clear, discoverable place to change gap_inner (for example a Settings entry, or the config path named on screen), so I can edit it in the terminal and reload.
actual: no config file in the usual locations; the Looks button opens a "Move this window to" palette with "No other look is running". The config path only shows once the editor is open (/config/chora/chora-tiling.yaml). check.py reported: gap_inner is still 12 on disk.
evidence: /tmp/persona.z96x4o/shots/002.png, 004.png, 005.png, 007.png, 008.png, 009.png, 021.png; actions in /tmp/persona-round/keep/hacker/actions.jsonl

## Goal 2 check failed after the window closed
kind: issue
persona: hacker, tech affinity 4, keyboard
flavor: tiling
severity: low
task: L1
check: none
steps: super+Return; type "exit" and Return in the only terminal.
expected: window closes and focus goes to the next window or the empty workspace, as the check expects.
actual: the terminal closed and the workspace went empty (shot 011). check.py reported "expected the focus with tiling, holders []". I cannot tell from the screen what it expected, so this may be a check artifact.
evidence: /tmp/persona.z96x4o/shots/011.png; /tmp/persona-round/keep/hacker/actions.jsonl

## Layout tooltip stays on screen and covers the editor's first line
kind: issue
persona: hacker, tech affinity 4, keyboard
flavor: tiling
severity: medium
task: none
check: none
steps: double-clicked the "Tile" label in the top bar; then waited about 3 seconds and looked again; later used super+shift+c to close a window.
expected: the "Next layout (Super+Shift+Space)" hint fades after a moment.
actual: the hint stays at the top-centre, over the first line of the vim pane, and is still there after several seconds and after the close (shots 023, 024, 025).
evidence: /tmp/persona.z96x4o/shots/023.png, 024.png, 025.png

## Narrow panes in "Tile bottom" show duplicated and garbled text
kind: issue
persona: hacker, tech affinity 4, keyboard
flavor: tiling
severity: medium
task: none
check: none
steps: double-clicked the "Tile" label (layout became "Tile bottom"); looked again after 3 seconds.
expected: the terminal text in the seven small bottom panes reflows cleanly, with one prompt per line.
actual: lines repeat (for example "root@vm:/home/user/chora#" printed twice), and words are cut into fragments such as "root@vm:/home/usroot". It stays that way after waiting, and the same look persists after closing a window (shots 023-025).
evidence: /tmp/persona.z96x4o/shots/023.png, 024.png, 025.png

## Double-click on the Tile label changes the layout twice without clear feedback
kind: ux
persona: hacker, tech affinity 4, keyboard
flavor: tiling
severity: low
task: none
check: none
steps: double-clicked the "Tile" label in the top bar.
expected: one click or a visible menu to pick a layout.
actual: the layout cycled twice to "Tile bottom" and the only hint was the tooltip. A person who double-clicks by habit ends up in an unexpected layout.
evidence: /tmp/persona.z96x4o/shots/022.png, 023.png

## Drag on the pane divider does not resize the panes
kind: feature
persona: hacker, tech affinity 4, keyboard
flavor: tiling
severity: low
task: none
check: none
steps: dragged from the gap between the left and right panes (640,400) to (900,400).
expected: the divider moves and the panes resize.
actual: no resize. The pane under the release point gained focus instead. Resizing works only with super+L and super+H (shot 022).
evidence: /tmp/persona.z96x4o/shots/017.png, 018.png, 022.png

## "Listening" indicator overlaps the bottom-right terminal
kind: ux
persona: hacker, tech affinity 4, keyboard
flavor: tiling
severity: low
task: none
check: none
steps: opened seven terminals with super+Return, then looked.
expected: the bottom-right pane shows its contents clear of the status pill.
actual: the "Listening" pill and dot sit over the bottom of the bottom-right terminal (shots 014, 016, 018, 019).
evidence: /tmp/persona.z96x4o/shots/014.png, 019.png

## Editor status line disappeared after a resize
kind: issue
persona: hacker, tech affinity 4, keyboard
flavor: tiling
severity: low
task: none
check: none
steps: super+s opened the config in vim; then super+l three times and super+h once.
expected: the file name and size stay on the vim status line.
actual: before the resize the bottom line showed the file name, the line count and "Top". After the resize only "1,1  Top" is shown. I am not sure whether this is a real loss or just a message cleared by redraw.
evidence: /tmp/persona.z96x4o/shots/021.png, 022.png
