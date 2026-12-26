## Volume slider ignores drag
kind: issue
persona: Erika
flavor: xp
severity: high
task: none
check: none
steps: click tray volume icon (1195,785); drag knob (1132,752) to (1160,752); drag knob (1133,751) to (1100,751)
expected: knob follows the drag, the 50% check moves with it, and the popup stays open
actual: knob and the 50% check stay where they were after both drags; the popup does stay open
evidence: /tmp/persona.DQuVyX/shots/005.png (open), 006.png and 007.png (after drags), action 4 and 5 (drags)
status: new

## Volume slider track click jumps to zero
kind: issue
persona: Erika
flavor: xp
severity: high
task: none
check: none
steps: open tray volume popup; click slider track at (1160,752)
expected: knob moves to the clicked point (about 75%) and the level follows
actual: knob jumps to the far left, the 50% check disappears from the presets, and nothing shows that the level is now zero or muted
evidence: /tmp/persona.DQuVyX/shots/019.png, action 19 (click)
status: new

## Notepad opens as a black terminal, not a text editor
kind: issue
persona: Erika
flavor: xp
severity: high
task: none
check: none
steps: click Start; click Notepad in the Start menu; click into the window; type hello
expected: a plain white text editor with a blank page, ready to type in
actual: a black monospace terminal window opens, with a shell warning line at the top ("warning: 'C' is not a UTF-8 locale, using 'C.UTF-8' instead"). Typed "hello" does appear, but on a terminal line, not in an editor page
evidence: /tmp/persona.DQuVyX/shots/003.png (open), 004.png (after typing hello), action 1 to 3
status: new

## LibreOffice Calc never opens after Start menu click
kind: issue
persona: Erika
flavor: xp
severity: medium
task: none
check: none
steps: click Start; click All Programs; click LibreOffice Calc in the left column; wait about 8 seconds
expected: a spreadsheet window opens, or a clear error appears
actual: a "Starting libreoffice - Please wait." balloon shows above the tray and stays unchanged; no window ever appears and nothing else says what is wrong
evidence: /tmp/persona.DQuVyX/shots/010.png (balloon), 011.png (still there after about 6 more seconds), action 10 to 11
status: new

## Desktop right-click shows no menu
kind: feature
persona: Erika
flavor: xp
severity: low
task: none
check: none
steps: right-click an empty part of the desktop (1100,300) with no window over it
expected: a desktop context menu (Refresh, Arrange, Properties) appears
actual: nothing appears; no feedback at all
evidence: /tmp/persona.DQuVyX/shots/018.png (after action 18, right-click)
status: new

## Accessories lists Vim, a keyboard-only editor
kind: ux
persona: Erika
flavor: xp
severity: medium
task: none
check: none
steps: click Start; click All Programs; click Accessories
expected: only mouse-usable programs in a mouse-only menu, or a clear note on Vim
actual: Accessories holds Notepad and Vim; Vim is a keyboard-only editor with no clicks for basic use and nothing marks it as such
evidence: /tmp/persona.DQuVyX/shots/009.png, action 8
status: new
