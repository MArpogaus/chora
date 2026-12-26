# Working strategy (owner go 2026-12-14 13:15 UTC)

The PM layer is retired: rules.md, procedures.md, routines.md, state.md, todo.md,
decisions-now.md, the status page, the triggers, briefs and lanes. They stay here
as an archive. This file and the open list below are all that remains.

## Setup
- Inputs: the repo (dev), the agent_skills dev skills, docs/rig.md, the owner's list.
- One session works the code directly, in /home/user/wt/dev (branch work, tracks origin/dev).
  Helpers only for a read-only search or a review, never to own a fix.
- Commits: the owner's identity, no attribution lines, never --no-verify. Push to dev.

## Loop per issue
1. Reproduce it on the real path (the playbook beat or the acts).
2. A red test that shows the glitch.
3. Fix the implementation so the glitch cannot happen. No visual tuning, no fixed waits,
   no workaround in the playbook or the test.
4. Area tests and the demo beat green; commit; push dev.
5. One line to the owner: issue, commit, test.

## The demo bar (owner 12-14)
A production-ready recording of existing behaviour. Every scene is reproducible
interactively by a person with all components installed and set up:
- each step is an action a person or the helper can do (key, click, voice through the
  real helper, a documented choractl call); nothing the product cannot produce itself;
- each wait waits for a state, not a time;
- each assert checks what a person sees.
The full gate runs once a day on dev; a red there is fixed first.

## Owner answers 12-14 (interview)
- Recording: stand-in ASR and LLM (scripted tool per sentence), plus one live run with a real model.
- Cylinder: spawned by key and by voice, two steps in front of the person; filled by drag and by
  voice with live windows and the fact panes. The burn closes the apps (after: close).
- Morning: mc's own collector fills the page. XP art in the video: our fallback art only.
- Flames: paper burning from the edges, last. Done: a clean take and two fresh reviews, no date.
- 0:59: record full-res frames here.

## Owner answers 12-25 (interview, all binding)
1. Dead files: ARCHIVE on this branch first, then delete from dev: the 0.7 and 0.8 plans, the unused test scripts with their
   review notes, the demo leftovers, plugins/chora-mc/notify, and the landing tools (land.sh, trunk-watch.sh, tests/trunk,
   cells-for.sh, ratchet-raise.sh and their self-tests).
2. XP: the measured original sizes AND hard text pixels at scale 1 (smooth at a higher scale).
3. Construct: "Alt+Esc Step back" shows for 3 s on each entry into a window.
4. The helper's state only in the bar (tiling) and in the top capsule (construct); no floating "Listening" badge over windows.
5. The cylinder gets a new free key (for example Super+Shift+Y); Super+Shift+C keeps closing in tiling.
6. In every view: the launcher says "Start a program"; the shared settings get a row for the terminal program. NOT chosen, so
   as today: Super+drag in every view, a slider on a volume click.
7. XP Turn Off: three buttons (Stand By, Turn Off, Restart), Lock moves to Log Off.
8. XP split: into own programs NOW, before the live system; the live date moves back (replaces "after live").
9. ZBook check by the owner now, before the split: cargo build --release && tests/live-check.py, once in each view.
10. Tiling: motion 200 to 240 ms, new windows open opaque.
Order: Kim's fixes (done), dev pushed 775ad030c for the ZBook check -> the small ones (3, 4, 5, 6, 7, 10) -> dead files -> XP sizes and text
-> the split -> round 2 of simulated users on the final state.

## Open (owner 12-23 evening): cleanup and dedup BEFORE any fix, prepare the split, then pixel perfect
Owner: "xp start menu looks off, not like original. some glitches. panes in construct seam to move relative to camera
movement. try to spot all glitches and make this pixel perfect. use fable as advisor if helpfull. focuse on clenaup and
dedup before fixing anything. hav a claen and consitent codebase. reconsider and prepare the planned repo split."
The plan of the local agent (12-22) came with it: no split, no history rewrite; one change per commit; old plans and
files are removed only with the word of the owner. Two Fable reviews (read only) gave the lists below.

State 12-24 (later). Work tree /home/user/wt/fix (detached, on top of `work` ce4a19943), pushed to the session branch
ccr-972cd62a-5ol6rp. Not on dev yet: dev follows after a take with 9 beats and one full gate.

A. Cleanup: DONE in five commits 481dafad4..ce4a19943 (rules of every look tested once, gates use the lib, one log and one
 name, hand-over through the book, cut-check counts the paths that leave a crate), later d65863dfe hint_bar.rs, 44cc33674.
 Not done on purpose: typed State for mc and construct (no gain), unset dark mode (documented per look), keep_keys.
B. Split preparation (D95 stays): docs say one thing, cut-check counts what crosses. Left for the cut itself: one directory
 per look, one package list per plugin, a registry of the looks (give.rs, xdg.rs, launcher.rs), marble test reads construct,
 mc costume of notify twice, looks of notify not installed.
C. Ask the owner: remove plans/0.7*, 0.8*, rest-*; tests/gate-0.7-5.sh, gate-0.8-11.sh, gate-xp-helper-waits.sh, capture
 scripts, battle w13-w15, soak-core, frame-p99, repro-sl1, persona scripts, demo/marble-shots.sh, demo/tour/notes,
 examples/loader/donut.py, walk.py.
