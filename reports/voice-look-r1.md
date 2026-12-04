# voice-look-r1 (voice look switch, playbook beat 4)

## r1

- Base 56ee05d5, head 56f9d63c (claude/voice-look-r1, pushed). One feat commit, one lane.
- Diffstat: 8 files, 536 insertions, 10 deletions. New: crates/choractl/src/look.rs (plan, parse, words, 7 unit tests), tests/gate-voice-look.sh. Changed: crates/choractl/src/mcp.rs (tools `switch_look`, `open_desktop`, runner, 1 unit test, builtin count 16 to 18), tests/gate-handover-matrix.sh (paths vlook and tlook), tests/merge-gate.sh (step `voice-look`), docs/api.md, services/voice/src/prompt.md.
- Design: the two tools are built-in tools of `choractl mcp`, so the voice agent loads them like any tool, and any MCP agent has them. They call the shipped switch, `window.give` of the owner of each window (the switch of Super+Alt+1 to 4 and `choractl give`); nothing of the switch is duplicated and the key path is unchanged. `switch_look(look)` gives every window of the other looks to the look, `open_desktop(look)` the focused window alone. Each moved window is polled until the scene says the look owns it (3 s); a window that does not arrive is a tool error that names it, so no window is lost unseen.
- Honest state: an unknown look, a look that does not run (`clients.list`), no focus and no window each answer a sentence ending "nothing moved", and nothing moves. The voice prompt tells the assistant to say what the answer says in one short sentence and never to claim a switch that the answer does not report.
- Red first: the unit tests (7 in look.rs, 1 in mcp.rs) were run red before the code (8 failed, 0 passed on the skeleton). The red commit could not be committed alone: the pre-commit clippy (-D warnings) refuses the unused skeleton, so tests and code are one feat commit (rule: a test in the commit). The gate cells were not run red separately; without the tools the fake LLM's call is answered `no tool`, so the window stays and the cell reads gap.
- Cells (cells vlook and tlook of tests/gate-handover-matrix.sh, run alone by tests/gate-voice-look.sh through ONLY, 34 s; the full matrix does not run them, its 387 s cap is untouched):
  - voice (real chora-voice, fake ASR, LLM, TTS of tests/battle/w16-fakes.py): mc to tiling "open a tiling desktop" (open_desktop), tiling to xp "switch to xp", xp to construct "back to construct", construct to mc "go to mission control" (switch_look): 4 of 4 pass, window arrived, focus kept, no surface lost.
  - text (`chora-voice ask`, the typed question, same LLM and tools): construct to tiling, tiling to xp, xp to mc, mc to construct: 4 of 4 pass.
  - 3 runs of the 8 cells: 3 green (8 of 8 each, 33 to 34 s).
- Counts: cargo test -p choractl 44 pass; -p chora-voice 257 pass (1 doc test).
- Gate: `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --push) on 56f9d63c: 71 PASS, 0 FAIL, 0 SKIP, last line "all steps passed; no --push, nothing is pushed" (EXIT 0); step voice-look PASS 34 s; matrix PASS 346 s; e2e PASS 280 s. `pgrep -fa 'chora --headless'` empty at the end.
- Decisions you may want to reverse:
  - The tools carry no `privileged` flag: the person who says "open a tiling desktop" asked for it, and a spoken "Shall I ...?" would break the take of beat 4. The core still wants `methods.call` and `methods.privileged` on the `voice-mcp` grant for the `window.give` they call, as `window.give` by voice did before (the cells grant both). docs/api.md says so.
  - The split of the two tools (all windows, the focused window) is my reading of the brief; both take the same four names and the aliases of look::parse (mission control, media center, windows xp, tiled).
- Still missing for beat 4:
  - The LLM's choice of the tool from the utterance is the fake LLM's script, not a real model: the cells prove utterance, ASR, tool call, switch, no lost window; a real run needs a hardware check with a live LLM that "open a tiling desktop" picks open_desktop (the prompt now names the four utterances).
  - "Show it" (Hyprland motion on the new tiling desktop) is the look's own business and not asserted here; the caption of the playbook and demo/playbook.yaml (none exists) are not part of this lane.
  - The assistant's confirmation "in its costume" is the LLM's one sentence over the existing HUD and chat; no costume-specific phrase table was added. A pre-built answer per look would be a small follow-up if the owner wants fixed wording.
  - No cell for a look that does not run (unit test only: `nothing_moves_and_the_sentence_says_why`).
