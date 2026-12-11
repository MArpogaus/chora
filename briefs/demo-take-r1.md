# demo-take-r1: the demo take on dev d7b66231, frame sheets and the MP4 as an Artifact (rc 11, F7; ~0.5 %)

Model: sonnet, effort medium
Red on head: none (a recording run; it fixes nothing). The take counts only if trunk-watch finds d7b66231 full green (the PM checks).
Base: d7b662316b9bf3df203ce9fe1c9a41e5ab24c16e (dev)
Cause: reports/xp66-cause.md (a full take on this head: 9 PASS, 0 FAIL, no RED line; `--beats N` alone breaks, beats need the earlier state)
Command: `BIN=target/debug python3 demo/playbook.py` (PATH=/root/.local/bin:$PATH; stop leftover chromium on target/demo-browser first); green = `playbook: 9 PASS, 0 FAIL`, no `playbook: RED` line.
Steps:
0. `git fetch --unshallow`, `cargo build --workspace`. A missing tool: send_message the PM "demo-take-r1 BLOCKED: <line>" and stop.
1. Run the command once. Paste the summary and every RED line. A RED: do not fix; run once more and say if it repeats.
2. Frame sheets of the MP4 at 2 fps (ffmpeg tile, 1280x720 frames scaled to 320x180, 6x5 per sheet, timestamp burnt in), each jpg under 500 KB.
3. Publish one private Artifact page "chora demo take r1" (load artifact-design and artifact-capabilities first; plain page; assets capability): the MP4 (at most 19 MB; re-encode if larger), the sheets as assets, the summary and captions.json spans as a table. Send its URL.
4. No commit on dev, no product or test change. Media never in git.
Read: demo/playbook.py 1-60 (how a take runs, where the MP4 lands); reports/xp66-cause.md.
Done when: the summary, the sheets, the Artifact URL; reports/demo-take-r1.md on claude/session-log (text only, URL inside); send_message the PM at most 5 lines.
Context: stop at 120 k. Before ending: `pgrep -fa 'chora --headless'` empty.
