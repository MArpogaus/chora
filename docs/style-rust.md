# Rust style guide

The rules for the Rust code of chora: minimal, flawless, flexible; keep it
simple, and do what a reader expects. Each rule names its guard. "Review"
means no tool checks the rule: the review loop does.

A guard runs in one or more places:

| Guard | What it checks | Runs in |
|---|---|---|
| `cargo fmt` | layout | pre-commit, CI |
| `cargo clippy -- -D warnings` | the lints of `[workspace.lints]` and the limits of `clippy.toml` | pre-commit, merge gate `clippy`, CI |
| `tools/clippy-ratchet` | every member inherits the workspace lints; a lint with debt gains no site | merge gate `ci-check`, CI |
| `tools/style-ratchet` | `test-mods`, `dup-windows`, `missing-docs` | pre-commit, merge gate `ratchets` and `ci-check` |
| `tools/size-ratchet` | production lines of a file | pre-commit, merge gate `ratchets` and `ci-check` |
| `tools/lint-ratchet` | `#[allow]` count, `#[allow]` without a reason, `eprintln!` | merge gate `ratchets` and `ci-check` |
| `tools/cut-check` | plugin dependencies, named copies (`tools/copies.toml`) | merge gate `ci-check`, CI |
| `tests/no-inline-comments.py` | comments on added lines | pre-commit |
| `cargo doc`, `cargo deny check` | doc links; licenses and advisories | CI |

## Ratchets

A ratchet holds a count of debt in a list file under `tools/`. The count
may only fall. A change that removes debt runs the tool with `--update` to
lower the list in the same commit. A commit that raises a count needs a
line `ratchet-raise: <reason>` in its message (guard: `ratchet-raise`
commit-msg hook). The production lines of a file are its lines outside the
items under `#[cfg(test)]`. Test files (`tests.rs`, `tests_*.rs`,
`testing.rs`, a `tests/` directory, the files of a `#[cfg(test)] mod
name;`) have none (`tools/rust_source.py`).

## Lints

- `[workspace.lints]` in `Cargo.toml` sets the lints. Every member has
  `[lints] workspace = true` and no lint table of its own. Guard:
  `tools/clippy-ratchet`.
- A lint in `[workspace.lints]` has no debt: clippy refuses any site.
  Guard: `cargo clippy -- -D warnings`.
- A lint with debt is in `tools/clippy-ratchet.list` with its count of
  sites. At 0 it moves to `[workspace.lints]`. Guard:
  `tools/clippy-ratchet`.
- Allow a lint only where the code cannot fail or must do the odd thing.
  Put the `#[allow]` on the smallest item and give a `reason`. Guards:
  `tools/lint-ratchet` (outer attributes), `clippy::allow_attributes_without_reason`
  in `tools/clippy-ratchet` (all attributes).
- Never raise a limit of `clippy.toml`. Split the function. Guard:
  `tests/clippy-config-sync.sh` keeps `plugins/clippy.toml` equal; review.

## Module layout

- A crate holds one concern: `chora-scene` the model and IPC types without
  Smithay, `chora-kit` the plugin runtime, `chora-draw` the drawing blocks,
  `chora` the core. A new crate needs a second consumer. Guard: review.
- A mechanism that two looks need lives in a shared crate
  (CONTRIBUTING.md "Where shared code lives"). Guards: `tools/cut-check`,
  `dup-windows`.
- A module with children is `name.rs` beside a `name/` directory, never
  `name/mod.rs`. Guard: `clippy::mod_module_files` in
  `tools/clippy-ratchet`.
- One topic per file. Split a file by topic before it reaches the size
  limit, not by line count. Guard: `tools/size-ratchet`; review.
- Order in a file: `//!` docs, `use`, constants, types, `impl` blocks,
  free functions, `#[cfg(test)] mod tests;` last. Guard: review.
- Give an item the smallest visibility that works: private, then
  `pub(crate)`, then `pub`. Guard: review.
- Import with `use` at the top of the file. No glob imports outside
  `use super::*` in tests. Guard: `clippy::wildcard_imports` (pedantic).

## Naming

- Use the most obvious name that matches the code. One word for one
  thing, as in `docs/glossary.md`, the same in code, IPC, config and docs.
  Guard: review.
- Follow the Rust API guidelines: `as_` is free, `to_` costs, `into_`
  consumes; `new` builds, `with_` sets one field; a getter has no `get_`.
  Guard: review.
- A test name is a sentence of the behaviour, without a `test_` prefix:
  `a_window_in_a_context_takes_input_through_the_ray`. Guard:
  `clippy::redundant_test_prefix`.
- No abbreviations beyond the common ones (`id`, `ipc`, `wm`, `hud`).
  Guard: review.

## Errors

- A function that can fail returns `Result`. A library error is an enum
  with `thiserror`; a variant names what failed, not where. Guard: review.
- Pass an error up with `?`. Where the event loop must go on, log the
  error and continue. A client's bad input never stops the core. Guard:
  review.
- No `unwrap` or `expect` outside tests. Guards: `clippy::unwrap_used`,
  `clippy::expect_used`.
- No panic in a function that returns `Result`. Guards:
  `clippy::unwrap_in_result`, `clippy::panic_in_result_fn` and
  `clippy::get_unwrap` in `tools/clippy-ratchet`.
- No `todo!`, `unimplemented!` or `dbg!`. Guard: workspace lints.

## Documentation

