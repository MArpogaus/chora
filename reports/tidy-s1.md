# tidy-s1 (rolling tidy/QC lane)

## r1

Brief: briefs/tidy-s1-r1.md. Lane claude/tidy-s1-r1 (cloud, sonnet high).

- Base: 043384c6 (train 173 content; the session branch was already merged, "Already up to date").
- Head: 0f22d147 (claude/tidy-s1-r1, pushed).
- Commits: d9ec70fb red (copies row + choractl test), 511c1a3e sr-2, 0f22d147 sr-1.
- Diffstat (043384c6..0f22d147): 16 files changed, 184 insertions, 133 deletions
  (new: crates/chora-kit/src/wcag.rs, 83 lines with 4 tests).

### sr-2 (unwrap/expect allows)
- Both crate-wide `#![allow(clippy::unwrap_used, clippy::expect_used)]` are gone
  (`grep -rn 'allow(clippy::unwrap_used' choractl services/voice` finds only the two test
  files' `allow(.., reason = "a test ...")`, which `tests/*.rs` need and keep).
- Sites before: clippy with the allows removed named 14 production sites (5 choractl, 9 voice),
  not the 16 of sr-2 (the finding counted 3 and 13; I did not find the two missing sites,
  clippy with the allows removed is the authority). After: 0.
- Fixes (no behaviour change except error instead of panic):
  - choractl: `print`, `print_line`, `json_text` format the `Value` (`{value:#}` / `to_string`),
    which cannot fail; `object()` gives an empty schema for a non-object; `Core::connected`
    returns `ClientError::Closed` instead of `expect`.
  - voice: the two `Mutex::lock` take the poisoned guard (`PoisonError::into_inner`);
    a missing stdin or stdout pipe and an `answered` without a question are `Err(String)`;
    the free worktree number returns the "no free worktree number" text; `grab` and
    `confirm_keys` parse the key through `binding()`, an `INVALID_PARAMS` error answer.
  - client.rs: only `grab` and `confirm_keys` touched; the ANSWER path and the "agent"
    method are not.
- Red first: `a_schema_that_is_no_object_gives_no_fields_and_no_panic` panics at the base
  (mcp.rs:412) and the copies row "a crate-wide unwrap/expect allow in choractl or voice"
  fails (`2 left, the row allows 0`); green after 511c1a3e. A voice test could not be in
  the red commit (the pre-commit clippy hook refuses a test of a function that does not
  exist yet); `a_bad_key_is_an_error_answer_and_no_panic` is in the fix commit.

### sr-1 (WCAG luminance)
- One `luminance` and `contrast` over `[f64; 3]`, threshold 0.04045 documented, in
  **chora-kit** (`crates/chora-kit/src/wcag.rs`), not chora-draw: chora-draw depends on
  chora-kit, so kit/hud.rs could not call it (cycle), and construct, mc and tiling do not
  depend on draw (cut-check forbids an extra crate). Move to draw later only with kit
  depending on draw, which is a larger change.
- The six copies now call it (kit/hud.rs `contrast` keeps its `[u8; 3]` signature and
  converts; construct imports it; mc, tiling theme, xp decoration, xp taskbar keep a
  one-line adapter for their input type). A seventh copy, a closure in
  `tiling/keys.rs` test (outside the six), is folded in too.
- `grep -rn 'fn luminance' crates plugins services`: 7 hits before, 2 now:
  `wcag.rs` and `crates/chora/src/render/marble.rs:93`. The marble one is a different
  quantity (mean 8-bit luma of a patch, no gamma), not WCAG; left alone (outside the lane).
- Tests (kit): black on white 21.0 and its reverse, white on white 1.0, the primaries
  0.2126/0.7152/0.0722, #777777 vs white at 4.5:1 (118 passes, 119 fails), and the
  thresholds 0.03928 and 0.04045 agree for every 8-bit channel (so no ratio changed).
- Row `tools/copies.toml` "WCAG luminance outside chora_kit::wcag (sr-1)":
  `powf\(2\.4\)`, `allow = [wcag.rs]`, `max = 0` (stricter than the briefed max 1; no other hit).

### Tests
`cargo test -p chora-kit -p chora-construct -p chora-mc -p chora-tiling -p chora-xp
-p choractl -p chora-voice` 3 runs, all green (voice 258, choractl 45 + 1).
`tools/cut-check`, `tests/cut-check-selftest.sh`, `tools/lint-ratchet`: ok.

### Gate
`CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --push, full, detached): 72 steps PASS,
0 FAIL, 0 SKIP, last line `all steps passed; no --push, nothing is pushed`. The exit code
itself was not captured (the gate ran under setsid nohup); the summary line is the gate's own
success line. Run dir /tmp/merge-gate.NDe6cD (container-local). Last lines:

    xp-run     PASS    16s
    demo       PASS   292s
    leak       PASS   493s
    tiling-theme PASS    18s
    tiling-bar PASS   213s
    mc-host    PASS    24s
    tiling-disc PASS    75s
    persona-selftest PASS   117s
    e2e        PASS   294s
    all steps passed; no --push, nothing is pushed

`pgrep -fa 'chora --headless'` empty at the end.

### Quality line
- clippy warnings (`cargo clippy --workspace --all-targets`): 0 before and after (the 14
  appeared only with the allows removed, then fixed).
- `#![allow` lines in .rs files (git grep, all of the tree): 49 before, 47 after (the two
  crate-wide allows of this lane). Lint ratchet unchanged: allow 361, no-reason 0, eprintln 46.
- copies.toml rows: 43 before, 45 after (+2 guard rows, 2 new mechanisms held at 0).
- Lines of code changed: +184 / -133 over 16 files; production code (excluding tests and
  copies.toml): about +60 / -50; the 7 contrast copies (~110 lines) are 1 module of 28
  production lines.
