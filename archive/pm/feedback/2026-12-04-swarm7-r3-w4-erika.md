## LibreOffice from Start menu fails with "The program ended without a window"
kind: issue
persona: Erika, 74, tech affinity 0, mouse only
flavor: xp
severity: high
task: T1
check: none
steps: Clicked start, clicked LibreOffice in the Start menu (left column). Waited about 25 s total, then looked again.
expected: A LibreOffice window opens (word processor) after "Starting libreoffice".
actual: Balloon "Starting libreoffice / Please wait." then, after about 20 s, balloon "Cannot open libreoffice / The program ended without a window." No window appeared. Note this is the LibreOffice entry, not Calc, so it is wider than the known Calc item.
evidence: /tmp/persona.cqHBTW/shots/003.png, /tmp/persona.cqHBTW/shots/004.png, /tmp/persona.cqHBTW/shots/005.png; actions in /tmp/persona-round/keep/erika4/actions.jsonl
status: new

## Start > Screenshot runs but gives no window, only a balloon
kind: ux
persona: Erika, 74, tech affinity 0, mouse only
flavor: xp
severity: medium
task: T1
check: none
steps: Clicked start, then Screenshot (bottom of the right column). Looked after 3 s.
expected: A program starts that I can see and use (for example a window with a preview or a Save dialog), so I know it worked.
actual: No window opened. Only a balloon "Screenshot saved /tmp/persona.cqHBTW/pictures/Screenshots/2026-12-04_17-02-36.png". I cannot tell what was taken or where to find it. The round check counted T1 as FAIL: no new focused window of xp. I count this as the closest I got to starting a program, not a success.
evidence: /tmp/persona.cqHBTW/shots/007.png; actions in /tmp/persona-round/keep/erika4/actions.jsonl
status: new

## Speaker tray click takes about 3 s to show the volume popup
kind: ux
persona: Erika, 74, tech affinity 0, mouse only
flavor: xp
severity: low
task: T4:volume
check: none
steps: Clicked the speaker icon in the tray. Looked right after; then looked again after 3 s.
expected: The volume control opens at once when I click the speaker.
actual: First look showed no popup. Second look, about 3 s later, showed the volume popup (100/75/50 checked/25, Mute, Volume slider). It felt as if nothing had happened; I might have clicked again.
evidence: /tmp/persona.cqHBTW/shots/009.png (no popup), /tmp/persona.cqHBTW/shots/010.png (popup); actions in /tmp/persona-round/keep/erika4/actions.jsonl
status: new

## Dragging the volume slider closes the whole popup
kind: ux
persona: Erika, 74, tech affinity 0, mouse only
flavor: xp
severity: medium
task: T4:volume
check: none
steps: Opened the speaker popup, dragged the Volume slider thumb from about 1132 to 1160 (right). Looked. Reopened the speaker popup and looked again.
expected: The popup stays open while I move the slider, so I can see the level change and then close it myself.
actual: The popup disappeared as soon as the drag ended. The reopened slider sits near the right end, so the volume did change, but I could not watch it. Also after the change the "50%" check mark is gone and no preset is marked.
evidence: /tmp/persona.cqHBTW/shots/010.png (before), /tmp/persona.cqHBTW/shots/011.png (popup gone after drag), /tmp/persona.cqHBTW/shots/012.png (reopened, slider right, no check mark); actions in /tmp/persona-round/keep/erika4/actions.jsonl
status: new

## Right-click on empty desktop does nothing
kind: ux
persona: Erika, 74, tech affinity 0, mouse only
flavor: xp
severity: low
task: none
check: none
steps: Right-clicked an empty spot in the middle of the desktop and looked.
expected: A context menu (for example Arrange Icons, Refresh, Properties) appears.
actual: Nothing appeared. The pointer sat on the grass. Right-clicking the Recycle Bin icon does show a menu (Open, Empty Recycle Bin greyed, Create Shortcut greyed), so the desktop is the only place I tried that gave no menu.
evidence: /tmp/persona.cqHBTW/shots/014.png; right-click on Recycle Bin at /tmp/persona.cqHBTW/shots/017.png; actions in /tmp/persona-round/keep/erika4/actions.jsonl
status: new

