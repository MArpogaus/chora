## Click outside the launcher does not close it
kind: issue
persona: ricer, affinity 4, keyboard
flavor: tiling
severity: medium
task: none
check: none
steps: Super+space to open the launcher over a Foot terminal. Click on the empty terminal area well outside the launcher panel (at 1000,600 and again at 1100,400). Wait 1 s and look.
expected: A click outside the launcher dismisses it and focus returns to the terminal.
actual: The launcher stays open after both clicks. Only Escape closes it. Escape then restores a clean screen with focus on the terminal.
evidence: /tmp/persona.k2DCZy/shots/007.png, /tmp/persona.k2DCZy/shots/008.png
status: new

## Launcher stays open with a stale query across a tag switch
kind: issue
persona: ricer, affinity 4, keyboard
flavor: tiling
severity: medium
task: none
check: none
steps: Super+space, Super+3, type "ls", Super+1, Super+space twice, Super+Right, Super+Left, Super+Right, then Super+Return. Look.
expected: Switching tags closes the launcher or resets it. A new launcher opens empty.
actual: The screen shows tag 2 with the launcher still open and the query "ls" with results (LibreOffice Impress, Chat with a helper) still on screen. The tag switch and the launcher toggles did not leave a clean state. Escape then closes it.
evidence: /tmp/persona.k2DCZy/shots/023.png, /tmp/persona.k2DCZy/shots/024.png
status: new

## Third terminal draws with a different background, font and no padding
kind: issue
persona: ricer, affinity 4, keyboard
flavor: tiling
severity: medium
task: none
check: none
steps: Super+Return three times with 1 s between. Look at the tile layout. Then Super+Shift+2 and Super+Shift+1 to move the same window to tag 2 and back, and look again.
expected: All terminals share the same background, font, text size and inner padding.
actual: The window opened last (bottom-right after the first split, later bottom-left) has a flat darker background, a smaller and different monospace font, and text flush against the window border with no gutter. The other two windows have padding, a larger font and a darker rounded frame. The mismatch persists after moving the window between tags.
evidence: /tmp/persona.k2DCZy/shots/011.png, /tmp/persona.k2DCZy/shots/013.png, /tmp/persona.k2DCZy/shots/019.png
status: new

## Layout change moves focus to another window
kind: issue
persona: ricer, affinity 4, keyboard
flavor: tiling
severity: low
task: none
check: none
steps: With three terminals, Super+Tab to focus the top-right window (its cursor and border show focus). Then Super+Shift+space to switch the layout to "Tile left".
expected: The focused window stays the same after a layout change: the top-right window keeps focus.
actual: After the layout switch the focus highlight and filled cursor are on the top-left window. Focus moved without a key asking for it.
evidence: /tmp/persona.k2DCZy/shots/013.png, /tmp/persona.k2DCZy/shots/015.png
status: new

## Layout label does not match the geometry
kind: issue
persona: ricer, affinity 4, keyboard
flavor: tiling
severity: low
task: none
check: none
steps: Open three terminals. Press Super+Shift+space until the panel shows "Tile bottom" (after Super+ctrl+Return and Super+Shift+J presses). Look.
expected: "Tile bottom" shows one main window across the top and the others in a row below it.
actual: The panel says "Tile bottom" but the three windows are three full-height columns side by side. The label and the drawn layout disagree.
evidence: /tmp/persona.k2DCZy/shots/021.png
status: new

## Super+d does nothing, but the launcher hint is not in the panel
kind: ux
persona: ricer, affinity 4, keyboard
flavor: tiling
severity: low
task: none
check: none
steps: Press Super+d on the empty desktop, wait 1 s, look.
expected: Super+d opens the launcher (the goal named it), or the launcher key is shown in the panel.
actual: A toast says "Super+D does nothing here. Super+F1 shows all keys." Super+space and Super+R start the launcher. The launcher key is not shown anywhere on the panel, so the first try is a dead key.
evidence: /tmp/persona.k2DCZy/shots/002.png, /tmp/persona.k2DCZy/shots/003.png
status: new
