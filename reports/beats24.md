# beats24 (demo beats 2 "Start the screencast" and 4 "A tiling desktop by voice" in the playbook)

## r1

- Lane: claude/beats24-r1, pushed. Base 043384c6; step 0 merged 89a169ac (demo-playbook-r1) and 550dcb704 (screencast-r2). The only conflict, tests/merge-gate.sh, is one comment block: both sides kept (`playbook` and `voice-look`). `cargo check` and `cargo build --workspace` green.
- Head **d7d1627f**. Lane diffstat (43d67b9f9..d7d1627f, the merges excluded): 7 files, +378 -16.
  ```
  demo/playbook.py          | 117  runner: steps say, answer; asserts recording, notice, video; capture of the tiling output; judge_looks
  demo/playbook.yaml        |  64  beats 2 (3 stages) and 4 (3 stages) from `pending` to stages; key `uses:`
  demo/services.py          | 152  new: notify, voice with the stand-in helper, HUD host, fakes, tiling, `say`
  demo/tour/launch.py       |  14  recorder_stub (wf-recorder on PATH), XDG_VIDEOS_DIR of the scene
  demo/tour/tour.py         |  11  Checker.close, so a checker can attach again
  tests/fake-wf-recorder.py |   7  FAKE_WF_OUTPUT: one output (grim cannot copy the virtual face outputs)
  tests/test_playbook.py    |  29  selftest: beats 2, 4 not pending; the three asserts; services in the vocabulary
  ```
- Commits: 110328e4c test: beats 2 and 4 as stages, **red** (validate: 9 errors; selftest 2 failures, 2 errors) · a6bbe6ba0 services, steps, asserts · c704f3e88 green (recorder on grim output, no `opens`) · 1223ac5b3 beat 4 stands back · d7d1627fa tiling capture reads the tiling output.

## Stages (one take, beats 3 and 5 unchanged around them)
Beat 2, look construct (see "Decisions"): `uses: [screencast]` starts chora-notify, chora-voice (stand-in helper started: tests/screencast-helper.sh), chora-assistant (the card) beside the cube scene; the recorder is the stand-in on PATH.
1. *The helper is asked to record, and asks first*: key Super+Shift+Print; asserts: nodes hud-card, hud-card-yes, hud-card-no present; `screencast.state` recording false; capture `ask` (40 colours).
2. *The person says yes*: a click on hud-card-yes; asserts: recording true, notice "Recording the screen", the file grows, hud-card gone.
3. *Stop the recording*: `screencast.stop`; asserts: recording false, ffprobe length above 0, eight windows still there.

Beat 4, look tiling, `uses: [voice, tiling]` (chora-voice with the LLM of tests/battle/w16-fakes.py, chora-tiling on an output of its own; the checker attaches again with the looks construct, xp, tiling):
1. *Say "open a tiling desktop"*: `construct window.show sunset` focuses the pane (nothing holds focus after beat 3), then the typed voice path `chora-voice ask` with the tool `open_desktop tiling`; asserts: sunset owned by tiling, toplevels unchanged (none lost), capture `tiling` of the tiling output (40 colours, differs from `space`). Stage is KNOWN I2 (same row as beat 3 stage 3: the construct chips of the navigate mode are still on the screen).
2. *Say it back*: `open_desktop construct`; sunset owned by construct again, toplevels unchanged.
3. *Stand back from the pane*: Alt+Escape; cube navigate, 4 faces, sunset construct, toplevels unchanged. KNOWN I2 (same row). Without it beat 5 finds the pane full screen and no face to drag it to.

## Captures
media/2026-12-04/beats24-r1/: `playbook-ask.png` (the question card "Coder wants to run Record the screen ... A spoken yes does not count", Alt+Y / Alt+N, over the xp face), `playbook-tiling.png` (the tiling output: sunset in its tile, focus border, Ink background; the window keeps its own size and does not fill the tile one second after the switch: the look's own business, not asserted), take-1..3.log (the gate step's output of the three takes; taken on 1223ac5b, the head before the capture fix).

