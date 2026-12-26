# The structure of chora: a draft

State read: `/home/user/wt/fix`, head ce0ee6793 (local). Dev is 727d13b86. Lines are Rust source lines
measured on 26 December. "Look" means tiling, xp, mc or construct.

**The answer in short.** The large structure is right and stays: one program without policy, looks as
processes, a socket between them. What is wrong is smaller: the word "core" names three things, the kit
collects code that only one look uses, and xp keeps a private copy of the keyboard model. The "stacking core"
is the wrong next step: of the 586 lines that moved for it, tiling can use about 75. The way there is three
small steps before 3 January and a fourth if time allows, not a rebuild.

## 1. The picture

```
 process 1        chora            the core: scene, input, outputs, safety; decides nothing
                    |
                 [socket]          chora-scene: the only contract (types + client)
                    |
 processes 2..n   looks, notify, assistant, effects, voice      decide everything
                    |
                 [linked in]       chora-kit, chora-draw: the toolbox of the plugins; never runs alone
```

1. **The core** is the program `chora`. Nothing else is called core.
2. **The API** is `chora-scene`. It is the only thing that both sides of the socket share.
3. **The kit** is `chora-kit` (behaviour) and `chora-draw` (pictures): libraries inside a plugin's process.
4. **A plugin** is a process. A look is a plugin that manages windows.
5. Allowed arrows: `chora -> scene`; `kit -> scene`; `draw -> kit, scene`; `plugin -> kit, draw, scene`.
   `choractl -> scene, kit` too, for the settings file only (question 2).
6. Forbidden: `chora -> kit` or `draw`; `scene ->` anything of ours; `kit -> draw`; plugin -> another plugin.
7. The core owns facts: which nodes exist, who owns them, who has the keyboard, where the pointer is.
8. A look owns choices: where a window lies, how large, in which order, who is next.
9. The kit owns the shared bookkeeping between facts and choices. It never makes the choice.
10. Looks meet through the socket (`window.give`, claims, `state.get`, events), never through a Rust trait.

## 2. Today

### The map

| Crate | Lines | Links from this workspace |
|---|---|---|
| `chora` | 46,950 | scene |
| `chora-scene` | 10,260 | none |
| `chora-kit` | 24,454 | scene |
| `chora-draw` | 4,449 | kit, scene |
| `choractl` | 4,671 | kit, scene (only `kit::system`: `main.rs:468,559,567`, `mcp.rs:480,750,818`) |
| tiling / mc / construct | 15,711 / 18,802 / 37,216 | kit, scene |
| `chora-xp` | 22,792 | its own `desk` 2,284, `panel` 6,166, `stack` 1,562; kit, draw, scene |
| notify / effects / assistant / voice / chat | 2,927 / 1,433 / 18,426 / 20,498 / 2,975 | kit, scene, partly draw |
| `chora-probe` (tests) | 1,580 | none |

18 crates. The window part of the kit, `kit::wm`, by its production users:

| Module | Lines | Used by |
|---|---|---|
| `book` (which windows are mine) | 489 | all four looks |
| `focus` (who has the keyboard) | 342 | tiling and mc fully, xp and construct partly |
| `open` (open menus and dialogs) | 300 | all four |
| `state` (shape of `state.get`) | 240 | tiling, xp; mc builds the same answer by hand |
| `give` | 93 | `Book::hand` all four; `claims_over` only through `kit::give` |
| `kept` (data over a restart) | 76 | **tiling only** |
| `stack` (held window on top) | 194 | **tiling only**, and only `hold`; `modal` has no caller |
| `stacking` (new in ce0ee6793) | 912, 586 without tests | **xp only** |

### Weaknesses, ranked

**W1. "Core" means three things.** The program (`docs/glossary.md:8`). A future repository that also holds the
kit (`docs/project-structure.md:67`). A library for window managers (`crates/chora-kit/src/wm/mod.rs:1` "The
shared window-management core", `wm/stacking.rs:1`, `docs/roadmap.md:297`, `docs/xp-split.md:7`,
`CONTRIBUTING.md:54`, step 3 of the plan). The owner's objection is correct for the words that are written
there, although the program is clean: `crates/chora/Cargo.toml` links `chora-scene` and nothing else.

