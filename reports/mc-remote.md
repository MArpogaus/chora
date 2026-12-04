# mc-remote (RC 2, vision "remote is a full second path"; mc-46)

## r1

Lane: cloud, branch claude/mc-remote from 17d9a798. Step 0: `git fetch --unshallow`, `cargo check --workspace` green. The merge of origin/claude/autonomous-dev-session-3w-i33pg7 was already up to date. Gate (`tests/merge-gate.sh --jobs 3 --only pre-commit,ci-check,build,test,clippy,keys,chat-keys,doors,mc-paths,mc-sofa,mc-handover,matrix,layout`) on dac835dd: all 13 cells PASS ("partial run: nothing is pushed" as for a subset). Branch pushed at dac835dd.

| item | red | fix | test | gate cell | capture |
|---|---|---|---|---|---|
| mc-46 MAJOR | 7b40a523 | 28a22452 | cell remote-back; unit tests `back_leaves_a_window_for_its_page_and_home_goes_first`, `the_keys_of_a_remote_are_bound_and_need_a_claim` (mc), `only_a_window_manager_grabs_the_listed_media_keys_without_a_modifier` (core, now lists the two keys) | mc-sofa (remote-back) | before-mc-46-remote-back.png, after-mc-46-remote-back.png |

### Cause and fix

The grab API did not allow it: a key without Ctrl, Alt or Super needs `input.grab-any` or has to be one of `MEDIA_KEYS`, which had no XF86Back and no XF86HomePage. So the smallest core change was needed:

1. Core (`crates/chora/src/ipc.rs`): `MEDIA_KEYS` has `XF86Back` and `XF86HomePage`. Same rule as the other media keys: only an unconfined window manager with a claim grabs them without a modifier; any other client and every other plain key still need Super, Ctrl, Alt or `input.grab-any`. The unit test of the list has both keys; `docs/api.md` names them.
2. mc: new action `back` (`Look::Back`). Default bindings `XF86Back: back` and `XF86HomePage: {scene: agenda}` (`mc.yaml`). With a window that holds the keyboard on the shown page, `back` gives the keyboard to the page node (`keyboard_to` with `plain_turn`, as after a plain turn): the page keeps the keyboard, the next Left, Right or Escape turn or go back, Return gives the window the keys again. On a page it is one step back as Escape. `XF86HomePage` is the existing scene binding to the first page, and the page holds the keyboard after it. Both keys are grabbed with the claim (`needs_claim` now looks at the key: `XF86Back`, `XF86HomePage`, besides drag and volume), so mc without `--manage-windows` grabs none, as for the volume keys.
3. No other plain key is taken from a client (POLS): terminal-keys of mc-paths stays green.
4. Docs: `docs/configuration.md` mc `order` item (the two keys) and the actions list (`back`); the key list skips the `back` row (Esc already says "Back one step"); `XF86HomePage` joins the chords of the agenda row; the full-list count test went from -1 to -3 (alias and skipped row).

### Test

Cell `remote-back` of `tests/gate-mc-sofa.sh` (chora-mc `--manage-windows`, a foot window with the app id mcremote): the window page has the keyboard, XF86Back, still on that page, Left turns it; the page of the window again, XF86HomePage goes to agenda, Right then turns to morning (the page holds the keyboard). Red 7b40a523 on the old tree: "after XF86Back the page does not hold the keyboard, Left does not turn it", twice. Green on 28a22452, twice, and in the merge gate.

First tried in gate-mc-paths terminal-back: that gate starts mc without `--manage-windows`, so mc has no claim there and the core refuses the key; its 6-times-Right walk also races the foot window of the terminal page (it takes the keyboard when it maps) and is flaky on this machine, before and after. Not changed; the cell went to the sofa gate, which runs as the persona and the TV do.

### Note

`state.get` names `mc` as holder both when a page node and when a window of mc has the keyboard (`focus.state`), so the cell checks the behavior (Left turns the page) and not the holder.

### Open

- nit: a page reached by a plain turn onto an app scene whose window maps late (the terminal page) hands the keyboard to the window as it maps; a second Right of a remote is then lost. Pre-existing; the XF86Back of this round is the way out now.
- The page of a window does not say how to type into it (Return) nor does the key list name XF86Back; not built (PM to rule, as in mc-p2-fix).

## PM review r1 (2026-11-20, PM is not the builder)
Range: 17d9a798 (mc-p2-fix, in train 85)..dac835dd, 10 files +142 -16. Core: crates/chora/src/ipc.rs adds XF86_Back and XF86_HomePage to MEDIA_KEYS (11), with the unit test listing both.
Checks: red 7b40a523 (gate-mc-sofa remote-back) first; `step_back` takes the keyboard from a window only when the chat is closed, else `back()`; `needs_claim` keeps both keys behind --manage-windows; unit tests back_leaves_a_window..., the_keys_of_a_remote_are_bound...; keys.rs count -3 (two aliases).
- rv-1 MINOR: in mc a laptop's XF86Back now goes to mc, not to the focused browser (no history back in a browser window under mc). Acceptable for the remote path of the vision; known issue line. Backlog MCR-R1.
- rv-2 NIT: the key list does not name XF86Back or XF86HomePage (aliases). Backlog MCR-R2.
- rv-3 NOTE: +1 eprintln (main.rs step_back), house style of mc; the lint-down list must count it (lint-down train after t85).
Core change is two keysyms in a whitelist with a test; a PM review suffices (no new IPC, no security surface beyond the media-key rule D-record already covers).
Verdict (computed): no open MAJOR: MERGE-OK dac835dd (contains 17d9a798); train 85.

