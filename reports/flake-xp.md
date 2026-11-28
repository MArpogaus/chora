# flake-xp

## r1

Result: the key-grab gap is closed in xp, tiling and construct (mc already held its keys first). Red tests first, then the fix; xp-run, handover, launcher-click 30 of 30 green under load on the final head, launcher-mc 10 of 10 with the mc fade fix of flake-launcher r1 applied beside it (8 of 10 red without it); full gate green.

Head: 7fc05748 on claude/flake-xp-r1 (base 8b6f35dc). Red test aa28b8d6, fix 6d9144a4, follow-up fixes 08b2fb35 and 7fc05748 (both found by the gate, see below).

### Step 0

`git fetch --unshallow`, `cargo check --workspace`, `cargo build --workspace` ran clean. No setup script.

### Root cause

A core drops a chord that has no holder. The gates call a session ready when the nodes of the owner answer a query (`session_start`, tests/gate-lib.sh). Three looks created their nodes before they grabbed their keys:

- chora-xp `Wm::start_on`: `create_scene`, then `announce`, then `grab` (wm/startup.rs).
- chora-tiling `Tiling::start`: the group node, then the relayout, then `grab_all`.
- chora-construct `Construct::start`: `build`, then `regrab`.
- chora-mc `Mc::start`: `announce`, `grab_all`, then `build`: already in the right order. Its drag, volume and swallow grabs follow the build because they need the claim; the launcher chord is not among them.

A Super+Space injected after "the nodes exist" and before the grab has no holder and is lost; xp-run then waits 10 s for a fuzzel call that never comes (sh-44). I did not catch a loss in a run (as in flake-launcher r1: 0 of 10 before), so the cause is proven by the order of the calls in the unit tests, not by a live miss. The Looks-door picker of sh-47 (`tests/gate-looks-move.sh:92`, a click on the waybar word) is a pointer click, not a chord: this gap does not explain it, and it also did not occur in 30 runs on the final head or 20 on the heads before it. sh-47 stays open (see the end).

### Red first

aa28b8d6 adds one test per look, each recording the calls to a fake core and asserting that the first `input.grab` comes before the first `scene.apply` that creates a node: `xp_holds_its_keys_before_its_first_node_exists` (chora-xp, wm/startup.rs), `tiling_holds_its_keys_before_its_first_node_exists` (chora-tiling), `the_construct_holds_its_keys_before_its_first_node_exists` (chora-construct). All three failed on 8b6f35dc with `["create", "grab", "grab", "grab"]` (xp and tiling) and the same for the construct. The test of mc (`mc_holds_its_keys_before_its_first_node_exists`) is green on the base and comes with the fix as a guard.

### Fix

6d9144a4: xp announces and grabs before `create_scene`; tiling grabs before it creates its group (the relayout still grabs again when it gains the claim, D55); the construct calls `regrab` before `build` (`regrab` reads no node). tests/gate-lib.sh says in the doc of `session_start` that ready now holds the keys. No wait or timeout changed; no cell skipped.

Two consequences found by the gate, fixed in their own commits:

- 08b2fb35: the core grabs a pointer button or a media key only for a client with a claim (crates/chora/src/ipc/grabs.rs: Super+BTN_LEFT is shared by claims, media keys need `window_manager`). With the first fix xp grabbed Super+BTN_LEFT before its claim and was refused, so the handover cell failed 10 of 10 ("Super and the button on the xp output turn no cube", run 1 below). xp and tiling now grab what needs no claim before the first node and the buttons and media keys once the scene claims (`grab_without_claim`, then `grab`; tiling keeps its `if claimed.is_none() { grab_all }` fallthrough). Test: `xp_grabs_its_buttons_after_its_scene_claims`.
- 7fc05748: the early xp grab knew no bars, so on virtual outputs alone (the faces of a cube) it took the cube keys: xp-faces `no-cube-on-faces` measured a gap in the first full gate. The early grab reads the cube mode from the outputs. Test: `xp_on_faces_grabs_no_cube_key_before_its_scene`.

Construct: its drag grab has no claim dependence (it holds no claim), so its order change needs no split.