D. Glitches: the 19 of rec51 are fixed or judged (see Done 12-24). Film 67 gave four more, all fixed: hairline over the
 scrolled page of mc (09a7a7e20), "Also due" gone for a moment (10729ffd9), notice card over the hint bar (097a96f08),
 Notepad gone for 0.3 s at 151.3 s (7dbd85e1f, only in a recording: a recorded press was not held on the screen).
 Judged right: tiling pane pale at 101-103 s, blank dark cards are free seats. Tell the owner: the dark switch cross-fades
 in the space and snaps in mc and tiling; mc scrolls in wheel notches; the Notepad stays demo/notepad.py.
E. Final check on 2cd6f9ea4 (12-24): 20 gates of the area and `selftests` PASS (/tmp/full8.log, full9.log), film 72 records
   (/tmp/rec72). Then: frame check, dev, CI, report with the film. Film 69 was NOT clean: the terminal of 31.3 s was small for
   one frame (fixed in 2cd6f9ea4, the pane of a new window fades in). Known red here: `test` (foot knows no colors-light).
F. Owner 12-24, verbatim: "yes, build the cross-fade after the push to dev. then pick up remaining cleanup and refactroing
   work. espessially the xp spit and dedup. agree?" Order after dev:
   1. Tiling: when a tiled window has its picture of the new size, the old picture fades out over it in about 150 ms; not while
      a person resizes by hand. Seen at 109.5 s of film 70 (the sunset, the terminal). Red test, film.
   2. Owner 12-24, later: working dialogs for the Start menu etc. and a working tray popup with sliders as in XP come first; a
      Control Panel window is for later; polish look and function of what is there; find XP reference images ourselves; after
      that settings dialogs like a control panel for all views. Mc: notices were in the side column and are a popup now
      (since 675ebd550, D110, 11-19): the concept of the views is not intact, five reviewers (Opus, high, read only) judge
      mc, construct, xp, tiling and the whole; reports in the scratchpad, review/VIEW/REPORT.md. Broken rules first.
   3. Dedup, then the split of xp (docs/xp-split.md, D73: it said after 1.0, the owner asks for it now; D95 stays: one
      repository until 1.0). First the borders inside chora-xp (desk, panel, stack), then one block out at a time: desk (X3),
      panel (X4), stack (X5). Each step: no visible change, xp gates and a film green. The dialogs stay in chora-xp (D63).
   4. Shared settings: owner 12-24 "yes, each view draws the shared settings in its own style": one content from the schema
      (D62, D93), no theme system (D73 stays).
   Budget (owner 12-24): plenty left for this week; helpers for tests and reviews, not mindlessly, with sensible models and
   effort: Opus high for judging, Sonnet medium for searching; code changes stay in the one session.
   Scout of dedup and of the borders of chora-xp: workflow wf_9ff27a5c-8c7 (read only), result goes into item 3.

G. Last mile before the live system (owner 12-24, verbatim): "for quality measure. the demo is still the bar but have sub
   agenst simulate user interaction and spot busgs glitches and performacne issues. this is the last mile before we go to
   live system".
   - Round 1 after the push to dev: simulated users with tests/persona (screen and input only), one per view and one who mixes
     views; at most two sessions at a time. Each finding is reproduced by a second helper before it counts, then a red test.
   - Round 2 on the final state, with fresh users, after the broken rules, the xp panels and the split. Stop rule: a round
     without a new bug that loses work, blocks or shows a visible glitch.
   - Performance: measured alone, never beside other work: idle draws nothing, passes per frame, processor time, input to
     picture, leaks over a long run. This container renders without a GPU, so frame times count only on the real machine:
     one script for the owner to run there.
     The live machine is the HP ZBook Ultra G1a (owner 12-24 "as before"; D11, AMD Radeon 8060S). Targets from the interview
     of 12-08 (answers.md): 60 fps at p99 in motion, idle under 5 % processor per look; then 10 working days of daily use
     without a crash or an unplanned reset. tests/battle/frame-p99.sh and tests/3d-bench.sh stay for this.

H. UX reviews of 12-24 are in: reports/ux-12-24/OVERVIEW.md is the one list, in the order of work (A broken rules, B xp
   panels and polish, C questions for the owner). The common cause: D110 joined notice server and drawing. Plan: one server
   stays, each view gives the place and the style; mc prints notices and questions in its margin, without a box.

## Closed list (owner 12-14 12:50)
1. Ending: burn panes and windows; walk back until all are visible first.
2. 0:50 a window unmaps and remaps mid-arrange.
3. 0:59 the pane tears or jumps while pulled off the face (full-res frames).
4. 1:05 grey placeholder cards over the cube scene.
5. 0:25/0:30 everything in place on the first frame of the shot.
6. 0:54 + 1:42 XP demo right after xp spawns; deformed notice bubble; icon-less XP taskbar.
7. 2:40 cylinder (owner 12-14 13:51): independent geometries; a person spawns a cylinder
   and adds panes and windows to it interactively, somewhere else in the space; shown in
   the demo. The cube-to-cylinder morph goes. Ending: walk away until all is visible, burn.
8. Flames realism: shader pass, last.
Also: redo mc-chat-light (68143a10) and xp66-r2 (d9f6d5a4) on the new dev.

## Next (handoff 12-15)
- (done 12-16) 0:50 (item 2): find the stage first. A --check take keeps no video and no per-stage frame
  times (frames leave work/frames per segment), so record one take with the video (or log the
  frame offset of each stage in playbook.py), then map 0:50 = frame 1500 at 30 fps. Likely in the
  cube/xp arrange (cube-windows.sh hands windows to xp). Then a headless repro that watches
  the window's mapped/visible state per frame, a red test, the fix (one move or a fade).
