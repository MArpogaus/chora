# Known, not repaired before 3 January

| Found by | What | Why not now |
|---|---|---|
| rest | The scene is built 60 times a second at rest: 4.5 % of a processor in a headless session | a missed path would freeze the screen |
| clipboard | For 10 s after a click on a node of a look each program that activates itself counts as asked for | old rule of the core, needs a design |
| clipboard | A link for a browser in a region of mc, or hidden under the space of the construct, shows nothing | no place for a mark |
| clipboard | A link without the person behind it leaves no mark in mc and construct | no place for a mark |
| space-two | While a pane, the cube or a cylinder moves, the rooms of the other screens are computed each frame | cost only with two screens |
| input | French digit keys: 76 of 94 bindings of tiling reach | a keymap design |
| agents-api | A client can move a window of tiling for a second; can take the node id of another plugin | needs a rule for node ids |
| desk | The own words of xp stay English in a German session: 330 texts, 27 files | wish, the owner decides |
| faults | Without any font tiling, mc and construct show empty boxes; xp brings its own | a broken installation; the package recommends five font packages |
| mc | The program list shows nine rows and no sign of more, an empty box when nothing is found; the agenda is read only | wishes, the owner decides |
| mc | A muted microphone holds over a restart of the agent, not over a logout | the owner's question on the voice agent |

## construct, from Tomas (12-31, workshop, one and two screens, about 100 acts)
One screen not yet, two screens "not yet, but close". For the owner to decide:
- a full-screen window shows no way out to other programs (only who remembers Super+Space gets out);
- one rule for a click on a window: outside it gives the keys, in "All windows" it flies in, on a second screen it brings the window over. Hanna and Tomas: click = go in.
Smaller: a drag in "All windows" flies in; rows of the key sheet are not clickable there; a new second screen explains nothing; one program with two names (Document Viewer, Recent Documents).
The hints of the walk stay after a window closed (cb3111747): ten of ten times a new person (Mira) saw it.

## outputs, voice
- `display.scales` by monitor, not by connector (the core knows the serial number since group 11).
- Methods to move and close a window in xp and mc; a dead helper says how to start it again; the balloon of xp keeps Stop under the pointer.

## construct, from Mira (12-31, first time, ten closed windows): "not yet"
Deciding for her: after a close the person stands outside, never back in the window used before. Recommended: go back there, as after a dialog. The owner decides.
Smaller: one click gives the keys to a window too small to read there; Alt+F4 does nothing; after Alt+Esc the frame may be on another window than the middle one.

## Text size, from Ruth and the second person with weak eyes (12-31)
1920x1200: tiling and construct yes. 1366x768: both not yet, for one reason: the list of all keys grows only to 108 to 115 percent. Design: pages in the size asked for, only
where the list does not fit. Smaller: the notice of a screenshot breaks "Screens/hots"; power menus name no Esc; in construct only "Volume" leads to the settings.

## Rest, tiling
- xp: dark mode and an effect changed together on a full disk give two notices.
- tiling: the password window of lxqt and xfce fills a tile (nothing but its name sets it apart); on a 1024 px screen the bar was once 1082 px wide.
- A waybar that crashes in a panel started by tiling itself (without its unit) stays away.

## xp, voice agent (12-31)
- xp dies inside a cube of the construct: the cube closes, no window is lost, nobody starts xp again. `retry_cube` in place of `close_cube` starts it (3 of 3), but needs a limit on the
  starts, and an xp that ends by itself still closes the cube.
- xp: the muted badge can stay after the voice agent died; Stop moves up as the balloon grows.
- Voice: "The language model does not answer." shows 2 to 3 s; words of the agent stand without a name in an open helper chat; a sound that becomes no words can show "Thinking" for a moment.
- Tiling: "a window that starts to float leaves the desk visible" (d1ef750d0, 41be06742, 2f15d79b0) was drafted and left out: three repairs in a row. Simple form: ask once, take what comes.

## Small screens, mc, two screens (12-31)
- Text size: the card should say that programs keep their own size; the row of mc moves from under the pointer as the size changes;
  xp at 1366x768: the helper field lies over the window Turn Off, and "Run..." does not find Notepad.
- mc: a click beside the power menu does not close it, and it opens far on the left; an open terminal stays black after the choice of Light.
- construct, two screens: `state.get` says `shown` false for the strip of a window that a click can hit; a restart with a cube that
  stood back puts the person into its face.

