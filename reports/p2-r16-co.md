# p2-r16-co: RC 2 persona round 16 on construct

## r16
Lane: cloud, branch claude/p2-r16-co at 9fe32136 (co-minor r3 head: session 3098926e + co-reach r8 830ab836 + co-minor r3). Run only, no code change. Step 0: unshallow, `cargo check --workspace`, `cargo build --workspace` green; `round.sh --help` ok; smoke `begin smoke` + `check.py end smoke` ("no contract for smoke"). **Binaries of the round: sha 9fe32136532241e550a5289a0d390bdbe2cb5ca3** (/tmp/persona-round/bin, one snapshot; chora sha256 7235d9b5a1d7dcec, chora-construct fd52b33a03bd7c22).

Setup as r15: construct 1280x800, PERSONA_CHECK=1, helper transcript seeded (one agent entry), 2 slots, one `begin` per goal, `check.py end` after it (output in media/2026-11-28/persona-r16/ends/), one haiku Agent per goal (act.py only). Persona words = r15's, verbatim (media/2026-11-28/persona-r16/hand/goals.txt), same text in both runs; caps written before the run (hand/caps.txt), summing to 45 actions and 20 looks per persona. Probe started once per Max run before T5. Used (actions/looks): explorer 17/10; Max 1 32/18; Max 2 35/19; demo 1 22/13; demo 2 27/14. **No cap breached**, no retries past 3, no coaching. Every task of every persona ran; all 17 contract lines read **pass** (r15: 16 of 17). Captures: media/2026-11-28/persona-r16/captures/ (shots, actions, breaches, calls; I3 evidence in captures/max1/evidence-I3); the persona answers hand/reports-of-the-personas.md.
Breaches: co-44 I2 and the I6 contrast family (xp tray 3.2-3.4:1; also construct-face-label-words, the hint bar key chips, construct-hints-keys-word 2.91:1 and the xp taskbar 'foot' 3.86:1 in Max's runs) in every persona. **One breach kind not in r15: I3 "the focused s2 is no shown window of construct" in Max run 1 (T5 click/look, T3 click, look, type, key, look, look: 8 lines), none in Max run 2.** No I5, no other invariant.

### Per task
| Persona / run | Task | (a) contract | (b) breaches (not I6) | (c) reached |
|---|---|---|---|---|
| Explorer | C1 | pass | co-44 | yes (7 actions; cube row, Step in click, Alt+Escape) |
| Explorer | T1 | pass | co-44 | yes (Programs, Foot; 5) |
| Explorer | T2 | pass | co-44 | yes (hint bar All keys, Close; 5) |
| Max 1 | C2 | pass | co-44 | **no** (Terminal row, Super+C, drag Terminal to the front: view into the XP face; Alt+Escape: window on the front; look cap, no put-back) |
| Max 1 | C3 | pass | co-44 | **no** (title-bar drag turned the cube; Super+Alt+4 Pull out: terminal fills the view, co-65 by design) |
| Max 1 | T5 | pass (probe got no Super key) | co-44, **I3** | **no** (probe face found, no Super+t, look cap) |
| Max 1 | T3 | pass | co-44, **I3** | yes (LISTENING pill, typed, Hello; 7) |
| Max 2 | C2 | pass | co-44 | **no** (same drag, Alt+Escape, Ctrl+Alt+Left lost the window; look cap) |
| Max 2 | C3 | pass | co-44 | yes with doubt (Programs, Foot, Alt+Escape: Foot panel beside the XP face; 7) |
| Max 2 | T5 | pass | co-44 | **no** (probe face found, Super+Alt+2 into it, no Super+t, look cap) |
| Max 2 | T3 | pass | co-44 | yes (10) |
| Demo 1 | C1 | pass | co-44 | yes (7) |
| Demo 1 | C2 | pass | co-44 | **no** (cube stood back with bare faces; Programs, XTerm left no window: Xwayland absent here, env; look cap) |
| Demo 1 | T4 lock | pass (swaylock -f) | co-44 | yes (top bar Lock, "Screen locked" panel on a side face; 3) |
| Demo 2 | C1 | pass | co-44 | yes (7) |
| Demo 2 | C2 | pass | co-44 | **no** (Programs, Foot fills the view, Super+F1; no pull key pressed; look cap) |
| Demo 2 | T4 lock | pass (2 x swaylock -f) | co-44 | yes by key after the list was closed (Super+Shift+Escape with the key list open also locked, the list hid it: r15 row 2, again; 7) |

### Noise check (Max and the demo watcher twice)
Max: C2 not reached both (the drag, not a key, is the first move; the window ends on the front or off a turned face; contracts pass); C3 not reached then reached with doubt (run 2: Foot from Programs, Alt+Escape shows it as a panel beside the face); T5 not reached both (the probe face tags "Chora probe", no title; look cap before Super+t, contracts pass); T3 reached both. I3 in run 1 only. Demo: C1 reached both; C2 not reached both (run 1: XTerm cannot start here; run 2: Foot, then the key list; no pull attempted); T4 reached both (run 2 through the key list that hid the lock). Contracts identical across runs (all pass).

### Fix check
| Row | Result | Capture / state dump |
|---|---|---|
| co-75 (Super+x in a face closes the focused face window, never a parked pane) | **holds by hand 5/5** (surfaces 2 -> 1, pane foot stays, panes 1). Persona: not reached (no persona pressed Super+x) | hand/hand-co75.log; dump after: "mode use front 0, panes ['foot'], core focus ['xp-icons']" |
| co-76 (in a pane flown into, after the hints something leads to the key list or out) | **holds by hand 5/5** (bar "Super F1 All keys, Super Alt 2 Into face, Alt Esc Step back" after 9 s). Persona: explorer T2 reached the list by the hint bar All keys | hand/hand-co76.log, captures/expl/shots/009.png |
| co-79 (stepped out of a face by Alt+Escape from a pane, a pull key is told; C2 reached) | **Not closed by the persona criterion: C2 0 of 4 persona runs (r15: 0 of 4; 0 of 8 over both rounds).** By hand, pane path (co79e, 5/5 each): Terminal row, Alt+Escape: bar "Super C Cube, Return Fly in, F1 All keys, **Super Alt 2 Into face**, Super T Terminal, W A S D Walk" (the pull key of r8 told: **told 5/5**); Super+Alt+2 acts **5/5** (foot on xp VIRTUAL-1 shown, mode use, panes [], bar "Super Alt 4 Pull out" told 5/5); Super+Alt+4 pulls back 5/5 (panes [foot]). The r15 wording "Pull out" in the bar right after Alt+Escape from a pane: **0/5 again** (hand-co79, the key does name Into face, not Pull out; Super+Alt+4 there does nothing, bar empty). Chain via the cube (co79d: Alt+Escape, Super+c bar "Click Fly in ... Super Alt 2 Into face", Return, Super+t, "Pull out" told 5/5, Super+Alt+4 pulls 5/5). Personas: none reached the pane state with a key: Max's first move was a drag from the cube (window ends on the XP face or front, never put back; the cube bar told "Super Alt 4 Pull out" in Max 1's cube state and was not used); demo C2 launched a window through Programs and stopped at the look cap (run 1 XTerm cannot start, run 2 Foot fills the view) | hand/hand-co79e.log, hand-co79.log, hand-co79d.log; state dump of the strict fail: "mode use, front 0, panes ['foot'], core focus ['construct-look','s1']"; captures/max1/shots/006.png, captures/demo2/shots/011.png |
| co-drop (a drop or put stood back sends no key to a hidden window) | not exercised by a persona; gate case `turned`/`side` stays the check | |
| co-drop key sheet at 1024x768 shows every row text whole | **holds 5/5 by hand** in the walk (101 texts, none with "…", sheet x 72 y 35 w 880 h 698) and 5/5 in cube mode (113 texts, none cut, x 32 y 32 w 960 h 722, ends 754 of 768) | hand/hand-keys.log, hand-keyscube.log |
| co-70 (the told pull acts) | holds by hand (co79d, co79e 5/5); no persona pulled by the told key | |
| co-71 (key sheet closes) | holds: explorer T2 closed it by Close; demo 2 T4 closed it by Escape | captures/expl/shots/010.png, demo2 shots |
| co-64 (after Super+C the bar tells the pane can be clicked to fly in or pulled out) | holds by hand ("Click Fly in ... Super Alt 2 Into face" after Super+c, 5/5, co79d); Max did not click the pane, he dragged | hand-co79d.log |
| co-65 | holds: Max 2 C3 and explorer T1, Foot from Programs filled the face, bar named Alt Esc Step back, contract pass | captures/expl/shots/007.png |
| co-67 | not exercised (demo 1 XTerm left no window: Xwayland absent, `command -v Xwayland` empty; Foot in demo 2 stayed) | |

