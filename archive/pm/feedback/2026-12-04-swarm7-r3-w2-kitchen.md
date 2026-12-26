## Launcher cannot be reached with arrows, Enter and Escape only
kind: issue
persona: kitchen user, tech affinity 1, input: arrow keys, Enter, Escape only (no mouse)
flavor: mc
severity: high
task: T1
check: none
steps: Started on page 1 Agenda. Pressed Down, Enter, Right, Left, Left. Read the bottom-right key panel, which lists "Programs", "Lock", "Power", "Screenshot", "Volume 50%". Only the Super+Space hint starts a program, and I was not allowed to press Super combos.
expected: A way to reach the program launcher using only arrows, Enter or Escape, or a visible menu item I can select with the arrows.
actual: No focus highlight moves onto "Programs". Enter and arrows do nothing useful on Agenda. The only launcher route shown is Super+Space. Goal T1 failed (check: no new focused window of mc).
evidence: /tmp/persona.xNLzjO/shots/001.png, 002.png, 003.png; actions in /tmp/persona-round/keep/kitchen/actions.jsonl; check output "task T1 FAIL: no new focused window of mc; new: []"
status: new

## Volume cannot be changed with arrows, Enter or Escape
kind: issue
persona: kitchen user, tech affinity 1, input: arrow keys, Enter, Escape only (no mouse)
flavor: mc
severity: high
task: T4:volume
check: none
steps: Started on page 1, went Right to 2 The Morning and then to 3 Helpers. Checked page 6 Overview and page 4 Mission Control. Looked for any volume control. Only "Volume 50%" text in the bottom key panel, which I could not focus.
expected: A volume control or helper menu reachable with arrows and Enter, with the current level changeable.
actual: "Volume 50%" is static text. Helpers shows only "Atlas idle". No volume control appeared. Goal T4:volume failed (check: no wpctl set-volume or set-mute call).
evidence: /tmp/persona.xNLzjO/shots/007.png, 009.png; check output "task T4:volume FAIL: no call of wpctl set-(volume|mute) in PERSONA_CALLS"
status: new

## Page turns and repeated arrow presses are slow or dropped
kind: issue
persona: kitchen user, tech affinity 1, input: arrow keys, Enter, Escape only (no mouse)
flavor: mc
severity: medium
task: none
check: none
steps: Pressed Right once on Agenda and it looked unchanged. Waited 3s and the page had turned to 2 The Morning. Later, six Right presses in a fast burst on Helpers left the page unchanged even after 10s. One further Right press then showed 4 Mission Control about 5s later. Escape plus Right on Mission Control also looked unchanged for about 15s before a later Right turned the page.
expected: Each arrow press turns the page promptly, and repeated presses are not lost.
actual: Turns lag by several seconds. Rapid repeats are silently dropped. The screen is stale until the next input. Feels like a dead key to a user who cannot see a reason.
evidence: /tmp/persona.xNLzjO/shots/005.png, 009.png, 010.png, 011.png, 012.png, 015.png, 016.png, 017.png; actions in /tmp/persona-round/keep/kitchen/actions.jsonl (burst at 1796401464-1796401477)
status: new

## Terminal page traps arrow keys and prints raw escape codes
kind: issue
persona: kitchen user, tech affinity 1, input: arrow keys, Enter, Escape only (no mouse)
flavor: mc
severity: high
task: none
check: none
steps: Went to page 5 Terminal with Right. Pressed Left, which did not turn the page. Pressed Escape several times, which did not leave the page. Pressed Down, Up, Up, then Return.
expected: Arrow keys and Escape still turn pages or leave the Terminal page, or the Terminal is clearly marked as a place where arrows are not available.
actual: The shell prompt shows "[B" after Down. After two Up presses and Return, the shell reports "bash: [B[A: command not found". Left, Right and Escape did nothing useful on this page. I was stuck on the page.
evidence: /tmp/persona.xNLzjO/shots/017.png, 019.png, 020.png, 021.png; actions in /tmp/persona-round/keep/kitchen/actions.jsonl
status: new

## Key hint on Terminal says Super+arrows, which I cannot press
kind: ux
persona: kitchen user, tech affinity 1, input: arrow keys, Enter, Escape only (no mouse)
flavor: mc
severity: medium
task: none
check: none
steps: On Terminal (page 5), read the key panel after pressing Escape. The "Turn the page" hint changed from "←→" to "Super+←→".
expected: The hint tells me how to leave this page with the keys I have, for example "Esc" or a plain arrow.
actual: The hint now needs Super, which my input cannot send. Escape stays listed as "Back one step" but does nothing here. I could not find any hint for leaving.
evidence: /tmp/persona.xNLzjO/shots/018.png (hint changed), 019.png (Left ignored), 020.png
status: new

## Mission Control scroll leaves a stray tick mark over the Load heading
kind: issue
persona: kitchen user, tech affinity 1, input: arrow keys, Enter, Escape only (no mouse)
flavor: mc
severity: low
task: none
check: none
steps: On page 4 Mission Control, pressed Down once, then three more times with pauses.
expected: Scrolling moves the page content cleanly, and the page title does not leave marks behind.
actual: The big "MISSION CONTROL" title scrolls up under the top bar. The "Load" heading now sits directly under the top bar, and a small vertical tick mark (remnant of the title divider) floats over the "Load" heading. The scroll also moves in one large jump.
evidence: /tmp/persona.xNLzjO/shots/013.png (first scroll), 014.png (tick mark near Load at about x 205, y 80)
status: new

## Raw locale warning shown in Terminal page
kind: ux
persona: kitchen user, tech affinity 1, input: arrow keys, Enter, Escape only (no mouse)
flavor: mc
severity: low
task: none
check: none
steps: Opened page 5 Terminal.
expected: A clean prompt for a kitchen user, or no technical message at all.
actual: The first line reads "warning: 'C' is not a UTF-8 locale, using 'C.UTF-8' instead" in yellow, then a root shell prompt. A tech-affinity-1 user has no way to act on this.
evidence: /tmp/persona.xNLzjO/shots/017.png
status: new
