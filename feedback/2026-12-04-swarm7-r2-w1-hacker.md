## Top bar clicks land on the wrong targets
kind: issue
persona: hacker
flavor: chora-tiling
severity: high
task: none
check: none
steps: click "Looks" at (117,24); then click tag "1" at (173,24) with the tag bar visible
expected: "Looks" opens the looks menu; tag "1" shows tag 1
actual: clicking "Looks" switched to workspace 2 (empty, windows hidden); clicking the tag "1" button then switched to workspace 5. The pointer hit different targets than the ones drawn under it.
evidence: /tmp/persona.tnPWSD/shots/010.png (after Looks click, tag 2 active), /tmp/persona.tnPWSD/shots/011.png (after tag 1 click, tag 5 active)
status: new

## Apps menu entry "Foot" does nothing when clicked
kind: issue
persona: hacker
flavor: chora-tiling
severity: medium
task: none
check: none
steps: click "Apps" at (56,24); click "Foot" in the list at (419,331); wait 3 s and look. Repeated later: Apps, typing "foot", Return opened a terminal immediately.
expected: a terminal window opens after clicking the Foot entry
actual: nothing opens, no feedback; the menu just closes. Keyboard route works.
evidence: /tmp/persona.tnPWSD/shots/003.png and /tmp/persona.tnPWSD/shots/004.png (still empty desktop)
status: new

## "Keys" button in the top bar does nothing when clicked
kind: issue
persona: hacker
flavor: chora-tiling
severity: medium
task: none
check: none
steps: click "Keys" at (1198,24) twice, waiting 1 s and then 2 s before looking
expected: the key list opens, as the button label suggests
actual: no change at all. The list only appeared with Super+/ (shown as "Super+F1 / Super+/ All keys" inside the list).
evidence: /tmp/persona.tnPWSD/shots/009.png (no panel after the second click); /tmp/persona.tnPWSD/shots/013.png (list shown after Super+/)
status: new

## Repeated Super+L squeezes the side column to a sliver with no floor
kind: issue
persona: hacker
flavor: chora-tiling
severity: medium
task: none
check: none
steps: two terminals tiled side by side; key super+l pressed 8 times in quick succession; look
expected: the main pane widens, the side pane keeps a usable minimum width or stops widening
actual: the side terminal shrinks to about 70 px, text wraps one or two characters per line and is unreadable. Nothing stops the widening.
evidence: /tmp/persona.tnPWSD/shots/018.png
status: new

## A line of terminal output disappears after a tile is closed
kind: issue
persona: hacker
flavor: chora-tiling
severity: medium
task: none
check: none
steps: side-by-side terminals with "ls -la | head -5" in the right one; super+l x8, then super+shift+c to close the left window; look
expected: the remaining terminal keeps all its output lines (the .cz.toml row was visible before)
actual: after the reflow the ".cz.toml" row is gone; only total, ., .., .config and the prompt remain
evidence: /tmp/persona.tnPWSD/shots/012.png (row present, before), /tmp/persona.tnPWSD/shots/019.png (row missing, after)
status: new

## Super+Shift+Esc (lock) shows no lock panel
kind: issue
persona: hacker
flavor: chora-tiling
severity: medium
task: none
check: none
steps: key super+shift+Escape; wait 1 s; look
expected: the lock screen appears
actual: the screen stays the same, with no lock panel and no feedback. Checked at 1 s, well before the 8 s point of the known panel-vanishing issue.
evidence: /tmp/persona.tnPWSD/shots/020.png
status: new

## Config editor wraps long comment lines in the middle of words
kind: issue
persona: hacker
flavor: chora-tiling
severity: low
task: none
check: none
steps: super+s to open the settings file in the left pane; look
expected: comment lines wrap at word boundaries, or are not wrapped at all
actual: lines break mid-word, for example "the tiles a / nd", "T / he", "slides to i / ts", which makes the config hard to read
evidence: /tmp/persona.tnPWSD/shots/014.png
status: new

## Super+Ctrl+R (read the settings again) gives no feedback
kind: ux
persona: hacker
flavor: chora-tiling
severity: low
task: none
check: none
steps: super+s to open settings; super+ctrl+r; look
expected: some sign that the settings were reloaded (a toast, a short message, a change in the bar)
actual: the screen does not change at all, so I cannot tell whether the reload ran or failed
evidence: /tmp/persona.tnPWSD/shots/015.png (identical to the screen before the chord)
status: new

## Screenshot chord gives no feedback
kind: ux
persona: hacker
flavor: chora-tiling
severity: low
task: none
check: none
steps: super+shift+s; wait 2 s; look
expected: the area-selection mode starts (a crosshair, an overlay, a hint), or a confirmation after capture
actual: nothing visible happens. I could not tell whether it was armed, cancelled or saved; I did not try a drag to see what the mode needs.
evidence: /tmp/persona.tnPWSD/shots/016.png
status: new

## Moved window's tag is shown only by a faint underline
kind: ux
persona: hacker
flavor: chora-tiling
severity: low
task: none
check: none
steps: super+shift+3 with the settings editor focused; look
expected: a clear sign that the window went to tag 3 and how to get there
actual: the window disappears from view and the only change is a thin underline under the "3" in the top bar; a user would have to guess where the window went
evidence: /tmp/persona.tnPWSD/shots/017.png
status: new

## Key list is hard to find and only reachable by chord
kind: ux
persona: hacker
flavor: chora-tiling
severity: medium
task: none
check: none
steps: looked for help in the top bar and the Apps menu first; clicked Keys (dead, see above); then super+/
expected: a visible way to reach the key list and the settings from the bar
actual: the only working route to the key list is the chord Super+/ or Super+F1, which is not shown in the bar. The list text is very small and dense (two columns of about 40 items), so it is hard to scan.
evidence: /tmp/persona.tnPWSD/shots/013.png
status: new

## "Listening" pill at bottom right has no explanation
kind: ux
persona: hacker
flavor: chora-tiling
severity: low
task: none
check: none
steps: look at the desktop after every step; no click on the pill
expected: a short label or tooltip saying what is listening and how to stop it
actual: a purple dot with "Listening" sits at the bottom right the whole time, with no explanation of what it is or what it hears
evidence: /tmp/persona.tnPWSD/shots/001.png
status: new