## mc-remote-r1 (swarm-7 rows mc-65 to mc-68; lane claude/mc-remote-r1 from 670e79d0)

Gate cells: the new `mc-remote` step (tests/gate-mc-remote.sh, persona hands, a private session each). Captures: media/2026-12-04/mc-remote-r1/.

| id | red | fix | cell | capture |
|----|-----|-----|------|---------|
| mc-66 | none: green on head (3afbbbf33) | none | programs-click at 1280x800 and 2560x1440@2 | mc-66-programs-click-2560x1440at2.png |
| mc-65 | 7a3585941 | b25063086, 3607104b2 (give key keeps the keyboard), 6ce205526 (not beside `--output`) | foot-keys | mc-65-foot-page-plain-arrows.png, mc-65-after-left-overview.png |
| mc-67 | 61f4458f9 | 00053bb5f | chat-esc | mc-67-chat-after-page-click.png, mc-67-chat-closed-by-escape.png |
| mc-68 | 14a28066d | 22d322d9b | doors-keys | mc-68-down-programs-marked.png, mc-68-volume-marked.png |

mc-66 not reproduced: a real pointer click on Programs (look, then act.py click in capture pixels) opens the fuzzel at 1280x800, 2560x1440 scale 1, 2560x1440@2 and `--max-side` 800 and 1280, at the centre and both corners of the hit; the door hit is exactly the word. The process stands 0.3 s after the click, and the box is drawn within about 1 to 3 s on llvmpipe with two sessions, so a persona that looks 0.27 s after the click (act.py has no settle wait, swarm-7 state note) sees the page unchanged. Not harness scale. Cause left open: harness timing; the cell guards the path.

mc-65: the page of a window that the launcher started (no scene started it) now keeps the keyboard as after a plain turn: Left, Escape, Up and Down act on the page and never reach the program, the key list names the plain arrows, Return gives the window the keyboard. Cost: typing into a program right after a launcher start needs one Return first (a keyboard user loses the first keys); for the PM to confirm or to narrow (e.g. only a start by the Programs door). The Right arrival of the terminal page (r3 kitchen) was already right (terminal-turn green). Follow-ups on the full gate: the give key keeps the keyboard with mc for the window that the core focuses (`gate-handover-virtual` mc key cells), beside `--output` the page keeps no keyboard (mc-first of gate-join-keys), cells of mc-sofa remote-back, doors f1-free and acts "a window opens" now press Return or expect no focus on the window first.

mc-67: a click on the page took the keyboard from the chat field, nobody held it; the page now takes it on that click and Escape with the chat open asks the host to close it.

mc-68: Down goes to the first door when the page has nothing more to scroll, then on; Up back; Return acts like a click; Left and Right set the volume on the Volume door; Escape or a page turn leaves; the door shows the hover mark.

Gate: the full gate run on the final lane head did not complete in one run: runs on 6ce205526 and before stopped at red steps that were then fixed (virtual mc key cells, mc-first, doors f1-free, acts a window opens); then --only red-first,identity,pre-commit,doors,virtual,matrix,mc-paths,mc-sofa,mc-column,mc-handover,launcher-mc,mc-remote all PASS on 9897cfb84, acts PASS alone on 39d9d52fc (238 pass, 1 known red). The steps from cube to e2e did not run on this head (not a flake: not run). Lane head 39d9d52fc.

## mc-remote-r2 (narrow the mc-65 keyboard hold; lane claude/mc-remote-r1, head f1ee113f0)

PM decision 21:50 UTC: a window that Super+Space or any keyboard launcher start opens has the keyboard at once; only a start through the Programs door (click, or Down and Return on the door) leaves it on the page until Return.

| step | sha | cell |
|------|-----|------|
| red | d6207a101 | foot-typing (gate-mc-remote): Super+Space start of a program, text typed at once reaches it; red on 39d9d52fc, the page held the keyboard |
| fix | f1ee113f0 | foot-typing green; foot-keys now starts through a click on the Programs door and stays green |

mc notes the start of the door (`door_start`, a minute) in `door()` and clears it in `run` (any other start); `adopt` keeps the page keyboard only for the window that comes within that minute, only where plain keys turn the page. Reverted to the pre-r1 form: acts "a window opens" (mc look and planted sound act), doors f1-free, mc-sofa remote-back, and the three unit tests that r1 changed. Kept from r1: the give-key and keep_keys follow-ups (door path), the not-beside-`--output` rule.

Gate: `tests/merge-gate.sh --jobs 2` on f1ee113f0, no --only, EXIT 0 in one run (every step PASS, no flake). foot-keys, foot-typing, doors-keys, chat-esc and programs-click green in the mc-remote step.
