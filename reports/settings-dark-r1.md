# settings-dark-r1 (N2 settings service, dark mode, beat 6)

## r1

Brief: briefs/settings-dark-r1.md. Lane: cloud, branch claude/settings-dark-r1, base 56ee05d5, head 5770989a. Model opus, effort high.

Diffstat 56ee05d5..5770989a: 27 files changed, 778 insertions(+), 42 deletions(-).

Commits:
- 8ea926fb test(settings): the red cell `tests/gate-settings-dark.sh` (gate step `settings-dark`), before any code.
- 861fe970 test: probes (tiling border is a gradient: nearest accent of Ink/Paper; construct sky and glass).
- 7f5df8cb feat(settings): the service.
- 601b26f8 feat(looks): construct, mc, tiling apply it.
- e185dffa test: until_ok, no own sleep (sleep ratchet).
- 5770989a fix(looks): unit tests read no settings.yaml of the person (`system_dark`, unset under cfg(test)); warnings via tracing (lint ratchet).

### What it does
- Schema and store: `chora_kit::system` (`crates/chora-kit/src/system.rs`), file `$XDG_CONFIG_HOME/chora/settings.yaml`, on the existing YAML store of plugin settings (D62: checks, saves only changed keys, mode 0600, refuses while the file is broken). One setting: `appearance.dark` (true, false, null = each look keeps its own theme). Sound, display, wallpaper join as structs of their own.
- One door: `chora_kit::system::set` checks by the schema and saves; the caller emits `setting.changed` {key, value}. Callers: `choractl set KEY VALUE` (and `choractl get [KEY]`), MCP tools `set_setting` and `get_settings` of `choractl mcp`. The voice agent asks first: default confirm rule "Shall I change the setting {key} to {value}?" (de: "Soll ich die Einstellung {key} auf {value} setzen?").
- Live API: core `events.emit` accepts the shared event `setting.changed` from any client and stamps `data.by` with the emitter (as `look.theme` stamps `look`). The looks take no value from the event: they re-read the file, so the file is the only truth and a spoofed event only causes a re-read.
- Looks: construct and mc read the setting at start and at each settings apply (skipped config field `dark`, `shown_theme()`); a set value beats their file's `theme`; the event runs their own theme-change path (construct restyles sky, floor, glass and names the theme to the HUD host; mc fades its colors). tiling: `theme: system` (default) takes `appearance.dark` before the portal and gsettings, and the event asks the system again at once; a fixed `ink`/`paper` in its plain-text config stays. xp: keeps Luna, documented keep-as-is (XP had no dark theme); owner decides later.
- Docs: configuration.md#system-settings (new), api.md (shared event, emit row, MCP tools), voice.md (confirm list).

