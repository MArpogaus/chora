
## r1

Lane tiling-close-r1 (sonnet, ti-58 MAJOR, swarm-7 N2), claude/tiling-close-r1. **Base 670e79d09** (session head), **red 0788f9021**, **fix 2b6df2b32**, **head c03d433f3**, pushed.

### Choice: (a), a close button on the focused tile
A small round button, 20 px, on the top edge of the focused tile, 16 px from its right corner and half over the edge (the 12 px gap takes it); fill `surface`, hairline `line`, cross `muted`, the cross turns `urgent` under the pointer. A click of the left button sends `close` for that window, as `Super+Shift+C` does (same `Command::Close`). It fades in with the focus (120 ms, like the mark), shows on no other tile, and hides in fullscreen.

Why (a) and not (b):
- Least surprise: the beginner of swarm-7 looked for exactly this (a button on the window); a right-click menu has to be guessed, and a right click on a tile border is a hit on a 2 px line.
- The code decides it too: tiling has no menu layer; (b) would need a new popup node set, hit rules for the border, and an own dismissal path (Escape, outside click, which `overlay_event` handles only for the key list). (a) is one group of three nodes per window under the existing group (`plugins/chora-tiling/src/closer.rs`, 260 lines with tests) and one event arm.
- Calm: one button on one tile, in the colours of the theme (all from the palette, so Ink and Paper both follow `self.colors`), no title bar and no new surface.
- Over the top of the tile it overlaps 10 px of the client, near the right corner; a tile with its own close button (client side decorations) keeps it, ours sits 16 px in from the corner.

The key path stays (`MOD+Shift+c`, unchanged). The key list names the mouse path in the Mouse line: "… · × closes a window · …" (German: "× schließt ein Fenster"); docs/configuration.md says it too (the Mouse line and a paragraph after the focus mark).

### Commits
- 0788f9021 red: `tests/gate-tiling-close.sh` opens two probe tiles, asserts exactly one close button shows (the focused tile's), moves the pointer to it in three steps and clicks (ctl inject, no key), wants one window left and that it fills the work area (14,14,1252,772 at 1280x800). Red on 670e79d09: `FAIL: not exactly one close button shows (the focused tile's): []`.
- 2b6df2b32 fix: `closer.rs` (nodes `tx-ID` group, `txd-ID` disc that takes the click, `txa-ID`/`txb-ID` strokes with input pass), `Dress.button`, `Tiling::button_event` (press of button 272, hover enter and leave), Mouse line, docs, the cell joins merge-gate step `tiling-windows`. Unit tests: only the focused tile shows it, place, fullscreen, fade, reshape, hover colours, id.
- c03d433f3 fix: the first Mouse line ("× on a window's top edge closes it", +37 chars) widened the key list past its rows, red in `gate-tiling-keycaps` (`the margin is 24 px left of the caps and 119 px right`); in German 64 px. Shortened (EN `× closes a window` and `Super+drag moves it`; DE `× schließt ein Fenster`, `Ein/Aus:`): margins 24/25 in both languages (German run by hand with LANG=de_DE.UTF-8). `gate-tiling-keys.sh` now wants "closes a window".

### Cell
`tests/gate-tiling-close.sh` green 3x in a row on the fix (and once at scale 2: `tests/gate-tiling-close.sh 2`); the probe needs `--exit-on-close` (it ignores a close request otherwise: first try left 2 windows). `cargo test -p chora-tiling` 234 passed, clippy clean, fmt clean.

### Captures (media/2026-12-04/tiling-close-r1/)
- 1280x800: `close-1x-focused.png` (two tiles, the button on the focused one only), `close-1x-hover.png` (pointer on it, cross urgent), `close-1x-after.png` (after the click: one tile, refilled, its button).
- 2560x1440@2 (capture 2560x1600 of the headless output at scale 2): `close-2x-focused.png`, `close-2x-hover.png`, `close-2x-after.png`, and `close-2x-button-zoom-focused-and-hover.png` (the button at 4x, rest and hover).
Looked at: the button sits on the accent border, the cross is centred, calm in the Ink palette; hover turns the cross red without moving anything.

### Gate
Not one single full run reached EXIT 0; the head c03d433f3 is covered by three runs of `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no step filter, fail-fast): every step PASS.
- Full run on the fix 2b6df2b32 (/tmp/merge-gate.zLKLXg): red at step `cube`, `FAIL: co-81a: Alt+Escape did not stand back` (construct, not mine; `--only cube` alone PASS, 201 s). The steps after it ran separately (`--only` with the rest): red at `tiling-keys-more` (mine: the Mouse line widened the key list, see c03d433f3 above), fixed.
- Full run on c03d433f3 (/tmp/merge-gate.6LXPuj): every step PASS up to `layout`, then `doors` FAIL `FAIL: 1 cells or checks are not pass` (cell helper-none, tiling `missing`): **sh-55**, the filed flake (findings/shared.md:77, "doors helper-none", doors alone green); `--only doors` alone: PASS (394 s, /tmp/merge-gate.JmVFS9).
- Then every step after it in one run (`--only acts,last-words,cube,pull,placed,construct-hud,construct-extra,out,winit,wm-pane,pane-keys,walk,keys,pixels,mc-paths,mc-sofa,mc-column,mc-handover,launcher-click,launcher-mc,voice-acp,voice-events,agent,tiling-keys-more,tiling-windows,tiling-system,handover,mc-scale,watchdog-starved,leak,xp-run,demo,tiling-bar,tiling-theme,tiling-disc,mc-host,persona-selftest,e2e`, /tmp/merge-gate.BYQEBN): all PASS, including `tiling-windows` (with the new cell) and `tiling-keys-more`. Last lines:
```
tiling-keys-more PASS    42s
tiling-system PASS    15s
handover   PASS   101s
mc-scale   PASS    15s
watchdog-starved PASS    53s
tiling-windows PASS   207s
xp-run     PASS    13s
demo       PASS   238s
tiling-bar PASS   188s
tiling-theme PASS    18s
leak       PASS   470s
mc-host    PASS    20s
tiling-disc PASS    72s
persona-selftest PASS    98s
e2e        PASS   281s
partial run: nothing is pushed
```
`pgrep -fa 'chora --headless'` empty at the end. The PM may want one more full run on the merge to count "EXIT 0" as a single run (the only red of it was sh-55).
