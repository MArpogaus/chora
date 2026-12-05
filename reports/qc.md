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
