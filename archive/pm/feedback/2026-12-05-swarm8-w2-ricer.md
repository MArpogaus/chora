## Super+Shift+Esc does not lock the screen
kind: issue
persona: Lena, keyboard
flavor: tiling
severity: high
beat: 4
steps: 39 key Super+Shift+Escape; 40 look. 41 key Super+Shift+Esc (the harness refused "Esc" as an unknown key, so only the first spelling was sent); 42 look. Power menu was not used for the lock.
expected / actual: expected the screen to lock (lock screen or toast). Actual: no lock, no toast, no visible change. The key list says "Super+Shift+Esc  Lock the screen", so the documented binding is silent.
evidence: /tmp/persona.z0RUB1/shots/022.png (action 40), /tmp/persona.z0RUB1/shots/023.png (action 42)
status: new

## Keys list does not close with Escape
kind: issue
persona: Lena, keyboard
flavor: tiling
severity: high
beat: 4
steps: 14 key Escape; 15 look; 16 look; 17 key Escape; 18 look. Closed only after 19 click on the "Keys" button in the top bar (1197,23), seen in 20.
expected / actual: the list header says "Esc closes it". Actual: two Escapes left it open over the terminal, with no focus change visible. A keyboard-only user is stuck until the mouse is used. Unclear whether Escape went to the terminal instead of the overlay.
evidence: /tmp/persona.z0RUB1/shots/008.png (action 15), /tmp/persona.z0RUB1/shots/010.png (action 18), /tmp/persona.z0RUB1/shots/011.png (action 20)
status: new

## Typed launcher text cut to its first letter
kind: issue
persona: Lena, keyboard
flavor: tiling
severity: medium
beat: 4
steps: 10 type "foot" into the open launcher; 11 look.
expected / actual: expected the search field to read "foot" and the list to filter on it. Actual: the field reads "Apps f", and the list is filtered on "f" alone (LibreOffice rows highlight the f). "oot" was lost or sent elsewhere.
evidence: /tmp/persona.z0RUB1/shots/006.png (action 11)
status: new

## Launcher and key list overlap, clipping the key list
kind: issue
persona: Lena, keyboard
flavor: tiling
severity: low
beat: 4
steps: 8 key Super+F1 while the Apps menu was already pending; 9 look.
expected / actual: expected one overlay at a time. Actual: the Apps panel is drawn over the key list, and the key list rows behind it are cut ("Alt+Tab / Super+J / Super+" and the Layouts column cut off).
evidence: /tmp/persona.z0RUB1/shots/006.png (action 11)
status: new

## Launches and clicks show up one or two looks late
kind: issue
persona: Lena, keyboard
flavor: tiling
severity: medium
beat: 4
steps: 6 key Super+space, nothing; 8 key Super+F1, Apps menu appears instead of key list; 12 key Return on the highlighted Foot entry, key list appears, no terminal; 14 Escape, then the terminal appears behind the list (15); 21 key Super+Return, no second terminal at 22, two terminals at 23; 43 click power icon (1247,23), nothing at 44, power menu at 45.
expected / actual: expected each key or click to produce its result on the next look, with feedback. Actual: results arrive one or two looks later and out of order, so screenshots show the state of an earlier action and it is hard to tell what worked.
evidence: /tmp/persona.z0RUB1/shots/004.png (action 7), /tmp/persona.z0RUB1/shots/005.png (action 9), /tmp/persona.z0RUB1/shots/007.png (action 13), /tmp/persona.z0RUB1/shots/012.png (action 22), /tmp/persona.z0RUB1/shots/024.png (action 44), /tmp/persona.z0RUB1/shots/025.png (action 45)
status: new

## Apps button click gives no feedback
kind: issue
persona: Lena, keyboard
flavor: tiling
severity: medium
beat: 4
steps: 4 click Apps (55,23); 5 look.
expected / actual: expected the app menu to open on click. Actual: nothing on screen. The pointer marker sits about 13px down and right of the click point, which made the miss look worse. The menu only appeared later (see the lag issue).
evidence: /tmp/persona.z0RUB1/shots/003.png (action 5)
status: new

## Volume key gives no feedback, then a toast contradicts the bar
kind: issue
persona: Lena, keyboard
flavor: tiling
severity: medium
beat: 4
steps: 35 key XF86AudioRaiseVolume; 36 look (bar reads Volume 50%, no toast). 37 key Super+plus; 38 look.
expected / actual: expected a volume toast or bar change right away. Actual: no toast and no change for the volume key. At 38 the toast says "Super+= does nothing here" while the bar moved from 50% to 55%, so the feedback is misleading about what the key did.
evidence: /tmp/persona.z0RUB1/shots/020.png (action 36), /tmp/persona.z0RUB1/shots/021.png (action 38)
status: new

