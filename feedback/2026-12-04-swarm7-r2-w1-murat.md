## Start > Notepad does nothing
kind: issue
persona: Murat
flavor: chora-xp
severity: high
task: none
check: none
steps: click Start (48,784); click Notepad (64,605); wait 2 s and 3 s; repeated the same two clicks once more
expected: Notepad window opens (or a message says why not)
actual: Start menu closes, no window, no taskbar button, no message. Second try identical.
evidence: /tmp/persona.fdCCqQ/shots/003.png, /tmp/persona.fdCCqQ/shots/005.png
status: new

## Double-clicking My Computer does nothing
kind: issue
persona: Murat
flavor: chora-xp
severity: high
task: none
check: none
steps: double-click My Computer desktop icon (46,112)
expected: My Computer window opens
actual: nothing opens, no taskbar button, no message
evidence: /tmp/persona.fdCCqQ/shots/006.png
status: new

## My Documents shows "Cannot open thunar" error
kind: issue
persona: Murat
flavor: chora-xp
severity: medium
task: none
check: none
steps: double-click My Documents desktop icon (46,27)
expected: My Documents folder window opens, as in XP
actual: a small balloon in the tray says "Cannot open thunar. The program is not installed." Nothing opens. An XP user does not know what thunar is, and the error names a Linux program rather than the folder.
evidence: /tmp/persona.fdCCqQ/shots/007.png
status: new

## Start > Run... does not open a Run box
kind: issue
persona: Murat
flavor: chora-xp
severity: high
task: none
check: none
steps: open Start (48,784); click Run... (239,678) (menu did not open on this first try); reopened Start (48,784); clicked Run... (240,678)
expected: Run dialog with a text box appears
actual: the Start menu closes and no Run dialog appears. Nothing else changes.
evidence: /tmp/persona.fdCCqQ/shots/008.png, /tmp/persona.fdCCqQ/shots/010.png
status: new

## Win+R does not open Run
kind: issue
persona: Murat
flavor: chora-xp
severity: medium
task: none
check: none
steps: key super+r with the desktop focused
expected: Run dialog opens, as in XP
actual: nothing happens
evidence: /tmp/persona.fdCCqQ/shots/011.png
status: new

## Date and Time dialog ignores drag, X, Cancel and Alt+F4
kind: issue
persona: Murat
flavor: chora-xp
severity: high
task: none
check: none
steps: drag the title bar (480,224) to (250,224); retried drag from (420,226) to (200,230); clicked the X (827,224); pressed alt+F4; clicked Cancel (715,533); clicked its taskbar button (184,784)
expected: window moves with the mouse; X, Cancel and Alt+F4 close it
actual: window stays exactly where it was after every try. The clock hands still tick, but the window is deaf to all input.
evidence: /tmp/persona.fdCCqQ/shots/014.png, /tmp/persona.fdCCqQ/shots/015.png, /tmp/persona.fdCCqQ/shots/016.png, /tmp/persona.fdCCqQ/shots/017.png, /tmp/persona.fdCCqQ/shots/018.png, /tmp/persona.fdCCqQ/shots/019.png
status: new

## Clicking workspace 2 opens a Date and Time window and the indicator stays on 1
kind: issue
persona: Murat
flavor: chora-xp
severity: medium
task: none
check: none
steps: click the "2" workspace button on the taskbar (1086,784)
expected: switch to workspace 2 and show its windows; the "2" button is highlighted
actual: a Date and Time Properties window appears in the middle of the desktop, with no link to workspace 2. The "1" button stays highlighted. I did not launch this window myself, so I cannot tell what opened it.
evidence: /tmp/persona.fdCCqQ/shots/013.png
status: new

## Right-click on desktop shows no menu
kind: issue
persona: Murat
flavor: chora-xp
severity: medium
task: none
check: none
steps: right-click empty desktop (300,150); then alt+Tab; then left-click (600,650)
expected: context menu with Refresh, New, Properties
actual: no menu. Alt+Tab and the click changed nothing visible.
evidence: /tmp/persona.fdCCqQ/shots/020.png
status: new

## ux: launch failures give no feedback
kind: ux
persona: Murat
flavor: chora-xp
severity: medium
task: none
check: none
steps: Start > Notepad, Start > Terminal, My Computer icon, Start > Run...
expected: either the program opens, or a clear message says what went wrong
actual: four of the five launch attempts gave no window and no message. The only message seen (thunar balloon) was in a tray popup that vanished in a few seconds. A user cannot tell whether a click was missed or the program is broken, and cannot find a way to recover.
evidence: /tmp/persona.fdCCqQ/shots/003.png, /tmp/persona.fdCCqQ/shots/006.png, /tmp/persona.fdCCqQ/shots/007.png, /tmp/persona.fdCCqQ/shots/010.png
status: new
