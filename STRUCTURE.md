# The structure of chora: the plan after the reviews

From the architect's draft (`draft.md`) and two independent reviews (`review-opus.md`, `review-fable.md`), both "accept with
changes". The owner answered on 12-26: **Q1** inside xp, January. **Q2** check now,
move the folder in January, with the plugins after 1.0. **Q3** structure first, then bugs, then the resize. **Q4** yes, January.
The order in section 4 is replaced by `PLAN.md`.

## 1. The structure

```
CORE       chora          one program: scene, input, outputs, safety
           chora-scene    the contract: everything that goes over the socket
- - - - - - - - - - - - - socket - - - - - - - - - - - - -
PLUGINS    looks, panel, desktop, notifications, assistant, voice      one process each
KIT        chora-kit, chora-draw      libraries inside a plugin, never in the core
```

Three rules. A script (`tools/cut-check`) checks 1 and 3; the place of a crate shows 2.

1. **Link:** the program `chora` reaches only `chora-scene`; `chora-scene` reaches nothing of ours.
2. **Place:** code that chooses the place, size, order, visibility or next focus of a window lies on the plugin side. **[Q2]**
3. **Share:** a module of `kit::wm` has two plugins that call it (`cut-check`). The first user keeps its code at home; so does a rule
   inside a shared module that only one calls, unless it is one part of a whole (`Edges::nearest`, `Resize::due`).

What the core does decide, as a closed list: layer surfaces and popups, the order of the roots, which window manager gets a new
window, the lock. "Core" means only this; there is no "stacking core".

## 2. The interfaces

### 2.1 Look and world: spoken over the socket, the same for every look

| | Today | Change |
|---|---|---|
| Read | `state.get`: windows, desks, focus, menus, busy | none |
| Hand over | `window.give {surface, to}` | none |
| Tell | event `NAME.window {id, phase, rect}` | none |
| **Ask** | each look has its own words (`tiling.focus`, `xp.activate`), or drops the wish silently | **one method [Q4]** |

```
NAME.window.set { surface, focused?, minimized?, maximized?, fullscreen?, floating?, desk? }
    the fields are those of `state.get`: what an agent reads is what it may ask for
    look:  for each field: do it, or answer with the error "mc has no maximized"; never silence
```

The schema lies once in `kit::wm`, as that of `window.give` does. Old names stay as aliases. This is the one block that all four
looks share at once, and a new kind of look keeps it without linking anything.

### 2.2 Look and kit: linked, five small modules

| Module | One job | Never |
|---|---|---|
| `book` | which windows are mine; give and take | size, place, order |
| `focus` | who has the keyboard | who is next |
| `open` | which menus are open, what Escape shuts | drawing |
| `state` | the shape of the answer of `state.get` | |
| `resize` (new, only together with tiling's mouse resize **[Q3]**) | the box while an edge is pulled | which edge, when to ask |

```rust
pub struct Edges { left, right, top, bottom: bool }
pub fn resized(from: Rect, edges: Edges, by: [i32; 2], min: [i32; 2]) -> Rect;   // the opposite edges stay
pub fn pinned(from: Rect, edges: Edges, size: [i32; 2]) -> [i32; 2];             // corner for the size that came
```

`focus` has 22 public methods today. Target, to be proven before xp moves onto it (after 3 January):

```rust
enum Keys { Window(Id), Node(Id), OtherLook, Nobody }
impl Focus { fn hear(&mut self, &Event); fn keys(&self) -> &Keys; fn give(&mut self, to: Option<Id>) -> Command }
```

### 2.3 Inside xp: the seam between behaviour and look **[Q1]**

```
plugins/chora-xp/stack   windows, order, minimise, places, drag, resize: names no Luna, reads Metrics
        ^ Metrics { border, grip, corner, title, min, keep } + asset folder
plugins/chora-xp         the Luna frame, dialogs, sounds, Start menu
```

This gives "a themable stacking window manager" without putting it into the core or the kit. Proof without a fifth look: tests with
frames that XP never had, and a counter "lines in the logic that name Luna", which only falls.

## 3. The flow that the reviews corrected: resize

```
press          pull = { id, edges, from: rect, start: point }        not for tiled, maximised, fullscreen
move           pull.target = resized(from, edges, point - start, min), inside the work area
once a frame   Configure { id, size: pull.target }                   sent directly; the layout model does not change
client commits corner = pinned(from, edges, size that came); place without animation
end            released and the last size came
               OR a new press, or the window is tiled, maximised, moved, given or closed
```

The last line is new for **both** looks. xp misses it today: a terminal rounds to whole cells, the end never comes, and a later
change of size can throw the window back to its old corner.

## 4. Order

**Before 3 January, for daily use**
1. Take the stacking commit (ce0ee6793) off the line and archive it. Correct the words; add the check of rules 1 and 3.
2. The red tours: "Send To Tiling" in the handover, a window that does not become a pane in construct, one step of mc.
3. The resize bug of xp, with a red test.
4. Mouse resize for floating windows in tiling **[Q3]**.
5. As planned: long run per look, package install, hotplug, simulated users.

**After 3 January**
6. Kit diet: `stack`, `kept`, `geometry`, `modes` go home to their only user; two traits go. About 800 lines leave the kit.
7. xp's keyboard onto `focus`, in one step, only with green tours (high risk: focus is felt first).
8. The seam in xp **[Q1]**, `window.set` in all looks **[Q4]**, the kit's folder **[Q2]**.
9. At the repository cut the kit goes with the plugins, not with the core (corrects D77 and D95): since 1 November about 277 of
   448 commits to the kit also touched plugins, 42 the core.

**Not at all:** a stacking program, a trait `Look`, a crate `chora-wm`, one window list shared by xp and tiling.

## 5. Where the three disagreed

| Point | Architect | Opus | Fable | Taken |
|---|---|---|---|---|
| Stacking library | never | drop, but ask | a seam inside xp | ask, recommend the seam |
| xp's keyboard before 3 January | yes, last | no | no | no |
| Resize in tiling | through the layout | directly, as xp | after the red tours | directly, after the tours |
| Crate `chora-stack` | dissolve | no objection | keep as home of the seam | wait for Q1 |
| Folder of the kit | leave | leave | move after 3 January | ask |
| Neutral panel and desktop | leave | leave | when tiling needs a panel | nothing now |

## 6. Not proven

Nothing was built or run for this plan. How far xp and tiling really overlap in order and minimise was not measured. The small
`focus` is a sketch.
