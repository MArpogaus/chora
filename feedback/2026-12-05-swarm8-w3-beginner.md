## Super+S drops the user into a raw config editor with no visible exit
kind: ux
persona: Tim, keyboard+mouse
flavor: tiling
severity: high
beat: 4
steps: action 38 key super+s (after the assistant chat), action 40 key Escape, action 41 look. Then typed ":q" and Return (actions 42-43) to get out.
expected / actual: expected a settings screen or at least a message saying what Edit settings does. Actual: the focused terminal window was replaced by a vim-style editor showing a YAML config (chora-tiling), with no label, no hint and no way out. Escape did nothing. Only typing ":q" + Return (a vim command) closed it and returned the window to the shell.
evidence: /tmp/persona.ePFNWW/shots/016.png action 39; /tmp/persona.ePFNWW/shots/017.png action 41 (Escape no effect); /tmp/persona.ePFNWW/shots/018.png action 44 (after :q)
status: new

## Escape does not close the clock calendar popup
kind: issue
persona: Tim, keyboard+mouse
flavor: tiling
severity: medium
beat: free
steps: free action 22 click the clock in the top bar (calendar opens), free action 24 key Escape, free action 25 look.
expected / actual: expected Escape to close the popup like the Apps, Looks and Keys overlays do. Actual: the December 2026 calendar stays on screen over the terminal after Escape.
evidence: /tmp/persona.ePFNWW/shots/027.png action 67 (calendar open); /tmp/persona.ePFNWW/shots/028.png action 69 (still open after Escape)
status: new

## Unfocused windows show smaller text and a different background than the focused one
kind: issue
persona: Tim, keyboard+mouse
flavor: tiling
severity: medium
beat: 4
steps: action 14 key super+Return with one terminal open, action 15 look. Later action 19 key super+l, action 20 look.
expected / actual: expected two terminals to look the same, with focus shown only by the border. Actual: the window that just got focus has a larger font and a navy background; the older window that lost focus has a smaller font and a flat grey background, and its text is cramped at the top edge. The mismatch stays after focus changes (see action 20 and action 23).
evidence: /tmp/persona.ePFNWW/shots/007.png action 15; /tmp/persona.ePFNWW/shots/009.png action 20
status: new

## Looks menu has no dark or light option
kind: feature
persona: Tim, keyboard+mouse
flavor: tiling
severity: medium
beat: 4
steps: action 25 click Looks in the top bar, action 26 look. Then Escape (action 27).
expected / actual: expected a dark/light choice in the Looks menu. Actual: the menu only says "No other look is running". No light option is shown anywhere I could find (also not via the Apps list, the Keys overlay, or the assistant). Goal 4 not reached.
evidence: /tmp/persona.ePFNWW/shots/011.png action 26
status: new

## Assistant answers a direct question with "Hello"
kind: issue
persona: Tim, keyboard+mouse
flavor: tiling
severity: medium
beat: 4
steps: action 30 click Apps, action 31 click "Chat with a helper (atlas)", action 33 click the message box, action 34 type "How do I switch to the light look?", action 35 Return, action 37 look.
expected / actual: expected an answer about switching to the light look. Actual: status went to "atlas · working" and then "idle", and the reply was just "Hello". No answer, and no hint that the question was misunderstood.
evidence: /tmp/persona.ePFNWW/shots/015.png action 37
status: new

## Clicking the Listening pill gives no feedback
kind: ux
persona: Tim, keyboard+mouse
flavor: tiling
severity: low
beat: 4
steps: action 28 click the "Listening" pill at bottom right, action 29 look.
expected / actual: expected some reaction (open the assistant, or show what Listening means). Actual: nothing changed on screen. It is not clear whether the click reached the pill or the window under it.
evidence: /tmp/persona.ePFNWW/shots/012.png action 29
status: new

## Clicking Connected in the top bar does nothing
kind: ux
persona: Tim, keyboard+mouse
flavor: tiling
severity: low
beat: free
steps: free action 17 click "Connected" in the top bar, free action 18 look.
expected / actual: expected a status panel or tooltip for the connection. Actual: no change on screen (dead click).
evidence: /tmp/persona.ePFNWW/shots/025.png action 62
status: new

## Clicking Volume mutes the sound with no slider or explanation
kind: ux
persona: Tim, keyboard+mouse
flavor: tiling
severity: low
beat: free
steps: free action 19 click "Volume 50%" in the top bar, free action 20 look. Then free action 21 click "Muted" to undo.
expected / actual: expected a volume control (slider or popup). Actual: the item instantly became "Muted" and the bar reflowed (the label moved left). A beginner clicking the volume text would silence the machine without knowing it.
evidence: /tmp/persona.ePFNWW/shots/026.png action 64
status: new

## Window controls are tiny and a stray dash sits between them
kind: ux
persona: Tim, keyboard+mouse
flavor: tiling
severity: low
beat: 4
steps: action 4 click Foot in Apps (first window), action 5 look; the x sits at the top right of the window. Later action 20 look after Super+L.
expected / actual: expected a close x a beginner can easily hit. Actual: the hamburger and x are about 14 px each and sit on the window border. The x hit on the first try, but it is easy to miss. A short dash also appears between the two controls (visible at the top of the left window), which looks like a stray glyph.
evidence: /tmp/persona.ePFNWW/shots/003.png action 5; /tmp/persona.ePFNWW/shots/009.png action 20
status: new

## Full screen hides the top bar with no visible hint how to leave
kind: ux
persona: Tim, keyboard+mouse
flavor: tiling
severity: low
beat: 4
steps: action 22 key super+f (window goes full screen), action 23 look. Leave with action 24 key super+f.
expected / actual: expected a visible way back (for example a small exit control or a hint in the corner). Actual: the whole bar disappears and only the "Listening" pill and the window controls remain. The way back is only Super+F, which I found from the Keys list, not from the screen.
evidence: /tmp/persona.ePFNWW/shots/010.png action 23
status: new

## Assistant chat panel stays on every tag and takes a column
kind: ux
persona: Tim, keyboard+mouse
flavor: tiling
severity: low
beat: free
steps: free action 1 key super+2 (switch to empty tag 2), free action 2 look.
expected / actual: expected the chat panel to belong to the tag it was opened on, or to be easy to close. Actual: the chat panel stays on screen on the empty tag 2 and keeps its column. It also covers the Listening pill area on tag 1, and its Close button is the only way to remove it (Escape is not tested here).
evidence: /tmp/persona.ePFNWW/shots/019.png action 46
status: new
