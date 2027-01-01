# Long runs of `tests/soak.py` (12-27)

One line per run, by look and seed; a round is 60 random acts and the checks at rest. The start is UTC, from the log files; the commit of
the early runs was not written down. The four looks on one commit: the last block. The runs found **five bugs of the product**.

| Look, seed | Start or commit | Red rounds of all | Cause |
|---|---|---|---|
| construct 5 | 00:48 | 36, 56, 67, 82, 83, 88, 92, 96, 97 of 97 | words on far or covered seats of a cylinder were measured, the check |
| xp 11 | 00:58 | 28 of 222, from 60 on | 24 text behind the chat was measured, the rest came too short; the check |
| mc 11 | 00:58 | 47, 62, 128, 148, 190, 194 of 197 | **148 a bug: a hidden window has the keyboard, the key list stays open** (9c6690692); the others the check |
| xp 12 | 02:14, ended early | 20, 23, 30 | the check: the rest pressed Escape too few times (457f75ced) |
| tiling 21 | 02:32, 9 minutes | 13 of 14 | **a bug: clicks go nowhere for 10 s after the launcher** (cd08e82c8) |
| mc 21 | 02:32, 9 minutes | 10 of 13 | the check: a word under a notice (457f75ced, the rest of it 2c0b7e9ab) |
| tiling 22 | 02:58 | 78 of 202 | asked while a window opened, the check |
| construct 6 | 02:14 | 148 of 155 | **a bug: the window list beside the chat** (ba2dfb787) |
| construct 32 | 04:51 | 36, 125, 126, 152, 165 of 168 | **a bug: no keyboard once a clicked window ends** (8814d7e98) |
| xp 31 | 04:51 | none of 187 | |
| construct 51 | 06c5cc70e | 154 of 172 | the check: a word behind a nearer plane |
| tiling 52 | 06c5cc70e | none of 204 | |
| construct 61 | 0afce5efe | 15 of 160 | **a bug: no keyboard once a click closes the chat** (3f1bd9c00) |
| mc 62 | 0afce5efe | none of 170 | |
| xp 63 | dd2535d1e | 5 of 193 | the same bug as construct 61 |
| tiling 64 | dd2535d1e | none of 203 | |
| construct 71 | 3f1bd9c00 | none of 181 | |
| xp 72 | 3f1bd9c00 | none of 190 | |
| tiling 74 | 3f1bd9c00 | none of 204 | |
| mc 73, first | 3f1bd9c00 | 50, 62, 156 of 167 | the check: a word under a notice (2c0b7e9ab) |
| mc 73, second | 3f1bd9c00 | none of 166 | the check fixed, programs and seed the same |
| tiling 84 | 3e3029cc0 | none of 199 | |
| mc 83 | 3e3029cc0 | none of 160 | chora-mc grows by 95 kB for each 1000 acts (57 to 101 before; the limit is 4096) |
| construct 91 | a2e990989 | 24, 153 of 170 | the check: a snapshot read the screen of one notice and the words of the next (df906190f) |
| xp 92 | a2e990989 | 81 of 191 | the same |
| tiling 94 | a2e990989 | none of 191 | |
| mc 93 | a2e990989 | none of 159 | chora-mc grows by 122 kB for each 1000 acts, chora by 40 MB in all with a wide error (339 kB) |

The first start of 84 and 83 was void: the programs lay outside a source tree and found no art. Copies for a long run belong
into `target/` of a worktree.

Void by an error of the session, which
deleted or overwrote the programs in use: construct 41 (round 89), tiling 42 (round 108).

**Correction, 12-28.** "None red" said more than the check could see. Two faults were there in the runs of a2e990989:
- **The core grew at rest,** by about 5 MB a minute (52eed80a4). A run never rests, and each change freed what had piled up. The run
  ends with 90 seconds at rest now.
- **mc drew its pages wrong beside open windows:** the core refused 300 to 400 drawings a run, and nobody read the log (d0e0e577b).
  A refused drawing is red now, in the tours too.

**Short runs with the stricter check, 12-28** (094ef751c, 12 minutes each, seed 1228, in Fedora):

| Look | Rounds | Red | |
|---|---|---|---|
| tiling | 43 | 41 | **a bug: the chat, opened over a window that fills the screen, kept its place when the bar came back; its Close lay under the bar** (0ff11758a) |
| mc | 34 | none | |
| construct | 39 | none | |
| xp | 41 | none | |

Tiling again with the repair, same seed, 14 minutes: 51 rounds, none red. No refused drawing, no growth at rest. Twelve minutes are too short to judge the memory of the core over the acts (the error is
larger than the growth); the long runs of 01-01 do that.

**Construct for the memory, 12-30** (0cb039eb6, the programs of e06a483ee, 50 minutes at 1920x1200, seed 1230, in Fedora; the machine was shared with two user
sessions for the first 20 minutes): 143 rounds, 8580 acts, no crash, no refused drawing, no growth at rest.
- Red in round 38: the word "Keys" of the top capsule at 4.95:1 (the guide wants 7:1), dark mode, the person right up against the lawn
  of xp on the cube. Readable; open list.
