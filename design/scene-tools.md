# Scene tools for the free-composition demo (scene-design, 12-07; spec design/demo-spec.md r2)

Base: claude/scene-design at 5f2482157 (Step 0: `git fetch --unshallow` and `cargo check --workspace` green).
Inputs: demo-spec r2 (P2, beats 1-9), findings/demo.md do-1..do-6, answers.md interview r1-r6 (12-07), vision card
("Desktops on cube faces; step out and in, pull windows across. Glass, calm, minimal HUD"). Read only; every path
below was read on the base, none is guessed. "construct/" = plugins/chora-construct/src/.

## 1 What the demo needs (spec r2)

| # | Need | Beat |
|---|---|---|
| N1 | mc is a live view in the space: the take starts flown into mc at 1:1, flies out, mc stays live | 1, 3 |
| N2 | by voice: an xp view next to mc | 3 |
| N3 | by voice: a cube with views on its faces (xp now); later the cube morphs to a cylinder | 3, 7 |
| N4 | by voice: real-app panes beside them: foot, a browser, an xp-era classic | 3 |
| N5 | arrange with mouse and keys: move, turn, resize panes and the cube | 3 |
| N6 | drag out of xp both ways: from inside (use mode) past the face edge, and standing back from a floating window (do-1) | 3 |
| N7 | drag in onto any view (cube face or xp/mc/tiling pane); the held pane stays in front until it lands (do-3) | 5 |
| N8 | float only standing back; flat at 1:1 while xp is in use, also while xp is behind a pane (do-2) | 3, 5 |
| N9 | each look wears its own costume: inside xp the paperclip helper (own art, own name), greeting on entry, chat on a click (do-4, do-5) | 5 |
| N10 | xp Start menu: Log Off and Turn Off Computer, no Lock (do-6, P5) | 5 |
| N11 | by voice: a tiling view comes and the camera flies in; back out with the view intact | 4 |

## 2 Gap analysis (base 5f2482157)

How the agent reaches the scene today: the voice LLM's tools are `choractl mcp` (services/voice/src/tools.rs
`Tools::chora`); choractl lists every plugin export as a tool `client.method` (crates/choractl/src/mcp.rs
`plugin_tools`, `plugin_method`, `call_plugin`). So every construct export in construct/methods.rs
`exported_methods` is already a voice tool (`construct.pane.manager`, `construct.cube.open`, ...). A privileged
export asks first (tools.rs `privileged_rule`, D62).

