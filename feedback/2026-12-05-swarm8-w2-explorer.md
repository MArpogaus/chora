## Programs menu launches show no feedback and Writer/Foot appear late or never
kind: issue
persona: Ravi, mouse+keys
flavor: construct
severity: high
beat: 3
steps: 10-13 click Programs (first click only hovered, second opened menu), click LibreOffice Writer (613,466); 14-15 look; 16 click Writer again at its new top row (613,295) after the menu reordered; 17 look; 18 Programs click, 19 look, 20 click Foot (600,333); 21 look. Later look (after step-out, action ~34) showed a Foot window on the left.
expected / actual: expected a clicked program to open in front of me, with some sign it is starting. Actual: the menu closes on click, nothing appears on the next looks, and the menu list reorders (recently used items move to the top) between opens, so a coordinate click can hit a different row than the one on the last screenshot. Foot did open, but only about 15 actions later and on the left, with no feedback at click time. LibreOffice Writer never appeared in three clicks, and no error was shown.
evidence: /tmp/persona.G1KMDJ/shots/008.png (action 8), /tmp/persona.G1KMDJ/shots/012.png (action 16), /tmp/persona.G1KMDJ/shots/013.png (action 17), /tmp/persona.G1KMDJ/shots/016.png (action 21), /tmp/persona.G1KMDJ/shots/019.png (action 29)
status: new

## Start card row click does nothing; Super+T needed
kind: issue
persona: Ravi, mouse+keys
flavor: construct
severity: medium
beat: 3
steps: 1 look; 2 click the Terminal row of the "Nothing is open yet" card (600,363); 3 look: the row only highlights; 4 Super+T.
expected / actual: expected a click on the Terminal row to open Terminal, as the card says "Click a row". Actual: the row lights up on hover, nothing opens. Super+T opened it. The card's own hint text is then contradicted.
evidence: /tmp/persona.G1KMDJ/shots/002.png (action 3), /tmp/persona.G1KMDJ/shots/003.png (action 5)
status: new

## First click on a top-bar item is swallowed
kind: ux
persona: Ravi, mouse+keys
flavor: construct
severity: medium
beat: 3
steps: 6 Programs click (153,51) returned only a hover highlight; 7 look; 8 second click (150,52) opened the menu. The same happened at actions 18-19 and 24-25 (second Programs click needed each time the menu had closed).
expected / actual: expected one click to open a menu. Actual: the first click after the menu closed (or after the scene moved) gets no response; a second click is needed. There is no visible press state to show the click landed.
evidence: /tmp/persona.G1KMDJ/shots/006.png (action 7), /tmp/persona.G1KMDJ/shots/007.png (action 8), /tmp/persona.G1KMDJ/shots/014.png (action 25)
status: new

## Pointer drawn about 14 px down-right of the click point
kind: ux
persona: Ravi, mouse+keys
flavor: construct
severity: low
beat: 3
steps: click (600,363), click (153,51), click (613,466). Each screenshot shows the yellow pointer square at about (+13,+14) from the requested point.
expected / actual: expected the pointer to sit on the point I clicked. Actual: it sits about 14 px lower and right, so a click on a small target looks like it missed by a row.
evidence: /tmp/persona.G1KMDJ/shots/002.png (action 3), /tmp/persona.G1KMDJ/shots/006.png (action 7)
status: new

## Key help: Escape leaves a ghost of the help panel
kind: ux
persona: Ravi, mouse+keys
flavor: construct
severity: low
beat: 6
steps: 34 F1 (key help opened, checked it lists Super+T "Open a terminal" and F1 "All keys"; both did what they say). 35 look. Free 1: Escape to close, free 2: look.
expected / actual: expected the panel to fade out cleanly. Actual: during the fade the help text and key chips stay visible as a faint overlay over the scene, and the screenshot caught the ghost layer.
evidence: /tmp/persona.G1KMDJ/shots/020.png (action 35), /tmp/persona.G1KMDJ/shots/021.png (free action 2)
status: new

## Key help label does not match the step-in hint
kind: ux
persona: Ravi, mouse+keys
flavor: construct
severity: low
beat: 6
steps: F1 listing read "Give window to XP  Super Alt 2"; the hint bar at the bottom of the screen says "Super Alt 2  Into face" on the same key.
expected / actual: expected one name for the same action. Actual: the help calls it "Give window to XP" and the bar calls it "Into face". I could not tell from the screen which one happens when pressed.
evidence: /tmp/persona.G1KMDJ/shots/020.png (action 35), /tmp/persona.G1KMDJ/shots/017.png (free action 13 area; bar text)
status: new

