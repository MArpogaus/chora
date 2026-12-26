## Volume button mutes instead of changing volume
kind: issue
persona: Murat, 52, mouse only
flavor: mc
severity: high
task: none
check: none
steps: Opened Programs, started Foot, clicked "Volume 50%" at bottom right (click), then clicked it again to undo.
expected: Clicking the volume control opens a level control (slider or +/- buttons) so I can make it louder or quieter.
actual: One click changes the label to "Muted"; a second click returns it to "Volume 50%". The level never changes and there is no way to pick a volume with the mouse.
evidence: /tmp/persona.VZ63A6/shots/008.png, /tmp/persona.VZ63A6/shots/009.png
status: new

## Volume cannot be changed by scroll or drag
kind: feature
persona: Murat, 52, mouse only
flavor: mc
severity: high
task: none
check: none
steps: Hovered over "Volume 50%", scrolled up 3 notches; then dragged from the button 45 px to the right.
expected: Scrolling or dragging across the volume control moves the level up or down, as on a remote-friendly media center.
actual: Scroll does nothing (still 50%). The drag acted as a click and muted the sound ("Muted" shown).
evidence: /tmp/persona.VZ63A6/shots/010.png, /tmp/persona.VZ63A6/shots/011.png
status: new

## Mute state barely visible, two mute labels
kind: ux
persona: Murat, 52, mouse only
flavor: mc
severity: medium
task: none
check: none
steps: Clicked "Volume 50%" once to mute; looked at the whole screen.
expected: A clear "muted" state, one place to see it, and one matching mute control.
actual: Only the small grey word "Muted" changes at the bottom right. The top right "Mute" label next to Listening stays the same, so it is unclear which control does what and whether sound is off.
evidence: /tmp/persona.VZ63A6/shots/008.png
status: new

## LibreOffice Writer does not start from Programs
kind: issue
persona: Murat, 52, mouse only
flavor: mc
severity: high
task: none
check: none
steps: Clicked Programs, clicked "LibreOffice Writer" in the list; waited 6 s and looked; reopened Programs and clicked Writer again, waited 3 s and looked.
expected: Writer opens full screen (or at least shows a starting message), with a text area I can click into.
actual: The list closes and nothing appears. No window, no spinner, no message. Second attempt identical. The only program that opened was Foot.
evidence: /tmp/persona.VZ63A6/shots/003.png, /tmp/persona.VZ63A6/shots/004.png, /tmp/persona.VZ63A6/shots/019.png
status: new

## No mouse way back from the full-screen terminal
kind: issue
persona: Murat, 52, mouse only
flavor: mc
severity: high
task: none
check: none
steps: With Foot open full screen, clicked the "7 FOOT" title, dragged across the page from right to left, and right-clicked in the terminal. Looked after each.
expected: A visible Back or Close control, or a click on the title or edge, returns me to the home view.
actual: Nothing changes. The bottom navigation ("Overview", "The Morning") and the key hints are hidden under the terminal, and the only way out is the Esc key, which a mouse-only user does not have. I stayed in Foot for the rest of the round.
evidence: /tmp/persona.VZ63A6/shots/013.png, /tmp/persona.VZ63A6/shots/017.png, /tmp/persona.VZ63A6/shots/018.png
status: new

## Terminal text too small to read from 3 m
kind: ux
persona: Murat, 52, mouse only
flavor: mc
severity: medium
task: none
check: none
steps: Started Foot and looked at the full screen at 1280 px.
expected: Text large enough to read at 3 m, as on a TV.
actual: Terminal text is about 8 px tall and the warning line sits right under the top header, nearly touching it. The typed sentence is hard to read from a sofa.
evidence: /tmp/persona.VZ63A6/shots/007.png
status: new

## Programs list text small in a monospace font
kind: ux
persona: Murat, 52, mouse only
flavor: mc
severity: medium
task: none
check: none
steps: Clicked Programs at bottom right and looked at the list.
expected: Program names large enough to read at 3 m and easy to click with a remote.
actual: List uses a small monospace font with about 19 px rows, so each row is a small target. Icons are tiny and some (Screenshot, UXTerm, XTerm) have no icon at all, which looks unfinished.
evidence: /tmp/persona.VZ63A6/shots/002.png
status: new

## No visible sign that a clicked program is starting
kind: ux
persona: Murat, 52, mouse only
flavor: mc
severity: medium
task: none
check: none
steps: Clicked "Foot" in the Programs list and looked after 1 s.
expected: Immediate feedback (a title, a highlight, or a starting message) while the program loads.
actual: Foot did appear after about 1 s, but for the first second the screen shows no change at all. For Writer nothing at all appeared (see the Writer finding).
evidence: /tmp/persona.VZ63A6/shots/006.png
status: new

## Right-click in the terminal gives no response
kind: ux
persona: Murat, 52, mouse only
flavor: mc
severity: low
task: none
check: none
steps: Right-clicked in the middle of the Foot terminal and looked.
expected: A small context menu (copy, paste, close) or at least a visible response.
actual: Nothing happens. The screen looks the same.
evidence: /tmp/persona.VZ63A6/shots/018.png
status: new

## Raw system warning shown in the terminal
kind: ux
persona: Murat, 52, mouse only
flavor: mc
severity: low
task: none
check: none
steps: Started Foot and looked at the top of the screen.
expected: A clean first screen for a non-technical user.
actual: The first lines read "warning: 'C' is not a UTF-8 locale, using 'C.UTF-8' instead" and a root shell prompt ("root@vm:/home/user/chora#"). This exposes system internals to a user who should never see a shell.
evidence: /tmp/persona.VZ63A6/shots/006.png
status: new
