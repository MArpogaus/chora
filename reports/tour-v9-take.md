# tour-v9-take

## r1 (F7, RC 1b, 11)

Head claude/tour-v9-take d40142e4 (session head). Step 0 green: unshallow, cargo check and build, foot ffmpeg waybar swaybg dbus-daemon, PIL. No code, tool or intended.toml change.

### 1 `run.py --check` (all chapters)
`tour: check: 14 red, 0 broken`. xp has no red act; tiling none; mc none; handover 11 of 11 green. The 14 red are all in construct (acts 4..12, 14..18 minus 13: 4,5,6,7,8,9,10,11,12,14,15,16,17,18; 4 green): every one carries `I2: gaps: HEADLESS-1: construct-mode-step-in and construct-mode-turn-left/-right are 9 apart, no whole number of 8` (rv9-2, 1e7cc905); act 11 also `I6` on the CONSTRUCT · CUBE key overlay. Not fixed. (The xp/tiling/mc lines of the check output were cut by my own `tail`; the full take below shows the same: xp 31 acts 30 green 1 known (act 31: "known act 31 is green: drop known", I4 ca-4), tiling 28 green, mc 22 green, construct 4 green 14 red, handover 11 green.)

### 2 Full take
`TOUR_OUT=... demo/tour/run.py` all five chapters (xp, tiling, mc light and dark, construct, handover): `tour: record: 14 red, 0 broken`, same 14 red construct acts. Joined MP4 `tour-all.mp4`: 6.9 MB (limit 19 MB, no re-encode, no crf), 326 s. 106 stills.

### 3 v8 comparison (tests/tour-diff.py, baseline replay 733967aa built in a worktree, `TOUR_BASELINE=1`, `--intended demo/tour/intended.toml`)
Baseline: xp, tiling, mc taken; construct stops at `construct.cube.list` (no exported method) -> 4 captures `baseline: none`; handover BROKE at handover.py:190 (`mid("id:xp-ctx-1-0")` is None on the old build, same as r4; `baseline_none` covers the rest, 7 rows `none` plus 4 open).

| chapter | acts | same | change | open | regression | none |
|---|---|---|---|---|---|---|
| xp | 31 | 0 | 7 | 23 | 1 | 0 |
| tiling | 28 | 1 | 3 | 24 | 0 | 0 |
| mc | 22 | 0 | 3 | 18 | 1 | 0 |
| construct | 18 | 0 | 0 | 13 | 1 | 4 |
| handover | 11 | 0 | 0 | 4 | 0 | 7 |
| total | 110 | 1 | 13 | 82 | 3 | 11 |

r4 (record-v9, report): 1 same, 21 change, 88 regression, 0 open (xp 0/0/31, tiling 1/20/7, mc 0/1/21, construct 0/0/18, handover 0/0/11). Now: 1 same, 13 change, 82 open, 3 regression, 11 none. The rows are not comparable one to one: since r4 the head carries cc71e5d9 "no unproven row passes as change (rtb2-1..4)": a diff with a row of intended.toml whose cause is not proven now reads `open` (exit 1 on F7), where r4 read it `change` or `regression`; and handover is counted `none` where the baseline has no capture. So the 85 open+regression acts are what r4 called 88 regression and 21 change, less the rows now judged `none` and 3 acts that went to `change`. I did not re-judge any row. tour-diff exits 1 (82 open, 3 regression).

Regression acts (3), each with its check line:
- c4 (construct, Q): flipped I6 (cand red I2, I6); scene: `construct-door-clock`, `-door-helper`, `-door-keys`, `-door-lock` (and their text nodes) missing in the baseline only. Check lines: I2 construct-mode-step-in/turn-left 9 apart (rv9-2); I6 as in r4 table (construct help/key list sizes).
- m1c (mc, Q): unnamed `pixel` plus scene: `mc-r0-right-notify` and `-notify-title` missing in the baseline only, `mc-r1-right-chat-door*` rects 84 px higher (194 -> 110), `mc-r1-right-chat-key` 58 -> 60 wide. No flipped check. Cause not found by me (r4: mc page divergence fa7faabd and the notify card, 675ebd55).
- x6b (xp, Q): unnamed `missing`; `hud-card` 312x188 -> 312x208 and moved (946,292 -> 858,298), meta gains the line "Typing does not answer."; no flipped check. Cause not found by me (the hud card text is new at the head).
The 82 open acts (cause row present, not proven) are in `tour-diff-r1.txt` (one line each: act, capture, verdict, cause or unnamed kinds, unmeasured checks).

### 4 Contact sheet
`tour-v9-sheet.png`, 1920 x 1890, all 106 stills, 8 columns of 240 x 135 with the still name on each. I made it with PIL, not `demo/tour/sheet.sh`: that script lays out 2 columns, 106 stills would be 19 000 px high.

