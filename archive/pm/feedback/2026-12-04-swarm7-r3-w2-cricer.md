## Helper answers "Hello" to every question
kind: issue
persona: cricer, tech affinity 4, keyboard heavy
flavor: construct
severity: high
task: T3
check: none
steps: super+F1 to read the keys list, Escape, super+a to open the helper, typed "how do I put these two terminals side by side" + Return, then typed "which keys tile a window" + Return.
expected: The helper answers the question about tiling or placing windows side by side.
actual: Both replies were the single word "Hello" under ATLAS, unrelated to either question.
evidence: /tmp/persona.TjvE57/shots/014.png, /tmp/persona.TjvE57/shots/015.png; actions 13-16 in /tmp/persona-round/keep/cricer/actions.jsonl
status: new

## Terminals opened at start vanished when I went into the cube
kind: issue
persona: cricer, tech affinity 4, keyboard heavy
flavor: construct
severity: high
task: C1
check: none
steps: super+t twice in the empty desktop (both went fullscreen, stacked), super+c to the cube, Return to step into face 1, alt+Tab. Then the desktop showed no windows. Only one terminal was listed in the taskbar until I opened a new one.
expected: Windows I opened stay open where I left them when I step into the cube face.
actual: Both earlier terminals were gone from the desktop face. A new super+t was needed to get any window back.
evidence: /tmp/persona.TjvE57/shots/003.png (two terminals opened), /tmp/persona.TjvE57/shots/005.png and /tmp/persona.TjvE57/shots/006.png (empty desktop); actions in /tmp/persona-round/keep/cricer/actions.jsonl
status: new

## Cube face 1 drawn as a solid black block
kind: issue
persona: cricer, tech affinity 4, keyboard heavy
flavor: construct
severity: medium
task: C1
check: none
steps: super+c from the desktop to open the cube of desktops.
expected: The cube faces show the desktop or a preview of it, as the Construct look promises.
actual: The face "XP 1, face 1 of 4" is a flat black rectangle with no content, and the cube looks broken.
evidence: /tmp/persona.TjvE57/shots/004.png
status: new

## super+c does nothing while a window is focused
kind: ux
persona: cricer, tech affinity 4, keyboard heavy
flavor: construct
severity: low
task: none
check: none
steps: With a maximized terminal focused, pressed super+c. Then pressed super+Left and super+Right in the same run.
expected: Some visible reaction, or the cube opens, since super+c is the cube key on the desktop.
actual: Screen unchanged after super+c, and no hint about where the cube is reached from inside a window.
evidence: /tmp/persona.TjvE57/shots/021.png (no change); action log in /tmp/persona-round/keep/cricer/actions.jsonl
status: new

## Right-click menu on a maximized window shows Restore greyed out
kind: issue
persona: cricer, tech affinity 4, keyboard heavy
flavor: construct
severity: low
task: none
check: none
steps: Right-clicked the first taskbar entry while the top terminal was maximized.
expected: Restore is enabled and Maximize is greyed out for a maximized window.
actual: The menu showed Restore greyed and Maximize enabled. I am not certain this entry is the maximized window, so this may be a mismatch in which window the menu acts on.
evidence: /tmp/persona.TjvE57/shots/019.png
status: new

## Window drag, resize, double-click maximize and snap all worked
kind: ux
persona: cricer, tech affinity 4, keyboard heavy
flavor: construct
severity: low
task: C1
check: none
steps: Dragged a terminal title bar, resized one from its corner, double-clicked a title bar to maximize, and used super+Right to snap.
expected: Windows move, resize and maximize smoothly.
actual: All of these worked, and the windows redrew without lag.
evidence: /tmp/persona.TjvE57/shots/009.png, /tmp/persona.TjvE57/shots/017.png, /tmp/persona.TjvE57/shots/020.png
status: new

## super+Left did not snap the focused window
kind: ux
persona: cricer, tech affinity 4, keyboard heavy
flavor: construct
severity: low
task: C1
check: none
steps: With a floating terminal focused on the right, pressed super+Left.
expected: The window snaps to the left half.
actual: Nothing changed on screen, and there was no feedback.
evidence: /tmp/persona.TjvE57/shots/010.png
status: new
