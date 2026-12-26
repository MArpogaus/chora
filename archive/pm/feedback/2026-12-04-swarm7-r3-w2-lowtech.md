## Launcher opened by Programs button click does nothing
kind: issue
persona: lowtech, tech affinity 0, arrow keys/Enter/Escape and occasional clicks
flavor: mc
severity: high
task: T1
check: none
steps: Clicked "Programs" in the bottom-right panel (920,741). Pressed Enter while it had focus. Clicked it again.
expected: A program list opens so I can pick something to start.
actual: Nothing visible changes after the click or the Enter. The Programs label only gets a small marker. Only Super+Space opened the program list.
evidence: /tmp/persona-round/keep/lowtech/shots/002.png, 003.png, 009.png; actions in /tmp/persona-round/keep/lowtech/actions.jsonl
status: new

## Super+Space opened the Atlas chat panel instead of the launcher
kind: issue
persona: lowtech, tech affinity 0, arrow keys/Enter/Escape and occasional clicks
flavor: mc
severity: medium
task: T1
check: none
steps: After the dead Programs click and Enter, pressed Super+Space. The Atlas chat panel opened on the right with "Write to Atlas".
expected: Super+Space opens the "Start a program" list, as the key legend says.
actual: The chat panel opened. The launcher only appeared on a second Super+Space press later.
evidence: /tmp/persona-round/keep/lowtech/shots/004.png, 010.png
status: new

## Escape does not close the Atlas chat panel
kind: issue
persona: lowtech, tech affinity 0, arrow keys/Enter/Escape and occasional clicks
flavor: mc
severity: medium
task: T7
check: none
steps: With the chat panel open, pressed Escape twice (the panel says "Esc Close"). Waited 2 s between looks.
expected: The chat panel closes on Escape.
actual: The panel stayed open. Only clicking the "Close" label closed it.
evidence: /tmp/persona-round/keep/lowtech/shots/005.png, 006.png, 007.png, 008.png
status: new

## Launching LibreOffice Writer from the launcher gives no feedback
kind: ux
persona: lowtech, tech affinity 0, arrow keys/Enter/Escape and occasional clicks
flavor: mc
severity: medium
task: T1
check: none
steps: Super+Space, typed "writer", the only result was "LibreOffice Writer", pressed Enter. Waited 3 s.
expected: The launcher closes and a window (or at least a "starting" hint) appears so I know something is happening.
actual: The launcher closed and nothing else appeared or changed. I could not tell whether it was loading or had failed.
evidence: /tmp/persona-round/keep/lowtech/shots/011.png, 012.png
status: new

## Chat conversation disappears when the panel is closed and reopened
kind: ux
persona: lowtech, tech affinity 0, arrow keys/Enter/Escape and occasional clicks
flavor: mc
severity: low
task: T7
check: none
steps: Asked Atlas "hello atlas" and got "Hello". Clicked "Close". Then the chat was empty on the next look. Later the panel was open again showing "hello atlas / Hello" after an Escape press.
expected: The conversation stays put, and the panel's open/closed state is predictable.
actual: The history was blank right after closing and reappeared later with no action that explains it. Closing also took about 2 s to take effect.
evidence: /tmp/persona-round/keep/lowtech/shots/013.png, 014.png, 015.png, 016.png, 020.png
status: new

## Assistant reply "Hello" is shown but the goal check saw no window change
kind: ux
persona: lowtech, tech affinity 0, arrow keys/Enter/Escape and occasional clicks
flavor: mc
severity: low
task: T7
check: none
steps: Clicked "Chat with a helper", typed "hello atlas", pressed Enter, waited 4 s.
expected: My message and a reply show up in the chat panel.
actual: My message and the reply "Hello" showed up in the panel. The persona check still reported FAIL (no window changed), because the reply lives in a side panel, not a window. Shown here only for the record.
evidence: /tmp/persona-round/keep/lowtech/shots/014.png
status: new

## Arrow keys did not turn the page
kind: issue
persona: lowtech, tech affinity 0, arrow keys/Enter/Escape and occasional clicks
flavor: mc
severity: high
task: none
check: none
steps: On page 1 Agenda, pressed Right, Right, Left, Left, Right (fast). Then clicked "-> 2 The Morning" with the mouse, which worked.
expected: The arrow keys turn the page, as the legend "<- ->  Turn the page" says.
actual: The page stayed on 1 Agenda after the five key presses.
evidence: /tmp/persona-round/keep/lowtech/shots/017.png
status: new

## Right-click on the page opens an unlabelled message bar that covers the bottom row
kind: issue
persona: lowtech, tech affinity 0, arrow keys/Enter/Escape and occasional clicks
flavor: mc
severity: medium
task: none
check: none
steps: On page 2 The Morning, right-clicked the empty page area at (400,400).
expected: Nothing, or a clear menu that I can read and close.
actual: A bar "Type a message, then Enter." appeared across the bottom right. It covers the "Screenshot" and "Volume 50%" row, and it runs to the right edge. The page also jumped to 3 Helpers. Escape closed the bar, but the chat panel reappeared.
evidence: /tmp/persona-round/keep/lowtech/shots/019.png, 020.png
status: new

## Ghost text from the previous page stays on screen during page turn
kind: issue
persona: lowtech, tech affinity 0, arrow keys/Enter/Escape and occasional clicks
flavor: mc
severity: low
task: none
check: none
steps: On page 3 Helpers, double-clicked the page title "HELPERS" at (350,113).
expected: A clean page with no leftover text.
actual: For one frame, faint letters from the previous page ("AGENDA" fragments, "ida" over "Atlas", a stray "W") were still drawn over the title and subtitle.
evidence: /tmp/persona-round/keep/lowtech/shots/022.png
status: new

## Super+N hide-column toggle works and the footer re-aligns
kind: ux
persona: lowtech, tech affinity 0, arrow keys/Enter/Escape and occasional clicks
flavor: mc
severity: low
task: none
check: none
steps: Pressed Super+N on page 3 Helpers, then Super+N again.
expected: The right column hides, and the page uses the full width.
actual: It hid cleanly, and the footer links moved to the right edge. Good. Nothing wrong seen, shown as a positive note.
evidence: /tmp/persona-round/keep/lowtech/shots/021.png, 023.png
status: new

## Mute click shows a tooltip, but the status still says Listening
kind: ux
persona: lowtech, tech affinity 0, arrow keys/Enter/Escape and occasional clicks
flavor: mc
severity: medium
task: none
check: none
steps: Clicked "Mute" at the top right of the right column.
expected: The status changes to show the microphone is off, since the tooltip says "Microphone off. Click to turn it on."
actual: The tooltip appeared, but the status still said "Listening" with the pink dot, and the label still said "Mute". I could not tell what state I was in.
evidence: /tmp/persona-round/keep/lowtech/shots/025.png
status: new
