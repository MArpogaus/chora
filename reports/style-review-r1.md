# Style review r1: code style, beauty, maintainability

Code: `claude/autonomous-dev-session-3w-i33pg7` at 56ee05d5. One pass, read-only, no code changed.
Evidence: `cargo clippy --workspace -- -W clippy::pedantic` finished with no warning (the workspace
already sets `pedantic`, `unwrap_used`, `expect_used`, `cognitive_complexity`, `excessive_nesting`
as warnings); `cargo machete`: no unused dependency; `tools/size-ratchet`: 0 files over 1,500
production lines. The code is in good shape; no BLOCK. 209,000 lines of Rust, 3,052 tests, 135 gate
scripts. Of 6,228 production functions, 71 are over 60 lines, 11 over 100, none over 200, and most
of those are data tables.

Counts: BLOCK 0, MAJOR 3, MINOR 11, COSMETIC 1 (15 findings).

## Findings (ranked)

Format: id, severity, area, place, evidence, fix, cost (S/M/L).

- **sr-1 MAJOR duplication** `kit/hud.rs:572`, `construct/config.rs:217`, `mc/config.rs:589`,
  `tiling/theme.rs:202`, `xp/decoration.rs:577`, `xp/taskbar.rs:1320`. The WCAG relative luminance
  and `contrast` exist six times (`grep -rn 'fn luminance' crates plugins services`), with three
  different sRGB thresholds (0.03928, 0.040_45, 0.04045) and four input types. Fix: one
  `luminance` and `contrast` over `[f64; 3]` in `chora-draw`; the others call it; add a
  `tools/copies.toml` row on `powf\(2\.4\)`. S.
- **sr-2 MAJOR idiomatic** `choractl/src/main.rs:3-4`, `services/voice/src/main.rs:5-6`. A
  crate-wide `#![allow(clippy::unwrap_used, clippy::expect_used)]` without a reason, under the
  comment "Some modules still unwrap; they are cleaned in the follow-up package." It switches the
  lint off for 26,900 lines, but only 3 (choractl) and 13 (voice) production sites use it. Fix:
  return the error at the 16 sites and delete both allows (`allow-unwrap-in-tests` already covers
  tests). S.
- **sr-3 MAJOR idiomatic** all crates. `Result<_, String>` appears 304 times in 12 of 13 crates,
  plus 124 `Err(format!(..))` and 191 `.to_string()` error mappings; `thiserror` is a workspace
  dependency used by one crate (`chora-scene`, 3 derives). Eight enums hand-write `Display` and
  `Error` (`notify/bus.rs:172`, `tiling/theme.rs:694`, `voice/llm.rs:33`, `chora/images.rs:105`).
  The public API of `chora-kit` (28 sites) and `chora-draw` (23) returns `String`, so a caller
  cannot match on a cause. Fix: typed `thiserror` enums for the public functions of kit, draw and
  scene first (`settings::File::path`, `load`, `xdg`); leave `String` in leaf binaries. M to L.
- **sr-4 MINOR duplication** `kit/runtime.rs:753`, 80 `runtime::method(` calls in mc
  `exports.rs:11` (183 lines), construct `methods.rs:68`, tiling `methods.rs:21`, voice
  `client.rs:535`. Each RPC method has a serde parameter struct (`tiling/main.rs:107 SetLayout`)
  and a separate hand-written `json!` schema; nothing ties them. `schemars` is already a
  workspace dependency with 115 `JsonSchema` uses for settings. Fix:
  `runtime::method::<P: JsonSchema>(name, description)` derives the schema from the struct.
  M per plugin, L in total.
- **sr-5 MINOR readability** 220 files with an inline `mod tests`, 56,403 test lines in
  production files. `crates/chora/src/ipc.rs` is 4,387 lines (1,151 production),
  `tiling/main.rs` 3,397 (1,363), `mc/main.rs` 3,184, `input.rs` 3,172, `voice/core.rs` 2,642.
  The size ratchet counts production lines, so "0 files over 1,500" hides the file a reader opens.
  Fix: move `mod tests` of the files over 2,000 lines to a sibling `tests.rs`, as `chora-scene`
  does; S each, mechanical.
- **sr-6 MINOR naming** `tests_moved.rs` in 9 modules (7,095 lines with `tests_construct/`),
  e.g. `xp/wm/tests_moved.rs` (1,374 lines, its doc lists dispatch, keys, pointer, panels,
  choices, windows, surfaces and outputs in one file). The name says where the code came from,
  not what it tests ("invent no terms", "no anecdotes"). Fix: split by subject
  (`dispatch_tests.rs`, `keys_tests.rs`, ...) and drop `moved`; `reach_tests.rs` (928 lines)
  likewise. S to M.
- **sr-7 MINOR comments** 582 `//` comments in production code and 330 in tests, against "no
  comments in code"; the hook checks added lines only. Top files: `voice/core.rs` 34 (one is
  `// ponytail: the flags of the state machine; one state enum if they grow.`, line 279),
  `choractl/main.rs` 24, `choractl/mcp.rs` 22, `chora/capture.rs` 19. 25 lines carry a trailing
  `// note`. Fix: move each reason into the doc comment of its item or delete it; do it per
  crate when the file is touched anyway. M.