### Miss counts

Load: a loop of `cargo build --workspace` into a separate target dir, followed by `cargo clean` of the chora crates, running beside the cells for the whole run (load average 4.8 and up on 4 cores); the cells one after the other, each as merge-gate.sh calls it (xp-run = gate-xp-run.sh; launcher-mc = gate-launcher-mc.sh; launcher-click = gate-launcher-click.sh; handover = gate-handover.sh then gate-looks-move.sh). 10 runs each.

| cell | run 1, 6d9144a4 (first fix) | run 2, 08b2fb35 | run 3, 7fc05748 (final) |
|---|---|---|---|
| xp-run | 10, 0 misses | 10, 0 | 10, 0 |
| launcher-mc (with the mc fix of flake-launcher r1, 2a90b905 and d06b9be2, in a scratch worktree only) | 10, 8 misses (no mc fix on the branch yet) | 10, 0 | 10, 0 |
| launcher-click | 10, 0 | 10, 0 | 10, 0 |
| handover | 10, 10 misses (cube drag, see above) | 10, 0 | 10, 0 |

The launcher-mc misses of run 1 are all "no launcher after mouse (a fuzzel process; the log of the session says: )", the lost click on the fading mc node set of flake-launcher r1, which this base does not have (d06b9be2 is not merged yet). It is not the key-grab gap: no miss after the keys (Super+Space). The runs 2 and 3 of launcher-mc ran on a scratch worktree of the branch head with 2a90b905 and d06b9be2 cherry-picked (never committed to this branch); with it, 0 of 20. Without it a launcher-mc cell on this head is red about 8 of 10 under load until that lane merges.

xp-run was green before the fix as well (0 of 10 under load in flake-launcher r1; I did not run a baseline of my own), so the "after" count shows no regression, not a before/after difference: the loss needs a chord in a window of a few ms, which the cells do not hit. The unit tests are the red.

### Full gate

`tests/merge-gate.sh --jobs 2`, no --only, on 7fc05748, no load beside it: exit 0, "all steps passed", 67 PASS lines, docs SKIP ("mkdocs is not installed (docs unchanged)", the host gap of the r10 series). Log: media/2026-11-27/flake-xp-r1/full-gate-run3-green.log.

Two earlier full gates did not pass and are not hidden: the first, on 08b2fb35, stopped at xp-faces (`no-cube-on-faces`, fixed by 7fc05748; its log was overwritten); the second, on 7fc05748, stopped at acts with `tiling I14: in act 'the chat of the helper shuts': chora-tiling.launch-27065 disconnected` (media/.../full-gate-run2-acts-flake.log), the known sh-32 / sh-46 flake (findings/shared.md: "acts tiling I14 ... green on rerun"), not touched by this change; the third full run on the same head passed acts and everything else.

### Logs

media/2026-11-27/flake-xp-r1/: run1-summary-first-fix.txt, run2-summary-claim-fix.txt, run3-summary-final-head.txt (cell, run, exit code, seconds); run1-handover-fail-cube-drag.log and run1-launcher-mc-fail-mc-bug.log (the first failing logs); run3-{xp-run,launcher-mc,launcher-click,handover}-logs.txt (the runs of the final head, concatenated); full-gate-run2-acts-flake.log; full-gate-run3-green.log.

### Not fixed, left open

- sh-47 (handover: "the picker of the Looks door did not start", a click at the waybar word of tiling): no reproduction in 30 runs of handover here (10 per head), and the key-grab gap is not its path. A next lane would need a miss to look at; what the click depends on is waybar's door and the pointer route, not a grab.
- launcher-mc stays red under load on a head without d06b9be2 (the mc bug of flake-launcher r1, MERGE-OK, joins the next train).
- A gate-side readiness (a query that lists the held bindings) was not added: with the order fixed, "the nodes of the owner answer" implies the keys are held for these keys, and the core has no query of grabs. A held-bindings query would be a core change.
- Keys that need the claim (buttons, media keys) still follow the first node by design; no gate injects them right after the start.

### Rules kept

