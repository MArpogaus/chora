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
| programs-flat | A xp: windows with their own title bar cannot be moved. B xp: windows jump back to an old size at the next focus change. C after F11 twice Firefox opens no menu. G lowest 3 rows of the taskbar dead | xp |
| programs-flat | D dialogs of the portal become tiles (parent set after the first commit). F menus end behind the bar. H picker of screen sharing bare | itself, branch swarm/programs-flat |
| programs-flat | E LibreOffice starts maximized over the tiles. Decided: ignored before the first frame | tiling |
| programs-flat | I windows of a fixed size become tiles; tab torn out of Chromium opens exactly on the old window | open |
| programs-space | 1 "Save changes?" without a place in a full view. 2 a splash screen takes the launch. 5 window in use looks switched off. 8 small questions blown up. 9 old name under a window | construct |
| programs-space | 4 column and footer over the menus. 5 as above. 7 after a dialog the wrong page. 8 as above | mc |
| programs-space | 3 menus cut at the screen edge in construct (overlay root) | programs-flat, with F |
| programs-space | 6 a drag out of a window not in use does nothing; injected input cancels client drags, so no gate tests them | itself, branch swarm/programs-space |
| performance | P1 xp draws 55 frames/s at rest from 3 windows on (`subtract_rects_many_in_place` of Smithay). P2 the bar of tiling starts 22 processes/s at rest. P4 busctl every 5 s | itself, branch swarm/performance |
| performance | P3 the core builds the scene 60 times a second at rest | open, small |
| clients | E candidate list of an input method covers the text. F2 an input method that starts late gets no `activate` | itself, swarm/clients |
| clients | F a program that imports a window is not told when it goes; min above max size without an error | open |
| faults | F3 the reset leaves the keyboard with a hung launcher | input |
| faults | F4 a crash of swayidle opens the lock screen. F5 a look that dies 5 times in 10 s stays away. F10 two swaybg | session |
| faults | F6 tiling loses a window when its screen goes while it restarts. F7 a window given away comes back invisible | tiling |
| faults | F8 a restart of construct leaves the program. F9 `fly_out: Alt+Esc` dead. F11 "Nothing is open yet" over windows | construct |
| programs-space | 6: Smithay refuses the drag itself, not `drag_allowed()`. Drafts with a gate: origin/swarm/programs-space | to read |
| performance | P1 also in the xp face of a cube: 42 frames/s, two processors; so test a virtual output too | xp |
| install | Fedora not yet: wl-copy missing in construct, an old settings file, live-check not in the package. Arch: libdisplay-info 0.4, jq not in the docs | session, docs |
| render | the GPU reset has never met a real one: ZBook, `amdgpu_gpu_recover` in debugfs on a spare console | owner's check |

| ipc | A client can hold the core with requests that chora never counts (sync, set_minimized): wayland-backend loops until nothing is left | January, upstream |
| session | Only the laptop shows: `OOMPolicy` of a unit from `choractl run`; swaylock that loses its connection ends like an unlock; a uwsm login | owner's check, January |
| outputs | Only the laptop shows: lid at a monitor, log in with the lid closed, another monitor over a suspend, Ctrl+Alt+F3 and back, xp at 150 % over a login | owner's check |
| outputs | an older chora refuses a settings.yaml with `display:`; three screens in an L can overlap after a scale | hand-over |
| xp | P1 was in the core: Smithay's subtraction of opaque regions skips a piece, each look with 3 overlapping windows redraws for ever (b6e5fcb2) | to read; upstream report is the owner's choice |
| session | Start menu and Turn Off of xp stay after a lock and ignore Escape | xp, with fa254fcf of clipboard |
| construct | F11 could not be reproduced in nine restarts | open |

| long-runs | mc: settings hidden with their column keep all keys, 9 of 9 | mc |
| long-runs | construct: nobody has the keyboard after a click into a face that just opened, 5 of 10 | xp |
| long-runs | tiling: the keyboard stays with a hidden window when the next one ends at that moment | tiling |
| tiling | playbook beat 3: `hud_rule` against the hints of the walk | construct |
| desk | Arch has libdisplay-info 0.4, smithay-drm-extras takes only 0.3: Arch waits | hand-over |

