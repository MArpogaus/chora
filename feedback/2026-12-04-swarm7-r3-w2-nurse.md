## Launching LibreOffice Writer from the launcher did nothing
kind: issue
persona: nurse, tech affinity 2, input: few big inputs (keys and clicks)
flavor: mc
severity: high
task: T1
check: none
steps: Clicked "Programs" at bottom of right column (no launcher appeared; a focus tick moved). Pressed Super+Space, launcher opened. Typed "writer", list filtered to "LibreOffice Writer". Pressed Return. Waited about 11 seconds total.
expected: LibreOffice Writer window opens on the agenda area.
actual: Launcher closed and no new window appeared. Check reports "task T1 FAIL: no new focused window of mc; new: []".
evidence: /tmp/persona.gd7BHR/shots/004.png (launcher filtered), /tmp/persona.gd7BHR/shots/006.png and /tmp/persona.gd7BHR/shots/007.png (no window after Return). Action log: /tmp/persona-round/keep/nurse/actions.jsonl
status: new

## Clicking Programs gave no visible response
kind: ux
persona: nurse, tech affinity 2, input: few big inputs (keys and clicks)
flavor: mc
severity: medium
task: T1
check: none
steps: Clicked the "Programs" label in the bottom-right of the right column.
expected: Launcher or a program list opens, as the label promises.
actual: Nothing opened. Only a small yellow focus tick appeared beside the label. Super+Space did open the launcher, so the label is a dead click.
evidence: /tmp/persona.gd7BHR/shots/002.png
status: new

## Launcher typing lagged behind keystrokes
kind: ux
persona: nurse, tech affinity 2, input: few big inputs (keys and clicks)
flavor: mc
severity: low
task: T1
check: none
steps: Super+Space, then typed "writer" in one action.
expected: Search box and list update as the text is typed.
actual: First capture showed only "> w" with a list of unrelated items. About a second later the box read "> writer" with the filtered list. Slow to update.
evidence: /tmp/persona.gd7BHR/shots/004.png, then /tmp/persona.gd7BHR/shots/005.png
status: new

## Lock screen shows a blank navy page with no sign it is locked
kind: ux
persona: nurse, tech affinity 2, input: few big inputs (keys and clicks)
flavor: mc
severity: high
task: T4:lock
check: none
steps: Clicked "Lock" in the bottom-right of the right column. Waited about 2 seconds. Looked again after about 3 more seconds.
expected: A clear locked state: a lock message and a way to unlock or a password prompt.
actual: The screen became a flat dark-blue panel labelled "7 CHORA-PROBE" with the clock and "atlas" in the header. There was no lock message and no unlock prompt. A nurse would not know the screen is locked or how to get back in. Check reported T4:lock pass, but the screen gave no visible sign of a lock.
evidence: /tmp/persona.gd7BHR/shots/009.png and /tmp/persona.gd7BHR/shots/010.png
status: new

## Arrow keys and Enter get through the lock and move the desk
kind: issue
persona: nurse, tech affinity 2, input: few big inputs (keys and clicks)
flavor: mc
severity: high
task: T4:lock
check: none
steps: Pressed Super+Shift+Escape (lock), looked, then pressed Escape, looked, then pressed Right, Return and Super+Return while the blue screen was showing.
expected: Keys do nothing while locked, or they are asked for a password.
actual: After Right, the blue screen was replaced by the Terminal page (page 5 of the desk), with the cursor ready in a shell. So the page turned behind the lock and the Terminal was reachable without unlocking. Earlier, a single Escape on the first lock returned to the Agenda page, but a later Escape on the second lock did nothing. I cannot tell whether the blue screen is a true lock layer or a probe page, so treat this as seen, not confirmed.
evidence: /tmp/persona.gd7BHR/shots/021.png, /tmp/persona.gd7BHR/shots/022.png (Escape did nothing), /tmp/persona.gd7BHR/shots/023.png (Terminal after Right), /tmp/persona.gd7BHR/shots/011.png (Agenda after first Escape)
status: new

