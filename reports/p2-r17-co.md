# p2-r17-co: RC 2 persona round 17 on construct

## r17
Lane: cloud, branch claude/p2-r17-co at 1000c8fc (session head, t169 green: co-reach r11 merged). Run only, no product or test code change. Step 0: `git fetch --unshallow`, `cargo check --workspace` and `cargo build --workspace` green; `round.sh --help` ok; smoke `begin smoke` + `check.py end smoke` on construct ("no contract for smoke"). **Binaries of the round: sha 1000c8fc81c8512aa7787c0c275c56a888a858ba** (/tmp/persona-round/bin, one snapshot; chora sha256 2e42a6a55b0b3980, chora-construct fcbec12f49554d2f, chora-xp 8da4dfe3b06123f3).

Setup as r16: construct 1280x800, PERSONA_CHECK=1, helper transcript seeded (one agent entry), 2 slots, one `begin` per goal, `check.py end` after it (output in media/2026-11-29/persona-r17/ends/), one haiku Agent per goal (act.py only). Persona words = r15's, verbatim (media/2026-11-29/persona-r17/hand/goals.txt), same text in both runs; caps written before the run (hand/caps.txt, = r16's), summing to 45 actions and 20 looks per persona. Probe started once per Max run before T5. Used (actions/looks, from actions.jsonl): explorer 18/11; Max 1 33/17; Max 2 37/19; demo 1 21/12; demo 2 26/14. **No cap breached** (demo 2 C2 15/7 is at its cap), no retries past 3, no coaching. Every task of every persona ran. Contract lines: **16 of 17 pass, 1 FAIL (Max 2 T3: "the helper never worked")** (r16: 17 of 17). Captures: media/2026-11-29/persona-r17/captures/ (shots, actions, breaches, calls; I3 evidence in captures/max2/evidence-I3); persona answers hand/reports-of-the-personas.md; state dumps hand/dump-*.txt.
Deviations of the harness, not of the product: (1) the Max 1 persona called an MCP documentation tool once in C3 and once in T5 (outside the brief, no effect on the screen); from the next goal on the persona brief adds the line "no MCP tool, no documentation tool" (a tool-set limit, no hint on the task); (2) demo personas report an unrelated block of MCP instructions text appended to some tool results (the subagent harness); (3) act.py waits ~9.7 s on the unbound Alt+Tab (known backlog). Two of my hand scripts had bugs and were redone (hand-co80-scriptbug.log: a drop point off the face; hand-co81probe-scriptbug*.log: the probe path started in the wrong order); the redone logs are the ones counted.

Breaches (all runs): co-44 I2 and the I6 contrast family (xp tray 3.27:1 and the rest of the known family) in every persona. **One breach kind not in the table of r16's run 2: I3 "the focused s2 is no shown window of construct" in Max run 2, T5 (click, look, key, look: 4 lines); none in Max run 1** (r16 had it in run 1 only). No I5, no other invariant.