## Key list shows volume as "Vol+ / Vol- / Mute" with no combo
kind: ux
persona: Lena, keyboard
flavor: tiling
severity: low
beat: 4
steps: 13 look on the key list (after Super+F1); read the System row.
expected / actual: expected a key combo or media key name a keyboard user can press. Actual: the row gives "Vol+ / Vol- / Mute" with no combo, and the names I tried (XF86AudioRaiseVolume, Super+plus) did not give a documented result. Finding the volume key by keys alone is guesswork.
evidence: /tmp/persona.z0RUB1/shots/007.png (action 13)
status: new

## Top bar layout label lags and flips between "Tile" and "Tile left"
kind: ux
persona: Lena, keyboard
flavor: tiling
severity: low
beat: 4
steps: 24 key Super+Shift+space; 25 look; then 26 to 33 tag moves with looks at 29, 31, 33.
expected / actual: expected the bar label to match the toast ("Tile left"). Actual: right after the toast the bar still reads "Tile" (25), and the label flips between "Tile" and "Tile left" on later looks (25, 27, 29, 31, 33, 34). The label is not reliable.
evidence: /tmp/persona.z0RUB1/shots/014.png (action 25), /tmp/persona.z0RUB1/shots/018.png (action 33), /tmp/persona.z0RUB1/shots/019.png (action 34)
status: new

## Window moved to tag 2 overflows the screen edge
kind: issue
persona: Lena, keyboard
flavor: tiling
severity: high
beat: 4
steps: 26 key Super+Shift+2 (window moved, tag 1 layout "Tile left"); 27 look; 28 key Super+2; 29 look.
expected / actual: expected the single window on tag 2 to fill the layout area. Actual: it starts about 165px in from the left edge, leaves a gap, and runs past the right screen edge, so its right border and close button are off screen.
evidence: /tmp/persona.z0RUB1/shots/016.png (action 29)
status: new

## Terminal text size drifts after moving between tags
kind: issue
persona: Lena, keyboard
flavor: tiling
severity: medium
beat: 4
steps: 24 to 25 layout switch with two terminals; 26 to 34 move one window to tag 2 and back to tag 1.
expected / actual: expected both terminals to render at the same font size. Actual: the window that was moved shows a smaller font and a hollow (unfocused) cursor next to the larger text of the other terminal (13, 14, 19). It stays small after it returns to tag 1 (19), though later six-window views render consistently (30).
evidence: /tmp/persona.z0RUB1/shots/013.png (action 23), /tmp/persona.z0RUB1/shots/014.png (action 25), /tmp/persona.z0RUB1/shots/019.png (action 34)
status: new

## Tag switch shows stale bar and mid-slide windows for a beat
kind: ux
persona: Lena, keyboard
flavor: tiling
severity: low
beat: 4
steps: 32 key Super+1; 33 look.
expected / actual: expected the bar highlight and window positions to update together. Actual: the bar still highlights tag 2 while tag 1 content is already on screen, and the left terminal is cut off at the screen edge mid-slide. It settles on the next look (34).
evidence: /tmp/persona.z0RUB1/shots/018.png (action 33), /tmp/persona.z0RUB1/shots/019.png (action 34)
status: new

## Launcher shows an empty box when nothing matches
kind: ux
persona: Lena, keyboard
flavor: tiling
severity: low
beat: free
steps: 56 key Super+space; 57 type xyzq; 58 look.
expected / actual: expected a "no matches" line or a hint. Actual: the panel stays a large empty box with only the typed text in the search field.
evidence: /tmp/persona.z0RUB1/shots/029.png (action 58)
status: new

## Terminal warning text breaks mid-word in small tiles
kind: ux
persona: Lena, keyboard
flavor: tiling
severity: low
beat: free
steps: 61 to 66 six Super+Return; 67 look; 68 key Super+Shift+space; 69 key Super+l; 70 look.
expected / actual: expected the warning line to wrap at word boundaries. Actual: in the Tile bottom layout the small tiles break it as "UTF / -8" and "' instead", and the "Listening" pill covers the corner of the bottom-right tile. The resize (Super+l) had no clear visible effect.
evidence: /tmp/persona.z0RUB1/shots/031.png (action 70)
status: new
