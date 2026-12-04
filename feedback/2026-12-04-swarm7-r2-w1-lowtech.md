## Launcher entry LibreOffice Calc gives no visible result
kind: issue
persona: lowtech (older user at a distance, TV remote, large text only)
flavor: chora-mc
severity: high
task: none
check: none
steps: key super+space; type "calc"; key Return; waited about 5 s; look
expected: a Calc window appears, or the launcher says it is starting or failed
actual: the launcher closes and the agenda page stays exactly as before. No window, no message, nothing in the column. A person would think the program is broken or that the Return did nothing.
evidence: /tmp/persona.Q4M9Mc/shots/007.png
status: new

## Launcher entry Foot Client gives no visible result
kind: issue
persona: lowtech (older user at a distance, TV remote, large text only)
flavor: chora-mc
severity: medium
task: none
check: none
steps: key super+space; key down; key down; key Return; waited 6 s; look
expected: a window opens, or a clear reason is shown if it cannot start
actual: the launcher closes and nothing appears. No feedback at all.
evidence: /tmp/persona.Q4M9Mc/shots/005.png
status: new

## Launcher and All Keys text is too small to read from a sofa
kind: ux
persona: lowtech (older user at a distance, TV remote, large text only)
flavor: chora-mc
severity: high
task: none
check: none
steps: key super+space (launcher list opened); look; key super+f1 (All Keys list); look
expected: list entries large enough to read at 3 m, like the big page headings
actual: launcher entries and All Keys rows are small monospace text about 9 px high in the 800 px capture. Only the big page titles (AGENDA, HELPERS) are readable at distance. The launcher list is the only way to start a program and it is the hardest text to read.
evidence: /tmp/persona.Q4M9Mc/shots/003.png
status: new

## Esc says Close on the chat panel but does not close it
kind: issue
persona: lowtech (older user at a distance, TV remote, large text only)
flavor: chora-mc
severity: medium
task: none
check: none
steps: key super+a; type "what can I say"; key Return; key Escape; key Escape (twice more later); look
expected: the chat panel closes, as the label "Esc Close" in its header says
actual: the chat panel stays open with its history and "Write to Atlas" box. The header keeps showing "Esc Close". The remote's Back key does not get the user out of the chat.
evidence: /tmp/persona.Q4M9Mc/shots/014.png
status: new

## Clicking the Programs label at the bottom does nothing
kind: ux
persona: lowtech (older user at a distance, TV remote, large text only)
flavor: chora-mc
severity: medium
task: none
check: none
steps: look (agenda page); click the "Programs" label in the bottom-right key bar; wait 1 s; look
expected: a list of programs opens, or the launcher opens, since the label is shown as an action
actual: nothing changes. This is a dead click on a label that looks like a button. The mouse user has no visible way to start a program short of knowing Super+Space.
evidence: /tmp/persona.Q4M9Mc/shots/002.png
status: new

## No way to find out what can be said to the helper
kind: ux
persona: lowtech (older user at a distance, TV remote, large text only)
flavor: chora-mc
severity: medium
task: none
check: none
steps: look (agenda; reads "Say Atlas or press Super+A"); key super+f1 (All Keys); look; scroll and read the list
expected: a short list of what to say or press to get help, such as "Atlas, help" or "Super+A then type", visible on the page
actual: the agenda says to say "Atlas" but gives no example of what to say after it. All Keys lists keys only (Super+A, Super+N and so on), with no spoken commands. A person who wants help has no visible guide to what the helper can do.
evidence: /tmp/persona.Q4M9Mc/shots/011.png
status: new

## Helpers page says 1 RUNNING while Atlas shows idle
kind: ux
persona: lowtech (older user at a distance, TV remote, large text only)
flavor: chora-mc
severity: low
task: none
check: none
steps: key down x4, key Return, key Right x2 (reached the 3 Helpers page); look
expected: the header count and the helper status agree
actual: the header reads "HELPERS - 1 RUNNING" and below, "Atlas  idle". A person cannot tell whether Atlas is working or not.
evidence: /tmp/persona.Q4M9Mc/shots/012.png
status: new
