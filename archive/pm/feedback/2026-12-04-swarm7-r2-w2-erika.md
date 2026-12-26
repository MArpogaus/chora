## Notepad opens a terminal, not a text editor
kind: issue
persona: Erika
flavor: xp
severity: medium
task: none
check: none
steps: Start > Notepad (single click)
expected: A blank Notepad text window with a title bar and menu where I can type text.
actual: Window titled "Untitled - Notepad" opens with a black console. It shows "warning: 'C' is not a UTF-8 locale, using 'C.UTF-8' instead" and a blinking cursor. Typing is not what a Notepad user expects.
evidence: /tmp/persona.muUxLq/shots/003.png
status: new

## Start > LibreOffice Calc gives no window
kind: issue
persona: Erika
flavor: xp
severity: medium
task: none
check: none
steps: Start (click), then click LibreOffice Calc. Waited about 11 seconds.
expected: A spreadsheet window opens and gets a taskbar button.
actual: A balloon "Starting libreoffice - Please wait." appears above Clippy. No window appears and no taskbar button is added. Taskbar still shows only Notepad. The balloon later disappears with nothing opened.
evidence: /tmp/persona.muUxLq/shots/005.png
status: new

## My Computer and My Documents icons do nothing but show an error
kind: issue
persona: Erika
flavor: xp
severity: high
task: none
check: none
steps: Double-click the My Computer desktop icon. Later double-click the My Documents desktop icon.
expected: My Computer opens a window listing drives. My Documents opens my documents folder.
actual: No window opens. A balloon says "Cannot open thunar. The program is not installed." Same balloon for both icons.
evidence: /tmp/persona.muUxLq/shots/015.png
status: new

## "Cannot open thunar" message uses a program name I do not know
kind: ux
persona: Erika
flavor: xp
severity: medium
task: none
check: none
steps: Double-click the My Computer desktop icon.
expected: A plain message saying what went wrong and what I can do, for example "My Computer could not be opened" and a way to try again.
actual: The balloon names a program "thunar" and says "The program is not installed." I have no idea what thunar is or how to install it, and nothing tells me what to click.
evidence: /tmp/persona.muUxLq/shots/015.png
status: new

## Right-click menu on My Computer has most items greyed out
kind: feature
persona: Erika
flavor: xp
severity: medium
task: none
check: none
steps: Right-click the My Computer desktop icon.
expected: Rename, Delete and Create Shortcut work on a desktop icon, as in XP.
actual: Menu shows Open in black, but Search, Manage, Map Network Drive, Disconnect Network Drive, Create Shortcut, Delete, Rename and Properties are all greyed out and cannot be clicked. I cannot remove or rename the icon from its menu.
evidence: /tmp/persona.muUxLq/shots/025.png
status: new

## Click on the speaker tray icon gives no response
kind: issue
persona: Erika
flavor: xp
severity: low
task: none
check: none
steps: Single-click the speaker icon in the system tray (next to the clock).
expected: A volume slider pops up, as in XP. The Help page "Change the volume" points to this.
actual: Nothing appears. No popup, no balloon, no change on screen.
evidence: /tmp/persona.muUxLq/shots/023.png
status: new

## Help text says everything works with the mouse, then explains a keyboard shortcut
kind: ux
persona: Erika
flavor: xp
severity: low
task: none
check: none
steps: Start > Help and Support, then click "Find a window".
expected: Every line on the page is a mouse instruction, as the page header promises.
actual: Header reads "Everything here also works with the mouse." The body then says "Alt+Tab shows all windows and takes you to the one you pick." That is a keyboard-only instruction with no mouse alternative given.
evidence: /tmp/persona.muUxLq/shots/022.png
status: new

## Clock dialog shows an unexplained time zone code
kind: ux
persona: Erika
flavor: xp
severity: low
task: none
check: none
steps: Single-click the clock in the lower-right corner.
expected: Plain wording about the time zone, such as the city or "Coordinated Universal Time".
actual: Date and Time Properties opens. The line "Current time zone: Etc/UTC" uses a database-style name that a non-technical user will not recognise.
evidence: /tmp/persona.muUxLq/shots/019.png
status: new
