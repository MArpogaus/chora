## Undrawn window with changing colour block in an empty pane
kind: issue
persona: Ravi, tech 4, keyboard first
flavor: tiling
severity: medium
task: free
check: none
steps: 1
expected: no contentless window
actual: a window with a red/purple/blue block sits in the top-left of an empty pane and changes colour; later it shows a terminal
evidence: media/2026-12-04/swarm-7/w1-ricer/shots/001.png
status: new

## Layout swap does not persist across workspace switch
kind: issue
persona: Ravi, tech 4, keyboard first
flavor: tiling
severity: medium
task: T2
check: none
steps: 10-14
expected: swapped layout stays
actual: after Super+2 and Super+1 the layout is the pre-swap one
evidence: media/2026-12-04/swarm-7/w1-ricer/shots/013.png
status: new

## Keys panel does not close on Esc
kind: issue
persona: Ravi, tech 4, keyboard first
flavor: tiling
severity: medium
task: T2
check: none
steps: 5,6,8,9
expected: Esc closes the panel as the panel says
actual: Esc twice did nothing; the Keys button closed it
evidence: media/2026-12-04/swarm-7/w1-ricer/shots/008.png
status: new

## Terminal jumped to the right pane leaving the left empty
kind: ux
persona: Ravi, tech 4, keyboard first
flavor: tiling
severity: low
task: T1
check: none
steps: 2,3
expected: terminal stays
actual: after echo the terminal moved right
evidence: media/2026-12-04/swarm-7/w1-ricer/shots/003.png
status: new

## Helper answers only "Hello"
kind: issue
persona: Ravi, tech 4, keyboard first
flavor: tiling
severity: medium
task: T3
check: none
steps: 15-18
expected: an answer
actual: reply is "Hello" (stand-in helper)
evidence: media/2026-12-04/swarm-7/w1-ricer/shots/016.png
status: new

## Terminal text cut and wrapped mid-word when chat opens
kind: ux
persona: Ravi, tech 4, keyboard first
flavor: tiling
severity: low
task: T3
check: none
steps: 15
expected: clean reflow
actual: "C.UTF-8" wraps mid-word, text cut at pane edge
evidence: media/2026-12-04/swarm-7/w1-ricer/shots/014.png
status: new

## No on-screen feedback for volume change or screenshot key
kind: ux
persona: Ravi, tech 4, keyboard first
flavor: tiling
severity: low
task: T4
check: none
steps: 19,20
expected: confirmation
actual: volume only in top bar; Super+Print shows nothing
evidence: media/2026-12-04/swarm-7/w1-ricer/shots/018.png
status: new

## Super+Shift+Escape lock key does nothing
kind: issue
persona: Ravi, tech 4, keyboard first
flavor: tiling
severity: high
task: T4
check: none
steps: 21,22
expected: screen locks
actual: no change; power menu shows Lock but not selected (look cap)
evidence: media/2026-12-04/swarm-7/w1-ricer/shots/020.png
status: new
