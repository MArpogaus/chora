# Swarm 8 (2026-12-05, demo head acfe672e, snapshot /tmp/persona-round/bin; lane claude/swarm-8-r1)

Haiku persona swarm on the demo head (beats 1, 2, 4, 6, 9 and the settings-dark fix, none persona-tested before). No product code. Personas drive tests/persona/act.py only.

## r1 wave 1 (demo walk, 4 personas, one per look, binary acfe672e)

Run notes (limits stated plainly):
- round.sh runs 2 sessions at once: two batches of 2 (mc + construct+xp, then tiling + xp).
- The persona session is not the demo take. The stand-in helper (`atlas`) answers every request with "Hello" (tests/persona/README), so every voice/assistant beat (2 start-recording ask-first card, 4 "open a tiling desktop", 7 cylinder, 8 facts) cannot work here: HARNESS LIMIT, not a product finding. The mc morning page has no mail/calendar/brief source in a persona session (the demo cell is tests/gate-mc-morning.sh with demo/morning), so beat 1 content is also a harness limit. The xp "Notepad" is the stand-in terminal (README), the missing thunar is the host. The construct session is `construct+xp`, not the cube scene of demo/scene-cube.sh: Super+C gives "a client xp runs already (code 1)". Beats 3, 5, 7, 8 need the cube scene; wave 2 should start from it if the harness allows.
- Part B: mc persona stopped after ~5 free actions, construct persona ran out of budget (0 free actions), tiling and xp did all 25.
- Checker: 86 I6 contrast breaches in construct (start card key caps, e.g. 'Super' 1.00:1 on the card in the capture right after a click: likely a mid-fade frame); none in the others. I6 on the fade is not re-checked.

### Beats

| beat | look | persona | result | note |
|---|---|---|---|---|
| 1 Morning | mc | Nora | not reachable | harness: no brief/mail source, pages empty; page transition ghosts (lead) |
| 2 Screencast | mc | Nora | not reachable by hand | Super+Shift+Print posts a message into the chat (the ask-first path); stand-in helper answers "Hello" |
| 3 Fly out | construct | Jonas | partly | window pulled/scrolled, but co-89 lost window after "To XP"; cube absent |
| 4 Tiling by voice | tiling | Kai | partly | 3 terminals tile, focus, promote, tags 1/2, typed text only in the focused window, windows back on tag 1; handover by voice: harness limit |
| 5 xp | xp | Erika | worked (harness stand-ins) | Start, tray, Control Panel (arrow needed), typing, title-bar drag, close |
| 6 Dark mode | construct | Jonas | worked | Programs > Dark theme works; LISTENING pill vanishes in dark (lead, not re-checked) |
| 7 Cylinder | construct | Jonas | not reachable | harness (helper) |
| 8 Panes | construct | Jonas | not reachable | harness (helper) |
| 9 Ashes | all | none | not walked | no persona asked; needs the cube scene (wave 2) |

### Findings

| id | look | rating | beat | check | state |
|---|---|---|---|---|---|
| co-89 | construct | MAJOR | 3, 5 | sonnet re-check CONFIRMED (015/016): Terminal gone after Super+Alt+2, no notice | new, may be co-21 seam |
| co-90 | construct | MINOR | 3 | CONFIRMED (005): start card stays over a new window | new |
| ti-71 | tiling | COSMETIC | 4 | CONFIRMED (005): Listening pill over a terminal corner | new |

Leads not re-checked (haiku only, in feedback/2026-12-05-swarm8-w1-*.md): mc page transition ghosting (mc, medium), mc first page-link click missed, construct Escape on the start card sends the Terminal fullscreen, construct Programs menu needs two clicks, tiling first look after a key one frame stale (capture timing), xp My Documents/My Computer "Cannot open thunar" (host program missing; honest message, no way forward), xp no dark-mode setting found, tiling Super+h/l resize the master pane (by design).

New check-backed: 3. Known ids hit again: none matched by id.

## r1 wave 2 (looks: Erika xp, Murat mc, Lena tiling ricer, Ravi construct explorer; haiku; binary acfe672e; 2 at once)

