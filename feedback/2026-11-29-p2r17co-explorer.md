# p2r17co explorer (construct), round 17 on 1000c8fc

Run: 18 actions, 11 looks (C1 8/5, T1 5/3, T2 5/3). Caps C1 12/6, T1 14/6, T2 19/8 (45, 20): none breached. All 3 contracts pass. Persona: C1, T1, T2 reached.
Captures: media/2026-11-29/persona-r17/captures/expl; contract lines ends/expl-*; the persona's words hand/reports-of-the-personas.md.

## Cube stood back: I2 gaps rows (co-44, known)
kind: issue
persona: explorer (affinity 1, mouse first)
flavor: construct
severity: low
task: none
check: I2
steps: cube stood back
expected: mode chips apart enough
actual: I2 'gaps: construct-mode-step-in and construct-mode-turn-left/right are 9 apart' (co-44, open), 16 lines
evidence: media/2026-11-29/persona-r17/captures/expl/breaches.jsonl
status: new

## xp face contrast rows (I6, known family)
kind: issue
persona: explorer (affinity 1, mouse first)
flavor: construct
severity: low
task: none
check: I6
steps: all actions
expected: no contrast breach
actual: the xp tray clock 3.27:1 on every look and the other rows of the known I6 family (70 lines)
evidence: media/2026-11-29/persona-r17/captures/expl/breaches.jsonl
status: new

## C1: cube row, Step in by mouse, Alt+Escape from the hint: reached in 8 actions
kind: ux
persona: explorer (affinity 1, mouse first)
flavor: construct
severity: low
task: C1
check: none (contract C1 pass)
steps: click the cube row, look, click the front face (Step in), Alt+Escape from the hint bar
expected: the cube, a face, the cube again
actual: reached; the first picture after the click on the row still showed the card (the cube came in the next picture, about 1 s later); the persona did not click twice
evidence: media/2026-11-29/persona-r17/captures/expl/shots/001.png, 005.png
status: new

## T1: Programs, Foot: the terminal opens as a framed window on the XP desktop
kind: ux
persona: explorer (affinity 1, mouse first)
flavor: construct
severity: low
task: T1
check: none (contract T1 pass)
steps: look, Programs, Foot, look
expected: a terminal window
actual: reached; Foot is a window with an XP frame on the desktop of the face (co-80c: a program started stood back lands on the face ahead); the hint bar was not in the last picture; the locale warning and the root@ prompt are the stand-in's environment
evidence: media/2026-11-29/persona-r17/captures/expl/shots/008.png
status: new

## T2: key list by the hint bar All keys, closed by Close
kind: ux
persona: explorer (affinity 1, mouse first)
flavor: construct
severity: low
task: T2
check: none (contract T2 pass)
steps: look, click All keys in the hint bar, look, click Close, look
expected: the list, then gone
actual: reached in 5 actions; the panel's top right says "Construct - Cube", which the persona did not expect; the LISTENING pill at the top right is not explained anywhere in the pictures
evidence: media/2026-11-29/persona-r17/captures/expl/shots/010.png, 011.png
status: new
