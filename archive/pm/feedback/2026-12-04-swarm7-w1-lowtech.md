## Launcher program list text about 8 px, unreadable at 3 m
kind: ux
persona: Gerda, tech 0, remote at 3 m
flavor: mc
severity: high
task: T1
check: none
steps: 2,3,10,11
expected: readable at 3 m
actual: list text tiny
evidence: media/2026-12-04/swarm-7/w1-lowtech/shots/002.png
status: new

## LibreOffice Writer entry does nothing; Super+Space stops opening the launcher
kind: issue
persona: Gerda, tech 0, remote at 3 m
flavor: mc
severity: high
task: T1
check: none
steps: 4-9,12,13
expected: Writer opens
actual: list closes, nothing appears, twice (Writer is not installed in the container, no message); Super+Space dead after first use
evidence: media/2026-12-04/swarm-7/w1-lowtech/shots/004.png
status: new

## Helper answers Hello to a time question
kind: issue
persona: Gerda, tech 0, remote at 3 m
flavor: mc
severity: medium
task: T3
check: none
steps: 21-26
expected: the time
actual: Hello (stand-in)
evidence: media/2026-12-04/swarm-7/w1-lowtech/shots/012.png
status: new

## Vim splash about 6 px; page goes blank after Escape and a click
kind: ux
persona: Gerda, tech 0, remote at 3 m
flavor: mc
severity: medium
task: T1
check: none
steps: 15,16,38-44
expected: readable, content stays
actual: splash gone, blank page
evidence: media/2026-12-04/swarm-7/w1-lowtech/shots/016.png
status: new

## Screenshot gives no feedback
kind: ux
persona: Gerda, tech 0, remote at 3 m
flavor: mc
severity: medium
task: T4
check: none
steps: 30,31
expected: flash or message
actual: only a focus marker
evidence: media/2026-12-04/swarm-7/w1-lowtech/shots/014.png
status: new

## Lock gives no clear result, navy CHORA-PROBE page
kind: ux
persona: Gerda, tech 0, remote at 3 m
flavor: mc
severity: medium
task: T4
check: none
steps: 32,33
expected: lock screen or message
actual: blank navy page 8 (stand-in)
evidence: media/2026-12-04/swarm-7/w1-lowtech/shots/015.png
status: new

## Volume item changes to Muted with no level
kind: ux
persona: Gerda, tech 0, remote at 3 m
flavor: mc
severity: low
task: T4
check: none
steps: 28,29
expected: visible level, undo
actual: Muted only
evidence: media/2026-12-04/swarm-7/w1-lowtech/shots/013.png
status: new
