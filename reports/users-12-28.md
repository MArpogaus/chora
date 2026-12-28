# Simulated users of 12-28 (programs of 548ccc4af, headless)

## Nora, tiling, a working day: 8 of 11 goals, 3 partly. "Not yet, soon"
1. The space between tiles cannot be dragged (Lena missed it on 12-27 too).
2. The grip does nothing on a floating window. Reproduced: the grip knew only the swap of two tiles.
3. The first letter typed after a click on Close of the chat is lost ("echo back" gave "cho back"), once.
4. A question typed with a line break did not go out; a Return key later sent it (may be the tool).
5. Float and back: the window comes back in another place of the order.
6. "Looks" and "Other looks" are riddles; it says how to move a window only when no other look runs.
7. After the second screenshot and a click on Looks the first notice shows again.
8. With the chat open the terminal keeps the bright border.
9. The cross of a window stayed red after the pointer went to the launcher.
10. "Muted" is a plain word; the words of the bar move under the pointer when the level changes.
11. No door to the settings for the mouse. No mouse way to float, hide, keep on top, fill the screen.
12. Words of the key list: "Window that asks", "Window before", "Tag before", "Window also on tag 1-9".
13. The path in the notice of a screenshot breaks in the file name; no way to open the picture.
Liked: the key list, the notice with the path, the chat beside the windows.

## Jonas, mc: 10 of 10 goals. "Not yet"
1. A program that does not start says nothing (LibreOffice Writer from the launcher, a minute without a word).
2. Escape turns the page behind the overlay (Super+F12) and leaves the overlay; it shows only "TESTS".
3. On the terminal page with the plain Right key the cursor is hollow: the page holds the keys, nothing says so.
4. The Morning page speaks to a programmer ("notmuch is not installed", MC_READING); "The day" twice.
5. No key for "Close window" in the list; "Document Viewer" is called "Evince" on its page.
6. The notice of a screenshot went when the settings opened.
7. Column hidden: the date stays in the middle, the box of the volume covers the link of the next page.
8. A small mark stays beside "Programs" and the page link after the pointer left.
9. Mission Control: the chart of the CPU breaks into a second line, its upright lines do not meet.
10. After the terminal closed, the page before showed, not the program still open.
11. "Listening" from the start makes a person uneasy.
Liked: the chat, the keys at the right, the light theme. Seen and fine: volume and Muted with the column hidden, the key list closes on a click.

## What came of it (12-28)
Fixed: Nora 1, 2, 7, 9; Jonas 1, 2 (Escape). Nora 3: no bug, a terminal with bash takes "Escape, e" as Alt+e; she had pressed
Escape before. Nora 5: not reproduced, float and back keeps the place in four tries. Open: the rest, in PLAN where it matters.
Also fixed: Nora 11 (Settings by mouse), 12 (words); Jonas 4 (words of The Morning), 9 (chart and lines). No bug: Jonas 6 (the notice stays
its 6 s, with the settings open too), 8 (the mark goes with the pointer), 5 (the list names the key once a window has the keyboard).
