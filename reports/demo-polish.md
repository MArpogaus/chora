# demo-polish-r1 report

## r1 audit (take on acfe672e, before)

Recorded with `PLAYBOOK_OUT=/tmp/pb1 python3 -I demo/playbook.py` (the gate step `tests/gate-playbook.sh` always passes
`--check` and records nothing). Playbook 9 PASS, 14 stages known (I2). Video 85.6 s, 1280x720, 30 fps. Frames at
2 per second, read as contact sheets; captions.json read.

| # | what a first-time viewer sees | what is wrong | severity | capture |
|---|---|---|---|---|
| all | 86 s of screen with no word on it | no caption on the video: captions.json is written but nothing draws it, and it has no times | MAJOR | /tmp/pb1/f/s01.png |
| all | everything rushes; no beat rests long enough to read a card | 86 s, the playbook wants 3 to 4 min | MAJOR | /tmp/pb1/playbook.mp4 |
| all | the fly-out, the turn and the drops jump | every key and every drop cuts 0.5 s (`t.cut`, a habit of the tour): one take, no cut is broken where the motion is | MAJOR | /tmp/pb1/f/s03.png (17.0 s) |
| 1 | nothing: the video opens on beat 2 | beat 1 is a cell with a session of its own; the take never shows the morning page | MAJOR | none |
| 2 | at 0.0 s the question card is already up | the take starts on the key; no rest before the first act | MINOR | /tmp/pb1/f/s01.png |
| 2 | "Recording the screen /tmp/claude-0/tour/playbook.vf66ult/videos/Screencasts/..." | the notice shows the full path of the take's temp folder | MINOR | /tmp/pb1/f/s01.png (5.5 s) |
| 4 | the camera flies through the cube to the pane (22.2 s), the window vanishes, comes back as a small picture in one corner of a dark pane | the tiling desktop is on another output and is never filmed; the stand-in window drew its picture once and kept it after the resize | MAJOR, MAJOR | /tmp/pb1/full/b4.png |
| 4 | the fly to the pane crosses the cube | one frame inside the cube | MINOR | /tmp/pb1/full/b4.png (22.2 s) |
| 5 | Notepad is a blank white window without a menu bar | the editor stand-in of the gate (no LibreOffice, no mousepad on the box) | MINOR | /tmp/pb1/f/s06.png |
| 6 | the space turns black at once; the xp face stays Luna | caption says "every look at once", xp has no dark Luna | MINOR | /tmp/pb1/f/s08.png |
| 7, 8 | cylinder and panes; the pane text is small at 720p | text of the facts panes about 9 px at 1280x720 | COSMETIC | /tmp/pb1/f/s10.png |
| 9 | the windows vanish in 0.4 s on a small cube; the burn is barely seen | chora-effects ends a burn by the monotonic clock, so under the stepped clock of a recording a third of it plays; the cube is far away | MAJOR | /tmp/pb1/burn/sheet.png |
| end | the video stops on the restore frame | no closing rest | COSMETIC | /tmp/pb1/f/s11.png |

Findings rows with `demo:` (session-log, read at each step): co-89 (a Terminal lost after Super+Alt+2 in a construct+xp
session), co-90, co-92 (the launcher list in dark) and ti-71 (the Listening pill over the tiling bar) are on paths the
take does not film; none of them is on the video.

## r1 (after)

Branch `claude/demo-polish-r1` from acfe672e, head **4ec92e9ce** (pushed). Step 0 green (fetch --unshallow, cargo check, cargo build).

Fix commits (red first):
- 44338885a test / a32532027 fix(effects): the burn runs on the clock of a recording (chora-effects exports clock.step; it ended a burn on the monotonic clock, so a recording showed a third of it).
- 68675f637 test(playbook): captions, no cut, pace, beat 1 in the take, content redraw (8 red).
- 0cee88856 fix(demo): content.py --follow draws its picture again on SIGWINCH (the scenes start it so).
- d27ce1be5 test(playbook): the services read another settings file (red: mc, tiling and voice ran with an XDG_CONFIG_HOME of their own, so mc was dark in a light take and beat 6 could not reach mc and tiling).
- 4ec92e9ce fix(playbook): captions drawn on the video (title and line for the first 6 s of a beat, a sentence said for 3 s) with times in captions.json; no `t.cut`; `take.seconds: [180, 240]` checked on the video; beat 1 in the take on the mc screen (service `mc`, morning page from collectors/morning.py); stage `output:` films the screen of its look (beat 4 tiling); take starts light (appearance.dark false), services share the session's settings file; beat 9 steps into the face and burns for 3 s; rests in playbook.yaml; gate-playbook.sh records when PLAYBOOK_OUT is set.

Audit of the last green take (/tmp/pb5, 185.8 s, 3.0 MB, media/demo-polish-r1/): no BLOCK, no MAJOR.

| # | was | now |
|---|---|---|
| all | no caption, 86 s, cuts | captions per beat and for each sentence said; 186 s; no cut |
| 1 | not in the video | 18 s of the morning page (light), agenda, mail, lead and the task card asserted |
| 4 | tiling never filmed; window back broken | the tiling screen is filmed; the window comes back redrawn |
| 9 | burn 0.4 s on a small cube | a 3 s burn in full view inside the face, then a rest on the restored windows |

Left (MINOR / COSMETIC):
- MINOR mc-76 (new, finding row): the keys rail of the mc page reads 5.5 to 6.7:1 on light paper (the guide wants 7:1); every stage carries `known: I6` for it next to the I2 of the construct chips. A fix is an mc colour change, not this lane.
- MINOR beat 1: the mc page is filmed at 1920x1080 and scaled to 720p, its body text is small; the page does not move for 18 s.
- MINOR beat 4: the tiling desktop has one window (no bar with --no-companions), so it reads as a full-screen window; the voice sentence moves the window off camera (the say runs between two recorded segments).
- MINOR beat 4: the fly to the pane crosses the cube for a frame.
- MINOR beat 2: the notice shows the temp path of the recording.
- MINOR beat 5: the Notepad stand-in is a blank window; MINOR beat 6: the xp face stays Luna in dark mode.
- COSMETIC beats 7, 8: pane text small at 720p.

Gate:
- playbook run 1: `PLAYBOOK_OUT=/tmp/pb5 tests/gate-playbook.sh`: `playbook: 9 PASS, 0 FAIL, 0 PENDING, 30 stage known`, exit 0 (185.8 s video).
- full gate `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` on 4ec92e9ce: still running when this lane stopped at its context limit (16 steps PASS, none FAIL after 40 min); playbook runs 2 and 3 not run yet. Not done: the PM should re-run the gate and two `PLAYBOOK_OUT` runs on 4ec92e9ce.
