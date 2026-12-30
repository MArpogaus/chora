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

## Third round (a2e990989): Ines (tiling, 8 of 10 goals), Karl (mc, 7 of 9). Both "not yet"
**The set-up was wrong:** both sessions ran without `--test-injected-press-is-real`, so the core did not take their clicks as acts of a
person. Hence, not faults of the product (all tried again with the flag): the chat did not take the typing, its Close did nothing, Esc
after opening from the list. This decided Karl's "not yet". The parts about the chat need a new round.
Since eaba5564b the session sets the flag itself.

| Finding | Outcome |
|---|---|
| Both: a click on the notice of a screenshot opens nothing; Ines: Super+Shift+S does nothing | this machine has no xdg-open and no slurp; chora said nothing then, now a notice does (41b1b0ab7) |
| Both: a terminal from the list of programs has tiny letters and no margin, the one from Super+Enter not | fixed: the list started a plain foot in mc and construct; in tiling chance chose between two entries named Foot |
| Karl: a search in the list that finds nothing shows an empty box | the box of fuzzel while typing; Enter then says "Nothing found" |
| Karl: "Starting" is red like an alarm, the failure plain | fixed (fede71179): red is only for an urgent notice |
| Karl: "Nothing planned today" beside "There is no calendar yet" | to look at |
| Ines: dragging a window onto a number in the bar does nothing; no mouse way to free a window (third user) | 12-30 |
| Ines: "Open Document" becomes the largest tile instead of a small box on top | to look at: a dialog of a program must float |
| Karl: words typed right after Super+Space go to the terminal | the list needs a moment to open; known (Theo 1) |
| Karl: Morning, scrolled: no title, no sign that there is more above | open list (no arrow up) |
| Ines: dots and cross lie over the buttons of a program; the hint of the layout word covers them and stays | open list; the hint is new |
| Ines: files cannot be opened by a click (no file manager, no picture viewer in the list) | the package brings none; for the owner |
| Both: "Listening" nobody asked for | 12-29 |
| Terminals stay dark in the light look | the old foot of this machine |

## Fourth round (43506a7d2, set-up right): Lena (tiling, 6 of 7 goals), Omar (mc, 6 of 7). Both "not yet"
What decides it. Lena: the bar must always say whether the microphone is on. Omar: a click must do what it says.
Both chats took the typing, closed by mouse and kept the talk: the faults of round 3 there were the set-up.

| Finding | Outcome |
|---|---|
| Both: a click on the round mark beside "Click to turn it on" does not turn the microphone on | 7a3dc6716: the mark switches it |
| Lena: the bar says "atlas · idle" with the microphone on (chat open) and off | 7a3dc6716: "listening" or "mic off" in the bar and in the title of the chat |
| Lena: an empty pill and the old badge stay under the opened chat | 7a3dc6716: the badge goes with the figure |
| Lena: "Microphone on." touches "Listening"; Omar: "Microphone off" stands inside the talk | 7a3dc6716: said once, where the badge is not |
| Lena: a window dropped on number 3 of the bar does nothing (fourth user) | a929ab89f: a strip with the numbers and "Floating" while a window is dragged |
| Omar: a terminal started while the chat is open does not get the keyboard | 64b20b784, 445f3cb5f: measured six times, six right (four before) |
| Omar: on Overview a click in the empty right column opens the page at that height | 94debeaa4 |
| Omar: the wheel over the chat turns the page behind it, older messages stay hidden | 6f448da74: the wheel reads back, "Older messages" says that there are some; not in the glass chat of construct yet |
| Omar: "Close window" does not close the picture | the stand-in of the set-up ignored a close, chora asked it; it obeys now (5fd9f4202) |
| Omar: the notice of the screenshot is gone after 10 s | open list |
| Lena: "Close" stands on a line of its own under the title of the chat | ad022e6c8 |
| Lena: bright border on the terminal while the chat has the keys | needs an event of the core, January |
| Lena: a part of the screen: "slurp is not installed" | this machine; the package brings it |
| Both: words (tag, Tile, Looks, main area, Units, look, Foot, Super) | open list |