## From Vera, Hanna, Paul, Rolf, Ben (12-31, second round)
- mc: an appointment by a click on the agenda; mail says "No mailbox is set up yet." and no next step; the agenda names a file that nothing makes; the
  empty chat does not say what a helper can do; the program list has no sign of more rows and opens far from its button.
- Every look: nothing says which key is "Super". One line in the list of all keys.
- construct: the name under a window is cut at its end, so a long path loses the name of the file; "All windows" looks different each time.
- xp: "My Computer" opens on `/`; a maximized window is no longer maximized after a drag to the other screen (as in XP).
- A full runtime folder: the program list stays open and Escape does not close it.

## xp, from Agnes (12-31, whole day)
- `Win+L` should lock. Display Properties has no way to an own picture, and "Set as wallpaper" of Thunar does nothing without a word.
- The paperclip has no "Hide". A right click on the desktop has no "New". No picture viewer: a double click on a photo offers "Foot Server".
- LibreOffice reuses its minimized start screen for a new document and takes no letters until a click into the page (3 of 3; the keys arrive, so
  probably its own fault; not tried in another compositor).

## Red once, not explained (12-31)
- `gate-construct-wm-pane`: "the outputs of still panes draw: VIRTUAL-1 7, VIRTUAL-2 14", then 5 of 5 green. It wants one quiet spell of 2 s out of two; a clock
  that turns its minute and a hint of tiling could fill both. Next time: note which node drew.
- A frame past the layer budget when the screen in use went during `home` (construct, 1 of 35).
- After a half failed configuration of the screens the way back uses the old output object (the fault of mpv, rare).

## A late window and the keyboard (input, 12-31)
- In xp, mc and construct (from the program list) any new window takes the keyboard from a person who types elsewhere, 4 s after its start as well as 13 s.
  tiling keeps it with the person on another tag. The core tells `asked: false` after 10 s or when the person typed on: the looks could follow it, one rule for all.

## From the random walk of group 11 (outputs, 12-31: xp 1,960, tiling 2,150, mc 2,350, construct 1,516 steps)
- xp lets a window shrink to 1 px of height (its title bar stays to grab).
- construct: `shown` in `state.get` is false for a small pane at the side that a person sees and can click.
- waybar hung once within 300 steps of docking; the watcher of group 12 brings the bar back.

## Paul in mc, last visit (12-31, e6c0f5ec8, fuzzel 1.15.1): "not yet, but closer"
- Gone: the wrong program after the wheel (4 of 4). In work until 01-01: a question beside its program, the pointer on another row after "Text size".
- Program list: far from its button; "18/18" does not tell that nine more rows are below; the grey bar stands on another row than the pointer after the wheel.
- The text size does not reach the programs. For GTK `gsettings set org.gnome.desktop.interface text-scaling-factor 1.25` does it, but for every desktop of the person: the owner's word.

## Rolf and Ben in tiling (12-31, e6c0f5ec8): Rolf not yet, Ben yes with two screens, not yet with the laptop alone
- In work until 01-01: the close button over "Save" of a dialog; a film that covers the window in use when its screen goes.
- Five windows on the laptop: four strips, the window in use has no readable line. Ben asks for a plain button "make this one big" (the key and the layouts exist; he found neither).
- New programs take the big left place and push the letter away. The words "Tile", "Looks", "atlas, listening" say nothing to them.
- The splash of LibreOffice over its own import window. A chora inside another compositor does not end when that one dies.

## The cube over a restart of construct (outputs, 12-31)
- With the installed unit systemd ends the cube's xp with the construct (KillMode=control-group): after a restart or a crash the cube is closed, its windows
  stand as panes in the room, nothing is lost (24 of 24). Without the unit all comes back (201 of 201). `KillMode=process` makes it right (20 of 20), but the xp
  then stays after `systemctl stop` and holds the name `xp` for the next look. Wanted: a scope of its own that ends with the session and with a change of the look.
- After more than 10 s without a construct its xp keeps the windows that stood in the room.
- Under load "windows.float VIRTUAL-1: Resource temporarily unavailable" in the log at a step into a face, no effect seen.

## Two persons with weak eyes, text size 125 and 150 (scale, 12-31, e6c0f5ec8)
| | tiling | xp | construct | mc |
|---|---|---|---|---|
| 1366x768 | Vera: Large yes | Vera: Extra large yes | Karl: Large yes | Karl: Large yes |
| 1920x1200 | Karl: both yes | Karl: Extra large yes | Vera: not yet | Vera: not yet |

