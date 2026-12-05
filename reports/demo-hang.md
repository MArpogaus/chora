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

## r2

Lane `claude/demo-hang-r2` from acfe672e8 (demo-hang-r1 head), merged with 127be1e14
(75858ec41; conflicts in cells-all.txt, copies.toml and chora-mc EVENTS resolved by keeping
both sides, EVENTS now 25). Head: **bb11f515f**.

**Cause.** Not a timing fault of the train host; the row moved. `cbc1bb002` (ti-68)
added `flavors/tiling/applications/foot.desktop`, a program row. In the tiling launcher
(rows: helper, programs, then the flavor rows) Foot stands before Dark theme, so the
row at capture y 253 is now "Screenshot of an area", and Dark theme is at y 277 (Light
theme 323, not 299). The click started a screenshot and `appearance.dark` stayed null.
r1 did not see it because acfe672e8 does not hold foot.desktop. Red on the merge here:
`--only settings-dark-paths` FAIL at 150 s on the first try, with the log line of the
train ("a click on the launcher row at y 253 left appearance.dark null").
A second fault, seen once in 4 runs: the click on the door of tiling (35 15) came when
the first capture was still black (the bar not drawn), the launcher never started.
Both are one class: the cell clicked before the thing was there. `launcher_up` was also
true as soon as the stand-in script named fuzzel ran, before the real one drew.

**Fix commits.**
- babfd155b test: PERSONA_EXTRA_ROWS (tests/persona/session.sh, the fuzzel stand-in
  lists N rows more) and a second case in the selftest: mouse-tiling with one more row
  must set appearance.dark. Red on acfe672e8's cell (FAIL left null, 35 s).
- 3cd03c1a0 fix: the cell waits until the capture shows the selected row of the launcher
  (the pixel changes from the capture before the door click), takes the order of the rows
  from the rows that the launcher gave fuzzel (the stand-in keeps them) and the place and
  height of a row from the selected band (`tests/png-pixel.py --band`), so no row is a
  constant. A row that is missing or below the visible rows is a FAIL that names it, after
  40 s. Construct, whose fuzzel lists its own rows, keeps its y and the same wait. The
  `pace 3` is gone. The selftest expects the new FAIL text.
- bb11f515f fix: the door is clicked only when its pixel is not black (60 s, named).

**Numbers.** Cell alone, `tests/gate-settings-dark-paths.sh` (all six cells) on the
final head: 5 of 5 PASS (228 to 232 s). Under load (12 busy loops, a
`CARGO_BUILD_JOBS=2` workspace build in a loop): 3 of 3 PASS (238 to 241 s). Before the
door fix, via merge-gate with the selftest: 4 of 5 PASS (331 to 334 s), the fifth was the
black door. Selftest: both cases ok (95 s and 6 s).

**Full gate** `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` on bb11f515f: 90 PASS,
1 FAIL, EXIT 1. The FAIL is `e2e-2`: "scripts skipped without an entry in
tests/e2e-skips.txt: gate-0.8-9" (this cloud container has no font directory
/root/.local/share/fonts/chora-test for the CJK and emoji test); not in this change and
a host fact, not a flake. settings-dark-paths PASS 333 s, playbook PASS 648 s. The host
that runs the train has the font or an entry: add `gate-0.8-9|no CJK font in the dev
container` to tests/e2e-skips.txt if the train host lacks it too.

`pgrep -fa 'chora --headless'` empty. The commit hook asked for another identity;
ignored (owner rule 11-09), author and committer are Marcel Arpogaus.
