## Start > All Programs closes the whole Start menu
kind: issue
persona: pixel-watcher
flavor: xp
severity: high
task: none
check: none
steps: click Start (48,704); click All Programs text (80,630); menu closes, desktop shown. Repeated: reopened Start, clicked All Programs arrow (134,630); same result, menu closed, no Programs list appeared.
expected: Clicking All Programs opens the Programs submenu to the left-up of the row and keeps the Start menu open, as in XP.
actual: The Start menu closes on click. No submenu appears. Hover over the row does nothing visible on the left pane until clicked.
evidence: /tmp/persona.VqxYjg/shots/005.png
status: new

## Start menu left-pane hover highlight is grey, not XP blue
kind: issue
persona: pixel-watcher
flavor: xp
severity: medium
task: none
check: none
steps: click Start; move mouse onto Notepad row (62,526); look at full resolution. Then move onto Control Panel row in the right column (260,542).
expected: Hovered row in the left pane gets the same XP Luna blue (#316AC5-style) bar with white text as the right column highlight.
actual: Notepad row gets a flat grey-blue box with dark text. Control Panel in the right column gets the proper solid blue bar with white text. The two panes disagree on hover look.
evidence: /tmp/persona.VqxYjg/shots/010.png
status: new

## My Computer and My Documents icons fail with "Cannot open thunar"
kind: issue
persona: pixel-watcher
flavor: xp
severity: high
task: none
check: none
steps: double-click My Computer icon (48,112); balloon appears. Double-clicked My Documents icon (47,28); same balloon again.
expected: My Computer and My Documents open a window (folder view) as on XP.
actual: Both show a balloon "Cannot open thunar - The program is not installed." No window opens. The balloon names an internal file manager the user has never heard of, which is jargon for a user.
evidence: /tmp/persona.VqxYjg/shots/012.png
status: new

## Start > Notepad opens a black terminal window titled "Untitled - Notepad"
kind: issue
persona: pixel-watcher
flavor: xp
severity: high
task: none
check: none
steps: click Start (48,704); click Notepad row (62,526). Window opens.
expected: A white Notepad-style text editor window, titled Untitled - Notepad, ready for typing.
actual: A dark terminal window opens, titled "Untitled - Notepad", with a shell line "warning: 'C' is not a UTF-8 locale, using 'C.UTF-8' instead" in yellow and a block cursor. The title and icon say Notepad, the content is a shell. Looks like a mismatch between the entry and the program.
evidence: /tmp/persona.VqxYjg/shots/014.png
status: new

## Maximised window text sits flush against the screen edge
kind: issue
persona: pixel-watcher
flavor: xp
severity: low
task: none
check: none
steps: with the Untitled - Notepad window open, click its maximise button (782,36).
expected: Text inside the client area keeps a small inner margin from the window edge, as XP windows do.
actual: The first line "warning: ..." and the cursor start at x=0, touching the left window edge. Restore button (1242,12) works correctly.
evidence: /tmp/persona.VqxYjg/shots/015.png
status: new

## Desktop right-click menu is bare: no New submenu, no icons, no Undo
kind: feature
persona: pixel-watcher
flavor: xp
severity: low
task: none
check: none
steps: right-click empty desktop at (1000,200).
expected: XP desktop menu with Arrange Icons By, Refresh, Paste, Paste Shortcut, Undo, New submenu, Properties, with small icons in a left gutter.
actual: Menu shows only Arrange Icons By, Refresh, Paste (greyed), Paste Shortcut (greyed), Properties. No New submenu, no icons, no Undo. A user cannot create a folder from the desktop.
evidence: /tmp/persona.VqxYjg/shots/018.png
status: new

## Volume tray popup is a generic flat menu, not the XP volume slider
kind: feature
persona: pixel-watcher
flavor: xp
severity: low
task: none
check: none
steps: click the speaker icon in the tray (1195,706).
expected: XP-style vertical volume slider popup above the tray icon, with Mute checkbox and balance option.
actual: A white flat menu with 100% / 75% / 50% (checked) / 25% presets, a Mute item and a small horizontal slider labelled Volume. Looks like a different app from the XP look.
evidence: /tmp/persona.VqxYjg/shots/020.png
status: new
