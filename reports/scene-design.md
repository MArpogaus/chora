# scene-design

## scene-design

Lane claude/scene-design at 5f2482157 (read only, no product code). Step 0: `git fetch --unshallow` and
`cargo check --workspace` green. Output: design/scene-tools.md (158 lines).

- Gap analysis: scene tools already exist as construct exports and are voice tools through `choractl mcp`
  (`plugin_tools`): `pane.manager` (mc, xp, tiling views), `cube.open`, `geometry.spawn`, `pane.move`, `cube.pull`,
  `run_program`. Gaps: xp view and xp cube exclude each other (`open_cube` refuses a running xp; `--output` fixed at
  start); `place` ignores the cube; no drag out from a floating plane; held pane is depth-sorted inside the 3D
  context (core space.rs `sort`, `by_centres` above 64 planes): do-3; `wants_float` floats with xp in the
  background (`!view.forwards()`, `stand > 0`): do-2; HUD folder pick prefers the space (construct) over the
  face's look (assistant context.rs `look_folder`): do-4 and do-5; Lock in the xp Start footer (startmenu.rs): do-6.
- API: no new built-in tool; `pane.manager` and `cube.open` get `beside`, `cube.open` gets `from` (fold an xp
  view into a cube), `pane.move` takes `cube`; kit `outputs.take`; core `order: held` inside a 3D context;
  `look` field on `construct.view`/`look.view`.
- Lanes: S1 hold (do-1..3, ~0.7 %), S2 compose (~0.8 %), S3 costume (do-4..6, ~0.4 %), then S4 playbook r2 and the
  take (~0.6 %) and two judges (~0.4 %). Disjoint files; checks per frame at 30 fps.
- Decisions to log: D-sd1 `pane.manager` not privileged (amends D62 for it); storyboard starts flown into an mc
  pane in construct; beat 4 uses a tiling pane instead of `open_desktop`.
- Blockers for the owner: no browser on PATH and no xp-era classic installed (no Xwayland); chromium under
  /opt/pw-browsers is untested on chora. Needs a setup script (apt) or a cut.
