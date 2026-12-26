## Original terminal vanished after right-click
kind: issue
persona: Jana, tech 0, mouse first
flavor: tiling
severity: high
task: T2
check: none
steps: 12,13
expected: nothing happens or a menu
actual: the left terminal disappeared leaving an empty pane (action 12 was an invalid command, 13 a right-click)
evidence: media/2026-12-04/swarm-7/w1-beginner/shots/006.png
status: new

## No mouse way to close a window; no title bar or close button
kind: ux
persona: Jana, tech 0, mouse first
flavor: tiling
severity: high
task: T2
check: none
steps: 13-15
expected: a visible close control or menu
actual: only Super+Shift+C closes; only the keys overlay says so
evidence: media/2026-12-04/swarm-7/w1-beginner/shots/005.png
status: new

## Coloured square sits over panes
kind: issue
persona: Jana, tech 0, mouse first
flavor: tiling
severity: medium
task: free
check: none
steps: 1,8,15
expected: clean desktop
actual: solid square changes colour over panes (same as w1-ricer undrawn window)
evidence: media/2026-12-04/swarm-7/w1-beginner/shots/004.png
status: new

## Terminal text size differs between panes
kind: ux
persona: Jana, tech 0, mouse first
flavor: tiling
severity: medium
task: T2
check: none
steps: 17
expected: same size
actual: new terminal large crisp, the other tiny blurry
evidence: media/2026-12-04/swarm-7/w1-beginner/shots/008.png
status: new

## Helper answers Hello to a question
kind: issue
persona: Jana, tech 0, mouse first
flavor: tiling
severity: medium
task: T3
check: none
steps: 21,22
expected: an answer
actual: "Hello" (stand-in)
evidence: media/2026-12-04/swarm-7/w1-beginner/shots/011.png
status: new

## Volume label click mutes silently
kind: ux
persona: Jana, tech 0, mouse first
flavor: tiling
severity: medium
task: T4
check: none
steps: 25
expected: slider or control
actual: toggles mute, label Muted, no slider
evidence: media/2026-12-04/swarm-7/w1-beginner/shots/012.png
status: new

## Screenshot gives no feedback
kind: ux
persona: Jana, tech 0, mouse first
flavor: tiling
severity: medium
task: T4
check: none
steps: 27-29
expected: confirmation with location
actual: menu closes, no toast
evidence: media/2026-12-04/swarm-7/w1-beginner/shots/014.png
status: new

## Lock shows nothing and a blank pane appears
kind: issue
persona: Jana, tech 0, mouse first
flavor: tiling
severity: medium
task: T4
check: none
steps: 31,32
expected: lock screen
actual: no lock screen, clock stays, blank pane, re-tile
evidence: media/2026-12-04/swarm-7/w1-beginner/shots/015.png
status: new

## Chat panel shows on every workspace
kind: ux
persona: Jana, tech 0, mouse first
flavor: tiling
severity: low
task: free
check: none
steps: 38
expected: panel stays on its workspace
actual: appears on workspace 5 too
evidence: media/2026-12-04/swarm-7/w1-beginner/shots/016.png
status: new

## F5 types a ~ into the shell
kind: issue
persona: Jana, tech 0, mouse first
flavor: tiling
severity: low
task: free
check: none
steps: 44
expected: F5 does nothing
actual: ~ at the prompt
evidence: media/2026-12-04/swarm-7/w1-beginner/shots/017.png
status: new

## Keys overlay dense for a beginner
kind: ux
persona: Jana, tech 0, mouse first
flavor: tiling
severity: low
task: T1
check: none
steps: 9
expected: short hint
actual: dense list, no starting point
evidence: media/2026-12-04/swarm-7/w1-beginner/shots/005.png
status: new
