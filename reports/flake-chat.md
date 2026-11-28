# flake-chat

## r1

Branch claude/flake-chat-r1, head 59f3e8c01 (base 275acd1e). Findings sh-49 and sh-50. Logs: media/2026-11-28/flake-chat-r1/.

### Counts (cell scripts run directly, as the merge-gate steps mc-sofa and xp-chat-idle call them; a `cargo build --workspace` loop beside, into a separate target dir)

| run | before | after |
|---|---|---|
| mc-sofa, 10 runs | 1 red (run 1: clock-chat "the clock moves from 612.85 to 430.85 as the chat opens", then remote-back and rooms-pill-status: the same three cells as t164c) | 0 red |
| xp-chat-idle, 10 runs, build load | 0 red | 0 red (build load plus 8 busy loops) |
| xp-chat-idle, 10 runs, build load plus 8 busy loops | 3 red with the sh-49 line (header Idle at 219 to 256 ms, Stop still grey in one), 1 red "the click on the field gave it no keyboard" | 0 red (same load, in the after run above) |

Full gate once: `tests/merge-gate.sh --jobs 2`, all steps passed, `docs` skipped (mkdocs not installed, docs unchanged). `pgrep -fa 'chora --headless'` empty at the end.

### sh-50: one root for the three cells

The host draws the chat and moves the word of the state pill clear of the panel in one transaction (`clear_of`), and emits `assistant.chat` only after it (`chat_announce`). mc reads the pill every few ticks (`learn_rooms`) and counts the chat as open only when that event comes. A read in between sees the moved word with the chat still "closed": `pill_left` jumps left, the header end and the clock with it (612 to 430), and mc then keeps that edge for as long as the chat is open.

The cell then failed inside its subshell with the chat open and the column hidden, so the next cells ran on that state: remote-back (no Super in the key list: the column is hidden) and rooms-pill-status (no Mute: the column is hidden). rooms-pill-status had started a host of its own in its subshell, which the gate never killed: the chora-assistant left behind.

- Red: `624c7303c` unit test (mc with the chat node on its output and the word moved, no event yet: the header end must stay), red on head.
- Fix: `350cdc747` `read_pill` asks for the node `hud-chat` on the output before and after the read; present at either ask, the chat counts as open and only a badge may move the edge. The transaction is atomic, so a word that moved between two asks that both found no chat cannot exist.
- Cell: `59f3e8c01` a red cell closes the chat and brings the column back before the next cell; the two cells that start a host end it on any exit (trap). No sleep added (sleep-ratchet unchanged at 778).

### sh-49: the 200 ms bound was the cell's fault

The product is honest: the send sets Working and Stop at once (unit test `a_send_shows_working_and_stop_at_once_until_the_helper_answers_xp_busy` holds). The cell's 200 ms included the spawn of choractl for the inject and for each dump, 200 ms on a loaded host. In the reds the send had not arrived at 219 ms (Stop grey) or the dump ran before it (Stop accept at 256 ms). `113892564`: the cell polls the dump until Working and Stop show, and asserts that the fake voice had not written its first state yet (new `.works` file of tests/fake-voice.py, written before the state goes out): a state wait, no time bound, the claim "the send alone makes it busy" kept.

### Not reproduced

The "click on the field gave it no keyboard" red (1 of 10 under heavy load) is another race of the cell's start (the chat field takes the keyboard late) and is not fixed here; no finding id yet.