- A killed take leaks its session and services (SIGTERM to playbook.py): fix with a process group.
- Beat subsets mislead: beat 9 alone toggles Super+y into a cylinder; use 1-9 for the ending.

## Done
- 12-24 dev dac598fb2 (round 75 green). After it, on the session branch up to e401fda24: section A of the UX reviews.
  Notices keep clear of a question and wear the look (679fe0e34..f7b24f927), glass of notices, launcher and power menu
  (6767a638d, 217ad1e13), the question of mc in its margin (f16f3060b); tiling: whole maximized window, key list on a low
  screen, 14 px words of the helper, 24 px targets, readable prompt and tooltips (85403cb31, 0c0b7ef18, f495722d5,
  51dc96a09, e401fda24); construct: hint bar of a cylinder, clear of the chat, one shadow, helper under the key list,
  strong glass over a window, one name per window (91fc7ff12, 293e73a66, dc1813209, 5fb3ac60b, 9d3853bcc, 001ef2296);
  mc: two helpers side by side, Show column, spoken words on the margin of the page (mc.line.slot), volume without a box
  (1874bf6ad, 6b61cc096, ca3db48c2, 5daf19240). Rounds 76 and 77: gates follow the new launcher rows (b9e8a500d).
  Left of A: opacity of an opening window, helper in the bar of tiling, palette of its dot: decisions of the owner.
- 12-24 session branch, not on dev yet: old picture of a resized tile fades out (da439c06f); the check for frozen pictures
  sees typing and the pointer (af321b1d6); one rule for the xp dialogs with a task button and their lists (e8cce7ab3,
  f1d5add04); the keyboard works the xp dialogs, not the window behind them (f81df2af6, gate-xp-dialog-keys.sh).
- 12-24 reds of the full gate: a pane hidden behind the cube goes beside it (a2e346d86, regression of 11443a1f0); a title
  drag of xp goes onto the screen of another look, only a face holds it (0544167dc, broken since 12-16); a step in gives no
  pane to the faces any more, both terminals stay beside the cube (cdc9532cc; before, it took the right one only: the
  rule co-83 dates from the cube that moved). Gates cube, pull, handover and test_tour follow the documented behaviour.
- 12-24 film 68 and the gates: a burnt cube has no hints; the card of mc covers whole lines; captions leave room for a card;
  the mark of a menu step is the frame of its click; the door reader has a deadline; the notice place is shared in chora-kit;
  a window of xp belongs to the screen that shows most of it (it jumped to the first screen before). Commits 8ecb28e20..cee66ef86.
- 12-24 cleanup, split preparation and the glitch rounds: 55 commits ce4a19943..8ecb28e20 on the session branch. The space
  stands still (11443a1f0, 9c49aa360), xp Start menu and icons as the original (be7a2a3a6, cc42da4d5), clocks of xp and notify
  step with a recording (cb870d4c9, 201ad560c), hint bar own file, fades and lines up, terminal of the space greets with the
  readme, beat 9 looks round (1862f20c8, dbcc3a429). Check take of all 9 beats green 04:12.
- 12-23 dev 7ad64aee2 (5 commits; full take rec51 9/9 on the code of 434f9199f, the rest is CI and tests): the check job of
  CI had stopped early for weeks, so its last steps never ran. Four of them were red: the clock selftest without Pillow and
  a rule of cut-check that took a scene node for an open entry (617673ae4), two tests that named chora-xp (bb7e80a7c), no
  cmp and diff in the image (0a0f81765), no toolchain in the scratch workspace (7ad64aee2). The e2e job is green.
- Practice: when a CI job gets past an old red, run all its later steps here first, also without the tools of this container.
- 12-23 dev 434f9199f (10 commits; full take rec50 9/9, all 15 gate steps run PASS, three after a repeat): the rest of the
  owner's list.
  Demo steps: each one is a key, a click, a sentence through the voice agent or a documented call (434f9199f); the
  collector of mc reads the pinned time (ae2250243). Item 8, flames: the glow goes in with the front, flames rise from the
  burning edge, the paper chars (5f8239030, new gate-effects-fire.sh). Construct files keep cylinders, seats and notes
  (e65c56887, 94409ea4c). The top bar stays while the cube opens (seen in rec47, no change needed).
  Found on the way: a window given to a running xp was refused now and then, as a set of grabs failed on a chord that
  the core had taken away since 5f7b990c4 (49caeac46). CI reds of e62a168c1: the quadratic remove (f4f14b645), the
  column of gate-tiling-apps-click (6f1a41da4). CI on 434f9199f: see the run 51416737037.
- Known: after a load in a running session the kept windows stay beside the ones that the file starts (documented).
- 12-23 dev e62a168c1 (7 commits; 12 construct gates PASS, full take rec47 9/9): the two old fixes mc-chat-light
  (e97378760) and xp66-r2 (de667f746) on the new dev; the three causes of the red CI since 12-14 (font of the generic
  family 9ed5a1460, withdrawn crates 4354c9be3, burn gate read a frame of the fade e2cf3317a); the walk gets the keys
  back when the last window of a manager closes in its pane (e62a168c1). Whether CI is green: see the run on e62a168c1.
- Known: mc-remote was red once in four runs ("no launcher after a click on Programs"), cause unknown.
- 12-23 dev 586c0d901 (7 commits; full take 9/9, all 14 merge gates PASS over three runs, the last voice fix after most
  of them): item 5, option A of the owner. The xp cube comes in beside mc (`cube.open` with `back`, also Super+C) and never
  fills the screen first (fc2bbbd89); the walk keeps its keys while a window stands on a face (7d1bbc578, ca9c898fe); a
  question of the helper lasts through the pauses of a take (3e8d46156, 597ee07c7, 586c0d901). Video: rec46.