## Fifth round (2fc4a2470): Petra (tiling, daily use), Anton (mc, shifts on the agenda). Both "not yet"
What decides it. Petra: see at one glance, everywhere, whether the microphone listens, and switch it there with one click. Anton: enter
shifts on the Agenda page itself.

| Finding | Outcome |
|---|---|
| Anton: after the column showed or went, no click reaches a program any more (in mc since 11-16) | 071e1b32d: the page stays under its window; the doors gate clicks into the window of every look |
| Petra: Settings say Off while the bar says "listening" | 2927406c7: open settings follow in all three looks |
| Petra: "Older messages", "Newer messages" do nothing on a click | c7b3a9672 |
| Anton: the chat opens again far from the newest message | c7b3a9672 |
| Both: no key for the microphone in the key list | 7d92b139e and a8925be5c: a row in tiling, mc and construct; the Help window of xp is full |
| Petra: the round mark beside "Microphone off" opens the chat | 730bf7d93: it switches the microphone (Lena, round 4, saw the same in another look) |
| Petra: the file dialog is higher than the screen | b1838d112 |
| Petra: a window dropped on a number of the bar | the strip shows only while a drag is held for a moment; her drags of 0.3 s ended before it |
| Anton: closing page 7 went to page 1 | so built: back to the page one came from |
| Petra: a right click on "atlas · listening" does nothing | e01865ac2: it switches the microphone |
| Petra: Super+A does not close the chat | so built: the key brings the person to the chat, Esc closes it |
| Petra: the notice covers the corner of a window | open list |
| Petra: the terminal keeps its coloured border while the chat has the keys; a click on Volume moves typing to the terminal | January (event of the core) |
| Petra: a long message stays in the field for seconds, four lines of it to see | to look at in the films |
| Anton: a dialog became the page "EVINCE-S4"; list says "Document Viewer", page "Evince" | 181b4dd0a: the page has the name of the list |
| Anton: the date of the saved picture breaks in the middle | the balloon names the file, then its folder (0990f6ec3) |
| Anton: "Stop" lower than "Esc Close" | measured in the film: less than one pixel; left |
| Anton: "Screenshot saved" gone after the chat | open list |
| Anton: it listened from the start, unasked (third user) | question to the owner |
| Both: words (tag, main area, Looks, Units, gtd.org, kernel, idle) | open list |

# Sixth round, 12-28 (programs of 6f11c720c, 1920x1200, headless)

## Rosa, tiling, five to eight windows, by key: 5 of 8 goals. "Not yet"
| Finding | Outcome |
|---|---|
| Ten keys without a look: new windows open on the tag where she is later, not where she asked | fixed: tiling knows the tag of each start by its activation token, by key, bar and program list |
| A window opened over a fullscreen one: every tile over it, no bar, two lines sticking out | fixed: a tile raised over it ends the fullscreen; a dialog stands over it |
| No way to another look; Super+Alt+2 says nothing | the notice says "log out and choose it at login"; the give key without its look opens the Looks door |
| Yellow square beside the pointer | the mark of injected input, only here |
| Tooltip "Next layout" over a title, again after full screen | the tooltip of the bar under a pointer that rests there |
| A window kept on top has no mark; a search without a match is an empty box; two crosses side by side in the viewer | open list |
| Terminals stay dark in the light theme | the old foot of this machine |

Liked: the key list, the glow of the active window, underlines on used numbers, a layout per number, quick answers.

## Seventh round (ffdd2d8f1): Emil, construct at 1920x1200, a teacher with the mouse: 2 of 8 goals done, 1 mostly, 2 partly, 3 with trouble. "Not yet"

