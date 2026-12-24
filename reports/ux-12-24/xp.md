# Review of the view xp

Folder R = xp. Ours captured at 1280x800, scale 1 (also 2). SEEN = picture looked at and measured, INFERRED = code or text only. 55 references with addresses: R/ref/SOURCES.md. Pairs: R/cmp/pair-*-1x.png and -2x.png.

## 1. Verdict
Colours, taskbar and dialog layouts are close to real XP, and the shapes are right. The concept breaks in function: three dialogs do not take the keyboard, and the volume popup is a menu that XP never had. "Pixel-perfect" (D63) is not met: title bars, Start menu rows and text smoothing differ on every screen.

## 2. Broken rules, worst first
1. **Text typed while Taskbar Properties is open goes into the window behind it, Return included**, so it can run a command in a terminal. R/cap/leak-taskbar.png. design-principles.md:75-79 (every task by keyboard), D56. configuration.md:2286 excuses it with D45, which is about grabs. Same code path for Display and Effects (no focus: INFERRED; Escape leaves them open: tested). Since f903ae0df (2026-10-17). Fix: `focus_node` as in Date and Time, then Tab, Space, Enter, Escape, arrows. M. SEEN
2. **Volume popup is a white menu, 100/75/50/25 % plus a flat slider.** R/cmp/pair-volume-4x.png. The level and the thumb stay still during a drag (0.75 until release, then 0.90); keys cannot move the slider. xp-style.md:11 ("would a person notice something off?"). Since 81a29fe8e (2026-11-20). M. SEEN
3. **The dialogs say "Windows XP"** (theme list), "Windows XP style", "Play Windows XP's sounds". R/cap/dp-themes.png, dp-effects.png. xp-style.md:9 (no "Windows" name). Since fce2c78d6; f346b174b removed the others and missed these. S. SEEN
4. **Buttons overlap their surroundings.** Both Customize... buttons cross the group or page edge, Save As touches Delete, the year arrows cross the Date group. R/cmp/pair-tb-taskbar-2x.png, pair-dt-2x.png. Cause for the buttons: dialog.rs:90 still uses 7 px a letter, from the 14 px text of 53ad7c46b (Customize 100 px, XP 73). Fix: measure the text. S. SEEN
5. **Lock the taskbar only pretends**: the check mark changes, nothing else. configuration.md says so; principle 5 (design-principles.md:49) forbids it. Fix: grey it. S. INFERRED
6. **Date and Time pretends**: month, year and day can be chosen, OK discards them. Principle 5. Fix: say "for viewing only" or set the clock through `timedatectl`. S/M. INFERRED
7. **Turn Off: three of five captions have a blue plate**, Stand By and Turn Off have none. R/cmp/pair-turnoff-2x.png. D63. Since 11e34cf8f. Fix: one style, 11 px bold without plates. S. SEEN
8. **Stale documents.** configuration.md says a click on the speaker mutes (it opens the popup), Date and Time needs a double click (one is enough), desktop buttons are 24 px (rule 10: 22). known-issues xp-9 (not dimmed), xp-10 (single click) and xp-11 (Escape) are done. S. SEEN, xp-11 INFERRED

## 3. Differences from XP, biggest first (all SEEN)

| What | XP | Ours |
|---|---|---|
| Volume popup | 81x136, #ECE9D8, raised edge, vertical track, thumb 22x11 with green ends, Mute check box | about 182x156, white, 8 rows |
| Title bar with top edge | window 30, dialog 29, dark last line #0043CF | 25, no dark line |
| Caption buttons, visible | 21, from y 6 | 19, from y 3 |
| Start menu rows | left 40, right 30 | pinned 42, programs 34, right 26 |
| Text | hard pixels, true bold | smoothed, bold faked by a stroke |
| Dialogs | "?" beside close, focus frame, underlined letters | none |
| Taskbar tab | previews 336x35, rows 21-22 apart, hint about hidden icons | 338x47, 19 apart, no hint |
| Start Menu tab | picture 300x180 of a real menu | 338x177, coloured bars |
| Turn Off | 3 buttons, Cancel 58x18 | 5 buttons, Cancel 78x22 |
| Appearance preview | message box with close only | also minimize and maximize, rough title text |
| All Programs rows | 23 | 22 |
| Tray | no desktop buttons | 1 to 4 (known, xp-19) |