Users, both rounds "not yet": Beatrix (tiling) for E and D; Rolf (xp) for A, B, C; Hanna (construct) for 1; Paul (mc) for 7 and 5. Replay all four on the repaired code.

## 12-31, second round (on 568e0b2b0 and 592b5b791)

| From | What | Where it is |
|---|---|---|
| faults | G1: the session bus ends or restarts, chora ends the whole session (`chora-session`, `--wait start ... || true`), 5 of 5 | session |
| faults | G2: `chora-notify` dies with a card on the screen: the card stays, no later notice shows. The first report was wrong here | rest |
| faults | F1 rest: the launcher stays after a kill of the look; F11 still red | rest, faults |
| install | Fedora yes, with one guess (the text does not name the sessions). A newer rpm of the same version changes nothing; the bar of `chora -- chora-tiling` has holes; wrong line in the settings notice | session, ipc |
| programs-flat | xp: windows stay when a screen returns; only a cross on GTK title bars; next program on the old screen after a drag; tall windows on each other; paperclip on a film; dialog far from its window | outputs (first), xp |
| clients | candidate list over the caret; hung program delays the keyboard; two log lines | done on swarm/rest |
| outputs | random walk: nobody has the keys in mc after back, lock, unlock; `Super+Alt+2` without a cube refused; `Super+c` after a plug refused; tiling draws on a screen that went | mc, space-two, tiling |
| mc | words lost after a film on the other screen; page called Soffice | group 10 |
| construct | from the fourth big window on, a window that a program opens gets no pane | decided: it always gets one, swarm/construct-3 |
| CI | gate cube red once in 592b5b791: a step of the walk moved the goal of the step in | fb9cd14b8, group 10 |
| faults | G3: notice server and assistant stay away after 5 quick crashes; G4 (xp) and G5 (mc): after a restart windows or pages stand on another screen; G6, G7, F11 (construct): a restart takes windows out of the room; G8: a full disk makes a setting do nothing without a word | session, xp, mc, construct, rest |
| xp | all six points of Rolf and Ben | done, swarm/xp-2, group 11 |
| session | 1,600 sentences of the docs tried, 130 false, corrected; a list of programs that break a true sentence, worst: the log of the voice agent holds the arguments of an answer "always" | group 11; services, mc |
| mc | the core told a resting pointer its place 60 times a second | swarm/mc-2, waits for one more test |
| tiling | Writer floats over the whole desk; password windows become tiles | swarm/tiling-2: a window of a fixed size floats, no list of names |
| services | **At a locked screen the voice agent goes on**: a spoken request and a spoken "yes" changed a setting (xp, real swaylock). No client learns of the lock | services: deaf and idle while locked (decided 12-31, to be told); needs one event of the core |
| services | xp and mc have no method to move or close a window; a dead helper does not say how to start it; the balloon of xp moves Stop away under the pointer | January |
| construct | F11, G6, G7 done: a restart has the cube, every window and the person where they were (within 10 s) | group 11 |
| outputs | random walk over four looks: five faults of the second screen in construct, one in mc; a bar missing (waybar's own, open) | space-two, mc |
| performance | tiling at rest 9.7 to 4.4 % of a processor, xp 16680 to 139 frames in 5 minutes; nothing dearer | 592b5b791 next |

Users: Jon (tiling, from GNOME) not yet: Files did not open (the container is root), Ctrl+V of a screenshot (repaired). Rolf (xp) not yet:
buttons on program title bars. Ben (xp, two screens) not yet: windows back after the cable. Paul (mc) closer to yes: words lost (repaired),
"Listening" from the first minute, settings kept overnight (test set-up). Hanna (construct) not yet: the letter that never came back. Vera (mc, no computer person) not yet: no way to write in the agenda, open a
photo or read mail; a dead click in the program list (fuzzel); wants to be told which key "Super" is.

For the hand-over (ipc, install): copy `~/.config/chora` before the update; an own copy of the flavor moves away; mako away if only for chora;
an own `confirm` list hides new questions; a save drops comments; the way back to rc.3 works, changed keys fall to defaults.