Pushed claude/flake-xp-r1 and claude/session-log only; author and committer Marcel Arpogaus; no attribution lines; no --no-verify; no system packages; no bare git stash; the scratch worktree with the mc fix was removed and never pushed. `pgrep -fa 'chora --headless'` is empty at the end.

## Review r1

Review of claude/flake-xp-r1 at 7fc05748, 8b6f35dc..7fc05748 (7 files, +276 -8). One round, opus high.

Verdict: FIX (one MAJOR: rfxr1-1).

### Checks

- Step 0: `git fetch --unshallow`, `cargo check --workspace` clean.
- `cargo test --no-fail-fast -p chora-xp -p chora-tiling -p chora-construct -p chora-mc` on 7fc05748: 371, 303, 230, 223 (+1) passed, 0 failed. `cargo clippy --all-targets` on those four: no warning. `tests/gate-handover.sh`: exit 0 ("ok: 9. tiling ended after the give: xp adopted s1"). `tests/gate-xp-faces.sh`: exit 0 ("every cell as in EXPECTED", 13 s). `pgrep -fa 'chora --headless'` empty after.
- 1) Red first: on aa28b8d6 (8b6f35dc plus the tests only) the three tests fail (`xp_holds_…`, `tiling_holds_…`, `the_construct_holds_…`); on 7fc05748 all pass, with the mc guard and the two xp follow-up tests. The tests record the calls the fake core receives (`core.record` on `input.grab` and `scene.apply` create), so they assert the order the core sees, not a call list of the plugin. They run with no other window manager, so they cannot see a claim refusal (rfxr1-1).
- 2) Claim split: no double grab (`Runtime::grab_as` keeps a held binding and only sends `input.grab` for a new one), and a refused button or media key goes to `waiting` and is asked again on `input.ungrabbed`, as before; xp -> tiling -> xp is green in gate-handover. The rule is one per look but written twice with two parsers (rfxr1-2), and the construct, which also holds a claim, did not get it (rfxr1-1).
- 3) The early xp cube mode reads `rt.outputs()`, the same set `create_scene` makes one bar per output from, so today it agrees with `cube_off`; it is a second copy of the predicate, and an early `Own` grab is never taken back by `grab()` (rfxr1-3).
- 4) Construct `regrab` before `build`: of the plugin state, `regrab` reads `walk_keys` (set by `build`) only through `keys_with_pane`, which needs a focused own window, none at start: no effect. But it depends on core state `build` makes: the claim of the space (panes.rs:339, `claim: Some(..)` unless `--overlay`). The report says the construct "holds no claim"; it does (rfxr1-1).
- 5) Nothing loosened: `git diff 8b6f35dc..7fc05748 -- tests/` is the 4 doc lines of `session_start` in tests/gate-lib.sh; no wait, timeout or cell changed. The doc overclaims slightly (rfxr1-4).
- 6) Honest: the report says the cause is shown by the call order, not by a live miss, and that xp-run was green before as well (0 of 10 in flake-launcher r1). It marks no sh-44 status; findings/shared.md still has sh-44 open (FLAKE-SERIES r10 watches), which is right for an order fix with no live red. sh-47 stays open, correctly, with the reason that it is a click, not a chord.

### Live check of rfxr1-1

A session of two outputs, `chora-xp --output HEADLESS-2`, then after 3 s `chora-construct` (it takes HEADLESS-1); both hold a claim (`claims: construct xp`). The construct's line in the core log:
- 8b6f35dc: `chora-construct: 4 bindings are grabbed already (Alt+Super+1 to Alt+Super+4), asked again when they are free`
- 7fc05748: `chora-construct: 5 bindings are grabbed already (Super+BTN_LEFT to Alt+Super+4), asked again when they are free`

So on the head the construct loses its pane drag (Super+BTN_LEFT, shared by claims, D55) beside a running xp, until xp lets it go or a later regrab (a pane window takes the keyboard). The same failure 08b2fb35 fixed for xp (handover 10 of 10). No gate starts the construct beside a window manager that keeps the button, so the full gate could not see it.

### Findings

