# Plan until 2027-01-03

Owner, 12-26: the ZBook daily drive waits; use the holidays until 3 January for autonomous development. A tour per look that shows
every feature and finds glitches, together with simulated users. Faster iterations with constant quality measures. Goals and
notes tight. Push back on contradictions.

## State (12-26, evening)
- dev = 727d13b86, whole CI green (22 of 22, gates included). In it: docs pruned, foot 1.26 colours, a text for a terminal is never
  lost, the tours of xp and tiling green. ZBook commands (2c) sent on 12-26.
- **Building is stopped (owner, 12-26): the structure is thought through first.** An architect (Opus, xhigh) drafts it, an Opus and a
  Fable judge review it (high), the plan is sharpened, open questions go to the owner in a dialog. KISS and POLS. Occasion: "no wm
  code in core"; stacking code in `chora-kit`. Nothing of step 3 is built before the owner has answered.
- Local in wt/fix, not on dev: 561f4f3d4 (tours of xp and tiling as CI steps), ce0ee6793 (geometry into the kit, undecided).
- Tours of mc (1 red: the launcher ends undeclared), handover (Send To Tiling fails, libx264) and construct (window does not become
  a pane) are red on Fedora; causes not found yet.
- **Test here in Fedora:** `tests/fedora.sh COMMAND` (CHORA_ENGINE=docker, dockerd --data-root /tmp/xr/docker).

## Why the way of working changes
| Seen | Consequence |
|---|---|
| The strategy had 43 KB, a reset loaded 2 KB of it: goals got lost | `NOW.md` on one page, checked by a hook |
| 88 steps, 137 minutes of work, about 50 minutes here. CI runs fully only on dev, without mc, construct and acts | every gate in CI shards on the session branch, here only what a change reaches (owner's idea of 12-09 and 12-26) |
| Film, tour, acts and doors act and judge side by side; the tour (111 acts for all looks) runs nowhere | acts harness judges, tour records, the film is one script on top |
| A dialog without a taskbar button passed every check, an eye found it | tours show the features, pictures are looked at |

## Steps, in this order (both reviews of 12-26 are worked in)
1. **Fast tests.** CI on the session branch: one build, then shards xp 1, tiling 2, construct 3, mc 1, cross-look 3 beside the jobs of
   today; first cut acts-construct (691 s) and drop what runs twice (persona-selftest, xp and agent in e2e, ratchets).
   No `--changed`: CI runs everything per push in under 15 minutes, here only the gates that a change touches, by hand.
   *Done when* a planted bug per look turns its shard red and the time is measured (goal: CI under 15 minutes).
2. **The net.** The tours of xp and tiling run as a check in CI, repaired where they aged, before the refactoring starts.
2b. **Docs** (one yes of the owner, 12-26), done by 12-29: finished plans in `plans/`, doubled passages of configuration.md and api.md,
   outdated ones of roadmap.md. Archive here, shorten on dev, the list to the owner on 12-29. **Shortened** (f35d59100, 139,011
   to 124,799 words; old copy in `archive/docs-12-26/`); the list goes to the owner with the push to dev.
2c. **ZBook check by the owner** ("once, soon", 12-26): asked for on the day step 1 puts the first proven commit on dev, 12-27 at the
   latest; before step 3 changes focus and windows. The commit is the head of dev then. Commands, in the clone of chora:
   `git pull`; `mv vendor vendor.old; mv .cargo/config.toml .cargo/config.toml.old` (a stale vendor folder broke the build on
   12-25; it is not from this repository); in a Fedora 44 toolbox on secureblue
   `sudo dnf install $(grep -vxE 'cargo|clippy|rust' dist/fedora-build-requires.txt)` (brings libudev by systemd-devel);
   `cargo build --release`; then in each look, hands off: `tests/live-check.py`. The tables come back to the session.
3. **Stacking core** in `crates/chora-kit/src/wm/stacking/` (kit does not know chora-draw, so "no drawing" is enforced), from the code
   that exists. Small steps, xp the same after each: (a) pure functions; (b) `Metrics` instead of Luna constants; (c) tiling
   resizes with the mouse on them, the first real second user; (d) xp's focus onto the kit's `Focus`, alone; (e) window list,
   order, minimise, maximise; (f) drag and resize state; if time is left (g) desktops and switcher list. Before (e): the
   command lists of the main xp operations as recorded tests. Values in, `Change`s out, no `Look` trait. No new feature inside.
4. **The proof is tiling** (owner, 12-26: no example, no fifth look). Tiling runs its floating windows on the core. The tests of
   the core use frames that XP never had: a title bar only, uneven sides, no smallest size of Luna.
5. **Tours complete.** Keys, settings, methods and dialogs come from the product (`settings.get`, schemas, `clients.list`, a list
   per look); shown means the runtime logged the act. Gaps first in xp and tiling, then construct and mc. From the same acts:
   the full tour as a check and a short film to show. Doors keep the cells that test absence.
6. **Daily driver without the ZBook:** a long run per look for crashes and leaks, install from the package, hotplug; flaws of the
   open list that block or lose work come at once, whatever step runs.
7. **Simulated users**, a fresh one per look that changed. Findings: reproduce, red test, fix.
8. **Hand-over on 3 January.** Nothing new on the last day: dev green, films, open list, steps for the ZBook.

Dropped first if time runs short, in this order: gap-free tours of construct and mc, 3 (g).
After 3 January: panel and desktop neutral (a move out of `plugins/chora-xp/` and a neutral protocol, not a renaming).

## Decided by the session, to be told
- The core is a library, not a program: one program must own the keyboard. Changes D73 and docs/xp-split.md (record with step 3).
- The Luna frame library keeps its place; its name `chora-stack` changes when the core exists, to avoid confusion.

## Owner answers 12-26 (dialog, binding)
1. Second user of the stacking core: only tiling. 2. XP's look is frozen: bugs yes, new detail no, the rebuild changes no pixel.
3. Docs: one yes for all finished plans and doubled passages: archive here, shorten on dev, then a list of everything to the owner.
4. ZBook: the owner runs the live check once, soon, in each look; what is slow is fixed before 3 January.

## Not in this plan
Neutral panel and desktop, pixel polish of XP beyond bugs, Volume Control window, render on demand, a theme system, the repository split, new voice models.

## Open list
- **All:** nothing found says so, a program name shows three ways (Terminal, foot, Foot), 24 h row against XP's 12 h clock.
- **xp:** "?" button, focus frame, underlined letters, right click on Start and speaker, "keep these settings?" countdown.
- **tiling:** mouse resize (step 3c), layout names, count of hidden windows, open terminals stay dark after Light, "tags" wording,
  bar and borders change colour at different speeds.
- **construct:** no mark that a cube has the keys, no glow under the pointer when stood back, a new cylinder comes in front of
  windows, key list rows take no click, step-back hint in a cube desktop, mc pane hides behind a cylinder.
- **mc:** the Morning page speaks to engineers, "The day" twice, no arrow up, bold Inter in the question.
- **Tests:** `tiling-disc` red once in round 101, cause unknown. One `clock.step` over 10 s in round 96, cause unknown.
