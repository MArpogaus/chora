# arch-scene

## arch-scene

Lane claude/arch-scene at dc683431 (read only, no product code). Step 0: `git fetch --unshallow` and
`cargo check --workspace` green. Output: design/arch-scene.md (117 lines). A1-A22 are not in the repo
(charter item 12); the review judges the D decisions of the scene API and implicit ones in the code.

- Verdict: the architecture holds for the scene tools. Core and chora-scene name no look outside tests; the
  tools fit as construct exports (D34). Keep D2, D17/D19/D75, D20, D31/D58, D32, D34, D55, D69, D70, D71/D113,
  D96/D97, D115; change D89 (`held` inside a 3D context), D65 (document the shared `look.*` events), D62 (schema
  from the param struct), D76 naming (`cube` = the geometry host), D103 tool (`tests_*.rs`).
- BLOCK A1: scene-tools S3-1 plans `look.view {look}`; crates/chora/src/ipc/emit.rs `stamped_look` overwrites
  `data.look` with the emitter. Name the field `inside`.
- MAJOR A2-A6: `held` enters space.rs `order_flats` and `fingerprint` (draw and hit share `Orders`); one name
  space for placed objects (`cube` reserved); typed schemas or a schema=struct test for changed exports; one
  `Host::in_use` for float and forward (cube.rs l.983 and l.665 drift today); `outputs.take` in the kit runtime
  checks `rt.caller` against `OutputInfo.owner`, refuses `[]`, replays `output.changed`.
- Measured: 137,843 prod / 74,810 test lines; 529 duplicate 8-line windows (110 files); across looks 52, all-four
  27, all in the tests of the four state.rs; production duplication across looks: 4 windows, 7 near-identical
  functions (~120 lines). ipc.rs 4,400 (1,165 prod), input.rs 3,258 (1,281), state.rs 2,112 (1,332): the size is
  inline tests; split proposal by function ranges, after S1, in R3F.
- Rows A1-A11 for the S1-S3 briefs and R3F (1 BLOCK, 5 MAJOR, 5 MINOR).