- In work until 01-01: title over the column and the date (mc), Power menu by a click beside it (mc, construct), chat and notice over the settings (tiling), the
  row that runs away, scroll bar of Help (xp), two doors of the key list (construct, mc).
- Later: key lists that must fit one page grow only by 1.08 to 1.25 on 1366x768 (two pages or scrolling); mc grows by 1.32 instead of 1.5 there; the path in the
  notice of a screenshot breaks inside a word; no sign of more rows in the program list (5 of 8 reports); "No window to move" among the programs of tiling.
- **Splash screens (12-31):** the core takes the token of a start away at its first window, so the main window after a splash (LibreOffice) comes
  as an unknown start and takes the keyboard, also late. All four looks. The doc line of `Launches::took` promises more.
- **Power menu with a fuzzel before 1.11:** no entry shows at all. Fedora 44 has 1.14.
- **construct:** a notice lies over the settings on very small screens. The key list at 150 % could turn pages in the size asked for, not shrink.
- **xp:** the list of pictures in Display Properties: its scroll bar takes clicks and no drag (same fault as Help, repaired there).
- **Sleep at rest** (`swarm/render-sleep`, 15eefffa6): not on dev before the owner tried it on the laptop. List of what is unproven: in the report
  of the render session of 12-31, in short: real AMD timing, suspend, GPU reset, mixed refresh rates. `CHORA_SLEEP=0` turns it off.

## From the reports of 12-31, afternoon
- Construct: `state.get` calls a pane `shown: false` that is small, at the side or fills the screen on the way into it; the check I3 goes by the rects there (swarm outputs).
- Walk, seed 74: a drag brings the person right against a window that fills the screen, the bars of the walk lie over it.
- tiling: the note of the desk before a screen went is lost when tiling itself restarts meanwhile.
- waybar 0.15 keeps 2 pipes at each change of the theme (SIGUSR2); harmless until about 490 changes.
- Core: `assets.checked_effects` is never pruned (transaction.rs). Construct blocks up to 400 ms at opening the cube (float.rs, ANSWER).
- Core: single `input.ungrab` calls, 555 in one long run; could go in one transaction.
- Sleeping core: no unit test for the rule of two separate screens.
- The tours run only in CI and in the Fedora round: a new helper program or method shows there first. `demo/tour/gaps.py` alone does not find a method that only the running look names.
- Construct (Tomas, 92147db12): the start picture of LibreOffice takes the view 0.4 s after Return, nobody has the keyboard until 2.0 s; 12 of 14 words typed on were lost.
- Construct: the sign "Step back" goes after some seconds and nothing brings it back; a double click in "All windows" sets the text cursor with its second click;
  after a close the frame can be on another window than the one used before (3 of 8); two empty screens with one document out of sight, only "H" helps.
- mc, page 2 scrolled down at text 150, then "Large": the first line is cut through its upper half (build.rs 120 to 130, limit to the end of the page after rounding to lines).
- mc at Extra large on 1366x768: no date on pages 3 and 4, the column is hardly larger than at Large.
- tiling (Milan): a window of a running program that knows no start opens on the tag in sight and takes the keyboard (Inkscape, New Document clicked, then another tag). A rule
  "to the tag of its program" would hide windows opened from a terminal: think first.
- tiling: after a click on a program's own X the next window slides under the pointer; a second click after 0.35 s closes that one too (4 of 4).
- tiling: a window that will float gets a tile size first, Inkscape's welcome window grows by 40 px with black corners (3 of 3).
- tiling, wish of Rolf, Ben and Milan: a new program does not push the work aside (a calculator gets half the screen). Ben: a button that makes a window big, a row of the open windows.
- xp: a task button is called "org.inkscape.Inkscape".

## LibreOffice and the start of a program (measured by construct, 12-31)
| Window | At the first commit | At the first picture | Token |
|---|---|---|---|
| start picture | app_id "soffice", no parent, fixed unknown | 80 ms later: 644x236, fixed; gone after 70 ms; on the first start of all a second one 1.3 s later from another process | yes, spent here |
| document window | app_id "libreoffice-writer", another process | not fixed | none |
| password window (GTK3 stand-in, no pinentry tried) | no parent, fixed unknown | fixed | none |
| About box, "Welcome" box | parent = its window | fixed | none |
So the parent tells a dialog at once; a start picture and a password window differ only by the token. The document window comes from another process, so
a rule by process does not find its start; a rule by "the started program's picture has just gone" would.
- Construct (Mira): the "Welcome to LibreOffice!" box hides behind the full Writer window on the first start; no notice when the document window comes late;
  from the fourth pane on (1280x800) a new one stands outside the view and nothing says so; title bar pale with the keyboard, once, not seen again.

