## Super+T did nothing on the first press, second press opened the terminal
kind: issue
persona: Lukas, mouse+keys
flavor: construct
severity: medium
beat: 3
steps: 2 key Super+T, 3 look (nothing), 4 key super+t, 5 look (terminal open)
expected / actual: expected Super+T to open a terminal once. Actual: the first press gave no window and no feedback; only the second press (lowercase combo) opened it. Either the first key was dropped or the hint card swallowed it.
evidence: /tmp/persona.GDu0Id/shots/002.png (action 3), /tmp/persona.GDu0Id/shots/003.png (action 5)
status: new

## Alt+Escape step-out only shows on the next capture
kind: ux
persona: Lukas, mouse+keys
flavor: construct
severity: low
beat: 3
steps: 9 key alt+Escape, 10 look (still in face), 12 look (stepped out); again 21 key, 22 look (still in face), 23 look (stepped out)
expected / actual: expected the scene to pull back as soon as Alt+Escape is pressed. Actual: the first look after the key still shows the window in face; the step-out appears one capture later. Looks like lag or a missing transition cue.
evidence: /tmp/persona.GDu0Id/shots/005.png (action 10), /tmp/persona.GDu0Id/shots/006.png (action 12), /tmp/persona.GDu0Id/shots/015.png (action 22), /tmp/persona.GDu0Id/shots/016.png (action 23)
status: new

## Foot launched from Programs gave no visible window
kind: issue
persona: Lukas, mouse+keys
flavor: construct
severity: medium
beat: 3
steps: 17 click Foot in Programs menu, 18 look (no new window)
expected / actual: expected a new Foot window in the scene after choosing it. Actual: the menu closed and nothing appeared. The Foot window only showed up later, after I stepped out (action 23 shows it on the left). No notice in between.
evidence: /tmp/persona.GDu0Id/shots/009.png (action 18), /tmp/persona.GDu0Id/shots/012.png (action 23)
status: new

## Return after stepping out flew into a fresh terminal, not the one with LUKAS1
kind: issue
persona: Lukas, mouse+keys
flavor: construct
severity: medium
beat: 3
steps: 19 key Return (fly in), 20 look (fresh prompt, no LUKAS1), 21-22 step out, 24-26 Tab/Down/Return to reach the window that has LUKAS1
expected / actual: expected Return to fly back into the terminal where LUKAS1 was typed. Actual: the centre window, a fresh terminal with no LUKAS1, took focus, so the text looked lost. LUKAS1 was still in the window on the right, found only through the Tab window finder. Focus after step-out is not clear.
evidence: /tmp/persona.GDu0Id/shots/010.png (action 20), /tmp/persona.GDu0Id/shots/014.png (action 28, LUKAS1 present)
status: new

## Window finder lists every window as "foot"
kind: ux
persona: Lukas, mouse+keys
flavor: construct
severity: low
beat: 3
steps: 24 key Tab, 25 look
expected / actual: expected rows that tell windows apart, as the scene labels do ("Terminal", "Foot"). Actual: three rows all titled "foot", told apart only by ahead / right / left.
evidence: /tmp/persona.GDu0Id/shots/013.png (action 25)
status: new

## Programs menu needs two clicks and reorders its items
kind: ux
persona: Lukas, mouse+keys
flavor: construct
severity: low
beat: 3
steps: 13 click Programs, 14 look (no menu), 15 click Programs, 16 look (menu open); repeated at 32-39 (first click again no menu); the list order changed between opens (Foot moved from 4th to 3rd)
expected / actual: expected one click to open the menu and a stable order. Actual: the first click seems to do nothing, and item order changes between opens.
evidence: /tmp/persona.GDu0Id/shots/007.png (action 14), /tmp/persona.GDu0Id/shots/008.png (action 16), /tmp/persona.GDu0Id/shots/017.png (action 33), /tmp/persona.GDu0Id/shots/018.png (action 34)
status: new

## Programs palette stays bright cream in dark mode
kind: ux
persona: Lukas, mouse+keys
flavor: construct
severity: low
beat: 6
steps: 39 look with dark theme on and Programs menu open
expected / actual: expected the palette to follow the dark theme. Actual: a bright cream panel sits over the dark scene and clashes with it. The dark scene itself applied correctly (action 36).
evidence: /tmp/persona.GDu0Id/shots/021.png (action 39), /tmp/persona.GDu0Id/shots/019.png (action 36)
status: new

## Dark theme applied to scene and bar, light theme restored cleanly
kind: ux
persona: Lukas, mouse+keys
flavor: construct
severity: low
beat: 6
steps: 36 look after Dark theme; 41 look after Light theme
expected / actual: expected both themes to apply to the scene. Actual: dark applied to floor, bar and labels; light restored correctly. Note only the thumbnail of the Foot window is low contrast in dark mode. Recorded as a pass with one minor contrast note.
evidence: /tmp/persona.GDu0Id/shots/019.png (action 36), /tmp/persona.GDu0Id/shots/022.png (action 41)
status: new

