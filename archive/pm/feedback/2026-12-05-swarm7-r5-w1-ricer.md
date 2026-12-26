## Foot terminal renders with tiny text, no padding and a different background
kind: issue
persona: keyboard ricer
flavor: tiling
severity: medium
task: none
check: none
steps: Apps (bar) -> Foot; then Super+Return to add a second terminal on tag 3; Super+h resize.
expected: Foot window matches the other terminals: same font size, inner padding, and dark navy background.
actual: Foot text is very small and touches the top and left edges with no padding. Its background is a flat gray, unlike the navy of the other terminals. The text stays tiny after the layout change and after the resize.
evidence: /tmp/persona.89QU95/shots/014.png (action after Apps->Foot), /tmp/persona.89QU95/shots/015.png, /tmp/persona.89QU95/shots/020.png
status: new

## Stray "~" appears at the shell prompt after a burst of odd keys
kind: issue
persona: keyboard ricer
flavor: tiling
severity: medium
task: none
check: none
steps: Super+Return x3, type "echo fast", Return, Super+f, Super+shift+Return, ctrl+c, Super+q, F11, Escape, Super+shift+space x2.
expected: Chords like Super+shift+space are consumed by the shell and do not add characters to the terminal.
actual: A "~" is typed at the prompt of the focused terminal after the chords, and it stays there. The "^C" from ctrl+c is correct.
evidence: /tmp/persona.89QU95/shots/019.png, /tmp/persona.89QU95/shots/020.png
status: new

## Window body drag does not move the window, it only changes focus
kind: ux
persona: keyboard ricer
flavor: tiling
severity: low
task: none
check: none
steps: Dragged the left terminal from (300,400) to (900,400) in tile-left layout.
expected: Window moves, or the drag gives a visible hint about how to move it.
actual: No window moved. Focus jumped to the right-hand window. No handle or title bar is visible to explain how to move a window.
evidence: /tmp/persona.89QU95/shots/018.png (drag is action 17 of the session)
status: new

## Super+Space opens the Apps launcher, not the layout switch
kind: ux
persona: keyboard ricer
flavor: tiling
severity: low
task: none
check: none
steps: With two terminals open, pressed Super+space hoping to change layout.
expected: Layout changes, as the bar's tooltip implies for the layout key.
actual: The Apps launcher opened. The layout actually changes with Super+Shift+Space, which the tooltip shows only after clicking the layout label. The keys are not discoverable.
evidence: /tmp/persona.89QU95/shots/004.png
status: new

## Super+Left/Right switch tags instead of moving focus
kind: ux
persona: keyboard ricer
flavor: tiling
severity: low
task: none
check: none
steps: Super+Right with two terminals open on tag 1.
expected: Focus moves to the right-hand terminal, as arrow keys usually do in a tiler.
actual: Tag 2 opened, an empty tag. Focus movement is Super+j in practice (it worked), but there is no obvious binding for it.
evidence: /tmp/persona.89QU95/shots/006.png, /tmp/persona.89QU95/shots/008.png
status: new

## Stray underline under tag 1 in the bar after switching tags
kind: ux
persona: keyboard ricer
flavor: tiling
severity: low
task: none
check: none
steps: Super+2 then Super+1, then Super+2 and click tag 3 in the bar.
expected: The bar shows only the active tag and occupied tags with a clear marker.
actual: A small unlabeled arc appears under tag "1" on the other tags. It is not clear whether it marks an occupied tag.
evidence: /tmp/persona.89QU95/shots/006.png, /tmp/persona.89QU95/shots/013.png
status: new

## Fullscreen (Super+f) hides the bar with no on-screen indication
kind: ux
persona: keyboard ricer
flavor: tiling
severity: low
task: none
check: none
steps: Super+f with a terminal focused.
expected: Visible state change, such as a badge, or the bar still shown.
actual: The bar disappears and the window fills the screen. No label shows the mode, and the way back is not shown, though Super+f does toggle it.
evidence: /tmp/persona.89QU95/shots/019.png
status: new

ux: none seen in the Apps launcher (opens from bar and keys, Escape and desktop click both close it), in typing into the focused terminal, or in layout cycling (Tile left, Fair, Spiral) because those worked as expected.
