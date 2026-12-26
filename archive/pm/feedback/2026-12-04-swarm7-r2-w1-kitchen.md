## Terminal: typed command and Return show no output
kind: issue
persona: kitchen cook (floury hands, remote only)
flavor: mc
severity: high
task: none
check: none
steps: Goal 1 launched Foot from Super+Space list (Down, Return). On page 7 Foot, typed "ls -la" then Return. Clicked inside the terminal, typed "ls" with no Return.
expected: The typed text appears after the prompt, Return runs it and the listing prints.
actual: After "ls -la" plus Return the terminal showed only the old prompt, with no echo and no output. After the click and "ls" only a single "s" was visible after the prompt, so typed text looks lost or cut.
evidence: /tmp/persona.ALHdkA/shots/014.png, /tmp/persona.ALHdkA/shots/015.png
status: new

## Terminal page: Left arrow and Escape do nothing, page hints vanish
kind: ux
persona: kitchen cook (floury hands, remote only)
flavor: mc
severity: medium
task: none
check: none
steps: On page 7 Foot (just launched), pressed Left, then Escape. Then Super+Left. Earlier pages had "<- 6 Overview" and "-> 2 The Morning" hints at the bottom.
expected: Left arrow or Escape goes back a page, or the page-turn hints stay visible while the terminal is open.
actual: Left and Escape were swallowed by the terminal with no visible change. The bottom hint row disappeared, so nothing on screen shows how to leave the page. Only Super+Left (listed on the Keys panel as "Super+<- ->") worked.
evidence: /tmp/persona.ALHdkA/shots/005.png, /tmp/persona.ALHdkA/shots/006.png, /tmp/persona.ALHdkA/shots/004.png
status: new

## Terminal text too small for a big-readable voice-first page
kind: ux
persona: kitchen cook (floury hands, remote only)
flavor: mc
severity: medium
task: none
check: none
steps: Launched Foot from the launcher and looked at the page at 1280x800.
expected: Text sized for a big readable page, like the rest of the look (page headings and the Keys panel).
actual: Terminal text is tiny, a few pixels high in the 800-wide capture, across the top-left corner. Hard to read from a distance in a kitchen.
evidence: /tmp/persona.ALHdkA/shots/004.png
status: new

## Click on "3 | Helpers" in Overview does nothing
kind: issue
persona: kitchen cook (floury hands, remote only)
flavor: mc
severity: medium
task: none
check: none
steps: On page 6 Overview, clicked the "3 | Helpers" line (mouse, at its position on the list).
expected: The page opens Helpers, since the list is the table of contents.
actual: Nothing happened. The page stayed on Overview. Arrow keys did work to reach Helpers.
evidence: /tmp/persona.ALHdkA/shots/008.png
status: new

## Click on Programs button in bottom bar does nothing
kind: issue
persona: kitchen cook (floury hands, remote only)
flavor: mc
severity: medium
task: none
check: none
steps: On page 1 Agenda, clicked the "Programs" label at the bottom right of the Keys panel.
expected: The program launcher opens, as Super+Space does.
actual: No visible change. Super+Space opened the launcher as the screen suggested, so the label looks clickable but is dead.
evidence: /tmp/persona.ALHdkA/shots/002.png
status: new

## Header hidden with Super+Up clips the top line and bottom row
kind: issue
persona: kitchen cook (floury hands, remote only)
flavor: mc
severity: medium
task: none
check: none
steps: On page 7 Foot, pressed Super+N (hid the Keys column, then restored it with Super+N), then Super+Up to hide the header.
expected: With the header hidden the terminal content still sits fully on screen and the bottom footer row stays whole.
actual: The first terminal line (the warning) is pushed against the top edge and clipped, and the bottom row of the Programs/Lock/Power panel (Screenshot / Volume) is cut off at the bottom edge.
evidence: /tmp/persona.ALHdkA/shots/017.png
status: new

## Keys panel label renders as "Super++<- ->" on the Foot page
kind: issue
persona: kitchen cook (floury hands, remote only)
flavor: mc
severity: low
task: none
check: none
steps: Opened Foot from the launcher and read the Keys panel on the right.
expected: The "Turn the page" key label reads as a single combo, like "Super+<- ->".
actual: Label reads "Super++<- ->" with a doubled plus sign. On the Agenda and Overview pages it reads "<- ->" alone.
evidence: /tmp/persona.ALHdkA/shots/004.png
status: new

## Clicking the Chat panel gives no feedback
kind: ux
persona: kitchen cook (floury hands, remote only)
flavor: mc
severity: low
task: none
check: none
steps: On the Foot page clicked the "Chat with a helper ..." block in the right column. Then used Super+A (shown on screen), which opened the chat.
expected: Clicking the chat block opens the chat, or at least shows that it can be used.
actual: The click did nothing. Super+A opened the chat with "Write to Atlas" and "Esc Close", which worked fine once found.
evidence: /tmp/persona.ALHdkA/shots/019.png, /tmp/persona.ALHdkA/shots/020.png
status: new

## Super+Down footer toggle: no visible change
kind: ux
persona: kitchen cook (floury hands, remote only)
flavor: mc
severity: low
task: none
check: none
steps: On the Foot page pressed Super+Down (listed as "Show or hide the footer" on the All keys list).
expected: The footer hides, or the change is visible.
actual: No visible change in the captured screen. It is not clear whether the toggle worked. Unverified: my look budget ran out before I could check it.
evidence: /tmp/persona.ALHdkA/shots/018.png
status: new
