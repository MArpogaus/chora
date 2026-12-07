# style-guide lane report (12-07)

## style-guide

Branch `claude/style-guide`, 3 commits on dc683431 (e8ebf2fd7, 04d4f40e3, 865925c3e). Product code unchanged.

- Guide: `docs/style-rust.md` (204 lines, in the mkdocs nav under Design): lints, module layout, naming, errors,
  docs, tests, unsafe, logging, dependencies, size limits, duplication; each rule names its guard or "review".
  CONTRIBUTING.md "Lints" and "Size and cut checks" point to it and state the new production-line rule.
- Shared parser `tools/rust_source.py`: production lines are the lines outside the items under `#[cfg(test)]`
  (anywhere in a file, rustfmt layout); test files are `tests`, `testing`, `test_*`, `tests_*`, `*_tests` (name or
  directory) and the files of a `#[cfg(test)] mod name;` (render/{blur,budget,..}.rs, backend/headless/guard.rs,
  mc audit/minor, voice fake, choractl docs). Fixes A10 (10 `tests_*.rs` counted as production).
- Guards, all green on head at the measured baseline, each red on planted violations in its self-test:

| Guard | Baseline | Self-test (planted) | Runs in |
|---|---|---|---|
| a. `[workspace.lints]` +19 clippy, +7 rustc lints at 0 sites | 0 | clippy `-D warnings` itself | pre-commit, gate `clippy` |
| a. `tools/clippy-ratchet` + `.list` (12 lints with debt; members inherit) | allow_attributes_without_reason 4, cfg_not_test 1, fn_to_numeric_cast_any 1, get_unwrap 4, iter_over_hash_type 16, mem_forget 1, mod_module_files 2, panic_in_result_fn 1, rc_buffer 1, undocumented_unsafe_blocks 10, unnecessary_safety_comment 1, unwrap_in_result 24 | `tests/clippy-ratchet-selftest.sh`: fixture crate, planted `get(1).unwrap()`, member without `[lints]` | ci-check (16 s) |
| b. `tools/size-ratchet` (production lines only) | 0 files over 1,500 | `tests/size-ratchet-selftest.sh` +3 cases: tests_*.rs, testing/, mid-file cfg(test) item, lines after a test module | pre-commit, ratchets, ci-check |
| c. `tools/style-ratchet` test-mods (inline `#[cfg(test)] mod` over 150) | 106 | `tests/style-ratchet-selftest.sh`: 151-line module | pre-commit, ratchets, ci-check |
| d. style-ratchet dup-windows (8 normalized prod lines in 2+ files) | 55 | same: planted copy in a second file | same |
| e. style-ratchet missing-docs (pub items of chora-scene, chora-kit, chora) | 104 | same: bare `pub fn`, `pub` field, `pub mod` without `//!` | same |

- Wiring: `tests/merge-gate.sh` ci-check (both tools and self-tests) and ratchets (style-ratchet);
  `.pre-commit-config.yaml` hooks style-ratchet and size-ratchet (on .rs and the tools); `tests/ratchet-raise.sh`
  covers the two new lists; `tests/cells-all.txt` regenerated. No existing check weakened.
- Mutation check: removing `tests_` from the test-name rule, the directory rule or the cfg(test) item cut turns
  style-ratchet-selftest red; the old size-ratchet fails the new size cases.
- Runs: `tests/merge-gate.sh --only ci-check` PASS (132 s); `--only ratchets,selftests` PASS;
  `tests/merge-gate-selftest.sh` PASS (after the cells-all.txt update); `cargo clippy --workspace --all-targets
  --locked -- -D warnings` green with the new lints; pre-commit hooks green on every commit.
- Notes: ruff is scoped to services/voice in this repo, so tools/ is not ruff-checked (new tools ruff-formatted).
  Duplicate windows from arch-scene sec 3 in the four state.rs are test code and not in d (production only);
  test duplication stays "review" in the guide.

## worklist