## mc, second wave: Ruth (bookkeeper, Windows for 20 years), 12-31, 92147db12d
"Not yet, but I am closer than at noon." 180 acts on one and two screens, no typed text lost. The reasons:
1. The text of the chat cannot be selected or copied (the chat program); the old clipboard then went into the note.
2. A photo did not open: Thunar offered no picture viewer, Firefox said "already running, but is not responding". The container has no viewer and runs
   as root. NOT EXPLAINED: to try on 01-02 with the packages of the install list (install or faults).
3. (repaired, 26a3d8531) A window did not go to the other screen by its title bar.
4. The page list names the program only ("Writer" twice), not the file nor the screen. 40 to 60 lines. Paul and Vera wished it too.
5. The microphone listens from the first minute (question 2 of the hand-over).
- A German session is half English in mc: "Mute mic", "Helpers", "Chat", "Notices", "Close window", the page titles. 60 to 100 lines.
- agenda.sh, called alone with Emacs, still sends more than 4 KiB. With the column hidden the open chat covers the end of the date.

## Slow starts and Paul's third day (programs-space, 12-31, 92147db12d)
A client that writes down which window got which word, words every 0.9 s. The first window of a late program (4 s, 12 s, also full screen) is right in
all looks, every try: 46 of 46 while typing (mc 24, construct 12, tiling 6, xp 4), 10 of 10 fast starts, 19 of 19 when the person waited. Wrong: the SECOND window of a late program (mc, tiling, xp; construct right) and
GIMP's splash (mc, construct): both ordered from the xp session for group 19.
- Construct: when the person waited, a second window with a late parent gets no keyboard, its first window keeps it (3 of 3).
- Paul (mc): "Not yet, but closer again. My real work got done." 1 larger text does not reach the programs, and Settings does not say so; 2 no way found
  to see two programs together, "All keys" names none; 3 a starting program pushes itself before the writing (above).
- Page numbers swap when a splash goes (GIMP 9 and FeatherPad 10, then the reverse). The footer beside a question repeats the head of the page.
- The second click on "Text size" is safe within 4 px of movement only; the pointer mark meanwhile stands on "24 hours".
- GIMP 3.2.8 is the reverse of LibreOffice: the splash comes without the token of the start, the main window with it after 7 s, "Welcome" (parent) without.
- Plan of the xp session for GIMP (60 to 80 lines): the core looks up the token in /proc/PID/environ of a new window without token and parent; while that start is open it
  tells the look the start and the true `asked` in a field of its own, not `token` (mc and construct use that one up for the place of the program).
- Log out, Restart and Shut down do not wait for programs with unsaved work; the question says that it will be lost. A real wait asks each window to close first.
- A program that asks for full screen on another screen after the flight ended: the window before goes back to the room (needs a new field in `Flown`).
- mc with the chat open: answers to keys wait too, and can pile up while a person chats for long.
- Tiling, from Una, Beatrix and Jon (each yes at the end): docking while the window in use belongs to a tag that the monitor does not show takes it out of sight; no way out of
  full screen with the mouse for a normal program; "pdf" in Apps shows an empty list though Return starts the right program; "No window to move" stands there like a program;
  seven windows on the laptop are strips without a line of text, and the bar has no list of windows; "Tile left" has the large window on the right; the words "tag", "Looks",
  "atlas"; a floating window resizes only with Super+right drag, not at its edge; `wl_surface.leave` comes after the global of a screen is gone (no harm measured).
- OPEN, cause unknown: once in the CI (1c1e1997d) the first click on the clock of xp opened no Date and Time within 1.5 s. 140 clicks in fresh sessions (40 under load) opened it
  within 67 ms, and over 100 tries here too. `tests/gate-xp-readable.sh` now waits 12 s and prints the time: the next red tells a late click from a lost one.
- Rolf (tiling, not yet): the text size does not reach the programs and the row does not say so; no choice where a new window goes (his letter is pushed aside by each new one);
  up to three crosses close together; the settings card wanders left. With the chat open the letter keeps its lit frame; the warning at Log out is paler than its buttons.
