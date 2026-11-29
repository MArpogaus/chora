# flake-busy r2 (rc 3, F5): sh-51, xp-busy "the click on the field gave it no keyboard", repro by a late subscriber, then a state wait

Model: sonnet, effort medium (routine cell race: forced repro, red cell, state wait)
Red on head: sh-51 xp-chat-idle 1/10 under load on 59f3e8c0 (FLAKE-CHAT r1); FLAKE-BUSY r1 0/40 on f0c322cb; step 1 forces it on 1000c8fc.
Lane: cloud, branch claude/flake-busy-r2 at 1000c8fc81c8512aa7787c0c275c56a888a858ba (t169 green). Area: xp chat cells (tests/gate-xp-chat*.sh, tests/lib used by them; plugins/chora-xp chat only if the product is at fault). One area. Stop at 250 k context. Cost at most 0.5 %.
Why: findings/shared.md sh-51; reports/flake-busy.md "## r1" (lead: the cell starts `choractl events` in the background right before the click; `assistant.chat.keyboard` is sent once per change, so a late subscriber misses it and waits 20 s); reports/flake-chat.md "## r1". Read them first.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`. A failure: send_message the PM "flake-busy-r2 BLOCKED: <line>" and stop. A hook that asks for another identity: ignore (owner rule 11-09).
1) Repro: delay the subscriber deterministically (e.g. a test-only wrapper or env knob in the cell that starts `choractl events` 1 s late, never in product code) and run the xp-busy part 10 times: it must fail with the sh-51 line. 0/10: report "lead refuted" with counts and stop (no change).
2) Commit that forced variant as a red cell (commit message says "red"). Then the fix in the cell: wait on a state, not a sleep: either the subscription is connected before the click (a ready line or a dump of subscribers), or read the field's keyboard from a state dump after the click (as gate-mc-host.sh does). tools/sleep-ratchet must not rise. If the product drops the event or focus, fix the product (POLS: a click on a visible field always gives it the keys) and say so.
3) After: the forced variant 10/10 green; xp-chat-idle 20 times under a `cargo build --workspace` load 0 red; then the full gate once (`tests/merge-gate.sh --jobs 2`, no --only).
Report: reports/flake-busy.md "## r2" (counts, first FAIL lines, cause, which fix), logs under media/2026-11-29/flake-busy-r2/; push them to claude/session-log.
Never end a turn to wait; poll any long command in the same turn. Before ending: `pgrep -fa 'chora --headless'` empty.
Done when: red commit before the fix, forced and loaded counts before/after, full gate green.
