# mc-chat (RC bar "the helper (mouse and keys)"; mc-75)

## r1

Lane: cloud, branch claude/mc-chat-r1, base 4dd478c86 (mc-volume-r1 head, holds mc-remote-r2). Step 0 green (`git fetch --unshallow`, `cargo check --workspace`, `--only ci-check`, `cargo build --workspace`). Head 0be953614, pushed.

| item | red | fix | gate cell |
|---|---|---|---|
| mc-75 MAJOR | c2837f59d | 0be953614 | gate-mc-remote `chat-enter` at 1280x800 and 1920x1080 |

### mc-75: what was red and what is now
Red on the head (cell chat-enter, c2837f59d): a line typed into the chat field, a click on the ink of the "Enter" label: the line stays in the field, `agent_say` never reaches the helper, atlas stays idle. The cause is not in mc: the label was only a word that the field painted (`SEND_KEY` in services/voice/chat/src/draw.rs) and the field window of chora-chat had no pointer at all (keyboard, input method and clipboard only), so a click did nothing but give the field the keyboard. The code is shared (every look that puts the field in a margin column), so the fix is there, not in chora-mc.

The fix (services/voice/chat, one area): the window binds the seat's `wl_pointer`; `Layout` keeps the box of the send key (`send`, only when the line has room for it, as before) and `Layout::on_send` tells whether a point is on it: the word, the 12 px of room for its mark before it, the whole first line of 28. A left press on it presses Enter in the session, exactly as Return does (a waiting question still holds the text; an empty field sends nothing). While the pointer is on it the field draws the hover mark of the other mc buttons, a 2 px bar 12 px left of the word from the top of its capitals, 10 high, in the text colour (pixels of the Mute hover bar in a capture: 2x10 in 217,212,201 at word x - 12). Not the label's own colour: mc's buttons keep their word and show only the bar. Unit test `the_send_key_of_a_field_in_the_column_is_a_button_with_a_hover_mark` (hit box, mark pixels with and without hover, no key on a full line); chora-chat 43 tests green. Return is unchanged (it is the same `Key::Enter` path).

Cell chat-enter asserts, in this order, at both sizes: Super+a opens the chat; a typed line shows as bright ink in the field; the label's ink box is found in a capture (tests/chat-ink.py: the field by its hairline, the rightmost word of its first line; at least 20x8 px) and clicked at its centre, not at a layout x; `agent_say` count rises; the helper row says `working`; the capture after has no bright ink left of the label (the field is empty); a second line sent with Return also reaches the helper; with the pointer moved off the label and a third line typed there is no mark; moving onto the label shows a mark (at least 6 bright pixels in the 8 columns left of the label, none at x - 13, so 2 px wide), moving away removes it.

### Captures (1280x800 and 1920x1080; red on c2837f59d with the fixed chora-chat swapped for the red build, fixed on the head)
In media/mc-chat-r1/ on claude/session-log (the yellow square is the pointer of the capture tool):
- red-typed-{size}.png: "first line" in the field, before the click.
- red-clicked-{size}.png: after the click on "Enter": the line still in the field, atlas idle, no mark (`agent_say` count 0).
- fixed-typed-{size}.png: the same before the click, on the head.
- fixed-clicked-{size}.png: after the click: the field empty ("Write to Atlas"), atlas `working`, "You: first line" in the chat; the pointer is still on the label, so its mark shows.
- fixed-hover-{size}.png: a third line typed, the pointer on the label: the mark left of "Enter".

### Gate
`CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --push, no --only), detached, on 0be953614: EXIT 0, 88 steps PASS, no flake, gate wall 6179 s. Last lines:

```
e2e-1      PASS   175s
e2e-2      PASS   106s
gate wall: 6179 s
all steps passed; no --push, nothing is pushed
```
Every look's chat cell ran with the changed field: mc-remote (chat-enter, chat-esc), mc-host, hud, chat-keys, xp-helper, tiling and construct looks, all PASS. The red-first step passed (the red commit c2837f59d comes before the fix). `pgrep -fa 'chora --headless'` is empty.