Goals as briefed (2 to 3 goals + free actions); all four did their 25 free actions (Erika about 35 in all). Perf: `tests/battle/frame-look.sh`, 1 run per look, 60 s (3000 frames), a session of its own, no persona running.

### Perf (1280x800, llvmpipe)

| look | frames | mean ms | p99 ms | max ms | RSS start to end (MB) | vs swarm-7 r2 |
|---|---|---|---|---|---|---|
| tiling | 3000 | 29.8 | 150 | 176 | 190 to 205 | same (147 p99, 173 max) |
| xp | 3000 | 20.4 | 32.9 | 68.6 | 147 to 150 | same (35 / 50-73) |
| mc | 3000 | 19.4 | 28.1 | 62.2 | 170 to 164 | same (25-28 / 59-115) |
| construct | 3000 | 23.7 | 33.1 | 51.3 | 203 to 200 | no earlier row read |

Hitches over 50 ms: tiling (p99 150, max 176, in the layout swaps), xp max 68.6, mc max 62.2, construct max 51.3. CPU not recorded by the script.

### Findings

| id | look | rating | check | state |
|---|---|---|---|---|
| ti-72 | tiling | MAJOR | CONFIRMED (010 and actions): Esc does not close the key list | new |
| ti-73 | tiling | MAJOR | CONFIRMED (016): one window on tag 2 runs past the right edge | new |
| co-91 | construct | MINOR | CONFIRMED (026): finder says "foot / behind you" for all six | new |

Rejected or known:
- mc volume only toggles mute (Murat) and no mouse way back from foot: mc-72 and mc-74, FIXED on other branches (9ac63c9dc, 3da9b485b, 4e5867d4f), NOT in the demo head acfe672e (`merge-base --is-ancestor`): the demo head lacks those fixes. Same for co-88 (1ff6aaa6f): the construct start card row click does nothing, Super+T works (Ravi), and for mc-75 (0be953614) chat Enter label (Murat, Erika "hint says Enter"). Not new ids.
- Writer or Foot late with no feedback (Murat, Ravi): mc-73 / mc-64 family, known.
- tiling "Super+Shift+Esc does not lock" (Lena): REJECTED, `loginctl lock-session` is in the calls.log; the stand-in draws nothing on tiling.
- xp Notepad is the stand-in terminal, no save prompt (Erika): harness. Calculator request got "Hello": harness helper.
- construct Escape leaves a ghost of the key help (Ravi): the capture (021) is mid-fade, REJECTED as timing.
- Pointer drawn off the click point, yellow square: the persona harness marker, harness.
Leads not re-checked: tiling launcher text cut to one letter, launcher and key list overlap, terminal text size drifts after tag moves, xp helper bubble vanishes when dragged, xp Recycle Bin right-click without a menu, construct scroll does nothing then drag leaves windows out of view, typing while stepped out gives no feedback (co-87 family), mc Power menu opens with Lock pre-highlighted and cannot be closed by mouse, mc ghosted labels after Lock.

New check-backed: 3 (waves: 3, 3).

## r1 wave 3 (Tim tiling beginner, Mira construct dark mode (beat 6); haiku; binary acfe672e)

All 25 free actions done by both. New check-backed: 3 (waves: 3, 3, 3).

| id | look | rating | beat | check | state |
|---|---|---|---|---|---|
| co-92 | construct | MINOR | 6 | CONFIRMED (016): launcher list stays cream in dark mode | new |
| ti-74 | tiling | MINOR | 4 | CONFIRMED (028): Escape does not close the clock calendar | new |
| ti-75 | tiling | COSMETIC | 4 | CONFIRMED (017): tiled terminals differ in text size and background | new |

Rejected or known: Super+S opens the config in a vim-style editor with ":q" to leave (Tim): the key list says "Edit settings"; by design, a ux lead only. "Hello" from the helper: harness stand-in. Typed letters move the camera when no pane has focus, Super+S not opening while a terminal is focused: co-87 family (walk keys by design). Looks menu without dark option, no Settings window in construct: feature leads. Leads not re-checked: construct LISTENING pill grey with unreadable label after a theme switch (Mira), window-finder thumbnail nearly invisible in dark mode, tiling Full screen hides the bar with no hint, assistant chat column on every tag.
Beat 6 (dark mode): works through Programs > Dark theme (waves 1 and 3); settings-dark fix holds except the launcher (co-92).