For the sonnet refactor lane. Mechanical only, no behaviour change in any item. Per crate: one commit, then
`cargo fmt`, `cargo clippy -p CRATE --all-targets --locked -- -D warnings`, `cargo test -p CRATE --locked`,
`tools/style-ratchet --update` (counts only fall), and the crate's gate cells.

### 1. Test bodies to sibling files (test-mods 106 to 0)

Recipe: replace `#[cfg(test)]\nmod NAME {` .. its closing `}` with `#[cfg(test)]\nmod NAME;`; move the body,
dedented by 4 spaces, to TARGET (`FILE_STEM/NAME.rs`; `src/NAME.rs` for lib.rs or main.rs). `use super::*;`
keeps working. No target file exists today. Line numbers are those of dc683431 (the `mod` line).


**crates/chora-scene** (4 modules, 1006 lines)

| File:line | Module | Lines | Target |
|---|---|---|---|
| crates/chora-scene/src/animation.rs:201 | tests | 170 | crates/chora-scene/src/animation/tests.rs |
| crates/chora-scene/src/ipc.rs:1349 | tests | 238 | crates/chora-scene/src/ipc/tests.rs |
| crates/chora-scene/src/paths.rs:242 | tests | 413 | crates/chora-scene/src/paths/tests.rs |
| crates/chora-scene/src/transform.rs:353 | tests | 185 | crates/chora-scene/src/transform/tests.rs |

**crates/chora-kit** (14 modules, 5378 lines)

| File:line | Module | Lines | Target |
|---|---|---|---|
| crates/chora-kit/src/ask.rs:329 | tests | 264 | crates/chora-kit/src/ask/tests.rs |
| crates/chora-kit/src/chat.rs:615 | tests | 393 | crates/chora-kit/src/chat/tests.rs |
| crates/chora-kit/src/effects.rs:383 | tests | 165 | crates/chora-kit/src/effects/tests.rs |
| crates/chora-kit/src/give.rs:367 | tests | 229 | crates/chora-kit/src/give/tests.rs |
| crates/chora-kit/src/helper.rs:256 | tests | 281 | crates/chora-kit/src/helper/tests.rs |
| crates/chora-kit/src/hud.rs:1207 | tests | 634 | crates/chora-kit/src/hud/tests.rs |
| crates/chora-kit/src/icons.rs:282 | tests | 296 | crates/chora-kit/src/icons/tests.rs |
| crates/chora-kit/src/launch.rs:860 | tests | 633 | crates/chora-kit/src/launch/tests.rs |
| crates/chora-kit/src/launcher.rs:496 | tests | 350 | crates/chora-kit/src/launcher/tests.rs |
| crates/chora-kit/src/runtime.rs:852 | tests | 761 | crates/chora-kit/src/runtime/tests.rs |
| crates/chora-kit/src/settings.rs:485 | tests | 356 | crates/chora-kit/src/settings/tests.rs |
| crates/chora-kit/src/swallow.rs:371 | tests | 404 | crates/chora-kit/src/swallow/tests.rs |
| crates/chora-kit/src/wobbly.rs:470 | tests | 457 | crates/chora-kit/src/wobbly/tests.rs |
| crates/chora-kit/src/words.rs:633 | tests | 155 | crates/chora-kit/src/words/tests.rs |

Care in crates/chora-kit/src/runtime.rs: `include_str!` paths at l.1259-1279 gain one `../`; `include_str!("runtime.rs")` becomes `"../runtime.rs"`.

**crates/chora-draw** (2 modules, 721 lines)

| File:line | Module | Lines | Target |
|---|---|---|---|
| crates/chora-draw/src/text.rs:609 | tests | 271 | crates/chora-draw/src/text/tests.rs |
| crates/chora-draw/src/theme.rs:1216 | tests | 450 | crates/chora-draw/src/theme/tests.rs |

**crates/chora** (16 modules, 11289 lines)