### Cells
`tests/gate-settings-dark.sh` (step `settings-dark`), per look a fresh config: `choractl set appearance.dark false` then `true`, capture each, pixel asserts (construct sky 640,40 and glass 600,500 by luma; tiling focus border 12,60 nearest Ink #a78bfa / Paper #6d4aff accent; mc background 4,796 by luma; xp taskbar 640,790 unchanged); `choractl get` and the file hold the value; restart of the session with the non-default value (construct true, tiling and mc false) comes up in it; construct also via the MCP tool `set_setting`.

Runs on head 5770989a, all four looks, each `ok: appearance.dark: construct tiling mc xp`, EXIT 0:
1. in the full gate (step settings-dark, 309 s);
2. standalone, EXIT 0;
3. standalone, EXIT 0.
(One more standalone green before the last commit, on 601b26f8 plus the hermetic fix built.) Unit tests: chora-kit system (5), chora emit (setting.changed stamped by), choractl tool count 18, chora-voice confirm rule, construct and mc shown theme.

### Gate
`CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --push, no step filter) on 5770989a: 71 PASS, 0 FAIL, no rerun, "all steps passed; no --push, nothing is pushed" (exit 0).

Last 20 lines:

```
voice-events PASS     2s /tmp/merge-gate.MkWbS1/voice-events.log
launcher-mc PASS    34s /tmp/merge-gate.MkWbS1/launcher-mc.log
agent      PASS    36s /tmp/merge-gate.MkWbS1/agent.log
tiling-keys-more PASS    39s /tmp/merge-gate.MkWbS1/tiling-keys-more.log
tiling-system PASS    14s /tmp/merge-gate.MkWbS1/tiling-system.log
handover   PASS    86s /tmp/merge-gate.MkWbS1/handover.log
mc-scale   PASS    11s /tmp/merge-gate.MkWbS1/mc-scale.log
tiling-windows PASS   168s /tmp/merge-gate.MkWbS1/tiling-windows.log
watchdog-starved PASS    48s /tmp/merge-gate.MkWbS1/watchdog-starved.log
xp-run     PASS    12s /tmp/merge-gate.MkWbS1/xp-run.log
demo       PASS   194s /tmp/merge-gate.MkWbS1/demo.log
tiling-bar PASS   162s /tmp/merge-gate.MkWbS1/tiling-bar.log
tiling-theme PASS    19s /tmp/merge-gate.MkWbS1/tiling-theme.log
leak       PASS   464s /tmp/merge-gate.MkWbS1/leak.log
tiling-disc PASS    71s /tmp/merge-gate.MkWbS1/tiling-disc.log
mc-host    PASS    21s /tmp/merge-gate.MkWbS1/mc-host.log
persona-selftest PASS    89s /tmp/merge-gate.MkWbS1/persona-selftest.log
settings-dark PASS   309s /tmp/merge-gate.MkWbS1/settings-dark.log
e2e        PASS   270s /tmp/merge-gate.MkWbS1/e2e.log
all steps passed; no --push, nothing is pushed
```

### Still missing for beat 6
- The beat by voice end to end in the playbook: demo/playbook.yaml does not exist yet; a voice-driven cell ("switch to dark mode" -> confirm -> set_setting) needs the fake voice of tests/voice-*.sh.
- No Control Panel applet entry (X10-X12); the brief allowed a minimal one, not built.
- xp has no dark variant (keep-as-is); owner decision open.
- The settings portal (org.freedesktop.appearance color-scheme) does not serve appearance.dark to apps yet; GTK/Qt apps keep their own scheme.

## r2

Brief: briefs/settings-dark-r2.md (ar-4 and ar-12). Lane: cloud, branch claude/settings-dark-r2. Base 5770989a (r1 head), merged with claude/autonomous-dev-session-3w-i33pg7 first (77e4b5ef, step 0: cargo check and build green). Head a46f7ce3. Model sonnet, effort high.

Diffstat 77e4b5ef..a46f7ce3 (base after the merge): 64 files changed, 534 insertions(+), 402 deletions(-).

Commits:
- a8c8de38 test(settings): red cell. `tests/gate-settings-dark.sh` gets the look `names` (default list: names construct tiling mc xp), a grep with no session that fails while a look or the assistant reads a theme of its own (`CLIENT.theme`, `theme_event`, a `pub theme` field, `shown_theme`, `voice_hud == "own"`, `("keys", "bindings")`, the `settings.set` of look.sh); three rows of tools/copies.toml at max 0 say the same for the cut-check. Red: 24 + 29 + 2 lines.
- 5fab5acf feat(settings): the code (below).
- d2633e62 feat(settings): gates, docs and demos use appearance.dark only.
- a46f7ce3 fix(assistant): a move of the figure picks its values again (found by tiling-audit, see Gate).

### What it does
- ar-4: `settings::Common` has the field `dark: Option<bool>` (serde skip, not in any look file); `Settings::dark_mut` says where a look keeps it and `File::follow_system()` fills it from the `settings.yaml` beside the look's own file (so a unit test in a temp folder reads no file of the person, and `--config DIR/x.yaml` follows `DIR/settings.yaml`). construct, mc and tiling read `common.dark` and nothing else: the three `system_dark()` copies and the per-look `theme` keys are gone. Each calls `follow_system` at its start, on `setting.changed`, and in its settings-apply path (a `settings.set` rebuilds the struct, so it asks again). xp has `Common` too and keeps Luna.
- Defaults while unset: construct light, mc dark (its old file default), tiling asks the desktop (portal, then gsettings) and takes Ink, as before; `appearance.dark` true or false beats all of it. tiling `Theme` enum (system, ink, paper) is gone, `theme::scheme(dark, desktop)` is the one rule; `--apply-theme` follows it too.
- The assistant: EVENTS lose `construct.theme`, `mc.theme`, `tiling.theme`, `xp.theme`; it follows `setting.changed` (reads `appearance.dark` at start and on the event; `Switcher::set_system_dark` wins over what a look named) and `look.theme`, the one shared event a look emits with the theme it actually shows (needed while the setting is unset). Hosts of other names are not read any more.
- ar-12: deleted `hud::theme_event`, the `{client}.theme` reader, construct's and mc's `voice_hud: own/true/false` readers (the only value is `host`), the `keys` alias of construct (`Settings::renamed` stays in the kit, no user). look.sh (`light|dark|system`) calls `choractl set appearance.dark false|true|null`.
- Docs: configuration.md (system settings, construct, mc, tiling theme, voice_hud), hud.md (Themes), construct-style.md, known-issues.md, two hud READMEs, tiling.yaml, mc.yaml, construct.yaml and the 29e2cd77 fixtures lose `theme`/`keys`; CHANGELOG has a "Breaking" line (config, pre-1.0). Gates, demos, acts and battle write the setting with the new helper `write_dark DIR THEME` (gate-lib.sh) beside the look file instead of a theme key.

### Cells
- `names` (new, red then green), `tools/cut-check` rows at 0 (new, green).
- Kit `crates/chora-kit/tests/common_dark.rs` (2 tests): one change of `settings.yaml` reaches four settings types that carry `Common` through `follow_system`, once each; the value stays out of the file after `set` and `save`; a look file with `dark:` is refused. Assistant: `dark_mode_of_the_system_gives_the_theme_of_every_look`. Reworked unit tests: construct (theme from dark, `keys` and `theme` refused, voice_hud host only), mc (same, a warn test without voice_hud), tiling (`the_desktop_decides_only_while_dark_mode_is_unset`, one look.theme emit).
- The r1 cells per look (live switch, `get` and file, restart in the non-default value, MCP `set_setting`) are unchanged and green.
- `tests/gate-settings-dark.sh` alone: 3 x EXIT 0 on d2633e62 (names construct tiling mc xp each `ok`), a 4th x EXIT 0 on a46f7ce3 (the last fix touches the assistant only), and in the full gate (settings-dark PASS 309 s).
- Unit tests of chora-kit, chora-construct, chora-mc, chora-tiling, chora-assistant, chora-xp, chora, choractl: all `ok`, 0 failed (counts of the biggest: construct 332, mc 241, tiling 227, assistant 276). lint-ratchet allow 361 (list 361), size-ratchet and sleep-ratchet ok, cut-check no FAIL.

### Gate
First full run on d2633e62: tiling-audit FAIL (mine): in the ink rounds the HUD card and chip were Paper (`chip: the state word fill (255, 255, 255) is no token of ink`). Cause: the first context of the assistant carries the output and now the theme of the system at once, and `Change::Move` left the values of the default light context (before, the theme came in a later event as a Pick). Fix a46f7ce3 (a move picks the values again); tiling-audit ink alone green, then the full gate again.

`CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --push, no step filter) on a46f7ce3: 71 PASS, 0 FAIL, no rerun, "all steps passed; no --push, nothing is pushed". `pgrep -fa 'chora --headless'` empty afterwards.