The first user of construct in these rounds, and the first look at it wider than 1280: films, tours and gates run at 1280 with at most
three windows. What decides it for Emil: a view of all windows (after 3 January, see PLAN; until then `Tab` lists them with pictures), and
a step back to the window just left (Alt+Tab, 822f41615).

| Finding | Outcome |
| --- | --- |
| Every window after the first "behind you"; a step back stands before another window; a drag moves an empty frame; the room turns white | one cause: at 1920 no window fits beside the first, and the emergency spot (the same for all, 17,000 px away, outside the room of 6,000) took every one. At 1280 the step back from the fourth window faced the first. Fixed: windows stand round the person, none in or before another; the room grows with the output; the step back turns to the window left |
| The window list tells three terminals apart by nothing | fixed: a picture for each, also for those behind |
| Super+T right after a turn of the cube opens on the desktop just left | fixed: the terminal goes to the desktop that the cube turned to |
| Start > Notepad: "Please wait", then nothing, no word | here only: LibreOffice Writer, first in the row, ends without a window on this machine; after 30 s the next editor opens |
| (found while repeating it) Under load the whole desktop in the cube vanished: an empty screen | fixed: the watchdog of the core takes the shaders of slow frames, and the picture of the face went with its shader. The core now shows the picture without it; seen in all four looks with the watchdog on from the start |
| No way out is shown inside a desktop | question 1 to the owner (hint for four seconds) |
| Walk uneven: 18 taps of S little, 12 taps far | typed in one burst, faster than a hand; a tap is one step |
| Wheel over a window in the room does nothing | the program in it gets the wheel, and an empty terminal has nothing to scroll; stays |
| "Recent Documents" for the Document Viewer | the title that the program gives itself; stays |
| Desktops stay bright in dark | XP has one look; stays |
| Tiny letters in the terminal, small labels of the desktop | terminal: known; labels: XP, frozen |
| "Pane", "face", "Add a cylinder" say nothing | open, words |
| Resize by the corner does nothing; the way (Super+drag) stands only in the key list | open |

## Eighth round, 12-29 (72dc3d9b2): Vera, construct at 1920x1200, by key. "Not yet"

What decides it for Vera: "Alt+Tab between my last two windows, with typing that always lands in the window I chose." The room of
Emil's round holds: windows stand left, right and ahead, and the words say where.

| Finding | Outcome |
| --- | --- |
| Window chosen in the list, typed at once: `a` and `s` walked, the view hung crooked, the word was lost | **a bug**, fixed (822f41615): the window has the keyboard before anything is drawn, and a letter on the way walks nowhere. Measured: 150 to 200 ms of letters lost before, none after Alt+Tab now, one letter within 50 ms after the list |
| Alt+Tab and Super+Tab do nothing in the room (Emil missed a step back to the window just left, without naming a key) | built: Alt+Tab goes through the windows by last use in the room (822f41615); over a face its window manager answers |
| The list always marks its first row | fixed: it marks the window before the last one (822f41615) |
| Room white when standing far out before a window | open list, looks only |
| "Into face": black for 1.5 s while XP starts; the new cylinder stands in front of the window in use | known, open list |
| A pane dropped above the cylinder vanished behind it; after a turn back to a desktop no window had the keyboard | the first repeated and fixed on 12-29: a window let go behind a cylinder rests before it; the second not seen again (ninth round) |
| Esc on the cube takes it away without a word; "Fly in" names no key; far windows pale and without a name; jagged top edge of the cube | open list |
| No way out shown inside a desktop (second user) | question 1 to the owner |

Liked: the start card, the hints at the bottom, the blue frame, "behind you, left, ahead", H for home, the keyboard comes back after
the helper and a screenshot.

## Ninth round, 12-29 (497b34ae1): Greta in xp by mouse, Ivo in construct by key and mouse, both at 1920x1200. Twice "not yet"

