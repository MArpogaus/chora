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
| Finding | Outcome |
|---|---|
| Nora 1, 2, 7, 9, 11 (settings), 12; Jonas 1, 2 (Escape), 4, 9 | fixed, on dev |
| Nora 13 (open the picture), Jonas 3 (who has the keyboard), 7 (the volume card covered the bottom line) | fixed, 7 with a check that was red before |
| Nora 3 | no bug: Escape, then e is Alt+e in bash |
| Nora 4 | no bug: the tool gives a text as one piece, as a paste, and there a line break is one; the Enter key sends |
| Nora 5 | not reproduced in four tries |
| Jonas 5, 6, 8 | no bug: the close key shows once a window has the keyboard; the notice stays its 6 s; the mark goes with the pointer |
| Jonas 10 | no bug: the page shown before comes back, by design; with the program shown before, the program comes back |
| Jonas 2 ("TESTS"), Theo 4 | the sheet is for developers: its key is gone in 61b03b2e7 |
| Nora 10 | the words stay in place with the volume, fixed in a23c2441a; "Muted" stays a plain word |
| Nora 6, 8, 11 (float, hide by mouse); Jonas 11 | open list of PLAN |

# Second round, 12-28 (programs of e38b201ce, 1920x1200, headless)

## Mara, tiling: 8 of 9 goals (the spreadsheet of this machine opens no window; tiling says so). "Not yet"
1. No door to the settings in the bar; "Looks" sounds like light and dark.
2. No mouse way to float a window or to send it to another tag; the grip dropped on "2" of the bar does nothing.
3. A click on the notice of a screenshot only removes it; she expected the picture.
4. The notice "Please wait" goes while the program still tries to start.
5. The buttons of a window stand over the buttons that Document Viewer draws itself.
6. With the chat open the terminal keeps the bright border.
7. Words: Tile, tag, Looks, atlas, "main area"; "listening" turns to "idle" when the chat opens.
Liked: resizing by the gap, the settings card, the key list, notices that say plainly what happened.

## Theo, mc: 9 of 9 goals. "Not yet"
1. On the terminal page after a plain Right the typed word was gone; nothing said that the page has the keyboard (Jonas 3 too).
2. "Esc Back one step" stands on the terminal page, where Escape goes to the terminal.
3. A click on the notice of a screenshot only removes it. Two pictures, one notice: is the first one lost?
4. "Show the overlay" opens an empty box "TESTS".
5. "Listening" always on; words: Super, Units, Host, Idle, "Give window to a look".
6. No way to enter an appointment without a file.
7. Small writing in the column and the bottom line, seen from a sofa.
Liked: calm, every key on the screen, "Close window" in plain words.

## What came of it (12-28)
| Finding | Outcome |
|---|---|
| Mara 1 (gear in the bar), 3; Theo 1, 2 (key rows tell who has the keyboard), 3 (open the picture) | fixed |
| Mara 6 | tried and taken back: the core sends no event when a layer takes the keyboard; open list |
| Mara 4 | fixed in fd6e63cb4: the notice of a program from the list stays until its window shows or it fails |
| Theo 3 (two pictures, one notice) | by design: the notice of the second picture takes the place of the first (Nora 7) |
| Mara 2, 5, 7; Theo 5, 6, 7 | open list of PLAN |

Found on the way and fixed: eight rows of tiling's key list stayed English in a German session. Theo 1 lost typed words; nothing else did.
