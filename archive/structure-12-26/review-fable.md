# Review of the structure draft (judge: structure)

Read: the draft, `git show ce0ee6793`, the six docs, RULES.md, PLAN.md, `archive/pm/answers.md`, and the code
cited below. I built and ran nothing.

## 1. Verdict

**Accept with changes.** The large structure holds, and the draft is right that the stacking code does not
belong in the kit and that no rebuild fits before 3 January. But it defends the present code where it was
asked to challenge it: it turns the owner's stacking wish into "never" without asking, it has no interface
for goal 3, and its rule does not exclude the commit that caused the objection.

## 2. Findings, by weight

**F1. The owner's stacking wish is dropped silently, and a leaner way is missed.**
Evidence: the owner, 11-14: "separate the theming code from the stacking window manager logic ... so we can
at a later point mimic modern OS X or Windows or something completely new" (`archive/pm/answers.md:330`,
also `:324`); RULES.md §3 xp: "the stacking core comes next" (do not ask again). The draft answers in a
table of rejected alternatives (section 6), a "never" list (shared list and order; "splitting xp's `Wm`") and
step 7, which dissolves `chora-stack`. Section 8 lists no contradiction with these words, and section 9 does
not ask; question 3 hides the decision behind a mouse binding.
What follows: the draft is right on *where not* (kit) and *when not* (now, xp frozen). It is wrong on
"never". The wish is a seam **inside the look**, not a library shared with tiling: window logic that names no
Luna and reads `Metrics` and an asset folder. That code can live in `plugins/chora-xp/stack`: plugin side,
outside kit and core, so both rules hold. The proof needs no fifth look: tests with frames XP never had
(PLAN step 4) and the neutral folder that `xp-split.md` already describes. The kit gets only what tiling
calls.
Change: add this as an alternative and as owner question 1. Keep the `Metrics` half of ce0ee6793, with the
files back in xp's stack library (they came from there: `stack/src/window.rs` −312, `wm.rs` −190). Drop
"never" for splitting `Wm`. Hold step 7 until the owner answers. Add a ratchet: lines that name Luna in
`plugins/chora-xp/src/wm*` and `stack/src` (18 today) only fall.

**F2. Goal 3 has no interface.** Section 4.3 lets a caller read (`state.get`) and move a window between
looks (`window.give`). It has no way to arrange windows *inside* a look.
Evidence: every look reports `minimized`, `maximized`, `fullscreen`, `floating`, `desks`, `rect`
(`crates/chora-kit/src/wm/state.rs:38-70`), but the verbs differ: `tiling.focus`
(`chora-tiling/src/methods.rs:113`), `xp.activate`, `xp.minimize`, `xp.turn_to` (`chora-xp/src/wm.rs:173-182`),
`xp.window.move` (`:193`), `construct.window.show` (`chora-construct/src/methods.rs:254`). The door of the
core, `node.requested` (`docs/api.md:806`), is answered unevenly: tiling does focus, close, move
(`chora-tiling/src/commands.rs:142-166`); xp only update and close (`chora-xp/src/wm/dispatch.rs:70-77`); mc
only close (`chora-mc/src/main.rs:714`); construct close and opacity (`chora-construct/src/panes.rs:560-571`).
A `focus` from an agent works in tiling and is dropped without an error in three looks.
`surface.requested` has no handler in mc or construct.
What follows: this, not shared geometry, is the block all four looks can share at once, and it survives a
new kind of look because it is spoken.
Change: add an "ask" row to 4.3: one vocabulary, the fields of `state.get` windows; each look does it or
refuses with an error, never silently; the schema once in `kit::wm`, as `give::method()` is. Old method
names stay as aliases. One act per verb and look in `tests/acts` is the check. Unsure: one method
`window.set` beside `window.give`, or `node.requested` (needs no owner name, cannot say "minimise").

**F3. The rule of section 3 contradicts itself and has loopholes.**
(a) Section 1.1: "Nothing else is called core." Section 3: "The core is the program `chora` and the API
crate." (b) "...or in a library that the core does not link" admits ce0ee6793 unchanged; the first rule
does not answer the objection. (c) "Decides nothing about windows" is false as written: the core places
layer surfaces (`crates/chora/src/layers.rs:4`), sorts the roots by `order` (D89) and routes new windows by
five rules (`state.rs:975-1044`). (d) The kit check counts looks per *module*, by a name: `stacking` would
pass as soon as tiling imports `resized`. It covers `kit::wm` only, about a tenth of the kit. (e) Item 1.9, "the kit
never makes the choice", is false: `Focus::takes_given` (`wm/focus.rs:329`), `Open::escape`
(`wm/open.rs:173`) and `Rules::order` choose. (f) "At the same commit" breaks "one logical change per
commit" (RULES §1).
Change: three checkable rules. R1 link: `chora` reaches only `chora-scene`. R2 place: code that chooses for
a window lies on the plugin side of the tree. R3 share: each public item of the kit has two plugins that
call it, at the same push to dev. Plus a closed list of what the core does choose (layers, popups, root
order, routing, lock). Say plainly: the kit holds the choices that are the same in every look.

