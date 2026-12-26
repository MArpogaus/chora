## Notepad is a terminal window with a shell warning
kind: issue
persona: Erika, mouse
flavor: xp
severity: high
beat: 5
steps: Clicked Start (look 006), clicked Notepad (click 62,605), waited one look (007 showed no window), next look showed the window (008). Clicked in the text area and typed "Shopping: milk, eggs" (009).
expected / actual: Expected a plain Notepad text editor titled "Untitled - Notepad" with an empty page. Actual: the window has a terminal icon, black background, white monospace text, and the first line reads "warning: 'C' is not a UTF-8 locale, using 'C.UTF-8' instead" before my text.
evidence: /tmp/persona.7TPfs9/shots/008.png (action 16 look), /tmp/persona.7TPfs9/shots/009.png (action 19 look)
status: new

## Notepad closes with typed text and no save prompt
kind: issue
persona: Erika, mouse
flavor: xp
severity: high
beat: 5
steps: Typed "Shopping: milk, eggs" into the Notepad window, then clicked the window's red X (click 805,36), then looked.
expected / actual: Expected a "Do you want to save?" dialog, since the page has unsaved text. Actual: the window first turned into a flat blue frame with no content (look 010), then vanished on the next look (011). No dialog appeared and the text is gone with no way to keep it.
evidence: /tmp/persona.7TPfs9/shots/010.png (action 21 look), /tmp/persona.7TPfs9/shots/011.png (action 22 look)
status: new

## Calculator request to the helper got "Hello" and no calculator
kind: issue
persona: Erika, mouse
flavor: xp
severity: high
beat: 5
steps: Clicked the paperclip helper (click 1225,712), clicked its text box (click 977,612), typed "please open the calculator" (type), clicked Send (click 1137,611), then looked twice (014 showed "Working", 015 showed the reply).
expected / actual: Expected the helper to open a calculator, or to say it could not. Actual: the helper showed "Working" for one look, then replied "Hello" and stopped. No calculator window appeared on the desktop or the taskbar, and the reply does not mention the request.
evidence: /tmp/persona.7TPfs9/shots/014.png (action 28 look), /tmp/persona.7TPfs9/shots/015.png (action 30 look)
status: new

## Opening My Computer or My Documents shows an internal app name
kind: issue
persona: Erika, mouse
flavor: xp
severity: medium
beat: free
steps: Double-clicked My Computer (click 47,115 --double), then looked. Repeated with My Documents (click 33,25 --double).
expected / actual: Expected the folder window to open, or a plain message such as "Could not open this folder." Actual: a balloon near the helper reads "Cannot open thunar / The program is not installed." The app name "thunar" is an internal file-manager name that means nothing to a user, and no folder window opens.
evidence: /tmp/persona.7TPfs9/shots/016.png (free action 2 look), /tmp/persona.7TPfs9/shots/021.png (free look after My Documents double-click)
status: new

## Notepad window needs a second look before it appears
kind: ux
persona: Erika, mouse
flavor: xp
severity: low
beat: 5
steps: Clicked Notepad in the Start menu (click 62,605), then looked (007).
expected / actual: Expected the window, or at least a busy cursor or taskbar button, right after the click. Actual: the Start menu closed and the screen showed bare desktop with no feedback. The window and its taskbar button appeared only on the following look (008).
evidence: /tmp/persona.7TPfs9/shots/007.png (action 15 look)
status: new

## Helper bubble vanishes when dragged
kind: issue
persona: Erika, mouse
flavor: xp
severity: low
beat: free
steps: Dragged the helper chat bubble title area from 1000,453 to 1270,20 (drag), then looked (018). Clicked the paperclip again (click 1225,712) and looked (019).
expected / actual: Expected the chat bubble to move to the top-right corner. Actual: the bubble disappeared and the desktop was empty. Clicking the paperclip brought it back with the earlier conversation intact, so the state was kept, but the drag was not a move.
evidence: /tmp/persona.7TPfs9/shots/018.png (free action 8 look), /tmp/persona.7TPfs9/shots/019.png (free action 10 look)
status: new

## Dragging the paperclip helper does nothing
kind: feature
persona: Erika, mouse
flavor: xp
severity: low
beat: free
steps: Dragged the paperclip from 1225,712 to 1275,790 (drag), then looked (018).
expected / actual: Expected the paperclip to move, or the helper to stay put in a way that is clearly fixed. Actual: the paperclip stayed in its corner with no movement and no feedback. This may be intended, but nothing says so.
evidence: /tmp/persona.7TPfs9/shots/018.png (free action 8 look)
status: new

## Desktop icon drag to the screen edge is ignored
kind: issue
persona: Erika, mouse
flavor: xp
severity: low
beat: free
steps: Dragged My Computer from 47,115 to 700,400 (this worked, look 024). Later dragged it again from 688,380 to 1279,799 (drag) and looked (025).
expected / actual: Expected the icon to move to the bottom-right corner, or stop at the edge. Actual: the icon stayed at 688,380, still selected, with no movement. The earlier drag to the middle of the screen worked, so the drag is inconsistent.
evidence: /tmp/persona.7TPfs9/shots/025.png (free action 31 look)
status: new

## Right-click on Recycle Bin shows no menu
kind: ux
persona: Erika, mouse
flavor: xp
severity: low
beat: free
steps: With the taskbar menu open after right-clicking the clock, right-clicked the Recycle Bin (click 1232,580 --button right). Dismissed the taskbar menu, right-clicked the Recycle Bin again, then dragged My Computer and looked (024).
expected / actual: Expected a Recycle Bin context menu after the second right-click. Actual: no context menu appeared in the screenshot, and the first click was swallowed by the open taskbar menu with no visible result.
evidence: /tmp/persona.7TPfs9/shots/023.png (free look after the first right-click), /tmp/persona.7TPfs9/shots/024.png (free look after the second)
status: new

## Helper send needs the Send button, and the hint says Enter
kind: ux
persona: Erika, mouse
flavor: xp
severity: low
beat: 5
steps: Opened the helper (click 1225,712). Read the empty box, which says "Type a message, then Enter." (look 012). Clicked into the box and typed the request (click, type). Looked (013) and found a Send button that appeared only after typing.
expected / actual: Expected the placeholder to match the visible controls. Actual: the placeholder tells a mouse user to press Enter, but no send control is visible until text is typed, and a mouse user cannot press Enter under the mouse-only rule.
evidence: /tmp/persona.7TPfs9/shots/012.png (action 24 look), /tmp/persona.7TPfs9/shots/013.png (action 26 look)
status: new

## Pointer is a plain yellow square
kind: ux
persona: Erika, mouse
flavor: xp
severity: low
beat: free
steps: Moved the pointer across the desktop with several clicks (for example, after clicking Notepad at 62,605 and the close X at 805,36), then looked (007, 010, 012).
expected / actual: Expected a normal pointer arrow that shows where the pointer is. Actual: the pointer is a small yellow square. It is easy to mistake for a stray artifact, and after a window closes it can look like a leftover patch of color.
evidence: /tmp/persona.7TPfs9/shots/007.png (action 15 look), /tmp/persona.7TPfs9/shots/010.png (action 21 look)
status: new

Positive note (not an issue): the Start menu, virtual desktop switching, the tray volume menu and rapid Start button clicks all responded in the expected order during the free actions.