Last 20 lines:

```
voice-events PASS     1s /tmp/merge-gate.zl6oiD/voice-events.log
launcher-mc PASS    33s /tmp/merge-gate.zl6oiD/launcher-mc.log
agent      PASS    36s /tmp/merge-gate.zl6oiD/agent.log
tiling-keys-more PASS    39s /tmp/merge-gate.zl6oiD/tiling-keys-more.log
tiling-system PASS    14s /tmp/merge-gate.zl6oiD/tiling-system.log
handover   PASS    83s /tmp/merge-gate.zl6oiD/handover.log
mc-scale   PASS    11s /tmp/merge-gate.zl6oiD/mc-scale.log
tiling-windows PASS   166s /tmp/merge-gate.zl6oiD/tiling-windows.log
watchdog-starved PASS    53s /tmp/merge-gate.zl6oiD/watchdog-starved.log
xp-run     PASS    12s /tmp/merge-gate.zl6oiD/xp-run.log
demo       PASS   185s /tmp/merge-gate.zl6oiD/demo.log
tiling-bar PASS   155s /tmp/merge-gate.zl6oiD/tiling-bar.log
tiling-theme PASS    18s /tmp/merge-gate.zl6oiD/tiling-theme.log
leak       PASS   462s /tmp/merge-gate.zl6oiD/leak.log
tiling-disc PASS    70s /tmp/merge-gate.zl6oiD/tiling-disc.log
mc-host    PASS    20s /tmp/merge-gate.zl6oiD/mc-host.log
persona-selftest PASS    87s /tmp/merge-gate.zl6oiD/persona-selftest.log
settings-dark PASS   309s /tmp/merge-gate.zl6oiD/settings-dark.log
e2e        PASS   267s /tmp/merge-gate.zl6oiD/e2e.log
all steps passed; no --push, nothing is pushed
```