- Every `pub` item has a `///` doc. Its first line says what the item is or
  does, in one sentence. Guards: `missing_docs` (exported items of a
  library), `missing-docs` of `tools/style-ratchet` (every `pub` item of
  `chora-scene`, `chora-kit` and `chora`, also in a binary).
- Every file starts with a `//!` doc of its module. Guard: `missing-docs`
  for a `pub mod`; review for the others.
- A function that returns `Result` or can panic says when in `# Errors` or
  `# Panics`. Guard: `clippy::missing_errors_doc`,
  `clippy::missing_panics_doc` (pedantic).
- No comments in code. The reason for odd code goes into the doc, the
  docs or the commit message. Allowed: `// SAFETY:` and
  `// injected: <reason>`. Guard: `tests/no-inline-comments.py`.
- Link items with intra-doc links. Guard: `rustdoc::broken_intra_doc_links`
  (`deny`, `cargo doc` in CI).
- Write in Simplified Technical English (CONTRIBUTING.md
  "Documentation"). Guard: `vale` for `docs/`; review for code docs.

## Tests

- Unit tests stay in their module: `#[cfg(test)] mod tests;` at the end
  of `name.rs`. A test module of up to 150 lines may stay inline. Over
  150 lines its body lives in the sibling file `name/tests.rs`
  (`src/tests.rs` for `lib.rs` or `main.rs`). Guard: `test-mods` of
  `tools/style-ratchet`.
- A test file over 1,500 lines splits by topic into `name/tests/TOPIC.rs`,
  as `crates/chora/src/ipc/clients/tests.rs` does. Guard: review.
- Integration tests live in `crates/CRATE/tests/` and use the public API
  only. Guard: review.
- Shared test helpers live in one place per crate: `testing.rs`
  (`crate::testing` of the core; `chora_kit::testing` with `FakeCore` and
  `chora_scene::testing` behind the `testing` feature). Extend it; never
  copy a helper into a test module. Guard: review.
- A test proves one behaviour and fails with a message that says which.
  `unwrap` and `expect` are fine in tests (`clippy.toml`). Guard: review.
- A test is deterministic: it moves the time of the test core, never
  sleeps, and never iterates a `HashMap` into an assertion. Guards:
  `clippy::iter_over_hash_type` in `tools/clippy-ratchet`; review.
- A `fix` or `feat` commit carries its test, red before the fix. Guard:
  `red-first` commit-msg hook and merge gate step.

## Unsafe

- `unsafe_code` is `deny`. Only the modules that call a C library allow it,
  at module level, with a reason (`crates/chora/src/gl.rs`, `shm.rs`).
  A new one needs a decision record. Guards: `unsafe_code`; review.
- Each `unsafe` block has a `// SAFETY:` comment that says why each
  condition holds. Guards: `clippy::undocumented_unsafe_blocks` and
  `clippy::unnecessary_safety_comment` in `tools/clippy-ratchet`.
- An `unsafe fn` has a `# Safety` doc. Guards: `clippy::missing_safety_doc`,
  `clippy::unnecessary_safety_doc`.
- No `mem::forget`. Guard: `clippy::mem_forget` in `tools/clippy-ratchet`.

## Logging

- Log with `tracing`. No `println!` or `eprintln!` after the log starts.
  Guards: `clippy::print_stdout`, `clippy::print_stderr`; the `eprintln`
  count of `tools/lint-ratchet`.
- Levels: `error` for a failure the person sees, `warn` for bad input the
  program gets past, `info` for a change of state, once; `debug` per event;
  `trace` per frame. Guard: review.
- Never log what the person said or typed above `debug`. Guard: review.
- A binary sets up its log in one `log.rs`; the shared parts live in
  `chora_scene::logs`. Guard: `dup-windows`.

## Dependencies

- Prefer the standard library. Then a crate already in
  `[workspace.dependencies]`. Then a common, maintained crate, after a line
  in `docs/dependencies.md`. Guard: review.
- A member takes each dependency with `workspace = true`; the version
  lives in the root `Cargo.toml`. Guard: review.
- A plugin or service depends on no other plugin and on no workspace crate
  beyond `chora-kit`, `chora-scene` and `chora-draw`. Guard:
  `tools/cut-check`.
- Add with `cargo add` and commit `Cargo.lock` with it; build with
  `--locked`. Never `cargo update` a dependency you did not add. Guard:
  `--locked` in the merge gate and CI.
- Licenses and advisories pass `deny.toml`. Guard: `cargo deny check`.

## Size limits

| Unit | Limit | Guard |
|---|---|---|
| production lines of a file | 1,500 | `tools/size-ratchet` |
| lines of a function | 60 | `clippy::too_many_lines` |
| cognitive complexity | 10 | `clippy::cognitive_complexity` |
| nesting depth | 5 | `clippy::excessive_nesting` |
| arguments | 5 | `clippy::too_many_arguments` |
| inline test module | 150 | `test-mods` of `tools/style-ratchet` |

A file over 1,000 production lines is a candidate to split by topic.
Guard: review.

## Duplication

- One code path for the same thing. Guard: review.
- No window of 8 production lines in two files. The tool compares lines
  without indentation, blank lines and comments; a window counts when 5 of
  its lines have more than 12 characters. Guard: `dup-windows` of
  `tools/style-ratchet`.
- A mechanism moved to a shared crate leaves no copy behind. Guard: a row
  in `tools/copies.toml` (`tools/cut-check`).
- Near copies (the same function with other names) and copies inside one
  file. Guard: review.
- Duplicate test code moves to the `testing` module of the crate. Guard:
  review.
