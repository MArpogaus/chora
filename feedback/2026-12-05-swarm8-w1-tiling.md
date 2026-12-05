# Tiling desktop feedback, Kai (keyboard), swarm8 w1

## Assistant "open a construct desktop" returns "Hello" and does nothing
kind: issue
persona: Kai, keyboard
flavor: tiling
severity: high
beat: 4
steps: Super+a opened the assistant entry (action 32). Typed "open a construct desktop" and pressed Return (34, 35). Looked (36, 37). Clicked Close (38), looked (39).
expected / actual: expected the assistant to hand over to a construct desktop, and the windows to come back on return. Actual: the reply is "Hello" and the status goes to idle. No handover happens, and no message explains why it failed. The tiled terminals came back unchanged after Close.
evidence: /tmp/persona.wg0gct/shots/020.png (action 37), /tmp/persona.wg0gct/shots/021.png (action 39)
status: new

## Assistant "dark mode" gets a canned "Hello" and no theme change
kind: issue
persona: Kai, keyboard
flavor: tiling
severity: medium
beat: free
steps: Part B: Super+a, typed "dark mode", Return (action B11 to B13), looked (B14, B15).
expected / actual: expected the look to change to dark mode, or a clear reason why it can't. Actual: the reply is "Hello" again. Nothing changes and no feedback is given. The screen was already dark, so the result is ambiguous.
evidence: /tmp/persona.wg0gct/shots/026.png (Part B action 15)
status: new

## Assistant entry ignores "turn the volume down" with no feedback
kind: ux
persona: Kai, keyboard
flavor: tiling
severity: low
beat: free
steps: Part B: typed "turn the volume down" into the assistant and pressed Return (B16, B17). Looked (B18).
expected / actual: expected the volume to drop or a clear failure message. Actual: the status shows "working" and the request stays open. The top bar Volume still reads 50%. The request then stays unanswered, and Escape closes the assistant (B19) without any notice.
evidence: /tmp/persona.wg0gct/shots/027.png (Part B action 18), /tmp/persona.wg0gct/shots/028.png (Part B action 20)
status: new

## First look after a key often shows the previous frame
kind: issue
persona: Kai, keyboard
flavor: tiling
severity: medium
beat: 4
steps: Super+Return (action 4), then look (5). The second terminal was missing; a second look (6) showed it. Super+F1 (15), look (16), showed no overlay; a second look (17) showed it. Super+2 (27), look (28), showed tag 1 still highlighted; a second look (29) showed tag 2.
expected / actual: expected the screen to reflect the key just sent. Actual: the first capture after an action is often one frame behind. A reader can take the stale state as a dead key and repeat it. Tag 1 and tag 2 were both highlighted for one frame at action 31.
evidence: /tmp/persona.wg0gct/shots/003.png (action 5) vs /tmp/persona.wg0gct/shots/004.png (action 6); /tmp/persona.wg0gct/shots/015.png (action 28) vs /tmp/persona.wg0gct/shots/016.png (action 29)
status: new

## Super+h and Super+l resize the master pane instead of moving focus
kind: ux
persona: Kai, keyboard
flavor: tiling
severity: medium
beat: 4
steps: Super+l (action 9), then look (10).
expected / actual: the brief expects Super+h/j/k/l to move focus. Actual: Super+l widened the master pane, and focus stayed where it was. The Keys overlay lists Super+J and Super+K for focus, and Super+H and Super+L for narrower and wider main area. So the behaviour is documented, but it does not match the common hjkl focus expectation. Nothing on screen explains the resize at the moment it happens.
evidence: /tmp/persona.wg0gct/shots/006.png (action 10); keys overlay /tmp/persona.wg0gct/shots/010.png (action 17)
status: new

## Super+Shift+Return gives a clear toast
kind: ux
persona: Kai, keyboard
flavor: tiling
severity: low
beat: 4
steps: Super+Shift+Return (action 13), then look (14).
expected / actual: expected either the swap or a message. Actual: a toast reads "Super+Shift+Return does nothing here. Super+F1 shows all keys." This is a good example of feedback for a dead key. Recorded as ux: good, not a defect.
evidence: /tmp/persona.wg0gct/shots/008.png (action 14)
status: new

## Terminal windows look identical, so moved windows cannot be tracked
kind: ux
persona: Kai, keyboard
flavor: tiling
severity: low
beat: 4
steps: Super+j (11), Super+Shift+Return (13), Super+Ctrl+Return (20), Super+k (22). Typed "echo kai-one" into the focused window (24, 25), looked (26).
expected / actual: expected each window to show a title, a tag or an index, so a moved window can be followed. Actual: all terminals are identical with no title. After Super+Ctrl+Return, the focused window moved to the master pane, but nothing shows which one it was. Only the typed test string made it traceable.
evidence: /tmp/persona.wg0gct/shots/012.png (action 21), /tmp/persona.wg0gct/shots/014.png (action 26)
status: new

## "Listening" chip overlaps the bottom-right terminal
kind: ux
persona: Kai, keyboard
flavor: tiling
severity: low
beat: 4
steps: Look after opening the third terminal (action 8). Later captures also show it over the terminal corner.
expected / actual: expected the status chip to sit on the bar or in a clear gap. Actual: the "Listening" pill overlaps the lower-right terminal, on top of its text area and over the corner where the cursor and output can be.
evidence: /tmp/persona.wg0gct/shots/005.png (action 8), /tmp/persona.wg0gct/shots/014.png (action 26)
status: new

## Unexplained yellow square at the top-left corner
kind: ux
persona: Kai, keyboard
flavor: tiling
severity: low
beat: free
steps: Visible from the first terminal (actions 4 to 6), and again at action 28 (tag 2).
expected / actual: expected a labelled indicator or none. Actual: a small yellow square sits at the top-left corner of the screen, and it has no label or tooltip. It disappears at some points and returns at others.
evidence: /tmp/persona.wg0gct/shots/002.png (action 3), /tmp/persona.wg0gct/shots/015.png (action 28)
status: new

## beats
beat 4: partly. Tiling works: three terminals tile, focus moves with Super+j/k, Super+Ctrl+Return makes the focused window main, tags 1 and 2 switch, and windows come back on tag 1 with their content intact. Typed text goes only to the focused window. The assistant handover fails: "open a construct desktop" gets "Hello" and no handover, so the return check could not be done.
ux: seen. Main findings: stale first frames, Super+h/l meaning resize rather than focus, identical windows with no titles, the overlapping Listening chip, and the unexplained yellow square.
