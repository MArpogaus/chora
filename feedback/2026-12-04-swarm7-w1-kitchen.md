## Super+Space does not open a launcher
kind: issue
persona: Sofie, tech 1, remote and mouse
flavor: mc
severity: medium
task: T1
check: none
steps: 2
expected: launcher appears
actual: page changed to 1 Agenda only
evidence: media/2026-12-04/swarm-7/w1-kitchen/shots/002.png
status: new

## Programs button opens different things depending on page; XTerm pick lands on page with no window
kind: issue
persona: Sofie, tech 1, remote and mouse
flavor: mc
severity: high
task: T1
check: none
steps: 4,16,18,20
expected: Programs opens launcher, XTerm opens XTerm
actual: from Foot it opens Overview; 5 Terminal opens launcher; XTerm gives page 5 with no window
evidence: media/2026-12-04/swarm-7/w1-kitchen/shots/012.png
status: new

## Escape does not go back one step
kind: issue
persona: Sofie, tech 1, remote and mouse
flavor: mc
severity: medium
task: T2
check: none
steps: 12
expected: returns to Foot
actual: stays on Agenda; Super+Left works
evidence: media/2026-12-04/swarm-7/w1-kitchen/shots/008.png
status: new

## Helper answers Hello to a time question
kind: issue
persona: Sofie, tech 1, remote and mouse
flavor: mc
severity: high
task: T3
check: none
steps: 22-25
expected: the time (clock shows 12:45)
actual: Hello (stand-in)
evidence: media/2026-12-04/swarm-7/w1-kitchen/shots/015.png
status: new

## Volume click mutes instead of adjusting
kind: ux
persona: Sofie, tech 1, remote and mouse
flavor: mc
severity: medium
task: T4
check: none
steps: 31
expected: volume control
actual: 50% to Muted, no level
evidence: media/2026-12-04/swarm-7/w1-kitchen/shots/017.png
status: new

## Lock opens a navy CHORA-PROBE page, no lock state
kind: issue
persona: Sofie, tech 1, remote and mouse
flavor: mc
severity: high
task: T4
check: none
steps: 33
expected: lock screen
actual: view jumps to 8 CHORA-PROBE with navy block (the harness swaylock stand-in window; to confirm)
evidence: media/2026-12-04/swarm-7/w1-kitchen/shots/018.png
status: new

## Screenshot gives no feedback
kind: ux
persona: Sofie, tech 1, remote and mouse
flavor: mc
severity: low
task: T4
check: none
steps: 29
expected: flash or toast
actual: nothing
evidence: media/2026-12-04/swarm-7/w1-kitchen/shots/016.png
status: new

## Super+F1 All keys shows nothing
kind: issue
persona: Sofie, tech 1, remote and mouse
flavor: mc
severity: low
task: free
check: none
steps: 36
expected: key list
actual: no change
evidence: media/2026-12-04/swarm-7/w1-kitchen/shots/019.png
status: new

## Page turns ghost old and new pages; Foot text and key hints about 6 px; Super+arrows garbled; helper input bar clipped at bottom
kind: ux
persona: Sofie, tech 1, remote and mouse
flavor: mc
severity: low
task: T2
check: none
steps: 9,37,13
expected: clean turns, readable at 3 m
actual: overlap in transition, tiny text, clipped bar
evidence: media/2026-12-04/swarm-7/w1-kitchen/shots/009.png
status: new
