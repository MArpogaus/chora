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
