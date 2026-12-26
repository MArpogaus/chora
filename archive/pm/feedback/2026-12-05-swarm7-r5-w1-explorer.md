## Super+C ignored in a focused full-screen terminal after stepping back in
kind: issue
persona: curious explorer
flavor: construct
severity: high
task: none
check: none
steps: Super+T (terminal B opens full-screen), type "echo B", Alt+Esc (step out), wait, click terminal B on the cube to fly in, press Super+C twice (about 1 s and 3 s apart)
expected: The cube overview opens from the focused full-screen terminal, as it did on the first try with terminal A.
actual: Nothing changes. The terminal stays full-screen, the cube does not appear, and no feedback shows. The earlier Super+C from terminal A (single window) worked.
evidence: shots 017 (fly-in to B), 018 and 019 (1 s and 4 s after Super+C), 020 (retry). Earlier success: 003 then 004.
status: new

## Cube turn shows labels changing but the faces do not visibly rotate
kind: ux
persona: curious explorer
flavor: construct
severity: medium
task: none
check: none
steps: Super+C from the full-screen terminal, then Ctrl+Alt+Left three times, looking after each turn
expected: The cube turns, so the front face changes to the neighbouring face each time (the terminal face comes to the front after one turn).
actual: The label goes XP 1, XP 4, XP 3, XP 2 and the front stays the same XP wallpaper in every shot. The terminal face stays on the left side in all of them, so it is unclear which face is current or where the terminal is. It only becomes reachable by clicking it.
evidence: shots 004 (overview), 005, 006, 007 (after each Ctrl+Alt+Left)
status: new

## Stepped-out cube shows terminals but not the active face clearly
kind: ux
persona: curious explorer
flavor: construct
severity: low
task: none
check: none
steps: With two terminals open, Alt+Esc to step out, then look at the cube overview 1 s and 4 s later
expected: The focused terminal is obvious and the front label names the face it shows.
actual: The focused terminal gets a thin blue border only after the second look (the left terminal had the border before, then the right one after the next step-out). The front label still reads "XP 2 face 2 of 4" in every stepped-out view, even when the focus was on terminal B. The stepped-out view is live (text in thumbnails matches the typed text), so it is not frozen.
evidence: shots 013, 016 (left terminal focused), 022 (right terminal focused, blue border moved)
status: new

ux: 3 items above; text typed into terminal A and B landed in the intended terminal and both windows stayed present.
