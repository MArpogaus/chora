## Start menu / double-click on My Computer opens an error toast, not a window
kind: issue
persona: Erika, 74, mouse only
flavor: xp
severity: high
task: none
check: none
steps: Double-click the My Computer desktop icon. Then open Start and click My Computer in the right column.
expected: A My Computer window opens showing drives and folders.
actual: Double-click shows a balloon "Cannot open thunar - The program is not installed." Start > My Computer shows "No file manager - No file manager is installed. Ask whoever looks after this computer to install one. To name one yourself: file_manager in chora-xp.yaml". No window opens either way, and the message names a Linux program and a config file.
evidence: /tmp/persona.gRb3nD/shots/008.png, /tmp/persona.gRb3nD/shots/010.png
status: new

## Clippy answers a question with just "Hello"
kind: issue
persona: Erika, 74, mouse only
flavor: xp
severity: high
task: none
check: none
steps: Click the paperclip helper on the desktop. Click the message box, type "How do I save my letter?", press Enter, wait about 8 seconds.
expected: The helper answers the question about saving a letter.
actual: The reply shows only "atlas: Hello". The question is not answered and no follow-up is offered.
evidence: /tmp/persona.gRb3nD/shots/003.png
status: new

## Date and Time window jumps back after being dragged, and Cancel does nothing
kind: issue
persona: Erika, 74, mouse only
flavor: xp
severity: high
task: none
check: none
steps: Right-click the desktop icon area, open Control Panel > Date and Time from Start. Drag the window by its title bar to the upper area. Click Cancel at its new position. Click the clock.
expected: The window moves and stays put; Cancel closes it.
actual: After the drag the window reappears at its original centre position. Cancel at the new spot and at the old spot both did nothing; the window stayed open until the title-bar X was clicked. The clock click showed no feedback.
evidence: /tmp/persona.gRb3nD/shots/013.png, /tmp/persona.gRb3nD/shots/014.png, /tmp/persona.gRb3nD/shots/015.png
status: new

## Helper chat stays open after Escape and covers other windows
kind: ux
persona: Erika, 74, mouse only
flavor: xp
severity: medium
task: none
check: none
steps: Open the paperclip chat, press Escape. Then open Date and Time and Display Properties and drag them about.
expected: Escape closes the chat, or it at least stays out of the way of windows I am working in.
actual: The chat stays open after Escape. It sits on top of the Date and Time window and hides its right side and its buttons. It only closes with the small X.
evidence: /tmp/persona.gRb3nD/shots/018.png
status: new

## Dialog dragged to the bottom edge is drawn over the taskbar and cut off
kind: ux
persona: Erika, 74, mouse only
flavor: xp
severity: low
task: none
check: none
steps: Open Display Properties from the desktop right-click menu. Drag its title bar down to the taskbar.
expected: The window stops at the edge or sits cleanly above the taskbar, with its title bar and buttons visible.
actual: The window is drawn as a thin strip just above the taskbar and its lower part is cut off. Its taskbar button still appears, so it is unclear how to reach the controls.
evidence: /tmp/persona.gRb3nD/shots/018.png
status: new

## Desktop icon stays highlighted after clicking elsewhere
kind: ux
persona: Erika, 74, mouse only
flavor: xp
severity: low
task: none
check: none
steps: Double-click My Computer on the desktop (it fails, see the toast finding). Then click the desktop, the Start button and the tray.
expected: The selection on the My Computer icon clears when I click somewhere else.
actual: The label keeps its blue highlight across later clicks on the desktop, Start menu and tray, so the icon looks still selected.
evidence: /tmp/persona.gRb3nD/shots/008.png, /tmp/persona.gRb3nD/shots/018.png
status: new