**W2. Code moved into the kit before its second user existed.** ce0ee6793 moves the cascade of XP, the drop
beside XP's desktop icons (parameter `icons`), "show desktop", the speed of a drag and the taskbar area. Tiling
centres and clamps its windows itself (`plugins/chora-tiling/src/wm.rs:1188-1230`) and has no cascade, icons
or taskbar. What tiling can use is in `stacking/edges.rs`: 75 lines. This breaks two written
rules (`docs/vision.md:64`, `docs/project-structure.md:48`).

**W3. xp holds the keyboard state in six fields**: `focused`, `core_focus`, `key_node`, `focus`, `dropped`,
`arrival` (`plugins/chora-xp/src/wm.rs:318-335`). Three of them repeat what `kit::wm::Focus` knows, and
`node_away`, `own_node`, `focus_away` (`wm/state.rs:102-137`) repeat its questions. D119 was amended after three review
rounds in this area, and its rule is written twice, in tiling and in xp. A person feels errors here first.

**W4. The kit is an attic for single users.** `geometry` (369) and `modes` (158) serve only the construct;
`stack` and `kept` only tiling. `Geometry` is a trait with one implementation (`geometry.rs:28`); the construct's cylinder does not use it.
`focus::Policy` is a trait whose two implementers both ignore half of its arguments (`tiling/src/wm.rs:216`,
`mc/src/windows.rs:14`). `Change::Outputs` is ignored by all four looks.

**W5. The planned repository cut separates what changes together.** Since 1 November 448 commits touched the
kit or `chora-draw`. 277 of them also touched plugins, services or flavors, only 42 also the core or the API.
The table in `project-structure.md:67` puts the kit beside the core. After the cut, most kit changes would
need two pull requests and a release, which is the very reason that document gives against an early cut.

**W6. Windows cannot be resized with the mouse in tiling** (`docs/configuration.md:355`), and the API has no
way for a client that draws its own frame to ask for a resize: `SurfaceRequest`
(`crates/chora-scene/src/event.rs:464`) has none, while a move has a path (`crates/chora/src/handlers.rs:458`).

**W7. `chora-stack` is a crate with one consumer** (against `docs/style-rust.md:53`) and a name that sounds
neutral. It holds the Luna frames and Alt+Tab. There are four "stacks": this crate, `wm::stack`,
`wm::stacking` and the "stacking core".

**W8. The kit names the looks** (`crates/chora-kit/src/give.rs:153-156`, `185-187`). Known and listed.

**W9. The kit is one knot.** 15 of its modules import each other in a circle, `wm` among them
(`wm/focus.rs:12`, `give.rs:326`, `launch/follow.rs:13`). It harms nobody today. It does make a separate
window crate dearer than it looks.

### Good, and not to be touched

- The process border and the API crate. The core has no window manager code at any level that runs.
- Claims, `window.give`, `Book`: one lifecycle for four looks, proposals that the look may refuse.
- **xp is imperative, tiling is declarative**, and both are right. xp answers each act with commands and
  its order is its list (`windows: Vec<Window>`). tiling computes all places (`Wm::arrange`,
  `wm.rs:696`) and sends the difference (`relayout`). A shared list, order or minimise would bend one of them.
- `tools/cut-check` and `copies.toml`: counts that only fall. `FakeCore`: one fake for all plugin tests.
- `chora-desk` and `chora-panel` as processes of their own under xp.

## 3. The rule

> **The core decides nothing about windows.** The core is the program `chora` and the API crate
> `chora-scene`. Code that chooses the place, size, order, visibility or next focus of a window lives in a
> plugin, or in a library that the core does not link.

| Level | What the rule says | Today |
|---|---|---|
| Process | the process `chora` runs no such code | holds |
| Crate | `chora` links no crate of ours except `chora-scene`; `chora-scene` links none | holds, **no script checks it** |
| Repository | until 1.0 everything lies in one repository, so the rule cannot apply; after the cut the repository with the core holds no window library | the written plan breaks it (W5) |

A border case, so that nobody argues later: the core chooses which *window manager* gets a new window
(by token, pointer or focus, else the oldest one; `crates/chora/src/state.rs:975`). That is routing
between processes. It says nothing about the window's place, so it is allowed.

The second half of the rule, for the kit:

> **The kit holds only what two looks use, at the same commit.** The first user keeps its code at home. The
> commit that brings the second user moves the shared part and deletes both copies.

Checks for `tools/cut-check`, about 30 lines of Python plus self-tests:

