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
