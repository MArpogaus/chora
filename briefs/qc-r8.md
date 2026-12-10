# qc-r8: quality round on the first full-green dev head (rc 6; ~1.5 %)

Model: opus, effort high, because judging architecture drift across 136 Rust files (+9656) of many lanes against the arch and style reviews is planning-grade work (owner 12-04 12:10: opus QC worker)
Red on head: qc-r8 not run on dev 9c3c6408 (full-green 08:00, gate-runs.tsv); last round r7 on c6a72cf06 (reports/qc.md "## r7"); open qc7-1, qc7-2 COSMETIC.
Base: 9c3c6408b81e73b98738d6190ae1a8ab2cc78c36 (dev)
Command: `tools/size-ratchet && tools/sleep-ratchet && tools/lint-ratchet && cargo clippy --workspace --all-targets -- -D warnings`; green = all pass and no count above r7 (size 0 over 1500, sleep 776/926, lint allow 356, no-reason 0, eprintln 17).
Steps:
1. Run the command; numbers against r7. A green command does not end this lane (lane rule 2 does not apply here): the review of step 2 is the round. A count that rose names the landing that raised it (`git log --first-parent` on dev).
2. Review `git diff c6a72cf06 9c3c6408b -- '*.rs'` against reports/arch-review-r1.md and reports/style-review-r1.md: duplication, unwrap/expect outside tests, look policy in core (crates/chora), dead code, comments against conventions. Each finding: id qc8-N, severity (BLOCK, MAJOR, MINOR, COSMETIC), file:line. Sample large diffs by file; do not read every line.
3. Fix at most 3 S items, a red check first where behaviour changes; never in plugins/chora-construct/src/cube/{lay,aside,shape}.rs or voice.rs (beat4-lay-r2) or demo/ (beat5-xp). No fix worth it: report only, no landing.
4. Fixes: `LAND_JOBS=4 tools/land.sh` (background, poll `--status`).
Read: reports/qc.md "## r7" (lines 303-end); reports/arch-review-r1.md and reports/style-review-r1.md (headings and findings only).
Done when: reports/qc.md "## r8" on claude/session-log (base, ratchet table, findings, fixes, verdict MERGE-OK or FIX); fixes landed on dev; a MAJOR or BLOCK finding: one line each for the PM to brief.
Context: stop at 200 k (push, report, message the PM).