| File:line | Module | Lines | Target |
|---|---|---|---|
| crates/chora/src/capture.rs:409 | tests | 461 | crates/chora/src/capture/tests.rs |
| crates/chora/src/devices.rs:255 | tests | 209 | crates/chora/src/devices/tests.rs |
| crates/chora/src/images.rs:748 | tests | 237 | crates/chora/src/images/tests.rs |
| crates/chora/src/inject.rs:595 | tests | 809 | crates/chora/src/inject/tests.rs |
| crates/chora/src/input.rs:1283 | tests | 1974 | crates/chora/src/input/tests.rs |
| crates/chora/src/ipc.rs:1166 | tests | 3233 | crates/chora/src/ipc/tests.rs |
| crates/chora/src/ipc/boxes.rs:142 | tests | 238 | crates/chora/src/ipc/boxes/tests.rs |
| crates/chora/src/ipc/emit.rs:145 | tests | 227 | crates/chora/src/ipc/emit/tests.rs |
| crates/chora/src/methods.rs:340 | tests | 312 | crates/chora/src/methods/tests.rs |
| crates/chora/src/offscreen.rs:711 | tests | 847 | crates/chora/src/offscreen/tests.rs |
| crates/chora/src/record.rs:238 | tests | 224 | crates/chora/src/record/tests.rs |
| crates/chora/src/safety.rs:534 | tests | 605 | crates/chora/src/safety/tests.rs |
| crates/chora/src/state.rs:1334 | tests | 777 | crates/chora/src/state/tests.rs |
| crates/chora/src/text.rs:684 | tests | 305 | crates/chora/src/text/tests.rs |
| crates/chora/src/transaction.rs:547 | tests | 529 | crates/chora/src/transaction/tests.rs |
| crates/chora/src/words.rs:420 | tests | 302 | crates/chora/src/words/tests.rs |

Care in crates/chora/src/offscreen.rs: the inner `mod forward; mod lifetime;` keep their files under offscreen/tests/.

**crates/choractl** (4 modules, 792 lines)

| File:line | Module | Lines | Target |
|---|---|---|---|
| crates/choractl/src/look.rs:167 | tests | 179 | crates/choractl/src/look/tests.rs |
| crates/choractl/src/main.rs:1241 | tests | 213 | crates/choractl/src/tests.rs |
| crates/choractl/src/mcp.rs:970 | tests | 218 | crates/choractl/src/mcp/tests.rs |
| crates/choractl/src/view.rs:520 | tests | 182 | crates/choractl/src/view/tests.rs |

Care in crates/choractl/src/mcp.rs: `include_str!("../../../docs/api.md")` at l.1163 gains one `../`.

**plugins/chora-notify** (2 modules, 498 lines)

| File:line | Module | Lines | Target |
|---|---|---|---|
| plugins/chora-notify/src/card.rs:593 | tests | 228 | plugins/chora-notify/src/card/tests.rs |
| plugins/chora-notify/src/main.rs:541 | tests | 270 | plugins/chora-notify/src/tests.rs |

**plugins/chora-assistant** (9 modules, 5402 lines)

| File:line | Module | Lines | Target |
|---|---|---|---|
| plugins/chora-assistant/src/assistant.rs:1287 | tests | 685 | plugins/chora-assistant/src/assistant/tests.rs |
| plugins/chora-assistant/src/card.rs:1049 | tests | 592 | plugins/chora-assistant/src/card/tests.rs |
| plugins/chora-assistant/src/chat.rs:1091 | tests | 1349 | plugins/chora-assistant/src/chat/tests.rs |
| plugins/chora-assistant/src/chat/glass.rs:568 | tests | 189 | plugins/chora-assistant/src/chat/glass/tests.rs |
| plugins/chora-assistant/src/chat/view.rs:1208 | tests | 746 | plugins/chora-assistant/src/chat/view/tests.rs |
| plugins/chora-assistant/src/check.rs:288 | tests | 161 | plugins/chora-assistant/src/check/tests.rs |
| plugins/chora-assistant/src/config.rs:564 | tests | 342 | plugins/chora-assistant/src/config/tests.rs |
| plugins/chora-assistant/src/context.rs:580 | tests | 568 | plugins/chora-assistant/src/context/tests.rs |
| plugins/chora-assistant/src/main.rs:758 | tests | 770 | plugins/chora-assistant/src/tests.rs |

