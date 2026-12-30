# Findings of the other test sessions, on 9f90837cf

| From | Finding | Goes to |
|---|---|---|
| clients | A popup that is its own parent, or a ring, hangs the core: all windows lost | done, group 2 |
| clients | 2000 nested popups or 10000 nested subsurfaces do the same | done, group 2 |
| clients | A window that is its own parent over xdg-foreign: deadlock in Smithay | input F1 |
| programs-space | Full screen in Firefox kills its window in construct, mc, xp | xp done (group 2), construct 9, mc |
| agents-api | agent-sandbox.sh shows the home when the task folder lies above it | services S1 |
| agents-api | Any client can take Alt+y and Alt+n before a question | services S2 |
| agents-api | "Browser left, terminal right" has no call in xp and mc | January: `window.set` |
| agents-api | The capture example of docs/api.md is refused once `agent` has a client socket | ipc |
| agents-api | A client can move a window of tiling for a second; can take the node id of another plugin | January |
| faults | F1: with a full runtime directory the launcher takes the keyboard and ignores each key, also Escape (keymap file of Smithay for old wl_seat) | input F2 |
| scale | On 3840x2160 windows are not drawn at rest, at 2880x1800 for some frames in motion: `FRAME_PIXELS` is one number for each output size | render, first |
| clients | D: a program that is busy for some seconds loses its window when the mouse moves over it (4096 bytes of buffer for each client); D2: in xp its picture stays | clients itself, branch swarm/clients, first |
