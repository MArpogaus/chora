# morning-r1 (playbook beat 1, "Morning", live in mc)

## r1

Branch **claude/morning-r1b**, head **e0acb9813**, base 043384c6 (t174 content) with 89a169ac (demo-playbook-r1) merged as a merge commit (conflict in tests/merge-gate.sh: both steps kept). Pushed. `claude/morning-r1` carries the same work with two commits authored as `Marcel\040Arpogaus` (my shell quoting slip, the identity step caught it); per the PM it stays as it is and the work continues on morning-r1b, rewritten locally with the identity fixed (the merge of 89a169ac is still a merge).

### Diffstat (d38178bbe..e0acb9813, 15 files, +468 -19)
```
demo/morning/{agenda.org,reading.md,seed.sh,Maildir/...}  fixtures: agenda of today, 3 unread mails + 1 read, reading list
demo/playbook.py            |  48 +  stages with `cell:`: a gate script with a session of its own
demo/playbook.yaml          |   8 -  beat 1 from `pending: C0` to a cell stage
docs/configuration.md       |  14 +  the plain readers, MC_MAIL, MC_WEATHER=off
plugins/chora-mc/collectors/morning.py | 115 + readers without emacs / notmuch / network
tests/gate-mc-morning.sh    |  81 +  the gate cell (step `mc-morning`)
tests/merge-gate.sh         |   3 -  step mc-morning
tests/test_morning.py       |  89 +  selftest of the readers (7 tests)
tests/test_playbook.py      |  70 -  cell stages (34 tests)
```
Commits: 4d7710d4e `test:` red (gate cell, fixtures, playbook beat 1, selftest asks for cell stages; the selftest fails on it) · 7f634d5a0 `feat(demo):` cell stages in playbook.py · 92a8f697b `feat(mc):` the readers + docs + selftest · 2f304805a step `mc-morning` · fcbdf1667 poll with gate-lib (sleep ratchet: my 3 `sleep` lines raised it to 931 > 928) · e0acb9813 no bytecode in collectors (ci-check: a `__pycache__` that my selftest left in collectors/ was a gap of the package lists).

### What it is
- **Cell** `tests/gate-mc-morning.sh` (1920x1080, the demo size): `demo/morning/seed.sh DIR` writes an org agenda with the date of today, a Maildir and a reading list; mc starts; the shipped `morning.py` fills the scene (`MC_WEATHER=off MC_MAIL=... MC_READING=...`, proxies unset); `scene.show morning`; `region.put` of the card `screencast` (the documented call; no default rule changed). Asserts, each an `ok:` line: **agenda** (09:30 Standup, Review with Anna on the page), **mail** (the unread Lunch on Friday? and Notes for the demo, 3 new, the read one absent), **lead** (the line `Record a chora screencast`, the task due today, `Water the plants` as also due), **card** (RECORD A CHORA SCREENCAST, Start, Not recording beside it).
- **Collectors, shipped, no demo-only path**: without emacs `morning.py` reads the org files itself (plain timestamps, SCHEDULED/DEADLINE of today, `#+TODO`/`ORG_TODO`; a repeater shows on its own date, ranges not expanded; same `TIME<tab>TEXT` lines as agenda.sh). `MC_MAIL` (Maildir or mbox, Python standard library `mailbox`) takes the place of notmuch; without notmuch `~/Maildir`. `MC_WEATHER=off` asks no weather service (a privacy knob too). Documented in docs/configuration.md.
- **Playbook**: a stage with `cell:` runs the script in its own session (BIN = CHORA_BIN) and is green when it exits 0, SKIPs nothing and prints `ok: NAME:` for each name of `assert`; a beat is cells or acts, not both; a beat of cells starts no take. Beat 1 is PASS: `playbook: 3 PASS, 0 FAIL, 6 PENDING (2:C0 4:C0 6:N2 7:A14 8:A14 9:S3), 1 stage known`.

### Captures (captures/morning-r1/)
- `mc-morning-1920x1080.png`: the page, light theme: the lead "Record a chora screencast" top left, the card with Start top right of the column, The day (09:30, 14:00, Due today), Mail 3 new, To read; weather says "No weather yet." (off).
- `mc-morning-1280x720-lead-only.png`: see finding 1.

