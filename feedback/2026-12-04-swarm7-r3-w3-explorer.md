## Second and third terminals are not visible on any cube face
kind: issue
persona: explorer3, tech affinity 3, mouse and keys
flavor: construct
severity: medium
task: C1
check: none
steps: Clicked Terminal in the start card (second click needed). Alt+Esc to step out of the face. Opened a second terminal via Programs > Foot. Alt+Esc to step out. Pressed Tab to open the window switcher, then Escape. Dragged the cube.
expected: Both terminals visible on a face or in a taskbar, so I can see where each one is.
actual: After stepping out, the cube showed one terminal face and the bottom label read only "Terminal". No other terminal appeared on any face or in a taskbar. The window switcher (Tab) was the only place showing the other foot windows ("4 WINDOWS": one "ahead", three "behind you"). Later the switcher showed 8 foot windows and the cube still showed a single XP face.
evidence: /tmp/persona.Zr7bWY/shots/011.png, /tmp/persona.Zr7bWY/shots/012.png, /tmp/persona.Zr7bWY/shots/022.png; action log: C1 task pass (scene: cube closed, pane room yes)
status: new

## Super+T does nothing while a terminal is focused
kind: issue
persona: explorer3, tech affinity 3, mouse and keys
flavor: construct
severity: medium
task: C1
check: none
steps: With the first terminal full screen and focused, pressed Super+T twice, waiting about 3 seconds after each press.
expected: A second terminal opens (the hint bar says Super T Terminal).
actual: No visible change in either capture. The same single terminal stayed full screen. A second terminal only appeared after using Programs > Foot. Super+T from the cube view did open a terminal later.
evidence: /tmp/persona.Zr7bWY/shots/005.png, /tmp/persona.Zr7bWY/shots/006.png, /tmp/persona.Zr7bWY/shots/007.png, /tmp/persona.Zr7bWY/shots/010.png, /tmp/persona.Zr7bWY/shots/017.png
status: new

## Super+C from a focused terminal shows XP face with no terminal in view
kind: ux
persona: explorer3, tech affinity 3, mouse and keys
flavor: construct
severity: medium
task: C2
check: none
steps: Stepped out of the terminal face so the cube was showing, with a terminal still focused. Pressed Super+C.
expected: The cube of desktops opens and shows where the open terminals are.
actual: The view changed to the cube with the XP wallpaper face ("XP 1 - face 1 of 4"). No terminal face was visible and nothing indicated the open terminals. The cube-of-desktops view does not show the terminal windows.
evidence: /tmp/persona.Zr7bWY/shots/014.png, /tmp/persona.Zr7bWY/shots/015.png; action log: C2 task pass (scene: cube stood back, face 0)
status: new

## Super+C with nothing focused gives no visible change
kind: ux
persona: explorer3, tech affinity 3, mouse and keys
flavor: construct
severity: low
task: C2
check: none
steps: With the XP face showing and no window focused, pressed Super+C again, then waited 3 seconds.
expected: Some visible response (the cube toggles, or a hint shows what Super+C does).
actual: The screen looked identical before and after. I cannot tell whether the key was received.
evidence: /tmp/persona.Zr7bWY/shots/015.png, /tmp/persona.Zr7bWY/shots/016.png
status: new

## Right-click on the empty cube floor gives no feedback
kind: ux
persona: explorer3, tech affinity 3, mouse and keys
flavor: construct
severity: low
task: none
check: none
steps: On the cube-of-desktops view, right-clicked an empty area of the floor.
expected: A context menu or some reaction to a right-click.
actual: Nothing appeared. The cube stayed as it was.
evidence: /tmp/persona.Zr7bWY/shots/018.png, /tmp/persona.Zr7bWY/shots/019.png
status: new

## Three rapid Super+T presses add windows with no visible sign on the cube
kind: ux
persona: explorer3, tech affinity 3, mouse and keys
flavor: construct
severity: medium
task: none
check: none
steps: From the cube view, pressed Super+T three times in quick succession, then stepped out and opened the window switcher.
expected: Each press opens a terminal that I can see, or the screen says how many were opened.
actual: One full-screen terminal appeared. Tab then showed 8 foot windows in total, so the other terminals exist but nothing on the cube shows them. The switcher counts 8, but the cube still shows a single XP face.
evidence: /tmp/persona.Zr7bWY/shots/020.png, /tmp/persona.Zr7bWY/shots/021.png, /tmp/persona.Zr7bWY/shots/022.png
status: new

## Window switcher secondary text is faint
kind: ux
persona: explorer3, tech affinity 3, mouse and keys
flavor: construct
severity: low
task: none
check: none
steps: Opened the window switcher with Tab, from the cube view.
expected: Hint text ("Choose", "Fly to it", "Close") readable at a glance.
actual: The hint row and the "behind you" labels are small and pale grey on a light panel. I read them, but only just. I did not measure contrast; the checker flagged these, but I only judged by eye.
evidence: /tmp/persona.Zr7bWY/shots/012.png, /tmp/persona.Zr7bWY/shots/022.png
status: new

## Terminal start on click took about 2 seconds with no feedback
kind: ux
persona: explorer3, tech affinity 3, mouse and keys
flavor: construct
severity: low
task: C1
check: none
steps: Clicked the Terminal row in the start card, then captured the screen right away.
expected: Immediate feedback that the click registered (the terminal appears, or a loading state shows).
actual: The row highlighted, but the screen did not change for about 2 seconds. The terminal then appeared full screen. The capture right after the click looked like a dead click.
evidence: /tmp/persona.Zr7bWY/shots/003.png, /tmp/persona.Zr7bWY/shots/004.png
status: new

## Drag on the cube jumped faces unpredictably
kind: issue
persona: explorer3, tech affinity 3, mouse and keys
flavor: construct
severity: low
task: none
check: none
steps: Dragged horizontally across the cube with the mouse on two occasions: first a long drag left to right across the screen, then a short drag across the XP face.
expected: The cube rotates smoothly and the face label changes by one step per drag.
actual: The first long drag did not rotate the cube (still "XP 1 - face 1 of 4"). The short drag jumped to "XP 4 - face 4 of 4" in one move. I am not sure whether the first drag missed the cube; I did not repeat it to confirm.
evidence: /tmp/persona.Zr7bWY/shots/013.png, /tmp/persona.Zr7bWY/shots/024.png
status: new
