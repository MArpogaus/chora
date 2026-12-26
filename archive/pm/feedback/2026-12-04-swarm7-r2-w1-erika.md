## Start menu programs do nothing when clicked
kind: issue
persona: Erika
flavor: chora-xp
severity: high
task: none
check: none
steps: click Start; click Notepad; wait 4 s; repeat once; click Start; click Terminal; wait 6 s; click Start; click LibreOffice Calc; wait 8 s
expected: each program opens a window and a taskbar button appears
actual: the Start menu closes, but no window opens and no taskbar button appears for Notepad, Terminal or Calc. Nothing else changes on screen.
evidence: /tmp/persona.5uVPE3/shots/003.png, /tmp/persona.5uVPE3/shots/005.png, /tmp/persona.5uVPE3/shots/008.png, /tmp/persona.5uVPE3/shots/009.png
status: new

## Double-clicking a desktop icon opens nothing
kind: issue
persona: Erika
flavor: chora-xp
severity: medium
task: none
check: none
steps: click My Documents icon twice (double-click, 0.3 s apart); wait 4 s
expected: My Documents opens in a window
actual: the icon becomes highlighted (selected) and nothing else happens
evidence: /tmp/persona.5uVPE3/shots/010.png
status: new

## Date and Time window cannot be closed
kind: issue
persona: Erika
flavor: chora-xp
severity: high
task: none
check: none
steps: double-clicked the clock (opened Date and Time Properties); clicked the title-bar X; retried X; clicked Cancel; clicked the Time Zone tab; clicked OK
expected: X, Cancel and OK close the window; the Time Zone tab switches to its page
actual: none of these respond. The window stays on screen with the clock still ticking. Its taskbar button stays too. The window is only left alone; no other way to close it appeared.
evidence: /tmp/persona.5uVPE3/shots/016.png, /tmp/persona.5uVPE3/shots/017.png, /tmp/persona.5uVPE3/shots/019.png, /tmp/persona.5uVPE3/shots/020.png
status: new

## Window does not move when its title bar is dragged
kind: issue
persona: Erika
flavor: chora-xp
severity: high
task: none
check: none
steps: drag the Date and Time title bar from (640,224) to (520,300); retry from (620,224) to (540,300)
expected: window moves with the mouse
actual: window stays exactly where it was after both drags
evidence: /tmp/persona.5uVPE3/shots/012.png, /tmp/persona.5uVPE3/shots/013.png
status: new

## Clicking the active window's taskbar button does not minimise it
kind: issue
persona: Erika
flavor: chora-xp
severity: medium
task: none
check: none
steps: left-click the Date and Time taskbar button twice, 1.5 s apart
expected: window minimises to the taskbar (XP behaviour for the active window)
actual: window stays open and in front; taskbar button looks unchanged
evidence: /tmp/persona.5uVPE3/shots/014.png, /tmp/persona.5uVPE3/shots/015.png
status: new

## Right-click on a window's taskbar button shows the taskbar menu, not the window menu
kind: issue
persona: Erika
flavor: chora-xp
severity: medium
task: none
check: none
steps: right-click the Date and Time taskbar button
expected: a window menu with Restore, Minimize, Close and similar items
actual: the taskbar menu opens (Toolbars, Cascade Windows, Tile Windows Horizontally/Vertically, Show the Desktop, Task Manager greyed out, Lock the Taskbar, Properties). No Close item for the window. Escape closes it.
evidence: /tmp/persona.5uVPE3/shots/018.png
status: new

## No feedback after clicking a Start menu program
kind: ux
persona: Erika
flavor: chora-xp
severity: medium
task: none
check: none
steps: open Start, click Notepad, then Terminal, then Calc, each with a 2 to 8 s wait and a look
expected: some sign that the program is starting (a busy cursor, a taskbar button, or an error if it cannot start)
actual: the menu just closes and the screen looks the same as before. I could not tell whether anything had started, so I clicked the same item again and it still did nothing.
evidence: /tmp/persona.5uVPE3/shots/003.png, /tmp/persona.5uVPE3/shots/005.png
status: new

## Date and Time window shows technical time zone text
kind: ux
persona: Erika
flavor: chora-xp
severity: low
task: none
check: none
steps: opened the Date and Time window by double-clicking the clock
expected: plain wording for the time zone
actual: the line reads "Current time zone: Etc/UTC", which is a technical name and means little to me
evidence: /tmp/persona.5uVPE3/shots/011.png
status: new
