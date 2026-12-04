## Maximise turns the window into a warped wedge
kind: issue
persona: Pavel, tech 3, pixel-watcher, 2560x1440@2
flavor: xp
severity: high
task: T2
check: none
steps: 11-17
expected: window fills the screen with a square frame
actual: body becomes a curved black wedge, title buttons smear, restore keeps the warp (hires 2560x1440@2)
evidence: media/2026-12-04/swarm-7/w1-pixel/shots/008.png
status: new

## Notepad opens a terminal-looking console
kind: issue
persona: Pavel, tech 3, pixel-watcher, 2560x1440@2
flavor: xp
severity: high
task: T1
check: none
steps: 4-7
expected: Notepad editor
actual: black console with locale warning titled Untitled - Notepad, late
evidence: media/2026-12-04/swarm-7/w1-pixel/shots/004.png
status: new

## Dragged window skews to a trapezoid
kind: issue
persona: Pavel, tech 3, pixel-watcher, 2560x1440@2
flavor: xp
severity: medium
task: T2
check: none
steps: 9,10
expected: rectangular frame while moving
actual: trapezoid frame, slanted text (same as w1-erika drag skew)
evidence: media/2026-12-04/swarm-7/w1-pixel/shots/005.png
status: new

## Dialog dragged over the taskbar covers tray and clock; tray paperclip disappears
kind: issue
persona: Pavel, tech 3, pixel-watcher, 2560x1440@2
flavor: xp
severity: medium
task: free
check: none
steps: 39,40
expected: windows stay above the taskbar
actual: Date and Time dialog covers tray, clock, pager; paperclip drawn over dialog
evidence: media/2026-12-04/swarm-7/w1-pixel/shots/018.png
status: new

## Helper answers Hello
kind: ux
persona: Pavel, tech 3, pixel-watcher, 2560x1440@2
flavor: xp
severity: medium
task: T3
check: none
steps: 25-29
expected: an answer
actual: Hello (stand-in)
evidence: media/2026-12-04/swarm-7/w1-pixel/shots/014.png
status: new

## Volume popup opens on clock click, speaker click shows nothing, Escape does not close
kind: ux
persona: Pavel, tech 3, pixel-watcher, 2560x1440@2
flavor: xp
severity: low
task: T4
check: none
steps: 30-34
expected: speaker opens popup, Esc closes
actual: popup above the clock under the helper bubble; Esc opens Date and Time
evidence: media/2026-12-04/swarm-7/w1-pixel/shots/016.png
status: new

## Screenshot shows nothing; Alt+Tab lists one window with truncated title
kind: ux
persona: Pavel, tech 3, pixel-watcher, 2560x1440@2
flavor: xp
severity: low
task: T4
check: none
steps: 37,43
expected: visible result, all windows listed
actual: nothing; Alt+Tab only Untitl...
evidence: media/2026-12-04/swarm-7/w1-pixel/shots/020.png
status: new