Polish, same form:
1. Control Panel > Sound shows blank-page icons and no mark at the current level. R/cap/cp-row5.png. S. SEEN
2. Right click on Start opens nothing; XP offers Properties there, the natural way to these settings. R/cap/start-rclick.png. S. SEEN
3. Right click on the speaker opens the clock menu; XP: Open Volume Control, Adjust Audio Properties. R/cap/ctx-speaker.png. S. SEEN (what XP shows in 2 and 3 is from memory, no picture)
4. Chat without voice: the field ends about 70 px short, where Send would be. R/cap/chat.png. S. SEEN

## 4. Function

Keyboard: Date and Time closes with Escape, Turn Off with Escape only; Tab and Enter do nothing visible in either. In XP every control below works by keyboard.

| Place | Works | Grey | Pretends |
|---|---|---|---|
| Speaker popup | steps, Mute, slider on release; Up, Down, Enter for rows | - | - |
| Taskbar tab | Auto-hide, On top, Clock; OK, Apply (saved) | Group, Quick Launch, Hide inactive, Customize | Lock |
| Start Menu tab | nothing to change | Classic, both Customize | radio "Start menu" (only choice) |
| Sound (submenu) | Mute, 4 steps | - | - |
| Effects | wobble, lamp, sounds, dark mode | - | - |
| Display | background, position, color, Effects, resolution (sets the scale) | themes, Browse, Customize Desktop, Screen Saver, styles, color quality, Advanced | - |
| Date and Time | shows time and zone | Apply, daylight saving | month, year, day |

Display and Effects were opened, not every control was exercised; those cells come from the code. In XP, Customize (Start menu) sets icon size, number of programs, Internet and e-mail rows, open on hover, and link/menu/hidden for each place. I found no exact picture of it; the option list is in ConfigStartMenu.qml of the sister project.

### Work list, in order
1. Keyboard in all dialogs (2.1). **M**
2. Volume popup as XP: 81x136, live drag, arrows and Page keys, Mute box, Escape or a click outside closes. **M**
3. Button width, captions, "Windows" words (2.3, 2.4, 2.7). **S**
4. Customize Start Menu, working: icon size, number of programs (0-30), open on hover, and per place link/menu/hidden (Control Panel, My Computer, Documents, Pictures, Music, Help, Search, Run). Needs a new `start_menu` settings block; today 6 rows and 400 ms are constants. Leave out Classic, Printers, Network. **L**
5. Right click on Start > Properties; on the speaker > Open Volume Control, Adjust Audio Properties. **S**
6. "Sounds and Audio Devices" dialog instead of the Sound submenu: volume slider, Mute, "Place volume icon in the taskbar", sounds on/off. **M**
7. Control Panel: Desktop and Effects open Display Properties on their tab, no submenus. **S**
8. Volume Control window (master and one column per program). **L**, later
9. Dialog frame: title 29, "?" button, focus frame, underlined letters. **M**
10. Window title 30, buttons 21 visible, Start rows 40/40/30. **M**, after 5.1

## 5. Contradictions for the owner
1. Rule 2 (title 25; rows 42/34/26) against D63 and the brief ("no deviation above 1 px"). XP's 25 excludes the frame on top. Recommend the measured sizes; change rule 2.
2. Smoothed or hard text: no rule says. Recommend hard pixels at scale 1, smoothed above.
3. Lock and Log Off in Turn Off: configuration.md:2375 wants them, XP has three buttons. Recommend three, with Lock moved to the Log Off dialog in place of the grey Switch User, because Lock has no other way by mouse.
4. Cancel 58x18 as XP or a 24 px target (xp-9). Recommend XP's look with a larger invisible hit area.
5. The brief lists Quick Launch and taskbar grouping; both are grey, and I found no decision that dropped them. Recommend grouping later, Quick Launch no.

## 6. Right, must not change
- Taskbar: 30 px, its gradient, Start button, task buttons, tray colours.
- Start menu: 380 wide, two columns, orange line, footer; opens without animation.
- Dialog order, tabs, group boxes, OK/Cancel/Apply; Apply really saves.
- Grey desktop behind Turn Off and Log Off; Escape closes both.
- Yellow balloon with black edge, tooltip, Alt+Tab panel, paperclip.

Not checked: question card, Run against XP's box (rule 13 wants fuzzel), popup without wpctl, frame-by-frame film beyond the Start menu and tooltip. Alt+Tab and Luna desktop menu had no exact reference.
