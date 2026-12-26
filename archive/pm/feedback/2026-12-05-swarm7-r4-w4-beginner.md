## Apps button opens a "Looks" prompt saying "No other look is running"
kind: issue
persona: beginner, affinity 1, mouse+hints
flavor: tiling
severity: high
task: none
check: none
steps: Click "Apps" in the top-left bar (the bar hint says Apps starts a program).
expected: A list of programs to start, or a launcher titled Apps.
actual: A small box titled "Looks" opens with the single line "No other look is running". No program list appears, so a beginner cannot start anything from the Apps button.
evidence: /tmp/persona.qSLl5B/shots/002.png (also 006.png)
status: new

## Launcher drops typed characters and shows no results for "terminal"
kind: issue
persona: beginner, affinity 1, mouse+hints
flavor: tiling
severity: medium
task: none
check: none
steps: Click Apps, then type "terminal".
expected: The last typed letter appears, and matching programs (e.g. a terminal) are listed.
actual: The field shows "Looks termina" (final "l" missing, stable on a second look). The box shows no results at all, while the Keys list says Super+Return opens a terminal.
evidence: /tmp/persona.qSLl5B/shots/003.png, /tmp/persona.qSLl5B/shots/004.png
status: new

## Keys list mixes "desktop", "tag" and "workspace" and has a confusing heading
kind: ux
persona: beginner, affinity 1, mouse+hints
flavor: tiling
severity: medium
task: none
check: none
steps: Press Super+F1 (or click Keys in the top bar) and read the list.
expected: One consistent word for the numbered areas, and a heading that matches its rows.
actual: The top row heading is "Other desktops: xp, media center, construct", yet it lists "Move window to another desktop" (Super+Alt+2-4). The bar and other rows call the same numbered areas "tags", and "Show tag 1-9" uses another name again. Placeholder-looking names (xp, media center, construct) are unexplained to a new user.
evidence: /tmp/persona.qSLl5B/shots/007.png
status: new

## Current-area highlight stays on tag 1 after moving a window to tag 2
kind: issue
persona: beginner, affinity 1, mouse+hints
flavor: tiling
severity: low
task: none
check: none
steps: Open two terminals, focus one, press Super+Shift+2.
expected: The bar shows that the view is still on tag 1 (now empty) and that tag 2 holds the moved window.
actual: The screen shows the other terminal full-size while tag "1" stays purple-highlighted and tag "2" only gets an underline. The active-tag state is ambiguous; it becomes clear only after clicking tag 2.
evidence: /tmp/persona.qSLl5B/shots/012.png, /tmp/persona.qSLl5B/shots/014.png
status: new

## Launcher stays open after Super+Space with no visible close cue
kind: ux
persona: beginner, affinity 1, mouse+hints
flavor: tiling
severity: low
task: none
check: none
steps: Open two or more terminals, press Super+Space, then click on a terminal to keep working.
expected: The list closes when you go back to work, or a visible Close/Esc hint is shown on it.
actual: The Apps list (Chat with a helper, Foot, LibreOffice...) stays drawn over the tiled windows. The only hint is the key list; nothing on the list says how to close it.
evidence: /tmp/persona.qSLl5B/shots/016.png
status: new

## Every new terminal shows a locale warning on its first line
kind: ux
persona: beginner, affinity 1, mouse+hints
flavor: tiling
severity: low
task: none
check: none
steps: Press Super+Return to open a terminal.
expected: A clean prompt, or a warning a beginner can act on.
actual: The first line reads "warning: 'C' is not a UTF-8 locale, using 'C.UTF-8' instead", which looks like an error to a new user with no hint of what to do.
evidence: /tmp/persona.qSLl5B/shots/008.png
status: new