- Practice: each stretch of a take starts its step times at zero again; a timer that counts them must take a step back in
  a held take as going on.
- 12-23 dev history rewritten on the owner's word (12-23): the commit of tools/gufo-top.py is gone, 63 commits after
  2b426ce21 have new ids (this file has the new ones, older notes the old ones). dev is now 1b5dec3ef, the tree is that of the old
  tip without the tool. A clone with the old dev must rebase its own commits, never merge or push the old ones.
- 12-23 dev 1b5dec3ef (15 commits; all 14 merge gates PASS after one fix and a partial rerun, full take 9/9 without red):
  item 7. Cylinders of their own (key or voice, two steps ahead; desktops, windows and facts by voice or drag), the
  morph is gone, demo beats 7-9 show it, the burn takes the cards and the facts. Also: a dropped window lands in one
  motion (114794067), an opening cube fades in (2adda05e9), the clocks stand in a held take (dc1184f4f), the
  construct draws once in 16 ms and answers under load (7b9d2c6cd, e205d2533), a killed take ends its session
  (e065886a2), a dragged window does not turn the cylinder (24785f4c3), a fact shows its words (6c4c002be), a tick of
  the clock moves nothing in the top bar (1b5dec3ef).
- Known: the full take ran on 38f05c7b6, before the clock fix; chora-mc
  the_terminal_command_leaves_foot_without_a_config_error fails in the container (its foot does not know
  colors-light), also on dev before; cylinders and facts are not saved in construct files; the capsules of the top
  bar vanish in one frame as the cube opens.
- Practice: an update of a node ends its animation in the core; fade a group that nothing else updates.
- 12-23 dev 4c0f0d96c (34 commits; 14 gates PASS, full take 9/9, no film check red): review of the 31 commits
  of the local agent and its fixes; items 3, 4 and 6. 0:59 the pull is one motion, panes make room with a glide
  (241a985a8, ddb989d78), a dragged pane passes before the cube (4ea77bb59) and shows whole before its corner
  (c06f6c239); 1:05 no haze (c58f0c46e); xp beat follows the spawn, balloon tail, taskbar icons; a cube held while
  the hints end hears the hand (2dc2ddc98); the recorder loses no frame between segments (8c21a4c2c); pane labels
  fade with dark mode (4c0f0d96c).
- Known open after it: (a) 62.9 s a window dropped on a face is gone for one frame and jumps to its size; (b) beats
  7+8 alone are red (gate-cylinder.sh, since 12-13: beat 7 moves a pane of beat 5, panes stand before the cylinder);
  (c) "No window to give." at 147 s and the blurred ground gone in one frame at 155.0 s. (b), (c) go with the morph
  (item 7).
- Practice: read the PASS/FAIL lines of merge-gate.sh, one unknown step name runs nothing; look at the film
  frame by frame, the film checks do not see a neighbour pane that jumps.
- 12-16 0:50 (item 2): dev 512e4e6f0, full take 9/9 green. A title drag in xp holds the
  pointer on the face it was last on, so a window dragged past the screen edge stops at the
  edge of its face (it left every output for 0.3 s, then jumped to the nearest face). Tests:
  chora-xp pointer tests_moved (two), playbook assert `edge` in beat 3.
- 12-15 Ending (item 1): dev f7b272b3, full take 9/9 green. The burn takes every pane (cube,
  floats, slots, window, manager and plugin panes) and standing windows; after: close closes
  their apps (also those on a face's or manager pane's output), what burned stays hidden; the
  voice confirm waits as long as the recording holds the scene. Gate: tests/gate-effects-construct-panes.sh.
- Practice: small headless repro (seconds) per bug; a beat subset can mislead (Super+y toggles);
  the full take is the final gate.
- 12-24 evening, dev 0f2725605 (45 commits; round 81 film 9/9 on 1da4f2f86, round 82: 19 gates PASS on 0f2725605): no plugin named in another
  (3c6bbbfda, bc092c301); question card in the pane that fills the screen (72373e083); task card stays while its
  question waits (0ba4175de); the playbook names a door of mc without its column number (7b374c90a); xp: volume control
  81x136 as the original, live drag, Mute, keys, waits for the first reading (c87aa23c3); button width (831d99738);
  one bar lookup instead of eight (513eb83ec); menu of the start button, Lock gray (59d6695d9).
  The question card waits for its place (a4dbb7931); Customize Start Menu (755e7d665); sliders of dialogs follow the
  pointer (4b3b3cd6e); the spoken words stand on the lines of the page of mc and the word in the header tells its width
  (6a51d1627); Sounds and Audio Devices with taskbar.speaker (0f2725605).
- 12-24 night, session branch: each row of the Control Panel opens its dialog (b0682e1b9); the gates find a row by its
  name and the dark mode paths run again (3c496cc0c). Round 83 runs the gates that the rounds left out.
- Practice: before a push that changes a menu or a launcher run settings-dark-paths too; it was red unseen for days.
- 12-24 late, dev d7ec3c850 (9 commits after 0f2725605, whose CI is green; round 84: film 9/9, 33 gates PASS): the two
  above; tests/live-check.py measures the running session (db98e31d4, 13cd7f961); one footer and one work area rule of the
  xp dialogs (2985a7521); one way to place a node (d7ec3c850). Finding: a tiling window of the probe showed 300 ms late
  because the probe never took the asked size; real programs do, tiling is right (`HOLD`).