- Construct: the full screen button of a video in a window that is only clicked in the room fills nothing until the person flies in (clients, 4 of 4).
- xp: 60 windows of one program cover the one in use, and two presses of Alt+Tab do not reach it (1 of 1).
- Tiling: key list and chat both open, then `choractl set appearance.text_size 125`: both close (6 of 6); the chat should close for the list. Not reachable from the settings,
  which replace the list. Probably `beside_chat` (overlay.rs) redraws the sheets from within a redraw.
- xp: `hud-figure`, the box of the paperclip, takes clicks wider than the drawn clip; on 1366x768 at 1.5 it takes those on the lower arrow of Help (5 of 5). Belongs to the
  question about the clip in the hand-over.
- mc, German: the question of the power menu covers the first words of some rows of "Tasten" at text 150 while it is open.
- A plain second window (no parent) of a late program, reached and closed: xp gives the keyboard to the window typed in before (it keeps no process of a window), construct
  leaves the person in the space. tiling and mc are right (tiling-7).
- Text that arrives without key presses (dictation, screen keyboard, input method) counts as waiting for a late window, which then takes the keyboard (programs-space, 12-31).
- mc: "All keys" names nothing that Paul understands for two programs side by side; the footer beside a question names the same page (4 of 4).
- mc: with the column hidden, a click on the card of chora-notify does not go to the page of the late window: chora-notify tells no plugin of a click (mc-late).
- mc: who leaves a modal box for its document by a turn of the page still types into nothing; the core does not tell which dialog is modal (mc-late).
- A picture that a program shows while it loads has the keyboard for 0.2 s; a word typed then is lost (2 of 13 runs). Nothing tells beforehand that a window is one.
- tiling: Rolf does not understand "1 ... 9 Floating" that shows while he drags a bar; 2 s on the dots show no word ("Drag to move").
- A window is judged when it is created and takes the keyboard when it shows, 0.2-0.4 s later; who begins to type between the two loses the words to it (3 of 72 warm starts). Judge
  again when it shows (xp-9, gap B).
- construct: a program from an external launcher or the terminal key is not in the kit's list of starts, so the window after its picture is judged as before (xp-9).
- tiling: two late programs keep both red frames until the person goes to them, so red does not tell which is new; on a narrow window the X of chora and that of the program stand a few
  pixels apart (Rolf).
- FIRST WORD INTO THE PICTURE (Vera's yes to xp hangs on it alone; xp-10 measured, no code). 40 of 40 pictures say `fixed: true` in the surface.changed with their first size (Writer
  644x236 after 0.05 s, lives 0.1 s; Inkscape 700x243 after 0.01 s, lives 0.5 s); foot and galculator are never fixed, but Inkscape's real window after the picture is. Every look
  commands the keyboard already at surface.created, so none can know. Plan: (a) core: `pressed_ms` also in surface.changed with the first size; (b) kit: one answer "now / not yet /
  aside" for a window of a start, asked at creation and at the first size, the window after a picture is never "not yet"; (c) the looks one by one, tiling first, each with foot
  typed ahead as the guard. Serves also the window that is created before the first key and shows after it.
- construct, light theme: "Drop a window here" on a seat of a cylinder has a contrast of 4.44:1, the guide wants 4.5:1 (soak 5074, round 46).
- Reads of the scene per event, the pattern that held construct up: `check_fill` (construct, cube/construct.rs, the whole scene after every event while a new cube waits for its first
  picture) and `look_gone` (xp, startup.rs, `kind:group` at every client that goes).
- construct: when a look does not answer a give key within 2 s (seen once in 80 rounds under load), the notice shows the raw text "socket: Resource temporarily unavailable (os error 11)".
  Words of a person instead, and say when the window did move after all.
- tiling, xp (read in the code 01-01, not replayed): a late window takes the keyboard on an empty desktop, also from a person who types there without noticing that no window has the keys
  (`lifecycle.rs` `comes`: aside only with `in_use`). Paul lost a book that way in mc: the first space pressed the default button of the program that came. mc hears the keys of its pages and is
  repaired alone (swarm/mc-6); tiling and xp do not hear them. Plan: the core tells in `surface.created` when a key with a text last reached nobody (beside `pressed_ms`), the kit judges for all.
