# style review r1: code style, beauty and maintainability (owner 12-04 09:10)

Model: sonnet, effort high, because the new dev-conventions run review views on sonnet high; style is routine review work
Lane: cloud, read-only on code: claude/autonomous-dev-session-3w-i33pg7 at 56ee05d5. One pass. Stop at 250 k context. Report only; change no code.
Step 0 (no setup script): `git fetch --unshallow`; `cargo clippy --workspace -- -W clippy::pedantic 2>&1 | tail -200` for evidence only. A failure: send_message the PM "style-review-r1 BLOCKED: <line>" and stop.
Read first: conventions.md on claude/session-log; the rust-dev and dev-conventions skills of MArpogaus/agent_skills dev (git show origin/dev:skills/<name>/SKILL.md, clone read-only to /tmp if absent); CONTRIBUTING.md and crates/ in the code.
Questions: 1) Readability: naming, module size (tools/size-ratchet list), long functions, nesting, comments vs docs. 2) Duplication and dead code (cargo machete, copy-paste between looks). 3) Idiomatic Rust: error types, Result vs panic/unwrap, clones, lifetimes, traits. 4) Test code quality and gate scripts (tests/*.sh) readability. 5) Consistency across crates (config, logging, error style). 6) The simplest change that removes most debt (delete, reuse, configure).
Each finding one line: sr-N, severity (BLOCK/MAJOR/MINOR/COSMETIC), area, file:line or crate, evidence (a command or code line), the fix in one sentence, cost (S/M/L). At most 25 findings, ranked. Then the top 5 refactors ranked by value per cost.
Write reports/style-review-r1.md on claude/session-log. Report to the PM session session_016iS3kLFcYmUQ3S8Zp7sDaN with send_message (at most 6 lines): counts by severity, BLOCK and MAJOR ids. Poll every command in the same turn; never end a turn to wait.
Rules: push only claude/session-log (fetch and merge on reject, no force), only that report; author Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com>; no attribution lines; never --no-verify.