- Memory for 1000 acts: construct +210 kB (error 24), chat server +23 kB (52), notices -129 kB (40); the core **+2076 kB (error 1394):
  still undecided**, the limit is 4096. xp gave +2903 (1068) before. **settled the same day: no leak.** Two runs
  under heaptrack (720 and 2460 acts) differ by less than 2 MB of live memory, none of it one place that grows. The scatter comes from the
  textures in view. The core counts what it holds itself, so the soak reads that now: +338 kB without textures, no table grows.
- Seed 7, round 7, found on the way: a click into a face whose desktop still loads left nobody with the keyboard. Fixed (1be212f77);
  four of four replays green, before it about every second red.

**xp and construct, 12-30** (1be212f77, debug build, 15 minutes each at 1920x1200): xp seeds 2101 and 2102 green, 6300 acts.
- xp 2103: red, the core +6953 kB for 1000 acts (error 1253). Recorded with heaptrack over 1080 and 3120 acts: 2.5 MB more in all, the
  largest part one block of 1 MB that the software GL keeps once. No place of our code grows. A second run of the seed was not red.
- construct 2104: undecided, in a second run red. The acts had built: 86 to 672 nodes, a cube with four desktops open at the end. That is
  content; the soak now says so (`builds`) and judges no memory there.

New runs only when the core or the focus code of a look changed (judge, 12-27).

**At the size of the ZBook, 12-29** (72dc3d9b2, 1920x1200, 14 minutes each, seed 1229, in Fedora): construct 36 rounds, 2160 acts, none
red (memory of the core open: too short); tiling 48 rounds, 2880 acts, none red, memory level.

**Tiling with the focus code of 12-30** (197b7601f, release build, 40 minutes at 1920x1200, seed 3012, in Fedora): 140 rounds, 8400 acts,
none red, no refused drawing. For 1000 acts: tiling +49 kB (error 8), notices +38 kB (3), helper +17 kB (18). The core +1499 kB (218), limit
4096: large blocks that come and go (173 MB at first, 154 MB at last); its small blocks +60 kB (6).
- The first run of the seed was red in round 5: a list of the bar that opened while another one closed had its clear area refused, for the
  same name. Fixed (197b7601f), the gate launcher-leaves reads the refusals now.

**xp and mc, 12-30** (the programs of 197b7601f, release build, 35 minutes each at 1920x1200, seed 3013, in Fedora):
- xp: 119 rounds, 7140 acts, none red. The core +633 kB for 1000 acts (error 446). chora-xp +1231 kB (47), 18.5 to 24.4 MB: **no leak.**
  Recorded with heaptrack over 1260 and 4140 acts it holds 4.21 and 4.27 MB. What grows are gaps between the blocks: a picture takes up
  to 10 MB for a moment. January, if at all: large blocks of the looks as in the core (`heap.rs`).
- mc: 104 rounds, 6240 acts, 3 red, **two bugs.** Round 2: the title of a page stayed in the pale red of the dark theme after the
  switch to the light one, 2.26:1 (fafe72c27). Rounds 87 and 92: a button of the column that the arrow keys had reached kept Return after
  the column was hidden (9f90837cf). Memory level: the core +209 kB (946), mc +68 kB (14).
- An own fault of the net on the way: the check for words of the builders read the random name of a folder (539a1bfe0).
- construct (the programs of 197b7601f, same seed): 97 rounds, 5820 acts, none red. construct +604 kB for 1000 acts (error 58), 10 to 14 MB.
  The core stays undecided here, +2472 kB (2944): 139 MB at first, 267 MB at last, with the cubes that the acts built and their textures.
  The recordings of the morning found no leak in the core. mc runs again with both repairs.
- mc again with both repairs (9f90837cf), same seed, 35 minutes: 104 rounds, 6240 acts, none red. The core +89 kB (932), mc +59 kB (14).
  **All four looks are through; the code is frozen at 9f90837cf but for repairs.**

**Three hours in one piece, each look, 01-01** (c77821bc, 1920x1200, one look at a time, measured by the session long-runs): 2328 rounds,
139,680 acts. No crash, no lost key, no window without a place, no refused drawing.

| Look (seed) | Rounds | Acts | Red | Memory of the look, first and last tenth | Small blocks of the core |
|---|---|---|---|---|---|
| construct (5081) | 519 | 31,140 | 1 | 12.9, 14.9 MB | 65.5, 68.8 MB |
| mc (5082) | 572 | 34,320 | 0 | 13.1, 13.4 MB | 56.5, 59.4 MB |
| tiling (5083) | 629 | 37,740 | 0 | 9.8, 10.1 MB | 50.5, 51.3 MB |
| xp (5084) | 608 | 36,480 | 0 | 18.7, 33.2 MB | 51.4, 53.0 MB |

- The red one: in the dark theme the words of the top bar of the construct have 4.92:1 over the bright sky of a face (wanted 5:1). It stays so; the
  ground of the bar follows no picture behind it (`doors.rs`, `strong: false`). A question of looks, January.
- xp takes 12 MB when Display Properties opens for the first time, and no more at the next 19: freed memory that glibc keeps (the sample decodes the
  whole wallpaper). January, if at all: `malloc_trim` after the dialog, as the core does (`heap.rs`).
- The notices grow by 1.6 kB for each new text, a cache of drawn pictures with a limit of 8192 (`theme.rs`, PICTURES): 12,000 new texts end at 24.5 MB
  and stay there. 100 notices a day add 0.16 MB. January, if at all: a smaller limit for the notices.
- **No leak is known in any look.**