### Choices to confirm
- `look.theme` stays (the shared event of what a look shows); the brief's "one event" is `setting.changed` for the setting, and the assistant needs `look.theme` while the setting is unset (tiling follows the desktop). `construct.view` (a view name, not a theme) is untouched.
- Unset means each look's own compiled default (construct light, mc dark, tiling the desktop), since the per-look keys are gone; a person who wants one rule sets `appearance.dark`.
- The system settings of a look are the `settings.yaml` beside its file, not always `$XDG_CONFIG_HOME`.

### Still missing for beat 6
- `demo/playbook.yaml` and the voice end to end ("switch to dark mode" -> confirm -> `set_setting`) as a cell with the fake voice: not this lane.
- No Control Panel entry (X10-X12): not this lane.
- xp keeps Luna (owner decision open); the portal does not serve `appearance.dark` to GTK/Qt apps yet.
- No cell yet that the assistant HUD turns dark on `setting.changed` with a look that does not emit `look.theme` (xp); the unit test covers the switcher only.

## r3

Brief: briefs/settings-dark-r3.md (corrected 13:45: xp keeps Luna, no invented dark art). Lane: cloud, branch claude/settings-dark-r3. Base a46f7ce3 (r2 head), step 0 green (cargo check and build). Head 1d117e8f4. Model sonnet.
STATUS: NOT DONE. Items (a), (b), (c) are green; item (d) is red (diagnosis below); the full gate was not run (stopped at the context limit). Needs a follow-up lane for (d) and the gate.

Deviations: (1) demo/playbook.yaml is not on claude/autonomous-dev-session-3w-i33pg7 yet, so I merged origin/claude/demo-playbook-r1 into my branch (merge commit ba5b5057); the diffstat a46f7ce3..1d117e8f4 (21 files, +1268 -57) therefore holds that branch too. (2) The repository hook refuses Co-Authored-By and Claude-Session lines, so the commits carry none (the brief says the same). Author and committer are the configured Marcel Arpogaus noreply identity.

