# screencast-r1 (playbook beat 2, "Start the screencast from the task card")

## r1

Base 56ee05d5, head a075b3ed0 on claude/screencast-r1 (6 commits: the feature, docs, the PKGBUILD line, the gate poll fix).
Diffstat: 21 files, +734 -10. New: `flavors/shared/screencast.sh`, `crates/chora-kit/src/screencast.rs`, `plugins/chora-mc/src/screencast.rs`, `tests/gate-screencast.sh`, `tests/screencast-helper.sh`, `tests/fake-wf-recorder.py`. Changed: mc content kind `screencast`, `Look::Screencast`, mc exports and hits, merge-gate cell `screencast`, docs/configuration.md, PKGBUILD optdepends.

### What it does
- **Door** (`chora_kit::screencast`): `screencast.start` (privileged), `screencast.stop`, `screencast.state`, forwarded to the shared script `screencast.sh`, which owns the state (pid file in the runtime dir). Recorder: `wf-recorder` (neither it nor a harness encoder shipped for a live session: `choractl record` is headless-only with a stepped clock; wf-recorder is the wlroots standard and matches the portal stack in dist/portal).
- **Indicator**: a critical notice of chora-notify "Recording the screen" stands until stop (every look has chora-notify, so the sign is not per-look code); mc's card also says "Recording the screen" in the accent. The script refuses to start without a notice server: no recording without the sign.
- **Task card** (mc content kind `screencast`, defined in mc.yaml, no default rule so no column changes): title, state, door Start/Stop. Start asks the first helper (`voice agent agent_say`); the helper asks through the existing question card (hud-card) and on yes calls `screencast.start`. Stop is immediate. Key `Super+Shift+Print` (stop while recording, else ask), voice stop = `screencast.stop` as a plugin tool.

### Cells (tests/gate-screencast.sh, in merge-gate as `screencast`)
offer, ask (Start records nothing, the question card stands), no (nothing records, no file, no sign), yes (recording runs, file grows, card and notice are the sign), stop (click on Stop: ffprobe duration 3.4 s to 4.4 s, sign gone), key (Super+Shift+Print ends a second recording, 0.8 s file).
Green 3x alone (headless session 1280x800), plus once inside the full gate (21 s).
Red first: the cell was written against the gate infrastructure and run while the card did not exist (`no content screencast`, then `the card does not offer Start`); it was not committed red.

### Gate
`CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` on a075b3ed0, no --push: 71 PASS, 0 FAIL, `all steps passed; no --push, nothing is pushed`. `pgrep -fa 'chora --headless'` empty afterwards.
The first full run stopped at ratchets: my gate added 5 `sleep` lines to the sleep ratchet; replaced by `holds`/`until_ok` (commit a075b3ed0).

### What is still missing for beat 2
1. **No real wf-recorder here**: it is not installed and system packages are out. The gate uses `tests/fake-wf-recorder.py`, which records the real headless screen (grim, ffmpeg, 5 fps, fragmented MP4). It proves the wiring and the video validity, not wf-recorder on hardware (SIGINT end of file, 1080p60). Hardware check owed: `sh flavors/shared/screencast.sh start`, then `stop`, ffprobe the file.
2. **Helper is a stand-in** (`tests/screencast-helper.sh`, ACP): it asks permission and calls `screencast.start`. A real helper has its own permission system for the MCP tool call; whether it asks for `mc.screencast.start` depends on that helper, and `screencast.start` is only protected by the privileged flag (confined callers are refused). Voice-LLM start/stop (the privileged confirm of the voice agent, "stop recording" by voice) is exported and unit-checked (`only the start is privileged`) but not exercised end to end: no LLM in the gate.
3. **Key has no row in the mc key list** (the list is at its 21-row limit at 720 px; a 22nd row would break the layout cells). The notice and docs name it. Owner decision: which row to drop for it.
4. Only mc has the card, the key and the methods. Tiling, xp and construct do not export `screencast.*` yet (the kit module and script are shared, so it is one `methods()` line plus a door each); the sign (notice) already shows in every look.
5. The card is not on any default rule: beat 2 needs the demo config (or `region.put`) to place it, and beat 1's task list to hold it. State is read at click and method time, not polled: a recording started outside mc shows after the next click.
6. German strings for the card and key row are not done.

## r2 (the door in every look)

Base a075b3ed0 (r1 head), head 550dcb704 on claude/screencast-r2 (4 commits: red cells, the door and the words, docs; the last one on top of the red one). Diffstat: 29 files, +255 -57.
Red first: ca596fc6d (`tests/gate-screencast.sh LOOK` with the cells state, ask, no, yes, stop; red on `tiling.screencast.state is no exported method`).

### What changed
- One shared action: `System::Screencast` in `chora_kit::actions` (spelled `screencast`, in `in_every_look`, in the keysheet with the words "Record the screen" / "Bildschirm aufnehmen"). `perform` calls the Host hook `screencast`, whose default is `chora_kit::screencast::key(conn)`: Stop while a recording runs, else `ask` (agent_list of the voice agent for the first helper, `agent_say` with the task naming the client). No copy per look.
- tiling, xp, construct: `screencast.*` exported through `chora_kit::screencast::methods()` and answered with `screencast::answer`; the key `Super+Shift+Print` (tiling `MOD+Shift+Print`) is in tiling.yaml, xp.yaml, construct.yaml; tiling's `acts_in_tiling` accepts the action (it dropped it first: `the binding MOD+Shift+Print is dropped`).
- mc: `Look::Screencast` is gone; mc uses the same `System::Screencast` and overrides the hook with its card door; the ask is `kit::screencast::ask`. The mc key list stays at 21 rows (no row, PM 12-04).
- German: `Word::Screencast{Title,Idle,On,Start,NoAnswer,Notice}` (Word::Stop and NoHelper reused) for the card, door and notices; the notice of the script and the key row were German already or are now. mc.yaml's card has no title any more, so the Word applies.
- construct's key list has the row of the new action; xp's key list groups it with the other system keys.

### Cells (tests/gate-screencast.sh [mc|tiling|xp|construct], in merge-gate step `screencast`, 83 s)
state (screencast.state answers recording false), ask (the key asks, the question card stands, nothing records), no (nothing records after No), yes (records, file grows, notice is the sign), stop (ffprobe duration > 0, notice gone). mc keeps its six cells.
Green 3x alone for all four looks (12 of 12) and once in the full gate.
Note: in tiling the capture is slow (grim over llvmpipe); the "file grows" wait is 40 s there (160 quarters), the video was 0.8 s to 16 s.

### Gate
`CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` on 550dcb704, no --push: 71 PASS, 0 FAIL, EXIT 0, last line `all steps passed; no --push, nothing is pushed` (doors PASS 390 s, acts PASS 1820 s, screencast PASS 83 s, e2e PASS 278 s). `pgrep -fa 'chora --headless'` empty afterwards. Unit tests of kit, mc, tiling, xp, construct green; clippy clean.

### Still missing for beat 2
1. Real `wf-recorder` on hardware (r1 item 1, unchanged: the gate uses the grim/ffmpeg stand-in).
2. The helper is the stand-in `tests/screencast-helper.sh`; a real ACP helper's own permission prompt for `screencast.start` is unchecked (r1 item 2).
3. The card is on no default rule; beat 1's demo config must place it. State is read at click and method time, not polled (r1 item 5).
4. No clickable door in tiling, xp, construct (key and methods only; the card is mc's). Not needed for beat 2, which starts from the mc card.
5. The playbook runner (demo-playbook lane) must call `screencast.start` of the look that has the focus; the helper stand-in names the client from the task text.
