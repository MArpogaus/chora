## Notepad opens a black terminal window with a shell warning
kind: issue
persona: Erika, 74, mouse only
flavor: xp
severity: high
task: none
check: none
steps: Start menu > Notepad; click inside the window; typed "I went to the shop today."
expected: A plain white text editor with an empty untitled page, where the typed sentence appears under the cursor.
actual: The window is a dark terminal (monospace font, black background). The first line reads "warning: 'C' is not a UTF-8 locale, using 'C.UTF-8' instead", which is machine text, before my sentence. The title bar icon is a terminal icon, not the Notepad icon from the Start menu.
evidence: /tmp/persona.NdxdTL/shots/003.png, /tmp/persona.NdxdTL/shots/004.png
status: new

## Notepad has no menus, no File or Save
kind: feature
persona: Erika, 74, mouse only
flavor: xp
severity: high
task: none
check: none
steps: Opened Notepad from Start; looked at the window; tried nothing else because there was no menu bar to click.
expected: A menu bar with File, Edit, Format, View, Help, so I can save or print my text as a normal XP user would expect.
actual: Only the title bar and the text area. No menu bar, no File or Save, so I cannot save what I typed.
evidence: /tmp/persona.NdxdTL/shots/004.png
status: new

## LibreOffice Calc: "Starting libreoffice, Please wait" balloon never clears
kind: issue
persona: Erika, 74, mouse only
flavor: xp
severity: high
task: none
check: none
steps: Start menu > LibreOffice Calc; waited about 3 s, then 4 s, then 8 s more, with a look after each.
expected: The program window appears, or the balloon says it failed. Its taskbar button appears when it starts.
actual: The Clippy balloon "Starting libreoffice / Please wait." stayed on screen for more than 15 s. No window and no taskbar button appeared. I had no way to tell if it was still loading or had failed, and I would have clicked again.
evidence: /tmp/persona.NdxdTL/shots/008.png, /tmp/persona.NdxdTL/shots/009.png, /tmp/persona.NdxdTL/shots/010.png
status: new

## Second program opens as a raw terminal named "foot" with a shell prompt
kind: ux
persona: Erika, 74, mouse only
flavor: xp
severity: medium
task: none
check: none
steps: Start menu > Terminal (second program, after Calc failed).
expected: A labelled program window with a friendly title, and no shell prompt shown to the user.
actual: The window title is "foot" (an internal name), a warning line appears, and the prompt "root@vm:/home/user/chora#" is shown. A non-technical user would not know what to type or what this is.
evidence: /tmp/persona.NdxdTL/shots/011.png
status: new

## Taskbar button still looks pressed after minimising a window
kind: issue
persona: Erika, 74, mouse only
flavor: xp
severity: low
task: none
check: none
steps: With Notepad and foot open, clicked Notepad's taskbar button, then its minimise button.
expected: Notepad disappears and its taskbar button looks normal (raised), while the active window's button looks pressed.
actual: After minimise, both "Untitled - Notepad" and "foot" buttons looked similarly pressed, so it was not clear which window was active.
evidence: /tmp/persona.NdxdTL/shots/013.png
status: new

## Dragging a maximised window's title bar does nothing
kind: issue
persona: Erika, 74, mouse only
flavor: xp
severity: medium
task: none
check: none
steps: Double-clicked the Notepad title bar to maximise it (done with two double-clicks, one of which hit the text area); then dragged the title bar from (600,12) to (300,400).
expected: As in XP, dragging a maximised window's title bar restores it to its old size and moves it with the mouse.
actual: The window stayed maximised and did not move. The drag had no effect, with no feedback.
evidence: /tmp/persona.NdxdTL/shots/017.png, /tmp/persona.NdxdTL/shots/021.png
status: new

## Clippy stays on top of a maximised window and covers its text
kind: ux
persona: Erika, 74, mouse only
flavor: xp
severity: low
task: none
check: none
steps: With Notepad maximised, looked at the screen.
expected: Clippy sits on the desktop, and windows cover it when they are in front, or it is at least out of the way of the text.
actual: Clippy is drawn above the maximised window, at the bottom right corner, over the text area. It is harmless but it looks cluttered and it is not clear how to dismiss it.
evidence: /tmp/persona.NdxdTL/shots/017.png
status: new
