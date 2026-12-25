# XP split, step 2: programs (plan of 12-25, checked by an adviser)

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
