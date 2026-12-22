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

## Open (owner list 12-14 12:50; order of work)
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
- 12-22 (local, ccr-972cd62a-5ol6rp at 4a208ec88, NOT on dev until the gates and the full take are green):
  review of the 31 commits of the local agent and the fixes for it; 0:59 (item 3) the pull is one motion
  (57da0413a) and the panes beside the cube glide when they make room (4a208ec88); 1:05 (item 4) no haze on
  the panes beside the cube (d4c5b7fcf); item 6 the xp beat follows the spawn of xp, balloon tail, taskbar
  icons; the paperclip greets once (5ea69f4b5); spoken captions do not overlap (6d30cddd7).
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
