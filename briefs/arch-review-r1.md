# arch review r1: architecture review of the whole project (owner 12-04 09:10)

Model: opus, effort high, because the owner asked for opus high and an architecture review is planning-class work across all crates
Lane: cloud, read-only on code: claude/autonomous-dev-session-3w-i33pg7 at 56ee05d5. One pass. Stop at 250 k context. Report only; change no code.
Step 0 (no setup script): `git fetch --unshallow`; `cargo metadata --no-deps` for the crate graph. A failure: send_message the PM "arch-review-r1 BLOCKED: <line>" and stop.
Read first: vision-card.md, design/rc.md, design/demo-playbook.md, docs/decisions.md (A-records), backlog.md on claude/session-log; README, Cargo workspace, crates/ in the code.
Questions: 1) Does the code match the vision (core without policy, everything else a plugin through one live API, escape hatch no plugin overrides)? Name each place where policy leaked into core or a look bypasses the API. 2) Crate boundaries, dependency direction, duplication between the four looks (chora-kit extraction). 3) Risks to stability and to no-lost-window in handovers between looks. 4) Concurrency, error handling, unsafe, protocol handling hot spots. 5) What blocks or endangers the demo playbook beats. 6) Decisions in docs/decisions.md that the code contradicts.
Each finding one line: ar-N, severity (BLOCK/MAJOR/MINOR/COSMETIC), area, file:line or crate, evidence (a command or code line), the fix in one sentence, cost (S/M/L). At most 25 findings, ranked. Then the top 5 refactors ranked by value per cost.
Write reports/arch-review-r1.md on claude/session-log. Report to the PM session session_016iS3kLFcYmUQ3S8Zp7sDaN with send_message (at most 6 lines): counts by severity, BLOCK and MAJOR ids. Poll every command in the same turn; never end a turn to wait.
Rules: push only claude/session-log (fetch and merge on reject, no force), only that report; author Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com>; no attribution lines; never --no-verify.
