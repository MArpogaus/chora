# XP split, step 2: programs

## As built (12-25; where it differs from the plan below, this counts)

- Step 1 done, 93b3bce44: the window manager knows `Screens` (chora-stack), not taskbars. A screen keeps `area` and `bottom`
  edge. "xp takes the work area straight from the core" was wrong: a taskbar that hides itself reserves 30 px while it peeks
  out, windows keep the 2 px edge.
- xp stays the one program with the keyboard, all menus, dialogs, launches and their feedback. So no key relay and no trap
  with clicks outside a menu (pointer events go to every client, xp hears the press itself first).
- Direction rule: a part calls a method of xp and waits; xp only emits events to a part and never waits. No deadlock possible.
- State, not deltas: xp sends the whole `State` of the part when it differs from the one told last; a part that starts asks.
- chora_kit::part: starts the program beside the own one, PR_SET_PDEATHSIG, back-off, ends it. No `parts` setting.
- chora-desk first: `desk/src/talk.rs` (messages), `desk.rs` (client `desk`), `wm/desk.rs` (side of xp). Keyboard node of xp:
  `xp-keys`, no longer `xp-icons`. Node ids of the desktop stay. Fade: `chora_draw::fade`, each program on its own roots.
- chora-panel: draws taskbar, tray, start menu and their tooltips. The geometry of a taskbar (`Bar`) is plain arithmetic both
  programs know, so xp hears the presses on the taskbars itself and no rects travel. The panel hears the pointer in the
  start menu and says what to run (`Act`, with the token of the click); xp tells it the keys. Messages: `panel/src/talk.rs`.
- Roots of the panel: `xp-bars` (Overlay, or Normal when not on top; lowest of its layer) and `xp-front` (menu, tooltip).
  Menus of xp on virtual outputs: `xp-menus`, raised when one opens. The taskbar now lies above dialogs, as in XP.
- Shared by both parts: `chora_kit::part::{Host, Link}` and `chora_draw::block` (the loop of a part).
- Tested: tests/xp.sh step 18 kills each part; it comes back and the windows stay.

## The plan before (checked by an adviser)

Shape: `chora-xp` (windows, frames, Alt+Tab, dialogs, keys) starts `chora-panel` and `chora-desk` as its children, so that a
session unit, a pane and a cube face stay one command. Setting `parts: [panel, desk]`. Children die with xp (PDEATHSIG), use
`resume`, are started after the claim, ended before the exec of Restart, restarted with the back-off of the kit.

Traps in the core as it is (file:line in the adviser's report, 12-25):
- a focus owner counts only with a claim: xp stays the only keyboard holder and relays `node.key` to the parts;
- order across clients is stable only by `order`: desk background, windows normal, bar overlay, dialogs a second overlay root,
  menus under screen:NAME;
- the gray fade sets effects on xp's roots only: xp draws one overlay rect that blocks input instead;
- a click outside a menu closes it only because one process sees all presses;
- a token belongs to the connection that got the press: the part that got it asks for it;
- work area: xp takes it from the core, the panel reserves on faces too;
- lamp target: the panel tells the button rects; no xp->panel call inside panel->xp minimize (deadlock);
- settings: reload the parts after the save; one file stays; one writer (xp);
- the construct reads `owner:xp kind:image` and `id:xp-panel-OUT` (modes.rs).

Protocol: event and method `xp.shell {rev, tasks, outputs, modal, focus_desktop}` (at most 10/s); event and method
`panel.layout {rev, outputs: {bar, tasks: {surface: rect}}}`; xp: `open {dialog, output}`, `run`, `key_focus`; parts: `key`,
`close`, `settings.reload`.

Steps, each a working look: 1. in process: xp takes work areas from the core, `Screen` replaces `Bar` in the wm. 2. in
process: the wm reaches panel and desk only through message types; shade and orders. 3. supervisor and chora-desk. 4.
chora-panel. 5. packaging. Not now: settings files or assets of their own, units per block, renamed node ids.