- **sr-8 MINOR duplication** `kit/xdg.rs:33-42`. `config_home` and `data_home` only forward to
  `chora_scene::paths` (28 callers use `xdg::`, 7 use `paths::`); the module doc repeats
  the one in `paths.rs`. The error text `"no $XDG_CONFIG_HOME or $HOME"` is written three times
  (`kit/settings.rs:181`, `construct/file.rs:77`, `mc/main.rs:486`) and a fourth variant in
  `voice/coder.rs:83`. Fix: delete the two wrappers, move callers to `paths`, and let `paths`
  own one `config_dir() -> Result<PathBuf, PathsError>`. S.
- **sr-9 MINOR consistency** logging. `kit/log` says `eprintln` only before `log::init` (D120),
  and mc, construct, xp use `tracing`; tiling has 17 production `eprintln!`
  (`main.rs:239`, `windows.rs:66`, `theme.rs:569`), assistant 13 (`voice.rs:400`,
  `chat/host.rs:504`), notify 6, each with a hand-typed prefix `"chora-tiling: "`. `RUST_LOG`
  does not filter them. The lint ratchet holds `eprintln 46`. Fix: `tracing::warn!` and
  `error!`, no prefix (the target names the crate); lower the ratchet. M.
- **sr-10 MINOR tests/gates** `tests/*.sh`: 661 fixed `sleep` lines (sleep ratchet 778 with
  Rust), 92 times a bare `sleep 1`; `gate-lib.sh` (283 lines, 35 functions) has no
  `wait_until CMD TIMEOUT`. Fixed sleeps are the slow and flaky part of a 135-gate suite. Fix:
  add `wait_until` to `gate-lib.sh`; convert the gates that sleep before a `ctl query`; lower
  the ratchet each time. M, in steps.
- **sr-11 MINOR tests/gates** 27 gates embed `python3 -I -` heredocs; 12 files repeat the
  four-line `importlib.util.spec_from_file_location("png_pixel", ...)` loader (19 copies)
  because `tests/png-pixel.py` has a hyphen; 113 shell lines are over 200 characters (the
  lambda lines of `gate-tiling-keycaps.sh:25-40`). Fix: rename `png-*.py` to `png_*.py`, import
  through one `sys.path.insert` in a shared `tests/gatepy.py`, and move heredocs over 40 lines to
  files. S.
- **sr-12 MINOR readability** 18 `#[allow(clippy::too_many_lines)]`: the biggest are data
  written as a function: `construct/config.rs:438 help_groups` (190 lines), `kit/words.rs:338 en`
  and `:441 de` (101 and 105), `construct/command.rs:509 help` (104), `voice/config.rs:904
  default` (103). Fix: a `const` table (or a YAML file the docs build also reads) instead of a
  long `fn`; the allow goes away. S to M.
- **sr-13 MINOR consistency** `chora/src/lib.rs:56-109`. The core parses its arguments by hand
  with slice patterns while 8 binaries use `clap` derive, and the test flag
  `--test-injected-press-is-real` (line 56) lives in production code. Fix: `clap` derive with
  `trailing_var_arg` for the program after `--`, and the test flag behind `cfg(test)` or an
  environment variable of the test. S to M.
- **sr-14 MINOR idiomatic** 76 numeric-cast allows (`cast_possible_truncation` 43,
  `cast_precision_loss` 33, plus sign and wrap): each one a `#[allow(.., reason = ..)]` with
  the same reason text. Fix: three small helpers in `chora-draw` (`px(f64) -> i32`,
  `ratio(usize) -> f64`, `unit(u32) -> f64`) that carry the allow once; callers lose theirs.
  Lint ratchet `allow 361` falls by about a fifth. M.
- **sr-15 COSMETIC** 36 `#[cfg(test)] fn` and 23 `#[cfg(test)] pub` items sit in production
  files (`tiling/theme.rs:202` `luminance`, `contrast`). Fix: move them to the `tests` module or
  `testing.rs`. S.

Not a finding: 0 `TODO`, 0 `todo!`, 0 `#[ignore]`; clone density is low (46 in the largest file);
`FakeCore` is used by every plugin (D96); config handling (`settings::File`, `deny_unknown_fields`
on 161 structs) and the plugin CLI (`clap`) are consistent across the plugins.

## Top 5 refactors by value per cost

1. **sr-2**: delete the two crate-wide `unwrap`/`expect` allows and fix 16 sites. S, and it
   removes the one admitted debt that disables a lint over 27 kLOC.
2. **sr-1**: one `contrast` in `chora-draw`, six copies gone, one threshold. S.
3. **sr-8**: delete the `kit::xdg` forwarders, one error text for the config directory. S.
4. **sr-5 and sr-6**: move the inline tests of the five biggest files to `tests.rs` and rename
   the `tests_moved` files by subject. S each, mechanical, the largest gain in how big the files
   look.
5. **sr-3 (kit, draw, scene only)**: typed errors for the public API of the library crates. M;
   leaves the 250 leaf `String` errors for later.

Beyond the top 5, by value: sr-4 (schemas from the parameter structs) is the largest and the
only one that removes a class of drift; sr-10 (`wait_until`) pays back in gate time.
