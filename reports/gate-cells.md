# gate-cells

## r1

Base 275acd1e, head fa11c6aa (claude/gate-cells-r1). Diffstat: tests/merge-gate-selftest.sh +5, tests/merge-gate.sh +4/-1.

- Red commit e1908690 (a meta-check in merge-gate-selftest.sh, run by the gate-lib step): it fails when a tests/*-selftest.sh is not named in `--commands`.
- Found missing: persona-selftest.sh (rp9-1), gate-leak-selftest.sh, gate-ratchets-selftest.sh.
- Fix fa11c6aa: step `selftests` (gate-ratchets and gate-leak selftests, 10 to 13 s, parallel) and step `persona-selftest` (113 s, over the 60 s hoped for, parallel). persona-selftest passes on 275acd1e, no finding.
- `--only ci-check,gate-lib,selftests,persona-selftest`: all PASS (gate-lib 189 s, ci-check 109 s).
- Full gate (`CARGO_BUILD_JOBS=2 --jobs 2`): every step before mc-sofa PASS; mc-sofa FAIL (cells clock-chat, remote-back, rooms-pill-status; a chora-assistant left behind), and again alone (139 s). Not in the harness, not sh-37..sh-50: not fixed. The gate stops at the first failure, so the steps after mc-sofa did not run. Not EXIT 0.