**plugins/chora-construct** (10 modules, 3632 lines)

| File:line | Module | Lines | Target |
|---|---|---|---|
| plugins/chora-construct/src/command.rs:955 | tests | 385 | plugins/chora-construct/src/command/tests.rs |
| plugins/chora-construct/src/config.rs:671 | tests | 477 | plugins/chora-construct/src/config/tests.rs |
| plugins/chora-construct/src/cube.rs:1211 | tests | 703 | plugins/chora-construct/src/cube/tests.rs |
| plugins/chora-construct/src/cube/shape.rs:279 | tests | 184 | plugins/chora-construct/src/cube/shape/tests.rs |
| plugins/chora-construct/src/faces.rs:294 | tests | 181 | plugins/chora-construct/src/faces/tests.rs |
| plugins/chora-construct/src/hints.rs:699 | tests | 322 | plugins/chora-construct/src/hints/tests.rs |
| plugins/chora-construct/src/hud.rs:724 | tests | 176 | plugins/chora-construct/src/hud/tests.rs |
| plugins/chora-construct/src/lifecycle.rs:186 | tests | 545 | plugins/chora-construct/src/lifecycle/tests.rs |
| plugins/chora-construct/src/space.rs:565 | tests | 364 | plugins/chora-construct/src/space/tests.rs |
| plugins/chora-construct/src/state.rs:113 | tests | 295 | plugins/chora-construct/src/state/tests.rs |

Care in plugins/chora-construct/src/hud.rs: `include_str!("../fog.frag")` and kin at l.797-799 gain one `../`.

**plugins/chora-mc** (8 modules, 4025 lines)

| File:line | Module | Lines | Target |
|---|---|---|---|
| plugins/chora-mc/src/agent.rs:676 | tests | 179 | plugins/chora-mc/src/agent/tests.rs |
| plugins/chora-mc/src/config.rs:583 | tests | 350 | plugins/chora-mc/src/config/tests.rs |
| plugins/chora-mc/src/main.rs:1172 | tests | 2037 | plugins/chora-mc/src/tests.rs |
| plugins/chora-mc/src/manage.rs:426 | tests | 249 | plugins/chora-mc/src/manage/tests.rs |
| plugins/chora-mc/src/region.rs:1348 | tests | 403 | plugins/chora-mc/src/region/tests.rs |
| plugins/chora-mc/src/rooms.rs:180 | tests | 337 | plugins/chora-mc/src/rooms/tests.rs |
| plugins/chora-mc/src/state.rs:72 | tests | 158 | plugins/chora-mc/src/state/tests.rs |
| plugins/chora-mc/src/windows.rs:376 | tests | 312 | plugins/chora-mc/src/windows/tests.rs |

**plugins/chora-tiling** (7 modules, 3998 lines)

| File:line | Module | Lines | Target |
|---|---|---|---|
| plugins/chora-tiling/src/config.rs:442 | tests | 287 | plugins/chora-tiling/src/config/tests.rs |
| plugins/chora-tiling/src/keys.rs:880 | tests | 583 | plugins/chora-tiling/src/keys/tests.rs |
| plugins/chora-tiling/src/lifecycle.rs:92 | tests | 154 | plugins/chora-tiling/src/lifecycle/tests.rs |
| plugins/chora-tiling/src/main.rs:1459 | tests | 1669 | plugins/chora-tiling/src/tests.rs |
| plugins/chora-tiling/src/main.rs:3135 | panel | 358 | plugins/chora-tiling/src/panel.rs |
| plugins/chora-tiling/src/theme.rs:811 | tests | 411 | plugins/chora-tiling/src/theme/tests.rs |
| plugins/chora-tiling/src/wm.rs:1286 | tests | 536 | plugins/chora-tiling/src/wm/tests.rs |