| # | Existing path | Missing |
|---|---|---|
| N1 | `pane.manager {manager: mc}` (construct/wm.rs `Construct::open_manager`: virtual output + `chora-mc --manage-windows --output X`, setting `managers` in construct/config.rs `managers()`); `pane.fly` flies in to 1:1; Alt+Escape flies out (playbook beat 3). | Nothing in the path. The take today starts in the cube scene (demo/scene-cube.sh) and films mc in a separate cell (playbook.yaml beat 1 `output: mc`): the playbook must start in construct with an mc pane flown in. HUD costume in the mc pane: see N9. |
| N2 | `pane.manager {manager: xp}`; placement `Construct::place` (construct/panes.rs) -> `space::place` (construct/space.rs: a free spot in view, else `space::beside`). | `place` counts only `self.panes`, not the cube: a new pane can land inside the cube. `pane.manager` is privileged (it starts a program), so every spoken spawn asks a question (slows beat 3; P7 wants a question only before a risky act). No `beside` argument: "next to mc" works only while the camera faces mc. |
| N3 | `cube.open {faces}` (construct/cube/construct.rs `open_cube`: N outputs, one `cube_manager` = chora-xp on all faces, placed ahead of the camera); `geometry.spawn {shape: cylinder}` morphs the faces (construct/cube/shape.rs `spawn_geometry`). | `open_cube` refuses while a client xp runs (`manager_taken`, `manager_runs`), so an xp view (N2) and an xp cube exclude each other: no way to fold the xp view into a cube. A running manager cannot take new outputs: `--output` is fixed at start (crates/chora-kit/src/runtime.rs, "the outputs that `--output` leaves to the plugin"); chora-xp adds bars on `output.changed` for outputs it may take (plugins/chora-xp/src/wm/output.rs `output_changed` -> wm/startup.rs `add_output`) and finds its cube host when all its outputs are faces (wm/hosted.rs `find_host`). The cube is not placed beside the other panes and cannot be moved (`pane.move` knows only panes). One manager per cube; faces of different looks are cut (section 5). |
| N4 | `run_program {argv}` (mcp.rs `run_program`); a new free window becomes a pane (construct/lifecycle.rs `window_created`, construct/adopt.rs). foot is installed. | Browser: no wayland browser on PATH; /opt/pw-browsers/chromium (--ozone-platform=wayland) is untested on chora. XP-era classic: none installed (no aisleriot/gnome-mines; no Xwayland in crates/chora). Needs a PM/owner decision (section 5). Whether `run_program` asks first depends on the confirm rules of the voice config. |
| N5 | Modifier drag moves a pane (construct/input.rs `drag_pane`, ~l.939); keys (construct/keys.rs); `pane.move`, `pane.resize`, `camera.glide`. | The cube cannot be moved by drag or `pane.move`. Otherwise present. |
| N6 | In use mode: xp gives the window when its title bar leaves the face (`window.give` with `grab`); construct/plugin.rs `give::METHOD` -> `give_dragged`; construct/pull.rs `pulled`, `pull_depth`, `blend`; `cube.pull` (construct/list.rs). fix2-a works on dj1-2/dj1-3 (the jumps) on the same path. | Standing back, no face takes input and a press on a floating plane (construct/float.rs `plane_id`, `plane_face`) has no handler in construct/input.rs: drag out from standing back does not exist. do-1 (lift, constant size, in front of the cube) has no check during motion except `pulled {frame_ms, step_px}`. |
| N7 | construct/pull.rs `drop_on_a_face` (face under the point from the shader nodes `owner:construct kind:shader`, then `claimant_at` and `give`), `stand.rs` `LateDrop`, put.rs. | Z-order: the pulled pane sits at `pull_depth` inside the cube's 3D context, and the core sorts every plane of a context by depth (crates/chora/src/space.rs `sort`, BSP; above `MAX_SPLIT` = 64 planes `by_centres`, which flips order): a pane dragged toward a face goes behind the near faces (do-3). `Order::Held` (crates/chora-scene/src/node.rs `Order`) exists only for root groups. A drop on a manager pane (not a face) is unchecked. |
| N8 | construct/float.rs `sync_float`, `land`; construct/cube.rs `Host::wants_float`: `turn || step || stand > 0.0 || !view.forwards()`. | `!view.forwards()` is also true while the camera is in a pane with the cube behind it, and `stand > 0.0` holds for any residue of the step: windows float with xp in use or in the background (do-2). No per-frame check of "flat in use". |
| N9 | HUD folders: flavors/xp/assets/assistant (hud.yaml, paperclip.svg: own art), plugins/chora-mc/hud, plugins/chora-construct/hud; the greeting once per home (plugins/chora-assistant/src/voice.rs `greeted_file`). Folder pick: chora-assistant/src/context.rs `place_of` (space = claimant of the real screen's centre, wm = owner of the focused node) and `Switcher::look_folder` ([space, wm], first with a theme). The construct emits `construct.view {pane}` (construct/overlay.rs `draw_hints` via `chora_kit::hud::view_event`). | Inside a face or a manager pane the space is construct, so the construct folder wins over xp's (do-4) and the paperclip never shows (do-5). The view event does not name the look in use. The greeting is tied to the start of the assistant, not to the first entry into xp. |
| N10 | plugins/chora-xp/src/startmenu.rs footer (~l.1138-1155: "Lock", `Action::Lock`), wm/panels.rs l.89, wm/choices.rs l.218 `Choice::Lock`. | Remove Lock from the footer (Super+L stays a key of every look; plugins/chora-xp/src/help.rs l.127 lists the key, keep it). |
| N11 | `open_desktop {look: tiling}` (mcp.rs `switch_look`, Scope::Focused) switches the screen to the tiling output with a dissolve (beat 4 today; dj1-4 in fix2-b). `pane.manager {manager: tiling}` + `pane.fly` is the in-space path. | Nothing new in code; the storyboard uses the pane path (the view stays in the space, no grey tile on the way back). |

## 3 API: the smallest set of scene tools

Rules: one live API: scene tools are construct exports, so choractl, the voice agent and the playbook share them
with no new built-in tool in mcp.rs; core without policy: the core gets one generic prop, every decision stays in
construct and the kit. Names stay the existing ones; three get arguments, one kit method and one event field are
new.

| Tool (MCP name) | Arguments | Answer | Change |
|---|---|---|---|
| `construct.pane.manager` | `manager` (key of `managers`: mc, xp, tiling), `size?`, `beside?` (a pane name or `cube`) | `{name, output}` | `beside` new; placed clear of the cube; not privileged: the command comes from the user's own `managers` setting, not from an argument (decision D-sd1, amends D62 for this method only) |
| `construct.cube.open` | `faces?` (1-4), `from?` (a manager pane of `cube_manager`), `beside?` | `{faces, front, from?}` | `from` new: the pane's output becomes face 0, `faces-1` new outputs go to the same manager by `outputs.take`, the pane goes, its windows stay (no restart); `beside` new; placed by `space::place` with the cube's footprint |
| `construct.geometry.spawn` / `geometry.despawn` | as today | as today | none (cylinder morph, beat 7) |
| `construct.pane.move` | `name` (also `cube`), `right`, `ahead` | `{at}` | the name `cube` moves the cube (its centre) |
| `construct.pane.resize`, `pane.remove`, `pane.fly`, `view.step_in`, `view.step_back`, `camera.glide`, `cube.turn`, `cube.pull`, `window.list`, `window.show` | as today | as today | none |
| `run_program` (built-in) | `argv` | as today | none; the window becomes a pane placed by the same `place` (beside the last spawn) |
| `<manager>.outputs.take` (kit, every manager with `--output`) | `outputs: [name]` | `{outputs}` | new, crates/chora-kit/src/runtime.rs: adds outputs to the `--output` set; the runtime then delivers their `output.changed`; privileged; only the client that started the manager calls it |

Core (policy-free): `order: held` on a plane inside a 3D context draws that plane after the sorted pieces of its
context, never split (crates/chora/src/space.rs `order`/`sort`; doc on `Order::Held` in chora-scene node.rs).
Construct sets it on the pane it holds from lift to landing, and on nothing else.

Events: `look.view {pane, look}` and `construct.view {pane, look}`: `look` is the client of the view in use (the
face manager when stepped into a face, the manager of a manager pane flown into, absent in the walk);
`chora_kit::hud::view_event` and `look_view_event` take it. The assistant prefers it over `space` in
`look_folder` and greets on the first entry into a look whose folder has a greeting. No other event: the answers
name what was spawned, `window.list` and `cube.list` read the state, `window.give` and `NAME.floating` cover the
crossings.

Voice: services/voice/src/prompt.md gets one block: one sentence, one tool ("put xp next to it" ->
`construct.pane.manager {manager: xp, beside: mc}`; "make it a cube" -> `construct.cube.open {from: xp}`;
"open a terminal" -> `run_program {argv: [foot]}`; "make it round" -> `construct.geometry.spawn {shape:
cylinder}`).

## 4 Lane split (after demo-fix2-a/b/c/e merged; sonnet, effort high; files disjoint)

Common to every lane: a red check first, then the fix; checks assert during motion on every frame at 30 fps (unit
tests step the animation clock per frame; playbook asserts read the 30 fps strip of the stage), not only end
states; `cargo test` of the touched crates, the cells named below, `ci-check`; report section and findings rows.
Only S1 adds assert names to demo/playbook.py; no lane S1-S3 edits demo/playbook.yaml: new stages go as drafts in
the lane's report and S4 writes them; "playbook" in a Done-when means the existing beats stay PASS.

### Lane S1 "hold": z-order, drag out both ways, drag in, flatness (do-1, do-2, do-3; N6-N8)
Files: crates/chora/src/space.rs, crates/chora-scene/src/node.rs (doc of `Order`), construct/pull.rs,
construct/input.rs, construct/float.rs, construct/stand.rs, construct/put.rs, construct/cube.rs (`wants_float`,
`face_floats` only), their tests; demo/playbook.py asserts `held`, `flat` (new names in ASSERTS only).
| Row | Scope | Red check during motion |
|---|---|---|
| S1-1 | core: `order: held` in a 3D context draws last | space.rs unit test: a held plane behind 4 cube faces sorts last for 72 camera poses of a turn and with > 64 planes |
| S1-2 | do-3: the held pane is `order: held` from lift to landing | playbook `held {window}`: in every frame of drag in and drag out, the pixel at the pane centre is the pane's (capture strip), never a cube face |
| S1-3 | do-1: drag out in use: lift, follows the pointer at constant on-screen size | `pulled` per frame: size change <= 2 %, offset to the pointer constant +- 4 px, no frame step > 60 px |
| S1-4 | N6: standing back, a press-drag on a float plane pulls its window (`cube.pull` + grab) | construct unit test: press on `plane_id(face, s)` in navigate mode starts the pull; playbook stage "drag out standing back" with `held` and `pulled` |
| S1-5 | do-2: float only while standing back from the cube, turning or stepping | float.rs unit test per frame: plane count 0 in use mode after `LAND`, 0 while flown into a pane with the cube behind; playbook `flat {face: 0}` on every frame of beat 5 in use |
| S1-6 | N7: drop on a manager pane lands in it | playbook: drag the foot pane onto the xp pane: `owner {look: xp}`, `held` until landing |
Done when: S1-1..6 PASS; cells cube, pull, acts-construct; `playbook.py --check --beats 3,5` PASS. Cost ~0.7 %.

### Lane S2 "compose": spawn beside, fold a view into a cube, move the cube (N1-N5, N11)
Files: construct/wm.rs, construct/methods.rs, construct/plugin.rs, construct/panes.rs, construct/space.rs,
construct/cube/construct.rs, construct/adopt.rs, construct/main.rs (Pane fields only), crates/chora-kit/src/runtime.rs
(`outputs.take`), services/voice/src/prompt.md, docs/api.md (the method lines).
| Row | Scope | Red check during motion |
|---|---|---|
| S2-1 | `place` counts the cube footprint; `beside` | unit: 5 spawns in a row (mc, xp, cube, foot, chromium): no overlap of screen boxes; each new pane grows in over >= 300 ms (opacity and scale monotone per frame, no pop) |
| S2-2 | `outputs.take` in the kit runtime | kit unit test: a running runtime with `--output A` takes B: `output.changed B` arrives, A unchanged |
| S2-3 | `cube.open {from: xp}`: the xp pane's output becomes face 0, three new outputs via `outputs.take` | construct unit test with FakeCore: no window of xp is destroyed or re-created; per frame of the fold the face-0 quad moves <= 60 px, never vanishes |
| S2-4 | `pane.move {name: cube}` | unit: faces keep their relative pose; floats follow |
| S2-5 | `pane.manager` not privileged (D-sd1) | voice tools test: `construct.pane.manager` asks nothing; `cube.open` and `pane.remove` unchanged |
| S2-6 | prompt.md sentences | voice fake-LLM test: the 5 sentences of the storyboard map to the 5 calls |
Done when: S2-1..6 PASS; cells construct-panes, cube, voice; `playbook.py --check --beats 3,4` PASS on the new
stages of S4 (S2 writes them as draft stages in its report, S4 owns playbook.yaml). Cost ~0.8 %.

### Lane S3 "costume": HUD per look, paperclip on entry, no Lock (do-4, do-5, do-6; N9, N10)
Files: plugins/chora-assistant/src/{context.rs, main.rs, voice.rs}, crates/chora-kit/src/hud.rs,
construct/overlay.rs (the view event), construct/modes.rs (the event on step in and out), plugins/chora-xp/src/
{startmenu.rs, wm/panels.rs, wm/choices.rs}, flavors/xp/assets/assistant/.
| Row | Scope | Red check during motion |
|---|---|---|
| S3-1 | `look` in `construct.view`/`look.view`; `look_folder` prefers it | assistant unit: stepped into an xp face, the folder is xp in the first frame after the step ends, construct while standing back; in an mc pane, mc |
| S3-2 | do-4: no construct pill or glass card inside xp | playbook `node` on every frame of beat 5 in use: no `construct-hud-*` node visible; the HUD crossfades (>= 150 ms) at step in and out |
| S3-3 | do-5: paperclip greets on the first entry into xp per session, chat on a click on it | playbook: balloon visible within 1.5 s of the step in, readable >= 3 s; click on the clip opens the chat in xp costume |
| S3-4 | do-6: Start menu footer Log Off, Turn Off Computer only | xp unit test of the footer rows; xp-readable cell; judge compares with an XP SP2 Start menu |
Done when: S3-1..4 PASS; cells assistant, xp-readable, xp start menu; `playbook.py --check --beats 5` PASS. Cost ~0.4 %.

### Step S4 (after S1-S3 merge): playbook r2 and the take (sonnet; files demo/playbook.yaml, demo/playbook.py,
demo/services.py (`say` passes `args`), demo/scene-construct.sh, design/demo-playbook.md). Then two opus judges as
in the spec. Cost ~0.6 % with the take, judges ~0.4 %.

