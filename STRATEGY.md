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

## Open (owner 12-23 evening): cleanup and dedup BEFORE any fix, prepare the split, then pixel perfect
Owner: "xp start menu looks off, not like original. some glitches. panes in construct seam to move relative to camera
movement. try to spot all glitches and make this pixel perfect. use fable as advisor if helpfull. focuse on clenaup and
dedup before fixing anything. hav a claen and consitent codebase. reconsider and prepare the planned repo split."
The plan of the local agent (12-22) came with it: no split, no history rewrite; one change per commit; old plans and
files are removed only with the word of the owner. Two Fable reviews (read only) gave the lists below.

A. Cleanup, one commit each (work local, one full merge gate, then push):
 1. [done] rules of every look tested once in kit (testing::look). 2. [done] gates take key/inject/until_ok of gate-lib.
 3. dead: effects::take_wobbles, max=0 rows of cut-known.toml. 4. helper wiring into Runtime (four copies).
 5. names: voiced_word/voiced, heard/kit_focus -> focus; tests_moved.rs. 6. xp, mc log through plugin_log!.
 7. neutral fixtures in construct faces.rs, lower cut-known. 8. mc, construct state through typed wm::state::State.
 9. one meaning of unset dark mode (mc dark, construct light, tiling asks portal). 10. wm::give::hand + keep_keys in kit.
 11. rgb/hex helpers. 12. docs: D95 the one statement on repositories (project-structure, roadmap, xp-split).
B. Split preparation (D95 stays: core repo + one plugin repo after 1.0, per look later):
 cut-check counts run-time path escapes and core/kit -> plugin reads; a look is one directory (flavors/X, dist/session);
 package asset lists per plugin instead of crates/chora/Cargo.toml; one home of the notify costumes; marble.rs.
C. Ask the owner: remove plans/0.7*, 0.8*, rest-*; tests/gate-0.7-5.sh, gate-0.8-11.sh, battle w13-w15, capture scripts,
 demo/marble-shots.sh, demo/tour/notes.
D. Glitches of rec51 (seconds of the film), after A:
 1. World not rigid: the cube re-aims at the camera each frame (cube_faces -> host.aim(pose)), panes slide to a free slot
    when a glide ends (make_rooms, sh-89). 33 s ok; 52.4-52.9, 99.1-99.5 cube shrinks alone; 57.0-57.7 mc alone.
 2. 142.2 cylinder spawn: in one frame mc jumps, tiling gone, browser grey. 3. 52, 99, 140 Clippy stays over the construct.
 4. 48.1 dragged window vanishes at the edge, comes back bent. 5. xp start menu (below). 6. 30.6-65 foot pane black, no prompt.
 7. 134.0 mc snaps to dark in a frame, right column blank. 8. 1.6, 7.8 mc text gone for a frame.
 9. 42, 66, 137 hint bar and pill over the xp taskbar. 10. 102.8-105.7 tiling pane pale and empty.
 11. 126.8 "No helper" for 3 frames; pill peeks out under the tiling bar. 12. 157.6, 160 captions overlap.
 13. 164-173 labels cut mid word. 14. 151.5 notepad pulled out: frame lost, white strip. 15. 81-98 Recycle Bin cut by the
 screen edge; 96.7 tooltip under Clippy. 16. 2.5-6.2 mc scroll judders. 17. 26.7 mc right column blank, cube through mc.
 18. 38-41 uneven gaps, Foot/foot. 19. 22.0, 129.7 top bar pops, bars overlap. Taste: 39, 42 abrupt; burn small; pointer.
 Start menu: too low; Log Off/Turn Off not right aligned; separators short; Search has no icon, Run pale; All Programs
 opens detached; submenus without the blue frame; flat modern icons. Notepad menu in monospace. Generic beige task icons.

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