## Put back (Super+Alt+4) made the window vanish from XP with no notice
kind: issue
persona: Lukas, mouse+keys
flavor: construct
severity: high
beat: free
steps: 42 key Super+Alt+2 (blank scene with labels), 43 look, 44 key Super+Alt+3, 45 look (XP with one window), free 1 key Super+Alt+4 (Put back), free 2 look (empty XP desktop, empty taskbar), free 3 key Super+Alt+2, free 4 look (window back in face)
expected / actual: expected Put back to keep the window on the XP desktop. Actual: the window disappeared from the XP desktop and taskbar with no message. It came back only after Super+Alt+2.
evidence: /tmp/persona.GDu0Id/shots/024.png (action 45), /tmp/persona.GDu0Id/shots/025.png (free 2), /tmp/persona.GDu0Id/shots/026.png (free 4)
status: new

## Two of three windows missing from the XP desktop
kind: issue
persona: Lukas, mouse+keys
flavor: construct
severity: high
beat: free
steps: 45 Super+Alt+3, 46 look (XP view), free 15 look after Super+Alt+2 and repeated presses
expected / actual: expected all three windows (two Foot, one Terminal) on the XP desktop or taskbar. Actual: one window on the taskbar. The other two were not visible anywhere and nothing said where they went. Super+Alt+4 then Super+Alt+2 only brought back the one window.
evidence: /tmp/persona.GDu0Id/shots/024.png (action 45), /tmp/persona.GDu0Id/shots/030.png (free 15)
status: new

## Super+Alt+2 leaves a blank white scene with floating labels
kind: issue
persona: Lukas, mouse+keys
flavor: construct
severity: medium
beat: free
steps: 42 key Super+Alt+2, 43 look
expected / actual: expected the scene to move into the face view with windows in place. Actual: the window planes were gone and only the Foot and Terminal labels floated on a white field, with no window content. It may be a transition frame, but it stayed for the capture.
evidence: /tmp/persona.GDu0Id/shots/023.png (action 43)
status: new

## Stepped-out XP view: 3D overlay drawn over the desktop
kind: ux
persona: Lukas, mouse+keys
flavor: construct
severity: low
beat: free
steps: free 5 key alt+Escape, free 6 look
expected / actual: expected either the XP desktop or the 3D scene, not both. Actual: the top bar sits over the XP window title bar, and the Foot and Terminal labels float on the desktop.
evidence: /tmp/persona.GDu0Id/shots/027.png (free 6)
status: new

## Typing while stepped out: text not visibly delivered to any window
kind: issue
persona: Lukas, mouse+keys
flavor: construct
severity: medium
beat: free
steps: free 7 type "xyz" while stepped out, free 8 look (cube-of-desktops view), free 12 look (window in face, no xyz)
expected / actual: expected either a visible target or no delivery with a notice. Actual: the cube view appeared with no explanation. One desktop thumbnail seemed to show an extra line I could not read, and the window in face showed no xyz. The keystrokes went somewhere unseen with no feedback.
evidence: /tmp/persona.GDu0Id/shots/028.png (free 8), /tmp/persona.GDu0Id/shots/029.png (free 12)
status: new

## Super+Space and typed "dark" silently ignored while in face
kind: issue
persona: Lukas, mouse+keys
flavor: construct
severity: medium
beat: free
steps: free 16 key super+space, free 17 type "dark", free 18 key Return, free 19 look
expected / actual: expected the All programs palette to open and filter, and Dark theme to run. Actual: no palette, no text in the terminal, no theme change. The keys were swallowed silently.
evidence: /tmp/persona.GDu0Id/shots/031.png (free 19)
status: new

## Escape mashing changes the view without feedback
kind: ux
persona: Lukas, mouse+keys
flavor: construct
severity: low
beat: free
steps: free 9, 10, 11 key Escape x3, free 12 look
expected / actual: expected Escape to step back a level, with a visible result each time. Actual: three presses took the cube view to the 3D window with no cue about what each press did.
evidence: /tmp/persona.GDu0Id/shots/029.png (free 12)
status: new

## Yellow pointer marker sits over terminal text
kind: ux
persona: Lukas, mouse+keys
flavor: construct
severity: low
beat: 3
steps: 2-4 and later looks at the top-left corner
expected / actual: expected the pointer not to cover text. Actual: a yellow square covers the "warning" word at the top-left of the terminal and is left behind after moves.
evidence: /tmp/persona.GDu0Id/shots/003.png (action 5), /tmp/persona.GDu0Id/shots/004.png (action 8)
status: new