Storyboard r2 (~3 min, one take, light, 1280x720; spoken lines are captions; each spawn is one sentence):
| Beat | s | Spoken | What shows (tool) |
|---|---|---|---|
| 1 mc morning | 0-18 | "Good morning. What is on my day." | construct flown into the mc pane at 1:1 (`pane.manager mc`, `pane.fly`); the seeded morning page, task card leads |
| 2 screencast | 18-32 | "Record a chora screencast." / "Yes." | Start on the task card, the helper asks (mc costume), recording notice |
| 3a fly out | 32-40 | — | Alt+Escape: the mc page flies back into the space, live |
| 3b compose | 40-70 | "Put xp next to it." "Make it a cube." "Open a terminal." "And a browser." | `pane.manager {xp, beside: mc}`; `cube.open {from: xp}`; `run_program [foot]`; `run_program [chromium --ozone-platform=wayland]`; the person drags foot and the browser into a row (modifier drag) |
| 3c drag out | 70-90 | — | turn to the cube: windows float standing back; drag Notepad out from standing back; step in: flat at 1:1; drag the sunset window past the edge: a pane in front of the cube |
| 4 tiling | 90-118 | "Open a tiling desktop." | `pane.manager tiling`, flies in; three windows tile in; edit chora-tiling.yaml, save, gaps and colours animate; fly out, the tiling view stays |
| 5 xp | 118-145 | — | drag the foot pane onto the xp face (in front until it lands); step in: paperclip greets; Start (Log Off, Turn Off Computer), Control Panel, Notepad, tray volume |
| 6 dark | 145-155 | "Switch to dark." | set_setting appearance.dark: construct, mc, tiling crossfade; xp keeps Luna |
| 7-8 cylinder, facts | 155-175 | "Make it round." | `geometry.spawn cylinder`, blur fades in; fact panes slide, each >= 3 s |
| 9 ashes | 175-190 | "Burn it all down." / "Yes." | every pane burns to ashes; closing caption; fade to black |
The xp-era classic: a fifth sentence in 3b once one is installed (section 5, R1); until then xp's own Notepad and
Control Panel carry the xp era.

