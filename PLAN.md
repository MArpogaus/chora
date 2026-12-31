# Plan until 2027-01-03

Owner, 12-26: the ZBook daily drive waits; use the holidays until 3 January for autonomous development. A tour per look that shows
every feature and finds glitches, together with simulated users. Faster iterations with constant quality measures. Goals and
notes tight. Push back on contradictions.

## State (12-30, evening)
- **New order of the owner (12-30):** "double tokens this week, only 25 % used. Ultracode. Massive test swarms in sub sessions. Push towards perfection."
- **Answers of the owner (dialogs, 12-30, binding):** a second screen in construct and mc: build both. All windows of construct at once, one key: build it.
  A row "Text size" in the shared settings, all looks: yes. The package ships the four font files of mc; other programs a person installs
  by hand (no file manager, no editor recommended). Sub-sessions draft repairs on branches `swarm/AREA`; this session reads, tests and takes them; only it
  touches dev; it deletes the branches at the end.
- **Review by 26 readers** (12-30, commit 9f90837cf): 73 findings stand, 65 without doubles: `tools/swarm/repair/*.json`. Worst: no lock before suspend in xp, construct and mc,
  menus cut at the edge of a tile, no full screen in xp and construct, a lid that closes, a stuck modifier.
- **Swarm** (`tools/swarm/`): repair sessions for input, outputs, render, ipc, session, tiling, xp, construct, mc, services, text-size, space-two; test sessions by area.
  Tests that need the repaired code wait for it. Users 29 and 30 (Ella tiling, Marek construct): not yet; findings in `repair/tiling.md`, `repair/construct.md`.
- dev = 323f1b2fe (groups 1 to 11), its own CI RED: hotplug xp (xp stuck for seconds after a screen comes; measuring). Next `hold/g12`,
  `hold/g13b`, `hold/g14b` + text size. January: `tools/swarm/findings/january.md`.
- Questions left for the hand-over: hint on a cube face, the voice agent awake or asleep, the judge after 01-03, `docs/rig.md` (no `tools/rig` in git).
- **Here:** `tests/fedora.sh COMMAND` (CHORA_ENGINE=docker, dockerd --data-root /tmp/xr/docker). Look with `df` before a big build. The links of
  `/tmp/claude-0/ct3` `plugins`, `flavors`, `crates`, `services` into `wt/fix` must exist, else gates find no art.