**Ivo** (goes between three programs all day): Alt+Tab with typing at once put every word into the right window, in the room and on the
cube. What decides it for Ivo: text typed right after opening a program is gone, and Return went into a program that had got the keyboard
by a press. **Greta** (office, first user of xp in these rounds): windows, taskbar, sound, clock, Alt+Tab "as I know them". What decides
it: no program to write in and no file manager on this machine. Goals 6 and 7 (paper clip, screenshot, shut down) not tried: out of actions.

| Finding | Outcome |
| --- | --- |
| Ivo: the list says "behind you" of windows in plain sight | **a bug**, fixed: every window that was far away or past the edge got that word; each has its side now |
| Ivo: a search without a hit is an empty box, counts 5 and offers "Fly to it" | fixed: "No window found", 0 windows, Esc alone |
| Ivo: "The keys walk here" over the new terminal | fixed: no such notice while a started program has no window yet |
| Ivo: text typed right after Super+T is lost (2 of 2, repeated here) | open, January: no window is there yet to take it; keeping it would be a new feature |
| Ivo: after a pull at the corner Return went into the program | as built: a press in a window gives it the keyboard. The bar then offers "Fly in" without a key: words, open list |
| Ivo: a corner does not resize; no way out shown on the cube; "Into face", "Turn right" before its keys | known, open list; way out: question 1 to the owner (third user) |
| Greta: LibreOffice Writer does not start; Notepad is black and shows the first line twice; no file manager | this machine: Writer ends without a window, the editor is a stand-in, no file manager is installed. In the package: open question |
| Greta: the notice says "libreoffice", the menu "LibreOffice Writer" | open list |
| Greta: no way by mouse to bring a window to another desktop | open list (new detail in xp needs the owner's word); by key it is `Ctrl+Alt+Shift+Left` and `Right` |
| Greta: "Move" and "Size" grey in the window menu; the clip lies over a maximised window; slow openings without an hourglass | open list; xp is frozen but for bugs |
| Vera's window without the keyboard after a turn back | not seen again: with a program on each desktop, the turn back gives the keyboard to the one used there last |

**Karl** (knows Windows XP well), the half of xp that Greta did not reach, on 429cab3ac: all seven goals reached, two of them in part. "Not yet":
no folder opens, and the Start menu offered to log off when a program's name was typed.

| Finding | Outcome |
| --- | --- |
| Karl: a letter does nothing in the Start menu, and "l" opens Log Off although LibreOffice stands there | **a bug**, fixed (e06a483ee): a letter goes to the next entry that begins with it, as on XP; L and U only where nothing begins with them |
| Karl, Greta: My Computer opens nothing, no file manager | question to the owner: which file manager comes with the package |
| Karl: Cascade, then the minimised Notepad comes back exactly over another window | as on XP: Cascade leaves minimised windows out, and one comes back to its own place |
| Karl: the clip gives the same answer to everything | the stand-in of the test |
| Karl: grey rows without a reason (Power on the Screen Saver tab, Properties, Task Manager), "HEADLESS-1 on chora", no "New" on the desktop | xp is frozen; "HEADLESS-1" is this machine |
| Karl: no hourglass while a window opens; names of the icons hard to read on the hills; "foot" for Terminal | open list |

Liked by Karl: Windows key, Print, Escape and arrows as known; the notice names file and folder; both dialogs cancel cleanly.

## Tenth round, 12-30 (e06a483ee): Runa in construct, Milo in xp

**Runa** (keyboard, a new desktop) reached five of seven goals, one in part; the cap came before the last window was closed. "Not yet": words
typed right after Super+T are lost, and the windows stand elsewhere once the cube was open.
**Milo** (mouse, years of XP) reached five of seven, one in part; no actions were left for the last. "Not yet": what he typed right after
Alt+Tab or Run landed in the wrong window.

| Finding | Outcome |
| --- | --- |
| Milo: words typed right after Alt+Tab land in the window just left | **a bug**, fixed (399ad9343): xp gave keys back, told others and drew first; for about 50 ms the letters went to the old window. The keyboard comes first now. Measured with a letter each 12 ms: 50 ms after Alt+Tab every letter lands right (4 of 4 runs), before it 2 of 4; a letter in the same instant still goes astray. tiling and construct: right |
| Milo: the submenu of another folder beside the marked one | **a bug**, fixed (3b20fc143): a key closes the cascade that the pointer had opened |
| Runa: the step back shows the window just left cut off, another one in the middle | **a bug**, fixed (ac790ef60): the step back turns to it when it would be cut |
| Runa: the cube moves the windows, and they stay there when it closes | as designed (`docs/cube-modes.md`: "makes way once, and there it stays"). Giving the places back is a new rule: after 3 January |
| Runa, Milo: text typed right after Super+T, or after a click on Run, is lost or goes into the window behind | January, with the text typed while a program starts; Runa is the second whom it decides |
| Runa: no sign after Print | works (file and notice); the notice was gone after 9 s: open list |
| Runa: no hint in a cube face; "Fly in" without a key | question 3 to the owner (fourth user); no key does it while the window has the keyboard, the hint is clickable |
| Runa: far windows pale; terminals look alike in the list; "foot" beside "Terminal" | known, open list |
| Milo: the clip over a maximised window; "Move" and "Size" grey; no hourglass; Search answers with the missing file manager | known, open list; file manager: question 5 |

Liked by Runa: search by a digit and Enter, Alt+Tab, `H` when lost. By Milo: moving, sizing and restoring as in XP, the settings with their preview.

## Eleventh round (1be212f77): Jonas (tiling, a morning by keyboard, 75 actions): 5 of 8 goals, 2 partly. "Not yet"

He sent keys back to back, with a long run beside him on the machine.

| Finding | Outcome |
|---|---|
| Letters typed right after Super+R or Super+Return go into the window behind | known, **January** (text typed while a program starts goes to its window). After Ivo and Runa the third who decides by it: first item of January |
| Screenshot of an area: "slurp is not installed" | this machine; both packages bring it |
| Super+Shift+C five times without a pause closes three of five windows | intended: a second press reaches the window that is still closing. If it went to the next one, an impatient press at "Save?" would close another window |
| Red lines in each new terminal; terminals stay dark in light | this machine (foot 1.16, chora wants 1.26 and the packages say so) |
| A floating window does not grow when pulled at its corner | wish: Super+right drag does it and stands in the key list; open list |
| The tooltip of the layout word stays while one works by keyboard | waybar's, it goes with the pointer; open list |
| Dots and × over a full-screen window | intended (ti-64), but over a film they disturb: open list, for the owner |
| No sign while a program starts; names "Tile left", "Tile bottom" read the other way round; "power icon" says not what it does | wishes, open list |

Right every time, also back to back: Alt+Tab, Super+J and K.

## Twelfth round (7710d0994): two screens. Nora in tiling, Otto in xp. Both "not yet"

Laptop 1920x1200 and a monitor 1920x1080 beside it. The mouse of the test hand clicked on the laptop after a look at the monitor (fixed,
8286954bb), so **the mouse on the second screen is not yet judged by a user**. Replayed in Fedora with the programs that the package brings.

| Finding | Outcome |
|---|---|
| Nora: the list of programs comes up on the laptop while the keyboard is on the monitor | **a bug in all looks**, fixed (88bdeb2b6, b6931d3fc): a layer without a wish gets the screen in use, no longer the first |
| Nora: the bar lies over a full-screen window as soon as one works on the other screen | **a bug**, fixed (ec8a09ee2, 4d5c74ddd): the bar is in the layer below the windows, its calendar and menus stay above them; the signals to waybar and their checks are gone (200 lines less) |
| Nora: the bar of the laptop shows the workspace of the monitor | this machine only (waybar 0.9.24); right in Fedora. **Users work in Fedora from now on** |
| Nora: letters right after Super+Return are lost | January, first item; the fourth whom it decides |
| Notices always come up on the first screen | intended so far; could follow the screen in use, open list |
| Nora: an empty screen does not show that it has the keyboard; screen keys stand under "Layouts" in the key list | open list |
| Otto: the tail of a notice points at the wrong button once the clock is hidden | open list |
| Otto: nothing on desktop 2 says that windows wait on desktop 1; both screens change the desktop together; both taskbars show all windows | as in XP and its desktop manager |
| Otto: Notepad without a menu, "Move" and "Size" grey, "foot" beside "Terminal", icon labels hard to read | stand-in program of the test; the others known |

## Thirteenth round (7be6dfa3b): two screens in Fedora. Ines in tiling, Kurt in xp. Both "not yet"

Ines reached 7 of 8 goals ("by keyboard I could start on Monday"), Kurt 6, two more with the window on the wrong screen. The mouse on the
second screen works in both looks; every typed word landed where it was meant. Each fix was replayed in Fedora with the user's own steps.

| Finding | Outcome |
|---|---|
| Ines: a tile dragged by its dots to the other screen stays, without a word (decisive) | **a gap**, fixed (f0691ae53): it goes to the tags that show there, in the place of the tile under the pointer; Super+drag too |
| Kurt: Terminal and Help, started on the monitor, open on the laptop (decisive) | **a bug**, fixed (7118d071b): only virtual outputs followed the pointer, now all do. Found beside it: a maximised window changed the screen when xp started again |
| Kurt: after a window closes, a window *below* the Control Panel becomes active | **a bug**, fixed (7118d071b): a dialog on top is next |
| Ines (after Nora): both bars look the same, an empty screen does not show that it is active | fixed (ab65057c9): the tag of the screen not in use is a ring, not a pill |
| Ines (after Nora): the note of a screenshot shows on the other screen | fixed (4f2d806de): a notice comes on the screen in use and stays there |
| Ines: the screen keys stand at the end of "Layouts" | the group is called "Layouts and screens" (moving them made the list too long for a low screen) |
| Ines: "power icon" says not what it does; nothing about screens in the settings | open list |
| Kurt: nothing says that windows wait on desktop 1 | as in XP; open list (third user) |
| Kurt: Notepad closes without a question, shows lines twice; "C is not a UTF-8 locale" | stand-in program and test machine |
| Kurt: "foot", labels on the lawn, one icon for three programs, raw path in the note | known, open list |

## Fourteenth round (a759755b0): two screens, after the fixes of the thirteenth. Selma in tiling by mouse only, Bruno in xp. Both "not yet"

The fixes of the thirteenth round hold: programs, notices and the next active window were right in every case. Bruno reached all 8 goals,
Selma 5, two more only with a key. What decides now is something else.

| Finding | Outcome |
|---|---|
| Selma: a floating window dragged to the other screen loses the keyboard, the words go into another window (decisive) | **a bug**, fixed (16d2f2bff) |
| Selma: a tile dropped on the other screen lands left or right "at random" | **a gap** of f0691ae53, fixed (16d2f2bff): the slot under the pointer |
| Selma: the helper, clicked in the bar of the monitor, opens on the laptop | **a bug**, fixed (87ed49126): the chat opens on the screen in use |
| Selma: no way by mouse to another workspace or to float (decisive) | there is one: the strip that shows at the bottom while a window is in the hand. The test hand drags in an instant and never saw it; it can look during a drag now, and the key list says it |
| Selma: calendar in another font, week from Sunday, no arrows | waybar's; open list. The Sunday comes from the locale of the test machine |
| Selma: a thin tint at the edge of the laptop | the glow of the window on the monitor reaches over; open list |
| Selma: "Connected" does nothing, no close button on Keys and Settings, "tags" | open list |
| Bruno: My Documents opens "root" (decisive) | the test machine had no documents folder; it has one now (ff8200fee). xp opens the folder of the account |
| Bruno: the file window looks foreign, only × | Thunar draws its own frame. Question to the owner: which file manager |
| Three users: the locale warning in each terminal | the test machine, gone now (ff8200fee) |
| Bruno: the paperclip covers a corner of a maximised window; one wallpaper, "Browse..." grey | open list |
| Bruno: "foot", names and icon of Thunar's programs, path in the note, only × on the Control Panel | known |

## Fifteenth round (ff8200fee): Toni, tiling by mouse on two screens. "Not yet"

7 of 8 goals, the last one only short of actions. The fixes of round fourteen hold: a window let go on the other screen lands under the
pointer and takes the typing; the helper answers where it was clicked.

| Finding | Outcome |
|---|---|
| The strip of a drag stays on the screen that the window came from (decisive) | **a bug**, fixed (8c9f856b8): it goes with the pointer, and its cells count there |
| Nothing shows where a tile will land (decisive) | **a gap**, fixed (8c9f856b8): a box marks the slot, worked out by the drop itself |
| The first click on Apps after the power menu does nothing | **a bug**, four of four: the power menu ignored the click beside it, and Apps then only closed it. Fixed in the kit (4c7f786db), so in construct and mc too |
| The numbers in the strip look uneven | **a bug**, fixed (8c9f856b8): they stood between two pixels |
| "Sound" is empty in the settings | the picture came before the value; it stands there a moment later |
| Text typed while a program starts goes to the old window | known, first in January |
| After a drop the window is on neither screen for a moment | open list |
| The open helper covers the dots and × of a window, their tops stick out | open list |
| A floating window leaves the pointer at the bottom edge | meant: it never ends off the screen |
| "Looks", "Tile left", tags; no × on Keys and Settings; "Connected" is dead | open list, known |

## Sixteenth round (4c7f786db): Marta, tiling by mouse on two screens. "Not yet"

5 of 8 goals in full. What decided it was half ours: the test hand took the picture during a drag and did not say where it lies, so Marta
never saw the strip. **The answers on tags and floating therefore do not count; the drag goes to one more user** with the mended hand.

| Finding | Outcome |
|---|---|
| A window let go on a number of the bar does not go to that workspace (decisive) | not seen: the strip has the numbers. That the bar's own numbers take nothing is right all the same; open list (waybar tells no places) |
| No way by mouse to float or to tile again (decisive) | not seen: the strip has "Floating" and "Tile" |
| The Apps list stays open and covers the settings | **a bug**, fixed (92c4995f3), for the chat with a helper too |
| The helper panel stays open beside others | meant: it is a panel to work beside |
| "Tile" changes at once, "Volume" mutes at once, "Connected" and the clock are dead | open list, known |
| After a close the next × lies under the pointer | open list, new: a double click might close two |
| "Log off" in the key list, "Log out" in the menu; "tag" | open list, new |

## Seventeenth round (4b3d0d7fd): Ravi, the drags of rounds fourteen to sixteen again, with the mended test hand. 7 of 7 goals by mouse

"Carrying windows between laptop and monitor is good enough for me today." Still "not yet", for one thing: "with that fixed, yes".

| Finding | Outcome |
|---|---|
| A click into a window that closes the settings leaves the keyboard elsewhere (decisive) | **a bug**, fixed (cab2548a3), for the key list, Apps, Looks and the power menu too; four of four right in the replay |
| Text typed while a program starts goes to the old window | known, first in January |
| After a close the next × lies under the pointer | a double click closes one window only (ec1664046); two slow clicks close two, as meant |
| A floating window leaves the pointer at the bottom edge | meant: it never ends off the screen |
| "Sound" comes a moment after the rest, the first time | open list |
| No × on Settings and Keys; "tag"; the gap shows no handle; the helper covers the right side | open list, known |
