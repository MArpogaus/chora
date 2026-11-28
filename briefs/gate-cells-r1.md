# gate-cells r1 (rc 1, harness): rp9-1, a fixed MAJOR whose cell the gate never runs

Model: sonnet, effort medium (a routine harness change: one step, one meta-check)
Red on head: on 275acd1e, `grep -c persona-selftest tests/merge-gate.sh` is 0: tests/persona-selftest.sh:15 (the rp9-1 cell, L2 verify_reloaded false green) is never run by the gate (ledger-sync r1, reports/ledger-sync.md "## r1").
Lane: cloud, claude/gate-cells-r1 at 275acd1e. Area: tests/merge-gate.sh and tests/*-selftest.sh only; no product code, not demo/tour/ (tour-rows r7 owns it). Stop at 250 k context. Cost at most 0.3 %.
Why: findings/shared.md or findings/tiling.md rp9-1 on claude/session-log. A fix without a gate cell is open (rules.md 7).
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`. A failure: send_message the PM "gate-cells-r1 BLOCKED: <line>" and stop. A hook that asks for another identity: ignore (owner rule 11-09).
1) Red first: a meta-check in the gate-lib step (or its test file) that fails when a tests/*-selftest.sh is not named in default_steps; commit it red (it names persona-selftest).
2) Add persona-selftest as a gate step (serial or parallel as its runtime asks; under 60 s); the meta-check goes green. If persona-selftest.sh fails on 275acd1e, that is a finding: name its line, fix only if in the harness, else send_message the PM and stop.
3) List any other selftest the meta-check found missing in the report; add them the same way.
Run: `tests/merge-gate.sh --only ci-check,gate-lib,persona-selftest` then the full gate once (`CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2`, no --only), detached, poll it in the same turn. Never end a turn to wait. Before ending: `pgrep -fa 'chora --headless'` empty.
Done when: red commit before the fix; persona-selftest runs in the default gate and passes; full gate EXIT 0 (or a named foreign flake sh-37..sh-50, rerun alone).
Report: reports/gate-cells.md "## r1" on claude/session-log (base, head, diffstat, step time, gate line); send_message the PM session session_016iS3kLFcYmUQ3S8Zp7sDaN at most 4 lines with the head sha.
Rules: push claude/gate-cells-r1 and claude/session-log only (fetch and merge on reject, no force; on claude/session-log change only your report); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify; no system packages; never a bare git stash (a WIP commit instead).
