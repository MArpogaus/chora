# xp66-cause: why start-menu submenu rows lie over Control Panel in beat 5 (read-only; rc 11, F7; xp-66; ~0.4 %)

Model: opus, effort medium, because start_lane needs a cause before an 18th playbook brief and it is open whether the product (a submenu left open) or the I5 box read is wrong
Red on head: playbook beat 5 stage 6 "Open the Control Panel" red on dev d7b662316: `RED I5: on VIRTUAL-5 'Control Panel' (xp-item-10) overlaps 'Accessories' (xp-menu-row-0-0)`, also Help and Support / Graphics and Run... / System (findings/xp.md xp-66).
Base: d7b662316b9bf3df203ce9fe1c9a41e5ab24c16e (dev). Read-only: no commit to chora.
Cause: reports/beat0-cause.md line 12 (first seen there; no analysis yet).
Command: `BIN=target/debug python3 demo/playbook.py --beats 5` (PATH=/root/.local/bin:$PATH; stop leftover headless and chromium processes first).
Scope: at the red stage, what is shown (frames, the I5 boxes and which surfaces they come from)? Real XP SP2 (owner 12-08 "xp strict"): the All Programs cascade opens only while the pointer rests on All Programs and closes when the pointer moves to the right column, so Control Panel is never covered when clicked. Name the cause with file:line: product (submenu left open, or the playbook opens it), or the check (I5 reads boxes of a shut or hidden menu). Give the smallest fix as a design of at most 30 lines with its red check. Never lower or skip I5; no `known=`.
Read: findings/xp.md row xp-66; demo/tour/tour.py 150-175 (BOX_CHECKS); grep -n "Control Panel\|All Programs" demo/playbook.py; grep -rn "menu-row\|cascade" plugins/chora-xp/src | head -20.
Done when: reports/xp66-cause.md on claude/session-log with the cause and the design; message the PM.
Context: stop at 120 k.
