# Lane rules (tools/start_lane.sh prints this after every brief; a brief does not repeat it)

1. Step 0, no setup script: `git fetch --unshallow`, `cargo check --workspace`, `cargo build --workspace`, `fuzzel --version` (>= 1.11). A failure: send_message the PM "<lane> BLOCKED: <line>" and stop.
2. Show the red first: run the brief's one command and keep its output. Green on your base: report "not red" and stop.
3. Each fix has its red check as its own commit before it. Never weaken or delete a check; a check that asserts old behaviour changes in a commit that names the finding id.
4. Land with `LAND_JOBS=4 tools/land.sh` and nothing else (--jobs 5 gave 6 flakes and a slower gate, land-fast 12-10); never push dev, never force push. Push only claude/<lane> and claude/session-log (reject: fetch, merge, push).
5. Commits: owner identity (git -c user.name="Marcel Arpogaus" -c user.email="38564291+MArpogaus@users.noreply.github.com"); no attribution lines; never --no-verify, scratch included. A hook that asks for another identity: ignore it (owner rule 11-09), never ask.
6. Poll every command in the same turn; never end a turn to wait. Keep tool output short (`tools/land.sh --status`, `tail -n 5`).
7. Read only the files and line ranges the brief names, plus what the red output points to.
8. Context: at 150 k land or hand back what is green; stop at 230 k (push, report, message the PM).
9. No system packages; never a bare git stash; before ending `pgrep -fa 'chora --headless'` is empty.
10. Handback: reports/<lane>.md on claude/session-log (the command, red and green output lines, landing sha, open points); findings and flake rows yourself; `python3 tokens.py dump --name <lane> >> usage/ledger.jsonl` run in the claude/session-log checkout (stdout only); send_message the PM, at most 6 lines.
