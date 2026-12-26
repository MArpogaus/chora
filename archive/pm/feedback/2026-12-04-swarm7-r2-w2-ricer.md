## Bar clicks on Keys and Apps do nothing
kind: issue
persona: ricer
flavor: tiling
severity: medium
task: none
check: none
steps: click "Keys" in the top-right bar (1197,24); click "Apps" in the top-left bar (66,24); then screenshot
expected: clicking Keys opens the key list; clicking Apps opens the app launcher
actual: no panel or menu appears after either click; only the cursor marker is visible. The launcher only appeared later after Super+Return.
evidence: /tmp/persona.1PMtqy/shots/002.png
status: new

## One terminal renders with much smaller text and a grey background
kind: issue
persona: ricer
flavor: tiling
severity: medium
task: none
check: none
steps: click Apps, type "Foot", Enter (second terminal); then Super+Return twice; screenshot
expected: all four terminals show the same text size and background
actual: the window opened from the Apps launcher shows text about 10px tall next to neighbours about 16px, and a flat grey background unlike the others. The same window stays small-text through every layout change (Tile left, Tile bottom, Fair, Spiral, Dwindle).
evidence: /tmp/persona.1PMtqy/shots/006.png
status: new

## Ghost dark panel stays after floating the magnified window
kind: issue
persona: ricer
flavor: tiling
severity: medium
task: none
check: none
steps: four terminals open; cycle layouts with Super+Shift+Space until Magnifier; Super+Ctrl+Space to float the focused window; screenshot
expected: the magnifier backdrop disappears and the floating window sits over the normal tiled area
actual: a dark rectangle the size of the old magnified area (about x156-1124, y128-630) stays on screen behind the floating window, with a clipped small-text terminal at its left edge. It looks like stale content that was not repainted.
evidence: /tmp/persona.1PMtqy/shots/025.png
status: new

## Fullscreen hides the whole bar with no sign of why
kind: ux
persona: ricer
flavor: tiling
severity: medium
task: none
check: none
steps: after cycling past Max, one more Super+Shift+Space (layout unlabelled); separately Super+F (full screen) from Magnifier
expected: a visible indicator of the mode, or at least the tags and layout label remain reachable
actual: the top bar, the tag numbers and the layout name all disappear with no label. Nothing says which mode you are in. The only way back I found was pressing Super+F again. Super+F1 lists the key "Super+F Full screen", but the bar gives no hint.
evidence: /tmp/persona.1PMtqy/shots/022.png
status: new

## Super+T gives no visible feedback
kind: ux
persona: ricer
flavor: tiling
severity: low
task: none
check: none
steps: in Magnifier with a terminal focused, press Super+T; screenshot
expected: some visible change, since the key list says "Super+T Keep on top"
actual: the screen does not change. There is no pin icon, border change or message, so the key looks dead.
evidence: /tmp/persona.1PMtqy/shots/021.png
status: new

## Key list is clipped at the bottom edge
kind: issue
persona: ricer
flavor: tiling
severity: low
task: none
check: none
steps: press Super+F1
expected: the whole key list fits, or it scrolls
actual: the last row ("Super+Shift+S Screenshot of an area") sits on the panel's bottom border and the panel ends there. It is unclear whether more rows follow, and there is no scroll cue.
evidence: /tmp/persona.1PMtqy/shots/024.png
status: new

## Text breaks mid-word in narrow tiles
kind: issue
persona: ricer
flavor: tiling
severity: low
task: none
check: none
steps: Super+Shift+Space to Tile bottom, then Spiral (narrow right-hand tiles)
expected: text wraps at word boundaries or is cut cleanly
actual: words split across lines ("C.U / TF-8", "loca / le", "local / e") and in the Spiral tile the right edge cuts "C.UTF-8" mid-token with no padding.
evidence: /tmp/persona.1PMtqy/shots/013.png
status: new

## Layout label flips between "Tile top" and "Tile bottom" with no clear meaning
kind: ux
persona: ricer
flavor: tiling
severity: low
task: none
check: none
steps: from Tile, press Super+Shift+Space repeatedly; read the bar label each time
expected: the label names where the main window goes
actual: "Tile bottom" puts the big window on top and "Tile top" puts it on the bottom. Each label names the stack position, not the main window, so the name reads backwards.
evidence: /tmp/persona.1PMtqy/shots/010.png
status: new

## Listening pill sits on top of tiled windows
kind: ux
persona: ricer
flavor: tiling
severity: low
task: none
check: none
steps: Spiral layout with a window in the bottom-right corner; screenshot
expected: the status pill does not cover window content
actual: the "Listening" pill and its dot are drawn over the bottom-right terminal, hiding its lower edge.
evidence: /tmp/persona.1PMtqy/shots/013.png
status: new