- tiling, "Extra large": the target of chora's dots and cross reaches over the upper third of the program's own minimize and maximize buttons (1366x768, GTK header bar, 2 of 2). At 100 % they are clear.
- Construct, a face: Super+T with a terminal that needs more than 1 s takes the keyboard, as xp hears nothing of that start (outputs, 01-01; foot is faster).
- **A start picture that stands 1 s or longer** (outputs, 01-01, live on c77821bca, all four looks): shown 0.88 s is right everywhere; shown 1.2 s and 3 s, who types after the picture loses the
  keyboard to the window in tiling, xp and mc (xp and mc at 1.2 s also who types before it). A rule in the kit alone is refuted: "picture, words elsewhere, window" and "viewer closed, command typed in
  the shell, window" are the same input to `Starts`, and the second must get the keyboard (seen live in tiling with the prototype: it did not). Design: `surface.destroyed` says whether a press went
  to that surface while it lived; a window that went without one was a picture, however long it stood. A close by the look's own key or title bar counts as a press. Belongs with the word on text keys above.
- **A window that goes back into a face of the cube flashes at xp's own first place** (construct, 01-01): give, xp shows it at its cascade place, `window.move` comes 60 ms later, right place after 0.06 to
  0.13 s, under load up to 0.5 s. Nothing is lost; it made gate-construct-drop red once (the gate waits for the place now). Repair: xp takes the place before the window comes (`window.move` for a
  window that it does not have yet, kept for a short time), 40 to 60 lines and a sentence in api.md. Beside it: `placed_back` in the construct drops the error of `place_on`, `put_in_face` tells it.
- Construct, a drop onto a face: `place_on` waits 2 s for the answer of xp; a later answer counts as a refusal, and the notice says "XP took the window but not onto that face: socket: Resource temporarily
  unavailable", though xp moves it a moment later. Seen once in 7 loaded rounds (construct, 01-01). A late answer is no refusal, and the text of a socket error belongs in no notice.
- construct: the words of the top bar over a bright face have 4.9 to 5.4:1 instead of the 7:1 of our guide (2 of about 1100 rounds of long-runs). Rule 19 of
  `docs/construct-style.md` (the tint rises to 0.84 over a bright place within 240 ms) is not built. Small form: `strong: true` in `doors.rs draw`, but then the bar is darker everywhere: a question of looks.