### 5 Where the files are (deviation, say plainly)
The brief asks for `media/tour-v9.mp4` and `media/tour-v9-sheet.png` on claude/tour-v9-take. The commit was refused by the repository's hooks and I did not bypass them: `no-session-files` (media/ not allowed in the repository) and `check-added-large-files` (500 KB limit, mp4 6740 KB, sheet 780 KB). Nothing was pushed to claude/tour-v9-take (it stays at d40142e4). The files are on claude/session-log, which holds media/ already: `media/2026-11-24/tour-v9/` (tour-v9.mp4, tour-v9-sheet.png, tour-diff-r1.txt and .json, timeline-table.md). The PM can publish from there.

`pgrep -fa 'chora --headless'` empty at the end.

## PM note r1

- Run-only round, nothing to merge. Done when met except the media place: the brief (PM) named a place the hooks refuse (media/ and 500 KB on product branches); the lane was right not to bypass. Brief fault, not the lane's; the next take brief names media/<date>/ on claude/session-log. Published on the status page as status/video/tour-v9.mp4. Next: tour-v9-judge r1.

## r2 (F7, RC 1b, 11)

Head claude/tour-v9-take-r2 e39448ad (session head, t139 green, tour-base r8 in). Step 0 green: unshallow, cargo check and build, foot ffmpeg waybar swaybg dbus-daemon, PIL. No code, tool or intended.toml change. The baseline 733967aa was built in a worktree and replayed with `TOUR_BASELINE=1` as in r1.

### 1 `run.py --check` (all chapters)
`tour: check: 14 red, 0 broken`. xp, tiling, mc, handover: no red act. construct: 14 red (acts 4..12, 14..18; act 13 is green with 1..3), same set as r1: every one `I2: gaps: HEADLESS-1: construct-mode-step-in and construct-mode-turn-left/-right are 9 apart, no whole number of 8` (rv9-2); act 11 also ten `I6` (the CONSTRUCT · CUBE key overlay: heads 11 px, the guide wants 14 px). Also `known act 2 is green: drop known` (xp, I3 ca-3) and in the take xp act 31 is the one `known`. Not fixed.

### 2 Full take
All five chapters: `tour: record: 14 red, 0 broken`, the same 14 construct acts. xp 31 acts 30 green 1 known; tiling 28 green; mc 22 green; construct 4 green 14 red; handover 11 green. Joined MP4 `tour-all.mp4` 6.3 MB (limit 19 MB: no re-encode, no crf). 106 stills.

### 3 v8 comparison (tests/tour-diff.py, baseline 733967aa replay, `--intended demo/tour/intended.toml`)
Baseline take: xp, tiling, mc taken (81 red rows on the old build, expected); construct stops at `construct.cube.list` (no exported method), 4 captures `baseline: none`; handover BROKE at the same place as r1 (the old build has no `id:xp-ctx-1-0`); the captures it reached count below.

| chapter | acts | same | change | open | regression | none |
|---|---|---|---|---|---|---|
| xp | 31 | 0 | 0 | 31 | 0 | 0 |
| tiling | 28 | 1 | 0 | 27 | 0 | 0 |
| mc | 22 | 0 | 0 | 16 | 6 | 0 |
| construct | 18 | 0 | 0 | 14 | 0 | 4 |
| handover | 11 | 0 | 0 | 0 | 4 | 7 |
| total | 110 | 1 | 0 | 88 | 10 | 11 |

r1 (take on d40142e4): 1 same, 13 change, 82 open, 3 regression, 11 none (xp 0/7/23/1, tiling 1/3/24/0, mc 0/3/18/1, construct 0/0/13/1 +4 none, handover 0/0/4/0 +7 none). Now: 1 same, 0 change, 88 open, 10 regression, 11 none. tour-base r5..r8 changed the verdict logic (every scene row lists its nodes, every pixel row its boxes; a row that does not name the diff absorbs nothing), so the 13 `change` of r1 are all `open` or `regression` now: the rows no longer absorb what they did not list. xp 0 regression (r1: x6b), construct 0 regression (r1: c4). I did not re-judge or edit any row. tour-diff exits 1.

Regression acts (10), each with its check line. No check flipped in any of them (the old build measures none of I2 I5 I6 I9 I12 I13: "not measured"); each is an unnamed scene or pixel diff:
- h1, h1b (handover, Q): unnamed `rect`; `construct-hud*` (5 nodes) missing in the baseline only; `construct-start-help-0` 54 -> 29 wide and moved (694 -> 752), `construct-start-help-1` missing in the baseline only; pixel blobs at the bottom-right pager (1052..1100, 694..716), 0.5 % and 0.7 % of the pixels.
- h1c, h1d (handover, Q): same scene rows; pixel 15.2 % and 15.4 % (blob 22,22 95x532 and 100x532: the left column).
- m1, m1c (mc, Q): unnamed `rect`; `mc-r0-right-chat-door*`/`-key`/`-state`/`-title` 84 px higher (194 -> 110), `-chat-key` 58 -> 60 wide; m1c also `mc-r0-right-notify`, `-notify-title` missing in the baseline only. Pixel 0.0.
- m7b (mc, Q): `added`; the notify nodes missing in the baseline only, `mc-r1-header-head` 101 -> 223 wide, chat rows 84 px higher. Pixel 0.0.
- m7c, m8, m8b (mc, Q): `added`; `mc-r0-footer-*`, `mc-r0-header-*`, `-right-chat-*` have no rect on the baseline (`None -> ...`), the baseline page is another one at those acts. Pixel 0.2 %, 1.9 %, 0.1 %; blobs at (201,98) and (204,98) 1x33, (888,378) 336x1, (505,305) 18x15.
Cause not found by me for any (r1 named: the mc page divergence fa7faabd and the notify card 675ebd55; the same rows are the likeliest, not proven). The 88 open acts (cause row present, not proven) are in `tour-diff-r2.txt`, one line each.

