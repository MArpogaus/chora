# The sessions of the swarm (started 12-30, 18:37 to 18:58 UTC, on 9f90837cf)

Repair (branch `swarm/AREA`): input `session_016iS3kPARLvNjiWnzTFaeL5`, outputs `session_016iS3kQhoVrjCzcQBE6EnhB`, render `session_016iS3kLQGD1C62cT9srfr6U`,
ipc `session_016iS3kLeZB7SqfWNsJxXtVY`, session `session_016iS3kQUFuxjBxsY7cnvVBg`, tiling `session_016iS3kMbn2bX5p5pmavbjF9`, xp `session_016iS3kMQBkyqU5AHg2ucZ6j`,
construct `session_016iS3kM3P7T8Kv31q8kzbBt`, mc `session_016iS3kLveoarH7AZrUpVkqj`, services `session_016iS3kLmcaprE25AMCDSnqW`, text-size `session_016iS3kPXLBPLGkNnFkrTUeT`,
space-two `session_016iS3kPFYQvmPdwJU3J1ELs`. Since 20:00 on 2d46217bb: clipboard `session_016iS3kLXMqnDwbtMrXGwhUf`,
rest `session_016iS3kLvLTUdEjvzUTtC8Du`, desk `session_016iS3kQK9ygWpzrUACLzcZS`.

Test (report by message, no branch): tiling-day `session_016iS3kPkPFmgnNqLFZgbLFi`, programs-flat `session_016iS3kNrMA2EbEJccZvyTec`, programs-space `session_016iS3kN7jq9c4oL9HfmUMHQ`,
faults `session_016iS3kPwbSiVwDhD9HG54xp`, install `session_016iS3kQixxazyaAPM8KpFdY`, long-runs `session_016iS3kMGFmrevDXu8NNRnNm`, clients `session_016iS3kLL2wvsXCtScuZKFUQ`,
scale `session_016iS3kPAgTtgyqeGeJPCYdS`, agents-api `session_016iS3kMA2DoDtuQAgViT9gh`, performance `session_016iS3kMpiQCLr5LdjTnwhgw`.
Not started, for the repaired code: xp-day, construct-day, mc-day.

How a draft gets in: fetch `swarm/AREA`, read every commit whole, cherry-pick onto the session branch in small groups, its tests and gates here, CI, `tools/to_dev.sh`.
Order: session and ipc (lock), input, render with tiling, outputs, xp, construct, mc, services, then text-size, the second screens.
At the end: archive the sessions, delete the branches `swarm/*` (owner's yes of 12-30 covers these branches only).

Groups: 1 = 507dab94f, on dev, green. 2 and 3 = 2d46217bb on the session branch: red in the CI for two real causes: the margins of the key
list of tiling (repaired in 5) and menus in a clip that made each frame 13 % dearer (`watchdog-starved`; repaired by a6de70559).
4 and 5 = 03f18e76c, with a6de70559 on top: branch hold/g45, local. 6 = in wt/rev, picked, not built.
Run the ratchets after each combination, before the push. What runs per frame is measured: `cost.sh`, old against new, at most 2 % dearer.

| Area | Commits read and taken | Open |
|---|---|---|
| main | 2: a ring of popups, too many popups, too deep subsurfaces (`nesting.rs`) | |
| mc | 1: 48, 50, 49, 51; 2: 52; second screen drafted | faults 2 to 4 of the users, gates, then the whole branch at once |
| tiling | 1: 33, 32; 3: T1, 34, T2, 35, T3; 5: margins; N1 to N8 drafted | N9, N10, F6, F7 |
| input | 2: 0, 3, 4; 4: 8; 6: 4b, 8b, F1, F2; read: c707bbda9, da620a2fd; list done, tip 4f0367a7 | F3 reset against a hung launcher, modifiers at a reset, late parent in xp, mc, construct |
| render | 2: 10, 12; 3: 13; 5: GPU reset; list done, tip f1d005bb | aa99abed: its walk through the scene per frame only when the budget is short; c3498440, fb7e13ca, f1d005bb to read |
| xp | 2: 9, dialogs; 3: five more; 6: eight | a title bar of the program's own does not move the window; endless redraw (P1) |
| construct | 3: 44, C1, C2, C4, C5, 46; 4: C3, 47; 5: 9; dialogs, splash drafted | Mute, F8, F9, F11, hints |
| services | 4 and 5: 57, 60, 56, 55, 54, 53, 58, 59, dot; list done, tip 67f51316e | to read first, nobody else did: e02bd3ed, 5562a90c, S1, S2, paperclip; sent: helper that ended, recording while muted |
| ipc | 4: nine; 6: three | done but a second look |
| session | 5: 7, 16, 61; 6: font, two more | F4, F5, F10 |
| outputs | | read bbc36c801 |
| clients | in wt/rev, not built: D, D2 | E |
| text-size | design agreed: 100, 125, 150; no GSettings; scale on the root group, text sharp in the core (49 lines) | all |
| space-two | steps 1 to 3 drafted, tip 7f42d7c8 | step 4 a window on each screen; merges swarm/construct when that is done; the burn on a change of screen is unproven |

On dev since 22:52: groups 1 to 6 = **65dab0a2f**, base of every `swarm/AREA-2`. **Group 7 = hold/g7 = 6832d8245**, all local checks green, to the session branch after dev's run.
**Group 8 = hold/g8** on it: input 139a40ec5, xp a8a9cdb8d, rest (11), desk-2 (15, without the German names of xp), tiling-2 (18; its clock commit is desk's), two repairs of mine.
**Group 9:** construct-2 (plus the click on a face in flight), mc-2, space-two (merges construct-2), text-size (merges both), clipboard (link into a running browser). All read and accepted.
New areas since 22:46, faults only: render: one draw list per frame; outputs: a random walk over screens; ipc: the update from rc.3 and back (retired keys are ignored and named: my decision);
session: each sentence of the docs tried; services: a day with the agent; tiling: replay of Beatrix and Una. Left out for good: clipboard d914d746, c4e8f22b.
Some sessions may push only their first branch: they merge the base into it, without force.
For the live check of the owner: two screens with printing windows (space-two: +71 % per frame against a black second screen; shaders went once with the normal frame limit).
