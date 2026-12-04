# cylinder-r1 (ar-6 Geometry trait, cylinder geometry, beat 7 of the playbook)

## r1

- Base 7f314781 (one-cube-r1 head), merged claude/autonomous-dev-session-3w-i33pg7 (e9d181b9; conflict in tools/sleep-ratchet.list, recounted: sleep 776, sleep-all 926). Head 6104afd4 on claude/cylinder-r1 (pushed).
- Diffstat e9d181b9..6104afd4: 16 files, +983 / -215 (kit geometry.rs 318 lines changed, construct cube/shape.rs new 369, cube.rs 241 changed, tests/gate-cylinder.sh new 157).
- Commits: 478524e0 test (gate-cylinder, red: `construct.geometry.spawn is no exported method`), ba602593 refactor (ar-6 trait), 870a1a7a feat (Cylinder, geometry.spawn/despawn, blur), 6104afd4 chore (lint ratchet 357 -> 356).

### What changed
- ar-6: `chora_kit::geometry::Geometry` (name, slots, ring, size_of, reach, slot transform; defaults for step, turn_of, lifted, facing, faces_eye from the slot matrix). `Cube` is the first impl (its sides are a ring of 4 at reach w/2); its old inherent face/facing/turn_of are gone. The construct host holds `Box<dyn Geometry>` and `slots`; drag yaw, settle, label dots, nearest face, step back in a turn (1/cos(step/2) in place of sqrt 2), rest pose and the aside clearance take step and reach of the geometry. Cube behaviour unchanged: 331 construct unit tests unchanged and green; cube, one-cube, pull, placed, out, pixels, construct-extra green in the gate.
- Ratchet row (tools/copies.toml, cut-check): `geometry::(\{[^}]*)?\bCube\b|\bCube \{ size|\bCube::` allowed only in crates/chora-kit/src/geometry.rs and plugins/chora-construct/src/cube*; 0 elsewhere.
- `Cylinder { size, slots }`: a ring of N flat slots, gap 0.04 of a slot, reach = apothem. Flat chords, not a bent mesh (the face nodes are shader nodes; mesh takes group/rect/image).
- Door: `geometry.spawn {shape: cylinder|cube, slots 3..12 (8, >= faces), blur 0|2..128 (24)}` and `geometry.despawn` of the construct (choractl call, live API, MCP). The open cube's faces go onto slots 0..k; xp, its outputs and windows stay; the front slot stays where the front face was (centre moves back by the reach difference); turn keys, chips, drag and cube.turn go round the slots, label "face n of 8". Slots without a face show the plain fill. Refused without an open cube.
- Blur: the existing render path, a `backdrop` rect of the core (no new shader): one 256 px node in the cube group, scaled to cover the view 1.25x behind the farthest slot, tint black 0.15, input pass. Watchdog cost one unit.
- Docs: configuration.md (two method rows), cube-modes.md "Other geometries", kit cube.rs Turn doc.

### Cells (tests/gate-cylinder.sh, gate step `cylinder`)
| cell | on 7f314781 | on 6104afd4 |
|---|---|---|
| spawn: geometry.spawn cylinder of 8 slots, windows stay | RED (no method) | green |
| turn: Ctrl+Alt+Right through all 8 slots | red | green |
| blur: variance beside the cylinder at horizon height < 0.6 of the cube stood back (4.99 vs 10.37; tint alone 0.72) + backdrop node | red | green |
| turns: 20 turns in use mode, no lost window, all on xp faces | red | green |
| despawn: back to 4 faces, turn keys go round 4, no backdrop, windows stay | red | green |

Alone: 3x green on 870a1a7a, 3x green on 6104afd4 (54 s each). Unit tests added: kit 2 (cylinder ring and gap, turn and facing), construct 3 (spawn/despawn, refusals, backdrop covers the view).

### Gate (CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2, no --push, on 6104afd4)
72 PASS, 0 FAIL, no reruns ("all steps passed; no --push, nothing is pushed", exit 0). cylinder 55 s, one-cube 25 s, cube 218 s. No red cell caused or met (doors helper-none passed, 406 s). `pgrep -fa 'chora --headless'` empty after.

