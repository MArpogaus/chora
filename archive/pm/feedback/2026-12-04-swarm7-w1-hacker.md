## Terminal ignores Return after typing
kind: issue
persona: Dex, tech 4, hacker, 2560x1440@2
flavor: tiling
severity: high
task: T1
check: none
steps: 2,5-8,10
expected: pwd runs
actual: three Returns did nothing, typed ls -la never appeared (to confirm: session was stopped by the driver before the report; a sonnet re-check needed)
evidence: media/2026-12-04/swarm-7/w1-hacker/shots/005.png
status: new

## Blank window cycles colour and overlaps the helper panel
kind: ux
persona: Dex, tech 4, hacker, 2560x1440@2
flavor: tiling
severity: medium
task: free
check: none
steps: 2,10
expected: static or labelled
actual: square cycles purple/blue/red, sits over helper panel (same as w1-ricer)
evidence: media/2026-12-04/swarm-7/w1-hacker/shots/015.png
status: new

## Helper answers Hello
kind: issue
persona: Dex, tech 4, hacker, 2560x1440@2
flavor: tiling
severity: medium
task: T3
check: none
steps: 17-22
expected: description of abilities
actual: Hello (stand-in)
evidence: media/2026-12-04/swarm-7/w1-hacker/shots/011.png
status: new

## Power menu: screenshot and lock give no feedback; power icon click does nothing
kind: ux
persona: Dex, tech 4, hacker, 2560x1440@2
flavor: tiling
severity: medium
task: T4
check: none
steps: 31-36
expected: visible confirmation
actual: no toast, no lock screen; icon click dead, only Super+l opens the menu
evidence: media/2026-12-04/swarm-7/w1-hacker/shots/019.png
status: new

## Volume is a one-click mute toggle
kind: ux
persona: Dex, tech 4, hacker, 2560x1440@2
flavor: tiling
severity: low
task: T4
check: none
steps: 25-27
expected: slider
actual: 50% to Muted and back
evidence: media/2026-12-04/swarm-7/w1-hacker/shots/013.png
status: new

## Locale warning wraps mid-word
kind: ux
persona: Dex, tech 4, hacker, 2560x1440@2
flavor: tiling
severity: low
task: T1
check: none
steps: 2
expected: word wrap
actual: 'C.UT / F-8'
evidence: media/2026-12-04/swarm-7/w1-hacker/shots/009.png
status: new