## Scroll does nothing; a drag then leaves every window out of view
kind: issue
persona: Ravi, mouse+keys
flavor: construct
severity: high
beat: free
steps: free 9 scroll 0 -800 (no visible change, look 10 same view); free 11 drag (300,650)->(900,650); free 12 look.
expected / actual: expected scroll or drag to fly or orbit the scene and keep the windows in sight. Actual: scroll had no effect. After the drag the view shows only empty marble floor and sky, and none of the three or more open windows is visible. I could not see where they went.
evidence: /tmp/persona.G1KMDJ/shots/024.png (free action 10), /tmp/persona.G1KMDJ/shots/025.png (free action 12)
status: new

## Window finder lists every window as "behind you" with the wrong app name
kind: issue
persona: Ravi, mouse+keys
flavor: construct
severity: medium
beat: free
steps: free 13 Tab (window finder opened instead of cycling); free 14 look: "6 WINDOWS", all six rows say "foot  behind you". Free 15 Return flew into a Terminal face (free 16 look).
expected / actual: expected the finder to list the windows I opened by their names (Terminal, Foot, LibreOffice Writer) with a place. Actual: all six rows say "foot" and "behind you", while the scene calls them "Terminal" and "Foot". Tab also opened the finder on one press here, but on an earlier press (action 30) Tab took me straight into a window face. The same key gives two different results.
evidence: /tmp/persona.G1KMDJ/shots/026.png (free action 14), /tmp/persona.G1KMDJ/shots/017.png (action 30)
status: new

## Typing while stepped out gives no feedback where the text went
kind: issue
persona: Ravi, mouse+keys
flavor: construct
severity: medium
beat: free
steps: free 17 type "echo ravi" inside a Terminal face; free 18 Alt+Escape; free 19 type "lost text" while stepped out; free 20 look.
expected / actual: expected either the text to appear in the window I was in, or a refusal shown on screen when no window has focus. Actual: nothing changed on the screen in either case. The stepped-out view shows only floor. I cannot tell whether "echo ravi" ran or whether "lost text" went anywhere.
evidence: /tmp/persona.G1KMDJ/shots/028.png (free action 20)
status: new

## Super+T pressed three times while inside a window opened no visible windows
kind: issue
persona: Ravi, mouse+keys
flavor: construct
severity: low
beat: free
steps: free 3-5 Super+T x3 from inside the Terminal face (after closing key help); free 6 look: still in the face, bar shows only Alt Esc and Super F1. Step-out at free 7 showed still 3 windows in the scene. The finder later counted 6 windows.
expected / actual: expected each Super+T to open a Terminal, visible on step-out. Actual: none is visible in the scene on step-out, yet the finder later listed six. Windows opened from inside a face may be placed where the scene does not show them.
evidence: /tmp/persona.G1KMDJ/shots/022.png (free action 6), /tmp/persona.G1KMDJ/shots/023.png (free action 8), /tmp/persona.G1KMDJ/shots/026.png (free action 14)
status: new

## Step-out (Alt+Escape) takes effect a step late
kind: ux
persona: Ravi, mouse+keys
flavor: construct
severity: low
beat: 3
steps: 6 Alt+Escape (shown as "Alt+Escape"); 7 look still inside the window; 8 Alt+esc (rejected as unknown key "esc"); 9 look shows the scene. Later step-out (action 32) again showed the face on the first look, and the scene on the second.
expected / actual: expected the step-out to show at once. Actual: the view changes only on the next screenshot. Alt+Escape works, but the key name differs from the help text (Esc) and the short form is rejected without a hint.
evidence: /tmp/persona.G1KMDJ/shots/004.png (action 4), /tmp/persona.G1KMDJ/shots/005.png (action 5), /tmp/persona.G1KMDJ/shots/018.png (action 33)
status: new

## Dark theme and step-out otherwise fine
kind: ux
persona: Ravi, mouse+keys
flavor: construct
severity: low
beat: free
steps: free 21 Programs click, 22 look (menu opened on first click this time), 23 click Dark theme, 24 look: scene turned black with the top bar restyled. Free 25 Super+Alt+3 sent; no look taken after it, so its result is not verified.
expected / actual: expected the scene to switch to dark. Actual: it did, with no transition issue seen. ux: none seen in the theme switch itself; the Super+Alt+3 result is unverified.
evidence: /tmp/persona.G1KMDJ/shots/030.png (free action 24)
status: new
