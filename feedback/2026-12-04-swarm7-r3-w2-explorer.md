## Helper answers "Hello" to every question
kind: issue
persona: explorer, tech affinity 3, mouse and keyboard
flavor: construct
severity: high
task: T3 (C3 helper goal)
check: none
steps: Opened Helper from the cube overview top bar (click). Typed "how do I open a new window?" and pressed Return. Waited 6s. Typed "what is on this cube?" and Return, waited 8s.
expected: Helper answers each question with something related to the question (how to open a window, what is on the cube).
actual: Both replies read only "Hello" under the ATLAS label. Panel stays IDLE. Nothing answers the question.
evidence: /tmp/persona.1yfe1w/shots/016.png, /tmp/persona.1yfe1w/shots/017.png, /tmp/persona.1yfe1w/shots/018.png; actions.jsonl lines for click 232,51, type, key Return
status: new

## Full-screen terminal did not show typed text; screen looked frozen
kind: issue
persona: explorer, tech affinity 3, mouse and keyboard
flavor: construct
severity: medium
task: none
check: none
steps: Double-clicked the Terminal face in the cube overview (flew into the foot terminal, full screen). Typed "echo hi" and pressed Return. Waited about 5s. Pressed Alt+Escape and Super+T, which showed no change. Pressed Alt+Escape again.
expected: "echo hi" appears under the prompt right away; Alt+Escape steps back to the cube; Super+T opens a new terminal.
actual: For about 5s the full-screen terminal still showed only the warning line and the bare prompt, and Alt+Escape and Super+T had no visible effect. After the next Alt+Escape the cube came back and the terminal face showed text, so the input seems to have arrived but the screen was slow or stale. Not certain whether the input was lost or only not drawn.
evidence: /tmp/persona.1yfe1w/shots/021.png, /tmp/persona.1yfe1w/shots/022.png, /tmp/persona.1yfe1w/shots/023.png, /tmp/persona.1yfe1w/shots/024.png; actions.jsonl lines for dblclick 200,400, type "echo hi", key Return
status: new

## Double-click on My Documents desktop icon opens nothing
kind: issue
persona: explorer, tech affinity 3, mouse and keyboard
flavor: construct
severity: medium
task: C1
check: none
steps: Stepped into the XP desktop face by dragging the cube. Double-clicked the My Documents icon at top left. Waited 3s and looked again.
expected: A My Documents window opens.
actual: The icon gets a selected highlight and the label gets a focus box. No window opens and nothing else changes.
evidence: /tmp/persona.1yfe1w/shots/007.png, /tmp/persona.1yfe1w/shots/008.png; actions.jsonl line for dblclick 47,28
status: new

## Super+C did not show the cube overview
kind: issue
persona: explorer, tech affinity 3, mouse and keyboard
flavor: construct
severity: medium
task: C1
check: none
steps: With a terminal open and full screen, pressed Super+C, which the welcome card lists as "A cube of desktops". Looked after the key press.
expected: The cube overview appears.
actual: The screen stayed a full-screen terminal with only a thin blue border around the edge. The overview only appeared after Alt+Escape.
evidence: /tmp/persona.1yfe1w/shots/004.png, /tmp/persona.1yfe1w/shots/005.png; actions.jsonl line for key super+c
status: new

## Clicking the top bar while a terminal is open drops into full-screen terminal
kind: ux
persona: explorer, tech affinity 3, mouse and keyboard
flavor: construct
severity: low
task: C1
check: none
steps: Clicked the first Terminal row on the welcome card, which opened a terminal. Then clicked "Programs" in the top bar, at the same spot where the card had been.
expected: The Programs menu opens, or the click does nothing.
actual: The top bar disappeared and the terminal filled the screen with the step hint bar at the bottom. There was no visible Programs menu. The jump to full screen was unexpected.
evidence: /tmp/persona.1yfe1w/shots/002.png, /tmp/persona.1yfe1w/shots/003.png; actions.jsonl lines for click 480,363 and click 153,51
status: new

## Terminal window opens behind the "Nothing is open yet" card
kind: issue
persona: explorer, tech affinity 3, mouse and keyboard
flavor: construct
severity: low
task: C1
check: none
steps: On the first screen, clicked the Terminal row in the "Nothing is open yet" card.
expected: The card goes away once a window opens, and the terminal sits in front.
actual: The terminal appeared behind the card, which stayed on top. The terminal showed only as a dark strip around the card edges.
evidence: /tmp/persona.1yfe1w/shots/002.png; actions.jsonl line for click 480,363
status: new

## Drag of the cube goes straight into a face instead of turning it
kind: ux
persona: explorer, tech affinity 3, mouse and keyboard
flavor: construct
severity: low
task: C1
check: none
steps: In the cube overview, dragged left to right across the empty space, 300px.
expected: The cube turns a quarter, so the next face comes forward and the cube stays in view.
actual: The view jumped into the XP desktop face at full size. The cube and the other faces went out of view, and I could not tell how far the drag had turned it. Had to press Alt+Escape to go back.
evidence: /tmp/persona.1yfe1w/shots/005.png, /tmp/persona.1yfe1w/shots/006.png; actions.jsonl line for drag 600,680 300,680
status: new
