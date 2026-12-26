# p2r16co Explorer (construct), round 16 on 9fe32136, one run

17 actions, 10 looks (caps C1 12/6, T1 14/6, T2 19/8; C1 7/4, T1 5/3, T2 5/3 used; none breached). Contracts C1, T1, T2 pass. Persona: C1 reached, T1 reached, T2 reached.
Captures: media/2026-11-28/persona-r16/captures/expl; contract lines media/2026-11-28/persona-r16/ends/expl-*; the persona's own words: media/2026-11-28/persona-r16/hand/reports-of-the-personas.md.

## xp face contrast rows (I6, known family)
kind: issue
persona: Explorer (affinity 1, mouse first)
flavor: construct
severity: low
task: none
check: I6
steps: all actions
expected: no contrast breach
actual: the xp tray clock 3.2-3.4:1 on every look
evidence: media/2026-11-28/persona-r16/captures/expl/breaches.jsonl
status: new

## Cube stood back: I2 gaps rows (co-44, known)
kind: issue
persona: Explorer (affinity 1, mouse first)
flavor: construct
severity: low
task: none
check: I2
steps: cube stood back
expected: mode chips apart enough
actual: I2 'gaps: construct-mode-step-in and construct-mode-turn-left/right are 9 apart' (co-44, open)
evidence: media/2026-11-28/persona-r16/captures/expl/breaches.jsonl
status: new

## C1: cube row, Step in by mouse, Alt+Escape from the hint: reached in 7 actions
kind: ux
persona: Explorer (affinity 1, mouse first)
flavor: construct
severity: low
task: C1
check: none
steps: click 'A cube of desktops', click Step in, Alt+Escape
expected: cube, in, out
actual: reached; the persona read the Step back hint as 'Esc' and sent Alt+Escape, which worked (act.py takes Escape, not Esc: harness)
evidence: media/2026-11-28/persona-r16/captures/expl/shots/004.png
status: new

## T1: Programs, Foot; the terminal opens full-face with no frame
kind: ux
persona: Explorer (affinity 1, mouse first)
flavor: construct
severity: low
task: T1
check: none
steps: click Programs in the top bar, click Foot
expected: a terminal window
actual: reached in 5 actions; three terminals are listed (XTerm, UXTerm, Foot), the persona took Foot; the window fills the face with no frame, bar says Alt Esc Step back / Super Alt 2 Into face; the locale warning is env
evidence: media/2026-11-28/persona-r16/captures/expl/shots/007.png
status: new

## T2: key list by the hint bar All keys, closed by Close
kind: ux
persona: Explorer (affinity 1, mouse first)
flavor: construct
severity: low
task: T2
check: none
steps: click All keys in the hint bar, look, click Close
expected: list opens and closes
actual: reached in 5 actions; the footer says 'Only the keys that work now are listed'
evidence: media/2026-11-28/persona-r16/captures/expl/shots/010.png
status: new
