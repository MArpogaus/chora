# xp66-fix: the Control Panel cascade must never lie over its own start menu row (rc 11, F7, xp-66; ~0.4 %)

Model: sonnet, effort medium
Red on head: xp-66 I5 red on d7b662316 (demo-take-r1 run 2, beat 5 stage 6 "Open the Control Panel": 'Control Panel' (xp-item-10) overlaps 'Accessories' (xp-menu-row-0-0), 'Help and Support' over 'Graphics', 'Run...' over 'System'); second sighting after beat0-cause on 93652763c; intermittent (run 3 green).
Base: d7b662316b9bf3df203ce9fe1c9a41e5ab24c16e (dev)
Cause: reports/xp66-cause.md (cascade.rs:276 `place`: the parentless branch `(rx + rw).min(right - w)` and the final `x.max(ax)` clamp can push the cascade back over the row it opens from)
Command: `cargo test -p chora-xp cascade` and then the full take `BIN=target/debug python3 demo/playbook.py` (never `--beats 5` alone: it breaks in stage 1, xp66-cause); red = a failing test or any RED line.
Steps:
1. Red first, own commit: a cascade.rs unit test that calls `place` with the menu at ax and no room on the right of the row (parent None and parent Some), asserting the cascade rect does not intersect the row rect. It must fail on the base.
2. Fix in `place` (option a of xp66-cause): when there is no room on the right, open on the other side of the row (XP behaviour), never over it; keep the other cases unchanged. Also find why the room differs between runs (cascade size known before its rows are laid out? output size?) and say it in one sentence; fix it if it is the real cause. Never lower or skip check I5, never mark the cascade opaque to hide it.
3. After: the unit test green, the full take 9 PASS twice in a row; land with `LAND_JOBS=4 tools/land.sh`.
Read: reports/xp66-cause.md; plugins/chora-xp/src/cascade.rs lines 260-310; plugins/chora-xp/src/startmenu.rs lines 700-720 and 1070-1090; findings/xp.md row xp-66.
Done when: the unit test red on the base and green after, two full takes 9 PASS, landed on dev, xp-66 closed in findings/xp.md, reports/xp66-fix.md on claude/session-log, message to the PM.
Context: stop at 150 k.
