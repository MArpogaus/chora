## Apps launcher ignores mouse clicks on app entries
kind: issue
persona: beginner
flavor: tiling
severity: high
task: none
check: none
steps: click "Apps" in top bar (menu opens); click "Foot" row. Repeated with "Foot" again, "LibreOffice Calc", and "Chat with a helper (atlas)". Each time the menu closes (Foot, Chat) or stays open (Calc) and no window appears.
expected: clicking an app in the Apps list starts it, and it appears on screen.
actual: no window opens after any mouse click on an entry. Only typing a filter and pressing Return starts an app (Foot did start that way). Mouse launch from the bar is effectively broken for a beginner.
evidence: /tmp/persona.fAjVJN/shots/003.png, /tmp/persona.fAjVJN/shots/004.png, /tmp/persona.fAjVJN/shots/007.png, /tmp/persona.fAjVJN/shots/016.png
status: new

## LibreOffice Calc does not open even with Return
kind: issue
persona: beginner
flavor: tiling
severity: medium
task: none
check: none
steps: click "Apps", type "calc" (filter shows "LibreOffice Calc" highlighted), press Return. Waited 2 s.
expected: the spreadsheet program opens in a window.
actual: nothing opens; the launcher closes and the desktop is empty.
evidence: /tmp/persona.fAjVJN/shots/009.png
status: new

## Top bar "Keys" button does nothing
kind: issue
persona: beginner
flavor: tiling
severity: high
task: none
check: none
steps: click "Keys" at the right end of the top bar, twice, with one and then two terminals open. Waited 1 s each time.
expected: a list of keyboard shortcuts appears so I can learn how to close windows and open programs.
actual: no panel or feedback. The only documented-looking way to learn shortcuts is dead, so a beginner has no mouse-reachable key list.
evidence: /tmp/persona.fAjVJN/shots/018.png, /tmp/persona.fAjVJN/shots/019.png
status: new

## First click on the Apps button is ignored after a window opens
kind: issue
persona: beginner
flavor: tiling
severity: medium
task: none
check: none
steps: with a full-screen terminal open, click "Apps" (no menu). Click "Apps" again ("Apps" menu opens on the second try). Also seen after an earlier launch.
expected: one click on Apps opens the menu.
actual: the first click does nothing; the second click works. A user would think the bar is broken and click again.
evidence: /tmp/persona.fAjVJN/shots/012.png, /tmp/persona.fAjVJN/shots/013.png
status: new

## Alt+F4 does nothing
kind: ux
persona: beginner
flavor: tiling
severity: medium
task: none
check: none
steps: click into the left terminal of two tiled terminals, press Alt+F4.
expected: the focused window closes, as on Windows.
actual: nothing happens and there is no hint about another way to close it. Combined with no mouse close, a Windows user has no way to get rid of a window.
evidence: /tmp/persona.fAjVJN/shots/020.png
status: new

## Right-click inside a tiled window shows no menu
kind: ux
persona: beginner
flavor: tiling
severity: low
task: none
check: none
steps: right-click in the left terminal's content area.
expected: some context menu (close, move, float, etc.) appears, as on Windows and macOS.
actual: no menu, no feedback.
evidence: /tmp/persona.fAjVJN/shots/021.png
status: new

## Listening indicator sits on top of the right-hand tiled window
kind: issue
persona: beginner
flavor: tiling
severity: low
task: none
check: none
steps: open two terminals with the Apps launcher (filter "foot" + Return twice in total).
expected: the "Listening" status chip does not cover window content.
actual: the chip at the bottom right overlaps the bottom edge of the right-hand terminal.
evidence: /tmp/persona.fAjVJN/shots/017.png
status: new

## New terminals open with a locale warning as the first line
kind: ux
persona: beginner
flavor: tiling
severity: low
task: none
check: none
steps: start a terminal from the Apps launcher (filter "foot" + Return).
expected: a clean prompt, or at least nothing that looks like an error.
actual: the first line reads "warning: 'C' is not a UTF-8 locale, using 'C.UTF-8' instead" in yellow. A beginner may think something is broken.
evidence: /tmp/persona.fAjVJN/shots/011.png
status: new
