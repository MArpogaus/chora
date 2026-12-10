# QC lane (qc-r1, standing)

One round per train: ratchets and clippy on the newest session head, a
review of the last train against reports/arch-review-r1.md and
reports/style-review-r1.md, at most 3 S fixes, the full gate.

## r1

Base 670e79d0 (t172 head; t172 = d7e961bc..670e79d0: co-click r1,
co-drop r1, mem-settle r4). Branch claude/qc-r1, head 22edcc6a.

### Monitor (on 670e79d0; first round, no earlier numbers)

| Check | r1 |
|---|---|
| size-ratchet | 0 files over 1500 |
| sleep-ratchet | sleep 778, sleep-all 928 |
| lint-ratchet | allow 361, no-reason 0, eprintln 46 (40 after qc-r1) |
| clippy -D warnings | clean |

### Findings in t172 (d7e961bc..670e79d0)

- qc1-1 MINOR consistency `plugins/chora-construct/src/pull.rs` (drops_when_ready,
  the `log_warn!` of a late drop): the message starts with a typed
  "chora-construct: " although the log target already names the crate (sr-9
  pattern, new line).
- qc1-2 MINOR error handling `plugins/chora-construct/src/pull.rs` placed_back:
  `let _ = self.place_on(..)` drops the error of the put back without a log
  line; a refused put back is silent.
- qc1-3 COSMETIC duplication: chora-notify now has a log module like the one of
  chora-construct (log.rs, a function behind a macro so tracing does not count
  in the complexity lint). A third look would copy it again; a kit macro that
  writes the module with a literal target would keep one copy. After the tag.
- No new unwrap/expect in non-test code; the new `#[allow]`s (heap.rs unsafe,
  pull.rs cast) have reasons; no look policy entered the core
  (headless.rs `forget_output` is lifecycle, not policy).

### Fixes

| Item | Commit | What |
|---|---|---|
| sr-8 | 00df19a6, b53a354d | `chora_kit::xdg::{config_home, data_home}` forwarders deleted; callers use `chora_scene::paths`; `paths::config_dir(below)` owns the one "no $XDG_CONFIG_HOME or $HOME" text (settings, construct files). mc keeps its own text for now: its lines are next to the settings-dark-r4 hunk (would conflict). |
| sr-15 (part) | 1ff1e3de | the 5 `#[cfg(test)]` fns of choractl schema.rs (the schema check) move to a test-only `choractl/src/testing.rs`. 54 items stay; most are in files of running lanes (mesh, mc, tiling, xp config, capture for `text::fonts_present`). |
| sr-9 (part) | 22edcc6a | chora-notify: 6 eprintln after log::init become `log_warn!` (target chora_notify, RUST_LOG filters); red test `a_size_outside_the_bounds_is_a_warning_of_the_log` failed first; eprintln ratchet 46 to 40. |

Lane check: every branch in state.md merges clean onto claude/qc-r1
(`git merge-tree`), except one-cube-r1, which conflicts on 670e79d0 already.
Files of running lanes touched: kit/settings.rs (one line, settings-dark adds
far above), xp/desktop_icons.rs (one line, cylinder removes 315-326),
mc/main.rs (one line), choractl/main.rs (two lines); all merge clean.

Next rounds: sr-9 rest (tiling, assistant after their lanes), sr-15 rest,
sr-12 (too_many_lines allows on non-data fns).

### Gate

`CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` on 22edcc6a: 70 of 70 steps PASS, EXIT 0 (no red cell, no rerun). `pgrep -fa "chora --headless"` empty after.

Verdict: qc-r1 MERGE-OK 22edcc6a.

## r2

Base 670e79d0 again: no train merged since r1 (t175 waits), so no diff to
review and the ratchet numbers are those of r1. No code change, no gate.

- r1 correction: qc1-2 is withdrawn. `placed_back` drops the result of
  `place_on`, but `place_on` (pull.rs:404) logs its own refusal; nothing is
  silent. qc1-1 is the convention of the whole construct (49 `log_*!` lines
  with a typed "chora-construct: "), not new in t172: one sweep after the
  tag, when the construct lanes are done.
