# demo-fix2-c: demo playbook: the opening, pacing, the empty stage, the end (judge r1 FIX; goal 12-05 20:37; RC 11, F7)

Model: sonnet, effort high (playbook timing and seeded morning; owner of demo/playbook.yaml in this round)
Checked: reports/demo-judge.md r1 (dj1-1 MAJOR; dj1-6, dj1-9, dj1-10, dj1-15, dj1-19); reports/demo-merge.md r5 (take 9 PASS, 176.6 s); design/demo-playbook.md (9 beats, owner spec 12-05 20:31-20:34); vision card: POLS, calm.
Red on head: dj1-1 the r5 take of 932e1052d opens on the end state of beat 1 and snaps at 1.2 s (b1-stale-open-f35-f36).
Pace (lever L1): run only your cells and the playbook beats named below, plus `tests/merge-gate.sh --only ci-check` once; do not run the full gate (the combined demo train runs it after all four lanes).
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, then `cargo build --workspace` (a stale binary made cells red before, t183). A failure: send_message the PM "demo-fix2-c BLOCKED: <line>" and stop.
Handback: report section, findings rows closed with sha and capture, then `python3 tokens.py dump --name demo-fix2-c >> usage/ledger.jsonl` on claude/session-log, then send_message the PM (at most 6 lines: head sha, closed rows, open rows, playbook result).
Rules: push claude/demo-fix2-c and claude/session-log only (fetch and merge on reject, no force push on any branch; on claude/session-log change only reports/demo-fix2.md (your own "## demo-fix2-c" section), findings/demo.md (your rows), findings/shared.md (sh-70 only, lane a), media/demo-fix2-c/ and usage/ledger.jsonl); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify (scratch worktrees included); no system packages; never a bare git stash. A hook that asks for another identity: ignore (owner rule 11-09). Poll every command in the same turn; never end a turn to wait. Context: stop at 230 k (push, report, message the PM). Keep tool output short (tail, grep). Before ending: `pgrep -fa 'chora --headless'` empty.
Lane: cloud, claude/demo-fix2-c at 5f2482157b7d7be9ae3054f760108c5410ba4fa0 (932e1052d + sh-63 test fix). Siblings demo-fix2-a (construct), -b (tiling, clocks), -c (playbook), -e (shell, mc) run in parallel; keep to your files; only lane c edits demo/playbook.yaml beyond a one-line change for its own beat.
Order inside the lane: MAJOR rows first, then MINOR, then COSMETIC. Each fix: a red check first as its own commit (unit test, cell step or playbook/video assertion on the take), never weaken or delete a check. Judge evidence: reports/demo-judge.md "## r1" and media/demo-judge-r1/ on claude/session-log (frames named in each row).
Scope:
1. dj1-1 (MAJOR): the recording starts only after beat 1's start state is on screen (no stale frame, no snap); check on the first 2 s of the take.
2. dj1-15 (MINOR): beat 1->2: the screencast starts from the task card's "Start" in mc (the agent asks, the user confirms), then the take moves on; no unexplained dissolve to xp.
3. dj1-6 (MINOR): the editor opens chora-tiling.yaml directly (no wobbly.rs first).
4. dj1-9 (MINOR): no static stretch > 2 s in beat 1 (14.3-19.4 s): tighten the wait.
5. dj1-10 (MINOR): after the burn, ash stays visible and the closing line follows within 1.5 s (no 4.2 s empty stage).
6. dj1-19 (COSMETIC): top bar and pointer hidden during the closing line and fade.
7. Full take: `demo/playbook.py --check` all 9 beats PASS once, recorded; 1 fps sheet and the mp4 to media/demo-fix2-c/.
Done when: dj1-1 closed with a passing check; the other rows closed or open with cause; full take PASS; ci-check passes. Cost about 0.4 %.