### Commits
- 1e1f16977 test(settings): red cells (tests/gate-settings-dark-paths.sh, playbook beat 6 with stages, no runner support yet).
- 6dc1e1d1b feat(settings): xp Display Properties > Appearance > Effects has the check box "Use dark mode for the helper and the apps": OK sets appearance.dark through `chora_kit::system::set` and emits `setting.changed`; Luna stays. Playbook runner: step `setting`, assert `setting`; beat 6 stages (back in construct, switch to dark mode, capture differs); `demo/scene-cube.sh` prints XDG_CONFIG_HOME so the runner sets the setting of the scene (before, `choractl set` wrote ~/.config/chora/settings.yaml of the person: found and removed).
- 1d117e8f4 feat(settings): the entries Light, Dark and System theme and look.sh move from flavors/tiling to flavors/shared, so the launchers of construct and mc list them (the way for a mouse, as Screenshot is); the gate step `settings-dark-paths` in merge-gate.sh.

### Cells (tests/gate-settings-dark-paths.sh)
- (a) voice: green on head, no code needed: the real chora-voice with tests/battle/w16-fakes.py, "switch to dark mode", question "Shall I change the setting appearance.dark to true?", spoken yes, setting true; then false. (It was missing as a cell only.) The spoken question names the key, not "dark mode": not changed.
- (b) playbook beat 6: `PLAYBOOK_BEATS=3,5,6 tests/gate-playbook.sh`: 3 PASS, 0 FAIL (stages KNOWN for I2 gaps, 9 px, as beat 3 in known-red.toml). Needs /home/user/notes to exist on the machine (the runner opens letter.txt there; not mine).
- (c) mouse: xp: Start, Control Panel, Display, Appearance, Effects, check box, OK, twice (true, false), taskbar pixel unchanged; construct, mc, tiling: a click on the door and on the launcher rows Dark theme and Light theme (act.py, coordinates of a capture with the longest side 800: construct 96,32 rows 184 and 196; mc 575,464 rows 184 and 196; tiling 35,15 rows 253 and 299). All green once; not yet 3x.
- (d) xp HUD: RED, cell `xp-hud` (not in the default cells). Finding: the assistant does follow `setting.changed` in xp (a debug print showed `follow_system Some(true)` and a Pick with theme=dark), but nothing visible turns dark: the xp folder (flavors/xp/assets/assistant/hud.yaml) has no `dark:` block, and with one the open chat balloon keeps its old colours, since `chat::Session::restyle` only moves the field and the view is not drawn again. A try with `Ink::XP_DARK` and a `dark:` block was reverted (not proven). Next step: draw the chat view again in restyle, give the xp folder a flat dark palette, then the cell asks again after each change.
- r1 and r2: `tests/gate-settings-dark.sh` alone EXIT 0 on 1d117e8f4 (names construct tiling mc xp).
- Unit tests: chora-xp display (16), chora-tiling theme (22), chora-kit shared (8) and give_notice (3): ok.

### Not done
- (d) above. Full gate `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2`: not run. The new cells 3x alone: not run. Captures per look light/dark in the report: not made. Docs: configuration.md updated for the theme rows only; no note yet for the xp check box (docs/configuration.md xp section).
- Merge claude/autonomous-dev-session-3w-i33pg7 again before the final gate (train 174).

## r4

Brief: briefs/settings-dark-r4.md (finish beat 6: the xp helper balloon turns dark). Lane: cloud, branch claude/settings-dark-r4. Base 1d117e8f4 (r3 head), merged with claude/autonomous-dev-session-3w-i33pg7 first and again before the final gate (both "Already up to date"); step 0 green (cargo check, cargo build). Head fcf6ae034. Model sonnet.

Diffstat 1d117e8f4..fcf6ae034: 10 files changed, 154 insertions(+), 42 deletions(-).

### Commits
- 728d98b0a feat(xp): the helper balloon turns dark with appearance.dark.
- 00f7df449 test(settings): the two waits of 3 s in gate-settings-dark-paths.sh go through `pace`, so the sleep ratchet stays at 778 and 928 (the r3 cells had raised it by 2: the first full gate was red in `ratchets`).
- b322ec9ce, fcf6ae034 test: the rows Dark theme, Light theme and System theme that r3 put into the launcher of every look moved the Foot row of fuzzel down by one row; the cells that click it (`gate-construct-keys-persona.sh` 344 184 -> 196, `gate-mc-sofa.sh launcher-click-row` y 256 -> 275) were red in the full gate (steps `keys`, `mc-sofa`; caused by r3, never gated there). Both green after the fix.