- sr-15 rest, in files no lane holds: `Time::stop`/`advance` (time.rs:24-35),
  `Backdrop::passes`, `Images::forget`, the offscreen texture and damage are
  test seams beside the private state they set; moving them into the tests
  modules changes no line of behaviour and makes the seam harder to find
  (POLS). Kept; sr-15 closes at the 54 that remain, minus the mc, tiling and
  mesh items, which get one look when their lanes merge.
- sr-12 in free files: state.rs:419 `State::new` (one field after the
  other), xp wm/dispatch.rs:21 (one match over every event), voice tools.rs:320
  (one early return per tool), construct command.rs and hud.rs (node
  builders) have reasons that hold. The real targets (construct
  `help_groups`, kit words `en`/`de`, voice config `default`) are in lane
  files: next round after their lanes merge.

Next: r3 on the head after t175, with the diff of t175.

## r3

Base 6a92bd45 (t174b, green 21:21: screencast-r1, voice-look-r1, sh56-r1;
diff 670e79d0..6a92bd45, 29 files, +1271). Branch claude/qc-r3 = the head,
no commit. claude/qc-r1 (22edcc6a) still merges clean onto it.

| Check | r1 (670e79d0) | r3 (6a92bd45) |
|---|---|---|
| size-ratchet | 0 over 1500 | 0 over 1500 |
| sleep-ratchet | 778 / 928 | 778 / 928 |
| lint-ratchet | allow 361, no-reason 0, eprintln 46 | same |
| clippy -D warnings | clean | clean |

No ratchet rose.

### Findings in t174b

- qc3-1 MINOR concurrency (ar-1 class) `crates/chora-kit/src/screencast.rs:123-131`
  `call` runs `flavors/shared/screencast.sh` with `Command::output()` on the look
  loop of mc (`plugins/chora-mc/src/screencast.rs:25,59`). `stop` waits up to
  10 s for wf-recorder (50 x 0.2 s, screencast.sh:113-119), and `start` and
  `stop` each run `choractl call notify ...` without a deadline; mc draws no
  frame and takes no key meanwhile. Fix: run the script on a thread and post
  the answer back to the loop (or a deadline on the script). M, screencast lane.
- qc3-2 COSMETIC dead code `crates/chora-kit/src/screencast.rs:61` `State::word`
  and `:132` `answer` have no caller in the workspace (nor in screencast-r2,
  r3, beats24, morning-r1b, tidy-s1); `word` also mixes "Recording" with
  "idle". Delete both, or use `word` where the card shows the state. S, after
  screencast-r2 merges (it edits the file).
- No unwrap/expect outside tests (the three in the diff are in tests), no new
  `#[allow]`, no `#[cfg(test)]` item outside a tests module, no policy in the
  core (the diff does not touch crates/chora).

### Fixes

None: the two findings are in kit/screencast.rs, which screencast-r2 (t175)
edits. No gate run: no code change on the head that t174b gated green.

Verdict: qc-r3 MERGE-OK 6a92bd45 (nothing to merge; findings for the
screencast lane).

## r4

Base 9be27cad (t175 green 23:40: gate-shard, ti-minors, xp-minors, swarm-7-r2,
tidy-s1, xp-drop, cylinder-r2, flake-hunt, qc-r1; diff 6a92bd45..9be27cad,
123 files, +5235 -1299). Branch claude/qc-r4 = the head, no commit.

| Check | r3 (6a92bd45) | r4 (9be27cad) |
|---|---|---|
| size-ratchet | 0 over 1500 | 0 over 1500 |
| sleep-ratchet | 778 / 928 | 776 / 926 |
| lint-ratchet | allow 361, no-reason 0, eprintln 46 | allow 356, no-reason 0, eprintln 40 |
| clippy -D warnings | clean | clean |

All counts fell or held (allow -5: tidy-s1 sr-2; eprintln -6: qc-r1 sr-9).

### Findings in t175

- Good: the cube geometry left xp (`xp/src/cube.rs` -327) for `kit/geometry.rs`
  and `construct/cube/shape.rs`, one copy instead of two; `kit/wcag.rs` holds
  the one contrast (sr-1). The only core change is `paths::config_dir` (qc-r1).
- No unwrap/expect outside tests (every hit is in a `mod tests`), no new
  `#[allow]`, no `#[cfg(test)]` item outside a tests module.
