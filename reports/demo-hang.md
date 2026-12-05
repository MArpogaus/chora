# demo-hang

## r1

Lane `claude/demo-hang-r1` from ff7a87630 (rebase-t175-r1 head). Head: **acfe672e8**.

**Cause.** Two faults, one visible as a hang.
1. Red: on a slow host the cell `mouse-tiling` of settings-dark-paths clicks the launcher
   row after a fixed `pace 3`; fuzzel is not drawn yet, the click misses, `appearance.dark`
   stays null, the cell calls `fail` (the PM's runner data: "tiling: a click on the launcher
   row at y 253 left appearance.dark null", after 565 s).
2. Hang: `launcher_cell` started its persona session as a background job that was no job of
   the gate (`pids`). `fail` exits the script; the EXIT trap `gate_cleanup` (set by the
   earlier cells through `temp_config`) ends with `wait`, which waits for every child,
   including that session, which nobody ends. So the step never finished (t179: 33 min,
   chora.log silent after grants.set). Alone, a run of all cells did the same until the
   timeout. Not a wait in the product or in session.sh.
It did not hang for me (cell 9 s, step 230 s, also 3 tries under load of 12 busy loops):
this host is faster than the runner. I reproduced the hang by force: a launcher stand-in
that never shows a row (selftest below): the step did not end in 150 s, and the session,
chora, the persona and the stand-in stayed after `fail`.

**Fix commits.**
- 1b2bdf0d2 test: tests/gate-settings-dark-paths-selftest.sh (red: the step does not end
  in 150 s after a failed launcher cell, or leaves a session).
- 90174c028 fix: the session is a job of the gate (`pids`) and the cell sets the EXIT trap;
  the click waits until fuzzel runs in the session (then the existing `pace 3`) and, for the
  second click, until it is gone; the selftest runs after the step in merge-gate.sh.
  A failed cell now ends red in 85 s with its FAIL line and no process left.
- acfe672e8 cells-all.txt lists the selftest.

**keys.** `--only ci-check,keys,settings-dark-paths` once, then 10 rounds of
`--jobs 2 --only keys,settings-dark-paths` on my head: keys 10 of 10 PASS (34 to 36 s),
settings-dark-paths 10 of 10 PASS (312 to 316 s with the selftest). Named a flake, sh-68
(findings/shared.md). No change to the grab release: a failure was not reproduced, and
the code shows a single read at gate-construct-keys.sh:148 against `leave_window`
(focus applied, then `regrab()`), a window of one call on a starved host.

**settings-dark-paths** alone 3 of 3 PASS (316 s each via merge-gate), 10 more with keys,
and in the full gate.

**Full gate** `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` on acfe672e8: 91 PASS,
EXIT 0, 6030 s (settings-dark-paths 314 s, playbook 518 s). A first run stopped at
gate-lib: cells-all.txt did not list the new selftest (fixed in acfe672e8).

**Playbook** `tests/gate-playbook.sh`: 9 PASS, 0 FAIL, 0 PENDING, 14 stage known.
Note: a full gate run leaves target/debug at an older build (the red-first step builds the
parents of the last fix commits there); a playbook run right after it was red (beat 4
"owned by construct", beat 6 `choractl set: unrecognized subcommand`) until `cargo build
--workspace` ran again. Build first.

`pgrep -fa 'chora --headless'` empty. The commit hook asked for another identity; ignored
(owner rule 11-09), author and committer are Marcel Arpogaus.
