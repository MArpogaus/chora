## Looks menu stays open after clicking outside or switching workspace
kind: ux
persona: beginner3, tech affinity 1, mouse mostly plus a few keys
flavor: tiling
severity: medium
task: none
check: none
steps: Clicked Looks in the bar (menu "Move this window to" opened). Clicked empty desktop to dismiss: menu stayed. Clicked workspace 2, menu still on top of the empty workspace. Clicked workspace 1: still there. Clicked Looks label again: still there. Pressed Escape: closed.
expected: Clicking outside the menu, or clicking Looks again, closes it. The menu does not follow me across workspaces.
actual: Only Escape closed it. Clicking outside, switching workspace and re-clicking Looks all left it open. It also shows "No other look is running", which is a dead end for me.
evidence: /tmp/persona.hUSJhT/shots/016.png, /tmp/persona.hUSJhT/shots/017.png, /tmp/persona.hUSJhT/shots/018.png, /tmp/persona.hUSJhT/shots/019.png, /tmp/persona.hUSJhT/shots/020.png (actions: click 116 24, click 640 700, click 198 24, click 171 24, click 116 24, key Escape)
status: new

## Screenshot from power menu gives no feedback
kind: ux
persona: beginner3, tech affinity 1, mouse mostly plus a few keys
flavor: tiling
severity: medium
task: T4:screenshot
check: none
steps: Opened Keys panel (it said power icon has screenshot). Clicked power icon, which showed Lock, Log out, Restart, Shut down, Screenshot. Clicked Screenshot.
expected: Some sign that a screenshot was taken, such as a flash, a short notice, or a confirmation.
actual: The menu closed and the screen looked exactly the same. Nothing told me the screenshot was saved or where it went.
evidence: /tmp/persona.hUSJhT/shots/010.png (menu), /tmp/persona.hUSJhT/shots/011.png (after click). actions: click 1247 24, click 546 516
status: new

## Terminal window has no close control and no right-click menu
kind: feature
persona: beginner3, tech affinity 1, mouse mostly plus a few keys
flavor: tiling
severity: medium
task: none
check: none
steps: With one terminal filling the screen, I looked for a way to close it. Right-clicked the middle of the terminal.
expected: A close button, a title bar, or a right-click menu with Close.
actual: No title bar or close button on the terminal. Right-click did nothing. The only close I found was the Close button on the helper chat panel, which worked. I did not find a mouse way to close a terminal.
evidence: /tmp/persona.hUSJhT/shots/014.png (chat closed, terminal full), /tmp/persona.hUSJhT/shots/015.png (after right-click). actions: click 1209 126, click 640 400 right
status: new

## Dragging the divider between two stacked terminals does not resize them
kind: feature
persona: beginner3, tech affinity 1, mouse mostly plus a few keys
flavor: tiling
severity: low
task: none
check: none
steps: Opened a second terminal (Apps, Foot) and clicked Tile to get "Tile top" with two terminals stacked. Dragged the border between them upward.
expected: The top terminal gets shorter and the bottom one taller.
actual: Nothing resized. The drag only moved focus to the top terminal (its border lit up). Uncertain whether resize-by-drag is meant to exist here.
evidence: /tmp/persona.hUSJhT/shots/022.png (before), /tmp/persona.hUSJhT/shots/023.png (after drag). actions: click 66 24 (Apps), click 420 330 (Foot), click 471 24 (layout), drag 640 420 640 250
status: new

## Layout label changes but two-window arrangement does not visibly change
kind: ux
persona: beginner3, tech affinity 1, mouse mostly plus a few keys
flavor: tiling
severity: low
task: none
check: none
steps: With the terminal and helper chat side by side, clicked the layout label in the bar. It read "Tile left". Clicked again: "Tile bottom".
expected: Each click changes how the two windows are arranged, or the label means nothing visible.
actual: The label changes with a tooltip "Next layout (Super+Shift+Space)", but the two windows stay exactly as before. I could not tell what each layout does.
evidence: /tmp/persona.hUSJhT/shots/011.png (before), /tmp/persona.hUSJhT/shots/012.png (Tile left), /tmp/persona.hUSJhT/shots/013.png (Tile bottom). actions: click 471 24 twice
status: new

## Apps entry ImageMagick gives no visible result
kind: issue
persona: beginner3, tech affinity 1, mouse mostly plus a few keys
flavor: tiling
severity: low
task: T1
check: none
steps: Opened Apps and clicked ImageMagick (color depth=q16) as the second program.
expected: A window or some visible sign that a program started.
actual: The menu closed and no new window appeared. I may have picked a command-line tool, but nothing on screen said so, so I moved on to the helper chat.
evidence: /tmp/persona.hUSJhT/shots/005.png (before pick in 004.png). actions: click 66 24, click 480 441
status: new

## Small leftover mark under workspace tag 1 after switching
kind: ux
persona: beginner3, tech affinity 1, mouse mostly plus a few keys
flavor: tiling
severity: low
task: none
check: none
steps: Double-clicked workspace tag 2 to switch, then looked at the bar.
expected: The bar shows only the current workspace highlighted.
actual: Workspace 2 is highlighted, and a small curved mark sits under tag 1 (the previous workspace). It looked like a leftover indicator, but I can't be sure from one capture whether it is a fading animation.
evidence: /tmp/persona.hUSJhT/shots/024.png. action: click 198 24 double
status: new