```
voice-acp  PASS    13s /tmp/merge-gate.59xQAa/voice-acp.log
voice-events PASS     2s /tmp/merge-gate.59xQAa/voice-events.log
acts       PASS  2469s /tmp/merge-gate.59xQAa/acts.log
agent      PASS    41s /tmp/merge-gate.59xQAa/agent.log
tiling-keys-more PASS    44s /tmp/merge-gate.59xQAa/tiling-keys-more.log
tiling-system PASS    17s /tmp/merge-gate.59xQAa/tiling-system.log
handover   PASS   128s /tmp/merge-gate.59xQAa/handover.log
mc-scale   PASS    19s /tmp/merge-gate.59xQAa/mc-scale.log
tiling-windows PASS   235s /tmp/merge-gate.59xQAa/tiling-windows.log
watchdog-starved PASS    57s /tmp/merge-gate.59xQAa/watchdog-starved.log
xp-run     PASS    16s /tmp/merge-gate.59xQAa/xp-run.log
demo       PASS   275s /tmp/merge-gate.59xQAa/demo.log
leak       PASS   489s /tmp/merge-gate.59xQAa/leak.log
tiling-theme PASS    19s /tmp/merge-gate.59xQAa/tiling-theme.log
tiling-bar PASS   208s /tmp/merge-gate.59xQAa/tiling-bar.log
mc-host    PASS    23s /tmp/merge-gate.59xQAa/mc-host.log
tiling-disc PASS    73s /tmp/merge-gate.59xQAa/tiling-disc.log
persona-selftest PASS   113s /tmp/merge-gate.59xQAa/persona-selftest.log
e2e        PASS   276s /tmp/merge-gate.59xQAa/e2e.log
all steps passed; no --push, nothing is pushed
```

### Still missing for beats 7 and 8
- Beat 7 is reachable by choractl/API only; no key or voice tool spawns the cylinder yet (POLS: a chip or voice "show the cylinder" for the playbook).
- The blurred space is subtle on the empty space (marble and sky are smooth); with panes in the space it shows more. A 1 px seam shows where the core splits the backdrop plane (x about 190 at 1280x800 stood back); a core render detail, not in this lane's area.
- Slots without a face are plain fills: no hover, press or drag starts on them (they pass the pointer); beat 8 needs panes per source in those slots (A14) and input in them.
- Switch is a snap (no animated morph cube -> cylinder); a running turn ends.
- The mirror images in the floor exist only for faces, not empty slots.
- mc faces (one --output) still fail on a cube (ar-9/one-cube note), so a cylinder of mc panes waits on a manager per face.

## r2 (beats 7 and 8: the cylinder by key and voice, panes of a file on its slots, no seam)

- Base 6104afd4 (r1 head), merged claude/autonomous-dev-session-3w-i33pg7 (already up to date) and claude/demo-playbook-r1 (ddac69e04). Head 607cb090 on claude/cylinder-r2 (pushed).
- Diffstat ddac69e04..607cb090 (own work, without the merged playbook lane): 22 files, +554 / -47 (new: cube/slots.rs 157 lines, demo/facts.yaml; gate-cylinder.sh +99; shape.rs +149).
- Commits: aa9be66a test (gate-cylinder cells, red), f77e11e0 feat, fb65335f test (the panes tests use the counted temp folder, cut-check copies row), 607cb090 test (playbook beats 7, 8 turn to a slot whatever the front).

### What changed
- Key: `Own::Cylinder`, bound to `Super+y`, a row "Show the cylinder" of the key list. With a cube open as a cube it lays the faces on a cylinder, on a cylinder it gives the cube back; with no cube open it opens one first (as `Super+c`) and then spawns. A refusal is a notice. It works in a grab too, as the key of the cube does.
- Voice (the style of the cube words, `services/voice/src/prompt.md`, test in chat.rs): "show me a cylinder" / "zeig mir einen Zylinder" is `geometry.spawn` with shape cylinder (cube.open first when none is open), "back to the cube" / "zurück zum Würfel" is `geometry.despawn`. The agent calls them as the MCP tools `construct.geometry.spawn` and `construct.geometry.despawn`, no private door.
- Panes: `geometry.spawn {shape: cylinder, panes: PATH}`; PATH is a YAML list of `title` and `text` (64 KiB at most; `demo/facts.yaml` has five facts). The first entry lies on the first slot after the faces. A pane is an ordinary group `construct-cube-pane-N` in the place of its slot with the text nodes `-title` and `-text` over the fill `construct-cube-fill-N`; `cube/slots.rs`. The fill of a slot without a face now takes the pointer (input accept): a click on it turns the cylinder to that slot (`face_of` knows the fill ids; `step_into` only turns where there is no face to step into); the label under the cylinder names the slot by the title of its pane (before: "XP 6 · face 6 of 8"). Answer of the door: `shape`, `slots`, `panes`.
- Seam: the cause is in the core, and the fix is in the plugin. The backdrop is one huge plane in the 3D context; the splitter cut it by the slot planes, and each piece blurs its own box with clamped edges: a hard step (194 to 201) at the cut, which moved with the number of slots (x 191 for 8, 1116 for 6, 1203 for 12) and not with the turn. A node with a mesh sorts as one unit and is not split (docs/api.md): the backdrop node has a flat 1x1 mesh now. Largest step between columns beside the cylinder: 7 before, 1 now.
- I13 of the acts: the slots of a cylinder stand a gap apart by design, so the ring check skips an owner whose scene has a `-cube-blur` node (selftest added in tests/test_acts.py).
- Harness: `{repo}` in the params of a `call` step, `on: screen` for a `click` on a node that is not on a face (demo/playbook.py); the letter folder of the take is made before it is opened (a fresh container has no /home/user/notes: `FileNotFoundError` at the start of every playbook run); the pending lines of beats 7 and 8 are gone and test_playbook.py names beats 3, 5, 7, 8 as not pending.
- Docs: configuration.md (binding `cylinder`, `Super+y`, the `panes` param and the node ids), cube-modes.md "Other geometries".

