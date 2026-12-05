# Swarm 7 (2026-12-04, build 670e79d0, snapshot sha in /tmp/persona-round/sha)

Standing haiku persona swarm, lane claude/swarm-7-r1 (run only, no product or test code). Personas: haiku
subagents driving tests/persona/act.py only, 12 per wave, 3 per look, 1280x800 and one run per look at
2560x1440@2 (logical 1280x720). Feedback: feedback/2026-12-04-swarm7-w1-*.md; captures: media/2026-12-04/swarm-7/<run>/.
Haiku reports are leads; every BLOCK/MAJOR lead got one sonnet capture re-check (table "Re-check").

## wave 1 (12 personas, binary 670e79d0; nothing new merged on claude/autonomous-dev-session-3w-i33pg7 since)

Run notes (all limits and one lane fault, stated plainly):
- round.sh allows 2 sessions at once (hard-coded), not 4; 6 batches of 2.
- Personas hit the 20-look cap after 31 to 45 actions: almost none did the 10 free break-things actions. Next wave: fewer goals, more free actions.
- `round.sh smoke` failed on tiling ("the checker saw no action": no check/history.jsonl after one `move`); the brief's smoke (`begin` + `check.py end smoke`) ran. Not investigated further (no code changes).
- CONTAMINATION by this lane: the frame probe (`chora-probe live`, a Wayland client) ran inside each session during the persona run. Its window is the "coloured square that changes colour" and the "CHORA-PROBE page" the personas saw, and it took focus in w1-hacker (Return lost) and w1-beginner/ricer (an "empty pane"). Those leads are harness-caused (HARNESS below). Wave 2 must run the probe outside the persona window or not tile it.
- w1-hacker: the persona gave its report after I had stopped its session; its first look at its notes was lost for 8 min (stall). Checker output of all runs: I6 contrast breaches on xp (3.3 to 3.9 against 4.5), I1/I2/I3 on tiling/construct ones; counts in feedback captures breaches.jsonl. Not triaged this wave.

### Re-check (sonnet, capture by capture)

| lead | run/capture | verdict | known/new |
|---|---|---|---|
| Notepad opens late as terminal | erika/005,008 | HARNESS (foot stand-in; probe window) | - |
| My Documents: config-file jargon in message | erika/014 | CONFIRMED | new (xp-49 is the old text) |
| Maximise warps window | pixel/006-008 | NOT SEEN (mid-frame minimise/restore animation wedges) | - |
| Window lost after dragging title onto taskbar | murat/021 | CONFIRMED | new |
| Start>Terminal titled "foot" | murat/009 | CONFIRMED | known xp-20 |
| Terminal vanished after right-click | beginner/006 | HARNESS (probe tile) | - |
| No mouse way to close a tiled window | beginner/005 | CONFIRMED | new (near ti-14) |
| Lock key does nothing | ricer/020 | HARNESS (lock-session ran per calls.log) | known co-57 |
| Return ignored in terminal | hacker/005 | HARNESS (probe took focus) | - |
| Programs click opens different things; XTerm pick no window | kitchen/010-012 | CONFIRMED | known sh-44, sh-47, mc-44 |
| Esc does not close the All-keys overlay | nurse/017 | CONFIRMED | new (cf. sh-15, co-71) |
| Super+F12 draws an empty TESTS drawer in the user key list | nurse/019 | CONFIRMED | new |
| Launcher text about 13 px at 3 m | lowtech/002 | CONFIRMED (partly) | new |
| Writer entry (not installed) starts silently | lowtech/004 | CONFIRMED | known mc-44 |
| Lock panel gone after one click | demo/017 | HARNESS (8 s stand-in) | known co-57 |
| XP faces look alike, only the label tells | cricer/018 | CONFIRMED | new |
| Coloured square | ricer/001, beginner/004 | HARNESS (probe window) | known co-58 |
| Helper "Hello" (every look) | 12 runs | HARNESS (stand-in atlas) | - |

### New findings by severity (check-backed by the capture re-check)

| # | Look | Finding | Rating | Note |
|---|---|---|---|---|
| N1 | xp | window dragged onto the taskbar disappears, taskbar button stays, not recoverable in the cap | MAJOR | murat/021; lost window (xp-31 covers Super+D only) |
| N2 | tiling | no mouse way to close a tile (no title bar, button or menu) | MAJOR | beginner/005; keys list says Super+Shift+C; RC mouse path |
| N3 | xp | "No file manager ... file_manager in chora-xp.yaml" is shown to the user | MINOR | erika/014 |
| N4 | mc | Escape leaves the All-keys overlay (steps back a page instead) | MINOR | nurse/017 |
| N5 | mc | Super+F12 offers a TESTS drawer in the user's key list and shrinks the terminal | MINOR | nurse/019 |
| N6 | mc | launcher text about 13 px real, small at 3 m | MINOR | lowtech/002 |
| N7 | construct | the four empty XP faces look the same | COSMETIC | cricer/018 |