```
members   = crates of the workspace
closure(chora) & members == {chora, chora-scene}           # normal, build and dev dependencies
deps(chora-scene) & members == {}
deps(chora-kit)   & members == {chora-scene}
deps(chora-draw)  & members == {chora-kit, chora-scene}
for m in modules of chora_kit::wm:
    looks whose production code names m >= 2               # known: stack, kept, give; only shrinks
```

The first four lines block at once. The last one starts with three known rows and blocks new ones.
A script cannot see whether a function "decides", but it can see who links it.

## 4. The target

**18 crates before, 17 after** (`chora-stack` becomes modules of `chora-xp`). **`kit::wm`: 8 modules before
(`stacking` with 4 files below it), 5 after.** No new crate, no new process, no new trait; two traits go.

| Block | One job | Owns | Must not know |
|---|---|---|---|
| `chora` | draw the scene, route input, keep the session safe | nodes, owners, keyboard holder, grabs, outputs | places, order inside a look, keys, looks by name |
| `chora-scene` | say what can be said over the socket | types, client, paths | Smithay, any behaviour |
| `chora-kit` | bookkeeping that every plugin needs | nothing alive: it is state inside the plugin | drawing, colours, looks by name, choices |
| `chora-draw` | turn SVG and text into image nodes | caches | windows, focus |
| a look | choose | its window list, order, sizes, keys, pictures | the insides of another look |

### 4.1 `chora-scene`: what a window manager needs of the core (unchanged)

```rust
// facts, as events
SurfaceCreated{..} SurfaceChanged{..} SurfaceDestroyed{..} SurfaceDetached{surface, ..}
SurfaceRequested{surface, request}  FocusChanged{surface}  FocusNode{node, owner}
InputButton{binding, state, position, surface, grab}  InputMoved{binding, position}
PointerPressed / PointerMoved / PointerReleased{node, position}
// wishes, as commands of one transaction; the core applies all or none
Attach{surface, parent}  Remove{id, to}  Configure{surface, size, states}
Move{..}  Update{id, props}  Focus{surface}  FocusNode{node}  Animate{..}
```

One later addition (W6): a client's wish to resize, with its edges, that becomes a drag of the owner as
`move` does. Both looks would use it. Its cost is a change of the API, so it waits until after 3 January.

### 4.2 `kit::wm`: five modules

```rust
// book: which windows are mine. Knows ids and origins. Knows no size, place, order, desktop or tag.
pub enum Change {
    Adopt { id: String, origin: Origin },     // proposal: the look answers confirm_keys or refused
    Forget { id: String, why: Why },
    Phase { id: String, phase: Phase },
    Apply(Vec<Command>),
}                                             // `Outputs` goes: nobody reads it
impl Book {
    pub fn new(name: &str, filters: bool) -> Self;
    pub fn claim(&mut self, id: &str, to: Option<&str>, token: Option<String>) -> Vec<Change>;
    pub fn apply(&mut self, event: &Event) -> Vec<Change>;
    pub fn confirm_keys(&mut self, id: &str, keys: bool) -> Vec<Change>;
    pub fn refused(&mut self, id: &str) -> Vec<Change>;
    pub fn hand(&mut self, conn: &mut Conn, id: &str, to: &str, grab: Option<GivenGrab>)
        -> Result<(Value, Vec<Change>), RpcError>;                     // from wm/give.rs
    pub fn phase_event(&self, id: &str, phase: Phase, rect: Option<[f64; 4]>) -> Emit;
}

// focus: who has the keyboard, as told by the core and as sent by the look. Does not choose the next one.
impl Focus {
    pub fn hear<'a>(&mut self, event: &'a Event) -> Option<Option<&'a str>>;
    pub fn to(&mut self, surface: Option<String>) -> Command;
    pub fn sends(&self, focus: Option<&str>) -> bool;
    pub fn holder(&self, name: &str, own: impl Fn(&str) -> bool) -> Holder;  // Window, Node, Foreign, Nobody
    pub fn keep(&mut self, next: Option<String>, desk: &str) -> Command;     // before a give (D119)
    pub fn takes_given(&self, name: &str, own: impl Fn(&str) -> bool) -> bool;
    pub fn gave(&mut self, surface: &str);
    /// None: the look did not hold the keyboard on `gone`, or gave it away.
    pub fn after(&self, gone: &str, why: &Why, next: Option<String>) -> Option<Option<String>>;
}                                             // `next` is a value; the trait `Policy` goes

// open: which menus and dialogs lie above the windows, and what Escape or a drag shuts. Unchanged.
// state: the typed answer of `state.get`. Unchanged.

// frame: the box of a window while a drag changes its size. Pure values. NEW, with two users at once.
pub type Rect = [i32; 4];                                        // x, y, width, height
pub struct Edges { pub left: bool, pub right: bool, pub top: bool, pub bottom: bool }
/// The box after a drag by `by`: the opposite edges stay, and no side gets smaller than `min`.
pub fn resized(from: Rect, edges: Edges, by: [i32; 2], min: [i32; 2]) -> Rect;
/// Where the box stands when the client committed `size` instead: the opposite edges still stay.
pub fn pinned(from: Rect, edges: Edges, size: [i32; 2]) -> [i32; 2];
```