- construct beside mc on another screen: as a cube closes, a window of a face can go to mc instead of the room (the construct's own try is refused in the log); nothing was lost in the one case seen (outputs).
- tiling: on the tile of Firefox the buttons of chora cover a strip at the top of its × (13 %) and of its tab search (17 %); both middles are free (scale).
- tiling, unexplained: in the film of 01-01 05:37 a click on Apps and a word one second later lost three letters ("fro"). Not seen again in the same film at 08:15, the tours of
  groups 25 and 26, nor in 18 measured opens: 50 to 105 ms after the key or the click, cold or warm disk cache, at most 214 ms with six busy processes. Look at what else ran if it comes back.
- **First wish of Vera and Anton (tiling, "Extra large", 1366x768, both yes on e85a696b6):** the list of all keys in the size asked for, by pages (design above). After it: Keys closes the chat
  and Settings does not; Apps shows 9 of 17 and no sign of more; two windows beside the chat are about 350 px wide; with the cursor in the chat the coloured frame stays on the window (Rolf too).
- mc (Paul, e85a696b6): letters typed on a page are gone without a sign, he noticed at his next look (a page takes no text, by design: say so once in the footer?); the notice of a late window
  goes after 10 s, and a click just then misses it (let it stay until the person was there or the window is gone); no two programs side by side; the footer shows "<- 8 Rent Book" while one is on 8.
- construct, three screens: when the first screen changes its size and the look of another one is busy right then, a free screen can stay black (its old claim lies over two screens).
  Only with a stand-in, 3 of 40; tiling and mc 0 of 40. Draft ready and tested: d5ed940c + 4efbaa12 on swarm/outputs-9 (asks for the claims every 100 ms for up to 10 s). Kept as `repair/january-old-claim.patch`.

## Screens come and go: end report of outputs (01-01, builds ad1062052 to d725644e, about 29 walks, 15,700 steps)
Seeds replay with `tests/walk.py LOOK --seed N`. Without `--output` nothing was lost for good, except seed 853 (repaired, 34a9f207b).
- construct 701, 703: a turn to portrait leaves the window one types in out of sight. 953, 804: `Super+Alt+4` does nothing after a restart of the construct. 850: a late window on the
  cylinder turns it while the person types in a seat. 300: `Super+T` in a face with a terminal slower than 1 s. 500: the construct flies into a window that a dead guest gave back.
  601, 800: the window of a face goes to mc or tiling as the cube closes. 900: a give to xp is refused while xp has no claim; the window stays.
- xp 301: a window can shrink to 1 px.
- Only with a second look and `--output`: xp dies under a person on its desktop and nobody has the keyboard (851; how long is not measured); `Super+Alt+4` beside tiling after a start
  picture, and the next words reach nobody (901, cause not looked for); a click on the bare desktop of mc or tiling leaves the keyboard with the walk of the construct.
- Never tried: a real screen or cable, a monitor that sleeps, mc with its screen removed and added again.

## Last installation from nothing (01-01, 9cac437ac)
Install, update with the session open, downgrade, removal and all four looks: right. "Firefox is already running" was the test rig: `tests/persona/session.sh` gives each
companion a session bus of its own (`dbus-run-session`).
- xp: for a file that no program opens, say "No program opens this picture" as `open.sh` does, instead of "ended without a window". The Log Off box does not warn that unsaved
  work is lost; the menu of tiling does.
- construct: a picture opened from a terminal in full view stands beside it unseen, with no sign until `Alt+Esc` (seen once).
- Without the program `file` a picture opens in the browser; `file` could go into `recommends` of the RPM.
- Never tried: secureblue itself (the update was tried in a bootc image of Fedora 44 without SELinux), a real login screen, a GPU, suspend, Arch.

## Two looks side by side: last replay of faults (01-01, 9cac437ac)
- **mc dies and starts again beside another look: its windows and the keyboard go to the other look.** `start()` removes its old root with its last claim, the core frees the
  windows. A tested draft keeps the claim in a small group meanwhile: `tools/swarm/repair/january-mc-restart-beside.patch` (applies on af832ef90; not run live: mc alone on
  one screen). Not taken on 01-01: it changes each start of mc for a case that no session starts by default.
- mc that never comes back: after 14 s its window is with xp, and takes the keyboard from the window in use.
- At its start the construct takes screen 1 although another look claims it, until the person goes to screen 2.
- mc dies while its key list or its settings are open over a program: after the start the page has the keyboard, not the program; the next word is lost, Return goes
  into the program. By reading: `note_keys()` (mc `screens.rs`, f9182756) notes the page although it only borrowed the keys for the list. Idea: note no page meanwhile.
- **A look that dies at each start shows a black screen and no word why**, in all four; the service tries again for ever (seen in a login with the settings file that e9a109a52
  repairs). Idea: after the third death in a minute the helper or the notices say which look, and where its log is.
- mc: a screen goes while mc is dead, and its program is not in sight, the Agenda is (1 of 1). A font name of 5000 letters leaves the keyboard with a hidden page (3 of 3).
- tiling in a login, once: a light wallpaper under a dark bar after 9 kills. Not seen again.
- Not known: whether the terminal key says that `foot` is missing; no message was seen after 2 to 6 s.
- End report: about 180 sessions and 18 logins, 4 reds, no window closed, no saved work lost. Most cases ran once for each look, so a rare race can be missed.

## Every valid setting alone (faults, 01-01, about 1950 files, each by a reload and by a fresh start)
None kills a look or takes its keyboard. Every example of the docs is taken. What is left:
- construct: the example with nested sessions in `docs/configuration.md` ("Window managers in panes") opens both windows, never in its panes, which wait for good (2 of 2).
- tiling: `tags: 5` alone, or any number below 9, is refused (MOD+6 names no tag), and with it every setting of that file. The notice is clear; the docs only say "at most 16".
  mc: the same with `presets:` without the preset `desk`. Idea: drop the keys that point nowhere, and say so.
- construct with the assistant off: a word typed right after `Super+a` is lost (1 of 1).
- Never tried: two keys together, `hud.yaml`, whether each value looks right.

## Left behind in the code by the last groups (judge, 01-02)
- construct: `hear_the_node_elsewhere` (`scene.rs`) asks the core again for the node with the keyboard, which `held_by_another_look` (kit, `wm/focus.rs`) asked in the same start: one question.
- kit: `FakeCore::record_subscribed` (`testing.rs`) has one user, a test of xp.
- Four tests build the scene "another look has the keyboard" by hand: one helper in the kit's test tools.
