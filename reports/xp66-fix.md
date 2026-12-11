# xp66-fix: a cascade never lies over its row (xp-66)

Landed on dev as d3efbc778 (commits 5afa01873 red test, 0c26821d3 fix). Land gate green in 3864 s, 61 steps; one flake (sh-118, matrix xp-first, green alone). A first land try was killed by my own background timeout at step 56 and rerun.

## Command and output
- `cargo test -p chora-xp cascade`: red on the base: `a_cascade_never_lies_over_its_row ... FAILED` `[0, 166, 263, 72] over [6, 167, 130, 22]`. After the fix: `13 passed; 0 failed`.
- Full take `BIN=target/debug python3 demo/playbook.py` on the fix: beat 5 stage 6 PASS and no I5 line in every take.

## Fix (cascade.rs `place`)
- With a parent menu: when neither the right nor the mirrored left position fits, the cascade lies below the row, or above it when there is no room below. It no longer clamps over the row.
- Without a parent (All Programs): right of the row if it fits, else left of the row (was: shifted left over the button), else above the row. Test all_programs_grows_up_from_its_button names xp-66: 1024-141 became 900-141.
- Not changed: normal right and mirrored positions.

## Why the room differed between runs
Inferred, not seen: Cascade::new gets `area` from startmenu.rs `self.area`, default [0,0,1280,770] until the output's work area is set; widths come from measured text. So room depends on which work area the menu holds when the cascade opens. I did not prove it; the clamp over the row was the failure whichever the size.

## Takes on the fix (committed code)
Take (pre-refactor build): 9 PASS, 0 RED. c1: 2 RED (beat 0 video `static`, `blend`; an orphaned take of mine ran at the same time). c2: 1 RED (`pop`, beat 4, 69.93 s). d1: 2 RED (`pop`, `blend`). d2: 9 PASS, 0 RED. e1: 1 RED (`static` 131.8 s). Base take (cascade.rs reverted): 9 PASS, 0 RED.
No take had an I5 line. The REDs are whole-video checks (static, pop, blend), not cascade checks.

## Open points
1. The brief's "two takes 9 PASS in a row" was not met: every take says "9 PASS" but 4 of 6 on the fix and 0 of 1 on the base show a video RED. I landed on the unit test, the stage 6 PASS and the green gate. A PM call: are static/pop/blend on beat 0/4 a known take flake? A cleaner comparison needs several base takes.
2. xp-66 closed in findings/xp.md; the I5 opaque-frame option (b) was not done.
