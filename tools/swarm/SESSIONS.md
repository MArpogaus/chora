# The sessions of the swarm (started 12-30, 18:37 to 18:58 UTC, on 9f90837cf)

Repair (branch `swarm/AREA`): input `session_016iS3kPARLvNjiWnzTFaeL5`, outputs `session_016iS3kQhoVrjCzcQBE6EnhB`, render `session_016iS3kLQGD1C62cT9srfr6U`,
ipc `session_016iS3kLeZB7SqfWNsJxXtVY`, session `session_016iS3kQUFuxjBxsY7cnvVBg`, tiling `session_016iS3kMbn2bX5p5pmavbjF9`, xp `session_016iS3kMQBkyqU5AHg2ucZ6j`,
construct `session_016iS3kM3P7T8Kv31q8kzbBt`, mc `session_016iS3kLveoarH7AZrUpVkqj`, services `session_016iS3kLmcaprE25AMCDSnqW`, text-size `session_016iS3kPXLBPLGkNnFkrTUeT`,
space-two `session_016iS3kPFYQvmPdwJU3J1ELs`. Since 20:00 on 2d46217bb: clipboard `session_016iS3kLXMqnDwbtMrXGwhUf`,
rest `session_016iS3kLvLTUdEjvzUTtC8Du`, desk `session_016iS3kQK9ygWpzrUACLzcZS`.

Test (report by message, no branch): tiling-day `session_016iS3kPkPFmgnNqLFZgbLFi`, programs-flat `session_016iS3kNrMA2EbEJccZvyTec`, programs-space `session_016iS3kN7jq9c4oL9HfmUMHQ`,
faults `session_016iS3kPwbSiVwDhD9HG54xp`, install `session_016iS3kQixxazyaAPM8KpFdY`, long-runs `session_016iS3kMGFmrevDXu8NNRnNm`, clients `session_016iS3kLL2wvsXCtScuZKFUQ`,
scale `session_016iS3kPAgTtgyqeGeJPCYdS`, agents-api `session_016iS3kMA2DoDtuQAgViT9gh`, performance `session_016iS3kMpiQCLr5LdjTnwhgw`.
The day in xp and in construct is done by their repair sessions (construct: Tomas, 12-31); mc-day follows on the repaired code.