### Cells (tests/gate-cylinder.sh, gate step `cylinder`)
| cell | on 6104afd4 + red cells | on 607cb090 |
|---|---|---|
| seam: no column beside the cylinder differs from the next by more than 2 levels (7) | RED (7) | green (1) |
| voice: the prompt maps the two phrases to geometry.spawn and geometry.despawn, both are MCP tools of the agent | RED (no mapping) | green |
| key: Super+y spawns the cylinder on the cube (backdrop, slot 7 node), Super+y again brings the cube back, no window lost | RED (no such key) | green |
| panes: title and text of the facts file in the nodes of slot 4, the pane of slot 5 shows ink in the capture (luminance range >= 60) | RED (no param) | green |
| click: a click on the pane of slot 4 turns the cylinder to it | RED | green |
| playbook: `PLAYBOOK_BEATS=7,8 tests/gate-playbook.sh`, both beats PASS | RED (pending A14) | green |
The earlier cells (spawn, turn, blur, turns, despawn) are unchanged and green. The red state was shown on the cell commit by the seam (7) and the missing key, voice mapping and param; the gate stops at the first red cell.

Alone: 3x green on f77e11e0 and 3x green on 607cb090 (11 ok lines each, about 130 s each with the playbook). Unit tests: construct 337 (new: super_y_shows_the_cylinder, panes_of_a_file_lie_on_the_slots_after_the_faces, a_file_of_panes_that_is_missing_or_wrong_is_refused), voice prompt test extended, acts selftest 180, playbook selftest 26.

### Playbook (demo/playbook.yaml)
- Beat 7: stand back, `Super+y`; asserts blur node, mode navigate, 4 faces, a capture with 40 colours.
- Beat 8: `geometry.spawn` with `{repo}/demo/facts.yaml`, `cube.turn {to: 7}`, a click on `construct-cube-fill-6`; asserts the pane groups, the front after each, three captures that differ from the one before. The steps do not depend on the front the take arrives with (the full take comes from beat 5 on slot 1, the run of 7,8 alone on slot 0): the first run in the full take failed on that (`no node construct-cube-fill-7`), the steps were changed, not the assert.
- Every stage carries the known red I2 of the chips (9 px, tests/acts/known-red.toml) as beat 3 stage 3 does; no other invariant is red. Full take alone: `playbook: 4 PASS, 0 FAIL, 5 PENDING (1:C0 2:C0 4:C0 6:N2 9:S3), 6 stage known`.

### Captures
`SHOTS=dir tests/gate-cylinder.sh` keeps cylinder-cube.png, cylinder-cylinder.png (blur, no seam) and cylinder-panes.png (pane of slot 6 in front, the facts at the sides, label "face 6 of 8" named by the pane title). The playbook step keeps playbook-{cylinder,panes,first-pane,clicked-pane}.png in its output folder.

### Gate (CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2, no --push, on 607cb090)
"all steps passed; no --push, nothing is pushed", 73 PASS, 0 FAIL. cylinder 161 s, playbook 247 s, cube 180 s, one-cube 24 s, acts 1329 s, doors 380 s, e2e 257 s. `pgrep -fa 'chora --headless'` empty after.
A first full run on f77e11e0 was red at `ci-check` (cut-check copies row "temp folder by pid outside the counted helper": my unit test built its folder by hand; now `chora_kit::testing::TempDir`), a second on fb65335f red at `playbook` (the front-dependent steps above). Both mine, both fixed before the green run.

### Still missing
- A pane has a title and a text only: no image, no link, no scroll; the text wraps at the slot width and a longer text runs off the slot. A change of the facts file needs a new `geometry.spawn`.
- The panes need the cube open: the key opens it, the voice calls cube.open first (prompt), but no phrase carries a facts file; a spoken "show the facts" is the next word (prompt and tool call, no new code).
- Panes only on slots without a face (a cylinder of 4 faces and 4 free slots by default); none on the faces, none on the cube. A hover lights no edge on a pane (the edge is a face node).
- Switch cube to cylinder is a snap (as in r1); mirror images in the floor still exist for faces only.
- Open: whether the playbook may keep the I2 known red on every stage of the construct beats (it is the same 9 px as beat 3), or whether the chips get fixed first (guide-checks r2).