## 5 Risks and cuts (cap 27 % this week)

| Risk | Mitigation / cut |
|---|---|
| R1 browser and xp-era classic not installed (no system packages in lanes; no Xwayland) | PM asks the owner for an environment setup script (apt: a GTK classic such as aisleriot); S4 step 0 smoke-tests /opt/pw-browsers/chromium --ozone-platform=wayland --disable-gpu for 10 s. Cut: foot plus the browser if it runs; the classic waits (known issue) |
| R2 `outputs.take` and the fold (S2-3) touch the kit runtime and xp's hosting | Cut first: drop `from`; the voice opens the cube directly ("put xp on a cube": `cube.open beside: mc`), no separate xp pane. Saves ~0.3 % |
| R3 core `order: held` changes the order of every 3D context | Only planes that set it change; S1-1 runs the layout cells light and dark |
| R4 D-sd1 (no question for `pane.manager`) is a policy change | PM logs it on the decision page; if refused, the demo answers "Yes" once per spawn (+8 s) |
| R5 the take grows past 3 min | Cut 3c "drag out standing back" to one direction, cut beat 8 to two facts |
| R6 cap | Order of value: S3 (do-4..6, small) -> S1 (do-1..3, central moment) -> S2 -> S4. If the week's reading passes 24 % before S2: cut S2-3/S2-4, S4 runs with S1+S3 |
| R7 fix2 lanes move the same pull/fly-out code | S1 starts from the merged fix2 head and rebases its red checks on it |
