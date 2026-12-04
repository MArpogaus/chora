# demo-playbook-r1 report

## r1 (playbook e2e, beats 3 and 5; rc 11, F7; 2026-12-04)

Branch `claude/demo-playbook-r1` from 56ee05d5, head **89a169ac** (pushed). Step 0: `git fetch --unshallow`, `cargo check --workspace`, `cargo build --workspace` green. Python modules: PIL and PyYAML were there; mkdocs and mkdocs-material in a venv under /tmp (`PATH=$PATH:/tmp/venv-docs/bin`, last, so `python3` stays the one with Pillow).

### Diffstat (56ee05d5..89a169ac, 8 files, +921 -36)
```
demo/playbook.py               | 443 +   the runner
demo/playbook.yaml             | 152 +   the nine beats
demo/tour/chapters/handover.py |  23 ++-  mid() at module level, names the node
demo/tour/launch.py            |  70 ++-- without_writers, notepad_stub, SceneScript(writers=False)
tests/gate-playbook.sh         |  26 +   gate script of the step `playbook`
tests/merge-gate.sh            |   3 +-  step `playbook` after `demo`
tests/test_playbook.py         | 210 +   selftest (25 tests, no session)
tests/test_tour.py             |  30 +   red test for the handover TypeError
```
Commits, in order: e343222f `test:` handover chapter names a node it cannot aim at (red) · 934197a4 `fix:` the same (green) · d93bad90 refactor of the launch helpers (reuse, no copy) · 0735c803 `feat:` playbook, runner, gate step · 2f6f7ffd `fix:` stand-in editor before xp starts, menu declared · 89a169ac `feat:` beat 5 tray.

### What it is
- `demo/playbook.yaml`: the nine beats of design/demo-playbook.md, each with `caption` (title of 2-3 words plus one line), `look`, and either `pending: <backlog id>` plus `needs`, or `stages`. A stage is a list of `steps` (key, call, click, hover, menu, pull, drag_pull_back, type, wait, voice) and an `assert` list (cube, windows, owner, node, open, menu, tooltip, capture, file, new_window, focus). `validate()` rejects: a missing beat, a pending beat with stages, a live beat with no stage, a stage with no assert, an unknown step or assert, a caption title of other than 2-3 words, a pending id that is no backlog item.
- `demo/playbook.py [--check] [--beats 3,5]`: one `SceneScript("playbook", "scene-cube.sh")` session (the cube scene, xp hosted on the faces, no LibreOffice on PATH, the Notepad stand-in of the handover chapter on PATH before xp starts), one take through all beats, no restart. Each stage is one `Tour.act` of demo/tour (`Quick`, `checker_for`, `Expect`), so I1 to I14 are judged with each stage's asserts. Result per beat PASS, FAIL or PENDING (never PASS or FAIL for a pending one); a stage with `known: "I2: why"` is KNOWN (reported, counted apart, does not fail, same mechanism as the tour). Writes `captions.json` (the captions per beat, for the recorder) and `playbook-report.json`. Without `--check` it records one MP4 (`PLAYBOOK_OUT`).
- Gate step `playbook` (`tests/gate-playbook.sh`): the selftest, then the take; exit 1 on a red stage or a broken take, pending beats are listed in the log.

