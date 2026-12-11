# demo-cards: helper and question cards speak plain words, never calls, paths or command lines (rc 11, F7; dj3a-2 MAJOR, dj3b-20, dj3a-9, dj3a-16, dj1-14, dj2-8; ~0.5 %)

Model: sonnet, effort high
Red on head: dj3a-2 red on d7b662316 (take r1 beat 3, 23.9-24.6 s f717-f739 and 32.5-34.3 s f975-f1029: the cards show `construct.cube.open {"faces":4}` and the whole chromium command line with /opt/pw-browsers paths and --no-sandbox).
Base: 076f9684a35b7129ffcbae63812a091d141f5edf (dev)
Command: the red check you add (step 1), then the full take `BIN=target/debug python3 demo/playbook.py` (never `--beats N` alone for later beats); red = the new check red or any RED line.
Steps:
1. Red first, own commit: a check on every card text of the take (assistant card, question card): no JSON, no dotted method name, no absolute path, no --flag; plus a chora-assistant unit test of the text builder. Red on the base.
2. Fix in plugins/chora-assistant (card.rs, chat/dialogue.rs or where the task text is built): a plain task line ("Open a cube with four faces", "Open the browser"); details stay in the log. Then dj3a-9, dj3a-16, dj1-14 (card fade at least 150 ms), dj2-8 if they are card text or card motion; else leave them.
Read: reports/demo-judge.md "## r3a" rows dj3a-2, dj3a-9, dj3a-16 and "## r3b" row dj3b-20; findings/demo.md rows dj1-14, dj2-8; plugins/chora-assistant/src/card.rs, chat/dialogue.rs; media/demo-judge-r3a/ frame of dj3a-2.
Done when: the new check red on the base and green after, the full take 9 PASS, landed on dev, the rows closed in findings/demo.md with the take frame, reports/<lane>.md on claude/session-log, message to the PM.
Context: stop at 150 k.