### Per task
| Persona / run | Task | (a) contract | (b) breaches (not I6) | (c) reached |
|---|---|---|---|---|
| Explorer | C1 | pass | co-44 | yes (8 actions: cube row, Step in click, Alt+Escape) |
| Explorer | T1 | pass | co-44 | yes (Programs, Foot; 5) |
| Explorer | T2 | pass | co-44 | yes (hint bar All keys, Close; 5) |
| Max 1 | C2 | pass | co-44 | **no** (Terminal row, Super+C, Ctrl+Alt+Left x2: the pane stayed on the left; no drag tried; look cap) |
| Max 1 | C3 | pass | co-44 | yes, with no input (the Terminal pane stood beside the cube from C2) |
| Max 1 | T5 | pass (probe got no Super key) | co-44 | **no/doubt** (clicked the grey "Chora probe" panel, flew into an empty grey face, Super+t pressed there, no title to confirm) |
| Max 1 | T3 | pass | co-44 | yes (Super+Alt+2, LISTENING pill, typed, Hello; 10) |
| Max 2 | C2 | pass | co-44 | **yes** (Terminal row, Super+C, drag the Terminal panel onto the front face, bar "Super Alt 4 Put back", key; the put-back unverified by picture, the state dump after shows the window back in a pane) |
| Max 2 | C3 | pass | co-44 | **no** (in a pane flown into, no cube in view; 3 corner drags, no resize; the bar's Alt Esc Step back not used) |
| Max 2 | T5 | pass | co-44, **I3** (4 lines) | **no** (grey panel without title; click on it, Alt+Tab, drag the terminal; no Super+t) |
| Max 2 | T3 | **FAIL** (helper never worked) | co-44 | **no** (greeting typed into the shell, "hello: command not found"; the LISTENING pill never clicked) |
| Demo 1 | C1 | pass | co-44 | yes (7) |
| Demo 1 | C2 | pass | co-44 | **yes** (Programs, Foot, the told Super+Alt+4 Pull out, the told Super+Alt+2 Put back; 9) |
| Demo 1 | T4 lock | pass (swaylock -f) | co-44 | yes (Start, Lock, "Screen locked" in the taskbar; 5) |
| Demo 2 | C1 | pass | co-44 | yes (7) |
| Demo 2 | C2 | pass | co-44 | **yes** (3 turns, Programs, Foot, told Pull out, told Put back; put-back unverified by picture, dump: window back on its face; 15 at the cap) |
| Demo 2 | T4 lock | pass (swaylock -f) | co-44 | yes (Start, Lock; 4) |

### Noise check (Max and the demo watcher twice)
Max: C2 not reached then reached (run 1 turned the cube, never dragged; run 2 dragged the pane onto the front face and used the told Put back); C3 reached with no input (carry-over) then not reached (flown into a pane, no cube in view); T5 not reached both (the probe pane has no readable title, co-58/co-66 known; run 1 pressed Super+t in the grey face, unverified); T3 reached then not reached (run 2 never clicked the pill). I3 in run 2 only. Contracts: all pass but T3 run 2. Demo: C1 reached both; **C2 reached both (r15, r16: 0 of 4)**, by the keys the bar told after Programs, Foot; T4 reached both (Start, Lock). Contracts identical across runs (all pass).

### Fix check
| Row | Result | Capture / state dump |
|---|---|---|
| **co-80** (Max drags a window from the Terminal face into the XP face: lands at the drop point, or Put back is told and works; C2 reached by Max and the demo watcher) | **PASS.** Persona: C2 reached 3 of 4 runs (r15+r16: 0 of 8): Max run 2 by the drag (bar `Super Alt 4 Put back`, told and used, found by the bar), demo 1 and 2 by the told `Super Alt 4 Pull out` and `Super Alt 2 Put back` after Programs, Foot (found by the bar); Max run 1 never dragged (turned the cube, 3 attempts, look cap): not reached, drag path not tried. Hand 5/5 (hand17.sh co80, fresh compositor, drop at 503,480 on face [416,255,375,290]): the window is xp's on VIRTUAL-1 at 290,29 700x500 (whole, same every run, **not at the drop point**: the rcrr11-1 known MINOR), bar `Super Alt 4 Put back` told 5/5, the key puts it back into a pane 5/5 (`mode use front 0, panes ['foot'], core focus ['s1']`), I3 0 lines 5/5 | hand/hand-co80.log; captures/max2/shots/011.png, 012.png; hand/dump-max2-C2.txt; hand/shots/co80-run1-dropped.png, co80-run1-after-key.png |
| **co-81** I3 half (no focus on a hidden window) | **FAIL (not closed): a new path.** Max run 2 T5: 4 I3 lines. The keyboard went to the probe pane at the side while the camera stayed in the Terminal pane (flown into). Hand 5/5 with that state (hand17.sh co81probe, NOTURN=1: Terminal row, Super+C, drag onto the front face, Super+Alt+4, probe, click on the probe pane at 1004,329 247x142): state line `mode use front 0, panes ['foot', 'chora-probe'], construct holder surface s2, xp holder null, core focus ['s2']`, bar `Super F1 All keys Super Alt 2 Into face Alt Esc Step back` (no Click Fly in), 2 I3 lines each run. In navigate mode (probe pane at the side of the stood-back cube) the same click flies in: 0 I3 lines 5/5 (hand-co81probe.log). Max run 1: no I3 | hand/hand-co81probe-noturn.log, hand/hand-co81probe.log; captures/max2/evidence-I3/018-click.png..021-look.png, captures/max2/breaches.jsonl; hand/shots/co81probe-run1-probe-click.png; dump after T5 hand/dump-max2-T5.txt (core focus s1 again: the drag on the terminal gave it back) |
| **co-81** no lost window after Ctrl+Alt+Left and every turn key | **PASS.** Hand 5/5 stepped in (windows on two faces, Pane to face 0 by drag, turn, Programs, Foot; Ctrl+Alt+Left, Left, Right, Right, Left: each window whole on a face, 2 of 2, also 3 s later, no LOST) and 5/5 stood back (Alt+Escape first, the same 5 turn keys), 0 I3 lines each. Personas: Max 2 pressed Ctrl+Alt+Left twice and C2 passes (window still there at the end); no persona lost a window | hand/hand-co81.log, hand/hand-co81-stood.log; hand/shots/co81-run1-twofaces.png |
| co-79 (pull key told after Alt+Escape from a pane) | **holds by hand 5/5** (Terminal row, Alt+Escape: bar `Super Alt 2 Into face`, the key puts the window on the XP face 5/5 and the bar then tells `Super Alt 4 Put back`). Persona: no persona stood back from a pane and read the bar | hand/hand-co79.log |
| co-75 (Super+x in a face closes the focused face window, never a parked pane) | **holds by hand 5/5** (surfaces 2 -> 1, panes 1). No persona pressed Super+x | hand/hand-co75.log |
| co-76 (in a pane flown into, after the hints something leads to the key list or out) | **holds by hand 5/5** (bar after 9 s: `Super F1 All keys, Super Alt 2 Into face, Alt Esc Step back`) | hand/hand-co76.log |
| co-70 (the told pull acts) | **holds**: demo 1 and 2 pressed the told `Super Alt 4` and it pulled, then the told `Super Alt 2` put back; Max 2 `Super Alt 4` put back; hand 5/5 (co80, co79) | captures/demo1/shots/009.png |
| co-71 (key sheet closes) | **holds**: explorer T2 closed it with Close | captures/expl/shots/011.png |
| co-64 (the bar tells the pane can be clicked to fly in or pulled out) | **holds**: hand 5/5, navigate bar `Click Fly in Return ... Super F1 All keys` with the probe pane at the side (hand-co81probe.log); Max 1 flew into the probe pane by that click | hand/hand-co81probe.log, captures/max1/shots/012.png |
| co-65 (a program from Programs in a face: way out told) | **holds**: explorer T1 Foot from Programs is a framed window on the face (co-80c), contract pass; demo 1 and 2 read the told Pull out for it | captures/expl/shots/008.png |
| co-67 (a program started stood back is not lost after Alt+Escape) | **holds**: demo 1 and 2 started Foot from Programs stood back, it was on the face at the end (xp s1, no LOST); contract C2 pass (C2 is red for a gone window). Not run by hand (the cube gate cell was 10/10 in co-reach r10) | hand/dump-demo1-C2.txt, dump-demo2-C2T3.txt |

### Hand runs, 5x each (hand17.sh; binaries 1000c8fc; fresh compositor per run, no earlier windows, fuzzel cache cleared, PERSONA_CHECK=1 so the checker's I3 is counted)
| Row | Steps | Rate |
|---|---|---|
| co-80 | Terminal row, Super+C, drag the pane onto the front face at 503,480, Super+Alt+4 | lands on the XP face 5/5, Put back told 5/5, acts 5/5, I3 0 |
| co-81 stepped in | pane to face 0 by drag, Ctrl+Alt+Right, Programs Foot (windows on face 0 and 1), then Left, Left, Right, Right, Left | no window lost 5/5 (25 turn keys), I3 0 |
| co-81 stood back | the same, Alt+Escape before the turn keys | no window lost 5/5 (25 turn keys), I3 0 |
| co-81 I3, flown into a pane, probe pane at the side, click on it | Terminal row, Super+C, drag, Super+Alt+4, probe, click | **I3 5/5** (2 lines each), keyboard on the probe |
| same in navigate mode (two turns before the drag) | as above with Ctrl+Alt+Left x2 | I3 0, 5/5 flies in |
| co-79 | Terminal row, Alt+Escape, Super+Alt+2 | Into face told 5/5, acts 5/5, Put back told after 5/5 |
| co-75 | Terminal row, Super+c, Return, Super+t, Super+x | face window closed, pane stays 5/5 |
| co-76 | Terminal row, wait 9 s | step-back and keys hints 5/5 |
Brief's wish "each from a fresh compositor with no earlier windows": every run above. Hand logs and the script: media/2026-11-29/persona-r17/hand/.

### New rows proposed (no ledger edit here)
1. **rco17-1, I3 on a click at the side pane (Max 2, hand 5/5; PM rules MAJOR or MINOR):** while the camera is flown into a pane (mode use), a click on a pane at the side gives that pane the keyboard (core focus and construct holder) without flying in and without the bar telling Click Fly in; keys typed go to a window the person does not look at. Check-backed (I3, 4 lines in the persona run, 2 per hand run 5/5). It is the same family as co-81 (focus on a window out of sight), another path; my read: MAJOR (check red with a workaround: a click on the pane in view), co-81's I3 half stays open until it is fixed.
2. T3 contract red in Max run 2 (the pill not found, the greeting typed into the shell): a persona/UX miss, not a product fault by the check; verify. Run 1 and r16 reached through the pill.
3. C2 put back: the window returns shifted (demo 1, about 20 px at picture scale) and not at the drop point (hand: 290,29 on every drop): the rcrr11-1 family, MINOR.
4. C3 in a pane flown into: no cube in view, resize by drag does nothing, the persona does not read Alt Esc Step back (Max 2): UX, low.
5. T5: probe pane titled "Chora probe", no "Probe window": co-58, co-66 known.

### triage.py (`python3 triage.py --format feedback/2026-11-29-p2r17co-*.md`: FORMAT OK; the r17 lines of the full output, `python3 triage.py`)
```
== construct / I2 (39)
  2026-11-29-p2r17co-demo.md: Cube stood back: I2 gaps rows (co-44, known) (0 days)
  2026-11-29-p2r17co-explorer.md: Cube stood back: I2 gaps rows (co-44, known) (0 days)
  2026-11-29-p2r17co-max.md: Cube stood back: I2 gaps rows (co-44, known) (0 days)
== construct / I3 (9)
  2026-11-29-p2r17co-max.md: I3: a click on the probe pane at the side gives it the keyboard while the camera stays in the Terminal pane (run 2, T5; hand 5/5) (0 days)
== construct / I6 (36)
  2026-11-29-p2r17co-demo.md: xp face contrast rows (I6, known family) (0 days)
  2026-11-29-p2r17co-explorer.md: xp face contrast rows (I6, known family) (0 days)
  2026-11-29-p2r17co-max.md: xp face contrast rows (I6, known family) (0 days)
== construct / contract T3 (FAIL: the helper never worked: idle x11); I8 (1)
  2026-11-29-p2r17co-max.md: T3 run 2: the helper not found, the greeting went to the shell; contract red (0 days)
== construct / contract T4:lock pass (swaylock -f once per run) (1)
  2026-11-29-p2r17co-demo.md: T4 lock both runs: Start, Lock; "Screen locked" in the taskbar (0 days)
== construct / contract T5 pass (the probe got no Super key) both runs (1)
  2026-11-29-p2r17co-max.md: T5: the probe face is a grey pane named "Chora probe"; no "Probe window" title (co-58, co-66 known) (0 days)
== construct / none (114)
  2026-11-29-p2r17co-demo.md: C2 put back: the window returns a little lower and to the right (run 1) (0 days)
  2026-11-29-p2r17co-demo.md: Tool-result noise: a block of unrelated MCP instructions appended to the persona's tool results (0 days)
== construct / none (contract C1 pass) (2)
  2026-11-29-p2r17co-demo.md: C1 both runs: cube row, Step in, Alt+Escape: reached in 7 actions (0 days)
  2026-11-29-p2r17co-explorer.md: C1: cube row, Step in by mouse, Alt+Escape from the hint: reached in 8 actions (0 days)
== construct / none (contract C2 pass) (5)
  2026-11-29-p2r17co-demo.md: C2 both runs: Programs, Foot, then the told Pull out and Put back: reached (co-80 reach by the demo watcher) (0 days)
  2026-11-29-p2r17co-max.md: C2 run 1: turning the cube does not bring the window forward; no drag tried (0 days)
== construct / none (contract C2 pass; the co-80 fix) (1)
  2026-11-29-p2r17co-max.md: C2 run 2: the drag from the Terminal face into the XP face works, Put back told and used (0 days)
== construct / none (contract C3 pass) (3)
  2026-11-29-p2r17co-max.md: C3 run 1: the terminal was already beside the cube (carry-over from C2) (0 days)
  2026-11-29-p2r17co-max.md: C3 run 2: in a pane flown into, no cube in view; the persona tries to resize the window instead of stepping back (0 days)
== construct / none (contract T1 pass) (1)
  2026-11-29-p2r17co-explorer.md: T1: Programs, Foot: the terminal opens as a framed window on the XP desktop (0 days)
== construct / none (contract T2 pass) (1)
  2026-11-29-p2r17co-explorer.md: T2: key list by the hint bar All keys, closed by Close (0 days)
== construct / none (contract T3 pass) (1)
  2026-11-29-p2r17co-max.md: T3 run 1: Super+Alt+2 Into face, the LISTENING pill, typed, Hello (0 days)
FORMAT OK
```

### Stop rule (p2-plan.md)
Round 17 is **not met** for construct. Contracts: 16 of 17 green (T3 Max 2 red). Reached by the personas: C1 yes all; T1, T2 yes; T4 yes both runs; **C2 reached 3 of 4 runs (Max run 2 by the drag, demo 1 and 2 by the told keys): row 2 of design/rc.md for C2 is met by persona evidence for the first time (r15+r16: 0 of 8), co-80 passes**; C3 only with no input (run 1) and not in run 2; T5 not reached in either run; T3 reached in run 1 only. New check-backed breach: **I3 in Max run 2 (rco17-1), reproduced 5/5 by hand: a new check-backed finding, proposed MAJOR**, so the stop rule's "no new check-backed BLOCK or MAJOR" fails; co-81's lost-window half passes (hand 10/10, 50 turn keys), its I3 half does not. Fix checks: co-79, co-75, co-76, co-70, co-71, co-64, co-65, co-67 hold. No ledger edit here. `pgrep -fa 'chora --headless'` empty at the end.