Care in plugins/chora-tiling/src/main.rs: two modules: `tests` and `panel`.

**plugins/chora-xp** (16 modules, 5167 lines)

| File:line | Module | Lines | Target |
|---|---|---|---|
| plugins/chora-xp/src/config.rs:299 | tests | 277 | plugins/chora-xp/src/config/tests.rs |
| plugins/chora-xp/src/context.rs:1161 | tests | 362 | plugins/chora-xp/src/context/tests.rs |
| plugins/chora-xp/src/control.rs:288 | tests | 168 | plugins/chora-xp/src/control/tests.rs |
| plugins/chora-xp/src/decoration.rs:480 | tests | 154 | plugins/chora-xp/src/decoration/tests.rs |
| plugins/chora-xp/src/desktop_icons.rs:976 | tests | 224 | plugins/chora-xp/src/desktop_icons/tests.rs |
| plugins/chora-xp/src/dialog.rs:1180 | tests | 187 | plugins/chora-xp/src/dialog/tests.rs |
| plugins/chora-xp/src/help.rs:587 | tests | 252 | plugins/chora-xp/src/help/tests.rs |
| plugins/chora-xp/src/sheets.rs:27 | tests | 169 | plugins/chora-xp/src/sheets/tests.rs |
| plugins/chora-xp/src/startmenu.rs:1314 | tests | 535 | plugins/chora-xp/src/startmenu/tests.rs |
| plugins/chora-xp/src/taskbar.rs:883 | tests | 522 | plugins/chora-xp/src/taskbar/tests.rs |
| plugins/chora-xp/src/window.rs:470 | tests | 171 | plugins/chora-xp/src/window/tests.rs |
| plugins/chora-xp/src/wm.rs:917 | tests | 684 | plugins/chora-xp/src/wm/tests.rs |
| plugins/chora-xp/src/wm/hosted.rs:360 | tests | 502 | plugins/chora-xp/src/wm/hosted/tests.rs |
| plugins/chora-xp/src/wm/lifecycle.rs:197 | tests | 345 | plugins/chora-xp/src/wm/lifecycle/tests.rs |
| plugins/chora-xp/src/wm/startup.rs:426 | tests | 246 | plugins/chora-xp/src/wm/startup/tests.rs |
| plugins/chora-xp/src/wm/state.rs:161 | tests | 369 | plugins/chora-xp/src/wm/state/tests.rs |

**services/voice** (14 modules, 6848 lines)

| File:line | Module | Lines | Target |
|---|---|---|---|
| services/voice/chat/src/draw.rs:627 | tests | 228 | services/voice/chat/src/draw/tests.rs |
| services/voice/chat/src/session.rs:298 | tests | 160 | services/voice/chat/src/session/tests.rs |
| services/voice/src/agents.rs:1199 | tests | 819 | services/voice/src/agents/tests.rs |
| services/voice/src/chat.rs:1063 | tests | 1335 | services/voice/src/chat/tests.rs |
| services/voice/src/chat/gate.rs:382 | tests | 212 | services/voice/src/chat/gate/tests.rs |
| services/voice/src/client.rs:914 | tests | 549 | services/voice/src/client/tests.rs |
| services/voice/src/coder.rs:543 | tests | 204 | services/voice/src/coder/tests.rs |
| services/voice/src/config.rs:1191 | tests | 390 | services/voice/src/config/tests.rs |
| services/voice/src/core.rs:1138 | tests | 1503 | services/voice/src/core/tests.rs |
| services/voice/src/gate.rs:316 | tests | 173 | services/voice/src/gate/tests.rs |
| services/voice/src/main.rs:744 | tests | 243 | services/voice/src/tests.rs |
| services/voice/src/speech.rs:494 | tests | 253 | services/voice/src/speech/tests.rs |
| services/voice/src/tools.rs:717 | tests | 585 | services/voice/src/tools/tests.rs |
| services/voice/src/words.rs:218 | tests | 194 | services/voice/src/words/tests.rs |

