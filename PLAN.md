# Plan until 2027-01-03

Owner, 12-26: the ZBook daily drive waits; use the holidays until 3 January for autonomous development. A tour per look that shows
every feature and finds glitches, together with simulated users. Faster iterations with constant quality measures. Goals and
notes tight. Push back on contradictions.

## State (12-26, evening)
- dev = 493ea97f1 (steps 3 to 5, the tours). Green on the session branch; dev's own run had one red: a test of voice that read the
  number of a process before the shell had written it. Fixed on the session branch (e7cbc6d05), which waits for its run.
- Step 5, first half: each tour shows all that its look can do, no gap, no red (12-26): xp 95 acts, tiling 116, construct 96, mc 77.
  Reasons for what is left out: `demo/tour/unshown.toml`. Found on the way and fixed: construct's settings were grey over a dark window
  and lit the window behind; a window that a helper pulls stayed on its face; mc's settings opened under the drawer.
- Three reds of the first push, all in tests: two gates raced a slow runner; the new chapter of construct did not end programs that
  `choractl run` had started, which belong to no session.
- Step 5, second half: `demo/tour/film.py` cuts a film per look from its tour. The first take of construct broke: `choractl record`
  ended when a plugin ended during a recording (fixed). The films are recorded again.
- Step 6 begun: `tests/soak.py LOOK --minutes N --seed N`, random acts of a person, rest after 60, then checks. About 7,000 acts
  so far: no crash. Found and fixed: the key list and the settings stayed when a terminal took the keyboard, and
  Escape did not reach them (tiling, mc, construct); mc said that nobody held the focus after the launcher closed.
  Open: does the memory of the core level off (it swings by 15 MB); a pale "Show column" in mc, seen once.
- mc: a window dropped on it shows after 673 ms (debug build), 492 on 11-19; 100 ms won on 12-26, the rest probably the full column.
- Step 4, causes: menus of xp took no click on a second screen (output against scene coordinates); construct's tour pulled a window
  the way the owner gave up on 12-08; the mc gate and tour took a door before mc had placed it. All five tours are green and run
  in CI on each push. Tiling resizes a floating window with Super and the right button.
- Found by `mc-scale`, which was no slow runner: the core counted a layer's pixels for each command and mc the rows for each panel; a
  save of 300 panels takes 0.6 s instead of 3.4 s (debug), and the gate has 2.5 s for it.
- Found by a red `settings-dark` in CI: a click on "12 hours" took the whole look of mc down for a moment, and the next click was lost
  (a1286655b). The handover tour took 14 to 19 minutes for pictures that nobody reads, now 4 (e58fac37b).
- **Test here in Fedora:** `tests/fedora.sh COMMAND` (CHORA_ENGINE=docker, dockerd --data-root /tmp/xr/docker).