### Beats
| # | beat | cell state |
|---|---|---|
| 1 | Morning | PENDING C0 (mail and calendar source, brief card) |
| 2 | Start the screencast | PENDING C0 (screencast door with confirm; no own backlog id, nearest is the C0 tool registry) |
| 3 | Fly out to construct | **PASS**: stage 1 front face in use mode, 4 faces; stage 2 `sunset` pulled out as a pane, owner construct, toplevels unchanged; stage 3 Alt+Escape stands back, cube in navigate mode, pane still there, none lost, space capture has 40+ colours. Stage 3 is KNOWN I2 (below) |
| 4 | A tiling desktop by voice | PENDING C0 (voice tool for the look switch; no own id) |
| 5 | Cube to xp | **PASS**, 6 stages: pane dragged back, Alt+Escape, Ctrl+Alt+Right to the second xp face, Return steps in (cube mode use, not turning, Start and tray nodes on the front face's output); Start opens (xp-menu declared opened; rows Control Panel and Notepad); Control Panel cascade opens (capture differs from the space capture); Notepad from the Start menu opens a new focused xp window and the menu closes; typed line reaches the editor (`letter.txt`); the pointer on the speaker shows the tooltip `Volume 40%` |
| 6 | Dark mode | PENDING N2 |
| 7 | A cylinder | PENDING A14 |
| 8 | Facts on panes | PENDING A14 |
| 9 | Ashes | PENDING S3 |

### Runs
- Take of beats 3 and 5 alone on head: 3 times green in a row on `tests/gate-playbook.sh` (`/tmp/claude-0/series-1..3.log`): each `playbook: 2 PASS, 0 FAIL, 7 PENDING (1:C0 2:C0 4:C0 6:N2 7:A14 8:A14 9:S3), 1 stage known`, exit 0 (about 6 minutes each on llvmpipe).
- Earlier red takes, all mine and fixed: stage selector without `id:` (BROKE), menu open/close undeclared (I4), Notepad not found because xp reads its editor once at its start and my stub was written after it (new `SceneScript(writers=False)` writes the stub first), the typed text reaches `letter.txt` only after Enter.
- Selftests: `python3 -I tests/test_playbook.py`: 25 OK; `python3 -I tests/test_tour.py`: 118 OK.
- Red test for the handover TypeError (red first, committed alone): `tests/test_tour.py HandoverMidOfMissingNode`: 1 failure, 2 errors on e343222f (`mid` was a nested closure; a menu row the session does not show was `TypeError: 'NoneType' object is not subscriptable`). After 934197a4: 3 OK.
- Full gate on head 89a169ac, `PATH=$PATH:/tmp/venv-docs/bin CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no `--push`): **71 PASS, 0 FAIL, 0 SKIP, EXIT 0** (`all steps passed; no --push, nothing is pushed`), including `playbook` PASS 237 s. Last 20 lines:
```
voice-events PASS     2s /tmp/merge-gate.n9Qn30/voice-events.log
launcher-mc PASS    40s /tmp/merge-gate.n9Qn30/launcher-mc.log
agent      PASS    39s /tmp/merge-gate.n9Qn30/agent.log
tiling-keys-more PASS    42s /tmp/merge-gate.n9Qn30/tiling-keys-more.log
tiling-system PASS    15s /tmp/merge-gate.n9Qn30/tiling-system.log
handover   PASS   106s /tmp/merge-gate.n9Qn30/handover.log
mc-scale   PASS    16s /tmp/merge-gate.n9Qn30/mc-scale.log
tiling-windows PASS   199s /tmp/merge-gate.n9Qn30/tiling-windows.log
watchdog-starved PASS    54s /tmp/merge-gate.n9Qn30/watchdog-starved.log
xp-run     PASS    14s /tmp/merge-gate.n9Qn30/xp-run.log
demo       PASS   240s /tmp/merge-gate.n9Qn30/demo.log
leak       PASS   486s /tmp/merge-gate.n9Qn30/leak.log
playbook   PASS   237s /tmp/merge-gate.n9Qn30/playbook.log
tiling-theme PASS    18s /tmp/merge-gate.n9Qn30/tiling-theme.log
tiling-disc PASS    75s /tmp/merge-gate.n9Qn30/tiling-disc.log
mc-host    PASS    22s /tmp/merge-gate.n9Qn30/mc-host.log
tiling-bar PASS   196s /tmp/merge-gate.n9Qn30/tiling-bar.log
persona-selftest PASS   106s /tmp/merge-gate.n9Qn30/persona-selftest.log
e2e        PASS   285s /tmp/merge-gate.n9Qn30/e2e.log
all steps passed; no --push, nothing is pushed
```
`pgrep -fa 'chora --headless'` empty at the end. Two false starts of the gate were my own PATH: the first stopped at `docs` (mkdocs-material missing in the venv), the second at `ci-check` (the venv first on PATH hid the `python3` with Pillow: `skip: clock selftest, the Python module PIL is missing`). Neither is a product red.

### Findings and what is still missing
- **I2 on beat 3, stage 3 (KNOWN).** After Alt+Escape the construct chips `construct-mode-step-in` and the two turn chips are 9 px apart, no whole number of 8 (I2: gaps). It is the existing row of tests/acts/known-red.toml (`construct-mode-step-in: no whole number of 8`, "the look is not fixed in this lane") and is red in the tour's construct chapter on the same head (c2). The stage names it with `known:`; the playbook turns red for it once the construct chip layout is fixed (the harness says `drop known`). A fix is a construct plugin change: not this lane.
- **Handover TypeError and the branch claude/tour-baseline-r1.** The brief names 8d8d2f3c. On this head the TypeError cannot be seen on a green replay (the Send To rows are there); it is the latent `None[0]` in `mid()` when a row is missing. Fixed here without the baseline-only `t.lost`. tour-baseline-r1 changes the same three call sites (`mid(t, S, ...)` there, `mid(S, ...)` here): the merge of the two needs one hand edit in handover.py; the `t.lost` variant is the one for the replay and can call this `mid`.
- **One take is the cube scene, not four looks side by side.** Beats 3 and 5 run in the construct session where xp is hosted on the faces (the shipped path of DB12's "one cube"). Beat 4 (tiling by voice) and beat 1, 2 (mc) need those looks in the same session, which only a look switch by voice (beat 4) gives; no demo-only code was added for that.
- **Beat 5 is as far as the shipped xp goes**: Start, tray tooltip, Control Panel cascade, Notepad. The xp tray popups (X10), quick launch (X11) and pinned list (X12) and the "play with the cube" part (windows moving across faces by drag) are not asserted; the Control Panel stage shows the cascade, it does not change a setting (that is N2).
- **No backlog id for the screencast door (beat 2) and the voice look switch (beat 4)**: both are marked C0 (tool registry, confirm by voice) because that is the nearest item; the PM can file two ids and change the `pending:` lines (the list in `BACKLOG` of demo/playbook.py and `tests/test_playbook.py` follow).
- The recording from a green run (`playbook.py` without `--check`) is written but was not run: the lane's scope is the gate.
