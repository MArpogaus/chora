## Start menu Notepad gives no window for a long time, then a black terminal
kind: issue
persona: Erika, tech 0, mouse only
flavor: xp
severity: high
task: T1
check: none
steps: 2,4,6,8 (Notepad clicks)
expected: Notepad opens an editor
actual: three clicks, no window; late a window "Untitled - Notepad" shows a terminal with a locale warning; "Chat with a helper" opened a foot root shell
evidence: media/2026-12-04/swarm-7/w1-erika/shots/005.png
status: new

## My Documents says "Cannot open thunar", then admin jargon "file_manager in chora-xp.yaml"
kind: issue
persona: Erika, tech 0, mouse only
flavor: xp
severity: high
task: T2
check: none
steps: 9,16
expected: My Documents opens a folder window
actual: balloon: program not installed, then config-file hint aimed at an administrator
evidence: media/2026-12-04/swarm-7/w1-erika/shots/009.png
status: new

## Window edge drag does not resize, maximize button does nothing
kind: issue
persona: Erika, tech 0, mouse only
flavor: xp
severity: medium
task: T2
check: none
steps: 11,12
expected: edge drag resizes, button maximizes
actual: edge drag only moved the window slightly; maximize dead (title double-click works)
evidence: media/2026-12-04/swarm-7/w1-erika/shots/011.png
status: new

## Window frame draws skewed while dragging
kind: ux
persona: Erika, tech 0, mouse only
flavor: xp
severity: medium
task: T2
check: none
steps: 10
expected: clean frame while moving
actual: frame and contents tilted and bottom-clipped during the drag, then straight
evidence: media/2026-12-04/swarm-7/w1-erika/shots/009.png
status: new

## Helper answers only "Hello"
kind: issue
persona: Erika, tech 0, mouse only
flavor: xp
severity: medium
task: T3
check: none
steps: 26
expected: an answer to the question
actual: reply is "Hello" (the harness stand-in helper)
evidence: media/2026-12-04/swarm-7/w1-erika/shots/019.png
status: new

## Unexplained coloured square without title bar
kind: ux
persona: Erika, tech 0, mouse only
flavor: xp
severity: low
task: free
check: none
steps: 1-8
expected: nothing unexplained on the desktop
actual: square changes colour, moves, vanishes with its taskbar entry (probe window of the harness, to confirm)
evidence: media/2026-12-04/swarm-7/w1-erika/shots/004.png
status: new

## Cursor drawn about 8 px off the click point
kind: ux
persona: Erika, tech 0, mouse only
flavor: xp
severity: low
task: free
check: none
steps: 11
expected: cursor at the click
actual: cursor drawn about 8 px away
evidence: media/2026-12-04/swarm-7/w1-erika/shots/011.png
status: new
