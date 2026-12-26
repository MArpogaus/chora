## Volume control only toggles mute, cannot make sound quieter
kind: issue
persona: Murat, mouse
flavor: mc
severity: high
beat: 1
steps: 2 click "Volume 50%" (1030,770); 4 click label (1000,770); 6 scroll down 1 over it; 8 scroll down 3; 10 drag 1030->995 leftward; 12 click right part (1060,770); 14 click again to unmute
expected / actual: expected the volume to go down when I scroll or drag the control, and to show the new level. Actual: click flips between "Volume 50%" and "Muted"; scroll and drag change nothing; level stays at 50% in every reading.
evidence: /tmp/persona.zoQcPi/shots/002.png (action 3), /tmp/persona.zoQcPi/shots/005.png (action 9), /tmp/persona.zoQcPi/shots/006.png (action 11)
status: new

## Mute state shown inconsistently at the top and bottom
kind: issue
persona: Murat, mouse
flavor: mc
severity: medium
beat: 1
steps: 2 click volume control; 3 look
expected / actual: expected one clear state. Actual: top bar reads "Mute" (a link) while the bottom row reads "Muted"; the top label never changes, and the bottom row briefly shows a stray bar where the label was.
evidence: /tmp/persona.zoQcPi/shots/002.png (action 3)
status: new

## Chat Enter hint does not send the message
kind: issue
persona: Murat, mouse
flavor: mc
severity: high
beat: 1
steps: 15 click "Chat with a helper" box (990,207); 17 click text box; 18 type "Please make the sound quieter"; 19 click "Enter" hint (1205,686); 20 look; 21 click Enter hint again
expected / actual: expected a visible way to send with the mouse. Actual: "Enter" is shown as a key label but clicking it does nothing; the text stays in the box twice. Also the helper row "atlas idle" gives no reply. Goal 1 could not be reached this way.
evidence: /tmp/persona.zoQcPi/shots/009.png (action 18), /tmp/persona.zoQcPi/shots/010.png (action 22)
status: new

## Programs button needed two clicks, and the menu entry gave no feedback
kind: issue
persona: Murat, mouse
flavor: mc
severity: medium
beat: 2
steps: 23 click "Programs" (920,741); 24 look (nothing); 25 click Programs again; 26 look; 27 click Foot
expected / actual: expected the first click to open the list. Actual: the first click shows nothing; the second opens the list. Picking Foot closes the list with no sign of a launch; the terminal appears about 2 s later with no spinner.
evidence: /tmp/persona.zoQcPi/shots/011.png (action 24), /tmp/persona.zoQcPi/shots/013.png (action 28), /tmp/persona.zoQcPi/shots/014.png (action 29)
status: new

## Foot terminal has no mouse way back to the home screen
kind: issue
persona: Murat, mouse
flavor: mc
severity: high
beat: 2
steps: 30 click "7 FOOT" header (105,41); 33 click "O atlas" pill (485,41); 34 click "7" page number (62,41); 35 click "Close" on chat; 36 click bottom-left (210,770); 37 click left margin (25,400)
expected / actual: expected a visible control (Back, Home or the agenda number) to return to "1 AGENDA". Actual: the bottom navigation is hidden under the terminal, no click on the header, pill, page number, or margin does anything except the atlas pill, which only focuses the chat box. I could not get home with the mouse.
evidence: /tmp/persona.zoQcPi/shots/015.png (action 30), /tmp/persona.zoQcPi/shots/016.png (action 33), /tmp/persona.zoQcPi/shots/020.png (action 39)
status: new

## Terminal text too small at 2 m and touches the header
kind: ux
persona: Murat, mouse
flavor: mc
severity: medium
beat: 2
steps: 28 look at the open Foot window
expected / actual: expected readable text and a gap below the header. Actual: the warning line is about 8 px tall and the first line sits right under the "7 FOOT" header row with no margin.
evidence: /tmp/persona.zoQcPi/shots/014.png (action 29)
status: new

## Screenshot button gives no sign it worked
kind: ux
persona: Murat, mouse
flavor: mc
severity: medium
beat: 3
steps: 40 click "Screenshot" (925,770); 41 look
expected / actual: expected a flash, a toast or a notice that a file was saved. Actual: the menu row showed no change and the screen looked the same before and after. I cannot say whether a screenshot was taken.
evidence: /tmp/persona.zoQcPi/shots/021.png (action 41)
status: new

## Power menu opens with Lock pre-highlighted and cannot be cancelled by mouse
kind: ux
persona: Murat, mouse
flavor: mc
severity: medium
beat: free
steps: 49 click Power (1108,741); 50 look; 51 click empty terminal area (200,620); 52 look; 53 click Power again; 54 look
expected / actual: expected an outside click or the Power button to close the menu. Actual: the menu stayed open after both; only choosing an item (I picked Screenshot) closed it. Lock is highlighted by default, one press from locking, next to Log out, Restart and Shut down with no confirmation.
evidence: /tmp/persona.zoQcPi/shots/027.png (action 50), /tmp/persona.zoQcPi/shots/028.png (action 52), /tmp/persona.zoQcPi/shots/029.png (action 54)
status: new

## Programs list: duplicate entries and LibreOffice Writer gave no window
kind: issue
persona: Murat, mouse
flavor: mc
severity: medium
beat: free
steps: 55 click Programs; 56 click LibreOffice Writer (613,466); 57 look; 58 look again
expected / actual: expected LibreOffice Writer to open, with feedback. Actual: the list closed and no window appeared even after two looks. The list also shows Foot, Foot Client and Foot Server together, which a non-technical user cannot tell apart.
evidence: /tmp/persona.zoQcPi/shots/024.png (action 56), /tmp/persona.zoQcPi/shots/025.png (action 57), /tmp/persona.zoQcPi/shots/026.png (action 58)
status: new

## Ghosted labels left over the header after Lock
kind: ux
persona: Murat, mouse
flavor: mc
severity: low
beat: free
steps: 69 click Lock (1003,741); 70 look
expected / actual: expected a clean change of view. Actual: faint "Programs" and "Power" text overlaps the "7 FOOT" header for the moment of the change.
evidence: /tmp/persona.zoQcPi/shots/031.png (action 70)
status: new

## Chat text kept from earlier, and the chat panel reopens with old text
kind: ux
persona: Murat, mouse
flavor: mc
severity: low
beat: free
steps: 36 chat close earlier; 61 click chat text box (960,686); 62 type " and 123 OK"; 63 click Enter hint; 64 look
expected / actual: expected an empty box after a message was not sent, or a clear reason it stayed. Actual: "Please make the sound quieter" stays in the box across close and reopen, and adding " and 123 OK" keeps the same unsent message; Enter does not send.
evidence: /tmp/persona.zoQcPi/shots/032.png (action 25 of free run)
status: new
