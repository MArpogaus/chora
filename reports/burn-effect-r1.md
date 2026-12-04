# burn-effect-r1 (S3 burn effect, beat 9 of the playbook)

## r1

- Branch: claude/burn-effect-r1 (origin), base 56ee05d5, head ba2e3292 (4 commits: 65be3621 red, 47536432 snapshot flag, 21ee053b burn effect, ba2e3292 sleep ratchet).
- Diffstat: 22 files changed, 1165 insertions, 55 deletions. Core: crates/chora (mesh.rs, render/textures.rs, capture.rs test), crates/chora-scene (node.rs, animation.rs, checks.rs, tests), crates/choractl (effect subcommand), new plugin plugins/chora-effects (main.rs, burn.rs, config.rs, burn.frag, effects.yaml), tests/gate-effects.sh, merge-gate.sh step effects, docs (api.md, configuration.md, project-structure.md), dist (PKGBUILD, build-arch.sh).
- Step 0: git fetch --unshallow, cargo check --workspace, cargo build --workspace: green.

### What it is

- Scene effect API (chora-scene, one flag): a shader node with snapshot: true draws each node texture of its uniforms once and keeps it, so it shows a node as it was after the node changed, hid or closed. The core stores the texture under the shader node (mesh.rs frozen, render/textures.rs source_texture) and drops it with the node. The numeric uniforms of a shader node now move along an animate, as those of an effect do.
- Plugin chora-effects (client effects), off by default (setting enabled: false; no flavor starts it; burn is refused with a line that says how to turn it on). burn: one shader node per visible window over its place with snapshot, win = the window, progress animated 0 to 1; the window is hidden through its owner (D58 opacity 0). At the end: hide (default, windows stay hidden, listed by state.get, effect restore shows them), close (windows asked to close), keep (dry run, windows show again).
- choractl effect burn [--all] [--window ID] [--close | --dry-run] [--duration MS], choractl effect restore.
- No demo-only code: the burn uses the shipped scene API, D58 and the window owner.

### Cells (tests/gate-effects.sh, 1080p headless, tiling with three probe windows)

- off: refused with "the effects are off", nothing changes, no node left.
- dry: 3 windows burned, the middle differs from the start by 62-84 %, the end by 0.00-0.04 %, windows back at opacity 1.
- hide: 3 windows hidden (opacity 0) and listed by state, restore brings them back.
- budget: 52-69 frames in 4 s at 1920x1080 on llvmpipe with CHORA_FRAME_BUDGET_US=100000 (the scaled budget), no effects.dropped, no layers.dropped (a first version of the shader with a sin hash and a group effect did trip the watchdog: it dropped all effects, also the borders of tiling; the final one is a single shader pass).
- close: windows (probes with --exit-on-close) closed, snapshots ended.
- captures at start, middle and end of each burn (EFFECTS_CAPTURES keeps them): sent to the owner as burn-captures.jpg.

### Counts

- Burn cells green 4 times on the final tree: the gate step effects (77 s) and 3 direct runs of tests/gate-effects.sh (the first before the sleep-ratchet fix, two after); the frame budget cell green in each.
- Unit tests added: scene snapshot flag and animated uniforms (chora-scene), core snapshot test (capture.rs a_snapshot_keeps_the_node_texture_while_the_source_changes), chora-effects (6), choractl (1).
- Gate: CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2 (no --push) on head ba2e3292: 71 PASS, 0 FAIL, 0 SKIP, ended with "all steps passed; no --push, nothing is pushed". pgrep -fa 'chora --headless' empty after the run. Last 20 lines:

```
voice-events PASS     2s /tmp/merge-gate.LWwJqr/voice-events.log
voice-acp  PASS    13s /tmp/merge-gate.LWwJqr/voice-acp.log
agent      PASS    39s /tmp/merge-gate.LWwJqr/agent.log
tiling-keys-more PASS    42s /tmp/merge-gate.LWwJqr/tiling-keys-more.log
tiling-system PASS    16s /tmp/merge-gate.LWwJqr/tiling-system.log
handover   PASS   113s /tmp/merge-gate.LWwJqr/handover.log
mc-scale   PASS    18s /tmp/merge-gate.LWwJqr/mc-scale.log
watchdog-starved PASS    59s /tmp/merge-gate.LWwJqr/watchdog-starved.log
tiling-windows PASS   226s /tmp/merge-gate.LWwJqr/tiling-windows.log
xp-run     PASS    14s /tmp/merge-gate.LWwJqr/xp-run.log
demo       PASS   259s /tmp/merge-gate.LWwJqr/demo.log
effects    PASS    77s /tmp/merge-gate.LWwJqr/effects.log
leak       PASS   475s /tmp/merge-gate.LWwJqr/leak.log
tiling-theme PASS    19s /tmp/merge-gate.LWwJqr/tiling-theme.log
tiling-bar PASS   197s /tmp/merge-gate.LWwJqr/tiling-bar.log
tiling-disc PASS    73s /tmp/merge-gate.LWwJqr/tiling-disc.log
mc-host    PASS    23s /tmp/merge-gate.LWwJqr/mc-host.log
persona-selftest PASS   115s /tmp/merge-gate.LWwJqr/persona-selftest.log
e2e        PASS   289s /tmp/merge-gate.LWwJqr/e2e.log
all steps passed; no --push, nothing is pushed
```

