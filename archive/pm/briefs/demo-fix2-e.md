# demo-fix2-e: shell and mc: cards, HUD, heading (judge r1 FIX; goal 12-05 20:37; RC 11, F7)

Model: sonnet, effort high (several small fade and layout fixes in shared parts and mc)
Checked: reports/demo-judge.md r1 (dj1-11 dm-27 remainder, dj1-12, dj1-13, dj1-14, dj1-18); vision card: chora-assistant "one helper in each look's costume", notify "quiet, never covers work", mc "traditional typesetting".
Red on head: dj1-12 mc "Overnight" heading cut by the Mail block in the r5 take of 932e1052d (b1-overnight-clipped-16s-124s), light and dark.
Pace (lever L1): run only your cells and the playbook beats named below, plus `tests/merge-gate.sh --only ci-check` once; do not run the full gate (the combined demo train runs it after all four lanes).
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, then `cargo build --workspace` (a stale binary made cells red before, t183). A failure: send_message the PM "demo-fix2-e BLOCKED: <line>" and stop.
Handback: report section, findings rows closed with sha and capture, then `python3 tokens.py dump --name demo-fix2-e >> usage/ledger.jsonl` on claude/session-log, then send_message the PM (at most 6 lines: head sha, closed rows, open rows, playbook result).
Rules: push claude/demo-fix2-e and claude/session-log only (fetch and merge on reject, no force push on any branch; on claude/session-log change only reports/demo-fix2.md (your own "## demo-fix2-e" section), findings/demo.md (your rows), findings/shared.md (sh-70 only, lane a), media/demo-fix2-e/ and usage/ledger.jsonl); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify (scratch worktrees included); no system packages; never a bare git stash. A hook that asks for another identity: ignore (owner rule 11-09). Poll every command in the same turn; never end a turn to wait. Context: stop at 230 k (push, report, message the PM). Keep tool output short (tail, grep). Before ending: `pgrep -fa 'chora --headless'` empty.
Lane: cloud, claude/demo-fix2-e at 5f2482157b7d7be9ae3054f760108c5410ba4fa0 (932e1052d + sh-63 test fix). Siblings demo-fix2-a (construct), -b (tiling, clocks), -c (playbook), -e (shell, mc) run in parallel; keep to your files; only lane c edits demo/playbook.yaml beyond a one-line change for its own beat.
Order inside the lane: MAJOR rows first, then MINOR, then COSMETIC. Each fix: a red check first as its own commit (unit test, cell step or playbook/video assertion on the take), never weaken or delete a check. Judge evidence: reports/demo-judge.md "## r1" and media/demo-judge-r1/ on claude/session-log (frames named in each row).
Scope:
1. dj1-12 (MINOR, mc): the "Overnight" heading is never clipped by the Mail block (layout check in light and dark).
2. dj1-11 (MINOR): the HUD pills fade with the 0.9 s space fade (no one-frame drop of about 60 grey levels).
3. dj1-14 (MINOR): the question card and the save toast fade in and out (>= 150 ms), never pop in one frame.
4. dj1-13 (MINOR): the question card shows a human sentence and the method name once at most (not "screencast.start of mc" twice).
5. dj1-18 (COSMETIC): the helper has one name across the demo (the one beat 2 uses); no unintroduced "Atlas".
6. Cells: mc cells, chat/assistant cells, notify cells, xp-readable; playbook `demo/playbook.py --check --beats 1,2,6,9` PASS; sheets to media/demo-fix2-e/.
Done when: rows closed with passing checks or open with cause; cells and beats PASS; ci-check passes. Cost about 0.3 %.