Who uses each line of `frame`:

| Function | xp | tiling |
|---|---|---|
| `Edges` | from the border under the pointer (`edges_at`, stays in xp) | from the nearest corner (stays in tiling) |
| `resized` | `wm/resize.rs:53` today | the new Super+right drag |
| `pinned` | the formula in `anchor`, `wm/resize.rs`, today | needed as soon as a terminal rounds to whole cells |

`Metrics`, `edges_at`, `Places`, `Screens`, `desktop_plan`, `speed` stay in xp. A clamp of a box into an area
exists in both looks (`tiling/src/wm.rs:1226`, `xp/src/context.rs:921`). It is one line per axis, and a
function for it would save nothing. Leave it.

What leaves `kit::wm`:

| Goes | Where | Why |
|---|---|---|
| `stack` (194) | tiling, as 3 lines: move the held id to the end of the order | one user, one of two rules used |
| `kept` (76) | tiling; the book keeps the reserved prefix | one user; xp has its own typed `KeptWindow` and needs no port |
| `give` (93) | `hand` and `pass_on` to `book`, `claims_over` to `kit::give`, its only caller | two modules named `give` become one |
| `stacking` (912) | not landed; `Edges` and `resized` become `frame` | W2 |
| trait `Policy` | an argument | two implementers that compute one value |

Outside `wm`: `geometry` and `modes` go to the construct, and the trait `Geometry` becomes the type `Cube`.
Without tests, the kit loses 534 lines that are on dev and 586 that are only local. It gains about 40.

### 4.3 What a look must offer to the others

This is the contract between window managers. It is spoken, not linked, so a look in another language
could keep it.

| Offer | Meaning |
|---|---|
| a `claim` on its root node | the area it manages |
| `window.give {surface, to, grab?, stay?}` | hand a window over |
| `state.get` | windows, desks, focus, open surfaces, busy |
| event `NAME.window {id, phase, rect}` | opened, closed, given |

No trait `Look` in the kit: see section 6.

### 4.4 `chora-xp` inside

`chora-stack` becomes modules of `chora-xp`: `frame` (Luna metrics, border, `edges_at`), `decoration`,
`switcher`, `sheets`. The programs `chora-desk` and `chora-panel` stay as they are. They carry XP's Start
menu and task buttons in their protocol and have no second user (D51: tiling keeps waybar and swaybg).
`Wm` has 62 fields. That is a lot, but private to one frozen look. The one cut that pays is the keyboard (W3).

## 5. Four flows

Marks: `=` the same line in both looks, `K` calls the kit, `C` goes to the core. No mark: the look's own.

### 5.1 A window opens and gets the focus

```
=K  changes = book.apply(event)                                   // SurfaceCreated -> Adopt{id, New}
=K  keys = origin != Given || focus.takes_given(NAME, |s| has(s))
```
```
xp                                               tiling
  windows.push(Window::new(id)); opened.push(id)   if ignored(app) or no output { pass_on(id); refuse }
  cmds = decoration::create(id, desk)              cmds = frame_nodes(id) + Attach{id, fit_of(id)}
  if keys { cmds += focus(Some(id)) }
C apply(cmds), or undo and refuse                C apply(cmds), or refuse
                                                   wm.add_window(id)      // tags, history
                                                 K focus.take(); if !keys { focus.lose() }
```
```
=K  next = if ok { book.confirm_keys(id, keys) } else { book.refused(id) }
=   settle(next)                                                  // Phase Opened -> tell_phase
```
```
xp, at the first size                            tiling, at the end of every event: relayout()
  pos = places.place(turn, outer, area, icons)     places = wm.arrange()
  shown = true                                   C send what differs from the last time
C place + style                                  KC if focus.sends(next) { focus.to(next) }
```

