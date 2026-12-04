## Clicks land on the wrong workspace tag
kind: issue
persona: keyboard-first ricer
flavor: tiling
severity: medium
task: none
check: none
steps: click at top-bar position x=198 y=22 (aimed at tag "2") while on workspace 1
expected: switches to workspace 2
actual: switched to workspace 7 (highlighted "7" in the top bar); the click seems offset from the visible tag
evidence: /tmp/persona.tWNLvA/shots/008.png
status: new

## Top bar and layout label vanish after cycling layouts
kind: issue
persona: keyboard-first ricer
flavor: tiling
severity: medium
task: none
check: none
steps: super+shift+space (Tile left), then super+shift+space 8 more times in quick succession, then one more super+shift+space
expected: the top bar stays visible in every layout and the layout name is shown
actual: after the rapid cycling the top bar is gone and the window is drawn full screen with its top text under where the bar was, with no layout label. After one more press the label reads "Fullscreen", the bar returns, and a centred floating window appears over the tiled windows, which are still visible behind it and partly cut
evidence: /tmp/persona.tWNLvA/shots/019.png
status: new

## Terminal text garbled when master pane is shrunk to minimum
kind: issue
persona: keyboard-first ricer
flavor: tiling
severity: medium
task: none
check: none
steps: super+1, then super+h pressed 6 times in quick succession
expected: the narrow left pane wraps its terminal text cleanly, or stops shrinking before it gets unreadable
actual: the narrow pane shows overlapping, duplicated prompt text ("root@vm:/home/user/chora#root@vm:/") and broken wrapping
evidence: /tmp/persona.tWNLvA/shots/015.png
status: new

## Layout label stays "Tile" in monocle mode
kind: issue
persona: keyboard-first ricer
flavor: tiling
severity: low
task: none
check: none
steps: super+m (monocle toggle) with 4 terminals open
expected: the top-bar layout label reflects the monocle layout
actual: the label still reads "Tile" while the focused window fills the screen; a faint blue focus line shows along the top edge under the bar
evidence: /tmp/persona.tWNLvA/shots/010.png
status: new

## Stray yellow square at right screen edge after focus move
kind: issue
persona: keyboard-first ricer
flavor: tiling
severity: low
task: none
check: none
steps: super+Return x4, then super+j x2
expected: no artifact at the screen edge
actual: a small yellow square appears at the top-right edge of the screen, next to the right-hand stacked windows
evidence: /tmp/persona.tWNLvA/shots/004.png
status: new

## Top-bar Keys and Tile items show no response to clicks
kind: ux
persona: keyboard-first ricer
flavor: tiling
severity: low
task: none
check: none
steps: click the "Keys" item at the top right, then click the "Tile" label in the top bar
expected: Keys opens a list of shortcuts; Tile opens a layout picker or cycles the layout
actual: nothing visible happens after either click, so it is unclear whether they are buttons
evidence: /tmp/persona.tWNLvA/shots/003.png
status: new

## No visible way to find the float-toggle or layout keys
kind: ux
persona: keyboard-first ricer
flavor: tiling
severity: low
task: none
check: none
steps: super+t (tried as float toggle) with no effect; then discovered super+shift+space cycles layouts only by trying it
expected: a discoverable shortcut list or on-screen hint for floating and layout keys
actual: no feedback and no hint; the only route found was guessing chords
evidence: /tmp/persona.tWNLvA/shots/017.png
status: new
