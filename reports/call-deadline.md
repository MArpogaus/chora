# call-deadline

## r1

Lane claude/call-deadline-r1 (ar-1, MAJOR). Base 670e79d09 (56ee05d5 plus the
merge of claude/autonomous-dev-session-3w-i33pg7), head e365974ec.

Commits: 95a91dd54 test (red: `cube::turn` waited 3 s for a silent peer),
e365974ec fix.

Diffstat: 11 files, +102 -24 (kit conn.rs +24, cube.rs, tests/call_deadline.rs
new, nine plugin and service sites, tools/copies.toml +10).

Change: `Conn::call_method(client, method, params)` in crates/chora-kit/src/conn.rs
over `call_within("methods.call", ..)` with one constant `CALL_DEADLINE` = 800 ms
(below the 5 s `RESERVATION`, documented on the constant). Each site keeps its own
error path: it logs or notices what failed (`client.method: err`) and returns; no
window moves. The host Bridge error now reads `<client>.<method>: <err>`.

Call sites before -> after: 11 plain `call("methods.call"` -> 0 (kit cube.rs list and
turn; construct camera.rs snap; mc rooms.rs card_rect, agent.rs chat_with and
chat_close, mic.rs press_mic; assistant voice.rs voice_call, chat/host.rs voice;
voice chat opener.rs open and door). `grep -rn 'call("methods.call"' crates plugins
services` now finds only choractl (admin client, out of scope) and a kit test
(fake_core.rs, allowed in the row).

Ratchet: tools/copies.toml row "methods.call without a deadline" at max 0 over
crates/chora-kit, plugins, services (allow crates/chora-kit/tests/); a planted
`call("methods.call"` made cut-check print FAIL.

Test: crates/chora-kit/tests/call_deadline.rs (peer sleeps 3 s): the call errors
under 1 s, and a later `output.list` on the same connection gets its answer.
Red on 95a91dd54 (3.28 s), green 3x on head (3.00 s each, the fake peer's sleep).
`cargo clippy --workspace --all-targets` clean.

Note: voice methods now also fail after 800 ms (`voice_call` serves the assistant's
tool calls); if a voice method legitimately takes longer, it needs its own
`call_within`, not the plain call.

Gate: `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` red-first .. last-words PASS
in the full run, then `cube` FAIL ("co-81a: Alt+Escape did not stand back", cube.log
line 76; construct cube cell, a timing flake, not in the changed code path). Rerun
alone: `cube` PASS 194 s. The steps after it, run in one `--only` list (pull .. e2e,
35 steps): all PASS, nothing FAIL. `pgrep -fa 'chora --headless'` empty.
Gate EXIT 0 equivalent across the full run plus the rerun; no --push.

## r1b

PM defect: services/voice client.rs `ANSWER` is 1 s for the agent's wait on the
core, but chat/host.rs `voice()` gave up at 800 ms, so a 0.9 s agent answer
counted as failed in the chat although the voice side had sent it (a retry could
send twice).

Base e365974ec, head db1533538. Commits: red test (host.rs
`an_agent_answer_inside_its_bound_is_not_a_failure`: fake peer answers after
900 ms; failed on e365974ec), db1533538 fix.

Fix: `Conn::call_agent(client, method, params)` over `call_within` with one kit
constant `AGENT_DEADLINE` = 1500 ms (ANSWER + 500 ms, below the 5 s reservation),
documented beside `CALL_DEADLINE` in crates/chora-kit/src/conn.rs. Its callers are
the calls to the voice agent: chat/host.rs `Bridge::voice` and assistant
voice.rs `voice_call`. Other peers keep `call_method` (800 ms). The copies row is
unchanged (call_agent does not match a plain `call("methods.call"`).

Test: the host test red on e365974ec, green 3x on head (0.90 s each); call_deadline
tests green; clippy clean.

Gate: full `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2`, no --push, one run:
"all steps passed", 0 FAIL (cube PASS 199 s this time, so the r1 flake did not
recur). `pgrep -fa 'chora --headless'` empty.