**F4. The interface is not defined where it is weakest: focus.** Section 4.2 shows 8 methods of `Focus`;
`wm/focus.rs:97-338` has 22 public ones (`moved`, `gave`, `lose`, `take`, `reclaim`, `sent`, `drop_node`,
`taken_by_other`, `lost_to_other` ...). Flow 5.1 itself calls `take` and `lose`, which the listing lacks.
`Book` hides `with_groups`, `with_legacy`, `set_output`, `keep`, `confirm`. The draft says "unchanged" for
the area it ranks W3 and that needed three review rounds.
Change: list the whole surface; cut it to a small state (mine on a window, mine on a node, another look,
nobody) with events in and one command out, before xp moves onto it. Step 4 goes after 3 January.

**F5. The order before 3 January does not follow goal 1.** Three tours are red, among them the handover
("Send To Tiling fails", PLAN state), which is flow 5.4 that the draft calls good. `vision.md`: a flaw ranks
above a feature. Step 3 is a feature with three hazards the draft names itself; step 4 touches the focus of
a frozen look.
Change: before 3 January only step 1 and the red tours; step 3 when they are green. Note also W6: a window
with its own frame cannot be resized at its border in any look (`chora-scene/src/event.rs:464-481`,
`chora/src/handlers.rs:458`). If step 9 comes, `Edges` is a wire type of `chora-scene`; decide its home
before step 3 creates it in the kit.

**F6. The kit is described as something it is not.** "Bookkeeping that every plugin needs" does not fit
`hud` (1,850 lines), `launcher` (907), `chat` (1,009) or `cube`. One crate is right until 1.0; the churn
numbers of W5 carry that. But it is three things: runtime, window bookkeeping, shared parts.
Change: say so in the table. Add one grep rule: `kit::wm` imports only `conn` and `runtime`. It holds today
(`wm/focus.rs:12,151`, `wm/give.rs:11`), which also weakens W9, and keeps a later crate cheap.

**F7. The contract of a look exists only as Rust.** 4.3 says "spoken, a look in another language could keep
it". The D119 rules, the phases and the state shape are kit code; question 2a makes only `chora-scene`
stable; third-party plugins are in the scope of 1.0 (RULES §2).
Change: name `tests/acts` (D97) the conformance test of 4.3, and say where the state shape is versioned.
Unsure where it should live.

**F8. Names.** `frame` would exist twice with two meanings (`kit::wm::frame`, and xp's `frame` in 4.4),
after W7 complains about four "stacks". Two types `Focus` (`wm/state.rs:84`, `wm/focus.rs:70`). Give, hand,
pass on and `Remove{to}` name one act. `Book::new(name, filters: bool)`. A third `Rect`.
Change: `kit::wm::resize`; `Book::give`; one `Rect`.

**Unproven.** "A shared order or minimise would bend one of them": the draft measured only the geometry of
ce0ee6793. Tiling already has `minimized` (`chora-tiling/src/wm.rs:47`), maximised, fullscreen, on-top
ranks and the clamp (`wm.rs:1188-1232`). I did not measure the overlap either.

## 3. What holds

- Process border, `chora-scene` as the only contract, no trait `Look`, no `chora-wm` crate, no stacking
  program. `chora` links only `chora-scene`.
- W1, W2, W4, W5, W7: evidence checked, correct. ce0ee6793 must not land in the kit.
- Step 1; the kit diet (5, 6); the kit on the plugin side after 1.0.
- "Imperative xp, declarative tiling" as a reason not to share *command flow*.

## 4. Blockers

1. The owner question of F1, before step 2 rewrites D73 and before step 7.
2. The rule text (F3 a, b), before step 1 writes it into the docs.
3. The red tours, before steps 3 and 4.

## 5. Contradictions the draft missed

- Section 1.1 against section 3 on the word "core".
- The owner's words of 11-12 and 11-14 and RULES §3 against the "never" list and step 7.
- RULES §2 "shared rules live in `crates/`" against the owner's "no wm code in core": the owner's own file
  uses `crates/` for shared code.
- RULES §2 target (panel and desktop name no look) against the recommendation 4a.
- Item 1.9 against `takes_given`, `escape`, `order`.
- "At the same commit" against "one logical change per commit".
- Question 2a moves `kit::system` into `chora-scene`, which "must not know any behaviour" (section 4).
- With 4a, `chora-desk` and `chora-panel` are processes with a private protocol and no state of their own:
  the draft keeps the border and removes its reason.

## 6. The owner questions

1. **Scope of the rule.** a now. b in one mechanical commit after 3 January: the objection came from a
   path, and one session owns the code. Not c.
2. **Side of the kit.** a. Not worth a dialog: the cut is outside the plan. Fold it into question 1.
3. **Resize in tiling.** a. Not an owner question (decide, log, go; it is on the open list). It must not
   carry the architecture.
4. **Panel and desktop.** b: the owner's own target with a real second user. No decision is needed before
   3 January.

Missing:
- **The stacking wish.** (a) A seam inside xp after 3 January, the kit gets only what tiling calls (my
  choice). (b) A kit library now, as step 3 planned. (c) Give it up, as the draft does.
- **Goal 3.** Which acts must every look answer in the same words, and may a look refuse (mc has no free
  place)?
- **The week.** Any refactoring before 3 January, or the red tours first?
