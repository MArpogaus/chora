# rebase-t175

## r1

Lane `claude/rebase-t175-r1`, from 9be27cade (t175 head, F7 demo rc 1).
Head: **ff7a87630**. Full gate `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2`
(no --push): 91 PASS, EXIT 0, 5847 s, no flake rerun needed.
All four branches are kept, each merged with `git merge --no-ff`.

| branch | sha | merge commit | resolved |
|---|---|---|---|
| beats24-r1 | d7d1627f | 0b3eeae25 | playbook.py: `in_repo()` call params and the window click stage; test_playbook.py: pending beats 1,6,9; merge-gate.sh: xp-drop text plus the playbook step text |
| morning-r1b | e0acb981 | 000f68197 | playbook.py: `REPO` next to `CELL_SECONDS`, `cell_errors`, `run_cell`, `in_repo`, services check; test_playbook.py: pending 6,9; merge-gate.sh: mc-morning text |
| settings-dark-r4 | fcf6ae034 | 7c740c163 | 11 files: kit shared.rs doc; choractl mcp.rs (switch_look and set_setting both); api.md; configuration.md (bindings row of the head); copies.toml rows of both; mc config.rs (wcag contrast plus the dark test); tiling main.rs (setting.changed, 25 events, `Tiling::adopt_system` keeps `play()` under the clippy line limit); xp display.rs (no cube toggle: the head has one cube; the dark check box); playbook.py (setting step and assert); test_playbook.py (pending 9); merge-gate.sh; cells-all.txt regenerated |
| burn-effect-r3 | da7a8730 | c904b5dd4 | playbook.py (faded, answered, start with setting, recording, notice, video; stop() ends services and started clients); test_playbook.py (no beat pending); merge-gate.sh effects text; construct and mc main.rs event lists (27 and 24 entries); tiling wm.rs both unit tests; cells-all.txt |

Fix commits (each after a red run):
- 6a8ece750 test_morning: its Tomorrow fixture was dated 2026-12-05, red when the clock reached that day (not caused by a merge).
- d3e6d809e beat 7 pressed Alt+Escape after beat 6 had already stood back (mode use, expected navigate).
- c23f77187 choractl `the_builtins_keep_their_names...`: 20 builtins since both tool sets merged (red cell `test`).
- 9d27df5ea cylinder cell runs beats 7,8 alone: beat 7 keeps its Alt+Escape, beat 6 ends stepped in (Return).
- 06b7207f4 beat 9 starts with geometry.despawn (the cylinder hid the burn from the capture) and carries the I2 known note.
- ff7a87630 beat 9 in the full session: chora-voice of beat 4 and the fake voice agent both answered, the helper got no answer. The take ends chora-voice first (`Services.drop_voice`), the stage declares the voice-mcp disconnect (I14).

Playbook now: 9 PASS, 0 PENDING, 14 stages known (I2).
Note: the commit hook asked for the identity noreply@anthropic.com; ignored per owner rule 11-09, author and committer are Marcel Arpogaus.
`pgrep -fa 'chora --headless'` empty.
