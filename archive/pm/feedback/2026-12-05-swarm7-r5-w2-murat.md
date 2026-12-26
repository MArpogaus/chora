## No mouse way back from a program page to the home page
kind: issue
persona: Murat
flavor: mc
severity: high
task: none
check: none
steps: Home > Programs > Foot (terminal). Clicked into the terminal and typed `echo murat`. Then tried by mouse to get back: clicked the page title "7 FOOT", clicked the left edge strip, scrolled over the terminal, clicked the "Esc Back one step" hint text, right-clicked the terminal. Only the keyboard hint names a way out.
expected: A visible mouse control (back arrow, "Overview" or "Agenda" link, or the page-turn arrows) on the program page that returns to the home page.
actual: No change in any attempt. The terminal page shows no back or home control and no page-turn arrows, so a mouse-only user is stuck on the terminal page.
evidence: /tmp/persona.1loSqR/shots/003.png (after launch, no nav), 005 (title click), 006 (left strip), 008 (scroll), 009 (hint click), 010 (right click). Actions 6 to 11.
status: new

## Typed text in the terminal shows correctly (checked, no issue)
kind: ux
persona: Murat
flavor: mc
severity: low
task: none
check: none
steps: Clicked into the Foot terminal and typed `echo murat`.
expected: The typed text appears at the shell prompt.
actual: The prompt reads `root@vm:/home/user/chora# echo murat` with the cursor after it. Works.
evidence: /tmp/persona.1loSqR/shots/004.png, action 4.
status: new

## Terminal text is tiny and jammed against the header
kind: ux
persona: Murat
flavor: mc
severity: medium
task: none
check: none
steps: Opened Foot from Programs. Looked at the top of the terminal.
expected: Terminal text at a readable size, with a margin below the page header and some padding around the text.
actual: Shell text is about 9 px tall and hard to read at a normal viewing distance. The first line (`warning: 'C' is not a UTF-8 locale`) sits directly under the "7 FOOT" header with no gap. The terminal area also runs to the bottom edge of the screen with no footer.
evidence: /tmp/persona.1loSqR/shots/003.png, action 3.
status: new

## Chat answered an unrelated question with "Hello"
kind: issue
persona: Murat
flavor: mc
severity: medium
task: none
check: none
steps: Opened the chat by clicking the "atlas" indicator in the header. Clicked the "Write to Atlas" field, typed `what time is it`, pressed Return.
expected: An answer to the question, such as the current time (the header shows 04:40), or a clear message that the helper cannot answer.
actual: The reply is the single word "Hello".
evidence: /tmp/persona.1loSqR/shots/013.png, action 16.
status: new

## Chat history is cleared when the chat is closed
kind: ux
persona: Murat
flavor: mc
severity: low
task: none
check: none
steps: After the "Hello" reply, clicked "Close" in the chat header.
expected: The conversation stays so it can be read again when the chat is reopened, or the reset is clearly shown.
actual: The panel returns to "Chat with a helper ... Idle" with no history. The question and answer are gone, with no sign they were kept.
evidence: /tmp/persona.1loSqR/shots/014.png (after close), 013.png (before), action 17.
status: new

## Volume: no way to change the level by mouse, the label only toggles mute
kind: feature
persona: Murat
flavor: mc
severity: high
task: none
check: none
steps: From home, clicked the "Volume 50%" label in the bottom-right keys panel. Then scrolled over it (0 -3). Later clicked the same label five times in a row.
expected: Clicking Volume opens a volume control (slider or level buttons) where I can set the level, and a separate mute button. The level can be changed with the mouse.
actual: One click on the label switched straight to "Muted" with no level shown. Scroll over the label did nothing (still "Muted"). Five quick clicks alternated the state and ended on "Volume 50%", so the level was never changed. No volume page opened.
evidence: /tmp/persona.1loSqR/shots/015.png (muted after click), 016.png (scroll, no change), 018.png (after five clicks, back to 50%). Actions 14 to 18.
status: new

## Stray focus marks beside the bottom keys after the mute change
kind: ux
persona: Murat
flavor: mc
severity: low
task: none
check: none
steps: Clicked the Volume label to mute, then later clicked Programs and the Volume label again.
expected: Only the active item is marked, and the mark goes away when focus moves.
actual: A thin vertical bar stays beside "Screenshot" (after mute) and beside "Programs" (after the launcher opened), in the same column as the bullet marks. It looks like a stray cursor and stays when focus moves.
evidence: /tmp/persona.1loSqR/shots/015.png and 016.png (bar beside Screenshot), 019.png (bar beside Programs), actions 14 and 19.
status: new

## Keys panel label flickers between "Super+" and bare arrows
kind: ux
persona: Murat
flavor: mc
severity: low
task: none
check: none
steps: Watched the keys panel in the right column across screenshots, with no key presses in between.
expected: The "Turn the page" row has one stable label.
actual: The arrow row alternates between "← →" and "Super+← →" from one screenshot to the next, with no change of state.
evidence: /tmp/persona.1loSqR/shots/001.png and 003.png show "← →"; 004 to 013 show "Super+← →"; 014 shows "← →" again. Actions 1 to 16.
status: new