The same: who owns the window and who may take the keyboard. Different: everything else. xp places once and
remembers; tiling computes all places again. Each look has the short loop over `Change` itself, about 40
lines. It stays so (section 6).

### 5.2 A drag moves a window

```
xp: PointerPressed on the title node             tiling: InputButton of Super+left, or the client's `move`
  drag = {id, start, origin: pos}                  dragged = (id, point - placed at)
xp: PointerMoved                                 tiling: InputMoved
  pos = origin + (point - start)                   at = point - offset
  pos.y = above the taskbar                        wm.place(id, at, point)    // false for a tiled window
C Update(place) + wobble                         C relayout() sends the difference + wobble
xp: release                                      tiling: release
  on an own screen: keep the title in reach        on an own output: nothing more
=K  otherwise: to = conn.claimant_at(point)  ->  flow 5.4; without a claimant the window stays
```

Same: only the end outside the own area. The middle is one addition. Nothing here is worth a shared type.

### 5.3 A drag resizes, the opposite edge fixed

```
xp: press on the border                          tiling: Super+right on a floating window (new)
  edges = edges_at(rect, luna, point)              edges = nearest_corner(rect, point)
=   pull = {id, edges, start: point, from: rect, released: false}
move, both:
=K  target = frame::resized(pull.from, pull.edges, point - pull.start, min)
xp                                               tiling
  pending = target                                 window.asked = size of target; window.at = its corner
  once per frame:                                  once per frame: relayout()
C   Configure{size = target - luna frame}        C   Configure{size}, because Placement.size changed
the client commits `size`, both:
=K  corner = frame::pinned(pull.from, pull.edges, outer(size))
  windows[i].pos = corner                          window.at = corner - area
=   if pull.released && size == asked { pull = None }
```

Same: the state of the pull, two pure functions, the end condition. Different: how the edges are chosen, the
frame around the client, where the result is stored. `min` comes from Luna in xp and is a constant in
tiling. `outer` adds the Luna frame in xp and changes nothing in tiling.

Three things need care in tiling. `asked` must stay after the end, until the window tiles or is maximised:
otherwise the next `Configure` carries no size and the client may jump back. The brake "once per frame"
does not exist for floating windows today. And `cover` (`tiling/src/windows.rs:180`) lays an old picture over a
window that is asked for a new size, which must not happen in each frame of a pull. A tiled window under Super+right does nothing in the first
version; awesome changes the master share there, which can follow later.

### 5.4 A window goes to another window manager

```
=   entry: give key, drop outside, menu row, `window.give` of an agent
=K  if stay { held = focus on id && !conn.claims_over(to, area of the output)
=KC           if held { apply(focus.keep(next, NAME)) } }         // before the window leaves
xp                                               tiling
  grab.wobble = springs of the wobble              the same, and flatten the mesh
=KC (answer, changes) = book.hand(conn, id, to, grab)?            // Remove{to}; refused: keep the window
  if active { focused = None }                   K focus.gave(id)
  tell the phases                                  settle(changes)
  forget(id); fade the frame out                   forget_window(id); relayout()
=   on an error with held: focus back on id
```

`next` is `topmost_except(id)` in xp and `focused_without(id)` (history) in tiling. The receiver runs flow
5.1 with `origin = Given`. The lines marked `=` for `stay` are written twice today
(`tiling/src/drag.rs` `hand_kept`, `keep_keys`; `xp/src/wm/lifecycle.rs` `give_kept`, `keep_keys`), because xp
does not trust the kit's `Focus` with its state. After W3 is solved, `focus.keep` serves both.

## 6. Alternatives rejected

