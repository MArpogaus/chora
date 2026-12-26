# Demo spec "A morning with chora" (r3 12-08: owner interview; r2 12-07 free composition; acceptance for every take and every judge)

Source: the owner's demo prompts 11-11 ("windows float while standing back, flat at 1:1 in use"), 11-16 (clippy,
wobbly), 11-17 11:47 (the story: "real world workflow e2e no breaks"), 11-17 10:35 (turn the cube from xp, clippy
welcome), 11-17 14:20 ("smoother and more natural"), 12-05 17:02 (HUD, seams, drag out, burn), 12-05 20:31-20:34
(beat answers), 12-07 07:18 ("a seamless end to end example with construct being the bridge between views").
design/demo-playbook.md keeps the beat table; where they differ, this file wins. A take passes only if every line
below holds. The judge checks each line as PASS or FAIL with a frame number, then looks for anything else odd.

## Principles (apply to every frame)
P0 Spoken lines: the playbook calls the shipped agent tools; each line is shown as a caption. One feature
   caption per beat comes on top, after each look change settles. Takes: 1280x720 30 fps in development,
   final 1920x1080 30 fps.
P1 One story, no breaks: a person's morning, one take, no cut, no dissolve between looks.
P2 Free composition (owner interview 12-07): construct is only a view, nobody must use it; the demo uses it to
   show the novelty: the agent builds live views side by side in the space by voice (a pane, an xp view, a cube,
   a cylinder, mc plus panes); mouse and keys move and turn. A live window crossing looks is the central moment: a real app with visible state (foot running a command).
   Everything shown is production ready: real apps (foot, a browser, xp-era classics), no scripted fakes.
P3 Continuity: every motion is continuous at 30 fps: no frame where size, position, opacity or colour jumps; no
   window vanishes, doubles or shows a stale state; z-order never flips (a held window is always in front).
P4 Each look in its own costume: inside a look, every chora overlay (hint bar, HUD, helper, cards, toasts) wears
   that look's style; construct's glass HUD shows only in construct.
P5 Authentic xp: what xp shows matches Windows XP SP2/SP3 Luna (items, wording, order, behaviour). Nothing xp
   never had (no Lock button in the Start menu: XP has Log Off and Turn Off Computer). Strict: chora-only items
   (lock, screenshot, helper chat) only by keys (Win+L, PrtSc) and XP's own places (Log Off dialog, tray).
P6 Natural pace: no stretch over 2 s where nothing moves except the pointer; no beat longer than its point needs;
   the pointer moves like a hand (eased, no teleport), and every click lands on what it names.
P7 Honest: the helper asks before a risky act, confirmed by a click on Yes; one helper name in the whole take, in each look's costume.

## Beats (expected behaviour, in order)
1 mc morning. First frame: the settled mc page of the morning (agenda, mails, brief; seeded file); nothing clipped
  (the "Overnight" heading whole). The top task card "Record a chora screencast" leads. The mc side column
  hides (Super+n) for about 2 s.
2 Screencast. The person presses Start on the task card; the helper card asks; the person clicks Yes; recording
  shows. Cards fade in and out (>= 150 ms).
3 Fly out to construct. From mc, the view flies out: mc becomes a live view in the space. By voice the person
  spawns an xp view next to it, then a cube, then panes (foot, a browser), and arranges them with the mouse. The
  person turns to the xp view; while standing back, xp's windows float as planes in front of their face,
  staggered by stacking (11-11). The person steps into xp: windows lie flat at 1:1; nothing floats while xp is
  in use (owner 12-07: "window already floating while xp in BG" is a FAIL). The cube turns by keys inside xp
  (Ctrl+Alt+arrows); the taskbar pager stays, with a visibility setting (taskbar.pager).
  No drag-out from xp in use (owner 12-08: "We fly out to qibe, then drag the window from it to construct"):
  the person flies out to the cube first, then grabs a window from the xp face and pulls it off; it lifts and follows the pointer at
  constant size, stays in front of the cube in every frame, and drops into the space as a pane. Seams of the
  cube never open.
4 Tiling by voice. In construct the person says "open a tiling desktop"; a tiling face comes, the view flies in.
  Rice showcase: three windows tile in with motion and gaps (each grows from its slot, no pop); the editor
  opens chora-tiling.yaml; the person edits gaps and colours and saves; gaps and colours animate to the new
  values, window contents do not jump. Fly out back to construct with the tiling face intact (no grey tile).
5 xp. Drag in: the person drags the pane onto the xp face; it stays in front of the cube until it lands, then
  settles into the face at 1:1 (never behind the cube, never vanishing). The person steps into xp. Our own paperclip
  helper (no MS art or name) greets on entry (welcome balloon) and opens on a click on itself, in xp costume. Start menu, Control
  Panel, Notepad, tray volume: authentic XP (P5); the tray clock reads the take clock.
6 Dark mode. Back in construct (fly out); one setting switches dark: construct, tiling, mc and shared parts
  crossfade to dark; xp keeps Luna. HUD pills fade with the space (no one-frame drop).
7 Cylinder. The cube morphs smoothly into a true curved cylinder over a blurred wallpaper (blur fades in).
8 Facts. Fact panes slide slowly over the cylinder; each readable for >= 3 s; the last stays >= 3 s.
9 Ashes. The person asks to burn everything; the helper asks; a click on Yes. The apps close (not only hide). Every pane burns from its edges, warm and
  realistic, to 100 %; ashes drift, settle and stay visible; the closing caption follows within 1.5 s with no
  top bar or pointer over it; fade to black.

## Judge protocol (r2 on)
- Two fresh opus viewers (the xp one compares with real XP screenshots found online), independently: one checks P1-P7 and the beat lines above as a checklist, one is an
  "XP and look authenticity" pass (P4, P5) on full-size frames of every look. Both also list anything else a
  first-time viewer would find odd. A finding names its frame and the spec line.
- Verdict: any FAIL or BLOCK/MAJOR/MINOR is FIX (when the budget ends with only MINORs open, weak sub-steps are cut for a clean take); COSMETIC goes to the known issues. The PM watches the 1 fps sheet
  himself before any take goes to the owner.
- Fix lanes get spec lines, and their checks assert during motion (z-order, flatness, continuity), not only end
  states.
