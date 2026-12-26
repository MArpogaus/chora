# Architecture review of the scene API before the scene-tools build (arch-scene, 12-07; fold 1 of R3F)

Base: claude/arch-scene at dc683431 (Step 0: `git fetch --unshallow`, `cargo check --workspace` green, 1 m 09 s).
Read only. Inputs: docs/decisions.md, vision card, design/demo-spec.md r2, design/scene-tools.md (sibling lane,
done). The decisions A1-A22 are not in the repo (archive/charter.md item 12: "the session works from
docs/decisions.md"); this review judges the D decisions that govern the scene API and the implicit ones in the code.
Every number below was measured on the base; method in section 3. "construct/" = plugins/chora-construct/src/.

Verdict: the architecture holds for the scene tools. Core stays policy-free (no look name in production code of
crates/chora or crates/chora-scene; they occur only in tests), the scene tools fit as construct exports (D34), and
cross-look duplication in production code is small (7 near-identical functions). One BLOCK: the event field `look`
that scene-tools S3-1 plans is overwritten by the core. Four MAJOR constraints must be in the S1/S2 briefs.

## 1 Decisions: keep, change, drop

| D | Topic | Verdict | Reason and evidence |
|---|---|---|---|
| D2 | everything is a plugin | keep | crates/chora and crates/chora-scene name no look outside tests; construct policy lives in construct/plugin.rs `Plugin::method` (26 arms). Scene tools add exports, not core methods. |
| D17, D19, D75 | 2.5D scene, 3D context, sort and split, no depth buffer | keep; change D89 (below) | crates/chora/src/space.rs `order_flats` / `sort` split up to `MAX_SPLIT` = 64 planes, then `by_centres`. Draw and hit share one cached order: `Orders::get` (space.rs), read by render.rs and render/picking.rs (`assets.orders`). A held plane must win in that one order, so input and picture agree. |
| D20 | one scene, a camera per output | keep | free composition is placement inside construct's space group; no new camera. |
| D28, D29 | IPC plugins, JSON-RPC, string method names | keep; change later | the core dispatches 24 names as literals in crates/chora/src/ipc.rs `State::ipc_dispatch`; each look repeats its names in an export list and a match (construct/methods.rs `exported_methods` 19 entries, construct/plugin.rs 26 arms). Only `give::METHOD`, `cube::LIST/TURN/PULL` are constants. R3F: one const per shared method in kit. |
| D31, D58 | owner of a node; others request | keep | the scene tools change only nodes construct owns (panes, faces, cube group). |
| D32 | queries, snapshots, seq numbers | keep | `scene.query` covers what the agent reads back (`construct.list`, `cube.list`, `window.list`). |
| D34 | MCP outside the core, one tool per export | keep | crates/choractl/src/mcp.rs `plugin_tools` turns each export into `client.method`, beside built-in tools such as `run_program`, `switch_look`, `open_desktop`. scene-tools adds no built-in: right. |
| D55 | handover by `remove {to}`, claims | keep; dedupe later | receivers of `window.give` repeat one shape: mc manage.rs `give` vs tiling drag.rs `give` (similarity 0.89), `hand_kept` (0.87); xp wm/dispatch.rs `Call::Give`, construct plugin.rs `give::METHOD`. R3F: `chora_kit::wm::give::receive`. |
| D59 | warnings on `scene.apply` | keep; use it | an `order` other than `held` on a group inside a 3D context should answer a warning, not pass in silence (scene/checks.rs l.124 checks only the node kind). |
| D62 | privileged exports | keep; accept D-sd1 narrowly | `pane.manager` starts only a command of the user's own `managers` setting, so not privileged is sound; the flag stays static per method (`runtime::privileged`), so no flag may depend on an argument. |
| D62 (schema) | hand-written JSON schema per export | change | each construct export has a serde struct (methods.rs `MovePane`, `ManagerPane`, `OpenCube`, all `deny_unknown_fields`) and a separate `json!` schema in `runtime::method(..)`; 70 `runtime::method(` calls in plugins and kit. A new argument (`beside`, `from`) must change both or the LLM gets a schema the struct refuses. schemars is already a dependency of kit and construct (settings.rs `into_root_schema_for`). |
| D65 | client events `NAME.x`; core events | change (document) | crates/chora/src/ipc/emit.rs `LOOK_EVENTS` = `look.theme`, `look.view`: any client may emit them and the core inserts `data.look` = the emitter (`stamped_look`). D65 does not say so. `look.view` is emitted by nobody (`chora_kit::hud::look_view_event` is used only in a test), `look.theme` only by tiling (tiling/overlay.rs l.146); construct and mc emit `NAME.theme`/`NAME.view` only; the assistant subscribes to both spellings (assistant/main.rs l.97-99, l.392). |
| D69 | virtual outputs, owner = creator, at most 16, 2^26 px | keep | the demo needs 6 (mc, tiling, 4 faces; xp's pane becomes face 0 under S2-3). The fold keeps construct as owner of every output, so no ownership change. |
| D70 | `forward` on a shader node | keep | construct/cube.rs `Host` face update (l.665) sets `forward: up && view.forwards() && stand <= 0`; see row A5 for its twin. |
| D71, D113 | roles as namespaces; cube role in kit | keep | crates/chora-kit/src/cube.rs; xp finds the host by `exporter`. `outputs.take` belongs to the kit runtime like `settings.*`, not to a role. |
| D76 | pane = view of a source; geometries compose | keep; change naming | `chora_kit::geometry::Geometry` (trait, cube and cylinder) exists, but construct holds one host, `cube: Option<cube::Host>` (main.rs), called `cube` also when it is a cylinder (cube/shape.rs `spawn_geometry`). The wall and the slider are not built: keep them planned, not in this build. |
| D89 | `order` of root groups | change | node.rs `Order` doc: "The order of a deeper group has no effect". S1-1 gives `held` a meaning inside a 3D context; extend the doc and D89 in the same commit (D3 allows it before 1.0). |
| D96, D97 | FakeCore; typed `state.get` in each look | keep | the red checks of S1-S3 run on `chora_kit::testing`. The four look state.rs share 27 duplicate 8-line windows, all in tests (`the_helper_follows_voice` and kin): move to a kit test helper in R3F. |
| D103 | size ratchet at 1,500 production lines | keep; fix the tool | tools/size-ratchet `TEST_NAME` misses `tests_*.rs`: 10 such files, 5,819 test lines, count as production (construct/cube/tests_construct.rs 1,426, xp/wm/tests_moved.rs 1,420: 74 and 80 lines below the limit). |
| D115 | kit module map | keep | every new kit symbol of S2/S3 (`outputs.take`, the view field) gets its line in CONTRIBUTING "Where shared code lives". |
| implicit I1 | errors of plugin methods are mostly `REJECTED` (code 1) with text | keep for now | construct maps `ClientError` with `map_err(rejected)` 24 times; five crates define their own `fn rejected` (kit give.rs, kit screencast.rs, chora ipc.rs, mc main.rs, xp wm/lifecycle.rs). A wrong name is `INVALID_PARAMS` (construct/panes.rs `pane_named`): good for the agent. R3F: `impl From<ClientError> for RpcError` in chora-scene. |
| implicit I2 | `Command` has no constructors | keep; R3F | non-test plugin code builds `Command::Create {` 138 times, `Update {` 151, `Remove {` 77; construct/panes.rs, construct/hud.rs, mc/main.rs and tiling/keys.rs each define the same 8-line `fn create`. Add `Command::create/update/remove` in chora-scene. |
| implicit I3 | `Plugin::method(&mut self, method, params)` carries no caller | keep | the caller is in `Runtime::caller`, set by kit runtime.rs `dispatch` before `answer_call`; `outputs.take` checks it there. |

## 2 API stability for the scene tools

What the tools build on (stable through the build; changes need a decision row):

| Layer | Types and messages | Owner file |
|---|---|---|
| scene | `Command::{Create, Update, Remove, Move, Animate}`, `PropsUpdate {transform, visible, forward, order, claim}`, `Order`, `NodeKind::{Group, Shader}`, `claimant_at` | crates/chora-scene/src/{command.rs, node.rs, scene.rs} |
| core events | `surface.detached`, `output.changed`/`output.removed` (`OutputInfo.owner`, `is_virtual`), `method.called {caller}`, `Emitted {event, client, data}` | crates/chora-scene/src/event.rs |
| core methods | `scene.apply` (+ `warnings`, D59), `scene.query`, `output.add {virtual}`, `events.emit`, `methods.export/call` | crates/chora/src/ipc.rs `ipc_dispatch`, methods.rs |
| kit | `Runtime::{set_outputs, manages, outputs, caller}`, `give::{METHOD, Give, give_dragged}`, `cube::{LIST, TURN, PULL, Listing}`, `geometry::{Geometry, Cube, Cylinder}`, `hud::view_event` | crates/chora-kit/src/{runtime.rs, give.rs, cube.rs, geometry.rs, hud.rs} |
| construct exports (= agent tools) | `pane.manager`, `pane.move`, `pane.fly`, `cube.open`, `geometry.spawn`, `cube.pull`, `window.give` | construct/{methods.rs, plugin.rs} |

What must change before the tools are built (rows in section 4): A1 the view field name (BLOCK); A2 `held`
inside a context enters the order fingerprint and the doc; A3 one name space for placed objects (`cube` reserved);
A4 schema from the param struct for the touched exports; A5 one "in use" predicate for float and forward; A6
`outputs.take` replays `output.changed`; A7 `look.view` as the one view event.

What can wait for R3F: constants for method names (D28 row), `Command` constructors (I2), `From<ClientError>`
(I1), the shared `window.give` receiver (D55 row), the test helper of the four state.rs (D97 row), the split of
the three big files (section 3), `Construct` (78 fields, main.rs) and core `State` (71 fields, state.rs) as god
objects, finishing `look.theme` (construct, mc still emit only `NAME.theme`).

Naming, settle now because the voice prompt (S2-6) teaches the names to the agent: `pane.manager` is the one
export without a verb (`cube.open`, `geometry.spawn`, `pane.fly`, `view.step_in`); rename it `pane.open {manager}`
in S2 or keep it and say so in the S2 report; both cost one line in prompt.md. `construct.load/save/list/leave`
show to the agent as `construct.construct.list` (mcp.rs `client.method`): leave for R3F.

## 3 Duplication and size (measured)

Method: Python over `git ls-files '*.rs'` in crates/, plugins/, services/. Production lines by the rule of
tools/size-ratchet `production_lines`, plus `tests_*.rs` counted as tests. Exact duplicates: whitespace-stripped,
blank lines dropped, 8-line windows that occur at 2+ places. Near duplicates: functions of 8+ lines with the same
name in 2+ looks, `difflib` ratio >= 0.75. Scripts in the lane scratchpad; rerun takes 20 s.

| Measure | Value |
|---|---|
| production / test lines, all Rust | 137,843 / 74,810 (R3F backlog baseline 106 k / 69 k used another rule; R3F should fix one rule in the tool) |
| scope crates, prod / test | chora-scene 6,461 / 3,476; chora 31,152 / 14,576; chora-kit 12,872 / 10,417; construct 18,144 / 9,340 |
| duplicate 8-line windows, all lines | 529 windows in 110 files; 341 when 5 of 8 lines must have > 12 chars |
| of those across 2+ looks / all 4 looks | 52 / 27; all 27 four-way windows are the tests of the four state.rs (mc l.160 `the_helper_follows_voice` and kin) |
| production only, across 2+ looks | 4 windows: mc manage.rs l.181 = tiling drag.rs l.34 (`hand_kept`, 2), construct config.rs l.267 = mc config.rs l.349, construct main.rs l.188 = mc main.rs l.112 (clap `Parser`) |
| near-identical production functions across looks | 7: `create` (4 looks, 8 lines each), `check_name` construct/file.rs l.80 = mc/scene.rs l.224 (0.95), `parse` same files (0.93), `refuse` construct, tiling, xp config.rs (0.89), `give` mc/tiling (0.89), `hand_kept` (0.87), `rect` construct glass.rs / mc layout.rs (0.82) |

Conclusion: the kit cut (D96-D115) worked; the looks repeat about 120 production lines. What belongs in
chora-scene: `Command::create` and kin (I2), `check_name`/`parse` of scene names (beside it,
`chora_scene::ipc::valid_name` is a different rule for client names: lowercase only; name both in one module). In chora-kit: the `window.give` receiver (`give`, `hand_kept`,
`keep_keys`, 0.35-0.89), `refuse` of the shared config sections (D93), the test helper of D97.

Files over 2,000 lines in scope, all under the 1,500 production limit; the size is inline tests:

| File | Lines | Prod | Inline tests | Split proposal |
|---|---|---|---|---|
| crates/chora/src/ipc.rs | 4,400 | 1,165 | 3,235 (113 tests) | prod: keep `Ipc` and connections (l.1-746) in ipc.rs; move `impl State` (`ipc_accept*`, `ipc_readable`, `ipc_handle_line`, `ipc_dispatch`, l.748-1051, 304 lines) to ipc/dispatch.rs. Tests to ipc/tests/ by topic (names measured): connections and grace 47, sockets 24, scene and nodes 22, grabs 13, claims and handover 13, query 11, hello 11 (overlaps allowed), as ipc/clients/tests.rs already does. |
| crates/chora/src/input.rs | 3,258 | 1,281 | 1,977 (69 tests) | prod: keys (`process` .. `modifier_names`, l.75-481) stay; pointer (`press_action` .. `press_button`, l.482-1281) to input/pointer.rs beside input/{grabs, place, plane}.rs. Tests to input/tests/{keys, buttons, grabs, pointer}.rs (22, 24, 23, 15 by name). |
| crates/chora/src/state.rs | 2,112 | 1,332 | 780 (42 tests) | prod: `State` and `new` stay; handover (`reserved` .. `freed`, 154 lines) to state/handover.rs; manager choice (`first_manager` .. `note_act`, 153) to state/managers.rs; focus (`focused_surface`, `focus*`, `key_node`, `update_focus` 140 alone; 228) to state/focus.rs; `execute`/`configure` (94) to state/execute.rs. Tests to state/tests.rs. |
| crates/chora-scene/src/tests.rs | 2,071 | 0 | 2,071 | split by module under test (scene, checks, selector, transform) in R3F. |

None of the three core files is touched by S1-S3 except space.rs (415 lines); so the split waits for R3F and
must not run in parallel with S1 (S1-1 edits crates/chora/src/space.rs only). The construct files the lanes
touch are below 2,000: cube.rs 1,921 (1,209 prod), input.rs 975, pull.rs 951, space.rs 930.

## 4 Rows for the build lanes

| Row | Sev | Lane | File, function | Constraint or pre-refactor | Red check |
|---|---|---|---|---|---|
| A1 | BLOCK | S3 | crates/chora/src/ipc/emit.rs `stamped_look`; kit hud.rs `view_event`, `look_view_event`; assistant context.rs `look_folder` | scene-tools plans `look.view {pane, look}` with `look` = the look in use; the core overwrites `data.look` with the emitter (`construct`). Name the field `inside` (the client of the view in use, absent in the walk). | emit.rs unit: construct emits `look.view {pane: true, inside: "xp"}`; subscriber gets `look: "construct"`, `inside: "xp"`. Today a field `look: "xp"` arrives as `construct`. |
| A2 | MAJOR | S1 | crates/chora/src/space.rs `order_flats`, `fingerprint`; chora-scene node.rs `Order` doc; scene/checks.rs | `held` inside a 3D context is decided in `order_flats` (so draw and hit test agree via `Orders`), enters `fingerprint` (else a toggle without a transform change reuses a stale order), keeps list order among several held planes, applies to the plane's whole subtree; `background`/`overlay` inside a context answer a D59 warning. | space.rs unit: same transforms, `held` toggled on: `Orders::get` recomputes (`computed` +1) and the held piece is last; render/picking hits the held plane where it covers a nearer face. |
| A3 | MAJOR | S2 | construct/panes.rs `pane_named`, adopt.rs (pane labels), plugin.rs `pane.move` | `beside` and `pane.move {name}` take one name space: pane names plus `cube` for the geometry host (whatever its shape, D76). Reserve `cube`: a window labelled "cube" gets "cube 2". | construct unit: adopt a window with app id `cube`; `construct.list` names it `cube 2`; `pane.move {name: cube}` moves the host. |
| A4 | MAJOR | S2 | construct/methods.rs `exported_methods`, `ManagerPane`, `OpenCube`, `MovePane`; kit runtime.rs `method` | add `runtime::typed_method::<P: JsonSchema>(name, description)` and use it for the exports S2 changes, or keep hand-written schemas and add a test that each schema's `properties` equal the struct's fields. | construct unit: for every export, its schema's property names = the fields that the param struct accepts (serde round trip of a full object). |
| A5 | MAJOR | S1 | construct/cube.rs `Host::wants_float` (l.983) and the face update (l.665 `forward:`) | float and forward are two hand-kept predicates of one state (in use: `up && view.forwards() && stand <= 0`; float: `all up && (turn \|\| step \|\| stand > 0 \|\| !forwards)`); make one `Host::in_use(face)` and derive both, so do-2 cannot return by drift. | cube unit per frame: for every frame of step in, turn, fly into a pane with the cube behind: `face_floats(f) == !in_use(f)` and `forward == in_use`. |
| A6 | MAJOR | S2 | kit runtime.rs `dispatch` (the `OutputChanged if !manages` filter), `answer_call`, `set_outputs` | `outputs.take` is a runtime method like `settings.*`: checks `rt.caller` = `OutputInfo.owner` of each named output, never passes an empty list (empty means all, `manages`), and replays `output.changed` for the new outputs (they were filtered before). xp hosted.rs already calls `set_outputs`; reuse it. | kit unit with FakeCore: plugin on `--output A` takes B: one `output.changed B` reaches `Plugin::event`; a caller that does not own B gets `REJECTED`; `outputs: []` is `INVALID_PARAMS`. |
| A7 | MINOR | S3 | construct/overlay.rs l.926 `view_event`; assistant main.rs l.97-99, l.392 | emit `look.view` (with `inside`) instead of `construct.view`; keep the assistant reading both until R3F removes `NAME.view`. Record the `look.*` rule in D65. | assistant unit: only `look.view` emitted; folder follows `inside`. |
| A8 | MINOR | S2 | construct/methods.rs, services/voice/src/prompt.md | decide `pane.manager` vs `pane.open` before prompt.md teaches it (section 2); D-sd1 logged as an amendment of D62 for this method only. | voice fake-LLM test of S2-6 uses the final name. |
| A9 | MINOR | S1-S3 | all new exports | errors: unknown name `INVALID_PARAMS` (as `pane_named`), state refusals (no cube, manager runs) `REJECTED` with a text that names the next tool to call (`construct.list`, `cube.open`). | each new error path has one unit test on its code and text. |
| A10 | MINOR | R3F | tools/size-ratchet `TEST_NAME` | count `tests_*.rs` as tests (10 files, 5,819 lines now counted as production). | ratchet unit: `tests_moved.rs` gives 0. |
| A11 | MINOR | R3F | crates/chora/src/{ipc, input, state}.rs | split as in section 3; after S1 merges. | size of each part < 1,000 lines; `cargo test -p chora` same count of tests (113 + 69 + 42). |
