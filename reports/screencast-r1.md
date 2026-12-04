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
