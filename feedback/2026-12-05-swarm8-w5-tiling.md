## Calendar popover ignores Escape
kind: issue
persona: Sven, keyboard
flavor: tiling
severity: high
beat: 4
steps: Click the clock (opens calendar). Press Escape. Look.
expected / actual: Expected the calendar to close on Escape, as the Keys list and Looks overlay do. Actual: calendar stays drawn over the top bar and the terminal after Escape.
evidence: /tmp/persona.RUEs2w/shots/014.png, action 30 (Escape) and 31 (look). Compare 017.png (action 36-37), where Escape does close Looks.
status: new

## Calendar stays stuck open; clock click does not reliably close it
kind: issue
persona: Sven, keyboard
flavor: tiling
severity: high
beat: free
steps: Click clock (calendar opens), type "ls", click clock again, Super+Return, Escape, Super+F (fullscreen), Super+Ctrl+Space (float), Super+2, Super+1, Super+Shift+3, Super+3. Calendar is still drawn throughout. Click inside the calendar, then Super+1: it finally disappears.
expected / actual: Expected one clock click or Escape to close the calendar and stay closed. Actual: it stays on screen across keys, tag switches, and layout changes, and reappears after fullscreen is toggled off and floating is toggled on. It is only dismissed by clicking inside it. Only one earlier clock click closed it.
evidence: /tmp/persona.RUEs2w/shots/020.png (action 44, after clock click and Super+Return); 021.png (action 46, after Escape); 023.png (action 52, calendar drawn over a floating window after fullscreen was toggled off); 024.png (action 57, calendar drawn on tag 3); 027.png (action 64, gone after clicking inside it).
status: new

## Keys typed while the calendar is open leak into the terminal and a character is lost
kind: issue
persona: Sven, keyboard
flavor: tiling
severity: medium
beat: free
steps: With the calendar open (action 38), type "ls" (action 39).
expected / actual: Expected either the keys to go nowhere while an overlay is open, or all of them to reach the terminal. Actual: the "l" was dropped and only "s" reached the terminal, which now reads "echo SVEN1 ;s".
evidence: /tmp/persona.RUEs2w/shots/018.png, action 40.
status: new

## Terminal text size and padding differ between tiled windows and text hugs the border
kind: ux
persona: Sven, keyboard
flavor: tiling
severity: medium
beat: free
steps: Goal 2. Open a second terminal (Super+Return) and change layout with Super+Shift+Space twice. Then Super+L.
expected / actual: Expected both terminals to render at the same font size with the same inner padding, and text to re-flow when the window is resized. Actual: the older terminal keeps a smaller font and its text starts flush against the window border, while the newer one has a larger font and about 16px padding. The lower window in Tile bottom is also still tiny after Super+L.
evidence: /tmp/persona.RUEs2w/shots/007.png (action 16, the two terminals side by side, font sizes differ); 008.png (action 18); 010.png (action 22, lower window text tiny and flush left/top); 005.png (action 11, single terminal text at x=14 against the border).
status: new

## Six tiled windows: text wraps badly and is clipped at the right edge
kind: issue
persona: Sven, keyboard
flavor: tiling
severity: medium
beat: free
steps: Open five more terminals with Super+Return (six windows on tag 1, layout Tile bottom), then look.
expected / actual: Expected the narrow tiles to keep text readable and clipped at the window edge, or re-flow cleanly. Actual: the four narrow bottom tiles break words mid-word ("UTF / -8", "'C.UTF-8' / ' instead") and the rightmost tile is much narrower with tiny text clipped at its right edge ("usi", "echo SVEN1 ;s" cut). All six windows stay on screen with borders.
evidence: /tmp/persona.RUEs2w/shots/028.png, action 70 (look after the five Super+Return presses at actions 65-69). Super+H followed at action 71; no screenshot taken after it.
status: new

## Unfocused window border is nearly invisible
kind: ux
persona: Sven, keyboard
flavor: tiling
severity: low
beat: free
steps: Goal 2: two terminals open, Super+Shift+Space, then Super+L with the lower window unfocused.
expected / actual: Expected every window to show a visible border, as the goal requires. Actual: the unfocused window has an almost invisible dark-grey edge, and the focused window has the only visible accent border.
evidence: /tmp/persona.RUEs2w/shots/010.png, action 22 (lower window edges).
status: new

## Listening pill covers the bottom-right corner of the tiled window
kind: ux
persona: Sven, keyboard
flavor: tiling
severity: low
beat: free
steps: Goal 2: two terminals in Tile bottom (action 20).
expected / actual: Expected the status pill to stay out of window content. Actual: the "Listening" pill sits on top of the bottom-right corner of the lower window and its text, with no clear background separation.
evidence: /tmp/persona.RUEs2w/shots/009.png, action 20.
status: new
