# Plan until 2027-01-03

Owner, 12-26: the ZBook daily drive waits; use the holidays until 3 January for autonomous development. A tour per look that shows
every feature and finds glitches, together with simulated users. Faster iterations with constant quality measures. Goals and
notes tight. Push back on contradictions.

## State (12-27, morning)
- dev = 38a1dd175, green there. ba2dfb787 (session branch) wholly green too; 316ca981e follows after its own run.
- **Step 5 done:** each tour shows all that its look can do; gaps: `demo/tour/unshown.toml`. Films sent on 12-27; new takes
  only in step 8. Weak spot: empty terminals in construct.
- **Step 6, long runs** (`tests/soak.py LOOK --minutes N --seed N`: random acts, rest after 60, checks). No crash of chora. Bound 4 MB.

  | Look, seed | Acts | Red rounds | Core, each 1000 acts | Look, each 1000 acts |
  |---|---|---|---|---|
  | xp 11 | 13,320 | 30: 24 text behind the chat was measured, 6 rest too short | +0.5 MB | **+1.6 MB** |
  | mc 11 | 11,820 | 6: 5 text under a notice was measured, 1 rest too short | +0.5 MB | 0 |
  | construct 6 | 9,300 | 1: the window list | -0.2 MB | +0.3 MB |
  | tiling 22 | 12,120 | 1: asked while a window opened | -0.6 MB | 0 |

  All but the window list were faults of the check, fixed since (457f75ced, 6fbcfc5f3).

  The core stays under the bound in all four looks. **`chora-xp`** (seed 31, a sample each minute, still running): 28 MB, one step of
  14 MB within a minute, then level for ten minutes: a step, no steady growth; what makes it is not known.
- Found so and fixed: a hidden window with the keyboard in mc, keyboard lost after the chat, clicks swallowed for 10 s after the
  launcher of tiling, a chat opened right after login without its look, the window list of construct beside an open chat (ba2dfb787), and no keyboard at all after
  a program ended while construct flew to it (8dfc2db27). The last two probably were the red of construct 6; it was not replayed.
- **Package** on a clean Fedora 44: no look started where no keyboard layout is set (fixed, 5d1f60265); now all four start as from the login
  screen, with a gate (`tests/gate-package-starts.sh`). **Hotplug** in all four looks: windows of xp stood off the edge (fixed, 897824761).
- **Questions to the owner:** a second screen is wholly black in construct and mc (as documented): fine for the ZBook? The font of mc pulls
  330 MB of texlive, ruby and perl into the package: ship the font, or take another? In a cube face nothing says how to get out: since 12-05 no hint may stand over a look; four
  seconds on entering, as in a window (your word of 12-25)?
- **Step 7 started.** Users of 12-27 on tiling and construct: all goals but the time (the helper is a stand-in) and, on tiling, the
  screenshot (a stand-in as well). Fixed: Foot is not found as a terminal, hidden windows left no trace, Super+X silent without a marked
  window, Return against Enter, "Look" beside "Looks", the notice without room named a wrong key. Users for xp and mc at work.
- **Test here in Fedora:** `tests/fedora.sh COMMAND` (CHORA_ENGINE=docker, dockerd --data-root /tmp/xr/docker).

## Why the way of working changes
| Seen | Consequence |
|---|---|
| The strategy had 43 KB, a reset loaded 2 KB of it: goals got lost | `NOW.md` on one page, checked by a hook |
| 88 steps, 137 minutes of work, about 50 minutes here. CI runs fully only on dev, without mc, construct and acts | every gate in CI shards on the session branch, here only what a change reaches (owner's idea of 12-09 and 12-26) |
| Film, tour, acts and doors act and judge side by side; the tour (111 acts for all looks) runs nowhere | acts harness judges, tour records, the film is one script on top |
| A dialog without a taskbar button passed every check | tours show the features, pictures are looked at |

## Steps, in this order (both reviews of 12-26 are worked in)
1. **Fast tests.** CI: one build, then 16 gate jobs side by side (construct 4, tiling 3, looks 3, tours 3, xp, mc, endurance), everything
   on each push; here only the gates that a change touches. A whole run of the gates takes 14 to 23 minutes, the goal is 15.
   Push to dev only when the session branch has no run going: both wait for the same runners.
   One bug planted per look (12-26) showed the holes of the net; they are closed (7e26c02b4 and the acts of tiling and construct).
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
4. **Then the bugs:** done, on dev (12-26).
5. **Tours complete.** xp first: its planted bug passed everything. Keys, settings, methods and dialogs come from the product (`settings.get`, schemas, `clients.list`, a list
   per look); shown means the runtime logged the act. Gaps first in xp and tiling, then construct and mc (all four done). From the same acts:
   the full tour as a check and a short film to show. Doors keep the cells that test absence.
6. **Daily driver without the ZBook:** a long run per look for crashes and leaks, install from the package, hotplug; flaws of the
   open list that block or lose work come at once, whatever step runs.
7. **Simulated users**, a fresh one per look that changed. Findings: reproduce, red test, fix.
8. **Hand-over on 3 January.** Nothing new on the last day: dev green, films, open list, steps for the ZBook.

Dropped first if time runs short, in this order: hotplug outside tiling, simulated users for looks that did not change.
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
- **All:** a program name shows three ways (Terminal, foot, Foot), 24 h row against XP's 12 h clock.
- **xp:** "?" button, focus frame, underlined letters, right click on Start and speaker, "keep these settings?" countdown.
- **tiling:** layout names, open terminals stay dark after Light, "tags" wording,
  bar and borders change colour at different speeds.
- **construct:** no mark that a cube has the keys, no glow under the pointer when stood back, a new cylinder comes in front of
  windows, key list rows take no click, a dropped window pulls the person into the face, mc pane hides behind a cylinder.
- **mc:** a dropped window shows after 673 ms (492 on 11-19), the Morning page speaks to engineers, "The day" twice, no arrow up, bold Inter in the question.
- **Tests:** One `clock.step` over 10 s in round 96, cause unknown.