- qc4-1 COSMETIC `plugins/chora-tiling/src/main.rs:441-475` `close_when_left`
  (ti-63) asks tiling for `get_tags` on every 150 ms tick while the picker is
  open (about 7 method calls a second, each with a 1 s deadline), though the
  workspace switch it watches for comes as an event; listening to the
  workspace event would drop the poll. The scrims' `let _ = conn.apply(..)`
  falls back to the switch check, which is fine. Tiling lane, S.

### Fixes

None. Open items wait for their lanes: qc3-2 (kit screencast dead code) for
screencast-r2..r4; sr-9 rest (tiling 17, assistant 13; tiling has no log
module yet, and 3 of 17 alone would split the plugin) for settings-dark and
call-deadline; sr-15 rest (tiling theme, mc, mesh) for settings-dark, burn,
morning. qc1-3 (one kit macro for the per-plugin log module) is worth doing
when tiling gets its log, so that the third copy is not written: a
`macro_rules!` in chora-kit that writes the functions with
`target: env!("CARGO_CRATE_NAME")`. No gate: no code change on the head that
t175 gated green.

Verdict: qc-r4 MERGE-OK 9be27cad (nothing to merge).

## r5

Base 56e5528d7 (t176b green 04:21: xp-minors-r2, mc-remote-r2, ti-minors-r2;
diff 9be27cade..56e5528d7, 20 files, +782 -66). Branch claude/qc-r5, head
94ac3524b (3 commits on the base).

| Check | r4 (9be27cad) | r5 base (56e5528d) | r5 head |
|---|---|---|---|
| size-ratchet | 0 over 1500 | 0 over 1500 | 0 over 1500 |
| sleep-ratchet | 776 / 926 | 776 / 926 | 776 / 926 |
| lint-ratchet | allow 356, no-reason 0, eprintln 40 | the same | allow 356, no-reason 0, eprintln 17 |
| clippy -D warnings | clean | clean | clean |

t176b raised no count; eprintln -23 is this round (sr-9).

### Findings in t176b

- Good: `Mc::page_node` (show.rs) is now the one choice of the node that
  takes the keyboard (the chat fix and the page focus share it), and
  `region::mark_shown` is the one opacity update of a focus mark (hits.rs);
  `DOORS` names the column once for the drawing and the keys. xp's
  `release_context` (wm/pointer.rs:255) pulls the release branch out of
  the long pointer handler instead of growing it.