## r1 wave 4 (Murat xp, Greta mc; haiku; binary acfe672e)

New check-backed: 0 (waves: 3, 3, 3, 0). Re-checked and rejected: xp "Start > Notepad opens two windows after one click" (capture 019 shows two windows and two taskbar buttons; the Notepad is the persona stand-in and the click count is not proven: lead, not a row); mc Lock "unlabeled blue block" (capture 026 is the `chora-probe` page, 7 of the pages: the lock stand-in / probe window, harness); mc "Hello" helper, Volume only mutes (mc-72, not in the demo head), launcher entry opens nothing (mc-73/mc-64 family), Terminal page dim on first arrival (mid-transition capture). Leads: xp first click on a submenu row only highlights (needs a second click), stale System flyout stays open after moving to Control Panel, Clippy balloon close needs two clicks, text typed after clicking a desktop icon lost, mc helper draft sent by Return on reopen, mc stuck microphone tooltip, mc typed text in the terminal lost until the page is clicked.

## r1 wave 5 (Sven tiling stray keys, Lukas construct handover/dark; haiku; binary acfe672e)

New check-backed: 1 (waves: 3, 3, 3, 0, 1).

| id | look | rating | beat | check | state |
|---|---|---|---|---|---|
| ti-76 | tiling | MAJOR | 4 | CONFIRMED (w5 018): with the calendar open "ls" gives ";s", the "l" lost | new |

Tiling goals passed: no letters of "foo" typed into the launcher reached the terminal after Escape; Tile left/bottom, wider main area and a window on tag 3 all stay fully on screen (so ti-73 is specific to one window moved to tag 2 after Tile left in w2). Construct: dark and light applied to scene and bar cleanly (beat 6). Again seen, evidence for existing rows, not new: co-89 (Lukas: Super+Alt+3 shows XP with one window of three, Put back Super+Alt+4 makes the window vanish from XP without a notice, 024 and 030: media/swarm-8/w5/construct-024-xp-one-window.png), co-91 (finder "foot"), co-92 (palette cream in dark), ti-74 (calendar ignores Escape, now also stuck across tags and fullscreen). Leads: construct Super+T needed two presses once, Return after stepping out flew into a fresh terminal, tiling six windows wrap and clip text at the right edge, unfocused border nearly invisible.

## r1 stop line

Stop rule: two waves in a row with fewer than 3 new check-backed findings (wave 4: 0, wave 5: 1). Totals: 12 new rows (co-89, co-90, co-91, co-92, ti-71 to ti-76) in 5 waves with 14 persona runs, binary acfe672e; 2 MAJOR confirmed before the stop (co-89, ti-72, ti-73, ti-76: 4 MAJOR in all), the rest MINOR/COSMETIC. Perf (wave 2): p99 ms tiling 150, xp 33, mc 28, construct 33; RSS flat; tiling unchanged since swarm-7 r2.

Demo beats walked by a persona: 3 (partly, co-89), 4 (partly: ti-72/73/74/76 on tiling; the voice hand-over is a harness limit), 5 (worked, with the stand-in Notepad), 6 (worked, co-92 launcher cream). NOT reachable in a persona session, so not walked: beat 1 (no morning content source), 2 (ask-first card: the stand-in helper answers "Hello"), 7 and 8 (helper), 9 (burn effect, needs the cube scene). "Done when: every beat walked" is therefore NOT met; the cause is the harness (helper stand-in, no demo/scene-cube.sh persona start), not the product.

State for a next round: (1) harness: a persona start from the cube scene of demo/scene-cube.sh with the morning content (demo/morning) and a helper that answers the playbook sentences, so beats 1, 2, 7, 8, 9 can be walked by hand; (2) the demo head acfe672e lacks the fixes of mc-72, mc-74, mc-75, co-88 (not ancestors): Murat, Ravi, Greta met them again; merge before the next persona round; (3) overlay Escape and key capture on tiling (ti-72, ti-74, ti-76) is one family; (4) re-run xp with a click count log for the double Notepad lead.
