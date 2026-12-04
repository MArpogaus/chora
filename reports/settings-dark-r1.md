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