- No unwrap/expect outside tests (every added hit is in mc's `mod tests`),
  no new `#[allow]`, no `#[cfg(test)]` item outside a tests module, no
  core change.
- qc5-1 COSMETIC `plugins/chora-tiling/src/main.rs:453-505`: the ti-65
  `ask_while_watched` puts the Apps launcher under `close_when_left` too,
  so the 150 ms `get_tags` poll of qc4-1 now runs for both pickers. Same
  fix as qc4-1 (listen to the workspace event). Tiling lane, S.
- qc5-2 COSMETIC `plugins/chora-mc/src/acts.rs:186`: the volume door is
  found as `i == last` of `DOORS`, so the order of the array carries the
  meaning of a door; `DOORS[i] == "volume"` would say it (items.rs:601 has
  the same `_ => volume`). mc lane, nit.
- qc5-3 COSMETIC `plugins/chora-tiling/src/main.rs:439` `close_fuzzel`
  shells out to `pkill -P <pid> fuzzel` and drops the status; the picker
  then stays open with no line. A `log_warn!` on a failed spawn, now that
  tiling has a log. Tiling lane, S.

### Fixes

- 054e4f9d7 qc1-3 + sr-9: `chora_kit::plugin_log!()` (kit/log.rs) writes
  `log_error!`/`log_warn!`/`log_info!` with `env!("CARGO_CRATE_NAME")` as
  the target; construct and notify drop their copies for it, tiling and
  assistant get a `log` module and their 23 runtime eprintln go to it
  (eprintln 40 -> 17). The command-line paths (--launch, --apply-theme,
  --use-hud, usage, the moved-flag hint) keep eprintln: the log starts in
  `runtime::run`. The macro expects `clippy::crate_in_macro_def` (its
  inner macros call the plugin's `crate::log`); `$$` is unstable, so the
  inner macros take `$` as a `$d:tt`.
- dc977551d sr-15 in tiling: the test-only `theme::contrast` moves into the
  tests module of theme.rs, over `chora_kit::wcag::contrast`.
- 94ac3524b allow held at 356: a first try dropped xp's
  `disallowed_methods` allow on `wm_on_fake_core_logging` as stale (clippy
  fulfils it with nothing), but gate-0.8-plugin-runtime reads it as the
  mark of a fake-core test (ci-check red, first gate run); it is back, and
  the stale `dead_code, unused_self` allow on construct's `GlowBend` impl
  (wobble.rs, no running lane) goes instead. Other stale allows found by an
  expect sweep, kept: core state.rs:394 (one of two lints stale, count
  unchanged), ipc/clients.rs:392 and mc config.rs:384 (the lib/bin target
  needs them), construct cube.rs:350, cube/tests_moved.rs, scene.rs:199
  (co-majors-r2 files).

Not done: qc3-1/qc3-2 (kit screencast) wait for t177, which carries
screencast-r4 (71dd6203d rewrites kit/screencast.rs); sr-15 rest in mc
(mc-chat-r1 runs) and core mesh (test seams, kept as in r2); sr-12 targets
are construct cube/HUD files (co-majors-r2).

Gate: `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` on 94ac3524b: EXIT 0, 88/88 PASS, wall 5933 s (the first run on 054e4f9d+dc977551 was red in ci-check by the xp allow, fixed in 94ac3524b); `pgrep -fa 'chora --headless'` empty.

Verdict: qc-r5 MERGE-OK 94ac3524b (3 commits: qc1-3, sr-9, sr-15 tiling).

## r6

Base 5fbae54cb (t177 green: flake-load-r2, swarm-7-r4 harness,
screencast-r4, ti-majors-r1, xp-minors-r3, mc-volume-r1; diff
56e5528d7..5fbae54cb, 76 files, +1724 -222). Branch claude/qc-r6 = the
base + qc-r5 (94ac3524b, merges clean) + 2 commits, head 4cb187d99.

| Check | r5 base (56e5528d) | t177 (5fbae54c) | r6 head |
|---|---|---|---|
| size-ratchet | 0 over 1500 | 0 over 1500 | 0 over 1500 |
| sleep-ratchet | 776 / 926 | 776 / 926 | 776 / 926 |
| lint-ratchet | allow 356, no-reason 0, eprintln 40 | the same | allow 356, no-reason 0, eprintln 17 (qc-r5) |
| clippy -D warnings | clean | clean | clean |

t177 raised no count.

### Findings in t177

- Good: screencast-r4 closes qc3-2 (`State::word` and `IDLE` are gone,
  `answer` has callers in mc and tiling) and bounds qc3-1: the script runs
  at most 900 ms on the look thread (`screencast.rs:119-140`), then is
  left to finish on a thread; `Conn::call_method`/`call_agent` (conn.rs)
  put the deadlines of peer calls in one place with their reasons.
  mc-volume-r1's level box (mc/level.rs) uses `volume::STEP` and
  `Change::Set` of the kit rather than its own steps.
- No unwrap/expect outside tests (the hits are in paths.rs, keys and theme
  tests), no new `#[allow]`, no core change beyond test code (paths.rs).
- qc6-1 MINOR looks `plugins/chora-mc/src/level.rs:94` `mute_word` said
  "Mute"/"Unmute" in English while the line above it says "Stumm" in a
  German session (`Reading::words(language)`). Fixed, 4cb187d99.
- qc6-2 MINOR build `crates/chora-kit/Cargo.toml`: screencast-r4's
  `tests/call_deadline.rs` uses `chora_kit::testing` with no `[[test]]`
  entry that requires the feature, so `cargo test -p chora-kit` stops at
  a compile error; the gate runs the workspace, where the feature is
  unified, and did not see it. Fixed, c44cc7db4.
- qc6-3 COSMETIC `crates/chora-kit/src/screencast.rs:129-133` waits for the
  script by `try_wait` every 10 ms up to 900 ms on the look thread: a
  stall of up to 0.9 s per key, not 10 s. qc3-1 drops to COSMETIC; the
  thread-and-post fix stays the full answer. `say` and `State::of_line`
  are `pub` with no caller outside the module. Screencast lane, S.
- qc6-4 COSMETIC `plugins/chora-xp/src/wm/press.rs:480`: the new
  no-file-manager text is one English line; xp has no German words for
  its notices at all, so it is the convention of xp, not new. Kept.

### Fixes

- 4cb187d99 qc6-1: kit `Word::Mute`/`Word::Unmute` ("Ton aus"/"Ton an",
  as short as "Unmute", so they fit the 64 px `MUTE_ROOM`); mc names the
  control with them. Red first: the new test did not compile on the old
  signature.
- c44cc7db4 qc6-2: `[[test]] call_deadline` with
  `required-features = ["testing"]`; `cargo test -p chora-kit` green.

Not done: qc4-1/qc5-1 (tiling picker poll) and qc5-3 for a tiling lane;
qc5-2 and sr-15 mc rest while mc-chat-r1 runs; sr-12 targets in
construct cube/HUD files (co-majors-r2).

Gate: `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` on 4cb187d99: EXIT 0, 88/88 PASS, wall 5726 s; `pgrep -fa 'chora --headless'` empty.

Verdict: qc-r6 MERGE-OK 4cb187d99 (holds qc-r5; merges clean on t177).

## r7

Base c6a72cf06 (t178: co-majors-r2, mc-chat-r1, xp-61-r1; diff
5fbae54cb..c6a72cf06, 24 files, +926 -51). Branch claude/qc-r7 = the
head, no commit. qc-r6 (4cb187d99, holds qc-r5) merges clean on it
(`git merge-tree`).

| Check | t177 (5fbae54c) | t178 (c6a72cf0) | with qc-r6 |
|---|---|---|---|
| size-ratchet | 0 over 1500 | 0 over 1500 | 0 over 1500 |
| sleep-ratchet | 776 / 926 | 776 / 926 | 776 / 926 |
| lint-ratchet | allow 356, no-reason 0, eprintln 40 | the same | eprintln 17 |
| clippy -D warnings | clean | clean | clean |

t178 raised no count.

### Findings in t178

- Good: co-majors-r2 folds the three copies of "the pose to go back to"
  in camera.rs into `Camera::stand` (camera.rs), and the fly-out takes the
  flight once (`take_flight`) instead of reading `flown` and `glide` in
  two places; xp-61's `Menu::show_volume` (context.rs:647) relooks the open
  popup from the one `volume(reading)` that builds it, and refuses a popup
  of another shape.
- No unwrap/expect outside tests (the hits are in context.rs and draw.rs
  tests), no new `#[allow]`, no `#[cfg(test)]` item outside a tests
  module, no core change.
- qc7-1 COSMETIC `services/voice/chat/src/draw.rs:319` `paint` takes
  `(focused, hover): (bool, bool)`, so its callers read
  `paint(&layout, &look, (336, 1), (false, true))`; a tuple of two bools
  keeps clippy's argument count but not the meaning at the call site. A
  small `Marks { focused, hover }` would say it. Chat lane, S.
- qc7-2 COSMETIC `plugins/chora-construct/src/cube/aside.rs:184`
  `give_covered_asides` adds two more `"chora-construct: "` prefixes to
  `log_warn!` lines whose target already names the plugin (qc1-1, the
  convention of the whole construct; one sweep after the tag).

### Fixes

None: no S item in free files worth a change; qc-r6 is the round's diff
for the train. No gate: no code change on top of qc-r6, which gated green
(r6, EXIT 0 88/88), and t178 has its own train gate.

Verdict: qc-r7 MERGE-OK c6a72cf06 (nothing new to merge; merge qc-r6).
Context near the 250 k stop: this worker stops after r7; the PM restarts
the lane for r8.

## r8

Base 9c3c6408b (dev, first full green 08:00; diff c6a72cf06..9c3c6408b,
136 Rust files, +9656 -1243; landings 8cf2a1392 rc.4, dce37ce0f,
9c3c6408b stack-label-fix, plus the trunk tool commits). Branch
claude/qc-r8.

| Check | r7 (c6a72cf0) | r8 (9c3c6408) | lane head |
|---|---|---|---|
| size-ratchet | 0 over 1500 | 0 over 1500 | 0 over 1500 |
| sleep-ratchet | 776 / 926 | 777 / 927 | 777 / 927 |
| lint-ratchet | allow 356, no-reason 0, eprintln 17 | the same | the same |
| clippy -D warnings | clean | clean | clean |

The sleep count rose by one: `sleep 1` in tests/gate-construct-pull.sh:269
(f89e56690 do-2, baseline 955bbe6f6 with a `ratchet-raise:` line: the check
waits for a pane that must not come, an until_ok cannot wait for an
absence), landed in 9c3c6408b (stack-label-fix). Reasoned; no finding.

### Findings in r8

- Good: ar-4 and ar-12 are done (the theme is `appearance.dark` in
  kit::system through `settings::Common`; three copies.toml rows hold the
  old names at 0); ar-6 is done (`Geometry` trait in kit geometry.rs:28 with
  `Cube` and `Cylinder`). No unwrap/expect outside tests, no new `//`
  comment in production, no new pub item in kit, scene or draw without a
  user; the Escape that closes a layer popup in the core (input.rs:310) is
  compositor work, not look policy.
- qc8-1 MAJOR `crates/chora/src/input/place.rs:56` (05af815f1 co-93, in
  dce37ce0f): the core sends a grabbed key to "the walk" of another look
  and decides it by the give-key chord written in the core
  (place.rs:63-67, Super+Alt+1..4), a copy of the kit's give table
  (crates/chora-kit/src/give.rs:147-150), plus look roles (the walk,
  managers of virtual outputs only). Policy in the core grows ar-2 and ar-3;
  a give key changed in the kit routes wrong in the core with no test red.
  Fix (M, after the demo): the grab carries the flag (`input.grab
  {binding, anywhere: true}` for give keys) and the core reads the flag,
  not the chord.
- qc8-2 MINOR `plugins/chora-effects/src/burn.rs:252` (b4e8a872c dm-3, in
  9c3c6408b): effects finds the panes by construct's private id prefixes
  (`construct-cube-face-`, ... `construct-pane-`) and the `-mirror`
  suffix (burn.rs:285); a rename in construct drops the fire with no build
  error. Grows ar-7. Fix (M): a node role the owner sets, or a construct
  method that lists its panes.
- qc8-3 MINOR `plugins/chora-effects/src/main.rs:305` `present` read a
  refused `scene.query` as an empty scene: `restore` then dropped every
  hidden window from the list and the state file, and they stayed hidden
  with no way back (D58: no window lost without a word); the start
  (main.rs:441) dropped the kept windows the same way. FIXED.
- qc8-4 COSMETIC `plugins/chora-effects/src/main.rs:14` crate-wide
  `#![allow(clippy::print_stderr)]` in a crate with no stderr print
  (copied from the other plugins); inner attributes escape the lint
  ratchet. FIXED.
- qc8-5 MINOR duplication: a private `fn rejected` around
  `RpcError::new(RpcError::REJECTED, ..)` six times (core ipc.rs:1077, kit
  give.rs:362 and screencast.rs:233, effects main.rs:177 new, mc
  main.rs:951, xp wm/lifecycle.rs:192) and the call spelled out 74 more
  times outside tests. One `RpcError::rejected` in chora-scene ipc.rs:126
  replaces them. S to M sweep over mc, xp and kit; after the tag with sr-3.
- qc8-6 MINOR `plugins/chora-assistant/src/main.rs:427` (691028fa9 do-5):
  a new `too_many_lines` allow on `start`, whose arguments come in tuples
  `(Source, Theme, Values, PathBuf), (File<Config>, String)` to keep
  clippy's argument count: the qc7-1 pattern again. A `Start` struct names
  them. S, assistant lane.
- qc8-7 COSMETIC `plugins/chora-construct/src/cube/shape.rs:461` `is_cube`
  tests the geometry by `shape.name() == "cube"`; a kind on the trait says
  it. shape.rs is beat4-lay-r2's.

### Fixes

- qc8-3: red 996c8566e (test
  `a_restore_that_cannot_see_the_scene_keeps_the_hidden_windows`, FakeCore
  refuses one `scene.query`: panicked at main.rs:532, restore returned Ok),
  fix 7e3b97571 (`present` returns the error; restore keeps the list and
  answers REJECTED; the start keeps the kept windows), 15/15 effects tests.
- qc8-4: ff401a462.
- Landed a83e9e4f2 on dev (merge on 6e26ad643, gate fast tier green in
  1415 s, 13 steps, try 1).

Verdict: qc-r8 FIX 9c3c6408b, fixes landed (a83e9e4f2); one MAJOR for the
PM (qc8-1), MINOR qc8-2, qc8-5, qc8-6 and COSMETIC qc8-7 open, qc7-1 and
qc7-2 still open.
