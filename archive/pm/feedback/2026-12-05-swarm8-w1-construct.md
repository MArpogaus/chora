# Jonas walkthrough, construct flavor (swarm8 w1)

## Terminal window lost after Super+Alt+2 "To XP"
kind: issue
persona: Jonas, mouse+keys
flavor: construct
severity: high
beat: 3
steps: Opened Terminal from the hint card (click), Escape, Alt+Esc to step back, scrolled to fly out, dragged the window, Super+C (no effect), then pressed Super+Alt+2 (the "To XP" hint in the bottom bar).
expected / actual: expected the window to stay open (or to move with the scene into the XP view). Actual: the scene faded to the marble floor and the hint card "Nothing is open yet" came back. The Terminal window is gone with no notice.
evidence: /tmp/persona.FEi6Aw/shots/015.png and /tmp/persona.FEi6Aw/shots/016.png (action 30-31)
status: new

## Cube of desktops does not open, error toast shows internal text
kind: issue
persona: Jonas, mouse+keys
flavor: construct
severity: high
beat: 3
steps: Super+C from the hint card (no effect). Clicked the "A cube of desktops" row. Super+C again inside the scene (no effect).
expected / actual: expected the cube to open in front of me. Actual: the row click shows only a small toast "a client xp runs already (code 1)" and no cube appears. Super+C does nothing, though the hint card lists it as a shortcut.
evidence: /tmp/persona.FEi6Aw/shots/003.png, /tmp/persona.FEi6Aw/shots/004.png, /tmp/persona.FEi6Aw/shots/011.png (action 4-8, 19-20)
status: new

## Cube and XP desktop unreachable, so beat 5 is blocked
kind: issue
persona: Jonas, mouse+keys
flavor: construct
severity: high
beat: 5
steps: Tried the cube row, Super+C, and the To XP shortcut (Super+Alt+2). Programs menu lists no cube or XP entry.
expected / actual: expected a way to reach the cube and turn it to the Windows-XP face. Actual: no cube is visible, so the Start menu cannot be reached. Only the internal toast about an XP client shows.
evidence: /tmp/persona.FEi6Aw/shots/018.png and /tmp/persona.FEi6Aw/shots/016.png (action 9-30)
status: new

## Assistant replies "Hello" to every request, no geometry or facts
kind: issue
persona: Jonas, mouse+keys
flavor: construct
severity: high
beat: 7
steps: Helper (top bar) opened the atlas panel. Typed and sent "make a cylinder" three times, "make a cylinder with a blurred background" once, then "show facts about chora" once.
expected / actual: expected a cylinder in the scene, then slide panes with facts about chora on it. Actual: every request got the reply "Hello" and nothing changed in the scene. The panel shows "Working" and then "Idle" with no error or explanation.
evidence: /tmp/persona.FEi6Aw/shots/022.png, /tmp/persona.FEi6Aw/shots/025.png, /tmp/persona.FEi6Aw/shots/027.png, /tmp/persona.FEi6Aw/shots/029.png (action 40-56)
status: new

## Beat 8 facts request also answered "Hello"
kind: issue
persona: Jonas, mouse+keys
flavor: construct
severity: high
beat: 8
steps: Typed "show facts about chora" and pressed Enter in the atlas panel.
expected / actual: expected slide panes with facts about chora on the cylinder. Actual: the reply is "Hello". No cylinder exists and no panes appear.
evidence: /tmp/persona.FEi6Aw/shots/029.png (action 54-56)
status: new

## Window cannot be pulled out of the scene by drag, and scroll stops after one step
kind: ux
persona: Jonas, mouse+keys
flavor: construct
severity: medium
beat: 3
steps: Dragged the Terminal window from the middle downward. Scrolled down 3, then 10, then up 4 over the scene.
expected / actual: expected the window to come out toward me, or the camera to fly out and keep going. Actual: the drag moved nothing. The first scroll shrank the view a little, and the next scroll changed nothing. Scroll up had no effect.
evidence: /tmp/persona.FEi6Aw/shots/008.png, /tmp/persona.FEi6Aw/shots/009.png, /tmp/persona.FEi6Aw/shots/010.png (action 14-19)
status: new

## Escape from the hint card sends the Terminal fullscreen
kind: ux
persona: Jonas, mouse+keys
flavor: construct
severity: medium
beat: 3
steps: With the hint card "Nothing is open yet" still shown over a new Terminal, pressed Escape.
expected / actual: expected the card to close and the window to stay in place. Actual: the Terminal filled the whole screen with a "Step back" bar. Escape seems to reach the window, not the card.
evidence: /tmp/persona.FEi6Aw/shots/005.png and /tmp/persona.FEi6Aw/shots/006.png (action 9-10)
status: new

## Hint card says "Nothing is open yet" while a window is open
kind: ux
persona: Jonas, mouse+keys
flavor: construct
severity: medium
beat: 3
steps: Clicked Terminal on the hint card.
expected / actual: expected the card to update or close once a program is open. Actual: the Terminal appears behind the card, and the card still says "Nothing is open yet".
evidence: /tmp/persona.FEi6Aw/shots/005.png (action 8-9)
status: new

## Programs menu needs two clicks to open
kind: ux
persona: Jonas, mouse+keys
flavor: construct
severity: medium
beat: 6
steps: Clicked "Programs" in the top bar. Repeated the click on the same spot.
expected / actual: expected one click to open the menu. Actual: the first click only highlights the label, and the second click opens the menu. This happened three times.
evidence: /tmp/persona.FEi6Aw/shots/012.png, /tmp/persona.FEi6Aw/shots/013.png, /tmp/persona.FEi6Aw/shots/017.png, /tmp/persona.FEi6Aw/shots/018.png (action 22-23, 32-33)
status: new

## Dark theme hides the LISTENING indicator
kind: ux
persona: Jonas, mouse+keys
flavor: construct
severity: low
beat: 6
steps: Programs > Dark theme. Looked at the top right.
expected / actual: expected the voice indicator to stay visible in dark mode. Actual: the LISTENING pill is gone in the dark scene, so there is no sign the assistant is listening.
evidence: /tmp/persona.FEi6Aw/shots/016.png (light, pill visible) and /tmp/persona.FEi6Aw/shots/020.png (dark, pill gone) (action 37-38)
status: new

## Terminal text is too small to read at normal scale
kind: ux
persona: Jonas, mouse+keys
flavor: construct
severity: low
beat: 3
steps: Looked at the Terminal window after stepping back from fullscreen.
expected / actual: expected the text to stay readable in the cube view. Actual: the prompt and output are a few pixels high and unreadable in the screenshot.
evidence: /tmp/persona.FEi6Aw/shots/007.png (action 12-13)
status: new

## beats
- beat 3: failed. A Terminal opened and I could step back to see it, but I could not fly out or pull it from a cube face, the cube never opened, and the window was lost after the To XP shortcut.
- beat 5: failed. No cube or XP face was reachable, so no Start menu.
- beat 6: worked. Programs > Dark theme switched the scene to dark mode. The LISTENING pill disappeared (see ux issue above).
- beat 7: failed. Three "make a cylinder" requests each got only "Hello", and no cylinder appeared.
- beat 8: failed. "show facts about chora" got "Hello", and no slide panes appeared.
- free (Part B): not run. Stopped at the 60-action budget after beat 8.