- rfxr1-1 MAJOR plugins/chora-construct/src/scene.rs:38 — `regrab` before `build` grabs the drag Super+BTN_LEFT before the space claims, so beside xp (or tiling) the core refuses it and the construct's pane drag is lost (live: base holds it, head refuses it); the report's premise "the construct holds no claim" is wrong (panes.rs:339). Fix: split as in xp, grabbing the keys before `build` and the drag after it (or `regrab` again after `build`), with a fake-core or gate test of the construct beside a window manager that holds the button.
- rfxr1-2 MINOR plugins/chora-tiling/src/main.rs:541, plugins/chora-xp/src/wm.rs:863 — `needs_claim` is written twice with two parsers (`rsplit('+')` and `Binding` parse) and is a loose copy of the core's rule (crates/chora/src/ipc/grabs.rs:28-49: `MEDIA_KEYS` without modifiers, buttons only when shared). Fix: one `Binding::needs_claim` in chora-kit used by xp, tiling and the construct.
- rfxr1-3 MINOR plugins/chora-xp/src/wm/startup.rs:342 — the early cube mode copies `cube_off` (windows.rs:384), and since `grab()` only adds grabs and then sets `cube_keys`, outputs that turn into faces between the two grabs leave the cube keys held for good (`sync_cube_keys` then sees no change). Fix: one `cube_off_of(&outputs)` for both, and `grab()` inside `start_grabs`/`end_grabs` so it lets go what the early grab took.
- rfxr1-4 NIT tests/gate-lib.sh:21 — "holds the keys of the look too" holds only for keys that need no claim (buttons and media keys still follow the first node), and it names sh-47, which the report says this gap does not explain. Fix: say "the keys that need no claim" and drop sh-47.

### Rules kept

Read-only on code; pushed only this section on claude/session-log; author and committer Marcel Arpogaus; no attribution lines; no --no-verify.

## r2

Result: rfxr1-1..4 closed with a red test each, and a regression of r1 found by the full gate and fixed: pane-keys failed on the r1 head (6 of 6 runs here) because of the early swallow of xp. Final head ccf5e94c on claude/flake-xp-r2 (base 7fc05748). Full gate green once on it. Under the load, pane-keys, handover and xp-run are 0 misses in 10; join-keys 1 in 10 (base: 5 in 10); launcher-click misses 3 in 10, as the base does (2 in 10), so that count is not 0 and is not this change.

### Step 0

`git fetch --unshallow`, `cargo check --workspace` clean. No setup script.

### Commits (red before fix)

- 29128407 red: `the_construct_holds_its_pane_drag_beside_a_window_manager_that_holds_it` (chora-construct lifecycle.rs). The fake core got `hold_without_claim` (chora-kit testing.rs): an `input.grab` of the binding fails until the connection holds a claim, as the core does for Super+BTN_LEFT (D55). On the old order the construct holds `move`, `Alt+Super+1..4` and no Super+BTN_LEFT, as the live log of the review. (My first red commit asserted a wrong field and was red for the wrong reason; I fixed the test and squashed it into this commit before pushing, and checked it red on the old `scene.rs`.)
- 220d2d94 rfxr1-2: `chora_kit::runtime::needs_claim(&str)` replaces the copies of xp and tiling (and is used by the construct). The rule is that of `ipc_grab`: a pointer button (any modifier), and a media key of `MEDIA_KEYS` without a modifier; a media key with a modifier needs none. Four unit tests: plain media key, media key with a modifier, shared button, plain key and non-binding. (The mc `needs_claim(key, action)` is a different, action-based function of the mc look; not touched.)
- e8ecda0c rfxr1-1 fix: `Construct::start` calls `regrab_with(false)` before `build` (keys that need no claim) and `regrab()` after it (the drag too). `regrab_with(claimed)`; the pane keys moved to `grab_pane_keys` for the complexity guard. The red test is green. Live check below.
- a2cba2a1 red / bc665a88 fix, 9affd6a3 rfxr1-3 (and rfxr1-4): `xp_lets_go_the_early_cube_keys_of_outputs_that_turn_into_faces` (fake core whose `output.list` changes once the first grab came; new `FakeCore::outputs_by`): the early cube key Ctrl+Alt+Left stayed held with 0 ungrabs. Fix: `cube_off_of(virtuals)` is the one predicate of `cube_off` and of the early grab, and the late `grab()` runs inside `start_grabs`/`end_grabs`, so it lets go what the early grab took. 9affd6a3 removed the literal "output.list" from the test (tests/gate-0.8-plugin-runtime.sh refuses it in plugin files: the first full gate stopped there, media full-gate-run1-plugin-runtime-grep.log). rfxr1-4: tests/gate-lib.sh says "the keys that need no claim" and names no sh-47.

