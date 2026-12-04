# screencast-r3 (fix co-81a red after the screencast door, beat 2 (playbook))

Model: sonnet, effort high (a cross-look regression in construct key handling)
Checked: reports/screencast-r1.md "## r2" open points (no real wf-recorder, helper stand-in); vision card: construct "no lost window", stability beats look.
Red on head: t174 bisect (train-runner, 12-04 15:00): the cube gate cell co-81a (Alt+Escape stand back, turn keys keep every window) fails 3/3 on the merge of claude/screencast-r2 550dcb704 into 043384c6 and passes 2/2 on 043384c6 alone. Related flake entry sh-56 (findings/shared.md) has the same text "Alt+Escape did not stand back".
Lane: cloud, claude/screencast-r3 at 57c9f587 (that merge). Stop at 250 k context (grep logs, never cat whole logs). One area: why the screencast door (construct.yaml key, System::Screencast, the kit hook) breaks co-81a; fix in the screencast code, not in the cube cell. Not the playbook, not other looks' features.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, `cargo build --workspace`. A failure: send_message the PM "screencast-r3 BLOCKED: <line>" and stop. A hook that asks for another identity: ignore (owner rule 11-09). Missing python modules: a venv under /tmp, never a system package.
Read reports/screencast-r1.md (## r2), findings/shared.md sh-56 and reports/co-reach.md (co-81a) on claude/session-log first. KISS, POLS.
1. Reproduce: `tests/gate-construct-cube.sh` 3x on 57c9f587 and 3x on 043384c6; grep the co-81a lines. If it is green 3/3 on 57c9f587 too: report "not reproduced" with the logs and stop.
2. Red first: a unit or gate check that names the cause (e.g. the binding table or key path that Alt+Escape loses), committed red.
3. Fix it; the screencast cells (tests/gate-screencast.sh mc|tiling|xp|construct) stay green.
Run: the full gate, no step filter: `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --push) detached with setsid nohup, poll in the same turn; paste the last 20 lines and capture the exit code. A red cell you did not cause: name it with its log line, rerun it alone. Never end a turn to wait. Before ending: `pgrep -fa 'chora --headless'` empty.
Report: reports/screencast-r1.md "## r3" on claude/session-log (base, head, cause, diffstat, cells, gate line); then send_message the PM session session_016iS3kLFcYmUQ3S8Zp7sDaN (at most 5 lines): head sha, cause, gate result.
Rules: push claude/screencast-r3 and claude/session-log only (fetch and merge on reject, no force; on claude/session-log change only your report); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify; no system packages; never a bare git stash. Commit and push every finished step (the session may stop at the weekly reset 12-05 04:00 UTC).
Done when: cube gate co-81a green 3/3 on the head; screencast cells green; full gate EXIT 0.