## Why the way of working changes
| Seen | Consequence |
|---|---|
| The strategy had 43 KB, a reset loaded 2 KB of it: goals got lost | `NOW.md` on one page, checked by a hook |
| 88 steps, 137 minutes of work, about 50 minutes here. CI runs fully only on dev, without mc, construct and acts | every gate in CI shards on the session branch, here only what a change reaches (owner's idea of 12-09 and 12-26) |
| Film, tour, acts and doors act and judge side by side; the tour (111 acts for all looks) runs nowhere | acts harness judges, tour records, the film is one script on top |
| A dialog without a taskbar button passed every check | tours show the features, pictures are looked at |

## Steps, in this order (both reviews of 12-26 are worked in)
1. **Fast tests**, 2. **the net**, 2b. **docs** (old copy in `archive/docs-12-26/`): done. Push to dev only when the session branch has
   no run going: both wait for the same runners.
2c. **ZBook check by the owner:** in the week of 12-28 (owner, 12-26); nothing waits for it. Commands, in the clone of chora, on dev:
   `git pull`; `mv vendor vendor.old; mv .cargo/config.toml .cargo/config.toml.old` (a stale vendor folder broke the build on
   12-25; it is not from this repository); in a Fedora 44 toolbox on secureblue
   `sudo dnf install $(grep -vxE 'cargo|clippy|rust' dist/fedora-build-requires.txt)` (brings libudev by systemd-devel);
   `cargo build --release`; then in each look, hands off: `tests/live-check.py`. The tables come back to the session.
   By hand, since nothing here has them: the microphone key and both brightness keys in each look; "Open" in a program (does it float?).
3. **Structure first** (owner, 12-26 evening; design `STRUCTURE.md`), 4. **the bugs**, 5. **tours complete**, 6. **daily driver without the
   ZBook** (long runs, package, hotplug): done.
7. **Simulated users**, a fresh one per look that changed. Findings: reproduce, red test, fix.
8. **Hand-over on 3 January.** Nothing new on the last day: dev green, films, open list, steps for the ZBook.

| Day | Work |
|---|---|
| 12-30, 12-31 | swarm: repairs drafted, read, taken in small groups, each through the whole CI to dev. **Last draft of the first wave: 12-31 14:00 UTC** |
| 01-01 | the three new things in; second wave of simulated users and real programs on the repaired code. **Last draft of all: 01-01 20:00 UTC**; after it only what loses work, windows, the keyboard or the session |
| 01-02 | only repairs. Full CI, long runs, package, films, hand-over text (`reports/handover-01-03.md`) |
| 01-03 | hand-over, nothing new |

Dropped first if time runs short, in this order: hotplug outside tiling, simulated users for looks that did not change.
After 3 January: text typed at a start, only if the ZBook shows it (`reports/design-typed-at-a-start.md`). Then `switch::Walk` (kit) and `Switcher` (xp stack) step and forget windows in the same way: one of them. The seam in xp, `window.set`, the folder of the kit. A resized program shows its new size one frame before its look has drawn the frame (film of xp, 12-28): the core waits for the look, a few milliseconds at most. Panel and desktop turn neutral when a second look needs them.

## Decided by the session, to be told
- "Structure first" covers what the owner gave no date (told 12-26). The voice agent hears and does nothing at a locked screen (12-31).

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
- **All:** the notice of a screenshot is gone after 6 to 10 s; helper words (atlas, idle); an appointment needs a file; window titles say "foot" where the lists say "Foot (Terminal)"; 24 h row against XP's 12 h clock.
- **xp:** a notice covers the tooltip of the speaker below the pointer; no way by mouse to another desktop, "libreoffice" in the notice of a start (Greta); "?" button, focus frame, underlined letters, right click on Start and speaker, "keep these settings?" countdown.
- **tiling:** the hint "Next layout" covers the dots of a window, buttons over those of Document Viewer, layout names, "tags", "Looks", "main area" wording, bar and borders change colour at different speeds, no mark on a window kept on top, the calendar is waybar's own, "Connected" does nothing, bright border while the chat has the keys (the core tells nobody when a layer takes them: needs an event, January).
- **construct:** a drag of a window's corner does nothing (Emil); the room turns white far out, a letter typed within 50 ms after a choice in the list is lost (software rendering here), "Fly in" without a key in the bar; words "pane", "face"; no mark that a cube has the keys, no glow under the pointer when stood back, a new cylinder comes in front of
  windows, a dropped window pulls the person into the face, mc pane hides behind a cylinder.
- **tiling, chat (Petra):** the notice covers a corner of a window.
- **Two screens:** the tail of a notice of xp misses its button once the clock is hidden; no settings for screens; the glow of a window reaches over the edge of the other screen; paperclip over a maximised window.
- **mc:** small writing from a sofa; no arrow up, bold Inter in the question, enter shifts on the Agenda page (Anton).
- **After 3 January:** the first size of a window waits for its look (the core sends none, the tile size follows 1 ms later). a click on a row of the key list acts in tiling and construct too, as in mc (shared code). Owner's word: two windows on one page in mc (its design is one).
- **Tests:** pre-commit in `to_dev.sh` failed once (12-29, clippy-driver of chora-scene, exit 2) and was clean in six runs after it; cause not proven,
  the script keeps the whole output now. One `clock.step` over 10 s as a burn began (film of round 96, disk full then; not again in round 97; cause not proven). Only films
  and tests call it. Watch the takes of step 8.
