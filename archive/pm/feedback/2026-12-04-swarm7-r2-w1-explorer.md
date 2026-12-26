## Cube turns change the label but the 3D view never rotates
kind: issue
persona: explorer
flavor: construct
severity: high
task: none
check: none
steps: Super+C (cube overview), Ctrl+Alt+Right, wait 3 s, look; Ctrl+Alt+Right again, look; Ctrl+Alt+Left, wait 3 s, look; Return into a face, Alt+Esc back to cube, look
expected: Turning the cube moves the view so the face I turn to is in front, with its windows visible on the sides.
actual: The caption under the front face steps "XP 1 -> XP 2 -> XP 3 -> XP 2 -> XP 4", but the picture is identical in every shot: same XP wallpaper in front, same two Terminal panels on the sides. Turning feels like a dead key apart from the caption.
evidence: /tmp/persona.fkMLIb/shots/005.png, /tmp/persona.fkMLIb/shots/007.png, /tmp/persona.fkMLIb/shots/008.png, /tmp/persona.fkMLIb/shots/009.png, /tmp/persona.fkMLIb/shots/015.png
status: new

## Terminal windows shown in the cube overview are missing on their desktop faces
kind: issue
persona: explorer
flavor: construct
severity: high
task: none
check: none
steps: Super+T twice from the start screen; Super+C to see the cube (two "Terminal" panels on the sides); then Return into faces 2, 3, 4 and 1 in turn, with Alt+Esc back out in between
expected: The two terminals sit on their desktop faces, so stepping into a face shows its terminal and the taskbar lists it.
actual: The cube shows two Terminal panels, but every face I stepped into shows a bare XP desktop with no window, and the taskbar has no window buttons. The terminals can be found only in the overview.
evidence: /tmp/persona.fkMLIb/shots/005.png, /tmp/persona.fkMLIb/shots/011.png, /tmp/persona.fkMLIb/shots/013.png, /tmp/persona.fkMLIb/shots/014.png, /tmp/persona.fkMLIb/shots/017.png
status: new

## Clicking the Terminal row on the start card does nothing
kind: issue
persona: explorer
flavor: construct
severity: medium
task: none
check: none
steps: Start screen "Nothing is open yet" card, click the "Terminal" row (the card says "Click a row or press its keys")
expected: The row opens a terminal, as the card invites.
actual: No change at all. Only the Super+T key opened a terminal.
evidence: /tmp/persona.fkMLIb/shots/001.png, /tmp/persona.fkMLIb/shots/002.png
status: new

## Clicking a face in the cube does nothing despite the hint "Click: Fly in"
kind: issue
persona: explorer
flavor: construct
severity: medium
task: none
check: none
steps: Super+C, then click the left Terminal panel (about 208,400 in screen coordinates)
expected: Clicking the face flies me into it, as the bottom hint bar says.
actual: Nothing happened. Return ("Step in") was the only way in that worked.
evidence: /tmp/persona.fkMLIb/shots/010.png
status: new

## Dragging a window title bar or a cube panel does not move it
kind: issue
persona: explorer
flavor: construct
severity: medium
task: none
check: none
steps: Open a terminal on face 1 (Super+T), drag its title bar from (250,35) to (1270,300); also drag the left Terminal panel in the cube from (208,400) to (640,400)
expected: The window follows the drag, and is moved toward the edge or onto another face.
actual: The window stayed exactly where it was, and the cube panel did not move. The window was moved only by Super+Alt+4.
evidence: /tmp/persona.fkMLIb/shots/016.png, /tmp/persona.fkMLIb/shots/019.png
status: new

## Second Super+T gives no visible feedback
kind: ux
persona: explorer
flavor: construct
severity: low
task: none
check: none
steps: Super+T, look; Super+T again, look
expected: A second terminal appears on screen, or some sign shows that a second one was made.
actual: The screen is the same after the second press. The second terminal showed up only later, in the cube overview, as a panel on a side. Nothing tells me that two windows were made.
evidence: /tmp/persona.fkMLIb/shots/003.png, /tmp/persona.fkMLIb/shots/004.png, /tmp/persona.fkMLIb/shots/005.png
status: new

## Pulled-out window loses its frame and has no label
kind: ux
persona: explorer
flavor: construct
severity: low
task: none
check: none
steps: Open a terminal on face 1 (Super+T), then Super+Alt+4 (hint: "Pull out")
expected: The window stays recognisable (title, controls, or a label showing which face it came from) while it is out of its face.
actual: The window turns into a bare dark rectangle with no title bar, no taskbar button and no label, floating in empty space. Nothing says what it is or how to get back to its face, apart from the hint "Super Alt 2 Put back".
evidence: /tmp/persona.fkMLIb/shots/018.png, /tmp/persona.fkMLIb/shots/020.png
status: new
