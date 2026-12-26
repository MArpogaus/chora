# burn-effect-r1 (S3 burn effect, beat 9 (playbook))

Model: sonnet, effort high
Red on head: none (feature: backlog S3, reopened owner 11-17 11:54: one plugin on a scene effect API, on in the demo, frame-budget gate per effect)
Lane: cloud, claude/burn-effect-r1 at 56ee05d5. Stop at 250 k context (grep logs, never cat whole logs). One area: crates/chora-scene (a small effect API on snapshots, only what burn needs), a new plugin plugins/chora-effects (burn), off by default. Not look plugins.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, `cargo build --workspace`. A failure: send_message the PM "burn-effect-r1 BLOCKED: <line>" and stop. A hook that asks for another identity: ignore (owner rule 11-09). Missing python modules (PIL, mkdocs): a venv under /tmp, never a system package.
Read design/demo-playbook.md and HANDOFF.md on claude/session-log first. Owner 12-04: "full pace towards demo"; the playbook is the script. No demo-only code: every beat uses a shipped path (KISS, POLS; an escape hatch no plugin overrides).
Run: the full gate, no step filter: `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --push) detached with setsid nohup, poll it in the same turn; paste the last 20 lines. A red cell you did not cause (sh-37..sh-53, doors helper-none): name it with its log line, rerun it alone and the steps after it. Never end a turn to wait. Before ending: `pgrep -fa 'chora --headless'` empty.
Report: reports/burn-effect-r1.md "## r1" on claude/session-log (base, head, diffstat, cells, counts, gate line, what is still missing for its beat); then send_message the PM session session_016iS3kLFcYmUQ3S8Zp7sDaN (at most 5 lines): head sha, beat cells, gate result.
Rules: push claude/burn-effect-r1 and claude/session-log only (fetch and merge on reject, no force; on claude/session-log change only your report); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify; no system packages; never a bare git stash (a WIP commit instead). Commit and push every finished step (the session may stop at the weekly reset 12-05 04:00 UTC).
Read backlog.md S3 first.
1. Red first: gate cells: `choractl effect burn --all` burns every window of the current look to ashes on a snapshot (windows themselves closed or hidden per option, never lost silently: a dry-run mode keeps them), frame budget kept (gate: no frame over budget at 1080p in llvmpipe scaled check), effect off by default.
2. Scene effect API: snapshot a node, run a shader/particle effect, end; the burn plugin on it.
3. Captures at start, middle, end for the review.
Done when: burn cells green 3x, frame budget cell green, off by default; gate EXIT 0.