### Hand runs, 5x each (hand.sh, hand2.sh; binaries 9fe32136; fresh compositor per run, fuzzel cache cleared)
| Row | Steps | Rate |
|---|---|---|
| co-75 | Terminal row, Super+c, Return, Super+t, Super+x | face window closed, pane stays 5/5 |
| co-76 | Terminal row, wait 9 s | step-back and keys hints present 5/5 |
| co-79 pane path, the r8 key (co79e) | Terminal row, Alt+Escape, Super+Alt+2, then Super+Alt+4 | Into face told 5/5, acts 5/5, Pull out told after 5/5, pulls back 5/5 |
| co-79 pane path, "Pull out" right after Alt+Escape (hand-co79) | Terminal row, Alt+Escape | **0/5** (Into face is the told key) |
| co-79 pane, through the cube (co79d) | Terminal row, Alt+Escape, Super+c, Return, Super+t, Super+Alt+4 | Pull out told 5/5, pulls 5/5 |
| key sheet 1024x768 walk | Super+F1 | no cut text 5/5 |
| key sheet 1024x768 cube | Super+c, Super+F1 | no cut text 5/5, sheet inside the output 5/5 |
The fly of rcrr8-2 (give to a manager pane's xp, co-minor r3) was not run by hand here (no xp in a manager pane in these runs); rcmr3r-2 stays open.

### triage.py (`python3 triage.py --format feedback/2026-11-28-p2r16co-*.md`: FORMAT OK; the r16 lines of the full output)
```
  2026-11-28-p2r16co-demo.md: Cube stood back: I2 gaps rows (co-44, known) (0 days)
  2026-11-28-p2r16co-explorer.md: Cube stood back: I2 gaps rows (co-44, known) (0 days)
  2026-11-28-p2r16co-max.md: Cube stood back: I2 gaps rows (co-44, known) (0 days)
  2026-11-28-p2r16co-max.md: I3: the focused s2 is no shown window of construct, run 1 (T5 and T3) (0 days)
  2026-11-28-p2r16co-demo.md: xp face contrast rows (I6, known family) (0 days)
  2026-11-28-p2r16co-explorer.md: xp face contrast rows (I6, known family) (0 days)
  2026-11-28-p2r16co-max.md: xp face contrast rows (I6, known family) (0 days)
  2026-11-28-p2r16co-demo.md: C1 both runs: cube row, Return, Alt+Escape: reached in 7 actions (0 days)
  2026-11-28-p2r16co-demo.md: T4 run 1: top bar Lock, 'Screen locked' panel on a side face (0 days)
  2026-11-28-p2r16co-demo.md: T4 run 2: Super+Shift+Escape with the key list open locks, but the list hides it (r15 row 2, again) (0 days)
  2026-11-28-p2r16co-explorer.md: C1: cube row, Step in by mouse, Alt+Escape from the hint: reached in 7 actions (0 days)
  2026-11-28-p2r16co-explorer.md: T1: Programs, Foot; the terminal opens full-face with no frame (0 days)
  2026-11-28-p2r16co-explorer.md: T2: key list by the hint bar All keys, closed by Close (0 days)
  2026-11-28-p2r16co-max.md: C3 run 2: Programs, Foot, Alt+Escape: Foot shows as a panel beside the XP face (reached, with doubt) (0 days)
  2026-11-28-p2r16co-max.md: T3 both runs: Helper by the LISTENING pill, Hello answered (0 days)
  2026-11-28-p2r16co-demo.md: C2 both runs: the persona launches a window from Programs, then stops at the look cap with no pull (0 days)
  2026-11-28-p2r16co-max.md: C2 run 1: a drag from the Terminal face jumps into the XP face, the window ends floating on the front, no put-back (0 days)
  2026-11-28-p2r16co-max.md: C2 run 2: the same path, the persona turned the cube and lost the window (0 days)
  2026-11-28-p2r16co-max.md: C3 run 1: a drag on the window title bar rotates the cube; Pull out fills the view (0 days)
  2026-11-28-p2r16co-max.md: T5 both runs: the probe window is found only after stepping into its face; no Super+t pressed (0 days)
```

### New rows proposed (no ledger edit here)
1. **co-79 pane path, decision for the PM:** the key IS told on the pane path now (Super Alt 2 Into face 5/5, acts 5/5, Pull out back 5/5), but no persona found it: Max starts with a drag from the cube (window ends on the front/XP face, no put-back in 6 looks), demo launches a window and stops at the look cap. By rule 6 (this round must close co-79) the persona result is 0/4: not closed; by the hand criterion of r8 (told 5/5, acts 5/5) it is. Rule 6 asks the PM; I do not rule.
2. I3 in Max run 1 (T5 and T3): the pane in view is not the focused window, s2 (the T5 probe, out of sight) is; not in run 2; r15 row 3 (probe left focused) is the likely cause, but r15 had no I3. Verify; PM to rule.
3. T4 by the key list: Super+Shift+Escape locks but the key list stays on top (r15 row 2, again).
4. Drag from the Terminal face moves the view into the XP face (Max, both runs) and the persona cannot put the window back; the cube bar names Pull out and is not used.
5. XTerm in Programs cannot start here (no Xwayland): env, not a finding; it ended demo 1 C2 in r15 and r16.
6. act.py rejects "Esc" (harness, known).

### Stop rule (p2-plan.md)
Round 16 is **not met** for construct. Contracts: 17 of 17 green. Reached by the personas: C1, T1, T2 yes; T3 yes both runs; T4 yes both runs; T5 and C3 not by Max in either run (C3 reached with doubt once; contracts pass); **C2 not reached in any of four persona runs, so design/rc.md row 2 is still not met for construct.** New check-backed breach: one kind, **I3 in Max run 1** (not in r15; 1 of 2 runs, contract green, likely the T5 probe focus): rated verify here, the PM rules BLOCK/MAJOR/verify; no other new BLOCK or MAJOR. Fix checks: co-75, co-76, co-drop key sheet, co-70, co-71, co-64, co-65 hold; co-79 pane path: key told 5/5 by hand (Into face), "Pull out" wording 0/5, C2 0/4 by persona: not closed by the persona criterion. No ledger edit here. `pgrep -fa 'chora --headless'` empty at the end.