### Runs
- Cell alone, 3 times green in a row (the three rc=0 with all five ok lines); also green at 1600x900; `PLAYBOOK_BEATS=1 tests/gate-playbook.sh`: beat 1 PASS.
- Selftests: `tests/test_morning.py` 7 OK, `tests/test_playbook.py` 34 OK.
- Full gate on head e0acb9813, `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --push), the gate stops at the first red cell, so in parts, every step green:
  1. red-first .. chat-keys (31 steps): PASS (an earlier run stopped at identity on the two bad commits, at sleep-ratchet and at ci-check on my own gaps above; fixed).
  2. `doors` FAIL on the first run: `helper-none pass missing pass pass`, `FAIL: 1 cells or checks are not pass` (tiling column `missing`; a red I did not cause); rerun alone: **doors PASS** (376 s).
  3. After doors: `cube` FAIL `FAIL: co-81a: Alt+Escape did not stand back` (not mine); rerun alone: **cube PASS** (179 s). `acts` was cut by the fail-fast: run alone **PASS** (1585 s).
  4. After cube, all remaining 39 steps in one run: **39 PASS, 0 FAIL, 0 SKIP, EXIT 0**, including `mc-morning` and `playbook` (166 s). Last 20 lines:
```
launcher-mc PASS    33s /tmp/merge-gate.MKrBrN/launcher-mc.log
voice-look PASS    32s /tmp/merge-gate.MKrBrN/voice-look.log
agent      PASS    36s /tmp/merge-gate.MKrBrN/agent.log
tiling-keys-more PASS    40s /tmp/merge-gate.MKrBrN/tiling-keys-more.log
tiling-system PASS    13s /tmp/merge-gate.MKrBrN/tiling-system.log
handover   PASS    83s /tmp/merge-gate.MKrBrN/handover.log
mc-scale   PASS    10s /tmp/merge-gate.MKrBrN/mc-scale.log
mc-morning PASS     2s /tmp/merge-gate.MKrBrN/mc-morning.log
tiling-windows PASS   147s /tmp/merge-gate.MKrBrN/tiling-windows.log
watchdog-starved PASS    49s /tmp/merge-gate.MKrBrN/watchdog-starved.log
xp-run     PASS    12s /tmp/merge-gate.MKrBrN/xp-run.log
demo       PASS   182s /tmp/merge-gate.MKrBrN/demo.log
playbook   PASS   166s /tmp/merge-gate.MKrBrN/playbook.log
leak       PASS   471s /tmp/merge-gate.MKrBrN/leak.log
tiling-theme PASS    18s /tmp/merge-gate.MKrBrN/tiling-theme.log
tiling-bar PASS   155s /tmp/merge-gate.MKrBrN/tiling-bar.log
tiling-disc PASS    70s /tmp/merge-gate.MKrBrN/tiling-disc.log
mc-host    PASS    20s /tmp/merge-gate.MKrBrN/mc-host.log
persona-selftest PASS    93s /tmp/merge-gate.MKrBrN/persona-selftest.log
e2e        PASS   268s /tmp/merge-gate.MKrBrN/e2e.log
```
  The gate itself never gave one EXIT 0 over all steps in one run (two reds that passed alone, named above); "EXIT 0" holds for each part. `pgrep -fa 'chora --headless'` empty at the end.

### Findings and what is still missing
1. **The morning page at 1280 px shows only the lead.** At 1280x720 and 1280x800 the sheet is one column that scrolls (a `↓` in the foot): lead, "2 entries today", Weather; The day, Mail and To read are below the fold. At 1600x900 and 1920x1080 it is the four-column paper. The demo is 1080p, so the cell runs at 1920x1080; a 1280 take would show a nearly empty page. A layout item for mc (breakpoint or a smaller type step), not done here.
2. **The card is not on the morning page by a rule.** mc.yaml says "no rule puts it on the screen"; the cell uses `region.put` (a session call, gone at restart). For the take, a `{content: screencast, scenes: [morning], region: right, slot: -3}` rule in the demo's user config does it, but a `rules:` list in a user config replaces the default list entirely (docs/configuration.md), so the demo config must repeat the defaults. A default rule would change every user's morning page: PM/owner call.
3. **"The lead leads to the card"** is asserted as: the lead title and the card title are the same task, the card stands beside the lead with Start. There is no link from the lead to the card (a click on the lead does nothing); beat 2 (Start asks the helper first) is screencast-r3's.
4. **Not covered**: the real sources (emacs agenda.sh, notmuch, wttr.in) are not in the gate (no emacs, notmuch, network here); the shipped path is the same function with them. The collector is run by the cell, not by a timer or by the voice agent ("voice first": beat 1's voice part, the agent reading the brief, is C0).
5. **design/demo-playbook.md row 1** is not edited (claude/session-log: only the report and captures, per the brief). Suggested "Exists today" cell: `mc scene morning (collectors/morning.py: lead, agenda, mail, weather, reading list) from org files and a Maildir without emacs/notmuch (demo/morning, gate cell mc-morning); task card screencast; no voice reading of the brief (C0)`, and "Needs": `voice reads the brief (C0); card on the morning page by a rule; 1280 px layout`.
6. Hooks: pre-commit's commit-message-length (subject 68) and `check-shebang-scripts-are-executable` each stopped one of my commits once; fixed, not bypassed.
