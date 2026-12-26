## Date and Time dialog cannot be closed
kind: issue
persona: cricer
flavor: xp
severity: high
task: none
check: none
steps: clicked the tray area at the speaker icon (1194,784), which opened "Date and Time Properties"; pressed Escape; clicked Cancel; clicked the title-bar X; clicked its taskbar button; pressed Alt+F4. Took looks between each.
expected: Escape, Cancel, X or Alt+F4 closes the dialog, or the taskbar button minimises it.
actual: nothing closes or hides it. The dialog stays centred on top of the desktop, the clock keeps ticking, and no key or mouse action changes it.
evidence: /tmp/persona.DSPlix/shots/016.png (after Escape), /tmp/persona.DSPlix/shots/017.png (after Cancel), /tmp/persona.DSPlix/shots/018.png (after X), /tmp/persona.DSPlix/shots/020.png (after Alt+F4)
status: new

## Speaker tray icon opens Date and Time instead of volume
kind: issue
persona: cricer
flavor: xp
severity: medium
task: none
check: none
steps: in the XP look, clicked the tray speaker icon at (1194,784) on the taskbar.
expected: a volume control opens (the HUD shows "Volume 50%" in the other look).
actual: the "Date and Time Properties" dialog opens instead. No volume control is reachable from the tray in this look.
evidence: /tmp/persona.DSPlix/shots/015.png
status: new

## Control Panel in Start menu does nothing
kind: issue
persona: cricer
flavor: xp
severity: medium
task: none
check: none
steps: opened Start (48,784), clicked "Control Panel" label (258,621). Closed, reopened Start, clicked the Control Panel submenu arrow (365,621). Waited 3 s each time.
expected: Control Panel opens, or its submenu expands.
actual: the Start menu closes both times and no window or submenu appears. This is the only settings entry I could find in the Start menu.
evidence: /tmp/persona.DSPlix/shots/009.png, /tmp/persona.DSPlix/shots/010.png, /tmp/persona.DSPlix/shots/011.png
status: new

## F1 and Super+F1 do not open the key list in the XP look
kind: issue
persona: cricer
flavor: xp
severity: medium
task: none
check: none
steps: in the XP look (after clicking into the cube's XP face), pressed Super+F1, then F1 alone, and waited 2 s before each look. The bottom hint bar reads "Super F1 All keys".
expected: the "All keys" list opens, as it does in the Construct look on F1.
actual: no key list appears for either combo. The desktop stays unchanged apart from a faint ghost shape after F1 that does not resolve.
evidence: /tmp/persona.DSPlix/shots/012.png (Super+F1), /tmp/persona.DSPlix/shots/013.png and /tmp/persona.DSPlix/shots/014.png (F1)
status: new

## No visible path to tune glass, HUD colours or animation
kind: feature
persona: cricer
flavor: construct
severity: medium
task: none
check: none
steps: read the F1 key list (Construct look), then the top HUD (Programs, Helper, Keys, Lock, Power, Screenshot, Volume 50%), then the Start menu in the XP look. Did not find any theme, glass, colour, HUD or animation setting.
expected: a visible settings or appearance entry (glass amount, HUD colours, animation speed, look choice) for a user who wants to tune the look.
actual: the key list has only navigation, window and helper keys, and the HUD has no appearance control. The only settings-like entries lead to the dead Control Panel and to Date and Time.
evidence: /tmp/persona.DSPlix/shots/002.png (key list), /tmp/persona.DSPlix/shots/001.png (HUD)
status: new

## Super+C (open the cube) listed but does nothing inside a full-screen terminal
kind: ux
persona: cricer
flavor: construct
severity: low
task: none
check: none
steps: opened a terminal with Super+T (full screen), pressed Super+C, waited, looked. Then stepped back with Alt+Esc, which did reach the cube.
expected: Super+C opens the cube, as the key list says "Open the cube" works (Super C is listed under Walk and no hint bar shows it inside the terminal).
actual: nothing changed inside the terminal. The cube only appeared after Alt+Esc. Nothing says that Super+C is unavailable while a pane is full screen.
evidence: /tmp/persona.DSPlix/shots/005.png (after Super+C), /tmp/persona.DSPlix/shots/006.png (cube after Alt+Esc)
status: new

## Plain yellow square on screen with no clear meaning
kind: ux
persona: cricer
flavor: construct
severity: low
task: none
check: none
steps: looked at screens across the Construct and XP looks, including after clicks at different positions.
expected: the pointer is a normal cursor, or any marker is labelled and explained.
actual: a bright yellow square sits at the top-left in the Construct look and moves around on later screens. It is not clear whether it is the pointer or a stray marker.
evidence: /tmp/persona.DSPlix/shots/001.png, /tmp/persona.DSPlix/shots/007.png, /tmp/persona.DSPlix/shots/009.png
status: new

## Terminal opens with a locale warning on its first line
kind: ux
persona: cricer
flavor: construct
severity: low
task: none
check: none
steps: pressed Super+T with the Construct look.
expected: a clean prompt, or the warning hidden from view.
actual: the first line reads "warning: 'C' is not a UTF-8 locale, using 'C.UTF-8' instead" in yellow over the prompt, which is cramped at the top-left corner.
evidence: /tmp/persona.DSPlix/shots/004.png
status: new