### 4 Contact sheet
`tour-v9-sheet.png`, 1920 x 1890, all 106 stills, 8 columns of 240 x 135 with the still name on each, made with PIL. `demo/tour/sheet.sh` lays out 2 columns: 106 stills would be 19 000 px high.

### 5 Where the files are (deviation, say plainly)
The brief asks for `media/tour-v9.mp4` and `media/tour-v9-sheet.png` on claude/tour-v9-take-r2. The commit was refused by the hooks again, as in r1: `no-session-files` (no media in the repository) and `check-added-large-files`. I did not bypass them and pushed nothing to claude/tour-v9-take-r2 (it stays at e39448ad). The files are on claude/session-log in `media/2026-11-25/tour-v9-r2/`: `tour-v9.mp4` (6.3 MB), `tour-v9-sheet.png`, `tour-diff-r2.txt` and `.json`, `timeline-table.md`.

`pgrep -fa 'chora --headless'` empty at the end.

## r3 (F7, RC 1b, 11)

Head claude/tour-v9-take-r3 3098926e (session head, t162 green; tour-rows r5 and tour-fix r1-r2 in). Step 0 green: unshallow, cargo check and build, foot ffmpeg waybar swaybg dbus-daemon, PIL. No code, tool or intended.toml change. Baseline 733967aa built in a worktree, replayed with `TOUR_BASELINE=1` (the head's harness, `TOUR_REPO` on the worktree), each chapter its own TOUR_OUT.

### 1 `run.py --check` (all chapters)
`tour: check: 12 red, 0 broken`. xp 31 acts 30 green 1 known; tiling 28 green; mc 22 green; handover 11 green; construct 18 acts 6 green 12 red (acts 4, 7..12, 14..18), every one `I2: gaps: HEADLESS-1: construct-mode-step-in and construct-mode-turn-left/-right are 9 apart, no whole number of 8` (co-44, open, COSMETIC). r2 had 14 red: act 11's ten `I6` (key overlay chips, 11 px) and acts 5 and 6 are gone. Also `known ... is green: drop known` for xp 31 (I4 ca-4), tiling 24 (ti-29), mc 4, 5, 6 (I5 notice over the column), handover 2 (I3 ca-3); `AUDIT [('s1','xp')]`. Not fixed.

### 2 Full take
All five chapters: `tour: record: 12 red, 0 broken`, the same 12 construct acts; xp 30 green 1 known, tiling 28, mc 22, construct 6 green 12 red, handover 11. Joined MP4 (the five `tour-all.mp4` joined with ffmpeg concat, stream copy) **7.0 MB**, 327 s; limit 19 MB: no re-encode, no crf. 106 stills.

### 3 v8 comparison (tests/tour-diff.py, `--intended demo/tour/intended.toml`)
v8 take: xp 31 red (old build, expected), tiling 28 red, mc 22 red, construct stops after c3 with 1 `baseline: none` note, handover BROKE (Send To TypeError on the old build); same as r2.

| chapter | acts | same | change | open | regression | none |
|---|---|---|---|---|---|---|
| xp | 31 | 0 | 31 | 0 | 0 | 0 |
| tiling | 28 | 1 | 27 | 0 | 0 | 0 |
| mc | 22 | 0 | 19 | 0 | 3 | 0 |
| construct | 18 | 0 | 12 | 0 | 2 | 4 |
| handover | 11 | 0 | 4 | 0 | 0 | 7 |
| **r3 total** | 110 | 1 | 93 | 0 | 5 | 11 |
| r2 total | 110 | 1 | 0 | 88 | 10 | 11 |

r2 by chapter: xp 0/0/31/0, tiling 1/0/27/0, mc 0/0/16/6, construct 0/0/14/0 (+4 none), handover 0/0/0/4 (+7 none). Now 88 open -> 0 and 93 change: the rows of tour-rows r5 and tour-fix absorb what they name. tour-diff exits 1 (5 regression).

Regression acts (5), each with its check line. No check flipped in any (I2 I5 I6 I9 I12 I13 "not measured" on the old build):
- **c5d** (construct, Q): unnamed `visible`, `rect`, `missing`, `added`, `pixel`. v9 steps into face 0 (face-0 rect 375x261 -> full frame 1280x720; cube edge, face-1, mirrors, floats gone), v8 stays stood back. Still a regression: **yes** (rtf1-1, no row possible, comparability of the replay, not a look defect).
- **c5e** (construct, Q): unnamed `pixel` (face-0 full frame, face-1/mirrors/floats gone as c5d). Still a regression: **yes** (rtf1-1).
- **m8** (mc, Q): unnamed `pixel`; the launcher without icons on a dark ground, blob at about [463, 198, 354, 324]; scene rows (footer, header, chat rects `None -> ...`) are named, the pixels are not. Still a regression: **yes** (rtr4-2, MINOR, open).
- **m6, m6b** (mc, Q): unnamed `missing`, **new since r2** (r2: open). Baseline-only nodes: `mc-r0-right-notify-0`, `-notify-0-time`, `-notify-title` (a notice card in v8 at that moment, none in v9), `mc-r1-right-doors-*` (lock, power, programs, screenshot, volume, each with `-hit` and `-mark`), `mc-r1-right-keys-12-key-hit/-mark`, `-2-key-hit/-mark`, `-keys-title-rule`. Rows for m6 exist (675ebd55 notices out of the column, 798fdc33, 6fa86c16, fa7faabd) but none lists these nodes, so they do not absorb them. Pixel clean (no unnamed pixel diff). Cause likeliest the page divergence fa7faabd plus 675ebd55 (not proven); m6b shows the same missing set plus footer/header rect moves that rows name.

c5d, c5e, m8 are filed regressions (rtf1-1, rtr4-2); m6 and m6b are new and want rows or a look from the next rows lane. The 93 `change` and 1 `same` are per act in `tour-diff-r3.txt`.

### 4 Contact sheet
`tour-v9-sheet.png`, 1920 x 1890, all 106 stills, 8 columns of 240 x 135 with the still name on each (PIL, as r2; `demo/tour/sheet.sh` lays out 2 columns, 106 stills would be 19 000 px high).

### 5 Where the files are (deviation, say plainly)
The brief asks for `media/tour-v9.mp4` and `media/tour-v9-sheet.png` on claude/tour-v9-take-r3. The commit was refused by the hooks again, as in r1 and r2: `no-session-files` (no media in the repository) and `check-added-large-files`. I did not bypass them; nothing was pushed to claude/tour-v9-take-r3 (stays at 3098926e). The files are on claude/session-log in `media/2026-11-28/tour-v9-r3/`: `tour-v9.mp4` (7.0 MB), `tour-v9-sheet.png`, `tour-diff-r3.txt` and `.json`, `timeline-table.md`.

`pgrep -fa 'chora --headless'` empty at the end.

## r4 (F7, RC 1b, 11)

Head claude/tour-v9-take-r4 85cd4585 (t164b head: t163 275acd1e, tour-rows r6, mc-minor r6, tiling-minor r3). Step 0 green: unshallow, `cargo check --workspace` and `cargo build --workspace` (exit 0), foot ffmpeg waybar swaybg dbus-daemon, PIL 13.0.0. No code, tool or intended.toml change. The v8 baseline 733967aa built in a worktree (`cargo build --workspace` exit 0), replayed with `TOUR_BASELINE=1` and `TOUR_REPO` on the worktree, each chapter in its own output folder, then merged for tour-diff.

### 1 `run.py --check` (all chapters)
`tour: check: 12 red, 0 broken`. xp 31 acts 30 green 1 known; tiling 28 green; mc 22 green; handover 11 green; construct 18 acts 6 green 12 red (acts 4, 7..12, 14..18), every one `I2: gaps: HEADLESS-1: construct-mode-step-in and construct-mode-turn-left/-right are 9 apart, no whole number of 8` (co-44, open, COSMETIC). Same as r3. Not fixed.

### 2 Full take
`tour: record: 12 red, 0 broken`, the same 12 construct acts. 106 stills. Joined `tour-all.mp4` **6 358 KB** (6.36 MB, limit 19 MB): no re-encode, no crf.

### 3 v8 comparison (tests/tour-diff.py, `--intended demo/tour/intended.toml`)
v8 replay: xp 31, tiling 28, mc 22 red (old build, expected); construct stops after c3 with 4 `baseline: none` (c3e, c3f, c3g, c3h); handover BROKE (as r3).

| chapter | acts | r3 same / change / open / regression / none | r4 same / change / open / regression / none |
|---|---|---|---|
| xp | 31 | 0 / 31 / 0 / 0 / 0 | 0 / 31 / 0 / 0 / 0 |
| tiling | 28 | 1 / 27 / 0 / 0 / 0 | 1 / 26 / 0 / **1** / 0 |
| mc | 22 | 0 / 19 / 0 / 3 / 0 | 0 / 20 / 0 / **2** / 0 |
| construct | 18 | 0 / 12 / 0 / 2 / 4 | 0 / 12 / 0 / 0 / 6 |
| handover | 11 | 0 / 4 / 0 / 0 / 7 | 0 / 0 / 0 / **4** / 7 |
| **total** | 110 | 1 / 93 / 0 / 5 / 11 | **1 / 89 / 0 / 7 / 13** |

tour-diff exits 1 (7 regression). Output: `tour-diff-r4.txt` and `.json` (in the scratchpad, see 5).

**The 5 r3 regressions, still one?**
- c5d, c5e (construct): **no**, now `none` (baseline-none row of tour-rows r6, rtf1-1).
- m8 (mc, pixel): **no**, now `change` (row of tour-rows r6).
- m6, m6b (mc, missing): **no**, now `change` (row 4363de11 and the others).

**The 7 regressions of r4** (none is named by a row; every check of the act is green on the take, timeline-table `check` column):
- **h1, h1b, h1c, h1d** (handover, Q; acts 1..4, stills 05-01-two-screens, 05-02-start, 05-03-editor-open, 05-03b-typed-on-xp): unnamed `rect`. Check line: `handover: 11 acts, 11 green`. Scene diff: `mc-r0-right-chat-door` 194 -> 110, `mc-r0-right-keys-*` and `mc-r0-right-chat-*` y shifted up by 84 px, `mc-s-agenda-page` h 608 -> 587, `construct-start-help-0` rect, `xp-item-3/4` text `UXTerm`/`XTerm` -> `Foot`/`Foot Client`. h1c and h1d have pixel blobs over the top left (fraction 0.15 of the frame) that the verdict does not list as unnamed (only `rect` is listed).
- **m3b** (mc light, Q, act 03-08-alarm-light): unnamed `pixel` (blob [160, 585, 278, 79], 4.7 % of the frame) and `rect` of the footer and header. Check line: `mc (light) green`.
- **m9** (mc dark, Q, act 03-13-chat-dark): unnamed `pixel` (small blobs, 0.17 % of the frame). Check line: `mc (dark) green`.
- **t9** (tiling, Q, act 02-28-chat): unnamed `meta` on `hud-chat`: the take shows `Atlas · idle` with no conversation, v8 shows the whole exchange; plus the tile rects of the tiling window (shell, code, page, 1-2 px). Check line: `tiling: 28 green`.

Still regression: **yes** for all seven (no row, no cause found). Likeliest cause, not proven: the head moved since r3 (3098926e to 85cd4585): plugins/chora-mc layout.rs, rooms.rs, agent.rs, main.rs, scenes/agenda.yaml (mc-minor r6: a cut side panel, the urgent title, the empty agenda); plugins/chora-tiling/src/main.rs (tiling-minor r3); crates/chora-kit/src/launcher.rs (the Apps list). The r4 take shows those layouts, so the rows of r6 cover only the r3 diffs. I did not check per commit, and I did not test a second take of this head for run-to-run variance (a take of 85cd4585 twice would settle the t9 chat text, which is the only one that looks like a timing effect).

### 4 Contact sheet
`tour-v9-sheet.png`, 1920 x 1890, all 106 stills, 8 columns of 240 x 135 with the still name on each (PIL, as r2 and r3; `demo/tour/sheet.sh` lays out 2 columns, 106 stills would be 19 080 px high).

### 5 Where the files are (deviation, say plainly)
The brief asks for `media/tour-v9.mp4` and `media/tour-v9-sheet.png` on claude/tour-v9-take-r4. The commit was refused by the hooks again, as in r1 to r3: `no-session-files` (media in the repository) and `check-added-large-files` (6358 KB and 807 KB over 500 KB). I did not bypass them and did not put media on claude/session-log (only this report). Nothing new was pushed to claude/tour-v9-take-r4 (stays at 85cd4585). The files are in the session scratchpad: `joined MP4` = `<scratchpad>/take/tour-all.mp4`, sheet = `<scratchpad>/tour-v9-sheet-r4.png`, tour-diff = `<scratchpad>/tour-diff-r4.txt` and `.json`, timeline = `<scratchpad>/take/timeline-table.md`, where `<scratchpad>` is /tmp/claude-0/-home-user-chora/dbafd057-3561-5568-9446-e914cf0ffc1d/scratchpad.

`pgrep -fa 'chora --headless'` checked before ending.

## r5 (F7, RC 1b, 11)

Head claude/tour-v9-take-r5 96a54a72 (t167 head: t166 plus tour-rows r7). Step 0 green: `git fetch --unshallow`, `cargo check --workspace` and `cargo build --workspace` (exit 0), foot ffmpeg waybar swaybg dbus-daemon present, PIL 13.0.0. The v8 baseline 733967aa built in a worktree (`cargo build --workspace` exit 0), replayed with `TOUR_BASELINE=1` and `TOUR_REPO` on the worktree, each chapter in its own folder, then merged for tour-diff. No code, tool or intended.toml change.

### 1 `run.py --check` (all chapters)
`tour: check: 12 red, 0 broken`. xp 31 acts 30 green 1 known; tiling 28 green; mc 22 green; handover 11 green; construct 18 acts 6 green 12 red (acts 4, 7..12, 14..18), every one `I2: gaps: HEADLESS-1: construct-mode-step-in and construct-mode-turn-left/-right are 9 apart, no whole number of 8` (co-44, open, COSMETIC, intended.toml line 234 to 246). Same as r3 and r4. Not fixed.

### 2 Full take
`tour: record: 12 red, 0 broken`, the same 12 construct acts. 106 stills. Joined `tour-all.mp4` 6 875 584 bytes (6.9 MB, limit 19 MB): no re-encode, no crf.

### 3 v8 comparison (tests/tour-diff.py, `--intended demo/tour/intended.toml`)
v8 replay: xp 31, tiling 28, mc 22 red (old build, expected); construct stops after c3 with 4 `baseline: none` (c3e, c3f, c3g, c3h); handover BROKE after h1d (as r3 and r4).

| chapter | acts | r4 same / change / open / regression / none | r5 same / change / open / regression / none |
|---|---|---|---|
| xp | 31 | 0 / 31 / 0 / 0 / 0 | 0 / 31 / 0 / 0 / 0 |
| tiling | 28 | 1 / 26 / 0 / 1 / 0 | 1 / 26 / 0 / 1 / 0 |
| mc | 22 | 0 / 20 / 0 / 2 / 0 | 0 / 21 / 0 / 1 / 0 |
| construct | 18 | 0 / 12 / 0 / 0 / 6 | 0 / 12 / 0 / 0 / 6 |
| handover | 11 | 0 / 0 / 0 / 4 / 7 | 0 / 4 / 0 / 0 / 7 |
| **total** | 110 | **1 / 89 / 0 / 7 / 13** | **1 / 94 / 0 / 2 / 13** |

tour-diff exits 1 (2 regressions). Output: `tour-diff-r5.txt` and `.json` in the session scratchpad (see 5).

**The 7 regressions of r4, now:**
- **h1, h1b, h1c, h1d** (handover): **change** now (rows of tour-rows r7, 4 rect rows of 463487de4).
- **m3b** (mc light): **change** now (1 pixel row of tour-rows r7).
- **m9** (mc dark, Q, act 03-13-chat-dark): **still a regression**. Check line: `green` (timeline row 3b, 03-13-chat-dark). Unnamed kind `pixel`, 6 blobs, 0.17 % of the frame: [201, 98, 1, 33], [204, 98, 1, 33], [884, 594, 2, 17], [888, 378, 336, 1], [913, 588, 87, 1], [1096, 588, 128, 1]. The first three are the blobs that r7 saw as `change` and named by the rows of 675ebd55 and fa7faabd; the three 1 to 2 px lines at y 378 and y 588 are new in this take and no row names them. The scene diff of m9 (117 entries) has no unnamed kind: every one is named by a row.
- **t9** (tiling, Q, act 02-28-chat): **still a regression**. Check line: `green` (timeline row 2, 02-28-chat). Unnamed kind `meta` on `hud-chat`: the v8 baseline shows the whole exchange (`You Please tidy the notes for Friday. ... summary.`), this take shows `Atlas · idle` only. This is the timing fault of rtr7-1 (findings/tiling.md, no row), reproduced: r4 showed the same, r7 had the exchange in 5 of 6 takes. The line that does not wait is demo/tour/chapters/tiling.py:248.

Cause of m9 and t9 not found; no row added (a row for what I cannot see is not a row). rtr7-1 and rtr7-2 (findings/tiling.md, findings/mc.md) stay open; rtr7-2 asks for the take's tour-diff json and stills under media/, which is what this report's section 5 could not do.

### 4 Contact sheet
`tour-v9-sheet.png` (scratchpad, see 5): 1636 x 1838, all 106 stills, 8 columns of 200 x 113 with the still name on each, 64-colour PNG, 175 KB (under 500 KB). A 240 px JPEG of the same layout is 440 KB, also under the limit. `demo/tour/sheet.sh` is not used: its 2-column layout would be far taller for 106 stills.

### 5 Where the files are (deviation, say plainly)
The brief asks for `media/tour-v9.mp4` and `media/tour-v9-sheet.png` on claude/tour-v9-take-r5. The commit was refused by the hooks again, as in r1 to r4: `no-session-files` (media in the repository) and `check-added-large-files` (media/tour-v9.mp4 6715 KB over 500 KB). I did not bypass them (no --no-verify) and did not put media on claude/session-log (only this report). Nothing new was pushed to claude/tour-v9-take-r5 (stays at 96a54a72). The files are in the session scratchpad `/tmp/claude-0/-home-user-chora/517cba6d-78fc-508c-b5d6-2049cd3c1ba2/scratchpad/`: joined MP4 `take/tour-all.mp4`, sheet `tour-v9-sheet-r5.png` (in `tour-v9-sheet-r5-small.png`) and `tour-v9-sheet-r5.jpg`, tour-diff `tour-diff-r5.txt` and `.json`, the check and take logs `check-r5.log` and `take-r5.log`, timeline `take/timeline-table.md`.

`pgrep -fa 'chora --headless'` checked before ending.

## r6 (F7, RC 1b, 11)

Head claude/tour-v9-take-r6 6c283081 (t168 head: t167 plus tour-rows r8). Step 0 green: `git fetch --unshallow`, `cargo check --workspace` and `cargo build --workspace` (both exit 0), foot ffmpeg waybar swaybg dbus-daemon present, PIL 13.0.0. The v8 baseline 733967aa built in a worktree (`cargo build --workspace` exit 0), replayed with `TOUR_BASELINE=1` and `TOUR_REPO` on the worktree, one folder per chapter, merged for tour-diff. No code, tool or intended.toml change.

### 1 `run.py --check` (all chapters)
`tour: check: 12 red, 1 broken`. xp 31 acts 30 green 1 known; mc 22 green; handover 11 green; construct 18 acts 6 green 12 red (the co-44 gap check HEADLESS-1, as in r3 to r5, open, not fixed).
**tiling BROKE** at t9: `RuntimeError: tiling: the exchange did not land in the chat in 30 s (it says 'Atlas · idle')`, raised in `wait_for_exchange` (demo/tour/chapters/tiling.py:168), called from tiling.py:268. Not fixed.

### 2 Full take
`tour: record: 12 red, 1 broken`: the same tiling break at t9, so the tiling chapter wrote no rows and no clip. Construct 12 red (same co-44 check), handover 11 green, mc 22 green, xp 31 (30 green, 1 known). 105 stills. Joined `tour-all.mp4` 4 090 421 bytes (4.1 MB, under 19 MB, no tiling clip). Media is not committed (hooks); see 5.

### 3 Counts, r5 against r6
v8 baseline (733967aa replay) against take r6, `tests/tour-diff.py --intended demo/tour/intended.toml`. The r5 figures are from its section above (its raw files are not in this container).

| chapter | acts | r5 same / change / open / regression / none | r6 same / change / open / regression / none |
|---|---|---|---|
| xp | 31 | 0 / 31 / 0 / 0 / 0 | 0 / 31 / 0 / 0 / 0 |
| tiling | 28 | 1 / 26 / 0 / 1 / 0 | 1 / 22 / 0 / 5 / 0 |
| mc | 22 | 0 / 21 / 0 / 1 / 0 | 0 / 20 / 0 / 2 / 0 |
| construct | 18 | 0 / 12 / 0 / 0 / 6 | 0 / 12 / 0 / 0 / 6 |
| handover | 11 | 0 / 4 / 0 / 0 / 7 | 0 / 4 / 0 / 0 / 7 |
| **total** | 110 | **1 / 94 / 0 / 2 / 13** | **1 / 89 / 0 / 7 / 13** |

Verdict: tour-diff exits 1 (regressions). Open 0 in both.

**t9 is still a regression, and worse.** r5 had t9 as a meta diff (hud-chat without the exchange). In r6 the tiling chapter stops at t9: t9, t9b, t10, t10b and t10c are `missing capture` (all the tiling captures from t9 on). The fault is the exchange not landing within the 30 s bound of `wait_for_exchange` (rtr7-1; r8 had 3 of 3 takes land). It reproduced in the check and in the take.

**m9 is still a regression.** Pixel diff, the same six blobs as r5: [201, 98, 1, 33], [204, 98, 1, 33], [884, 594, 2, 17], [888, 378, 336, 1], [913, 588, 87, 1], [1096, 588, 128, 1].

**m5b is new** (mc light, Q, pixel): not a regression in r5. Blobs [203, 98, 1, 33], [205, 98, 1, 33], [888, 378, 336, 1], [937, 406, 287, 1] and four small glyph boxes: the same kind as m9. Not traced.

### 4 m9 trace
Kept in the lane scratchpad: `m9.Q.png` of this take and of the v8 replay, `tour-diff-r6.json` (its m9 entry in `m9-tour-diff-entry.json`), crops `m9-blob1..6.png` (box, 40 px margin, x4, v8 left, r6 right). The crops are published on the Artifact (section 5).

The m9 still is **not only a pixel line**: this take shows the Agenda page with the chat composer open ("Write to Atlas"); the v8 replay shows the Agents page with the keys column. Per blob:
1. (201, 98, 1, 33): position. The divider after the page number moves from x 204 (v8) to x 201 (r6), because the header glyph is 3 (AGENTS) in v8 and 1 (AGENDA) in r6.
2. (204, 98, 1, 33): position. The v8 divider at x 204 is absent in r6 (same move as 1).
3. (884, 594, 2, 17): text. r6 has the chat caret (light, mean 217,212,201) next to "Write to Atlas"; v8 has the keys column text there.
4. (888, 378, 336, 1): presence. v8 has the grey rule above KEYS (mean 66,66,64); r6 has no keys section.
5. (913, 588, 87, 1): presence. A grey rule at y 588 (mean 66,66,64) in r6 only: the top rule of the chat composer.
6. (1096, 588, 128, 1): presence. The same composer rule, right part, in r6 only.

Cause of the scene difference not found: the act captured a different page in this take. rtr7-2 stays open; the raw files of this take are now kept (lane scratchpad) and on the Artifact.

### 5 Media (not committed)
- Contact sheet: `tour-v9-r6-sheet.jpg`, 1600 x 1778, 105 stills, 8 columns of 200 x 113 with the still name on each, 372 KB. Not `demo/tour/sheet.sh` (its 2-column 640 x 360 layout would be about 19 000 px tall for 105 stills), the same deviation as r5.
- Artifact, private, page "chora tour v9 r6": **https://claude.ai/artifact/E6ZdRuU4R5Q6yXU33JZhaM** (version 3). Assets: the joined MP4 (4.1 MB), the sheet and the six m9 crops, all 8 uploads accepted. The page holds the counts table, the regressions and the m9 trace.
- Media pushes to branches are refused by the hooks (`no-session-files`, `check-added-large-files`), as in r1 to r5. Nothing was committed to claude/tour-v9-take-r6 or any media path. No `--no-verify`.

### Open
- rtr7-1 (t9): not fixed. The exchange did not land in 30 s in 2 of 2 runs here (check and take), against 3 of 3 in r8. Next: the latency of the helper answer versus the 30 s bound in `wait_for_exchange`.
- rtr7-2 (m9): the trace above shows the page differs (Agenda with chat against Agents with keys), so the m9 still is not the same act state as v8. No row added.

`pgrep -fa 'chora --headless'` checked before ending.

## r7 (F7, RC 1b, 11): the t171 head, all five chapters; the v8 replay breaks in four chapters, so the r6 counts are not reproduced

Head claude/tour-v9-take-r7 56ee05d5 (t171 head: tour-rows r9 dc1192cb9 is an ancestor). Step 0 green: `git fetch --unshallow`, `cargo check --workspace` and `cargo build --workspace` (both exit 0), foot ffmpeg waybar swaybg dbus-daemon present, PIL 13.0.0. No code, tool or intended.toml change.

### 1 `run.py --check` (all chapters)
`tour: check: 12 red, 0 broken`. xp 31 acts, 30 green, 1 known (ca-1 at act 18 and the known act 31 note from the run); **tiling 28 of 28 green** (t9 holds on the head); mc 22 of 22 green; handover 11 of 11 green; construct 18 acts, 6 green, 12 red: the co-44 gap check `I2: gaps: HEADLESS-1: construct-mode-step-in and construct-mode-turn-left/right are 9 apart` (known, not fixed).

### 2 Full take (all five chapters, one process)
`tour: record: 12 red, 0 broken`. Same construct reds only; no BROKE; tiling records 28 green. Joined `tour-all.mp4` 6 478 394 bytes (6.5 MB, under 19 MB). Media not committed (hooks).

### 3 v8 baseline replay (733967aa) and counts: NOT reproduced
Built the worktree (`cargo build --workspace` exit 0) and replayed each chapter with `TOUR_BASELINE=1`, `TOUR_REPO` on the worktree, one folder per chapter. Four of five chapters BROKE on the v8 build, not at a NO_METHOD line, so no `baseline: none` and no captures:
- xp: `RuntimeError: no node id:hud-figure` (xp.py:148, aim).
- tiling: `the exchange did not land in the chat in 30 s (it says '')` (tiling.py:168, from :268).
- construct: `scene did not stand: ... scene-cube.sh: chora-xp shows no taskbar on the last face`.
- handover: `TypeError: 'NoneType' object is not subscriptable`.
- mc: ran all 22 acts (every check red on v8: `I1: mc answers no state.get`, `I3` focus), no BROKE.

So the r6-style table (r5 vs r6 per chapter) cannot be produced from this run, and I did not re-derive it. `tests/tour-diff.py` on the mc captures alone (`base-mc/captures` vs the matching take captures): 22 `regression`, each with unnamed `added` scene nodes that exist only in the candidate (`hud-rows`, `mc-r0-right-chat-slot`, `mc-r0-right-chat-close*`, `mc-s-*-more`, plus HEADLESS-1 rect moves). This is not the r6 mc result (0 / 20 / 0 / 2 / 0) and I did not establish why: the baseline scene differs from r6's, and the intended rows do not absorb these added nodes for every act.

**Verdicts (this run):**
- **t9**: not decided against v8 (no tiling baseline capture). On the head the exchange lands: tiling check and record both 28 green, no break. rtr7-1 is closed by tour-rows r9.
- **m9**: the mc diff lists it as a regression, but the cause is the unnamed candidate-only nodes above, not the r6 pixel blobs. No pixel or `--json` blob check was run, so the r6 blob verdict (six blobs) is undetermined here.
- **m5b**: same as m9; undetermined.

### 4 Not done
- No per-blob crops (step 4), because the m9/m5b pixel verdict needs the baseline scene to match r6's, which it does not.
- No contact sheet and no Artifact page (step 5). The Artifact page should be a Data type (counts table, metrics), started from its `type_url`, with the MP4 and sheet as assets. Not published yet.

### Open
- The v8 replay: xp, tiling, construct and handover break on the baseline build with the head's chapter scripts, which means the chapter scripts drive acts the old build cannot run. Next: check whether r6 ran the baseline with the head's `launch.py`/`tour.py` NO_METHOD path, or the baseline folder layout `captures/` (tour-diff globs `*.png` in the folder given, so pass `captures/`).
- The mc regression set: the candidate-only nodes need rows (or the baseline scene needs to match r6's).

`pgrep -fa 'chora --headless'` checked before ending.
