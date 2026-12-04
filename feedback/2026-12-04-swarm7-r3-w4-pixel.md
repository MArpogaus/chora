## Window dragged partly off-screen loses its title-bar buttons
kind: ux
persona: pixel-watcher, tech affinity 3, mouse and keys (mouse only used)
flavor: xp
severity: medium
task: none
check: none
steps: Dragged the foot window title bar from (500,300) to (1100,5), so the window sat at the top-right and ran off the right screen edge. Then dragged it back to view.
expected: Minimize, maximize and close buttons stay reachable, or the window cannot be pushed so far off-screen that its controls disappear.
actual: The right part of the window went off the screen and the minimize, maximize and close buttons were no longer visible. Only the title text was left. Recovering needed another drag.
evidence: /tmp/persona.yPo6Xq/shots/008.png and /tmp/persona.yPo6Xq/shots/023.png (window off right edge, no buttons). Recovered in /tmp/persona.yPo6Xq/shots/009.png and /tmp/persona.yPo6Xq/shots/024.png. Action log: /tmp/persona-round/keep/pixel4/actions.jsonl
status: new

## Dragging the left edge of a window moves the whole window instead of resizing
kind: issue
persona: pixel-watcher, tech affinity 3, mouse and keys (mouse only used)
flavor: xp
severity: medium
task: none
check: none
steps: With the foot window at the left edge of the screen (x about 332), dragged from the left border at (332,500) to (100,500) to widen it.
expected: The left border moves and the window gets wider, with the right edge fixed.
actual: The whole window moved left by about 232 px. The title text moved with it, and the right edge stayed off-screen, so the window did not get wider.
evidence: /tmp/persona.yPo6Xq/shots/010.png (compare with /tmp/persona.yPo6Xq/shots/009.png before the drag). Action log: /tmp/persona-round/keep/pixel4/actions.jsonl
status: new

## Resizing from the bottom-right corner works, but the window is drawn under Clippy
kind: ux
persona: pixel-watcher, tech affinity 3, mouse and keys (mouse only used)
flavor: xp
severity: low
task: none
check: none
steps: Dragged the bottom-right corner of the foot window from (1119,740) to (1270,600) to enlarge it, with the window at the bottom of the screen.
expected: The window grows and its title-bar buttons stay visible.
actual: The window grew as expected. Clippy sits above its title bar and covers the minimize and maximize buttons, so only the close button shows. Dragging the window up cleared it (shot 022).
evidence: /tmp/persona.yPo6Xq/shots/021.png (buttons hidden behind Clippy), /tmp/persona.yPo6Xq/shots/022.png (after moving the window). Action log: /tmp/persona-round/keep/pixel4/actions.jsonl
status: new

## Window extends behind the taskbar and its bottom edge is hidden
kind: issue
persona: pixel-watcher, tech affinity 3, mouse and keys (mouse only used)
flavor: xp
severity: low
task: none
check: none
steps: Dragged the foot window title bar from (400,36) to (300,300) after it had been resized to about 1000x700.
expected: The window stops above the taskbar, or its bottom edge stays visible.
actual: The window's bottom edge was drawn behind the taskbar. The bottom of the terminal, and any bottom border, was hidden.
evidence: /tmp/persona.yPo6Xq/shots/007.png. Action log: /tmp/persona-round/keep/pixel4/actions.jsonl
status: new

## Maximized terminal text sits flush against the window edge
kind: ux
persona: pixel-watcher, tech affinity 3, mouse and keys (mouse only used)
flavor: xp
severity: low
task: none
check: none
steps: Double-clicked the foot title bar to maximize the window.
expected: The text has a small inset from the window's left and top edges, as in the restored view.
actual: The first character of each line touches the left edge of the screen and the first line touches the title bar. The restored window has the same problem when it is moved partly off-screen.
evidence: /tmp/persona.yPo6Xq/shots/012.png and /tmp/persona.yPo6Xq/shots/016.png. Compare /tmp/persona.yPo6Xq/shots/005.png, where the text has a gap. Action log: /tmp/persona-round/keep/pixel4/actions.jsonl
status: new

## Tray clock text is pale on light blue and hard to read
kind: ux
persona: pixel-watcher, tech affinity 3, mouse and keys (mouse only used)
flavor: xp
severity: low
task: T4:clock
check: none
steps: Read the clock in the bottom-right tray after the terminal opened.
expected: The time is easy to read at a glance.
actual: The white clock text on the light blue tray is small and low contrast. I could read it, but only with effort. The checker also flagged its contrast at about 3.3:1.
evidence: /tmp/persona.yPo6Xq/shots/005.png (clock reads 5:02 PM). Action log: /tmp/persona-round/keep/pixel4/actions.jsonl
status: new

## Slight delay between clicking Terminal in Start and the window appearing
kind: ux
persona: pixel-watcher, tech affinity 3, mouse and keys (mouse only used)
flavor: xp
severity: low
task: T1
check: none
steps: Opened Start, clicked Terminal. Looked immediately, then again after one second.
expected: The window appears at once, or a busy cue shows while it loads.
actual: For the first capture the Start menu had closed and no window and no feedback were shown. The foot window appeared on the next capture, about one second later.
evidence: /tmp/persona.yPo6Xq/shots/003.png (no window yet), /tmp/persona.yPo6Xq/shots/004.png (window open). Action log: /tmp/persona-round/keep/pixel4/actions.jsonl
status: new

ux: noted several items above (title-bar buttons lost off-screen, text flush to the edge, clock contrast, no feedback during launch).
