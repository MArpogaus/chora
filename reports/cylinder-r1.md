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