## Mission Control bottom row is cut off at the divider
kind: issue
persona: nurse, tech affinity 2, input: few big inputs (keys and clicks)
flavor: mc
severity: medium
task: none
check: none
steps: Turned the page with Left arrow from the Terminal to Mission Control (page 4). Waited about 2 seconds.
expected: All headings in the lower row are fully visible.
actual: The lower row headings ("Omits", "Host", "Read from") are clipped across their top halves by the horizontal divider line. The text looks cut and was still in the same clipped state after waiting.
evidence: /tmp/persona.gd7BHR/shots/017.png and /tmp/persona.gd7BHR/shots/018.png (same clipped state after 2 seconds)
status: new

## Mission Control labels are jargon for a nurse
kind: ux
persona: nurse, tech affinity 2, input: few big inputs (keys and clicks)
flavor: mc
severity: low
task: none
check: none
steps: Looked at Mission Control page after turning to it.
expected: Plain labels a non-technical person can read.
actual: Column headings "Load", "Busy", "Journal, errors today", and bottom-row sources such as "/proc/stat, /proc/meminfo" and "systemctl --failed" are shown with no explanation. The page reads as a technical dump to this persona. Every column also says "No data yet."
evidence: /tmp/persona.gd7BHR/shots/017.png
status: new

## Right-click on the page gives no feedback
kind: ux
persona: nurse, tech affinity 2, input: few big inputs (keys and clicks)
flavor: mc
severity: low
task: none
check: none
steps: Right-clicked on the "Load" column area of Mission Control.
expected: Some response, such as a menu or a hint, or at least no change expected.
actual: Nothing changed on screen. Low concern, since this persona rarely right-clicks, but it is a dead input.
evidence: /tmp/persona.gd7BHR/shots/019.png
status: new

## Keys panel shows a garbled label for Turn the page
kind: issue
persona: nurse, tech affinity 2, input: few big inputs (keys and clicks)
flavor: mc
severity: low
task: none
check: none
steps: Looked at the KEYS panel on the right column during several captures.
expected: "← →" beside "Turn the page".
actual: The label reads "Super++ →" in the lower-right KEYS panel, and at the top of the All keys overlay it reads "Super+← →". The arrow glyphs look corrupted.
evidence: /tmp/persona.gd7BHR/shots/020.png (All keys overlay), /tmp/persona.gd7BHR/shots/022.png (KEYS panel)
status: new

## Terminal page shows a shell locale warning
kind: ux
persona: nurse, tech affinity 2, input: few big inputs (keys and clicks)
flavor: mc
severity: low
task: none
check: none
steps: Turned the page to Terminal (page 5).
expected: A clean terminal prompt, or a message a non-technical user can act on or ignore.
actual: A shell line "warning: 'C' is not a UTF-8 locale, using 'C.UTF-8' instead" is shown above the prompt. It looks like an error to a nurse.
evidence: /tmp/persona.gd7BHR/shots/016.png
status: new

## All keys overlay is a long list
kind: ux
persona: nurse, tech affinity 2, input: few big inputs (keys and clicks)
flavor: mc
severity: low
task: none
check: none
steps: Pressed Super+F1 to show All keys.
expected: A short hint a nurse can scan.
actual: The overlay lists about 20 shortcuts with terse names such as "Super+drag" and "Super+Alt+1-4", filling the right column. It is dense for this persona, and the overlay is hard to dismiss with a single big key unless Escape works (it did here).
evidence: /tmp/persona.gd7BHR/shots/020.png
status: new

## Possible ghosting of the lower row during page turn
kind: issue
persona: nurse, tech affinity 2, input: few big inputs (keys and clicks)
flavor: mc
severity: low
task: none
check: none
steps: Pressed Right arrow from the Agenda through to The Morning page.
expected: Clean page with no leftover marks.
actual: One capture of The Morning page showed the lower row ("Nothing overnight.", "Nothing to read yet.") smeared and faded, as if still animating. Not seen after settling. Unsure whether this is a transition artifact.
evidence: /tmp/persona.gd7BHR/shots/015.png
status: new

## Super+N hide column leaves ghost text in the header during the change
kind: issue
persona: nurse, tech affinity 2, input: few big inputs (keys and clicks)
flavor: mc
severity: low
task: none
check: none
steps: Pressed Super+N on the Agenda page.
expected: Column hides with a clean header.
actual: The first capture during the change showed faint leftover header text (ghost of "1 AGENDA" and the date/clock) overlapping the header. After about 2 seconds it settled correctly with the content recentred.
evidence: /tmp/persona.gd7BHR/shots/012.png (ghosting), /tmp/persona.gd7BHR/shots/013.png (settled)
status: new
