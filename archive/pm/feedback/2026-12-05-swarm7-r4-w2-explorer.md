## Step-out and step-in returns focus to the wrong window
kind: issue
persona: explorer, affinity 3, keyboard+mouse
flavor: construct
severity: high
task: none
check: none
steps: Super+T opens terminal A, type "echo one". Super+Space, type "Foot", Return opens terminal B; type "echo two". Alt+Escape to step out, Return to fly back in. Type "echo three" and Return.
expected: Fly-in returns to terminal B (the window that had focus when stepping out), and "echo three" goes into B.
actual: Fly-in lands on terminal A (shows "echo one"). "echo three" is typed into A. B is not visible on the face after fly-in.
evidence: /tmp/persona.zlaK0T/shots/012.png, /tmp/persona.zlaK0T/shots/013.png
status: new

## Stepped-out view froze on a stale dark frame
kind: issue
persona: explorer, affinity 3, keyboard+mouse
flavor: construct
severity: medium
task: none
check: none
steps: With terminal A open and "echo two" typed in B, press Alt+Escape. Wait 2 s, then 2 s more. Move the pointer.
expected: Cube or face-out view settles to a full face with its window at the expected scale.
actual: The view stays as a dark, clipped frame. The terminal content is squeezed into the top-left corner, the top bar overlaps it, and the face and cube are missing. Nothing changes after waiting or moving the pointer. Only Return (fly in) recovers it.
evidence: /tmp/persona.zlaK0T/shots/008.png, /tmp/persona.zlaK0T/shots/010.png, /tmp/persona.zlaK0T/shots/011.png
status: new

## Stepped-out face shows one window card although the face holds two
kind: ux
persona: explorer, affinity 3, keyboard+mouse
flavor: construct
severity: medium
task: none
check: none
steps: Open two terminals on the same face (Super+T, then Super+Space, "Foot", Return). Step out with Alt+Escape, wait, look.
expected: The stepped-out face shows both windows, or some sign that a second window exists on the face.
actual: Only one window card ("Terminal") is drawn. The second window is hidden behind the first. Super+Tab opens "2 WINDOWS" (one "ahead", one "behind you"), but the face view does not show that.
evidence: /tmp/persona.zlaK0T/shots/014.png, /tmp/persona.zlaK0T/shots/015.png
status: new

## Launcher click on XTerm does nothing visible
kind: issue
persona: explorer, affinity 3, keyboard+mouse
flavor: construct
severity: medium
task: none
check: none
steps: Super+Space opens the program list. Click "XTerm".
expected: XTerm opens on this face and takes focus.
actual: The list closes and no new window appears. The screen looks the same as before the click, and a second look a second later still shows nothing new. Typing with the keyboard ("Foot" + Return) works and opens a terminal.
evidence: /tmp/persona.zlaK0T/shots/004.png, /tmp/persona.zlaK0T/shots/005.png, /tmp/persona.zlaK0T/shots/006.png
status: new

## Fly-in after cube turn lands on another virtual desktop and windows look lost
kind: issue
persona: explorer, affinity 3, keyboard+mouse
flavor: construct
severity: high
task: none
check: none
steps: From the XP face (desktop 1, two terminals open), Alt+Escape to step out, Ctrl+Alt+Left to turn, Return to step in, type "echo back" and Return. Then Alt+Escape again.
expected: Fly-in returns to the face with the two terminals on it, and "echo back" goes into the focused terminal.
actual: Fly-in lands on the XP desktop with the taskbar on virtual desktop 4. Both terminals are gone from view, and "echo back" goes to a window I cannot see. The cube then reads "XP 4 · face 4 of 4" instead of "face 1 of 4".
evidence: /tmp/persona.zlaK0T/shots/019.png, /tmp/persona.zlaK0T/shots/020.png, /tmp/persona.zlaK0T/shots/021.png, /tmp/persona.zlaK0T/shots/022.png
status: new

## Super+Return does nothing; the hint card names Super+T for Terminal
kind: ux
persona: explorer, affinity 3, keyboard+mouse
flavor: construct
severity: low
task: none
check: none
steps: On an empty desktop with "Nothing is open yet" card, press Super+Return.
expected: A terminal opens, as the task brief suggested.
actual: Nothing happens. The card lists "Terminal  Super T". Super+T works.
evidence: /tmp/persona.zlaK0T/shots/002.png, /tmp/persona.zlaK0T/shots/003.png
status: new

## Super+C opens the cube, not a helper; it does not close again
kind: ux
persona: explorer, affinity 3, keyboard+mouse
flavor: construct
severity: low
task: none
check: none
steps: With a terminal open, press Super+C. Press Super+C again.
expected: Per the brief, a helper or assistant chat opens, and a second press closes it.
actual: Super+C opens the cube view ("XP 1 · face 1 of 4"), which matches the hint card "A cube of desktops". A second Super+C does nothing; the cube stays. The helper is only reachable from the Programs or Helper menus.
evidence: /tmp/persona.zlaK0T/shots/017.png, /tmp/persona.zlaK0T/shots/018.png
status: new

## Face label mixes cube faces with virtual desktops
kind: ux
persona: explorer, affinity 3, keyboard+mouse
flavor: construct
severity: low
task: none
check: none
steps: Step out, turn the cube left and right with Ctrl+Alt+Arrow, read the label under the cube and the taskbar.
expected: One clear scheme: the label means the cube face, and virtual desktops are shown separately.
actual: The label reads "XP 1 · face 1 of 4" and later "XP 4 · face 4 of 4", with four dots, while the XP taskbar shows desktops 1-4. Stepping changes desktop and face together, so the two are hard to tell apart.
evidence: /tmp/persona.zlaK0T/shots/017.png, /tmp/persona.zlaK0T/shots/021.png
status: new

## Cube has a faint reflection plane with a stray light-blue strip
kind: ux
persona: explorer, affinity 3, keyboard+mouse
flavor: construct
severity: low
task: none
check: none
steps: Step out to the cube view (Alt+Escape) and look below the front face.
expected: A clean floor reflection of the cube.
actual: Below the XP face there is a pale light-blue strip with a faint hard edge, which looks like a misplaced reflection, not a face. The left terminal face casts a dark shadow that does not match the lighting of the other faces.
evidence: /tmp/persona.zlaK0T/shots/017.png, /tmp/persona.zlaK0T/shots/021.png
status: new
