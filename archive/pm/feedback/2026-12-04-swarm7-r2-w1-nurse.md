## Programs button on the agenda page does not respond to a click
kind: issue
persona: nurse
flavor: mc
severity: medium
task: none
check: none
steps: click the "Programs" label in the KEYS panel (bottom right of the agenda page), twice, at slightly different spots; then press Super_L alone and Space
expected: clicking Programs opens the program list or launcher, the way the label reads
actual: nothing happens after either click; Super alone and Space also show nothing. No visible change at all.
evidence: /tmp/persona.MXINKd/shots/002.png, /tmp/persona.MXINKd/shots/005.png, /tmp/persona.MXINKd/shots/003.png, /tmp/persona.MXINKd/shots/004.png
status: new

## Buttons and list entries that look clickable do nothing on click
kind: issue
persona: nurse
flavor: mc
severity: medium
task: none
check: none
steps: click "Mute" (top right); click "Volume 50%" and "Screenshot" in the KEYS panel; click "-> 2 The Morning" footer at bottom right; open the Overview page (keys) and click "5 | Terminal" in its list; drag the chat block onto the agenda text
expected: each control reacts (Mute changes state, Volume moves, the footer arrow turns the page, the list entry opens the page), or at least looks inert if it is not a control
actual: no reaction to any of these clicks or drags. Only the keyboard (arrow keys, Return) moves between pages. A one-handed user who taps the labels gets no response.
evidence: /tmp/persona.MXINKd/shots/007.png, /tmp/persona.MXINKd/shots/006.png, /tmp/persona.MXINKd/shots/011.png, /tmp/persona.MXINKd/shots/018.png, /tmp/persona.MXINKd/shots/016.png
status: new

## No on-screen way to change the volume
kind: ux
persona: nurse
flavor: mc
severity: medium
task: none
check: none
steps: looked at the agenda page for a volume control; clicked "Volume 50%" (no effect); pressed the XF86AudioRaiseVolume media key
expected: a visible slider, + and - buttons, or a clear instruction for changing the volume on screen
actual: the only volume control is the text "Volume 50%" in the KEYS list, which does nothing when tapped. Only the hardware volume key changed it (50% to 55%). A user without that key has no visible way to change the volume.
evidence: /tmp/persona.MXINKd/shots/006.png, /tmp/persona.MXINKd/shots/013.png
status: new

## Screenshot gives no feedback
kind: ux
persona: nurse
flavor: mc
severity: medium
task: none
check: none
steps: clicked "Screenshot" in the KEYS panel; then pressed the Print key
expected: a brief flash, a toast, or a line of text such as "Saved" so the user knows a screenshot was taken and where it went
actual: the screen does not change in any visible way after either action, so the user cannot tell whether it worked or where the file is
evidence: /tmp/persona.MXINKd/shots/008.png, /tmp/persona.MXINKd/shots/014.png
status: new

## Starting a program needs a chord; no single-key or visible path
kind: ux
persona: nurse
flavor: mc
severity: medium
task: none
check: none
steps: read the KEYS panel ("Super+Space  Start a program or run a command"); pressed Super_L alone twice; pressed Space; pressed Tab
expected: a one-key or one-tap way to start a program, since the chord cannot be pressed one-handed; or Super alone opening the launcher
actual: the only listed route is the Super+Space chord; Super alone, Space and Tab show nothing, and Tab shows no focus mark anywhere. The fastest working route I found was arrow keys to the Overview page, then to the Terminal page, then Return.
evidence: /tmp/persona.MXINKd/shots/003.png, /tmp/persona.MXINKd/shots/004.png, /tmp/persona.MXINKd/shots/010.png, /tmp/persona.MXINKd/shots/019.png
status: new

## "Listening" indicator is not explained
kind: ux
persona: nurse
flavor: mc
severity: low
task: none
check: none
steps: looked at the top right of the agenda page after the first screenshot
expected: a short label saying what is listening and how to stop it (for example "Listening for Atlas")
actual: a red dot next to the word "Listening" with the "Mute" word on the left. It is unclear whether the microphone is on, what it hears, or what Mute does. A user glancing from 2 m cannot tell.
evidence: /tmp/persona.MXINKd/shots/001.png
status: new

## Terminal opens with a locale warning in jargon
kind: ux
persona: nurse
flavor: mc
severity: low
task: none
check: none
steps: went to the Terminal page (Left then Return); typed "date" and Return
expected: a clean prompt with no warnings, or a plain-language message if something is wrong
actual: the first line reads "warning: 'C' is not a UTF-8 locale, using 'C.UTF-8' instead". It is technical noise that a non-technical user cannot act on, and it sits above the prompt as if something broke.
evidence: /tmp/persona.MXINKd/shots/019.png, /tmp/persona.MXINKd/shots/020.png
status: new

## Shortcut label in KEYS panel renders oddly on the Terminal page
kind: issue
persona: nurse
flavor: mc
severity: low
task: none
check: none
steps: compared the KEYS panel on the agenda page with the one on the Terminal page after pressing Left then Return
expected: the same label for page turning on every page, e.g. "Super+ Turn the page" or "Turn the page" with arrows
actual: on the agenda page it reads "<- ->  Turn the page"; on the Terminal page the first label reads "Super+<- ->" and the plus and arrows crowd together so it looks like "Super++<-" at 2 m. The text layout of the panel changes when the page changes, and the line jumps.
evidence: /tmp/persona.MXINKd/shots/001.png, /tmp/persona.MXINKd/shots/019.png
status: new