How a draft gets in: fetch `swarm/AREA`, read every commit whole, tests and docs too (check: `unread.py RANGE`, lists each line that no tool result showed), cherry-pick onto the session branch in small groups, its tests and gates here, CI, `tools/to_dev.sh`.
Order: session and ipc (lock), input, render with tiling, outputs, xp, construct, mc, services, then text-size, the second screens.
At the end: archive the sessions, delete the branches `swarm/*` (owner's yes of 12-30 covers these branches only).

Groups: 1 = 507dab94f, on dev, green. 2 and 3 = 2d46217bb on the session branch: red in the CI for two real causes: the margins of the key
list of tiling (repaired in 5) and menus in a clip that made each frame 13 % dearer (`watchdog-starved`; repaired by a6de70559).
4 and 5 = 03f18e76c, with a6de70559 on top: branch hold/g45, local. 6 = in wt/rev, picked, not built.
Run the ratchets after each combination, before the push. What runs per frame is measured: `cost.sh`, old against new, at most 2 % dearer.

All drafts of the areas are on dev (groups 1 to 23) or left out for good. Open branches: `swarm/construct-back` (question 8 of the hand-over) and
`swarm/render-sleep` (question 10); both wait for the owner, nobody works on them. What was found and not repaired: `findings/january.md`.

On dev since 01:22 (12-31): groups 1 to 7 = **6832d8245**. **Group 8 = hold/g8 = 568e0b2b0**, on the session branch: input, xp, rest, desk-2, tiling-2, repairs of mine.
**Group 9 = hold/g9b** on it: merges of construct-2, mc-2, space-two; the twelve link commits of clipboard; still to come: `asked_for` with the other screen (`/tmp/xr/link2.py`), text-size.
All sessions stood from 23:21 to 01:33: 5-hour usage limit. At a limit: look at `list_sessions` (children), status failed, and wake them by a message.
The bar gates (tiling-bar, -doors, -spacing, -bar-spec, doors) are judged in Fedora only: waybar 0.9.24 of this host names no output and prints the letter L.
New areas since 22:46, faults only: render: one draw list per frame; outputs: a random walk over screens; ipc: the update from rc.3 and back (retired keys are ignored and named: my decision);
session: each sentence of the docs tried; services: a day with the agent; tiling: replay of Beatrix and Una. Left out for good: clipboard d914d746, c4e8f22b.
Some sessions may push only their first branch: they merge the base into it, without force.
For the live check of the owner: two screens with printing windows (space-two: +71 % per frame against a black second screen; shaders went once with the normal frame limit).

## What was taken without being read whole (judge, 12-31)
"Every commit whole" was not true until 12-31 04:50 UTC. Of 386 commits after 9f90837cf, up to the draft of group 12, 120 had lines that this session
never saw: 2,232 lines, most of them tests and docs, cut at the limit of the output or left out by a filter. All were read on 12-31 before the
next push to dev; no fault in them. The largest: e42a1a2b4 (298 lines, mc on two screens), c85eab36a (208, all windows), ae11de051 (114, docs), 8e10fa735
(110, gate for two screens), 8e8cf9b03 (nesting), 30925affd (87, old voice settings), c23d69c2a (81, gate of mc), 1d424dbf7 (72), f83298bb9 (73, docs).
The branch of the text size (group 13) was read without its tests and docs too: 242 lines and what its merges wrote new, read on 12-31 up to 3af2804fb.

On dev already (63 commits, 470 lines): a55084f6c a867bc3fb 94e729bd2 679cef248 cae6d06dc 6fbb6118d eb49f488e 62682ff0a 40ad1c7a4 f8324cd8f 1c85b8994 989aa0011 ee7266b9b 887efb4ea fe286e128 a59b89000 761958721 3187e9689 e37437fa0 b353b0597 f23dd4417 db5f2126e 3799157c6 121a1a8d3 aa3ddd0eb 1d424dbf7 759c9a7d0 c36b00671 d4cd0617b aa5c4b873 fbf143dce d7f1a142e bc38ca945 a5b2e6ca3 aeee8bafa 72c6a0943 decf7a5e9 2fe13b02b 421958194 898e7c81c 65dab0a2f e3e716fa0 44f9280a8 10bb4453a 98a46b0bc e03ba05b2 bf2c2f1e2 69770347b 4c246a608 d2c996036 a1d9171fe 4fffd3695 a6efb7f6a 69cecc0c3 bb6cb2114 dc100c7ae 023179577 9f59b067d eadbf2388 0810a5331 5b353f34c 2d46217bb 8e8cf9b03.

In groups 9 to 12 (57): 871c59948 4edb2a1fc 5486bcb5d 5f974187c fb9b03467 24a2f3491 0f1d09ef0 225ee16dd df21d554e ecddbe528 55914ecb5 2d3bc7fc9 6ac77664c f83298bb9 ae11de051 9bd700f4e 558a86860 30925affd fb9cd14b8 c89253083 99dc7ea46 04a2c2e36 1691e04e4 a4c998c50 3c33bcb3c 592b5b791 8b1e633bb f218cc963 4d04147e8 367236244 c55a21c9d fe05a5f00 d6de585e7 0e59baa5d 7f825e11a 37a95c4dd df4759d70 381a54fb5 81d814cde ef6c65306 f8ce29c0b 616e01ac4 c85eab36a 3dd1de08b 083562168 c20ad7e27 fdae7b721 50813f87f c399e2ea3 92c78535e c23d69c2a e42a1a2b4 8e10fa735 510848eff 36069aa32 742d74f0a aa37b02aa.

## Orders of 12-31, 09:40 UTC (group 18; base dev e6c0f5ec8, xp and outputs on c2a1df24c)
- Late windows, one rule (start over 3 s old, `asked: false`, a window in use: no keyboard, no view). Kit: ecc1fbb97 `late`, 957a98f44 list tells the start (both
  swarm/mc-3); xp: `took`, `told`, core `asked` up to 5 minutes. All four looks, then programs-space replays both directions.
- tiling: first the close button over "Save", then the film that covers the window in use. xp: b784c2216 onto c2a1df24c, scroll bar of Help.
- mc: late, dialog page beside its program, rows of the key list. construct: late, Super+comma in the list, then two gates (k2a, wm-pane).
- text-size: row runs away, title and date in mc, chat and notice over the settings. services: Power menu closes by a click beside it (mc, construct).
- outputs: walk of construct, seeds 51-62 by hand, 71-78 with the unit. render: sleep at rest (not to dev). All drafts by 01-01 14:00, last 20:00.
- Replays on one SHA of 01-01: programs-space (slow starts, Paul's two), programs-flat (Rolf), scale (1 to 4, 11), construct (Tomas, Mira), tiling (Una, Beatrix, Jon).

## Orders of 12-31, 13:30 UTC (second wave; base 92147db12, tip of the session branch)
- programs-space: slow starts, dialogs in mc, Paul. programs-flat: Rolf, Ben, a new person each in xp and tiling. scale: points 1 to 4 and 11, Vera, Karl. clients: late and bad clients.
  long-runs: F3, F3b, F2, then 90 minutes each. All only report, last 01-01 16:00 (long-runs 18:00).
- construct (Tomas, Mira; swarm/construct-6), tiling (Una, Beatrix, Jon; swarm/tiling-6), mc (mc-day; swarm/mc-5), outputs (seeds; swarm/outputs-7): may draft, last 01-01 20:00.
- F3 and F3b of the long runs: repaired by fdae7b721, on dev since group 9 to 12.
- Rest: input, render (swarm/render-sleep waits for the owner), ipc, session, xp, services, text-size, space-two, clipboard, rest, desk, tiling-day, faults (01-02), install (01-02), agents-api, performance.
- Found by clients at 14:02 on 92147db12: J construct, a new window takes the keyboard from a clicked one (construct, first of all); I, the second window of a late program
  takes the keyboard in tiling, xp, mc (xp session, in the kit, swarm/xp-6); K, xp and construct ignore the screen that a full screen names. After it clients replays these.
- construct also prepares swarm/construct-back (question 8 of the hand-over); not to dev without the owner's yes.
- Found by scale at 14:05: A tiling, the chat lies over the key list (tiling, swarm/tiling-6); B kit, a click beside a menu within 400 ms is swallowed; C mc, the time of a hidden
  notice runs (both services, swarm/services-4). J of construct: D116 is turned round (my word). Then scale and clients replay.
- Found by programs-flat at 14:07: N1 (tiling, mc: a start is forgotten at the picture window of Inkscape), N2 (xp: a late window shuts the Start menu), Help of xp on low screens:
  xp session, swarm/xp-6, with I and K. N4 the cross on a password window: tiling. Users: Ben yes with two screens and now with the laptop alone, Rolf, Milan (tiling), Vera (xp): not yet.
- construct, 14:22: J f946664a9 and K d50c88f7e on swarm/construct-6, 39 gates run there before its push. Mira, second evening: not yet (words lost after a close: question 8; LibreOffice).
- Group 19 = hold/g19 on 92147db12: 92a2f8c0f (Help of xp spoke of a cube that is not there). Films of group 18: all 153 stills looked at, no other fault.
- mc, 14:37: swarm/mc-5 (five repairs) read and taken: 57aa01986..44ca34d5c, with 39caf21a1 of mine (ratchet). A drag from mc into tiling and xp by eye: asked.
- services, 14:46: B and C read and taken into hold/g19 (a230efc93, b5b93ad39); the notices behind the lock ordered (last 01-01 12:00).
- programs-space, 14:54: second wave done, replay of the second window and of GIMP when a SHA is there; rests.
- long-runs, 14:49: nobody has the keyboard in construct (r69, r114 of seed 5031). Three holes proven live (gate red before, green after) and closed in
  e8bbcb6c6: step into a face from a window of the space, a noted window that closed, the cube closed in use. r69 may have a second cause; two long runs on 1c1e1997d ordered.
- services, 14:58: db2abf160 (a notice behind the lock waits) taken as 1c1e1997d. mc, services rest.
- 19:40: GROUP 21 = d68ae4c43 on the session branch and hold/g21, six commits on 306167710: outputs-7 (2), tiling-7 (2), xp-8 (2: a menu opened after a start stays, 30 of 30
  against 0 of 30; LATE is 1 s, 240 of 240 live; 3 s stay after a picture that the person waited for). Conflict in xp's wm/tests_moved.rs: both tests stand. CI and the round
  (/tmp/xr/g21a.sh, then g21round.sh) run. xp and tiling rest. Then the SHA goes to programs-flat (A, B, Vera, Rolf), long-runs, clients.
- 01-01 07:02: GROUP 26 COMPLETE = 73174b375 on the session branch (CI, local round `/tmp/xr/g26round.sh` running); scale tries G, the bar and Vera again until 11:00.
- 01-01 06:50: group 25 alone does not go to dev: local round all green, CI red only in gate-construct-drop (the gate looks too early, construct drafts swarm/construct-10). GROUP 26 = hold/g26
  a826cbd4a (two of outputs) + in wt/fix, patch `/tmp/xr/g26-titled.patch` and later edits: no button of chora in a maximized window with its own title bar, its own size in a tile (scale: G closed
  the program, 3 of 3); the short bar says only the state of the helper (power sign pushed off the screen) + construct-10. Then reach.py, CI, dev, scale and Vera again.
- 01-01 06:25: GROUP 25 = bf3071ea8 (hold/g25, on the session branch, CI running): 71757e56d mc (a late window leaves the words typed on a page), bf3071ea8 tiling (sign of a hidden window on the
  short bar, click brings it back). Local: `/tmp/xr/g25round.sh`. Then measure the program list with a cold disk (the red of the film of tiling). scale: F again and Vera again, until 14:00.
  Films of group 23 (take-24): 172 stills looked at, no other fault. Paul's yes came before the repair and without knowing of the lost rents.
- 01-01 05:45: scale: cases 1 to 4 and 11 hold; Vera at 1366x768 "Extra large": mc yes, tiling not yet: a window hidden by its own "-" leaves no sign on the short bar. Found besides: a click on
  "1 hidden" goes to the next layout, its tooltip promises the window. Repaired in group 25 (method `restore_minimized`, layout.sh short|click). The films started again 05:32 after a restart of the container. Tiling: 33 stills looked at, one red: the list
  after the click on Apps took over 1.2 s to open, three letters typed at once were lost; measure with a cold disk.
- 01-01 05:28: mc: Paul says YES, and lost work on the way (typed on the Overview, the late program took the space). Draft swarm/mc-6 allowed, in mc alone = group 25.
  Films of all looks running since 05:27 (target/take-24, `/tmp/xr/films24.sh`, stills with `sheet24.py`).
- 01-01 05:30: GROUP 24 is on dev (305d43a5c); the clippy ratchet costs 21 s in CI. `to_dev.sh` refused it once for 6 lines that a formatter had changed; read, then pushed.
  dev's own run on c77821bca: 51 of 51. Orders until 14:00: mc (Paul, last word), scale (weak eyes in tiling and mc at 1366x768, "Extra large").
- 01-01 05:05: GROUP 23 is on dev (c77821bca, 04:50). construct-give, final: 180 rounds, no gap; loaded median 2.2 s (before 6.2), quiet 1.2 s (2.8). long-runs: 3 h a look on c77821bca until
  18:00; outputs: walks on it until 16:00. GROUP 24 = 305d43a5c (hold/g24, local): one StartsHere, the clippy ratchet in CI, corrections of the walk; pushed when dev's run is over.
- 01-01 04:30: long-runs, end of round 3. XP does not leak: the heap rises in the first fifth of the hour and then stays (52.3 to 52.6 MB over 66 rounds); each of 46 kinds of act alone
  levels off. Group 20: 787 rounds green in four looks. Walks: one real fault (tiling-chip after a restart), repaired by 6e1ef0502. Three corrections for the walk itself: wait 12 s
  after a look goes (GRACE is 10 s); `--shm-size=1g` in tests/fedora.sh (swaylock dies by SIGBUS with 64 MB); measure the frame, not the content, in `in_reach`.
  CI of c77821bca: 25 of 25.
- 01-01 04:15: cause of the late window (construct session): with two screens construct read the whole scene for every client that left, each `choractl` too, so its queue grew by seconds;
  since aa37b02aa, on dev. Repaired in c77821bca (before 4 gaps of 10 under load, after 0 of 6). zbus: 19 gates and xp e2e green in Fedora. GROUP 23 = c77821bca: CI runs, and
  `/tmp/xr/g23b.sh` (18 gates around construct, 4 hotplug, its tour). Then to_dev.sh.
- 01-01 03:55: CI of ea351be91: 24 of 25; red `matrix`, cell "mc construct key": the window came to construct 5-6 s after the key (16 CI runs green before; zbus does not run there).
  ORDER to construct: loop the cell on ea351be91 and 2da6acc5e, find what stands still, `swarm/construct-give`, first word 06:00. No dev before the cause is known or the limits of the search.
- 01-01 03:40: CI of 73e332c5f red in `deny` alone: RUSTSEC-2026-0752 of today (deadlock of a D-Bus service in zbus 6.11; dev has it too). ea351be91 takes zbus 6.12 (chora-notify, 61 tests
  green). Package of 73e332c5f good (1.7482, four looks start). Running: CI of ea351be91; `/tmp/xr/zb.sh` (Fedora build and the 19 gates with notices, xp e2e). Then to_dev.sh ea351be91.
- 01-01 03:20: ROUND on de6c833f2: docs 0, 4644 unit tests and the known foot test; 70 gates, 4 hotplug, xp e2e, 4 tours all 0; cost 58.0 to 58.2 ms. The clippy ratchet was over by one
  (a test helper of xp-9; neither hook nor CI sees it, only g23a.sh): 73e332c5f repairs it, test code alone. Its CI runs, then to_dev.sh 73e332c5f. Package of hold/g23 is built beside it.
- 01-01 02:00: soak of group 22: xp 5073 green (175 rounds), but the core grows +210 kB heap and +1139 kB mmap per 1000 acts: ORDER to long-runs, the search of mc for xp on de6c833f2,
  until 18:00. construct 5074: 156 rounds, one red: "Drop a window here" on a cylinder in the light theme has the contrast 4.44 of 4.5 (January). Group 23: /tmp/xr/g23all.sh runs.
- 01-01 01:10: xp-10: measured and declined by the session, rightly: not small (core, kit, four lifecycles). January, plan in january.md. xp rests.
- 01-01 00:50: programs-flat on de6c833f2: keyboard taken 0 of 24 (Writer, Inkscape, four looks; before 6 of 13), waiting 6 of 6. ROLF: YES on the letter ("I can live with this every
  day"). VERA: not yet, "but it is close": the first word goes to the picture. New: the picture is `fixed: true` as it shows, 28 of 29. ORDER to xp: draft `swarm/xp-10` until 12:00
  (a fixed first window gets the keyboard after 1 s); I take it only if small and clean. CI of group 23: 25 of 25.
- 01-01 00:35: GROUP 23 = de6c833f2 (hold/g23, session branch): tiling-8; xp-9 = a7d57ab69 (`pressed_ms` in surface.created, the window after a picture is late exactly when the
  person pressed since it came; construct uses the kit's Starts), e29b1be51 (a dialog is carried), 3797412fd (name of the entry). Live with Writer and Inkscape: waiting 72 of 72;
  typing 40 of 72 whole, 29 one word (into the picture), 3 all words (the document came before the first key, 0.5 s: the rule of the first second). Both gaps: January. Next: after the
  soak `bash /tmp/xr/g23a.sh`, then `g23round.sh`. xp rests. Soak of group 22: mc 147 rounds and tiling 189 green, heap of the core +65 and +33 kB per 1000 acts.
- 22:30: dev's run on 2da6acc5e: 51 of 51. My machine: soak of group 22 at 1920x1200, 52 minutes each, `/tmp/xr/night22.sh SEED LOOK...`: mc 5071, tiling 5072, then xp 5073,
  construct 5074 (logs /tmp/xr/soak22-LOOK.txt).
- 22:08: GROUP 22 is on dev (2da6acc5e): CI 25 of 25, 61 Fedora gates, hotplug 4, e2e, 4 tours, all 0; cost equal (three pairs, 68.4 new, 69.2 old).
- 22:05: outputs: 32 seeds with `still` and up to three screens, 27 416 steps: xp and mc no red, tiling and construct one fault each, both on dev since group 21. Now overnight on
  2da6acc5e, seeds 300 on, with late programs in the mix if small; end before 16:00.
- 21:45: tiling-8 1a09141ae read and taken as the first of GROUP 23 (hold/g23): a late tile goes behind all others, with `new_window: master` too; the letter keeps its place 10 of
  10 live. tiling rests. CI of group 22 is green, 25 of 25; its round has no red so far. Still to come for 23: xp-9, outputs-7.
- 21:15: programs-flat, report on d68ae4c43: B proven (tiling, xp 3 of 3), Start menu 3 of 3, waiting 12 of 12, Quick Memo while writing 2 of 2; A not for programs with a picture
  (Writer, Inkscape: 6 of 13 taken). Vera (xp): not yet, only for that ("Once that is fixed I would come on Monday"). Rolf (tiling): "an annoyance and no longer a worry"; the
  letter should keep the left place when a program comes late. ORDERS: `swarm/tiling-8` (late window joins behind the one in use) until 01-01 13:00; xp-9 also: carry with Help in
  front, name of the entry in "Cannot open". Not repaired: one word goes to the picture itself while it has the keyboard. dev's run on d68ae4c43: 51 of 51.
- 21:05: programs-flat on d68ae4c43: a WARM Writer still takes words (tiling 2 of 4, xp 1 of 3): its picture comes before the first key, so the person counts as waiting for
  3 s (WAITS in starts.rs). ORDER to xp: `swarm/xp-9` until 01-01 12:00: `surface.created` tells how long ago the person last pressed; the window after a waited-for picture is
  late exactly when they pressed since the picture came; WAITS goes. Round of group 22 runs (/tmp/xr/g22round.sh); unit tests 4634, one known red.
- 20:50: GROUP 21 is on dev (d68ae4c43). CI 25 of 25; Fedora round 54 gates, hotplug 4, e2e, 4 tours green, cost equal (three pairs). The two reds had causes outside the
  group: gate-tiling-apps-click took the clock of the bar for the selected row (font and date), and picker.rs noted "open" after "ended" (proven with a slow fsync, 3 of 3).
  GROUP 22 so far, hold/g22 = 2da6acc5e on d68ae4c43: hands (line break = Return), click gate by color, note before the list, mc-late (3: to the box that blocks, the notice
  leads there, one notice per start; 7 of 7 live). programs-flat has d68ae4c43 for A, B, Vera, Rolf until 01-01 16:00. mc rests.
- 20:05: programs-space, group 20, real programs: second window of a late program right in 160 of 160 (Writer, Inkscape; typing, waiting; four looks). GIMP as before (mc,
  construct 9-10 of 36 words stay, xp 9-13, tiling 22-26). Paul (mc, repeated day): "Not yet. Writing while a program starts is now calm." Two reasons: larger text does not
  reach the programs (also Rolf's reason in tiling: question for the owner), and a DEAF LETTER: a late Writer waits as two pages 8, its Welcome box blocks the document.
  ORDER to mc: `swarm/mc-late` on d68ae4c43 until 01-01 14:00 (A go to the box, B a click on the notice goes there, C one notice per start). TRAP: `act.py type` with a
  line break sent no key, so earlier finds "a window took my lines" with several lines are suspect; repaired, first commit of hold/g22.
- 20:05: long-runs: no act of mc leaks alone (45 kinds, 2 x 100; Print and windows 8 x 250 level); a mix of 14 000 acts swings by 2 MB with the page at rest, last 4000 flat, one step
  of 1.2 MB unexplained. Refused draw in construct 2 of 60, state right in 100 of 100. construct 5035, xp 5033, tiling 5034 green (no lost keys in 462 rounds). Next on
  def29350: seeds 5061-5064, then walks, until about 04:15.
- 20:05: round of group 21: gate-tiling-apps and -apps-click red here, green in CI. Theory: picker.rs notes "a list is open" in a second thread through sync_all; on a slow disk
  after the release build "ended" comes first, and the next launch within 0.4 s counts as a double click. To prove after the round.
- 19:28: this machine was restarted at about 19:15 and dockerd went with it: the first round of group 21 is void (no container). Unit tests before it: 4629, one known red.
  Started again: `(setsid nohup dockerd --data-root /tmp/xr/docker >> /tmp/xr/dockerd.log 2>&1 &)`, `docker start chora-fedora`. A round stops now when its build fails.
- 19:25: PACKAGE of dev (306167710): `chora-0.9.0-rc.4-1.7465.g306167710.fc44`; dnf takes it as an update of the package without a number, `rpm -V` is silent, tiling, xp,
  construct and mc start from it as a user. Again on 01-02 with `tools/package-round.sh hold/gNN` (ran whole at 22:25 on group 22: 1.7477 replaces 1.7465, four looks start). Not covered: dnf with its repositories, Arch.
- 19:05: dev's own run on 306167710 is green, 51 of 51. Cost over ten pairs: 67.5 new, 67.8 old, so equal. The package builds from a clone with the whole history
  (wt/fix/target/rpmrepo, /tmp/xr/rpm.sh): the first with the new release number. GROUP 21 so far: outputs-7 4091f4f3e (a sheet open at a crash of tiling goes) and c819bc6f0
  (a new cylinder leaves no keys out of sight), both read, found by the step `still`; tiling-7 b50b239e5 and 3de1aa4f3 read; the four stand on hold/g21; still to come xp-8. tiling rests.
- 18:42: GROUP 20 is on dev (306167710, 26 commits): CI 25 of 25, Fedora round of 43 gates, hotplug, e2e and four tours green; cost of a frame 68.9 to 67.6 ms (+1.9 %, the limit
  is 2; the round before it was equal). The layout word of the bar: 60 of 60 fresh starts have it, 10 of them 0.14 to 0.47 s after the bar.
- 18:30: scale: A, B, C fixed on group 20 (A 18 of 18, B 84 of 84, C 12 of 12), the new things look right; two small points in january.md; rests.
- 18:20: CI of 306167710 is green. clients: the cells I, J, K are fixed in every look that was red, 30 further cells run, no new fault; rests.
- 18:10: GROUP 20 is 306167710 now: the CI was red once at tiling-bar (the picture was taken before the layout word came; the gate waits 20 s and prints the time; 60 fresh bars are
  measured after the round, /tmp/xr/chiprun.sh). programs-flat: N1, N5, Help proven; Milan YES; Rolf not yet (small writing in programs, letter does not stay put).
  GROUP 21 ordered until 01-01 14:00: swarm/xp-8 (LATE 3 s to 1 s, Start menu opened after a start stays), swarm/tiling-7 (the dialog of a late program gives the keyboard to its
  own program). Then replay by programs-flat: both, Vera's last word, Rolf ten minutes.
- 17:40: dev's own run on 4cd3f16a1 is green, 51 of 51. GROUP 20 is def29350a (one more test commit: clippy ratchet), pushed, CI and the Fedora round run. Replay ordered on it until
  01-01 12:00 UTC: programs-flat (N1, N2, Help, Milan, Rolf, newcomer), programs-space (second window, one day in mc), clients (I, J, K, not-run cells), scale (A, B, C, new things
  for the eye). long-runs: finds what grows in the core with mc (+299 kB per 1000 acts), then last hours on group 20, until 01-01 18:00.
- 17:25: GROUP 19 is on dev (4cd3f16a1). GROUP 20 is de36bc3a5 on hold/g20: xp-7 to 00c2e0734, tiling-6 to 167621a12, outputs-7 80aa0a394 (step `still`), cut-check, the tests in
  wire form; its round runs, push to the session branch once dev's own run is read. outputs: 48 of 48 seeds clean on 92147db12; `still` finds the black screen there and not on
  4cd3f16a1; seeds 200-207 of each look run with it (three screens, real units). tiling rests: Una, Beatrix, Jon all yes.
- 16:50: CI of group 19 (4cd3f16a1) is green, 25 of 25; the local round runs. GROUP 20 is cut on hold/g20: tool fix (cut-check), xp-7 to 00c2e0734 (7), tiling-6 to a3becf9cb
  (13), all read whole. Still to do in wt/fix after the round: apply scratchpad wire.patch (tests of mc and xp in the wire form, line of `starts` in CONTRIBUTING.md) as one
  commit, then unit tests, the gates that reach.py names, Fedora round, CI. xp hunts the standstill (clock click, 12 s after the lid) for one hour, numbers only.
- 16:20: GROUP 19 is 4cd3f16a1 (hold/g19, session branch), 23 commits; round and CI run. CI found c161c9c2e: a construct that is busy 0.8 s as its cube opens and
  dies later left xp on faces that were gone, a black screen (on dev too; gate-construct-cube has the step). Open: gate-xp-readable once red (first click on the clock,
  1 in 120, cause unknown; the gate now says late or lost). xp heard "12 s of state.get after the lid opens" once: maybe the same standstill.
- GROUP 20 waits: xp (new SHA on swarm/xp-7, not d2561cdea), tiling-6 after b60b06c1e (chat over key list, button of a float, waybar starts anew, Super+Ctrl+J, words of
  Log out: yes given). GIMP's splash and a real wait for programs at Log out: January. long-runs: r114 0 of 50 on 1c1e1997d, closed; r69 open; xp and tiling on 4f90007b1.
- construct-back bdcc3dc8f is ready for question 8; NOT to dev before the owner's yes. Cost to tell: a terminal that runs `less` closes on a typed "q".
- 15:15: construct-6 (d50c88f7e, f946664a9, 0049f6581) and tiling-6 (1836163d0, a19a853bd, b60b06c1e) taken. GROUP 19 IS CUT at 9cb3673f2 (hold/g19, 18 commits):
  local round, then session branch, CI, dev. What comes later (xp-6, tiling-6 after b60b06c1e, outputs-7) is group 20. long-runs replays its 11 acts on 1c1e1997d.
- Session branch 15:0x: 1c1e1997d, eleven commits of group 19, CI running. construct asked to merge it into construct-6 and to read e8bbcb6c6 cold.
- 01-01 08:10: dev = 73174b375 (groups 1 to 26), its own run green. GROUP 27 = e85a696b6 (hold/g27): maximized window beside the chat (22656463e), name in the short bar
  (96f63bc57), outputs-8 990e3c015 and 13f736c2d. Scale: G and the bar are gone, Vera in tiling not yet because of the chat over a maximized window; she tries group 27.
- 08:28: CI of e85a696b6 green (25 checks). Scale: maximized beside the chat right in 24 of 24 changes, the bar right in 20 pictures; Vera yes, Anton yes. Scale rests.
- 09:20: dev = e85a696b6, its own run 51 of 51. mc: Paul YES after the repair (110 acts, files compared with the keys); machine: 80 late windows, 3505 keys, 0 reached a program. mc rests.
- 09:39: GROUP 28 = e2181b083 (hold/g28): a start of the construct leaves the keyboard with another look (outputs-9 e8298a040). d5ed940c and 4efbaa12 wait for January.
  The machine restarted at 09:21: dockerd and chora-fedora started again.
- 10:36: dev = ad1062052 (GROUP 28): CI on e2181b083 was red twice. tour-handover: both looks said that they hold the keyboard when xp had it with its bare desktop (repaired: 8cb33bba7,
  CI green); doors mc helper-door: the cell looked once, right after a chat closed, 2 of 19 red on a busy machine (waits up to 3 s now; the word comes at the second look).
- 11:55: dev = ad1062052, its own run 51 of 51; package 1.7501 built from it: update and start of the four looks fine. outputs-10 7cbaa89c3 (xp and mc with `--output` let their
  windows go with their last screen) read, NOT taken: nobody takes free windows when the screen is back (tiling too). Asked for that half by 15:00, else all of it in January.
- 13:30: GROUP 29 = 0ea18b1a2 (hold/g29): only the tiling part of outputs-10 (b61e04a92): the windows of nobody come back with the screen. The part for xp and mc is question 11.
  The machine restarted at 13:14.
- 14:05: dev = 0ea18b1a2 (GROUP 29: 25 CI checks, 23 local steps, live 24 of 24). GROUP 30 = 34a9f207b (hold/g30): xp misses the word that its cube is back (seed 853, outputs-11
  d725644ea; 3 of 16 before, 0 of 48 after). Outputs reports the last walks by 18:00.
- 14:36: dev = 9cac437ac (GROUP 30: 25 CI checks, all local steps).
- 14:50: outputs has ended (report in `findings/january.md`); everything of it is taken, a question (11) or January. Still out: long-runs, about 18:15.
- 18:35: long-runs: three hours each, 139,680 acts, one red (bar of the construct). It looks for the step of xp and the notices of xp until 23:00. The machine restarted
  at 18:27. All drafts are in: the one full round runs on hold/g30 = dev (`/tmp/xr/g30full.sh`). faults and install replay on 9cac437ac, reports 01-02 08:00.
- 18:50: long-runs has ended: both points of xp are levels, no leak (reports/long-runs.md). Out: faults, install (01-02 08:00), the full round.
- 18:53: install has reported: nothing keeps a person out. GROUP 31 = docs only (hold/g31). It may still try rpm-ostree, 90 minutes at most.
- 18:56: faults: two findings, both only with two looks side by side: mc restarted gives its windows away (old); the resting room of the construct stays over the screen of mc (new since c77821bc). Patches by message until 20:30, else January.
- 19:15: faults sent both patches. B (the resting room leaves the screen of another look, one line) is taken, GROUP 32 after the round. A (mc) waits for January, see
  `findings/january.md`.
- 19:40: install tried rpm-ostree in a bootc image of Fedora 44 (qemu): a newer file over the old one is refused; `rpm-ostree install --uninstall=chora ./NEW.rpm` works. Docs follow. Not tried: secureblue itself, SELinux on, the first install with downloads. install has ended.
- 20:05: THE FULL ROUND on hold/g30 (9cac437ac): 94 steps, none red, five tours, cost per frame as before (76 to 82 ms in the software renderer, old and new). GROUP 32 = 4d9a6f414 (hold/g32): docs of the installation and the one line of the construct. Drafts are closed (20:00).
- 20:36: dev = 4d9a6f414 (GROUP 32: 25 CI checks, 20 local steps). Next the package and the films from it.
- 20:45: GROUP 33 = e9a109a52 (hold/g33): mc with one own style in its file died at each start (patch C of faults). It loses the session, so it goes in after 20:00. The package is built again from it. faults tries every valid key alone, in every look, until 01-02 08:00.
- 21:15: the own run of dev on 4d9a6f414 has ONE red of 51: step `keys` of the construct. Cause proven (the construct frozen between Return and the press gives the same message
  in 3 of 3): the gate waited for a keyboard that the walk still had. The construct is right. Repaired in d37cf5417 (12 of 12 under the same freeze). GROUP 33 = e9a109a52 +
  d37cf5417 (hold/g33). The package of 4d9a6f414 (1.7507) installs and starts; the last one is built from group 33.
- 21:42: dev = d37cf5417 (GROUP 33: 25 CI checks, 18 local steps). The package and the films are made from it.
- 22:11: the own run of dev on d37cf5417: 51 of 51. Package 1.7509 built, updated, four starts. Films `wt/fix/target/take-33` (five, none red): 417 stills as in the take before
  but three of the construct (two better: the picture of the demo fills its window; one strip that had just faded). Out: faults, every key alone, until 01-02 08:00.
- 22:16: faults has ended: about 1950 valid files, none kills a look (built on 4d9a6f414 + patch C, whose code equals e9a109a52). No swarm session works any more. d37cf5417 is what
  the hand-over gives.
- 01-02 04:47: ninth verdict CORRECT, five points. All sessions archived. The whitespace hook had damaged the first archive of the drafts (a bundle looks like text); it is a `.gz` now and was
  fetched back from GitHub, 58 of 58 heads equal. Branches stay: deletion refused (403). Docs commit a0bf4baea: CI 25 of 25, on dev.
- 01-02 05:25: dev's own run on a0bf4baea 51 of 51. Sent to the owner a day early, since this machine is cleared when idle: hand-over text, package 1.7509 (sha256 cdee9507d925…), eight films.
  Left for 01-03: the judge, the questions 0 to 11 as dialogs, the clean-up.