| Alternative | Why not |
|---|---|
| **A stacking window manager as a program** (D73 before 26 December) | One program must own the keyboard and answer `window.give`. A look around it would be a second owner. More processes, more races, no user. |
| **The "stacking core" of step 3**, with list, order, minimise, maximise, desktops, switcher | Needs hooks for xp's commands and tiling's placements. Two users with opposite models give an interface as large as the code behind it. xp is frozen, so the rebuild would only risk what works. |
| **Land ce0ee6793 and wait for tiling** | 511 of 586 lines have no second user in sight, and the owner excluded a fifth look. |
| **A crate `chora-wm`** | Makes the rule visible, but adds a crate with the same readers, and two edges of the kit must be cut first (W9). The kit is not in the core; the name was the problem. |
| **No shared window code at all** | Four copies of the book, the focus and the open list would come back: about 1,400 lines, and the bugs that D99, D107 and D108 ended. |
| **A trait `Look` with `adopt`, `forget`, `tell`** | It would save four loops of 40 lines. The loops differ in what adopt needs (app id, token, a closure), so the trait grows parameters that one look uses. Reading a loop is easier. |
| **The focus model in the core** | "Who is next" is policy (`docs/vision.md:33`). |
| **Neutral panel and desktop now** | No second user (D51). A neutral protocol designed for one user will be wrong for the second. |
| **Leave everything as is** | Good for W8, W9 and the 62 fields. Not for W1 (it costs discussions), W2 (it grows) and W3 (each focus fix is written twice). |

## 7. The way there

Size: S up to 150 changed lines, M up to 600, L more. Each step leaves all looks working.

### Before 3 January

| # | Step | Goes away | Size, risk | If not done |
|---|---|---|---|---|
| 1 | **Words and the check.** "Core" only for the program. "Window bookkeeping of the kit" instead of "window-management core". The checks of section 3. A record that corrects D73, D89 and D109 | the third meaning of "core" | S, none | the same discussion again |
| 2 | **Do not land ce0ee6793.** Keep it in a local archive branch; 561f4f3d4 below it goes on | 585 new lines in the kit | S, none: it is not on dev | the kit holds XP code for good |
| 3 | **Mouse resize in tiling**, one commit: `frame` in the kit, xp's `resized` and `anchor` call it, tiling gets Super+right | xp's own copy; an entry of the open list | M, low for xp (same functions, same tests), low for tiling (a new binding) | no resize, and no second user |
| 4 | **Two fields of xp's keyboard.** `core_focus` and `key_node` go; the three questions ask `Focus`. Alone in its commit, after a red test for the one difference: xp forgets the focus when the surface is destroyed (`wm/dispatch.rs:52`) | 2 of 6 fields | S to M, **medium**: focus is what a person feels first | each focus fix twice |

