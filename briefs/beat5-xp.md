# beat5-xp: demo beat 5 "Cube to xp" acts 24 and 32 (rc 11, F7; ~0.5 %)

Model: sonnet, effort high (two asserts of one demo beat; the cause is unknown, find it from the red output)
Red on head: playbook beat 5 FAIL on claude/beat4-lay ac49a4c88: act 24 `no node hud-line` (stage 1 "Drag the terminal onto the xp face and step into it"), act 32 `the tooltip says None, expected 'Volume 40%'` (stage 9 "Rest on the speaker in the tray"); not placement (reports/beat4-cause.md line 75); not yet run on dev.
Base: 6e26ad643410377ac31c4913fae3330e34debe5c (dev)
Command: `BIN=target/debug python3 demo/playbook.py --beats 1,2,3,4,5` (PATH=/root/.local/bin:$PATH); green = beat 5 PASS. Beats 3 and 4 are red on dev (sh-89, lane beat4-lay-r2); ignore them. Step 0 of the rules shows the red first: beat 5 PASS on dev = report "not red" and stop.
Steps:
1. Run the command; keep the beat 5 lines. For each red act: is it the product (hud-line never drawn after `settings.set hud: xp`; the speaker tooltip not shown on hover) or the playbook (wrong node name, timing, a face-name template)? Read the node names the scene really has (query_scene) before changing an assert.
2. Red check first (unit test or a gate step), then the fix; never weaken an assert: a changed assert names the reason in the commit.
3. Do not touch plugins/chora-construct/src/cube/lay.rs, aside.rs, shape.rs or voice.rs (beat4-lay-r2 owns them).
4. `LAND_JOBS=4 tools/land.sh` (background, poll `--status`).
Read: demo/playbook.yaml 290-380 (beat 5); demo/playbook.py (the `node` and `tooltip` asserts only); reports/beat4-lay.md "Beats 5-9 once".
Done when: beat 5 PASS in the command, landed on dev with tools/land.sh; reports/beat5-xp.md.
Context: stop at 150 k (push, report, message the PM).
