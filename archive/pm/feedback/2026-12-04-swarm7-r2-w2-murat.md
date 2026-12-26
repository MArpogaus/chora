## Start menu Calc never opens, stuck on "Starting libreoffice"
kind: issue
persona: Murat
flavor: xp
severity: high
task: none
check: none
steps: Clicked start, then LibreOffice Calc row. Waited about 4 s, then about 8 s more. Took looks in between.
expected: Calc window appears within a few seconds, or a clear error if it cannot start.
actual: Clippy bubble "Starting libreoffice / Please wait." stays on screen for the whole wait. No Calc window, no taskbar entry, no error.
evidence: /tmp/persona.1G16bn/shots/010.png
status: new

## Double-click on My Documents desktop icon does nothing
kind: issue
persona: Murat
flavor: xp
severity: medium
task: none
check: none
steps: Clicked the My Documents desktop icon twice in quick succession (two runs). Selected it and pressed Return.
expected: My Documents opens in a window, as a double-click on a desktop icon does in XP.
actual: Icon is highlighted but no window opens. Return does nothing either. Only the Start menu My Documents row produces a result, and that is the Clippy message below.
evidence: /tmp/persona.1G16bn/shots/003.png
status: new

## No file manager message is jargon and a dead end
kind: ux
persona: Murat
flavor: xp
severity: medium
task: none
check: none
steps: Start menu, then My Documents row.
expected: A folder window opens, or a plain sentence telling me what to do.
actual: Clippy bubble reads "No file manager is installed. Ask whoever looks after this computer to install one. To name one yourself: file_manager in chora-xp.yaml". Config file name and key mean nothing to a user, and there is no button to act on it.
evidence: /tmp/persona.1G16bn/shots/006.png
status: new

## Start menu Notepad opens a terminal window
kind: issue
persona: Murat
flavor: xp
severity: medium
task: none
check: none
steps: Start menu, then Notepad row. Looked at the window, then opened Terminal to compare.
expected: A plain text editor window, empty, titled Untitled - Notepad.
actual: Window titled "Untitled - Notepad" is a black terminal showing "warning: 'C' is not a UTF-8 locale, using 'C.UTF-8' instead" and a blinking cursor. Not something a user recognises as Notepad.
evidence: /tmp/persona.1G16bn/shots/007.png
status: new

## Notepad text repeats: "hello murat" appears twice
kind: issue
persona: Murat
flavor: xp
severity: medium
task: none
check: none
steps: Maximised Notepad window, typed "hello murat", pressed Return.
expected: One line "hello murat" under the warning line.
actual: Two identical lines "hello murat" appear, each followed by the cursor line. Only one typing action was sent.
evidence: /tmp/persona.1G16bn/shots/022.png
status: new

## Double-click on Notepad title bar raises the window but does not maximise
kind: issue
persona: Murat
flavor: xp
severity: medium
task: none
check: none
steps: Double-clicked the Notepad title bar (two clicks in quick succession) at a point on the title text.
expected: Window maximises, as XP does on title double-click.
actual: Window stays the same size; it only came to the front. The maximise button on the title bar does work.
evidence: /tmp/persona.1G16bn/shots/020.png
status: new

## Double-click on maximised title bar does not restore
kind: issue
persona: Murat
flavor: xp
severity: low
task: none
check: none
steps: With Notepad maximised, double-clicked its title bar. Then clicked the restore button.
expected: Double-click on the title restores the window to its previous size.
actual: Double-click did nothing; window stayed full screen. The restore button on the title bar works.
evidence: /tmp/persona.1G16bn/shots/023.png
status: new

## Tray volume popup hidden under the Clippy chat bubble
kind: issue
persona: Murat
flavor: xp
severity: medium
task: none
check: none
steps: Clicked the paperclip tray icon (chat bubble opened), then clicked the volume tray icon while the bubble was still open.
expected: Volume popup fully visible, or the chat bubble closes when another tray popup opens.
actual: The volume popup opens behind the chat bubble. The top of the popup (its first rows) is covered, so only 75%, 50%, 25%, Mute and the slider can be seen. The two popups overlap with no clear order.
evidence: /tmp/persona.1G16bn/shots/024.png
status: new

## Terminal text runs into the window edge with no padding
kind: ux
persona: Murat
flavor: xp
severity: low
task: none
check: none
steps: Maximised the Notepad window.
expected: Text sits a few pixels in from the left edge of the window, as in other XP windows.
actual: First characters ("warning:") touch the left edge at x=0, and the first column is flush against the title bar. Looks cut off.
evidence: /tmp/persona.1G16bn/shots/021.png
status: new