## Why the way of working changes
| Seen | Consequence |
|---|---|
| The strategy had 43 KB, a reset loaded 2 KB of it: goals got lost | `NOW.md` on one page, checked by a hook |
| 88 steps, 137 minutes of work, about 50 minutes here. CI runs fully only on dev, without mc, construct and acts | every gate in CI shards on the session branch, here only what a change reaches (owner's idea of 12-09 and 12-26) |
| Film, tour, acts and doors act and judge side by side; the tour (111 acts for all looks) runs nowhere | acts harness judges, tour records, the film is one script on top |
| A dialog without a taskbar button passed every check, an eye found it | tours show the features, pictures are looked at |

## Steps, in this order (both reviews of 12-26 are worked in)
1. **Fast tests.** CI: one build, then 16 gate jobs side by side (construct 4, tiling 3, looks 3, tours 3, xp, mc, endurance), everything
   on each push; here only the gates that a change touches. A whole run of the gates takes 14 to 23 minutes, the goal is 15.
   Push to dev only when the session branch has no run going: both wait for the same runners.
   Trial 12-26, one bug planted per look: mc: `mc-sofa` and `mc-remote` red. construct: only a unit test and, by chance, a tooltip; the
   tours of construct, mc and handover ran and passed. tiling: only a unit test. xp: nothing. Since then a test in xp (7e26c02b4),
   the acts of the tags in `acts-tiling`, and a click on the side of the cube in `acts-construct-cube`.
2. **The net.** The tours of xp and tiling run as a check in CI, repaired where they aged, before the refactoring starts.
2b. **Docs** (one yes of the owner, 12-26), done by 12-29: finished plans in `plans/`, doubled passages of configuration.md and api.md,
   outdated ones of roadmap.md. Archive here, shorten on dev, the list to the owner on 12-29. **Shortened** (f35d59100, 139,011
   to 124,799 words; old copy in `archive/docs-12-26/`); the owner has the full list (12-26).
2c. **ZBook check by the owner:** in the week of 12-28 (owner, 12-26); nothing waits for it. Commands, in the clone of chora, on dev:
   `git pull`; `mv vendor vendor.old; mv .cargo/config.toml .cargo/config.toml.old` (a stale vendor folder broke the build on
   12-25; it is not from this repository); in a Fedora 44 toolbox on secureblue
   `sudo dnf install $(grep -vxE 'cargo|clippy|rust' dist/fedora-build-requires.txt)` (brings libudev by systemd-devel);
   `cargo build --release`; then in each look, hands off: `tests/live-check.py`. The tables come back to the session.
3. **Structure first** (owner, 12-26 evening, against the advice "bugs first"). The design is `STRUCTURE.md`, reviewed by two judges.
   (a) take the stacking commit off the line (done, archived), words, `cut-check` guards the links of core and kit;
   (b) kit diet: `stack`, `kept`, `give`, `geometry`, `modes` go to their only user, two traits go;
   (c) xp's keyboard onto the kit's `Focus`, alone, red tests first, only with green tours of xp (both judges: highest risk).
4. **Then the bugs:** built, see State.
5. **Tours complete.** xp first: its planted bug passed everything. Keys, settings, methods and dialogs come from the product (`settings.get`, schemas, `clients.list`, a list
   per look); shown means the runtime logged the act. Gaps first in xp and tiling, then construct and mc (all four done). From the same acts:
   the full tour as a check and a short film to show. Doors keep the cells that test absence.
6. **Daily driver without the ZBook:** a long run per look for crashes and leaks, install from the package, hotplug; flaws of the
   open list that block or lose work come at once, whatever step runs.
7. **Simulated users**, a fresh one per look that changed. Findings: reproduce, red test, fix.
8. **Hand-over on 3 January.** Nothing new on the last day: dev green, films, open list, steps for the ZBook.

Dropped first if time runs short, in this order: gap-free tours of construct and mc, 3 (c).
After 3 January: the seam in xp, `window.set`, the folder of the kit. Panel and desktop turn neutral when a second look needs them.

## Decided by the session, to be told
- "Structure first" covers what the owner gave no date; what the owner dated January stays there. Told on 12-26.

## Owner answers 12-26 (dialog, binding)
1. No fifth look; tiling is the second user of shared window code. 2. XP's look is frozen: bugs yes, new detail no, the rebuild changes no pixel.
3. Docs: one yes for all finished plans and doubled passages: archive here, shorten on dev, then a list of everything to the owner.
4. ZBook: the owner runs the live check once in each look, in the week of 12-28; what is slow is fixed after it.

5. Evening, on `STRUCTURE.md`: the themable stacking logic lives **inside xp**, from January, never in core or kit. The core rule is
   checked by a script now, the kit moves to its own folder in January and goes with the plugins after 1.0. Structure comes before
   the bugs. One command for windows in every look (`window.set`), in January.

## Not in this plan
Neutral panel and desktop, pixel polish of XP beyond bugs, Volume Control window, render on demand, a theme system, the repository split, new voice models.

## Open list
- **All:** nothing found says so, a program name shows three ways (Terminal, foot, Foot), 24 h row against XP's 12 h clock.
- **xp:** "?" button, focus frame, underlined letters, right click on Start and speaker, "keep these settings?" countdown.
- **tiling:** layout names, count of hidden windows, open terminals stay dark after Light, "tags" wording,
  bar and borders change colour at different speeds.
- **construct:** no mark that a cube has the keys, no glow under the pointer when stood back, a new cylinder comes in front of
  windows, key list rows take no click, step-back hint in a cube desktop, mc pane hides behind a cylinder.
- **mc:** the Morning page speaks to engineers, "The day" twice, no arrow up, bold Inter in the question.
- **Tests:** One `clock.step` over 10 s in round 96, cause unknown.
