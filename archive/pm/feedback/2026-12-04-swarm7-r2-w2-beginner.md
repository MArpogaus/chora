## LibreOffice Calc from Apps menu opens nothing
kind: issue
persona: beginner
flavor: tiling
severity: medium
task: none
check: none
steps: click Apps (top bar) -> click "LibreOffice Calc"; wait 4 s; screenshot. Repeated once more after reopening Apps.
expected: a spreadsheet window opens (tiled beside or instead of the terminal), or a visible message that it is starting.
actual: nothing opens, no window, no spinner, no message. The Apps menu closes and the screen looks unchanged. (Writer silence is a known issue; Calc behaves the same way and is not on that list.)
evidence: /tmp/persona.xdRYnN/shots/006.png
status: new

## Looks button opens a "Move this window to" menu with only "No other look is running"
kind: issue
persona: beginner
flavor: tiling
severity: medium
task: none
check: none
steps: click "Looks" on the top bar; read the popup; press Escape.
expected: a menu of visual styles (looks) to switch between, or a clear empty state such as "No other looks installed".
actual: the popup is titled "Move this window to" and its only row is "No other look is running". The label does not match the button and the word "look" is unexplained jargon. A beginner would not know how to change the theme from here.
evidence: /tmp/persona.xdRYnN/shots/013.png
status: new

## Mouse drag on a terminal selects text instead of moving the window
kind: ux
persona: beginner
flavor: tiling
severity: medium
task: none
check: none
steps: drag inside the left terminal from (300,400) to the top bar (640,24); drag it to the top edge (950,2); drag to bottom-left corner (2,795). Screenshot after each.
expected: the window moves or floats when dragged, as on Windows and macOS.
actual: each drag highlights text in the terminal (the "instead" word and the prompt are selected) and the window stays where it was. The only move gesture is Super+drag, listed in the Keys panel under "Mouse", which a mouse-only user cannot hold a key for. There is no visible move handle.
evidence: /tmp/persona.xdRYnN/shots/015.png
status: new

## Text selection left highlighted in the unfocused terminal
kind: issue
persona: beginner
flavor: tiling
severity: low
task: none
check: none
steps: drag across the right terminal's first line (950,400 to 950,2), then click the left terminal and then the Tile label.
expected: selection clears when focus moves, or it is not drawn in an unfocused terminal.
actual: the "C.UTF-8  instead" highlight stays drawn in the right terminal after focus has moved to the left terminal and after the layout changed.
evidence: /tmp/persona.xdRYnN/shots/016.png
status: new

## Double-click on a terminal edge leaves a stuck inverted prompt
kind: issue
persona: beginner
flavor: tiling
severity: low
task: none
check: none
steps: double-click on the left terminal's left border at (14,400); screenshot.
expected: nothing changes, or the double-click selects a word in the terminal and clears on the next click.
actual: the prompt "root@vm:/home/user/chora#" is drawn as an inverted block that remains after several clicks.
evidence: /tmp/persona.xdRYnN/shots/011.png
status: new

## Clicking the "Tile" label silently changes the layout and moves focus
kind: ux
persona: beginner
flavor: tiling
severity: low
task: none
check: none
steps: click the "Tile" label on the top bar (471,24); screenshot.
expected: a visible menu of layouts, or an obvious reason for the change.
actual: the label changes to "Tile left", the two terminals are re-laid out, and focus moves to the right window. The only hint is a tooltip "Next layout (Super+Shift+Space)", which points to a keyboard shortcut the mouse user does not have. No menu of layouts appears.
evidence: /tmp/persona.xdRYnN/shots/012.png
status: new

## Keys panel has no close control for a mouse user
kind: ux
persona: beginner
flavor: tiling
severity: low
task: none
check: none
steps: click "Keys" on the top bar; read the panel; click "Keys" again; click tag 2 (198,24).
expected: a visible close button or an obvious way to dismiss the panel with the mouse.
actual: the panel says "Esc closes it" and has no X. Clicking "Keys" again did close it, but that is not obvious. The panel covers the windows while open.
evidence: /tmp/persona.xdRYnN/shots/008.png
status: new

## "Listening" pill and dot are unexplained and clicking them does nothing
kind: ux
persona: beginner
flavor: tiling
severity: low
task: none
check: none
steps: click the "Listening" pill with the purple dot at the bottom right (1183,764); screenshot.
expected: an explanation of what is listening (for example a voice assistant) and what clicking does, or a response to the click.
actual: no response and no label explaining the word "Listening". A beginner cannot tell whether the computer is recording them.
evidence: /tmp/persona.xdRYnN/shots/019.png
status: new

## Switching to an empty tag shows a blank desktop with no hint
kind: ux
persona: beginner
flavor: tiling
severity: low
task: none
check: none
steps: click tag "2" on the top bar (198,24) while tag 1 holds two terminals; screenshot; click tag "1" (172,24).
expected: a short hint on an empty tag (for example "Empty. Use Apps to open a program here.") or the way to move windows between tags.
actual: a blank wallpaper with no hint. The top bar has no way to move a window to another tag by mouse, so a beginner cannot tell how windows get there.
evidence: /tmp/persona.xdRYnN/shots/009.png
status: new