- Idle CPU of a release build: tiling 0.7, xp 1.2, mc 2.9, construct 3.6 %. Under the target of 5 %, so the core that
  wakes for every frame is not reworked before the live system; after it, for the battery.
- Session branch after d7ec3c850: docs of the xp split (6fa8f9184), one set of readers for the mc gates (dc975b3b4), the
  construct gates (b3f47890d) and PNG files (08d5fb5af), one quote, launcher path and chat start (e5c8e4822), one type
  for the clicks of the seven xp dialogs (525e08a10). Round 85 has to run the gates these touch.
- Round 1 of simulated users ran on d7ec3c850: Erika xp, Jonas tiling, Mira mc, Sam construct. Kim (mixes) is left.
- Session branch, after the round (each with a test that was red first, unless noted):
  - core: a window whose manager ended goes back at once (e82eec5ab); a shader node without its shader draws a plain rect
    (8cff30b80). notify: the same words do not queue a second card (9989f7aef).
  - construct: names under the panes are quiet and can be hidden, Super+Shift+N (7c629ecd0, owner order 12-24); the camera
    stays when a cube gives its windows back (86c217928); the window typed into is the focus, Alt+Esc leads out (4153f2df1);
    the walk has the keys after the manager of a cube ended (ff089bfd7, found by round 85); `Esc Close` in the bar of the
    cube (4cce9b550); H shows the open cube (1b7f46bf5).
  - tiling: windows come back in the asked size (a767f6606), borders and close button (0ae060b1c, 879810e09, b58183f64);
    windows stay while the bar is away (457627076); nothing moves under a fullscreen window (836b6873d); Looks without
    anything to choose opens no menu (91251befa).
  - xp: windows tile, paper clip clear of the bar (d830561de); Keyboard Shortcuts opens the table of all keys (6d5c7864a).
  - mc: a page with a window can be closed (f2df560d1); login session with its own collectors (167b236f4, never tried as a
    real login); a click on the arrow scrolls (a2469952f); no half drawn text after a scroll and no bars in the Overview
    list (5eb326f4e, owner question 12-24); the Programs box clear of the column (e32049ab6); helpers stay in the column
    beside a window (10d6e37be). kit: volume at once (79f8d3b1a), "Mute sound", "Mute mic" (e191e5dbc, 4d03c4d2e).
- Round 85 on 836b6873d: film 9/9; 65 gates PASS, 8 red. Seven came from the changes themselves (words, Super+x in mc, the
  keys after the cube, a HashMap loop); shadows and co-86 only under load. Known red here: the foot of the container is old.
- Practice: `settle` of gate-lib compared the count of draw attempts, which never rests, so each call waited 15 s; it
  compares drawn frames now (bc60d6d0e).
- The yellow square of the round is no bug: it is the mark that the core draws for an injected pointer.
- Round 86 on bc60d6d0e: 68 gates PASS, 5 red: the old foot, one under load, three gates that asked for old behaviour
  (repaired in 5fa3d3872; `settle` now waits for one quiet second).
- After round 86: only the dialog with the keyboard has the bright title in xp (a073cba35); one constructor per kind of RPC
  error, 112 lines less (769a51573); slanted edges of a plane fade over one pixel (54cc67db2); the two Notepad gates share
  their session (03d28030f).
- Two findings of the round ("late" dialogs) were only the debug build: users get RELEASE programs from Kim on.
- Round 87 on 5fa3d3872: film 9/9, 80 gates PASS, 5 red, all explained: the old foot; matrix (a real fault in the core, fixed
  in 4209c6071, and Super+x in the test); three mc gates that looked at the old place of the Programs box, or at the hidden copy
  of the column that a cross-fade leaves (a4db86ad7).
- Practice: after a move of a menu or box run mc-sofa, mc-remote and settings-dark-paths; they click by place.
- Each key of the key list has one meaning (3ddd34139); a key opens its window in the look that has the keyboard (4209c6071);
  the door cells share their keys (4c902566c).
- XP split, step 1 (libraries that chora-xp links, docs/xp-split.md): desktop = chora-desk (d2c1088d7), shared helpers to kit
  and draw (9d44a6ed0), panel = chora-panel (eba701619). The windows followed as chora-stack
  (plugins/chora-xp/stack, 5f91c500d). Step 1 is complete; step 2 (own programs) waits for the live system and the owner's word.
- Round 88 on eba701619: film 9/9, 83 gates PASS, 2 red: the old foot, and construct-extra, a real fault under load (a quick
  step back hid the window that the cube had turned away from), fixed in e00956ce2. gate-lib and selftests green alone.
  dev = eba701619 (pushed 12-25).
- Shared settings (design/shared-settings.md), on the session branch, all four looks have them: one mechanism (52086edb0,
  174f0af4d); `clock.hours` (35ea41469); `effects.motion` (90adaae2c); the rows in the kit and the card of tiling (1fb255b6c);
  a glass card in the construct (658a23a6c); the margin column of mc with a door "Settings" (1139f5652); the dialogs of XP
  (d970e8438). Super+comma opens them everywhere, in xp the Control Panel. Four rows: Look, Sound, Clock, Window motion.
  The terminal row waits for the owner; the microphone row stays out. Gate: tests/gate-settings-rows.sh, all four looks.
  Found on the way: volume keys did nothing while the key list of the construct was open (658a23a6c); mc lost the keyboard
  after a change of the clock (1139f5652).