The first gate start (21ee053b) stopped at ratchets: the sleep ratchet (2 sleeps in gate-effects.sh); fixed in ba2e3292 and the gate run above is the full rerun.

### What is still missing for beat 9

- A look keeps drawing its own frames around a hidden window (tiling: the empty tile frames and the focus fill stay after hide); for a clean "ashes" end the demo uses --close. A burn beat in the playbook yaml (demo/playbook.yaml does not exist yet) is a call of choractl effect burn --all --close after the other beats.
- The hidden list is in memory of chora-effects: a restart of the plugin forgets it (documented in configuration.md).
- The effect was checked in the tiling look only (probe windows); xp, mc and construct apply the D58 opacity request too, but no cell burns in them. Ember particles are procedural in the shader (noise), no particle system.
- No flavor unit starts chora-effects; the demo starts it and sets enabled: true.

## r2

- Branch: claude/burn-effect-r2 (origin), base ba2e3292 (r1 head, plus a merge of claude/autonomous-dev-session-3w-i33pg7), head f81414617. Commits: 7f851287 red cells, 7a40fce8 tiling, 756921ad mc and construct, a3584b85 hidden list kept, f8141461 lint ratchet (eprintln).
- Diffstat vs ba2e3292 (without the merged branch): see `git diff ba2e3292..f81414617 -- plugins/chora-effects plugins/chora-tiling plugins/chora-mc plugins/chora-construct tests docs`; changes in chora-tiling (wm.rs, lifecycle.rs), chora-mc (main.rs), chora-construct (main.rs, plugin.rs, panes.rs, frame.rs, voice.rs, lifecycle.rs), chora-effects (main.rs, burn.rs), tests/gate-effects.sh, new tests/gate-effects-looks.sh, merge-gate.sh step effects, docs/configuration.md.
- Step 0 green (unshallow, merge, cargo check and build).

### What changed

- Red first (7f851287): tests/gate-effects-looks.sh LOOK (xp, mc, construct) and a hide cell in gate-effects.sh (tiling). Pixel check: the rects of the hidden windows plus 12 px (40 in tiling) equal the capture of the look with no window. Red in tiling (47 %), mc (86 %) and construct (91 %); xp was already clean (the group carries the opacity).
- tiling: a window with a D58 opacity of 0 is "vanished": no tile (the others fill the space), group hidden (frame, focus fill), shown again with its opacity.
- mc: subscribes to node.requested (the update of opacity then goes through the book, which was never asked before) and answers close.
- construct: subscribes to node.requested; opacity 0 hides pane, mirror image, floor shadow, focus glow and label; close is answered.
- chora-effects: the hidden list is kept in $XDG_STATE_HOME/chora/effects-hidden.json with a key of the core (socket and its time); a restart reads it (windows that are gone are dropped). Chosen over removing hide.
- Cells: restore in tiling checks the tiles are back (0.00 %); restart cell (plugin killed and started, three hidden listed, restore works).

### Counts

- Per-look cells green 3x alone (xp, mc, construct) and gate-effects.sh 3x; in the gate the step effects PASS (428 s with the three look cells). Unit tests: tiling a_vanished_window_takes_no_slot_until_it_shows_again, effects the_hidden_windows_come_back_from_the_state_file.
- Gate: CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2 on f8141461: 71 PASS, 0 FAIL, "all steps passed; no --push, nothing is pushed". A first start stopped at lint-ratchet (an eprintln of mine), fixed in f8141461. pgrep -fa 'chora --headless' empty. Last 20 lines:

```
voice-events PASS     2s /tmp/merge-gate.7tSwZt/voice-events.log
mc-sofa    PASS   149s /tmp/merge-gate.7tSwZt/mc-sofa.log
agent      PASS    39s /tmp/merge-gate.7tSwZt/agent.log
tiling-keys-more PASS    42s /tmp/merge-gate.7tSwZt/tiling-keys-more.log
tiling-system PASS    16s /tmp/merge-gate.7tSwZt/tiling-system.log
handover   PASS   107s /tmp/merge-gate.7tSwZt/handover.log
mc-scale   PASS    15s /tmp/merge-gate.7tSwZt/mc-scale.log
tiling-windows PASS   202s /tmp/merge-gate.7tSwZt/tiling-windows.log
watchdog-starved PASS    56s /tmp/merge-gate.7tSwZt/watchdog-starved.log
xp-run     PASS    13s /tmp/merge-gate.7tSwZt/xp-run.log
demo       PASS   242s /tmp/merge-gate.7tSwZt/demo.log
leak       PASS   480s /tmp/merge-gate.7tSwZt/leak.log
tiling-bar PASS   185s /tmp/merge-gate.7tSwZt/tiling-bar.log
tiling-theme PASS    19s /tmp/merge-gate.7tSwZt/tiling-theme.log
effects    PASS   428s /tmp/merge-gate.7tSwZt/effects.log
mc-host    PASS    22s /tmp/merge-gate.7tSwZt/mc-host.log
tiling-disc PASS    74s /tmp/merge-gate.7tSwZt/tiling-disc.log
persona-selftest PASS   108s /tmp/merge-gate.7tSwZt/persona-selftest.log
e2e        PASS   284s /tmp/merge-gate.7tSwZt/e2e.log
all steps passed; no --push, nothing is pushed
```

