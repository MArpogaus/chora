# The sessions of the swarm (started 12-30, 18:37 to 18:58 UTC, on 9f90837cf)

Repair (branch `swarm/AREA`): input `session_016iS3kPARLvNjiWnzTFaeL5`, outputs `session_016iS3kQhoVrjCzcQBE6EnhB`, render `session_016iS3kLQGD1C62cT9srfr6U`,
ipc `session_016iS3kLeZB7SqfWNsJxXtVY`, session `session_016iS3kQUFuxjBxsY7cnvVBg`, tiling `session_016iS3kMbn2bX5p5pmavbjF9`, xp `session_016iS3kMQBkyqU5AHg2ucZ6j`,
construct `session_016iS3kM3P7T8Kv31q8kzbBt`, mc `session_016iS3kLveoarH7AZrUpVkqj`, services `session_016iS3kLmcaprE25AMCDSnqW`, text-size `session_016iS3kPXLBPLGkNnFkrTUeT`,
space-two `session_016iS3kPFYQvmPdwJU3J1ELs`.

Test (report by message, no branch): tiling-day `session_016iS3kPkPFmgnNqLFZgbLFi`, programs-flat `session_016iS3kNrMA2EbEJccZvyTec`, programs-space `session_016iS3kN7jq9c4oL9HfmUMHQ`,
faults `session_016iS3kPwbSiVwDhD9HG54xp`, install `session_016iS3kQixxazyaAPM8KpFdY`, long-runs `session_016iS3kMGFmrevDXu8NNRnNm`, clients `session_016iS3kLL2wvsXCtScuZKFUQ`,
scale `session_016iS3kPAgTtgyqeGeJPCYdS`, agents-api `session_016iS3kMA2DoDtuQAgViT9gh`, performance `session_016iS3kMpiQCLr5LdjTnwhgw`.
Not started, for the repaired code: xp-day, construct-day, mc-day.

How a draft gets in: fetch `swarm/AREA`, read every commit whole, cherry-pick onto the session branch in small groups, its tests and gates here, CI, `tools/to_dev.sh`.
Order: session and ipc (lock), input, render with tiling, outputs, xp, construct, mc, services, then text-size, the second screens.
At the end: archive the sessions, delete the branches `swarm/*` (owner's yes of 12-30 covers these branches only).

Groups: 1 = 507dab94f, on dev. 2 = 7a7f066ca on the session branch, in CI. 3 = 4bcc0948a, unit tests green, gates run.
2 was red in the CI for three attributes (lint ratchet), so 2 and 3 go together as 2d46217bb. 4 = 03dcb2e5a and 5 = 317d9fd4b (branch hold/group5, local), not tested.
Run the four ratchets after each combination, before the push.

| Area | Commits read and taken | Open |
|---|---|---|
| main | 2: a ring of popups, too many popups, too deep subsurfaces (`nesting.rs`) | |
| mc | 1: 48, 50, 49, 51; 2: 52 | full screen first (Firefox dies), then the second screen: page on one screen, column returns to its output |
| tiling | 1: 33, 32; 3: T1, 34, T2, 35, T3. T4 is solved by render 10 | N1 to N10, see `findings/tiling-day.md` |
| input | 2: 0, 3, 4; 4: a window that activates itself (`asked`); read, for group 5 after its word: 1 pinch, 2 Super+slash | F2 the keymap with a full runtime directory, the rest; F1 xdg-foreign of our own (a client that is its own parent stops the core) |
| render | 2: 10, 12; 3: 13 | read, for group 5: the GPU reset; next the layer budget at 4K, then 11 and the rest |
| xp | 2: 9, dialogs above, dialogs on the screen; 3: five more | list done; plays a working day itself |
| construct | 3: 44, C1, C2, C4, C5, 46; 4: C3, 47 | 9 full screen first, volume word, 45, C6, all windows at once, C7 |
| services | 4: mute after a restart, mute in the event, sentence in progress, dot | S1 sandbox shows the home above a task folder, S2 foreign grab of Alt+y; the paperclip over a full screen; then its list |
| ipc | 4: 6, 24, 28, 26, 30, 29, 27, 25, 31 | K1, K2 the program list in German and by keywords; the capture example of docs/api.md; a second look |
| session | 5: 7, 16, 61 (lock starts again, every look locks before sleep, log out) | 66, 65, the font, 64, 67, 63 |
| outputs | | read bbc36c801 |
| clients | | D, D2, a warning in the log |
| text-size | design agreed: 100, 125, 150; no GSettings; scale on the root group, text sharp in the core (49 lines) | all |
| space-two | design agreed: one camera in use, the others rest; the bar follows the person | all |