Total: 106 modules, 48756 lines. Order: the libraries first (their tests are the shortest to rerun), the
core, then the plugins and the service. ipc.rs (3,233), mc main.rs (2,037), input.rs (1,974) and tiling main.rs
(1,669) give test files over 1,500 lines: move them whole first; the topic split (arch-scene sec 3) is a later
lane, not this one.

### 2. Duplicate production windows (dup-windows 55 to 0)

Exact places: `tools/style-ratchet --show dup-windows`. Extract the shared lines into one function at the home
below and call it from both places. Within one crate first, then the moves to a shared crate.

| # | Places (dc683431) | Windows | What | Home |
|---|---|---|---|---|
| 1 | crates/chora/src/backdrop.rs:386-465 = crates/chora/src/mesh.rs:1051-1089 | 24 | `Element` impl: `geometry`, `damage_since`, kin | one helper in crates/chora/src/mesh.rs, called by backdrop.rs |
| 2 | plugins/chora-assistant/src/card.rs:653 `image` = plugins/chora-assistant/src/chat/view.rs:272 `image` | 6 | the same `PropsUpdate` of an image | keep `chat::view::image` (pub); card.rs calls it |
| 3 | plugins/chora-xp/src/wm/panels.rs:129 `open_help` = plugins/chora-xp/src/wm/windows.rs:583 `focus_display`, :639 `focus_help` | 5 | raise a panel and focus its dialog | one `fn` in wm/panels.rs |
| 4 | crates/chora/src/log.rs:27 `subscriber` = services/voice/src/log.rs:34 `subscriber` | 6 | the tracing subscriber with a log file | `chora_scene::logs` (both depend on it; it has tracing-subscriber) |
| 5 | crates/chora-kit/src/effects.rs:367 `unmesh` = plugins/chora-xp/src/window.rs:228 `unmesh` | 2 | `Command::Update` that clears a mesh | make `chora_kit::effects::unmesh` pub; xp calls it |
| 6 | plugins/chora-assistant/src/main.rs:258-347 = plugins/chora-notify/src/main.rs:125-190 | 4 | `impl Plugin`: `runtime` and pointer filtering of `event` | a helper in `chora_kit::runtime` beside `hears_pointer` |
| 7 | plugins/chora-construct/src/config.rs:265 = plugins/chora-mc/src/config.rs:349 | 2 | `enum VoiceHud` and its reader (D93) | `chora_kit::settings` |
| 8 | plugins/chora-mc/src/manage.rs:180 `hand_kept` = plugins/chora-tiling/src/drag.rs:32 `hand_kept` | 4 | the `window.give` receiver (arch-scene sec 3) | `chora_kit::wm::give` |
| 9 | plugins/chora-construct/src/main.rs:186 `Args` = plugins/chora-mc/src/main.rs:112 `Args` | 2 | clap `Args` of a look | keep: the doc text differs per look and chora-kit has no clap; drop only if 1-8 leave the count at 2, and say so in the commit |

After each row: `tools/style-ratchet --update`. Row 9 stays unless the owner decides otherwise; then the
baseline ends at 2.

### 2b. Added by the PM at train t184 (12-07 09:20)

| # | Places | What | Home |
|---|---|---|---|
| 10 | plugins/chora-construct/src/cube/shape.rs:83 `share` = crates/chora-kit/src/geometry.rs:495 | the eased tween of dj1-16 (f24f6d97) copies the kit turn | the kit type with `slide`; shape.rs uses it |
| 11 | test-mods +5: chora-kit geometry.rs, chora-effects burn.rs, chora-tiling dress.rs and main.rs, chora-xp apps.rs | grew past 150 in demo-fix2 | sibling files, recipe of sec 1 |

### 3. Not in this worklist

The 104 undocumented `pub` items (`tools/style-ratchet --show missing-docs`) need words, not moves: a docs lane.
The clippy-ratchet debt (66 sites in 12 lints) needs code changes: a later lane per lint.