- Round 89 on e00956ce2: film 9/9; reds: the old foot, and tiling-system and tiling-theme, a real fault of the new mechanism:
  `settings.reload` kept the old shared settings. Fixed in 1ccf6438e with a test that was red first. dev was not pushed.
- After da9343201, on the session branch: the unit check of CI finds the collectors of mc (2aa4fbb67; the e2e job was red on
  eba701619, all other jobs green); every title bar of xp has XP's title font (5239235aa); the XP chat keeps a gray Send
  without a helper (9e8e73fc0); rows of mc below the fold have their places from the start, the times of the morning page
  stand in the margin (d64e74f86).
- Round 90 on da9343201: film 9/9. Reds: the old foot; pull = a real glitch, a new xp window in the cube stood without its
  frame for up to 0.2 s (12 of 48 starts under load), because the core sent surface.changed before surface.created; fixed
  4c42af70f, 0 of 48 since; tiling-audit = the test measured while the card faded, fixed c683c9b18. X-gimmick-1 was done
  already (wm/dialogs.rs). Both settings cards say "For every view".
- Looked at and left: the question card moves when the tiling chat opens (it would cover the chat field); Close has its own
  row in the chat because the header keeps two lines, so that the buttons stand still.
- Round 91 on 30cffeea1: film 9/9, 83 of 85 gates; reds: the old foot, and doors-b looked for two volume rows where mc
  shows one since 1139f5652 (test fixed 36ed44920). gate-lib and selftests pass with the list of cells brought up to date
  (5422cb00e). dev pushed: 5422cb00e, 12-25.