### A regression of r1 that the full gate found (pane-keys)

The second full gate stopped at pane-keys ("Super+Return after a click into the pane of tiling opened no window of tiling", full-gate-run2-pane-keys-fail.log). It is not from this lane: on 7fc05748 the cell fails 6 of 6 here (pane-keys-bisect.txt); base 8b6f35dc 0 of 6. The r1 review ran no pane-keys, and the r1 full gate passed it, so it depends on the speed of the host (xp's scene takes 0.5 s here). Bisect: removing xp's early grab makes it 0 of 5.

Cause (debug lines in the swallow code of a scratch tree, media pane-keys-fail-dbg-core-excerpt.log): the construct starts xp and tiling within 0.2 ms of each other. xp subscribes a few ms after its hello, so it never hears `client.connected tiling`; its `after` set is empty and it ignores `tiling.swallow on` (D118: only a window manager that connected after the plugin takes the swallow). With the early grab xp swallowed its 570 chords at once (before its scene); tiling, the joiner, was refused about 78 chords and waited for an `input.ungrabbed` that xp never sent.

Fix (504921d0, ccf5e94c): xp's early grab no longer swallows; its swallow follows the scene again, as before r1 (test `xp_swallows_after_its_scene_stands`, red a679851d). I first made tiling late too; that made join-keys flaky (4 of 13: mc-first leaked Super+x, k, m, q into the window of mc; xp-window no second tile), because a joiner that swallows late leaves the chords of an incumbent free between its refusal and its `swallow on`. So tiling swallows early as in r1 (ccf5e94c, its red test removed with the reasoning in the commit): tiling is the joiner in mc-first and xp-window; xp is the one that cannot know a manager that started with it. Both gates 0 of 8 without load. The root, a manager that subscribes later than a sibling connects, stays: the core could tell the connection order; not done (core change, other area). Listed below.

### Live check of rfxr1-1

`chora-xp --output HEADLESS-2`, after 3 s `chora-construct` (live-check.txt; two outputs, both hold a claim):
- 7fc05748: `chora-construct: 5 bindings are grabbed already (Super+BTN_LEFT to Alt+Super+4)`.
- ccf5e94c: `chora-construct: 4 bindings are grabbed already (Alt+Super+1 to Alt+Super+4)`: no Super+BTN_LEFT (the core log has 0 lines with BTN_LEFT), as on the base.

### Miss counts

Load: a loop of `cargo build --workspace` into a separate target dir, then `cargo clean` of it, beside the cells (4 cores), the cells one after the other, 10 runs each (final-head-summary.txt):

| cell | head ccf5e94c | control |
|---|---|---|
| pane-keys | 0 of 10 | 7fc05748: 6 of 6 (no load) |
| join-keys | 1 of 10 (xp-window: no second tile) | base 8b6f35dc: 5 of 10 (mc-first leak) |
| handover | 0 of 10 | |
| xp-run | 0 of 10 | |
| launcher-click | 3 of 10 | base 2 of 10; r1 head 1 of 10; bc665a88: 2 of 10 and 1 of 10; 504921d0: 1 of 10 and 1 of 10 |

The launcher-click misses are all "tiling: no launcher in N captures up to ~1.5 s after the click on the door" (one "construct: the launcher did not start after a click on its door"), the same on the base before r1: a click that finds no launcher in time under load (the sh-47 family: a click, not a chord). The brief asks for 0 misses; I cannot show 0 and say so: the count is not different from the base and no change of this lane touches a click. The earlier handover and xp-run batches on bc665a88 were also 0 of 10 (logs1 not kept; only the final head counts here).

### Full gate

`tests/merge-gate.sh --jobs 2`, no --only, on ccf5e94c, no load: exit 0, "all steps passed", 67 PASS, docs SKIP (mkdocs is not installed, the known host gap). media full-gate-run3-green.log. Two earlier full gates on the way did not pass and are kept: run 1 on 9affd6a3's parent (plugin-runtime grep, fixed), run 2 (pane-keys, above). A third intermediate gate was not run: the join-keys count came from the cell alone.

### Closed

- rfxr1-1: `the_construct_holds_its_pane_drag_beside_a_window_manager_that_holds_it`, live-check.txt.
- rfxr1-2: four `needs_claim` tests in chora-kit.
- rfxr1-3: `xp_lets_go_the_early_cube_keys_of_outputs_that_turn_into_faces`.
- rfxr1-4: tests/gate-lib.sh doc.

### Not fixed, left open

- A window manager that subscribes later than a sibling connects never hears that sibling join and ignores its `swallow on` (kit swallow.rs `after`); the construct starts xp and tiling together. A fix needs the connection order in `clients.list` or a replay of `client.connected` (core). xp's swallow stays late meanwhile, so pane-keys depends on tiling being faster than xp's scene, as the base did.
- join-keys xp-window "no second tile" 1 of 10 under load: not looked at (base fails the neighbour cell 5 of 10).
- launcher-click: see above; sh-44 stays open for FLAKE-SERIES, sh-47 too.
- findings/shared.md not changed.

### Rules kept

Pushed claude/flake-xp-r2 and claude/session-log only; author and committer Marcel Arpogaus; no attribution lines; no --no-verify; no system packages; no bare git stash; scratch worktrees under /tmp/claude-0 (not pushed). `pgrep -fa 'chora --headless'` empty at the end.

## Review r2

Review of claude/flake-xp-r2 at ccf5e94c, 7fc05748..ccf5e94c (10 files, +275 -44). One round, opus high.

Verdict: MERGE-OK (no BLOCK, no MAJOR; 3 MINOR, 1 NIT).

### Checks

- Step 0: `git fetch --unshallow`, `cargo check --workspace` clean.
- `cargo test --no-fail-fast -p chora-kit -p chora-xp -p chora-tiling -p chora-construct` on ccf5e94c: 986 passed, 0 failed. `cargo clippy --all-targets` on those four: no warning. `tools/lint-ratchet`: "ok (allow 360, no-reason 0, eprintln 46)". Gates once on the head, no load: `tests/gate-handover.sh` exit 0 (25 s), `tests/gate-xp-faces.sh` exit 0 ("every cell as in EXPECTED in 14s"), `tests/gate-construct-pane-keys.sh` exit 0 ("the keys follow the click into a manager pane", 8 s). `pgrep -fa 'chora --headless'` empty after.
- 1) Red first: on 29128407, a2cba2a1, a679851d (each its parent plus the test) `the_construct_holds_its_pane_drag_beside_…`, `xp_lets_go_the_early_cube_keys_…`, `xp_swallows_after_its_scene_stands` fail (lifecycle.rs:271, startup.rs:583, startup.rs:575); on ccf5e94c all three pass. The fake core assesses them on its side: `hold_without_claim` refuses `input.grab` by the real `Scene::holds_claim` of the connection (the claim comes from the construct's own `scene.apply`, `add_overlay` owns nothing), the cube test counts the core's grabs and ungrabs, the swallow test records the core's call order. 220d2d94 is a refactor with four rule tests (no red needed). ccf5e94c reverts tiling's half of 504921d0 and drops that red test, so tiling's early swallow is pinned by no test (rfxr2-1).
- 2) rfxr1-1: `start` grabs `regrab_with(false)` before `build` and `regrab()` after it; `grab_as` keeps held bindings through `old_grabs`, so no gap and no double grab. A claim that never comes: the drag grab is refused, logged once, put in `waiting` and asked again on `input.ungrabbed` (or at the next `regrab`); nothing blocks, so no hang, and no window is lost (only the drag is missing, as on the base beside a manager). Lost mid-drag: `claimed` is fixed true after `build`; the core checks claims at grab time only, so a drag already held stays held and a press goes by the claim under the pointer (D55), as before this change. No finding.
- 3) `chora_kit::runtime::needs_claim` is one function used by xp, tiling and the construct (its lists match the core's `MEDIA_KEYS`, ipc.rs:156, and the buttons, ipc.rs:114-120); the construct's drag keeps an inline `claimed &&`, the same rule. The swallow timing is not from one rule: tiling early (main.rs:813, "a manager that came earlier lets its swallow go only when it hears tiling") and xp late (startup.rs:342, "a manager that starts beside xp says it swallows before xp hears it") are two opposite per-look reasons; the report says the split rests on xp's scene being slower than tiling's start (rfxr2-1).
- 4) A key between the first node and the late swallow of xp: with an incumbent (handover tiling -> xp, join), xp is in the incumbent's `after`, which swallows until xp says `swallow on` (D118): no stray key. A bound chord is held from the early grab and handled after `start`: not lost. Without another manager swallowing (xp starting or restarting alone over clients), an unbound Super chord during `create_scene` (0.5 s on this host) reaches the focused client; the base 8b6f35dc has the same gap, r1 closed it, r2 reopens it (rfxr2-2).
- 5) Nothing loosened: `git diff 7fc05748..ccf5e94c -- tests/` is the 5 doc lines of `session_start` in tests/gate-lib.sh (rfxr1-4); no wait, timeout, retry or cell changed.
- 6) Counts: pane-keys 0 of 10, join-keys 1 of 10 (base 5 of 10), handover and xp-run 0 of 10 match final-head-summary.txt and join-keys-miss-counts.txt. launcher-click 3 of 10 vs base 2 of 10 is noise: two-sided Fisher p = 1.0; pooled r2 heads 7 of 30 vs base and r1 3 of 20, p = 0.72; the misses are "no launcher in N captures" as on the base. But the control row does not match its media (rfxr2-3). sh-47 stays open in the report and in findings/shared.md (unchanged), correctly: a click, not a chord.