Step 4 is the first to drop if time is short. Steps 3 (b), (e), (f) and (g) and step 4 of the plan ("tiling
runs on the core") fall away. The time goes to the tours, the long run and the simulated users: they serve
goal 1.

### After 3 January

| # | Step | Goes away | Size, risk |
|---|---|---|---|
| 5 | Kit diet: `stack`, `kept`, `wm::give`, `Policy`, `Change::Outputs` | 3 modules, 1 trait, about 280 lines | S each, low |
| 6 | `geometry` and `modes` to the construct, trait `Geometry` to a type | 527 lines of the kit, 1 trait; one row of `copies.toml` changes | M, low |
| 7 | `chora-stack` into `chora-xp` | 1 crate, 1 misleading name | M, low: 5 commits since November, so few conflicts |
| 8 | `focused` and `dropped` of xp onto `Focus`, then `give_kept` onto `Focus::keep` | 2 fields, a copy of the D119 rule | M, **high**; only with green tours of xp and the handover |
| 9 | The wish to resize in the API, for windows that draw their own frame | xp's grip for bare windows perhaps | M, medium: API |
| 10 | The kit stops naming the looks: names come from who exports `window.give` | the table in `give.rs` | S to M, low |
| 11 | The cut after 1.0, with the kit on the side of the plugins (question 2) | two pull requests per kit change | L |

### Never, or not worth it

- A shared window list, order, desktops or switcher; a stacking program; a trait `Look`.
- Splitting the kit into crates, or untangling its 15 modules for its own sake.
- xp on `wm::kept` or on the book's pass-through (D58): xp puts opacity on the group and tracks vanished
  windows (`wm/windows.rs:366`), so its version is not a copy.
- Splitting xp's `Wm`. A neutral panel or desktop without a second user.

## 8. Contradictions

| # | One side | Other side | Proposal |
|---|---|---|---|
| 1 | Owner: no window manager code in the core | `project-structure.md:67`: repository "core" holds `chora-kit` | rename the row; question 2 |
| 2 | `vision.md:64`, `RULES.md:33`: generic when two looks use it | `stack`, `kept`, `geometry`, `modes`, `stacking`: one user each | the check of section 3, steps 5 and 6 |
| 3 | `vision.md:61-64`: blocks hold "stacking, tiling, the space", "panels" | four looks and no fifth: each of these has one user for ever | say "what two looks share", and drop the list |
| 4 | `vision.md:64`: blocks name no look | `kit/src/give.rs:153,185` | step 10 |
| 5 | D89 and D109: two rules that *every look shares* (`decisions.md:132,158`) | one look, one rule; `modal` is never called | correct both records |
| 6 | D107 (`decisions.md:156`): "the looks moved" to `Focus` | xp keeps `focused`, `core_focus`, `key_node`, `dropped` (`wm.rs:318-331`) | correct now; steps 4 and 8 |
| 7 | D99 (`decisions.md:148`): the book owns kept data and pass-through. D97: a typed state in every look | xp has its own for both, with a reason; mc builds its state by hand (`mc/src/state.rs:20`) | say so in the records |
| 8 | D73 (`decisions.md:90`), `xp-split.md:27`, `roadmap.md:297`: a stacking library that a look "gives its measures" | not decided by the owner; edited in ce0ee6793 | falls with step 2; D73 then says: panel, desktop, notifications, assistant are programs, windows stay in the look |
| 9 | D73, `glossary.md:50`: panel and desktop are neutral blocks for any flavor | D51 and "no fifth look": nobody else uses them; their protocol speaks XP | question 4 |
| 10 | `xp-split.md:22`: blocks "meet through the core" | `chora-xp` links `chora_desk`, `chora_panel` as libraries (`main.rs:40,44`) | allowed inside one look's folder; write that |
| 11 | `style-rust.md:53`: a crate needs a second consumer | `chora-stack` | step 7 |
| 12 | `style-rust.md:58`: never `mod.rs` | `kit/src/wm/mod.rs`, `chora/src/backend/mod.rs` | rename with step 5 |
| 13 | D77 and D95: the kit goes with the core after 1.0 | W5: 277 commits against 42 | question 2; new record |

Decisions I question by name: **D73** (the stacking part), **D77/D95** (the side of the kit), **D89/D109**
(rules nobody shares), **D107** (the trait) and the trait of **D76** (one shape implements it; the idea of shapes stays). I found no reason to question D31, D36, D39, D51, D55, D56, D58,
D62, D63 or D96 to D102 otherwise.

**Where I am not sure.** Whether every client keeps its size when tiling asks for one and then stops asking
(5.3). Whether xp's `focus_away` and the kit's `lost` agree in every case; the red test of step 4 must show
it. Commit counts show habit, not need. I did not build or run anything.

## 9. Questions for the owner

**1. What must "no window manager code in the core" cover?**

| Option | Trade-off |
|---|---|
| **a. Program and API crate, checked by a script; the folder moves with the cut (recommended)** | S. `crates/` still shows core and kit side by side until then |
| b. The folder too, now: `crates/chora-kit` and `chora-draw` move to `kit/` | visible to everyone at a glance; 61 lines in about 14 files and every open branch change, nothing works better |
| c. No shared window code in any library | the strictest reading; about 1,400 lines come back in four looks |

**2. On which side does the kit live after 1.0?**

| Option | Trade-off |
|---|---|
| **a. With the plugins (recommended)** | the rule then holds for repositories too, and only `chora-scene` must be stable at 1.0. Cost: `choractl` uses `kit::system` (four functions), which must first move, perhaps beside `paths` in `chora-scene` |
| b. With the core, as D77 and D95 say | nothing to change now; most kit changes need two pull requests and a release |
| c. A repository of its own | clean on paper, a third release for the same people |

**3. How should tiling resize a floating window with the mouse?** This also decides whether any stacking
geometry belongs in the kit.

| Option | Trade-off |
|---|---|
| **a. Super+right drag from the nearest corner, as awesome (recommended)** | large target, works for every window; must be known, so the key list shows it |
| b. Pull at the border | found without reading; the border is 2 pixels, so it needs an invisible grip that takes clicks from neighbours |
| c. Both | most code; b can be added later on the same functions |
| d. None | step 3 falls away and nothing of ce0ee6793 goes to the kit |

**4. What are xp's panel and desktop?** The plan makes them neutral after 3 January.

| Option | Trade-off |
|---|---|
| **a. Parts of xp until a second look wants one (recommended)** | no work; D73 and the glossary change a sentence |
| b. The panel becomes neutral when tiling drops waybar after 1.0 (D51) | a real second user shapes the protocol; until then nothing happens, so it fits after a |
| c. Neutral in January, as planned | M to L for a user that does not exist |