## Runs
- Take (`tests/gate-playbook.sh`, beats 2 to 5 live): 3 of 3 green, each `playbook: 4 PASS, 0 FAIL, 5 PENDING (1:C0 6:N2 7:A14 8:A14 9:S3), 3 stage known`, exit 0 (head 1223ac5b). On the final head d7d1627f the take ran twice more: once alone on beats 2 to 4, and inside the gate (playbook PASS 473 s on a loaded host).
- Own reds on the way, all fixed: YAML reads a bare `yes` as true; grim cannot copy the virtual outputs (`failed to copy output VIRTUAL-4`), so the stand-in records HEADLESS-1 only; the typed sentence ran before the queued window.show cue (`no window has the focus; nothing moved`); I1 and I3 named tiling as no look (checker attaches again); the pane stayed full screen for beat 5.
- Selftests: `tests/test_playbook.py` 29 OK; `tests/test_tour.py` OK.
- Full gate `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --push) on d7d1627f: 60 PASS, 1 FAIL: `tiling-windows` (118 s): `FAIL: tiling: the window typed ':end' and not start::end, after Super+Alt+9 Super+Alt+x Super+Ctrl+Shift+x Super+Alt+Shift+x Super+Ctrl+Alt+x` (log /tmp/merge-gate.wWNLu9/tiling-windows.log line 18). Not caused by this lane (no tiling, key or input code touched; the cell is the swallowed-chords cell of the tiling step). The gate stopped there; rerun alone with the 12 steps that had not run (handover, mc-scale, watchdog-starved, leak, xp-run, demo, playbook, tiling-bar, tiling-theme, tiling-disc, mc-host, persona-selftest, e2e): **14 PASS, 0 FAIL, EXIT 0**, `tiling-windows` PASS 227 s on the rerun. Last 20 lines of that run:
```
handover   PASS   116s
mc-scale   PASS    18s
watchdog-starved PASS    61s
tiling-windows PASS   227s
xp-run     PASS    14s
demo       PASS   263s
leak       PASS   477s
tiling-bar PASS   205s
tiling-theme PASS    19s
tiling-disc PASS    75s
playbook   PASS   473s
mc-host    PASS    23s
persona-selftest PASS   117s
e2e        PASS   290s
partial run: nothing is pushed
EXIT 0
```
  So no single full run is EXIT 0 on this head: the tiling-windows cell is a flake (file it as a new sh-NN if it repeats). `pgrep -fa 'chora --headless'` empty.

## Decisions to reverse
- **Beat 2 runs in the construct look, not mc.** The playbook session is the cube scene and the door is in every look (screencast-r2), so the stage starts it by the key `Super+Shift+Print` and reads `screencast.state`; the mc task card is not in this session. The yaml says `look: construct`. The mc card stays covered by tests/gate-screencast.sh mc.
- **Beat 4's way back is `open_desktop construct`, not `switch_look`**: `switch_look construct` would also give the eight xp face windows to construct and beat 5 (xp) would lose them.
- The stand-in wf-recorder (grim and ffmpeg) and the ACP helper stand-in are the gate's, not hardware: the owed hardware check of screencast-r1 item 1 and 2 stays. The voice LLM is the fake that picks the tool: a real LLM picking `open_desktop` from the sentence stays a hardware check (voice-look-r1).
- No plugin code changed; no bug found in the shipped tools. Checker.close in demo/tour/tour.py is harness code.

## design/demo-playbook.md (on this branch only; the file is not in the code branch, so not changed here)
Row 2, "Exists today": `screencast door in every look (key Super+Shift+Print, screencast.* methods): the agent asks first through the question card, notice as the sign; the recorder is a stand-in in the gate (real wf-recorder owed on hardware)`; "Needs": `none (C0 only for the task card of beat 1)`.
Row 4, "Exists today": `voice tools switch_look and open_desktop (typed and spoken, gate step voice-look); the take runs it on the typed path with the fake LLM; tiling motion not asserted`; "Needs": `none`.