### What it does
- The cause of the red cell was not the redraw: `Host::chat_restyle` already draws the view again after `Session::restyle` (the balloon was redrawn with the old colours because there was nothing dark to draw). `Session::restyle` stays as it is: the least code.
- Two things were missing: (1) the xp folder had no `dark:` block, now it has a flat palette (fill 43,43,47; text 235,235,240; name 140,180,235; border 120,120,130; the line panel the same); (2) the XP form hard-coded white parts: the question card (`Ink::XP`), the field of the chat, the push buttons Stop and Send, the close box, the rule and the grey lines. New: `Ink::XP_DARK` (`dark: bool` on `Ink`), `xp_field_look(dark)`, `XpFace` for push button and close box in view.rs, `dark` on `XpParts`. `card_ink` picks `XP_DARK` while `values.dark`. Taskbar, Start menu and windows stay Luna.
- Cell `xp-hud` of `tests/gate-settings-dark-paths.sh` is a default cell now; its two asks wait up to 40 s (until_ok 80) because the context re-evaluates 150 ms after the event and not at all while a question stays up (before: one 7 s try, which the first ask alone used up).
- docs/configuration.md (xp row of the table and the xp paragraph name Start > Control Panel > Display > Appearance > Effects, check box "Use dark mode for the helper and the apps"), docs/hud.md (`form: xp` row).

### Cells
- `tests/gate-settings-dark-paths.sh` (all six cells: voice, mouse-xp, mouse-construct, mouse-mc, mouse-tiling, xp-hud) 3 x EXIT 0 alone on 728d98b0a; xp-hud 3 x EXIT 0 alone before that; in the full gate too (step settings-dark-paths PASS).
- `tests/gate-settings-dark.sh` alone EXIT 0 (names construct tiling mc xp), and in the gate (settings-dark PASS).
- chora-assistant unit tests ok (276), clippy (assistant, all targets) no warning, the pre-commit hooks of each commit pass.

### Captures (captures/settings-dark-r4/ on claude/session-log, 1280x800)
- construct, mc, tiling: `settings-dark-LOOK-light.png`, `settings-dark-LOOK-dark.png` (cell settings-dark).
- xp Luna in both, taskbar pixel equal: `settings-dark-xp-light.png`, `settings-dark-xp-dark.png`; the helper balloon with its question card: `xp-balloon-light.png` (cream balloon, white card) and `xp-balloon-dark.png` (dark balloon, dark field, push buttons and card, Luna taskbar and Start below).

### Gate
`CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --push, no step filter) on fcf6ae034: 73 PASS, 0 FAIL, "all steps passed; no --push, nothing is pushed", EXIT 0. `pgrep -fa 'chora --headless'` empty afterwards.

Reds met on the way (each rerun alone and the steps after it, then the final full run above):
- `ratchets` (first run): sleep-ratchet 780/930 against 778/928: the two `sleep 3` of the r3 paths cells; fixed with `pace 3` (mine to fix, caused in r3).
- `doors` (first run, 418 s): cell helper-none, tiling `missing` (the row of the table of the log `doors.log`, tiling column); the same step alone PASS (393 s): a flake of that cell, not in my area.
- `keys` (the Foot row of Programs started no foot) and `mc-sofa` (a click on the row Foot starts no program): r3 rows in the launcher moved Foot; fixed in the cells (see Commits).

Last lines of the final run:

```
tiling-disc PASS    71s
persona-selftest PASS    98s
e2e        PASS   282s
all steps passed; no --push, nothing is pushed
```

### Choices to confirm
- The dark palette of the xp helper is flat and generic (grey-blue), no art; the owner may want other colours: they live in flavors/xp/assets/assistant/hud.yaml (`dark:`), `Ink::XP_DARK` and `XP_FACE_DARK` (the buttons).
- The xp desktop shell is Luna in both themes, by the owner's rule; the check box under Effects is the only entry.
