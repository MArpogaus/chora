# Plan until 2027-01-03

Owner, 12-26: the ZBook daily drive waits; use the holidays until 3 January for autonomous development. A tour per look that shows
every feature and finds glitches, together with simulated users. Faster iterations with constant quality measures. Goals and
notes tight. Push back on contradictions.

## State
- dev = 0ecb0636c, CI green. Session branch d2b97658c: the Control Panel window, taskbar buttons of dialogs on every screen.
- Round 105 runs, the last one of the old kind: film 9 of 9 scenes; one check red, its allowance for the opening window is too
  short. When the gates are green: dev.

## Why the way of working changes
| Seen | Consequence |
|---|---|
| The strategy had 43 KB, a reset loaded 2 KB of it: goals got lost | `NOW.md` on one page, checked by a hook |
| 88 steps, 137 minutes of work, about 50 minutes on this machine; CI has more machines and took 7 minutes | full checks on CI in shards, here only what a change reaches (owner's idea of 12-09 and 12-26) |
| Four ways to act and judge: film, tour, acts, doors. The tour has 111 acts per look and runs nowhere | one engine, one list of acts per look |
| A dialog without a taskbar button passed every check, an eye found it | tours measure which features they show; pictures are looked at |

## Steps, in this order
1. **Fast tests.** `merge-gate.sh --changed`: from the changed files over the crate graph to the steps; what no rule knows runs
   everything. CI: the same table in shards of equal time, every push of the session branch. Long steps are cut
   (acts-construct 691 s). Proof: an old bug planted in each look turns its own shard red.
   *Done when* an xp change is checked here in about 4 minutes and CI answers in under 15.
2. **A tour per look** (xp, tiling, mc, construct, and moving windows between them) on the engine of the film. A report lists every
   key, door, setting and dialog that no act shows; the list comes from the product, not from memory. Doubled acts and doors
   go. From the same acts: the full tour (check) and the short film (to show).
   *Done when* each tour runs alone in its CI shard and its list has no gap without a written reason.
3. **Stacking core** in `crates/`: windows, order, focus, move, resize, snap, minimise, desktops, Alt+Tab as a list. No drawing, no
   `xp-` name, no Luna size. First the pure rules, then the state, `chora-xp` on top after each step with the same tests and
   tour. Tiling takes focus, floating windows and resizing with the mouse from it.
4. **The second look**, small, on the same core with another frame, other buttons and no taskbar. Any code copied from xp is a
   fault of the core. Its size in lines is the measure for "looks are small".
5. **Panel and desktop neutral:** names, texts and sizes of XP move into the look; the second look uses what it needs.
6. **Simulated users**, one fresh per look on its final state, and one who mixes looks. Findings: reproduce, red test, fix.
7. **Hand-over on 3 January:** dev green, films, a short list of what is open, the steps for the ZBook.

Between the steps, docs: one source per fact. `docs/` has 130,000 words; finished plans shrink to their decision, doubled
passages go. Each removal is archived here first and listed for the owner.

## Not in this plan
Pixel polish of XP beyond bugs, Volume Control window, render on demand, a theme system, the repository split, new voice models.

## Open list
- **All:** nothing found says so, a program name shows three ways (Terminal, foot, Foot), 24 h row against XP's 12 h clock.
- **xp:** "?" button, focus frame, underlined letters, right click on Start and speaker, "keep these settings?" countdown.
- **tiling:** mouse resize (step 3), layout names, count of hidden windows, open terminals stay dark after Light, "tags" wording,
  bar and borders change colour at different speeds.
- **construct:** no mark that a cube has the keys, no glow under the pointer when stood back, a new cylinder comes in front of
  windows, key list rows take no click, step-back hint in a cube desktop, mc pane hides behind a cylinder.
- **mc:** the Morning page speaks to engineers, "The day" twice, no arrow up, bold Inter in the question.
- **Tests:** `tiling-disc` red once in round 101, cause unknown. One `clock.step` over 10 s in round 96, cause unknown.
