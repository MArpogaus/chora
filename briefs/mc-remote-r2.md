# mc-remote-r2 (narrow the mc-65 keyboard hold to a Programs-door start; full gate EXIT 0 on one head)

Model: sonnet, effort high (same worker as r1, warm context; mc focus rules touch several gates)
Checked: reports/mc-remote.md mc-remote-r1 open points: the hold costs keyboard users their first keys after any launcher start (PM to narrow); gate never EXIT 0 on one head (cube..e2e not run on 39d9d52fc); mc-66 not reproduced (cell programs-click guards it). Vision card: chora-mc "remote and mouse are a full second path"; KISS, POLS.
PM decision (21:50 UTC): POLS for keyboard users wins. A window started by Super+Space or any keyboard launcher start gets the keyboard at once, as on every desktop. The page keeps the keyboard (Return hands it over) only when the start came through the Programs door (pointer click or remote Down/Return on the door). The way out for a remote stays XF86Back (r1 remote-back).
Red on head 39d9d52fc: after Super+Space and a launcher start of foot, typed keys go to the page, not into foot.
Lane: same branch claude/mc-remote-r1, head 39d9d52fc. Stop at 250 k context.
1. Red cell (gate-mc-remote): Super+Space start of foot, type `echo ok` + Return at once, the text reaches foot. Commit red.
2. Fix: record the start origin (door vs key) and hold the keyboard only for a door start; foot-keys stays green for the door path. Revert the follow-up cell edits that are no longer needed (acts "a window opens", doors f1-free) to their pre-r1 form where the keyboard path applies.
3. Full gate `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --push, no --only), one run EXIT 0 on the final head; detached with setsid nohup, poll it in the same turn, never end a turn to wait. A red cell that passes alone and is in findings/shared.md sh-52..62 or cube co-81a is a known flake: rerun alone 3x and name it.
Report: reports/mc-remote.md "## mc-remote-r2" (red sha, fix sha, cell, gate line); findings/mc.md mc-65 row note; send_message the PM (at most 5 lines) with the head sha.
Done when: the keyboard-start cell red then green; foot-keys, doors-keys, chat-esc, programs-click green; one full gate EXIT 0 (or only named flakes) on the head; report pushed.
Rules: as r1 (push claude/mc-remote-r1 and claude/session-log only; owner identity on every commit; no attribution lines; never --no-verify; no system packages; never a bare git stash). Before ending: `pgrep -fa 'chora --headless'` empty.
