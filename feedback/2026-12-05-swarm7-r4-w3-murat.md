## Chat text goes nowhere when sent with the mouse
kind: issue
persona: Murat, 52, mouse only
flavor: mc
severity: high
task: none
check: none
steps: Super+A chat opens from the Chat with a helper row. Click the "Write to Atlas" field, type "What is on today". Click the "Enter" label at the right end of the field. Wait 3 s. Click the field again and click "Enter" again.
expected: The question leaves the field, shows up in the chat list as my message, and Atlas starts to answer.
actual: The text stays in the field. Nothing appears in the chat area and Atlas stays "idle". The "Enter" label does nothing with the mouse, so I cannot send a message without a keyboard.
evidence: /tmp/persona.2UJ8v4/shots/005.png, /tmp/persona.2UJ8v4/shots/006.png, /tmp/persona.2UJ8v4/shots/007.png
status: new

## Closing the chat with Esc Close throws away the typed text
kind: ux
persona: Murat, 52, mouse only
flavor: mc
severity: low
task: none
check: none
steps: Open the chat, type a question in the field (it stays unsent), click "Esc Close" at the top right of the chat panel.
expected: Either the question stays in the field when I open the chat again, or the app makes clear that it was dropped.
actual: The panel closes and reopening shows an empty "Chat with a helper ..." row. Nothing warns that the unsent text is gone.
evidence: /tmp/persona.2UJ8v4/shots/004.png, /tmp/persona.2UJ8v4/shots/008.png
status: new

## Terminal text too small to read at 3 m
kind: ux
persona: Murat, 52, mouse only
flavor: mc
severity: medium
task: none
check: none
steps: Start Foot from the Programs list (click Programs, click Foot). Look at the top left of the screen.
expected: The shell prompt and warning line can be read from the couch at 3 m.
actual: The text is about 6 px high in the 1280-wide capture (about 9 px on the 1920 screen). The warning and prompt lines are unreadable from 3 m, and the text is faint grey on dark grey.
evidence: /tmp/persona.2UJ8v4/shots/010.png
status: new

## Programs list text too small to read at 3 m
kind: ux
persona: Murat, 52, mouse only
flavor: mc
severity: medium
task: none
check: none
steps: Click "Programs" at the bottom of the home screen.
expected: The program names are large enough to pick one from the couch.
actual: The list rows are about 7 px high in the capture. The names are hard to read, and the "UXTerm" / "XTerm" / "Vim" rows are close together. Clicking the right row needs a lot of care.
evidence: /tmp/persona.2UJ8v4/shots/009.png
status: new

## Starting the same program twice gives a second window with no clear link to the first
kind: ux
persona: Murat, 52, mouse only
flavor: mc
severity: medium
task: none
check: none
steps: Start Foot from Programs, type "hello murat" in it. Click Programs again and click Foot again, twice in quick succession.
expected: One Foot window, or a clear way to switch between the two, with my typed text still there.
actual: The screen now shows a single window titled "8 FOOT-S2" and the first window with my text is not visible. There is no switcher and no way from the mouse to get back to the first one. The second window is empty.
evidence: /tmp/persona.2UJ8v4/shots/011.png, /tmp/persona.2UJ8v4/shots/015.png
status: new

## Mouse-only user cannot get back to the home view from a program
kind: issue
persona: Murat, 52, mouse only
flavor: mc
severity: high
task: none
check: none
steps: Start Foot from Programs and click into it. Click the "7 FOOT" header at top left. Right-click in the window. Try again with a click on the bottom right.
expected: Some visible control or gesture with the mouse returns to the home view (agenda, chat and keys).
actual: Nothing changes. I stay in Foot. The only route out is the keyboard Esc, and the Programs button opens an overlay over the window with no way to close it except starting another program. Note: the mouse-back gap for terminal windows is already known, so this is logged for the non-terminal case; the home view was not reached in this round.
evidence: /tmp/persona.2UJ8v4/shots/012.png, /tmp/persona.2UJ8v4/shots/013.png, /tmp/persona.2UJ8v4/shots/014.png
status: new

## Bottom key hints switch to keyboard-only wording inside a program
kind: ux
persona: Murat, 52, mouse only
flavor: mc
severity: low
task: none
check: none
steps: On the home view the right column shows "Super+F1 All keys", "Super+Space Start a program", "Esc Back one step". Start Foot and look at the same column.
expected: Hints that matter to someone using a mouse, such as how to get back, stay visible and point to a clickable control.
actual: The column still lists keyboard shortcuts, the first row changes to "Super+<- ->" and "Esc Back one step" stays, but nothing on screen says how to go back with the mouse. A mouse-only user sees only shortcuts they cannot press.
evidence: /tmp/persona.2UJ8v4/shots/010.png, /tmp/persona.2UJ8v4/shots/011.png
status: new