### What is still missing for beat 9

- A burn started right after a restore or a dry run can find no rect yet (the look lays the windows out again first); the cells wait for the tiles. mc burns only the window that shows (one page), the others stay.
- The construct cell masks the "Nothing is open yet" card of the empty look; no burn in a nested or cube view.
- playbook.yaml beat (demo-playbook lane); no flavor unit starts chora-effects; ember particles stay procedural.

## r3

- Branch: claude/burn-effect-r3 (origin), base f8141461 (r2 head), head da7a87305. Merged claude/autonomous-dev-session-3w-i33pg7 (already up to date) and claude/demo-playbook-r1 (one conflict, tests/merge-gate.sh: the effects and playbook step lines and comment kept both). Commits of mine: 46fd7b2ef (mc cell red and burn-all fix, one commit: the first red commit was refused by the subject length hook, the red was seen first: "1 of the three windows burned"), f000e8086 xp, cf7ed8034 beat 9, da7a87305 cell fixes.
- Diffstat of my four commits: plugins/chora-effects (burn.rs, main.rs), plugins/chora-xp/src/wm (float.rs, state.rs, windows.rs), tests/gate-effects-looks.sh, tests/test_playbook.py, demo/playbook.py, demo/playbook.yaml (about 250 lines). The rest of the 1100 lines of `git diff f8141461..HEAD` is the merged demo-playbook-r1.

### What changed

- (a) mc: burn all took one window (the shown card): the cards behind it have a hidden scene group and no box, and the plugin asked only for visible surfaces with a box. Now chora-effects takes every window (no visible filter): one with a box gets a flame, one without hides, closes and restores with the rest; a window at opacity 0 (hidden already) is left out so a second burn does not hide it twice. Unit test a_window_with_no_box_hides_but_burns_no_flame. Cell: gate-effects-looks.sh wants all three windows burned in each look, and in mc the opacity of all three at 0 after hide and back after restore.
- (b) beat 9 of demo/playbook.yaml (no longer pending S3), three stages in the one take, after beats 3 and 5: the voice step emits voice.state "Burn everything down" and voice.confirm "Atlas wants to burn every window to ashes." (fake voice agent, started on the first voice step); Alt+y answers yes (assert answered: true, the answer the agent got); then effects burn --all: every window hidden (assert faded: all, capture differs from before); then effects restore: none hidden, the windows are the ones of before. New steps start (chora-effects, turned on) and voice, new asserts faded and answered, in demo/playbook.py; test_playbook.py updated (beat 9 not pending). playbook.py also creates the folder of the letter file (/home/user/notes missing on this host made the first take break).
- Found by the beat and fixed in xp (honest states): a window that was asked opacity 0 (D58) still said shown and held the focus (I2, I3 red). Now the state says shown false and the focus moves to the topmost window that shows, as a minimize does. Unit test a_window_asked_to_opacity_0_is_vanished_until_it_is_asked_again.

### Cells

- Alone 3 times each, all green: gate-effects-looks.sh mc, xp, construct; gate-effects.sh (tiling); PLAYBOOK_BEATS=9 gate-playbook.sh. The full playbook (beats 3, 5, 9, 6 PENDING) green too: "3 PASS, 0 FAIL, 6 PENDING (1:C0 2:C0 4:C0 6:N2 7:A14 8:A14), 1 stage known" (the known one is the I2 of beat 3).
- The question is judged by the answer the helper got and by the state of the scene; construct draws no question card (plans/construct-hud.md K3 names construct-ask, it is not in the code: the hints only hide), so the playbook cannot assert a card in the construct look. Said here, not built.

### Gate

- CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2 on da7a87305, no step filter: the first start stopped at the step cube, the second start too, both with `FAIL: co-81a: Alt+Escape did not stand back` (/tmp/merge-gate.*/cube.log, the last line). That cell is not in my change set (no burn, no effects, no opacity request in it); alone tests/gate-construct-cube.sh passes (exit 0, "ok: co-81a: every turn key stood back keeps every window whole on a face or in a pane (1 windows)"), and in the third run it passed. It is red under the load of the full run, twice in a row: a finding for the PM (flaky or a load-sensitive wait).
- Second start: 33 steps PASS before cube (red-first to xp-notepad, hud, layout, tiling-audit, tiling-look, tiling-empty, chat-keys, doors, last-words). Third start, `--only` the steps from acts on (the 40 steps the second start did not run, cube included): all PASS, no FAIL, "partial run: nothing is pushed", with effects 422 s, playbook 289 s, demo 256 s, leak 477 s, e2e 285 s. So every step passed, none in one unbroken run; I did not do a fourth full run.
- pgrep -fa 'chora --headless' empty after the runs.