Unchecked leads (haiku only, not rated): screenshot gives no feedback in every look (11 runs), volume click only toggles mute (9 runs, no level control), xp window drag/minimise shows skewed mid-frames (3 runs, animation), construct Super+Alt+N moves no window (explorer, cricer), construct drag leaves a ghost outline (explorer/015), tiling Super+Shift+Escape no feedback, tiling F5 types "~", terminal text clipped/wrapped. Not yet matched against findings/*.md.

### Performance (chora-probe live, 4 x 300 frames while the persona acted; 2 sessions at once on 4 CPUs; the probe itself is a client window)

| run | look | res | frame mean min | worst p99 | worst max | chora RSS start to end |
|---|---|---|---|---|---|---|
| erika | xp | 1280x800 | 18.6 | 102 | 199 | 149 to 176 MB |
| murat | xp | 1280x800 | 18.1 | 28 | 40 | 146 to 168 |
| pixel | xp | 2560x1440@2 | 18.6 | 31 | 190 | 192 to 233 |
| ricer | tiling | 1280x800 | 29.7 | 1002 | 1017 | 145 to 190 |
| beginner | tiling | 1280x800 | 38.5 | 225 | 268 | 145 to 201 |
| hacker | tiling | 2560x1440@2 | 66.5 | 297 | 425 | 178 to 287 |
| kitchen | mc | 1280x800 | 19.5 | 53 | 521 | 161 to 185 |
| nurse | mc | 2560x1440@2 | 19.5 | 73 | 703 | 195 to 193 |
| lowtech | mc | 1280x800 | 19.3 | 43 | 591 | 160 to 163 |
| explorer | construct | 1280x800 | 21.1 | 91 | 194 | 167 to 223 |
| demo | construct | 2560x1440@2 | 21.6 | 50 | 219 | 200 to 370 |
| cricer | construct | 1280x800 | 20.9 | 98 | 172 | 160 to 255 |

Hitches over 50 ms exist in every look (a finding by the brief). Worst moments: tiling ricer p99 1.0 s (action around the layout swap, steps 10-14), tiling frame mean 30 to 66 ms (xp, mc, construct sit at about 19 to 21 ms): the tiling session, with waybar and swaybg as extra clients, runs about twice as slow per frame; mc max 520 to 700 ms in three runs (page turns or launcher, cause not pinned); construct RSS grows 55 to 170 MB in about 3 minutes (demo 200 to 370 MB). Caveats: two sessions share 4 CPUs and the render is llvmpipe, so absolute values are high; the tiling and mc-max findings need a quiet single-session re-measure (tests/battle/frame-p99.sh for tiling) before a rating. Rated as leads: tiling frame cost MAJOR (lead), mc 500 ms hitch MAJOR (lead), construct RSS growth MINOR (lead).

### Triage
`python3 triage.py` over the 12 files: 12 swarm7 files, 98 findings (status new); no MISSING UX; HIGH NO CHECK: the lock leads (cricer, demo), both HARNESS above.

### Known vs new
New and confirmed: N1 to N7. Known and seen again: xp-20, co-57, co-58, sh-44, sh-47, mc-44.

Stop line (wave 1): context of this lane near its 250 k limit after wave 1 and the probe contamination to fix; state for a next round: start a new lane from 670e79d0 or later; run the probe in a separate session, not inside the persona session; fewer goals per persona (2) and 25 free actions.

## r2 harness and quiet re-measure (lane claude/swarm-7-r2, binaries 670e79d0 plus test-only commits)

Harness (tests/persona and tests/battle only):
- `round.sh smoke` on tiling: red cause found. The checker of an action is a process of its own (act.py `check`): it waits for a quiet scene (tiling's hint chip holds it 8 s) and writes check/history.jsonl, but the smoke read the file right after `act.py move`. Fix: the smoke waits on `checks.pending` (as the next input does) and then reads the history; since one `move` hands no window over, `check.py end T7` fails by its rule, so the smoke asks for a verdict line instead of a pass. Smoke now green on all four looks (xp prints its known I6 contrast breach 3.27:1, xp-tray clock).
- Frame probe: `tests/battle/frame-look.sh` (new): LOOK=tiling|xp|mc|construct, a session of its own, 3 windows, scripted workload (Alt+Tab plus layout swaps / start menu / launcher / desktop keys, one step per 0.7 s) while `chora-probe live` is the only extra client; prints p-line and chora RSS per run. Red check `tests/persona/frame-look-check.sh` (red while the script is missing, green with it; also asserts no persona probe use). The persona session no longer needs a probe window; round.sh `probe` stays for T5 only.

Quiet re-measure: one session alone on the container, 1280x800, 3 runs per look, 6000 frames (about 2 to 3 min) each, scripted workload above.

| look | run 1 mean/p99/max ms | run 2 | run 3 | chora RSS start to end (MB) |
|---|---|---|---|---|
| tiling | 30.2 / 148 / 172 | 30.1 / 147 / 175 | 29.8 / 147 / 173 | 193 to 197 over 3 runs (169 to 202 inside) |
| xp | 21.1 / 35 / 68 | 21.0 / 35 / 73 | 20.3 / 32 / 50 | 147 to 150 |
| mc | 19.2 / 27 / 61 | 21.0 / 28 / 59 | 18.9 / 25 / 115 | 170 to 164 |
| construct | 22.3 / 30 / 48 | 22.7 / 31 / 50 | 22.4 / 30 / 53 | 202 to 199 |

Ratings of the three leads (quiet numbers):
- tiling p99: MINOR. 147 ms p99 and 173 ms max, steady over 3 runs, mean 30 ms (others 19 to 23). The 1.0 s of wave 1 is gone without the second session and the probe window. The workload swaps the layout every 0.7 s (far beyond real use); the 10 ms extra per frame sit in the tiling session (waybar and swaybg are extra clients). No hitch over 175 ms.
- mc max: MINOR to none. 59 to 61 ms in 5 of 6 runs, one 115 ms; the 520 to 700 ms of wave 1 did not reproduce (it was two sessions on 4 CPUs plus the probe window).
- construct RSS: none. Flat at 198 to 202 MB over about 8 minutes of workload; the 55 to 170 MB growth of wave 1 does not reproduce with this workload (it came with persona actions: helper, windows, looks), so it stays a lead for the waves' RSS column.
No MAJOR: no ledger row with `open: PM`.

## r2 wave 1 (12 haiku personas, binary 0e7a2dcb = product 670e79d0, round.sh sessions, probe not in the persona session)

Aim: xp-50/ti-58 neighbours (taskbar, drag, mouse close), 2 goals plus 25 free actions per persona. Feedback: feedback/2026-12-04-swarm7-r2-w1-*.md (12 files, 94 haiku findings, all status new).

HARNESS FAULT FOUND BY THE RE-CHECK (this wave's pointer leads are void): act.py reads click/move/drag positions as pixels of the LAST CAPTURE and scales them by 1/scale. The personas looked at the default 800 px capture (scale 0.625) but gave logical coordinates (y=784 on a 500 px image), so every pointer action landed 1.6x off or was clamped to the screen edge. That produced the "dead" Start rows, the taskbar/tray clicks that opened Date and Time, the bar clicks on the wrong tag, the dead drags and the dead Keys/Apps clicks (checked in hacker 009-011, cricer 014-015, pixel 004-005, explorer/demo drags; I reproduced Start > Terminal "doing nothing" by hand with the same mis-scaled click). The first re-check rows that called Start/Run/Apps/Keys clicks CONFIRMED were taken at face value and are withdrawn; ti-1/ti-3/xp-6/xp-36 stay fixed. Fix pushed (891058e9, test-only, red test first): act.py now stores the capture size and refuses a point outside it ("outside the last capture WxH ... use look --max-side 1280"); test tests/test_act_pointer.py. Wave 2 personas look at `--max-side 1280`.

### Re-check (sonnet, capture by capture) of what survives
| lead | run/capture | verdict | known/new |
|---|---|---|---|
| Start/Run/Apps/Keys/taskbar/tray/drag/bar-tag clicks (about 25 leads, 9 runs) | many | HARNESS (mis-scaled pointer) | void |
| Notepad opens a black terminal "Untitled - Notepad" | pixel/014 | HARNESS (stand-in) | xp-4 family |
| "Cannot open thunar" balloon on My Computer / My Documents | pixel/012 | CONFIRMED (thunar absent on host) | known xp-49 |
| Date and Time window ignores Escape and Alt+F4 | cricer/015-020 | CONFIRMED (keys) | new xp-51 MINOR |
| mc Foot page swallows Left/Escape, hint row gone | kitchen/004-007 | CONFIRMED | new mc-65 MINOR |
| mc launcher entry that fails starts nothing, no message | lowtech/006-012 | CONFIRMED | new mc-64 MINOR (cf mc-44) |
| terminal typing lost after a page turn | kitchen/013-015 | LEAD (click before it was mis-scaled; not rated) | - |
| overview terminals on no face when stepping in | explorer/004-018 | CONFIRMED | new co-82 MINOR |
| black first cube frame | demo/002 | CONFIRMED | known co-9 |
| cube turn invisible | explorer, demo | NOT SEEN (4 faces share one wallpaper) | nit |
| launcher text small | lowtech/003 | CONFIRMED | known N6 |
| yellow square | demo/006 | HARNESS pointer marker | co-14 family |

New check-backed findings: 3 (xp-51, mc-64, mc-65, co-82 = 4 rows; all MINOR; no BLOCK/MAJOR). Rows in findings/*.md with `open: PM`.

Performance: not measured in the persona runs by design (probe moved to tests/battle/frame-look.sh, quiet numbers above).
Binary sha for the persona runs: 0e7a2dcb1 (HEAD before the act.py fix).

## r2 wave 2 (4 of 12 personas run, binary 0e7a2dcb = product 670e79d0; act.py fix 891058e9 in the persona tool; looks at --max-side 1280)

Run: erika and murat (xp 1280x800), beginner (tiling 1280x800), ricer (tiling 2560x1440@2). With valid pointer coordinates the xp-50/ti-58 neighbours behave: title-bar drag, minimise/restore, X close, taskbar right-click close and taskbar-edge drop all worked (xp-50 not reproduced: the window stays visible above the taskbar). The mc personas (kitchen, nurse) were prepared but not run: the lane reached its context limit (stop rule, see below). Feedback: feedback/2026-12-04-swarm7-r2-w2-{erika,murat,beginner,ricer}.md.

### Re-check (sonnet) summary
HARNESS: ricer first Keys/Apps clicks on the empty HiDPI desktop (later clicks work, beginner's work), murat's "double-clicks" (two single clicks 3 s apart). NOT SEEN: ricer "ghost panel" (it is the magnified window), taskbar-edge window loss (xp-50). Known again: mc-64 family (LibreOffice Calc starts nothing: murat 009/010, erika 004-006, beginner 004-006; the Calc VM cause), xp-49 thunar balloon, ti-7 fullscreen hides bar (by design), ti-54 small grey foot and key list clipped at 1280x720, xp-4/xp-25 Notepad is a terminal.

| # | Look | Finding | Rating | Row |
|---|---|---|---|---|
| W1 | xp | tray volume popup covered by the helper chat bubble (murat/024) | MINOR | xp-52 |
| W2 | xp | Help says "also works with the mouse", then Alt+Tab (erika/023) | COSMETIC | xp-53 |
| W3 | tiling | Looks button: picker "Move this window to", one row "No other look is running" (beginner/013) | MINOR | ti-59 |
| W4 | tiling | drag in a terminal selects text, only Super+drag moves (beginner/015) | MINOR | ti-60 |

New check-backed: 4 (wave 1: 4, wave 2: 4; all MINOR or COSMETIC, no BLOCK/MAJOR). Rows in findings/*.md with `open: PM`.

## r2 stop line
Context limit of the lane (about 250 k) reached after wave 2 with 4 of its 12 personas; the stop rule "two waves in a row under 3 new" did not trigger (4 and 4). State for a next round: new lane from claude/swarm-7-r2 (891058e9 or later; merge-gate EXIT 0 was for 0e7a2dcb1, the act.py commit 891058e9 is test-only and not gated); run waves with the fixed act.py and `look --max-side 1280` in every persona prompt; the mc, construct and remaining tiling personas of wave 2 are unrun. Perf: use tests/battle/frame-look.sh (own session), numbers above; construct RSS growth stays a lead for persona runs.

## r3 wave 2 (finish of r2 wave 2: 8 haiku personas, binary 891058e9 = product 670e79d0, round.sh sessions, `look --max-side 1280`, fixed act.py)

Run: mc kitchen (1280x800), nurse (2560x1440), lowtech (1280x800); construct explorer, demo (1280x800), cricer (2560x1440@2); tiling hacker (1280x800). Feedback: feedback/2026-12-04-swarm7-r3-w2-*.md (7 files; xp pixel not run). Re-check: one sonnet pass over the captures (leads 1-9).

| # | Look | Finding | Rating | Row |
|---|---|---|---|---|
| R1 | mc | Programs click opens nothing (lowtech 002/003/009, nurse 002); gate mc-2 says it works, so harness pointer is suspected | MAJOR (unconfirmed) | mc-66 |
| R2 | mc | Escape does not close the Atlas chat (lowtech 005-008) | MINOR | mc-67 |
| R3 | mc | arrows-only user cannot reach launcher or volume (kitchen 001-003, 007, 009) | MINOR | mc-68 |
| R4 | mc | ghost text for about 40 ms after a page turn / Super+N (nurse 012, lowtech 022) | COSMETIC | mc-69 |
| R5 | construct | terminals vanish after stepping into the cube at 2560x1440@2 (cricer 003/005/006) | MAJOR | co-83 |
| R6 | construct | Super+C / Super+T do nothing with a full-screen terminal focused (demo 004/005/023, explorer 004/005) | MAJOR | co-84 |
| R7 | tiling | narrow panes after layout swaps show a split duplicated prompt (hacker 023-025) | MINOR | ti-61 |
| R8 | tiling | "Next layout" tooltip stays over editor line 1; Listening pill over a pane (hacker 014/023/025) | COSMETIC | ti-62 |

Known again (not counted): Writer/XTerm/launcher entry starts nothing, no message (nurse 004-007, lowtech 011, demo 015-018: mc-64 family); Terminal page raw "[B[A", Escape stuck (kitchen 017-021, MAJOR: mc-65 family, Up/Down reach the shell as raw escapes); cube face 1 black (cricer 004: co-9); drag steps into a face (explorer, demo: co-34 design); helper answers "Hello" = HARNESS stand-in voice; "lowtech chat lost on reopen" NOT SEEN.
LEAD, not rated: nurse lock page (009/010, 021-023): a navy "CHORA-PROBE" page, the capture cannot show a lock layer, so "keys pass through the lock" is not established (check T4:lock passed).

New check-backed: 8 (mc-66..69, co-83, co-84, ti-61, ti-62; 2 MAJOR, 3 MINOR, 3 COSMETIC...). Rows in findings/*.md with `open: PM`.
Performance: not measured in persona runs (see r2 quiet numbers).
Binary sha: 891058e9 (persona tool), product 670e79d0.

## r3 wave 3 (4 of 6 personas ran, binary 891058e9 = product 670e79d0)

Run: murat3 (xp 2560x1440), nurse3 (mc), beginner3 (tiling), explorer3 (construct 2560x1440). erika3 (xp) and pixel3 (xp) were queued on the 2 session slots by 6 simultaneous starts and their subagents gave up the wait: not run (next wave starts them first, at most 2 agents at once). Feedback: feedback/2026-12-04-swarm7-r3-w3-*.md. Re-check: one sonnet pass over the captures.

| # | Look | Finding | Rating | Row |
|---|---|---|---|---|
| S1 | tiling | Looks picker stays open after outside click / workspace switch (beginner3 016-018) | MINOR | ti-63 |
| S2 | tiling | full-screen tiled terminal has no close control, right-click shows nothing (beginner3 014/015) | MINOR | ti-64 |

Known again: construct terminals 2 and 3 on no face, only in Tab switcher (explorer3 011/012/022, MAJOR: co-83/co-82), Super+T / Super+C no visible effect with a terminal focused (explorer3 005-010, 014/015: co-84), UXTerm from the launcher opens nothing (nurse3 021/022: mc-64).
HARNESS: lock stand-in covers nothing and takes no keyboard grab (murat3 009-011, nurse3 004: the r3 wave 2 lock lead is explained); helper "Hello".
NOT SEEN: murat3 skewed outline / ghost on restore (mid-animation frames 0.25 s after the click, settled frames clean), "closed Notepad stays in taskbar" (never closed), "right-click removes the window" (the preceding minimise).
LEAD (not rated): screenshot via power menu: grim and notify-send fired but no toast in 011 (no notification daemon on tiling?); lock click lands on page 2 with no panel in nurse3 005 (may be harness focus).

New check-backed: 2 (ti-63, ti-64; both MINOR; no BLOCK/MAJOR). Wave 2 had 8 (with 2 MAJOR), so the stop rule (two waves in a row under 3) has not triggered.
Performance: not measured in persona runs. Binary sha 891058e9.

## r3 wave 4 (erika4 and pixel4, xp 1280x800, binary 891058e9 = product 670e79d0; at most 2 agents at once, foreground slot wait)

Feedback: feedback/2026-12-04-swarm7-r3-w4-*.md. Re-check: one sonnet pass (captures taken within 0.3 s of an action do not count).

| # | Look | Finding | Rating | Row |
|---|---|---|---|---|
| X1 | xp | tray volume slider drag closes the popup (erika4 010-012) | MINOR | xp-54 |
| X2 | xp | drag on the 1-3 px left border moves the window instead of resizing (pixel4 009/010), maybe harness edge pixel | MINOR | xp-55 |

Known again: LibreOffice "ended without a window" (erika4 003-005: mc-64/xp-49 family), Screenshot balloon is the only feedback (LEAD MINOR, shows the saved path). COSMETIC, as on real XP, no row: window dragged partly off-screen has no buttons, window under Clippy, window under the taskbar. NOT SEEN: "3 s" tray popup and workspace switch (the capture came 0.27 s after the click, the next one 5 to 7 s later: latency not bounded). Tray clock contrast I6 breach: known.

New check-backed: 2.

## r3 stop line
Stop rule reached: waves 3 and 4 gave 2 and 2 new check-backed findings (under 3 twice in a row; wave 2 gave 8). Wave 2 of the r2 round is complete (7 of its 8 unrun personas ran in r3 wave 2; mc, construct, tiling all run; xp pixel ran in wave 4). Product unchanged since 670e79d0 (only test commits 891058e9 and older), so the same sha was used throughout.
State for a next round: (1) harness: act.py has no frame-settle wait, so captures 0.27 s after an action read animation frames as defects; a persona rule "wait 1 s before the look" worked in wave 4; round.sh queues cost a lost wave when 6 starts run at once (never more than 2 persona agents). (2) The lock stand-in covers nothing and takes no keyboard grab, so lock leads cannot be judged (HARNESS). (3) Open for the PM: co-83, co-84, mc-66 (MAJOR), plus 13 MINOR/COSMETIC rows with `open: PM`. (4) Performance not re-measured; quiet numbers in "## r2 harness and quiet re-measure".

## r4 wave 1 (Erika xp, Murat mc, haiku, 1280x800, `look --max-side 1280`, settle wait in act.py)
Build: test-build c802b2d52 = session head 9be27cade + t176 shas d9475eef7, 3884f9ed3, f1ee113f0, b0cab8136, local only. 3884f9ed3 and f1ee113f0 conflicted in tests/merge-gate.sh only and were merged with `-X ours` (no product hunk touched; PM accepted). Harness: c27493414 on claude/swarm-7-r4 (look waits for two equal frames 100 ms apart, max 1.5 s; lock goals not judged). Feedback: feedback/2026-12-05-swarm7-r4-w1-{erika,murat}.md (7 and 10 haiku findings). Each persona did 2 goals and a partial free batch (Erika about 45 actions, Murat 21; not the full 25 free actions).

| lead | look | haiku | sonnet re-check of the capture | row |
|---|---|---|---|---|
| volume only toggles mute, no level by mouse | mc | high | CONFIRMED (008, 010, 011) | mc-72 MAJOR |
| LibreOffice Writer: no window, no sign, no message | mc | high | CONFIRMED feedback gap, start failure not visible | mc-73 MINOR |
| no mouse way back from the terminal window | mc | high | PARTLY: not full screen, Programs still works | mc-74 MINOR |
| no sign a clicked program is starting | mc | medium | CONFIRMED, minor (capture at 1.2 s) | folded in mc-73 |
| Calc "Starting libreoffice" balloon over 20 s | xp | high | CONFIRMED as observed, cause unproven | xp-56 MINOR |
| drag of maximised title does nothing | xp | medium | not a defect from the capture, XP restores | xp-57 COSMETIC |
| Notepad black terminal, no menus, no Save | xp | high | HARNESS (stand-in foot window) | none |
| taskbar button looks pressed; Clippy over maximised | xp | low | NOT CONFIRMED / minor, nothing covered | none |
t176 fixes seen: mc-65 typed text: Murat's goal 1 ran in foot; typed text was not judged separately (not covered this wave). co-83, co-84, ti-65: not aimed at yet (construct and tiling in wave 2).

Performance (tests/battle/frame-look.sh, own session, 1 run, 3000 frames, build c802b2d5): xp mean 19.8 / p99 29.1 / max 73.9 ms, RSS 150 to 152 MB; mc mean 19.1 / p99 25.4 / max 56.8 ms, RSS 172 to 166 MB. Same as r2 quiet numbers; no hitch over 74 ms.
New check-backed findings this wave: 5 (mc-72 MAJOR, mc-73, mc-74, xp-56 MINOR, xp-57 COSMETIC).

## r4 wave 2 (ricer tiling, explorer construct, haiku, 1280x800, same build c802b2d5 = test-build c802b2d52)
Feedback: feedback/2026-12-05-swarm7-r4-w2-{ricer,explorer}.md (6 and 9 haiku findings; both personas used up the look budget, the free batch was partial).

| lead | look | haiku | sonnet re-check | row |
|---|---|---|---|---|
| keyboard focus after step out/in goes to another terminal | construct | high | CONFIRMED (007, 012, 013) | co-85 MAJOR |
| stepped-out view frozen on a stale frame | construct | medium | CONFIRMED (008 = 011) | co-86 MAJOR |
| windows lost after step in (co-83) | construct | high | NOT CONFIRMED: both windows and taskbar entries present (019); face 4 is an empty desktop by the cube mapping | fix holds |
| Super+C opens the cube, does not close (co-84) | construct | low | CONFIRMED on this build (017 = 018); the persona sent lowercase "super+c", so a key-name effect is not ruled out | co-84 not shown fixed, see below |
| click outside the launcher does not close it | tiling | medium | CONFIRMED as behaviour | ti-66 MINOR |
| launcher open with stale query after a tag switch | tiling | medium | CONFIRMED, sequence unclear | ti-67 MINOR |
| launcher-started foot drawn flat, Super+Return foot padded | tiling | medium | CONFIRMED (persona named the wrong window) | ti-68 COSMETIC |
| keys after launcher close reach the wrong window (ti-65) | tiling | low | NOT CONFIRMED: keys reached the terminal (009) | ti-65 holds |
| layout label / focus move, Super+d, XTerm click, cube faint strip | both | low to medium | not re-checked | not rows |

co-84: on c802b2d5 (3884f9ed3 merged) Super+C, sent as lowercase "super+c", shows the cube, no helper, and a second press does not close it. Next round: repeat with the key as "Super+C" and check which key the shipped binding is before the PM calls co-84 failed.
Performance: not re-measured (construct and tiling frame-look not run this wave; r2 quiet numbers stand).
New check-backed findings this wave: 5 (co-85, co-86 MAJOR; ti-66, ti-67 MINOR; ti-68 COSMETIC). Wave 1 gave 5 too, so the stop rule does not hold yet.

## r4 wave 3 (Erika xp, Murat mc, haiku, 1920x1080, build c802b2d5)
Feedback: feedback/2026-12-05-swarm7-r4-w3-{erika,murat}.md (6 and 7 haiku findings; both about 50 actions, 18 looks).

| lead | look | haiku | sonnet re-check | row |
|---|---|---|---|---|
| chat: click on "Enter" label sends nothing | mc | high | CONFIRMED (004, 005, 007) | mc-75 MAJOR |
| Date and Time snaps back after a drag, Cancel dead | xp | high | CONFIRMED (013-015) | xp-59 MINOR |
| My Computer: toast names thunar / a yaml file | xp | high | CONFIRMED wording only; missing file manager is the harness | xp-58 MINOR |
| dialog dragged to the bottom drawn over the taskbar | xp | low | CONFIRMED (018) | xp-60 MINOR |
| Clippy answers "Hello" | xp | high | HARNESS (stand-in atlas) | none |
| chat stays open after Escape | xp | medium | NOT CONFIRMED (log cannot tell Escape from reopen) | none |
| no mouse way back to home from a started program | mc | high | known family (mc-3 fixed, mc-74), not a new path | none |
| Esc Close drops typed text | mc | low | inferred, reopened field not captured | none |
| small text at 3 m, double start, key hint wording | mc | medium/low | not re-checked | not rows |
mc-65 (typed text stays on the page): the chat field took the typed text (004) and Murat's program text went to the program, so no stray key was seen; not a full check of the fix.
Performance: not re-measured (r4 wave 1 numbers stand).
New check-backed findings this wave: 4 (mc-75 MAJOR; xp-58, xp-59, xp-60 MINOR). Waves 1 to 3: 5, 5, 4.

## r4 wave 4 (beginner tiling, demo watcher construct, haiku, 1920x1080, build c802b2d5)
Feedback: feedback/2026-12-05-swarm7-r4-w4-{beginner,demo}.md (6 and 8 haiku findings; about 58 and 47 actions).

| lead | look | haiku | sonnet re-check | row |
|---|---|---|---|---|
| Apps button opens the "Looks" box | tiling | high | CONFIRMED (002) | ti-69 MAJOR candidate |
| keys list mixes desktop/tag wording | tiling | medium | CONFIRMED (007), no "workspace" seen | ti-70 COSMETIC |
| text typed while stepped out is dropped | construct | medium | CONFIRMED (009) | co-87 MINOR |
| Super+Return / Terminal row do nothing, Super+T works | construct | low | CONFIRMED (002-004) | co-88 COSMETIC |
| Super+C does not toggle the cube closed (co-84) | construct | medium | CONFIRMED with capitalised "Super+C": 3 presses, 005 = 006 = 007, clock 00:12 | co-84 stays open on c802b2d5 |
| stepped-out view frozen | construct | high | CONFIRMED again (clock 00:12 in 005-007) | co-86 (known) |
| windows lost after drag and step in | construct | high | NOT CONFIRMED: windows on face 4, the drag turned the cube | none |
| launcher drops the last letter | tiling | medium | NOT CONFIRMED (cursor ambiguity) | none |
| other low leads (highlight stays, locale warning, overhang) | both | low to medium | not re-checked | not rows |
co-84: with the key written "Super+C" the first press opens the cube view (face 1 of 4) and presses 2 and 3 change nothing; no helper opens. Not shown fixed on the test build.
Performance: not re-measured this wave.
New check-backed findings this wave: 4 (ti-69 MAJOR candidate; ti-70, co-87, co-88 MINOR/COSMETIC). Waves 1 to 4: 5, 5, 4, 4.

## r4 stop line
Stop: context budget of the lane (about 250 k) is near, not the stop rule (waves gave 5, 5, 4, 4 new, never under 3 twice). Harness: c27493414 on claude/swarm-7-r4 (settle wait, lock goals skipped). Build: test-build c802b2d52 (local only). Open for the PM, all `open: PM`: MAJOR mc-72, mc-75, co-85, co-86, ti-69 (candidate); co-84 not fixed on the test build (Super+C shows the cube, no helper, no toggle); MINOR/COSMETIC mc-73, mc-74, xp-56..60, ti-66..68, ti-70, co-87, co-88. Held: co-83 (windows present after step in), ti-65 (keys reach the terminal after the launcher closes). mc-65 not fully checked. State for a next round: perf only measured for xp and mc (wave 1); personas used their look budget before the free batch in construct, so a next round needs co-84 and co-85 repeated on the t177 head; construct and tiling frame-look not run.

## r5 wave 1 (ricer tiling, explorer construct, haiku, 1280x800, build 16e55cb7 = session head 56e5528d7 + harness c27493414)
Feedback: feedback/2026-12-05-swarm7-r5-w1-{ricer,explorer}.md (7 and 3 haiku findings). Explorer ran 22 looks (over budget) and no free batch; ricer finished both goals.

| lead | look | haiku | sonnet re-check | row |
|---|---|---|---|---|
| Super+C ignored in focused full-screen terminal B after a step in (A: first Super+C worked) | construct | high | CONFIRMED (shots 017, 019: hint bar of the stepped-in state, text "echo B" unchanged 1 s and 4 s after) | co-84 REPEATED, still open (known id, no new row) |
| typed text after step out/in lands in the intended terminal (A "echo A", B "echo B"), all windows present | construct | n/a | co-83 holds; co-85 NOT reproduced in this sequence (3 step cycles) | none |
| stepped-out view frozen (co-86) | construct | n/a | not seen: view stayed live | none |
| cube turn changes the label but the faces do not visibly rotate | construct | medium | not re-checked (medium) | lead only |
| ricer: echo hello lands in the focused terminal after launcher close by Escape and by desktop click | tiling | n/a | ti-65 fix holds for these keys | none |
| stray "~" at the prompt after odd keys | tiling | medium | NOT CONFIRMED: the persona's own key chord (^C then ~) in the capture | none |
| foot tiny text, no padding | tiling | medium | not re-checked (capture folder gone at stop) | lead only |
| Super+Space opens Apps; Super+Left/Right switch tags; fullscreen hides bar; window-body drag only focuses; tag underline | tiling | low | not re-checked, behaviours by design or low | lead only |

Performance (tests/battle/frame-look.sh, own session after the personas stopped, 1 run, 3000 frames):

| look | mean / p99 / max ms | chora RSS start to end |
|---|---|---|
| construct | 22.4 / 30.4 / 35.0 | 201 to 199 MB |
| tiling | 28.0 / 148.8 / 170.8 | 190 to 189 MB |

Same as r2 quiet numbers (construct 22.3/30/48, tiling 30/147/173). Construct and tiling perf now measured on this head; no new hitch.
New check-backed findings this wave: 0 (co-84 repeated, known).

## r5 wave 2 (Erika xp, Murat mc, haiku, mouse only, 1280x800, build 16e55cb7)
Feedback: feedback/2026-12-05-swarm7-r5-w2-{erika,murat}.md (6 and 7 haiku findings, 19 looks each).

| lead | look | haiku | sonnet re-check | row |
|---|---|---|---|---|
| volume slider ignores drag / track click jumps to zero | xp | high | CONFIRMED as stale display: set-volume 82%, 11%, 82% reached wpctl, knob shows the previous level (re-run with 3 clicks, shots 020-022) | xp-61 MAJOR (new) |
| popup stays open after the drag | xp | n/a | holds (xp-54) | none |
| Notepad is a black terminal | xp | high | HARNESS (stand-in foot window) | none |
| Calc stays on "Starting libreoffice" | xp | medium | known | xp-56 |
| Vim listed under Accessories; desktop right-click shows no menu | xp | medium, low | not re-checked | lead only |
| title-bar move, left-border resize, minimise/restore | xp | n/a | work (xp-55 holds) | none |
| typed text in a clicked terminal shows (mc-65) | mc | n/a | holds for `echo murat` (typed text lands in foot on Programs start) | none |
| no mouse way back from a program page | mc | high | known | mc-74 |
| volume: no level by mouse | mc | high | known | mc-72 |
| chat answers "Hello" to anything | mc | medium | HARNESS (the atlas stand-in) | none |
| chat history cleared on close; stray focus marks; keys label flicker | mc | low | not re-checked | lead only |
New check-backed findings this wave: 1 (xp-61 MAJOR). mc-65 typed text: CHECKED, holds.

## r5 stop line
Stop rule holds: waves gave 0 and 1 new check-backed findings (two in a row under 3). Build 16e55cb7 (head 56e5528d7 + harness c27493414, pushed on claude/swarm-7-r5). Open for the PM (`open: PM`): xp-61 MAJOR (new); co-84 still open on the head (Super+C in a focused full-screen terminal after a step in); known and unchanged: mc-72, mc-74, co-85/co-86 not reproduced in 3 step cycles (not fixed by evidence, one sequence only). Performance: construct 22.4/30.4/35.0 ms, tiling 28.0/148.8/170.8 ms (p99 MINOR as r2), xp and mc as r4, no hitch. t176b persona-checked: xp-54, xp-55, ti-65, mc-65 hold. State for a next round: free action batches were skipped by budget; leads not re-checked: construct cube faces do not visibly rotate, tiling foot padding, xp Vim in Accessories, xp desktop right-click, mc chat history cleared on close.