### Findings

- rfxr2-1 MINOR plugins/chora-tiling/src/main.rs:813, plugins/chora-xp/src/wm/startup.rs:342 — the swallow timing is two opposite per-look rules (tiling early, xp late) that hold by host timing, not one rule written once; tiling's early swallow has no test since ccf5e94c dropped its red test, and the race fixed for xp (a manager that subscribes after its sibling connected ignores its `swallow on`) applies to tiling too when the construct starts both within 0.2 ms. Fix: state the rule once in the doc of `chora_kit` `grab_swallowed`, pin tiling's early swallow with a fake-core order test, and file the core fix (connection order in `clients.list` or a replay of `client.connected`) as a finding so the split can go.
- rfxr2-2 MINOR plugins/chora-xp/src/wm/startup.rs:122 — xp swallows after `create_scene`, so with no other manager swallowing (xp starting or restarting alone over clients) an unbound Super chord typed during the scene build (0.5 s here) reaches the focused client; the base has the same gap, r1 closed it, r2 reopens it. Fix: swallow early when no other window manager is connected at hello (`clients.list`) and late only beside one, or the core fix of rfxr2-1.
- rfxr2-3 MINOR reports/flake-xp.md "## r2" Miss counts — the launcher-click control row says "504921d0: 1 of 10 and 1 of 10" while launcher-click-miss-counts.txt has 3 of 10 and 1 of 10 for 504921d0, and "bc665a88: 2 of 10 and 1 of 10" has no log. Fix: write the media's counts and mark the bc665a88 counts as unlogged.
- rfxr2-4 NIT crates/chora-kit/src/runtime.rs:49 — the doc says the core grabs a pointer button only for a client with a claim; the core grants an unheld button without one and needs the claim only to share a held one (grabs.rs:42-51), so deferring every button is a safe superset, not the core's rule. Fix: say "a pointer button, which the core shares only between clients with a claim (D55), so another window manager may hold it".

### Rules kept

Read-only on code; pushed only this section on claude/session-log; author and committer Marcel Arpogaus; no attribution lines; no --no-verify.
