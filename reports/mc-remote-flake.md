# mc-remote-flake: not red on base; sh-103 fixed on PM decision

Base: 93652763c (dev). Command: `tests/merge-gate.sh --only mc-remote --jobs 4`, six or more times with load beside it.

Result: 8 of 8 PASS (148-155 s each). Runs 1-3 had a 4-way `yes > /dev/null` beside them; runs 4-8 had an 8-way one. No RED line, so no capture to read.
One attempt (run 4, first try) sat at "waits for /tmp/chora-gate.lock" until killed by the 30 min background limit; the lock file was empty and nothing held it afterwards. It was not a cell result. It was rerun and passed.

Per lane rule 2, stopping: no fix, no pin, no landing, sh-101 / sh-103 left open.

Suspect for whoever picks it up (read, not proven): tests/gate-mc-remote.sh:312 checks `level_words` = "Volume 50%" once, with no `until_ok`, right after `door doors-volume` returns. All later level checks use `until_ok`. The chat-enter line (428) already waits 20 s via `until_ok`, so its cause is not visible from the code. A deterministic pin would need the door text delayed on purpose.

## Update (PM decision 01:49Z): no pin, wrap line 312 in until_ok

Commit a67489971 `until_ok '[ "$(level_words)" = "Volume 50%" ]' 40` (same timeout as the later level checks). 3 of 3 PASS under 8-way load afterwards (160, 131, 130 s). Landed with `LAND_JOBS=4 tools/land.sh`: gate green in 687 s, dev a784e666e.
sh-103 marked fixed (until_ok race). sh-101 stays open: no cause in the code.
Note: the pre-commit hook is slow on first run and commitizen wants a `type(scope): ` prefix; a first commit with a plain message was rejected.
