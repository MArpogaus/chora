## Super+Alt+2 gives no feedback and moves no window
kind: issue
persona: Max, tech 3, keys and mouse
flavor: construct
severity: medium
task: T2
check: none
steps: 10-12
expected: Foot moves to the XP face
actual: nothing changed
evidence: media/2026-12-04/swarm-7/w1-cricer/shots/007.png
status: new

## Corner drag does not resize a window
kind: issue
persona: Max, tech 3, keys and mouse
flavor: construct
severity: medium
task: T2
check: none
steps: 18,19
expected: window shrinks
actual: no change (Super+drag untestable with act.py)
evidence: media/2026-12-04/swarm-7/w1-cricer/shots/010.png
status: new

## Helper answers Hello
kind: issue
persona: Max, tech 3, keys and mouse
flavor: construct
severity: medium
task: T3
check: none
steps: 24-27
expected: description
actual: Hello (stand-in)
evidence: media/2026-12-04/swarm-7/w1-cricer/shots/014.png
status: new

## Lock leaves the cube usable, panel vanishes after a turn, no unlock prompt
kind: issue
persona: Max, tech 3, keys and mouse
flavor: construct
severity: high
task: T4
check: none
steps: 34-40
expected: lock covers the desktop
actual: dark Screen locked panel beside the cube; cube, bar, turn keys work (stand-in lock; to confirm)
evidence: media/2026-12-04/swarm-7/w1-cricer/shots/018.png
status: new

## Rapid turns leave label and view out of step
kind: issue
persona: Max, tech 3, keys and mouse
flavor: construct
severity: medium
task: free
check: none
steps: 36-40
expected: face 3 of 4 shows a new face
actual: label XP 3 face 3 of 4 but the same XP wallpaper in front
evidence: media/2026-12-04/swarm-7/w1-cricer/shots/018.png
status: new

## Screenshot button gives no feedback
kind: ux
persona: Max, tech 3, keys and mouse
flavor: construct
severity: low
task: T4
check: none
steps: 29,30
expected: flash or toast
actual: nothing
evidence: media/2026-12-04/swarm-7/w1-cricer/shots/015.png
status: new

## Foot beside the cube is cut off by the cube edge
kind: ux
persona: Max, tech 3, keys and mouse
flavor: construct
severity: low
task: T2
check: none
steps: 20,21
expected: fully visible
actual: partly hidden
evidence: media/2026-12-04/swarm-7/w1-cricer/shots/011.png
status: new

## LISTENING pill overlaps terminal text
kind: ux
persona: Max, tech 3, keys and mouse
flavor: construct
severity: low
task: free
check: none
steps: 41-43
expected: no overlap
actual: pill over the top-right corner
evidence: media/2026-12-04/swarm-7/w1-cricer/shots/019.png
status: new