- Next: CI on 5422cb00e; release build of it; Kim with it; then round 2.
- CI on 1aafba0c9 (unused dependency of the construct dropped, cargo machete in ci-check): all green.
- Kim (mixed views, release programs) found one thing that loses work: the chat opened from Programs had no keyboard, in every
  view. Fixed 93c8dae44: a press on a layer surface is an act of the process that started its client too, and the launcher
  mints the token (red with the old core in tests/gate-chat-keys.sh). My replayer lacked --test-injected-press-is-real.
  Give to a missing manager does say why (Kim's picture came before the notice), but the key list offered it: it lists only
  managers that run now. The rest of Kim: clock row against the XP clock, words on empty cylinder seats, paperclip while the
  sheets are open.
- dev pushed 775ad030c, 12-25, CI green in every job. The owner builds it on the ZBook for the live check.
- On the session branch since (answers of 12-25): way out of a pane, Super+Shift+Y (474f1f79e); no badge at rest
  (3a6331a2b); packages for a build (302a5a9fe); "Start a program" (f63117ed1); terminal row (344287705); XP Turn Off with
  three buttons, Lock in Log Off (aec9fa2f0); tiling moves in 220 ms and opens opaque, ring and box in one time (762444a63).
- The rest of Kim: a free seat says "Drop a window here", one key for the key list everywhere (541f61142). Left on purpose:
  the clock row shows 24 hours while XP keeps its own 12 until a person chooses (documented); the paperclip gives way to
  the figure of the space while a card of the space has the keyboard, and comes back.
- Dead files (answer 1): archived in archive/dev-12-25 of this branch, then removed: plans and scripts (6595803cd), notice slot
  of mc (3dba286bb), landing tools with --tier, --areas, --cells of the merge gate (a464bfd2c). Two items of my list were
  wrong and stay: examples/loader/donut.py and walk.py (loader.py imports them) and tests/ratchet-raise.sh (a commit hook
  in use). The owner is told.
- XP look (answer 2): the sizes of XP, measured on its pictures (d54d813af), and hard text at scale 1 (7b404df80: pictures in
  the font file, or the program of the font; smooth above scale 1). The dialogs lie on XP's to the pixel, except the "?" button
  and the underlined letters. Gates know the sizes (6c76a0007). Real XP fonts are untested here: we have none.
- Round 92 on 541f61142: film 7/9; both reds were checks behind my own changes: the parts of a free seat counted as panes
  (beat 9, acts-construct), the fade of the gaps checked at 0.3 s with 220 ms of motion (beat 5): c41024c9b. Gates: 17 reds
  with "core ended with 132" were the container: it moved to another CPU at 11:04 and llvmpipe read machine code of the old one
  from ~/.cache/mesa_shader_cache (SIGILL). The cache is moved away; proof: the same gate red with it, green without, twice.
  True reds: doors-b looked for give keys to views that do not run (6c76a0007), acts-tiling a tour row without its commit.
- Split into programs (answer 8): plan with an adviser, then panel or desktop first. Round 93 before it, then push dev.
- Split step 1 done (93b3bce44, windows know screens). Dark-paths gate found its rows again (3cb4a81f5). Round 93 runs on
  93b3bce44: when green push that sha to dev. Desktop as own program: written, on the session branch until its gates are green;
  how it is built: design/xp-split-step2.md.
- Found while packaging: the RPM lacked chora-chat (Super+a) and chora-effects; fixed 39b621ccf, the gate compares both packages.
- Round 93 passed; pushed to dev as 775ad030c (CI green). Split step 2, desktop: chora-desk is a program (80241f428).
- Round 94 on 80241f428: 84 of 85 gates; the red one (red-first) cannot count a shell gate as the test of a commit
  (39b621ccf). Film red only from two stale checks: text size of the parts of xp (0cb0ae08c), and the fade of a reload,
  read once instead of frame by frame (73b559d4f).
- Split step 2, taskbar and start menu: chora-panel is a program (d1ac9fcf4), design/xp-split-step2.md "As built". xp tests,
  about 30 gates and 77 acts of xp green. Round 95 (film and all gates) runs on it; then dev, then round 2 of simulated users.
- Left of answer 8: the window manager as a program of its own. xp today = window manager + dialogs + keyboard.
- An independent review of d1ac9fcf4 found nine real defects (cube side blank up to 10 s, start menu holding the keys without
  a panel, lost keys at the event limit, new programs missing in All Programs, ...): fixed in d95f23cd8 and 10d05ed9d. I
  stopped round 95 for them; round 96 (film and all gates) runs on the last commit of round 2 of the simulated users.
- Answer 8, my conclusion: with desk and panel out, chora-xp IS the window manager. Moving its dialogs out too is not worth it
  before live. The owner is told and can object.
- Round 2 of simulated users, order: Walter (xp), Leni (construct), Nadia (tiling) done; Paul (mc) and Tom (construct) next.
  Fixed: a theme change ended every program started from the bar without systemd, the clock of the bar ignored 12 hours,
  tiles covered floating windows (a3879b11c); dialogs of xp followed to every desktop (42d292ede); glow and key bar of the
  construct named different things (02310948b); the edge of a waiting question and the orb check (5a0972b2c).
  Looked at and by design or of the test machine: windows float in front of a turned cube; "hide names" keeps the name under a
  resting pointer; LibreOffice and ImageMagick need X, missing here; yellow square = mark of injected input.
  Wishes for the owner: resize with the mouse in tiling (documented as missing), a hint on the empty tiling screen, "tags"
  against "workspaces", layout names ("Tile left" has the main window at the right), XP's "keep these settings?".
- Paul (mc) and Tom (construct) done, so round 2 has run with all five. Fixed from Paul: keys of a program started from
  Programs (0dc55dd7f), key list against chat (fcc501871), "Listening" with a muted mic (f2eeb636b). From Tom: settings, program
  list, key list, window list and chat lay on top of each other; now one shows at a time in every look, and the keys of the
  construct work whatever has the keyboard (f996321eb); start card beside the chat (0826eb06b).
- Owner 12-25 "Anti aliasing, ceaply possible to smooth edges?": built, f0c9762c9 (four samples a pixel only where a slanted
  plane squeezes its picture; edges were smooth since 54cc67db2). Software renderer, full-screen plane: face-on unchanged,
  60 degrees 14 -> 24 ms CPU a frame.
- Open wishes from round 2: no word for the way to a tiling desktop in the room, an empty box when the launcher finds nothing,
  a new cylinder stands in front of windows, no sign while a program starts, mc's Morning page speaks to engineers.
- 12-25 check round with two fresh users: Otto (mc) and Ines (construct). The ring goes with the keys (74c1d9468). Fixed:
  a program from the list that ends without a window now says so in every look, a slow one that it starts (5e07a1dce);
  the muted mic is a line on the page of mc and no white box (2cff50626); with a cube in the room every walk key was dead
  after the chat closed (91d824157); the cube was a blank block until its desktop had drawn (fc539ccde).
  By design: the walk hints go after 6 s; a window comes back from the cube at the size it had there (two users wish its old
  size). Of the test machine: dropped effects under load.
- Round 96 (fc539ccde): film 8 of 9, gates not run (disk full). Beat 9 red: the contrast of a word on a seat seen from its
  edge (I6 now skips a word on a slanted plane below 3 px a letter, a3842b272; a change of the check, not of the product), and
  the construct missed the 10 s of one `clock.step` as the burn began. Cause NOT found; it did not come back in round 97, where
  183 stack samples of the construct all show it waiting for events and never blocked in a call.
- Speed: the film ran at about half the speed of round 94. The programs of round 94 itself now need 57 s for a scene that took
  40 s in the afternoon, so most of it is the machine. The code costs 5-9 % more in a full room (three terminals, cube,
  cylinder; software renderer), an empty room the same. Not bisected; the smooth edges are the likely part.
- Round 97 (a3842b272): film 9 of 9, looked through by eye. 76 of 85 gates at first. Seven red ones pass alone (load of the
  machine), `test` is red only here (foot 1.16.2 knows no colors-light), `pull` still wanted a glow that 02310948b removed on
  purpose (gate corrected, fbbdfd281). gate-lib and selftests green alone. dev = 7ec3afb3d, then df9433a48.
- CI of 7ec3afb3d was red twice, both in tests: `pre-commit`, as the clean-up 6595803cd took tests/battle/lib-wm.sh from
  w16.sh (the session branch was red for it since the morning and nobody looked: look at the runs of the session branch too,
  and run `pre-commit run --all-files` before dev); `e2e`, as tests/agent.sh waited 10 s for a 10 s grace of the core
  (e873add89). W16's steps with Alt+y need a person: an injected key answers no security question, by design.
- Polish list, new: stood back from a cube, a pane has no glow under the pointer (rule 16 of construct-style.md): the panes
  pass the pointer on and the core tells moves only with a button down. Needs an input area per pane; clicks and drags work.
- CI of df9433a48: e2e red once more, this time a real bug of the XP split: xp started again before its desktop, so its
  windows came to lie 88 px to the left, over the icons (W2). Fixed in 712f2a01e (`icon_strip`), on dev.
- Gates of a round are /tmp/xr/steps88 now: my list had left out `e2e-1`, `e2e-2` and `pre-commit`, so only CI ran them.
  Known red only here: `test` (foot 1.16.2) and `e2e-2` (gate-0.9-session-units trips over Debian's foot-server.socket).
  Copy all binaries into wt/gate/target/debug, not some: mixed builds break the JSON that the gates read.
- CI of 712f2a01e: every job green (first time since the split).
- Vera (keyboard only, 712f2a01e; report in the scratchpad, evidence /tmp/persona-round/keep/vera) found two ways to lose
  what one types, both reproduced and fixed with red tests: 9bb45f847 a sheet that closes gave the keyboard to a program
  one had stepped out of beside a cube, also under a chat that had just opened; f9d8a9466 a terminal started at a cylinder
  glowed but the keys walked, the next one opened elsewhere, Return went to a side seat after a turn, and the key list had
  no keys of the cylinder. 3e537a905: the window list says `on the cube`.
- Vera, left: identical rows `Terminal` in the list (known); no mark on the cube that it has the keys (the bar says it);
  Settings shows `24 hours` for every view while nothing is set and XP keeps its own 12 h clock; Terminal/foot (known);
  no step-back hint in a cube desktop; the bar leaves out Tab with a cube; `Into face` with no cube open. The yellow square
  is the mark of injected input.
- Round 98 (3e537a905): film clean; `cube` red was real: a list opened while the camera still glided into the pane forgot the
  pane it came from (9fffd9645). `mc-sofa` red now and then: the gate looked for a row that a full column leaves out
  (7676409ae). `settings-dark` red only under load.
- 842723b0a: Escape closes the cylinder one looks at, as it does the cube, with a hint and a row in the key list; the
  programs stay. 700b5a162: the start card goes when a cylinder comes (they overlapped).
- Round 100 (700b5a162, on dev 12-26): film 9 of 9, looked through, clean; every gate green except the two known here
  (`test`, `e2e-2`). A film always runs all nine beats: beat 8 needs the cube of the earlier ones.
- `Into face` with no cube open is wanted: the key opens the cube with that window in it (reach_tests). Not a leftover.
- CI of 700b5a162: every job green.
- Rosa (cylinder, cube and mouse in the construct, 700b5a162; evidence /tmp/persona-round/keep/rosa). Reproduced with the
  replayer and fixed, each with a red test: 500d4c22f three programs with one name (now Terminal, Terminal 2); ab5d148ee the
  key list and the settings took one out of the program and the next words walked (the sheet now lies over the pane, also on
  the way into it and in a manager pane); 54e6de927 a turn from inside a program left it flat in front (the camera goes into
  the next one, or steps back before a free seat), a press on a seated program beside a cube went to the card under it, and
  the bar said `Return Fly in` while Return went to the program; d90eb3b6e two marks at a time beside a cube; ba8780734 an
  empty view shows `H Back to the start`, and a new cube takes a place that no cylinder covers.
- Rosa, no faults: the helper answers after 3 s (they looked after 2.8 s); the yellow square is injected input. Left: no
  step-back hint in a cube desktop; the start card does not name the cylinder.
- Round 101 (ba8780734, on dev 12-26 as 4cc7608c7): film 9 of 9, looked through, clean. 84 gates green. `keys` still wanted
  the old step out for the key list (gate corrected, 4cc7608c7); `tiling-disc` red once, green alone, cause not looked for;
  `test` and `e2e-2` red only here.
- CI of 4cc7608c7: every job green.
- Hana (moves programs by mouse, 4cc7608c7; evidence /tmp/persona-round/keep/hana). Reproduced and fixed with red tests:
  5661493ad a program dragged off a cylinder beside a cube stuck to the pointer (my fix of the press, 54e6de927, had opened
  that way); fe203ee8b a drag on the name of a program turned the view away, now the name is its handle, also onto a cylinder;
  c2ac94c2c the step back from a program of the window list went to an empty floor; d29970aa2 the card `Starting XP` stood
  over the bar; 6ca9adea5 Escape closed a cube behind the person.
- Hana, no fault or left: a plain drag on the window itself is for the program (Super+drag or the name moves it); the cylinder
  was behind them, not gone; rows of the key list take no click, so a cylinder comes by key or voice only; `Foot` of the
  launcher has no margin (the config of the user) and three names; `Fly in` without a key in the bar of a window; no picture
  in the window list for a window out of view.
- Round 102: film clean; red-first was a false alarm (the test of a feat run against the parent of a fix), corrected with
  self-tests in c54675543. Real find of gate-join-keys: letters typed into a window while a second window manager joined,
  a gap in the core between two swallows. Fixed in 0ecb0636c (D118 amended): old core 60-840 of ~9600, new 0 of ~37000.
- Round 103 (0ecb0636c): film 9/9 and clean, 86 steps green, red only the two known of the container (foot config test,
  e2e-2 session units). Pushed to dev 12-26. CI fully green.
  The owner can pull for the ZBook check.
- Control Panel window, 5a422c7b8 on the session branch: XP's Category View and Classic View at XP's size (684 x 513),
  measured on gb-control-panel-*.png. Four categories (those with a dialog), task pages with Back and Forward, menus and
  toolbar; what it cannot do is gray. `start_menu.control_panel: link` (default, as XP) or `menu`. Super+comma toggles it.
  Left: no Minimize and Maximize in our own windows (Help neither); Views and Go are gray.
- a5b79007c: the xp beat of the film goes through the window. Round 104 runs on it.
- Next: round 104, dev, CI; a short fresh simulated user on the xp settings; then the leftovers of all simulated users.
