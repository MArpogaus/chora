# flake-sh63-r1: the refused-give notice reads '' under gate load (sh-63, layout-light-s and layout-dark-s; rc 3, rc 11)

Model: sonnet, effort high (a timing race between the construct HUD card build and the notice read; reproduce under load, fix the cause, not the window)
Checked: findings/shared.md sh-63 (FLAKE, watched); train-runner t180 17:45: red in 2 of the last 4 full gates (t179b layout-dark-s, t180 run 2 layout-light-s), 3/3 PASS alone on afbfc057b; vision card: "honest failure states" (a refused give must say why).
Red on head: 2 of 4 full gates on 127be1e14 and afbfc057b; step 1 makes it red on purpose with a load cell.
Lane: cloud, claude/flake-sh63-r1 at 127be1e14512a9b20b8d8b17f9bf7f5203e55acb (session head). Stop at 250 k context. Cost about 1.5 %.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, then `cargo build --workspace`. A failure: send_message the PM "flake-sh63-r1 BLOCKED: <line>" and stop.
Read on claude/session-log: findings/shared.md sh-63; reports/flake-series.md "## flake-load r2"; the cell in tests/gate-construct-layout.sh (refused give after Super+Alt+2, NOTICE_MS 4 s).
1. Reproduce: run layout-light-s and layout-dark-s under load (e.g. 4 parallel copies, or stress-ng-free busy loops of cargo test) until red; log how often. Write a red cell or harness mode that fails reliably (>= 1 in 5) before any fix.
2. Find the cause: is the notice never sent, sent before the HUD card exists, overwritten, or read too early? Fix it in product code if the notice can be lost or empty for a real user; fix the cell only if the product is right and the read is racy (then say so; severity stays FLAKE).
3. Load run: the new mode green 10/10; full gate `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --only), EXIT 0 or only named flakes.
4. reports/flake-sh63.md "## r1": cause, red and fix commits, load numbers before/after, gate line, head sha; sh-63 row closed with sha; send_message the PM (at most 5 lines).
Done when: red under load before, 10/10 green under load after; full gate green; report pushed.
Rules: push claude/flake-sh63-r1 and claude/session-log only (fetch and merge on reject, no force push on any branch; on claude/session-log change only reports/flake-sh63.md and the sh-63 row); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify; no system packages; never a bare git stash. A hook that asks for another identity: ignore (owner rule 11-09). Poll every command in the same turn; never end a turn to wait. Before ending: `pgrep -fa 'chora --headless'` empty.