## Right-click on empty taskbar does nothing
kind: ux
persona: Erika, 74, tech affinity 0, mouse only
flavor: xp
severity: low
task: none
check: none
steps: Right-clicked an empty part of the taskbar between the start button and the workspace buttons. Looked.
expected: A taskbar menu (for example Task Manager, Show Desktop, Properties) appears.
actual: No menu appeared, and nothing else changed.
evidence: /tmp/persona.cqHBTW/shots/021.png; actions in /tmp/persona-round/keep/erika4/actions.jsonl
status: new

## Double-click on workspace button 2 did nothing; single click worked
kind: ux
persona: Erika, 74, tech affinity 0, mouse only
flavor: xp
severity: low
task: none
check: none
steps: Double-clicked workspace button "2" in the taskbar, then looked. Then single-clicked the same button and looked.
expected: Either a double-click or a single click switches to workspace 2, and it does so the same way each time.
actual: After the double-click, workspace 1 stayed highlighted. After one single click, workspace 2 was highlighted. I was left unsure which click counts.
evidence: /tmp/persona.cqHBTW/shots/019.png (no switch), /tmp/persona.cqHBTW/shots/020.png (switched); actions in /tmp/persona-round/keep/erika4/actions.jsonl
status: new

## Switching back to workspace 1 took several seconds to show
kind: ux
persona: Erika, 74, tech affinity 0, mouse only
flavor: xp
severity: medium
task: none
check: none
steps: Clicked workspace button "1" to go back from workspace 2. Looked. Waited about 4 s and looked again.
expected: The workspace changes at once when I click its button.
actual: The first look still showed workspace 2 highlighted and the old desktop. After about 4 s the workspace 1 button was highlighted. The lag made me think the click had failed, and I was about to click again.
evidence: /tmp/persona.cqHBTW/shots/023.png (still on 2), /tmp/persona.cqHBTW/shots/024.png (on 1); actions in /tmp/persona-round/keep/erika4/actions.jsonl
status: new

## Dragging an icon onto the taskbar drops it in the middle of the desktop
kind: ux
persona: Erika, 74, tech affinity 0, mouse only
flavor: xp
severity: low
task: none
check: none
steps: Dragged the Recycle Bin icon from the right edge of the desktop to the taskbar at the bottom middle, then looked.
expected: Either the icon stays where it was, or it lands where the pointer let go, or I am told icons cannot go on the taskbar.
actual: The icon ended up about 400 px left and 150 px up from the right edge, in the middle of the grass, not on the taskbar. It gave no sign of why it moved. It stayed there after switching workspace 1 back and forth.
evidence: /tmp/persona.cqHBTW/shots/022.png, /tmp/persona.cqHBTW/shots/023.png, /tmp/persona.cqHBTW/shots/024.png; actions in /tmp/persona-round/keep/erika4/actions.jsonl
status: new

## Error balloon stays up after clicking elsewhere on the desktop
kind: ux
persona: Erika, 74, tech affinity 0, mouse only
flavor: xp
severity: low
task: none
check: none
steps: After the "Cannot open thunar" balloon appeared, clicked an empty spot on the desktop and looked.
expected: The balloon goes away when I click elsewhere, as Clippy's balloon says it does.
actual: The balloon was still there after the click. It went away only later, when I switched workspace. Clippy's own balloon does close on a click elsewhere.
evidence: /tmp/persona.cqHBTW/shots/018.png (balloon still up), /tmp/persona.cqHBTW/shots/019.png (gone after workspace click); actions in /tmp/persona-round/keep/erika4/actions.jsonl
status: new

## Tray clock white on blue is low contrast
kind: ux
persona: Erika, 74, tech affinity 0, mouse only
flavor: xp
severity: low
task: none
check: none
steps: Looked at the tray clock and at the Start menu header during goal 1 and goal 2.
expected: Clock text is easy to read at a glance.
actual: The white clock text on the lighter blue tray is small and looks faint to me. The round check's contrast rule reports it at 3.27:1 (guide wants 4.5:1). The "User" header in the Start menu is also flagged at 4.32:1. I only judged it by eye, so treat the numbers as the checker's, not mine.
evidence: /tmp/persona.cqHBTW/shots/001.png, /tmp/persona.cqHBTW/shots/002.png; breaches in /tmp/persona-round/keep/erika4/breaches.jsonl
status: new
