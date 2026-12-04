## Lock button click does not visibly lock the screen
kind: issue
persona: nurse, tech affinity 2, mouse clicks on big targets with a few keys
flavor: mc
severity: high
task: T4:lock
check: none
steps: From AGENDA (page 1) clicked the "Lock" label in the bottom-right key row (1004,741). Waited 2 s, looked. Repeated the click on Lock three more times (once after a hover, once as a double-click).
expected: The screen goes to a lock screen, and the page stays locked until I unlock it.
actual: No lock screen appeared. The first click jumped to a page titled "7 CHORA-PROBE" (dark blue empty panel). The next click jumped to "2 THE MORNING". Later clicks jumped to "7 CHORA-PROBE" again and to "8 CHORA-PROBE". Nothing said "locked" and no unlock prompt was shown.
evidence: /tmp/persona.XSHDC2/shots/002.png, 003.png, 005.png, 006.png, 018.png, 020.png; actions in /tmp/persona-round/keep/nurse3/actions.jsonl (clicks at 1004,741 and 1000,741)
status: new

## Lock screen (blue panel) is passed by Right arrow and by Return plus a click
kind: issue
persona: nurse, tech affinity 2, mouse clicks on big targets with a few keys
flavor: mc
severity: high
task: T4:lock
check: none
steps: On the blue "CHORA-PROBE" panel (the page that Lock seemed to show) pressed Right arrow. Then pressed Escape, then Return, then clicked the blue area at 400,400.
expected: Nothing gets past a locked screen. Arrows, Enter, Escape and clicks do nothing until I unlock.
actual: Right arrow went straight to "1 AGENDA". Return followed by a click on the blue area also went to "1 AGENDA". Escape only changed the header to "7 CHORA-PROBE-S3" and left the panel up. A click on the blue area alone did nothing visible. I am not sure the blue panel is meant to be the lock screen, but nothing on it looked like a lock.
evidence: /tmp/persona.XSHDC2/shots/004.png (after Right), 007.png (after Escape), 008.png (after Return and click); action log lines key Right, key Escape, key Return, click 400 400 in actions.jsonl
status: new

## Blue probe panel's title keeps changing and checker reports a size breach
kind: issue
persona: nurse, tech affinity 2, mouse clicks on big targets with a few keys
flavor: mc
severity: low
task: T4:lock
check: none
steps: After the Lock clicks, pressed Escape on the blue panel. Later pressed Lock again and clicked the blue panel, then double-clicked it.
expected: A single, stable page or lock screen with a steady title.
actual: The header on the blue panel changed from "CHORA-PROBE" to "CHORA-PROBE-S3" to "CHORA-PROBE-S8" with no action from me that I could see, and the page counter went 7, 8, 9. The end-of-goal checker for T4:lock passed but also logged breach I2: "mc shows s3 on HEADLESS-1, which has no box of a size there". I saw an empty blue box with no text in it, so I cannot say what it is supposed to show.
evidence: /tmp/persona.XSHDC2/shots/007.png, 020.png, 021.png; breach in /tmp/persona-round/keep/nurse3/breaches.jsonl
status: new

## Programs launcher takes about 2 seconds to appear after the click
kind: ux
persona: nurse, tech affinity 2, mouse clicks on big targets with a few keys
flavor: mc
severity: low
task: T1
check: none
steps: Clicked "Programs" (920,741) on AGENDA. Looked immediately, then looked again after a short wait.
expected: The launcher appears at once when I click Programs.
actual: The first capture right after the click showed no launcher and no feedback at all. A capture about 2 seconds later showed the launcher list. I clicked again, thinking it had not worked, and the launcher then appeared only after the wait.
evidence: /tmp/persona.XSHDC2/shots/010.png (no launcher), 011.png (launcher shown)
status: new

## Start of Foot from Programs works, but UXTerm from the launcher opens nothing
kind: issue
persona: nurse, tech affinity 2, mouse clicks on big targets with a few keys
flavor: mc
severity: medium
task: none
check: none
steps: Opened Programs, clicked "Foot" (551,295). It opened a terminal as "7 FOOT". Later opened Programs again and clicked "UXTerm" (560,504).
expected: A UXTerm window opens, or at least a sign that it is starting.
actual: After clicking UXTerm the probe panel disappeared and the screen jumped to "1 AGENDA", with "7 Foot" in the bottom-left nav. No UXTerm window was visible. The launcher closed with no message. I am not sure whether UXTerm failed to start or the click landed on the wrong page.
evidence: /tmp/persona.XSHDC2/shots/012.png (Foot opened), 021.png (launcher over probe panel), 022.png (AGENDA after UXTerm click)
status: new

## Clicking Lock jumps between pages with no consistent result
kind: ux
persona: nurse, tech affinity 2, mouse clicks on big targets with a few keys
flavor: mc
severity: medium
task: T4:lock
check: none
steps: Clicked Lock at the same spot about five times from different starting pages (AGENDA, THE MORNING, FOOT).
expected: The same result every time I press the same button.
actual: From AGENDA, Lock led to page 7 once, then page 2 THE MORNING the next time, then page 7 again. From FOOT it led to page 8. Each time the screen changed to a different page, so I could not tell what Lock was supposed to do.
evidence: /tmp/persona.XSHDC2/shots/002.png, 005.png, 006.png, 018.png
status: new

## Mute label on the top bar is covered by a tooltip and the bottom row changes label
kind: ux
persona: nurse, tech affinity 2, mouse clicks on big targets with a few keys
flavor: mc
severity: low
task: none
check: none
steps: Clicked the "Mute" label at the top right (905,41) twice. Then clicked "Listening" dot, then clicked Mute again at (1000,41).
expected: Mute shows one clear state, and the bottom row keeps its own label.
actual: After the two clicks, a tooltip "Microphone off. Click to turn it on." sat over the Mute label, so Mute was hidden. Later the bottom row read "Muted" in the place where "Volume 50%" had been, and the mic toast read "Microphone on." on the next toggle. The two labels disagreed for a while. Clicking Volume earlier changed nothing I could see.
evidence: /tmp/persona.XSHDC2/shots/014.png (tooltip over Mute), 015.png ("Microphone on." toast and bottom row "Muted"), 017.png
status: new

## Screenshot from the launcher gives no feedback
kind: ux
persona: nurse, tech affinity 2, mouse clicks on big targets with a few keys
flavor: mc
severity: low
task: none
check: none
steps: Opened Programs and clicked "Screenshot" in the launcher. Looked two seconds later.
expected: A sign that a screenshot was taken, such as a flash, a sound or a short message.
actual: The launcher closed and the screen looked the same. No message or flash. I cannot tell if a screenshot was saved.
evidence: /tmp/persona.XSHDC2/shots/017.png
status: new
