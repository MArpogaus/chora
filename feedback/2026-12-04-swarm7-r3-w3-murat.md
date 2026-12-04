## Lock from Start shows "Screen locked" but no lock screen appears
kind: issue
persona: Murat, 52, tech affinity 1, mouse only
flavor: xp
severity: high
task: T4:lock
check: none
steps: click Start (24,712); click Lock in the Start menu (24,697); look twice.
expected: the screen goes to a lock screen that covers the desktop and asks for a password or Enter to get back in.
actual: the Start menu closes and the taskbar says "Screen locked", but the desktop, the Terminal and the Notepad windows stay visible. A dark rectangle sits over the top-left of the Terminal window, with no lock content. It is the same after a second look.
evidence: /tmp/persona-round/keep/murat3/shots/009.png, 010.png, 011.png; actions in /tmp/persona-round/keep/murat3/actions.jsonl
status: new

## Notepad window outline is skewed after minimise and restore
kind: issue
persona: Murat, 52, tech affinity 1, mouse only
flavor: xp
severity: medium
task: none
check: none
steps: after two programs were open, click Notepad's minimise button; click its taskbar button to restore it; minimise and restore again; later restored it from the taskbar once more.
expected: the Notepad window keeps its rectangular frame with straight edges.
actual: the window body is drawn as a trapezoid, with the right edge curving in toward the bottom and the bottom edge shorter than the top. The Terminal behind it shows through the gaps. The shape stays until the next full repaint.
evidence: /tmp/persona-round/keep/murat3/shots/012.png, 014.png, 021.png
status: new

## Restoring a minimised window from the taskbar shows a garbled ghost
kind: issue
persona: Murat, 52, tech affinity 1, mouse only
flavor: xp
severity: medium
task: none
check: none
steps: click the Notepad taskbar button to minimise or restore it, then look right after; repeated this several times.
expected: the window animates or appears cleanly in its place.
actual: a small box above the taskbar at about x 133-218, y 630-705 shows the title and text garbled, not the real window, for one or two captures before the real window appears.
evidence: /tmp/persona-round/keep/murat3/shots/013.png, 020.png, 023.png
status: new

## Closed Notepad stays in the taskbar, and its button shows a ghost
kind: issue
persona: Murat, 52, tech affinity 1, mouse only
flavor: xp
severity: medium
task: none
check: none
steps: click the Notepad window's X button (417,33); look; then click its taskbar button.
expected: the window closes and its taskbar button goes away.
actual: the window disappears from the desktop, but "Untitled - Notepad" stays in the taskbar. Clicking that button brings up a garbled preview of the closed window above the taskbar, not a real window.
evidence: /tmp/persona-round/keep/murat3/shots/022.png, 023.png
status: new

## Right-click on the empty taskbar gives no menu, and the open window vanishes
kind: ux
persona: Murat, 52, tech affinity 1, mouse only
flavor: xp
severity: low
task: none
check: none
steps: right-click an empty part of the taskbar (600,712), with Notepad open.
expected: a context menu for the taskbar appears.
actual: no menu appears. The Notepad window is no longer drawn on the desktop, though its taskbar button is still there. I am not sure whether the right-click minimised it or whether it was already hidden, because I did not check the state before.
evidence: /tmp/persona-round/keep/murat3/shots/015.png
status: new

## Double-click on the maximise button does nothing
kind: issue
persona: Murat, 52, tech affinity 1, mouse only
flavor: xp
severity: low
task: none
check: none
steps: double-click the Terminal's maximise button (890,300); look; then single-click the same button.
expected: the window maximises, or at least one click maximises it.
actual: after the double-click the window stays the same size. The single click then maximises it.
evidence: /tmp/persona-round/keep/murat3/shots/017.png, 018.png
status: new

## Terminal text is tiny when maximised on the 2560x1440 HiDPI screen
kind: ux
persona: Murat, 52, tech affinity 1, mouse only
flavor: xp
severity: low
task: none
check: none
steps: maximise the Terminal window (click its maximise button), then look.
expected: the title bar and the text are readable at this size.
actual: the title bar text and the terminal text are very small, and the window's buttons are hard to see. Note: the capture is scaled to 1280 wide, so this may partly be the scaling of the screenshot.
evidence: /tmp/persona-round/keep/murat3/shots/018.png
status: new

## Busy cursor stays on screen after windows open or close
kind: ux
persona: Murat, 52, tech affinity 1, mouse only
flavor: xp
severity: low
task: none
check: none
steps: start Terminal and Notepad from Start; restore and then close Notepad.
expected: the busy cursor goes away once the program has started or the action has finished.
actual: a small yellow square cursor stays in the corner of the screen after the action has finished, for example at the top right (1267,12) in one capture and near (423,40) after Notepad closed.
evidence: /tmp/persona-round/keep/murat3/shots/019.png, 022.png
status: new

## Program windows take a moment to appear after Start
kind: ux
persona: Murat, 52, tech affinity 1, mouse only
flavor: xp
severity: low
task: T1
check: none
steps: click Terminal in the Start menu (35,580), then Notepad (30,623).
expected: the window appears right after the click.
actual: the window shows up only after one or two more captures. The yellow busy cursor is visible meanwhile.
evidence: /tmp/persona-round/keep/murat3/shots/003.png, 004.png, 006.png, 007.png
status: new
